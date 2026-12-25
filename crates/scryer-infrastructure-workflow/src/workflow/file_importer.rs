use async_trait::async_trait;
use scryer_application::{
    AppError, AppResult, FileImporter, ImportFileExecutionContext, ImportFilePermissions,
    ImportFileTransferProgress, ImportFileTransferProgressSender, ImportSourceAfterImport,
    RefusalFact, RefusalFactValue,
    disk::{
        self, AsideRemoval, Cancel, Disk, Done, Doubt, EntryAlias, EntryKind, FreeNameRename,
        Holding, LinkAfter, LinkProof, Mark, NameRead, Open, Parents, PathFault, PathFaultCause,
        PathReading, Phase, Placed, Progress, Refused, Removal, Remove, Sameness, StagedCause,
        StagedCopy, StagedCopyRefusal, StagedStep, Unproven, Watch, Witness,
    },
    fs_integrity::{import_source_content_proof, recorded_content_proof},
    import_source_fault_fact, import_source_fault_of, import_source_fault_of_io,
    location::verify::persisted_hashes,
};
use scryer_domain::{
    CopiedBy, ImportContentProof, ImportDestinationDisposition, ImportFileIdentity,
    ImportFileResult, ImportLinkFallback, ImportLinkFallbackCause, ImportMode,
    ImportSourceCleanupGuard, ImportSourceDisposition, ImportSourceFault, ImportSourceIdentity,
    ImportSourceIdentityKind, ImportSourceSnapshot, ImportStrategy, ImportTransferPhase,
    ImportVerification, VerificationDepth,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, OnceLock, Weak,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant, SystemTime};

#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::os::unix::{
    ffi::OsStrExt,
    fs::{MetadataExt, PermissionsExt, symlink},
};
#[cfg(unix)]
use std::path::Component;

fn import_io_reason(error: &io::Error) -> &'static str {
    use scryer_application::error_reasons::import;
    if let Some(reason) = error
        .get_ref()
        .and_then(|source| source.downcast_ref::<AppError>())
        .and_then(AppError::reason)
    {
        match reason {
            import::FILE_NOT_FOUND
            | import::PERMISSION_DENIED
            | import::DISK_FULL
            | import::IO_FAILED => return reason,
            _ => {}
        }
    }
    match error.kind() {
        io::ErrorKind::NotFound => import::FILE_NOT_FOUND,
        io::ErrorKind::PermissionDenied => import::PERMISSION_DENIED,
        io::ErrorKind::StorageFull => import::DISK_FULL,
        _ => import::IO_FAILED,
    }
}

fn import_io_error(error: &io::Error, message: String) -> AppError {
    AppError::RepositoryFailed {
        message,
        reason: import_io_reason(error),
    }
}

/// [`import_io_error`] for a name the disk service could not read. Only the
/// disk's or the server's own answer that nothing has the name says a file is
/// missing: a share that is not connected says nothing about its files.
fn import_path_fault(fault: &PathFault, message: String) -> AppError {
    use scryer_application::error_reasons::import;
    let reason = match fault.cause() {
        PathFaultCause::Missing => import::FILE_NOT_FOUND,
        PathFaultCause::AccessDenied => import::PERMISSION_DENIED,
        PathFaultCause::ShareNotConnected
        | PathFaultCause::HostUnreachable
        | PathFaultCause::ConnectionRefused
        | PathFaultCause::TimedOut
        | PathFaultCause::ConnectionLost
        | PathFaultCause::SignInRefused
        | PathFaultCause::ShareNotFound
        | PathFaultCause::Other => import::IO_FAILED,
    };
    AppError::RepositoryFailed { message, reason }
}

/// [`import_path_fault`] for the import's source: the same reason, with why
/// the source could not be read beside it.
fn import_source_path_fault(fault: &PathFault, message: String) -> AppError {
    import_path_fault(fault, message)
        .with_import_source_fault(import_source_fault_of(fault.cause()))
}

/// Context may add diagnostics but must not discard a routed failure fact.
fn import_error_context(error: &AppError, message: String) -> AppError {
    match error {
        AppError::RepositoryFailed { reason, .. } => AppError::RepositoryFailed { message, reason },
        AppError::RepositoryFailedWithFacts { reason, facts, .. } => {
            AppError::RepositoryFailedWithFacts {
                message,
                reason,
                facts: facts.clone(),
            }
        }
        _ => AppError::Repository(message),
    }
}

/// A copy that fails on a dropped file handle is made twice more, after these
/// pauses.
const IMPORT_COPY_RETRY_PAUSES: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];
const IMPORT_COPY_BUFFER_BYTES: usize = 8 * 1024 * 1024;
const IMPORT_FILE_STALL_TIMEOUT_ENV: &str = "SCRYER_IMPORT_FILE_STALL_TIMEOUT_SECONDS";
const DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS: u64 = 30 * 60;
const MIN_IMPORT_FILE_STALL_TIMEOUT_SECONDS: u64 = 5 * 60;
const MAX_IMPORT_FILE_STALL_TIMEOUT_SECONDS: u64 = 24 * 60 * 60;
const IMPORT_COPY_WORKERS_PER_VOLUME_ENV: &str = "SCRYER_IMPORT_COPY_WORKERS_PER_VOLUME";
const IMPORT_FAST_WORKERS_PER_CLIENT_ENV: &str = "SCRYER_IMPORT_FAST_WORKERS_PER_CLIENT";
const DEFAULT_IMPORT_COPY_WORKERS_PER_VOLUME: usize = 2;
const MAX_IMPORT_COPY_WORKERS_PER_VOLUME: usize = 8;
const DEFAULT_IMPORT_FAST_WORKERS_PER_CLIENT: usize = 1;
const MAX_IMPORT_FAST_WORKERS_PER_CLIENT: usize = 4;
const IMPORT_PREPARATION_WORKERS: usize = 8;
static IMPORT_PLACEMENT_LIMITS: OnceLock<(usize, usize)> = OnceLock::new();

#[derive(Clone)]
struct KeyedImportPermitTable {
    permits: Arc<tokio::sync::Mutex<HashMap<String, Weak<tokio::sync::Semaphore>>>>,
    workers_per_key: usize,
}

impl KeyedImportPermitTable {
    fn new(workers_per_key: usize) -> Self {
        Self {
            permits: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            workers_per_key,
        }
    }

    async fn acquire(&self, key: &str, lane: &'static str) -> tokio::sync::OwnedSemaphorePermit {
        let semaphore = {
            let mut permits = self.permits.lock().await;
            permits.retain(|_, permit| permit.strong_count() > 0);
            if let Some(permit) = permits.get(key).and_then(Weak::upgrade) {
                permit
            } else {
                let permit = Arc::new(tokio::sync::Semaphore::new(self.workers_per_key));
                permits.insert(key.to_string(), Arc::downgrade(&permit));
                permit
            }
        };
        let available_before = semaphore.available_permits();
        let semaphore_for_metrics = semaphore.clone();
        let started = Instant::now();
        let permit = semaphore
            .acquire_owned()
            .await
            .expect("import lane semaphore is never closed");
        let wait = started.elapsed();
        let active_permits = self
            .workers_per_key
            .saturating_sub(semaphore_for_metrics.available_permits());
        metrics::counter!(
            "scryer_import_lane_acquisitions_total",
            "lane" => lane,
            "saturated" => (available_before == 0).to_string()
        )
        .increment(1);
        metrics::histogram!("scryer_import_lane_wait_seconds", "lane" => lane)
            .record(wait.as_secs_f64());
        metrics::histogram!("scryer_import_lane_active_permits", "lane" => lane)
            .record(active_permits as f64);
        tracing::debug!(
            lane,
            lane_key = %opaque_lane_key(key),
            wait_ms = wait.as_millis(),
            active_permits,
            capacity = self.workers_per_key,
            saturated = available_before == 0,
            "acquired import workstream permit"
        );
        permit
    }
}

/// Destination volumes where a successful hard link could not be verified to
/// share its source's file identity. Later imports to such a volume skip the
/// link attempt and copy. Held for the process lifetime only, so a remount or
/// restart probes the volume again.
#[derive(Clone, Default)]
struct UnverifiableHardLinkVolumes {
    volumes: Arc<std::sync::Mutex<HashSet<String>>>,
}

impl UnverifiableHardLinkVolumes {
    fn shared() -> Self {
        static SHARED: OnceLock<UnverifiableHardLinkVolumes> = OnceLock::new();
        SHARED.get_or_init(Self::default).clone()
    }

    fn contains(&self, volume_key: &str) -> bool {
        self.volumes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(volume_key)
    }

    /// Returns whether the volume was newly recorded.
    fn insert(&self, volume_key: &str) -> bool {
        self.volumes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(volume_key.to_string())
    }
}

#[derive(Clone)]
struct ImportPlacementCoordinator {
    preparation: Arc<tokio::sync::Semaphore>,
    fast: KeyedImportPermitTable,
    copy: scryer_application::location::transfer::CopyCoordinator,
    unverifiable_hard_link_volumes: UnverifiableHardLinkVolumes,
}

impl ImportPlacementCoordinator {
    fn from_environment() -> Self {
        let (fast_workers, copy_workers) = *IMPORT_PLACEMENT_LIMITS.get_or_init(|| {
            (
                import_worker_limit_from_environment(
                    IMPORT_FAST_WORKERS_PER_CLIENT_ENV,
                    DEFAULT_IMPORT_FAST_WORKERS_PER_CLIENT,
                    MAX_IMPORT_FAST_WORKERS_PER_CLIENT,
                ),
                import_worker_limit_from_environment(
                    IMPORT_COPY_WORKERS_PER_VOLUME_ENV,
                    DEFAULT_IMPORT_COPY_WORKERS_PER_VOLUME,
                    MAX_IMPORT_COPY_WORKERS_PER_VOLUME,
                ),
            )
        });
        let mut coordinator = Self::new(fast_workers, copy_workers);
        coordinator.copy = scryer_application::location::transfer::shared();
        coordinator.unverifiable_hard_link_volumes = UnverifiableHardLinkVolumes::shared();
        coordinator
    }

    fn new(fast_workers_per_client: usize, copy_workers_per_volume: usize) -> Self {
        Self {
            preparation: Arc::new(tokio::sync::Semaphore::new(IMPORT_PREPARATION_WORKERS)),
            fast: KeyedImportPermitTable::new(fast_workers_per_client),
            copy: scryer_application::location::transfer::CopyCoordinator::new(
                copy_workers_per_volume,
            ),
            unverifiable_hard_link_volumes: UnverifiableHardLinkVolumes::default(),
        }
    }

    /// Carries what this process knows about the placement into the fast lane,
    /// which may run in a separate worker process.
    fn ready_fast_placement(
        &self,
        prepared: &mut PreparedImportPlacement,
        archive_workspace_source: bool,
        source_after_import: ImportSourceAfterImport,
    ) {
        prepared.archive_workspace_source = archive_workspace_source;
        prepared.source_after_import = source_after_import;
        prepared.hard_link_identity_unverifiable = self
            .unverifiable_hard_link_volumes
            .contains(&prepared.volume_key);
    }

    fn record_hard_link_identity_mismatch(
        &self,
        volume_key: &str,
        dest: &Path,
        mismatch: &HardLinkIdentityMismatch,
    ) {
        if self.unverifiable_hard_link_volumes.insert(volume_key) {
            tracing::warn!(
                volume_key = %opaque_lane_key(volume_key),
                dest = %dest.display(),
                source_identity = %mark_label(&mismatch.source),
                linked_identity = %mark_label(&mismatch.linked),
                "hard link succeeded but the destination reports a different file identity; this filesystem does not expose stable file identity across paths (FUSE/sshfs, CIFS without serverino, mergerfs path-hash inodes), so imports to this volume copy instead of hard linking until restart"
            );
        } else {
            tracing::debug!(
                volume_key = %opaque_lane_key(volume_key),
                dest = %dest.display(),
                source_identity = %mark_label(&mismatch.source),
                linked_identity = %mark_label(&mismatch.linked),
                "hard link identity is unverifiable on this volume; copying"
            );
        }
    }

    async fn acquire_preparation(&self) -> tokio::sync::OwnedSemaphorePermit {
        self.preparation
            .clone()
            .acquire_owned()
            .await
            .expect("import preparation semaphore is never closed")
    }
}

/// One import at a time at each source path, in this process: whatever
/// reads a source as an import starts, which may put back a source an
/// interrupted cleanup set aside, and whatever removes a source beside its
/// destination, which sets it aside first, waits its turn at that path. So
/// an import never puts back a source another import's cleanup has set aside
/// that moment, and a cleanup never reports a put-back source removed. The
/// work itself may run in a worker process; the turn is held here around
/// it. Paths are compared as given.
#[derive(Default)]
struct SourceTurns {
    turns: std::sync::Mutex<HashMap<PathBuf, Weak<tokio::sync::Mutex<()>>>>,
}

impl SourceTurns {
    fn shared() -> &'static Self {
        static SHARED: OnceLock<SourceTurns> = OnceLock::new();
        SHARED.get_or_init(Self::default)
    }

    async fn take(&self, source: &Path) -> tokio::sync::OwnedMutexGuard<()> {
        let turn = {
            let mut turns = self
                .turns
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            turns.retain(|_, turn| turn.strong_count() > 0);
            match turns.get(source).and_then(Weak::upgrade) {
                Some(turn) => turn,
                None => {
                    let turn = Arc::new(tokio::sync::Mutex::new(()));
                    turns.insert(source.to_path_buf(), Arc::downgrade(&turn));
                    turn
                }
            }
        };
        turn.lock_owned().await
    }
}

pub struct FsFileImporter {
    placement: ImportPlacementCoordinator,
    worker_executable: Option<PathBuf>,
}

impl Default for FsFileImporter {
    fn default() -> Self {
        Self::new()
    }
}

impl FsFileImporter {
    pub fn new() -> Self {
        Self {
            placement: ImportPlacementCoordinator::from_environment(),
            worker_executable: None,
        }
    }

    pub fn with_worker_executable(worker_executable: PathBuf) -> Self {
        Self {
            placement: ImportPlacementCoordinator::from_environment(),
            worker_executable: Some(worker_executable),
        }
    }

    /// The executable whose worker process does the disk work on `paths`, or
    /// `None` when this process does it itself: no worker is configured, or a
    /// path lies on a network share. Shares are mounted in this process
    /// alone, and their credentials never leave it; the share's own time
    /// limits bound its calls there. No probe.
    fn worker_for(&self, paths: &[&Path]) -> Option<&Path> {
        let executable = self.worker_executable.as_deref()?;
        let disk = Disk::process();
        let on_share = paths.iter().any(|path| disk.is_on_network_share(path));
        (!on_share).then_some(executable)
    }
}

fn import_worker_limit_from_environment(key: &str, default: usize, maximum: usize) -> usize {
    let Ok(raw) = std::env::var(key) else {
        return default;
    };
    let value = raw.trim();
    let parsed = parse_import_worker_limit(Some(value), default, maximum);
    match value.parse::<usize>() {
        Ok(0) | Err(_) => {
            tracing::warn!(
                key,
                value,
                default,
                "invalid import worker limit; using default"
            );
        }
        Ok(requested) if requested > maximum => {
            tracing::warn!(
                key,
                requested,
                maximum,
                "import worker limit exceeds maximum; clamping"
            );
        }
        Ok(_) => {}
    }
    parsed
}

fn parse_import_worker_limit(value: Option<&str>, default: usize, maximum: usize) -> usize {
    match value
        .map(str::trim)
        .and_then(|value| value.parse::<usize>().ok())
    {
        Some(parsed) if parsed > 0 => parsed.min(maximum),
        _ => default,
    }
}

fn opaque_lane_key(key: &str) -> String {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// What one read of an import source said about its version: its length,
/// its modification time and, on unix, its owner. It never says which file
/// the name holds; file numbers are the disk service's to read, and a
/// fingerprint an earlier build wrote with them still loads, its numbers
/// ignored.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileFingerprint {
    len: u64,
    modified: Option<SystemTime>,
    /// Absent for a file on a network share, which has no local owner.
    #[cfg(unix)]
    #[serde(default)]
    uid: Option<u32>,
    /// The disk service's opaque record of the file as read, which a later
    /// read of the source is held to by the service alone.
    #[serde(default)]
    record: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum ImportSourceKind {
    Regular,
    Symlink {
        source_link_target: PathBuf,
        resolved_target: PathBuf,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ImportSourceFingerprint {
    file: FileFingerprint,
    kind: ImportSourceKind,
}

/// The guard a move's source is removed under later. It stores no sample
/// of either file: what was placed was just proven at `depth` (a copy's
/// proof, a link or hard link of the source itself, or the adoption check),
/// and cleanup compares the two files as they are then, at `depth`. No probe.
fn cleanup_guard(
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    size: u64,
    depth: VerificationDepth,
) -> AppResult<ImportSourceCleanupGuard> {
    Ok(ImportSourceCleanupGuard {
        source_path: source.to_path_buf(),
        dest_path: dest.to_path_buf(),
        size_bytes: size,
        source_identity: source_identity_from_fingerprint(source_fingerprint),
        source_proof: None,
        dest_proof: None,
        depth: Some(depth),
        adopted_destination_mark: None,
    })
}

/// The cleanup guard of a move whose destination this import has just
/// placed. When it cannot be built, what this import placed is taken back
/// as [`take_back_placed`] says.
fn cleanup_guard_after_placement(
    source_cleanup_required: bool,
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    size: u64,
    depth: VerificationDepth,
    landed: Landed<'_>,
) -> AppResult<Option<ImportSourceCleanupGuard>> {
    if !source_cleanup_required {
        return Ok(None);
    }
    // What was placed was just proven; the source must still hold what was
    // placed from it, and the destination name must still hold what was
    // placed. Otherwise the guard is refused and the take-back decides what
    // is kept. Probes: the source's read, and one read of the destination
    // name, links not followed, where the placement left a mark. Only where
    // a name's numbers do not say: the content check of that name at
    // `depth`.
    let source_now = source_holds_what_landed(source, source_fingerprint, dest, landed)
        .map_err(|error| took_back(error, source, dest, landed))?;
    let still_placed = landed.mark().is_none_or(|placed| {
        Disk::process()
            .still_holds_blocking(
                dest,
                placed,
                &landed.dest_witness(source),
                disk_depth(landed.depth()),
            )
            .holds()
    });
    if !still_placed {
        return Err(took_back(
            AppError::Repository(format!(
                "failed to build import source cleanup proof because the destination is no longer the file this import placed: {}",
                dest.display()
            )),
            source,
            dest,
            landed,
        ));
    }

    cleanup_guard(source, dest, &source_now, size, depth)
        .map(Some)
        .map_err(|error| took_back(error, source, dest, landed))
}

fn source_identity_from_fingerprint(
    source_fingerprint: &ImportSourceFingerprint,
) -> ImportSourceIdentity {
    ImportSourceIdentity {
        file: import_file_identity_from_fingerprint(&source_fingerprint.file),
        kind: match &source_fingerprint.kind {
            ImportSourceKind::Regular => ImportSourceIdentityKind::Regular,
            ImportSourceKind::Symlink {
                source_link_target,
                resolved_target,
            } => ImportSourceIdentityKind::Symlink {
                source_link_target: source_link_target.clone(),
                resolved_target: resolved_target.clone(),
            },
        },
    }
}

fn stable_import_source_snapshot(
    path: &Path,
    initial_fingerprint: Option<&ImportSourceFingerprint>,
) -> AppResult<ImportSourceSnapshot> {
    let initial = match initial_fingerprint {
        Some(fingerprint) => fingerprint.clone(),
        None => read_import_source_at_start(path, fingerprint_import_source)?,
    };
    let proof = import_source_content_proof(path)?;
    ensure_same_source(path, &initial)?;
    Ok(ImportSourceSnapshot {
        identity: source_identity_from_fingerprint(&initial),
        proof,
    })
}

fn snapshot_import_source_blocking(path: PathBuf) -> AppResult<ImportSourceSnapshot> {
    stable_import_source_snapshot(&path, None)
}

fn ensure_expected_source_snapshot(
    path: &Path,
    current_fingerprint: &ImportSourceFingerprint,
    expected: Option<&ImportSourceSnapshot>,
) -> AppResult<()> {
    let Some(expected) = expected else {
        return Ok(());
    };
    // The gate recorded the source's content sample, and a link's target:
    // the source must still hold that sample and name that target. Its
    // length, times and numbers do not decide; the disk service holds the
    // name to the recorded sample. Probes: one open of the source, its
    // length read through the handle and its two sampled windows, then the
    // source's read.
    let changed = || {
        AppError::Repository(format!(
            "import source changed after validation: {}",
            path.display()
        ))
    };
    if source_identity_from_fingerprint(current_fingerprint).kind != expected.identity.kind {
        return Err(changed());
    }
    hold_to_recorded_sample(path, &expected.proof, changed, |error| {
        import_io_error(&error, error.to_string())
            .with_import_source_fault(import_source_fault_of_io(error))
    })?;
    ensure_same_source(path, current_fingerprint)
}

/// `path` held by the disk service to the sample `proof` recorded: content
/// that differs, or a file that changed while it was read, is `changed()`; a
/// read that fails is `unread`, which keeps its import I/O reason. Probes: one open of `path`,
/// its length read through the handle twice and its two sampled windows.
fn hold_to_recorded_sample(
    path: &Path,
    proof: &scryer_domain::ImportContentProof,
    changed: impl Fn() -> AppError,
    unread: fn(io::Error) -> AppError,
) -> AppResult<()> {
    match Disk::process().check_sample_or_error_blocking(path, &recorded_sample(proof)) {
        Ok(disk::Check::Same) => Ok(()),
        Ok(_) => Err(changed()),
        Err(error) => Err(unread(error)),
    }
}

/// A recorded import content proof as the disk service's content sample.
fn recorded_sample(proof: &scryer_domain::ImportContentProof) -> disk::ContentSample {
    disk::ContentSample {
        size_bytes: proof.size_bytes,
        sample_bytes: proof.sample_bytes,
        sample_blake3: proof.sample_blake3.clone(),
    }
}

/// The stored identity of a fingerprint. Its file numbers are written as
/// zero: they are never read, in a guard or snapshot from any build.
fn import_file_identity_from_fingerprint(file: &FileFingerprint) -> ImportFileIdentity {
    ImportFileIdentity {
        len: file.len,
        modified: file.modified,
        #[cfg(unix)]
        dev: 0,
        #[cfg(unix)]
        ino: 0,
    }
}

/// The source's fingerprint from one read of its name, for a caller that
/// holds nothing to the mark [`read_import_source_marked`] hands out with it.
fn fingerprint_import_source(path: &Path) -> AppResult<ImportSourceFingerprint> {
    read_import_source_marked(path).map(|(fingerprint, _)| fingerprint)
}

/// `read`, [`fingerprint_import_source`] or [`read_import_source_marked`],
/// as an import or its source cleanup starts. A source that reads missing may be a file an
/// interrupted cleanup set aside beside it: a regular file at its set-aside
/// name is renamed back, never replacing anything, and the source is read
/// again. Every caller runs under the source's [`SourceTurns`] turn, so no
/// cleanup of the same path is in flight in this process. Nothing is removed. Reads are added only where the source reads
/// missing: one of the set-aside name, and, when a file was put back, its
/// rename and the source's read again.
fn read_import_source_at_start<T>(path: &Path, read: fn(&Path) -> AppResult<T>) -> AppResult<T> {
    match read(path) {
        Err(error)
            if error.reason()
                == Some(scryer_application::error_reasons::import::FILE_NOT_FOUND) =>
        {
            match Disk::process().put_back_set_aside_source_blocking(path) {
                disk::PutBackAside::PutBack => read(path),
                disk::PutBackAside::Nothing => Err(error),
                // The file an earlier cleanup set aside could not go back to
                // a name something holds again: it waits for an operator.
                disk::PutBackAside::SourceNameTaken { at } => {
                    Err(AppError::ManualReconciliationRefused {
                        message: format!(
                            "import source {} was set aside at {} by an earlier cleanup and could not be put back, because the source's name holds something again; nothing was moved or removed",
                            path.display(),
                            at.display()
                        ),
                        reason:
                            scryer_application::error_reasons::import::DESTINATION_ALIAS_UNKNOWN,
                        facts: vec![kept_path_fact(&at)],
                    })
                }
                // The only copy may be the file at the set-aside name, in
                // the source's folder: the run stops there, and nothing
                // releases that folder until an operator settles it.
                disk::PutBackAside::Failed { at, error: failure } => {
                    tracing::error!(
                        source = %path.display(),
                        at = %at.display(),
                        error = %failure,
                        "an import source left at its set-aside name could not be put back"
                    );
                    Err(AppError::ManualReconciliationRefused {
                        message: format!(
                            "import source {} was set aside at {} by an earlier cleanup and could not be put back: {failure}; nothing was moved or removed",
                            path.display(),
                            at.display()
                        ),
                        reason:
                            scryer_application::error_reasons::import::DESTINATION_ALIAS_UNKNOWN,
                        facts: vec![kept_path_fact(&at)],
                    })
                }
            }
        }
        result => result,
    }
}

/// The fingerprint, and the mark of `path`'s own name, a link not followed,
/// from the disk service's one read of it. Every mark the importer holds a
/// file to comes from here: the source where a placement starts and where its
/// cleanup starts, and the destination once it lands. A link is
/// fingerprinted by the file it reaches, with two more local reads; a share
/// follows no link, so one there is no regular file.
fn read_import_source_marked(path: &Path) -> AppResult<(ImportSourceFingerprint, Mark)> {
    read_marked(path, import_source_path_fault)
}

/// [`read_import_source_marked`] of a file an import placed: a failure says
/// nothing of the source.
fn read_import_destination_marked(path: &Path) -> AppResult<(ImportSourceFingerprint, Mark)> {
    read_marked(path, import_path_fault)
}

/// The one read behind both, with `unread` naming a failure.
// disk-guard: a link's target is fingerprinted with its owner, and a
// failure's own error kind names the import reason; a reading carries neither.
#[allow(clippy::disallowed_methods)]
fn read_marked(
    path: &Path,
    unread: fn(&PathFault, String) -> AppError,
) -> AppResult<(ImportSourceFingerprint, Mark)> {
    let read = Disk::process().read_name_blocking(path).map_err(|fault| {
        unread(
            &fault,
            format!(
                "import path not found or inaccessible: {}: {}",
                path.display(),
                fault.words()
            ),
        )
    })?;
    if read.kind == EntryKind::Symlink && !Disk::process().is_on_network_share(path) {
        let source_link_target = std::fs::read_link(path).map_err(|error| {
            let fault = PathFault::of(error);
            unread(
                &fault,
                format!(
                    "failed to read import symlink target: {}: {}",
                    path.display(),
                    fault.words()
                ),
            )
        })?;
        let resolved_target = resolve_symlink_target(path, &source_link_target);
        let target_meta = std::fs::metadata(&resolved_target).map_err(|error| {
            let fault = PathFault::of(error);
            unread(
                &fault,
                format!(
                    "import symlink target not found or inaccessible: {} -> {}: {}",
                    path.display(),
                    resolved_target.display(),
                    fault.words()
                ),
            )
        })?;
        let fingerprint = ImportSourceFingerprint {
            file: fingerprint_from_metadata(&target_meta)?,
            kind: ImportSourceKind::Symlink {
                source_link_target,
                resolved_target,
            },
        };
        return Ok((fingerprint, read.mark));
    }
    if read.kind != EntryKind::File {
        return Err(AppError::Repository(format!(
            "import path is not a regular file: {}",
            path.display()
        )));
    }
    let fingerprint = ImportSourceFingerprint {
        file: fingerprint_from_read(&read),
        kind: ImportSourceKind::Regular,
    };
    Ok((fingerprint, read.mark))
}

fn fingerprint_from_read(read: &NameRead) -> FileFingerprint {
    FileFingerprint {
        len: read.size,
        modified: read.modified,
        #[cfg(unix)]
        uid: read.owner,
        record: Disk::process().record_of_read(&read.mark),
    }
}

/// The mark of the file at `path` that was read from its open handle as
/// `opened`. On Windows std's metadata has no volume serial or file index, so
/// the disk service reads the name once more and its mark carries them.
fn name_mark_of(path: &Path, opened: Mark) -> Mark {
    #[cfg(windows)]
    if let Ok(mark) = Disk::process().fingerprint_blocking(path) {
        return mark;
    }
    #[cfg(not(windows))]
    let _ = path;
    opened
}

fn fingerprint_from_metadata(metadata: &std::fs::Metadata) -> AppResult<FileFingerprint> {
    if !metadata.is_file() {
        return Err(AppError::Repository(
            "import path is not a regular file".into(),
        ));
    }
    Ok(FileFingerprint {
        len: metadata.len(),
        modified: metadata.modified().ok(),
        #[cfg(unix)]
        uid: Some(metadata.uid()),
        record: Disk::process().record_of(metadata),
    })
}

/// Whether a later read of the source is the version `expected` read, with
/// no second file to hold it to: the same kind and link target, and a file
/// the disk service finds still fits the record it wrote of the first read.
/// File numbers take no part. No probe beyond the read itself.
fn still_the_source(actual: &ImportSourceFingerprint, expected: &ImportSourceFingerprint) -> bool {
    actual.kind == expected.kind
        && match (&actual.file.record, &expected.file.record) {
            (Some(now), Some(record)) => Mark::from_stored(now)
                .is_some_and(|now| Disk::process().read_fits_record(&now, record)),
            _ => false,
        }
}

fn ensure_same_source(path: &Path, expected: &ImportSourceFingerprint) -> AppResult<()> {
    let actual = fingerprint_import_source(path)?;
    if !still_the_source(&actual, expected) {
        return Err(source_changed(path));
    }
    Ok(())
}

fn source_changed(path: &Path) -> AppError {
    AppError::Repository(format!(
        "import source changed during import: {}",
        path.display()
    ))
}

/// [`ensure_same_source`], handing back the mark of the source's name read
/// as [`read_import_source_marked`] reads it: a placement holds the source to
/// that mark by file number, and takes back what it placed only while the
/// source is still that file.
fn same_source_mark(path: &Path, expected: &ImportSourceFingerprint) -> AppResult<Mark> {
    let (actual, mark) = read_import_source_marked(path)?;
    if !still_the_source(&actual, expected) {
        return Err(source_changed(path));
    }
    Ok(mark)
}

/// The source's read once the import placed something from it, after the
/// source is shown to still hold what was placed: its numbers say it is the
/// file read before the placement, or else its content matches at the
/// operator's depth, a copy's source the bytes the copy streamed from it and
/// a hard link's source the file at `dest`. A link holds no data, so its
/// source must still name the target it named. Probes: the source's read;
/// where its numbers do not say, one open of the source (and of `dest` for
/// a hard link), read whole at full depth and sampled otherwise.
fn source_holds_what_landed(
    source: &Path,
    expected: &ImportSourceFingerprint,
    dest: &Path,
    landed: Landed<'_>,
) -> AppResult<ImportSourceFingerprint> {
    let (actual, now) = read_import_source_marked(source)?;
    let (held, witness) = match landed {
        Landed::Copy {
            source: held,
            content,
            ..
        } => (held, content.witness()),
        Landed::HardLink(held, _) => (held, Witness::File(dest.to_path_buf())),
        Landed::Link(_) => {
            return if actual.kind == expected.kind {
                Ok(actual)
            } else {
                Err(source_changed(source))
            };
        }
    };
    let depth = disk_depth(landed.depth());
    match Disk::process().still_holds_read_blocking(source, held, &now, &witness, depth) {
        Holding::Numbered | Holding::Verified => Ok(actual),
        Holding::Differs | Holding::Unsettled(_) => Err(source_changed(source)),
    }
}

/// The disk service's depth for the operator's verification depth.
fn disk_depth(depth: VerificationDepth) -> disk::Depth {
    match depth {
        VerificationDepth::Quick => disk::Depth::Quick,
        VerificationDepth::Full => disk::Depth::Full,
    }
}

/// A hard link that succeeded but whose destination reports a different file
/// identity than its source.
///
/// Filesystems that synthesise inode numbers per path (sshfs and other FUSE
/// mounts, CIFS without `serverino`, mergerfs `inodecalc=path-hash`) report this
/// for a genuine link, so the mismatch proves only that the link cannot be
/// verified. The link is never trusted; the import goes to the copy lane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct HardLinkIdentityMismatch {
    /// The source as it was read before the link, for the log.
    source: String,
    /// The new name as it was read after the link, for the log.
    linked: String,
}

/// What became of an attempt to hard link an import source.
enum ImportLink {
    /// Linked, and the new name proved to be the source at its length.
    Proven,
    /// This destination cannot hold a hard link to the source, and why.
    NotPossible(disk::CannotLink, LinkRefusal),
    /// The link was not made, for a reason that does not say it cannot be.
    Failed(LinkRefusal),
    /// Linked but not proven. The disk service removed the link again.
    Unproven(LinkDoubt),
    /// Linked but not proven, and the new name was already gone when the
    /// disk service went to remove it. Carries the service's words.
    UnprovenGone(String),
    /// Linked but not proven, and another writer's regular file now holds
    /// the name, which the disk service left alone.
    Occupied,
}

/// Why the disk refused a hard link, as its typed parts.
struct LinkRefusal {
    /// The disk service's stable reason code.
    reason: &'static str,
    error_kind: io::ErrorKind,
    os_error_code: Option<i32>,
    /// The disk's own words, for the log.
    words: String,
}

impl LinkRefusal {
    fn report(&self, cause: ImportLinkFallbackCause) -> LinkFallbackReport {
        LinkFallbackReport {
            fallback: ImportLinkFallback {
                cause,
                reason: self.reason.to_string(),
                os_error_code: self.os_error_code,
            },
            error_kind: Some(format!("{:?}", self.error_kind)),
            words: Some(self.words.clone()),
        }
    }
}

/// A hard link the fast lane tried and did not use, carried from the lane,
/// which may run in a worker process with no log of its own, to the import
/// that records it and writes its log line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct LinkFallbackReport {
    fallback: ImportLinkFallback,
    /// The failure's `io::ErrorKind`, for the log line only.
    #[serde(default)]
    error_kind: Option<String>,
    /// The disk's own words for the failure, for the log line only.
    #[serde(default)]
    words: Option<String>,
}

impl LinkFallbackReport {
    /// A link that was not used because it could not be proven.
    fn unverifiable() -> Self {
        Self {
            fallback: ImportLinkFallback {
                cause: ImportLinkFallbackCause::Unverifiable,
                reason: disk::reason::DISK_LINK_UNVERIFIABLE.to_string(),
                os_error_code: None,
            },
            error_kind: None,
            words: None,
        }
    }

    /// Writes the log line for a hard link that was not used before its
    /// import was copied. A link that failed is a warning. A link the disk
    /// refused as not possible here, such as across volumes or on a
    /// filesystem that does not take one, is the volume's nature: an INFO
    /// line with the disk's own error. A link that was not proven is logged
    /// where it is found.
    fn log(&self, source: &Path, dest: &Path) {
        match self.fallback.cause {
            ImportLinkFallbackCause::Failed => {}
            ImportLinkFallbackCause::NotPossible => {
                tracing::info!(
                    source = %source.display(),
                    dest = %dest.display(),
                    reason = %self.fallback.reason,
                    error_kind = %self.error_kind.as_deref().unwrap_or("unknown"),
                    os_error_code = ?self.fallback.os_error_code,
                    error = %self.words.as_deref().unwrap_or(""),
                    "hard link is not possible here; handing import to copy lane"
                );
                return;
            }
            _ => return,
        }
        tracing::warn!(
            source = %source.display(),
            dest = %dest.display(),
            reason = %self.fallback.reason,
            error_kind = %self.error_kind.as_deref().unwrap_or("unknown"),
            os_error_code = ?self.fallback.os_error_code,
            error = %self.words.as_deref().unwrap_or(""),
            "hard link failed; handing import to copy lane"
        );
    }
}

/// `result` with the hard link the fast lane tried and did not use, when the
/// file was copied.
fn with_link_fallback(
    mut result: ImportFileResult,
    report: Option<&LinkFallbackReport>,
) -> ImportFileResult {
    if let Some(report) = report
        && result.placement().is_copy()
    {
        result.link_fallback = Some(report.fallback.clone());
    }
    result
}

/// Why a hard link that was made is not trusted.
enum LinkDoubt {
    Identity(HardLinkIdentityMismatch),
    /// What the new name resolves to has another length or could not be
    /// read.
    Length(PathReading),
}

/// A stored mark in a few words for a log line.
fn mark_label(stored: &str) -> String {
    Mark::from_stored(stored).map_or_else(|| "unread".to_owned(), |mark| mark.label())
}

fn io_other(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::other(error)
}

fn resolve_symlink_target(source: &Path, target: &Path) -> PathBuf {
    if target.is_absolute() {
        target.to_path_buf()
    } else {
        source
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(target)
    }
}

#[cfg(unix)]
fn build_destination_symlink_target(dest: &Path, resolved_target: &Path) -> PathBuf {
    let dest_parent = dest.parent().unwrap_or_else(|| Path::new("/"));
    relative_path_between(dest_parent, resolved_target)
        .filter(|relative| !relative.as_os_str().is_empty())
        .unwrap_or_else(|| resolved_target.to_path_buf())
}

#[cfg(unix)]
fn relative_path_between(from_dir: &Path, to_path: &Path) -> Option<PathBuf> {
    if !from_dir.is_absolute() || !to_path.is_absolute() {
        return None;
    }

    let from_components = from_dir.components().collect::<Vec<_>>();
    let to_components = to_path.components().collect::<Vec<_>>();
    if !matches!(from_components.first(), Some(Component::RootDir))
        || !matches!(to_components.first(), Some(Component::RootDir))
    {
        return None;
    }

    let mut shared_prefix_len = 0;
    while shared_prefix_len < from_components.len()
        && shared_prefix_len < to_components.len()
        && from_components[shared_prefix_len] == to_components[shared_prefix_len]
    {
        shared_prefix_len += 1;
    }

    let mut relative = PathBuf::new();
    for component in &from_components[shared_prefix_len..] {
        if !matches!(component, Component::CurDir) {
            relative.push("..");
        }
    }
    for component in &to_components[shared_prefix_len..] {
        relative.push(component.as_os_str());
    }

    Some(relative)
}

#[derive(Clone, Copy, Debug, Default)]
struct ImportFileOptions {
    #[cfg(test)]
    force_cross_device_move: bool,
    #[cfg(test)]
    force_copy_verification_failure: bool,
    /// Flip a byte in the destination after it is written, before it is
    /// verified. The only way to exercise "a corrupted destination copy is
    /// detected before source removal" without an unreliable disk.
    #[cfg(test)]
    force_destination_corruption: bool,
    /// Make the full-depth read-back report itself unsupported, as a filesystem
    /// that refuses the cache-bypassed re-read would, which lands on the quick floor.
    #[cfg(test)]
    force_read_back_unsupported: bool,
    /// Make the read of the destination name right after a copy took it
    /// fail, as a name that briefly does not read would.
    #[cfg(test)]
    force_destination_read_failure: bool,
    #[cfg(test)]
    force_delete_failure: bool,
    #[cfg(all(test, unix))]
    force_foreign_source_uid: bool,
    #[cfg(all(test, unix))]
    destination_uid_override: Option<u32>,
    /// Make a successful hard link report a different file identity, as a
    /// filesystem that synthesises inode numbers per path does.
    #[cfg(test)]
    force_hard_link_identity_mismatch: bool,
    #[cfg(test)]
    rename_fault: RenameFault,
    #[cfg(test)]
    link_answer: LinkAnswer,
    /// Runs once a copy holds the destination name, before the import reads
    /// the source and the copy again.
    #[cfg(test)]
    after_copy_promoted: Option<fn(&Path, &Path)>,
    /// Runs once a copy is verified, before the import builds its cleanup
    /// guard.
    #[cfg(test)]
    after_copy_verified: Option<fn(&Path, &Path)>,
    /// Runs once a copy's proof is read, before the import acts on it.
    #[cfg(test)]
    after_copy_assessed: Option<fn(&Path, &Path)>,
    /// Runs once a hard link proved, before the source is read again.
    #[cfg(test)]
    after_hard_link: Option<fn(&Path, &Path)>,
}

/// What the disk service is made to answer for an unproven hard link, in
/// place of making one: states a test cannot reach between the link and its
/// proof.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum LinkAnswer {
    #[default]
    Real,
    /// The link did not prove, and something else had already removed it.
    AlreadyGone,
    /// The source was swapped for another file, and the name holds another
    /// writer's regular file, which the service left alone.
    LeftAloneAfterSourceSwap,
    /// The source is unchanged, and the name holds another writer's regular
    /// file, which the service left alone.
    LeftAlone,
    /// The link call fails with this platform error number and makes
    /// nothing, as a filesystem that refuses a link for its own reasons does.
    Fails(i32),
    /// The disk refuses the link as not possible here with this platform
    /// error number, as a filesystem that does not take hard links does.
    NotPossible(i32),
    /// The disk refuses the link because the two paths are on different
    /// volumes, with this platform error number.
    AcrossVolumes(i32),
}

#[cfg(test)]
type ForcedLinkRefusal = (
    Refused,
    String,
    Option<Unproven>,
    (io::ErrorKind, Option<i32>),
);

/// The answer a test made the disk service give, as the refusal's parts.
#[cfg(test)]
fn forced_link_answer(answer: LinkAnswer, source: &Path, dest: &Path) -> Option<ForcedLinkRefusal> {
    let after = match answer {
        LinkAnswer::Real => return None,
        LinkAnswer::Fails(code) => {
            let error = io::Error::from_raw_os_error(code);
            return Some((
                Refused::Failed,
                error.to_string(),
                None,
                (error.kind(), Some(code)),
            ));
        }
        LinkAnswer::NotPossible(code) => {
            let error = io::Error::from_raw_os_error(code);
            return Some((
                Refused::CannotLink(disk::CannotLink::NotSupported),
                error.to_string(),
                None,
                (error.kind(), Some(code)),
            ));
        }
        LinkAnswer::AcrossVolumes(code) => {
            let error = io::Error::from_raw_os_error(code);
            return Some((
                Refused::CannotLink(disk::CannotLink::DifferentVolume),
                error.to_string(),
                None,
                (error.kind(), Some(code)),
            ));
        }
        LinkAnswer::AlreadyGone => LinkAfter::AlreadyGone,
        LinkAnswer::LeftAloneAfterSourceSwap => {
            let swapped = source.with_file_name("swapped-in.mkv");
            std::fs::write(&swapped, b"a different, longer payload").expect("write swap");
            std::fs::rename(&swapped, source).expect("swap the source");
            std::fs::write(dest, b"another writer").expect("write occupant");
            LinkAfter::LeftAlone
        }
        LinkAnswer::LeftAlone => {
            std::fs::write(dest, b"another writer").expect("write occupant");
            LinkAfter::LeftAlone
        }
    };
    let linked = match std::fs::symlink_metadata(dest) {
        Ok(metadata) => Mark::of(&metadata),
        Err(_) => Mark::of(&std::fs::symlink_metadata(source).expect("source")),
    };
    Some((
        Refused::DestinationExists,
        format!("{} is no longer the link made there", dest.display()),
        Some(Unproven {
            doubt: Doubt::OtherFile { linked },
            after,
        }),
        (io::ErrorKind::Other, None),
    ))
}

/// A fault the rename lane is made to hit.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum RenameFault {
    #[default]
    None,
    /// The rename is refused and does not happen.
    Refused,
    /// The rename is refused after another writer filled the reservation.
    RefusedAfterReservationFilled,
    /// The rename happens but reports failure, as a network filesystem can
    /// when its reply is lost and the retried request finds no source.
    ReportedAfterTakingEffect,
    /// The rename happens, then the renamed file is moved aside and the
    /// destination path comes to name an unrelated file before it is checked.
    DestinationReplacedAfterRename,
    DestinationReplacedWithSameSizeAfterRename,
}

#[cfg(test)]
thread_local! {
    static HARD_LINK_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Hard links the source to `dest` and has the disk service prove the new
/// name against its own read of the source, made here and required to still
/// be `seen`, the source as this import last read it: only the service's own
/// read proves a link. A link that does not prove is removed by the service
/// before it answers; one it could not remove is an error, as is a new name
/// that cannot be read or is no regular file. A name the service left alone
/// because another writer's regular file holds it answers as an occupied
/// destination.
///
/// A source whose numbers no longer say it is `seen` is held by content
/// before it is linked: to `gate`, the sample the post-download gate took of
/// it, where there is one, and otherwise to the record of `seen`, its length
/// and modification time. Probes: one read of the source's name; where its
/// numbers moved, one open and the two sampled windows of the source with a
/// gate sample, or one more read of its name without one.
#[cfg_attr(not(test), allow(unused_variables))]
fn hard_link_import_source(
    source: &Path,
    dest: &Path,
    fingerprint: &ImportSourceFingerprint,
    seen: &Mark,
    gate: Option<&ImportContentProof>,
    depth: VerificationDepth,
    options: &ImportFileOptions,
) -> AppResult<ImportLink> {
    #[cfg(test)]
    HARD_LINK_ATTEMPTS.with(|attempts| attempts.set(attempts.get() + 1));
    let read = Disk::process()
        .fingerprint_blocking(source)
        .map_err(|reading| {
            AppError::Repository(format!(
                "cannot read import source {}: {}",
                source.display(),
                reading.absence()
            ))
        })?;
    // A read whose numbers differ from `seen`'s says nothing on its own:
    // nothing is placed yet, so the source need only still hold what the
    // import started from, and the service proves the link against this read.
    let holds = match gate {
        Some(gate) => Disk::process()
            .still_holds_read_blocking(
                source,
                seen,
                &read,
                &Witness::Sampled(disk::ContentSample {
                    size_bytes: gate.size_bytes,
                    sample_bytes: gate.sample_bytes,
                    sample_blake3: gate.sample_blake3.clone(),
                }),
                disk::Depth::Quick,
            )
            .holds(),
        None => {
            seen.numbers_say_one_file(&read)
                || Disk::process().record_of_read(seen).is_some_and(|record| {
                    Disk::process().still_fits_record_blocking(source, &record) == disk::Fit::Fits
                })
        }
    };
    if !holds {
        return Err(source_changed(source));
    }
    let seen = &read;
    #[cfg(test)]
    let forced = Mark::from_stored("unknown-volume").expect("the unknown lane is readable");
    #[cfg(test)]
    let seen = match options.force_hard_link_identity_mismatch {
        true => &forced,
        false => seen,
    };
    #[cfg(test)]
    let forced = forced_link_answer(options.link_answer, source, dest);
    #[cfg(not(test))]
    let forced = None;
    let (refused, words, unproven, (error_kind, os_error_code)) = match forced {
        Some(answer) => answer,
        None => {
            let policy = disk::placement::proven_link();
            // A share follows no link, so the one read that proves the new
            // name has read its length as well.
            let proof = match Disk::process().is_on_network_share(dest) {
                true => LinkProof::Name,
                false => LinkProof::NameAndLength,
            };
            let depth = disk_depth(depth);
            match Disk::process().place_proven_blocking(source, dest, policy, seen, proof, depth) {
                Ok(Placed {
                    done: Done::HardLinked,
                    ..
                }) => return Ok(ImportLink::Proven),
                Ok(_) => {
                    return Err(AppError::Repository(format!(
                        "the link to {} was not made as a hard link",
                        dest.display()
                    )));
                }
                Err(refusal) => {
                    let words = refusal.to_string();
                    let error = (refusal.error_kind(), refusal.raw_os_error());
                    (refusal.refused, words, refusal.unproven, error)
                }
            }
        }
    };
    let unread = |error: io::Error| {
        let said = format!(
            "import path not found or inaccessible: {}: {error}",
            dest.display()
        );
        import_io_error(&error, said)
    };
    let Some(Unproven { doubt, after, .. }) = unproven else {
        let refusal = LinkRefusal {
            reason: refused.reason(),
            error_kind,
            os_error_code,
            words,
        };
        return Ok(match refused {
            Refused::CannotLink(why) => ImportLink::NotPossible(why, refusal),
            _ => ImportLink::Failed(refusal),
        });
    };
    match (doubt, after) {
        // The read that failed names the reason, whatever became of the name.
        (Doubt::Unread(error), _) => Err(unread(error.into())),
        (_, LinkAfter::NotRemoved) => Err(link_not_removed(dest, &words)),
        (_, LinkAfter::AlreadyGone) => Ok(ImportLink::UnprovenGone(words)),
        (Doubt::OtherFile { linked }, _) if linked.kind() != Some(EntryKind::File) => {
            // A source swapped for something else before the link call is a
            // source that changed. The name is left as it is either way.
            ensure_same_source(source, fingerprint)?;
            Err(AppError::Repository(format!(
                "import path is not a regular file: {}",
                dest.display()
            )))
        }
        // Another regular file took the name after the link was made, and
        // the service left it alone. The name is occupied, and answers as an
        // occupied name does here; nothing is copied over it.
        // So is a name whose content is not the source's where only the
        // content could prove the link: the service leaves it alone.
        (Doubt::OtherFile { .. }, LinkAfter::LeftAlone) | (Doubt::OtherContent { .. }, _) => {
            ensure_same_source(source, fingerprint)?;
            Ok(ImportLink::Occupied)
        }
        (Doubt::OtherFile { linked }, _) => Ok(ImportLink::Unproven(LinkDoubt::Identity(
            HardLinkIdentityMismatch {
                source: seen.to_stored(),
                linked: linked.to_stored(),
            },
        ))),
        (Doubt::OtherLength(resolved), _) => Ok(ImportLink::Unproven(LinkDoubt::Length(resolved))),
    }
}

/// An unproven link the disk service did not remove, as an import says it.
fn link_not_removed(dest: &Path, words: &str) -> AppError {
    AppError::Repository(format!(
        "failed to remove partial hardlink destination {} before copy: {words}",
        dest.display()
    ))
}

/// Renames over the empty reservation the rename lane made at `dest`.
fn rename_into_reservation(source: &Path, dest: &Path) -> io::Result<()> {
    Disk::process().move_replacing_blocking(source, dest)?;
    Ok(())
}

#[cfg(test)]
fn rename_over_reservation(
    source: &Path,
    dest: &Path,
    options: &ImportFileOptions,
) -> io::Result<()> {
    let refused = || io::Error::new(io::ErrorKind::CrossesDevices, "forced rename failure");
    match options.rename_fault {
        RenameFault::Refused => Err(refused()),
        RenameFault::RefusedAfterReservationFilled => {
            std::fs::write(dest, b"another writer")?;
            Err(refused())
        }
        RenameFault::ReportedAfterTakingEffect => {
            std::fs::rename(source, dest)?;
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                "forced failure reported for a rename that took effect",
            ))
        }
        RenameFault::DestinationReplacedAfterRename => {
            std::fs::rename(source, dest)?;
            std::fs::rename(dest, dest.with_extension("moved-aside"))?;
            std::fs::write(dest, b"unrelated file")
        }
        RenameFault::DestinationReplacedWithSameSizeAfterRename => {
            let size = std::fs::metadata(source)?.len() as usize;
            std::fs::rename(source, dest)?;
            std::fs::rename(dest, dest.with_extension("moved-aside"))?;
            std::fs::write(dest, vec![b'x'; size])
        }
        RenameFault::None => rename_into_reservation(source, dest),
    }
}

#[cfg(not(test))]
fn rename_over_reservation(source: &Path, dest: &Path, _: &ImportFileOptions) -> io::Result<()> {
    rename_into_reservation(source, dest)
}

/// Whether a move takes the cross-device copy path: set per call by the
/// crate's own tests, or process-wide by `test_support::force_copies`.
fn force_cross_device_move(_options: &ImportFileOptions) -> bool {
    #[cfg(test)]
    return copies_forced_process_wide() || _options.force_cross_device_move;
    #[cfg(not(test))]
    copies_forced_process_wide()
}

#[cfg(feature = "test-support")]
fn copies_forced_process_wide() -> bool {
    test_support::copies_forced()
}

#[cfg(not(feature = "test-support"))]
fn copies_forced_process_wide() -> bool {
    false
}

#[cfg(test)]
fn force_copy_verification_failure(options: &ImportFileOptions) -> bool {
    options.force_copy_verification_failure
}

/// The copier the copy path proves with. Tests substitute a read-back opener to
/// reach the quick floor; production always uses the real one.
#[cfg(test)]
fn verified_copier_for(options: &ImportFileOptions) -> Disk {
    if options.force_read_back_unsupported {
        return Disk::process().with_read_back_opener(Arc::new(|_: &Path| {
            scryer_application::location::verify::ReadBackHandle::Unsupported(
                "forced unsupported read-back".to_string(),
            )
        }));
    }
    Disk::process()
}

#[cfg(not(test))]
fn verified_copier_for(_: &ImportFileOptions) -> Disk {
    Disk::process()
}

/// Corrupt the destination between write and verification.
#[cfg(test)]
fn force_destination_corruption(options: &ImportFileOptions, dest: &Path) {
    if !options.force_destination_corruption {
        return;
    }
    let mut bytes = std::fs::read(dest).expect("read destination to corrupt");
    let last = bytes.last_mut().expect("destination has bytes to corrupt");
    *last ^= 0xff;
    std::fs::write(dest, bytes).expect("write corrupted destination");
}

#[cfg(not(test))]
fn force_destination_corruption(_: &ImportFileOptions, _: &Path) {}

#[cfg(not(test))]
fn force_copy_verification_failure(_: &ImportFileOptions) -> bool {
    false
}

#[cfg(test)]
fn force_delete_failure(options: &ImportFileOptions) -> bool {
    options.force_delete_failure
}

#[cfg(not(test))]
fn force_delete_failure(_: &ImportFileOptions) -> bool {
    false
}

#[cfg(all(test, unix))]
fn force_foreign_source_uid(options: &ImportFileOptions) -> bool {
    options.force_foreign_source_uid
}

#[cfg(all(not(test), unix))]
fn force_foreign_source_uid(_: &ImportFileOptions) -> bool {
    false
}

#[cfg(unix)]
fn effective_uid() -> u32 {
    unsafe { libc::geteuid() as u32 }
}

/// Whether the source belongs to the user Scryer runs as. A file on a network
/// share has no local owner, and the server decides what this account may do
/// with it; an owner that is unknown anywhere else does not match.
#[cfg(all(unix, not(target_os = "android")))]
fn source_uid_matches_scryer(
    source: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    options: &ImportFileOptions,
) -> bool {
    !force_foreign_source_uid(options)
        && match source_fingerprint.file.uid {
            Some(uid) => uid == effective_uid(),
            None => Disk::process().is_on_network_share(source),
        }
}

/// Android gives every app its own uid and shows a file on shared storage
/// under the uid of the app whose folder holds it, so a download client's
/// file never carries Scryer's. The system grants access there, not the owner.
#[cfg(target_os = "android")]
fn source_uid_matches_scryer(
    _: &Path,
    _: &ImportSourceFingerprint,
    options: &ImportFileOptions,
) -> bool {
    !force_foreign_source_uid(options)
}

#[cfg(not(unix))]
fn source_uid_matches_scryer(
    _source: &Path,
    _source_fingerprint: &ImportSourceFingerprint,
    _options: &ImportFileOptions,
) -> bool {
    true
}

#[cfg(unix)]
// disk-guard: the owning uid is not part of a reading.
#[allow(clippy::disallowed_methods)]
fn log_imported_destination_ownership(path: &Path, _options: &ImportFileOptions) {
    // A share's files have no local owner to compare.
    if Disk::process().is_on_network_share(path) {
        return;
    }
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            tracing::debug!(dest = %path.display(), %error, "could not inspect import destination ownership for diagnostics");
            return;
        }
    };
    let destination_uid = metadata.uid();
    #[cfg(test)]
    let destination_uid = _options.destination_uid_override.unwrap_or(destination_uid);
    let process_uid = effective_uid();
    if destination_uid != process_uid {
        tracing::debug!(
            dest = %path.display(),
            destination_uid,
            process_uid,
            "import destination ownership differs from process uid; ownership is diagnostic only"
        );
    }
}

#[cfg(not(unix))]
fn log_imported_destination_ownership(_path: &Path, _options: &ImportFileOptions) {}

#[cfg(unix)]
fn parse_chmod_mask(mask: &str) -> io::Result<u32> {
    if !(mask.len() == 3 || mask.len() == 4)
        || !mask.bytes().all(|byte| (b'0'..=b'7').contains(&byte))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid chmod mask '{mask}'"),
        ));
    }
    u32::from_str_radix(mask, 8).map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
}

#[cfg(unix)]
fn chmod_target_mode(current_mode: u32, mask: &str, parsed_mask: u32) -> u32 {
    if mask.len() < 4 {
        (current_mode & !0o777) | parsed_mask
    } else {
        parsed_mask
    }
}

#[cfg(unix)]
// disk-guard: the owner has no verb that sets an operator-chosen mode.
#[allow(clippy::disallowed_methods)]
fn apply_chmod(path: &Path, mask: &str) -> io::Result<()> {
    let metadata = std::fs::metadata(path)?;
    let parsed_mask = parse_chmod_mask(mask)?;
    let target_mode = chmod_target_mode(metadata.permissions().mode(), mask, parsed_mask);
    let mut permissions = metadata.permissions();
    permissions.set_mode(target_mode);
    std::fs::set_permissions(path, permissions)
}

#[cfg(unix)]
fn file_chmod_mask(permissions: &ImportFilePermissions) -> Option<String> {
    if !permissions.set_permissions_linux {
        return None;
    }
    if let Some(mask) = permissions.file_chmod.as_ref() {
        return Some(mask.clone());
    }
    let folder_mask = permissions.folder_chmod.as_ref()?;
    let parsed = parse_chmod_mask(folder_mask).ok()?;
    Some(format!("{:o}", parsed & !0o111))
}

#[cfg(unix)]
fn file_permission_metadata_changes(permissions: &ImportFilePermissions) -> bool {
    permissions.set_permissions_linux
        && (permissions.chown_group.is_some() || file_chmod_mask(permissions).is_some())
}

#[cfg(not(unix))]
fn file_permission_metadata_changes(_permissions: &ImportFilePermissions) -> bool {
    false
}

#[cfg(unix)]
fn resolve_group_id(group: &str) -> io::Result<libc::gid_t> {
    if group.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "group cannot be empty",
        ));
    }

    if group.bytes().all(|byte| byte.is_ascii_digit()) {
        let parsed = group
            .parse::<u32>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        return Ok(parsed as libc::gid_t);
    }

    let group_name = CString::new(group)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "group contains NUL byte"))?;
    let mut group_record = unsafe { std::mem::zeroed::<libc::group>() };
    let mut result = std::ptr::null_mut();
    let mut buffer_len = unsafe { libc::sysconf(libc::_SC_GETGR_R_SIZE_MAX) };
    if buffer_len < 1024 {
        buffer_len = 16 * 1024;
    }
    let mut buffer = vec![0u8; buffer_len as usize];

    loop {
        let status = unsafe {
            libc::getgrnam_r(
                group_name.as_ptr(),
                &mut group_record,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut result,
            )
        };
        if status == 0 {
            if result.is_null() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("unknown group '{group}'"),
                ));
            }
            return Ok(group_record.gr_gid);
        }
        if status == libc::ERANGE {
            buffer.resize(buffer.len().saturating_mul(2), 0);
            continue;
        }
        return Err(io::Error::from_raw_os_error(status));
    }
}

#[cfg(unix)]
// disk-guard: the owner has no verb that changes a file's group.
#[allow(clippy::disallowed_methods)]
fn apply_group(path: &Path, group: &str) -> io::Result<()> {
    let gid = resolve_group_id(group)?;
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains NUL byte"))?;
    let result = unsafe { libc::chown(c_path.as_ptr(), libc::uid_t::MAX, gid) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
pub fn apply_file_permissions_best_effort(path: &Path, permissions: &ImportFilePermissions) {
    // A network share has no local owner, group or mode to set.
    if !permissions.set_permissions_linux || Disk::process().is_on_network_share(path) {
        return;
    }
    if let Some(group) = permissions.chown_group.as_deref()
        && let Err(error) = apply_group(path, group)
    {
        tracing::warn!(
            path = %path.display(),
            group,
            error = %error,
            "unable to apply imported file group"
        );
    }
    if let Some(mask) = file_chmod_mask(permissions)
        && let Err(error) = apply_chmod(path, &mask)
    {
        tracing::warn!(
            path = %path.display(),
            mask,
            error = %error,
            "unable to apply imported file permissions"
        );
    }
}

#[cfg(not(unix))]
pub fn apply_file_permissions_best_effort(_path: &Path, _permissions: &ImportFilePermissions) {}

#[cfg(unix)]
pub fn apply_directory_permissions_best_effort(path: &Path, permissions: &ImportFilePermissions) {
    // A network share has no local owner, group or mode to set.
    if !permissions.set_permissions_linux || Disk::process().is_on_network_share(path) {
        return;
    }
    if let Some(group) = permissions.chown_group.as_deref()
        && let Err(error) = apply_group(path, group)
    {
        tracing::warn!(
            path = %path.display(),
            group,
            error = %error,
            "unable to apply imported folder group"
        );
    }
    if let Some(mask) = permissions.folder_chmod.as_deref()
        && let Err(error) = apply_chmod(path, mask)
    {
        tracing::warn!(
            path = %path.display(),
            mask,
            error = %error,
            "unable to apply imported folder permissions"
        );
    }
}

#[cfg(not(unix))]
pub fn apply_directory_permissions_best_effort(_path: &Path, _permissions: &ImportFilePermissions) {
}

pub fn missing_destination_dirs(parent: &Path) -> Vec<PathBuf> {
    let disk = Disk::process();
    let mut missing = Vec::new();
    let mut current = Some(parent);
    while let Some(path) = current {
        if path.as_os_str().is_empty() || disk.follow_blocking(path).exists() == Some(true) {
            break;
        }
        missing.push(path.to_path_buf());
        current = path.parent();
    }
    missing.reverse();
    missing
}

/// [`missing_destination_dirs`] for a caller on the runtime: the same look
/// at each folder, each one a bounded read off the runtime. A look that does
/// not answer leaves the list empty, so no folder gets permissions on a
/// guess.
pub async fn missing_destination_dirs_off_runtime(parent: &Path) -> Vec<PathBuf> {
    let disk = Disk::process();
    let mut missing = Vec::new();
    let mut current = Some(parent);
    while let Some(path) = current {
        if path.as_os_str().is_empty() {
            break;
        }
        let reading = disk.follow(path).await;
        if reading.exists() == Some(true) {
            break;
        }
        if matches!(
            reading.unreachable_cause(),
            Some(disk::reason::DISK_TIMED_OUT | disk::reason::DISK_PATH_UNREACHABLE)
        ) {
            tracing::warn!(
                parent = %parent.display(),
                folder = %path.display(),
                state = reading.describe_absence(),
                "could not tell which folders this creates; none gets the configured permissions"
            );
            return Vec::new();
        }
        missing.push(path.to_path_buf());
        current = path.parent();
    }
    missing.reverse();
    missing
}

/// An approved destination folder as it crosses to the import worker: its
/// two paths and the disk service's own text for how the folder read.
mod approved_folder_wire {
    use super::disk::ApprovedFolder;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::path::PathBuf;

    #[derive(Serialize, Deserialize)]
    struct Wire {
        path: PathBuf,
        resolved: PathBuf,
        read: String,
    }

    pub(super) fn serialize<S: Serializer>(
        approved: &ApprovedFolder,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        Wire {
            path: approved.path().to_path_buf(),
            resolved: approved.resolved().to_path_buf(),
            read: approved.to_stored(),
        }
        .serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<ApprovedFolder, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        ApprovedFolder::from_stored(wire.path, wire.resolved, &wire.read)
            .ok_or_else(|| serde::de::Error::custom("unreadable approved destination folder"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ImportDestinationGuard {
    requested_path: PathBuf,
    /// The destination folder as the disk service approved it. Only the
    /// disk service reads it back.
    #[serde(with = "approved_folder_wire")]
    approved_parent: disk::ApprovedFolder,
    /// The folders above the destination that were missing when this import
    /// created its parent, outermost first. A placement that fails removes
    /// those still empty; see [`prune_created_dirs`].
    #[serde(default)]
    created_dirs: Vec<PathBuf>,
}

/// After a placement failed, removes the folders it created for its
/// destination, innermost first, each only while it is empty, and stops at
/// the first that is not removed: a folder holding anything, a taken-back
/// copy that was kept included, stays with every folder above it. A folder
/// another import made in the meantime is the same empty folder, and one it
/// has put a file in is not empty. Probes: one removal attempt for each
/// folder tried, at most one for each created; nothing on success.
fn prune_created_dirs(created: &[PathBuf]) {
    for dir in created.iter().rev() {
        match Disk::process().remove_blocking(dir, Remove::EmptyDir) {
            Ok(_) => tracing::debug!(
                folder = %dir.display(),
                "removed an empty folder a failed import created"
            ),
            Err(_) => break,
        }
    }
}

/// `placed`, after the folders a failed placement created for its
/// destination were pruned.
fn pruned_on_failure<T>(created: &[PathBuf], placed: AppResult<T>) -> AppResult<T> {
    if placed.is_err() {
        prune_created_dirs(created);
    }
    placed
}

fn destination_parent_for_guard(dest: &Path) -> &Path {
    dest.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn prepare_import_destination(
    source: &Path,
    dest: &Path,
    permissions: &ImportFilePermissions,
) -> AppResult<(ImportSourceFingerprint, u64, ImportDestinationGuard)> {
    // The mark is not kept, so the read that makes none is enough: the
    // placement reads the source's mark again where it copies or links.
    prepare_destination_reading(source, dest, permissions, |path| {
        fingerprint_import_source(path).map(|fingerprint| (fingerprint, ()))
    })
    .map(|(fingerprint, _, size, guard)| (fingerprint, size, guard))
}

/// [`prepare_import_destination`], handing back the mark of the source's
/// name from the read that fingerprinted it.
fn prepare_marked_import_destination(
    source: &Path,
    dest: &Path,
    permissions: &ImportFilePermissions,
) -> AppResult<(ImportSourceFingerprint, Mark, u64, ImportDestinationGuard)> {
    prepare_destination_reading(source, dest, permissions, read_import_source_marked)
}

fn prepare_destination_reading<M>(
    source: &Path,
    dest: &Path,
    permissions: &ImportFilePermissions,
    read: fn(&Path) -> AppResult<(ImportSourceFingerprint, M)>,
) -> AppResult<(ImportSourceFingerprint, M, u64, ImportDestinationGuard)> {
    let (source_fingerprint, source_mark) = read_import_source_at_start(source, read)?;
    let size = source_fingerprint.file.len;
    if size == 0 {
        return Err(AppError::Repository(format!(
            "import source is zero bytes: {}",
            source.display()
        )));
    }

    let parent = destination_parent_for_guard(dest);
    let disk = Disk::process();
    // On a share each look at the folder is a round trip: a folder that is
    // there is approved by the one read, and nothing is created or set. Any
    // other answer takes the steps below, which say what is wrong.
    if disk.is_on_network_share(parent)
        && let Ok(approved_parent) = disk.approve_folder_blocking(parent)
    {
        let destination_guard = ImportDestinationGuard {
            requested_path: dest.to_path_buf(),
            approved_parent,
            created_dirs: Vec::new(),
        };
        return Ok((source_fingerprint, source_mark, size, destination_guard));
    }
    let missing_dirs = missing_destination_dirs(parent);
    let created = disk.create_dir_blocking(parent, Parents::Create);
    created.map_err(|error| {
        let message = format!("failed to create destination directory: {error}");
        // A title folder still a link stays so until a scan converts it,
        // and keeps its own reason so the import waits for that.
        if error.reason() == disk::reason::DISK_LINK_NOT_FOLLOWED {
            return AppError::RepositoryFailed {
                message,
                reason: disk::reason::DISK_LINK_NOT_FOLLOWED,
            };
        }
        import_io_error(&io::Error::from(error), message)
    })?;
    let approved = disk.approve_folder_blocking(parent);
    let approved_parent = approved.map_err(io::Error::from).map_err(|e| {
        import_io_error(
            &e,
            format!(
                "failed to inspect destination directory {}: {}",
                parent.display(),
                e
            ),
        )
    })?;
    let destination_guard = ImportDestinationGuard {
        requested_path: dest.to_path_buf(),
        approved_parent,
        created_dirs: missing_dirs.clone(),
    };

    for dir in &missing_dirs {
        apply_directory_permissions_best_effort(dir, permissions);
    }
    validate_import_destination_parent(&destination_guard, dest)?;

    Ok((source_fingerprint, source_mark, size, destination_guard))
}

/// What the destination folder's own numbers say after it was approved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParentIdentity {
    /// The folder reports the device and file numbers it was approved with.
    Same,
    /// The folder's path still resolves to the approved place, but it
    /// reports other numbers. A union or FUSE mount (an Unraid user share,
    /// mergerfs, sshfs) renumbers a folder while an import copies into it,
    /// so the numbers alone do not say the folder was replaced. Before a
    /// placement the path is what the import was asked to write to; after
    /// one, the placed file is proven through the path instead.
    Renumbered,
}

/// Holds the destination folder to what was approved: its path must still
/// resolve to the same place. Whether its own numbers moved is handed back
/// for the caller that has placed something to prove it through the path.
///
/// A share follows no link, so a path on one is its own place and is not read
/// again: a folder that is gone refuses the placement itself, and every
/// placement there proves its file through the path.
fn validate_import_destination_parent(
    guard: &ImportDestinationGuard,
    returned_dest: &Path,
) -> AppResult<ParentIdentity> {
    if returned_dest != guard.requested_path {
        return Err(AppError::Repository(format!(
            "import destination changed during placement: expected {} got {}",
            guard.requested_path.display(),
            returned_dest.display()
        )));
    }

    let parent = guard.approved_parent.path();
    if Disk::process().is_on_network_share(parent) {
        return Ok(ParentIdentity::Same);
    }
    let standing = Disk::process().approved_folder_standing_blocking(&guard.approved_parent);
    let standing = standing.map_err(io::Error::from).map_err(|e| {
        import_io_error(
            &e,
            format!(
                "failed to re-check destination directory {}: {}",
                parent.display(),
                e
            ),
        )
    })?;
    match standing {
        disk::FolderStanding::Same => Ok(ParentIdentity::Same),
        disk::FolderStanding::Renumbered => Ok(ParentIdentity::Renumbered),
        disk::FolderStanding::Elsewhere { resolved } => Err(AppError::RepositoryFailed {
            message: format!(
                "import destination parent changed during placement: {} resolved to {} before import and {} after import",
                parent.display(),
                guard.approved_parent.resolved().display(),
                resolved.display()
            ),
            reason: scryer_application::error_reasons::import::DESTINATION_PARENT_CHANGED,
        }),
    }
}

fn destination_parent_changed(guard: &ImportDestinationGuard) -> AppError {
    AppError::RepositoryFailed {
        message: format!(
            "import destination parent changed during placement: {}",
            guard.approved_parent.path().display()
        ),
        reason: scryer_application::error_reasons::import::DESTINATION_PARENT_CHANGED,
    }
}

fn ensure_import_destination_absent(dest: &Path) -> AppResult<()> {
    let reading = Disk::process().uncached_blocking(dest);
    match reading.exists() {
        Some(false) => Ok(()),
        Some(true) => Err(import_destination_occupied(dest)),
        None => Err(AppError::Repository(format!(
            "failed to inspect import destination {} before copy: {}",
            dest.display(),
            reading.describe_absence()
        ))),
    }
}

/// Something other than this import holds the destination name, so nothing
/// is copied to it.
fn import_destination_occupied(dest: &Path) -> AppError {
    AppError::RepositoryFailed {
        message: format!(
            "import destination appeared before copy execution: {}",
            dest.display()
        ),
        reason: scryer_application::error_reasons::import::DESTINATION_OCCUPIED,
    }
}

/// The existing destination is the source's own entry: removing the source
/// would remove the only copy, so nothing is removed. A deferred cleanup with
/// the download's identity finishes on it and keeps the download's data;
/// anywhere else it waits for manual reconciliation.
fn import_destination_is_source(source: &Path, dest: &Path) -> AppError {
    AppError::ManualReconciliationRefused {
        message: format!(
            "import destination {} is the source {} itself, so a move would remove the only copy; nothing was removed",
            dest.display(),
            source.display()
        ),
        reason: scryer_application::error_reasons::import::DESTINATION_IS_SOURCE,
        facts: Vec::new(),
    }
}

/// Whether the existing destination is the source's own entry could not be
/// told; `why` says which read or rename failed.
fn import_destination_alias_unknown(source: &Path, dest: &Path, why: &str) -> AppError {
    AppError::RepositoryFailed {
        message: format!(
            "could not tell whether import destination {} names the source {} itself: {why}; nothing was removed",
            dest.display(),
            source.display()
        ),
        reason: scryer_application::error_reasons::import::DESTINATION_ALIAS_UNKNOWN,
    }
}

/// A source set aside to tell whether the destination names it could not be
/// put back: it is not at its own name, so it waits for an operator instead
/// of a retry. `why` says what happened; `at`, the set-aside name, also
/// travels as [`KEPT_PATH_FACT`](scryer_application::error_reasons::import::KEPT_PATH_FACT).
fn import_source_left_aside(source: &Path, dest: &Path, at: &Path, why: &str) -> AppError {
    AppError::ManualReconciliationRefused {
        message: format!(
            "import source {} was set aside at {} while telling whether import destination {} names it: {why}; nothing was removed",
            source.display(),
            at.display(),
            dest.display()
        ),
        reason: scryer_application::error_reasons::import::DESTINATION_ALIAS_UNKNOWN,
        facts: vec![kept_path_fact(at)],
    }
}

/// Where the import left a file for the operator, as its own fact.
fn kept_path_fact(at: &Path) -> RefusalFact {
    RefusalFact {
        key: scryer_application::error_reasons::import::KEPT_PATH_FACT,
        value: RefusalFactValue::Text(at.display().to_string()),
    }
}

fn validate_import_destination_file(guard: &ImportDestinationGuard) -> AppResult<()> {
    let read = Disk::process()
        .read_name_blocking(&guard.requested_path)
        .map_err(|fault| {
            import_path_fault(
                &fault,
                format!(
                    "failed to inspect imported destination {}: {}",
                    guard.requested_path.display(),
                    fault.words()
                ),
            )
        })?;
    if !matches!(read.kind, EntryKind::File | EntryKind::Symlink) {
        return Err(AppError::Repository(format!(
            "import destination is not a file or symlink: {}",
            guard.requested_path.display()
        )));
    }

    Ok(())
}

#[cfg(test)]
fn validate_import_destination_guard(
    guard: &ImportDestinationGuard,
    returned_dest: &Path,
) -> AppResult<()> {
    if validate_import_destination_parent(guard, returned_dest)? == ParentIdentity::Renumbered {
        return Err(destination_parent_changed(guard));
    }
    validate_import_destination_file(guard)
}

fn validate_import_destination_guard_after_placement(
    guard: &ImportDestinationGuard,
    source: &Path,
    returned_dest: &Path,
    landed: Landed<'_>,
) -> AppResult<()> {
    #[cfg(feature = "test-support")]
    test_support::after_placement(returned_dest);
    if validate_import_destination_parent(guard, returned_dest)? == ParentIdentity::Renumbered {
        // Nothing is taken back here: when the name does not hold what was
        // placed, the placed file is wherever the folder went, and what the
        // name holds now is not this import's.
        // The name, read through its path, is held to what was placed there
        // by the disk service: its numbers, or else its content at the
        // operator's depth. A placement that kept no mark holds nothing.
        let holds = landed.mark().is_some_and(|placed| {
            Disk::process()
                .still_holds_blocking(
                    returned_dest,
                    placed,
                    &landed.dest_witness(source),
                    disk_depth(landed.depth()),
                )
                .holds()
        });
        if !holds {
            return Err(destination_parent_changed(guard));
        }
        tracing::info!(
            parent = %guard.approved_parent.path().display(),
            dest = %returned_dest.display(),
            "the destination folder reports other device or file numbers than before the import; the placed file was proven through its path"
        );
    }
    // On a share the read that proved the link or the copy has just found the
    // regular file at this name; another would only be one more round trip.
    if Disk::process().is_on_network_share(returned_dest) {
        return Ok(());
    }
    validate_import_destination_file(guard)
        .map_err(|error| took_back(error, source, returned_dest, landed))
}

/// Seams for other crates' tests.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod test_support {
    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    type Hook = Box<dyn Fn(&Path) + Send + Sync>;
    static AFTER_PLACEMENT: Mutex<Option<Hook>> = Mutex::new(None);
    static FORCE_COPY: AtomicBool = AtomicBool::new(false);

    /// Places every import by copy, as across volumes, instead of linking.
    pub fn force_copies() {
        FORCE_COPY.store(true, Ordering::Relaxed);
    }

    pub(super) fn copies_forced() -> bool {
        FORCE_COPY.load(Ordering::Relaxed)
    }

    /// Runs `hook` with the destination of every placement, after the file
    /// is placed and before the destination is checked, as a mount that
    /// renumbers a folder while a copy runs into it would act.
    pub fn on_placement(hook: impl Fn(&Path) + Send + Sync + 'static) {
        *AFTER_PLACEMENT.lock().unwrap() = Some(Box::new(hook));
    }

    pub(super) fn after_placement(dest: &Path) {
        if let Some(hook) = AFTER_PLACEMENT.lock().unwrap().as_ref() {
            hook(dest);
        }
    }
}

// disk-guard: a failure's own error kind names the import reason, which the
// owner's link and reading verbs do not keep for a link it cannot make.
#[allow(clippy::disallowed_methods)]
fn import_symlink_source(
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    size: u64,
) -> AppResult<Mark> {
    #[cfg(not(unix))]
    {
        let _ = dest;
        let _ = source_fingerprint;
        let _ = size;
        Err(AppError::Repository(format!(
            "import path is a symlink, but symlink imports are not supported on this platform: {}",
            source.display()
        )))
    }

    #[cfg(unix)]
    {
        let ImportSourceKind::Symlink {
            resolved_target, ..
        } = &source_fingerprint.kind
        else {
            unreachable!("import_symlink_source called for non-symlink source");
        };
        if Disk::process().is_on_network_share(dest) {
            return Err(AppError::RepositoryFailed {
                message: format!(
                    "import path is a symlink, and no symlink can be made on a network share: {} -> {}",
                    source.display(),
                    dest.display()
                ),
                reason: scryer_application::error_reasons::import::IO_FAILED,
            });
        }
        let symlink_target = build_destination_symlink_target(dest, resolved_target);
        symlink(&symlink_target, dest).map_err(|e| {
            import_io_error(
                &e,
                format!(
                    "failed to create symlink import {} -> {}: {}",
                    dest.display(),
                    symlink_target.display(),
                    e
                ),
            )
        })?;
        let dest_meta = std::fs::symlink_metadata(dest).map_err(|e| {
            import_io_error(
                &e,
                format!(
                    "failed to inspect imported symlink {}: {}",
                    dest.display(),
                    e
                ),
            )
        })?;
        if !dest_meta.file_type().is_symlink() {
            // Something other than the link this import made holds the name;
            // it is not this import's to remove.
            return Err(AppError::Repository(format!(
                "import destination is not a symlink: {}",
                dest.display()
            )));
        }
        // The link this import made, from the read just taken.
        let made = Mark::of(&dest_meta);
        ensure_same_source(source, source_fingerprint)?;
        let dest_target_meta = std::fs::metadata(dest).map_err(|e| {
            took_back(
                AppError::Repository(format!(
                    "imported symlink target is unavailable: {}: {}",
                    dest.display(),
                    e
                )),
                source,
                dest,
                Landed::Link(&made),
            )
        })?;
        if dest_target_meta.len() != size {
            return Err(took_back(
                AppError::Repository(format!(
                    "symlink import size mismatch: source={} dest={}",
                    size,
                    dest_target_meta.len()
                )),
                source,
                dest,
                Landed::Link(&made),
            ));
        }

        Ok(made)
    }
}

/// Removes a file whose presence this import has just proved, where a file
/// already gone is a failure as well: something else changed the path.
fn remove_placed_file(path: &Path) -> io::Result<()> {
    match Disk::process().remove_blocking(path, Remove::File)? {
        Removal::Removed => Ok(()),
        Removal::AlreadyAbsent => Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{} is already gone", path.display()),
        )),
    }
}

fn report_import_transfer_progress(
    progress: Option<&ImportFileTransferProgressSender>,
    phase: ImportTransferPhase,
    bytes: u64,
    total_bytes: u64,
) {
    if let Some(progress) = progress {
        let _ = progress.send(ImportFileTransferProgress {
            phase,
            bytes,
            total_bytes,
        });
    }
}

/// A staged copy the disk service refused, as an import reports it. A source
/// whose name no longer reads as the file is read once more, the import's own
/// way against `fingerprint`, for what it is now.
fn import_copy_refusal(
    source: &Path,
    dest: &Path,
    temp_dest: &Path,
    fingerprint: &ImportSourceFingerprint,
    refusal: StagedCopyRefusal,
) -> AppError {
    let changed = || {
        let now = ensure_same_source(source, fingerprint);
        io_other(now.err().unwrap_or_else(|| {
            AppError::Repository(format!(
                "import source changed during import: {}",
                source.display()
            ))
        }))
    };
    let (source, dest) = (source.display(), dest.display());
    let attempts = refusal.attempts;
    let unread = |error: io::Error| {
        let said = format!("import path not found or inaccessible: {source}: {error}");
        io_other(import_io_error(&error, said))
    };
    let (stage, error) = match (refusal.step, refusal.cause) {
        (_, StagedCause::Cancelled) => {
            return AppError::canceled(format!(
                "filesystem copy was cancelled: {source} -> {dest}"
            ));
        }
        (StagedStep::ClearStaged, StagedCause::Io(error)) => {
            return import_io_error(
                &error,
                format!(
                    "import copy failed before attempt {attempts}: {source} -> {dest}: cleanup of temporary destination {} failed: {error}",
                    temp_dest.display()
                ),
            );
        }
        (StagedStep::SourceBefore, StagedCause::Io(error)) => ("source preflight", unread(error)),
        (StagedStep::SourceBefore, _) => ("source preflight", changed()),
        (StagedStep::SourceAfter, StagedCause::Io(error)) => ("source verification", unread(error)),
        (StagedStep::SourceAfter, _) => ("source verification", changed()),
        (StagedStep::SourceHandle, StagedCause::Io(error)) => ("source metadata", error),
        (_, StagedCause::SourceChanged) => (
            "source validation",
            io_other("import source changed before copy"),
        ),
        (_, StagedCause::SourceNotAFile) => (
            "source validation",
            io_other(AppError::Repository(
                "import path is not a regular file".into(),
            )),
        ),
        (StagedStep::OpenSource, StagedCause::Io(error)) => ("source open", error),
        (StagedStep::OpenStaged, StagedCause::Io(error)) => ("temp create", error),
        (StagedStep::Flush, StagedCause::Io(error)) => ("flush", error),
        (StagedStep::Sync, StagedCause::Io(error)) => ("sync", error),
        (StagedStep::Promote, StagedCause::Io(error)) => ("final rename", error),
        (StagedStep::Transfer, StagedCause::Io(error)) => ("copy", error),
    };
    import_io_error(
        &error,
        format!(
            "import copy failed after {attempts} attempt(s): {source} -> {dest}: {stage}: {error}"
        ),
    )
}

/// Copies one regular file through the disk service and proves the
/// destination at `depth`.
///
/// Returns what verification concluded and what the copy keeps of the
/// content: every byte's hashes, or, where a share's server made the copy and
/// `depth` is quick, the sample of its ends. A destination
/// that cannot be proven is removed and the import fails. An import that
/// errors here never reaches source cleanup, so a corrupt copy can never cost
/// the user the original.
#[allow(clippy::too_many_arguments)]
fn copy_regular_source_to_destination(
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    source_mark: &Mark,
    size: u64,
    options: ImportFileOptions,
    depth: VerificationDepth,
    progress: Option<&ImportFileTransferProgressSender>,
    cancellation: Option<&scryer_application::ImportCancellation>,
) -> AppResult<(ImportVerification, Option<Mark>, disk::CopiedContent)> {
    let temp_dest = scryer_application::import_staging_path(dest);
    let sender = progress.cloned();
    let watch = Watch {
        // The finalizing phase covers the flush, the sync and the rename.
        progress: Progress::to(move |phase, bytes| {
            let phase = match phase {
                Phase::Copying => ImportTransferPhase::Copying,
                Phase::Finishing => ImportTransferPhase::Finalizing,
                _ => return,
            };
            report_import_transfer_progress(sender.as_ref(), phase, bytes, size);
        }),
        cancel: match cancellation.cloned() {
            Some(cancellation) => Cancel::when(move || cancellation.is_cancelled()),
            None => Cancel::never(),
        },
    };
    // The import's own landing, every part of it stated: the destination's
    // name with `.tmp_import` added is this import's and is cleared, the folder is not fsynced, the
    // source's permissions are not carried, and the source is checked by
    // name before and after and through the handle the copy reads.
    let landing = StagedCopy {
        staged: &temp_dest,
        seen: source_mark,
        sync_folder: false,
        carry_permissions: false,
        bad_handle_pauses: &IMPORT_COPY_RETRY_PAUSES,
        chunk_bytes: IMPORT_COPY_BUFFER_BYTES,
        depth: match depth {
            VerificationDepth::Quick => disk::Depth::Quick,
            VerificationDepth::Full => disk::Depth::Full,
        },
    };
    let copied = Disk::process()
        .copy_staged_blocking(source, dest, &landing, &watch)
        .map_err(|refusal| {
            import_copy_refusal(source, dest, &temp_dest, source_fingerprint, refusal)
        })?;
    if copied.sync == disk::SyncOutcome::Unconfirmed {
        // Verification below, not the sync, guards the source before cleanup.
        tracing::debug!(
            dest = %dest.display(),
            "import destination filesystem does not support fsync; relying on copy verification"
        );
    }
    let content = copied.content;
    let copied_by = match copied.by {
        disk::CopyCarrier::Stream => CopiedBy::Scryer,
        disk::CopyCarrier::Server => CopiedBy::Server,
    };

    if force_copy_verification_failure(&options) {
        let _ = Disk::process().remove_blocking(dest, Remove::File);
        return Err(AppError::Repository(format!(
            "copy verification failed for test: {}",
            dest.display()
        )));
    }

    // The copy has taken the destination name, which was free before it. What
    // is under the name is read first, and a check that fails after this
    // removes it only while it is still the file read here, as the size check
    // below does. A name that does not read is left as it is.
    // The file the copy promoted, read through its own handle before it
    // took the name: a later read of the name may already be another file.
    // Where that mark tells no file apart from another, only its length and
    // times can, and a platform that sets the write time at the close would
    // make the import's own copy read as rewritten; there the read of the
    // name made next, right after the promotion, marks it instead, but only
    // when that read is a regular file of the copied length: anything else
    // under the name is not the copy, and the handle's mark is kept.
    // A share's write handle knows the file's number and no modification
    // time, so its mark would call every later read rewritten: the name's
    // read marks the copy there too, while its number says it is that file.
    let promoted = copied.promoted;
    #[cfg(test)]
    if let Some(after_promoted) = options.after_copy_promoted {
        after_promoted(source, dest);
    }
    #[cfg(test)]
    let read_dest = if options.force_destination_read_failure {
        Err(AppError::Repository(format!(
            "forced destination read failure for test: {}",
            dest.display()
        )))
    } else {
        read_import_destination_marked(dest)
    };
    #[cfg(not(test))]
    let read_dest = read_import_destination_marked(dest);
    let (dest_fingerprint, landed, destination_mark) = match read_dest {
        Ok((fingerprint, named)) => {
            let destination_mark = (named.kind() == Some(EntryKind::File) && named.is_len(size))
                .then(|| named.to_stored());
            let landed = match promoted {
                Some(mark)
                    if (mark.same_file(&mark) == Sameness::CannotTell
                        || (mark.modified().is_none()
                            && mark.same_file(&named) == Sameness::Same))
                        && named.kind() == Some(EntryKind::File)
                        && named.is_len(size) =>
                {
                    Some(named)
                }
                promoted => promoted,
            };
            (fingerprint.file, landed, destination_mark)
        }
        // A destination that does not read cannot be proven, so the copy is
        // taken back: only while the source still reads as the file it was
        // copied from, and only while the name still holds the file the copy
        // promoted. A source that changed while it was copied leaves the copy
        // where it is: that does not say the copy is not the data the source
        // last held.
        Err(error) => {
            return Err(took_back(
                error,
                source,
                dest,
                Landed::Copy {
                    placed: promoted.as_ref(),
                    source: source_mark,
                    depth,
                    content: &content,
                },
            ));
        }
    };
    // A source whose read changed since the copy started is held to the
    // bytes the copy streamed from it, at the operator's depth; a source
    // that holds them goes on, whatever its file number now reads.
    source_holds_what_landed(
        source,
        source_fingerprint,
        dest,
        Landed::Copy {
            placed: landed.as_ref(),
            source: source_mark,
            depth,
            content: &content,
        },
    )?;

    if dest_fingerprint.len != size {
        return Err(took_back(
            AppError::Repository(format!(
                "copy size mismatch: source={} dest={}",
                size, dest_fingerprint.len
            )),
            source,
            dest,
            Landed::Copy {
                placed: landed.as_ref(),
                source: source_mark,
                depth,
                content: &content,
            },
        ));
    }

    force_destination_corruption(&options, dest);

    // Already on a blocking thread, so the blocking twin is the right one.
    // `Full` degrades to the quick floor by itself when the destination cannot
    // be read back, which is why a filesystem that refuses a
    // cache-bypassed re-read still imports rather than failing.
    let sender = progress.cloned();
    let last_report = std::sync::Mutex::new(None::<Instant>);
    let verification_progress = scryer_application::location::verify::CopyProgress::none()
        .with_transfer_sink(move |phase, bytes| {
            let mut last = last_report
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            if bytes == 0
                || bytes >= size
                || last.is_none_or(|at| at.elapsed() >= Duration::from_secs(1))
            {
                report_import_transfer_progress(sender.as_ref(), phase, bytes, size);
                *last = Some(Instant::now());
            }
        });
    let assessment = scryer_application::location::verify::verify_blocking(
        &verified_copier_for(&options),
        source,
        dest,
        &content,
        depth,
        &verification_progress,
    );
    report_import_transfer_progress(progress, ImportTransferPhase::Finalizing, size, size);
    #[cfg(test)]
    if let Some(after_assessed) = options.after_copy_assessed {
        after_assessed(source, dest);
    }
    let verification = ImportVerification {
        hashes: content.hashes().cloned().map(persisted_hashes),
        copied_by,
        depth: assessment.depth,
        outcome: assessment.outcome,
        detail: assessment.detail,
        destination_mark,
    };

    if !verification.permits_source_removal() {
        let detail = verification
            .detail
            .clone()
            .unwrap_or_else(|| "no detail recorded".to_string());
        return Err(took_back(
            AppError::Repository(format!(
                "copy verification failed at depth {} for {}: {} ({detail})",
                verification.depth.label(),
                dest.display(),
                verification.outcome.as_str(),
            )),
            source,
            dest,
            Landed::Copy {
                placed: landed.as_ref(),
                source: source_mark,
                depth,
                content: &content,
            },
        ));
    }

    #[cfg(test)]
    if let Some(after_verified) = options.after_copy_verified {
        after_verified(source, dest);
    }
    Ok((verification, landed, content))
}

/// What an import placed at its destination, and the mark it is known by.
#[derive(Clone, Copy)]
enum Landed<'a> {
    /// The staged file a copy promoted, `None` when the copy kept no mark,
    /// the source as the copy read it, the operator's verification depth,
    /// and what the copy keeps of the source's content.
    Copy {
        placed: Option<&'a Mark>,
        source: &'a Mark,
        depth: VerificationDepth,
        content: &'a disk::CopiedContent,
    },
    /// A second name of the source's own file, marked as the source was
    /// read before the link, and the operator's verification depth.
    HardLink(&'a Mark, VerificationDepth),
    /// The link this import made, as it was read once made.
    Link(&'a Mark),
}

impl<'a> Landed<'a> {
    fn mark(self) -> Option<&'a Mark> {
        match self {
            Self::Copy { placed, .. } => placed,
            Self::HardLink(mark, _) | Self::Link(mark) => Some(mark),
        }
    }

    /// What the destination name is held to by content: a copy's to the
    /// bytes it streamed, a link's or hard link's to the source it shares.
    fn dest_witness(self, source: &Path) -> Witness {
        match self {
            Self::Copy { content, .. } => content.witness(),
            Self::HardLink(..) | Self::Link(_) => Witness::File(source.to_path_buf()),
        }
    }

    /// The depth what was placed is held to by content: the operator's for
    /// a copy or a hard link. A link holds no data, and its name is held to
    /// the source it resolves to at quick depth.
    fn depth(self) -> VerificationDepth {
        match self {
            Self::Copy { depth, .. } | Self::HardLink(_, depth) => depth,
            Self::Link(_) => VerificationDepth::Quick,
        }
    }
}

/// What a take-back did with the destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TakeBack {
    Removed,
    /// The destination was to be removed and the removal failed; it is
    /// still there.
    RemovalFailed,
    /// A copy whose source reads, but the check of the source at the
    /// operator's depth did not say it still holds the bytes the copy
    /// streamed from it: the copy may hold the only copy of them.
    KeptUnproven,
    /// The name holds something else, does not read, or has no mark; or a
    /// hard link's source did not read.
    Kept,
    /// The source name is gone, or holds another file than the one the
    /// import placed from, so the destination may be the last copy.
    KeptForSource,
    /// A copy whose source did not read: nothing says the source still
    /// holds the data, so the copy may be the last one.
    KeptSourceUnread,
}

/// Removes what an import placed at `dest` after a check on it failed.
///
/// The source is read first. While its name is gone, the destination may be
/// the last copy of the data and is kept. A copy whose source does not read
/// is kept too; a hard link whose source does not read is kept, since it is
/// the source's own file; a link, which holds no data, is taken back.
///
/// The source must then still hold what was placed from it: numbers that
/// say it is the file read before the placement settle it, and otherwise
/// the content does, at the operator's depth: a copy's source is held to the
/// bytes the copy streamed from it, a hard link's source to the file at
/// `dest`. The copy itself is never what a copy's source is held to, so a
/// damaged copy goes at every depth. A source that differs or does not read
/// keeps the destination.
///
/// Then the destination is removed only while its name still holds what was
/// placed there, told the same way: its numbers, or else its content, a
/// copy's to the streamed bytes and a link's or hard link's to the source. A
/// copy whose content differs from what it streamed, a damaged one, is still
/// the copy where its numbers say it is the file that landed, written since
/// or not, or where it still fits the record of the file as it landed.
/// Anything else there, a name that does not read, or no mark, is kept.
///
/// All on this failure path: one read of each name; where the numbers of a
/// name do not say, one open of it (and of the file it is held to), read
/// whole at full depth and sampled otherwise; for a damaged copy, one more
/// read of its name.
fn take_back_placed(source: &Path, dest: &Path, landed: Landed<'_>) -> TakeBack {
    let Some(placed) = landed.mark() else {
        tracing::warn!(
            dest = %dest.display(),
            "what the import placed carries no mark to tell it by; it is kept"
        );
        return TakeBack::Kept;
    };
    let source_gone = || {
        tracing::warn!(
            source = %source.display(),
            dest = %dest.display(),
            "the import source no longer holds what the import placed, so the destination may be its only copy; it is kept"
        );
        TakeBack::KeptForSource
    };
    let source_now = match Disk::process().fingerprint_blocking(source) {
        Ok(now) => Some(now),
        Err(PathReading::Missing { .. }) => return source_gone(),
        Err(_) if matches!(landed, Landed::HardLink(..)) => {
            tracing::warn!(
                source = %source.display(),
                dest = %dest.display(),
                "the import source did not read, so the hard link may be its only name; it is kept"
            );
            return TakeBack::Kept;
        }
        Err(_) if matches!(landed, Landed::Copy { .. }) => {
            tracing::warn!(
                source = %source.display(),
                dest = %dest.display(),
                "the import source did not read, so the copy may be the only one; it is kept"
            );
            return TakeBack::KeptSourceUnread;
        }
        Err(_) => None,
    };
    let depth = disk_depth(landed.depth());
    // What the source name must still hold for the destination to be only a
    // copy; a link import placed no data of its own.
    let source_witness = match landed {
        Landed::Copy {
            source, content, ..
        } => Some((source, content.witness())),
        Landed::HardLink(mark, _) => Some((mark, Witness::File(dest.to_path_buf()))),
        Landed::Link(_) => None,
    };
    if let (Some((held, witness)), Some(now)) = (source_witness, source_now.as_ref()) {
        match Disk::process().still_holds_read_blocking(source, held, now, &witness, depth) {
            Holding::Numbered | Holding::Verified => {}
            Holding::Differs => return source_gone(),
            Holding::Unsettled(said) => {
                tracing::warn!(
                    source = %source.display(),
                    dest = %dest.display(),
                    error = %said,
                    "the source could not be shown to hold what the import placed from it, so the destination may be the only copy; it is kept"
                );
                return TakeBack::KeptUnproven;
            }
        }
    }
    // A copy that failed its check holds other bytes than it streamed, and
    // has no second file to be held to: its name is held to the record of
    // the file as it landed instead.
    let holding =
        Disk::process().still_holds_blocking(dest, placed, &landed.dest_witness(source), depth);
    let still_placed = holding.holds()
        || (matches!(landed, Landed::Copy { .. })
            && holding == Holding::Differs
            && Disk::process().fingerprint_blocking(dest).is_ok_and(|now| {
                placed.same_regular_file(&now) == Sameness::Same
                    || Disk::process().read_fits_record(&now, &placed.to_stored())
            }));
    if still_placed {
        match Disk::process().remove_blocking(dest, Remove::File) {
            Ok(_) => TakeBack::Removed,
            Err(error) => {
                tracing::error!(
                    dest = %dest.display(),
                    %error,
                    "what the import placed could not be removed after its check failed; it is left at its name"
                );
                TakeBack::RemovalFailed
            }
        }
    } else {
        tracing::warn!(
            dest = %dest.display(),
            "what the import placed is no longer what holds the destination name, or the name does not read; it is kept"
        );
        TakeBack::Kept
    }
}

/// [`take_back_placed`] after `error`, which says so when the destination
/// is kept because the source no longer holds the data or did not read,
/// whatever kind of failure `error` is. The failure's routing and reason are
/// kept: a failure that needs reconciliation or was cancelled stays so, with
/// the note added to its sentence.
fn took_back(error: AppError, source: &Path, dest: &Path, landed: Landed<'_>) -> AppError {
    let taken_back = take_back_placed(source, dest, landed);
    let kept_because = |why: &str| {
        format!(
            "{why}, so {} is kept as what may be its only copy",
            dest.display()
        )
    };
    let note = match taken_back {
        TakeBack::KeptForSource => kept_because("the source no longer holds this file"),
        TakeBack::KeptSourceUnread => kept_because("the source did not read"),
        TakeBack::KeptUnproven => {
            kept_because("the source was not shown to still hold what was copied from it")
        }
        TakeBack::RemovalFailed => format!(
            "removing {} failed, so it is still at its name",
            dest.display()
        ),
        TakeBack::Removed | TakeBack::Kept => return error,
    };
    let error = match error {
        AppError::ManualReconciliationRequired(message) => {
            return AppError::ManualReconciliationRequired(format!("{message}; {note}"));
        }
        AppError::ManualReconciliationRefused {
            message,
            reason,
            facts,
        } => {
            return AppError::ManualReconciliationRefused {
                message: format!("{message}; {note}"),
                reason,
                facts,
            };
        }
        AppError::Canceled(message) => {
            return AppError::Canceled(format!("{message}; {note}"));
        }
        AppError::ImportSourceChanged {
            path,
            message,
            fault,
        } => {
            return AppError::ImportSourceChanged {
                fault,
                path,
                message: format!("{message}; {note}"),
            };
        }
        AppError::ImportSourceInspection {
            path,
            message,
            fault,
        } => {
            return AppError::ImportSourceInspection {
                fault,
                path,
                message: format!("{message}; {note}"),
            };
        }
        error @ (AppError::Repository(_)
        | AppError::RepositoryFailed { .. }
        | AppError::RepositoryFailedWithFacts { .. }) => error,
        other => match other.reason() {
            Some(reason) => AppError::RepositoryFailed {
                message: other.to_string(),
                reason,
            },
            None => AppError::Repository(other.to_string()),
        },
    };
    let message = format!("{error}; {note}");
    match (taken_back, landed) {
        (TakeBack::KeptForSource, Landed::Copy { .. }) => AppError::RepositoryFailedWithFacts {
            message,
            reason: scryer_application::error_reasons::import::COPY_KEPT_SOURCE_GONE,
            facts: vec![RefusalFact {
                key: scryer_application::error_reasons::import::KEPT_PATH_FACT,
                value: RefusalFactValue::Text(dest.display().to_string()),
            }],
        },
        _ => import_error_context(&error, message),
    }
}

/// What is left of an import source's cleanup once its checks passed.
enum SourceCleanup {
    Done,
    /// The source goes beside a destination that was already there and was
    /// adopted, once the filesystem shows the two are separate entries.
    BesideAdopted(Box<AdoptedSourceCleanup>),
}

struct AdoptedSourceCleanup {
    source: PathBuf,
    source_mark: Mark,
    dest: PathBuf,
    adopted: Mark,
    /// The operator's depth, for the content check of a destination whose
    /// numbers moved since it was adopted.
    depth: disk::Depth,
}

impl SourceCleanup {
    /// The rest of the cleanup on this thread, which a failed put-back of
    /// the source may hold for up to thirty seconds of retries: for a thread
    /// of its own, such as the worker process's.
    fn finish_blocking(self) -> AppResult<()> {
        match self {
            Self::Done => Ok(()),
            Self::BesideAdopted(cleanup) => {
                let AdoptedSourceCleanup {
                    source,
                    source_mark,
                    dest,
                    adopted,
                    depth,
                } = cleanup.as_ref();
                aside_removal_result(
                    source,
                    dest,
                    Disk::process().remove_source_beside_checked_blocking(
                        source,
                        source_mark,
                        dest,
                        adopted,
                        *depth,
                    ),
                )
            }
        }
    }

    /// The rest of the cleanup from the async runtime: a failed put-back's
    /// retries hold no thread while they wait. It runs as a task of its own,
    /// so it ends, and logs how, even when its caller stops waiting.
    async fn finish(self) -> AppResult<()> {
        match self {
            Self::Done => Ok(()),
            Self::BesideAdopted(cleanup) => {
                let AdoptedSourceCleanup {
                    source,
                    source_mark,
                    dest,
                    adopted,
                    depth,
                } = *cleanup;
                let removal = tokio::spawn({
                    let (source, dest) = (source.clone(), dest.clone());
                    async move {
                        Disk::process()
                            .remove_source_beside_checked(
                                &source,
                                &source_mark,
                                &dest,
                                &adopted,
                                depth,
                            )
                            .await
                    }
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("import cleanup task panicked: {error}"))
                })?;
                aside_removal_result(&source, &dest, removal)
            }
        }
    }
}

/// The checks and the removal in one call, as the tests drive them; the
/// worker proves first and reports the proof before it removes.
#[cfg(test)]
fn remove_import_source_after_verified_import_blocking(
    guard: ImportSourceCleanupGuard,
    final_dest_path: PathBuf,
    options: ImportFileOptions,
) -> AppResult<()> {
    prove_import_source_cleanup_blocking(guard, final_dest_path, options)?.finish_blocking()
}

/// The checks of an import source's cleanup, and the removal itself unless
/// the source goes beside an adopted destination.
fn prove_import_source_cleanup_blocking(
    guard: ImportSourceCleanupGuard,
    final_dest_path: PathBuf,
    options: ImportFileOptions,
) -> AppResult<SourceCleanup> {
    if guard.source_path == final_dest_path {
        return Err(import_destination_is_source(
            &guard.source_path,
            &final_dest_path,
        ));
    }

    // Only a source removed beside an adopted destination is held to its
    // mark, so only that cleanup reads one.
    let read_source = match guard.adopted_destination_mark {
        Some(_) => {
            |path: &Path| read_import_source_marked(path).map(|(read, mark)| (read, Some(mark)))
        }
        None => |path: &Path| fingerprint_import_source(path).map(|read| (read, None)),
    };
    // A source an interrupted cleanup set aside is put back first. One that
    // is still missing is already gone, and the destination was just proven,
    // so there is nothing left to remove. Reads are added only on that
    // failure path: the set-aside name, and a rename and read again when a
    // file was put back.
    let (_, source_mark) = match read_import_source_at_start(&guard.source_path, read_source) {
        Ok(read) => read,
        Err(error)
            if error.reason()
                == Some(scryer_application::error_reasons::import::FILE_NOT_FOUND) =>
        {
            tracing::info!(
                source = %guard.source_path.display(),
                destination = %final_dest_path.display(),
                "import source was already gone at cleanup and the destination is proven; nothing to remove"
            );
            return Ok(SourceCleanup::Done);
        }
        // A set-aside file that could not go back stays where it is, and the
        // refusal that names it reaches the caller.
        Err(error) if error.requires_manual_reconciliation() => return Err(error),
        Err(_) => {
            return Err(AppError::Repository(format!(
                "import source cleanup failed because source is inaccessible: {}",
                guard.source_path.display()
            )));
        }
    };
    // Neither the source's numbers nor its length or times decide: the
    // content check below is the proof that the source holds what the
    // destination holds, so a source whose time alone moved still goes.
    // The two files are compared as they are now, at the import's depth:
    // their lengths and live head and tail at quick depth, both read whole at
    // full depth. Samples an earlier build stored in the guard are not used.
    // Probes: one open and two stats of the handle for each file, then its
    // two sampled windows, or the whole of it at full depth.
    let depth = disk_depth(guard.depth.unwrap_or(VerificationDepth::Quick));
    match Disk::process().check_blocking(&guard.source_path, &final_dest_path, depth) {
        disk::Check::Same => {}
        disk::Check::Differs => {
            return Err(AppError::Repository(format!(
                "import source cleanup failed because the destination proof changed: {} no longer holds what the source {} holds",
                final_dest_path.display(),
                guard.source_path.display()
            )));
        }
        disk::Check::Changed => {
            return Err(AppError::Repository(format!(
                "import source cleanup failed because the source {} or the destination {} changed while they were compared",
                guard.source_path.display(),
                final_dest_path.display()
            )));
        }
        disk::Check::Unread(said) => {
            return Err(AppError::Repository(format!(
                "import source cleanup failed because the source or destination is missing or inaccessible: {said}"
            )));
        }
    }

    if let (Some(stored), Some(source_mark)) = (&guard.adopted_destination_mark, source_mark) {
        return beside_adopted_destination(
            &guard.source_path,
            source_mark,
            &final_dest_path,
            stored,
            depth,
            &options,
        );
    }

    let remove_result = if force_delete_failure(&options) {
        Err(io_other("forced source delete failure for test"))
    } else {
        remove_placed_file(&guard.source_path)
    };

    if let Err(error) = remove_result {
        return Err(AppError::Repository(format!(
            "import source cleanup failed after destination verification; failed to remove source {}: {}",
            guard.source_path.display(),
            error
        )));
    }

    Ok(SourceCleanup::Done)
}

/// A move's source to remove beside a destination that was already there
/// and was adopted, once the filesystem shows the two are separate entries.
/// See [`Disk::remove_source_beside_checked`]. `source_mark` is the read of the
/// source just proved current.
fn beside_adopted_destination(
    source: &Path,
    source_mark: Mark,
    dest: &Path,
    stored: &str,
    depth: disk::Depth,
    options: &ImportFileOptions,
) -> AppResult<SourceCleanup> {
    let Some(adopted) = Mark::from_stored(stored) else {
        return Err(import_destination_alias_unknown(
            source,
            dest,
            "its adopted mark does not read",
        ));
    };
    if force_delete_failure(options) {
        return Err(AppError::Repository(format!(
            "import source cleanup failed after destination verification; failed to remove source {}: forced source delete failure for test",
            source.display()
        )));
    }
    let cleanup = AdoptedSourceCleanup {
        source: source.to_path_buf(),
        source_mark,
        dest: dest.to_path_buf(),
        adopted,
        depth,
    };
    Ok(SourceCleanup::BesideAdopted(Box::new(cleanup)))
}

/// What a removal beside an adopted destination answered, as the import
/// sees it. Anything but a removal kept the source's data and refuses.
fn aside_removal_result(source: &Path, dest: &Path, answer: AsideRemoval) -> AppResult<()> {
    match answer {
        AsideRemoval::Removed => Ok(()),
        // Only a check that never removes answers this; nothing was removed.
        AsideRemoval::Apart => Err(AppError::Repository(format!(
            "import source {} was not removed beside {}; nothing was removed",
            source.display(),
            dest.display()
        ))),
        AsideRemoval::SameEntry => Err(import_destination_is_source(source, dest)),
        AsideRemoval::DestinationChanged => Err(AppError::Repository(format!(
            "import source cleanup failed because destination changed: {}; nothing was removed",
            dest.display()
        ))),
        AsideRemoval::DestinationUnread(reading) => Err(import_destination_alias_unknown(
            source,
            dest,
            reading.describe_absence(),
        )),
        AsideRemoval::CannotTell => Err(import_destination_alias_unknown(
            source,
            dest,
            "what the destination showed once the source was set aside does not tell",
        )),
        AsideRemoval::NotSetAside(error) => Err(import_destination_alias_unknown(
            source,
            dest,
            &error.to_string(),
        )),
        AsideRemoval::AsideNameTaken { at, error } => Err(AppError::RepositoryFailedWithFacts {
            message: format!(
                "could not tell whether import destination {} names the source {} itself: the name {} the source is set aside under is taken: {error}; nothing was removed",
                dest.display(),
                source.display(),
                at.display()
            ),
            reason: scryer_application::error_reasons::import::DESTINATION_ALIAS_UNKNOWN,
            facts: vec![kept_path_fact(&at)],
        }),
        AsideRemoval::NotRemoved(error) => Err(AppError::Repository(format!(
            "import source cleanup failed after destination verification; failed to remove source {}: {error}",
            source.display()
        ))),
        AsideRemoval::RemovalUnconfirmed(error) => Err(AppError::Repository(format!(
            "import source cleanup could not confirm removing source {}: {error}; it no longer reads at its set-aside name",
            source.display()
        ))),
        AsideRemoval::PutBackFailed { at, error } => Err(import_source_left_aside(
            source,
            dest,
            &at,
            &format!(
                "it could not be put back after thirty seconds of retries and is left there: {error}"
            ),
        )),
        AsideRemoval::SetAsideMoved { at, error } => Err(import_source_left_aside(
            source,
            dest,
            &at,
            &format!("it could not be put back and has since left that name: {error}"),
        )),
    }
}

fn finalize_imported_regular_destination(
    dest: &Path,
    options: &ImportFileOptions,
    permissions: &ImportFilePermissions,
) {
    log_imported_destination_ownership(dest, options);
    apply_file_permissions_best_effort(dest, permissions);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PreparedImportPlacement {
    source: PathBuf,
    dest: PathBuf,
    #[serde(skip)]
    options: ImportFileOptions,
    /// The operator's verification depth for this import.
    /// Serialized, unlike `options`: the worker process performs the copy, so
    /// the depth has to survive the handoff. Required on the wire: every peer
    /// that speaks this protocol version writes it, and a missing depth is a
    /// malformed request rather than an invitation to guess one.
    verification_depth: VerificationDepth,
    source_cleanup_required: bool,
    #[serde(skip)]
    progress: Option<ImportFileTransferProgressSender>,
    #[serde(skip)]
    cancellation: Option<scryer_application::ImportCancellation>,
    permissions: ImportFilePermissions,
    source_fingerprint: ImportSourceFingerprint,
    size: u64,
    destination_guard: ImportDestinationGuard,
    volume_key: String,
    /// The source is output the archive extractor wrote into its own
    /// workspace, which is Scryer's scratch and may be placed by rename.
    #[serde(default)]
    archive_workspace_source: bool,
    /// What becomes of the source once the import is done, as its caller
    /// knows it. A move's source is removed whatever this says; see
    /// [`source_may_be_renamed`].
    #[serde(default)]
    source_after_import: ImportSourceAfterImport,
    /// A hard link to this destination volume already proved unverifiable in
    /// this process, so the fast lane hands straight to the copy lane.
    #[serde(default)]
    hard_link_identity_unverifiable: bool,
    /// The source's mark as the fast lane read it, stored. The copy lane
    /// holds the source to it instead of reading the source's handle again.
    #[serde(default)]
    source_mark: Option<String>,
    /// The content sample the post-download gate recorded of the source,
    /// when it recorded one: what a source whose numbers moved before it
    /// is linked is held to.
    #[serde(default)]
    gate_proof: Option<ImportContentProof>,
}

#[allow(clippy::large_enum_variant)]
enum FastPlacementResult {
    Finished(ImportFileResult),
    CopyRequired {
        prepared: PreparedImportPlacement,
        hard_link_identity_mismatch: Option<HardLinkIdentityMismatch>,
        /// The hard link this lane tried and did not use.
        link_fallback: Option<LinkFallbackReport>,
    },
}

#[expect(
    clippy::too_many_arguments,
    reason = "import preparation carries source, destination, transfer, permission, and verification context"
)]
fn prepare_import_placement_blocking(
    source: PathBuf,
    dest: PathBuf,
    options: ImportFileOptions,
    verification_depth: VerificationDepth,
    source_cleanup_required: bool,
    expected_source: Option<ImportSourceSnapshot>,
    progress: Option<ImportFileTransferProgressSender>,
    permissions: ImportFilePermissions,
) -> AppResult<PreparedImportPlacement> {
    let (source_fingerprint, size, destination_guard) =
        prepare_import_destination(&source, &dest, &permissions)?;
    ensure_expected_source_snapshot(&source, &source_fingerprint, expected_source.as_ref())?;
    let gate_proof = expected_source.map(|snapshot| snapshot.proof);
    let volume_key = destination_volume_key(&destination_guard);
    Ok(PreparedImportPlacement {
        source,
        dest,
        options,
        verification_depth,
        source_cleanup_required,
        progress,
        cancellation: None,
        permissions,
        source_fingerprint,
        size,
        destination_guard,
        volume_key,
        archive_workspace_source: false,
        source_after_import: ImportSourceAfterImport::Kept,
        hard_link_identity_unverifiable: false,
        source_mark: None,
        gate_proof,
    })
}

/// The destination volume as the disk service names it, from the key the
/// prepared placement already carries: no probe. A key the service did not
/// write shares the unknown lane.
fn copy_lane(volume_key: &str) -> Mark {
    Mark::from_stored(volume_key).unwrap_or_else(|| {
        tracing::warn!(
            volume_key = %opaque_lane_key(volume_key),
            "an import copy's volume key was not read; it shares the unknown lane"
        );
        Mark::from_stored("unknown-volume").expect("the unknown lane is always readable")
    })
}

/// The key the disk service writes for the volume the approved destination
/// folder resolved to, from the number its fingerprint already holds.
fn destination_volume_key(guard: &ImportDestinationGuard) -> String {
    guard.approved_parent.volume().to_stored()
}

/// `landed` is what this import placed at the destination; see
/// [`take_back_placed`].
fn finish_prepared_import(
    prepared: PreparedImportPlacement,
    strategy: ImportStrategy,
    landed: Landed<'_>,
) -> AppResult<ImportFileResult> {
    let source_cleanup = cleanup_guard_after_placement(
        prepared.source_cleanup_required,
        &prepared.source,
        &prepared.dest,
        &prepared.source_fingerprint,
        prepared.size,
        prepared.verification_depth,
        landed,
    )?;
    Ok(ImportFileResult {
        strategy,
        source_path: prepared.source,
        dest_path: prepared.dest,
        size_bytes: prepared.size,
        destination_disposition: ImportDestinationDisposition::Created,
        source_disposition: ImportSourceDisposition::Retained,
        source_cleanup,
        // A rename, hardlink, or symlink placement copies no bytes:
        // there is nothing to verify and nothing to hash.
        verification: None,
        library_file_unsettled: false,
        link_fallback: None,
    })
}

/// A source renamed into place leaves nothing at its path, so a move import
/// has no source left to clean up and builds no guard. A rename moves the
/// source's own bytes, so there is no copy to verify either.
fn finish_renamed_source(source: PathBuf, dest: PathBuf, size: u64) -> ImportFileResult {
    ImportFileResult {
        strategy: ImportStrategy::Move,
        source_path: source,
        dest_path: dest,
        size_bytes: size,
        destination_disposition: ImportDestinationDisposition::Created,
        source_disposition: ImportSourceDisposition::RenamedIntoPlace,
        source_cleanup: None,
        verification: None,
        library_file_unsettled: false,
        link_fallback: None,
    }
}

fn try_fast_import_placement_blocking(
    prepared: PreparedImportPlacement,
) -> AppResult<FastPlacementResult> {
    let created = prepared.destination_guard.created_dirs.clone();
    pruned_on_failure(&created, try_fast_import_placement_in(prepared))
}

fn try_fast_import_placement_in(
    mut prepared: PreparedImportPlacement,
) -> AppResult<FastPlacementResult> {
    let link_depth = prepared.verification_depth;
    let source_mark = same_source_mark(&prepared.source, &prepared.source_fingerprint)?;
    validate_import_destination_parent(&prepared.destination_guard, &prepared.dest)?;
    if let Some(existing) = reconcile_existing_destination(
        &prepared.source,
        &prepared.dest,
        &prepared.source_fingerprint,
        prepared.size,
        &prepared.destination_guard,
        prepared.source_cleanup_required,
        prepared.verification_depth,
    )? {
        return Ok(FastPlacementResult::Finished(existing));
    }

    if let ImportSourceKind::Symlink { .. } = &prepared.source_fingerprint.kind {
        let made = import_symlink_source(
            &prepared.source,
            &prepared.dest,
            &prepared.source_fingerprint,
            prepared.size,
        )?;
        validate_import_destination_guard_after_placement(
            &prepared.destination_guard,
            &prepared.source,
            &prepared.dest,
            Landed::Link(&made),
        )?;
        return finish_prepared_import(prepared, ImportStrategy::Symlink, Landed::Link(&made))
            .map(FastPlacementResult::Finished);
    }

    let hardlink_uid_safe = source_uid_matches_scryer(
        &prepared.source,
        &prepared.source_fingerprint,
        &prepared.options,
    );
    if prepared.archive_workspace_source
        && hardlink_uid_safe
        && rename_source_into_place(&prepared.rename())?
    {
        return Ok(FastPlacementResult::Finished(finish_renamed_source(
            prepared.source,
            prepared.dest,
            prepared.size,
        )));
    }

    let mut hard_link_identity_mismatch = None;
    let mut link_fallback = None;
    if prepared.hard_link_identity_unverifiable {
        link_fallback = Some(LinkFallbackReport::unverifiable());
        tracing::debug!(
            volume_key = %opaque_lane_key(&prepared.volume_key),
            "hard link identity is unverifiable on this volume; handing import to copy lane"
        );
    } else if !force_cross_device_move(&prepared.options) && hardlink_uid_safe {
        let linked = hard_link_import_source(
            &prepared.source,
            &prepared.dest,
            &prepared.source_fingerprint,
            &source_mark,
            prepared.gate_proof.as_ref(),
            prepared.verification_depth,
            &prepared.options,
        )?;
        #[cfg(test)]
        if matches!(linked, ImportLink::Proven)
            && let Some(after_linked) = prepared.options.after_hard_link
        {
            after_linked(&prepared.source, &prepared.dest);
        }
        // The source is read again whether or not the link proved. A link
        // that did not prove is already gone.
        let proven = matches!(linked, ImportLink::Proven);
        if matches!(linked, ImportLink::Proven | ImportLink::Unproven(_))
            && let Err(error) = ensure_same_source(&prepared.source, &prepared.source_fingerprint)
        {
            if proven {
                return Err(took_back(
                    error,
                    &prepared.source,
                    &prepared.dest,
                    Landed::HardLink(&source_mark, link_depth),
                ));
            }
            return Err(error);
        }
        match linked {
            ImportLink::Proven => {
                validate_import_destination_guard_after_placement(
                    &prepared.destination_guard,
                    &prepared.source,
                    &prepared.dest,
                    Landed::HardLink(&source_mark, link_depth),
                )?;
                finalize_imported_regular_destination(
                    &prepared.dest,
                    &prepared.options,
                    &prepared.permissions,
                );
                return finish_prepared_import(
                    prepared,
                    ImportStrategy::HardLink,
                    Landed::HardLink(&source_mark, link_depth),
                )
                .map(FastPlacementResult::Finished);
            }
            ImportLink::Unproven(LinkDoubt::Identity(mismatch)) => {
                hard_link_identity_mismatch = Some(mismatch);
                link_fallback = Some(LinkFallbackReport::unverifiable());
            }
            ImportLink::Unproven(LinkDoubt::Length(linked)) => {
                link_fallback = Some(LinkFallbackReport::unverifiable());
                match linked.size() {
                    Some(destination_size) => tracing::warn!(
                        source_size = prepared.size,
                        destination_size,
                        "hard link size mismatch; handing import to copy lane"
                    ),
                    None => tracing::warn!(
                        error = linked.describe_absence(),
                        "hard link destination stat failed; handing import to copy lane"
                    ),
                }
            }
            // Nothing is read or written for this one before it is refused.
            ImportLink::UnprovenGone(words) => {
                return Err(link_not_removed(&prepared.dest, &words));
            }
            // The service already read the name holding another file.
            ImportLink::Occupied => {
                return Err(import_destination_occupied(&prepared.dest));
            }
            // Logged by the import that receives this lane's answer, as a
            // failed link is.
            ImportLink::NotPossible(why, refusal) => {
                if source_may_be_renamed(
                    why,
                    prepared.source_cleanup_required,
                    prepared.source_after_import,
                ) && rename_source_into_place(&prepared.rename())?
                {
                    return Ok(FastPlacementResult::Finished(finish_renamed_source(
                        prepared.source,
                        prepared.dest,
                        prepared.size,
                    )));
                }
                link_fallback = Some(refusal.report(ImportLinkFallbackCause::NotPossible));
            }
            // Logged by the import that receives this lane's answer: this
            // lane may run in a worker process that has no log.
            ImportLink::Failed(refusal) => {
                if rename_after_failed_link(
                    &prepared.rename(),
                    prepared.source_cleanup_required,
                    prepared.source_after_import,
                )? {
                    return Ok(FastPlacementResult::Finished(finish_renamed_source(
                        prepared.source,
                        prepared.dest,
                        prepared.size,
                    )));
                }
                link_fallback = Some(refusal.report(ImportLinkFallbackCause::Failed));
            }
        }
    }

    ensure_import_destination_absent(&prepared.dest)?;
    prepared.source_mark = Some(source_mark.to_stored());
    Ok(FastPlacementResult::CopyRequired {
        prepared,
        hard_link_identity_mismatch,
        link_fallback,
    })
}

/// Whether the source itself may be placed where a hard link was refused as
/// `why`: only where the volume takes no hard links, since a rename cannot
/// cross volumes either, and only when nothing needs the source afterwards. A
/// move's source never outlives its import.
fn source_may_be_renamed(
    why: disk::CannotLink,
    source_cleanup_required: bool,
    source_after_import: ImportSourceAfterImport,
) -> bool {
    let link_not_taken_here = match why {
        disk::CannotLink::NotSupported => true,
        disk::CannotLink::DifferentVolume | disk::CannotLink::Unverifiable => false,
    };
    link_not_taken_here && source_not_needed(source_cleanup_required, source_after_import)
}

/// Whether nothing needs the source once the import is done.
fn source_not_needed(
    source_cleanup_required: bool,
    source_after_import: ImportSourceAfterImport,
) -> bool {
    match source_after_import {
        ImportSourceAfterImport::Disposable => true,
        ImportSourceAfterImport::Kept => source_cleanup_required,
    }
}

/// Places the source itself after its hard link failed for a reason that does
/// not say links are not taken there, on one network share only: a server
/// that refuses this account a link answers "access denied" and may still
/// rename, where a copy would carry every byte over the network twice.
/// `Ok(false)` leaves both names as they were. A name that is taken refuses
/// the import; a link whose answer was lost may be what took it, and the next
/// attempt finds it there. Probes: one read of the destination name, then the
/// rename lane's.
fn rename_after_failed_link(
    rename: &SourceRename<'_>,
    source_cleanup_required: bool,
    source_after_import: ImportSourceAfterImport,
) -> AppResult<bool> {
    if !source_not_needed(source_cleanup_required, source_after_import)
        || !Disk::process().on_same_network_share(rename.source, rename.dest)
    {
        return Ok(false);
    }
    ensure_import_destination_absent(rename.dest)?;
    rename_source_into_place(rename)
}

/// A source about to be renamed to its approved destination.
struct SourceRename<'a> {
    source: &'a Path,
    dest: &'a Path,
    options: &'a ImportFileOptions,
    permissions: &'a ImportFilePermissions,
    source_fingerprint: &'a ImportSourceFingerprint,
    destination_guard: &'a ImportDestinationGuard,
}

impl PreparedImportPlacement {
    fn rename(&self) -> SourceRename<'_> {
        SourceRename {
            source: &self.source,
            dest: &self.dest,
            options: &self.options,
            permissions: &self.permissions,
            source_fingerprint: &self.source_fingerprint,
            destination_guard: &self.destination_guard,
        }
    }
}

/// Places the source itself by renaming it: a file the archive extractor wrote
/// into its own workspace, or a source nothing needs after the import on a
/// volume that takes no hard link. `Ok(false)` leaves the source where it was
/// and the destination absent, and hands the import to the remaining lanes.
///
/// Once the rename has happened the destination holds the only copy of the
/// file, so nothing here removes or moves it again. The rename is one step on
/// the volume that refuses a taken name: a stop leaves the source whole under
/// one name or the other. Only a volume without such a rename has the name
/// reserved by an empty file first; there a stop before the rename leaves the
/// source whole beside that empty file.
///
/// Probes: one open of the source for its sampled windows and one read of its
/// name; the rename; then one check of the destination's folder, off a share,
/// two reads of its name and one open of it for the same windows. Where the
/// rename's answer was lost, one read of each name more.
fn rename_source_into_place(rename: &SourceRename<'_>) -> AppResult<bool> {
    // Capture the same content proof used by the copy/cleanup lanes before
    // rename removes the source path. Inodes may change on path-hashed mounts.
    let source = stable_import_source_snapshot(rename.source, Some(rename.source_fingerprint))?;
    let moved = match rename_onto_free_name(rename) {
        FreeNameRename::Moved => true,
        FreeNameRename::NotOffered => {
            // A share gives a new file its name only once it is written, so
            // an empty file there reserves nothing.
            !Disk::process().is_on_network_share(rename.dest)
                && rename_over_new_reservation(rename)?
        }
        FreeNameRename::Unsettled(fault) => settle_lost_rename(rename, &fault)?,
        FreeNameRename::SourceMissing => {
            return Err(AppError::ManualReconciliationRequired(format!(
                "renaming import source {} to {} found nothing at the source; nothing was removed",
                rename.source.display(),
                rename.dest.display()
            )));
        }
        refused @ (FreeNameRename::Occupied
        | FreeNameRename::DestinationFolderMissing
        | FreeNameRename::DifferentVolume
        | FreeNameRename::DestinationBehindLink
        | FreeNameRename::Failed(_)) => {
            tracing::debug!(
                source = %rename.source.display(),
                dest = %rename.dest.display(),
                ?refused,
                "import rename is ineligible; trying the remaining lanes"
            );
            false
        }
    };
    if !moved {
        return Ok(false);
    }

    // A renumbered folder is settled by the content proof that follows,
    // which reads the destination through its path.
    let placed = validate_import_destination_parent(rename.destination_guard, rename.dest)
        .and_then(|_| {
            let fingerprint = fingerprint_import_source(rename.dest)?;
            if !matches!(fingerprint.kind, ImportSourceKind::Regular) {
                return Err(AppError::Repository(format!(
                    "renamed import destination is not a regular file: {}",
                    rename.dest.display()
                )));
            }
            // The source's name is gone: the destination is held by the disk
            // service to the sample recorded of the source before the rename,
            // and then to its own first read.
            let mismatch = || {
                AppError::Repository(format!(
                    "renamed import destination content does not match the source: {}",
                    rename.dest.display()
                ))
            };
            hold_to_recorded_sample(rename.dest, &source.proof, mismatch, |error| {
                import_io_error(&error, error.to_string())
            })?;
            ensure_same_source(rename.dest, &fingerprint)
        });
    let Err(error) = placed else {
        log_imported_destination_ownership(rename.dest, rename.options);
        apply_file_permissions_best_effort(rename.dest, rename.permissions);
        return Ok(true);
    };

    // A failed check can mean the destination path no longer names the file
    // that was renamed, and the source's folder may be removed after the
    // import, so moving whatever is there back could cost an unrelated file.
    Err(AppError::ManualReconciliationRequired(format!(
        "import source was renamed to {} but the placement could not be verified, so it was left in place: {error}",
        rename.dest.display()
    )))
}

/// The rename the volume offers onto a name nothing holds. A test's rename
/// fault stands for a volume that offers none.
fn rename_onto_free_name(rename: &SourceRename<'_>) -> FreeNameRename {
    #[cfg(test)]
    if rename.options.rename_fault != RenameFault::None {
        return FreeNameRename::NotOffered;
    }
    Disk::process().rename_onto_free_name_blocking(rename.source, rename.dest)
}

/// What a rename whose answer was lost did, from one read of each name.
/// `Ok(true)` when the source's name is gone and a regular file of its length
/// has the destination name; the caller then proves its content. `Ok(false)`
/// when nothing moved and the remaining lanes may go on. On a share a rename
/// that did not happen ends this attempt with an error, for the next to try:
/// the connection was just lost, and a copy would not mend that. Anything
/// else waits for an operator. Nothing is removed, whatever is read.
fn settle_lost_rename(rename: &SourceRename<'_>, lost: &PathFault) -> AppResult<bool> {
    let disk = Disk::process();
    let source = disk.read_name_blocking(rename.source);
    let dest = disk.read_name_blocking(rename.dest);
    let missing = |read: &Result<NameRead, PathFault>| matches!(read, Err(fault) if fault.cause() == PathFaultCause::Missing);
    if missing(&source)
        && let Ok(placed) = &dest
        && placed.kind == EntryKind::File
        && placed.size == rename.source_fingerprint.file.len
    {
        return Ok(true);
    }
    let source_unmoved = source.is_ok_and(|now| {
        now.kind == EntryKind::File
            && rename
                .source_fingerprint
                .file
                .record
                .as_deref()
                .is_some_and(|record| disk.read_fits_record(&now.mark, record))
    });
    if !source_unmoved || !missing(&dest) {
        return Err(AppError::ManualReconciliationRequired(format!(
            "renaming import source {} to {} gave no answer ({lost}), and the two names do not say what it did; nothing was removed",
            rename.source.display(),
            rename.dest.display()
        )));
    }
    if disk.is_on_network_share(rename.dest) {
        return Err(import_path_fault(
            lost,
            format!(
                "renaming import source {} to {} gave no answer and did not happen; the source is unchanged: {lost}",
                rename.source.display(),
                rename.dest.display()
            ),
        ));
    }
    Ok(false)
}

/// The rename for a volume with none that refuses a taken name: an empty
/// file reserves it, and the source replaces that file. `Ok(false)` leaves
/// the source where it was and the reservation gone.
fn rename_over_new_reservation(rename: &SourceRename<'_>) -> AppResult<bool> {
    // Reserve the name so a file that appeared since the destination was
    // checked is never replaced by the rename.
    // The reservation's mark, from its own handle: the name may already hold
    // another file by the time it is read again.
    let reservation = match Disk::process().open_blocking(rename.dest, Open::create_new()) {
        Ok(file) => file
            .mark()
            .ok()
            .map(|opened| name_mark_of(rename.dest, opened)),
        Err(error) => {
            tracing::debug!(
                error = %error,
                "import rename could not reserve the destination; trying the remaining lanes"
            );
            return Ok(false);
        }
    };
    if let Err(error) = rename_over_reservation(rename.source, rename.dest, rename.options) {
        return release_rename_reservation(rename, reservation.as_ref(), &error);
    }
    Ok(true)
}

/// Settles a rename that reported failure. The empty reservation is removed
/// only while the source is provably still in place: a network filesystem can
/// report failure for a rename that took effect, and the destination is then
/// the only copy of the output. Probes: the source's read, and one read of the
/// destination name, links not followed.
fn release_rename_reservation(
    rename: &SourceRename<'_>,
    reservation: Option<&Mark>,
    rename_error: &io::Error,
) -> AppResult<bool> {
    if let Err(source_error) = ensure_same_source(rename.source, rename.source_fingerprint) {
        return Err(AppError::ManualReconciliationRequired(format!(
            "renaming import source {} to {} reported failure ({rename_error}) but the source did not stay in place ({source_error}); nothing was removed",
            rename.source.display(),
            rename.dest.display()
        )));
    }
    let unused = is_unused_rename_reservation(rename.dest, reservation);
    match unused {
        None => {}
        Some(true) => {
            if let Err(error) = Disk::process().remove_blocking(rename.dest, Remove::File) {
                return Err(AppError::Repository(format!(
                    "failed to release destination reservation {}: {}",
                    rename.dest.display(),
                    error.words()
                )));
            }
        }
        Some(false) => {
            return Err(AppError::ManualReconciliationRequired(format!(
                "destination {} changed while the import source was being renamed into it; nothing was removed",
                rename.dest.display()
            )));
        }
    }
    tracing::debug!(
        error = %rename_error,
        "import rename is ineligible; trying the remaining lanes"
    );
    Ok(false)
}

/// Whether `dest` is still the empty regular file the rename lane reserved,
/// as the disk service tells a read of the name from the mark it was reserved
/// with: its numbers, or, where the volume numbered it anew, the record of
/// the reservation, its length and time. A reservation that kept no mark is
/// any empty file there. `None` when the name is gone. Probes: one read of
/// the name, and one more only where it is not the reservation, to tell a
/// name that is gone.
fn is_unused_rename_reservation(dest: &Path, reservation: Option<&Mark>) -> Option<bool> {
    let disk = Disk::process();
    let now = disk
        .fingerprint_blocking(dest)
        .ok()
        .filter(|now| match reservation {
            Some(reserved) => {
                reserved.numbers_say_one_file(now)
                    || disk.read_fits_record(now, &reserved.to_stored())
            }
            None => true,
        });
    if now.is_some_and(|now| now.kind() == Some(EntryKind::File) && now.is_len(0)) {
        return Some(true);
    }
    match disk.uncached_blocking(dest).exists() {
        Some(false) => None,
        _ => Some(false),
    }
}

/// An empty file at a library name that was last written less than this long
/// ago may be a name another operation reserved and has yet to fill. An older
/// one is nobody's.
const ABANDONED_EMPTY_FILE_AGE: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Whether an empty file is old enough to be an abandoned leftover. A file
/// whose time is unread, or ahead of this host's clock, is not.
fn is_abandoned_empty_file(mark: &disk::Mark) -> bool {
    mark.modified()
        .and_then(|modified| std::time::SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age >= ABANDONED_EMPTY_FILE_AGE)
}

fn reconcile_existing_destination(
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    size: u64,
    destination_guard: &ImportDestinationGuard,
    source_cleanup_required: bool,
    depth: VerificationDepth,
) -> AppResult<Option<ImportFileResult>> {
    let existing = match Disk::process().fingerprint_blocking(dest) {
        Ok(mark) => mark,
        Err(reading) if reading.exists() == Some(false) => return Ok(None),
        Err(reading) => {
            return Err(AppError::Repository(format!(
                "failed to inspect existing import destination {}: {}",
                dest.display(),
                reading.describe_absence()
            )));
        }
    };
    let Some(kind) = existing.kind() else {
        return Err(AppError::Repository(format!(
            "failed to inspect existing import destination {}: no kind was read",
            dest.display()
        )));
    };
    if source == dest {
        return library_file_result(
            source,
            dest,
            source_fingerprint,
            size,
            destination_guard,
            source_cleanup_required,
        )
        .map(Some);
    }
    if !matches!(kind, EntryKind::File | EntryKind::Symlink) {
        return Err(AppError::ManualReconciliationRequired(format!(
            "import destination conflict is not a regular file: {}",
            dest.display()
        )));
    }

    // A destination that names the source's own entry, through a linked or
    // mounted folder, another spelling, or a link that resolves to it, is the
    // library file already: nothing is placed and nothing is removed, and the
    // download client may later remove its entry but never its data. One
    // cheap look settles the plain cases here in every mode; a destination
    // with another name, such as a link an earlier import made, reads as
    // distinct without it. Where that look cannot rely on file numbers, a
    // move's source is set aside once the content matched, below; any other
    // import leaves the question open for its download's cleanup.
    match Disk::process().entry_alias_blocking(source, dest, &existing) {
        EntryAlias::Distinct => {}
        EntryAlias::Same => {
            return library_file_result(
                source,
                dest,
                source_fingerprint,
                size,
                destination_guard,
                source_cleanup_required,
            )
            .map(Some);
        }
        EntryAlias::CannotTell => {
            return Err(import_destination_alias_unknown(
                source,
                dest,
                "the source did not read",
            ));
        }
    }
    ensure_same_source(source, source_fingerprint)?;
    validate_import_destination_parent(destination_guard, dest)?;
    validate_import_destination_file(destination_guard)?;
    // An empty regular file at the destination holds nothing: it is what an
    // import that failed while it took the name leaves behind. It is removed
    // and the import goes on as if the name were free, but only for a source
    // that has content, never for a link, never for a file written within
    // the last hour, which may be a name another operation has reserved, and
    // only while the name still reads as that same empty file. A newer empty
    // file stops the import below, as any differing destination does.
    // Probes: one more stat of the name, and only on this path.
    if kind == EntryKind::File
        && existing.is_len(0)
        && size > 0
        && is_abandoned_empty_file(&existing)
    {
        let still_empty = Disk::process()
            .fingerprint_if_same_entry_blocking(dest, &existing)
            .is_some_and(|now| now.is_len(0));
        if !still_empty {
            return Err(AppError::ManualReconciliationRequired(format!(
                "import destination changed while it was inspected: {}",
                dest.display()
            )));
        }
        return match Disk::process().remove_blocking(dest, Remove::File) {
            Ok(_) => {
                tracing::info!(
                    dest = %dest.display(),
                    "removed an empty file at the import destination; the import takes its name"
                );
                Ok(None)
            }
            Err(error) => Err(AppError::ManualReconciliationRequired(format!(
                "import destination is an empty file that could not be removed: {}: {}",
                dest.display(),
                error.words()
            ))),
        };
    }
    // The existing destination is adopted, and a move's source later removed
    // beside it, only when the two hold the same content at the operator's
    // depth: at quick depth their lengths and live head and tail, at full
    // depth both read whole. A copy an earlier run kept at this name after
    // it failed its full check is therefore never adopted at full depth.
    // Probes: one open of each file and two stats of its handle; at full
    // depth each is read whole. The source's length is the one just
    // read, so a destination of the same content is of `size` bytes.
    match Disk::process().check_blocking(source, dest, disk_depth(depth)) {
        disk::Check::Same => {}
        disk::Check::Differs => {
            return Err(AppError::ManualReconciliationRefused {
                message: format!(
                    "import destination appeared with different content: {}",
                    dest.display()
                ),
                reason: scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS,
                facts: Vec::new(),
            });
        }
        disk::Check::Changed => {
            return Err(adoption_unread(
                source,
                dest,
                "a file changed while the two were compared",
            ));
        }
        disk::Check::Unread(said) => return Err(adoption_unread(source, dest, &said)),
    }
    // A destination of the same content that the cheap look called distinct
    // without file numbers to rely on, a link, or a path on a share, may
    // still be the source's own entry, and adopting it as a separate file
    // would let the download client remove the only copy. The filesystem
    // settles it: the source is set aside, the destination read, and the
    // source put back. A destination gone with it is the source's own entry;
    // one still there is separate. Adoption only, and only there: one read of
    // the source, two renames, one read of the destination, a second when it
    // is a link, and one listing of its folder unless both carry numbers on
    // one volume off a share.
    //
    // An import that keeps its source never sets it aside: the download may
    // be seeding, and its client must never see the file's name go. The
    // question is left open on the result instead, and a cleanup about to
    // remove the download's data settles it first.
    let source_mark = Disk::process()
        .fingerprint_blocking(source)
        .map_err(|_| import_destination_alias_unknown(source, dest, "the source did not read"))?;
    // Numbers that say one file, which the cheap look above found under a
    // separate name, are a second name of the source's file: settled with no
    // set-aside. Numbers that differ never show two entries apart, so any
    // other matched pair is told apart this way.
    let one_file = source_mark.numbers_say_one_file(&existing);
    let library_file_unsettled = !one_file && !source_cleanup_required;
    if source_cleanup_required && !one_file {
        match Disk::process().tell_apart_by_set_aside_checked_blocking(
            source,
            &source_mark,
            dest,
            &existing,
            disk_depth(depth),
        ) {
            AsideRemoval::Apart => {}
            AsideRemoval::SameEntry => {
                return library_file_result(
                    source,
                    dest,
                    source_fingerprint,
                    size,
                    destination_guard,
                    source_cleanup_required,
                )
                .map(Some);
            }
            other => aside_removal_result(source, dest, other)?,
        }
    }

    let source_cleanup = if source_cleanup_required {
        Some(ImportSourceCleanupGuard {
            adopted_destination_mark: Some(existing.to_stored()),
            ..cleanup_guard(source, dest, source_fingerprint, size, depth)?
        })
    } else {
        None
    };
    Ok(Some(ImportFileResult {
        strategy: if source_cleanup_required {
            ImportStrategy::Move
        } else {
            ImportStrategy::Copy
        },
        source_path: source.to_path_buf(),
        dest_path: dest.to_path_buf(),
        size_bytes: size,
        destination_disposition: ImportDestinationDisposition::AlreadyPresent,
        source_disposition: ImportSourceDisposition::Retained,
        source_cleanup,
        // This call copied nothing: the destination was already there and was
        // proved equal to the source by the sampled proof above.
        verification: None,
        library_file_unsettled,
        link_fallback: None,
    }))
}

/// Why an existing destination could not be compared with the source: the
/// file that does not read, with the reason its own read gives, so a source
/// or destination gone in the meantime is told as such. Each is read once
/// more, on this failure only.
fn adoption_unread(source: &Path, dest: &Path, said: &str) -> AppError {
    for (path, which) in [(source, "source"), (dest, "destination")] {
        if let Err(error) = recorded_content_proof(path) {
            return import_error_context(
                &error,
                format!(
                    "failed to prove import {which} content {}: {error}",
                    path.display()
                ),
            );
        }
    }
    AppError::Repository(format!(
        "failed to compare import destination {} with its source {}: {said}",
        dest.display(),
        source.display()
    ))
}

/// The destination is the source's own entry. The library row points at the
/// file as it stands; no cleanup guard is built, so no later step removes it.
fn library_file_result(
    source: &Path,
    dest: &Path,
    source_fingerprint: &ImportSourceFingerprint,
    size: u64,
    destination_guard: &ImportDestinationGuard,
    source_cleanup_required: bool,
) -> AppResult<ImportFileResult> {
    ensure_same_source(source, source_fingerprint)?;
    validate_import_destination_parent(destination_guard, dest)?;
    validate_import_destination_file(destination_guard)?;
    Ok(ImportFileResult {
        strategy: if source_cleanup_required {
            ImportStrategy::Move
        } else {
            ImportStrategy::Copy
        },
        source_path: source.to_path_buf(),
        dest_path: dest.to_path_buf(),
        size_bytes: size,
        destination_disposition: ImportDestinationDisposition::AlreadyPresent,
        source_disposition: ImportSourceDisposition::IsLibraryFile,
        source_cleanup: None,
        // Nothing was copied, and the file is compared with nothing: it is
        // the one file both names reach.
        verification: None,
        library_file_unsettled: false,
        link_fallback: None,
    })
}

fn copy_prepared_import_blocking(prepared: PreparedImportPlacement) -> AppResult<ImportFileResult> {
    let created = prepared.destination_guard.created_dirs.clone();
    pruned_on_failure(&created, copy_prepared_import_in(prepared))
}

fn copy_prepared_import_in(prepared: PreparedImportPlacement) -> AppResult<ImportFileResult> {
    // The fast lane read the source's mark; holding the source to that mark
    // costs only the fingerprint read here. A mark it did not carry, or one
    // that does not read back, is read again.
    let source_mark = match prepared.source_mark.as_deref().and_then(Mark::from_stored) {
        Some(mark) => {
            ensure_same_source(&prepared.source, &prepared.source_fingerprint)?;
            mark
        }
        None => same_source_mark(&prepared.source, &prepared.source_fingerprint)?,
    };
    validate_import_destination_parent(&prepared.destination_guard, &prepared.dest)?;
    ensure_import_destination_absent(&prepared.dest)?;
    let (verification, landed, content) = copy_regular_source_to_destination(
        &prepared.source,
        &prepared.dest,
        &prepared.source_fingerprint,
        &source_mark,
        prepared.size,
        prepared.options,
        prepared.verification_depth,
        prepared.progress.as_ref(),
        prepared.cancellation.as_ref(),
    )?;
    let copy_depth = prepared.verification_depth;
    validate_import_destination_guard_after_placement(
        &prepared.destination_guard,
        &prepared.source,
        &prepared.dest,
        Landed::Copy {
            placed: landed.as_ref(),
            source: &source_mark,
            depth: prepared.verification_depth,
            content: &content,
        },
    )?;
    finalize_imported_regular_destination(&prepared.dest, &prepared.options, &prepared.permissions);
    // The source-cleanup guard is only built once verification passed, so
    // An unproven copy therefore has no guard to remove
    // anything with.
    let mut result = finish_prepared_import(
        prepared,
        ImportStrategy::Copy,
        Landed::Copy {
            placed: landed.as_ref(),
            source: &source_mark,
            depth: copy_depth,
            content: &content,
        },
    )?;
    result.verification = Some(verification);
    Ok(result)
}

#[expect(
    clippy::too_many_arguments,
    reason = "single-process placement carries the same context the worker protocol splits across messages"
)]
fn import_hardlink_or_copy_blocking(
    source: PathBuf,
    dest: PathBuf,
    options: ImportFileOptions,
    verification_depth: VerificationDepth,
    source_cleanup_required: bool,
    expected_source: Option<ImportSourceSnapshot>,
    progress: Option<ImportFileTransferProgressSender>,
    permissions: ImportFilePermissions,
) -> AppResult<ImportFileResult> {
    let (source_fingerprint, source_mark, size, destination_guard) =
        prepare_marked_import_destination(&source, &dest, &permissions)?;
    let created = destination_guard.created_dirs.clone();
    let placed = (move || -> AppResult<ImportFileResult> {
        ensure_expected_source_snapshot(&source, &source_fingerprint, expected_source.as_ref())?;
        if let Some(existing) = reconcile_existing_destination(
            &source,
            &dest,
            &source_fingerprint,
            size,
            &destination_guard,
            source_cleanup_required,
            verification_depth,
        )? {
            return Ok(existing);
        }

        if let ImportSourceKind::Symlink { .. } = &source_fingerprint.kind {
            let made = import_symlink_source(&source, &dest, &source_fingerprint, size)?;
            validate_import_destination_guard_after_placement(
                &destination_guard,
                &source,
                &dest,
                Landed::Link(&made),
            )?;
            let source_cleanup = cleanup_guard_after_placement(
                source_cleanup_required,
                &source,
                &dest,
                &source_fingerprint,
                size,
                verification_depth,
                Landed::Link(&made),
            )?;
            return Ok(ImportFileResult {
                strategy: ImportStrategy::Symlink,
                source_path: source,
                dest_path: dest,
                size_bytes: size,
                destination_disposition: ImportDestinationDisposition::Created,
                source_disposition: ImportSourceDisposition::Retained,
                source_cleanup,
                verification: None,
                library_file_unsettled: false,
                link_fallback: None,
            });
        }

        let hardlink_uid_safe = source_uid_matches_scryer(&source, &source_fingerprint, &options);
        if !hardlink_uid_safe {
            tracing::info!(
                source = %source.display(),
                dest = %dest.display(),
                "skipping hardlink import because source uid differs from Scryer process uid"
            );
        }

        let mut link_fallback = None;
        if !force_cross_device_move(&options) && hardlink_uid_safe {
            let linked = hard_link_import_source(
                &source,
                &dest,
                &source_fingerprint,
                &source_mark,
                expected_source.as_ref().map(|snapshot| &snapshot.proof),
                verification_depth,
                &options,
            )?;
            #[cfg(test)]
            if matches!(linked, ImportLink::Proven)
                && let Some(after_linked) = options.after_hard_link
            {
                after_linked(&source, &dest);
            }
            // The source is read again whether or not the link proved. A link
            // that did not prove is already gone.
            let proven = matches!(linked, ImportLink::Proven);
            if !matches!(
                linked,
                ImportLink::NotPossible(..) | ImportLink::Failed(_) | ImportLink::Occupied
            ) && let Err(error) = ensure_same_source(&source, &source_fingerprint)
            {
                if proven {
                    return Err(took_back(
                        error,
                        &source,
                        &dest,
                        Landed::HardLink(&source_mark, verification_depth),
                    ));
                }
                return Err(error);
            }
            match linked {
                ImportLink::Proven => {
                    validate_import_destination_guard_after_placement(
                        &destination_guard,
                        &source,
                        &dest,
                        Landed::HardLink(&source_mark, verification_depth),
                    )?;
                    if file_permission_metadata_changes(&permissions)
                        && !Disk::process().is_on_network_share(&dest)
                    {
                        tracing::info!(
                            source = %source.display(),
                            dest = %dest.display(),
                            "applying import permissions to hardlink; metadata changes affect the shared download-side inode"
                        );
                    }
                    finalize_imported_regular_destination(&dest, &options, &permissions);
                    let source_cleanup = cleanup_guard_after_placement(
                        source_cleanup_required,
                        &source,
                        &dest,
                        &source_fingerprint,
                        size,
                        verification_depth,
                        Landed::HardLink(&source_mark, verification_depth),
                    )?;
                    return Ok(ImportFileResult {
                        strategy: ImportStrategy::HardLink,
                        source_path: source,
                        dest_path: dest,
                        size_bytes: size,
                        destination_disposition: ImportDestinationDisposition::Created,
                        source_disposition: ImportSourceDisposition::Retained,
                        source_cleanup,
                        verification: None,
                        library_file_unsettled: false,
                        link_fallback: None,
                    });
                }
                ImportLink::Unproven(LinkDoubt::Identity(mismatch)) => {
                    link_fallback = Some(LinkFallbackReport::unverifiable());
                    tracing::warn!(
                        dest = %dest.display(),
                        source_identity = %mark_label(&mismatch.source),
                        linked_identity = %mark_label(&mismatch.linked),
                        "hard link succeeded but the destination reports a different file identity; this filesystem does not expose stable file identity across paths (FUSE/sshfs, CIFS without serverino, mergerfs path-hash inodes), falling back to copy"
                    );
                }
                ImportLink::Unproven(LinkDoubt::Length(linked)) => {
                    link_fallback = Some(LinkFallbackReport::unverifiable());
                    match linked.size() {
                        Some(dest_len) => tracing::warn!(
                            "hard link size mismatch: source={} dest={}, falling back to copy",
                            size,
                            dest_len
                        ),
                        None => tracing::warn!(
                            "hard link created but dest stat failed: {}, falling back to copy",
                            linked.describe_absence()
                        ),
                    }
                }
                // Another writer's file holds the name; nothing is copied over
                // it, as a copy would only be refused when it lands.
                ImportLink::Occupied => return Err(import_destination_occupied(&dest)),
                ImportLink::UnprovenGone(words) => {
                    link_fallback = Some(LinkFallbackReport::unverifiable());
                    tracing::warn!(
                        "hard link did not prove and was already gone: {}, falling back to copy: {} -> {}",
                        words,
                        source.display(),
                        dest.display()
                    );
                }
                ImportLink::NotPossible(why, refusal) => {
                    // This entry point names no fate for the source: only a
                    // move says it is not needed.
                    if source_may_be_renamed(
                        why,
                        source_cleanup_required,
                        ImportSourceAfterImport::Kept,
                    ) && rename_source_into_place(&SourceRename {
                        source: &source,
                        dest: &dest,
                        options: &options,
                        permissions: &permissions,
                        source_fingerprint: &source_fingerprint,
                        destination_guard: &destination_guard,
                    })? {
                        return Ok(finish_renamed_source(source, dest, size));
                    }
                    let report = refusal.report(ImportLinkFallbackCause::NotPossible);
                    report.log(&source, &dest);
                    link_fallback = Some(report);
                }
                ImportLink::Failed(refusal) => {
                    if rename_after_failed_link(
                        &SourceRename {
                            source: &source,
                            dest: &dest,
                            options: &options,
                            permissions: &permissions,
                            source_fingerprint: &source_fingerprint,
                            destination_guard: &destination_guard,
                        },
                        source_cleanup_required,
                        ImportSourceAfterImport::Kept,
                    )? {
                        return Ok(finish_renamed_source(source, dest, size));
                    }
                    let report = refusal.report(ImportLinkFallbackCause::Failed);
                    report.log(&source, &dest);
                    link_fallback = Some(report);
                }
            }
        }

        let (verification, landed, content) = copy_regular_source_to_destination(
            &source,
            &dest,
            &source_fingerprint,
            &source_mark,
            size,
            options,
            verification_depth,
            progress.as_ref(),
            None,
        )?;
        validate_import_destination_guard_after_placement(
            &destination_guard,
            &source,
            &dest,
            Landed::Copy {
                placed: landed.as_ref(),
                source: &source_mark,
                depth: verification_depth,
                content: &content,
            },
        )?;
        finalize_imported_regular_destination(&dest, &options, &permissions);

        let source_cleanup = cleanup_guard_after_placement(
            source_cleanup_required,
            &source,
            &dest,
            &source_fingerprint,
            size,
            verification_depth,
            Landed::Copy {
                placed: landed.as_ref(),
                source: &source_mark,
                depth: verification_depth,
                content: &content,
            },
        )?;
        Ok(ImportFileResult {
            strategy: ImportStrategy::Copy,
            source_path: source,
            dest_path: dest,
            size_bytes: size,
            destination_disposition: ImportDestinationDisposition::Created,
            source_disposition: ImportSourceDisposition::Retained,
            source_cleanup,
            verification: Some(verification),
            library_file_unsettled: false,
            link_fallback: link_fallback.map(|report| report.fallback),
        })
    })();
    pruned_on_failure(&created, placed)
}

/// Single-process placement for callers that name no depth. They get full
/// verification: only the operator's preference may choose the quick floor.
fn import_file_blocking(
    source: PathBuf,
    dest: PathBuf,
    mode: ImportMode,
    options: ImportFileOptions,
    expected_source: Option<ImportSourceSnapshot>,
    progress: Option<ImportFileTransferProgressSender>,
    permissions: ImportFilePermissions,
) -> AppResult<ImportFileResult> {
    import_file_blocking_at_depth(
        source,
        dest,
        mode,
        options,
        VerificationDepth::Full,
        expected_source,
        progress,
        permissions,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "single-process placement carries the same context the worker protocol splits across messages"
)]
fn import_file_blocking_at_depth(
    source: PathBuf,
    dest: PathBuf,
    mode: ImportMode,
    options: ImportFileOptions,
    verification_depth: VerificationDepth,
    expected_source: Option<ImportSourceSnapshot>,
    progress: Option<ImportFileTransferProgressSender>,
    permissions: ImportFilePermissions,
) -> AppResult<ImportFileResult> {
    match mode {
        ImportMode::HardlinkOrCopy => import_hardlink_or_copy_blocking(
            source,
            dest,
            options,
            verification_depth,
            false,
            expected_source,
            progress,
            permissions,
        ),
        ImportMode::Move => import_hardlink_or_copy_blocking(
            source,
            dest,
            options,
            verification_depth,
            true,
            expected_source,
            progress,
            permissions,
        ),
    }
}

const IMPORT_FILE_WORKER_PROTOCOL_VERSION: u16 = 6;
static IMPORT_FILE_WORKER_NONCE: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum ImportFileWorkerRequest {
    Snapshot {
        version: u16,
        nonce: u64,
        source: PathBuf,
    },
    /// Whether the library file a re-run found is the import source's own
    /// entry: [`scryer_application::library_file_is_import_source_blocking`].
    IsSource {
        version: u16,
        nonce: u64,
        source: PathBuf,
        library_path: PathBuf,
        /// The operator's verification depth for the content check; a
        /// request without one checks at quick depth.
        #[serde(default)]
        depth: Option<VerificationDepth>,
    },
    Prepare {
        version: u16,
        nonce: u64,
        source: PathBuf,
        dest: PathBuf,
        mode: ImportMode,
        expected_source: Option<ImportSourceSnapshot>,
        permissions: ImportFilePermissions,
        /// Required: the parent always sends the resolved depth,
        /// and a request without one is rejected instead of being verified at
        /// whatever the type's default happens to be.
        verification_depth: VerificationDepth,
    },
    FastPlacement {
        version: u16,
        nonce: u64,
        prepared: PreparedImportPlacement,
    },
    Copy {
        version: u16,
        nonce: u64,
        prepared: PreparedImportPlacement,
    },
    Cleanup {
        version: u16,
        nonce: u64,
        guard: ImportSourceCleanupGuard,
        final_dest_path: PathBuf,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum ImportFileWorkerEvent {
    Stage {
        nonce: u64,
        stage: String,
    },
    Prepared {
        nonce: u64,
        prepared: PreparedImportPlacement,
    },
    CopyRequired {
        nonce: u64,
        volume_key: String,
        #[serde(default)]
        hard_link_identity_mismatch: Option<HardLinkIdentityMismatch>,
        /// The source's mark the fast lane read, stored, for the copy lane.
        #[serde(default)]
        source_mark: Option<String>,
        /// The hard link the fast lane tried and did not use.
        #[serde(default)]
        link_fallback: Option<LinkFallbackReport>,
    },
    Progress {
        nonce: u64,
        phase: ImportTransferPhase,
        bytes: u64,
        total_bytes: u64,
    },
    SnapshotFinished {
        nonce: u64,
        snapshot: ImportSourceSnapshot,
    },
    IsSourceFinished {
        nonce: u64,
        is_source: bool,
    },
    ImportFinished {
        nonce: u64,
        result: ImportFileResult,
    },
    /// The cleanup's checks passed; what is left holds no lane.
    CleanupProved {
        nonce: u64,
    },
    CleanupFinished {
        nonce: u64,
    },
    Error {
        nonce: u64,
        error: ImportFileWorkerError,
    },
}

/// Failure reported by the import file worker, with the variant the parent
/// needs preserved across the process boundary.
///
/// The parent decides between "park as Import Blocked" and "schedule an
/// automatic retry" by matching on `AppError::ManualReconciliationRequired`,
/// and treats `AppError::Canceled` as an operator stop rather than a failure,
/// so both must survive serialisation as themselves. Everything else the
/// worker's blocking functions produce is already `AppError::Repository`; any
/// other variant is carried as `Repository` with its rendered text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ImportFileWorkerError {
    Repository {
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        /// Where a failed copy was kept, for a failure that names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kept_path: Option<String>,
        /// Why the source could not be read, for a failure that says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_fault: Option<String>,
    },
    ManualReconciliationRequired {
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        /// Where a file was left for the operator, for a failure that names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kept_path: Option<String>,
    },
    Canceled {
        message: String,
    },
}

impl From<AppError> for ImportFileWorkerError {
    fn from(error: AppError) -> Self {
        let source_fault = error.import_source_fault();
        match error {
            AppError::ManualReconciliationRequired(message) => Self::ManualReconciliationRequired {
                message,
                reason: None,
                kept_path: None,
            },
            AppError::ManualReconciliationRefused {
                message,
                reason,
                facts,
            } => Self::ManualReconciliationRequired {
                message,
                reason: Some(reason.to_string()),
                kept_path: kept_path_of(facts),
            },
            AppError::Canceled(message) => Self::Canceled { message },
            AppError::Repository(message) | AppError::RepositoryFailure { message, .. } => {
                Self::Repository {
                    message,
                    reason: None,
                    kept_path: None,
                    source_fault: None,
                }
            }
            AppError::RepositoryFailed { message, reason } => Self::Repository {
                message,
                reason: Some(reason.to_string()),
                kept_path: None,
                source_fault: None,
            },
            AppError::RepositoryFailedWithFacts {
                message,
                reason,
                facts,
            } => Self::Repository {
                message,
                reason: Some(reason.to_string()),
                source_fault: source_fault.map(|fault| fault.code().to_string()),
                kept_path: kept_path_of(facts),
            },
            other => Self::Repository {
                message: other.to_string(),
                reason: None,
                kept_path: None,
                source_fault: None,
            },
        }
    }
}

/// The kept path among a failure's facts, if it names one.
fn kept_path_of(facts: Vec<RefusalFact>) -> Option<String> {
    facts.into_iter().find_map(|fact| match fact {
        RefusalFact {
            key: scryer_application::error_reasons::import::KEPT_PATH_FACT,
            value: RefusalFactValue::Text(path),
        } => Some(path),
        _ => None,
    })
}

impl From<io::Error> for ImportFileWorkerError {
    fn from(error: io::Error) -> Self {
        Self::Repository {
            message: format!("failed to write import worker event: {error}"),
            reason: Some(import_io_reason(&error).to_string()),
            kept_path: None,
            source_fault: None,
        }
    }
}

impl From<ImportFileWorkerError> for AppError {
    fn from(error: ImportFileWorkerError) -> Self {
        match error {
            ImportFileWorkerError::Repository {
                message,
                reason,
                kept_path,
                source_fault,
            } => {
                let Some(reason) = import_reason(reason.as_deref()) else {
                    return AppError::Repository(message);
                };
                let facts: Vec<RefusalFact> = kept_path
                    .map(|path| kept_path_fact(Path::new(&path)))
                    .into_iter()
                    .chain(
                        source_fault
                            .as_deref()
                            .and_then(ImportSourceFault::parse)
                            .map(import_source_fault_fact),
                    )
                    .collect();
                if facts.is_empty() {
                    AppError::RepositoryFailed { message, reason }
                } else {
                    AppError::RepositoryFailedWithFacts {
                        message,
                        reason,
                        facts,
                    }
                }
            }
            ImportFileWorkerError::ManualReconciliationRequired {
                message,
                reason,
                kept_path,
            } => match import_reason(reason.as_deref()) {
                Some(reason) => AppError::ManualReconciliationRefused {
                    message,
                    reason,
                    facts: kept_path
                        .map(|path| vec![kept_path_fact(Path::new(&path))])
                        .unwrap_or_default(),
                },
                None => AppError::ManualReconciliationRequired(message),
            },
            ImportFileWorkerError::Canceled { message } => AppError::Canceled(message),
        }
    }
}

/// The import reason a worker named, as this build knows it; `None` for one
/// it does not.
fn import_reason(reason: Option<&str>) -> Option<&'static str> {
    let reason = reason?;
    scryer_application::error_reasons::import::ALL
        .iter()
        .copied()
        .find(|known| *known == reason)
}

fn write_import_worker_event(
    output: &Arc<std::sync::Mutex<std::io::Stdout>>,
    event: &ImportFileWorkerEvent,
) -> io::Result<()> {
    let mut output = output
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    serde_json::to_writer(&mut *output, event).map_err(io::Error::other)?;
    output.write_all(b"\n")?;
    output.flush()
}

fn read_import_worker_request(
    input: &mut impl std::io::BufRead,
) -> Result<ImportFileWorkerRequest, String> {
    let mut line = String::new();
    if input
        .read_line(&mut line)
        .map_err(|error| error.to_string())?
        == 0
    {
        return Err("import worker control pipe closed".to_string());
    }
    serde_json::from_str(&line).map_err(|error| format!("invalid import worker request: {error}"))
}

fn import_worker_request_nonce(request: &ImportFileWorkerRequest) -> (u16, u64) {
    match request {
        ImportFileWorkerRequest::Snapshot { version, nonce, .. }
        | ImportFileWorkerRequest::IsSource { version, nonce, .. }
        | ImportFileWorkerRequest::Prepare { version, nonce, .. }
        | ImportFileWorkerRequest::FastPlacement { version, nonce, .. }
        | ImportFileWorkerRequest::Copy { version, nonce, .. }
        | ImportFileWorkerRequest::Cleanup { version, nonce, .. } => (*version, *nonce),
    }
}

fn start_import_worker_stdin_death_watch() {
    std::thread::spawn(|| {
        let stdin = std::io::stdin();
        let mut control = std::io::BufReader::new(stdin.lock());
        let mut line = String::new();
        if control.read_line(&mut line).is_err() || line.is_empty() {
            std::process::exit(3);
        }
    });
}

/// Run the hidden filesystem worker protocol. The host invokes this before
/// normal application startup so a blocked kernel filesystem call remains
/// independently killable.
pub fn run_import_file_worker() -> i32 {
    let stdin = std::io::stdin();
    let mut input = std::io::BufReader::new(stdin.lock());
    let output = Arc::new(std::sync::Mutex::new(std::io::stdout()));
    let request = match read_import_worker_request(&mut input) {
        Ok(request) => request,
        Err(error) => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Error {
                    nonce: 0,
                    error: ImportFileWorkerError::Repository {
                        message: error,
                        reason: None,
                        kept_path: None,
                        source_fault: None,
                    },
                },
            );
            return 2;
        }
    };
    let (version, nonce) = import_worker_request_nonce(&request);
    if version != IMPORT_FILE_WORKER_PROTOCOL_VERSION {
        let _ = write_import_worker_event(
            &output,
            &ImportFileWorkerEvent::Error {
                nonce,
                error: ImportFileWorkerError::Repository {
                    message: format!("unsupported import worker protocol version {version}"),
                    reason: None,
                    kept_path: None,
                    source_fault: None,
                },
            },
        );
        return 2;
    }
    drop(input);
    start_import_worker_stdin_death_watch();

    let result: Result<(), ImportFileWorkerError> = match request {
        ImportFileWorkerRequest::Snapshot { source, .. } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "snapshot".to_string(),
                },
            );
            snapshot_import_source_blocking(source)
                .map_err(ImportFileWorkerError::from)
                .and_then(|snapshot| {
                    write_import_worker_event(
                        &output,
                        &ImportFileWorkerEvent::SnapshotFinished { nonce, snapshot },
                    )
                    .map_err(ImportFileWorkerError::from)
                })
        }
        ImportFileWorkerRequest::IsSource {
            source,
            library_path,
            depth,
            ..
        } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "is_source".to_string(),
                },
            );
            scryer_application::library_file_is_import_source_blocking(
                &source,
                &library_path,
                depth.unwrap_or(VerificationDepth::Quick),
            )
            .map_err(ImportFileWorkerError::from)
            .and_then(|is_source| {
                write_import_worker_event(
                    &output,
                    &ImportFileWorkerEvent::IsSourceFinished { nonce, is_source },
                )
                .map_err(ImportFileWorkerError::from)
            })
        }
        ImportFileWorkerRequest::Cleanup {
            guard,
            final_dest_path,
            ..
        } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "cleanup".to_string(),
                },
            );
            prove_import_source_cleanup_blocking(
                guard,
                final_dest_path,
                ImportFileOptions::default(),
            )
            .and_then(|proved| {
                let _ = write_import_worker_event(
                    &output,
                    &ImportFileWorkerEvent::CleanupProved { nonce },
                );
                proved.finish_blocking()
            })
            .map_err(ImportFileWorkerError::from)
            .and_then(|()| {
                write_import_worker_event(
                    &output,
                    &ImportFileWorkerEvent::CleanupFinished { nonce },
                )
                .map_err(ImportFileWorkerError::from)
            })
        }
        ImportFileWorkerRequest::Prepare {
            source,
            dest,
            mode,
            expected_source,
            permissions,
            verification_depth,
            ..
        } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "prepare".to_string(),
                },
            );
            let source_cleanup_required = mode == ImportMode::Move;
            prepare_import_placement_blocking(
                source,
                dest,
                ImportFileOptions::default(),
                verification_depth,
                source_cleanup_required,
                expected_source,
                None,
                permissions,
            )
            .map_err(ImportFileWorkerError::from)
            .and_then(|prepared| {
                write_import_worker_event(
                    &output,
                    &ImportFileWorkerEvent::Prepared { nonce, prepared },
                )
                .map_err(ImportFileWorkerError::from)
            })
        }
        ImportFileWorkerRequest::FastPlacement { mut prepared, .. } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "fast_placement".to_string(),
                },
            );
            prepared.options = ImportFileOptions::default();
            prepared.progress = None;
            try_fast_import_placement_blocking(prepared)
                .map_err(ImportFileWorkerError::from)
                .and_then(|result| match result {
                    FastPlacementResult::Finished(result) => write_import_worker_event(
                        &output,
                        &ImportFileWorkerEvent::ImportFinished { nonce, result },
                    )
                    .map_err(ImportFileWorkerError::from),
                    FastPlacementResult::CopyRequired {
                        prepared,
                        hard_link_identity_mismatch,
                        link_fallback,
                    } => write_import_worker_event(
                        &output,
                        &ImportFileWorkerEvent::CopyRequired {
                            nonce,
                            volume_key: prepared.volume_key,
                            hard_link_identity_mismatch,
                            source_mark: prepared.source_mark,
                            link_fallback,
                        },
                    )
                    .map_err(ImportFileWorkerError::from),
                })
        }
        ImportFileWorkerRequest::Copy { mut prepared, .. } => {
            let _ = write_import_worker_event(
                &output,
                &ImportFileWorkerEvent::Stage {
                    nonce,
                    stage: "copy".to_string(),
                },
            );
            let (progress_tx, mut progress_rx) =
                tokio::sync::mpsc::unbounded_channel::<ImportFileTransferProgress>();
            let progress_output = output.clone();
            let progress_thread = std::thread::spawn(move || {
                while let Some(progress) = progress_rx.blocking_recv() {
                    let _ = write_import_worker_event(
                        &progress_output,
                        &ImportFileWorkerEvent::Progress {
                            nonce,
                            phase: progress.phase,
                            bytes: progress.bytes,
                            total_bytes: progress.total_bytes,
                        },
                    );
                }
            });
            prepared.options = ImportFileOptions::default();
            prepared.progress = Some(progress_tx);
            let outcome = copy_prepared_import_blocking(prepared)
                .map_err(ImportFileWorkerError::from)
                .and_then(|result| {
                    write_import_worker_event(
                        &output,
                        &ImportFileWorkerEvent::ImportFinished { nonce, result },
                    )
                    .map_err(ImportFileWorkerError::from)
                });
            let _ = progress_thread.join();
            outcome
        }
    };

    if let Err(error) = result {
        let _ = write_import_worker_event(&output, &ImportFileWorkerEvent::Error { nonce, error });
        return 1;
    }
    0
}

struct ImportFileWorkerSession {
    nonce: u64,
    child: Option<tokio::process::Child>,
    _stdin: tokio::process::ChildStdin,
    lines: tokio::io::Lines<tokio::io::BufReader<tokio::process::ChildStdout>>,
    last_stage: Option<String>,
    last_progress_phase: Option<String>,
    last_progress_bytes: u64,
}

fn import_file_stall_timeout() -> Duration {
    static TIMEOUT: OnceLock<Duration> = OnceLock::new();
    *TIMEOUT.get_or_init(|| {
        let raw = std::env::var(IMPORT_FILE_STALL_TIMEOUT_ENV).ok();
        let seconds = parse_import_file_stall_timeout(raw.as_deref());
        if raw.is_some()
            && raw
                .as_deref()
                .map(str::trim)
                .and_then(|value| value.parse::<u64>().ok())
                != Some(seconds)
        {
            tracing::warn!(
                key = IMPORT_FILE_STALL_TIMEOUT_ENV,
                value = raw.as_deref().unwrap_or_default(),
                seconds,
                "invalid or out-of-range import file stall timeout was adjusted"
            );
        }
        Duration::from_secs(seconds)
    })
}

fn parse_import_file_stall_timeout(raw: Option<&str>) -> u64 {
    match raw
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
    {
        Some(seconds) if seconds < MIN_IMPORT_FILE_STALL_TIMEOUT_SECONDS => {
            DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        }
        Some(seconds) if seconds > MAX_IMPORT_FILE_STALL_TIMEOUT_SECONDS => {
            MAX_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        }
        Some(seconds) => seconds,
        None => DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS,
    }
}

async fn spawn_import_file_worker(
    executable: &Path,
    request: &ImportFileWorkerRequest,
) -> AppResult<ImportFileWorkerSession> {
    use std::process::Stdio;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

    let nonce = import_worker_request_nonce(request).1;
    let mut child = tokio::process::Command::new(executable)
        .arg("__import-file-worker")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| {
            AppError::Repository(format!("failed to start import file worker: {error}"))
        })?;
    let mut stdin = child.stdin.take().ok_or_else(|| {
        AppError::Repository("import file worker stdin was unavailable".to_string())
    })?;
    let stdout = child.stdout.take().ok_or_else(|| {
        AppError::Repository("import file worker stdout was unavailable".to_string())
    })?;
    let mut payload = serde_json::to_vec(request).map_err(|error| {
        AppError::Repository(format!("failed to encode import worker request: {error}"))
    })?;
    payload.push(b'\n');
    stdin.write_all(&payload).await.map_err(|error| {
        AppError::Repository(format!("failed to send import worker request: {error}"))
    })?;
    stdin.flush().await.map_err(|error| {
        AppError::Repository(format!("failed to flush import worker request: {error}"))
    })?;
    Ok(ImportFileWorkerSession {
        nonce,
        child: Some(child),
        _stdin: stdin,
        lines: tokio::io::BufReader::new(stdout).lines(),
        last_stage: None,
        last_progress_phase: None,
        last_progress_bytes: 0,
    })
}

async fn hold_unconfirmed_import_worker(
    mut child: tokio::process::Child,
    reason: String,
) -> AppError {
    loop {
        tracing::error!(reason, pid = ?child.id(), "import file worker termination is unconfirmed; retaining import ownership");
        match child.try_wait() {
            Ok(Some(status)) => {
                return AppError::ManualReconciliationRequired(format!(
                    "filesystem worker termination was eventually confirmed ({status}); inspect source and destination before retrying"
                ));
            }
            Ok(None) => {}
            Err(error) => tracing::error!(
                reason,
                error = %error,
                pid = ?child.id(),
                "failed to check import file worker termination; retaining import ownership"
            ),
        }
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

async fn cancel_stalled_import_worker(session: &mut ImportFileWorkerSession) -> AppError {
    let mut child = session
        .child
        .take()
        .expect("active import worker session owns its child process");
    let pid = child.id();
    if let Err(error) = child.start_kill() {
        return hold_unconfirmed_import_worker(
            child,
            format!("failed to signal stalled worker {pid:?}: {error}"),
        )
        .await;
    }
    match tokio::time::timeout(Duration::from_secs(30), child.wait()).await {
        Ok(Ok(status)) => AppError::ManualReconciliationRequired(format!(
            "filesystem worker {pid:?} made no progress for {} seconds and was terminated ({status}); inspect source and destination before retrying",
            import_file_stall_timeout().as_secs()
        )),
        other => {
            let reason = format!("stalled worker {pid:?} kill could not be confirmed: {other:?}");
            hold_unconfirmed_import_worker(child, reason).await
        }
    }
}

async fn cancel_import_worker(session: &mut ImportFileWorkerSession) -> AppError {
    let mut child = session
        .child
        .take()
        .expect("active import worker session owns its child process");
    let pid = child.id();
    if let Err(error) = child.start_kill() {
        return hold_unconfirmed_import_worker(
            child,
            format!("failed to signal cancelled worker {pid:?}: {error}"),
        )
        .await;
    }
    match tokio::time::timeout(Duration::from_secs(30), child.wait()).await {
        Ok(Ok(status)) => AppError::canceled(format!(
            "filesystem worker {pid:?} was cancelled ({status})"
        )),
        other => {
            hold_unconfirmed_import_worker(
                child,
                format!("cancelled worker {pid:?} stop could not be confirmed: {other:?}"),
            )
            .await
        }
    }
}

async fn next_import_worker_event_or_cancel(
    session: &mut ImportFileWorkerSession,
    cancellation: Option<&scryer_application::ImportCancellation>,
) -> AppResult<ImportFileWorkerEvent> {
    let Some(cancellation) = cancellation else {
        return next_import_worker_event(session).await;
    };
    tokio::select! {
        biased;
        event = next_import_worker_event(session) => event,
        _ = cancellation.cancelled() => Err(cancel_import_worker(session).await),
    }
}

async fn wait_for_import_operation_or_cancel<T>(
    cancellation: Option<&scryer_application::ImportCancellation>,
    operation: impl std::future::Future<Output = T>,
) -> AppResult<T> {
    let Some(cancellation) = cancellation else {
        return Ok(operation.await);
    };
    tokio::select! {
        _ = cancellation.cancelled() => Err(AppError::canceled("import was cancelled before it started")),
        result = operation => Ok(result),
    }
}

async fn wait_for_import_worker_exit(
    session: &mut ImportFileWorkerSession,
    context: &str,
) -> AppResult<()> {
    let mut child = session
        .child
        .take()
        .expect("active import worker session owns its child process");
    match tokio::time::timeout(import_file_stall_timeout(), child.wait()).await {
        Ok(Ok(status)) if status.success() => Ok(()),
        Ok(Ok(status)) => Err(AppError::ManualReconciliationRequired(format!(
            "filesystem worker exited unexpectedly {context} ({status}); inspect source and destination"
        ))),
        Ok(Err(error)) => Err(AppError::ManualReconciliationRequired(format!(
            "filesystem worker exit could not be confirmed {context}: {error}; inspect source and destination"
        ))),
        Err(_) => {
            session.child = Some(child);
            Err(cancel_stalled_import_worker(session).await)
        }
    }
}

async fn next_import_worker_event(
    session: &mut ImportFileWorkerSession,
) -> AppResult<ImportFileWorkerEvent> {
    let timeout = import_file_stall_timeout();
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let line = match tokio::time::timeout_at(deadline, session.lines.next_line()).await {
            Ok(Ok(Some(line))) => line,
            Ok(Ok(None)) => {
                return Err(AppError::ManualReconciliationRequired(
                    "filesystem worker exited before reporting a verified result; inspect source and destination"
                        .to_string(),
                ));
            }
            Ok(Err(error)) => {
                return Err(AppError::ManualReconciliationRequired(format!(
                    "filesystem worker output failed: {error}; inspect source and destination"
                )));
            }
            Err(_) => return Err(cancel_stalled_import_worker(session).await),
        };
        let event: ImportFileWorkerEvent = serde_json::from_str(&line).map_err(|error| {
            AppError::ManualReconciliationRequired(format!(
                "filesystem worker returned invalid output: {error}; inspect source and destination"
            ))
        })?;
        let nonce = match &event {
            ImportFileWorkerEvent::Stage { nonce, .. }
            | ImportFileWorkerEvent::Prepared { nonce, .. }
            | ImportFileWorkerEvent::CopyRequired { nonce, .. }
            | ImportFileWorkerEvent::Progress { nonce, .. }
            | ImportFileWorkerEvent::SnapshotFinished { nonce, .. }
            | ImportFileWorkerEvent::IsSourceFinished { nonce, .. }
            | ImportFileWorkerEvent::ImportFinished { nonce, .. }
            | ImportFileWorkerEvent::CleanupProved { nonce }
            | ImportFileWorkerEvent::CleanupFinished { nonce }
            | ImportFileWorkerEvent::Error { nonce, .. } => *nonce,
        };
        if nonce != session.nonce {
            return Err(AppError::ManualReconciliationRequired(
                "filesystem worker response identity mismatch; inspect source and destination"
                    .to_string(),
            ));
        }
        match &event {
            ImportFileWorkerEvent::Stage { stage, .. } => {
                if session.last_stage.as_deref() == Some(stage) {
                    continue;
                }
                session.last_stage = Some(stage.clone());
            }
            ImportFileWorkerEvent::Progress { phase, bytes, .. } => {
                let phase = format!("{phase:?}");
                let phase_advanced = session.last_progress_phase.as_deref() != Some(&phase);
                if !phase_advanced && *bytes <= session.last_progress_bytes {
                    continue;
                }
                session.last_progress_phase = Some(phase);
                session.last_progress_bytes = *bytes;
            }
            _ => {}
        }
        return Ok(event);
    }
}

#[async_trait]
impl FileImporter for FsFileImporter {
    /// A location operation writes its own destination, then asks for the same
    /// modes an import would have applied. Best-effort for the same
    /// reason imports are: a filesystem that refuses a chmod or a chown is not
    /// a reason to fail a move whose bytes are already verified.
    async fn apply_placed_file_permissions(
        &self,
        path: &Path,
        permissions: &ImportFilePermissions,
    ) -> AppResult<()> {
        let path = path.to_path_buf();
        let permissions = permissions.clone();
        tokio::task::spawn_blocking(move || {
            apply_file_permissions_best_effort(&path, &permissions);
        })
        .await
        .map_err(|error| AppError::Repository(format!("permission task panicked: {error}")))
    }

    async fn apply_placed_directory_permissions(
        &self,
        path: &Path,
        permissions: &ImportFilePermissions,
    ) -> AppResult<()> {
        let path = path.to_path_buf();
        let permissions = permissions.clone();
        tokio::task::spawn_blocking(move || {
            apply_directory_permissions_best_effort(&path, &permissions);
        })
        .await
        .map_err(|error| AppError::Repository(format!("permission task panicked: {error}")))
    }

    async fn snapshot_import_source(&self, source: &Path) -> AppResult<ImportSourceSnapshot> {
        let _turn = SourceTurns::shared().take(source).await;
        if let Some(executable) = self.worker_for(&[source]) {
            let nonce = IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed);
            let request = ImportFileWorkerRequest::Snapshot {
                version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                nonce,
                source: source.to_path_buf(),
            };
            let mut session = spawn_import_file_worker(executable, &request).await?;
            loop {
                match next_import_worker_event(&mut session).await? {
                    ImportFileWorkerEvent::Stage { .. } => {}
                    ImportFileWorkerEvent::SnapshotFinished { snapshot, .. } => {
                        return Ok(snapshot);
                    }
                    ImportFileWorkerEvent::Error { error, .. } => {
                        return Err(error.into());
                    }
                    _ => {
                        return Err(AppError::ManualReconciliationRequired(
                            "filesystem worker returned an unexpected snapshot response"
                                .to_string(),
                        ));
                    }
                }
            }
        }
        let source = source.to_path_buf();

        tokio::task::spawn_blocking(move || snapshot_import_source_blocking(source))
            .await
            .map_err(|e| AppError::Repository(format!("import snapshot task panicked: {}", e)))?
    }

    async fn library_file_is_import_source(
        &self,
        source: &Path,
        library_path: &Path,
        depth: VerificationDepth,
    ) -> AppResult<bool> {
        // The set-aside test moves the source for a moment: no placement,
        // snapshot or cleanup of it runs meanwhile. With a worker executable
        // it runs in the worker process, as other import disk work does, so
        // a filesystem call that blocks can be killed with it.
        let _turn = SourceTurns::shared().take(source).await;
        if let Some(executable) = self.worker_for(&[source, library_path]) {
            let nonce = IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed);
            let request = ImportFileWorkerRequest::IsSource {
                version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                nonce,
                source: source.to_path_buf(),
                library_path: library_path.to_path_buf(),
                depth: Some(depth),
            };
            let mut session = spawn_import_file_worker(executable, &request).await?;
            loop {
                match next_import_worker_event(&mut session).await? {
                    ImportFileWorkerEvent::Stage { .. } => {}
                    ImportFileWorkerEvent::IsSourceFinished { is_source, .. } => {
                        return Ok(is_source);
                    }
                    ImportFileWorkerEvent::Error { error, .. } => {
                        return Err(error.into());
                    }
                    _ => {
                        return Err(AppError::ManualReconciliationRequired(
                            "filesystem worker returned an unexpected library file check response"
                                .to_string(),
                        ));
                    }
                }
            }
        }
        let (source, library_path) = (source.to_path_buf(), library_path.to_path_buf());
        tokio::task::spawn_blocking(move || {
            scryer_application::library_file_is_import_source_blocking(
                &source,
                &library_path,
                depth,
            )
        })
        .await
        .map_err(|error| AppError::Repository(format!("library file check failed: {error}")))?
    }

    async fn library_file_sameness_without_set_aside(
        &self,
        source: &Path,
        library_path: &Path,
        depth: VerificationDepth,
    ) -> AppResult<scryer_application::LibraryFileSameness> {
        // Reads only, but a source an earlier check set aside is put back
        // first, so no placement, snapshot or cleanup of it runs meanwhile.
        let _turn = SourceTurns::shared().take(source).await;
        let (source, library_path) = (source.to_path_buf(), library_path.to_path_buf());
        tokio::task::spawn_blocking(move || {
            scryer_application::library_file_sameness_without_set_aside_blocking(
                &source,
                &library_path,
                depth,
            )
        })
        .await
        .map_err(|error| AppError::Repository(format!("library file check failed: {error}")))?
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
    ) -> AppResult<ImportFileResult> {
        self.import_file_with_progress(source, dest, mode, expected_source, None)
            .await
    }

    async fn import_file_with_progress(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
    ) -> AppResult<ImportFileResult> {
        self.import_file_with_progress_and_permissions(
            source,
            dest,
            mode,
            expected_source,
            progress,
            &ImportFilePermissions::default(),
        )
        .await
    }

    async fn import_file_with_progress_and_permissions(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
    ) -> AppResult<ImportFileResult> {
        let _turn = SourceTurns::shared().take(source).await;
        let source = source.to_path_buf();
        let dest = dest.to_path_buf();
        let expected_source = expected_source.cloned();
        let permissions = permissions.clone();

        let started = Instant::now();
        let placed = tokio::task::spawn_blocking(move || {
            import_file_blocking(
                source,
                dest,
                mode,
                ImportFileOptions::default(),
                expected_source,
                progress,
                permissions,
            )
        })
        .await
        .map_err(|e| AppError::Repository(format!("import task panicked: {}", e)))?;
        if let Ok(result) = &placed {
            log_import_placement(result, started.elapsed());
        }
        placed
    }

    async fn import_file_with_execution_context(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
    ) -> AppResult<ImportFileResult> {
        // No depth was named, so the copy path proves at full depth: only the
        // operator's preference may choose the quick floor (never a
        // silent downgrade).
        self.place_import_file(
            source,
            dest,
            mode,
            expected_source,
            progress,
            permissions,
            context,
            VerificationDepth::Full,
        )
        .await
    }

    async fn import_file_verified_with_execution_context(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
        depth: VerificationDepth,
    ) -> AppResult<ImportFileResult> {
        self.place_import_file(
            source,
            dest,
            mode,
            expected_source,
            progress,
            permissions,
            context,
            depth,
        )
        .await
    }

    async fn remove_import_source_after_verified_import(
        &self,
        guard: ImportSourceCleanupGuard,
        final_dest_path: &Path,
    ) -> AppResult<()> {
        let _turn = SourceTurns::shared().take(&guard.source_path).await;
        let final_dest_path = final_dest_path.to_path_buf();

        tokio::task::spawn_blocking(move || {
            prove_import_source_cleanup_blocking(
                guard,
                final_dest_path,
                ImportFileOptions::default(),
            )
        })
        .await
        .map_err(|e| AppError::Repository(format!("import cleanup task panicked: {}", e)))??
        .finish()
        .await
    }

    async fn remove_import_source_after_verified_import_with_context(
        &self,
        guard: ImportSourceCleanupGuard,
        final_dest_path: &Path,
        context: &ImportFileExecutionContext,
    ) -> AppResult<()> {
        // Before any lane permit, as a placement takes it.
        let _turn = SourceTurns::shared().take(&guard.source_path).await;
        let client_key = context.client_lane_key().to_string();
        // The lane permit covers the proof, which reads the files. What
        // follows it is a rename or two, whose put-back may be retried for
        // thirty seconds; that wait holds only this source's turn, so the
        // client's other placements are not held behind it.
        let mut fast_permit = Some(
            self.placement
                .fast
                .acquire(&client_key, "move-cleanup")
                .await,
        );
        if let Some(executable) =
            self.worker_for(&[&guard.source_path, &guard.dest_path, final_dest_path])
        {
            let nonce = IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed);
            let request = ImportFileWorkerRequest::Cleanup {
                version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                nonce,
                guard,
                final_dest_path: final_dest_path.to_path_buf(),
            };
            let mut session = spawn_import_file_worker(executable, &request).await?;
            loop {
                match next_import_worker_event(&mut session).await? {
                    ImportFileWorkerEvent::Stage { .. } => {}
                    ImportFileWorkerEvent::CleanupProved { .. } => {
                        drop(fast_permit.take());
                    }
                    ImportFileWorkerEvent::CleanupFinished { .. } => return Ok(()),
                    ImportFileWorkerEvent::Error { error, .. } => {
                        return Err(error.into());
                    }
                    _ => {
                        return Err(AppError::ManualReconciliationRequired(
                            "filesystem worker returned an unexpected cleanup response; inspect source and destination"
                                .to_string(),
                        ));
                    }
                }
            }
        }
        let final_dest_path = final_dest_path.to_path_buf();
        let proved = tokio::task::spawn_blocking(move || {
            prove_import_source_cleanup_blocking(
                guard,
                final_dest_path,
                ImportFileOptions::default(),
            )
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("import cleanup task panicked: {error}"))
        })??;
        drop(fast_permit.take());
        proved.finish().await
    }
}

/// One line per imported file: how it reached the library path. Every
/// placement returns through a caller of this in the importing process,
/// whether a worker process or this one did the filesystem work.
fn log_import_placement(result: &ImportFileResult, elapsed: Duration) {
    let disk = Disk::process();
    tracing::info!(
        placement = ?result.placement(),
        strategy = result.strategy.as_str(),
        source_on_share = disk.is_on_network_share(&result.source_path),
        dest_on_share = disk.is_on_network_share(&result.dest_path),
        size_bytes = result.size_bytes,
        elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
        "import file placed"
    );
}

impl FsFileImporter {
    /// The one placement implementation. Both trait entry points land here; the
    /// only thing that varies is the depth the copy path proves at.
    #[expect(
        clippy::too_many_arguments,
        reason = "file placement keeps transfer, permission, source-snapshot, lane, and verification context explicit"
    )]
    async fn place_import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
        verification_depth: VerificationDepth,
    ) -> AppResult<ImportFileResult> {
        // Before any lane permit, as a cleanup takes it.
        let _turn = wait_for_import_operation_or_cancel(
            context.cancellation_token().as_ref(),
            SourceTurns::shared().take(source),
        )
        .await?;
        let started = Instant::now();
        let result = self
            .place_import_file_in_turn(
                source,
                dest,
                mode,
                expected_source,
                progress,
                permissions,
                context,
                verification_depth,
            )
            .await?;
        log_import_placement(&result, started.elapsed());
        Ok(result)
    }

    /// [`Self::place_import_file`] once the source's turn is held.
    #[expect(
        clippy::too_many_arguments,
        reason = "file placement keeps transfer, permission, source-snapshot, lane, and verification context explicit"
    )]
    async fn place_import_file_in_turn(
        &self,
        source: &Path,
        dest: &Path,
        mode: ImportMode,
        expected_source: Option<&ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
        verification_depth: VerificationDepth,
    ) -> AppResult<ImportFileResult> {
        let cancellation = context.cancellation_token();
        if let Some(executable) = self.worker_for(&[source, dest]) {
            let preparation_permit = wait_for_import_operation_or_cancel(
                cancellation.as_ref(),
                self.placement.acquire_preparation(),
            )
            .await?;
            let prepare_request = ImportFileWorkerRequest::Prepare {
                version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                nonce: IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed),
                source: source.to_path_buf(),
                dest: dest.to_path_buf(),
                mode,
                expected_source: expected_source.cloned(),
                permissions: permissions.clone(),
                verification_depth,
            };
            let mut session = spawn_import_file_worker(executable, &prepare_request).await?;
            let mut prepared = loop {
                match next_import_worker_event_or_cancel(&mut session, cancellation.as_ref())
                    .await?
                {
                    ImportFileWorkerEvent::Stage { .. } => {}
                    ImportFileWorkerEvent::Prepared { prepared, .. } => {
                        wait_for_import_worker_exit(&mut session, "after preparing import").await?;
                        break prepared;
                    }
                    ImportFileWorkerEvent::Error { error, .. } => {
                        return Err(error.into());
                    }
                    _ => {
                        return Err(AppError::ManualReconciliationRequired(
                            "filesystem worker returned an unexpected preparation response; inspect source and destination"
                                .to_string(),
                        ));
                    }
                }
            };
            drop(preparation_permit);
            self.placement.ready_fast_placement(
                &mut prepared,
                context.archive_workspace_source(),
                context.source_after_import(),
            );

            let client_key = context.client_lane_key().to_string();
            let mut fast_permit = Some(
                wait_for_import_operation_or_cancel(
                    cancellation.as_ref(),
                    self.placement.fast.acquire(&client_key, "fast"),
                )
                .await?,
            );
            context.mark_active_import_placing().await;
            let volume_key = prepared.volume_key.clone();
            let mut prepared = Some(prepared);
            let fast_request = ImportFileWorkerRequest::FastPlacement {
                version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                nonce: IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed),
                prepared: prepared
                    .as_ref()
                    .expect("prepared import is available before copy handoff")
                    .clone(),
            };
            let mut session = spawn_import_file_worker(executable, &fast_request).await?;
            let mut copy_permit = None;
            let mut copy_finalizing = false;
            let mut link_fallback = None;
            loop {
                match next_import_worker_event_or_cancel(
                    &mut session,
                    if copy_finalizing {
                        None
                    } else {
                        cancellation.as_ref()
                    },
                )
                .await?
                {
                    ImportFileWorkerEvent::Stage { .. } => {}
                    ImportFileWorkerEvent::Progress {
                        phase,
                        bytes,
                        total_bytes,
                        ..
                    } => {
                        if phase == ImportTransferPhase::Finalizing && copy_permit.is_some() {
                            copy_finalizing = true;
                            context.mark_active_import_finalizing().await;
                        }
                        if phase == ImportTransferPhase::Verifying {
                            drop(copy_permit.take());
                        }
                        if let Some(progress) = &progress {
                            let _ = progress.send(ImportFileTransferProgress {
                                phase,
                                bytes,
                                total_bytes,
                            });
                        }
                    }
                    ImportFileWorkerEvent::CopyRequired {
                        volume_key: reported_volume_key,
                        hard_link_identity_mismatch,
                        source_mark,
                        link_fallback: reported_link_fallback,
                        ..
                    } => {
                        if reported_volume_key != volume_key {
                            return Err(AppError::ManualReconciliationRequired(
                                "filesystem worker changed destination volume identity; inspect the destination before retrying"
                                    .to_string(),
                            ));
                        }
                        if let Some(mismatch) = &hard_link_identity_mismatch {
                            self.placement.record_hard_link_identity_mismatch(
                                &volume_key,
                                dest,
                                mismatch,
                            );
                        }
                        if let Some(report) = &reported_link_fallback {
                            report.log(source, dest);
                        }
                        link_fallback = reported_link_fallback;
                        wait_for_import_worker_exit(&mut session, "after requesting copy").await?;
                        drop(fast_permit.take());
                        tracing::debug!(
                            client_key = %opaque_lane_key(&client_key),
                            volume_key = %opaque_lane_key(&volume_key),
                            "released fast import lane before copy fallback"
                        );
                        copy_permit = Some(
                            wait_for_import_operation_or_cancel(
                                cancellation.as_ref(),
                                self.placement.copy.acquire_on(&copy_lane(&volume_key)),
                            )
                            .await?,
                        );
                        copy_finalizing = false;
                        context.mark_active_import_copying().await;
                        let copy_request = ImportFileWorkerRequest::Copy {
                            version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                            nonce: IMPORT_FILE_WORKER_NONCE.fetch_add(1, Ordering::Relaxed),
                            prepared: {
                                let mut prepared = prepared
                                    .take()
                                    .expect("prepared import is consumed once by copy handoff");
                                prepared.source_mark = source_mark;
                                prepared
                            },
                        };
                        session = spawn_import_file_worker(executable, &copy_request).await?;
                    }
                    ImportFileWorkerEvent::ImportFinished { result, .. } => {
                        drop(copy_permit);
                        return Ok(with_link_fallback(result, link_fallback.as_ref()));
                    }
                    ImportFileWorkerEvent::Error { error, .. } => {
                        return Err(error.into());
                    }
                    _ => {
                        return Err(AppError::ManualReconciliationRequired(
                            "filesystem worker returned an unexpected import response; inspect source and destination"
                                .to_string(),
                        ));
                    }
                }
            }
        }
        let source = source.to_path_buf();
        let dest = dest.to_path_buf();
        let expected_source = expected_source.cloned();
        let permissions = permissions.clone();
        let source_cleanup_required = mode == ImportMode::Move;
        let preparation_permit = wait_for_import_operation_or_cancel(
            cancellation.as_ref(),
            self.placement.acquire_preparation(),
        )
        .await?;
        let mut prepared = tokio::task::spawn_blocking(move || {
            prepare_import_placement_blocking(
                source,
                dest,
                ImportFileOptions::default(),
                verification_depth,
                source_cleanup_required,
                expected_source,
                progress,
                permissions,
            )
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("import preparation task panicked: {error}"))
        })??;
        drop(preparation_permit);

        let client_key = context.client_lane_key().to_string();
        let fast_permit = wait_for_import_operation_or_cancel(
            cancellation.as_ref(),
            self.placement.fast.acquire(&client_key, "fast"),
        )
        .await?;
        context.mark_active_import_placing().await;
        prepared.cancellation = cancellation.clone();
        self.placement.ready_fast_placement(
            &mut prepared,
            context.archive_workspace_source(),
            context.source_after_import(),
        );
        let fast_result =
            tokio::task::spawn_blocking(move || try_fast_import_placement_blocking(prepared))
                .await
                .map_err(|error| {
                    AppError::Repository(format!("fast import task panicked: {error}"))
                })??;

        match fast_result {
            FastPlacementResult::Finished(result) => Ok(result),
            FastPlacementResult::CopyRequired {
                mut prepared,
                hard_link_identity_mismatch,
                link_fallback,
            } => {
                let volume_key = prepared.volume_key.clone();
                if let Some(mismatch) = &hard_link_identity_mismatch {
                    self.placement.record_hard_link_identity_mismatch(
                        &volume_key,
                        &prepared.dest,
                        mismatch,
                    );
                }
                if let Some(report) = &link_fallback {
                    report.log(&prepared.source, &prepared.dest);
                }
                drop(fast_permit);
                tracing::debug!(
                    client_key = %opaque_lane_key(&client_key),
                    volume_key = %opaque_lane_key(&volume_key),
                    "released fast import lane before copy fallback"
                );
                report_import_transfer_progress(
                    prepared.progress.as_ref(),
                    ImportTransferPhase::Waiting,
                    0,
                    prepared.size,
                );
                let mut copy_permit = Some(
                    wait_for_import_operation_or_cancel(
                        cancellation.as_ref(),
                        self.placement.copy.acquire_on(&copy_lane(&volume_key)),
                    )
                    .await?,
                );
                context.mark_active_import_copying().await;
                let forward = prepared.progress.take();
                let (sender, mut receiver) =
                    tokio::sync::mpsc::unbounded_channel::<ImportFileTransferProgress>();
                prepared.progress = Some(sender);
                let mut task =
                    tokio::task::spawn_blocking(move || copy_prepared_import_blocking(prepared));
                let copied = loop {
                    tokio::select! {
                        result = &mut task => break result.map_err(|error| AppError::Repository(format!("copy import task panicked: {error}")))?,
                        Some(update) = receiver.recv() => {
                            if update.phase == ImportTransferPhase::Finalizing {
                                context.mark_active_import_finalizing().await;
                            }
                            if update.phase == ImportTransferPhase::Verifying {
                                drop(copy_permit.take());
                            }
                            if let Some(sender) = &forward { let _ = sender.send(update); }
                        }
                    }
                };
                copied.map(|result| with_link_fallback(result, link_fallback.as_ref()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_domain::ImportPlacement;

    /// What a copy of `path` as it now is would have streamed.
    fn content_of(path: &Path) -> disk::CopiedContent {
        let mut hasher = disk::ContentHasher::sampling();
        hasher.update(&std::fs::read(path).expect("read the file"));
        let (hashes, sample) = hasher.finalize_sampled();
        disk::CopiedContent::Whole {
            hashes,
            sample: sample.expect("a sampling hasher samples"),
        }
    }

    fn round_trip_worker_error(error: AppError) -> AppError {
        let event = ImportFileWorkerEvent::Error {
            nonce: 7,
            error: ImportFileWorkerError::from(error),
        };
        let line = serde_json::to_string(&event).expect("event serialises");
        match serde_json::from_str::<ImportFileWorkerEvent>(&line).expect("event parses") {
            ImportFileWorkerEvent::Error { nonce, error } => {
                assert_eq!(nonce, 7);
                AppError::from(error)
            }
            other => panic!("unexpected event {other:?}"),
        }
    }

    // The parent routes on these variants, so they must come back as
    // themselves after crossing the worker's stdout, not as repository text.
    #[test]
    fn worker_error_round_trip_preserves_routed_variants() {
        let detail = "import destination appeared with different content: /x";
        let error = round_trip_worker_error(AppError::ManualReconciliationRequired(detail.into()));
        assert!(
            matches!(&error, AppError::ManualReconciliationRequired(message) if message == detail),
            "got {error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!("manual reconciliation required: {detail}")
        );

        let error = round_trip_worker_error(AppError::canceled("operator stop"));
        assert!(matches!(&error, AppError::Canceled(message) if message == "operator stop"));

        let error = round_trip_worker_error(AppError::Repository("disk full".into()));
        assert!(
            matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } if message == "disk full")
        );
    }

    // Anything the worker's functions do not produce today still crosses as a
    // repository error carrying the rendered text, rather than failing to
    // serialise.
    #[test]
    fn worker_error_round_trip_flattens_unrouted_variants() {
        let rendered = AppError::Validation("bad request".into()).to_string();
        let error = round_trip_worker_error(AppError::Validation("bad request".into()));
        assert!(
            matches!(&error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } if *message == rendered),
            "got {error:?}"
        );
    }

    #[test]
    fn worker_error_round_trip_preserves_io_kind_without_reading_its_message() {
        use scryer_application::error_reasons::import;
        for (kind, reason) in [
            (io::ErrorKind::NotFound, import::FILE_NOT_FOUND),
            (io::ErrorKind::PermissionDenied, import::PERMISSION_DENIED),
            (io::ErrorKind::StorageFull, import::DISK_FULL),
            (io::ErrorKind::Other, import::IO_FAILED),
        ] {
            let error = io::Error::new(kind, "wording has no meaning");
            let result =
                round_trip_worker_error(import_io_error(&error, "context may change".into()));
            assert_eq!(result.reason(), Some(reason));
        }
    }

    /// Why the source could not be read crosses the worker's stdout beside the
    /// failure's reason, for every fault.
    #[test]
    fn worker_error_round_trip_preserves_the_source_fault() {
        use scryer_application::error_reasons::import;
        for fault in scryer_domain::ImportSourceFault::ALL {
            let error = import_io_error(&io::Error::other("detail"), "context".into())
                .with_import_source_fault(fault);
            let error = round_trip_worker_error(error);
            assert_eq!(error.import_source_fault(), Some(fault));
            assert_eq!(error.reason(), Some(import::IO_FAILED));
        }
        let plain = import_io_error(&io::Error::other("detail"), "context".into());
        assert_eq!(round_trip_worker_error(plain).import_source_fault(), None);
    }

    /// A refusal's import reason, and the path a failed copy was kept at,
    /// cross the worker's stdout as themselves; a reason this build does not
    /// know falls back to the bare failure.
    #[test]
    fn worker_error_round_trip_preserves_import_reasons_and_the_kept_path() {
        use scryer_application::error_reasons::import;
        let source = Path::new("/srv/fixture-media/downloads/sample.mkv");
        let dest = Path::new("/srv/fixture-media/library/Sample.Title.mkv");

        let error = round_trip_worker_error(import_destination_is_source(source, dest));
        assert!(error.requires_manual_reconciliation(), "{error:?}");
        assert_eq!(error.reason(), Some(import::DESTINATION_IS_SOURCE));

        for error in [
            import_destination_alias_unknown(source, dest, "the source did not read"),
            import_destination_occupied(dest),
        ] {
            let reason = error.reason();
            assert_eq!(round_trip_worker_error(error).reason(), reason);
        }

        let aside = Path::new("/synthetic/downloads/.scry-ia-000000000");
        let left = import_source_left_aside(source, dest, aside, "left aside");
        let error = round_trip_worker_error(left.clone());
        assert!(error.requires_manual_reconciliation(), "{error:?}");
        assert_eq!(error.reason(), Some(import::DESTINATION_ALIAS_UNKNOWN));
        assert_eq!(error.refusal_facts(), left.refusal_facts());
        assert_eq!(
            error.refusal_facts(),
            &[RefusalFact {
                key: import::KEPT_PATH_FACT,
                value: RefusalFactValue::Text(aside.display().to_string()),
            }]
        );

        let kept = AppError::RepositoryFailedWithFacts {
            message: "copy verification failed".into(),
            reason: import::COPY_KEPT_SOURCE_GONE,
            facts: vec![RefusalFact {
                key: import::KEPT_PATH_FACT,
                value: RefusalFactValue::Text(dest.display().to_string()),
            }],
        };
        let error = round_trip_worker_error(kept.clone());
        assert_eq!(error.reason(), Some(import::COPY_KEPT_SOURCE_GONE));
        assert_eq!(error.refusal_facts(), kept.refusal_facts());

        let unknown = ImportFileWorkerError::ManualReconciliationRequired {
            message: "x".into(),
            reason: Some("IMPORT_NOT_A_CODE_THIS_BUILD_KNOWS".into()),
            kept_path: None,
        };
        assert!(matches!(
            AppError::from(unknown),
            AppError::ManualReconciliationRequired(_)
        ));
    }

    #[test]
    fn worker_error_wire_shape_is_tagged_by_kind() {
        let error = ImportFileWorkerError::from(AppError::ManualReconciliationRequired("x".into()));
        let json = serde_json::to_value(&error).expect("serialises");
        assert_eq!(json["kind"], "manual_reconciliation_required");
        assert_eq!(json["message"], "x");
    }

    #[test]
    fn worker_prepare_request_requires_a_verification_depth() {
        let request = |depth: Option<&str>| {
            let mut value = serde_json::json!({
                "command": "prepare",
                "version": IMPORT_FILE_WORKER_PROTOCOL_VERSION,
                "nonce": 7,
                "source": "/synthetic/source.mkv",
                "dest": "/synthetic/library/destination.mkv",
                "mode": "hardlink_or_copy",
                "expected_source": null,
                "permissions": ImportFilePermissions::default(),
            });
            if let Some(depth) = depth {
                value["verification_depth"] = serde_json::json!(depth);
            }
            serde_json::from_value::<ImportFileWorkerRequest>(value)
        };

        assert!(
            request(None).is_err(),
            "a prepare request without a depth must not fall back to a default"
        );
        for (wire, expected) in [
            ("full", VerificationDepth::Full),
            ("quick", VerificationDepth::Quick),
        ] {
            match request(Some(wire)).expect("prepare request with depth parses") {
                ImportFileWorkerRequest::Prepare {
                    verification_depth, ..
                } => assert_eq!(verification_depth, expected),
                other => panic!("unexpected request: {other:?}"),
            }
        }
    }
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};
    use tracing_subscriber::fmt::MakeWriter;

    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn import_worker_limits_default_validate_and_clamp() {
        assert_eq!(parse_import_worker_limit(None, 2, 8), 2);
        assert_eq!(parse_import_worker_limit(Some(""), 2, 8), 2);
        assert_eq!(parse_import_worker_limit(Some("invalid"), 2, 8), 2);
        assert_eq!(parse_import_worker_limit(Some("0"), 2, 8), 2);
        assert_eq!(parse_import_worker_limit(Some(" 3 "), 2, 8), 3);
        assert_eq!(parse_import_worker_limit(Some("99"), 2, 8), 8);
    }

    #[test]
    fn import_file_stall_timeout_is_generous_and_clamped() {
        assert_eq!(
            parse_import_file_stall_timeout(None),
            DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        );
        assert_eq!(
            parse_import_file_stall_timeout(Some("")),
            DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        );
        assert_eq!(
            parse_import_file_stall_timeout(Some("invalid")),
            DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        );
        assert_eq!(
            parse_import_file_stall_timeout(Some("60")),
            DEFAULT_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        );
        assert_eq!(parse_import_file_stall_timeout(Some("3600")), 3600);
        assert_eq!(
            parse_import_file_stall_timeout(Some("999999")),
            MAX_IMPORT_FILE_STALL_TIMEOUT_SECONDS
        );
    }

    /// Returns once every task on the runtime is parked. Only valid on a
    /// paused clock: tokio advances paused time only when no task can run, so
    /// this sleep cannot complete while a spawned waiter still has work.
    async fn run_until_idle() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn copy_lanes_are_volume_scoped_and_do_not_block_fast_lanes() {
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let volume = tempfile::tempdir().expect("tempdir");
        let lane = Disk::process()
            .landing_volume_blocking(volume.path())
            .expect("volume");
        let first_copy = coordinator.copy.acquire_on(&lane).await;
        let second_copy = coordinator.copy.acquire_on(&lane).await;
        let third_copy = tokio::spawn({
            let copy = coordinator.copy.clone();
            async move { copy.acquire_on(&lane).await }
        });
        run_until_idle().await;
        assert!(
            !third_copy.is_finished(),
            "a third copy to one volume must wait"
        );

        let fast = tokio::time::timeout(
            Duration::from_secs(30),
            coordinator.fast.acquire("client-a", "fast"),
        )
        .await
        .expect("a hardlink lane must remain available while copies are blocked");

        drop(fast);
        drop(first_copy);
        let third_copy = tokio::time::timeout(Duration::from_secs(30), third_copy)
            .await
            .expect("waiting copy should start after one same-volume slot is released")
            .expect("copy waiter should not panic");
        drop(third_copy);
        drop(second_copy);
    }

    #[tokio::test(start_paused = true)]
    async fn fast_lanes_are_client_scoped() {
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let first = coordinator.fast.acquire("client-a", "fast").await;
        let same_client = tokio::spawn({
            let fast = coordinator.fast.clone();
            async move { fast.acquire("client-a", "fast").await }
        });
        run_until_idle().await;
        assert!(!same_client.is_finished());

        let other_client = tokio::time::timeout(
            Duration::from_secs(30),
            coordinator.fast.acquire("client-b", "fast"),
        )
        .await
        .expect("different clients should place fast imports concurrently");
        drop(other_client);
        drop(first);
        let same_client = tokio::time::timeout(Duration::from_secs(30), same_client)
            .await
            .expect("same client should continue after its lane is released")
            .expect("fast waiter should not panic");
        drop(same_client);
    }

    #[test]
    fn roots_on_the_same_physical_volume_share_a_copy_key() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source.mkv");
        std::fs::write(&source, b"video").expect("write source");
        let first = prepare_import_placement_blocking(
            source.clone(),
            temp.path().join("library-a/title.mkv"),
            ImportFileOptions::default(),
            VerificationDepth::default(),
            false,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("prepare first destination");
        let second = prepare_import_placement_blocking(
            source,
            temp.path().join("library-b/title.mkv"),
            ImportFileOptions::default(),
            VerificationDepth::default(),
            false,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("prepare second destination");
        assert_eq!(first.volume_key, second.volume_key);
        // The key in hand is the one the disk service gives the same folder,
        // so admission needs no probe of its own.
        let parent = Disk::process()
            .landing_volume_blocking(&temp.path().join("library-a"))
            .expect("destination parent");
        assert_eq!(first.volume_key, parent.to_stored());
        assert_eq!(
            copy_lane(&first.volume_key).to_stored(),
            first.volume_key,
            "the key reads back as the same lane"
        );
        assert_eq!(copy_lane("fixture-nonsense").to_stored(), "unknown-volume");
    }

    #[test]
    fn fast_handoff_preserves_a_destination_created_after_preparation() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, b"source").expect("write source");
        let prepared = prepare_import_placement_blocking(
            source,
            dest.clone(),
            ImportFileOptions::default(),
            VerificationDepth::default(),
            false,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("prepare destination");
        std::fs::write(&dest, b"foreign destination").expect("create racing destination");

        let error = match try_fast_import_placement_blocking(prepared) {
            Err(error) => error,
            Ok(_) => panic!("destination race must stop the handoff"),
        };
        assert!(error.to_string().contains("destination appeared"));
        assert_eq!(
            std::fs::read(&dest).expect("read destination"),
            b"foreign destination"
        );
    }

    #[test]
    fn copy_lane_revalidates_destination_after_wait() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, b"source").expect("write source");
        let prepared = prepare_import_placement_blocking(
            source,
            dest.clone(),
            ImportFileOptions::default(),
            VerificationDepth::default(),
            false,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("prepare destination");
        std::fs::write(&dest, b"foreign destination").expect("create racing destination");

        let error = copy_prepared_import_blocking(prepared)
            .expect_err("destination race must stop copy execution");
        assert!(error.to_string().contains("destination appeared"));
        assert_eq!(
            std::fs::read(&dest).expect("read destination"),
            b"foreign destination"
        );
    }

    const SYNTHETIC_PAYLOAD: &[u8] = b"synthetic video payload";

    fn hard_links_supported(dir: &Path) -> bool {
        let probe_source = dir.join("link-probe-source");
        let probe_link = dir.join("link-probe-link");
        std::fs::write(&probe_source, b"probe").expect("write link probe");
        let supported = std::fs::hard_link(&probe_source, &probe_link).is_ok();
        let _ = std::fs::remove_file(&probe_link);
        std::fs::remove_file(&probe_source).expect("remove link probe");
        supported
    }

    fn prepare_in_process(
        source: &Path,
        dest: &Path,
        options: ImportFileOptions,
        source_cleanup_required: bool,
    ) -> PreparedImportPlacement {
        prepare_import_placement_blocking(
            source.to_path_buf(),
            dest.to_path_buf(),
            options,
            VerificationDepth::default(),
            source_cleanup_required,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("prepare placement")
    }

    fn hard_link_attempts() -> usize {
        HARD_LINK_ATTEMPTS.with(std::cell::Cell::get)
    }

    /// Runs the fast lane the way the parent does and, when it hands off,
    /// records what it reported and lands the file through the copy lane.
    fn place_in_process(
        coordinator: &ImportPlacementCoordinator,
        mut prepared: PreparedImportPlacement,
        archive_workspace_source: bool,
    ) -> (ImportFileResult, Option<HardLinkIdentityMismatch>) {
        let source_after_import = prepared.source_after_import;
        coordinator.ready_fast_placement(
            &mut prepared,
            archive_workspace_source,
            source_after_import,
        );
        match try_fast_import_placement_blocking(prepared).expect("fast placement") {
            FastPlacementResult::Finished(result) => (result, None),
            FastPlacementResult::CopyRequired {
                prepared,
                hard_link_identity_mismatch,
                link_fallback,
            } => {
                assert!(
                    !prepared.dest.exists(),
                    "the copy lane must start from an absent destination"
                );
                if let Some(mismatch) = &hard_link_identity_mismatch {
                    coordinator.record_hard_link_identity_mismatch(
                        &prepared.volume_key,
                        &prepared.dest,
                        mismatch,
                    );
                }
                if let Some(report) = &link_fallback {
                    report.log(&prepared.source, &prepared.dest);
                }
                let result = copy_prepared_import_blocking(prepared).expect("copy lane");
                let result = with_link_fallback(result, link_fallback.as_ref());
                (result, hard_link_identity_mismatch)
            }
        }
    }

    #[cfg(unix)]
    fn assert_no_stray_link(source: &Path) {
        assert_eq!(
            std::fs::metadata(source).expect("source metadata").nlink(),
            1,
            "no link to the source may survive an unverifiable hard link"
        );
    }

    #[test]
    fn unverifiable_hard_link_identity_hands_import_to_copy_lane() {
        let temp = tempfile::tempdir().expect("tempdir");
        if !hard_links_supported(temp.path()) {
            return;
        }
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            force_hard_link_identity_mismatch: true,
            ..Default::default()
        };

        let attempts_before = hard_link_attempts();
        let (result, mismatch) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, options, false),
            false,
        );

        assert_eq!(hard_link_attempts(), attempts_before + 1);
        assert!(mismatch.is_some(), "the identity mismatch must be reported");
        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert!(result.verification.is_some());
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
        assert_eq!(
            std::fs::read(&source).expect("read source"),
            SYNTHETIC_PAYLOAD
        );
        #[cfg(unix)]
        assert_no_stray_link(&source);
        assert_eq!(result.placement(), ImportPlacement::Copy);
        assert_eq!(
            result.link_fallback.as_ref().map(|fallback| fallback.cause),
            Some(ImportLinkFallbackCause::Unverifiable)
        );
    }

    /// A platform error number that says nothing about whether a link can be
    /// made, as a disk that fails a link call for its own reasons gives.
    const LINK_ERROR: i32 = 5;

    #[test]
    fn a_failed_hard_link_is_copied_recorded_and_logged_once() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            link_answer: LinkAnswer::Fails(LINK_ERROR),
            ..Default::default()
        };

        let ((result, mismatch), logs) = capture_logs(|| {
            place_in_process(
                &coordinator,
                prepare_in_process(&source, &dest, options, false),
                false,
            )
        });

        assert!(mismatch.is_none());
        assert_eq!(result.placement(), ImportPlacement::Copy);
        assert!(result.verification.is_some());
        assert_eq!(
            result.link_fallback,
            Some(ImportLinkFallback {
                cause: ImportLinkFallbackCause::Failed,
                reason: disk::reason::DISK_OPERATION_FAILED.to_string(),
                os_error_code: Some(LINK_ERROR),
            })
        );
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
        assert_eq!(
            std::fs::read(&source).expect("read source"),
            SYNTHETIC_PAYLOAD
        );
        let warnings = logs
            .lines()
            .filter(|line| line.contains("hard link failed; handing import to copy lane"))
            .collect::<Vec<_>>();
        assert_eq!(warnings.len(), 1, "{logs}");
        let warning = warnings[0];
        assert!(warning.contains("WARN"), "{warning}");
        assert!(warning.contains("os_error_code=Some(5)"), "{warning}");
        let kind = io::Error::from_raw_os_error(LINK_ERROR).kind();
        assert!(
            warning.contains(&format!("error_kind={kind:?}")),
            "{warning}"
        );
        assert!(warning.contains("DISK_OPERATION_FAILED"), "{warning}");
        assert!(warning.contains(&source.display().to_string()), "{warning}");
        assert!(warning.contains(&dest.display().to_string()), "{warning}");
    }

    /// `EINVAL` on Linux and macOS, which some filesystems give for a link
    /// they do not take.
    const LINK_INVALID_ARGUMENT: i32 = 22;

    #[test]
    fn a_hard_link_refused_as_invalid_is_copied_and_logged_once_at_info() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            link_answer: LinkAnswer::NotPossible(LINK_INVALID_ARGUMENT),
            ..Default::default()
        };

        let ((result, mismatch), logs) = capture_logs(|| {
            place_in_process(
                &coordinator,
                prepare_in_process(&source, &dest, options, false),
                false,
            )
        });

        assert!(mismatch.is_none());
        assert_eq!(result.placement(), ImportPlacement::Copy);
        assert_eq!(
            result.link_fallback.as_ref().map(|fallback| fallback.cause),
            Some(ImportLinkFallbackCause::NotPossible)
        );
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
        let lines = logs
            .lines()
            .filter(|line| line.contains("hard link is not possible here"))
            .collect::<Vec<_>>();
        assert_eq!(lines.len(), 1, "{logs}");
        let line = lines[0];
        assert!(line.contains("INFO"), "{line}");
        assert!(
            line.contains(&format!("os_error_code=Some({LINK_INVALID_ARGUMENT})")),
            "{line}"
        );
        assert!(line.contains(&source.display().to_string()), "{line}");
        assert!(line.contains(&dest.display().to_string()), "{line}");
        assert!(!logs.contains("WARN"), "{logs}");
    }

    /// The error number a hard link across two volumes is refused with.
    const LINK_ACROSS_VOLUMES: i32 = 18;

    /// A download and a library folder, each with a neighbour that is not part
    /// of the import. The library's title folder is there already.
    struct DownloadFixture {
        _temp: tempfile::TempDir,
        downloads: PathBuf,
        library: PathBuf,
        source: PathBuf,
        dest: PathBuf,
    }

    const DOWNLOAD_NEIGHBOUR: &str = "Fixture.Movie.2000.nfo";
    const LIBRARY_NEIGHBOUR: &str = "Fixture Movie (2000) - Trailer.mkv";
    const DOWNLOAD_NAME: &str = "Fixture.Movie.2000.1080p.mkv";
    const LIBRARY_NAME: &str = "Fixture Movie (2000).mkv";

    impl DownloadFixture {
        fn new() -> Self {
            let temp = tempfile::tempdir().expect("tempdir");
            let downloads = temp.path().join("downloads/Fixture.Movie.2000.1080p");
            let library = temp.path().join("library/Fixture Movie (2000)");
            std::fs::create_dir_all(&downloads).expect("create downloads");
            std::fs::create_dir_all(&library).expect("create library");
            std::fs::write(downloads.join(DOWNLOAD_NEIGHBOUR), b"download neighbour")
                .expect("write download neighbour");
            std::fs::write(library.join(LIBRARY_NEIGHBOUR), b"library neighbour")
                .expect("write library neighbour");
            let source = downloads.join(DOWNLOAD_NAME);
            std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
            Self {
                dest: library.join(LIBRARY_NAME),
                _temp: temp,
                downloads,
                library,
                source,
            }
        }

        fn prepare(
            &self,
            options: ImportFileOptions,
            source_after_import: ImportSourceAfterImport,
        ) -> PreparedImportPlacement {
            let mut prepared = prepare_in_process(&self.source, &self.dest, options, false);
            prepared.source_after_import = source_after_import;
            prepared
        }

        fn place(
            &self,
            options: ImportFileOptions,
            source_after_import: ImportSourceAfterImport,
        ) -> ImportFileResult {
            let coordinator = ImportPlacementCoordinator::new(1, 2);
            place_in_process(
                &coordinator,
                self.prepare(options, source_after_import),
                false,
            )
            .0
        }

        fn names(folder: &Path) -> Vec<String> {
            let mut names = std::fs::read_dir(folder)
                .expect("list folder")
                .map(|entry| {
                    entry
                        .expect("folder entry")
                        .file_name()
                        .into_string()
                        .expect("fixture names are UTF-8")
                })
                .collect::<Vec<_>>();
            names.sort();
            names
        }

        /// Exactly the expected names on both sides, so no staged file is left,
        /// and every neighbour's bytes.
        fn assert_folders(&self, source_is_there: bool, dest_bytes: &[u8]) {
            let mut downloads = vec![DOWNLOAD_NEIGHBOUR.to_string()];
            if source_is_there {
                downloads.insert(0, DOWNLOAD_NAME.to_string());
                assert_eq!(
                    std::fs::read(&self.source).expect("read source"),
                    SYNTHETIC_PAYLOAD
                );
            }
            assert_eq!(Self::names(&self.downloads), downloads);
            assert_eq!(
                Self::names(&self.library),
                [LIBRARY_NEIGHBOUR.to_string(), LIBRARY_NAME.to_string()]
            );
            assert_eq!(std::fs::read(&self.dest).expect("read dest"), dest_bytes);
            assert_eq!(
                std::fs::read(self.downloads.join(DOWNLOAD_NEIGHBOUR)).expect("read neighbour"),
                b"download neighbour"
            );
            assert_eq!(
                std::fs::read(self.library.join(LIBRARY_NEIGHBOUR)).expect("read neighbour"),
                b"library neighbour"
            );
        }
    }

    fn link_not_taken() -> ImportFileOptions {
        ImportFileOptions {
            link_answer: LinkAnswer::NotPossible(LINK_INVALID_ARGUMENT),
            ..Default::default()
        }
    }

    fn assert_renamed(result: &ImportFileResult) {
        assert_eq!(result.strategy, ImportStrategy::Move);
        assert_eq!(result.placement(), ImportPlacement::Renamed);
        assert_eq!(
            result.source_disposition,
            ImportSourceDisposition::RenamedIntoPlace
        );
        assert_eq!(result.size_bytes, SYNTHETIC_PAYLOAD.len() as u64);
        assert!(result.source_cleanup.is_none());
        assert!(result.verification.is_none());
        assert!(result.link_fallback.is_none());
    }

    #[test]
    fn a_disposable_source_is_renamed_where_the_volume_takes_no_hard_link() {
        let fixture = DownloadFixture::new();

        let result = fixture.place(link_not_taken(), ImportSourceAfterImport::Disposable);

        assert_renamed(&result);
        fixture.assert_folders(false, SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn a_move_is_renamed_where_the_volume_takes_no_hard_link() {
        let fixture = DownloadFixture::new();

        let result = import_file_blocking(
            fixture.source.clone(),
            fixture.dest.clone(),
            ImportMode::Move,
            link_not_taken(),
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("move import");

        assert_renamed(&result);
        fixture.assert_folders(false, SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn a_kept_source_is_copied_where_the_volume_takes_no_hard_link() {
        let fixture = DownloadFixture::new();

        let result = fixture.place(link_not_taken(), ImportSourceAfterImport::Kept);

        assert_eq!(result.placement(), ImportPlacement::Copy);
        assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
        fixture.assert_folders(true, SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn a_disposable_source_on_another_volume_is_copied() {
        let across_volumes = ImportFileOptions {
            link_answer: LinkAnswer::AcrossVolumes(LINK_ACROSS_VOLUMES),
            ..Default::default()
        };
        let forced = ImportFileOptions {
            force_cross_device_move: true,
            ..link_not_taken()
        };
        for options in [across_volumes, forced] {
            let fixture = DownloadFixture::new();

            let result = fixture.place(options, ImportSourceAfterImport::Disposable);

            assert_eq!(result.placement(), ImportPlacement::Copy);
            assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
            fixture.assert_folders(true, SYNTHETIC_PAYLOAD);
        }
    }

    #[test]
    fn a_disposable_source_whose_rename_is_refused_is_copied() {
        let fixture = DownloadFixture::new();
        let options = ImportFileOptions {
            rename_fault: RenameFault::Refused,
            ..link_not_taken()
        };

        let result = fixture.place(options, ImportSourceAfterImport::Disposable);

        assert_eq!(result.placement(), ImportPlacement::Copy);
        fixture.assert_folders(true, SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn a_disposable_source_never_replaces_the_file_that_holds_its_name() {
        let fixture = DownloadFixture::new();
        let prepared = fixture.prepare(link_not_taken(), ImportSourceAfterImport::Disposable);
        std::fs::write(&fixture.dest, b"another file").expect("occupy the destination");
        assert!(try_fast_import_placement_blocking(prepared).is_err());
        fixture.assert_folders(true, b"another file");

        // The rename itself refuses a name taken after the checks before it.
        let fixture = DownloadFixture::new();
        let prepared = fixture.prepare(link_not_taken(), ImportSourceAfterImport::Disposable);
        std::fs::write(&fixture.dest, b"another file").expect("occupy the destination");
        assert!(!rename_source_into_place(&prepared.rename()).expect("the rename stands back"));
        fixture.assert_folders(true, b"another file");
    }

    #[test]
    fn a_disposable_source_is_still_hard_linked_where_a_link_is_possible() {
        let fixture = DownloadFixture::new();
        if !hard_links_supported(fixture._temp.path()) {
            return;
        }

        let result = fixture.place(
            ImportFileOptions::default(),
            ImportSourceAfterImport::Disposable,
        );

        assert_eq!(result.placement(), ImportPlacement::HardLink);
        assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
        fixture.assert_folders(true, SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn a_failed_hard_link_reaches_the_parent_over_the_worker_protocol() {
        let report = LinkRefusal {
            reason: disk::reason::DISK_OPERATION_FAILED,
            error_kind: io::ErrorKind::Other,
            os_error_code: Some(LINK_ERROR),
            words: "Input/output error".to_string(),
        }
        .report(ImportLinkFallbackCause::Failed);
        let event = ImportFileWorkerEvent::CopyRequired {
            nonce: 7,
            volume_key: "unknown-volume".to_string(),
            hard_link_identity_mismatch: None,
            source_mark: None,
            link_fallback: Some(report.clone()),
        };

        let line = serde_json::to_string(&event).expect("encode event");
        match serde_json::from_str::<ImportFileWorkerEvent>(&line).expect("decode event") {
            ImportFileWorkerEvent::CopyRequired { link_fallback, .. } => {
                assert_eq!(link_fallback, Some(report));
            }
            _ => panic!("the event must decode as a copy hand-off"),
        }
    }

    #[test]
    fn a_proven_hard_link_is_recorded_as_hard_linked() {
        let temp = tempfile::tempdir().expect("tempdir");
        if !hard_links_supported(temp.path()) {
            return;
        }
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let coordinator = ImportPlacementCoordinator::new(1, 2);

        let ((result, _), logs) = capture_logs(|| {
            place_in_process(
                &coordinator,
                prepare_in_process(&source, &dest, ImportFileOptions::default(), false),
                false,
            )
        });

        assert_eq!(result.placement(), ImportPlacement::HardLink);
        assert_eq!(result.link_fallback, None);
        assert!(!logs.contains("WARN"), "{logs}");
    }

    /// A source swapped, before it is hard linked, for a look-alike of the
    /// same length and modification time but other bytes no longer holds the
    /// sample the gate took of it: nothing is linked and both files are left
    /// as they are. A source the volume numbered anew with the same bytes, at
    /// another time, still holds that sample and is linked.
    #[test]
    fn a_hard_link_source_swapped_after_the_gate_is_held_to_the_gate_sample() {
        let swap_in = |source: &Path, bytes: &[u8], modified: SystemTime| {
            let twin = source.with_extension("swap");
            std::fs::write(&twin, bytes).expect("write twin");
            std::fs::File::options()
                .write(true)
                .open(&twin)
                .and_then(|file| file.set_modified(modified))
                .expect("set the twin's time");
            std::fs::rename(&twin, source).expect("swap the twin in");
        };
        for look_alike in [true, false] {
            let temp = tempfile::tempdir().expect("tempdir");
            if !hard_links_supported(temp.path()) {
                return;
            }
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("Sample.Title.mkv");
            let neighbour = temp.path().join("Sample.Other.mkv");
            std::fs::write(&source, b"synthetic video bytes").expect("write source");
            std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
            let gate = recorded_content_proof(&source).expect("gate sample");
            let (fingerprint, seen) = read_import_source_marked(&source).expect("read source");
            let modified = std::fs::metadata(&source)
                .and_then(|metadata| metadata.modified())
                .expect("time");
            if look_alike {
                swap_in(&source, b"other synthetic bytes", modified);
            } else {
                swap_in(
                    &source,
                    b"synthetic video bytes",
                    modified + Duration::from_secs(90),
                );
            }
            let source_bytes = std::fs::read(&source).expect("source");

            let linked = hard_link_import_source(
                &source,
                &dest,
                &fingerprint,
                &seen,
                Some(&gate),
                VerificationDepth::Quick,
                &ImportFileOptions::default(),
            );

            if look_alike {
                let error = linked.err().expect("a swapped source is not linked");
                assert!(matches!(error, AppError::Repository(_)), "{error:?}");
                assert!(!dest.exists(), "nothing is linked");
            } else {
                assert!(
                    matches!(linked, Ok(ImportLink::Proven)),
                    "a renumbered source with its bytes is linked"
                );
                assert_eq!(
                    std::fs::read(&dest).expect("dest"),
                    b"synthetic video bytes"
                );
            }
            assert_eq!(std::fs::read(&source).expect("source"), source_bytes);
            assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
        }
    }

    #[test]
    fn a_volume_with_unverifiable_link_identity_skips_the_hard_link() {
        let temp = tempfile::tempdir().expect("tempdir");
        if !hard_links_supported(temp.path()) {
            return;
        }
        let first_source = temp.path().join("first.mkv");
        let second_source = temp.path().join("second.mkv");
        std::fs::write(&first_source, SYNTHETIC_PAYLOAD).expect("write first source");
        std::fs::write(&second_source, SYNTHETIC_PAYLOAD).expect("write second source");
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let mismatching = ImportFileOptions {
            force_hard_link_identity_mismatch: true,
            ..Default::default()
        };
        let first = prepare_in_process(
            &first_source,
            &temp.path().join("library/first.mkv"),
            mismatching,
            false,
        );
        let volume_key = first.volume_key.clone();
        let _ = place_in_process(&coordinator, first, false);

        // The second placement links normally if attempted, so only the
        // remembered volume keeps it off the hard-link lane.
        let second_dest = temp.path().join("library/second.mkv");
        let second = prepare_in_process(
            &second_source,
            &second_dest,
            ImportFileOptions::default(),
            false,
        );
        assert_eq!(second.volume_key, volume_key);
        let attempts_before = hard_link_attempts();
        let (result, mismatch) = place_in_process(&coordinator, second, false);

        assert_eq!(
            hard_link_attempts(),
            attempts_before,
            "a remembered volume must not attempt a hard link"
        );
        assert!(mismatch.is_none());
        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert_eq!(
            std::fs::read(&second_dest).expect("read dest"),
            SYNTHETIC_PAYLOAD
        );
        #[cfg(unix)]
        assert_no_stray_link(&second_source);

        let fresh = ImportPlacementCoordinator::new(1, 2);
        let third_dest = temp.path().join("library/third.mkv");
        let (result, _) = place_in_process(
            &fresh,
            prepare_in_process(
                &second_source,
                &third_dest,
                ImportFileOptions::default(),
                false,
            ),
            false,
        );
        assert_eq!(
            result.strategy,
            ImportStrategy::HardLink,
            "another coordinator has not seen the volume"
        );
    }

    #[test]
    fn single_process_import_copies_when_hard_link_identity_is_unverifiable() {
        let temp = tempfile::tempdir().expect("tempdir");
        if !hard_links_supported(temp.path()) {
            return;
        }
        let source = temp.path().join("source.mkv");
        let dest = temp.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions {
                force_hard_link_identity_mismatch: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("import file");

        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
        assert_eq!(
            std::fs::read(&source).expect("read source"),
            SYNTHETIC_PAYLOAD
        );
        #[cfg(unix)]
        assert_no_stray_link(&source);
    }

    fn archive_workspace_fixture(temp: &Path) -> (PathBuf, PathBuf) {
        let title_dir = temp.join("Synthetic Show (2026)");
        let output_dir = title_dir.join(".scryer-ax-0123456789abcdef/out");
        std::fs::create_dir_all(&output_dir).expect("create workspace output");
        let source = output_dir.join("Synthetic.Show.S01E01.1080p.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write workspace output");
        let dest = title_dir.join("Season 01/Synthetic Show - S01E01 - 1080p.mkv");
        (source, dest)
    }

    #[test]
    fn archive_workspace_output_is_placed_by_rename() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());
        let coordinator = ImportPlacementCoordinator::new(1, 2);

        let attempts_before = hard_link_attempts();
        let (result, _) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, ImportFileOptions::default(), false),
            true,
        );

        assert_eq!(result.strategy, ImportStrategy::Move);
        assert_eq!(
            result.source_disposition,
            ImportSourceDisposition::RenamedIntoPlace
        );
        assert_eq!(hard_link_attempts(), attempts_before);
        assert!(result.source_cleanup.is_none());
        assert!(result.verification.is_none());
        assert!(!source.exists(), "the workspace file is moved, not linked");
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn archive_workspace_rename_failure_falls_through_to_the_link_lane() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            rename_fault: RenameFault::Refused,
            ..Default::default()
        };

        let (result, _) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, options, false),
            true,
        );

        assert!(matches!(
            result.strategy,
            ImportStrategy::HardLink | ImportStrategy::Copy
        ));
        assert_eq!(
            std::fs::read(&source).expect("read source"),
            SYNTHETIC_PAYLOAD
        );
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn move_imports_of_archive_workspace_output_are_placed_by_rename() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());
        let sibling = source.with_file_name("Synthetic.Show.S01E02.1080p.mkv");
        std::fs::write(&sibling, b"sibling payload").expect("write sibling output");
        let coordinator = ImportPlacementCoordinator::new(1, 2);

        let attempts_before = hard_link_attempts();
        let (result, _) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, ImportFileOptions::default(), true),
            true,
        );

        assert_eq!(result.strategy, ImportStrategy::Move);
        assert_eq!(
            result.source_disposition,
            ImportSourceDisposition::RenamedIntoPlace
        );
        assert!(
            result.source_cleanup.is_none(),
            "nothing is left at the source path for a guard to remove"
        );
        assert!(result.verification.is_none());
        assert_eq!(hard_link_attempts(), attempts_before);
        assert!(!source.exists(), "the workspace file is moved, not copied");
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
        assert_eq!(
            std::fs::read(&sibling).expect("read sibling"),
            b"sibling payload",
            "other extraction output is untouched"
        );
    }

    #[test]
    fn move_import_whose_rename_fails_keeps_the_cleanup_guard() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            rename_fault: RenameFault::Refused,
            ..Default::default()
        };

        let (result, _) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, options, true),
            true,
        );

        assert!(matches!(
            result.strategy,
            ImportStrategy::HardLink | ImportStrategy::Copy
        ));
        assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
        assert!(result.source_cleanup.is_some());
        assert!(source.exists(), "the cleanup guard owns source removal");
        assert_eq!(std::fs::read(&dest).expect("read dest"), SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn move_import_outside_an_extractor_workspace_keeps_the_cleanup_guard() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp
            .path()
            .join("downloads/Synthetic.Show.S01E01.1080p.mkv");
        std::fs::create_dir_all(source.parent().expect("parent")).expect("create downloads");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write download");
        let dest = temp
            .path()
            .join("library/Season 01/Synthetic Show - S01E01 - 1080p.mkv");
        let coordinator = ImportPlacementCoordinator::new(1, 2);

        let (result, _) = place_in_process(
            &coordinator,
            prepare_in_process(&source, &dest, ImportFileOptions::default(), true),
            false,
        );

        assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
        assert!(result.source_cleanup.is_some());
        assert!(source.exists(), "the cleanup guard owns source removal");
    }

    fn rename_lane_error(source: &Path, dest: &Path, fault: RenameFault) -> AppError {
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let options = ImportFileOptions {
            rename_fault: fault,
            ..Default::default()
        };
        let mut prepared = prepare_in_process(source, dest, options, true);
        coordinator.ready_fast_placement(&mut prepared, true, ImportSourceAfterImport::Kept);
        match try_fast_import_placement_blocking(prepared) {
            Ok(_) => panic!("the rename lane must stop the import"),
            Err(error) => error,
        }
    }

    #[test]
    fn renamed_archive_output_failing_its_check_is_left_in_place() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());

        let attempts_before = hard_link_attempts();
        let error = rename_lane_error(&source, &dest, RenameFault::DestinationReplacedAfterRename);

        assert!(
            matches!(error, AppError::ManualReconciliationRequired(_)),
            "{error}"
        );
        assert_eq!(hard_link_attempts(), attempts_before);
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            b"unrelated file",
            "the file the destination path now names is not moved"
        );
        assert!(
            !source.exists(),
            "nothing is moved back into the workspace, which is removed after the import"
        );
        assert_eq!(
            std::fs::read(dest.with_extension("moved-aside")).expect("read renamed output"),
            SYNTHETIC_PAYLOAD
        );
    }

    #[test]
    fn renamed_archive_output_replaced_with_same_size_requires_reconciliation() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());
        let attempts_before = hard_link_attempts();
        let error = rename_lane_error(
            &source,
            &dest,
            RenameFault::DestinationReplacedWithSameSizeAfterRename,
        );

        assert!(
            matches!(error, AppError::ManualReconciliationRequired(_)),
            "{error}"
        );
        assert!(
            error.to_string().contains("content does not match"),
            "{error}"
        );
        assert_eq!(hard_link_attempts(), attempts_before);
        assert_eq!(
            std::fs::read(&dest).expect("replacement preserved"),
            vec![b'x'; SYNTHETIC_PAYLOAD.len()]
        );
        assert_eq!(
            std::fs::read(dest.with_extension("moved-aside")).expect("output preserved"),
            SYNTHETIC_PAYLOAD
        );
        assert!(!source.exists(), "no file is moved back into the workspace");
    }

    #[test]
    fn rename_reported_failed_after_taking_effect_removes_nothing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());

        let attempts_before = hard_link_attempts();
        let error = rename_lane_error(&source, &dest, RenameFault::ReportedAfterTakingEffect);

        assert!(
            matches!(error, AppError::ManualReconciliationRequired(_)),
            "{error}"
        );
        assert_eq!(hard_link_attempts(), attempts_before);
        assert!(!source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            SYNTHETIC_PAYLOAD,
            "the only copy of the output stays at the destination"
        );
    }

    #[test]
    fn filled_rename_reservation_is_left_alone() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (source, dest) = archive_workspace_fixture(temp.path());

        let attempts_before = hard_link_attempts();
        let error = rename_lane_error(&source, &dest, RenameFault::RefusedAfterReservationFilled);

        assert!(
            matches!(error, AppError::ManualReconciliationRequired(_)),
            "{error}"
        );
        assert_eq!(hard_link_attempts(), attempts_before);
        assert_eq!(std::fs::read(&dest).expect("read dest"), b"another writer");
        assert_eq!(
            std::fs::read(&source).expect("read source"),
            SYNTHETIC_PAYLOAD
        );
    }

    /// A reservation the volume numbered anew, still empty and of its time,
    /// is still the reservation: releasing it raises no reconciliation. One
    /// another writer filled is not.
    #[test]
    fn a_renumbered_empty_reservation_is_still_the_reservation() {
        let temp = tempfile::tempdir().expect("tempdir");
        let dest = temp.path().join("Sample.Title.mkv");
        std::fs::write(&dest, b"").expect("reserve");
        let reserved = Disk::process()
            .fingerprint_blocking(&dest)
            .expect("read reservation");
        let modified = std::fs::metadata(&dest)
            .and_then(|metadata| metadata.modified())
            .expect("time");
        let twin = temp.path().join("reservation.twin");
        std::fs::write(&twin, b"").expect("write twin");
        std::fs::File::options()
            .write(true)
            .open(&twin)
            .and_then(|file| file.set_modified(modified))
            .expect("set the twin's time");
        std::fs::rename(&twin, &dest).expect("renumber the reservation");
        assert!(
            !reserved.numbers_say_one_file(&Disk::process().fingerprint_blocking(&dest).unwrap()),
            "the volume gave the reservation new numbers"
        );

        assert_eq!(
            is_unused_rename_reservation(&dest, Some(&reserved)),
            Some(true)
        );

        std::fs::write(&dest, b"another writer").expect("fill");
        assert_eq!(
            is_unused_rename_reservation(&dest, Some(&reserved)),
            Some(false)
        );
        assert_eq!(std::fs::read(&dest).expect("dest"), b"another writer");
    }

    #[derive(Clone)]
    struct SharedLogWriter {
        buffer: Arc<Mutex<Vec<u8>>>,
    }

    impl Write for SharedLogWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.buffer.lock().expect("lock log buffer").extend(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for SharedLogWriter {
        type Writer = SharedLogWriter;

        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    fn capture_logs<R>(f: impl FnOnce() -> R) -> (R, String) {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let subscriber = tracing_subscriber::fmt()
            .with_writer(SharedLogWriter {
                buffer: buffer.clone(),
            })
            .with_ansi(false)
            .with_max_level(tracing::Level::DEBUG)
            .without_time()
            .finish();

        let result = tracing::subscriber::with_default(subscriber, f);
        let logs = String::from_utf8(buffer.lock().expect("lock log buffer").clone())
            .expect("logs should be UTF-8");
        (result, logs)
    }

    #[tokio::test]
    async fn hardlink_or_copy_preserves_regular_source() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let result = FsFileImporter::new()
            .import_file(&source, &dest, ImportMode::HardlinkOrCopy, None)
            .await
            .expect("import file");

        assert_eq!(result.size_bytes, 16);
        assert!(matches!(
            result.strategy,
            ImportStrategy::HardLink | ImportStrategy::Copy
        ));
        assert!(result.source_cleanup.is_none());
        assert!(source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            b"fake video bytes"
        );
    }

    #[cfg(unix)]
    #[test]
    fn hardlink_permission_metadata_change_is_logged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let probe = dir.path().join("probe.mkv");
        if std::fs::hard_link(&source, &probe).is_err() {
            return;
        }
        std::fs::remove_file(&probe).expect("remove probe");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let (result, logs) = capture_logs(|| {
            import_file_blocking(
                source.clone(),
                dest,
                ImportMode::HardlinkOrCopy,
                ImportFileOptions::default(),
                None,
                None,
                ImportFilePermissions {
                    set_permissions_linux: true,
                    file_chmod: Some("640".to_string()),
                    folder_chmod: None,
                    chown_group: None,
                },
            )
        });
        let result = result.expect("import file");

        assert_eq!(result.strategy, ImportStrategy::HardLink);
        assert!(
            logs.contains("metadata changes affect the shared download-side inode"),
            "expected hardlink metadata log, got: {logs}"
        );
    }

    #[tokio::test]
    async fn snapshot_import_source_is_stable_for_regular_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");

        let importer = FsFileImporter::new();
        let snapshot = importer
            .snapshot_import_source(&source)
            .await
            .expect("snapshot source");
        let second_snapshot = importer
            .snapshot_import_source(&source)
            .await
            .expect("snapshot source again");

        assert_eq!(snapshot, second_snapshot);
        assert!(matches!(
            snapshot.identity.kind,
            ImportSourceIdentityKind::Regular
        ));
        assert_eq!(snapshot.proof.size_bytes, 16);
    }

    #[tokio::test]
    async fn import_file_rejects_replaced_regular_source_after_snapshot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let importer = FsFileImporter::new();
        let snapshot = importer
            .snapshot_import_source(&source)
            .await
            .expect("snapshot source");
        std::fs::write(&source, b"changed video bytes").expect("replace source");

        let error = importer
            .import_file(&source, &dest, ImportMode::HardlinkOrCopy, Some(&snapshot))
            .await
            .expect_err("changed source should fail import");

        assert!(
            error
                .to_string()
                .contains("import source changed after validation")
        );
        assert!(!dest.exists());
    }

    #[test]
    fn destination_guard_rejects_parent_replacement_after_approval() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let parent = dir.path().join("library");
        let dest = parent.join("Imported.Movie.mkv");
        let (_source_fingerprint, _size, guard) =
            prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                .expect("prepare destination");

        let old_parent = dir.path().join("library-old");
        std::fs::rename(&parent, &old_parent).expect("replace approved parent");
        std::fs::create_dir_all(&parent).expect("create replacement parent");
        std::fs::write(&dest, b"fake video bytes").expect("write destination");

        let error = validate_import_destination_guard(&guard, &dest)
            .expect_err("changed parent should be rejected");
        assert_eq!(
            error.reason(),
            Some(scryer_application::error_reasons::import::DESTINATION_PARENT_CHANGED)
        );
    }

    #[test]
    fn destination_guard_allows_child_creation_in_approved_parent() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let parent = dir.path().join("library");
        let dest = parent.join("Imported.Movie.mkv");
        let (_source_fingerprint, _size, guard) =
            prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                .expect("prepare destination");

        std::fs::write(&dest, b"fake video bytes").expect("write destination");

        validate_import_destination_guard(&guard, &dest)
            .expect("normal child creation should not change parent identity");
    }

    /// A destination folder that reports other numbers after the placement,
    /// as a union or FUSE mount does while a copy runs, with the placed file
    /// still at its name: the import stands.
    #[test]
    fn destination_guard_after_placement_accepts_a_renumbered_parent_holding_the_placed_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let parent = dir.path().join("library");
        let dest = parent.join("Imported.Movie.mkv");
        let (_source_fingerprint, _size, guard) =
            prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                .expect("prepare destination");

        std::fs::write(&dest, b"fake video bytes").expect("write placed destination");
        let source_mark = Disk::process()
            .fingerprint_blocking(&source)
            .expect("source mark");
        let placed = Disk::process().fingerprint_blocking(&dest).ok();
        // The folder gets new numbers; the placed file itself moves with its
        // name, so its mark still reads back through the path.
        let renumbered = dir.path().join("library-renumbered");
        std::fs::create_dir_all(&renumbered).expect("create renumbered parent");
        std::fs::rename(&dest, renumbered.join("Imported.Movie.mkv")).expect("carry placed file");
        std::fs::remove_dir(&parent).expect("remove approved parent");
        std::fs::rename(&renumbered, &parent).expect("renumber parent");
        assert_eq!(
            validate_import_destination_parent(&guard, &dest).expect("parent check"),
            ParentIdentity::Renumbered
        );

        validate_import_destination_guard_after_placement(
            &guard,
            &source,
            &dest,
            Landed::Copy {
                placed: placed.as_ref(),
                source: &source_mark,
                depth: VerificationDepth::Quick,
                content: &content_of(&source),
            },
        )
        .expect("a renumbered parent that still holds the placed file is accepted");
        assert_eq!(
            std::fs::read(&dest).expect("read destination"),
            b"fake video bytes"
        );
    }

    /// The mount renumbers the placed file as well, so its mark does not read
    /// back: the destination is held to the bytes the copy streamed, at both
    /// depths.
    #[test]
    fn destination_guard_after_placement_proves_a_renumbered_copy_by_its_content() {
        for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
            let dir = tempfile::tempdir().expect("tempdir");
            let source = dir.path().join("source.mkv");
            std::fs::write(&source, b"fake video bytes").expect("write source");
            let parent = dir.path().join("library");
            let dest = parent.join("Imported.Movie.mkv");
            let (_source_fingerprint, _size, guard) =
                prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                    .expect("prepare destination");

            std::fs::write(&dest, b"fake video bytes").expect("write placed destination");
            let source_mark = Disk::process()
                .fingerprint_blocking(&source)
                .expect("source mark");
            let placed = Disk::process().fingerprint_blocking(&dest).ok();
            // Folder and file are both new objects holding the same bytes. They
            // are made while the originals still exist, so the file system
            // cannot hand them the originals' numbers again.
            let renumbered = dir.path().join("library-renumbered");
            std::fs::create_dir_all(&renumbered).expect("create renumbered parent");
            std::fs::write(renumbered.join("Imported.Movie.mkv"), b"fake video bytes")
                .expect("write renumbered file");
            std::fs::remove_file(&dest).expect("remove placed file");
            std::fs::remove_dir(&parent).expect("remove approved parent");
            std::fs::rename(&renumbered, &parent).expect("renumber parent");
            assert_eq!(
                validate_import_destination_parent(&guard, &dest).expect("parent check"),
                ParentIdentity::Renumbered
            );

            validate_import_destination_guard_after_placement(
                &guard,
                &source,
                &dest,
                Landed::Copy {
                    placed: placed.as_ref(),
                    source: &source_mark,
                    depth,
                    content: &content_of(&source),
                },
            )
            .expect("a renumbered copy holding the streamed bytes is accepted");
        }
    }

    #[test]
    fn destination_guard_after_placement_preserves_files_when_parent_changed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let parent = dir.path().join("library");
        let dest = parent.join("Imported.Movie.mkv");
        let (_source_fingerprint, _size, guard) =
            prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                .expect("prepare destination");

        std::fs::write(&dest, b"placed video bytes").expect("write placed destination");
        let source_mark = Disk::process()
            .fingerprint_blocking(&source)
            .expect("source mark");
        let placed = Disk::process().fingerprint_blocking(&dest).ok();
        let old_parent = dir.path().join("library-old");
        std::fs::rename(&parent, &old_parent).expect("replace approved parent");
        std::fs::create_dir_all(&parent).expect("create replacement parent");
        std::fs::write(&dest, b"replacement parent bytes").expect("write replacement occupant");

        let error = validate_import_destination_guard_after_placement(
            &guard,
            &source,
            &dest,
            Landed::Copy {
                placed: placed.as_ref(),
                source: &source_mark,
                depth: VerificationDepth::Quick,
                content: &content_of(&source),
            },
        )
        .expect_err("changed parent should be rejected");
        assert_eq!(
            error.reason(),
            Some(scryer_application::error_reasons::import::DESTINATION_PARENT_CHANGED)
        );
        assert_eq!(
            std::fs::read(old_parent.join("Imported.Movie.mkv")).expect("read placed destination"),
            b"placed video bytes"
        );
        assert_eq!(
            std::fs::read(&dest).expect("read replacement occupant"),
            b"replacement parent bytes"
        );
    }

    /// A destination that fails its check is taken back only while it is
    /// still what the import placed: a folder, or a socket someone else put
    /// at the name, is kept, and the check's own failure is reported.
    #[cfg(unix)]
    #[test]
    fn destination_guard_after_placement_keeps_what_the_import_did_not_place() {
        for socket in [false, true] {
            let dir = tempfile::tempdir().expect("tempdir");
            let source = dir.path().join("source.mkv");
            std::fs::write(&source, b"fake video bytes").expect("write source");
            let parent = dir.path().join("library");
            let dest = parent.join("Imported.Movie.mkv");
            let (_source_fingerprint, _size, guard) =
                prepare_import_destination(&source, &dest, &ImportFilePermissions::default())
                    .expect("prepare destination");
            std::fs::write(&dest, b"placed video bytes").expect("write placed destination");
            let source_mark = Disk::process()
                .fingerprint_blocking(&source)
                .expect("source mark");
            let placed = Disk::process().fingerprint_blocking(&dest).ok();
            // Moved aside, not removed, so its file number stays taken and
            // what is put at the name next cannot be numbered as it was.
            std::fs::rename(&dest, dir.path().join("placed-aside.mkv"))
                .expect("move the placed file aside");
            let _listener = match socket {
                true => Some(std::os::unix::net::UnixListener::bind(&dest).expect("bind socket")),
                false => {
                    std::fs::create_dir(&dest).expect("create non-file destination");
                    None
                }
            };

            let error = validate_import_destination_guard_after_placement(
                &guard,
                &source,
                &dest,
                Landed::Copy {
                    placed: placed.as_ref(),
                    source: &source_mark,
                    depth: VerificationDepth::Quick,
                    content: &content_of(&source),
                },
            )
            .expect_err("a destination that is not a file is rejected");
            assert!(
                error
                    .to_string()
                    .contains("import destination is not a file or symlink")
            );
            assert!(
                std::fs::symlink_metadata(&dest).is_ok(),
                "what the import did not place is kept"
            );
        }
    }

    #[test]
    fn identical_existing_destination_is_reconciled_without_overwrite() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");
        std::fs::create_dir_all(dest.parent().expect("parent")).expect("create library");
        std::fs::write(&source, b"same video bytes").expect("write source");
        std::fs::write(&dest, b"same video bytes").expect("write destination");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions::default(),
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("reconcile identical destination");

        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert_eq!(std::fs::read(&source).expect("source"), b"same video bytes");
        assert_eq!(
            std::fs::read(&dest).expect("destination"),
            b"same video bytes"
        );
    }

    /// The shape the application layer accepts from a move: a source cleanup
    /// guard, beside a verification that permits removal when there is one,
    /// or a rename or the library file itself, which need neither.
    #[cfg(unix)]
    fn application_accepts_move(result: &ImportFileResult) -> bool {
        match result.source_disposition {
            ImportSourceDisposition::RenamedIntoPlace | ImportSourceDisposition::IsLibraryFile => {
                result.source_cleanup.is_none() && result.verification.is_none()
            }
            _ => {
                result.source_cleanup.is_some()
                    && result
                        .verification
                        .as_ref()
                        .is_none_or(|verification| verification.permits_source_removal())
            }
        }
    }

    /// How a move onto an existing destination ended.
    #[cfg(unix)]
    #[derive(Debug, PartialEq, Eq)]
    enum MoveEnding {
        /// The source was removed beside a destination that is another entry.
        Moved,
        /// The destination is the source's own entry: the import is done on
        /// it and nothing is removed, whether placement saw that or the
        /// cleanup did, which a deferred cleanup ends the same way.
        LibraryFile,
    }

    /// Moves a source onto a destination `arrange` made beside it, equal in
    /// content, and finishes the move as the application does. Says how the
    /// import ended, and what then reads through each name.
    #[cfg(unix)]
    fn move_onto_existing(
        arrange: &dyn Fn(&Path, &Path) -> PathBuf,
    ) -> (
        MoveEnding,
        Option<Vec<u8>>,
        Option<Vec<u8>>,
        tempfile::TempDir,
    ) {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("downloads").join("source.mkv");
        std::fs::create_dir_all(source.parent().expect("parent")).expect("downloads");
        std::fs::write(&source, b"only video bytes").expect("write source");
        let dest = arrange(dir.path(), &source);
        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions::default(),
            None,
            None,
            ImportFilePermissions::default(),
        );
        let finished = result.and_then(|result| {
            assert!(application_accepts_move(&result), "{result:?}");
            if result.source_disposition == ImportSourceDisposition::IsLibraryFile {
                return Ok(MoveEnding::LibraryFile);
            }
            let guard = result.source_cleanup.clone().expect("a move guard");
            remove_import_source_after_verified_import_blocking(
                guard,
                dest.clone(),
                ImportFileOptions::default(),
            )
            .map(|()| MoveEnding::Moved)
        });
        let ending = match finished {
            Ok(ending) => ending,
            Err(error) => {
                assert!(error.requires_manual_reconciliation(), "{error:?}");
                assert_eq!(
                    error.reason(),
                    Some(scryer_application::error_reasons::import::DESTINATION_IS_SOURCE),
                    "{error:?}"
                );
                MoveEnding::LibraryFile
            }
        };
        assert!(
            !disk::aside_path_for(&source).exists(),
            "nothing is left at the set-aside name"
        );
        let kept = std::fs::read(&source).ok();
        let through_dest = std::fs::read(&dest).ok();
        (ending, kept, through_dest, dir)
    }

    /// A destination that names the source's own entry is not a copy of it:
    /// a move that removed the source would leave nothing behind, so the
    /// import ends on that file and both names are kept.
    #[cfg(unix)]
    #[test]
    fn a_destination_that_names_the_source_itself_never_lets_a_move_remove_it() {
        let bytes = Some(b"only video bytes".to_vec());
        let library = |root: &Path| {
            let library = root.join("library");
            std::fs::create_dir_all(&library).expect("library");
            library
        };

        // A symlink to the source.
        let (ending, kept, through_dest, _dir) = move_onto_existing(&|root, source| {
            let dest = library(root).join("Imported.Movie.mkv");
            std::os::unix::fs::symlink(source, &dest).expect("symlink");
            dest
        });
        assert_eq!(ending, MoveEnding::LibraryFile, "a symlink to the source");
        assert_eq!((kept, through_dest), (bytes.clone(), bytes.clone()));

        // The source's own name, reached through a symlinked folder.
        let (ending, kept, through_dest, _dir) = move_onto_existing(&|root, source| {
            let alias = root.join("library");
            std::os::unix::fs::symlink(source.parent().expect("parent"), &alias)
                .expect("folder symlink");
            alias.join("source.mkv")
        });
        assert_eq!(ending, MoveEnding::LibraryFile, "the source's own entry");
        assert_eq!((kept, through_dest), (bytes.clone(), bytes.clone()));

        // A link to a link to the source.
        let (ending, kept, through_dest, _dir) = move_onto_existing(&|root, source| {
            let hop = root.join("hop.mkv");
            std::os::unix::fs::symlink(source, &hop).expect("hop");
            let dest = library(root).join("Imported.Movie.mkv");
            std::os::unix::fs::symlink(&hop, &dest).expect("symlink");
            dest
        });
        assert_eq!(
            ending,
            MoveEnding::LibraryFile,
            "a chain of links to the source"
        );
        assert_eq!((kept, through_dest), (bytes.clone(), bytes));
    }

    /// Another spelling of the source's own name, in its own folder: on a
    /// volume that does not tell case apart it is the source's entry, and the
    /// import ends on it with both kept; on one that does, it is another file,
    /// and the move finishes as it did before any alias check.
    #[cfg(unix)]
    #[test]
    fn a_case_variant_destination_is_judged_by_the_volume() {
        let probe = tempfile::tempdir().expect("tempdir");
        std::fs::write(probe.path().join("probe"), b"").expect("probe");
        let folds_case = probe.path().join("PROBE").exists();

        let (ending, kept, through_dest, _dir) = move_onto_existing(&|_, source| {
            let dest = source.with_file_name("SOURCE.mkv");
            if !folds_case {
                std::fs::write(&dest, b"only video bytes").expect("second file");
            }
            dest
        });
        let bytes = Some(b"only video bytes".to_vec());
        if folds_case {
            assert_eq!(ending, MoveEnding::LibraryFile, "one entry, two spellings");
            assert_eq!((kept, through_dest), (bytes.clone(), bytes));
        } else {
            assert_eq!(ending, MoveEnding::Moved, "another file under another case");
            assert_eq!((kept, through_dest), (None, bytes));
        }
    }

    /// A link import whose destination is the source's own entry under
    /// another spelling ends on that file, marked so the client may remove
    /// its entry but never its data. A destination that is a second link of
    /// the source, which an earlier link import made, is still that import,
    /// as it was before. A symlink the cheap reads cannot tell apart is
    /// adopted with the question left open, since a link import keeps its
    /// source and never sets it aside: one to the source and one to another
    /// equal file alike. Nothing is removed in any case, and the source never
    /// leaves its name.
    #[cfg(unix)]
    #[test]
    fn a_link_import_onto_the_sources_own_entry_is_the_library_file_and_a_second_link_is_kept() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("downloads").join("source.mkv");
        std::fs::create_dir_all(source.parent().expect("parent")).expect("downloads");
        std::fs::write(&source, b"only video bytes").expect("write source");
        let bytes = Some(b"only video bytes".to_vec());
        let link_import = |dest: &Path| {
            import_file_blocking(
                source.clone(),
                dest.to_path_buf(),
                ImportMode::HardlinkOrCopy,
                ImportFileOptions::default(),
                None,
                None,
                ImportFilePermissions::default(),
            )
        };

        // The source's own name, reached through a symlinked folder.
        let alias = dir.path().join("library");
        std::os::unix::fs::symlink(source.parent().expect("parent"), &alias)
            .expect("folder symlink");
        let result = link_import(&alias.join("source.mkv")).expect("one entry, two spellings");
        assert_eq!(
            result.source_disposition,
            ImportSourceDisposition::IsLibraryFile
        );
        assert_eq!(
            result.destination_disposition,
            ImportDestinationDisposition::AlreadyPresent
        );
        assert!(result.source_cleanup.is_none(), "{result:?}");
        assert_eq!(std::fs::read(&source).ok(), bytes);

        // A second link an earlier import made.
        let shelf = dir.path().join("shelf");
        std::fs::create_dir_all(&shelf).expect("shelf");
        let linked = shelf.join("Imported.Movie.mkv");
        std::fs::hard_link(&source, &linked).expect("hard link");
        let result = link_import(&linked).expect("a second link is the import");
        assert_eq!(
            result.destination_disposition,
            ImportDestinationDisposition::AlreadyPresent
        );
        assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
        assert!(result.source_cleanup.is_none(), "{result:?}");
        assert_eq!(std::fs::read(&source).ok(), bytes);
        assert_eq!(std::fs::read(&linked).ok(), bytes);

        assert!(!result.library_file_unsettled, "{result:?}");

        // A symlink to the source, and one to another file of the same
        // content: neither is told apart by setting the source aside. Both
        // are adopted with the question left open, and the source stays at
        // its name: its folder takes no rename, so a set-aside would fail.
        let pointer = shelf.join("Pointer.mkv");
        std::os::unix::fs::symlink(&source, &pointer).expect("symlink");
        let elsewhere = dir.path().join("elsewhere.mkv");
        std::fs::write(&elsewhere, b"only video bytes").expect("elsewhere");
        let other = shelf.join("Other.mkv");
        std::os::unix::fs::symlink(&elsewhere, &other).expect("symlink");
        let downloads = source.parent().expect("parent").to_path_buf();
        let _writable = ReadOnlyFolder::new(&downloads);
        for dest in [&pointer, &other] {
            let result = link_import(dest).expect("a link the reads cannot tell apart");
            assert_eq!(
                result.destination_disposition,
                ImportDestinationDisposition::AlreadyPresent
            );
            assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
            assert!(result.source_cleanup.is_none(), "{result:?}");
            assert!(result.library_file_unsettled, "{result:?}");
            assert_eq!(std::fs::read(&source).ok(), bytes);
            assert!(!disk::aside_path_for(&source).exists());
        }
    }

    /// A folder that takes no rename or new name until dropped, so a test can
    /// tell a step never set a file in it aside.
    #[cfg(unix)]
    struct ReadOnlyFolder(std::path::PathBuf);

    #[cfg(unix)]
    impl ReadOnlyFolder {
        fn new(folder: &Path) -> Self {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555))
                .expect("read-only folder");
            Self(folder.to_path_buf())
        }
    }

    #[cfg(unix)]
    impl Drop for ReadOnlyFolder {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }

    /// A move import still sets its source aside where the cheap reads cannot
    /// tell: a symlink to the source is the library file, and the source is
    /// back at its name. A move import whose source folder takes no rename
    /// cannot run that test and refuses, keeping everything.
    #[cfg(unix)]
    #[test]
    fn a_move_import_still_tells_a_link_to_its_source_by_setting_it_aside() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("downloads").join("source.mkv");
        std::fs::create_dir_all(source.parent().expect("parent")).expect("downloads");
        std::fs::write(&source, b"only video bytes").expect("write source");
        let shelf = dir.path().join("shelf");
        std::fs::create_dir_all(&shelf).expect("shelf");
        let pointer = shelf.join("Pointer.mkv");
        std::os::unix::fs::symlink(&source, &pointer).expect("symlink");
        let move_import = || {
            import_file_blocking(
                source.clone(),
                pointer.clone(),
                ImportMode::Move,
                ImportFileOptions::default(),
                None,
                None,
                ImportFilePermissions::default(),
            )
        };

        {
            let downloads = source.parent().expect("parent").to_path_buf();
            let _read_only = ReadOnlyFolder::new(&downloads);
            move_import().expect_err("the set-aside test cannot run");
            assert_eq!(std::fs::read(&source).unwrap(), b"only video bytes");
        }

        let result = move_import().expect("a link to the source");
        assert_eq!(
            result.source_disposition,
            ImportSourceDisposition::IsLibraryFile
        );
        assert!(result.source_cleanup.is_none(), "{result:?}");
        assert!(!result.library_file_unsettled, "{result:?}");
        assert_eq!(std::fs::read(&source).unwrap(), b"only video bytes");
        assert!(!disk::aside_path_for(&source).exists());
    }

    /// An existing destination that differs from the source only between the
    /// sampled head and tail is not adopted at full depth: the import is
    /// refused for reconciliation and both files stay as they are. At quick
    /// depth the same pair is adopted, since a sample is all that depth
    /// compares.
    #[test]
    fn an_existing_destination_is_adopted_only_at_the_operators_depth() {
        const LEN: usize = 6 * 1024 * 1024;
        let source_bytes: Vec<u8> = (0..LEN).map(|index| (index % 251) as u8).collect();
        let mut damaged = source_bytes.clone();
        damaged[LEN / 2] ^= 0xFF;

        for depth in [VerificationDepth::Full, VerificationDepth::Quick] {
            let source_dir = tempfile::tempdir().expect("source tempdir");
            let dest_dir = tempfile::tempdir().expect("dest tempdir");
            let source = source_dir.path().join("sample-source.mkv");
            let dest = dest_dir.path().join("Imported.Sample.mkv");
            std::fs::write(&source, &source_bytes).expect("write source");
            std::fs::write(&dest, &damaged).expect("write destination");

            let result = import_file_blocking_at_depth(
                source.clone(),
                dest.clone(),
                ImportMode::Move,
                ImportFileOptions {
                    force_cross_device_move: true,
                    ..Default::default()
                },
                depth,
                None,
                None,
                ImportFilePermissions::default(),
            );
            match depth {
                VerificationDepth::Full => {
                    let error = result.expect_err("a differing destination is not adopted");
                    assert!(error.requires_manual_reconciliation(), "{error:?}");
                }
                VerificationDepth::Quick => {
                    let result = result.expect("the sampled pair is adopted");
                    assert_eq!(
                        result.destination_disposition,
                        ImportDestinationDisposition::AlreadyPresent
                    );
                    assert!(result.source_cleanup.is_some(), "{result:?}");
                }
            }
            assert_eq!(std::fs::read(&source).ok(), Some(source_bytes.clone()));
            assert_eq!(std::fs::read(&dest).ok(), Some(damaged.clone()));
        }
    }

    /// A destination that is another entry is the import, and the move
    /// finishes by removing the source name: a second name of the source
    /// file, and a symlink to another file with the same content.
    #[cfg(unix)]
    #[test]
    fn an_equal_destination_that_is_another_entry_finishes_the_move() {
        let library = |root: &Path| {
            let library = root.join("library");
            std::fs::create_dir_all(&library).expect("library");
            library
        };

        // A second name of the source file, as an interrupted hard-link move
        // leaves it.
        let (ending, kept, through_dest, _dir) = move_onto_existing(&|root, source| {
            let dest = library(root).join("Imported.Movie.mkv");
            std::fs::hard_link(source, &dest).expect("hard link");
            dest
        });
        assert_eq!(ending, MoveEnding::Moved, "a second name of the source");
        assert_eq!(kept, None, "the source name is removed");
        assert_eq!(through_dest.as_deref(), Some(&b"only video bytes"[..]));

        // A symlink to an unrelated file with the same content, as a library
        // built from symlinks holds.
        let (ending, kept, through_dest, dir) = move_onto_existing(&|root, _| {
            let elsewhere = root.join("elsewhere.mkv");
            std::fs::write(&elsewhere, b"only video bytes").expect("elsewhere");
            let dest = library(root).join("Imported.Movie.mkv");
            std::os::unix::fs::symlink(&elsewhere, &dest).expect("symlink");
            dest
        });
        assert_eq!(ending, MoveEnding::Moved, "a link to another equal file");
        assert_eq!(kept, None, "the source name is removed");
        assert_eq!(through_dest.as_deref(), Some(&b"only video bytes"[..]));
        assert_eq!(
            std::fs::read(dir.path().join("elsewhere.mkv")).expect("elsewhere"),
            b"only video bytes"
        );
    }

    #[test]
    fn different_existing_destination_requires_reconciliation_and_preserves_both_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");
        std::fs::create_dir_all(dest.parent().expect("parent")).expect("create library");
        std::fs::write(&source, b"source video bytes").expect("write source");
        std::fs::write(&dest, b"other video bytes!").expect("write destination");

        let error = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions::default(),
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("different destination must conflict");

        assert!(
            matches!(
                &error,
                AppError::ManualReconciliationRefused { reason, .. }
                    if *reason == scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS
            ),
            "{error:?}"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"source video bytes"
        );
        assert_eq!(
            std::fs::read(&dest).expect("destination"),
            b"other video bytes!"
        );
    }

    #[test]
    fn a_freshly_made_empty_destination_stops_the_import_and_is_kept() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");
        std::fs::create_dir_all(dest.parent().expect("parent")).expect("create library");
        std::fs::write(&source, b"source video bytes").expect("write source");
        std::fs::write(&dest, b"").expect("write destination");

        let error = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions::default(),
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("a fresh empty destination may be another operation's reservation");

        assert!(
            matches!(
                &error,
                AppError::ManualReconciliationRefused { reason, .. }
                    if *reason == scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS
            ),
            "{error:?}"
        );
        assert_eq!(std::fs::read(&dest).expect("destination"), b"");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"source video bytes"
        );
    }

    #[test]
    fn an_empty_existing_destination_is_replaced_by_the_import() {
        for mode in [ImportMode::HardlinkOrCopy, ImportMode::Move] {
            let dir = tempfile::tempdir().expect("tempdir");
            let source = dir.path().join("source.mkv");
            let dest = dir.path().join("library").join("Imported.Movie.mkv");
            std::fs::create_dir_all(dest.parent().expect("parent")).expect("create library");
            std::fs::write(&source, b"source video bytes").expect("write source");
            std::fs::write(&dest, b"").expect("write destination");
            std::fs::File::options()
                .write(true)
                .open(&dest)
                .and_then(|file| {
                    file.set_modified(std::time::SystemTime::now() - 2 * ABANDONED_EMPTY_FILE_AGE)
                })
                .expect("age the destination");

            let result = import_file_blocking(
                source.clone(),
                dest.clone(),
                mode,
                ImportFileOptions::default(),
                None,
                None,
                ImportFilePermissions::default(),
            )
            .unwrap_or_else(|error| panic!("{mode:?} over an empty destination: {error}"));

            assert_eq!(
                result.destination_disposition,
                ImportDestinationDisposition::Created
            );
            assert_eq!(
                std::fs::read(&dest).expect("destination"),
                b"source video bytes"
            );
        }
    }

    #[test]
    fn an_empty_source_never_replaces_an_empty_destination_link() {
        // A link at the destination is never removed, even to an empty file.
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let target = dir.path().join("elsewhere.mkv");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");
        std::fs::create_dir_all(dest.parent().expect("parent")).expect("create library");
        std::fs::write(&source, b"source video bytes").expect("write source");
        std::fs::write(&target, b"").expect("write target");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &dest).expect("link");
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(&target, &dest).is_err() {
            return;
        }

        import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions::default(),
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("a link at the destination must conflict");

        assert!(
            std::fs::symlink_metadata(&dest)
                .expect("destination")
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).expect("target"), b"");
    }

    #[tokio::test]
    async fn move_mode_places_regular_source_and_returns_cleanup_guard() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let result = FsFileImporter::new()
            .import_file(&source, &dest, ImportMode::Move, None)
            .await
            .expect("place file");

        assert!(matches!(
            result.strategy,
            ImportStrategy::HardLink | ImportStrategy::Copy
        ));
        assert_eq!(result.size_bytes, 16);
        assert!(result.source_cleanup.is_some());
        assert!(source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            b"fake video bytes"
        );
    }

    // ── The download-client copy path proves what it copied ─────────

    /// A cross-device import copy computes both hashes during the copy and
    /// proves the destination at the configured depth.
    #[test]
    fn cross_device_copy_verifies_at_full_depth_and_reports_both_hashes() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking_at_depth(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            VerificationDepth::Full,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("cross-device copy");

        let verification = result.verification.expect("a copy is verified");
        assert_eq!(
            verification.outcome,
            scryer_domain::FileVerificationOutcome::Verified
        );
        assert_eq!(verification.depth.applied, VerificationDepth::Full);
        assert!(!verification.depth.fell_back);
        assert_eq!(verification.stamp(), "verified (full)");

        // The hashes are of the bytes, computed in the same pass that wrote
        // them — not a second read. Compared against the same hasher fed
        // directly, so a copy loop that dropped or double-fed a buffer would
        // show up here.
        let mut expected = scryer_application::location::verify::StreamedContentHasher::new();
        expected.update(b"fake video bytes");
        let hashes = verification
            .hashes
            .expect("a streamed copy keeps its hashes");
        assert_eq!(hashes, expected.finalize());
        assert_eq!(hashes.size_bytes, b"fake video bytes".len() as u64);
        assert_eq!(
            hashes.crc_algorithm,
            scryer_domain::MoveCrcAlgorithm::Crc64Nvme
        );
        assert_eq!(hashes.full_blake3.len(), 64);
        assert_eq!(verification.copied_by, CopiedBy::Scryer);
    }

    /// US9 scenario 2: quick check records the reduced guarantee so it is
    /// auditable, and is not reported as a fallback.
    #[test]
    fn cross_device_copy_at_quick_depth_records_the_reduced_guarantee() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking_at_depth(
            source,
            dest,
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            VerificationDepth::Quick,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("cross-device copy");

        let verification = result.verification.expect("a copy is verified");
        assert_eq!(
            verification.outcome,
            scryer_domain::FileVerificationOutcome::Verified
        );
        assert_eq!(verification.depth.applied, VerificationDepth::Quick);
        assert!(
            !verification.depth.fell_back,
            "quick by preference is not a fallback"
        );
        assert_eq!(verification.stamp(), "verified (quick)");
    }

    /// A byte flipped after write is caught before the source is
    /// touched. The import fails, so there is no cleanup guard and no path to
    /// source removal — and the source is still there.
    #[test]
    fn a_corrupted_destination_fails_the_import_and_leaves_the_source_alone() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let error = import_file_blocking_at_depth(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                force_destination_corruption: true,
                ..Default::default()
            },
            VerificationDepth::Full,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("a corrupted destination must not be reported as an import");

        assert!(
            error.to_string().contains("copy verification failed"),
            "unexpected error: {error}"
        );
        assert!(source.exists(), "the source is never touched on a failure");
        assert!(
            !dest.exists(),
            "the unproven destination is removed rather than left to be imported"
        );
    }

    /// Full is requested, the read-back cannot run, and verification
    /// lands on the quick floor rather than failing the import. Behavioural
    /// compatibility — a filesystem that cannot be re-read still imports.
    #[test]
    fn a_read_back_that_cannot_run_falls_back_to_the_quick_floor() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking_at_depth(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                force_read_back_unsupported: true,
                ..Default::default()
            },
            VerificationDepth::Full,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("an unsupported read-back must not fail the import");

        let verification = result.verification.expect("a copy is verified");
        assert_eq!(
            verification.outcome,
            scryer_domain::FileVerificationOutcome::Verified
        );
        assert_eq!(verification.depth.requested, VerificationDepth::Full);
        assert_eq!(verification.depth.applied, VerificationDepth::Quick);
        assert!(
            verification.depth.fell_back,
            "the reduced guarantee must be recorded as a fallback"
        );
        assert_eq!(verification.stamp(), "verified (quick (fallback))");
        assert!(
            result.source_cleanup.is_some(),
            "the quick floor still unblocks source removal"
        );
        assert!(dest.exists());
    }

    /// A same-filesystem placement copies no bytes, so there is nothing
    /// to hash and nothing to verify. The fast path stays untouched.
    #[test]
    fn a_hardlink_placement_carries_no_verification() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let result = import_file_blocking_at_depth(
            source,
            dest,
            ImportMode::HardlinkOrCopy,
            ImportFileOptions::default(),
            VerificationDepth::Full,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("same-filesystem placement");

        assert_eq!(result.strategy, ImportStrategy::HardLink);
        assert!(
            result.verification.is_none(),
            "a hardlink copies no bytes, so it proves and hashes nothing"
        );
    }

    #[test]
    fn move_mode_cross_device_fallback_copies_then_cleanup_deletes_source() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("move placement fallback");

        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert!(source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            b"fake video bytes"
        );

        remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("source cleanup");

        assert!(!source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest after cleanup"),
            b"fake video bytes"
        );
    }

    #[cfg(unix)]
    #[test]
    fn hardlink_or_copy_copies_foreign_uid_source() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions {
                force_foreign_source_uid: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("import file");

        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert!(result.source_cleanup.is_none());
        assert!(source.exists());
        assert_eq!(
            std::fs::read(&dest).expect("read dest"),
            b"fake video bytes"
        );
        assert_eq!(
            std::fs::metadata(&dest).expect("dest metadata").uid(),
            effective_uid()
        );
    }

    #[cfg(unix)]
    #[test]
    fn move_mode_copies_foreign_uid_source_then_cleanup_deletes_source() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_foreign_source_uid: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("move import");

        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert!(source.exists());

        remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("source cleanup");

        assert!(!source.exists());
        assert_eq!(
            std::fs::metadata(&dest).expect("dest metadata").uid(),
            effective_uid()
        );
    }

    #[cfg(unix)]
    #[test]
    fn mapped_destination_ownership_accepts_regular_placement_lanes() {
        for prepared_lane in [false, true] {
            for move_mode in [false, true] {
                for scenario in [
                    "hardlink",
                    "cross_device",
                    "foreign_source",
                    "unverifiable_link",
                ] {
                    let dir = tempfile::tempdir().expect("tempdir");
                    assert!(
                        hard_links_supported(dir.path()),
                        "fixture requires hard links"
                    );
                    let source = dir.path().join("source.mkv");
                    let sibling = dir.path().join("unrelated.mkv");
                    let dest = dir.path().join("library/title.mkv");
                    std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
                    std::fs::write(&sibling, b"unrelated").expect("write sibling");
                    let destination_uid = effective_uid() ^ 1;
                    let options = ImportFileOptions {
                        destination_uid_override: Some(destination_uid),
                        force_cross_device_move: scenario == "cross_device",
                        force_foreign_source_uid: scenario == "foreign_source",
                        force_hard_link_identity_mismatch: scenario == "unverifiable_link",
                        ..Default::default()
                    };
                    let (result, logs) = capture_logs(|| {
                        if prepared_lane {
                            let coordinator = ImportPlacementCoordinator::new(1, 2);
                            let (result, mismatch) = place_in_process(
                                &coordinator,
                                prepare_in_process(&source, &dest, options, move_mode),
                                false,
                            );
                            assert_eq!(mismatch.is_some(), scenario == "unverifiable_link");
                            result
                        } else {
                            import_file_blocking(
                                source.clone(),
                                dest.clone(),
                                if move_mode {
                                    ImportMode::Move
                                } else {
                                    ImportMode::HardlinkOrCopy
                                },
                                options,
                                None,
                                None,
                                ImportFilePermissions::default(),
                            )
                            .expect("mapped ownership must not reject placement")
                        }
                    });
                    assert!(
                        logs.contains(&format!("destination_uid={destination_uid}")),
                        "{logs}"
                    );
                    assert!(
                        logs.contains(&format!("process_uid={}", effective_uid())),
                        "{logs}"
                    );
                    assert_eq!(
                        result.strategy,
                        if scenario == "hardlink" {
                            ImportStrategy::HardLink
                        } else {
                            ImportStrategy::Copy
                        }
                    );
                    assert_eq!(result.verification.is_some(), scenario != "hardlink");
                    assert_eq!(result.source_disposition, ImportSourceDisposition::Retained);
                    assert_eq!(
                        std::fs::read(&source).expect("source before cleanup"),
                        SYNTHETIC_PAYLOAD
                    );
                    assert_eq!(result.source_cleanup.is_some(), move_mode);
                    if let Some(guard) = result.source_cleanup {
                        remove_import_source_after_verified_import_blocking(
                            guard,
                            dest.clone(),
                            options,
                        )
                        .expect("guarded cleanup");
                        assert!(!source.exists());
                    }
                    assert_eq!(
                        std::fs::read(&dest).expect("destination"),
                        SYNTHETIC_PAYLOAD
                    );
                    assert_eq!(std::fs::read(&sibling).expect("sibling"), b"unrelated");
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn mapped_destination_ownership_accepts_archive_rename() {
        for move_mode in [false, true] {
            let dir = tempfile::tempdir().expect("tempdir");
            let (source, dest) = archive_workspace_fixture(dir.path());
            let sibling = source.with_file_name("unrelated.mkv");
            std::fs::write(&sibling, b"unrelated").expect("write sibling");
            let destination_uid = effective_uid() ^ 1;
            let options = ImportFileOptions {
                destination_uid_override: Some(destination_uid),
                ..Default::default()
            };
            let coordinator = ImportPlacementCoordinator::new(1, 2);
            let attempts_before = hard_link_attempts();
            let ((result, _), logs) = capture_logs(|| {
                place_in_process(
                    &coordinator,
                    prepare_in_process(&source, &dest, options, move_mode),
                    true,
                )
            });
            assert!(
                logs.contains(&format!("destination_uid={destination_uid}")),
                "{logs}"
            );
            assert_eq!(result.strategy, ImportStrategy::Move);
            assert_eq!(
                result.source_disposition,
                ImportSourceDisposition::RenamedIntoPlace
            );
            assert!(result.source_cleanup.is_none());
            assert_eq!(hard_link_attempts(), attempts_before);
            assert!(!source.exists());
            assert_eq!(
                std::fs::read(&dest).expect("destination"),
                SYNTHETIC_PAYLOAD
            );
            assert_eq!(std::fs::read(&sibling).expect("sibling"), b"unrelated");
        }
    }

    #[cfg(unix)]
    #[test]
    fn mapped_destination_ownership_keeps_permission_failures_best_effort() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("library/title.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let (result, logs) = capture_logs(|| {
            import_file_blocking(
                source.clone(),
                dest.clone(),
                ImportMode::HardlinkOrCopy,
                ImportFileOptions {
                    force_cross_device_move: true,
                    destination_uid_override: Some(effective_uid() ^ 1),
                    ..Default::default()
                },
                None,
                None,
                ImportFilePermissions {
                    set_permissions_linux: true,
                    file_chmod: Some("invalid".to_string()),
                    ..Default::default()
                },
            )
        });
        assert!(
            result
                .expect("permissions remain best effort")
                .source_cleanup
                .is_none()
        );
        assert!(logs.contains("invalid chmod mask"), "{logs}");
        assert_eq!(std::fs::read(&source).expect("source"), SYNTHETIC_PAYLOAD);
        assert_eq!(
            std::fs::read(&dest).expect("destination"),
            SYNTHETIC_PAYLOAD
        );
    }

    #[cfg(unix)]
    #[test]
    fn mapped_destination_ownership_does_not_bypass_verification_or_cleanup_guards() {
        for failure in ["verification", "source_changed", "destination_changed"] {
            let dir = tempfile::tempdir().expect("tempdir");
            let source = dir.path().join("source.mkv");
            let sibling = dir.path().join("unrelated.mkv");
            let dest = dir.path().join("library/title.mkv");
            std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
            std::fs::write(&sibling, b"unrelated").expect("write sibling");
            let options = ImportFileOptions {
                force_cross_device_move: true,
                force_copy_verification_failure: failure == "verification",
                destination_uid_override: Some(effective_uid() ^ 1),
                ..Default::default()
            };
            let result = import_file_blocking(
                source.clone(),
                dest.clone(),
                ImportMode::Move,
                options,
                None,
                None,
                ImportFilePermissions::default(),
            );
            if failure == "verification" {
                assert!(
                    result
                        .expect_err("verification must fail")
                        .to_string()
                        .contains("copy verification failed")
                );
                assert!(!dest.exists());
                assert_eq!(std::fs::read(&source).expect("source"), SYNTHETIC_PAYLOAD);
            } else {
                let guard = result
                    .expect("placement")
                    .source_cleanup
                    .expect("cleanup guard");
                let mut changed = SYNTHETIC_PAYLOAD.to_vec();
                changed[0] ^= 1;
                let changed_path = if failure == "source_changed" {
                    &source
                } else {
                    &dest
                };
                std::fs::write(changed_path, &changed).expect("change guarded file");
                let error = remove_import_source_after_verified_import_blocking(
                    guard,
                    dest.clone(),
                    options,
                )
                .expect_err("changed content must prevent cleanup");
                assert!(error.to_string().contains(if failure == "source_changed" {
                    "source"
                } else {
                    "destination proof changed"
                }));
                assert_eq!(
                    std::fs::read(&source).expect("source retained"),
                    if failure == "source_changed" {
                        changed.as_slice()
                    } else {
                        SYNTHETIC_PAYLOAD
                    }
                );
                assert_eq!(
                    std::fs::read(&dest).expect("destination retained"),
                    if failure == "destination_changed" {
                        changed.as_slice()
                    } else {
                        SYNTHETIC_PAYLOAD
                    }
                );
            }
            assert_eq!(std::fs::read(&sibling).expect("sibling"), b"unrelated");
        }
    }

    #[cfg(unix)]
    #[test]
    fn enabled_permissions_apply_file_mask_and_created_folder_mask() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let library_dir = dir.path().join("library");
        let dest = library_dir.join("Imported.Movie.mkv");
        let egid = unsafe { libc::getegid() };

        import_file_blocking(
            source,
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions {
                force_foreign_source_uid: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions {
                set_permissions_linux: true,
                file_chmod: Some("2640".to_string()),
                folder_chmod: Some("2750".to_string()),
                chown_group: Some(egid.to_string()),
            },
        )
        .expect("import file");

        assert_eq!(std::fs::metadata(&dest).expect("dest metadata").gid(), egid);
        assert_eq!(
            std::fs::metadata(&dest).expect("dest metadata").mode() & 0o7777,
            0o2640
        );
        assert_eq!(
            std::fs::metadata(&library_dir)
                .expect("library dir metadata")
                .gid(),
            egid
        );
        assert_eq!(
            std::fs::metadata(&library_dir)
                .expect("library dir metadata")
                .mode()
                & 0o7777,
            0o2750
        );
    }

    #[cfg(unix)]
    #[test]
    fn missing_file_mask_derives_from_folder_mask_without_execute_bits() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");

        import_file_blocking(
            source,
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions {
                force_foreign_source_uid: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions {
                set_permissions_linux: true,
                file_chmod: None,
                folder_chmod: Some("755".to_string()),
                chown_group: None,
            },
        )
        .expect("import file");

        assert_eq!(
            std::fs::metadata(&dest).expect("dest metadata").mode() & 0o7777,
            0o644
        );
    }

    #[cfg(unix)]
    #[test]
    fn numeric_group_chown_keeps_destination_uid() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dir.path().join("library").join("Imported.Movie.mkv");
        let egid = unsafe { libc::getegid() };

        import_file_blocking(
            source,
            dest.clone(),
            ImportMode::HardlinkOrCopy,
            ImportFileOptions {
                force_foreign_source_uid: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions {
                set_permissions_linux: true,
                file_chmod: None,
                folder_chmod: None,
                chown_group: Some(egid.to_string()),
            },
        )
        .expect("import file");

        let metadata = std::fs::metadata(&dest).expect("dest metadata");
        assert_eq!(metadata.uid(), effective_uid());
        assert_eq!(metadata.gid(), egid);
    }

    #[cfg(unix)]
    #[test]
    fn empty_group_is_invalid_input() {
        let error = resolve_group_id("").expect_err("empty group should be rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn cross_device_copy_reports_transfer_progress() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");
        let total_bytes = std::fs::metadata(&source).expect("source metadata").len();
        let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel();

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            Some(progress_tx),
            ImportFilePermissions::default(),
        )
        .expect("move placement fallback");

        assert_eq!(result.strategy, ImportStrategy::Copy);

        let mut updates = Vec::new();
        while let Ok(update) = progress_rx.try_recv() {
            updates.push(update);
        }

        assert!(updates.iter().any(|update| {
            update.phase == ImportTransferPhase::Copying
                && update.bytes == 0
                && update.total_bytes == total_bytes
        }));
        assert!(updates.iter().any(|update| {
            update.phase == ImportTransferPhase::Copying
                && update.bytes == total_bytes
                && update.total_bytes == total_bytes
        }));
        assert!(updates.iter().any(|update| {
            update.phase == ImportTransferPhase::Finalizing
                && update.bytes == total_bytes
                && update.total_bytes == total_bytes
        }));
    }

    /// The copy lane alone, on a source read just before it.
    fn copy_alone(
        source: &Path,
        dest: &Path,
        size: u64,
        before_copy: impl FnOnce(),
    ) -> (
        AppResult<ImportVerification>,
        Vec<ImportFileTransferProgress>,
    ) {
        let (fingerprint, mark) = read_import_source_marked(source).expect("read source");
        before_copy();
        let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel();
        let result = copy_regular_source_to_destination(
            source,
            dest,
            &fingerprint,
            &mark,
            size,
            ImportFileOptions::default(),
            VerificationDepth::Quick,
            Some(&progress_tx),
            None,
        )
        .map(|(verification, _, _)| verification);
        let mut updates = Vec::new();
        while let Ok(update) = progress_rx.try_recv() {
            updates.push(update);
        }
        (result, updates)
    }

    #[test]
    fn a_copy_reports_finalizing_when_its_stream_ends_whatever_size_was_expected() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = temp.path().join("Sample.Title.mkv");
        let real = std::fs::metadata(&source).expect("source metadata").len();

        let (result, updates) = copy_alone(&source, &dest, real + 7, || {});

        result.expect_err("the size expected is not the size copied");
        let seen: Vec<_> = updates
            .iter()
            .map(|update| (update.phase, update.bytes))
            .collect();
        assert_eq!(
            seen,
            [
                (ImportTransferPhase::Copying, 0),
                (ImportTransferPhase::Copying, real),
                (ImportTransferPhase::Finalizing, real),
            ]
        );
    }

    #[test]
    fn a_copy_that_cannot_stage_reports_no_progress() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = temp.path().join("no-such-folder").join("Sample.Title.mkv");

        let (result, updates) = copy_alone(&source, &dest, 21, || {});

        result.expect_err("the staged file cannot be made");
        assert_eq!(updates.len(), 0, "{updates:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_source_replaced_by_a_dangling_link_is_a_file_not_found() {
        use scryer_application::error_reasons::import;
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = temp.path().join("Sample.Title.mkv");

        let (result, _) = copy_alone(&source, &dest, 21, || {
            std::fs::remove_file(&source).expect("remove source");
            std::os::unix::fs::symlink(temp.path().join("sample-gone.mkv"), &source)
                .expect("link source");
        });

        let error = result.expect_err("the source is gone");
        assert_eq!(error.reason(), Some(import::FILE_NOT_FOUND));
        assert!(!dest.exists() && !scryer_application::import_staging_path(&dest).exists());
    }

    #[test]
    fn a_source_replaced_by_a_folder_is_not_a_regular_file() {
        use scryer_application::error_reasons::import;
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = temp.path().join("Sample.Title.mkv");

        let (result, _) = copy_alone(&source, &dest, 21, || {
            std::fs::remove_file(&source).expect("remove source");
            std::fs::create_dir(&source).expect("folder at source");
        });

        let error = result.expect_err("the source is a folder");
        assert_eq!(error.reason(), Some(import::IO_FAILED));
        let said = error.to_string();
        assert!(
            said.contains("source preflight: repository: import path is not a regular file"),
            "{said}"
        );
        assert!(!dest.exists() && !scryer_application::import_staging_path(&dest).exists());
    }

    /// What the disk service says of a copy that did not land, as an import
    /// words and codes it.
    #[test]
    fn a_refused_copy_is_worded_and_coded_by_where_it_stopped() {
        use scryer_application::error_reasons::import;
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = temp.path().join("Sample.Title.mkv");
        let staged = scryer_application::import_staging_path(&dest);
        let fingerprint = fingerprint_import_source(&source).expect("read source");
        let refused = |step, cause, attempts| {
            let refusal = StagedCopyRefusal {
                step,
                cause,
                attempts,
                left: None,
            };
            import_copy_refusal(&source, &dest, &staged, &fingerprint, refusal)
        };
        let io = |kind: io::ErrorKind| StagedCause::Io(kind.into());
        let raw = |code| StagedCause::Io(io::Error::from_raw_os_error(code));

        let dropped = refused(StagedStep::Transfer, raw(9), 3);
        let said = dropped.to_string();
        assert!(
            said.contains("import copy failed after 3 attempt(s)"),
            "{said}"
        );
        #[cfg(unix)]
        assert!(said.contains("copy: Bad file descriptor"), "{said}");
        assert_eq!(dropped.reason(), Some(import::IO_FAILED));

        let said = refused(StagedStep::Transfer, raw(5), 1).to_string();
        assert!(
            said.contains("import copy failed after 1 attempt(s)"),
            "{said}"
        );

        let missing = refused(StagedStep::SourceBefore, io(io::ErrorKind::NotFound), 1);
        assert_eq!(missing.reason(), Some(import::FILE_NOT_FOUND));
        let full = refused(StagedStep::Transfer, io(io::ErrorKind::StorageFull), 1);
        assert_eq!(full.reason(), Some(import::DISK_FULL));

        let uncleared = refused(
            StagedStep::ClearStaged,
            io(io::ErrorKind::PermissionDenied),
            2,
        );
        let said = uncleared.to_string();
        assert!(
            said.contains("import copy failed before attempt 2"),
            "{said}"
        );
        assert_eq!(uncleared.reason(), Some(import::PERMISSION_DENIED));

        assert!(refused(StagedStep::Transfer, StagedCause::Cancelled, 1).is_canceled());

        // The source changed and changed back: the import's own read passes,
        // and the copy is still refused.
        let restored = refused(StagedStep::SourceAfter, StagedCause::SourceChanged, 1);
        let said = restored.to_string();
        assert!(
            said.contains("source verification: repository: import source changed during import"),
            "{said}"
        );
        assert_eq!(restored.reason(), Some(import::IO_FAILED));

        let not_a_file = refused(StagedStep::SourceHandle, StagedCause::SourceNotAFile, 1);
        let said = not_a_file.to_string();
        assert!(
            said.contains("source validation: repository: import path is not a regular file"),
            "{said}"
        );
        assert_eq!(not_a_file.reason(), Some(import::IO_FAILED));
    }

    /// A copy that holds the destination name and then finds the source
    /// changed is left where it is, and so is everything beside it: the
    /// source changing does not say the copy is not the data it last held.
    #[test]
    fn a_source_that_changes_once_its_copy_landed_keeps_the_copy() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        let neighbour = temp.path().join("Sample.Other.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            after_copy_promoted: Some(|source, _| {
                std::fs::write(source, b"synthetic bytes, rewritten and longer")
                    .expect("rewrite source");
            }),
            ..Default::default()
        };

        let error = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Quick,
            None,
            None,
        )
        .expect_err("the source changed");

        let said = error.to_string();
        assert!(
            said.contains("import source changed during import"),
            "{said}"
        );
        assert_eq!(
            std::fs::read(&dest).expect("the copy this import landed is kept"),
            b"synthetic video bytes"
        );
        assert!(!scryer_application::import_staging_path(&dest).exists());
        assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic bytes, rewritten and longer"
        );
    }

    /// A source the volume gives a new file number while it is copied, with
    /// the same bytes, still holds what the copy streamed: the import
    /// completes with the copy recorded, and nothing beside it is touched.
    #[test]
    fn a_source_renumbered_while_it_was_copied_completes_the_import() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        let neighbour = temp.path().join("Sample.Other.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            after_copy_promoted: Some(|source, _| {
                // The same bytes put back under the name as a new file, with
                // a modification time set apart from the source's, so only
                // the content can say it still holds what was copied.
                let modified = std::fs::metadata(source)
                    .and_then(|metadata| metadata.modified())
                    .expect("source time");
                let twin = source.with_extension("renumbered");
                std::fs::write(&twin, b"synthetic video bytes").expect("write twin");
                std::fs::File::options()
                    .write(true)
                    .open(&twin)
                    .and_then(|file| file.set_modified(modified + Duration::from_secs(90)))
                    .expect("set the twin's time");
                std::fs::rename(&twin, source).expect("renumber source");
            }),
            ..Default::default()
        };

        let (_verification, placed, _sample) = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Quick,
            None,
            None,
        )
        .expect("a renumbered source with the copied bytes completes");

        assert!(placed.is_some(), "the landed copy is recorded");
        assert_eq!(
            std::fs::read(&dest).expect("destination"),
            b"synthetic video bytes"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );
        assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
        assert!(!scryer_application::import_staging_path(&dest).exists());
    }

    /// A copy whose name does not read once it landed cannot be proven, so
    /// it is taken back while the source is still the file it was copied
    /// from and the name still holds the copy; the source and everything
    /// beside the copy are kept.
    #[test]
    fn a_copy_whose_name_does_not_read_once_it_landed_is_taken_back() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        let neighbour = temp.path().join("Sample.Other.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            force_destination_read_failure: true,
            ..Default::default()
        };

        let error = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Quick,
            None,
            None,
        )
        .expect_err("the copy did not read");

        assert!(matches!(error, AppError::Repository(_)), "{error:?}");
        assert_eq!(error.reason(), None, "{error:?}");
        assert!(!dest.exists(), "the copy this import landed is taken back");
        assert!(!scryer_application::import_staging_path(&dest).exists());
        assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
        assert_eq!(
            std::fs::read(&source).expect("the source is kept"),
            b"synthetic video bytes"
        );
    }

    /// A copy that failed its check is junk while the source still holds what
    /// it streamed: at both depths a damaged copy is taken back, and so is a
    /// copy whose length is not the source's, at quick depth too. The source
    /// is held to what the copy streamed from it, never to the damaged copy,
    /// and is left as it was.
    #[test]
    fn a_damaged_copy_is_taken_back_at_every_depth_while_the_source_holds_its_bytes() {
        const LEN: usize = 3 * 1024 * 1024;
        let bytes: Vec<u8> = (0..LEN).map(|index| (index % 241) as u8).collect();
        let cases = [
            (VerificationDepth::Quick, false),
            (VerificationDepth::Full, false),
            (VerificationDepth::Quick, true),
        ];
        for (depth, short) in cases {
            let temp = tempfile::tempdir().expect("tempdir");
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("Sample.Title.mkv");
            std::fs::write(&source, &bytes).expect("write source");
            let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
            let size = std::fs::metadata(&source).expect("source metadata").len();
            // A length the copy does not land at stands for a short write.
            let expected = if short { size + 1 } else { size };
            let options = ImportFileOptions {
                force_destination_corruption: !short,
                ..Default::default()
            };

            let error = copy_regular_source_to_destination(
                &source,
                &dest,
                &fingerprint,
                &mark,
                expected,
                options,
                depth,
                None,
                None,
            )
            .expect_err("a damaged copy is not imported");

            assert_eq!(error.reason(), None, "{depth:?} {short}: {error:?}");
            assert!(
                !dest.exists(),
                "{depth:?} {short}: the damaged copy is taken back"
            );
            assert!(!scryer_application::import_staging_path(&dest).exists());
            assert_eq!(std::fs::read(&source).ok(), Some(bytes.clone()));
        }
    }

    /// On a volume that numbers no files, the take-back of a copy is decided
    /// by content. A source swapped meanwhile for a look-alike of the same
    /// length and modification time but other bytes no longer holds what the
    /// copy streamed, so the copy is kept: it may hold the only original
    /// bytes. A copy that is a proven duplicate of a source that still holds
    /// its bytes goes, and so does a damaged copy beside such a source, held
    /// to the record of the file as it landed.
    #[test]
    fn a_copy_take_back_on_a_volume_with_no_file_numbers_removes_only_a_proven_duplicate() {
        // The mark as a volume that numbers no files gives it: no volume, no
        // file number, no change or creation time.
        fn unnumbered(mark: &Mark) -> Mark {
            let stored = mark.to_stored();
            let mut fields: Vec<&str> = stored.split(':').collect();
            for field in [4, 5, 6, 7] {
                fields[field] = "-";
            }
            Mark::from_stored(&fields.join(":")).expect("an unnumbered mark")
        }
        let set_modified = |path: &Path, at| {
            std::fs::File::options()
                .write(true)
                .open(path)
                .and_then(|file| file.set_modified(at))
                .expect("set the time");
        };

        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Case {
            LookAlikeSource,
            ProvenDuplicate,
            DamagedCopy,
        }
        for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
            for case in [
                Case::LookAlikeSource,
                Case::ProvenDuplicate,
                Case::DamagedCopy,
            ] {
                let temp = tempfile::tempdir().expect("tempdir");
                let source = temp.path().join("sample-source.mkv");
                let dest = temp.path().join("Sample.Title.mkv");
                let neighbour = temp.path().join("Sample.Other.mkv");
                std::fs::write(&source, b"synthetic video bytes").expect("write source");
                std::fs::write(&dest, b"synthetic video bytes").expect("write the copy");
                std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
                let content = content_of(&source);
                let source_mark =
                    unnumbered(&Disk::process().fingerprint_blocking(&source).unwrap());
                match case {
                    Case::LookAlikeSource => {
                        let modified = std::fs::metadata(&source)
                            .and_then(|metadata| metadata.modified())
                            .expect("modification time");
                        let swap = source.with_extension("swap");
                        std::fs::write(&swap, b"other synthetic bytes").expect("write look-alike");
                        set_modified(&swap, modified);
                        std::fs::rename(&swap, &source).expect("swap the look-alike in");
                    }
                    Case::ProvenDuplicate => {}
                    Case::DamagedCopy => {
                        std::fs::write(&dest, b"synthetic video bytez").expect("damage the copy");
                    }
                }
                let placed = unnumbered(&Disk::process().fingerprint_blocking(&dest).unwrap());
                let landed_bytes = std::fs::read(&dest).expect("the copy");
                let source_bytes = std::fs::read(&source).expect("the source");

                let taken_back = take_back_placed(
                    &source,
                    &dest,
                    Landed::Copy {
                        placed: Some(&placed),
                        source: &source_mark,
                        depth,
                        content: &content,
                    },
                );

                if case == Case::LookAlikeSource {
                    assert_eq!(taken_back, TakeBack::KeptForSource, "{depth:?}");
                    assert_eq!(
                        std::fs::read(&dest).expect("the copy is kept"),
                        landed_bytes
                    );
                } else {
                    assert_eq!(taken_back, TakeBack::Removed, "{depth:?} {case:?}");
                    assert!(!dest.exists(), "{depth:?} {case:?}: the copy is taken back");
                }
                assert_eq!(std::fs::read(&source).expect("source"), source_bytes);
                assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
            }
        }
    }

    #[test]
    fn a_copy_whose_name_does_not_read_is_kept_beside_a_look_alike_source() {
        use scryer_application::error_reasons::import;

        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            force_destination_read_failure: true,
            after_copy_promoted: Some(|source, _| {
                let modified = std::fs::metadata(source)
                    .and_then(|metadata| metadata.modified())
                    .expect("source time");
                let swap = source.with_extension("swap");
                std::fs::write(&swap, b"other synthetic bytes").expect("write look-alike");
                std::fs::File::options()
                    .write(true)
                    .open(&swap)
                    .and_then(|file| file.set_modified(modified))
                    .expect("match the time");
                std::fs::rename(&swap, source).expect("swap the look-alike in");
            }),
            ..Default::default()
        };

        let error = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Quick,
            None,
            None,
        )
        .expect_err("the copy did not read");

        assert_eq!(
            error.reason(),
            Some(import::COPY_KEPT_SOURCE_GONE),
            "{error:?}"
        );
        assert_eq!(
            std::fs::read(&dest).expect("the landed copy is kept"),
            b"synthetic video bytes"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"other synthetic bytes"
        );
    }

    /// A copy that fails its proof is kept when the source was swapped, once
    /// the copy was proved, for another file of the same length and
    /// modification time: that file is not the one the copy was read from, so
    /// the copy may hold the only original bytes. The look-alike is left as
    /// it is. Only a mark that tells one file from another sees the swap; on
    /// Windows that is the source's file number, read through its handle.
    #[test]
    fn a_look_alike_swapped_in_for_the_source_keeps_the_landed_copy() {
        use scryer_application::error_reasons::import;

        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            force_destination_corruption: true,
            after_copy_assessed: Some(|source, _| {
                let modified = std::fs::metadata(source)
                    .and_then(|metadata| metadata.modified())
                    .expect("source time");
                let swap = source.with_extension("swap");
                std::fs::write(&swap, b"other synthetic bytes").expect("write look-alike");
                std::fs::File::options()
                    .write(true)
                    .open(&swap)
                    .and_then(|file| file.set_modified(modified))
                    .expect("match the time");
                std::fs::rename(&swap, source).expect("swap the look-alike in");
            }),
            ..Default::default()
        };

        let error = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Full,
            None,
            None,
        )
        .expect_err("a corrupted copy must not be imported");

        assert_eq!(
            error.reason(),
            Some(import::COPY_KEPT_SOURCE_GONE),
            "{error:?}"
        );
        assert_eq!(
            error.refusal_facts(),
            [RefusalFact {
                key: import::KEPT_PATH_FACT,
                value: RefusalFactValue::Text(dest.display().to_string()),
            }]
        );
        assert_eq!(
            std::fs::metadata(&dest)
                .expect("the landed copy is kept")
                .len(),
            size
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"other synthetic bytes"
        );
    }

    /// A file that took the destination name after the copy landed there is
    /// not this import's copy, so a failing check after the promotion leaves
    /// it where it is.
    #[test]
    fn a_failing_check_after_the_copy_landed_never_removes_a_file_that_replaced_it() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let (fingerprint, mark) = read_import_source_marked(&source).expect("read source");
        let size = std::fs::metadata(&source).expect("source metadata").len();
        let options = ImportFileOptions {
            after_copy_promoted: Some(|source, dest| {
                let other = dest.with_file_name("Sample.Other.mkv");
                std::fs::write(&other, b"someone else's file").expect("write other");
                std::fs::rename(&other, dest).expect("replace the copy");
                std::fs::write(source, b"synthetic bytes, rewritten and longer")
                    .expect("rewrite source");
            }),
            ..Default::default()
        };

        let error = copy_regular_source_to_destination(
            &source,
            &dest,
            &fingerprint,
            &mark,
            size,
            options,
            VerificationDepth::Quick,
            None,
            None,
        )
        .expect_err("the source changed");

        assert!(
            error
                .to_string()
                .contains("import source changed during import"),
            "{error}"
        );
        assert_eq!(
            std::fs::read(&dest).expect("the replacing file is kept"),
            b"someone else's file"
        );
    }

    /// A move whose cleanup guard cannot be built after the copy was
    /// verified takes back only the copy it made: a file another writer put
    /// at the destination name since is kept, and so is the source.
    #[test]
    fn a_failing_cleanup_guard_never_removes_a_file_that_replaced_the_copy() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("Sample.Title.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");

        import_file_blocking_at_depth(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                after_copy_verified: Some(|_, dest| {
                    let other = dest.with_file_name("Sample.Other.mkv");
                    std::fs::write(&other, b"someone else's file").expect("write other");
                    std::fs::rename(&other, dest).expect("replace the copy");
                }),
                ..Default::default()
            },
            VerificationDepth::Quick,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("the destination no longer matches the source");

        assert_eq!(
            std::fs::read(&dest).expect("the replacing file is kept"),
            b"someone else's file"
        );
        assert_eq!(
            std::fs::read(&source).expect("the source is kept"),
            b"synthetic video bytes"
        );
    }

    /// A move whose source is removed by someone else once the copy was
    /// verified keeps the copy: it is the only one left. So does one whose
    /// source name was made to hold another file: the copy is the last copy
    /// of what the name held.
    #[test]
    fn a_copy_whose_source_vanished_is_kept_as_the_last_copy() {
        let gone: fn(&Path, &Path) = |source, _| {
            std::fs::remove_file(source).expect("remove source");
        };
        let replaced: fn(&Path, &Path) = |source, _| {
            let other = source.with_file_name("sample-other.mkv");
            std::fs::write(&other, b"another file").expect("write other");
            std::fs::rename(&other, source).expect("replace source");
        };
        for after_copy_verified in [gone, replaced] {
            let temp = tempfile::tempdir().expect("tempdir");
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("Sample.Title.mkv");
            std::fs::write(&source, b"synthetic video bytes").expect("write source");

            let error = import_file_blocking_at_depth(
                source.clone(),
                dest.clone(),
                ImportMode::Move,
                ImportFileOptions {
                    force_cross_device_move: true,
                    after_copy_verified: Some(after_copy_verified),
                    ..Default::default()
                },
                VerificationDepth::Quick,
                None,
                None,
                ImportFilePermissions::default(),
            )
            .expect_err("the source no longer holds the file");

            use scryer_application::error_reasons::import;
            assert_eq!(error.reason(), Some(import::COPY_KEPT_SOURCE_GONE));
            assert_eq!(
                error.refusal_facts(),
                [RefusalFact {
                    key: import::KEPT_PATH_FACT,
                    value: RefusalFactValue::Text(dest.display().to_string()),
                }]
            );
            assert_eq!(
                std::fs::read(&dest).expect("the copy is kept"),
                b"synthetic video bytes"
            );
        }
    }

    /// A copy that failed its proof is kept at its final name when the
    /// source then does not read: nothing says the source still holds the
    /// data, so the copy may be the only one. The source is untouched.
    #[cfg(unix)]
    #[test]
    fn a_copy_that_failed_its_proof_is_kept_when_the_source_does_not_read() {
        use std::os::unix::fs::PermissionsExt;

        /// Opens the folder again when dropped, so a failing assertion never
        /// leaves the temporary folder undeletable.
        struct Reopen(PathBuf);
        impl Drop for Reopen {
            fn drop(&mut self) {
                let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
            }
        }

        let temp = tempfile::tempdir().expect("tempdir");
        let downloads = temp.path().join("downloads");
        std::fs::create_dir_all(&downloads).expect("downloads");
        let source = downloads.join("sample-source.mkv");
        let dest = temp.path().join("library/Sample.Title.mkv");
        std::fs::create_dir_all(dest.parent().unwrap()).expect("library");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");

        // SAFETY: geteuid has no preconditions.
        if unsafe { libc::geteuid() } == 0 {
            // Root reads through a closed folder, so the source would read
            // and the test would prove nothing.
            return;
        }
        let reopen = Reopen(downloads.clone());

        let error = import_file_blocking_at_depth(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                force_destination_corruption: true,
                after_copy_assessed: Some(|source, _| {
                    let folder = source.parent().unwrap();
                    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o000))
                        .expect("close the source folder");
                }),
                ..Default::default()
            },
            VerificationDepth::Full,
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("a corrupted copy must not be imported");
        drop(reopen);

        // A failed proof names no reason, and a source that did not read is
        // not one that is gone: no kept-copy reason or path is claimed.
        assert!(matches!(error, AppError::Repository(_)), "{error:?}");
        assert_eq!(error.reason(), None, "{error:?}");
        assert!(
            dest.exists(),
            "the copy is kept while the source does not read"
        );
        assert_eq!(
            std::fs::read(&source).expect("the source is untouched"),
            b"synthetic video bytes"
        );
    }

    /// An import that finds its source missing puts back the file an
    /// interrupted cleanup left at the source's set-aside name, then reads
    /// the source as usual; with nothing set aside, the source is missing as
    /// before. Nothing is removed.
    #[test]
    fn an_import_puts_back_a_source_an_interrupted_cleanup_set_aside() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let aside = disk::aside_path_for(&source);
        std::fs::write(&aside, b"synthetic video bytes").expect("set-aside file");

        snapshot_import_source_blocking(source.clone()).expect("the source is put back");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );
        assert!(!aside.exists());

        let missing = temp.path().join("absent-source.mkv");
        let error = snapshot_import_source_blocking(missing.clone()).expect_err("missing");
        assert_eq!(
            error.reason(),
            Some(scryer_application::error_reasons::import::FILE_NOT_FOUND)
        );
        assert!(!missing.exists());
    }

    /// A source held to the sample its snapshot recorded keeps the import's
    /// I/O reason when it cannot be read, and changed content is refused as
    /// a changed source. The source's bytes are never touched.
    #[test]
    fn a_source_held_to_its_snapshot_keeps_its_read_failure_reason() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("source");
        let snapshot = snapshot_import_source_blocking(source.clone()).expect("snapshot");
        let fingerprint = fingerprint_import_source(&source).expect("read source");

        ensure_expected_source_snapshot(&source, &fingerprint, Some(&snapshot))
            .expect("the source still holds its sample");

        std::fs::write(&source, b"synthetic other bytes").expect("rewrite source");
        let changed = ensure_expected_source_snapshot(&source, &fingerprint, Some(&snapshot))
            .expect_err("changed content");
        assert_eq!(changed.reason(), None, "{changed:?}");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic other bytes"
        );

        std::fs::remove_file(&source).expect("remove fixture source");
        let missing = ensure_expected_source_snapshot(&source, &fingerprint, Some(&snapshot))
            .expect_err("missing source");
        assert_eq!(
            missing.reason(),
            Some(scryer_application::error_reasons::import::FILE_NOT_FOUND),
            "{missing:?}"
        );
    }

    /// A source an interrupted cleanup set aside that cannot be put back
    /// stops a cleanup-only retry, and an import, with the set-aside name in
    /// the kept-path fact: the file there may be the only copy, in the
    /// download's folder, so the cleanup is not done and nothing is removed.
    /// Once it can go back, the cleanup puts it back and finishes.
    #[cfg(unix)]
    #[test]
    fn a_set_aside_source_that_cannot_go_back_stops_its_cleanup() {
        use scryer_application::error_reasons::import;
        use std::os::unix::fs::PermissionsExt;
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("sample-source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Sample.mkv");
        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");
        let guard = result.source_cleanup.expect("cleanup guard");

        let aside = disk::aside_path_for(&source);
        std::fs::rename(&source, &aside).expect("set the source aside");
        let set = |mode| {
            std::fs::set_permissions(source_dir.path(), std::fs::Permissions::from_mode(mode))
                .expect("folder permissions")
        };
        set(0o555);
        // A user the permissions do not bind renames anyway; nothing to test.
        let probe = source_dir.path().join("probe");
        if std::fs::write(&probe, b"").is_ok() {
            let _ = std::fs::remove_file(&probe);
            set(0o755);
            return;
        }
        let kept = [RefusalFact {
            key: import::KEPT_PATH_FACT,
            value: RefusalFactValue::Text(aside.display().to_string()),
        }];
        let cleanup = remove_import_source_after_verified_import_blocking(
            guard.clone(),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("a set-aside source that cannot go back is not done");
        let start =
            snapshot_import_source_blocking(source.clone()).expect_err("an import stops at it too");
        set(0o755);
        for error in [cleanup, start] {
            assert!(error.requires_manual_reconciliation(), "{error:?}");
            assert_eq!(error.reason(), Some(import::DESTINATION_ALIAS_UNKNOWN));
            assert_eq!(error.refusal_facts(), &kept);
        }
        assert_eq!(
            std::fs::read(&aside).ok(),
            Some(b"synthetic video bytes".to_vec())
        );
        assert!(!source.exists());

        remove_import_source_after_verified_import_blocking(
            guard,
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("the source goes back and the cleanup finishes");
        assert!(!aside.exists());
        assert!(!source.exists());
        assert_eq!(
            std::fs::read(&dest).ok(),
            Some(b"synthetic video bytes".to_vec())
        );
    }

    /// A turn given up leaves nothing behind once another is taken: the map
    /// holds only turns held or awaited, however many paths came before.
    #[tokio::test]
    async fn source_turns_keep_only_turns_still_held() {
        let turns = SourceTurns::default();
        for index in 0..1_000 {
            let _turn = turns
                .take(Path::new(&format!("/srv/fixture-media/sample-{index}.mkv")))
                .await;
        }
        let held = turns.take(Path::new("/srv/fixture-media/held.mkv")).await;
        let live = |turns: &SourceTurns| turns.turns.lock().expect("turns").len();
        assert_eq!(live(&turns), 1);
        drop(held);
        let _next = turns.take(Path::new("/srv/fixture-media/next.mkv")).await;
        assert_eq!(live(&turns), 1);
    }

    /// While a cleanup holds its turn at a source path, an import of that
    /// path does not start, so it cannot put back a source the cleanup has
    /// set aside that moment; once the turn is given up, the import puts it
    /// back as usual.
    #[tokio::test]
    async fn an_import_waits_for_a_cleanup_of_its_source_before_putting_it_back() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let aside = disk::aside_path_for(&source);
        std::fs::write(&aside, b"synthetic video bytes").expect("set-aside file");
        let importer = FsFileImporter::new();

        let cleanup_turn = SourceTurns::shared().take(&source).await;
        let mut snapshot = std::pin::pin!(importer.snapshot_import_source(&source));
        tokio::select! {
            biased;
            _ = &mut snapshot => panic!("the import started during the cleanup's turn"),
            () = std::future::ready(()) => {}
        }
        assert!(aside.exists(), "nothing is put back during the cleanup");
        assert!(!source.exists());

        drop(cleanup_turn);
        snapshot.await.expect("the source is put back");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );
        assert!(!aside.exists());
    }

    /// The check of whether a library file is the download's file waits for
    /// the source's turn, as an import does, since it may set the source
    /// aside.
    #[tokio::test]
    async fn the_library_file_check_waits_for_the_source_turn() {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let library = temp.path().join("sample-library.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("source");
        std::fs::write(&library, b"other synthetic bytes").expect("library file");
        let importer = FsFileImporter::new();

        let cleanup_turn = SourceTurns::shared().take(&source).await;
        let mut check = std::pin::pin!(importer.library_file_is_import_source(
            &source,
            &library,
            VerificationDepth::Quick,
        ));
        tokio::select! {
            biased;
            _ = &mut check => panic!("the check ran during the cleanup's turn"),
            () = std::future::ready(()) => {}
        }
        drop(cleanup_turn);
        assert!(!check.await.expect("told"), "separate files");
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );
    }

    /// A hard link whose source name is removed, or made to name another
    /// file, before the source is read again is the last name of the data,
    /// so a failing import keeps it, in one process and on the fast lane.
    #[cfg(unix)]
    #[test]
    fn a_hard_link_whose_source_name_went_is_kept_as_the_last_name() {
        let gone: fn(&Path, &Path) = |source, _| {
            std::fs::remove_file(source).expect("remove source");
        };
        let replaced: fn(&Path, &Path) = |source, _| {
            let other = source.with_file_name("sample-other.mkv");
            std::fs::write(&other, b"another file").expect("write other");
            std::fs::rename(&other, source).expect("replace source");
        };
        for (after_hard_link, fast) in [
            (gone, false),
            (replaced, false),
            (gone, true),
            (replaced, true),
        ] {
            let temp = tempfile::tempdir().expect("tempdir");
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("library/Sample.Title.mkv");
            std::fs::create_dir_all(dest.parent().unwrap()).expect("library");
            std::fs::write(&source, b"synthetic video bytes").expect("write source");
            let options = ImportFileOptions {
                after_hard_link: Some(after_hard_link),
                ..Default::default()
            };
            let error = if fast {
                let prepared = prepare_import_placement_blocking(
                    source.clone(),
                    dest.clone(),
                    options,
                    VerificationDepth::default(),
                    true,
                    None,
                    None,
                    ImportFilePermissions::default(),
                )
                .expect("prepare placement");
                match try_fast_import_placement_blocking(prepared) {
                    Err(error) => error,
                    Ok(_) => panic!("the source changed"),
                }
            } else {
                import_file_blocking_at_depth(
                    source.clone(),
                    dest.clone(),
                    ImportMode::Move,
                    options,
                    VerificationDepth::default(),
                    None,
                    None,
                    ImportFilePermissions::default(),
                )
                .expect_err("the source changed")
            };
            assert_eq!(
                std::fs::read(&dest).expect("the link is kept"),
                b"synthetic video bytes",
                "fast={fast}: {error}"
            );
        }
    }

    fn import_in_one_process(
        source: &Path,
        dest: &Path,
        options: ImportFileOptions,
    ) -> AppResult<ImportFileResult> {
        import_hardlink_or_copy_blocking(
            source.to_path_buf(),
            dest.to_path_buf(),
            options,
            VerificationDepth::default(),
            false,
            None,
            None,
            ImportFilePermissions::default(),
        )
    }

    fn fast_lane_error(source: &Path, dest: &Path, options: ImportFileOptions) -> AppError {
        let coordinator = ImportPlacementCoordinator::new(1, 2);
        let mut prepared = prepare_in_process(source, dest, options, false);
        coordinator.ready_fast_placement(&mut prepared, false, ImportSourceAfterImport::Kept);
        match try_fast_import_placement_blocking(prepared) {
            Err(error) => error,
            Ok(_) => panic!("the fast lane must refuse"),
        }
    }

    /// The link did not prove and was gone before it could be removed. The
    /// single-process lane copies instead; the fast lane refuses, as it
    /// cannot tell what took the name.
    #[test]
    fn an_unproven_link_that_is_already_gone_answers_by_lane() {
        let options = ImportFileOptions {
            link_answer: LinkAnswer::AlreadyGone,
            ..Default::default()
        };
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("sample-source.mkv");
        let dest = temp.path().join("library/Sample.Title.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");

        let result = import_in_one_process(&source, &dest, options).expect("the copy lands");
        assert_eq!(result.strategy, ImportStrategy::Copy);
        assert_eq!(
            std::fs::read(&dest).expect("dest"),
            b"synthetic video bytes"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );

        let dest = temp.path().join("library/Sample.Second.mkv");
        let said = fast_lane_error(&source, &dest, options).to_string();
        assert!(
            said.contains("failed to remove partial hardlink destination"),
            "{said}"
        );
        assert!(!dest.exists());
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"synthetic video bytes"
        );
    }

    /// The source was swapped and another writer's file holds the name, which
    /// the disk service left alone. Both lanes say the source changed, and
    /// neither touches that file.
    #[test]
    fn a_link_left_alone_beside_a_swapped_source_is_a_changed_source() {
        let options = ImportFileOptions {
            link_answer: LinkAnswer::LeftAloneAfterSourceSwap,
            ..Default::default()
        };
        for fast in [false, true] {
            let temp = tempfile::tempdir().expect("tempdir");
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("library/Sample.Title.mkv");
            std::fs::write(&source, b"synthetic video bytes").expect("write source");

            let error = match fast {
                true => fast_lane_error(&source, &dest, options),
                false => {
                    import_in_one_process(&source, &dest, options).expect_err("the source changed")
                }
            };
            let said = error.to_string();
            assert!(
                said.contains("import source changed during import"),
                "fast {fast}: {said}"
            );
            assert!(
                !said.contains("is not a regular file"),
                "fast {fast}: {said}"
            );
            assert_eq!(std::fs::read(&dest).expect("dest"), b"another writer");
            assert_eq!(
                std::fs::read(&source).expect("source"),
                b"a different, longer payload"
            );
        }
    }

    /// Another writer's file took the name after the link was made, and the
    /// disk service left it alone. Both lanes answer as for an occupied name:
    /// nothing is copied over that file, and the source stays.
    #[test]
    fn a_link_left_alone_for_another_writer_is_an_occupied_name() {
        let options = ImportFileOptions {
            link_answer: LinkAnswer::LeftAlone,
            ..Default::default()
        };
        for fast in [false, true] {
            let temp = tempfile::tempdir().expect("tempdir");
            let source = temp.path().join("sample-source.mkv");
            let dest = temp.path().join("library/Sample.Title.mkv");
            std::fs::write(&source, b"synthetic video bytes").expect("write source");

            let outcome = match fast {
                true => Err(fast_lane_error(&source, &dest, options)),
                false => import_in_one_process(&source, &dest, options),
            };
            let error = outcome.expect_err("the name is occupied");
            assert_eq!(
                error.reason(),
                Some(scryer_application::error_reasons::import::DESTINATION_OCCUPIED),
                "fast {fast}: {error}"
            );
            assert_eq!(
                std::fs::read(&dest).expect("dest"),
                b"another writer",
                "fast {fast}"
            );
            assert_eq!(
                std::fs::read(&source).expect("source"),
                b"synthetic video bytes"
            );
        }
    }

    #[test]
    fn move_mode_copy_failure_leaves_source() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");
        std::fs::create_dir(scryer_application::import_staging_path(&dest))
            .expect("create temp conflict");

        let error = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("copy should fail");

        assert!(error.to_string().contains("import copy failed"));
        assert!(source.exists());
        assert!(!dest.exists());
    }

    #[test]
    fn move_mode_verification_failure_leaves_source() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let error = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                force_copy_verification_failure: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("verification should fail");

        assert!(error.to_string().contains("copy verification failed"));
        assert!(source.exists());
        assert!(!dest.exists());
    }

    /// A placement that fails removes the folders it created for its
    /// destination once they are empty, and no folder that was there before.
    #[test]
    fn a_failed_placement_prunes_only_the_empty_folders_it_created() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let library = tempfile::tempdir().expect("library tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"synthetic video bytes").expect("write source");
        let existing = library.path().join("Sample Show");
        std::fs::create_dir(&existing).expect("an existing title folder");
        let season = existing.join("Season 01").join("Extras");
        let dest = season.join("Sample.Show.S01E01.mkv");

        import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                force_copy_verification_failure: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect_err("verification fails");

        assert!(source.exists(), "the source is kept");
        assert!(
            !existing.join("Season 01").exists(),
            "the folders the import created are removed"
        );
        assert!(existing.is_dir(), "the folder that was there stays");
    }

    #[test]
    fn move_mode_cleanup_delete_failure_reports_failure_without_removing_dest() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        let guard = result.source_cleanup.expect("cleanup guard");
        let error = remove_import_source_after_verified_import_blocking(
            guard.clone(),
            dest.clone(),
            ImportFileOptions {
                force_delete_failure: true,
                ..Default::default()
            },
        )
        .expect_err("delete should fail");

        assert!(error.to_string().contains("failed to remove source"));
        assert!(source.exists());
        assert!(dest.exists());
        remove_import_source_after_verified_import_blocking(
            guard,
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("cleanup retry must converge after the transient failure");
        assert!(!source.exists());
        assert_eq!(std::fs::read(&dest).unwrap(), b"fake video bytes");
    }

    #[test]
    fn move_mode_cleanup_refuses_changed_source() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        std::fs::write(&source, b"different video bytes").expect("change source");
        let error = remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("changed source should fail cleanup");

        assert!(matches!(error, AppError::Repository(_)), "{error:?}");
        assert_eq!(
            std::fs::read(&source).ok(),
            Some(b"different video bytes".to_vec())
        );
        assert_eq!(
            std::fs::read(&dest).ok(),
            Some(b"fake video bytes".to_vec())
        );
    }

    /// A source already gone at cleanup leaves nothing to remove and nothing
    /// to compare the destination with: the cleanup is done, and the
    /// destination is left as it is, whatever it now holds. The guard keeps
    /// no sample of the destination to hold it to.
    #[test]
    fn move_mode_cleanup_with_a_missing_source_removes_nothing_and_is_done() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        std::fs::remove_file(&source).expect("remove source");
        let guard = result.source_cleanup.expect("cleanup guard");
        remove_import_source_after_verified_import_blocking(
            guard.clone(),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("a source already gone beside a proven destination is done");
        assert_eq!(
            std::fs::read(&dest).ok(),
            Some(b"fake video bytes".to_vec())
        );
        assert!(!disk::aside_path_for(&source).exists());

        std::fs::write(&dest, b"other video bytes").expect("rewrite destination");
        remove_import_source_after_verified_import_blocking(
            guard,
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("a source already gone leaves nothing to remove");
        assert!(!source.exists());
        assert_eq!(
            std::fs::read(&dest).ok(),
            Some(b"other video bytes".to_vec())
        );
    }

    /// An import whose destination is its source's own path ends on that file
    /// in every mode, with nothing placed and nothing to remove.
    #[test]
    fn an_import_onto_its_own_path_is_the_library_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        for mode in [ImportMode::Move, ImportMode::HardlinkOrCopy] {
            let result = import_file_blocking(
                source.clone(),
                source.clone(),
                mode,
                ImportFileOptions::default(),
                None,
                None,
                ImportFilePermissions::default(),
            )
            .expect("one path");
            assert_eq!(
                result.source_disposition,
                ImportSourceDisposition::IsLibraryFile,
                "{mode:?}"
            );
            assert!(result.source_cleanup.is_none(), "{mode:?}");
            assert_eq!(
                std::fs::read(&source).ok(),
                Some(b"fake video bytes".to_vec())
            );
        }
    }

    #[test]
    fn move_mode_cleanup_refuses_missing_destination() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        std::fs::remove_file(&dest).expect("remove dest");
        let error = remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("missing dest should fail cleanup");

        assert!(error.to_string().contains("destination is missing"));
        assert!(source.exists());
    }

    #[test]
    fn move_mode_cleanup_refuses_changed_destination_with_same_size() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        std::fs::write(&dest, b"same size change").expect("change dest");
        let error = remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("changed dest should fail cleanup");

        assert!(error.to_string().contains("destination proof changed"));
        assert!(source.exists());
        assert!(dest.exists());
    }

    /// A guard an earlier build wrote carries the source's file numbers, and
    /// the source may be numbered anew before cleanup runs. Numbers decide
    /// nothing: a source of the same length and time that holds the
    /// destination's bytes is removed, and the destination is kept.
    #[cfg(unix)]
    #[test]
    fn a_cleanup_guard_with_numbers_from_an_earlier_build_removes_a_renumbered_source() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");
        let neighbour = source_dir.path().join("neighbour.nfo");
        std::fs::write(&neighbour, b"unrelated").expect("write neighbour");
        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");
        let guard = result.source_cleanup.expect("cleanup guard");
        let mut stored = serde_json::to_value(&guard).expect("guard serializes");
        stored["source_identity"]["file"]["dev"] = serde_json::json!(4_242_u64);
        stored["source_identity"]["file"]["ino"] = serde_json::json!(9_191_u64);
        let earlier: ImportSourceCleanupGuard =
            serde_json::from_value(stored).expect("a guard with numbers loads");

        // The same bytes and time, put back under the name as a new file.
        let modified = std::fs::metadata(&source)
            .expect("source metadata")
            .modified()
            .expect("source mtime");
        let twin = source_dir.path().join("source.renumbered");
        std::fs::write(&twin, SYNTHETIC_PAYLOAD).expect("write twin");
        std::fs::File::options()
            .write(true)
            .open(&twin)
            .expect("open twin")
            .set_modified(modified)
            .expect("keep the source's time");
        std::fs::rename(&twin, &source).expect("renumber source");

        remove_import_source_after_verified_import_blocking(
            earlier,
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("a renumbered source of the same bytes is removed");
        assert!(!source.exists());
        assert_eq!(std::fs::read(&dest).expect("dest kept"), SYNTHETIC_PAYLOAD);
        assert_eq!(std::fs::read(&neighbour).expect("neighbour"), b"unrelated");
    }

    #[test]
    fn a_cleanup_guard_stores_no_sample_and_one_an_earlier_build_wrote_is_compared_live() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");
        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");
        let guard = result.source_cleanup.expect("cleanup guard");
        let mut stored = serde_json::to_value(&guard).expect("guard serializes");
        assert!(stored.get("source_proof").is_none());
        assert!(stored.get("dest_proof").is_none());
        assert_eq!(stored["depth"], serde_json::json!("full"));

        // A guard an earlier build wrote: samples that match neither file,
        // and no depth. It still loads, and the samples are not proof of
        // anything: the two files hold the same bytes, so the source goes.
        let sample = serde_json::json!({
            "size_bytes": 1,
            "sample_bytes": 1,
            "sample_blake3": "an-earlier-builds-sample",
        });
        let fields = stored.as_object_mut().expect("guard object");
        fields.remove("depth");
        fields.insert("source_proof".into(), sample.clone());
        fields.insert("dest_proof".into(), sample);
        let earlier: ImportSourceCleanupGuard =
            serde_json::from_value(stored).expect("an earlier guard loads");
        assert_eq!(earlier.depth, None);
        remove_import_source_after_verified_import_blocking(
            earlier,
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect("the files are compared as they are now");
        assert!(!source.exists());
        assert_eq!(std::fs::read(&dest).expect("dest kept"), SYNTHETIC_PAYLOAD);
    }

    #[test]
    fn the_library_file_check_crosses_the_worker_protocol() {
        let request = ImportFileWorkerRequest::IsSource {
            version: IMPORT_FILE_WORKER_PROTOCOL_VERSION,
            nonce: 7,
            source: PathBuf::from("/synthetic/downloads/Synthetic.Show.S01E01.mkv"),
            library_path: PathBuf::from("/synthetic/library/Synthetic Show/S01E01.mkv"),
            depth: Some(VerificationDepth::Full),
        };
        let line = serde_json::to_string(&request).expect("request serializes");
        let read: ImportFileWorkerRequest =
            serde_json::from_str(&line).expect("request deserializes");
        assert_eq!(
            import_worker_request_nonce(&read),
            (IMPORT_FILE_WORKER_PROTOCOL_VERSION, 7)
        );
        let event: ImportFileWorkerEvent = serde_json::from_str(
            &serde_json::to_string(&ImportFileWorkerEvent::IsSourceFinished {
                nonce: 7,
                is_source: true,
            })
            .expect("event serializes"),
        )
        .expect("event deserializes");
        assert!(matches!(
            event,
            ImportFileWorkerEvent::IsSourceFinished {
                nonce: 7,
                is_source: true
            }
        ));
    }

    #[test]
    fn move_mode_cleanup_refuses_changed_destination_tail_sample() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        let mut bytes =
            vec![b'a'; scryer_application::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 1024];
        bytes[scryer_application::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 1023] = b'z';
        std::fs::write(&source, &bytes).expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        let mut changed_bytes = bytes;
        changed_bytes[scryer_application::fs_integrity::IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 1023] =
            b'y';
        std::fs::write(&dest, &changed_bytes).expect("change dest tail");
        let error = remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            dest.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("changed dest tail should fail cleanup");

        assert!(error.to_string().contains("destination proof changed"));
        assert!(source.exists());
        assert!(dest.exists());
    }

    #[test]
    fn move_mode_cleanup_refuses_source_as_final_destination() {
        let source_dir = tempfile::tempdir().expect("source tempdir");
        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let source = source_dir.path().join("source.mkv");
        std::fs::write(&source, b"fake video bytes").expect("write source");
        let dest = dest_dir.path().join("Imported.Movie.mkv");

        let result = import_file_blocking(
            source.clone(),
            dest.clone(),
            ImportMode::Move,
            ImportFileOptions {
                force_cross_device_move: true,
                ..Default::default()
            },
            None,
            None,
            ImportFilePermissions::default(),
        )
        .expect("place file");

        let error = remove_import_source_after_verified_import_blocking(
            result.source_cleanup.expect("cleanup guard"),
            source.clone(),
            ImportFileOptions::default(),
        )
        .expect_err("same source and final dest should fail cleanup");

        assert_eq!(
            error.reason(),
            Some(scryer_application::error_reasons::import::DESTINATION_IS_SOURCE)
        );
        assert!(source.exists());
        assert!(dest.exists());
    }

    /// Every entry under `dir`, never followed, with each file's bytes.
    #[cfg(unix)]
    fn tree_of(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
        let mut tree = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).expect("list") {
                let path = entry.expect("entry").path();
                if std::fs::symlink_metadata(&path).expect("kind").is_dir() {
                    pending.push(path.clone());
                    tree.push((path, None));
                } else {
                    tree.push((path.clone(), Some(std::fs::read(&path).expect("bytes"))));
                }
            }
        }
        tree.sort();
        tree
    }

    /// An import into a title folder that is still a link below the library
    /// root is refused with the link reason, and nothing is written through
    /// the link; once the folder is a real folder the same import lands.
    #[cfg(unix)]
    #[tokio::test]
    async fn import_into_a_linked_title_folder_is_refused_until_it_is_converted() {
        let dirs = [(); 3].map(|()| tempfile::tempdir().expect("tempdir"));
        let [root, outside, downloads] =
            [0, 1, 2].map(|at| std::fs::canonicalize(dirs[at].path()).expect("resolve"));
        let target = outside.join("store").join("Fixture Show");
        std::fs::create_dir_all(target.join("Season 01")).expect("target");
        std::fs::write(
            target.join("Season 01").join("Fixture.Show.S01E01.mkv"),
            b"one",
        )
        .expect("episode");
        let folder = root.join("Fixture Show");
        symlink(&target, &folder).expect("link");
        let source = downloads.join("Fixture.Show.S01E02.mkv");
        std::fs::write(&source, b"episode two").expect("source");
        scryer_application::disk::Disk::process().set_volumes([(
            root.clone(),
            scryer_application::disk::VolumeClass::LibraryRoot,
        )]);
        let before = tree_of(&target);
        let importer = FsFileImporter::new();

        for dest in [
            folder.join("Season 01").join("Fixture.Show.S01E02.mkv"),
            folder.join("Season 02").join("Fixture.Show.S02E01.mkv"),
        ] {
            for mode in [ImportMode::HardlinkOrCopy, ImportMode::Move] {
                let error = importer
                    .import_file(&source, &dest, mode, None)
                    .await
                    .expect_err("refused behind a link");
                assert_eq!(
                    error.reason(),
                    Some(scryer_application::disk::reason::DISK_LINK_NOT_FOLLOWED),
                    "{error:?}"
                );
                assert!(
                    error.to_string().contains("library scan or refresh"),
                    "{error}"
                );
            }
        }
        assert_eq!(tree_of(&target), before);
        assert_eq!(std::fs::read(&source).expect("source"), b"episode two");

        // Converted as a scan does: a real folder holding links.
        std::fs::remove_file(&folder).expect("unlink");
        std::fs::create_dir_all(folder.join("Season 01")).expect("folder");
        symlink(
            target.join("Season 01").join("Fixture.Show.S01E01.mkv"),
            folder.join("Season 01").join("Fixture.Show.S01E01.mkv"),
        )
        .expect("file link");
        let dest = folder.join("Season 01").join("Fixture.Show.S01E02.mkv");
        importer
            .import_file(&source, &dest, ImportMode::HardlinkOrCopy, None)
            .await
            .expect("imported after conversion");
        assert_eq!(std::fs::read(&dest).expect("placed"), b"episode two");
        assert_eq!(tree_of(&target), before);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn import_file_preserves_symlink_sources() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source_target = dir.path().join("source-target.mkv");
        std::fs::write(&source_target, b"fake video bytes").expect("write target");
        let source_link = dir.path().join("source-link.mkv");
        let relative_target = PathBuf::from("source-target.mkv");
        symlink(&relative_target, &source_link).expect("create source symlink");

        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let dest_path = dest_dir.path().join("Imported.Movie.mkv");
        let result = FsFileImporter::new()
            .import_file(&source_link, &dest_path, ImportMode::HardlinkOrCopy, None)
            .await
            .expect("import symlink");

        assert_eq!(result.strategy, ImportStrategy::Symlink);
        assert_eq!(result.size_bytes, 16);
        assert!(
            std::fs::symlink_metadata(&dest_path)
                .expect("dest metadata")
                .file_type()
                .is_symlink()
        );
        assert!(
            !std::fs::read_link(&dest_path)
                .expect("read dest symlink")
                .is_absolute()
        );
        assert_eq!(
            std::fs::canonicalize(&dest_path).expect("canonicalize dest symlink"),
            std::fs::canonicalize(&source_target).expect("canonicalize source target")
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn import_file_rejects_retargeted_symlink_source_after_snapshot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source_target = dir.path().join("source-target.mkv");
        let replacement_target = dir.path().join("replacement-target.mkv");
        std::fs::write(&source_target, b"fake video bytes").expect("write target");
        std::fs::write(&replacement_target, b"other video bytes").expect("write replacement");
        let source_link = dir.path().join("source-link.mkv");
        symlink(PathBuf::from("source-target.mkv"), &source_link).expect("create source symlink");

        let importer = FsFileImporter::new();
        let snapshot = importer
            .snapshot_import_source(&source_link)
            .await
            .expect("snapshot symlink source");
        std::fs::remove_file(&source_link).expect("remove old source symlink");
        symlink(PathBuf::from("replacement-target.mkv"), &source_link)
            .expect("retarget source symlink");

        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let dest_path = dest_dir.path().join("Imported.Movie.mkv");
        let error = importer
            .import_file(
                &source_link,
                &dest_path,
                ImportMode::HardlinkOrCopy,
                Some(&snapshot),
            )
            .await
            .expect_err("changed symlink source should fail import");

        assert!(
            error
                .to_string()
                .contains("import source changed after validation")
        );
        assert!(!dest_path.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn move_mode_cleanup_removes_source_symlink_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source_target = dir.path().join("source-target.mkv");
        std::fs::write(&source_target, b"fake video bytes").expect("write target");
        let source_link = dir.path().join("source-link.mkv");
        symlink(PathBuf::from("source-target.mkv"), &source_link).expect("create source symlink");

        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let dest_path = dest_dir.path().join("Imported.Movie.mkv");
        let result = FsFileImporter::new()
            .import_file(&source_link, &dest_path, ImportMode::Move, None)
            .await
            .expect("import symlink");

        assert_eq!(result.strategy, ImportStrategy::Symlink);
        assert!(source_link.exists());
        assert!(source_target.exists());
        assert!(dest_path.exists());

        FsFileImporter::new()
            .remove_import_source_after_verified_import(
                result.source_cleanup.expect("cleanup guard"),
                &dest_path,
            )
            .await
            .expect("cleanup symlink source");

        assert!(!source_link.exists());
        assert!(source_target.exists());
        assert!(dest_path.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn import_file_rejects_broken_symlink_sources() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source_link = dir.path().join("broken-link.mkv");
        symlink(PathBuf::from("missing-target.mkv"), &source_link).expect("create broken symlink");

        let dest_dir = tempfile::tempdir().expect("dest tempdir");
        let dest_path = dest_dir.path().join("Imported.Movie.mkv");
        let error = FsFileImporter::new()
            .import_file(&source_link, &dest_path, ImportMode::HardlinkOrCopy, None)
            .await
            .expect_err("broken symlink should fail");

        assert!(
            error
                .to_string()
                .contains("import symlink target not found")
        );
    }

    /// A streaming client's handoff folder holds named links into its mount,
    /// whose files are extensionless and named by id. The library link names
    /// the mount file itself, so it keeps working once the client clears the
    /// handoff folder, and it keeps the handoff link's name and extension.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_handoff_link_into_a_mount_imports_as_a_link_to_the_mount_file() {
        let root = tempfile::tempdir().expect("tempdir");
        let item = "0b1c2d3e-4f50-4617-8293-a4b5c6d7e8f9";
        let shard = root.path().join("mount/.ids/0/b/1/c/2");
        std::fs::create_dir_all(&shard).expect("create mount shard");
        let mount_file = shard.join(item);
        std::fs::write(&mount_file, b"synthetic streamed video").expect("write mount file");
        let job = root
            .path()
            .join("mount/completed-symlinks/tv/Example.Show.S01E01.1080p.WEB-DL");
        std::fs::create_dir_all(&job).expect("create handoff folder");
        let handoff_link = job.join("Example.Show.S01E01.1080p.WEB-DL.mkv");
        symlink(&mount_file, &handoff_link).expect("create handoff link");

        let library = root.path().join("library/Example Show/Season 01");
        std::fs::create_dir_all(&library).expect("create library folder");
        let dest_path = library.join("Example Show - S01E01.mkv");
        let result = FsFileImporter::new()
            .import_file(&handoff_link, &dest_path, ImportMode::HardlinkOrCopy, None)
            .await
            .expect("import handoff link");

        assert_eq!(result.strategy, ImportStrategy::Symlink);
        let written = std::fs::read_link(&dest_path).expect("read library link");
        assert!(
            written.ends_with(format!(".ids/0/b/1/c/2/{item}")),
            "the library link names the mount file: {}",
            written.display()
        );
        assert!(
            !written
                .components()
                .any(|part| part.as_os_str() == "completed-symlinks"),
            "the library link must not pass through the handoff folder: {}",
            written.display()
        );

        // The client clears its handoff folder once its history row goes.
        std::fs::remove_file(&handoff_link).expect("remove handoff link");
        std::fs::remove_dir(&job).expect("remove handoff folder");
        assert_eq!(
            std::fs::read(&dest_path).expect("library link still resolves"),
            b"synthetic streamed video"
        );
    }

    /// Imports from and to a network share, held in memory.
    mod on_a_share {
        use super::*;
        use scryer_disk::test_support::{CallRefusal, LostAnswer, ShareCall, TestShare};

        const DOWNLOADS: &str = "downloads/Fixture.Movie.2000.1080p";
        const LIBRARY: &str = "Movies/Fixture Movie (2000)";

        /// A download and a library folder on one share, each with a
        /// neighbour that is not part of the import.
        struct ShareFixture {
            share: TestShare,
            source: PathBuf,
            dest: PathBuf,
        }

        fn below(folder: &str, name: &str) -> String {
            format!("{folder}/{name}")
        }

        fn put_download(share: &TestShare) -> PathBuf {
            share.put_file(&below(DOWNLOADS, DOWNLOAD_NAME), SYNTHETIC_PAYLOAD);
            share.put_file(&below(DOWNLOADS, DOWNLOAD_NEIGHBOUR), b"download neighbour");
            share.path(&below(DOWNLOADS, DOWNLOAD_NAME))
        }

        fn put_library(share: &TestShare) -> PathBuf {
            share.put_file(&below(LIBRARY, LIBRARY_NEIGHBOUR), b"library neighbour");
            share.path(&below(LIBRARY, LIBRARY_NAME))
        }

        fn sorted(names: Option<Vec<String>>) -> Vec<String> {
            let mut names = names.expect("the folder is there");
            names.sort();
            names
        }

        /// Exactly the expected names, so no staged file is left, and the
        /// neighbour's bytes.
        fn assert_downloads(share: &TestShare, source: Option<&[u8]>) {
            let mut names = vec![DOWNLOAD_NEIGHBOUR.to_string()];
            if source.is_some() {
                names.insert(0, DOWNLOAD_NAME.to_string());
            }
            assert_eq!(sorted(share.names(DOWNLOADS)), names);
            assert_eq!(
                share
                    .file_bytes(&below(DOWNLOADS, DOWNLOAD_NAME))
                    .as_deref(),
                source
            );
            assert_eq!(
                share
                    .file_bytes(&below(DOWNLOADS, DOWNLOAD_NEIGHBOUR))
                    .as_deref(),
                Some(b"download neighbour".as_slice())
            );
        }

        fn assert_library(share: &TestShare, dest: Option<&[u8]>) {
            let mut names = vec![LIBRARY_NEIGHBOUR.to_string()];
            if dest.is_some() {
                names.push(LIBRARY_NAME.to_string());
            }
            assert_eq!(sorted(share.names(LIBRARY)), names);
            assert_eq!(
                share.file_bytes(&below(LIBRARY, LIBRARY_NAME)).as_deref(),
                dest
            );
            assert_eq!(
                share
                    .file_bytes(&below(LIBRARY, LIBRARY_NEIGHBOUR))
                    .as_deref(),
                Some(b"library neighbour".as_slice())
            );
        }

        /// The calls that carry file bytes to the share or remove a name.
        fn written_or_removed(share: &TestShare) -> u64 {
            [
                ShareCall::WriteWhole,
                ShareCall::StartFile,
                ShareCall::WriteBytes,
                ShareCall::FinishFile,
                ShareCall::RemoveFile,
                ShareCall::RemoveFolder,
            ]
            .into_iter()
            .map(|call| share.calls(call))
            .sum()
        }

        async fn import(
            importer: &FsFileImporter,
            source: &Path,
            dest: &Path,
            mode: ImportMode,
            after: ImportSourceAfterImport,
            depth: VerificationDepth,
        ) -> AppResult<ImportFileResult> {
            importer
                .import_file_verified_with_execution_context(
                    source,
                    dest,
                    mode,
                    None,
                    None,
                    &ImportFilePermissions {
                        set_permissions_linux: true,
                        file_chmod: Some("640".into()),
                        ..Default::default()
                    },
                    &ImportFileExecutionContext::new("fixture-client", "fixture")
                        .with_source_after_import(after),
                    depth,
                )
                .await
        }

        /// The snapshot taken before an import names why the share did not
        /// give the source.
        #[tokio::test]
        async fn a_source_snapshot_that_fails_names_its_fault() {
            use scryer_disk::test_support::ConnectRefusal;
            use scryer_domain::ImportSourceFault as Fault;
            let share = TestShare::mount();
            let source = put_download(&share);
            let importer = FsFileImporter::new();
            let absent = share.path(&below(DOWNLOADS, "absent.mkv"));
            let faulted = async |source: &Path, expected: Fault| {
                let answer = tokio::time::timeout(
                    std::time::Duration::from_secs(120),
                    importer.snapshot_import_source(source),
                )
                .await
                .expect("the snapshot answers");
                let error = answer.expect_err("the source cannot be read");
                assert_eq!(error.import_source_fault(), Some(expected), "{error:?}");
            };
            for (refusal, fault) in [
                (ConnectRefusal::ConnectionRefused, Fault::ConnectionRefused),
                (ConnectRefusal::HostUnreachable, Fault::HostUnreachable),
                (ConnectRefusal::SignInRefused, Fault::SignInRefused),
                (ConnectRefusal::ShareNotFound, Fault::ShareNotFound),
                (ConnectRefusal::TimedOut, Fault::TimedOut),
            ] {
                share.refuse_connections(Some(refusal));
                faulted(&source, fault).await;
                share.refuse_connections(None);
            }
            share.refuse(ShareCall::Stat, Some(CallRefusal::AccessDenied));
            faulted(&source, Fault::AccessDenied).await;
            share.refuse(ShareCall::Stat, None);
            faulted(&absent, Fault::Missing).await;
            drop(share);
            faulted(&source, Fault::ShareNotConnected).await;
        }

        impl ShareFixture {
            fn new() -> Self {
                let share = TestShare::mount();
                let (source, dest) = (put_download(&share), put_library(&share));
                Self {
                    share,
                    source,
                    dest,
                }
            }

            async fn import(&self, after: ImportSourceAfterImport) -> AppResult<ImportFileResult> {
                import(
                    &FsFileImporter::new(),
                    &self.source,
                    &self.dest,
                    ImportMode::HardlinkOrCopy,
                    after,
                    VerificationDepth::Quick,
                )
                .await
            }

            fn prepared(&self) -> PreparedImportPlacement {
                let mut prepared = prepare_in_process(
                    &self.source,
                    &self.dest,
                    ImportFileOptions::default(),
                    false,
                );
                prepared.source_after_import = ImportSourceAfterImport::Disposable;
                prepared
            }

            fn assert_folders(&self, source: Option<&[u8]>, dest: Option<&[u8]>) {
                assert_downloads(&self.share, source);
                assert_library(&self.share, dest);
            }
        }

        #[tokio::test]
        async fn a_download_is_hard_linked_where_the_server_links() {
            for numbers in [true, false] {
                let fixture = ShareFixture::new();
                fixture.share.set_file_numbers(numbers);

                let result = fixture
                    .import(ImportSourceAfterImport::Kept)
                    .await
                    .expect("import");

                assert_eq!(result.strategy, ImportStrategy::HardLink, "{numbers}");
                assert_eq!(
                    fixture.share.link_count(&below(LIBRARY, LIBRARY_NAME)),
                    Some(2)
                );
                assert_eq!(written_or_removed(&fixture.share), 0);
                fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), Some(SYNTHETIC_PAYLOAD));
            }
        }

        /// What one file costs, in round trips. For the link: the source and
        /// the folder as the import starts, the source again as the lane
        /// starts, the destination name, the source just before the link, the
        /// link, the new name that proves it, and the source once more. The
        /// rename and the copy open each file they prove by content, and this
        /// file is read or written whole in one call.
        #[tokio::test]
        async fn one_file_costs_a_known_number_of_round_trips() {
            let mut costs = Vec::new();
            for (links, copies, after) in [
                (true, true, ImportSourceAfterImport::Kept),
                (false, true, ImportSourceAfterImport::Disposable),
                (false, true, ImportSourceAfterImport::Kept),
                (false, false, ImportSourceAfterImport::Kept),
            ] {
                let fixture = ShareFixture::new();
                fixture.share.set_hard_links(links);
                fixture.share.set_server_copies(copies);
                let result = fixture.import(after).await.expect("import");
                costs.push((result.placement(), fixture.share.total_calls()));
            }
            assert_eq!(
                costs,
                [
                    (ImportPlacement::HardLink, 8),
                    (ImportPlacement::Renamed, 16),
                    (ImportPlacement::ServerCopy, 26),
                    // One of them is the server saying that it copies nothing,
                    // asked once a connection.
                    (ImportPlacement::Copy, 30),
                ]
            );
        }

        #[tokio::test]
        async fn a_disposable_download_is_renamed_where_no_link_can_be_made() {
            for (refusal, numbers) in [(None, true), (Some(CallRefusal::AccessDenied), false)] {
                let fixture = ShareFixture::new();
                fixture.share.set_file_numbers(numbers);
                match refusal {
                    None => fixture.share.set_hard_links(false),
                    refused => fixture.share.refuse(ShareCall::HardLink, refused),
                }

                let result = fixture
                    .import(ImportSourceAfterImport::Disposable)
                    .await
                    .expect("import");

                assert_renamed(&result);
                assert_eq!(fixture.share.calls(ShareCall::RenameOntoFreeName), 1);
                assert_eq!(written_or_removed(&fixture.share), 0);
                fixture.assert_folders(None, Some(SYNTHETIC_PAYLOAD));
            }
        }

        #[tokio::test]
        async fn a_move_is_renamed_where_the_link_is_refused() {
            for refusal in [CallRefusal::AccessDenied, CallRefusal::Unsupported] {
                let fixture = ShareFixture::new();
                fixture.share.refuse(ShareCall::HardLink, Some(refusal));
                // One entry point plans lanes, the other places in one call.
                let result = match refusal {
                    CallRefusal::Unsupported => {
                        FsFileImporter::new()
                            .import_file(&fixture.source, &fixture.dest, ImportMode::Move, None)
                            .await
                    }
                    _ => {
                        import(
                            &FsFileImporter::new(),
                            &fixture.source,
                            &fixture.dest,
                            ImportMode::Move,
                            ImportSourceAfterImport::Kept,
                            VerificationDepth::Quick,
                        )
                        .await
                    }
                }
                .expect("move");

                assert_renamed(&result);
                assert_eq!(written_or_removed(&fixture.share), 0);
                fixture.assert_folders(None, Some(SYNTHETIC_PAYLOAD));
            }
        }

        #[tokio::test]
        async fn a_download_that_must_stay_is_copied_where_no_link_can_be_made() {
            for refusal in [CallRefusal::Unsupported, CallRefusal::AccessDenied] {
                let fixture = ShareFixture::new();
                fixture.share.refuse(ShareCall::HardLink, Some(refusal));

                let result = fixture
                    .import(ImportSourceAfterImport::Kept)
                    .await
                    .expect("import");

                assert_eq!(result.placement(), ImportPlacement::ServerCopy);
                assert!(result.link_fallback.is_some());
                fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), Some(SYNTHETIC_PAYLOAD));
            }
        }

        /// The share's server copies the file: nothing is written from here.
        /// A quick proof has no hashes of the whole file and says so; a full
        /// one has them. A server that copies nothing is streamed.
        #[tokio::test]
        async fn a_copy_on_one_share_says_who_made_it_and_what_proved_it() {
            for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
                for copies in [true, false] {
                    let fixture = ShareFixture::new();
                    fixture.share.set_hard_links(false);
                    fixture.share.set_server_copies(copies);

                    let result = import(
                        &FsFileImporter::new(),
                        &fixture.source,
                        &fixture.dest,
                        ImportMode::HardlinkOrCopy,
                        ImportSourceAfterImport::Kept,
                        depth,
                    )
                    .await
                    .expect("import");

                    let (placement, by) = match copies {
                        true => (ImportPlacement::ServerCopy, CopiedBy::Server),
                        false => (ImportPlacement::Copy, CopiedBy::Scryer),
                    };
                    assert_eq!(result.placement(), placement);
                    let proof = result.verification.expect("a copy is verified");
                    assert_eq!(proof.copied_by, by);
                    assert_eq!(
                        proof.depth,
                        scryer_domain::AppliedVerificationDepth::exact(depth)
                    );
                    assert!(proof.permits_source_removal());
                    assert_eq!(
                        proof.hashes.is_none(),
                        copies && depth == VerificationDepth::Quick
                    );
                    assert_eq!(
                        fixture.share.calls(ShareCall::WriteBytes) == 0
                            && fixture.share.calls(ShareCall::StartFile) == 0,
                        copies
                    );
                    fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), Some(SYNTHETIC_PAYLOAD));
                }
            }
        }

        #[tokio::test]
        async fn a_taken_destination_name_refuses_the_import() {
            for links in [true, false] {
                let fixture = ShareFixture::new();
                fixture.share.set_hard_links(links);
                let taken = below(LIBRARY, LIBRARY_NAME);
                fixture.share.put_file(&taken, b"another file");

                let error = fixture
                    .import(ImportSourceAfterImport::Disposable)
                    .await
                    .expect_err("the name is taken");

                assert_eq!(
                    error.reason(),
                    Some(scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS)
                );
                fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), Some(b"another file"));
            }

            // A name taken after that check is refused by the rename itself.
            let fixture = ShareFixture::new();
            let prepared = fixture.prepared();
            fixture
                .share
                .put_file(&below(LIBRARY, LIBRARY_NAME), b"another file");
            assert!(!rename_source_into_place(&prepared.rename()).expect("stands back"));
            fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), Some(b"another file"));
        }

        #[tokio::test]
        async fn a_source_changed_after_its_snapshot_is_refused() {
            let fixture = ShareFixture::new();
            let importer = FsFileImporter::new();
            let snapshot = importer
                .snapshot_import_source(&fixture.source)
                .await
                .expect("snapshot");
            Disk::process()
                .remove_blocking(&fixture.source, Remove::File)
                .expect("remove the fixture's source");
            let changed = SYNTHETIC_PAYLOAD.to_ascii_uppercase();
            fixture
                .share
                .put_file(&below(DOWNLOADS, DOWNLOAD_NAME), &changed);

            importer
                .import_file_with_execution_context(
                    &fixture.source,
                    &fixture.dest,
                    ImportMode::HardlinkOrCopy,
                    Some(&snapshot),
                    None,
                    &ImportFilePermissions::default(),
                    &ImportFileExecutionContext::new("fixture-client", "fixture")
                        .with_source_after_import(ImportSourceAfterImport::Disposable),
                )
                .await
                .expect_err("the source changed");

            fixture.assert_folders(Some(&changed), None);
        }

        /// The rename's answer is lost: both names are read, and exactly one
        /// whole file is left either way.
        #[test]
        fn a_rename_whose_answer_is_lost_is_settled_by_both_names() {
            for when in [LostAnswer::AfterItRan, LostAnswer::BeforeItRan] {
                let fixture = ShareFixture::new();
                let prepared = fixture.prepared();
                fixture.share.reset_calls();
                stable_import_source_snapshot(&fixture.source, Some(&prepared.source_fingerprint))
                    .expect("the proof the rename lane takes first");
                let proof_calls = fixture.share.total_calls() as u32;
                fixture.share.lose_connection_at(proof_calls + 1, when);

                let renamed = rename_source_into_place(&prepared.rename());

                assert_eq!(fixture.share.calls(ShareCall::RenameOntoFreeName), 1);
                assert_eq!(written_or_removed(&fixture.share), 0);
                match when {
                    LostAnswer::AfterItRan => {
                        assert!(renamed.expect("the rename is found to have happened"));
                        fixture.assert_folders(None, Some(SYNTHETIC_PAYLOAD));
                    }
                    LostAnswer::BeforeItRan => {
                        let error = renamed.expect_err("the rename did not happen");
                        assert_eq!(
                            error.reason(),
                            Some(scryer_application::error_reasons::import::IO_FAILED)
                        );
                        assert!(!error.requires_manual_reconciliation());
                        fixture.assert_folders(Some(SYNTHETIC_PAYLOAD), None);
                    }
                }
            }
        }

        #[tokio::test]
        async fn two_volumes_are_joined_by_a_copy_at_either_depth() {
            for depth in [VerificationDepth::Quick, VerificationDepth::Full] {
                let local = tempfile::tempdir().expect("tempdir");
                let importer = FsFileImporter::new();
                let after = ImportSourceAfterImport::Disposable;
                let copied = |result: AppResult<ImportFileResult>| {
                    let result = result.expect("copy");
                    assert_eq!(result.placement(), ImportPlacement::Copy);
                    let proof = result.verification.expect("a copy is verified");
                    assert_eq!(
                        proof.depth,
                        scryer_domain::AppliedVerificationDepth::exact(depth)
                    );
                    assert!(proof.permits_source_removal());
                };

                // From one share to another.
                let (from, to) = (TestShare::mount(), TestShare::mount());
                let (source, dest) = (put_download(&from), put_library(&to));
                let mode = ImportMode::HardlinkOrCopy;
                copied(import(&importer, &source, &dest, mode, after, depth).await);
                assert_downloads(&from, Some(SYNTHETIC_PAYLOAD));
                assert_library(&to, Some(SYNTHETIC_PAYLOAD));

                // From a share to a local folder.
                let on_disk = local.path().join("library/Fixture Movie (2000).mkv");
                copied(import(&importer, &source, &on_disk, mode, after, depth).await);
                assert_eq!(
                    std::fs::read(&on_disk).expect("read the copy"),
                    SYNTHETIC_PAYLOAD
                );
                assert_downloads(&from, Some(SYNTHETIC_PAYLOAD));

                // From a local folder to a share, whose folder is made.
                let new_folder = "Movies/Fixture Film (2001)";
                let dest = to.path(&below(new_folder, LIBRARY_NAME));
                copied(import(&importer, &on_disk, &dest, mode, after, depth).await);
                assert_eq!(
                    to.file_bytes(&below(new_folder, LIBRARY_NAME)).as_deref(),
                    Some(SYNTHETIC_PAYLOAD)
                );
                assert_eq!(sorted(to.names(new_folder)), [LIBRARY_NAME]);
                assert_library(&to, Some(SYNTHETIC_PAYLOAD));
                assert!(on_disk.exists(), "the local source stays");
            }
        }

        /// The worker process has no shares, so an importer that has one
        /// still does a share's work itself, from snapshot to cleanup, and
        /// hands local paths to the worker as before.
        #[tokio::test]
        async fn a_share_import_never_goes_to_the_worker_process() {
            let local = tempfile::tempdir().expect("tempdir");
            let importer =
                FsFileImporter::with_worker_executable(local.path().join("no-such-worker"));
            let fixture = ShareFixture::new();
            let context = ImportFileExecutionContext::new("fixture-client", "fixture");

            let snapshot = importer
                .snapshot_import_source(&fixture.source)
                .await
                .expect("snapshot in this process");
            let result = importer
                .import_file_with_execution_context(
                    &fixture.source,
                    &fixture.dest,
                    ImportMode::Move,
                    Some(&snapshot),
                    None,
                    &ImportFilePermissions::default(),
                    &context,
                )
                .await
                .expect("import in this process");
            assert_eq!(result.strategy, ImportStrategy::HardLink);
            importer
                .library_file_is_import_source(
                    &fixture.source,
                    &fixture.dest,
                    VerificationDepth::Quick,
                )
                .await
                .expect("library file check in this process");
            importer
                .remove_import_source_after_verified_import_with_context(
                    result.source_cleanup.expect("a move's guard"),
                    &fixture.dest,
                    &context,
                )
                .await
                .expect("cleanup in this process");
            fixture.assert_folders(None, Some(SYNTHETIC_PAYLOAD));

            let on_disk = local.path().join("Fixture.Movie.2000.mkv");
            std::fs::write(&on_disk, SYNTHETIC_PAYLOAD).expect("write a local source");
            importer
                .snapshot_import_source(&on_disk)
                .await
                .expect_err("a local path goes to the worker, which is not there");
        }

        #[test]
        fn a_file_on_a_share_that_is_not_connected_is_not_called_missing() {
            use scryer_application::error_reasons::import;
            let fixture = ShareFixture::new();
            let absent = fixture.share.path("downloads/absent.mkv");
            let reason = |path: &Path| {
                fingerprint_import_source(path)
                    .expect_err("nothing is read")
                    .reason()
            };
            assert_eq!(reason(&absent), Some(import::FILE_NOT_FOUND));
            let source = fixture.source.clone();
            drop(fixture);
            assert_eq!(reason(&source), Some(import::IO_FAILED));
        }

        #[cfg(all(unix, not(target_os = "android")))]
        #[test]
        fn an_unknown_owner_is_accepted_on_a_share_only() {
            let fixture = ShareFixture::new();
            let options = ImportFileOptions::default();
            let on_share = fingerprint_import_source(&fixture.source).expect("read the source");
            assert_eq!(on_share.file.uid, None);
            assert!(source_uid_matches_scryer(
                &fixture.source,
                &on_share,
                &options
            ));

            let local = tempfile::tempdir().expect("tempdir");
            let source = local.path().join("Fixture.Movie.2000.mkv");
            std::fs::write(&source, SYNTHETIC_PAYLOAD).expect("write source");
            let mut on_disk = fingerprint_import_source(&source).expect("read the source");
            assert_eq!(on_disk.file.uid, Some(effective_uid()));
            assert!(source_uid_matches_scryer(&source, &on_disk, &options));
            on_disk.file.uid = Some(effective_uid().wrapping_add(1));
            assert!(!source_uid_matches_scryer(&source, &on_disk, &options));
            on_disk.file.uid = None;
            assert!(!source_uid_matches_scryer(&source, &on_disk, &options));
        }
    }
}
