//! Durable existing-file decisions, separate from fresh-copy integrity checks.

use serde::{Deserialize, Serialize};

#[cfg(all(test, unit_test_group = "6"))]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileResolution {
    pub operation_id: String,
    pub title_id: String,
    pub source_path: String,
    pub original_destination: String,
    pub destination_path: String,
    pub disposition: ResolutionDisposition,
    pub completed: bool,
    pub source_version: Option<String>,
    pub destination_version: Option<String>,
    pub identity_hash: Option<String>,
    pub warning: Option<String>,
    #[serde(default)]
    pub reason_code: Option<String>,
}

/// How a resolution row's stored file versions are held to the files now.
///
/// A version's file numbers only ever say "the same file". Where they do,
/// the rest of the version is compared as this says; where they moved or are
/// missing, nothing is decided from the version, and the row's content proof
/// at the operator's depth settles it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionCheck {
    /// Every stored version compared whole, change time included: a file
    /// whose numbers still say it is the one recorded, touched since the
    /// proof even with its length and modification time put back, no longer
    /// holds it.
    Exact,
    /// The change time set aside: this pass renamed the source back from its
    /// set-aside name, which moves the change time of the file, and of the
    /// destination too where both names are one file.
    SourcePutBack,
}

/// What one stored version says of a file read now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// The numbers say the file recorded, compared as the check says.
    Held,
    /// The numbers do not say: the content proof settles it.
    Unsettled,
    /// The file is gone or unreadable, a symlink's text moved, a row that
    /// recorded no file now finds one, or the file the numbers name was
    /// written since (or, for an exact check, touched at all).
    Broken,
}

impl VersionCheck {
    /// Whether `actual`, read now, may still hold what `expected` recorded:
    /// held by its numbers, or left to a content check. `false` only where
    /// the version shows the file moved on. No probe.
    pub(super) fn may_hold(self, actual: Option<&str>, expected: &str) -> bool {
        self.standing(actual, expected) != Standing::Broken
    }

    /// What `actual`, read now, says against `expected`. No probe.
    fn standing(self, actual: Option<&str>, expected: &str) -> Standing {
        use crate::disk::{Since, StoredVersion};
        let Some(actual) = actual else {
            return Standing::Broken;
        };
        let (now, then) = (StoredVersion::new(actual), StoredVersion::new(expected));
        let since = now.since(then);
        if now.is_symlink() || then.is_symlink() {
            return match actual == expected
                || (self == Self::SourcePutBack && since == Since::Unchanged)
            {
                true => Standing::Held,
                false => Standing::Broken,
            };
        }
        // Numbers that still name the file recorded let the rest of the
        // version speak: a length or time that moved there is the file
        // written since the proof, which a content sample cannot be trusted
        // to see, so the proof is spent. Only numbers that do not say leave
        // it to the content proof.
        match (self, since) {
            (_, Since::Unsaid) => Standing::Unsettled,
            (Self::Exact, Since::Unchanged) if actual == expected => Standing::Held,
            (Self::SourcePutBack, Since::Unchanged) => Standing::Held,
            _ => Standing::Broken,
        }
    }
}

/// What a holding proof found at the source's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceName {
    Present,
    Gone,
}

/// A proof that held: what was at the source's name, and whether the
/// content proof already settled it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Held {
    source: SourceName,
    by_content: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionDisposition {
    Placed,
    Identical,
    Preserved,
    Hardlink,
    Symlink,
    Disposal(super::conflicts::DisposalProof),
}

impl FileResolution {
    pub fn is_disposal(&self) -> bool {
        matches!(self.disposition, ResolutionDisposition::Disposal(_))
    }

    /// Whether both files still hold the content this row recorded: each
    /// stored version whose file numbers still name its file, at the same
    /// length and modification time. A rename, a permission change or another
    /// link's removal moves a file's change time without changing its
    /// content, so a change time alone does not stale the proof. Numbers that
    /// moved or are missing leave it to the content proof at `depth`. For a
    /// gate that removes nothing; one that removes a file asks
    /// [`Self::proof_supports_disposal`].
    ///
    /// Probes: a read of each name, and where the numbers do not say, the
    /// content proof's reads at `depth` (see
    /// [`Self::proof_supports_disposal`]).
    pub async fn proof_is_current(&self, depth: VerificationDepth) -> bool {
        self.proof_holds_by(VersionCheck::SourcePutBack, depth)
            .await
    }

    /// [`Self::proof_is_current`] with every stored version compared whole,
    /// change time included, for a caller that reads an unexplained change
    /// time as a change to the file's links.
    pub async fn proof_is_unchanged(&self, depth: VerificationDepth) -> bool {
        self.proof_holds_by(VersionCheck::Exact, depth).await
    }

    /// Whether both files still hold what this row recorded, each stored
    /// version compared as `check` says. A content proof that could not read
    /// a file does not hold.
    pub async fn proof_holds_by(&self, check: VersionCheck, depth: VerificationDepth) -> bool {
        matches!(self.proof_holds(check, depth).await, Ok(Some(_)))
    }

    /// `None` when the proof does not hold; otherwise whether it held with
    /// the source name gone, so a caller needs no second read of it, and
    /// whether the content proof settled it.
    async fn proof_holds(
        &self,
        check: VersionCheck,
        depth: VerificationDepth,
    ) -> AppResult<Option<Held>> {
        if !self.completed || self.is_disposal() {
            return Ok(None);
        }
        let source = stored_path_to_path_buf(&self.source_path);
        let destination = stored_path_to_path_buf(&self.destination_path);
        // The disk service's read of the source itself, a link not followed:
        // the same read on every platform, and the one a hardlink proof
        // compares with the destination's.
        let source_read = Disk::process().fingerprint(&source).await;
        let destination_version = file_version(&destination).await.ok();
        let Some(expected) = self.destination_version.as_deref() else {
            return Ok(None);
        };
        let destination_standing = check.standing(destination_version.as_deref(), expected);
        if source_read
            .as_ref()
            .is_err_and(|reading| reading.exists() == Some(false))
        {
            // Cleanup may have committed before its title checkpoint. Unlinking
            // a hardlink changes ctime, but not its numbers, length or mtime.
            let standing = match destination_standing {
                Standing::Broken if self.disposition == ResolutionDisposition::Hardlink => {
                    VersionCheck::SourcePutBack.standing(destination_version.as_deref(), expected)
                }
                standing => standing,
            };
            return self.settle(standing, SourceName::Gone, depth).await;
        }
        if self.disposition == ResolutionDisposition::Hardlink {
            let (Ok(source_read), Ok(destination_read)) =
                (source_read, Disk::process().fingerprint(&destination).await)
            else {
                return Ok(None);
            };
            let standing =
                match super::execution::regular_file_sameness(&source_read, &destination_read) {
                    crate::disk::Sameness::Same => Standing::Held,
                    crate::disk::Sameness::CannotTell => Standing::Unsettled,
                    crate::disk::Sameness::Different => Standing::Broken,
                };
            return self.settle(standing, SourceName::Present, depth).await;
        }
        if destination_standing == Standing::Broken {
            return Ok(None);
        }
        let source_version = file_version(&source).await.ok();
        let source_standing = match self.source_version.as_deref() {
            Some(source_expected) => check.standing(source_version.as_deref(), source_expected),
            None if source_version.is_none() => Standing::Held,
            None => Standing::Broken,
        };
        let standing = match (destination_standing, source_standing) {
            (Standing::Broken, _) | (_, Standing::Broken) => Standing::Broken,
            (Standing::Held, Standing::Held) => Standing::Held,
            _ => Standing::Unsettled,
        };
        // A link that names nothing holds no bytes to compare, so the
        // destination is held to the recorded hash alone, as it is when the
        // source is gone. One more probe, for a link the versions left
        // unsettled only.
        let source_name = match standing == Standing::Unsettled
            && source_read.is_ok_and(|mark| mark.kind() == Some(EntryKind::Symlink))
            && Disk::process().follow(&source).await.exists() == Some(false)
        {
            true => SourceName::Gone,
            false => SourceName::Present,
        };
        self.settle(standing, source_name, depth).await
    }

    /// The proof as `standing` leaves it: a version the numbers did not
    /// settle is held to the row's content proof at `depth`.
    async fn settle(
        &self,
        standing: Standing,
        source: SourceName,
        depth: VerificationDepth,
    ) -> AppResult<Option<Held>> {
        match standing {
            Standing::Broken => Ok(None),
            Standing::Held => Ok(Some(Held {
                source,
                by_content: false,
            })),
            Standing::Unsettled => {
                Ok(self
                    .content_holds(source, depth, false)
                    .await?
                    .then_some(Held {
                        source,
                        by_content: true,
                    }))
            }
        }
    }

    /// Whether this record proves enough to dispose of the source.
    ///
    /// The stored versions come first: where their file numbers still name
    /// the files recorded, a version that moved is the fast negative and
    /// short-circuits without reading a byte. Numbers that moved or are
    /// missing decide nothing, and the content proof below settles the
    /// versions instead. A version is not an answer about *content* either:
    /// a destination can be rewritten between the copy and the resume in a
    /// way that keeps its length and times. Disposal is irreversible, so the
    /// bytes themselves have to agree with what was recorded.
    ///
    /// The destination's full hash, the disk service's answer, is compared
    /// against the record's `identity_hash`, the full-file BLAKE3 the
    /// transfer wrote. A record carrying no `identity_hash` proves nothing
    /// about content on its own, so the two copies' full hashes are compared
    /// to each other instead — never unlinked on the strength of a version
    /// alone. A file that changed while it was read proves nothing.
    ///
    /// All of that is at full `depth`, the user's setting. At quick depth the
    /// two files are compared by their lengths and live head and tail.
    ///
    /// A hardlink this operation placed whose source name is already gone,
    /// removed by this operation's own cleanup, leaves one name to judge: the
    /// retained name holding the recorded version is the proof at quick
    /// depth, and a recorded hash is still held to at either depth. With its
    /// numbers moved and no hash, nothing proves it.
    ///
    /// The stored versions are compared as `versions` says: whole, unless
    /// this cleanup has just put the source back from its set-aside name.
    pub async fn proof_supports_disposal(
        &self,
        depth: VerificationDepth,
        versions: VersionCheck,
    ) -> AppResult<bool> {
        match self.proof_holds(versions, depth).await? {
            None => Ok(false),
            Some(held) if held.by_content => Ok(true),
            Some(held) => self.content_holds(held.source, depth, true).await,
        }
    }

    /// The row's content proof at `depth`, as
    /// [`Self::proof_supports_disposal`] describes it. `versions_held` is
    /// whether the file numbers settled the stored versions: where they did
    /// not, a source still present is held to the recorded hash as well at
    /// full depth, since it is the file a disposal removes.
    ///
    /// Probes: at quick depth a sample of both files, or of the destination
    /// alone against its recorded hash where the source is gone; at full
    /// depth a whole read of the destination, and of the source where it is
    /// compared.
    async fn content_holds(
        &self,
        source_name: SourceName,
        depth: VerificationDepth,
        versions_held: bool,
    ) -> AppResult<bool> {
        let source = stored_path_to_path_buf(&self.source_path);
        let destination = stored_path_to_path_buf(&self.destination_path);
        let disk = Disk::process();
        let check = match (self.identity_hash.as_deref(), source_name) {
            (None, SourceName::Gone) => {
                return Ok(versions_held
                    && self.disposition == ResolutionDisposition::Hardlink
                    && depth != VerificationDepth::Full);
            }
            (Some(identity_hash), SourceName::Gone) => {
                disk.check_against(
                    crate::disk::CheckSide::new(destination.as_path()),
                    Some(identity_hash),
                )
                .await
            }
            _ if depth != VerificationDepth::Full => {
                disk.check(
                    crate::disk::CheckSide::new(source.as_path()),
                    crate::disk::CheckSide::new(destination.as_path()),
                    crate::disk::Depth::Quick,
                )
                .await
            }
            (Some(identity_hash), SourceName::Present) => {
                if !versions_held {
                    match disk
                        .check_against(
                            crate::disk::CheckSide::new(source.as_path()),
                            Some(identity_hash),
                        )
                        .await
                    {
                        crate::disk::Check::Same => {}
                        crate::disk::Check::Differs | crate::disk::Check::Changed => {
                            return Ok(false);
                        }
                        crate::disk::Check::Unread(why) => return Err(file_error(&source, why)),
                    }
                }
                disk.check_against(
                    crate::disk::CheckSide::new(destination.as_path()),
                    Some(identity_hash),
                )
                .await
            }
            (None, SourceName::Present) => {
                disk.check(
                    crate::disk::CheckSide::new(source.as_path()),
                    crate::disk::CheckSide::new(destination.as_path()),
                    crate::disk::Depth::Full,
                )
                .await
            }
        };
        match check {
            crate::disk::Check::Same => Ok(true),
            crate::disk::Check::Differs | crate::disk::Check::Changed => Ok(false),
            crate::disk::Check::Unread(why) => Err(file_error(&destination, why)),
        }
    }
}

use super::executor::{
    FileAbandonment, FileMoveRequest, PlannedFile, PlannedTitle, TitleFileMover,
    move_error_may_be_storage_loss,
};
use super::model::{
    AppliedVerificationDepth, FileVerificationOutcome, KnownSourceContent, VerificationDepth,
};
use super::verify::{CopyProgress, VerifiedFile, hash_existing_file_with_progress};
use crate::disk::{Disk, EntryKind, FullHashAnswer, HashAsk, KnownHash, PathReading, Remove};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{AppError, AppResult, LocationOperationRepository};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// The first resolver to reach a destination publishes where the media file
/// landed; later companions of the same file wait on it.
type MediaResultSender = tokio::sync::watch::Sender<Option<Result<PathBuf, MediaUnplaced>>>;

/// Why a media file its companions were waiting on was never placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MediaUnplaced {
    /// It failed, or the runner gave up on it: the companions fail with it.
    NotTransferred,
    /// The user canceled while it waited: the companions are canceled with it.
    Canceled,
}

impl MediaUnplaced {
    fn into_error(self) -> AppError {
        match self {
            Self::NotTransferred => AppError::validation_refused(crate::LocationReason::RelatedMediaFileCouldNotTransferred, "The related media file could not be transferred. Its companion files were preserved."
                    ),
            Self::Canceled => AppError::Canceled(
                "The related media file's transfer was canceled. Its companion files were preserved."
                    .into(),
            ),
        }
    }
}

pub struct ConflictResolver {
    pub store: Arc<dyn LocationOperationRepository>,
    /// Each title's source-library label, for the FR-074 suffix.
    pub contexts: BTreeMap<String, String>,
    claims: Mutex<BTreeMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>,
    media_results: Mutex<BTreeMap<(String, String, PathBuf), MediaResultSender>>,
    /// What this operation has settled about its pairs of folders.
    folders: super::execution::FolderPairs,
}

impl ConflictResolver {
    pub fn new(
        store: Arc<dyn LocationOperationRepository>,
        contexts: BTreeMap<String, String>,
    ) -> Self {
        Self {
            store,
            contexts,
            claims: Mutex::new(BTreeMap::new()),
            media_results: Mutex::new(BTreeMap::new()),
            folders: super::execution::FolderPairs::default(),
        }
    }

    /// Share `folders` with the rest of the operation; see
    /// [`super::execution::RootMoveFileMover::with_folder_pairs`].
    pub(crate) fn with_folder_pairs(mut self, folders: super::execution::FolderPairs) -> Self {
        self.folders = folders;
        self
    }

    pub async fn resolve(
        &self,
        mover: &dyn TitleFileMover,
        request: FileMoveRequest<'_>,
    ) -> AppResult<VerifiedFile> {
        let result = self.resolve_file(mover, request).await;
        if request.file.media_file_id.is_some() {
            let destination = match &result {
                Ok(file) if file.permits_source_removal() => {
                    Some(Ok(file.destination_path.clone()))
                }
                // Not a verdict yet: the runner retries a transient failure, and
                // waits out a storage outage before it does, so the companions
                // keep waiting for the attempt that places the media file. The
                // runner reports a file it gives up on through
                // `media_abandoned`.
                Err(error) if move_error_may_be_storage_loss(error) => None,
                Ok(file) if file.outcome == FileVerificationOutcome::Unavailable => None,
                _ => Some(Err(MediaUnplaced::NotTransferred)),
            };
            if let Some(destination) = destination {
                self.media_result(
                    request.operation_id,
                    &request.title.title_id,
                    &request.file.source_path,
                )
                .send_replace(Some(destination));
            }
        }
        result
    }

    /// The runner stopped trying to place `file`. When it is a media file, the
    /// companions still waiting on it settle now instead of waiting on an
    /// attempt that will never come: failed with it when it was given up on,
    /// canceled with it when a cancel handed it back (FR-092).
    pub fn media_abandoned(
        &self,
        operation_id: &str,
        title: &PlannedTitle,
        file: &PlannedFile,
        abandonment: FileAbandonment,
    ) {
        if file.media_file_id.is_none() {
            return;
        }
        let unplaced = match abandonment {
            FileAbandonment::GivenUp => MediaUnplaced::NotTransferred,
            FileAbandonment::Canceled => MediaUnplaced::Canceled,
        };
        self.media_result(operation_id, &title.title_id, &file.source_path)
            .send_if_modified(|value| {
                if value.is_some() {
                    return false;
                }
                *value = Some(Err(unplaced));
                true
            });
    }

    fn media_result(&self, operation_id: &str, title_id: &str, source: &Path) -> MediaResultSender {
        self.media_results
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((operation_id.into(), title_id.into(), source.to_path_buf()))
            .or_insert_with(|| tokio::sync::watch::channel(None).0)
            .clone()
    }

    /// Test seam: companions currently subscribed to a media file's result,
    /// so a test can tell a parked companion from one not yet polled far enough.
    #[cfg(test)]
    fn companions_waiting_on(&self, operation_id: &str, title_id: &str, source: &Path) -> usize {
        self.media_results
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&(operation_id.into(), title_id.into(), source.to_path_buf()))
            .map_or_default(MediaResultSender::receiver_count)
    }

    async fn companion_destination(
        &self,
        request: FileMoveRequest<'_>,
    ) -> AppResult<Option<PathBuf>> {
        if request.file.media_file_id.is_some() {
            return Ok(None);
        }
        if let Some((media, relative)) = request
            .title
            .files
            .iter()
            .filter(|file| file.media_file_id.is_some())
            .filter_map(|media| {
                companion_suffix(&request.file.destination_path, &media.destination_path)
                    .map(|suffix| (media, suffix))
            })
            // Prefer episode.part1 over episode for episode.part1.en.srt.
            .max_by_key(|(media, _)| media.destination_path.as_os_str().len())
        {
            let saved = self
                .store
                .file_resolutions_for_sources(
                    request.operation_id,
                    &request.title.title_id,
                    &[path_to_stored_string(&media.source_path)],
                )
                .await?;
            let resolved = if let Some(row) = saved.first()
                && row.proof_is_current(request.depth).await
            {
                stored_path_to_path_buf(&row.destination_path)
            } else {
                let mut updates = self
                    .media_result(
                        request.operation_id,
                        &request.title.title_id,
                        &media.source_path,
                    )
                    .subscribe();
                loop {
                    if let Some(result) = updates.borrow_and_update().clone() {
                        break result.map_err(MediaUnplaced::into_error)?;
                    }
                    updates.changed().await.map_err(|_| {
                        AppError::validation_refused(
                            crate::LocationReason::RelatedMediaTransferInterrupted,
                            "The related media transfer was interrupted. The source was preserved.",
                        )
                    })?;
                }
            };
            let mut name = resolved.file_stem().unwrap_or_default().to_os_string();
            name.push(relative);
            return Ok(Some(resolved.with_file_name(name)));
        }
        Ok(None)
    }

    async fn resolve_file(
        &self,
        mover: &dyn TitleFileMover,
        request: FileMoveRequest<'_>,
    ) -> AppResult<VerifiedFile> {
        let source = &request.file.source_path;
        let original = &request.file.destination_path;
        if source == original {
            return Err(AppError::validation_refused(
                crate::LocationReason::SourceDestinationSamePath,
                "The source and destination are the same path.",
            ));
        }
        let saved = self
            .store
            .file_resolutions_for_sources(
                request.operation_id,
                &request.title.title_id,
                &[path_to_stored_string(source)],
            )
            .await?
            .into_iter()
            .find(|row| row.source_path == path_to_stored_string(source));
        let label = self
            .contexts
            .get(&request.title.title_id)
            .cloned()
            .unwrap_or_else(|| "source".into());
        let mut destination = match saved.as_ref() {
            Some(row) => stored_path_to_path_buf(&row.destination_path),
            None => self
                .companion_destination(request)
                .await?
                .unwrap_or_else(|| original.clone()),
        };
        let base = super::collisions::stored_collision_rename_base(
            &path_to_stored_string(Path::new(original.file_name().unwrap_or_default())),
            &super::collisions::sanitize_suffix_label(&label),
        );
        let mut number = 1u32;
        let mut compared_before = 0u64;
        loop {
            let claim = self
                .claims
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .entry(destination.clone())
                .or_default()
                .clone();
            let _claim = claim.lock().await;
            let mut record = FileResolution {
                operation_id: request.operation_id.into(),
                title_id: request.title.title_id.clone(),
                source_path: path_to_stored_string(source),
                original_destination: path_to_stored_string(original),
                destination_path: path_to_stored_string(&destination),
                disposition: ResolutionDisposition::Placed,
                completed: false,
                source_version: Some(file_version(source).await?),
                destination_version: None,
                identity_hash: None,
                warning: None,
                reason_code: None,
            };
            let reading = Disk::process().uncached(&destination).await;
            let existing = match reading.exists() {
                Some(true) => {
                    record.destination_version = Some(file_version(&destination).await?);
                    let read = Arc::new(std::sync::atomic::AtomicU64::new(0));
                    let count = read.clone();
                    let outer = request.progress.clone();
                    let comparison =
                        CopyProgress::none().with_comparison_sink(move |bytes, total| {
                            count.store(bytes, std::sync::atomic::Ordering::Relaxed);
                            outer.comparison(
                                compared_before.saturating_add(bytes),
                                compared_before.saturating_add(total),
                            );
                        });
                    let proof = compare_existing_in(
                        source,
                        &destination,
                        &comparison,
                        request.file.source_content.as_ref(),
                        request.depth,
                        &self.folders,
                    )
                    .await?;
                    // Distinct occupied names are additional work, not retries.
                    compared_before = compared_before
                        .saturating_add(read.load(std::sync::atomic::Ordering::Relaxed));
                    Some(proof)
                }
                Some(false) => None,
                None => return Err(unread(&destination, reading)),
            };
            let preserved = destination != *original;
            if let Some(proof) = existing.as_ref() {
                // Different content moves on to the next candidate name; a
                // proven-identical file merges into the copy that is already
                // there, whichever name it sits under (FR-073). The source is
                // then redundant and is dropped at cleanup, recycle bin or
                // not: a copy proven byte-identical while both exist is not
                // user data that can be lost (C4).
                if !proof.permits_source_removal() {
                    let name = if number == 1 {
                        base.clone()
                    } else {
                        numbered_name(&base, number)
                    };
                    destination = original.with_file_name(stored_path_to_path_buf(&name));
                    number = number.saturating_add(1);
                    continue;
                }
                record.disposition = if proof.is_link() {
                    ResolutionDisposition::Hardlink
                } else {
                    ResolutionDisposition::Identical
                };
            } else if preserved {
                record.disposition = ResolutionDisposition::Preserved;
            }
            if record.disposition == ResolutionDisposition::Identical {
                // The designed outcome of a may-merge item, not a warning: the
                // counters and the asset listing name the dropped copy.
                record.reason_code = Some("identical_merged".into());
            } else if preserved {
                record.reason_code = Some("incoming_preserved".into());
                record.warning = Some(format!(
                    "Incoming {} was preserved as {} to keep both versions.",
                    original.display(),
                    destination.display()
                ));
            }
            // A resumed incomplete placement uses this same name again.
            self.store.save_file_resolution(&record).await?;
            let mut file = request.file.clone();
            file.destination_path = destination.clone();
            if existing.is_none()
                && let Some(row) = saved.as_ref()
            {
                clear_own_abandoned_partial(row, &destination).await?;
            }
            let placed_by_mover = existing.is_none();
            let mut verified = match existing {
                Some(proof) => proof,
                None => {
                    mover
                        .move_file(FileMoveRequest {
                            file: &file,
                            ..request
                        })
                        .await?
                }
            };
            if !verified.permits_source_removal() {
                return Ok(verified);
            }
            // The versions recorded before the comparison or the copy are held
            // as a put-back source's are: the comparison may have set the
            // source aside and back, which moves only its change time. Numbers
            // that no longer say leave it to the content proof just made.
            if let Some(expected) = record.destination_version.as_deref()
                && !VersionCheck::SourcePutBack
                    .may_hold(Some(file_version(&destination).await?.as_str()), expected)
            {
                return Err(AppError::validation_refused(
                    crate::LocationReason::DestinationChangedDuringComparison,
                    "The destination changed during comparison. The source was preserved; try again when the files are no longer changing.",
                ));
            }
            if verified.is_link() {
                let reading = Disk::process().uncached(source).await;
                if reading.exists() != Some(true) {
                    return Err(unread(source, reading));
                }
                record.disposition = if reading.is(EntryKind::Symlink) {
                    ResolutionDisposition::Symlink
                } else {
                    ResolutionDisposition::Hardlink
                };
            } else {
                let probed = file_version(source).await;
                // At full depth the bytes the copy streamed also have to agree
                // with the full hash the catalog already holds for this source,
                // where the disk service finds that record still fits the file.
                // Nothing is read for this: both hashes are already in hand.
                let disagrees_with_stored_hash = match probed.as_ref() {
                    Ok(version) => {
                        record
                            .source_version
                            .as_deref()
                            .is_some_and(|recorded| version_still_holds(version, recorded))
                            && copy_disagrees_with_stored_hash(
                                request.depth,
                                request.file.source_content.as_ref(),
                                verified.hashes.as_ref(),
                                source,
                            )
                            .await
                    }
                    Err(_) => false,
                };
                // The mover held the copy's hashes back for this decision: a
                // copy refused here must leave the catalog's stored hash as it
                // was, so a retry over the same files is refused again. Every
                // other outcome persists them, as the mover always has.
                if placed_by_mover && !disagrees_with_stored_hash {
                    mover
                        .persist_deferred_hashes(
                            FileMoveRequest {
                                file: &file,
                                ..request
                            },
                            &verified,
                        )
                        .await;
                }
                let source_version = probed?;
                if !record.source_version.as_deref().is_some_and(|expected| {
                    VersionCheck::SourcePutBack.may_hold(Some(source_version.as_str()), expected)
                }) {
                    return Err(AppError::validation_refused(
                        crate::LocationReason::SourceChangedDuringTransfer,
                        "The source changed during transfer. It was preserved; try again when the file is no longer changing.",
                    ));
                }
                if disagrees_with_stored_hash {
                    verified.outcome = FileVerificationOutcome::Mismatch;
                    verified.detail = Some(format!(
                        "{} does not match the content recorded for {}. The source was preserved.",
                        destination.display(),
                        source.display()
                    ));
                    return Ok(verified);
                }
            }
            record.source_version = Some(file_version(source).await?);
            record.destination_version = Some(file_version(&destination).await?);
            record.identity_hash = verified
                .hashes
                .as_ref()
                .map(|hashes| hashes.full_blake3.clone());
            // The retained link's full hash is recorded only at full depth; at
            // quick depth its version and link count are the proof.
            if record.identity_hash.is_none()
                && record.disposition == ResolutionDisposition::Hardlink
                && request.depth == VerificationDepth::Full
                && self
                    .store
                    .get_location_operation(request.operation_id)
                    .await?
                    .is_some_and(|operation| {
                        matches!(
                            operation.operation_type,
                            super::model::LocationOperationType::FolderConsolidation
                                | super::model::LocationOperationType::FolderKeepOne
                        )
                    })
            {
                let hashes = hash_existing_file_with_progress(&destination, CopyProgress::none())
                    .await
                    .map_err(|error| file_error(&destination, error))?;
                let held = |recorded: &Option<String>, path: &Path| {
                    let recorded = recorded.clone();
                    let path = path.to_path_buf();
                    async move {
                        match recorded {
                            Some(recorded) => still_holds_version(&path, &recorded).await,
                            None => false,
                        }
                    }
                };
                if !held(&record.source_version, source).await
                    || !held(&record.destination_version, &destination).await
                {
                    return Err(AppError::validation_refused(
                        super::conflicts::refusal::LocationConflictRefusal::FileChanged,
                        "A retained hardlink changed while its content proof was recorded; source files were preserved",
                    ));
                }
                record.identity_hash = Some(hashes.full_blake3);
            }
            record.completed = true;
            if let Some(warning) = record.warning.clone() {
                verified.detail = Some(warning);
            }
            self.store.save_file_resolution(&record).await?;
            return Ok(verified);
        }
    }
}

/// Clear the staging partial an interrupted attempt of *this* operation left
/// behind — and nothing else.
///
/// The persisted resolution row is the evidence. A saved, still-incomplete row
/// naming this source and this destination means this operation had already
/// claimed the destination and begun writing its partial beside it, so an
/// occupant of the staging path is that attempt's own work and clearing it is
/// what lets the resumed copy start from a clean file. Without such a row the
/// copy refuses the occupied staging path instead
/// ([`super::verify`]'s `ensure_partial_path_free`): a file that merely carries
/// the suffix is a user file, and deleting one is unrecoverable.
///
/// The row is not the only test. An abandoned partial is a prefix of the source
/// it was copying, so it is a plain file no longer than that source; anything
/// else at the name is somebody else's, whatever the record says, and it is
/// preserved exactly as an occupied destination is.
async fn clear_own_abandoned_partial(row: &FileResolution, destination: &Path) -> AppResult<()> {
    if row.completed || row.destination_path != path_to_stored_string(destination) {
        return Ok(());
    }
    let partial = super::verify::partial_destination_path(destination);
    let reading = Disk::process().uncached(&partial).await;
    match reading.exists() {
        Some(false) => return Ok(()),
        None => return Err(unread(&partial, reading)),
        Some(true) => {}
    }
    let source = Disk::process()
        .uncached(stored_path_to_path_buf(&row.source_path))
        .await;
    if !reading.is(EntryKind::File) || reading.size() > Some(source.size().unwrap_or_default()) {
        return Err(AppError::validation_refused(
            crate::LocationReason::DestinationOccupied,
            format!(
                "The destination staging path {} is occupied by a file this move did not write. Both files were preserved; move or remove that file and try again.",
                partial.display()
            ),
        ));
    }
    Disk::process()
        .remove(&partial, Remove::File)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to clear this move's abandoned partial copy at {}: {error}",
                partial.display()
            ))
        })?;
    tracing::info!(
        operation_id = %row.operation_id,
        title_id = %row.title_id,
        partial = %partial.display(),
        "cleared the abandoned partial copy this operation's interrupted attempt left behind"
    );
    Ok(())
}

pub(super) fn companion_suffix(companion: &Path, media: &Path) -> Option<std::ffi::OsString> {
    let relative = companion.strip_prefix(media.parent()?).ok()?;
    let suffix =
        crate::stored_paths::native_name_suffix(relative.as_os_str(), media.file_stem()?, false)?;
    let first = suffix.as_encoded_bytes().first().copied();
    matches!(first, Some(b'.' | b'-')).then_some(suffix)
}

fn numbered_name(base: &str, number: u32) -> String {
    path_to_stored_string(crate::stored_paths::suffix_path_stem(
        &stored_path_to_path_buf(base),
        &format!(" ({number})"),
    ))
}

fn unread(path: &Path, reading: PathReading) -> AppError {
    file_error(path, reading.absence())
}

fn file_error(path: &Path, error: impl std::fmt::Display) -> AppError {
    tracing::warn!(path = %path.display(), error = %error, "file comparison failed");
    AppError::validation_refused(
        crate::LocationReason::CouldNotCompare,
        format!(
            "Could not compare {}. Check that it is readable and try again; the source was preserved.",
            path.display()
        ),
    )
}

/// The version a location row stores for the entry at `path`, read without
/// following links: a regular file's from the disk service's read, and a
/// symlink's from its target and its own time. The text is the one every
/// earlier build wrote, so rows of either age read alike. Callers never
/// compare it as text: [`version_still_holds`] asks the disk service.
///
/// Probes: one read of the name; one more to read a symlink's target.
pub async fn file_version(path: &Path) -> AppResult<String> {
    let disk = Disk::process();
    let mark = disk
        .fingerprint(path)
        .await
        .map_err(|reading| file_error(path, reading.absence()))?;
    file_version_read(path, &mark).await
}

/// [`file_version`] of an entry whose read `mark` the caller already has.
/// Probes: one for a symlink's target; none for a file.
pub(crate) async fn file_version_read(path: &Path, mark: &crate::disk::Mark) -> AppResult<String> {
    if mark.kind() == Some(crate::disk::EntryKind::Symlink) {
        let target = Disk::process()
            .read_link(path)
            .await
            .map_err(|error| file_error(path, error.words()))?;
        let modified = mark
            .modified()
            .ok_or_else(|| std::io::Error::other("modification time unavailable"));
        return Ok(format!(
            "symlink:{}:{modified:?}",
            path_to_stored_string(&target)
        ));
    }
    file_version_of(path, mark)
}

/// Whether `actual`, a version read now, still holds `recorded`, as the disk
/// service judges it: file numbers that do not say one file are set aside
/// and the record's length and time decide. No probe.
pub(crate) fn version_still_holds(actual: &str, recorded: &str) -> bool {
    Disk::process().version_holds(actual, recorded)
}

/// Whether the entry at `path`, read now, still holds `recorded`; see
/// [`version_still_holds`]. A name that does not read does not hold.
/// Probes: [`file_version`]'s.
pub(crate) async fn still_holds_version(path: &Path, recorded: &str) -> bool {
    file_version(path)
        .await
        .is_ok_and(|actual| version_still_holds(&actual, recorded))
}

/// Read a regular file and its persisted version without following links.
pub(crate) async fn regular_file_snapshot(path: &Path) -> AppResult<(String, crate::disk::Mark)> {
    let mark = Disk::process()
        .fingerprint(path)
        .await
        .map_err(|reading| file_error(path, reading.absence()))?;
    let version = file_version_of(path, &mark)?;
    Ok((version, mark))
}

/// One read of a library media file's own name: a regular file, or a link
/// kept as a link. Anything else is refused. Links are not followed. Probes:
/// one.
pub(crate) async fn media_entry_mark(path: &Path) -> AppResult<crate::disk::Mark> {
    use crate::disk::EntryKind;
    let mark = Disk::process()
        .fingerprint(path)
        .await
        .map_err(|reading| file_error(path, reading.absence()))?;
    match mark.kind() {
        Some(EntryKind::File | EntryKind::Symlink) => Ok(mark),
        _ => Err(file_error(path, "not a regular file or a link")),
    }
}

/// What a library media file's name is, and the file its content is read
/// from: the same read for a regular file, and for a link the file it names.
pub(crate) struct MediaFileSnapshot {
    /// The version of the name itself, as [`file_version`] writes it.
    pub(crate) version: String,
    content: crate::disk::Mark,
    linked: bool,
}

impl MediaFileSnapshot {
    /// Probes: one read of the name; for a link, one of its target text and
    /// one of the file it names.
    pub(crate) async fn read(path: &Path) -> AppResult<Self> {
        let entry = media_entry_mark(path).await?;
        let version = file_version_read(path, &entry).await?;
        if entry.kind() != Some(crate::disk::EntryKind::Symlink) {
            return Ok(Self {
                version,
                content: entry,
                linked: false,
            });
        }
        let content = Disk::process()
            .fingerprint_followed(path)
            .await
            .map_err(|reading| file_error(path, reading.absence()))?;
        if content.kind() != Some(crate::disk::EntryKind::File) {
            return Err(file_error(path, "the link does not name a regular file"));
        }
        Ok(Self {
            version,
            content,
            linked: true,
        })
    }

    /// Whether the content's file is `size` bytes long.
    pub(crate) fn is_len(&self, size: u64) -> bool {
        self.content.is_len(size)
    }

    /// Whether the name and its content held from this read to `after`. A
    /// link's own version says nothing of the file it names, so that file is
    /// held to its own read as well. No probe.
    pub(crate) fn held_until(&self, after: &Self) -> bool {
        version_still_holds(&after.version, &self.version)
            && self.linked == after.linked
            && (!self.linked || Disk::process().held_between_reads(&self.content, &after.content))
    }
}

/// A regular file's stored version from the disk service's read of it.
pub(super) fn file_version_of(path: &Path, mark: &crate::disk::Mark) -> AppResult<String> {
    if mark.kind() != Some(crate::disk::EntryKind::File) {
        return Err(file_error(path, "not a regular file"));
    }
    #[cfg(unix)]
    let version = mark.legacy_unix_version();
    #[cfg(not(unix))]
    let version = mark
        .len()
        .zip(
            mark.modified()
                .and_then(crate::file_source_signature::file_source_signature_from_modified),
        )
        .map(|(len, signature)| format!("{len}:{}:{}", signature.scheme, signature.value));
    version.ok_or_else(|| file_error(path, "file version is unavailable"))
}

/// Whether a full-depth copy's streamed hash contradicts the full hash the
/// catalog holds for its source, where the disk service finds that record
/// still fits the file. Nothing is read: a record that no longer fits has
/// nothing to say.
///
/// Probes: one stat of `source`, followed, when there is a record.
async fn copy_disagrees_with_stored_hash(
    depth: VerificationDepth,
    known: Option<&KnownSourceContent>,
    hashes: Option<&super::model::StreamedContentHashes>,
    source: &Path,
) -> bool {
    let (Some(known), Some(hashes)) = (known, hashes) else {
        return false;
    };
    if depth != VerificationDepth::Full {
        return false;
    }
    match Disk::process()
        .full_hash(known.ask(source).recorded_only())
        .await
        .into_known()
    {
        Some(recorded) => {
            hashes.full_blake3 != recorded.blake3 || hashes.size_bytes != recorded.size_bytes
        }
        None => false,
    }
}

/// Compares a source with a file already at its destination, in the order of
/// evidence. Equal file numbers say one file: the same path or one entry is
/// refused, and a proven second link is a rename. Otherwise the disk
/// service checks their content at `depth`; content that differs proves two
/// files and nothing more is read. Only a pair whose content matches is then
/// shown to be two directory entries, by listing, or by setting the source
/// aside where a listing cannot tell; a pair not shown two is refused.
///
/// Probes, ordinary case (two files of other content): one read of each
/// name, and the quick check's open, two handle stats and two sampled
/// windows of each. Matching content adds, at full depth, each file read
/// whole (the source's answered from its record while it still fits it),
/// then two resolutions, two follow-reads of the folders and at most one
/// listing of each; renamed aside where those do not tell. Numbers that say
/// one file: two resolutions, and for a second name the folder reads and
/// listings.
pub async fn compare_existing(
    source: &Path,
    destination: &Path,
    progress: &CopyProgress,
    known: Option<&KnownSourceContent>,
    depth: VerificationDepth,
) -> AppResult<VerifiedFile> {
    let folders = super::execution::FolderPairs::default();
    compare_existing_in(source, destination, progress, known, depth, &folders).await
}

/// [`compare_existing`] within an operation that keeps what it has settled
/// about its pairs of folders in `folders`.
pub(crate) async fn compare_existing_in(
    source: &Path,
    destination: &Path,
    progress: &CopyProgress,
    known: Option<&KnownSourceContent>,
    depth: VerificationDepth,
    folders: &super::execution::FolderPairs,
) -> AppResult<VerifiedFile> {
    // A source that is a symbolic link was copied as the file it names, so
    // it is compared as that file: the disk service reads it through the
    // link, so that every later read of the source is held to the same
    // file. The destination is held to its own name.
    let source_read = match Disk::process().fingerprint(source).await {
        Ok(read) if read.kind() == Some(EntryKind::Symlink) => {
            Disk::process().fingerprint_followed(source).await
        }
        read => read,
    }
    .map_err(|reading| unread(source, reading))?;
    let destination_read = Disk::process()
        .fingerprint(destination)
        .await
        .map_err(|reading| unread(destination, reading))?;
    if source_read.kind() != Some(EntryKind::File)
        || destination_read.kind() != Some(EntryKind::File)
    {
        return Err(AppError::validation_refused(
            crate::LocationReason::ExistingPathNotRegularFile,
            "An existing path is not a regular file. Resolve the conflicting path and try again; the source was preserved.",
        ));
    }
    let source_len = source_read.len().unwrap_or_default();
    let same_path = || {
        AppError::validation_refused(
            crate::LocationReason::SourceDestinationSamePath,
            "The source and destination are the same path.",
        )
    };
    let disk_depth = super::verify::disk_depth(depth);
    if source_read.numbers_say_one_file(&destination_read) {
        if super::execution::Resolved::of(source, destination)
            .await
            .one_path()
        {
            return Err(same_path());
        }
        return match super::execution::shared_inode(
            source,
            destination,
            &source_read,
            &destination_read,
            disk_depth,
            folders,
        )
        .await?
        {
            super::execution::SharedInode::SecondLink => Ok(VerifiedFile::same_filesystem_rename(
                source.to_path_buf(),
                destination.to_path_buf(),
                VerificationDepth::Full,
            )),
            _ => Err(super::execution::one_entry_refusal()),
        };
    }
    let changed = || {
        AppError::validation_refused(
            crate::LocationReason::FileChangedWhileBeingCompared,
            "A file changed while it was being compared. The source was preserved; try again when the files are no longer changing.",
        )
    };
    // The quick check first, at either depth (FR-073): a length difference or
    // a differing head/tail sample proves different content without reading
    // either file end to end, and the transfer copies straight away. At quick
    // depth a pair it cannot tell apart is the source's copy; at full depth
    // that pair earns the full comparison.
    match Disk::process()
        .check(
            crate::disk::CheckSide::new(source),
            crate::disk::CheckSide::new(destination),
            crate::disk::Depth::Quick,
        )
        .await
    {
        crate::disk::Check::Same => {}
        crate::disk::Check::Differs => return Ok(different_content(source, destination, depth)),
        crate::disk::Check::Changed => return Err(changed()),
        crate::disk::Check::Unread(why) => return Err(file_error(destination, why)),
    }
    // A matched pair is two files only once shown two entries.
    if depth != VerificationDepth::Full {
        super::execution::tell_entries_apart(
            source,
            &source_read,
            destination,
            &destination_read,
            disk_depth,
            folders,
        )
        .await?;
        return Ok(VerifiedFile {
            source_path: source.to_path_buf(),
            destination_path: destination.to_path_buf(),
            hashes: None,
            depth: AppliedVerificationDepth::exact(depth),
            outcome: FileVerificationOutcome::Verified,
            detail: None,
            destination_mark: None,
            content_matched: true,
        });
    }
    // Each side's full hash is the disk service's answer. The source's comes
    // from what its catalog row recorded while the file still fits that
    // record, and then only the destination is read; otherwise both are.
    // Every read is held to the file it began on, and one that saw its file
    // change refuses the comparison. The hashes are the evidence; the first
    // reads of the names only say which names were compared.
    let recorded = match known {
        Some(known) => Disk::process()
            .full_hash(known.ask(source).recorded_only())
            .await
            .into_known(),
        None => None,
    };
    let source_size = match recorded {
        Some(_) => 0,
        None => source_len,
    };
    let total = source_size.saturating_add(destination_read.len().unwrap_or_default());
    progress.comparison(0, total);
    let source_hash = match (recorded, known) {
        (Some(recorded), _) => recorded,
        (None, known) => {
            let ask = known.map_or_else(|| HashAsk::new(source), |known| known.ask(source));
            compared_full_hash(source, ask, progress, 0, total).await?
        }
    };
    let destination_hash = compared_full_hash(
        destination,
        HashAsk::new(destination),
        progress,
        source_size,
        total,
    )
    .await?;
    let identical = source_hash.blake3 == destination_hash.blake3
        && source_hash.size_bytes == destination_hash.size_bytes;
    if !identical {
        return Ok(different_content(source, destination, depth));
    }
    let hashes = streamed_hashes(&destination_hash)
        .or_else(|| streamed_hashes(&source_hash))
        .ok_or_else(|| file_error(destination, "no whole-file CRC was taken of it"))?;
    super::execution::tell_entries_apart(
        source,
        &source_read,
        destination,
        &destination_read,
        disk_depth,
        folders,
    )
    .await?;
    Ok(VerifiedFile {
        source_path: source.to_path_buf(),
        destination_path: destination.to_path_buf(),
        hashes: Some(hashes),
        depth: AppliedVerificationDepth::exact(VerificationDepth::Full),
        outcome: FileVerificationOutcome::Verified,
        detail: None,
        destination_mark: None,
        content_matched: false,
    })
}

/// One side's full hash for [`compare_existing`], its read reported from
/// `offset` of the comparison's `total`.
async fn compared_full_hash(
    path: &Path,
    ask: HashAsk,
    progress: &CopyProgress,
    offset: u64,
    total: u64,
) -> AppResult<KnownHash> {
    let sink = progress.clone();
    let reported = CopyProgress::none()
        .with_transfer_sink(move |_, bytes| sink.comparison(offset.saturating_add(bytes), total));
    match Disk::process()
        .full_hash(ask.progress(reported.disk_progress()))
        .await
    {
        FullHashAnswer::Read(known)
        | FullHashAnswer::Stored(known)
        | FullHashAnswer::Cached(known) => Ok(known),
        FullHashAnswer::Changed => Err(AppError::validation_refused(
            crate::LocationReason::FileChangedWhileBeingCompared,
            "A file changed while it was being compared. The source was preserved; try again when the files are no longer changing.",
        )),
        FullHashAnswer::Unreadable(refusal) => Err(file_error(path, refusal)),
        FullHashAnswer::Cancelled | FullHashAnswer::Unrecorded => {
            Err(file_error(path, "its full hash was not taken"))
        }
    }
}

/// A full hash as the catalog stores one, where it carries its CRC.
fn streamed_hashes(known: &KnownHash) -> Option<super::model::StreamedContentHashes> {
    Some(super::model::StreamedContentHashes {
        size_bytes: known.size_bytes,
        crc_algorithm: super::model::MoveCrcAlgorithm::Crc64Nvme,
        move_crc: known.crc?,
        full_blake3: known.blake3.clone(),
    })
}

/// The comparison's answer for a pair proven different: no source hashes are
/// claimed, because nothing was verified against anything — the resolver moves
/// on to the next candidate name and the transfer copies the file.
fn different_content(source: &Path, destination: &Path, depth: VerificationDepth) -> VerifiedFile {
    VerifiedFile {
        source_path: source.to_path_buf(),
        destination_path: destination.to_path_buf(),
        hashes: None,
        depth: AppliedVerificationDepth::exact(depth),
        outcome: FileVerificationOutcome::Mismatch,
        detail: Some(format!(
            "{} contains different content. Both files were preserved.",
            destination.display()
        )),
        destination_mark: None,
        content_matched: false,
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod native_name_tests {
    use super::*;

    #[test]
    fn literal_codec_prefix_survives_resolver_numbering() {
        let name = "scryer-path-v1:u:movie.mkv";
        let encoded = path_to_stored_string(name);
        assert_eq!(
            stored_path_to_path_buf(&numbered_name(&encoded, 2)),
            Path::new("scryer-path-v1:u:movie (2).mkv")
        );
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn native_companion_suffix_and_numbering_preserve_opaque_units() {
        let (platform, marker) = if cfg!(windows) {
            ("w", "%uD800")
        } else {
            ("u", "%FF")
        };
        let media = stored_path_to_path_buf(&format!(
            "scryer-path-v1:{platform}:/library/movie{marker}.mkv"
        ));
        let companion = stored_path_to_path_buf(&format!(
            "scryer-path-v1:{platform}:/library/movie{marker}.en{marker}.srt"
        ));
        assert_eq!(
            companion_suffix(&companion, &media),
            Some(
                stored_path_to_path_buf(&format!("scryer-path-v1:{platform}:.en{marker}.srt"))
                    .into_os_string()
            )
        );
        let numbered = numbered_name(&path_to_stored_string(&media), 3);
        assert_eq!(
            stored_path_to_path_buf(&numbered),
            stored_path_to_path_buf(&format!(
                "scryer-path-v1:{platform}:/library/movie{marker} (3).mkv"
            ))
        );
    }
}

#[cfg(all(test, unix, unit_test_group = "6"))]
mod media_file_snapshot_tests {
    use super::*;

    #[tokio::test]
    async fn a_link_holds_only_while_it_and_the_file_it_names_hold() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("synthetic-target.mkv");
        let link = temp.path().join("synthetic-link.mkv");
        std::fs::write(&target, b"synthetic content").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let before = MediaFileSnapshot::read(&link).await.unwrap();
        assert!(before.is_len(17), "a link's length is its file's");
        assert_eq!(before.version, file_version(&link).await.unwrap());
        assert!(before.held_until(&MediaFileSnapshot::read(&link).await.unwrap()));

        // The same length, written again: the link itself reads as before.
        std::fs::write(&target, b"SYNTHETIC CONTENT").unwrap();
        std::fs::File::open(&target)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            .unwrap();
        let rewritten = MediaFileSnapshot::read(&link).await.unwrap();
        assert_eq!(rewritten.version, before.version);
        assert!(!before.held_until(&rewritten));

        let other = temp.path().join("synthetic-other.mkv");
        std::fs::write(&other, b"synthetic content").unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&other, &link).unwrap();
        let repointed = MediaFileSnapshot::read(&link).await.unwrap();
        assert!(!rewritten.held_until(&repointed));

        std::fs::remove_file(&other).unwrap();
        assert!(MediaFileSnapshot::read(&link).await.is_err(), "a dead link");
    }

    #[tokio::test]
    async fn a_regular_file_holds_by_its_own_version() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("synthetic.mkv");
        std::fs::write(&file, b"synthetic").unwrap();
        let before = MediaFileSnapshot::read(&file).await.unwrap();
        assert!(before.held_until(&MediaFileSnapshot::read(&file).await.unwrap()));
        std::fs::write(&file, b"synthetic, longer").unwrap();
        assert!(!before.held_until(&MediaFileSnapshot::read(&file).await.unwrap()));
        assert!(MediaFileSnapshot::read(temp.path()).await.is_err());
    }
}
