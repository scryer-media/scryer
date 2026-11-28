//! The folder a new job writes into: one no job of the engine uses and that
//! does not exist yet, so a job never writes into, moves or removes an entry
//! it did not make.

use std::collections::HashSet;
use std::path::Path;

use scryer_application::disk::Disk;
use scryer_application::{AppError, AppResult};

/// Longest single path component, in bytes.
const MAX_COMPONENT_LEN: usize = 255;

/// A folder no name in `taken` uses, compared without case: the plain name,
/// else the name with ` (2)`, ` (3)` and so on. `taken` holds lowercase
/// names.
pub(crate) fn unique_job_folder(base: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(&base.to_lowercase()) {
        return base.to_string();
    }
    (2..)
        .map(|n| {
            let suffix = format!(" ({n})");
            let mut cut = MAX_COMPONENT_LEN
                .saturating_sub(suffix.len())
                .min(base.len());
            while !base.is_char_boundary(cut) {
                cut -= 1;
            }
            format!("{}{suffix}", &base[..cut])
        })
        .find(|candidate| !taken.contains(&candidate.to_lowercase()))
        .expect("an unused folder name exists")
}

/// The first [`unique_job_folder`] candidate under `download_dir` that is
/// neither in `taken` (lowercase names) nor already on disk. Each candidate
/// is probed once; an existing entry is only skipped, never touched. A
/// candidate that cannot be checked refuses with
/// `ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE`.
pub(crate) async fn unused_job_folder(
    download_dir: &Path,
    base: &str,
    mut taken: HashSet<String>,
) -> AppResult<String> {
    loop {
        let folder = unique_job_folder(base, &taken);
        let path = download_dir.join(&folder);
        match Disk::process().uncached(&path).await.exists() {
            Some(true) => {
                taken.insert(folder.to_lowercase());
            }
            Some(false) => return Ok(folder),
            None => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE,
                    format!(
                        "the job folder {} could not be checked: it could not be read",
                        path.display()
                    ),
                ));
            }
        }
    }
}
