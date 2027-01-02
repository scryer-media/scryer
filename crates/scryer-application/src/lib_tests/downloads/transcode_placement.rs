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
        run: 1,
        source_path: original_path.to_string_lossy().into_owned(),
        source_size: ORIGINAL_BYTES,
        output_path: Some(output.to_string_lossy().into_owned()),
        output_size: Some(OUTPUT_BYTES),
        output_blake3: Some(digest(&output).to_hex().to_string()),
        shrinks: true,
        dolby_vision_profile: None,
        started_at: None,
        original: None,
        quality_profile_id: None,
        expert_video: false,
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

/// Hold a running job for the placement's request at `run`, with the record
/// of that run: a worker's run that has not reported what it ran.
async fn hold_job_with_record(placement: &Placement, run: u32) {
    let job = job_for(placement, run);
    let jobs = &placement.fixture.app.services.config.transcode_jobs;
    assert!(jobs.insert_if_none_open(&job).await.expect("job held"));
    let pass = crate::transcoding::jobs::plan::TranscodePass {
        resume: None,
        opus: Default::default(),
        remux: None,
        title: None,
        source_format: crate::transcoding::jobs::plan::PlannedSourceFormat::Matroska,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: Default::default(),
        threads: None,
        audio_arguments: Vec::new(),
        length_us: None,
    };
    let mut record = crate::transcoding::record::TranscodeRecord::planned(&job.plan);
    record.run = run;
    record.input = Some(crate::transcoding::record::EncoderInput::awaiting_report(
        &pass,
    ));
    jobs.update(&job, Some(&record)).await.expect("record");
}

/// A running job for the placement's request at `run`.
fn job_for(placement: &Placement, run: u32) -> crate::transcoding::jobs::TranscodeJob {
    use crate::transcoding::jobs::{TranscodeExecutorKind, TranscodeJob, TranscodeJobState};
    let stored = format!(
        r#"{{"profile":{},"source_format":"matroska","video":null,"tracks":[],"attachments":0}}"#,
        serde_json::to_string(&crate::transcoding::jobs::plan::tests_snapshot()).unwrap()
    );
    let plan: crate::transcoding::jobs::TranscodePlan =
        serde_json::from_str(&stored).expect("plan");
    let request = &placement.request;
    let now = Utc::now();
    TranscodeJob {
        id: request.job_id.clone(),
        subject: crate::transcoding::jobs::TranscodeSubject::media_file(
            request.media_file_id.clone(),
        ),
        title_id: request.title_id.clone(),
        facet: None,
        episode_id: None,
        profile_id: request.profile_id.clone(),
        profile_revision: request.profile_revision,
        executor: TranscodeExecutorKind::RemoteWorker,
        state: TranscodeJobState::Running,
        worker_id: None,
        run,
        failed_runs: 0,
        confirmed_segments: 0,
        plan,
        ledger: Default::default(),
        disc: None,
        optical: None,
        source_path: request.source_path.clone(),
        source_size: request.source_size,
        output_path: None,
        output_size: None,
        output_blake3: None,
        reason: None,
        reason_facts: Vec::new(),
        detail: None,
        failure: None,
        job_run_id: None,
        queued_by: None,
        queued_at: now,
        started_at: None,
        updated_at: now,
        finished_at: None,
        original: None,
        started_by: crate::JobTriggerSource::Manual,
        started_by_ref_id: None,
        placement_settle: false,
    }
}

async fn placed_record(
    placement: &Placement,
    media_file_id: &str,
) -> Option<crate::transcoding::record::TranscodeRecord> {
    placement
        .fixture
        .app
        .services
        .library
        .media_files
        .media_file_transcode_record(media_file_id)
        .await
        .expect("record read")
}

/// The placed file keeps the record of the run that made it, and never the
/// record of another run. A worker that never reported what it ran is
/// marked so in the kept copy, since its run is over.
#[cfg(unix)]
#[tokio::test]
async fn a_placed_transcode_keeps_only_the_record_of_its_own_run() {
    for (record_run, placed_run, kept) in [(1, 1, true), (1, 2, false)] {
        let mut placement = scenario(
            &format!("Synthetic Record Run {placed_run}"),
            Some(TranscodeOriginal::Keep),
        )
        .await;
        hold_job_with_record(&placement, record_run).await;
        placement.request.run = placed_run;
        let _probe = probe_agrees_with_the_name(1920, 1080);
        let placed = place(&placement).await.expect("placed");
        let record = placed_record(&placement, &placed.media_file_id).await;
        assert_eq!(
            record.as_ref().map(|record| record.run),
            kept.then_some(record_run),
            "record of run {record_run}, placed from run {placed_run}"
        );
        if let Some(record) = record {
            assert_eq!(
                record.input.map(|input| input.origin),
                Some(crate::transcoding::record::ArgumentsOrigin::NotReported)
            );
        }
    }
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
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::PlacementFailed.code()
    );
    assert_nothing_placed(&placement).await;

    // Not smaller than its original.
    let mut placement = scenario("Synthetic Larger Film", delete).await;
    placement.request.output_size = Some(ORIGINAL_BYTES);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::NotWorthEncoding.code()
    );
    assert_nothing_placed(&placement).await;

    // The original's row changed size after the job was queued.
    let mut placement = scenario("Synthetic Changed Film", delete).await;
    placement.request.source_size = ORIGINAL_BYTES - 1;
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::SourceChanged.code()
    );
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
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::SourceMoved.code()
    );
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
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::OutputRejected.code()
    );
    assert_nothing_placed(&placement).await;
    drop(_probe);

    // The output has no picture.
    let placement = scenario("Synthetic Blind Film", delete).await;
    let mut acceptance = probe_agreement(1920, 1080);
    acceptance.analysis.as_mut().expect("analysis").video_codec = None;
    let _probe = crate::post_download_gate::probe_override::install(acceptance);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::OutputRejected.code()
    );
    assert_nothing_placed(&placement).await;
    drop(_probe);

    // The joined file is gone from scratch before the copy.
    let placement = scenario("Synthetic Vanished Film", delete).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);
    std::fs::remove_file(placement.request.output_path.as_deref().expect("output"))
        .expect("remove joined output");
    let failure = place(&placement).await.expect_err("kept out");
    assert!(!failure.code.code().is_empty(), "{failure:?}");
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
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::NotWorthEncoding.code()
    );
    assert_nothing_placed(&placement).await;
}

#[cfg(unix)]
#[tokio::test]
async fn an_encode_that_lost_its_sources_dolby_vision_is_not_placed() {
    let delete = Some(TranscodeOriginal::Delete);

    // The output has no Dolby Vision.
    let mut placement = scenario("Synthetic Vision Film", delete).await;
    placement.request.dolby_vision_profile = Some(10);
    let _probe = probe_agrees_with_the_name(1920, 1080);
    let failure = place(&placement).await.expect_err("kept out");
    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::DolbyVisionLost.code()
    );
    assert_eq!(
        failure.facts,
        vec![RefusalFact::new(
            job_refusal::EXPECTED_DOVI_PROFILE_FACT,
            "10"
        )]
    );
    assert_nothing_placed(&placement).await;
    drop(_probe);

    // The output has profile 10, as the encode said.
    let mut placement = scenario("Synthetic Kept Vision Film", delete).await;
    placement.request.dolby_vision_profile = Some(10);
    let mut acceptance = probe_agreement(1920, 1080);
    acceptance.analysis.as_mut().expect("analysis").dovi_profile = Some(10);
    let _probe = crate::post_download_gate::probe_override::install(acceptance);
    place(&placement).await.expect("placed");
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

/// The transcode takes the original's links as they are when it is placed:
/// an episode unlinked while the job was open is not linked again.
#[cfg(unix)]
#[tokio::test]
async fn an_episode_unlinked_while_the_job_was_open_stays_unlinked() {
    for (name, choice) in [
        ("Synthetic Unlinked Keep", TranscodeOriginal::Keep),
        ("Synthetic Unlinked Delete", TranscodeOriginal::Delete),
    ] {
        let mut placement = scenario(name, Some(choice)).await;
        placement
            .fixture
            .app
            .services
            .library
            .media_files
            .link_file_to_episode(&placement.original_id, "synthetic-episode-2")
            .await
            .expect("link episode");
        // The job was queued for episode 1, which the file no longer serves.
        placement.request.episode_id = Some("synthetic-episode-1".to_string());
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let placed = place(&placement).await.expect("placed");

        assert_eq!(
            episode_links_of(&placement, &placed.media_file_id).await,
            vec!["synthetic-episode-2"],
            "{name}"
        );
    }
}

/// An episode job whose file is linked to no episode any more is refused
/// before anything is placed, and the original is left as it was.
#[cfg(unix)]
#[tokio::test]
async fn an_episode_job_whose_file_lost_every_link_is_not_placed() {
    let mut placement =
        scenario("Synthetic Linkless Delete", Some(TranscodeOriginal::Delete)).await;
    placement.request.episode_id = Some("synthetic-episode-1".to_string());
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let failure = place(&placement).await.expect_err("kept out");

    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::EpisodeUnlinked.code()
    );
    assert_nothing_placed(&placement).await;
    assert!(
        episode_links_of(&placement, &placement.original_id)
            .await
            .is_empty()
    );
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

        assert_eq!(
            failure.code.code(),
            job_refusal::JobReason::DestinationTaken.code(),
            "{name}"
        );
        assert_eq!(std::fs::read(&dest).expect("still there"), b"another file");
        assert_original_kept(&placement).await;
        assert_eq!(primary_movie_files(&placement.fixture).await.len(), 1);
    }
}

/// Store the placement's job as Scryer left it when it died while placing
/// it: joined, digested, and with no clean-stop mark.
async fn hold_job_cut_off_in_placement(placement: &Placement) {
    let mut job = job_for(placement, 1);
    job.state = crate::transcoding::jobs::TranscodeJobState::Assembling;
    job.output_path = placement.request.output_path.clone();
    job.output_size = placement.request.output_size;
    job.output_blake3 = placement.request.output_blake3.clone();
    let jobs = &placement.fixture.app.services.config.transcode_jobs;
    assert!(jobs.insert_if_none_open(&job).await.expect("job held"));
}

/// The next start of the process: a fresh queue over the same stores, with
/// the placement's scratch folder as the transcode scratch.
fn restarted_over(placement: &Placement) -> AppUseCase {
    let mut app = placement.fixture.app.clone();
    app.services.config.transcode_queue = Arc::default();
    app.services.config.transcode_scratch = Some(placement._scratch.path().to_path_buf());
    app
}

/// Start the restarted process's queue, and wait for the placement's job to
/// end.
async fn settled_job(
    app: &AppUseCase,
    placement: &Placement,
) -> crate::transcoding::jobs::TranscodeJob {
    use crate::transcoding::jobs::TranscodeJobState;
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    let jobs = app.services.config.transcode_jobs.clone();
    let id = placement.request.job_id.clone();
    crate::test_wait::wait_for("the cut-off placement to settle", || {
        let jobs = jobs.clone();
        let id = id.clone();
        async move {
            jobs.get(&id)
                .await
                .expect("job read")
                .filter(|job| job.state != TranscodeJobState::Assembling)
        }
    })
    .await
}

fn job_fact<'a>(job: &'a crate::transcoding::jobs::TranscodeJob, key: &str) -> Option<&'a str> {
    job.reason_facts
        .iter()
        .find(|fact| fact.key == key)
        .and_then(|fact| match &fact.value {
            crate::RefusalFactValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

/// Scryer died after an earlier run placed the transcode and before the job
/// was stored as placed: the next start finds the file in the library and
/// ends the job placed, with no second copy and without reading the file as
/// media again.
#[cfg(unix)]
#[tokio::test]
async fn a_placement_cut_off_by_a_crash_after_the_file_landed_ends_placed() {
    use crate::transcoding::jobs::TranscodeJobState;
    for (name, choice) in [
        ("Synthetic Landed Keep", TranscodeOriginal::Keep),
        ("Synthetic Landed Delete", TranscodeOriginal::Delete),
    ] {
        let placement = scenario(name, Some(choice)).await;
        let placed = {
            let _probe = probe_agrees_with_the_name(1920, 1080);
            place(&placement).await.expect("the earlier run placed it")
        };
        let folder_after = std::fs::read_dir(&placement.fixture.title_folder)
            .expect("read folder")
            .count();
        hold_job_cut_off_in_placement(&placement).await;

        let app = restarted_over(&placement);
        let job = settled_job(&app, &placement).await;

        assert_eq!(
            job.state,
            TranscodeJobState::Placed,
            "{name}: {:?}",
            job.detail
        );
        assert_eq!(job.reason, None, "{name}");
        assert_eq!(
            job_fact(&job, job_refusal::PLACED_MEDIA_FILE_FACT),
            Some(placed.media_file_id.as_str()),
            "{name}"
        );
        assert_eq!(
            job_fact(&job, job_refusal::ORIGINAL_FACT),
            Some(if placed.original_removed {
                job_refusal::OriginalOutcome::Removed.code()
            } else {
                job_refusal::OriginalOutcome::Kept.code()
            }),
            "{name}"
        );
        assert_eq!(
            std::fs::read_dir(&placement.fixture.title_folder)
                .expect("read folder")
                .count(),
            folder_after,
            "no second copy: {name}"
        );
        assert!(
            movie_files(&placement.fixture)
                .await
                .iter()
                .any(|file| file.id == placed.media_file_id),
            "the placed file's row stays: {name}"
        );
        assert_eq!(
            std::fs::read(&placement.neighbour).expect("neighbour kept"),
            b"unrelated neighbour"
        );
    }
}

/// Scryer died while it placed a transcode that never reached the library:
/// the next start fails the job instead of placing it again, the original
/// and a file at the destination stay as they were, and only the job's
/// joined file in scratch goes.
#[cfg(unix)]
#[tokio::test]
async fn a_placement_cut_off_by_a_crash_before_the_file_landed_fails() {
    use crate::transcoding::jobs::TranscodeJobState;
    for (name, choice) in [
        ("Synthetic Unlanded Keep", TranscodeOriginal::Keep),
        ("Synthetic Unlanded Delete", TranscodeOriginal::Delete),
    ] {
        let placement = scenario(name, Some(choice)).await;
        let replaces = choice == TranscodeOriginal::Delete;
        let dest = crate::transcoding::jobs::transcode_destination(&placement.original, replaces);
        if dest != placement.original {
            std::fs::write(&dest, b"another file").expect("occupy the destination");
        }
        let scratch_neighbour = placement._scratch.path().join("another-job.mkv");
        std::fs::write(&scratch_neighbour, b"another job").expect("scratch neighbour");
        let output = PathBuf::from(placement.request.output_path.clone().expect("output"));
        hold_job_cut_off_in_placement(&placement).await;

        // No probe answer is installed: a placement that read the joined
        // file as media would end with another reason.
        let app = restarted_over(&placement);
        let job = settled_job(&app, &placement).await;

        assert_eq!(
            job.state,
            TranscodeJobState::Failed,
            "{name}: {:?}",
            job.detail
        );
        assert_eq!(
            job.reason.as_ref().map(|reason| reason.code()),
            Some(job_refusal::JobReason::DiedWithScryer.code()),
            "{name}"
        );
        assert_eq!(
            job_fact(&job, job_refusal::PHASE_FACT),
            Some(job_refusal::InProcessPhase::Placement.code()),
            "{name}"
        );
        assert_original_kept(&placement).await;
        assert_eq!(
            primary_movie_files(&placement.fixture).await.len(),
            1,
            "{name}"
        );
        if dest != placement.original {
            assert_eq!(std::fs::read(&dest).expect("still there"), b"another file");
        }
        assert!(
            !output.exists(),
            "the job's joined file left scratch: {name}"
        );
        assert_eq!(
            std::fs::read(&scratch_neighbour).expect("scratch neighbour kept"),
            b"another job"
        );
    }
}

/// Scryer died again while it checked whether a cut-off placement landed:
/// the next start fails the job at once without checking again. The
/// transcode is in the library, so a check would have ended the job placed;
/// the job fails instead, the placed file and the original stay as they
/// were, only the job's joined file leaves scratch, and a later start finds
/// nothing more to do.
#[cfg(unix)]
#[tokio::test]
async fn a_placement_whose_check_died_with_scryer_fails_without_checking_again() {
    use crate::transcoding::jobs::TranscodeJobState;
    for (name, choice) in [
        ("Synthetic Recheck Keep", TranscodeOriginal::Keep),
        ("Synthetic Recheck Delete", TranscodeOriginal::Delete),
    ] {
        let placement = scenario(name, Some(choice)).await;
        let placed = {
            let _probe = probe_agrees_with_the_name(1920, 1080);
            place(&placement).await.expect("the earlier run placed it")
        };
        let placed_path = movie_files(&placement.fixture)
            .await
            .into_iter()
            .find(|file| file.id == placed.media_file_id)
            .map(|file| PathBuf::from(file.file_path))
            .expect("the placed file's row");
        let placed_digest = digest(&placed_path);
        let files_after = movie_files(&placement.fixture).await.len();
        let folder_after = std::fs::read_dir(&placement.fixture.title_folder)
            .expect("read folder")
            .count();
        let output = PathBuf::from(placement.request.output_path.clone().expect("output"));
        if !output.exists() {
            std::fs::write(&output, b"joined").expect("joined file in scratch");
        }
        let scratch_neighbour = placement._scratch.path().join("another-job.mkv");
        std::fs::write(&scratch_neighbour, b"another job").expect("scratch neighbour");
        hold_job_cut_off_in_placement(&placement).await;
        let jobs = &placement.fixture.app.services.config.transcode_jobs;
        let mut held = jobs
            .get(&placement.request.job_id)
            .await
            .expect("job read")
            .expect("job held");
        held.placement_settle = true;
        // The deaths a job is let pass under its placement are spent.
        held.ledger.scryer_deaths = vec![crate::transcoding::jobs::TranscodePhaseDeaths {
            phase: job_refusal::InProcessPhase::Placement.into(),
            count: crate::transcoding::jobs::SCRYER_DEATHS_ALLOWED,
        }];
        jobs.update(&held, None).await.expect("check recorded");

        let app = restarted_over(&placement);
        app.transcode_dispatch_pass().await.expect("dispatch pass");

        // Ended by the start itself, before any check could run.
        let job = jobs
            .get(&placement.request.job_id)
            .await
            .expect("job read")
            .expect("job kept");
        assert_eq!(
            job.state,
            TranscodeJobState::Failed,
            "{name}: {:?}",
            job.detail
        );
        assert_eq!(
            job.reason.as_ref().map(|reason| reason.code()),
            Some(job_refusal::JobReason::DiedWithScryer.code()),
            "{name}"
        );
        assert_eq!(
            job_fact(&job, job_refusal::PHASE_FACT),
            Some(job_refusal::InProcessPhase::Placement.code()),
            "{name}"
        );
        assert_eq!(job_fact(&job, job_refusal::PLACED_MEDIA_FILE_FACT), None);
        assert!(!job.placement_settle, "{name}: the end clears the record");
        app.transcode_queue().scratch_tidied().await;
        assert!(
            !output.exists(),
            "the job's joined file left scratch: {name}"
        );
        assert_eq!(
            std::fs::read(&scratch_neighbour).expect("scratch neighbour kept"),
            b"another job"
        );
        assert_eq!(digest(&placed_path), placed_digest, "{name}");
        assert_eq!(movie_files(&placement.fixture).await.len(), files_after);
        assert_eq!(
            std::fs::read_dir(&placement.fixture.title_folder)
                .expect("read folder")
                .count(),
            folder_after,
            "{name}"
        );
        assert_eq!(
            std::fs::read(&placement.neighbour).expect("neighbour kept"),
            b"unrelated neighbour"
        );

        // The next start finds the job ended and leaves it so.
        let again = restarted_over(&placement);
        again
            .transcode_dispatch_pass()
            .await
            .expect("dispatch pass");
        let after = jobs
            .get(&placement.request.job_id)
            .await
            .expect("job read")
            .expect("job kept");
        assert_eq!(after.state, TranscodeJobState::Failed, "{name}");
        assert_eq!(after.updated_at, job.updated_at, "{name}");
    }
}

/// A placement check that finishes clears the record that it began, in the
/// job's end write.
#[cfg(unix)]
#[tokio::test]
async fn a_finished_placement_check_clears_its_record() {
    let placement = scenario("Synthetic Check Cleared", Some(TranscodeOriginal::Keep)).await;
    {
        let _probe = probe_agrees_with_the_name(1920, 1080);
        place(&placement).await.expect("the earlier run placed it");
    }
    hold_job_cut_off_in_placement(&placement).await;

    let app = restarted_over(&placement);
    let job = settled_job(&app, &placement).await;

    assert_eq!(
        job.state,
        crate::transcoding::jobs::TranscodeJobState::Placed,
        "{:?}",
        job.detail
    );
    assert!(!job.placement_settle);
}

/// Wait until the placement's job is stored with `reason` after
/// `attempts` attempts.
async fn job_waiting_with(
    app: &AppUseCase,
    placement: &Placement,
    reason: &'static str,
    attempts: &'static str,
) -> crate::transcoding::jobs::TranscodeJob {
    let jobs = app.services.config.transcode_jobs.clone();
    let id = placement.request.job_id.clone();
    let job = crate::test_wait::wait_for("the placement to wait or end", || {
        let jobs = jobs.clone();
        let id = id.clone();
        async move {
            jobs.get(&id).await.expect("job read").filter(|job| {
                job.state != crate::transcoding::jobs::TranscodeJobState::Assembling
                    || job_fact(job, job_refusal::PLACEMENT_ATTEMPTS_FACT) == Some(attempts)
                        && job.reason.is_some()
            })
        }
    })
    .await;
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(reason),
        "{:?} {:?} {:?}",
        job.state,
        job.reason_facts,
        job.detail
    );
    job
}

/// Ring the recheck of waiting work, and wait until a round of it has run.
async fn recheck_round(app: &AppUseCase) {
    let queue = app.transcode_queue();
    let before = queue.scratch_waiting().3;
    queue.recheck_scratch();
    crate::test_wait::wait_for("a recheck round", || {
        let queue = queue.clone();
        async move { (queue.scratch_waiting().3 > before).then_some(()) }
    })
    .await;
}

/// A build that joins pieces; the jobs here are joined already, so a join
/// is never asked of it.
struct JoinedOnlyAssembler;

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for JoinedOnlyAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
        _progress: crate::transcoding::jobs::JoinProgress,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        unreachable!("the job is joined already")
    }
}

/// The placement's job is held joined and stopped cleanly, so the next
/// start places it, with `free` bytes on every library volume and the
/// title's folder read-only, so the copy fails.
async fn held_for_a_failing_placement(
    placement: &Placement,
    free: u64,
) -> (AppUseCase, std::fs::Permissions) {
    use std::os::unix::fs::PermissionsExt;
    hold_job_cut_off_in_placement(placement).await;
    // Started, as a job that reaches its placement is: Activity shows it
    // under a run.
    let jobs = &placement.fixture.app.services.config.transcode_jobs;
    let mut started = jobs
        .get(&placement.request.job_id)
        .await
        .expect("job read")
        .expect("job held");
    started.job_run_id = Some("synthetic-placement-run".to_string());
    jobs.update(&started, None).await.expect("started");
    placement
        .fixture
        .app
        .services
        .config
        .transcode_jobs
        .mark_clean_stops(std::slice::from_ref(&placement.request.job_id))
        .await
        .expect("clean stop");
    let folder = &placement.fixture.title_folder;
    let writable = std::fs::metadata(folder).expect("folder").permissions();
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555)).expect("read-only");
    let mut app = restarted_over(placement);
    app.services.config.transcode_assembler = Arc::new(JoinedOnlyAssembler);
    let queue = app.transcode_queue();
    queue.set_scratch_recheck_every(Duration::from_secs(60 * 60));
    queue.set_library_free(free);
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    (app, writable)
}

/// A placement that fails for a reason that may pass keeps the job's joined
/// file and the original as they are, and waits with what it waits for:
/// room on the library's volume, then the folder it is placed in. A recheck
/// while the volume is still short tries nothing; one after room returns
/// tries again, and once the folder takes the file the job ends placed.
#[cfg(unix)]
#[tokio::test]
async fn a_placement_that_may_pass_waits_with_its_file_and_is_placed_once_it_can_be() {
    use crate::transcoding::jobs::TranscodeJobState;
    let placement = scenario("Synthetic Waiting Film", Some(TranscodeOriginal::Keep)).await;
    let output = PathBuf::from(placement.request.output_path.clone().expect("output"));
    let _probe = probe_sequence_agrees_with_the_names(std::iter::repeat_n((1920, 1080), 6));
    let (app, writable) = held_for_a_failing_placement(&placement, 0).await;
    let queue = app.transcode_queue();

    let job = job_waiting_with(
        &app,
        &placement,
        job_refusal::JobReason::PlacementWaitingForSpace.code(),
        "1",
    )
    .await;
    assert_eq!(job.state, TranscodeJobState::Assembling);
    assert_eq!(job_fact(&job, job_refusal::AVAILABLE_BYTES_FACT), Some("0"));
    assert_eq!(
        job_fact(&job, job_refusal::REQUIRED_BYTES_FACT),
        Some(OUTPUT_BYTES.to_string().as_str())
    );
    assert!(job_fact(&job, job_refusal::RETRY_AT_FACT).is_some());
    // Activity shows the run waiting, with what it waits for and why.
    let run = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run(job.job_run_id.as_deref().expect("a run"))
        .await
        .expect("the run is active");
    assert_eq!(run.status, crate::JobRunStatus::Queued);
    let slot = run.activity.queue.expect("the run waits");
    assert_eq!(
        slot.waiting_for,
        job_refusal::JobReason::PlacementWaitingForSpace.into()
    );
    assert_eq!(slot.reason_facts, job.reason_facts);
    assert!(output.exists(), "the joined file is kept");
    assert_nothing_placed(&placement).await;
    assert_eq!(
        queue.placements_waiting(),
        vec![placement.request.job_id.clone()]
    );

    // Still short: nothing is tried and nothing written.
    recheck_round(&app).await;
    let unchanged = read_placement_job(&app, &placement).await;
    assert_eq!(unchanged.updated_at, job.updated_at);

    // Room returns; the folder still refuses the file.
    queue.set_placement_retry_first(Duration::ZERO);
    queue.set_library_free(u64::MAX);
    recheck_round(&app).await;
    let job = job_waiting_with(
        &app,
        &placement,
        job_refusal::JobReason::PlacementWaiting.code(),
        "2",
    )
    .await;
    assert_eq!(job.state, TranscodeJobState::Assembling);
    assert!(output.exists(), "the joined file is kept");
    assert_nothing_placed(&placement).await;

    std::fs::set_permissions(&placement.fixture.title_folder, writable).expect("writable");
    recheck_round(&app).await;
    let job = settled_job(&app, &placement).await;
    assert_eq!(job.state, TranscodeJobState::Placed, "{:?}", job.detail);
    assert_eq!(job.reason, None);
    queue.scratch_tidied().await;
    assert!(
        !output.exists(),
        "the placed job's joined file leaves scratch"
    );
    assert_eq!(digest(&placement.original), placement.original_digest);
    crate::test_wait::wait_for("the placement's wait to go", || {
        let queue = queue.clone();
        async move { queue.placements_waiting().is_empty().then_some(()) }
    })
    .await;
}

/// A waiting placement can be cancelled: the job ends cancelled, the
/// original stays as it was, and the wait goes at the next recheck.
#[cfg(unix)]
#[tokio::test]
async fn a_waiting_placement_can_be_cancelled() {
    use crate::transcoding::jobs::TranscodeJobState;
    let placement = scenario("Synthetic Cancelled Wait", Some(TranscodeOriginal::Keep)).await;
    let _probe = probe_sequence_agrees_with_the_names(std::iter::repeat_n((1920, 1080), 2));
    let (app, writable) = held_for_a_failing_placement(&placement, 0).await;
    job_waiting_with(
        &app,
        &placement,
        job_refusal::JobReason::PlacementWaitingForSpace.code(),
        "1",
    )
    .await;
    let job = app
        .cancel_transcode_job(&placement.fixture.user, &placement.request.job_id)
        .await
        .expect("cancelled");
    std::fs::set_permissions(&placement.fixture.title_folder, writable).expect("writable");
    assert_eq!(job.state, TranscodeJobState::Cancelled);
    assert_nothing_placed(&placement).await;
    recheck_round(&app).await;
    assert!(app.transcode_queue().placements_waiting().is_empty());
    assert_eq!(
        read_placement_job(&app, &placement).await.state,
        TranscodeJobState::Cancelled
    );
}

/// Once a shutdown has begun no placement starts: a waiting placement that
/// falls due keeps its wait and its joined file, and nothing is placed.
#[cfg(unix)]
#[tokio::test]
async fn no_placement_starts_once_a_shutdown_has_begun() {
    use crate::transcoding::jobs::TranscodeJobState;
    let placement = scenario("Synthetic Shutdown Wait", Some(TranscodeOriginal::Keep)).await;
    let output = PathBuf::from(placement.request.output_path.clone().expect("output"));
    let _probe = probe_sequence_agrees_with_the_names(std::iter::repeat_n((1920, 1080), 2));
    let (app, writable) = held_for_a_failing_placement(&placement, 0).await;
    let queue = app.transcode_queue();
    let job = job_waiting_with(
        &app,
        &placement,
        job_refusal::JobReason::PlacementWaitingForSpace.code(),
        "1",
    )
    .await;
    std::fs::set_permissions(&placement.fixture.title_folder, writable).expect("writable");

    app.stop_transcoding_for_shutdown().await;
    // The placement falls due and could now be made.
    queue.set_placement_retry_first(Duration::ZERO);
    queue.set_library_free(u64::MAX);
    recheck_round(&app).await;
    crate::test_wait::wait_for("the placement to be held for the shutdown", || {
        let queue = queue.clone();
        async move { (queue.placements_stopped() > 0).then_some(()) }
    })
    .await;
    let after = read_placement_job(&app, &placement).await;
    assert_eq!(after.state, TranscodeJobState::Assembling);
    assert_eq!(after.updated_at, job.updated_at, "nothing is written");
    assert_eq!(
        after.reason.as_ref().map(|reason| reason.code()),
        Some(job_refusal::JobReason::PlacementWaitingForSpace.code())
    );
    assert!(output.exists(), "the joined file is kept");
    assert_nothing_placed(&placement).await;
    assert_eq!(digest(&placement.original), placement.original_digest);
}

async fn read_placement_job(
    app: &AppUseCase,
    placement: &Placement,
) -> crate::transcoding::jobs::TranscodeJob {
    app.services
        .config
        .transcode_jobs
        .get(&placement.request.job_id)
        .await
        .expect("job read")
        .expect("job stored")
}

/// What a transcode was made from is written with its placement: when it
/// cannot be written, nothing is placed and the original stays, for either
/// choice, so no placed encode is ever judged as a download.
#[cfg(unix)]
#[tokio::test]
async fn a_transcode_whose_source_cannot_be_recorded_is_not_placed() {
    for choice in [TranscodeOriginal::Delete, TranscodeOriginal::Keep] {
        let placement = scenario(&format!("Synthetic Unrecorded {choice:?}"), Some(choice)).await;
        *placement
            .fixture
            .media_files
            .record_media_file_source_error
            .lock()
            .await = Some("synthetic source write failure".to_string());
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let failure = place(&placement).await.expect_err("not placed");

        assert_eq!(
            failure.code.code(),
            job_refusal::JobReason::PlacementFailed.code(),
            "{choice:?}"
        );
        assert_nothing_placed(&placement).await;
    }
}

/// The placed file's row carries what it was made from as soon as it
/// replaces its original: the first read after the swap judges the encode
/// by the original.
#[cfg(unix)]
#[tokio::test]
async fn a_replacing_transcode_carries_its_source_from_the_swap() {
    let placement = scenario("Synthetic Swap Source", Some(TranscodeOriginal::Delete)).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    let files = primary_movie_files(&placement.fixture).await;
    let row = files
        .iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("placed row");
    let source = row.source.as_deref().expect("source on the row");
    assert_eq!(source.kind, crate::MediaFileSourceKind::Transcode);
    assert_eq!(source.file_path, placement.original.to_string_lossy());
}

/// The main quality profile of the placement's title.
async fn quality_profile_id(placement: &Placement) -> String {
    placement
        .fixture
        .app
        .resolve_quality_profile_for_kept_file(
            &placement.fixture.title,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
        .expect("quality profile")
        .id
}

async fn choose(placement: &Placement, original: TranscodeOriginal) {
    placement
        .fixture
        .app
        .services
        .config
        .transcode_profiles
        .set_quality_profile_transcoding(QualityProfileTranscoding {
            quality_profile_id: quality_profile_id(placement).await,
            transcode_profile_id: placement.request.profile_id.clone(),
            original,
        })
        .await
        .expect("transcode choice");
}

/// A placement request as the quality profile's replace queued it.
async fn queued_by_the_quality_profile(placement: &mut Placement) {
    placement.request.original = Some(TranscodeOriginal::Delete);
    placement.request.quality_profile_id = Some(quality_profile_id(placement).await);
}

/// A quality profile's replace removes the original only while that profile
/// still says replace: a keep chosen while the job waited keeps it.
#[cfg(unix)]
#[tokio::test]
async fn a_quality_profiles_replace_changed_to_keep_while_queued_keeps_the_original() {
    let mut placement = scenario("Synthetic Still Replace", Some(TranscodeOriginal::Delete)).await;
    queued_by_the_quality_profile(&mut placement).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);
    let placed = place(&placement).await.expect("placed");
    assert!(placed.original_removed);
    assert!(std::fs::symlink_metadata(&placement.original).is_err());
    drop(_probe);

    let mut placement = scenario("Synthetic Now Keep", Some(TranscodeOriginal::Delete)).await;
    queued_by_the_quality_profile(&mut placement).await;
    choose(&placement, TranscodeOriginal::Keep).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);
    let placed = place(&placement).await.expect("placed");
    assert!(!placed.original_removed);
    assert_original_kept(&placement).await;
    let name = movie_files(&placement.fixture)
        .await
        .into_iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("the kept transcode's row")
        .file_path;
    assert!(name.ends_with(".enc.mkv"), "{name}");
}

/// With the recycle bin on or off, a replace removes the original library
/// file and nothing else: the download's hard-linked copy, a neighbour and
/// another file's subtitle stay as they were.
#[cfg(unix)]
#[tokio::test]
async fn a_replace_removes_only_the_original_library_file() {
    for bin_on in [true, false] {
        let mut placement = scenario(
            &format!("Synthetic Replace Bin {bin_on}"),
            Some(TranscodeOriginal::Delete),
        )
        .await;
        queued_by_the_quality_profile(&mut placement).await;
        if !bin_on {
            switch_the_recycle_bin_off(&placement.fixture.app).await;
        }
        let download_copy = placement
            .fixture
            ._download_dir
            .path()
            .join("synthetic.download.copy.mp4");
        std::fs::hard_link(&placement.original, &download_copy).expect("hard link");
        let other_subtitle = placement
            .fixture
            .title_folder
            .join("synthetic.other.file.en.srt");
        std::fs::write(
            &other_subtitle,
            b"1\n00:00:01,000 --> 00:00:02,000\nother\n",
        )
        .expect("write subtitle");
        let download_names = || {
            let mut names: Vec<_> = std::fs::read_dir(placement.fixture._download_dir.path())
                .expect("read download folder")
                .map(|entry| entry.expect("entry").file_name())
                .collect();
            names.sort();
            names
        };
        let downloads_before = download_names();
        let _probe = probe_agrees_with_the_name(1920, 1080);

        let placed = place(&placement).await.expect("placed");

        assert!(placed.original_removed, "bin on: {bin_on}");
        assert!(std::fs::symlink_metadata(&placement.original).is_err());
        assert_eq!(digest(&download_copy), placement.original_digest);
        assert_eq!(download_names(), downloads_before);
        assert_eq!(
            std::fs::read(&placement.neighbour).expect("neighbour kept"),
            b"unrelated neighbour"
        );
        assert!(other_subtitle.is_file(), "another file's subtitle stays");
        if bin_on {
            assert!(recycle_bin_beside(&placement.original).is_some());
        } else {
            assert_no_recycle_bin_beside(&placement.original);
        }
        let primaries = primary_movie_files(&placement.fixture).await;
        assert_eq!(
            primaries.iter().map(|file| &file.id).collect::<Vec<_>>(),
            vec![&placed.media_file_id],
        );
    }
}

/// The original as the job queue reads it: a 10-bit HEVC source with stereo
/// audio.
async fn analyse(placement: &Placement, media_file_id: &str) {
    use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind};
    let mut video = StreamDetail {
        kind: StreamKind::Video,
        codec: Some("hevc".into()),
        width: Some(1920),
        height: Some(1080),
        ..Default::default()
    };
    video.metadata.bit_depth = Some(10);
    let details = AnalysisDetails {
        revision: scryer_media_types::ANALYSIS_REVISION,
        container_format: Some("matroska".to_string()),
        streams: vec![
            video,
            StreamDetail {
                kind: StreamKind::Audio,
                codec: Some("aac".into()),
                channels: Some(2),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let mut store = placement.fixture.media_files.store.lock().await;
    let file = store
        .iter_mut()
        .find(|file| file.id == media_file_id)
        .expect("seeded file");
    file.analysis_details = details;
}

/// What an import that placed `paths` announces.
fn imported(placement: &Placement, paths: &[&Path]) -> scryer_domain::ImportCompletedEventData {
    scryer_domain::ImportCompletedEventData {
        title: scryer_domain::TitleContextSnapshot {
            title_name: placement.fixture.title.name.clone(),
            facet: MediaFacet::Movie,
            external_ids: Default::default(),
            poster_url: None,
            year: None,
        },
        media_updates: paths
            .iter()
            .map(|path| scryer_domain::MediaPathUpdate {
                path: path.to_string_lossy().into_owned(),
                update_type: scryer_domain::MediaUpdateType::Created,
            })
            .collect(),
        imported_count: paths.len() as i32,
        import_id: None,
        source_system: Some("nzbget".to_string()),
        source_ref: None,
        source_title: None,
        source_path: None,
        dest_path: None,
        quality: None,
        episode_ids: Vec::new(),
        size_bytes: None,
        upgrade: false,
        file_placements: Vec::new(),
        profile_slot: scryer_domain::ProfileSlot::main(),
    }
}

async fn open_jobs(placement: &Placement) -> Vec<crate::transcoding::jobs::TranscodeJob> {
    placement
        .fixture
        .app
        .services
        .config
        .transcode_jobs
        .list_open(100)
        .await
        .expect("open jobs")
}

/// Every file an import brought in, a season pack's included, is queued with
/// the quality profile's choice in one go; a file the import did not place,
/// and the transcode Scryer itself placed, are not.
#[cfg(unix)]
#[tokio::test]
async fn an_import_queues_the_quality_profiles_replace_for_each_file_it_placed() {
    let placement = scenario("Synthetic Pack", Some(TranscodeOriginal::Delete)).await;
    let mut pack = vec![placement.original_id.clone()];
    let mut paths = vec![placement.original.clone()];
    for episode in ["e02", "e03"] {
        let name = format!("synthetic.pack.{episode}.mkv");
        pack.push(seed_primary_movie_file(&placement.fixture, &name, "1080p").await);
        paths.push(placement.fixture.title_folder.join(name));
    }
    let untouched =
        seed_primary_movie_file(&placement.fixture, "synthetic.earlier.file.mkv", "1080p").await;
    for id in pack.iter().chain([&untouched]) {
        analyse(&placement, id).await;
    }
    let path_refs: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();

    let outcome = placement
        .fixture
        .app
        .queue_transcodes_for_import(
            &placement.fixture.title.id,
            &imported(&placement, &path_refs),
        )
        .await
        .expect("queued");

    let mut queued = outcome.queued.clone();
    queued.sort();
    let mut expected = pack.clone();
    expected.sort();
    assert_eq!(queued, expected, "{outcome:?}");
    let jobs = open_jobs(&placement).await;
    assert_eq!(jobs.len(), pack.len());
    let quality_profile = quality_profile_id(&placement).await;
    for job in &jobs {
        assert_eq!(job.original, Some(TranscodeOriginal::Delete));
        assert_eq!(job.started_by, crate::JobTriggerSource::QualityProfile);
        assert_eq!(
            job.started_by_ref_id.as_deref(),
            Some(quality_profile.as_str())
        );
        assert_eq!(job.profile_id, placement.request.profile_id);
        assert_ne!(job.subject.media_file_id(), Some(untouched.as_str()));
    }
    // Queued, not started: nothing on disk changed.
    assert_original_kept(&placement).await;

    // Announced again, nothing more is queued: each file keeps its job.
    let again = placement
        .fixture
        .app
        .queue_transcodes_for_import(
            &placement.fixture.title.id,
            &imported(&placement, &path_refs),
        )
        .await
        .expect("queued again");
    assert!(again.queued.is_empty(), "{again:?}");
    assert_eq!(open_jobs(&placement).await.len(), pack.len());
}

/// Recording a release on a file the library already had queues nothing under
/// a profile that replaces originals, while an import of the same file does.
#[cfg(unix)]
#[tokio::test]
async fn recording_a_release_on_a_present_file_queues_no_replace() {
    let placement = scenario("Synthetic Recorded", Some(TranscodeOriginal::Delete)).await;
    analyse(&placement, &placement.original_id).await;
    let app = &placement.fixture.app;
    let title = &placement.fixture.title;
    let recorded = scryer_domain::MediaFileReleaseRecordedEventData {
        title: crate::domain_events::title_context_snapshot(title),
        file_paths: vec![placement.original.to_string_lossy().into_owned()],
        import_id: None,
        source_system: Some("nzbget".to_string()),
        source_ref: None,
        source_title: Some("Synthetic.Recorded.2026.1080p.WEB-DL-GRP".to_string()),
        source_path: None,
        quality: None,
        episode_ids: Vec::new(),
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    app.append_domain_event(crate::domain_events::new_title_domain_event(
        &placement.fixture.user,
        title,
        DomainEventPayload::MediaFileReleaseRecorded(recorded),
    ))
    .await
    .expect("append the recorded release");
    assert!(open_jobs(&placement).await.is_empty());
    assert_original_kept(&placement).await;

    app.append_domain_event(crate::domain_events::new_title_domain_event(
        &placement.fixture.user,
        title,
        DomainEventPayload::ImportCompleted(imported(&placement, &[placement.original.as_path()])),
    ))
    .await
    .expect("append the import");
    assert_eq!(open_jobs(&placement).await.len(), 1);
}

/// A file Scryer made by transcoding is never queued again by its quality
/// profile when its placement is announced.
#[cfg(unix)]
#[tokio::test]
async fn a_placed_transcode_is_not_queued_by_its_quality_profile() {
    let placement = scenario("Synthetic Placed Again", Some(TranscodeOriginal::Delete)).await;
    let _probe = probe_agrees_with_the_name(1920, 1080);
    let placed = place(&placement).await.expect("placed");
    drop(_probe);
    analyse(&placement, &placed.media_file_id).await;
    let placed_path = movie_files(&placement.fixture)
        .await
        .into_iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("placed row")
        .file_path;

    let outcome = placement
        .fixture
        .app
        .queue_transcodes_for_import(
            &placement.fixture.title.id,
            &imported(&placement, &[Path::new(&placed_path)]),
        )
        .await
        .expect("read");

    assert_eq!(outcome, Default::default());
    assert!(open_jobs(&placement).await.is_empty());
}

/// No job is queued while the host turned transcoding off, nor for a
/// quality profile with no transcode, nor for a facet turned off.
#[cfg(unix)]
#[tokio::test]
async fn an_import_queues_nothing_where_transcoding_does_not_apply() {
    let placement = scenario("Synthetic Off", Some(TranscodeOriginal::Delete)).await;
    analyse(&placement, &placement.original_id).await;
    let event = imported(&placement, &[placement.original.as_path()]);
    let off = placement
        .fixture
        .app
        .with_test_overrides(|services| services.with_transcoding_disabled_by_environment(true));
    let outcome = off
        .queue_transcodes_for_import(&placement.fixture.title.id, &event)
        .await
        .expect("read");
    assert_eq!(outcome, Default::default());
    assert!(open_jobs(&placement).await.is_empty());

    let unnamed = scenario("Synthetic Unnamed Import", None).await;
    analyse(&unnamed, &unnamed.original_id).await;
    let outcome = unnamed
        .fixture
        .app
        .queue_transcodes_for_import(
            &unnamed.fixture.title.id,
            &imported(&unnamed, &[unnamed.original.as_path()]),
        )
        .await
        .expect("read");
    assert_eq!(outcome, Default::default());
    assert!(open_jobs(&unnamed).await.is_empty());
}

/// An import that only carries that another import of its client job keeps a
/// disc download is no disc import: its file gets the quality profile's
/// transcode. A disc import's own file does not.
#[cfg(unix)]
#[tokio::test]
async fn only_the_disc_import_itself_is_left_out_of_its_profiles_transcode() {
    for (key, queued) in [
        (crate::CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY, 1),
        (crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY, 0),
    ] {
        let placement = scenario("Synthetic Shared Job", Some(TranscodeOriginal::Delete)).await;
        analyse(&placement, &placement.original_id).await;
        let imports = &placement.fixture.app.services.workflow.imports;
        let import_id = imports
            .queue_import_request(
                crate::ClientJobLocator::new(None, "nzbget", "synthetic-shared-job"),
                scryer_domain::ImportType::MovieDownload
                    .as_str()
                    .to_string(),
                serde_json::json!({ key: true }).to_string(),
            )
            .await
            .expect("import");
        let mut event = imported(&placement, &[placement.original.as_path()]);
        event.import_id = Some(import_id);

        let outcome = placement
            .fixture
            .app
            .queue_transcodes_for_import(&placement.fixture.title.id, &event)
            .await
            .expect("read");

        assert_eq!(outcome.queued.len(), queued, "{key}: {outcome:?}");
        assert_eq!(open_jobs(&placement).await.len(), queued, "{key}");
    }
}

/// A file the profile cannot plan for is not queued, and the refusal is
/// shown as an ended transcode run with its code; the import is untouched.
#[cfg(unix)]
#[tokio::test]
async fn an_imported_file_the_profile_cannot_plan_for_shows_why() {
    let placement = scenario("Synthetic Unplanned", Some(TranscodeOriginal::Delete)).await;
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = placement
        .fixture
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    // An analysis that found no streams: the profile has nothing to plan
    // from, and reading the file again would tell no more.
    placement
        .fixture
        .media_files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|file| file.id == placement.original_id)
        .expect("seeded file")
        .analysis_details
        .revision = scryer_media_types::ANALYSIS_REVISION;
    let outcome = app
        .queue_transcodes_for_import(
            &placement.fixture.title.id,
            &imported(&placement, &[placement.original.as_path()]),
        )
        .await
        .expect("read");

    assert!(outcome.queued.is_empty());
    let [(file, reason)] = outcome.refused.as_slice() else {
        panic!("one refusal: {outcome:?}");
    };
    assert_eq!(file, &placement.original_id);
    let runs: Vec<_> = job_runs
        .runs
        .lock()
        .await
        .iter()
        .filter(|run| run.job_key == crate::JobKey::Transcode)
        .cloned()
        .collect();
    let [run] = runs.as_slice() else {
        panic!("one run: {runs:?}");
    };
    assert_eq!(run.status, crate::JobRunStatus::Failed);
    assert_eq!(run.activity.outcome_reason.as_deref(), Some(reason.code()));
    assert_eq!(
        run.activity.subject.media_file_id.as_deref(),
        Some(placement.original_id.as_str())
    );
    assert!(open_jobs(&placement).await.is_empty());
    assert_original_kept(&placement).await;
}

/// A cancelled replace leaves the original as it was.
#[cfg(unix)]
#[tokio::test]
async fn a_cancelled_replace_leaves_the_original() {
    let placement = scenario("Synthetic Cancelled", Some(TranscodeOriginal::Delete)).await;
    analyse(&placement, &placement.original_id).await;
    placement
        .fixture
        .app
        .queue_transcodes_for_import(
            &placement.fixture.title.id,
            &imported(&placement, &[placement.original.as_path()]),
        )
        .await
        .expect("queued");
    let [job] = open_jobs(&placement).await.try_into().expect("one job");

    let cancelled = placement
        .fixture
        .app
        .cancel_transcode_job(&placement.fixture.user, &job.id)
        .await
        .expect("cancelled");

    assert_eq!(
        cancelled.state,
        crate::transcoding::jobs::TranscodeJobState::Cancelled
    );
    assert_nothing_placed(&placement).await;
}

/// Catalog `path` as an encode kept beside `placement`'s original, as
/// another profile's placement leaves it.
async fn seed_kept_encode_of_original(placement: &Placement, path: &Path, bytes: &[u8]) -> String {
    std::fs::write(path, bytes).expect("write the other kept encode");
    let media_files = &placement.fixture.app.services.library.media_files;
    let id = media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: placement.fixture.title.id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: bytes.len() as i64,
            role: crate::MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("catalog the other kept encode");
    let original = media_files
        .get_media_file_by_id(&placement.original_id)
        .await
        .expect("read the original")
        .expect("the original exists");
    let mut source = crate::MediaFileSource::external_encode_of(&original, chrono::Utc::now());
    source.media_file_id = id.clone();
    source.facts.kind = crate::MediaFileSourceKind::KeptTranscode;
    assert!(
        media_files
            .record_media_file_source(&source)
            .await
            .expect("record the other kept encode's source")
    );
    id
}

/// A second profile's kept encode of one original takes the next numbered
/// name when the first holds the other encode, and a run of it again after a
/// crash finds its own file there instead of writing a third.
#[cfg(unix)]
#[tokio::test]
async fn a_second_kept_encode_of_one_original_takes_the_next_name() {
    let placement = scenario("Synthetic Second Kept", Some(TranscodeOriginal::Keep)).await;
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
    let folder = &placement.fixture.title_folder;
    let first_name = folder.join("synthetic.placement.original.1080p.enc.mkv");
    let second_name = folder.join("synthetic.placement.original.1080p.2.enc.mkv");
    let third_name = folder.join("synthetic.placement.original.1080p.3.enc.mkv");
    let other_id =
        seed_kept_encode_of_original(&placement, &first_name, b"another profile's encode").await;
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let placed = place(&placement).await.expect("placed");

    let transcode = movie_files(&placement.fixture)
        .await
        .into_iter()
        .find(|file| file.id == placed.media_file_id)
        .expect("the transcode's row");
    assert_ne!(transcode.id, other_id);
    assert_eq!(PathBuf::from(&transcode.file_path), second_name);
    assert_eq!(
        Some(digest(&second_name).to_hex().to_string()),
        placement.request.output_blake3
    );
    assert_eq!(
        std::fs::read(&first_name).expect("the other encode stays"),
        b"another profile's encode"
    );

    let again = place(&placement).await.expect("the re-run finishes");
    assert_eq!(again.media_file_id, placed.media_file_id);
    assert!(!third_name.exists(), "no third copy");
    assert_original_kept(&placement).await;
}

/// The first kept name held by a file that is not a kept encode of the same
/// original refuses the placement; no numbered name is taken instead.
#[cfg(unix)]
#[tokio::test]
async fn a_kept_name_another_file_holds_is_not_passed_over() {
    let placement = scenario("Synthetic Kept Stranger", Some(TranscodeOriginal::Keep)).await;
    let folder = &placement.fixture.title_folder;
    let first_name = folder.join("synthetic.placement.original.1080p.enc.mkv");
    std::fs::write(&first_name, b"a file of the operator's").expect("occupy the first name");
    let _probe = probe_agrees_with_the_name(1920, 1080);

    let failure = place(&placement).await.expect_err("kept out");

    assert_eq!(
        failure.code.code(),
        job_refusal::JobReason::DestinationTaken.code()
    );
    assert!(
        !folder
            .join("synthetic.placement.original.1080p.2.enc.mkv")
            .exists()
    );
    assert_eq!(
        std::fs::read(&first_name).expect("still there"),
        b"a file of the operator's"
    );
    assert_original_kept(&placement).await;
}
