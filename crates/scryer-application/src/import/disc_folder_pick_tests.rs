use super::*;
use crate::media::disc_selection::{
    DiscEvidence, LookedUpTitle, MenuPlayAlls, episode_floor_seconds,
};
use crate::post_download_gate::{DiscSelectionSource, disc_selection_source};
use scryer_media_types::{
    DiscClip, DiscClipProgram, DiscClipStream, DiscEpisodeMapping, DiscIndex, DiscIndexEntry,
    DiscMovieObject, DiscPlayItem, DiscSegment, DiscSelection, DiscSubpath, DiscTableStream,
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
            program: Some(0),
            ..Default::default()
        }],
        stream_tables: vec![DiscStreamTable {
            video: vec![stream(0x1011, 0x1b, None)],
            audio: vec![
                stream(0x1100, 0x83, Some("eng")),
                stream(0x1101, 0x81, Some("deu")),
                stream(0x1102, 0x86, None),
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

/// The streams clip `number` declares: the video, three audio streams (the
/// first multi-channel, the second stereo, the third with a reserved
/// layout code) and two subtitle streams.
fn declared_clip(number: &str) -> DiscClip {
    let audio = |pid, coding_type, format_code, channels| DiscClipStream {
        pid,
        coding_type,
        format_code,
        channels,
        ..Default::default()
    };
    let plain = |pid, coding_type| DiscClipStream {
        pid,
        coding_type,
        ..Default::default()
    };
    DiscClip {
        path: format!("BDMV/STREAM/{number}.M2TS"),
        programs: vec![DiscClipProgram {
            start_packet: 0,
            streams: vec![
                plain(0x1011, 0x1b),
                audio(0x1100, 0x83, Some(6), None),
                audio(0x1101, 0x81, Some(3), Some(2)),
                audio(0x1102, 0x86, Some(9), None),
                plain(0x1200, 0x90),
                plain(0x1201, 0x90),
            ],
        }],
        ..Default::default()
    }
}

/// A disc whose first-play entry starts playlist 1, its one film-length
/// title; playlist 2 is a ten-minute extra.
fn clear_disc() -> DiscMetadata {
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
        clips: ["00010", "00011", "00012"]
            .into_iter()
            .map(declared_clip)
            .collect(),
        titles: vec![
            title("00002", 600.0, "00011"),
            title("00001", 7200.0, "00010"),
        ],
        ..Default::default()
    }
}

fn no_evidence() -> DiscEvidence<'static> {
    DiscEvidence::default()
}

fn ids(listed: &DiscFolderTitles) -> Vec<&str> {
    listed
        .titles
        .iter()
        .map(|title| title.id.as_str())
        .collect()
}

/// The listing's choice and hold are the import's, judged on the same evidence.
fn assert_matches_decide(disc: &DiscMetadata, evidence: &DiscEvidence<'_>) -> DiscFolderTitles {
    let listed = list_titles(disc, evidence);
    match crate::media::disc_selection::decide(disc, evidence) {
        Ok(choice) => {
            assert_eq!(listed.automatic_title_id, Some(choice.title_id));
            assert_eq!(listed.hold_reason, None);
        }
        Err(hold) => {
            assert_eq!(listed.automatic_title_id, None);
            assert_eq!(listed.hold_reason, Some(hold.reason));
        }
    }
    if let Some(automatic) = &listed.automatic_title_id {
        assert!(ids(&listed).contains(&automatic.as_str()));
    }
    listed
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
        (
            "/downloads/Synth/VIDEO_TS/VTS_01_1.VOB",
            Some("/downloads/Synth"),
        ),
        (
            "/downloads/Synth/video_ts/vts_01_1.vob",
            Some("/downloads/Synth"),
        ),
        ("/downloads/Synth/HVDVD_TS/FEATURE.EVO", None),
        ("/downloads/Synth/Synth.2026.mkv", None),
    ] {
        assert_eq!(
            disc_folder_root(Path::new(clip)),
            root.map(Path::new),
            "{clip}"
        );
    }
}

#[test]
fn a_clear_disc_lists_its_film_candidates_and_marks_the_automatic_choice() {
    let listed = assert_matches_decide(&clear_disc(), &no_evidence());
    assert_eq!(listed.hold_reason, None);
    assert_eq!(listed.automatic_title_id.as_deref(), Some("00001"));
    // The ten-minute extra is too short to be the film, but it is counted.
    assert_eq!(listed.title_count, 2);
    assert_eq!(
        listed.titles,
        [DiscFolderTitle {
            id: "00001".into(),
            duration_seconds: Some(7200.0),
            chapter_count: 3,
            clip_count: 1,
            angle_count: 1,
            audio: vec![
                DiscFolderAudioTrack {
                    language: Some("eng".into()),
                    codec: DiscAudioCodec::TrueHd,
                    channels: None,
                    layout: Some(DiscAudioLayout::MultiChannel),
                },
                DiscFolderAudioTrack {
                    language: Some("deu".into()),
                    codec: DiscAudioCodec::Ac3,
                    channels: Some(2),
                    layout: Some(DiscAudioLayout::Stereo),
                },
                DiscFolderAudioTrack {
                    language: None,
                    codec: DiscAudioCodec::DtsHdMa,
                    channels: None,
                    layout: None,
                },
            ],
            subtitles: vec![
                DiscFolderSubtitleTrack {
                    language: Some("fra".into()),
                },
                DiscFolderSubtitleTrack { language: None },
            ],
            dolby_vision: false,
            same_clips_as: Vec::new(),
            same_clips_copied_title_id: None,
            part_of: None,
            split: OpticalTitleSplit::default(),
            part_count: 0,
            play_all: false,
            possible_play_all: false,
        }]
    );
}

/// A series disc: a play-all of three episode clips listed as playlist 1,
/// its items as titles 00001.1 to 00001.3, a three-minute recap, a still and
/// a twenty-minute extra.
fn series_disc() -> DiscMetadata {
    let mut play_all = title("00001", 3.0 * 1400.0, "00011");
    play_all.segments = ["00011", "00012", "00013"]
        .iter()
        .map(|clip| DiscSegment {
            path: format!("BDMV/STREAM/{clip}.M2TS"),
            out_seconds: 1400.0,
            angle: 1,
            ..Default::default()
        })
        .collect();
    play_all.play_items = vec![play_all.play_items[0].clone(); 3];
    let mut titles = vec![play_all];
    titles.push(title("00002", 180.0, "00020"));
    let mut still = title("00003", 1200.0, "00030");
    still
        .report
        .warnings
        .push(scryer_media_types::ProbeWarning {
            code: scryer_media_types::warning::BLURAY_STILL.into(),
            ..Default::default()
        });
    titles.push(still);
    titles.push(title("00004", 1200.0, "00040"));
    // The disc reader lists the items after every playlist, out of order
    // here.
    for item in [2_u32, 0, 1] {
        let mut part = title(
            &format!("00001.{}", item + 1),
            1400.0,
            ["00011", "00012", "00013"][item as usize],
        );
        part.part_of = Some(scryer_media_types::DiscTitlePart {
            title_id: "00001".into(),
            item,
        });
        titles.push(part);
    }
    DiscMetadata {
        disc_type: "bluray".into(),
        titles,
        ..Default::default()
    }
}

#[test]
fn a_series_disc_lists_its_episode_length_titles_with_each_item_after_its_playlist() {
    let disc = series_disc();
    let listed = list_series_titles(
        &disc,
        episode_floor_seconds(&[]),
        None,
        &MenuPlayAlls::default(),
    );
    assert_eq!(listed.hold_reason, None);
    assert_eq!(listed.automatic_title_id, None);
    assert_eq!(listed.title_count, 7);
    let ids: Vec<&str> = listed
        .titles
        .iter()
        .map(|title| title.id.as_str())
        .collect();
    assert_eq!(ids, ["00001", "00001.1", "00001.2", "00001.3", "00004"]);
    assert_eq!(listed.titles[0].part_count, 3);
    assert_eq!(listed.titles[0].part_of, None);
    // One playlist of three items: the playlist is the play-all, its items
    // are offered.
    let play_alls: Vec<&str> = listed
        .titles
        .iter()
        .filter(|title| title.play_all)
        .map(|title| title.id.as_str())
        .collect();
    assert_eq!(play_alls, ["00001"]);
    assert_eq!(
        listed.titles[2].part_of,
        Some(DiscFolderTitlePart {
            title_id: "00001".into(),
            item: Some(1),
            chapters: None,
        })
    );
    // The film list never offers a part.
    assert!(
        crate::media::disc_selection::candidates(&disc)
            .iter()
            .all(|candidate| candidate.title.part_of.is_none())
    );
}

fn season(number: Option<&str>, runtime: i64) -> (Option<String>, i64) {
    (number.map(String::from), runtime)
}

#[test]
fn the_series_floor_is_half_its_shortest_known_regular_episode() {
    // No runtime known: five minutes.
    assert_eq!(episode_floor_seconds(&[]), 300.0);
    // Specials and unknown runtimes do not count.
    assert_eq!(
        episode_floor_seconds(&[
            season(Some("0"), 120),
            season(Some(" 00 "), 60),
            season(Some("1"), 0),
            season(Some("2"), -5),
        ]),
        300.0
    );
    assert_eq!(
        episode_floor_seconds(&[
            season(Some("0"), 120),
            season(Some("1"), 1420),
            season(Some("2"), 1300),
            season(None, 2000),
        ]),
        650.0
    );
    assert_eq!(episode_floor_seconds(&[season(Some("1"), 330)]), 165.0);
}

#[test]
fn a_series_disc_lists_what_its_series_runtime_allows() {
    let disc = series_disc();
    let listed = |floor: f64| -> Vec<String> {
        list_series_titles(&disc, floor, None, &MenuPlayAlls::default())
            .titles
            .into_iter()
            .map(|title| title.id)
            .collect()
    };
    // Six-minute episodes: the three-minute recap is half or more of one.
    assert_eq!(
        listed(episode_floor_seconds(&[season(Some("1"), 360)])),
        ["00001", "00001.1", "00001.2", "00001.3", "00002", "00004"]
    );
    // Forty-five-minute episodes: the twenty-minute extra is not listed.
    assert_eq!(
        listed(episode_floor_seconds(&[season(Some("1"), 2700)])),
        ["00001", "00001.1", "00001.2", "00001.3"]
    );
}

#[test]
fn a_series_title_asked_for_by_id_is_listed_whatever_its_length() {
    let disc = series_disc();
    let ids = ["00002", "00003", "00009", "00001.2"].map(String::from);
    let listed = list_series_titles(&disc, f64::MAX, Some(&ids), &MenuPlayAlls::default());
    let ids: Vec<&str> = listed
        .titles
        .iter()
        .map(|title| title.id.as_str())
        .collect();
    // The recap is short but asked for; a still and an id the disc lacks
    // are not offered.
    assert_eq!(ids, ["00002", "00001.2"]);
}

#[test]
fn a_held_disc_lists_its_candidates_with_the_hold_reason_and_no_choice() {
    let mut disc = clear_disc();
    disc.index = None;
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::NavigationIncomplete.into())
    );
    assert_eq!(ids(&listed), ["00001"]);

    // A runtime the film is far from is a hold too.
    let far = DiscEvidence {
        runtime_seconds: Some(3600.0),
        lookup: None,
    };
    let listed = assert_matches_decide(&clear_disc(), &far);
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::TitleUnclear.into())
    );
}

#[test]
fn two_cuts_are_both_listed_and_held_unless_the_evidence_names_one() {
    let mut disc = clear_disc();
    disc.titles.push(title("00003", 7500.0, "00012"));
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::TitleUnclear.into())
    );
    assert_eq!(ids(&listed), ["00003", "00001"]);
    assert!(
        listed
            .titles
            .iter()
            .all(|title| title.same_clips_as.is_empty())
    );

    // An extended cut far longer than the theatrical one: without evidence
    // the disc is held, and a lookup naming one cut settles it, as it does
    // for the import.
    let mut disc = clear_disc();
    disc.titles.push(title("00003", 9000.0, "00012"));
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::TitleUnclear.into())
    );
    let lookup = LookedUpTitle {
        title_id: "00001".into(),
        clips: vec![10],
        duration_seconds: 7200.0,
    };
    let looked_up = DiscEvidence {
        runtime_seconds: None,
        lookup: Some(&lookup),
    };
    let listed = assert_matches_decide(&disc, &looked_up);
    assert_eq!(listed.automatic_title_id.as_deref(), Some("00001"));
}

#[test]
fn titles_playing_the_same_clips_name_each_other_and_the_one_the_import_copies() {
    let mut disc = clear_disc();
    // The same film with the German track left out of its stream list.
    let mut lean = title("00003", 7200.0, "00010");
    lean.stream_tables[0].audio.remove(1);
    disc.titles.push(lean);
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(listed.automatic_title_id.as_deref(), Some("00001"));
    assert_eq!(ids(&listed), ["00001", "00003"]);
    let full = &listed.titles[0];
    let lean = &listed.titles[1];
    assert_eq!(full.same_clips_as, ["00003"]);
    assert_eq!(lean.same_clips_as, ["00001"]);
    assert_eq!(full.same_clips_copied_title_id.as_deref(), Some("00001"));
    assert_eq!(lean.same_clips_copied_title_id.as_deref(), Some("00001"));
    assert_eq!(full.audio.len(), 3);
    assert_eq!(lean.audio.len(), 2);

    // When neither list holds the other's streams, none is marked and the
    // import holds the disc.
    let mut disc = clear_disc();
    let mut other = title("00003", 7200.0, "00010");
    other.stream_tables[0].audio[1] = stream(0x1103, 0x81, Some("ita"));
    disc.titles.push(other);
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::TitleUnclear.into())
    );
    assert_eq!(listed.titles[0].same_clips_as.len(), 1);
    assert!(
        listed
            .titles
            .iter()
            .all(|title| title.same_clips_copied_title_id.is_none())
    );
}

#[test]
fn a_title_that_loops_a_clip_is_not_listed() {
    let mut disc = clear_disc();
    let mut looping = title("00004", 7200.0, "00011");
    looping.segments.push(looping.segments[0].clone());
    looping.play_items.push(looping.play_items[0].clone());
    disc.titles.push(looping);
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(ids(&listed), ["00001"]);
    assert_eq!(listed.automatic_title_id.as_deref(), Some("00001"));
    assert_eq!(listed.title_count, 3);
}

#[test]
fn a_title_with_a_dolby_vision_layer_is_flagged() {
    let mut disc = clear_disc();
    disc.titles[1].subpaths = vec![DiscSubpath {
        kind: crate::transcoding::jobs::disc::SUBPATH_DOLBY_VISION_LAYER,
        clips: vec!["00012".into()],
    }];
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert!(listed.titles[0].dolby_vision);
    assert!(!list_titles(&clear_disc(), &no_evidence()).titles[0].dolby_vision);
}

#[test]
fn a_disc_with_many_candidates_lists_the_longest_and_counts_them_all() {
    let mut disc = clear_disc();
    for at in 0..30 {
        let clip = format!("{:05}", 100 + at);
        disc.clips.push(declared_clip(&clip));
        disc.titles.push(title(
            &format!("{:05}", 100 + at),
            3000.0 + f64::from(at),
            &clip,
        ));
    }
    let listed = assert_matches_decide(&disc, &no_evidence());
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::TitleUnclear.into())
    );
    assert_eq!(listed.title_count, 32);
    assert_eq!(listed.titles.len(), LISTED_TITLE_LIMIT);
    assert_eq!(listed.titles[0].id, "00001");
    assert_eq!(listed.titles[1].id, "00129");
}

#[test]
fn each_blu_ray_folder_stands_on_its_largest_clip() {
    let clips = [
        ("/dl/One/BDMV/STREAM/00001.m2ts", 10),
        ("/dl/One/BDMV/STREAM/00002.m2ts", 30),
        ("/dl/Synth.2026.mkv", 50),
        ("/dl/Two/BDMV/STREAM/00001.m2ts", 5),
        ("/dl/One/BDMV/STREAM/00003.m2ts", 30),
    ];
    let folders = folders_for_clips(clips.iter().map(|(clip, size)| (Path::new(*clip), *size)));
    // The first of the two equally large clips stands for the first disc.
    assert_eq!(
        folders.read,
        [(1, PathBuf::from("/dl/One")), (3, PathBuf::from("/dl/Two"))]
    );
    assert!(!folders.more);
}

#[test]
fn the_folders_read_stop_at_the_imports_limit() {
    let discs = |count: usize| -> Vec<PathBuf> {
        (0..count)
            .map(|at| PathBuf::from(format!("/dl/Disc{at}/BDMV/STREAM/00001.m2ts")))
            .collect()
    };
    let clips = discs(MAX_DISC_FOLDERS_READ);
    let folders = folders_for_clips(clips.iter().map(|clip| (clip.as_path(), 1)));
    assert_eq!(folders.read.len(), MAX_DISC_FOLDERS_READ);
    assert!(!folders.more);

    let clips = discs(MAX_DISC_FOLDERS_READ + 1);
    let folders = folders_for_clips(clips.iter().map(|clip| (clip.as_path(), 1)));
    assert_eq!(folders.read.len(), MAX_DISC_FOLDERS_READ);
    assert_eq!(folders.read[0].1, PathBuf::from("/dl/Disc0"));
    assert!(folders.more);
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
async fn a_disc_selection_needs_an_image_or_a_disc_folder() {
    use crate::error_reasons::media as reasons;
    let image = disc_selection_source(Path::new("/dl/Synth.2026.iso"), &pick(Some("00001")))
        .await
        .expect("an image is checked when it is probed");
    assert_eq!(image, DiscSelectionSource::Image);

    for path in [
        "/dl/Synth.2026.mkv",
        "/dl/Synth/BDMV/00001.m2ts",
        "/dl/Synth/HVDVD_TS/FEATURE_1.EVO",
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
    // The automatic choice needs no read, on a Blu-ray or a DVD folder.
    for folder_file in [clip, Path::new("/dl/Synth/VIDEO_TS/VTS_01_1.VOB")] {
        assert_eq!(
            disc_selection_source(folder_file, &pick(None)).await.ok(),
            Some(DiscSelectionSource::DiscFolder),
            "{}",
            folder_file.display()
        );
    }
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
// The download tests load the same disc builder; neither can name the other.
#[allow(clippy::duplicate_mod)]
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
        Some(DiscSelectionSource::DiscFolder)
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
#[tokio::test]
async fn a_synthetic_blu_ray_folder_is_read_and_listed_by_the_import_rules() {
    let (temp, _clip) = synthetic_blu_ray_folder();
    let disc = read_disc(temp.path())
        .await
        .expect("the folder holds a disc");
    assert_eq!(
        disc.titles
            .iter()
            .map(|title| title.id.as_str())
            .collect::<Vec<_>>(),
        ["00001", "00002"]
    );
    let listed = list_titles(&disc, &DiscEvidence::default());
    // No index: automatic import holds it. Both titles are seconds long, so
    // neither could be the film; both are counted.
    assert_eq!(
        listed.hold_reason,
        Some(crate::error_reasons::disc::DiscImportReason::NavigationIncomplete.into())
    );
    assert_eq!(listed.automatic_title_id, None);
    assert_eq!(listed.title_count, 2);
    assert!(listed.titles.is_empty());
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

/// A disc whose episodes are playlists of their own, with a play-all
/// playlist that plays all three one after another and a playlist that
/// plays the first episode again.
fn per_episode_disc() -> DiscMetadata {
    let episode = |id: &str, clip: &str| title(id, 1400.0, clip);
    let mut play_all = title("00800", 3.0 * 1400.0, "00011");
    play_all.segments = ["00011", "00012", "00013"]
        .iter()
        .map(|clip| DiscSegment {
            path: format!("BDMV/STREAM/{clip}.M2TS"),
            out_seconds: 1400.0,
            angle: 1,
            ..Default::default()
        })
        .collect();
    play_all.play_items = vec![play_all.play_items[0].clone(); 3];
    DiscMetadata {
        disc_type: "bluray".into(),
        titles: vec![
            play_all,
            episode("00801", "00011"),
            episode("00802", "00012"),
            episode("00803", "00013"),
            episode("00901", "00011"),
        ],
        ..Default::default()
    }
}

#[test]
fn a_play_all_over_per_episode_playlists_is_marked_and_a_duplicate_is_not() {
    let disc = per_episode_disc();
    let listed = list_series_titles(
        &disc,
        episode_floor_seconds(&[]),
        None,
        &MenuPlayAlls::default(),
    );
    let play_alls: Vec<&str> = listed
        .titles
        .iter()
        .filter(|title| title.play_all)
        .map(|title| title.id.as_str())
        .collect();
    // Two titles that play the same are duplicates of each other, never a
    // play-all.
    assert_eq!(play_alls, ["00800"]);
    // Asked for by id, the play-all is still marked.
    let ids = ["00800".to_string()];
    let named = list_series_titles(
        &disc,
        episode_floor_seconds(&[]),
        Some(&ids),
        &MenuPlayAlls::default(),
    );
    assert!(named.titles[0].play_all);
}

#[test]
fn a_film_disc_list_marks_no_play_all() {
    for disc in [series_disc(), per_episode_disc()] {
        let listed = list_titles(
            &disc,
            &DiscEvidence {
                runtime_seconds: None,
                lookup: None,
            },
        );
        assert!(!listed.titles.is_empty());
        assert!(listed.titles.iter().all(|title| !title.play_all));
    }
}

/// A title that plays `parts` one after another: each a clip with the
/// seconds it starts and ends at.
fn playing(id: &str, parts: &[(&str, f64, f64)]) -> DiscTitle {
    let seconds = parts.iter().map(|(_, from, to)| to - from).sum();
    let mut title = title(id, seconds, parts[0].0);
    title.segments = parts
        .iter()
        .map(|(clip, from, to)| DiscSegment {
            path: format!("BDMV/STREAM/{clip}.M2TS"),
            in_seconds: *from,
            out_seconds: *to,
            angle: 1,
            ..Default::default()
        })
        .collect();
    title.play_items = vec![title.play_items[0].clone(); parts.len()];
    title
}

/// The titles of `titles` a series list marks: play-alls, then those that
/// may be.
fn marked(titles: Vec<DiscTitle>) -> (Vec<String>, Vec<String>) {
    marked_with(titles, &[])
}

/// The same with a menu that plays each of `together` as a play-all.
fn marked_with(titles: Vec<DiscTitle>, together: &[&[&str]]) -> (Vec<String>, Vec<String>) {
    let menu = MenuPlayAlls(
        together
            .iter()
            .map(|titles| titles.iter().map(|id| (*id).to_owned()).collect())
            .collect(),
    );
    let disc = DiscMetadata {
        disc_type: "bluray".into(),
        titles,
        ..Default::default()
    };
    let listed = list_series_titles(&disc, 300.0, None, &menu);
    let ids = |marked: fn(&DiscFolderTitle) -> bool| {
        listed
            .titles
            .iter()
            .filter(|title| marked(title))
            .map(|title| title.id.clone())
            .collect()
    };
    (
        ids(|title| title.play_all),
        ids(|title| title.possible_play_all),
    )
}

fn none() -> Vec<String> {
    Vec::new()
}

/// A playlist of six items and no playlist per episode: the playlist is the
/// play-all, and its six items are what is offered.
#[test]
fn a_playlist_of_six_listed_items_is_a_play_all() {
    let clips = ["00011", "00012", "00013", "00014", "00015", "00016"];
    let all: Vec<(&str, f64, f64)> = clips.iter().map(|clip| (*clip, 0.0, 1400.0)).collect();
    let mut titles = vec![playing("00001", &all)];
    for (item, part) in all.iter().enumerate() {
        let mut title = playing(&format!("00001.{}", item + 1), &[*part]);
        title.part_of = Some(scryer_media_types::DiscTitlePart {
            title_id: "00001".into(),
            item: item as u32,
        });
        titles.push(title);
    }
    assert_eq!(marked(titles), (vec!["00001".to_string()], none()));
}

/// One long episode also listed in two halves, by the disc or by its
/// reader, cannot be told from a play-all of two episodes: it is said to be
/// possible and stays offered.
#[test]
fn a_long_episode_also_listed_in_two_halves_is_only_a_possible_play_all() {
    let halves = [("00011", 0.0, 1400.0), ("00012", 0.0, 1400.0)];
    let possible = (none(), vec!["00800".to_string()]);
    assert_eq!(
        marked(vec![
            playing("00800", &halves),
            playing("00801", &halves[..1]),
            playing("00802", &halves[1..]),
        ]),
        possible
    );
    let mut parts = vec![playing("00800", &halves)];
    for item in 0..2_usize {
        let mut part = playing(&format!("00800.{}", item + 1), &halves[item..=item]);
        part.part_of = Some(scryer_media_types::DiscTitlePart {
            title_id: "00800".into(),
            item: item as u32,
        });
        parts.push(part);
    }
    assert_eq!(marked(parts), possible);
    // The halves can be stretches of one clip, too.
    assert_eq!(
        marked(vec![
            playing("00800", &[("00011", 0.0, 2800.0)]),
            playing("00801", &[("00011", 0.0, 1400.0)]),
            playing("00802", &[("00011", 1400.02, 2800.0)]),
        ]),
        possible
    );
}

/// A menu that plays the two together and each alone settles it, for the
/// title that plays just those and no other.
#[test]
fn a_menus_play_all_of_two_titles_is_sure() {
    let (one, two, three) = (
        ("00011", 0.0, 1400.0),
        ("00012", 0.0, 1400.0),
        ("00013", 0.0, 1400.0),
    );
    let titles = || {
        vec![
            playing("00801", &[one]),
            playing("00802", &[two]),
            playing("00803", &[three]),
            playing("00804", &[one, two]),
            playing("00805", &[two, three]),
        ]
    };
    let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        marked_with(titles(), &[&["00801", "00802"]]),
        (ids(&["00804"]), ids(&["00805"]))
    );
    // In another order, or with a title the list does not offer.
    for other in [&["00802", "00801"], &["00801", "00899"]] {
        assert_eq!(
            marked_with(titles(), &[other]),
            (none(), ids(&["00804", "00805"]))
        );
    }
}

/// A title that holds others but plays much more, or plays them over each
/// other or in another order, is an episode of its own.
#[test]
fn a_title_the_others_do_not_account_for_is_no_play_all() {
    // Two recap playlists cut from a long episode.
    assert_eq!(
        marked(vec![
            playing("00800", &[("00011", 0.0, 3600.0)]),
            playing("00801", &[("00011", 0.0, 400.0)]),
            playing("00802", &[("00011", 2000.0, 2400.0)]),
            playing("00803", &[("00011", 3000.0, 3400.0)]),
        ]),
        (none(), none())
    );
    // Three cuts of one episode that overlap.
    assert_eq!(
        marked(vec![
            playing("00800", &[("00011", 0.0, 3000.0)]),
            playing("00801", &[("00011", 0.0, 2000.0)]),
            playing("00802", &[("00011", 500.0, 2500.0)]),
            playing("00803", &[("00011", 1000.0, 3000.0)]),
        ]),
        (none(), none())
    );
    // The clips of one title, played the other way round by another.
    let (one, two, three) = (
        ("00011", 0.0, 1400.0),
        ("00012", 0.0, 1400.0),
        ("00013", 0.0, 1400.0),
    );
    assert_eq!(
        marked(vec![
            playing("00800", &[one, two, three]),
            playing("00801", &[two, one]),
        ]),
        (none(), none())
    );
}

/// A play-all with a logo between its episodes, on a disc that also lists
/// an episode twice and two of them together, is still one.
#[test]
fn a_play_all_with_a_logo_and_duplicate_episodes_is_marked() {
    let (one, two, three) = (
        ("00011", 0.0, 1400.0),
        ("00012", 0.0, 1400.0),
        ("00013", 0.0, 1400.0),
    );
    assert_eq!(
        marked(vec![
            playing("00800", &[one, ("00099", 0.0, 10.0), two, three]),
            playing("00801", &[one]),
            playing("00802", &[two]),
            playing("00803", &[three]),
            playing("00901", &[one]),
            playing("00902", &[two, three]),
        ]),
        (vec!["00800".to_string()], vec!["00902".to_string()])
    );
}

/// Thousands of playlists of the same clips end the search; it marks
/// nothing it did not find.
#[test]
fn a_disc_of_countless_like_playlists_is_searched_only_so_far() {
    let titles: Vec<DiscTitle> = (0..3000)
        .map(|at| {
            playing(
                &format!("{at:05}"),
                &[("00011", 0.0, 1400.0 + f64::from(at))],
            )
        })
        .collect();
    assert_eq!(marked(titles), (none(), none()));
}

#[test]
fn a_dvd_title_lists_the_tracks_its_title_set_names() {
    use crate::media::disc_pieces::tests::{dvd, six_episodes};
    let mut title = six_episodes();
    let audio: Vec<usize> = (0..title.streams.len())
        .filter(|at| title.streams[*at].kind == StreamKind::Audio)
        .collect();
    title.streams[audio[0]].channels = Some(6);
    title.streams[audio[1]].channels = Some(2);
    title.streams[audio[1]].codec = Some("dts".into());
    title.streams[audio[1]].metadata.id = Some("bd89".into());
    let disc = dvd(vec![title]);
    let listed = list_series_titles(&disc, 600.0, None, &MenuPlayAlls::default());
    let [title] = listed.titles.as_slice() else {
        panic!("one title");
    };
    assert_eq!(
        title
            .audio
            .iter()
            .map(|track| (
                track.language.as_deref(),
                track.codec,
                track.channels,
                track.layout
            ))
            .collect::<Vec<_>>(),
        [
            (
                Some("eng"),
                DiscAudioCodec::Ac3,
                Some(6),
                Some(DiscAudioLayout::MultiChannel)
            ),
            (
                Some("jpn"),
                DiscAudioCodec::Dts,
                Some(2),
                Some(DiscAudioLayout::Stereo)
            ),
        ]
    );
    assert_eq!(
        title
            .subtitles
            .iter()
            .map(|track| track.language.as_deref())
            .collect::<Vec<_>>(),
        [Some("eng")]
    );
}
