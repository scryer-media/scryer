//! The operator's own disc key files. Scryer keeps them in its key folder,
//! each under a name it builds from the file's id, and hands them to every
//! connected worker that reads discs. Scryer never makes, fetches or shares
//! a key file otherwise, and never logs or returns its bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_disk::{Access, Disk, EntryKind, Open, Parents, ReadAt, Remove, Replace, Staged};
use scryer_domain::{MAX_OPTICAL_KEY_FILES, OpticalKeyFile};
use scryer_transcode_link::keys::{KEY_FILE_CHUNK, KeyFile, MAX_KEY_FILE_BYTES};
use tracing::warn;

use super::refusal;
use crate::{AppError, AppPermission, AppResult, AppUseCase, User};

/// What every kept key file's name ends with, after its id.
const KEY_FILE_SUFFIX: &str = ".key";
/// Longest display name, in bytes.
const MAX_KEY_FILE_NAME_BYTES: usize = 255;

/// Most key files without a record that are listed at once.
const MAX_UNRECORDED_LISTED: usize = 64;

/// A key file as the operator sees it: never its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpticalKeyFileView {
    /// The operator added it, and Scryer hands it to workers.
    Recorded {
        file: OpticalKeyFile,
        /// Connected workers that say they hold and use it.
        held_by: u32,
    },
    /// It lies in the key folder under a name Scryer builds, and no record
    /// names it: an older database was restored, or an add or removal
    /// stopped half way. It may be the operator's only copy, so it stays
    /// until they remove it, and is handed to no worker.
    Unrecorded(UnrecordedKeyFile),
}

/// A finished key file in the key folder that no record names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnrecordedKeyFile {
    pub id: String,
    /// `None` when it could not be read.
    pub size_bytes: Option<u64>,
}

/// A plain file name: no folder in it, no control character, not `.` or
/// `..`, no space at either end, at most 255 bytes.
pub fn valid_key_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_KEY_FILE_NAME_BYTES
        && name != "."
        && name != ".."
        && name.trim() == name
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
}

/// The kept file for `id`, an id Scryer built.
fn key_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}{KEY_FILE_SUFFIX}"))
}

fn not_found() -> AppError {
    AppError::not_found_reason(
        refusal::OpticalReason::KeyFileNotFound.code(),
        "That key file is not kept.",
    )
}

fn announced(file: &OpticalKeyFile) -> KeyFile {
    KeyFile {
        id: file.id.clone(),
        length: file.size_bytes,
        blake3: file.blake3.clone(),
    }
}

/// A piece of a key file body on its way to the writer. A body that ends
/// without [`KeyFilePiece::End`] was cut short.
enum KeyFilePiece<B> {
    Chunk(B),
    End,
}

/// A key file written in full into its hidden staging file, not yet under
/// its kept name.
struct StagedKeyFile {
    staged: Staged,
    size_bytes: u64,
    blake3: String,
}

fn kept_error(error: scryer_disk::DiskError) -> AppError {
    AppError::Repository(format!("could not keep a key file: {error}"))
}

fn too_large() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::KeyFileTooLarge.code(),
        "A key file may be at most 256 MiB.",
    )
}

fn empty() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::KeyFileEmpty.code(),
        "The key file is empty.",
    )
}

fn busy() -> AppError {
    AppError::temporary_unavailable_reason(
        refusal::OpticalReason::KeyFileUploadBusy.code(),
        "Another key file is being uploaded. Try again once it has finished.",
        Some(std::time::Duration::from_secs(2)),
    )
}

fn limit() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::KeyFileLimit.code(),
        "Scryer keeps at most 16 key files. Remove one first.",
    )
}

/// Write `pieces` into a hidden, owner-only sibling of the kept name for
/// `id` inside `dir`, hashing them with BLAKE3 as they come. Refuses past
/// `max_bytes` and when nothing came. On every failure, and when the pieces
/// stop before their end, the staging file is removed and nothing else.
fn stage_key_file_blocking<B: AsRef<[u8]>>(
    dir: &Path,
    id: &str,
    max_bytes: u64,
    pieces: impl IntoIterator<Item = KeyFilePiece<B>>,
) -> AppResult<StagedKeyFile> {
    let disk = Disk::process();
    disk.create_dir_as_blocking(dir, Parents::Create, Access::OwnerOnly)
        .map_err(kept_error)?;
    let mut staged = disk
        .stage_blocking(&key_path(dir, id), Parents::MustExist, Access::OwnerOnly)
        .map_err(kept_error)?;
    let mut hasher = blake3::Hasher::new();
    let mut size_bytes = 0u64;
    for piece in pieces {
        let chunk = match piece {
            KeyFilePiece::Chunk(chunk) => chunk,
            KeyFilePiece::End if size_bytes == 0 => return Err(empty()),
            KeyFilePiece::End => {
                return Ok(StagedKeyFile {
                    staged,
                    size_bytes,
                    blake3: hasher.finalize().to_hex().to_string(),
                });
            }
        };
        let chunk = chunk.as_ref();
        size_bytes = size_bytes.saturating_add(chunk.len() as u64);
        if size_bytes > max_bytes {
            return Err(too_large());
        }
        hasher.update(chunk);
        staged
            .write_all(chunk)
            .map_err(|error| AppError::Repository(format!("could not keep a key file: {error}")))?;
    }
    Err(AppError::Repository(
        "the key file stopped before its end".into(),
    ))
}

/// Hand `body` to the writer piece by piece, refusing as soon as it passes
/// `max_bytes`. A writer that stopped is left to say why.
async fn feed_key_file<S, B, E>(
    body: S,
    max_bytes: u64,
    pieces: &tokio::sync::mpsc::Sender<KeyFilePiece<B>>,
) -> AppResult<()>
where
    S: futures_util::Stream<Item = Result<B, E>>,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
{
    use futures_util::StreamExt as _;
    let mut body = std::pin::pin!(body);
    let mut size_bytes = 0u64;
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|error| {
            AppError::Repository(format!("could not read the key file: {error}"))
        })?;
        size_bytes = size_bytes.saturating_add(chunk.as_ref().len() as u64);
        if size_bytes > max_bytes {
            return Err(too_large());
        }
        if pieces.send(KeyFilePiece::Chunk(chunk)).await.is_err() {
            break;
        }
    }
    Ok(())
}

/// Write a whole key file under its built name, owner-only. Never replaces
/// a file.
#[cfg(test)]
fn write_key_file_blocking(dir: &Path, id: &str, bytes: &[u8]) -> AppResult<()> {
    let staged = stage_key_file_blocking(
        dir,
        id,
        MAX_KEY_FILE_BYTES,
        [KeyFilePiece::Chunk(bytes), KeyFilePiece::End],
    )?;
    staged
        .staged
        .commit_durable_blocking(Replace::Never)
        .map_err(kept_error)
}

/// Remove the kept file for `id`, and nothing else.
fn remove_key_file_blocking(dir: &Path, id: &str) -> Result<(), scryer_disk::DiskError> {
    Disk::process()
        .remove_blocking(&key_path(dir, id), Remove::File)
        .map(drop)
}

/// The id in `name` when it is a name Scryer builds for a kept key file:
/// a simple UUID, 32 lowercase hex digits, then `.key`.
fn built_key_file_id(name: &str) -> Option<&str> {
    let id = name.strip_suffix(KEY_FILE_SUFFIX)?;
    (id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))).then_some(id)
}

/// Whether `name` is the disk service's staging name for a file written
/// into the folder: `.scryer-`, nine lowercase hex digits, `.partial`.
fn built_staging_name(name: &str) -> bool {
    name.strip_prefix(".scryer-")
        .and_then(|rest| rest.strip_suffix(".partial"))
        .is_some_and(|digits| {
            digits.len() == 9
                && digits
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
}

/// Each regular file of the key folder by name, with one listing. A folder
/// that does not exist yet holds nothing.
fn each_key_folder_file_blocking(
    dir: &Path,
    mut each: impl FnMut(&str, &scryer_disk::Visited),
) -> Result<(), scryer_disk::DiskError> {
    let visited = Disk::process().visit_blocking(dir, |entry| {
        if let Ok(entry) = entry
            && let Some(name) = entry.name().to_str()
            && (built_staging_name(name) || built_key_file_id(name).is_some())
            && matches!(entry.kind(), Ok(EntryKind::File))
        {
            each(name, &entry);
        }
        std::ops::ControlFlow::Continue(())
    });
    match visited {
        Err(error)
            if std::error::Error::source(&error)
                .and_then(|source| source.downcast_ref::<std::io::Error>())
                .is_some_and(|source| source.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(())
        }
        other => other,
    }
}

/// What a sweep of the key folder did and found.
#[derive(Debug, Default, PartialEq, Eq)]
struct KeyFolderSweep {
    /// Unfinished uploads removed.
    removed: usize,
    /// Finished key files whose id is not among the recorded ones. They are
    /// only counted.
    unrecorded: usize,
}

/// Remove, with one listing of `dir`, the staged uploads an add left
/// unfinished, by the staging name the disk service builds. The sweep runs
/// at start-up, before the transcode link starts and before the web app
/// takes any upload, so none of them is live. Nothing else in the folder is
/// touched: a finished key file is the operator's, recorded or not.
fn sweep_key_folder_blocking(dir: &Path, recorded: &BTreeSet<String>) -> KeyFolderSweep {
    let mut swept = KeyFolderSweep::default();
    let mut staged = Vec::new();
    let listed = each_key_folder_file_blocking(dir, |name, _| match built_key_file_id(name) {
        Some(id) => swept.unrecorded += usize::from(!recorded.contains(id)),
        None => staged.push(dir.join(name)),
    });
    if let Err(error) = listed {
        warn!(error = %error.words(), "could not list the key folder");
    }
    for path in staged {
        match Disk::process().remove_blocking(&path, Remove::File) {
            Ok(_) => swept.removed += 1,
            Err(error) => warn!(error = %error.words(), "could not remove a staged key file"),
        }
    }
    swept
}

/// The finished key files in `dir` whose id is not among the recorded ones,
/// in the order of their ids: the first [`MAX_UNRECORDED_LISTED`].
fn unrecorded_key_files_blocking(
    dir: &Path,
    recorded: &BTreeSet<String>,
) -> Result<Vec<UnrecordedKeyFile>, scryer_disk::DiskError> {
    let mut found: BTreeMap<String, Option<u64>> = BTreeMap::new();
    each_key_folder_file_blocking(dir, |name, entry| {
        let Some(id) = built_key_file_id(name).filter(|id| !recorded.contains(*id)) else {
            return;
        };
        let full = found.len() >= MAX_UNRECORDED_LISTED;
        if full
            && found
                .last_key_value()
                .is_some_and(|(last, _)| id > last.as_str())
        {
            return;
        }
        found.insert(id.to_owned(), entry.len().ok());
        if full {
            found.pop_last();
        }
    })?;
    Ok(found
        .into_iter()
        .map(|(id, size_bytes)| UnrecordedKeyFile { id, size_bytes })
        .collect())
}

/// Remove the finished key file `id` that no record names. False when the
/// folder holds none under the name Scryer builds for it.
fn remove_unrecorded_key_file_blocking(
    dir: &Path,
    id: &str,
) -> Result<bool, scryer_disk::DiskError> {
    let mut held = false;
    each_key_folder_file_blocking(dir, |name, _| held |= built_key_file_id(name) == Some(id))?;
    if held {
        remove_key_file_blocking(dir, id)?;
    }
    Ok(held)
}

fn read_chunk_blocking(dir: &Path, id: &str, offset: u64, length: u64) -> AppResult<Vec<u8>> {
    let disk = Disk::process();
    let path = key_path(dir, id);
    let unreadable = |error: scryer_disk::DiskError| {
        AppError::Repository(format!("could not read a key file: {error}"))
    };
    let file = disk
        .open_blocking(&path, Open::read())
        .map_err(unreadable)?;
    let mut buf = vec![0; usize::try_from(length).map_err(|_| not_found())?];
    match disk
        .read_exact_at_blocking(&path, &file, &mut buf, offset)
        .map_err(unreadable)?
    {
        ReadAt::Filled => Ok(buf),
        ReadAt::Short => Err(AppError::Repository(
            "a key file is shorter than kept".into(),
        )),
    }
}

impl AppUseCase {
    fn optical_keys_dir(&self) -> PathBuf {
        self.services.config.optical_keys_dir.clone()
    }

    /// The key files as workers are told of them, read again only after a
    /// change.
    async fn optical_key_file_set(&self) -> AppResult<Arc<Vec<KeyFile>>> {
        let mut cached = self.runtime.imports.optical_key_files.lock().await;
        if let Some(set) = cached.as_ref() {
            return Ok(set.clone());
        }
        let files = self.services.workflow.imports.optical_key_files().await?;
        let set = Arc::new(files.iter().map(announced).collect::<Vec<_>>());
        *cached = Some(set.clone());
        Ok(set)
    }

    /// The key files handed to workers, and the workers handed none
    /// because Scryer reads no disc on them. With disc import off no
    /// worker is handed any.
    pub async fn optical_key_file_offer(&self) -> AppResult<(Arc<Vec<KeyFile>>, BTreeSet<String>)> {
        if !self.optical_enabled().await? {
            return Ok((Arc::new(Vec::new()), BTreeSet::new()));
        }
        Ok((
            self.optical_key_file_set().await?,
            self.optical_disabled_workers().await?,
        ))
    }

    /// At start-up, remove the unfinished uploads an interrupted add left in
    /// the key folder, and say how many finished key files have no record;
    /// those stay, and [`Self::optical_key_files`] lists them. Holds the key
    /// file lock, so no add or removal runs meanwhile.
    pub async fn sweep_optical_key_folder(&self) {
        let _held = self.runtime.imports.optical_key_files.lock().await;
        let recorded: BTreeSet<String> =
            match self.services.workflow.imports.optical_key_files().await {
                Ok(files) => files.into_iter().map(|file| file.id).collect(),
                Err(error) => {
                    warn!(error = %error, "could not read the kept key files");
                    return;
                }
            };
        let dir = self.optical_keys_dir();
        let folder = dir.clone();
        match tokio::task::spawn_blocking(move || sweep_key_folder_blocking(&dir, &recorded)).await
        {
            Ok(KeyFolderSweep {
                removed,
                unrecorded,
            }) => {
                if removed > 0 {
                    tracing::info!(removed, "removed unfinished key file uploads");
                }
                if unrecorded > 0 {
                    warn!(
                        count = unrecorded,
                        folder = %folder.display(),
                        "the key folder holds key files the database has no record of; they are kept, sent to no worker, and can be removed under Settings, Transcoding, Optical discs"
                    );
                }
            }
            Err(error) => warn!(error = %error, "the key folder sweep stopped"),
        }
    }

    /// Tell every connected worker the key files it is now handed.
    pub(crate) async fn announce_optical_key_files(&self) {
        match self.optical_key_file_offer().await {
            Ok((files, disabled)) => self
                .services
                .config
                .transcode_worker_connections
                .announce_optical_key_files(&files, &disabled),
            Err(error) => {
                warn!(error = %error, "could not read the key files handed to workers");
            }
        }
    }

    /// The operator's key files, oldest first, each with how many connected
    /// workers hold it; then the key files in the key folder without a
    /// record, by id and at most 64.
    pub async fn optical_key_files(&self, actor: &User) -> AppResult<Vec<OpticalKeyFileView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        // An add or removal under way has a file without its row for a
        // moment.
        let lock = self.runtime.imports.optical_key_files.lock().await;
        let files = self.services.workflow.imports.optical_key_files().await?;
        let recorded: BTreeSet<String> = files.iter().map(|file| file.id.clone()).collect();
        let dir = self.optical_keys_dir();
        let unrecorded =
            tokio::task::spawn_blocking(move || unrecorded_key_files_blocking(&dir, &recorded))
                .await
                .map_err(|error| {
                    AppError::Repository(format!("key folder listing failed: {error}"))
                })?
                .unwrap_or_else(|error| {
                    warn!(error = %error.words(), "could not list the key folder");
                    Vec::new()
                });
        drop(lock);
        let held = self
            .services
            .config
            .transcode_worker_connections
            .optical_key_files_held();
        Ok(files
            .into_iter()
            .map(|file| {
                let held_by = held
                    .iter()
                    .filter(|(_, ids)| ids.contains(&file.id))
                    .count();
                OpticalKeyFileView::Recorded {
                    file,
                    held_by: u32::try_from(held_by).unwrap_or(u32::MAX),
                }
            })
            .chain(unrecorded.into_iter().map(OpticalKeyFileView::Unrecorded))
            .collect())
    }

    /// Keep one more key file and hand it to every worker that reads discs.
    /// Refuses with `OPTICAL_KEY_FILE_NAME_INVALID`, `OPTICAL_KEY_FILE_EMPTY`,
    /// `OPTICAL_KEY_FILE_TOO_LARGE` (over 256 MiB) or
    /// `OPTICAL_KEY_FILE_LIMIT` (16 kept already).
    pub async fn add_optical_key_file(
        &self,
        actor: &User,
        name: &str,
        bytes: Vec<u8>,
    ) -> AppResult<OpticalKeyFile> {
        self.add_optical_key_file_streamed(
            actor,
            name,
            futures_util::stream::iter([Ok::<_, std::convert::Infallible>(bytes)]),
        )
        .await
    }

    /// [`Self::add_optical_key_file`] for a body that arrives in pieces: it
    /// is written into a hidden file in the key folder and hashed as it
    /// comes, never held whole, and refused as soon as it passes 256 MiB.
    /// The permission, the name and the count are checked before any of it
    /// is read. Whatever fails, the hidden file is removed and nothing else.
    pub async fn add_optical_key_file_streamed<S, B, E>(
        &self,
        actor: &User,
        name: &str,
        body: S,
    ) -> AppResult<OpticalKeyFile>
    where
        S: futures_util::Stream<Item = Result<B, E>> + Send,
        B: AsRef<[u8]> + Send + 'static,
        E: std::fmt::Display,
    {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        if !valid_key_file_name(name) {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::KeyFileNameInvalid.code(),
                "Name the key file with a plain file name.",
            ));
        }
        // One upload at a time, held until its row is written, so the count
        // below holds for every file staged; a second is told to try again.
        let Ok(upload) = self
            .runtime
            .imports
            .optical_key_file_upload
            .clone()
            .try_lock_owned()
        else {
            return Err(busy());
        };
        // Refused before the body is read.
        if self
            .services
            .workflow
            .imports
            .optical_key_files()
            .await?
            .len()
            >= MAX_OPTICAL_KEY_FILES
        {
            return Err(limit());
        }
        let id = uuid::Uuid::new_v4().simple().to_string();
        let dir = self.optical_keys_dir();
        let (pieces, received) = tokio::sync::mpsc::channel::<KeyFilePiece<B>>(4);
        let writer = {
            let (dir, id) = (dir.clone(), id.clone());
            tokio::task::spawn_blocking(move || {
                let mut received = received;
                stage_key_file_blocking(
                    &dir,
                    &id,
                    MAX_KEY_FILE_BYTES,
                    std::iter::from_fn(|| received.blocking_recv()),
                )
            })
        };
        let fed = feed_key_file(body, MAX_KEY_FILE_BYTES, &pieces).await;
        if fed.is_ok() {
            // A writer that stopped early says why below.
            let _ = pieces.send(KeyFilePiece::End).await;
        }
        drop(pieces);
        let staged = writer
            .await
            .map_err(|error| AppError::Repository(format!("key file write failed: {error}")))?;
        fed?;
        let staged = staged?;
        // The commit and its row are one unit that a dropped request does
        // not cut in two: a kept file always has its row, or is removed.
        let app = self.clone();
        let actor = actor.clone();
        let name = name.to_owned();
        tokio::spawn(async move {
            let _upload = upload;
            app.keep_staged_key_file(&actor, &id, name, &dir, staged)
                .await
        })
        .await
        .map_err(|error| AppError::Repository(format!("key file write failed: {error}")))?
    }

    async fn keep_staged_key_file(
        &self,
        actor: &User,
        id: &str,
        name: String,
        dir: &Path,
        staged: StagedKeyFile,
    ) -> AppResult<OpticalKeyFile> {
        let StagedKeyFile {
            staged,
            size_bytes,
            blake3: digest,
        } = staged;
        let mut cached = self.runtime.imports.optical_key_files.lock().await;
        tokio::task::spawn_blocking(move || staged.commit_durable_blocking(Replace::Never))
            .await
            .map_err(|error| AppError::Repository(format!("key file write failed: {error}")))?
            .map_err(kept_error)?;
        let file = OpticalKeyFile {
            id: id.to_owned(),
            name,
            size_bytes,
            blake3: digest,
            created_by: actor.id.clone(),
            created_at: chrono::Utc::now(),
        };
        let kept = self
            .services
            .workflow
            .imports
            .insert_optical_key_file(&file)
            .await;
        if !matches!(kept, Ok(true)) {
            // The file this call just wrote, under the name it built.
            let (dir, id) = (dir.to_path_buf(), id.to_owned());
            let removed =
                tokio::task::spawn_blocking(move || remove_key_file_blocking(&dir, &id)).await;
            if !matches!(removed, Ok(Ok(()))) {
                warn!(key_file_id = %file.id, "could not remove a key file that was not kept");
            }
            return match kept {
                Ok(_) => Err(limit()),
                Err(error) => Err(error),
            };
        }
        *cached = None;
        drop(cached);
        self.announce_optical_key_files().await;
        self.emit_configuration_changed_event(
            actor,
            "optical_key_files",
            Some(file.id.clone()),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(file)
    }

    /// Stop keeping a key file: every worker is told to drop it, and its
    /// kept file, by the name Scryer built, is removed. A key file without a
    /// record is removed from the key folder. Refuses with
    /// `OPTICAL_KEY_FILE_NOT_FOUND`.
    pub async fn remove_optical_key_file(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let mut cached = self.runtime.imports.optical_key_files.lock().await;
        let kept = self.services.workflow.imports.optical_key_files().await?;
        let Some(file) = kept.into_iter().find(|file| file.id == id) else {
            let (dir, built) = (self.optical_keys_dir(), id.to_owned());
            let removed = tokio::task::spawn_blocking(move || {
                remove_unrecorded_key_file_blocking(&dir, &built)
            })
            .await
            .map_err(|error| AppError::Repository(format!("key file removal failed: {error}")))?
            .map_err(|error| {
                AppError::Repository(format!("could not remove a key file: {error}"))
            })?;
            if !removed {
                return Err(not_found());
            }
            drop(cached);
            self.emit_configuration_changed_event(
                actor,
                "optical_key_files",
                Some(id.to_owned()),
                scryer_domain::ConfigurationChangeAction::Deleted,
            )
            .await;
            return Ok(());
        };
        if !self
            .services
            .workflow
            .imports
            .delete_optical_key_file(&file.id)
            .await?
        {
            return Err(not_found());
        }
        *cached = None;
        drop(cached);
        // Workers drop it before its bytes go, so no fetch is cut short.
        self.announce_optical_key_files().await;
        let dir = self.optical_keys_dir();
        let built = file.id.clone();
        let removed =
            tokio::task::spawn_blocking(move || remove_key_file_blocking(&dir, &built)).await;
        if !matches!(removed, Ok(Ok(()))) {
            warn!(key_file_id = %file.id, "could not remove a key file's kept copy");
        }
        self.emit_configuration_changed_event(
            actor,
            "optical_key_files",
            Some(file.id.clone()),
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(())
    }

    /// Bytes of a key file a worker was handed, for its fetch. The link
    /// already checked that this worker was told of the file and that the
    /// range lies within it; a worker Scryer reads no disc on now, or every
    /// worker while disc reading is off, is refused whatever it was told.
    pub async fn read_optical_key_file(
        &self,
        worker_id: &str,
        id: &str,
        offset: u64,
        length: u64,
    ) -> AppResult<Vec<u8>> {
        // The settings are read once and kept until they change, not read
        // again for each piece a worker fetches.
        if !self.optical_key_access().await?.allows(worker_id) {
            return Err(not_found());
        }
        let set = self.optical_key_file_set().await?;
        let file = set
            .iter()
            .find(|file| file.id == id)
            .ok_or_else(not_found)?;
        if length == 0
            || length > KEY_FILE_CHUNK
            || offset
                .checked_add(length)
                .is_none_or(|end| end > file.length)
        {
            return Err(not_found());
        }
        let dir = self.optical_keys_dir();
        let id = file.id.clone();
        tokio::task::spawn_blocking(move || read_chunk_blocking(&dir, &id, offset, length))
            .await
            .map_err(|error| AppError::Repository(format!("key file read failed: {error}")))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_file_names_are_plain_file_names() {
        for good in ["KEYDB.cfg", "keys 2.cfg", "é.bin", &"k".repeat(255)] {
            assert!(valid_key_file_name(good), "{good}");
        }
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "c:x",
            " lead",
            "trail ",
            "a\nb",
            "a\0b",
            &"k".repeat(256),
        ] {
            assert!(!valid_key_file_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn removing_a_key_file_leaves_its_neighbours() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        write_key_file_blocking(&dir, "first", b"synthetic one").unwrap();
        write_key_file_blocking(&dir, "second", b"synthetic two").unwrap();
        let neighbour = dir.join("operator-notes.txt");
        std::fs::write(&neighbour, b"kept").unwrap();
        let sibling = root.path().join("first.key");
        std::fs::write(&sibling, b"kept").unwrap();

        remove_key_file_blocking(&dir, "first").unwrap();
        assert!(!key_path(&dir, "first").exists());
        assert_eq!(
            std::fs::read(key_path(&dir, "second")).unwrap(),
            b"synthetic two"
        );
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");
        assert_eq!(std::fs::read(&sibling).unwrap(), b"kept");
        // Removing it again finds nothing and touches nothing else.
        remove_key_file_blocking(&dir, "first").unwrap();
        assert!(key_path(&dir, "second").exists());
        // A kept file is never replaced.
        assert!(write_key_file_blocking(&dir, "second", b"other").is_err());
        assert_eq!(
            std::fs::read(key_path(&dir, "second")).unwrap(),
            b"synthetic two"
        );
    }

    #[test]
    fn the_key_folder_sweep_removes_only_unfinished_uploads() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        // Nothing to list yet: nothing happens.
        assert_eq!(
            sweep_key_folder_blocking(&dir, &BTreeSet::new()),
            KeyFolderSweep::default()
        );

        let kept = "0123456789abcdef0123456789abcdef";
        let orphan = "fedcba9876543210fedcba9876543210";
        write_key_file_blocking(&dir, kept, b"synthetic kept").unwrap();
        write_key_file_blocking(&dir, orphan, b"synthetic orphan").unwrap();
        let strays = [
            "operator-notes.txt",
            "KEYDB.cfg",
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.key",
            "0123456789abcdef0123456789abcde.key",
            "fedcba9876543210fedcba9876543210.key.bak",
            "fedcba9876543210fedcba9876543210",
            ".scryer-0123456789.partial",
            ".scryer-01234567.partial",
            ".scryer-0123456AB.partial",
            ".scryer-012345678.partial.bak",
            "scryer-012345678.partial",
            ".scry-sf-012345678.partial",
            ".scryer-01234567g.partial",
        ];
        let staged = ".scryer-0a1b2c3d4.partial";
        std::fs::write(dir.join(staged), b"synthetic staged upload").unwrap();
        for stray in strays {
            std::fs::write(dir.join(stray), b"kept").unwrap();
        }
        let sibling = root.path().join(format!("{orphan}.key"));
        std::fs::write(&sibling, b"kept").unwrap();

        let rows = BTreeSet::from([kept.to_string()]);
        assert_eq!(
            sweep_key_folder_blocking(&dir, &rows),
            KeyFolderSweep {
                removed: 1,
                unrecorded: 1
            }
        );
        // A finished key file without a row is the operator's.
        assert_eq!(
            std::fs::read(key_path(&dir, orphan)).unwrap(),
            b"synthetic orphan"
        );
        assert!(!dir.join(staged).exists());
        assert_eq!(
            std::fs::read(key_path(&dir, kept)).unwrap(),
            b"synthetic kept"
        );
        for stray in strays {
            assert_eq!(std::fs::read(dir.join(stray)).unwrap(), b"kept", "{stray}");
        }
        assert_eq!(std::fs::read(&sibling).unwrap(), b"kept");
        // A second pass finds nothing more to remove.
        assert_eq!(
            sweep_key_folder_blocking(&dir, &rows),
            KeyFolderSweep {
                removed: 0,
                unrecorded: 1
            }
        );
        assert_eq!(
            unrecorded_key_files_blocking(&dir, &rows).unwrap(),
            [UnrecordedKeyFile {
                id: orphan.into(),
                size_bytes: Some(16)
            }]
        );

        // Removing it by hand takes that file only, and only by a built id.
        for other in ["operator-notes", "../fedcba9876543210fedcba9876543210", ""] {
            assert!(!remove_unrecorded_key_file_blocking(&dir, other).unwrap());
        }
        assert!(remove_unrecorded_key_file_blocking(&dir, orphan).unwrap());
        assert!(!key_path(&dir, orphan).exists());
        assert!(!remove_unrecorded_key_file_blocking(&dir, orphan).unwrap());
        assert!(key_path(&dir, kept).exists());
        for stray in strays {
            assert_eq!(std::fs::read(dir.join(stray)).unwrap(), b"kept", "{stray}");
        }
        assert_eq!(std::fs::read(&sibling).unwrap(), b"kept");
    }

    #[test]
    fn the_first_unrecorded_key_files_by_id_are_listed_whatever_order_the_folder_has() {
        let root = tempfile::tempdir().unwrap();
        let ids: Vec<String> = (0..MAX_UNRECORDED_LISTED + 40)
            .map(|at| format!("{:032x}", at + 1))
            .collect();
        // Written last to first: no order a folder lists in is by chance
        // the one of the ids alone.
        for id in ids.iter().rev() {
            std::fs::write(key_path(root.path(), id), b"synthetic").unwrap();
        }
        let listed: Vec<String> = unrecorded_key_files_blocking(root.path(), &BTreeSet::new())
            .unwrap()
            .into_iter()
            .map(|file| file.id)
            .collect();
        assert_eq!(listed, ids[..MAX_UNRECORDED_LISTED]);
    }

    #[cfg(unix)]
    #[test]
    fn key_files_are_owner_only_and_read_in_chunks() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        write_key_file_blocking(&dir, "k", b"0123456789").unwrap();
        let mode = std::fs::metadata(key_path(&dir, "k"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "{mode:o}");
        assert_eq!(read_chunk_blocking(&dir, "k", 4, 3).unwrap(), b"456");
        assert!(read_chunk_blocking(&dir, "k", 8, 3).is_err());
    }

    /// Every entry in `dir`, by name.
    fn entries(dir: &Path) -> Vec<String> {
        let mut names = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    fn reason(error: &AppError) -> Option<&'static str> {
        error.validation_reason()
    }

    #[test]
    fn a_staged_key_file_past_its_cap_leaves_only_its_neighbours() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        write_key_file_blocking(&dir, "kept", b"synthetic kept").unwrap();
        std::fs::write(dir.join("operator-notes.txt"), b"kept").unwrap();

        let error = stage_key_file_blocking(
            &dir,
            "big",
            8,
            [
                KeyFilePiece::Chunk(&b"12345"[..]),
                KeyFilePiece::Chunk(&b"6789"[..]),
                KeyFilePiece::End,
            ],
        )
        .err()
        .expect("past the cap is refused");
        assert_eq!(
            reason(&error),
            Some(refusal::OpticalReason::KeyFileTooLarge.code())
        );
        assert_eq!(entries(&dir), ["kept.key", "operator-notes.txt"]);
        assert_eq!(
            std::fs::read(key_path(&dir, "kept")).unwrap(),
            b"synthetic kept"
        );
    }

    #[test]
    fn an_empty_or_cut_short_key_file_leaves_nothing() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("operator-notes.txt"), b"kept").unwrap();

        let error = stage_key_file_blocking::<&[u8]>(&dir, "empty", 8, [KeyFilePiece::End])
            .err()
            .expect("an empty file is refused");
        assert_eq!(
            reason(&error),
            Some(refusal::OpticalReason::KeyFileEmpty.code())
        );
        assert_eq!(entries(&dir), ["operator-notes.txt"]);

        // The body stopped before its end, as when the client goes away.
        assert!(
            stage_key_file_blocking(&dir, "short", 8, [KeyFilePiece::Chunk(&b"123"[..])]).is_err()
        );
        assert_eq!(entries(&dir), ["operator-notes.txt"]);
    }

    #[test]
    fn a_staged_key_file_is_hashed_as_it_is_written_and_kept_whole() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("optical-keys");
        let staged = stage_key_file_blocking(
            &dir,
            "whole",
            MAX_KEY_FILE_BYTES,
            [
                KeyFilePiece::Chunk(&b"synthetic "[..]),
                KeyFilePiece::Chunk(&b"key bytes"[..]),
                KeyFilePiece::End,
            ],
        )
        .unwrap();
        assert_eq!(staged.size_bytes, 19);
        assert_eq!(
            staged.blake3,
            blake3::hash(b"synthetic key bytes").to_hex().to_string()
        );
        // Nothing is under the kept name until it is committed.
        assert!(!key_path(&dir, "whole").exists());
        staged
            .staged
            .commit_durable_blocking(Replace::Never)
            .unwrap();
        assert_eq!(entries(&dir), ["whole.key"]);
        assert_eq!(
            std::fs::read(key_path(&dir, "whole")).unwrap(),
            b"synthetic key bytes"
        );
    }

    #[tokio::test]
    async fn feeding_a_key_file_stops_at_the_first_piece_past_its_cap() {
        let (pieces, mut received) = tokio::sync::mpsc::channel::<KeyFilePiece<Vec<u8>>>(8);
        let body = futures_util::stream::iter([
            Ok::<_, std::convert::Infallible>(vec![0; 6]),
            Ok(vec![0; 6]),
            Ok(vec![0; 6]),
        ]);
        let error = feed_key_file(body, 8, &pieces).await.unwrap_err();
        assert_eq!(
            reason(&error),
            Some(refusal::OpticalReason::KeyFileTooLarge.code())
        );
        drop(pieces);
        let mut handed = 0;
        while let Some(piece) = received.recv().await {
            assert!(matches!(piece, KeyFilePiece::Chunk(_)));
            handed += 1;
        }
        assert_eq!(handed, 1, "the piece past the cap is never handed on");
    }
}
