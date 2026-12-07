//! Placing a verified transcode: the original stays unless the operator chose
//! delete, a removed original goes the way any replaced file goes, and no
//! failure touches the original or an unrelated file.

use super::*;
use crate::transcode_profiles::{QualityProfileTranscoding, TranscodeOriginal};
use crate::transcoding::jobs::refusal as job_refusal;
use crate::transcoding::jobs::{PlacedTranscode, PlacementFailure, PlacementRequest};

const ORIGINAL_NAME: &str = "synthetic.placement.original.1080p.mp4";
const ORIGINAL_BYTES: u64 = 300 * 1024 * 1024;
const OUTPUT_BYTES: u64 = 120 * 1024 * 1024;

struct Placement {
    fixture: DispositionFixture,
    original_id: String,
    original: PathBuf,
    original_digest: blake3::Hash,
    neighbour: PathBuf,
    request: PlacementRequest,
    _scratch: tempfile::TempDir,
}

/// A movie with one original on disk and in its row, an unrelated file
/// beside it, and a smaller joined output in a scratch folder. `original`
/// is the quality profile's keep or delete choice; `None` names no transcode
/// profile on the quality profile.
async fn scenario(name: &str, original: Option<TranscodeOriginal>) -> Placement {
    scenario_with(name, original, ORIGINAL_NAME).await
}

async fn scenario_with(
    name: &str,
    original: Option<TranscodeOriginal>,
    original_name: &str,
) -> Placement {
    let fixture = disposition_fixture(name, &format!("{name}.2026.1080p.WEB-DL-GRP")).await;
    let original_id = seed_primary_movie_file(&fixture, original_name, "1080p").await;
    let original_path = fixture.title_folder.join(original_name);
    let neighbour = fixture.title_folder.join("unrelated.neighbour.txt");
    std::fs::write(&neighbour, b"unrelated neighbour").expect("write neighbour");

    let scratch = tempfile::tempdir().expect("scratch tempdir");
    let output = scratch.path().join("r1-joined.mkv");
    std::fs::File::create(&output)
        .expect("create joined output")
        .set_len(OUTPUT_BYTES)
        .expect("size joined output");
    stamp_fixture_identity(&output, "synthetic joined output");

    let profile = fixture
        .app
        .create_transcode_profile(
            &fixture.user,
            crate::transcode_profiles::tests::simple_draft("Synthetic Archive"),
        )
        .await
        .expect("transcode profile");
    if let Some(original) = original {
        let quality_profile = fixture
            .app
            .resolve_quality_profile_for_kept_file(
                &fixture.title,
                &scryer_domain::ProfileSlot::main(),
            )
            .await
            .expect("quality profile");
        fixture
            .app
            .services
            .config
            .transcode_profiles
            .set_quality_profile_transcoding(QualityProfileTranscoding {
                quality_profile_id: quality_profile.id,
                transcode_profile_id: profile.id.clone(),
                original,
            })
            .await
            .expect("transcode choice");
    }

    let request = PlacementRequest {
        job_id: format!("placement-{}", name.replace(' ', "-")),
        media_file_id: original_id.clone(),
        title_id: fixture.title.id.clone(),
        episode_id: None,
        profile_id: profile.id,
        profile_revision: profile.revision,
        executor: "remote_worker".to_string(),
        source_path: original_path.to_string_lossy().into_owned(),
        source_size: ORIGINAL_BYTES,
        output_path: Some(output.to_string_lossy().into_owned()),
        output_size: Some(OUTPUT_BYTES),
        output_blake3: Some(digest(&output).to_hex().to_string()),
        shrinks: true,
        started_at: None,
        original: None,
    };
    let original_digest = digest(&original_path);
    Placement {
        fixture,
        original_id,
        original: original_path,
        original_digest,
        neighbour,
        request,
        _scratch: scratch,
    }
}

fn digest(path: &Path) -> blake3::Hash {
    blake3::hash(&std::fs::read(path).expect("read file"))
}

/// Every file row of the title, primary or additional.
async fn movie_files(fixture: &DispositionFixture) -> Vec<crate::TitleMediaFile> {
    fixture
        .app
        .services
        .library
        .media_files
        .list_media_files_for_title(&fixture.title.id)
        .await
        .expect("list media files")
}

async fn place(placement: &Placement) -> Result<PlacedTranscode, PlacementFailure> {
    crate::transcoding::jobs::place_transcode_output(&placement.fixture.app, &placement.request)
        .await
}

/// The original is on disk with the bytes it had, its row is still the
/// title's, and the unrelated file is as it was.
async fn assert_original_kept(placement: &Placement) {
    assert_eq!(digest(&placement.original), placement.original_digest);
    assert!(
        primary_movie_files(&placement.fixture)
            .await
            .iter()
            .any(|file| file.id == placement.original_id),
        "the original's row stays"
    );
    assert_eq!(
        std::fs::read(&placement.neighbour).expect("neighbour kept"),
        b"unrelated neighbour"
    );
    assert_no_recycle_bin_beside(&placement.original);
}

/// After a failure, the title has its original and nothing else.
async fn assert_nothing_placed(placement: &Placement) {
    assert_original_kept(placement).await;
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(primaries.len(), 1, "{primaries:?}");
    let mut names: Vec<_> = std::fs::read_dir(&placement.fixture.title_folder)
        .expect("read title folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            std::ffi::OsString::from(ORIGINAL_NAME),
            std::ffi::OsString::from("unrelated.neighbour.txt"),
        ]
    );
}

/// A job queued by a lifecycle rule carries the rule's own choice. With
/// no choice on the quality profile, the rule's replace removes the original.
#[cfg(unix)]
#[tokio::test]
async fn a_job_that_carries_replace_removes_its_original_without_a_profile_choice() {
    let mut placement = scenario("Synthetic Rule Replace Film", None).await;
    placement.request.original = Some(TranscodeOriginal::Delete);
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(placed.original_removed);
    assert!(!placement.original.exists(), "the original left its place");
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(
        primaries.iter().map(|file| &file.id).collect::<Vec<_>>(),
        vec![&placed.media_file_id],
        "{primaries:?}"
    );
    assert_eq!(
        std::fs::read(&placement.neighbour).expect("neighbour kept"),
        b"unrelated neighbour"
    );
}

/// The job's own keep holds even where the quality profile says delete.
#[cfg(unix)]
#[tokio::test]
async fn a_job_that_carries_keep_keeps_its_original_whatever_the_profile_says() {
    let mut placement = scenario("Synthetic Rule Keep Film", Some(TranscodeOriginal::Delete)).await;
    placement.request.original = Some(TranscodeOriginal::Keep);
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_with_keep_is_placed_beside_its_original() {
    let placement = scenario("Synthetic Keep Film", Some(TranscodeOriginal::Keep)).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
    // Only the operator promotes a file: the original stays the one primary
    // file and the kept transcode is an additional file.
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(
        primaries.iter().map(|file| &file.id).collect::<Vec<_>>(),
        vec![&placement.original_id],
        "{primaries:?}"
    );
    let files = movie_files(&placement.fixture).await;
    let transcode = files
        .iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("the transcode's row");
    assert_eq!(transcode.role, crate::MediaFileRole::Additional);
    let path = PathBuf::from(&transcode.file_path);
    assert!(path.is_file(), "the transcode is in the library");
    assert_eq!(
        path.parent(),
        placement.original.parent(),
        "beside its original"
    );
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.ends_with(".enc.mkv"), "{name}");
    assert!(
        crate::library::rename::is_kept_transcode(transcode),
        "recorded as kept beside its original"
    );

    // A later rename, by the template, keeps the mark.
    let renamed = placement
        .fixture
        .app
        .rename_file_moved_to_quality_profile(
            &placement.fixture.user,
            &placement.fixture.title,
            &placed.media_file_id,
        )
        .await
        .expect("rename");
    if let crate::library::rename::ReassignedFileRename::Placed { file_path, .. } = renamed {
        assert!(file_path.ends_with(".enc.mkv"), "{file_path}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn with_the_renamer_off_a_kept_transcode_takes_its_originals_stem_and_the_mark() {
    let placement = scenario("Synthetic Plain Keep", Some(TranscodeOriginal::Keep)).await;
    placement
        .fixture
        .app
        .update_media_settings(
            &placement.fixture.user,
            MediaFacet::Movie,
            UpdateMediaSettings {
                rename_enabled: Some(false),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect("renamer off");
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    let transcode = movie_files(&placement.fixture)
        .await
        .into_iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("the transcode's row");
    assert_eq!(transcode.role, crate::MediaFileRole::Additional);
    assert_eq!(
        PathBuf::from(&transcode.file_path),
        placement
            .fixture
            .title_folder
            .join("synthetic.placement.original.1080p.enc.mkv")
    );
    assert_original_kept(&placement).await;
}

#[cfg(unix)]
#[tokio::test]
async fn a_matroska_original_is_replaced_under_its_own_name() {
    let original_name = "synthetic.placement.matroska.1080p.mkv";
    let placement = scenario_with(
        "Synthetic Matroska Film",
        Some(TranscodeOriginal::Delete),
        original_name,
    )
    .await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(placed.original_removed);
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(primaries.len(), 1, "{primaries:?}");
    assert_eq!(primaries[0].id, placed.media_file_id);
    assert_eq!(PathBuf::from(&primaries[0].file_path), placement.original);
    assert_ne!(
        digest(&placement.original),
        placement.original_digest,
        "the transcode is at the original's name"
    );
    let bin = recycle_bin_beside(&placement.original).expect("a recycle bin");
    let recycled: Vec<PathBuf> = std::fs::read_dir(&bin)
        .expect("read bin")
        .map(|entry| entry.expect("bin entry").path().join(original_name))
        .filter(|path| path.is_file())
        .collect();
    assert_eq!(recycled.len(), 1, "{recycled:?}");
    assert_eq!(digest(&recycled[0]), placement.original_digest);
    let mut names: Vec<_> = std::fs::read_dir(&placement.fixture.title_folder)
        .expect("read title folder")
        .map(|entry| entry.expect("entry").file_name())
        .filter(|name| !name.to_string_lossy().starts_with('.'))
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            std::ffi::OsString::from(original_name),
            std::ffi::OsString::from("unrelated.neighbour.txt"),
        ],
        "no temporary name is left behind"
    );

    // Run again as after a crash before the job was stored as placed.
    let again = place(&placement).await.expect("the re-run finishes");
    assert_eq!(again.media_file_id, placed.media_file_id);
    assert!(again.original_removed);
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_its_quality_profile_does_not_name_keeps_its_original() {
    let placement = scenario("Synthetic Unnamed Film", None).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_with_delete_replaces_its_original_through_the_recycle_bin() {
    let placement = scenario("Synthetic Delete Film", Some(TranscodeOriginal::Delete)).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(placed.original_removed);
    assert!(
        std::fs::symlink_metadata(&placement.original).is_err(),
        "the original leaves the library"
    );
    let bin = recycle_bin_beside(&placement.original).expect("a recycle bin");
    let recycled: Vec<PathBuf> = std::fs::read_dir(&bin)
        .expect("read bin")
        .map(|entry| entry.expect("bin entry").path().join(ORIGINAL_NAME))
        .filter(|path| path.is_file())
        .collect();
    assert_eq!(recycled.len(), 1, "{recycled:?}");
    assert_eq!(digest(&recycled[0]), placement.original_digest);
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(primaries.len(), 1, "{primaries:?}");
    assert_eq!(primaries[0].id, placed.media_file_id);
    assert!(
        placement
            .fixture
            .title_folder
            .join("synthetic.placement.original.1080p.mkv")
            .is_file()
    );
    assert_eq!(
        std::fs::read(&placement.neighbour).expect("neighbour kept"),
        b"unrelated neighbour"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_that_replaces_an_additional_file_stays_additional() {
    let placement = scenario("Synthetic Second Film", Some(TranscodeOriginal::Delete)).await;
    let main_id = seed_primary_movie_file(
        &placement.fixture,
        "synthetic.placement.main.2160p.mkv",
        "2160p",
    )
    .await;
    placement
        .fixture
        .app
        .services
        .library
        .media_files
        .set_media_file_roles_for_title(
            &placement.fixture.title.id,
            &main_id,
            std::slice::from_ref(&placement.original_id),
        )
        .await
        .expect("the original is an additional file");
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(placed.original_removed);
    let files = movie_files(&placement.fixture).await;
    let transcode = files
        .iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("the transcode's row");
    assert_eq!(transcode.role, crate::MediaFileRole::Additional);
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(
        primaries.iter().map(|file| &file.id).collect::<Vec<_>>(),
        vec![&main_id],
        "{primaries:?}"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn no_placement_failure_touches_the_original_even_with_delete_chosen() {
    let delete = Some(TranscodeOriginal::Delete);

    // A joined file with no recorded size.
    let mut placement = scenario("Synthetic Unsized Film", delete).await;
    placement.request.output_size = None;
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::PLACEMENT_FAILED);
    assert_nothing_placed(&placement).await;

    // Not smaller than its original.
    let mut placement = scenario("Synthetic Larger Film", delete).await;
    placement.request.output_size = Some(ORIGINAL_BYTES);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::NOT_WORTH_ENCODING);
    assert_nothing_placed(&placement).await;

    // The original's row changed size after the job was queued.
    let mut placement = scenario("Synthetic Changed Film", delete).await;
    placement.request.source_size = ORIGINAL_BYTES - 1;
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::SOURCE_CHANGED);
    assert_nothing_placed(&placement).await;

    // The original is no longer at the path the job read.
    let mut placement = scenario("Synthetic Moved Film", delete).await;
    placement.request.source_path = placement
        .fixture
        .title_folder
        .join("synthetic.elsewhere.mp4")
        .to_string_lossy()
        .into_owned();
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::SOURCE_MOVED);
    assert_nothing_placed(&placement).await;

    // The output cannot be analysed.
    let placement = scenario("Synthetic Unread Film", delete).await;
    let _probe = crate::post_download_gate::probe_override::install(
        crate::post_download_gate::ImportedFileAcceptance {
            analysis: None,
            scan_error: None,
            rule_file_doc: None,
            audio_language_warning: None,
            container_truncation: None,
        },
    );
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::OUTPUT_REJECTED);
    assert_nothing_placed(&placement).await;
    drop(_probe);

    // The output has no picture.
    let placement = scenario("Synthetic Blind Film", delete).await;
    let mut acceptance = probe_agreement(1920, 1080);
    acceptance.analysis.as_mut().expect("analysis").video_codec = None;
    let _probe = crate::post_download_gate::probe_override::install(acceptance);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::OUTPUT_REJECTED);
    assert_nothing_placed(&placement).await;
    drop(_probe);

    // The joined file is gone from scratch before the copy.
    let placement = scenario("Synthetic Vanished Film", delete).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);
    std::fs::remove_file(placement.request.output_path.as_deref().expect("output"))
        .expect("remove joined output");
    let failure = place(&placement).await.expect_err("kept out");
    assert_ne!(failure.code, "", "{failure:?}");
    assert_nothing_placed(&placement).await;
}

#[cfg(unix)]
#[tokio::test]
async fn only_a_transcode_that_reencodes_video_is_refused_for_its_size() {
    let delete = Some(TranscodeOriginal::Keep);

    // Adding or converting audio makes the file larger by design.
    let mut placement = scenario("Synthetic Audio Film", delete).await;
    placement.request.shrinks = false;
    placement.request.output_size = Some(ORIGINAL_BYTES + 1);
    let output = PathBuf::from(placement.request.output_path.clone().expect("output"));
    std::fs::File::options()
        .write(true)
        .open(&output)
        .expect("open output")
        .set_len(ORIGINAL_BYTES + 1)
        .expect("grow output");
    stamp_fixture_identity(&output, "synthetic larger audio output");
    placement.request.output_blake3 = Some(digest(&output).to_hex().to_string());
    let _probe = probe_agrees_with_the_name(1920, 1080);
    let placed = place(&placement)
        .await
        .expect("an audio transcode is placed");
    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
    drop(_probe);

    // A video re-encode exists to save space.
    let mut placement = scenario("Synthetic Video Film", delete).await;
    placement.request.output_size = Some(ORIGINAL_BYTES + 1);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(failure.code, job_refusal::NOT_WORTH_ENCODING);
    assert_nothing_placed(&placement).await;
}

async fn episode_links_of(placement: &Placement, file_id: &str) -> Vec<String> {
    let mut links: Vec<String> = placement
        .fixture
        .app
        .services
        .library
        .media_files
        .list_media_files_for_title(&placement.fixture.title.id)
        .await
        .expect("list files")
        .into_iter()
        .filter(|row| row.id == file_id)
        .filter_map(|row| row.episode_id)
        .collect();
    links.sort();
    links.dedup();
    links
}

#[cfg(unix)]
#[tokio::test]
async fn a_two_episode_original_hands_both_links_to_its_transcode() {
    for (name, choice) in [
        ("Synthetic Double Keep", TranscodeOriginal::Keep),
        ("Synthetic Double Delete", TranscodeOriginal::Delete),
    ] {
        let mut placement = scenario(name, Some(choice)).await;
        let media_files = &placement.fixture.app.services.library.media_files;
        for episode in ["synthetic-episode-1", "synthetic-episode-2"] {
            media_files
                .link_file_to_episode(&placement.original_id, episode)
                .await
                .expect("link episode");
        }
        placement.request.episode_id = Some("synthetic-episode-1".to_string());
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let placed = place(&placement).await.expect("placed");

        assert_eq!(
            episode_links_of(&placement, &placed.media_file_id).await,
            vec!["synthetic-episode-1", "synthetic-episode-2"],
            "{name}"
        );
        if choice == TranscodeOriginal::Keep {
            assert_eq!(
                episode_links_of(&placement, &placement.original_id).await,
                vec!["synthetic-episode-1", "synthetic-episode-2"],
                "the kept original keeps its links"
            );
        }
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_placement_run_again_after_a_crash_finishes_without_a_second_copy() {
    for (name, choice) in [
        ("Synthetic Rerun Keep", TranscodeOriginal::Keep),
        ("Synthetic Rerun Delete", TranscodeOriginal::Delete),
    ] {
        let placement = scenario(name, Some(choice)).await;
        let _probe = probe_agrees_with_the_name(1920, 1080);
        let first = place(&placement).await.expect("first run");
        let files_after_first = std::fs::read_dir(&placement.fixture.title_folder)
            .expect("read folder")
            .count();

        // The job was never stored as placed: the same request runs again.
        let second = place(&placement).await.expect("the re-run finishes");

        assert_eq!(second.media_file_id, first.media_file_id, "{name}");
        assert_eq!(second.original_removed, first.original_removed, "{name}");
        assert_eq!(
            std::fs::read_dir(&placement.fixture.title_folder)
                .expect("read folder")
                .count(),
            files_after_first,
            "no second copy: {name}"
        );
        // One primary either way: the kept original, or the transcode that
        // replaced it.
        let primaries = primary_movie_files(&placement.fixture).await;
        let expected_primary = if choice == TranscodeOriginal::Keep {
            &placement.original_id
        } else {
            &first.media_file_id
        };
        assert_eq!(
            primaries.iter().map(|file| &file.id).collect::<Vec<_>>(),
            vec![expected_primary],
            "{name}: {primaries:?}"
        );
        assert_eq!(
            std::fs::read(&placement.neighbour).expect("neighbour kept"),
            b"unrelated neighbour"
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_destination_another_file_holds_is_never_overwritten() {
    for (name, choice) in [
        ("Synthetic Taken Keep", TranscodeOriginal::Keep),
        ("Synthetic Taken Delete", TranscodeOriginal::Delete),
    ] {
        let placement = scenario(name, Some(choice)).await;
        let replaces = choice == TranscodeOriginal::Delete;
        let dest = crate::transcoding::jobs::transcode_destination(&placement.original, replaces);
        std::fs::write(&dest, b"another file").expect("occupy the destination");
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let failure = place(&placement).await.expect_err("kept out");

        assert_eq!(failure.code, job_refusal::DESTINATION_TAKEN, "{name}");
        assert_eq!(std::fs::read(&dest).expect("still there"), b"another file");
        assert_original_kept(&placement).await;
        assert_eq!(primary_movie_files(&placement.fixture).await.len(), 1);
    }
}
