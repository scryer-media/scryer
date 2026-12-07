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
/// is the quality profile's keep or delete choice; `None` is a choice saved
/// before one was required.
async fn scenario(name: &str, original: Option<Option<TranscodeOriginal>>) -> Placement {
    let fixture = disposition_fixture(name, &format!("{name}.2026.1080p.WEB-DL-GRP")).await;
    let original_id = seed_primary_movie_file(&fixture, ORIGINAL_NAME, "1080p").await;
    let original_path = fixture.title_folder.join(ORIGINAL_NAME);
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
        started_at: None,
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

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_with_keep_is_placed_beside_its_original() {
    let placement = scenario("Synthetic Keep Film", Some(Some(TranscodeOriginal::Keep))).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
    let transcode = placement
        .fixture
        .title_folder
        .join("synthetic.placement.original.1080p.transcode.mkv");
    assert!(transcode.is_file(), "the transcode is in the library");
    let primaries = primary_movie_files(&placement.fixture).await;
    assert_eq!(primaries.len(), 2, "{primaries:?}");
    assert!(primaries.iter().any(|file| file.id == placed.media_file_id));
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_without_a_choice_keeps_its_original() {
    for (name, choice) in [
        ("Synthetic Unchosen Film", Some(None)),
        ("Synthetic Unnamed Film", None),
    ] {
        let placement = scenario(name, choice).await;
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let placed = place(&placement).await.expect("placed");

        assert!(!placed.original_removed, "{name}");
        assert_original_kept(&placement).await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_transcode_with_delete_replaces_its_original_through_the_recycle_bin() {
    let placement = scenario(
        "Synthetic Delete Film",
        Some(Some(TranscodeOriginal::Delete)),
    )
    .await;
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
async fn no_placement_failure_touches_the_original_even_with_delete_chosen() {
    let delete = Some(Some(TranscodeOriginal::Delete));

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
