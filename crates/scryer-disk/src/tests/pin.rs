//! Folders pinned without following a link, on the real filesystem.

#[cfg(unix)]
use crate::PinnedOpen;
use crate::{Disk, FolderPin, PinnedFolder};
use std::path::{Path, PathBuf};

/// A fixture root whose own path holds no link.
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().expect("fixture root");
    let root = temp.path().canonicalize().expect("fixture root resolves");
    (temp, root)
}

fn pinned(folder: &Path) -> PinnedFolder {
    match Disk::process().pin_folder_blocking(folder).expect("walked") {
        FolderPin::Pinned(pinned) => pinned,
        FolderPin::Link { at } => panic!("a link at {}", at.display()),
        FolderPin::NotAFolder { at } => panic!("not a folder at {}", at.display()),
    }
}

#[test]
fn nesting_is_told_by_the_folders_walked() {
    let (_temp, root) = fixture();
    let outer = root.join("outer");
    let inner = outer.join("deep/inner");
    let beside = root.join("outer-beside");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::create_dir_all(&beside).unwrap();

    let (outer, inner, beside) = (pinned(&outer), pinned(&inner), pinned(&beside));

    assert!(inner.lies_below(&outer));
    assert!(!outer.lies_below(&inner));
    assert!(!beside.lies_below(&outer));
    assert!(!outer.lies_below(&outer));
}

#[test]
fn a_file_on_the_way_or_at_the_name_is_not_a_folder() {
    let (_temp, root) = fixture();
    let file = root.join("file");
    std::fs::write(&file, b"x").unwrap();

    assert!(matches!(
        Disk::process().pin_folder_blocking(&file),
        Ok(FolderPin::NotAFolder { at }) if at == file
    ));
}

#[cfg(unix)]
#[test]
fn a_link_at_the_name_or_on_the_way_is_refused_where_it_sits() {
    let (_temp, root) = fixture();
    std::fs::create_dir_all(root.join("real/inner")).unwrap();
    let link = root.join("link");
    for target in [PathBuf::from("real"), root.join("real"), PathBuf::from("/")] {
        std::os::unix::fs::symlink(&target, &link).unwrap();
        for folder in [link.clone(), link.join("inner")] {
            assert!(
                matches!(
                    Disk::process().pin_folder_blocking(&folder),
                    Ok(FolderPin::Link { at }) if at == link
                ),
                "{} -> {}",
                folder.display(),
                target.display()
            );
        }
        std::fs::remove_file(&link).unwrap();
    }
}

/// A link put at the name after the pin does not change what is held: the
/// held path still opens the folder, and the name is known to have moved.
#[cfg(unix)]
#[test]
fn a_folder_swapped_after_the_pin_is_noticed() {
    let (_temp, root) = fixture();
    let folder = root.join("folder");
    let elsewhere = root.join("elsewhere");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::write(folder.join("held"), b"x").unwrap();
    let held = pinned(&folder);
    assert!(Disk::process().pin_still_named_blocking(&held).unwrap());

    std::fs::rename(&folder, root.join("moved")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &folder).unwrap();

    assert!(!Disk::process().pin_still_named_blocking(&held).unwrap());
    match held.open_as() {
        PinnedOpen::Held(path) => assert!(path.join("held").exists()),
        PinnedOpen::ByName(path) => assert_eq!(path, folder),
    }
}
