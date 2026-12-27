use super::*;
use crate::optical::avif::fixture;
use crate::optical::folder;
use scryer_transcode_link::early_previews::MissingPreview;

const IMPORT: &str = "0c9b7a65-4d3e-4f21-8b10-a9f8e7d6c5b4";

fn still(title: u32, part: Option<u32>, sample: u32) -> OpticalEarlyStillId {
    OpticalEarlyStillId {
        title,
        part,
        sample,
    }
}

/// Every reason a worker may give keeps its code and stays apart from the
/// others; one this version does not know is told as that.
#[test]
fn every_reason_of_the_worker_has_its_own_of_the_same_code() {
    let mut codes = std::collections::HashSet::new();
    for fault in EarlyPreviewFault::ALL {
        let ours = fault_of(fault);
        assert_eq!(ours.as_str(), fault.code());
        assert_eq!(OpticalEarlyPreviewFault::parse(fault.code()), Some(ours));
        assert!(codes.insert(ours.as_str()), "{fault:?}");
    }
    let unknown = fault_of(&EarlyPreviewFault::Unknown("EARLY_PREVIEW_LATER".into()));
    assert_eq!(unknown, OpticalEarlyPreviewFault::Unknown);
    assert!(!codes.contains(unknown.as_str()));
}

#[test]
fn a_report_is_told_with_every_still_that_did_not_come() {
    let missing = MissingPreview {
        title: 7,
        part: Some(2),
        sample: 1,
        fault: EarlyPreviewFault::ClipUnreadable,
    };
    let partial = EarlyPreviewsReport::of(3, 2, vec![missing], None);
    assert_eq!(
        reported_end(&partial),
        OpticalEarlyPreviewsEnd {
            state: OpticalEarlyPreviewsState::Partial,
            cause: Some(OpticalEarlyPreviewFault::ClipUnreadable),
            missing: vec![OpticalEarlyMiss {
                id: still(7, Some(2), 1),
                fault: OpticalEarlyPreviewFault::ClipUnreadable,
            }],
        }
    );
    let scrambled = EarlyPreviewsReport::failed(EarlyPreviewFault::Scrambled);
    assert_eq!(
        reported_end(&scrambled),
        failed(OpticalEarlyPreviewFault::Scrambled)
    );
    // One that contradicts itself is not believed.
    let contradicts = EarlyPreviewsReport {
        state: EarlyPreviewsState::Complete,
        ..scrambled
    };
    assert_eq!(
        reported_end(&contradicts),
        failed(OpticalEarlyPreviewFault::Unknown)
    );
}

/// What is told agrees with what is here, whatever the worker counted.
#[test]
fn an_end_is_told_by_what_is_here() {
    let complete = || OpticalEarlyPreviewsEnd {
        state: OpticalEarlyPreviewsState::Complete,
        cause: None,
        missing: Vec::new(),
    };
    assert_eq!(as_kept(complete(), true), complete());
    assert_eq!(
        as_kept(complete(), false),
        failed(OpticalEarlyPreviewFault::UploadFailed)
    );
    let stopped = || failed(OpticalEarlyPreviewFault::Stopped);
    assert_eq!(as_kept(stopped(), false), stopped());
    assert_eq!(
        as_kept(stopped(), true),
        OpticalEarlyPreviewsEnd {
            state: OpticalEarlyPreviewsState::Partial,
            ..stopped()
        }
    );
}

#[test]
fn a_still_is_of_the_title_the_disc_reader_names() {
    for (id, disc_type, title) in [
        (still(7, None, 0), OpticalDiscType::BluRay, "00007"),
        (still(7, Some(2), 3), OpticalDiscType::Uhd, "00007.2"),
        (still(7, None, 0), OpticalDiscType::Dvd, "7"),
    ] {
        let named = title_of(id, disc_type);
        assert_eq!(named.to_string(), title);
        assert_eq!(DiscTitleId::parse(title), named);
    }
}

/// A still is kept under a name Scryer builds and takes the place of an
/// earlier one of the same place; nothing beside it is touched, and none is
/// kept of an import whose folder went.
#[test]
fn a_still_is_kept_beside_what_is_there() {
    let scratch = tempfile::tempdir().unwrap();
    assert!(keep_blocking(scratch.path(), IMPORT, still(7, None, 1), b"gone").is_err());
    folder::create_import_folder_blocking(scratch.path(), IMPORT).unwrap();
    let previews = previews_folder(scratch.path(), IMPORT).unwrap();
    std::fs::create_dir_all(&previews).unwrap();
    let neighbours = ["7-1.avif", "early-7-0-2.avif", "operator.avif"];
    for name in neighbours {
        std::fs::write(previews.join(name), name).unwrap();
    }
    for bytes in [&b"first"[..], b"second"] {
        let kept = keep_blocking(scratch.path(), IMPORT, still(7, None, 1), bytes).unwrap();
        assert_eq!(kept, previews.join("early-7-0-1.avif"));
        assert_eq!(std::fs::read(kept).unwrap(), bytes);
    }
    for name in neighbours {
        assert_eq!(std::fs::read(previews.join(name)).unwrap(), name.as_bytes());
    }
    assert_eq!(
        std::fs::read_dir(&previews).unwrap().count(),
        neighbours.len() + 1
    );
}

#[test]
fn only_a_still_a_browser_draws_is_kept() {
    assert!(drawable(&fixture::drawable()));
    assert!(!drawable(&fixture::undrawable()));
    assert!(!drawable(b""));
}
