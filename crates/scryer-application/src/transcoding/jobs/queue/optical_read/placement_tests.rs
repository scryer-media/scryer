//! Accepted files going into their import's disc folder, whole or not at
//! all, also when Scryer stops halfway.

use super::super::super::OpticalReadFile;
use super::*;
use crate::optical::titles::tests::{disc, frame};

const IMPORT: &str = "5b1d7c80-2f4e-4a69-93c8-6d0e1f2a3b4c";

/// A count that ends after a later one began says nothing any more.
#[test]
fn only_the_count_begun_last_is_told() {
    let counts = OpticalCounts::default();
    let (first, other, second) = (
        counts.begin("one"),
        counts.begin("two"),
        counts.begin("one"),
    );
    assert!(!counts.is_last("one", first));
    assert!(counts.is_last("one", second));
    assert!(counts.is_last("two", other));
    assert!(counts.0.lock().unwrap().1.is_empty());
}

struct Accepted {
    scratch: tempfile::TempDir,
    files: Vec<OpticalReadFile>,
    pieces: Vec<TranscodePiece>,
}

/// Two accepted files of a disc whose navigation was stored.
fn accepted() -> Accepted {
    let scratch = tempfile::tempdir().unwrap();
    let (on_disc, _) = disc();
    folder::store_navigation_blocking(scratch.path(), IMPORT, &frame(&on_disc)).unwrap();
    let reads = folder::import_folder(scratch.path(), IMPORT)
        .unwrap()
        .join(folder::READS_FOLDER)
        .join("ab");
    std::fs::create_dir_all(&reads).unwrap();
    let mut files = Vec::new();
    let mut pieces = Vec::new();
    for (index, path) in ["BDMV/STREAM/00001.m2ts", "BDMV/STREAM/00002.m2ts"]
        .into_iter()
        .enumerate()
    {
        let bytes = format!("synthetic clip {index}");
        let from = reads.join(format!("{index}.done"));
        std::fs::write(&from, &bytes).unwrap();
        files.push(OpticalReadFile {
            path: path.into(),
            length: bytes.len() as u64,
        });
        pieces.push(TranscodePiece {
            run: 1,
            segment: Some(index as u32),
            path: from.to_string_lossy().into_owned(),
            size: bytes.len() as u64,
            crc: None,
            item: Some(index as u32),
            blake3: Some("ab".repeat(32)),
        });
    }
    Accepted {
        scratch,
        files,
        pieces,
    }
}

impl Accepted {
    fn promote(&self, resuming: bool) -> Result<(), optical_refusal::OpticalReason> {
        promote_blocking(
            self.scratch.path(),
            IMPORT,
            &self.files,
            &self.pieces,
            resuming,
        )
    }

    fn target(&self, index: usize) -> PathBuf {
        folder::import_folder(self.scratch.path(), IMPORT)
            .unwrap()
            .join(folder::TREE_FOLDER)
            .join(&self.files[index].path)
    }

    fn source(&self, index: usize) -> &Path {
        Path::new(&self.pieces[index].path)
    }

    /// The first file went to its place, as when Scryer stopped then.
    fn move_first(&self) {
        let to = self.target(0);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::rename(self.source(0), to).unwrap();
    }
}

#[test]
fn a_placement_cut_short_halfway_goes_on_when_resumed() {
    let read = accepted();
    read.move_first();
    read.promote(true).expect("placed");
    for index in 0..2 {
        assert_eq!(
            std::fs::read_to_string(read.target(index)).unwrap(),
            format!("synthetic clip {index}")
        );
        assert!(!read.source(index).exists());
    }
    read.promote(true).expect("all there already");
}

/// Only a resumed placement takes a file at its place for the accepted one,
/// and only one of its length.
#[test]
fn an_accepted_file_that_is_gone_fails_the_placement() {
    let read = accepted();
    read.move_first();
    assert_eq!(
        read.promote(false),
        Err(optical_refusal::OpticalReason::ReadIncomplete)
    );
    std::fs::write(read.target(0), "another").unwrap();
    assert_eq!(
        read.promote(true),
        Err(optical_refusal::OpticalReason::ReadIncomplete)
    );
    assert!(read.source(1).exists());
}

/// What moved before a failure goes back to where it was accepted, so the
/// next read finds it held.
#[test]
fn a_placement_that_fails_leaves_the_accepted_files_where_they_were() {
    let read = accepted();
    std::fs::remove_file(read.source(1)).unwrap();
    assert_eq!(
        read.promote(false),
        Err(optical_refusal::OpticalReason::ReadIncomplete)
    );
    assert_eq!(
        std::fs::read_to_string(read.source(0)).unwrap(),
        "synthetic clip 0"
    );
    assert!(!read.target(0).exists());
}
