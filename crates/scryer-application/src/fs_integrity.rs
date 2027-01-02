//! Filesystem integrity helpers shared across file move/copy/delete surfaces.
//!
//! Every read and comparison of content goes through the disk service: a
//! proof kept for later is the disk service's sample of the file, and a file
//! is held to it, or to another file, by the disk service's checks.

use std::path::Path;

use crate::{AppError, AppResult};
use scryer_domain::ImportContentProof;

pub const IMPORT_CONTENT_PROOF_SAMPLE_BYTES: usize = crate::disk::CONTENT_SAMPLE_BYTES;
pub const IMPORT_CONTENT_PROOF_SCHEME: &str = "import_content_proof_v1";

/// Retain an import filesystem failure's native kind beside its diagnostic.
pub fn import_io_failure(error: &std::io::Error, message: String) -> AppError {
    let reason = match error.kind() {
        std::io::ErrorKind::NotFound => crate::ImportReason::FileNotFound,
        std::io::ErrorKind::PermissionDenied => crate::ImportReason::PermissionDenied,
        std::io::ErrorKind::StorageFull => crate::ImportReason::DiskFull,
        _ => crate::ImportReason::IoFailed,
    };
    AppError::RepositoryFailed {
        reason: reason.code(),
        message,
    }
}

/// The disk service's sample of `path`, for a caller to keep as the file's
/// content proof and later hold the file to through the disk service: its
/// length plus a BLAKE3 digest over its first and last
/// `IMPORT_CONTENT_PROOF_SAMPLE_BYTES` bytes, read through one open handle
/// whose length and times are read again after the windows. A file that
/// moved while it was read gives no proof: that is an error, as a read that
/// fails is, with the failure's kind kept. Probes: one open, two stats of the
/// handle and the two sampled windows.
pub fn recorded_content_proof(path: &Path) -> AppResult<ImportContentProof> {
    content_proof(path, |error| import_io_failure(&error, error.to_string()))
}

/// [`recorded_content_proof`] of an import's source: a read that fails also
/// says why the source could not be read.
pub fn import_source_content_proof(path: &Path) -> AppResult<ImportContentProof> {
    content_proof(path, |error| {
        import_io_failure(&error, error.to_string())
            .with_import_source_fault(crate::import_source_fault_of_io(error))
    })
}

fn content_proof(
    path: &Path,
    unread: impl FnOnce(std::io::Error) -> AppError,
) -> AppResult<ImportContentProof> {
    match crate::disk::Disk::process().take_sample_or_error_blocking(path) {
        Ok(Some(sample)) => Ok(ImportContentProof {
            size_bytes: sample.size_bytes,
            sample_bytes: sample.sample_bytes,
            sample_blake3: sample.sample_blake3,
        }),
        Ok(None) => Err(AppError::RepositoryFailed {
            reason: crate::ImportReason::IoFailed.code(),
            message: format!(
                "import content proof path changed while it was sampled: {}",
                path.display()
            ),
        }),
        Err(error) => Err(unread(error)),
    }
}

/// [`recorded_content_proof`] on the blocking pool.
pub async fn recorded_content_proof_async(path: &Path) -> AppResult<ImportContentProof> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || recorded_content_proof(&path))
        .await
        .map_err(|error| {
            AppError::Repository(format!("import content proof task failed to join: {error}"))
        })?
}

/// Verify that `dest` holds `source`'s content by the disk service's quick
/// check: the one sampler every quick proof uses, the length and both
/// sampled windows, each side held to the file it began on. Probes:
/// [`crate::disk::Disk::check_blocking`]'s at quick depth.
pub fn verify_same_file(source: &Path, dest: &Path) -> AppResult<()> {
    let (source_label, dest_label) = (source.display(), dest.display());
    match crate::disk::Disk::process().check_blocking(source, dest, crate::disk::Depth::Quick) {
        crate::disk::Check::Same => Ok(()),
        crate::disk::Check::Differs => Err(AppError::Repository(format!(
            "copy verification failed: {source_label} is not identical to {dest_label}"
        ))),
        crate::disk::Check::Changed => Err(AppError::Repository(format!(
            "copy verification failed: {source_label} or {dest_label} changed while it was compared"
        ))),
        crate::disk::Check::Unread(said) => Err(AppError::Repository(format!(
            "copy verification could not read: {said}"
        ))),
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    #[test]
    fn identical_files_verify_ok() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        std::fs::write(&a, b"the quick brown fox").unwrap();
        std::fs::write(&b, b"the quick brown fox").unwrap();
        verify_same_file(&a, &b).expect("identical files should verify");
    }

    #[test]
    fn changed_tail_sample_fails() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let size = IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 4096;
        let mut left = vec![b'a'; size];
        let mut right = left.clone();
        left[size - 1] = b'b';
        right[size - 1] = b'c';
        std::fs::write(&a, left).unwrap();
        std::fs::write(&b, right).unwrap();
        assert!(
            verify_same_file(&a, &b).is_err(),
            "same-size content with changed tail sample must fail verification"
        );
    }

    #[test]
    fn same_sample_blake3_different_size_fails() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let first_sample = vec![b'f'; IMPORT_CONTENT_PROOF_SAMPLE_BYTES];
        let last_sample = vec![b'l'; IMPORT_CONTENT_PROOF_SAMPLE_BYTES];
        let mut left = Vec::new();
        left.extend_from_slice(&first_sample);
        left.extend_from_slice(&[b'a'; 128]);
        left.extend_from_slice(&last_sample);
        let mut right = Vec::new();
        right.extend_from_slice(&first_sample);
        right.extend_from_slice(&[b'b'; 256]);
        right.extend_from_slice(&last_sample);
        std::fs::write(&a, left).unwrap();
        std::fs::write(&b, right).unwrap();

        let left_proof = recorded_content_proof(&a).unwrap();
        let right_proof = recorded_content_proof(&b).unwrap();
        assert_eq!(left_proof.sample_blake3, right_proof.sample_blake3);
        assert_eq!(left_proof.sample_bytes, right_proof.sample_bytes);
        assert_ne!(left_proof.size_bytes, right_proof.size_bytes);
        assert!(
            verify_same_file(&a, &b).is_err(),
            "size_bytes must be part of sampled proof verification"
        );
    }

    #[test]
    fn same_size_unsampled_middle_change_matches_proof() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let size = IMPORT_CONTENT_PROOF_SAMPLE_BYTES * 3;
        let mut left = vec![b'a'; size];
        let mut right = left.clone();
        left[IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 17] = b'b';
        right[IMPORT_CONTENT_PROOF_SAMPLE_BYTES + 17] = b'c';
        std::fs::write(&a, left).unwrap();
        std::fs::write(&b, right).unwrap();

        verify_same_file(&a, &b)
            .expect("the sampled proof intentionally ignores unsampled middle bytes");
    }

    #[test]
    fn truncated_copy_fails() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        std::fs::write(&a, vec![7u8; 4096]).unwrap();
        std::fs::write(&b, vec![7u8; 2048]).unwrap();
        assert!(
            verify_same_file(&a, &b).is_err(),
            "truncated copy must fail verification"
        );
    }
}
