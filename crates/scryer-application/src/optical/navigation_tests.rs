use super::*;
use crate::media::{disc_folder, disc_selection};
use scryer_media_types::{ProbeStatus, warning};
use scryer_transcode_link::navigation::{NavEntry, contents_required};

#[allow(
    dead_code,
    clippy::duplicate_mod,
    reason = "share the download tests' playlist and clip builders"
)]
#[path = "../lib_tests/authored_disc/disc_image.rs"]
mod authored;

/// The wire frame omits the contents of listing-only entries.
fn frame(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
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

/// Append one stream table per play item, offering the AVC video declared
/// by the authored clip information on packet id 0x1011.
fn playlist(cuts: &[(&str, u32, u32)]) -> Vec<u8> {
    let mut bytes = authored::mpls(cuts);
    let items = bytes.split_off(50);
    let mut table = vec![0_u8; 14];
    table[2] = 1;
    table.extend([3, 1, 0x10, 0x11, 2, 0x1b, 0x61]);
    for item in items.as_chunks::<34>().0 {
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

#[test]
fn navigation_matches_a_complete_disc_before_streams_are_available() {
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    let half = clip.len() as u64;
    let files = [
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
    let root = tempfile::tempdir().unwrap();
    for (path, data) in &files {
        let target = root.path().join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, data).unwrap();
    }
    let selection = DiscSelection {
        title_id: Some("00002".into()),
        ..Default::default()
    };
    let full = disc_folder::probe_blocking(root.path(), selection.clone());
    let preview = probe_navigation_blocking(&frame(&files), selection).unwrap();
    assert_eq!(preview.disc_type, Some(OpticalDiscType::Uhd));
    assert_eq!(
        preview.streams,
        [("BDMV/STREAM/00001.m2ts".into(), half * 2)]
    );
    let total = files.iter().map(|(_, data)| data.len() as u64).sum::<u64>();
    assert_eq!(preview.total_bytes, total);
    let full = full.disc.unwrap();
    let early = preview.details.disc.unwrap();
    assert_eq!(full.selected_title_id.as_deref(), Some("00002"));
    assert_eq!(early.selected_title_id, full.selected_title_id);
    assert_eq!(early.titles.len(), 2);
    assert_eq!(early.titles.len(), full.titles.len());
    for (before, after) in early.titles.iter().zip(&full.titles) {
        assert_eq!(before.id, after.id);
        assert_eq!(before.segments, after.segments);
        assert_eq!(before.play_items, after.play_items);
        assert_eq!(before.stream_tables, after.stream_tables);
    }
    let selected = disc_selection::find_title(&early, "00002").unwrap();
    assert_eq!(selected.play_items[1].byte_offset, Some(half));
    assert_eq!(selected.play_items[1].byte_length, Some(half));
    assert_eq!(selected.report.status, ProbeStatus::Incomplete);
    assert!(
        selected
            .report
            .warnings
            .iter()
            .any(|w| w.code == warning::CLIP_PROBE_FAILED)
    );
    assert_eq!(full.titles[1].report.status, ProbeStatus::Complete);
    assert_eq!(early.clips.len(), 1);
    assert!(!early.clips[0].programs.is_empty());
    assert_eq!(early.clips[0].programs, full.clips[0].programs);
    assert!(early.clips[0].pmt_order.is_empty());
    assert!(!full.clips[0].pmt_order.is_empty());
    let evidence = disc_selection::DiscEvidence::default();
    let choose = |disc| disc_selection::film_title(disc, &evidence, Some("00002")).unwrap();
    assert_eq!(choose(&early), choose(&full));
}

#[test]
fn listing_only_files_never_return_zeroes_or_false_eof() {
    let bytes = frame(&[
        ("BDMV/BDJO/00001.bdjo", vec![1]),
        ("BDMV/META/DL/disc.xml", b"abc".to_vec()),
        ("BDMV/STREAM/00001.m2ts", vec![1; 192]),
        ("VIDEO_TS/VTS_01_1.VOB", vec![1; 2048]),
    ]);
    let navigation = decode(&bytes).unwrap();
    let mut folder = NavigationFolder(&navigation);
    assert_eq!(folder.list("").unwrap().len(), 2);
    assert_eq!(folder.list("BDMV/STREAM").unwrap()[0].len, Some(192));
    let mut buf = [9; 4];
    for path in [
        "BDMV/BDJO/00001.bdjo",
        "BDMV/STREAM/00001.m2ts",
        "VIDEO_TS/VTS_01_1.VOB",
    ] {
        assert_eq!(
            folder.read_at(path, 0, &mut buf).unwrap_err().kind(),
            io::ErrorKind::Unsupported
        );
        assert_eq!(buf, [9; 4]);
    }
    assert_eq!(
        folder
            .read_at("BDMV/META/DL/disc.xml", 1, &mut buf)
            .unwrap(),
        2
    );
    assert_eq!(buf, [b'b', b'c', 9, 9]);
    assert_eq!(
        folder
            .read_at("BDMV/META/DL/disc.xml", u64::MAX, &mut buf)
            .unwrap(),
        0
    );
}

#[test]
fn invalid_navigation_is_rejected_before_probing() {
    let mut bytes = frame(&[("BDMV/index.bdmv", b"INDX0300".to_vec())]);
    *bytes.last_mut().unwrap() ^= 1;
    assert!(matches!(
        probe_navigation_blocking(&bytes, DiscSelection::default()),
        Err(PassEnd::PassDiscUnreadable)
    ));
}
