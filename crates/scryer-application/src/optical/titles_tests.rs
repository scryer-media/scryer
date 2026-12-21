use super::*;
use scryer_transcode_link::navigation::{NavEntry, contents_required};

#[allow(
    dead_code,
    clippy::duplicate_mod,
    reason = "share the download tests' playlist and clip builders"
)]
#[path = "../lib_tests/authored_disc/disc_image.rs"]
mod authored;

const ID: &str = "6f1c2a1e-3b9d-4c0e-9a51-2f7d8e4b6a10";

/// The wire frame omits the contents of listing-only entries.
pub(crate) fn frame(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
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
        });
    }
    let manifest = serde_json::to_vec(&entries).unwrap();
    let mut bytes = (manifest.len() as u32).to_be_bytes().to_vec();
    bytes.extend(manifest);
    bytes.extend(payload);
    bytes
}

/// One stream table per play item, offering AVC video on packet id 0x1011.
fn playlist(cuts: &[(&str, u32, u32)]) -> Vec<u8> {
    let mut bytes = authored::mpls(cuts);
    let items = bytes.split_off(50);
    let mut table = vec![0_u8; 14];
    table[2] = 1;
    table.extend([3, 1, 0x10, 0x11, 2, 0x1b, 0x61]);
    for item in items.chunks_exact(34) {
        let body = &item[2..];
        bytes.extend(((body.len() + 2 + table.len()) as u16).to_be_bytes());
        bytes.extend_from_slice(body);
        bytes.extend((table.len() as u16).to_be_bytes());
        bytes.extend_from_slice(&table);
    }
    let length = (bytes.len() - 44) as u32;
    bytes[40..44].copy_from_slice(&length.to_be_bytes());
    bytes
}

/// A disc of one clip played whole by title 00002 and half by 00001.
pub(crate) fn disc() -> (Vec<(&'static str, Vec<u8>)>, u64) {
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    let files = vec![
        (
            "BDMV/CLIPINF/00001.clpi",
            authored::clpi(packets * 2, 131_072, &[(0, 0), (packets, 65_536)]),
        ),
        (
            "BDMV/PLAYLIST/00001.mpls",
            playlist(&[("00001", 0, 65_536)]),
        ),
        (
            "BDMV/PLAYLIST/00002.mpls",
            playlist(&[("00001", 0, 65_536), ("00001", 65_536, 131_072)]),
        ),
        ("BDMV/STREAM/00001.m2ts", clip.repeat(2)),
        ("BDMV/index.bdmv", b"INDX0300".to_vec()),
    ];
    (files, clip.len() as u64)
}

/// The import's folder with its navigation stored, and `tree/` holding
/// `files` as a read would leave it.
fn stored(scratch: &Path, navigation: &[(&str, Vec<u8>)], read: &[(&str, Vec<u8>)]) {
    folder::store_navigation_blocking(scratch, ID, &frame(navigation)).unwrap();
    let tree = folder::import_folder(scratch, ID)
        .unwrap()
        .join(folder::TREE_FOLDER);
    for (path, data) in read {
        let target = tree.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, data).unwrap();
    }
}

#[test]
fn title_sizes_come_from_the_stored_navigation_and_the_read_folder_agrees() {
    let scratch = tempfile::tempdir().unwrap();
    let (files, half) = disc();
    stored(scratch.path(), &files, &files);
    let (listing, before) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
    assert_eq!(before.titles.len(), 2);
    // Each title's bytes are its play items' ranges; nothing selected
    // counts the largest title.
    assert_eq!(titles_bytes(&before, &listing, &["00001".into()]), half);
    assert_eq!(titles_bytes(&before, &listing, &["00002".into()]), half * 2);
    assert_eq!(titles_bytes(&before, &listing, &[]), half * 2);
    assert_eq!(
        titles_bytes(&before, &listing, &["00001".into(), "00002".into()]),
        half * 3
    );
    assert_eq!(titles_bytes(&before, &listing, &["99999".into()]), 0);

    let after = probe_tree_blocking(scratch.path(), ID).unwrap();
    let confirmed = ["00001".to_string(), "00002".to_string()];
    assert!(stale_titles(&before, &after, &confirmed).is_empty());
}

#[test]
fn a_title_whose_play_items_changed_in_the_read_is_stale_alone() {
    let scratch = tempfile::tempdir().unwrap();
    let (files, _) = disc();
    let mut read = files.clone();
    // The read disc's title 00002 plays only the first half of the clip.
    read[2].1 = playlist(&[("00001", 0, 65_536)]);
    stored(scratch.path(), &files, &read);
    let (_, before) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
    let after = probe_tree_blocking(scratch.path(), ID).unwrap();
    let confirmed = ["00001".to_string(), "00002".to_string()];
    assert_eq!(stale_titles(&before, &after, &confirmed), ["00002"]);
    // A title not confirmed is not compared.
    assert!(stale_titles(&before, &after, &["00001".to_string()]).is_empty());
}

#[test]
fn a_fact_unknown_before_the_read_is_no_difference() {
    let known = NavigationFacts {
        items: vec![("A".into(), Some(0), Some(10))],
        clip_streams: vec![Some(vec![(0x1011, 0x1b)])],
    };
    let unknown = NavigationFacts {
        items: vec![("A".into(), None, None)],
        clip_streams: vec![None],
    };
    assert!(same(&unknown.items[0].1, &known.items[0].1));
    assert!(same(&unknown.clip_streams[0], &known.clip_streams[0]));
    assert!(!same(&known.items[0].2, &Some(11)));
}
