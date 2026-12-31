use super::*;
use scryer_transcode_link::navigation::{NavEntry, contents_required};

/// A navigation frame as the worker sends it: listing-only entries carry
/// no contents.
pub(crate) fn frame(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut entries = Vec::new();
    let mut payload = Vec::new();
    for (path, data) in files {
        let digest = contents_required(path).unwrap().then(|| {
            payload.extend_from_slice(data);
            *blake3::hash(data).as_bytes()
        });
        entries.push(NavEntry {
            path: path.to_string(),
            length: data.len() as u64,
            blake3: digest,
            unread: None,
        });
    }
    let manifest = serde_json::to_vec(&entries).unwrap();
    let mut bytes = (manifest.len() as u32).to_be_bytes().to_vec();
    bytes.extend(manifest);
    bytes.extend(payload);
    bytes
}

fn disc() -> Vec<u8> {
    frame(&[
        ("BDMV/CLIPINF/00001.clpi", b"clip one"),
        ("BDMV/PLAYLIST/00001.mpls", b"playlist"),
        ("BDMV/STREAM/00001.m2ts", &[0; 3000]),
        ("BDMV/STREAM/00002.m2ts", &[0; 17]),
        ("BDMV/index.bdmv", b"index"),
    ])
}

/// Two paths that differ only in how their characters are composed name one
/// file on APFS and HFS+, so such a listing is refused as one that differs
/// only in case is, and nothing is written.
#[cfg_attr(unit_test_group = "8", test)]
fn a_listing_whose_paths_are_one_file_on_some_disks_is_refused() {
    let composed = "BDMV/META/caf\u{e9}.dat";
    for (first, second) in [
        (composed, "BDMV/META/cafe\u{301}.dat"),
        (composed, "BDMV/META/CAFE\u{301}.dat"),
        ("BDMV/META/a.dat", "BDMV/META/A.dat"),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let id = Uuid::new_v4().to_string();
        let both = frame(&[
            (second, b"two"),
            (first, b"one"),
            ("BDMV/index.bdmv", b"index"),
        ]);
        assert_eq!(
            store_navigation_blocking(scratch.path(), &id, &both),
            Err(refusal::OpticalReason::DiscUnreadable),
            "{second}"
        );
        assert!(!scratch.path().join(OPTICAL_FOLDER).exists());
    }
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    let one = frame(&[(composed, b"one"), ("BDMV/index.bdmv", b"index")]);
    assert!(store_navigation_blocking(scratch.path(), &id, &one).is_ok());
}

#[cfg_attr(unit_test_group = "8", test)]
fn navigation_files_and_their_listing_land_in_nav() {
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    let listing = store_navigation_blocking(scratch.path(), &id, &disc()).unwrap();
    let nav = scratch.path().join("optical").join(&id).join("nav");
    assert_eq!(
        std::fs::read(nav.join("BDMV/index.bdmv")).unwrap(),
        b"index"
    );
    assert_eq!(
        std::fs::read(nav.join("BDMV/PLAYLIST/00001.mpls")).unwrap(),
        b"playlist"
    );
    assert!(!nav.join("BDMV/STREAM").exists(), "streams are listed only");
    assert!(
        scratch
            .path()
            .join("optical")
            .join(&id)
            .join("tree")
            .is_dir()
    );
    let streams: Vec<_> = listing.streams().map(|f| f.path.as_str()).collect();
    assert_eq!(
        streams,
        ["BDMV/STREAM/00001.m2ts", "BDMV/STREAM/00002.m2ts"]
    );
    assert_eq!(listing.stream_bytes(), 3017);
    assert_eq!(read_listing_blocking(scratch.path(), &id).unwrap(), listing);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_second_store_for_the_same_import_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    store_navigation_blocking(scratch.path(), &id, &disc()).unwrap();
    assert_eq!(
        store_navigation_blocking(scratch.path(), &id, &disc()),
        Err(refusal::OpticalReason::ReadIncomplete)
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn only_uuid_names_and_disc_paths_are_accepted() {
    let scratch = Path::new("/scratch");
    assert!(import_folder(scratch, "../other").is_none());
    assert!(import_folder(scratch, "not-a-uuid").is_none());
    assert!(valid_disc_path("BDMV/STREAM/00001.m2ts"));
    assert!(valid_disc_path("VIDEO_TS/VTS_01_1.VOB"));
    assert!(!valid_disc_path("listing.json"));
    assert!(!valid_disc_path("/BDMV/index.bdmv"));
    assert!(!valid_disc_path("BDMV/../x"));
    assert!(!valid_disc_path("OTHER/x"));
}

#[cfg_attr(unit_test_group = "8", test)]
fn removing_an_import_folder_leaves_its_neighbours() {
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    let other = Uuid::new_v4().to_string();
    store_navigation_blocking(scratch.path(), &id, &disc()).unwrap();
    store_navigation_blocking(scratch.path(), &other, &disc()).unwrap();
    let tree = scratch
        .path()
        .join("optical")
        .join(&id)
        .join("tree/BDMV/STREAM");
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::write(tree.join("00001.m2ts"), b"read").unwrap();
    // Neighbours: another import, a file beside the import folders and a
    // transcode job's folder beside `optical`.
    std::fs::write(scratch.path().join("optical/keep.txt"), b"keep").unwrap();
    std::fs::create_dir(scratch.path().join("job-1")).unwrap();
    std::fs::write(scratch.path().join("job-1/piece"), b"keep").unwrap();

    assert_eq!(
        remove_import_folder_blocking(scratch.path(), &id),
        Ok(Removal::Removed)
    );
    assert!(!scratch.path().join("optical").join(&id).exists());
    assert_eq!(
        remove_import_folder_blocking(scratch.path(), &id),
        Ok(Removal::AlreadyAbsent)
    );
    assert!(
        scratch
            .path()
            .join("optical")
            .join(&other)
            .join("nav/listing.json")
            .is_file()
    );
    assert_eq!(
        std::fs::read(scratch.path().join("optical/keep.txt")).unwrap(),
        b"keep"
    );
    assert_eq!(
        std::fs::read(scratch.path().join("job-1/piece")).unwrap(),
        b"keep"
    );
}

#[cfg(unix)]
#[cfg_attr(unit_test_group = "8", test)]
fn removal_does_not_follow_a_link_out_of_the_folder() {
    let scratch = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("user.mkv"), b"user").unwrap();
    let id = Uuid::new_v4().to_string();
    store_navigation_blocking(scratch.path(), &id, &disc()).unwrap();
    let tree = scratch.path().join("optical").join(&id).join("tree");
    std::os::unix::fs::symlink(outside.path(), tree.join("BDMV")).unwrap();
    remove_import_folder_blocking(scratch.path(), &id).unwrap();
    assert_eq!(
        std::fs::read(outside.path().join("user.mkv")).unwrap(),
        b"user"
    );
}

#[cfg(unix)]
#[cfg_attr(unit_test_group = "8", test)]
fn a_redirected_optical_parent_is_refused() {
    let scratch = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(other.path(), scratch.path().join("optical")).unwrap();
    assert_eq!(
        store_navigation_blocking(scratch.path(), &Uuid::new_v4().to_string(), &disc()),
        Err(refusal::OpticalReason::ReadIncomplete)
    );
    assert_eq!(std::fs::read_dir(other.path()).unwrap().count(), 0);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_ready_tree_holds_every_stream_file_of_its_listing() {
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    store_navigation_blocking(scratch.path(), &id, &disc()).unwrap();
    let streams = scratch
        .path()
        .join("optical")
        .join(&id)
        .join("tree/BDMV/STREAM");
    assert!(!tree_holds_streams_blocking(scratch.path(), &id).unwrap());
    std::fs::create_dir_all(&streams).unwrap();
    std::fs::write(streams.join("00001.m2ts"), [1; 3000]).unwrap();
    assert!(!tree_holds_streams_blocking(scratch.path(), &id).unwrap());
    std::fs::create_dir(streams.join("00002.m2ts.d")).unwrap();
    assert!(
        !tree_holds_streams_blocking(scratch.path(), &id).unwrap(),
        "a folder of a near name does not count"
    );
    std::fs::write(streams.join("00002.m2ts"), [1; 16]).unwrap();
    assert!(
        !tree_holds_streams_blocking(scratch.path(), &id).unwrap(),
        "a truncated stream does not count"
    );
    std::fs::write(streams.join("00002.m2ts"), [1; 17]).unwrap();
    assert!(tree_holds_streams_blocking(scratch.path(), &id).unwrap());
}

#[cfg_attr(unit_test_group = "8", test)]
fn parents_are_made_only_under_a_folder_that_still_exists() {
    let scratch = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4().to_string();
    let folder = create_import_folder_blocking(scratch.path(), &id).unwrap();
    let tree = folder.join(TREE_FOLDER);
    create_parents_blocking(&tree, ["BDMV/STREAM/00001.m2ts"]).unwrap();
    assert!(tree.join("BDMV/STREAM").is_dir());
    std::fs::write(scratch.path().join("neighbour"), b"keep").unwrap();
    remove_import_folder_blocking(scratch.path(), &id).unwrap();
    assert_eq!(
        create_parents_blocking(&tree, ["BDMV/STREAM/00001.m2ts"]),
        Err(refusal::OpticalReason::ReadIncomplete),
        "a removed import folder is not made again"
    );
    assert!(!folder.exists());
    assert_eq!(
        std::fs::read(scratch.path().join("neighbour")).unwrap(),
        b"keep"
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn only_files_under_an_imports_reads_are_kept_reads() {
    let scratch = Path::new("/synthetic-scratch");
    let id = "4c9f0a52-7d3e-4b18-9a6c-1e2f3a4b5c6d";
    let kept = |path: String| is_kept_read(scratch, Path::new(&path));
    assert!(kept(format!(
        "/synthetic-scratch/optical/{id}/{READS_FOLDER}/ab/0.done"
    )));
    for path in [
        format!("/synthetic-scratch/optical/{id}/{READS_FOLDER}"),
        format!("/synthetic-scratch/optical/{id}/{TREE_FOLDER}/ab/0.done"),
        format!("/synthetic-scratch/optical/{READS_FOLDER}/ab/0.done"),
        format!("/synthetic-scratch/optical/not-an-id/{READS_FOLDER}/0.done"),
        format!("/synthetic-scratch/job-1/{READS_FOLDER}/0.done"),
        format!("/elsewhere/optical/{id}/{READS_FOLDER}/ab/0.done"),
    ] {
        assert!(!kept(path.clone()), "{path}");
    }
}

/// A listing's streams and its other files together are the whole disc.
#[cfg_attr(unit_test_group = "8", test)]
fn a_listings_streams_and_other_files_are_the_whole_disc() {
    let file = |path: &str, length, navigation| ListedFile {
        path: path.into(),
        length,
        navigation,
    };
    let listing = Listing {
        files: vec![
            file("VIDEO_TS/VIDEO_TS.IFO", 12, true),
            file("VIDEO_TS/VTS_01_0.VOB", 30, true),
            file("VIDEO_TS/VTS_01_1.VOB", 500, false),
        ],
    };
    assert_eq!((listing.stream_bytes(), listing.other_bytes()), (500, 42));
}
