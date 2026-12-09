use super::*;
use crate::post_download_gate::{DiscSelectionSource, disc_selection_source};
use scryer_media_types::{
    DiscClip, DiscClipProgram, DiscClipStream, DiscEpisodeMapping, DiscIndex, DiscIndexEntry,
    DiscMovieObject, DiscPlayItem, DiscSegment, DiscSelection, DiscTableStream,
};

fn stream(pid: u16, coding_type: u8, language: Option<&str>) -> DiscTableStream {
    DiscTableStream {
        pid: Some(pid),
        coding_type,
        codec: Some("named".into()),
        language: language.map(str::to_owned),
        subpath: None,
    }
}

fn title(id: &str, seconds: f64, clip: &str) -> DiscTitle {
    DiscTitle {
        id: id.into(),
        duration_seconds: Some(seconds),
        angle_count: 1,
        segments: vec![DiscSegment {
            path: format!("BDMV/STREAM/{clip}.M2TS"),
            out_seconds: seconds,
            angle: 1,
            ..Default::default()
        }],
        play_items: vec![DiscPlayItem {
            stream_table: Some(0),
            ..Default::default()
        }],
        stream_tables: vec![DiscStreamTable {
            video: vec![stream(0x1011, 0x1b, None)],
            audio: vec![
                stream(0x1100, 0x81, Some("eng")),
                stream(0x1101, 0x81, Some("deu")),
                stream(0x1102, 0x81, Some("eng")),
            ],
            subtitles: vec![
                stream(0x1200, 0x90, Some("fra")),
                stream(0x1201, 0x90, None),
            ],
            ..Default::default()
        }],
        chapters: vec![Default::default(); 3],
        ..Default::default()
    }
}

/// A disc whose first-play entry starts playlist 1, the one long title.
fn clear_disc() -> DiscMetadata {
    let declared = [
        (0x1011, 0x1b),
        (0x1100, 0x81),
        (0x1101, 0x81),
        (0x1102, 0x81),
    ]
    .into_iter()
    .chain([(0x1200, 0x90), (0x1201, 0x90)])
    .map(|(pid, coding_type)| DiscClipStream {
        pid,
        coding_type,
        ..Default::default()
    })
    .collect();
    DiscMetadata {
        disc_type: "bluray".into(),
        index: Some(DiscIndex {
            first_play: Some(DiscIndexEntry {
                movie_object: Some(0),
                ..Default::default()
            }),
            ..Default::default()
        }),
        movie_objects: vec![DiscMovieObject {
            playlists: vec![1],
            ..Default::default()
        }],
        clips: vec![DiscClip {
            path: "BDMV/STREAM/00010.M2TS".into(),
            programs: vec![DiscClipProgram {
                start_packet: 0,
                streams: declared,
            }],
            ..Default::default()
        }],
        titles: vec![
            title("00002", 600.0, "00011"),
            title("00001", 7200.0, "00010"),
        ],
        ..Default::default()
    }
}

#[test]
fn only_a_clip_of_a_blu_ray_stream_folder_names_a_disc_root() {
    for (clip, root) in [
        (
            "/downloads/Synth/BDMV/STREAM/00001.m2ts",
            Some("/downloads/Synth"),
        ),
        (
            "/downloads/Synth/bdmv/Stream/00001.M2TS",
            Some("/downloads/Synth"),
        ),
        ("/downloads/Synth/BDMV/00001.m2ts", None),
        ("/downloads/Synth/STREAM/00001.m2ts", None),
        ("/downloads/Synth/VIDEO_TS/VTS_01_1.VOB", None),
        ("/downloads/Synth/Synth.2026.mkv", None),
    ] {
        assert_eq!(
            blu_ray_folder_root(Path::new(clip)),
            root.map(Path::new),
            "{clip}"
        );
    }
}

#[test]
fn a_clear_disc_lists_its_titles_longest_first_and_marks_the_automatic_choice() {
    let listed = list_titles(&clear_disc(), None);
    assert_eq!(listed.hold_reason, None);
    assert_eq!(listed.automatic_title_id.as_deref(), Some("00001"));
    assert_eq!(listed.title_count, 2);
    assert_eq!(
        listed.titles[0],
        DiscFolderTitle {
            id: "00001".into(),
            duration_seconds: Some(7200.0),
            chapter_count: 3,
            clip_count: 1,
            angle_count: 1,
            audio_languages: vec!["eng".into(), "deu".into()],
            subtitle_languages: vec!["fra".into()],
        }
    );
    assert_eq!(listed.titles[1].id, "00002");
}

#[test]
fn a_held_disc_lists_its_titles_with_the_hold_reason_and_no_choice() {
    let mut disc = clear_disc();
    disc.index = None;
    let listed = list_titles(&disc, None);
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE)
    );
    assert_eq!(listed.automatic_title_id, None);
    assert_eq!(
        listed
            .titles
            .iter()
            .map(|title| title.id.as_str())
            .collect::<Vec<_>>(),
        ["00001", "00002"]
    );

    // A runtime the film is far from is a hold too.
    let listed = list_titles(&clear_disc(), Some(3600.0));
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::import::DISC_TITLE_UNCLEAR)
    );
    assert_eq!(listed.automatic_title_id, None);
}

#[test]
fn a_disc_with_many_titles_lists_the_longest_and_counts_them_all() {
    let mut disc = clear_disc();
    for at in 0..30 {
        disc.titles.push(title(
            &format!("{:05}", 100 + at),
            60.0 + f64::from(at),
            "00012",
        ));
    }
    let listed = list_titles(&disc, None);
    assert_eq!(listed.title_count, 32);
    assert_eq!(listed.titles.len(), LISTED_TITLE_LIMIT);
    assert_eq!(listed.titles[0].id, "00001");
    assert_eq!(listed.titles[1].id, "00002");
    assert_eq!(listed.titles[2].id, "00129");
}

#[test]
fn each_blu_ray_folder_is_read_once_and_stands_on_its_largest_clip() {
    let clips = [
        ("/dl/One/BDMV/STREAM/00001.m2ts", 10),
        ("/dl/One/BDMV/STREAM/00002.m2ts", 30),
        ("/dl/Synth.2026.mkv", 50),
        ("/dl/Two/BDMV/STREAM/00001.m2ts", 5),
        ("/dl/One/BDMV/STREAM/00003.m2ts", 30),
    ];
    let mut reads = Vec::new();
    let listed = titles_for_clips(
        clips.iter().map(|(clip, size)| (Path::new(*clip), *size)),
        |root| {
            reads.push(root.to_path_buf());
            Some(DiscFolderTitles {
                hold_reason: None,
                automatic_title_id: None,
                title_count: 0,
                titles: Vec::new(),
            })
        },
    );
    assert_eq!(reads, [PathBuf::from("/dl/One"), PathBuf::from("/dl/Two")]);
    let mut indexes: Vec<usize> = listed.keys().copied().collect();
    indexes.sort_unstable();
    // The first of the two equally large clips stands for the first disc.
    assert_eq!(indexes, [1, 3]);
}

#[test]
fn the_folder_read_stops_at_the_preview_limit() {
    let clips: Vec<PathBuf> = (0..PREVIEW_FOLDER_LIMIT + 4)
        .map(|at| PathBuf::from(format!("/dl/Disc{at}/BDMV/STREAM/00001.m2ts")))
        .collect();
    let mut reads = 0;
    let listed = titles_for_clips(clips.iter().map(|clip| (clip.as_path(), 1)), |_| {
        reads += 1;
        None
    });
    assert_eq!(reads, PREVIEW_FOLDER_LIMIT);
    assert!(listed.is_empty());
}

fn review_code(rejection: &crate::post_download_gate::ImportedFileRejection) -> &str {
    assert_eq!(
        rejection.recycle_reason,
        crate::post_download_gate::DISC_REVIEW_REQUIRED_CODE
    );
    assert!(rejection.requires_review());
    rejection.blocking_rule_codes[0].as_str()
}

fn pick(title_id: Option<&str>) -> DiscSelection {
    DiscSelection {
        title_id: title_id.map(str::to_owned),
        episode_mappings: Vec::new(),
    }
}

#[tokio::test]
async fn a_disc_selection_needs_an_image_or_a_blu_ray_folder() {
    use crate::error_reasons::media as reasons;
    let image = disc_selection_source(Path::new("/dl/Synth.2026.iso"), &pick(Some("00001")))
        .await
        .expect("an image is checked when it is probed");
    assert_eq!(image, DiscSelectionSource::Image);

    for path in [
        "/dl/Synth.2026.mkv",
        "/dl/Synth/BDMV/00001.m2ts",
        "/dl/Synth/VIDEO_TS/VTS_01_1.VOB",
    ] {
        let rejection = disc_selection_source(Path::new(path), &pick(Some("00001")))
            .await
            .expect_err(path);
        assert_eq!(
            review_code(&rejection),
            reasons::DISC_SELECTION_REQUIRES_DISC,
            "{path}"
        );
    }

    let clip = Path::new("/dl/Synth/BDMV/STREAM/00001.m2ts");
    // The automatic choice needs no read.
    assert_eq!(
        disc_selection_source(clip, &pick(None)).await.ok(),
        Some(DiscSelectionSource::BluRayFolder)
    );
    let mut mapped = pick(None);
    mapped.episode_mappings.push(DiscEpisodeMapping {
        disc_title_id: "00001".into(),
        episode_ids: vec!["episode".into()],
    });
    let rejection = disc_selection_source(clip, &mapped)
        .await
        .expect_err("episodes are mapped on images only");
    assert_eq!(
        review_code(&rejection),
        reasons::DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[allow(
    dead_code,
    reason = "only the playlist and clip-info builders are used here"
)]
#[path = "../lib_tests/authored_disc/disc_image.rs"]
mod authored_disc_image;

/// A Blu-ray folder with two playlists over one synthetic clip.
#[cfg(feature = "runtime-media-analysis")]
fn synthetic_blu_ray_folder() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().expect("temp dir");
    let clip = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("test-fixtures/media/matrix_ts_002.m2ts"),
    )
    .expect("read clip fixture");
    let files = [
        (
            "BDMV/PLAYLIST/00001.MPLS",
            authored_disc_image::mpls(&[("00001", 0, 135_000)]),
        ),
        (
            "BDMV/PLAYLIST/00002.MPLS",
            authored_disc_image::mpls(&[("00001", 0, 90_000)]),
        ),
        (
            "BDMV/CLIPINF/00001.CLPI",
            authored_disc_image::clpi((clip.len() / 192) as u32, 135_000, &[(0, 0)]),
        ),
        ("BDMV/STREAM/00001.M2TS", clip),
    ];
    for (relative, bytes) in files {
        let path = temp.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create folders");
        std::fs::write(path, bytes).expect("write disc file");
    }
    let clip = temp.path().join("BDMV/STREAM/00001.M2TS");
    (temp, clip)
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_pick_on_a_blu_ray_folder_must_name_one_of_its_titles() {
    use crate::error_reasons::media as reasons;
    let (temp, clip) = synthetic_blu_ray_folder();
    assert_eq!(
        disc_selection_source(&clip, &pick(Some("00002")))
            .await
            .ok(),
        Some(DiscSelectionSource::BluRayFolder)
    );
    let rejection = disc_selection_source(&clip, &pick(Some("00009")))
        .await
        .expect_err("no such title");
    assert_eq!(
        review_code(&rejection),
        reasons::REQUESTED_DISC_TITLE_DOES_NOT_EXIST
    );

    // A folder the reader finds no disc in cannot confirm any title.
    std::fs::remove_dir_all(temp.path().join("BDMV/PLAYLIST")).expect("remove playlists");
    std::fs::remove_dir_all(temp.path().join("BDMV/CLIPINF")).expect("remove clip info");
    let rejection = disc_selection_source(&clip, &pick(Some("00001")))
        .await
        .expect_err("nothing to confirm against");
    assert_eq!(
        review_code(&rejection),
        reasons::REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[test]
fn a_synthetic_blu_ray_folder_lists_its_titles_from_one_read() {
    let (temp, _clip) = synthetic_blu_ray_folder();
    let listed = read_titles_blocking(temp.path(), None);
    // No index: automatic import holds it, and the operator still sees both.
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE)
    );
    assert_eq!(listed.automatic_title_id, None);
    assert_eq!(listed.title_count, 2);
    assert_eq!(
        listed
            .titles
            .iter()
            .map(|title| (title.id.as_str(), title.clip_count))
            .collect::<Vec<_>>(),
        [("00001", 1), ("00002", 1)]
    );
}

#[cfg(not(feature = "runtime-media-analysis"))]
#[tokio::test]
async fn without_the_disc_reader_a_folder_pick_cannot_be_confirmed() {
    let rejection = disc_selection_source(
        Path::new("/dl/Synth/BDMV/STREAM/00001.m2ts"),
        &pick(Some("00001")),
    )
    .await
    .expect_err("no reader");
    assert_eq!(
        review_code(&rejection),
        crate::error_reasons::media::REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED
    );
}
