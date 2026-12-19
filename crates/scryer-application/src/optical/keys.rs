//! The operator's own disc key files. Scryer keeps them in its key folder,
//! each under a name it builds from the file's id, and hands them to every
//! connected worker that reads discs. Scryer never makes, fetches or shares
//! a key file otherwise, and never logs or returns its bytes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_disk::{Access, Disk, Open, Parents, ReadAt, Remove, Replace};
use scryer_domain::{MAX_OPTICAL_KEY_FILES, OpticalKeyFile};
use scryer_transcode_link::keys::{KEY_FILE_CHUNK, KeyFile, MAX_KEY_FILE_BYTES};
use tracing::warn;

use super::refusal;
use crate::{AppError, AppPermission, AppResult, AppUseCase, User};

/// What every kept key file's name ends with, after its id.
const KEY_FILE_SUFFIX: &str = ".key";
/// Longest display name, in bytes.
const MAX_KEY_FILE_NAME_BYTES: usize = 255;

/// A key file as the operator sees it: never its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalKeyFileView {
    pub file: OpticalKeyFile,
    /// Connected workers that say they hold and use it.
    pub held_by: u32,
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
    AppError::not_found_reason(refusal::KEY_FILE_NOT_FOUND, "That key file is not kept.")
}

fn announced(file: &OpticalKeyFile) -> KeyFile {
    KeyFile {
        id: file.id.clone(),
        length: file.size_bytes,
        blake3: file.blake3.clone(),
    }
}

/// Write the new key file under its built name, owner-only. Never replaces
/// a file.
fn write_key_file_blocking(dir: &Path, id: &str, bytes: &[u8]) -> AppResult<()> {
    let disk = Disk::process();
    disk.create_dir_as_blocking(dir, Parents::Create, Access::OwnerOnly)
        .and_then(|()| {
            disk.write_durable_blocking(
                &key_path(dir, id),
                bytes,
                Replace::Never,
                Access::OwnerOnly,
            )
        })
        .map_err(|error| AppError::Repository(format!("could not keep a key file: {error}")))
}

/// Remove the kept file for `id`, and nothing else.
fn remove_key_file_blocking(dir: &Path, id: &str) -> Result<(), scryer_disk::DiskError> {
    Disk::process()
        .remove_blocking(&key_path(dir, id), Remove::File)
        .map(drop)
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
    /// workers hold it.
    pub async fn optical_key_files(&self, actor: &User) -> AppResult<Vec<OpticalKeyFileView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let files = self.services.workflow.imports.optical_key_files().await?;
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
                OpticalKeyFileView {
                    file,
                    held_by: u32::try_from(held_by).unwrap_or(u32::MAX),
                }
            })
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
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        if !valid_key_file_name(name) {
            return Err(AppError::validation_refused(
                refusal::KEY_FILE_NAME_INVALID,
                "Name the key file with a plain file name.",
            ));
        }
        if bytes.is_empty() {
            return Err(AppError::validation_refused(
                refusal::KEY_FILE_EMPTY,
                "The key file is empty.",
            ));
        }
        if u64::try_from(bytes.len()).map_or(true, |len| len > MAX_KEY_FILE_BYTES) {
            return Err(AppError::validation_refused(
                refusal::KEY_FILE_TOO_LARGE,
                "A key file may be at most 256 MiB.",
            ));
        }
        let limit = || {
            AppError::validation_refused(
                refusal::KEY_FILE_LIMIT,
                "Scryer keeps at most 16 key files. Remove one first.",
            )
        };
        let mut cached = self.runtime.imports.optical_key_files.lock().await;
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
        let size_bytes = bytes.len() as u64;
        let id = uuid::Uuid::new_v4().simple().to_string();
        let dir = self.optical_keys_dir();
        let written = {
            let (dir, id) = (dir.clone(), id.clone());
            tokio::task::spawn_blocking(move || {
                let digest = blake3::hash(&bytes).to_hex().to_string();
                write_key_file_blocking(&dir, &id, &bytes).map(|()| digest)
            })
            .await
            .map_err(|error| AppError::Repository(format!("key file write failed: {error}")))?
        };
        let digest = written?;
        let file = OpticalKeyFile {
            id: id.clone(),
            name: name.to_owned(),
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
    /// kept file, by the name Scryer built, is removed. Refuses with
    /// `OPTICAL_KEY_FILE_NOT_FOUND`.
    pub async fn remove_optical_key_file(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let mut cached = self.runtime.imports.optical_key_files.lock().await;
        let kept = self.services.workflow.imports.optical_key_files().await?;
        let Some(file) = kept.into_iter().find(|file| file.id == id) else {
            return Err(not_found());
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
    /// range lies within it.
    pub async fn read_optical_key_file(
        &self,
        id: &str,
        offset: u64,
        length: u64,
    ) -> AppResult<Vec<u8>> {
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
}
