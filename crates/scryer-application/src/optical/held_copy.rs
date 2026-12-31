//! The copy of a disc that stayed on the worker that read it, as the import
//! keeps it: which files the worker holds and by which hashes it named them.
//! Scryer has none of their bytes, so all of it is the worker's word.

use std::path::Path;

use scryer_domain::OpticalHeldCopy;

use super::{folder, refusal};
use crate::disk::{Access, Disk, Replace};

/// What the worker holds, in the import's folder.
const HELD_FILE: &str = "held.json";

/// Keep what the worker holds, in place of what an earlier read of the
/// import left on a worker.
pub(crate) fn keep_blocking(
    scratch: &Path,
    id: &str,
    held: &OpticalHeldCopy,
) -> Result<(), refusal::OpticalReason> {
    let folder =
        folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    folder::create_parents_blocking(&folder, [HELD_FILE])?;
    let encoded =
        scryer_codec::json::to_vec(held).map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    Disk::process()
        .write_durable_blocking(
            &folder.join(HELD_FILE),
            &encoded,
            Replace::Allowed,
            Access::OwnerOnly,
        )
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)
}

/// What the import's worker holds.
pub(crate) fn read_blocking(
    scratch: &Path,
    id: &str,
) -> Result<OpticalHeldCopy, refusal::OpticalReason> {
    let file = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(HELD_FILE);
    Disk::process()
        .read_blocking(&file)
        .ok()
        .and_then(|bytes| scryer_codec::json::from_slice(&bytes).ok())
        .ok_or(refusal::OpticalReason::ReadIncomplete)
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    /// A later read's copy replaces the earlier one's, and neither touches
    /// what else the import's folder holds.
    #[test]
    fn a_later_copy_replaces_the_earlier_one() {
        let scratch = tempfile::tempdir().unwrap();
        let id = scryer_domain::Id::new().0;
        let folder = folder::import_folder(scratch.path(), &id).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("beside.bin"), b"beside").unwrap();
        assert!(read_blocking(scratch.path(), &id).is_err());
        let copy = |read: &str| OpticalHeldCopy {
            worker_id: "worker".into(),
            read: read.into(),
            files: vec![scryer_domain::OpticalHeldFile {
                index: 0,
                path: "BDMV/STREAM/00001.m2ts".into(),
                size: 7,
                blake3: "ab".repeat(32),
            }],
        };
        for read in ["one", "two"] {
            keep_blocking(scratch.path(), &id, &copy(read)).unwrap();
            assert_eq!(read_blocking(scratch.path(), &id), Ok(copy(read)));
        }
        assert_eq!(std::fs::read(folder.join("beside.bin")).unwrap(), b"beside");
    }
}
