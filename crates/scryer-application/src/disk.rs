//! The disk service, as the application reaches it.
//!
//! The owner of every filesystem operation is the `scryer-disk` crate; this
//! module re-exports it under the paths the application and the crates above
//! it use. What stays here is what needs application state: installing the
//! configured roots on the owner, and the free-space owner in [`capacity`],
//! which samples the library roots.

pub(crate) mod capacity;
mod hash_store;
pub mod network_shares;
pub mod placement;

#[cfg(test)]
pub(crate) use hash_store::MediaFileHashStore;

pub(crate) use scryer_disk::CONTENT_SAMPLE_BYTES;
#[doc(hidden)]
#[cfg(windows)]
pub use scryer_disk::drive_roots;
#[cfg(test)]
pub(crate) use scryer_disk::open_cache_bypassed;
pub use scryer_disk::{
    Access, ApprovedFolder, AsideRemoval, CannotLink, Disk, DiskError, DiskFile, DiskFileAsync,
    Done, Doubt, Drift, EntryAlias, EntryKind, Fallback, FileInFolderRemoval, Fit,
    FolderFilesRemoval, FolderPin, FolderStanding, FolderVisit, FreeNameMove, FreeNameRename,
    Holding, IfPresent, Leftover, Link, LinkAfter, LinkOutcome, LinkProof, Listed, ListedFile,
    Mark, Method, NameRead, Open, OwnerOnly, Pair, Parents, PathFault, PathFaultCause, PathReading,
    PinnedFolder, PinnedOpen, PlaceRefusal, Placed, Placement, PutBackAside, ReadAt, ReadBefore,
    Refused, Removal, Remove, Replace, Sameness, ScratchDir, Side, Since, Staged, Staging,
    StoredVersion, SyncOutcome, Unproven, Verify, Visited, VolumeClass, Witness, aside_path_for,
    reason,
};
pub use scryer_disk::{
    BuiltFolderRemoval, LinkFolderPlan, LinkRead, LinkRemoval, LinkResolution, LinkSwap,
    LinkSwapNames, LinkSwapSettle, MissingPath, MissingPathPass, ResolvedLink, VolumeToken,
};
pub use scryer_disk::{CacheBypass, ReadBackHandle, ReadBackOpener};
pub use scryer_disk::{
    Cancel, Check, ContentHasher, ContentHashes, ContentSample, Copied, CopiedContent,
    CopyAdmission, CopyCarrier, CrcKind, Depth, Evidence, FILE_NAME_MAX_BYTES, HeldSample, Landing,
    Phase, Progress, Proof, RESUMABLE_STAGING_SUFFIX, StagedCause, StagedCopied, StagedCopy,
    StagedCopyRefusal, StagedStep, Verdict, Watch, resumable_staging_path,
};
pub use scryer_disk::{
    CheckSide, FullHashAnswer, HashAsk, HashRow, HashStore, KnownHash, LEGACY_PAYLOAD_SAMPLE_BYTES,
    ReadTimes, StoreFuture, StoredHash,
};

#[cfg(test)]
pub(crate) use scryer_disk::test_support;
pub(crate) use scryer_disk::{
    DiskClock, Offloaded, SystemClock, configured_volumes, offload, read, reusable,
    staging_path_for, write,
};

/// What one bounded read of a small file found.
pub(crate) enum SmallFile {
    Bytes(Vec<u8>),
    /// Larger than the caller's limit; nothing past the limit was read.
    TooLarge,
    /// A folder, a link or anything else that is not a regular file.
    NotAFile,
}

/// Read the regular file at `path` whole, a link not followed, when it holds
/// at most `max_bytes`. A missing file is the error `NotFound`.
///
/// On a network share: one stat, one open and the reads of its bytes.
pub(crate) async fn read_small_file(
    path: &std::path::Path,
    max_bytes: u64,
) -> std::io::Result<SmallFile> {
    use tokio::io::AsyncReadExt;
    let open = Open::read().without_following_links();
    let file = match Disk::process().open(path, open).await {
        Ok(file) => file,
        Err(error)
            if matches!(
                error.reason(),
                reason::DISK_WRONG_KIND | reason::DISK_LINK_NOT_FOLLOWED
            ) =>
        {
            return Ok(SmallFile::NotAFile);
        }
        Err(error) => return Err(error.into()),
    };
    if file.len().await? > max_bytes {
        return Ok(SmallFile::TooLarge);
    }
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .await?;
    Ok(if bytes.len() as u64 > max_bytes {
        SmallFile::TooLarge
    } else {
        SmallFile::Bytes(bytes)
    })
}

impl crate::AppUseCase {
    /// Install the configured roots on the process's owner: every library
    /// root, and a custom recycle bin. Run once at startup and after every
    /// write that adds, changes or removes one.
    ///
    /// A root's class is its role, so this reads the library list and one
    /// setting and touches no filesystem. When the roots cannot be read, the
    /// roots already installed stay.
    pub async fn install_disk_volumes(&self) {
        let library_roots = match self.storage_capacity_roots().await {
            Ok(roots) => roots,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the library roots; the disk owner keeps the roots it has");
                return;
            }
        };
        let (_, recycle_bin, _) = self.recycle_bin_config_values().await;
        Disk::process().set_volumes(configured_volumes(library_roots, recycle_bin));
        crate::location::transfer::install_copy_workers();
    }
}

/// The free-space owner, reached from the disk owner. Callers still reach it
/// through `StorageCapacity::process` until they move onto this owner.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) trait DiskCapacity {
    fn capacity(&self) -> capacity::StorageCapacity;
}

impl DiskCapacity for Disk {
    fn capacity(&self) -> capacity::StorageCapacity {
        capacity::StorageCapacity::process()
    }
}
