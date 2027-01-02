use super::*;
use crate::optical::avif::fixture::{drawable, undrawable};
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};
use scryer_domain::OpticalReadPhase;

const STREAM: &str = "BDMV/STREAM/00001.m2ts";
/// 32 packets of the file.
const STREAM_LENGTH: u64 = 6144;
const WORKER: &str = "worker-previews";

fn store_listing(harness: &Harness) -> PathBuf {
    let folder = harness.import_folder();
    let listing = Listing {
        files: vec![ListedFile {
            path: STREAM.into(),
            length: STREAM_LENGTH,
            navigation: false,
        }],
    };
    std::fs::write(
        folder.join(NAV_FOLDER).join(LISTING_FILE),
        serde_json::to_vec(&listing).unwrap(),
    )
    .unwrap();
    folder
}

fn kept(harness: &Harness) -> KeptPreviews {
    KeptPreviews::clone(
        &read_kept_blocking(&harness.previews(), harness.scratch(), IMPORT_ID).unwrap(),
    )
}

#[cfg(feature = "runtime-media-analysis")]
fn pass_end(outcome: TranscodePassOutcome) -> TranscodePassEnd {
    TranscodePassEnd {
        title: None,
        phases: Vec::new(),
        outcome,
        code: crate::transcoding::jobs::refusal::PassEndCode::Pass(
            scryer_transcode_link::messages::PassEnd::PassDone,
        ),
        facts: vec![],
        guard: None,
        detail: String::new(),
        source: None,
        attachments: None,
        carried: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
        ran: None,
        fields_found: None,
    }
}

#[test]
fn preview_job_ids_are_recognised_exactly() {
    assert!(is_preview_job(&format!(
        "{PREVIEW_JOB_PREFIX}{}",
        uuid::Uuid::new_v4()
    )));
    assert!(!is_preview_job(PREVIEW_JOB_PREFIX));
    assert!(!is_preview_job("optical-preview-../x"));
    assert!(!is_preview_job(&uuid::Uuid::new_v4().to_string()));
}

#[test]
fn a_scrub_strip_covers_the_head_and_tail_within_the_frame_bound() {
    let long = scrub_strip_frames(2 * 3600 * SECOND_US);
    assert_eq!(long.len(), command::MAX_STILL_FRAMES);
    assert_eq!(long[0], 0);
    assert!(long.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(long[119], 238 * SECOND_US);
    assert_eq!(long[120], 2 * 3600 * SECOND_US - STRIP_TAIL_US);
    let short = scrub_strip_frames(10 * SECOND_US);
    assert_eq!(short, (0..5).map(|n| n * 2 * SECOND_US).collect::<Vec<_>>());
    assert!(scrub_strip_frames(0).is_empty());
}

#[test]
fn chapter_frames_follow_each_mark_rising_and_inside_the_title() {
    let frames = chapter_frames(&[10 * SECOND_US, 0, 10 * SECOND_US], Some(12 * SECOND_US));
    assert_eq!(
        frames,
        vec![
            500_000, 1_500_000, 2_500_000, 3_500_000, 10_500_000, 11_500_000
        ]
    );
    let many: Vec<u64> = (0..100).map(|n| n * 60 * SECOND_US).collect();
    assert_eq!(chapter_frames(&many, None).len(), command::MAX_STILL_FRAMES);
}

#[tokio::test]
async fn no_worker_that_makes_previews_refuses_the_request() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    store_listing(&harness);
    let error = harness
        .app
        .request_optical_title_preview(
            &harness.admin,
            IMPORT_ID,
            OpticalPreviewRequest::Clip {
                title_id: "00001".into(),
                start_ms: 0,
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::PreviewUnavailable.code())
    );
    assert!(harness.link.started.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_preview_before_the_read_ends_is_refused() {
    let harness = Harness::new(OpticalReadPhase::Reading);
    harness.link.workers.lock().unwrap().push(WORKER.into());
    store_listing(&harness);
    let error = harness
        .app
        .request_optical_title_preview(
            &harness.admin,
            IMPORT_ID,
            OpticalPreviewRequest::ScrubStrip {
                title_id: "00001".into(),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::ImportNotReady.code())
    );
}

#[tokio::test]
async fn a_caller_without_import_permission_is_refused() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    harness.link.workers.lock().unwrap().push(WORKER.into());
    store_listing(&harness);
    for error in [
        harness
            .app
            .request_optical_title_preview(
                &stranger(),
                IMPORT_ID,
                OpticalPreviewRequest::ScrubStrip {
                    title_id: "00001".into(),
                },
            )
            .await
            .unwrap_err(),
        harness
            .app
            .optical_previews(&stranger(), IMPORT_ID)
            .await
            .unwrap_err(),
        harness
            .app
            .optical_preview_file(&stranger(), IMPORT_ID, 0, 0)
            .await
            .unwrap_err(),
    ] {
        assert_eq!(
            crate::IntegrationReason::of(&error),
            Some(crate::IntegrationReason::LibraryAccessDenied)
        );
    }
    assert!(harness.link.started.lock().unwrap().is_empty());
}

#[tokio::test]
async fn kept_previews_are_served_from_memory_until_the_import_folder_goes() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    let folder = store_listing(&harness);
    let previews = folder.join(PREVIEWS_FOLDER);
    std::fs::create_dir_all(&previews).unwrap();
    std::fs::write(previews.join(preview_file_name(0, 0, false)), b"avif").unwrap();
    keep_finished_blocking(
        &harness.previews(),
        harness.scratch(),
        IMPORT_ID,
        KeptPreview {
            number: 0,
            request: OpticalPreviewRequest::ScrubStrip {
                title_id: "00001".into(),
            },
            files: vec![4],
            pictures: KeptPictures::Drawable,
        },
    )
    .unwrap();
    let serve = || {
        harness
            .app
            .optical_preview_file(&harness.admin, IMPORT_ID, 0, 0)
    };
    let first = serve().await.unwrap();
    let listed = harness
        .app
        .optical_previews(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    // The index on disk is not read again while the import is held.
    std::fs::write(previews.join(PREVIEW_INDEX_FILE), b"not json").unwrap();
    let again = serve().await.unwrap();
    assert_eq!(
        (again.path.clone(), again.size, again.media_type),
        (first.path.clone(), first.size, first.media_type)
    );
    assert_eq!(
        harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap(),
        listed
    );
    // With the folder gone nothing of it is answered.
    harness.app.remove_optical_folder(IMPORT_ID).await;
    assert!(!folder.exists());
    assert_eq!(
        serve().await.unwrap_err().reason(),
        Some(refusal::OpticalReason::PreviewNotFound.code())
    );
}

#[test]
fn only_names_scryer_builds_for_previews_are_recognised() {
    for built in ["0-0.avif", "12-119.avif", "7.mp4", "4294967295.mp4"] {
        assert!(is_preview_file_name(built), "{built}");
    }
    for other in [
        "07-0.avif",
        "7-01.avif",
        "+7.mp4",
        "7.avif",
        "7-0.mp4",
        "7-0-1.avif",
        "-0.avif",
        "4294967296.mp4",
        "previews.json",
        "menu",
        "p0-normal.png",
        "unrelated.avif",
        "0-0.jpg",
    ] {
        assert!(!is_preview_file_name(other), "{other}");
    }
}

/// The sweep of finished previews takes only the files of its own that no row
/// holds: an early still, which has rows of its own, and a file Scryer did
/// not make stay.
#[test]
fn a_sweep_leaves_early_stills_and_other_files() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    let previews = harness.import_folder().join(PREVIEWS_FOLDER);
    std::fs::create_dir_all(&previews).unwrap();
    let kept = ["early-7-0-1.avif", "early-7-2-0.avif", "operator.avif"];
    for name in kept.into_iter().chain(["3-0.avif"]) {
        std::fs::write(previews.join(name), name).unwrap();
    }
    sweep_previews_blocking(harness.scratch(), IMPORT_ID, &KeptPreviews::default());
    for name in kept {
        assert_eq!(std::fs::read(previews.join(name)).unwrap(), name.as_bytes());
    }
    assert!(!previews.join("3-0.avif").exists());
}

#[test]
fn a_kept_clip_past_the_bound_drops_the_oldest_and_its_file_only() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    let folder = store_listing(&harness);
    let previews = folder.join(PREVIEWS_FOLDER);
    std::fs::create_dir_all(&previews).unwrap();
    let still = KeptPreview {
        number: 0,
        request: OpticalPreviewRequest::ScrubStrip {
            title_id: "00001".into(),
        },
        files: vec![4],
        pictures: KeptPictures::Drawable,
    };
    std::fs::write(previews.join(preview_file_name(0, 0, false)), b"avif").unwrap();
    keep_finished_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, still).unwrap();
    for number in 1..=(MAX_PREVIEW_CLIPS as u32 + 1) {
        std::fs::write(previews.join(preview_file_name(number, 0, true)), b"mp4").unwrap();
        let clip = KeptPreview {
            number,
            request: OpticalPreviewRequest::Clip {
                title_id: "00001".into(),
                start_ms: u64::from(number) * 1000,
            },
            files: vec![3],
            pictures: KeptPictures::Drawable,
        };
        keep_finished_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, clip).unwrap();
    }
    let kept = kept(&harness);
    let clips: Vec<u32> = kept
        .ready
        .iter()
        .filter(|kept| kept.request.is_clip())
        .map(|kept| kept.number)
        .collect();
    assert_eq!(clips.len(), MAX_PREVIEW_CLIPS);
    assert_eq!(clips[0], 2);
    assert!(!previews.join(preview_file_name(1, 0, true)).exists());
    assert!(previews.join(preview_file_name(2, 0, true)).exists());
    // The still and its file stay.
    assert!(kept.ready.iter().any(|kept| kept.number == 0));
    assert_eq!(
        std::fs::read(previews.join(preview_file_name(0, 0, false))).unwrap(),
        b"avif"
    );
    assert_eq!(kept.next, MAX_PREVIEW_CLIPS as u32 + 2);
}

#[cfg(feature = "runtime-media-analysis")]
mod made {
    use super::*;
    use crate::transcoding::jobs::SourceExtent;

    /// Store the navigation of a disc of `count` titles, each of the stream
    /// file, and make the folder of the import's previews.
    fn keep_titles(harness: &Harness, count: u32) {
        let folder = harness.import_folder();
        let nav = folder.join(NAV_FOLDER);
        let mut files = vec![ListedFile {
            path: STREAM.into(),
            length: STREAM_LENGTH,
            navigation: false,
        }];
        for (path, bytes) in crate::optical::titles::tests::titles_of_one_clip(count) {
            let file = nav.join(&path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, &bytes).unwrap();
            files.push(ListedFile {
                path,
                length: bytes.len() as u64,
                navigation: true,
            });
        }
        std::fs::write(
            nav.join(LISTING_FILE),
            serde_json::to_vec(&Listing { files }).unwrap(),
        )
        .unwrap();
        std::fs::create_dir_all(folder.join(PREVIEWS_FOLDER)).unwrap();
    }

    /// The scrub strip of the title `number` of [`keep_titles`], from 0. Its
    /// title is too short for more than one frame, so it is one file.
    fn strip_of(number: u32) -> OpticalPreviewRequest {
        OpticalPreviewRequest::ScrubStrip {
            title_id: format!("{:05}", number + 1),
        }
    }

    #[tokio::test]
    async fn a_strip_is_made_received_and_served_by_number() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(asked.state, OpticalPreviewState::Running);
        let (worker, start) = harness.link.started.lock().unwrap()[0].clone();
        assert_eq!(worker, WORKER);
        assert!(is_preview_job(&start.job_id));
        assert_eq!(start.spec.kind, command::PassKind::Stills);
        assert_eq!(start.spec.stills.as_ref().unwrap().frames, vec![0]);
        assert!(start.spec.validate().is_ok());
        assert_eq!(
            start.source,
            TranscodeSource::Extents(vec![SourceExtent {
                path: folder.join("tree").join(STREAM),
                offset: 0,
                length: STREAM_LENGTH,
            }])
        );
        // Asked again while it runs, the same preview answers.
        let again = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(again.number, asked.number);
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);

        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        // Not an AVIF: refused, and left for the link to remove.
        let bad = uploads.join("r1-s0.avif");
        std::fs::write(&bad, b"not a picture").unwrap();
        assert!(
            !harness
                .app
                .record_optical_preview_file(WORKER, &start.job_id, target, &bad, 13)
                .await
        );
        // A JPEG, or an ISO file of another brand, is not a still either.
        for other in [
            &b"\xff\xd8\xff\xe0 synthetic"[..],
            &b"\x00\x00\x00\x1cftypisom synthetic"[..],
        ] {
            std::fs::write(&bad, other).unwrap();
            assert!(
                !harness
                    .app
                    .record_optical_preview_file(WORKER, &start.job_id, target, &bad, 22)
                    .await
            );
        }
        // Another worker's upload is not wanted.
        let avif = drawable();
        std::fs::write(&bad, &avif).unwrap();
        assert!(
            !harness
                .app
                .record_optical_preview_file("other", &start.job_id, target, &bad, 13)
                .await
        );
        // A target the pass does not write is not wanted.
        assert!(
            !harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    Target::Still {
                        run: PREVIEW_RUN,
                        index: 1,
                    },
                    &bad,
                    13,
                )
                .await
        );
        assert!(
            harness
                .app
                .record_optical_preview_file(WORKER, &start.job_id, target, &bad, avif.len() as u64)
                .await
        );
        let answer = harness
            .app
            .optical_preview_pass_ended(
                WORKER,
                &start.job_id,
                &pass_end(TranscodePassOutcome::Done),
            )
            .await;
        assert_eq!(answer, TranscodeRunAnswer::Nothing);
        assert_eq!(
            *harness.link.stopped.lock().unwrap(),
            [(WORKER.to_owned(), start.job_id.clone())]
        );
        assert!(!uploads.exists());

        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(previews.len(), 1);
        assert_eq!(previews[0].state, OpticalPreviewState::Ready);
        assert_eq!(previews[0].files, vec![avif.len() as u64]);
        let file = harness
            .app
            .optical_preview_file(&harness.admin, IMPORT_ID, asked.number, 0)
            .await
            .unwrap();
        assert_eq!(file.media_type, "image/avif");
        assert_eq!(std::fs::read(&file.path).unwrap(), avif);
        assert!(file.path.starts_with(folder.join(PREVIEWS_FOLDER)));
        for (number, index) in [
            (asked.number, 1),
            (asked.number + 1, 0),
            (u32::MAX, u32::MAX),
        ] {
            let error = harness
                .app
                .optical_preview_file(&harness.admin, IMPORT_ID, number, index)
                .await
                .unwrap_err();
            assert_eq!(
                error.reason(),
                Some(refusal::OpticalReason::PreviewNotFound.code())
            );
        }
        // Kept, it is answered without another pass.
        let kept = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(kept.state, OpticalPreviewState::Ready);
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    /// A worker drops a preview only once it is told to: the next one is
    /// pushed after that, and one it refuses all the same waits until the
    /// worker reports the other gone.
    #[tokio::test]
    async fn a_preview_a_busy_worker_refuses_waits_for_the_worker() {
        use crate::optical::test_harness::PreviewCall;
        use crate::transcoding::jobs::TranscodeWorkerRefusal;
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        for title in 0..2 {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                .await
                .unwrap();
        }
        let started = |at: usize| harness.link.started.lock().unwrap()[at].1.job_id.clone();
        let first = started(0);
        harness
            .app
            .optical_preview_pass_ended(WORKER, &first, &pass_end(TranscodePassOutcome::Failed))
            .await;
        let second = started(1);
        assert_eq!(
            *harness.link.calls.lock().unwrap(),
            [
                PreviewCall::Start(first.clone()),
                PreviewCall::Stop(first.clone()),
                PreviewCall::Start(second.clone())
            ]
        );

        harness
            .app
            .transcode_job_refused_by_worker(
                WORKER,
                &second,
                TranscodeWorkerRefusal::HoldsAnother(Some(first.clone())),
            )
            .await
            .unwrap();
        let state = async || {
            harness
                .app
                .optical_previews(&harness.admin, IMPORT_ID)
                .await
                .unwrap()
                .into_iter()
                .find(|preview| preview.request == strip_of(1))
                .unwrap()
        };
        assert_eq!(state().await.state, OpticalPreviewState::Waiting);
        assert!(
            harness
                .app
                .transcode_worker_still_held(WORKER, &[(first.as_str(), None)], true)
                .await
        );
        harness.app.dispatch_optical_previews().await;
        assert_eq!(harness.link.started.lock().unwrap().len(), 2);
        assert!(
            !harness
                .app
                .transcode_worker_still_held(WORKER, &[], true)
                .await
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 3);
        assert_eq!(started(2), second);

        // Refused without end, it ends with a reason of its own.
        for _ in 0..MOST_PREVIEW_REFUSALS {
            harness
                .app
                .optical_preview_pass_ended(
                    WORKER,
                    &second,
                    &pass_end(TranscodePassOutcome::NotHeld),
                )
                .await;
            harness
                .app
                .transcode_worker_still_held(WORKER, &[], true)
                .await;
        }
        let ended = state().await;
        assert_eq!(ended.state, OpticalPreviewState::Failed);
        assert_eq!(
            ended.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::OpticalReason::WorkerBusy.code())
        );
    }

    /// A preview waits while the worker is paused on its machine, and while
    /// it refused one as such a worker with no status since; it starts once a
    /// status says the worker takes work again.
    #[tokio::test]
    async fn a_preview_waits_for_a_paused_worker_and_starts_once_it_is_resumed() {
        use crate::transcoding::jobs::TranscodeWorkerRefusal;
        let harness = Harness::new(OpticalReadPhase::Ready);
        let app = &harness.app;
        harness.link.workers.lock().unwrap().push(WORKER.into());
        harness.link.paused.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        let asked = app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(asked.state, OpticalPreviewState::Waiting);
        app.dispatch_optical_previews().await;
        let started = || harness.link.started.lock().unwrap().len();
        assert_eq!(started(), 0);

        harness.link.paused.lock().unwrap().clear();
        app.transcode_worker_status_taken(WORKER, true).await;
        assert_eq!(started(), 1);

        // Paused as it was given the preview: its refusal comes first.
        let job = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        app.transcode_job_refused_by_worker(WORKER, &job, TranscodeWorkerRefusal::Unavailable)
            .await
            .unwrap();
        let state = async || {
            app.optical_previews(&harness.admin, IMPORT_ID)
                .await
                .unwrap()[0]
                .state
        };
        app.optical_preview_still_held(WORKER, &[]).await;
        app.dispatch_optical_previews().await;
        assert_eq!(started(), 1);
        assert_eq!(state().await, OpticalPreviewState::Waiting);

        app.transcode_worker_status_taken(WORKER, true).await;
        assert_eq!(started(), 2);
        assert_eq!(state().await, OpticalPreviewState::Running);
    }

    #[tokio::test]
    async fn one_import_has_at_most_four_previews_open_and_one_runs_per_worker() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 6);
        let mut states = Vec::new();
        for title in 0..MAX_OPEN_PREVIEWS_PER_IMPORT as u32 {
            states.push(
                harness
                    .app
                    .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                    .await
                    .unwrap()
                    .state,
            );
        }
        assert_eq!(states[0], OpticalPreviewState::Running);
        assert!(
            states[1..]
                .iter()
                .all(|state| *state == OpticalPreviewState::Waiting)
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
        let error = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(5))
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(refusal::OpticalReason::PreviewLimit.code())
        );

        // The running one fails on its worker; the next starts there.
        let first = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        harness
            .app
            .optical_preview_pass_ended(WORKER, &first, &pass_end(TranscodePassOutcome::Failed))
            .await;
        assert_eq!(harness.link.started.lock().unwrap().len(), 2);
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        let failed: Vec<_> = previews
            .iter()
            .filter(|preview| preview.state == OpticalPreviewState::Failed)
            .collect();
        assert_eq!(failed.len(), 1);
        assert_eq!(
            failed[0].reason.as_ref().map(|reason| reason.code()),
            Some("PASS_DONE")
        );
        // A failed preview no longer counts against the import.
        harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(5))
            .await
            .unwrap();
    }

    /// A preview whose pass failed on a fault ffmpeg named keeps the
    /// fault's own reason, which the web says in the viewer's language.
    #[tokio::test]
    async fn a_preview_that_failed_on_a_seek_keeps_the_seeks_reason() {
        use crate::transcoding::jobs::refusal as job_refusal;
        for code in [
            job_refusal::JobReason::InputSeekFailed.code(),
            job_refusal::JobReason::InputSeekLandedLate.code(),
        ] {
            let harness = Harness::new(OpticalReadPhase::Ready);
            harness.link.workers.lock().unwrap().push(WORKER.into());
            store_listing(&harness);
            keep_titles(&harness, 1);
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
                .await
                .unwrap();
            let job = harness.link.started.lock().unwrap()[0].1.job_id.clone();
            let mut end = pass_end(TranscodePassOutcome::Failed);
            end.code = crate::transcoding::jobs::refusal::PassEndCode::parse(code).unwrap();
            harness
                .app
                .optical_preview_pass_ended(WORKER, &job, &end)
                .await;
            let previews = harness
                .app
                .optical_previews(&harness.admin, IMPORT_ID)
                .await
                .unwrap();
            assert_eq!(previews.len(), 1);
            assert_eq!(previews[0].state, OpticalPreviewState::Failed);
            assert_eq!(
                previews[0].reason.as_ref().map(|reason| reason.code()),
                Some(code)
            );
        }
    }

    /// A preview its worker refused because of its ffmpeg says so in the
    /// area's own reason, not as a guard of the pass.
    #[tokio::test]
    async fn a_preview_refused_for_the_ffmpeg_build_says_so() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        let job = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        let mut end = pass_end(TranscodePassOutcome::Failed);
        end.guard = Some(crate::transcoding::jobs::TranscodePassGuard::of(
            scryer_transcode_command::codes::FFMPEG_BUILD.to_string(),
        ));
        harness
            .app
            .optical_preview_pass_ended(WORKER, &job, &end)
            .await;
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(
            previews[0].reason.as_ref().map(|reason| reason.code()),
            Some(refusal::OpticalReason::WorkerFfmpegUnsupported.code())
        );
    }

    /// A preview whose pass failed keeps the end's code and says it in one
    /// warning, without the worker's own words.
    #[tokio::test]
    async fn a_failed_preview_keeps_and_logs_how_its_pass_ended() {
        use crate::lib_tests::security_auth::CapturedEvents;
        for (outcome, code, reason) in [
            (
                TranscodePassOutcome::Failed,
                "PASS_FFMPEG_FAILED",
                "PASS_FFMPEG_FAILED",
            ),
            // The stored reason stands for several ends; the log names the one.
            (
                TranscodePassOutcome::Cancelled,
                "PASS_CANCELLED",
                refusal::OpticalReason::WorkerDisconnected.code(),
            ),
        ] {
            let harness = Harness::new(OpticalReadPhase::Ready);
            harness.link.workers.lock().unwrap().push(WORKER.into());
            store_listing(&harness);
            keep_titles(&harness, 1);
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
                .await
                .unwrap();
            let job = harness.link.started.lock().unwrap()[0].1.job_id.clone();
            let mut end = pass_end(outcome);
            end.code = crate::transcoding::jobs::refusal::PassEndCode::parse(code).unwrap();
            end.detail = "synthetic worker words".into();

            // The test runtime is single-threaded, so the thread-local
            // default subscriber sees every event the end emits.
            let captured = CapturedEvents::default();
            let guard = tracing::subscriber::set_default(captured.clone());
            harness
                .app
                .optical_preview_pass_ended(WORKER, &job, &end)
                .await;
            drop(guard);

            let previews = harness
                .app
                .optical_previews(&harness.admin, IMPORT_ID)
                .await
                .unwrap();
            assert_eq!(previews[0].state, OpticalPreviewState::Failed);
            assert_eq!(
                previews[0].reason.as_ref().map(|reason| reason.code()),
                Some(reason)
            );

            let events = captured.0.lock().unwrap().clone();
            let failures = events
                .iter()
                .filter(|fields| {
                    fields.get("message").map(String::as_str) == Some("an optical preview failed")
                })
                .collect::<Vec<_>>();
            assert_eq!(failures.len(), 1, "one line: {events:?}");
            let field = |name: &str| failures[0].get(name).map(String::as_str);
            assert_eq!(field("level"), Some("WARN"));
            assert_eq!(field("end"), Some(code));
            assert_eq!(field("reason"), Some(reason));
            assert_eq!(field("job_id"), Some(job.as_str()));
            assert!(
                !failures[0]
                    .values()
                    .any(|value| value.contains("synthetic worker words"))
            );
        }
    }

    #[tokio::test]
    async fn waiting_previews_fail_when_no_worker_makes_previews_any_more() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        for title in 0..2 {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                .await
                .unwrap();
        }
        harness.link.workers.lock().unwrap().clear();
        harness.app.dispatch_optical_previews().await;
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        let reasons: Vec<_> = previews
            .iter()
            .map(|preview| {
                (
                    preview.state,
                    preview.reason.as_ref().map(|reason| reason.code()),
                )
            })
            .collect();
        assert_eq!(
            reasons,
            vec![
                (
                    OpticalPreviewState::Failed,
                    Some(refusal::OpticalReason::WorkerDisconnected.code())
                ),
                (
                    OpticalPreviewState::Failed,
                    Some(refusal::OpticalReason::PreviewUnavailable.code())
                ),
            ]
        );
    }

    #[tokio::test]
    async fn the_previews_go_with_the_import_folder_and_neighbours_stay() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        keep_finished_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            KeptPreview {
                number: 0,
                request: strip_of(0),
                files: vec![4],
                pictures: KeptPictures::Drawable,
            },
        )
        .unwrap();
        std::fs::write(folder.join(PREVIEWS_FOLDER).join("0-0.avif"), b"avif").unwrap();
        let neighbour_id = "5a6b7c8d-1e2f-4a3b-9c4d-5e6f7a8b9c0d";
        let neighbour =
            folder::create_import_folder_blocking(harness.scratch(), neighbour_id).unwrap();
        std::fs::create_dir_all(neighbour.join(PREVIEWS_FOLDER)).unwrap();
        std::fs::write(neighbour.join(PREVIEWS_FOLDER).join("0-0.avif"), b"kept").unwrap();
        // A job folder of the transcode scratch beside the optical folder.
        let job = harness
            .scratch()
            .join(format!("{PREVIEW_JOB_PREFIX}{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&job).unwrap();
        std::fs::write(job.join("unrelated.bin"), b"kept").unwrap();

        folder::remove_import_folder_blocking(harness.scratch(), IMPORT_ID).unwrap();
        assert!(!folder.exists());
        assert_eq!(
            std::fs::read(neighbour.join(PREVIEWS_FOLDER).join("0-0.avif")).unwrap(),
            b"kept"
        );

        // A job's own cleanup removes only the names the link builds there.
        std::fs::write(job.join("r1-s0.avif"), b"avif").unwrap();
        std::fs::write(job.join("r1-s1.part"), b"part").unwrap();
        remove_job_files_blocking(
            harness.scratch(),
            job.file_name().unwrap().to_str().unwrap(),
            2,
            false,
        );
        assert!(!job.join("r1-s0.avif").exists());
        assert!(!job.join("r1-s1.part").exists());
        assert_eq!(std::fs::read(job.join("unrelated.bin")).unwrap(), b"kept");
    }

    /// The stored state of each preview, in request order.
    fn stored(harness: &Harness) -> Vec<(OpticalPreviewState, Option<String>)> {
        harness
            .imports
            .previews
            .lock()
            .unwrap()
            .iter()
            .map(|preview| {
                let reason = preview
                    .reason
                    .as_ref()
                    .map(|reason| reason.code().to_owned());
                (preview.state, reason)
            })
            .collect()
    }

    #[tokio::test]
    async fn previews_open_at_a_restart_end_and_what_their_uploads_left_goes() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        let mut asked = Vec::new();
        for title in 0..2 {
            asked.push(
                harness
                    .app
                    .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(
            asked
                .iter()
                .map(|preview| preview.state)
                .collect::<Vec<_>>(),
            [OpticalPreviewState::Running, OpticalPreviewState::Waiting]
        );
        assert_eq!(
            stored(&harness),
            [
                (OpticalPreviewState::Running, None),
                (OpticalPreviewState::Waiting, None)
            ]
        );
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        std::fs::write(uploads.join("r1-s0.part"), b"part").unwrap();
        std::fs::write(uploads.join("unrelated.bin"), b"kept").unwrap();

        // A new process holds nothing in memory.
        harness.app.optical_previews_state().lock().clear();
        harness.app.restore_optical_previews().await;

        let disconnected = Some(refusal::OpticalReason::WorkerDisconnected.code().to_owned());
        assert_eq!(
            stored(&harness),
            [
                (OpticalPreviewState::Failed, disconnected.clone()),
                (OpticalPreviewState::Failed, disconnected.clone())
            ]
        );
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(
            previews
                .iter()
                .map(|preview| {
                    let reason = preview
                        .reason
                        .as_ref()
                        .map(|reason| reason.code().to_owned());
                    (preview.number, preview.state, reason)
                })
                .collect::<Vec<_>>(),
            [
                (
                    asked[0].number,
                    OpticalPreviewState::Failed,
                    disconnected.clone()
                ),
                (asked[1].number, OpticalPreviewState::Failed, disconnected)
            ]
        );
        assert!(!uploads.join("r1-s0.part").exists());
        assert_eq!(
            std::fs::read(uploads.join("unrelated.bin")).unwrap(),
            b"kept"
        );

        // Asked again, a preview starts afresh and its failure is forgotten.
        let again = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(again.state, OpticalPreviewState::Running);
        assert_eq!(harness.imports.previews.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn a_preview_not_done_by_its_deadline_ends_and_no_open_preview_means_no_wake() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        assert_eq!(
            harness
                .app
                .end_lapsed_optical_previews(chrono::Utc::now())
                .await,
            None
        );
        let before = chrono::Utc::now();
        harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        let deadline = harness
            .app
            .end_lapsed_optical_previews(before)
            .await
            .expect("the open preview's deadline");
        let lifetime = chrono::Duration::from_std(PREVIEW_DEADLINE).unwrap();
        assert!(deadline >= before + lifetime);
        assert_eq!(stored(&harness), [(OpticalPreviewState::Running, None)]);

        assert_eq!(
            harness.app.end_lapsed_optical_previews(deadline).await,
            None
        );
        // The deadline has its own reason.
        assert_eq!(
            stored(&harness),
            [(
                OpticalPreviewState::Failed,
                Some(refusal::OpticalReason::PreviewTimedOut.code().to_owned())
            )]
        );
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(previews[0].state, OpticalPreviewState::Failed);
        assert_eq!(
            previews[0].reason.as_ref().map(|reason| reason.code()),
            Some(refusal::OpticalReason::PreviewTimedOut.code())
        );
    }

    #[tokio::test]
    async fn a_finished_preview_leaves_the_store_and_the_import_folder_takes_the_rest() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        for title in 0..2 {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                .await
                .unwrap();
        }
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let file = uploads.join("r1-s0.avif");
        let avif = drawable();
        std::fs::write(&file, &avif).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        assert!(
            harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    target,
                    &file,
                    avif.len() as u64
                )
                .await
        );
        harness
            .app
            .optical_preview_pass_ended(
                WORKER,
                &start.job_id,
                &pass_end(TranscodePassOutcome::Done),
            )
            .await;
        // The finished one went to previews.json; the second now runs.
        assert_eq!(stored(&harness), [(OpticalPreviewState::Running, None)]);

        harness.app.remove_optical_folder(IMPORT_ID).await;
        assert!(harness.imports.previews.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_new_preview_drops_the_oldest_kept_ones_and_their_files_to_fit() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        let previews = folder.join(PREVIEWS_FOLDER);
        let strip = |number: u32, size: u64| KeptPreview {
            number,
            request: OpticalPreviewRequest::ScrubStrip {
                // Titles of their own, so none is the preview asked for.
                title_id: format!("0010{number}"),
            },
            files: vec![size],
            pictures: KeptPictures::Drawable,
        };
        // The oldest alone leaves no room for a new preview's budget.
        for (number, size) in [(0, MAX_IMPORT_PREVIEW_BYTES - STILLS_BUDGET + 1), (1, 4)] {
            std::fs::write(previews.join(preview_file_name(number, 0, false)), b"avif").unwrap();
            keep_finished_blocking(
                &harness.previews(),
                harness.scratch(),
                IMPORT_ID,
                strip(number, size),
            )
            .unwrap();
        }
        std::fs::write(previews.join("unrelated.avif"), b"kept").unwrap();

        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(asked.state, OpticalPreviewState::Running);
        assert_eq!(asked.number, 2);
        let kept = kept(&harness);
        assert_eq!(
            kept.ready
                .iter()
                .map(|kept| kept.number)
                .collect::<Vec<_>>(),
            [1]
        );
        assert!(!previews.join(preview_file_name(0, 0, false)).exists());
        assert_eq!(
            std::fs::read(previews.join(preview_file_name(1, 0, false))).unwrap(),
            b"avif"
        );
        assert_eq!(
            std::fs::read(previews.join("unrelated.avif")).unwrap(),
            b"kept"
        );
    }

    #[tokio::test]
    async fn a_pass_done_without_all_its_files_fails_and_its_files_go() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        let previews = folder.join(PREVIEWS_FOLDER);
        std::fs::write(previews.join("unrelated.avif"), b"kept").unwrap();
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        // A pass that writes two files, of which one arrives.
        harness
            .app
            .optical_previews_state()
            .lock()
            .iter_mut()
            .find(|open| open.job_id == start.job_id)
            .unwrap()
            .expected = 2;
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let avif = drawable();
        let file = uploads.join("r1-s0.avif");
        std::fs::write(&file, &avif).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        assert!(
            harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    target,
                    &file,
                    avif.len() as u64
                )
                .await
        );
        let moved = previews.join(preview_file_name(asked.number, 0, false));
        assert!(moved.exists());
        harness
            .app
            .optical_preview_pass_ended(
                WORKER,
                &start.job_id,
                &pass_end(TranscodePassOutcome::Done),
            )
            .await;

        assert_eq!(
            stored(&harness),
            [(
                OpticalPreviewState::Failed,
                Some(refusal::OpticalReason::ReadIncomplete.code().to_owned())
            )]
        );
        assert!(kept(&harness).ready.is_empty());
        assert!(!moved.exists());
        assert_eq!(
            std::fs::read(previews.join("unrelated.avif")).unwrap(),
            b"kept"
        );
        assert!(
            harness
                .app
                .optical_preview_file(&harness.admin, IMPORT_ID, asked.number, 0)
                .await
                .is_err()
        );
        // Asked again, it is made afresh under a new number.
        let again = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(again.state, OpticalPreviewState::Running);
        assert_ne!(again.number, asked.number);
        assert_eq!(harness.link.started.lock().unwrap().len(), 2);
    }

    /// Ask for two previews, the first running on the worker with a partial
    /// upload beside an unrelated file; returns the running job's id.
    async fn two_open(harness: &Harness) -> String {
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(harness);
        keep_titles(harness, 2);
        for title in 0..2 {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
                .await
                .unwrap();
        }
        let job_id = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        let uploads = harness.scratch().join(&job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        std::fs::write(uploads.join("r1-s0.part"), b"part").unwrap();
        std::fs::write(uploads.join("unrelated.bin"), b"kept").unwrap();
        job_id
    }

    /// The running pass was stopped on its worker, what its upload left
    /// went, and nothing of the import is open or started after it.
    fn ended(harness: &Harness, job_id: &str) {
        assert_eq!(
            *harness.link.stopped.lock().unwrap(),
            [(WORKER.to_owned(), job_id.to_owned())]
        );
        let uploads = harness.scratch().join(job_id);
        assert!(!uploads.join("r1-s0.part").exists());
        assert_eq!(
            std::fs::read(uploads.join("unrelated.bin")).unwrap(),
            b"kept"
        );
        assert!(
            !harness
                .app
                .optical_previews_state()
                .lock()
                .iter()
                .any(|open| open.is_open())
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn an_ending_import_ends_its_previews_with_its_reason() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let job_id = two_open(&harness).await;
        harness
            .app
            .end_optical_previews_of(IMPORT_ID, refusal::OpticalReason::CopyExpired)
            .await;
        let expired = Some(refusal::OpticalReason::CopyExpired.code().to_owned());
        assert_eq!(
            stored(&harness),
            [
                (OpticalPreviewState::Failed, expired.clone()),
                (OpticalPreviewState::Failed, expired)
            ]
        );
        ended(&harness, &job_id);
    }

    #[tokio::test]
    async fn a_cancelled_import_ends_its_previews() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let job_id = two_open(&harness).await;
        harness
            .app
            .cancel_optical_import(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        ended(&harness, &job_id);
        assert!(harness.imports.previews.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_expired_import_ends_its_previews() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let job_id = two_open(&harness).await;
        harness
            .imports
            .lapsed
            .store(true, std::sync::atomic::Ordering::SeqCst);
        harness.app.expire_optical_imports().await;
        ended(&harness, &job_id);
        assert!(harness.imports.previews.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_restart_removes_the_files_running_previews_moved_and_keeps_the_rest() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let job_id = two_open(&harness).await;
        let folder = folder::import_folder(harness.scratch(), IMPORT_ID).unwrap();
        let previews = folder.join(PREVIEWS_FOLDER);
        // The running preview had moved its first file in.
        let avif = drawable();
        let upload = harness.scratch().join(&job_id).join("r1-s0.avif");
        std::fs::write(&upload, &avif).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        assert!(
            harness
                .app
                .record_optical_preview_file(WORKER, &job_id, target, &upload, avif.len() as u64)
                .await
        );
        let running = harness.app.optical_previews_state().lock()[0].number;
        let moved = previews.join(preview_file_name(running, 0, false));
        assert!(moved.is_file());
        // A kept still and a kept clip, a built name no preview has, and
        // names Scryer does not build.
        let strip = KeptPreview {
            number: 40,
            request: OpticalPreviewRequest::ScrubStrip {
                title_id: "00001".into(),
            },
            files: vec![4, 4],
            pictures: KeptPictures::Drawable,
        };
        let clip = KeptPreview {
            number: 41,
            request: OpticalPreviewRequest::Clip {
                title_id: "00001".into(),
                start_ms: 0,
            },
            files: vec![3],
            pictures: KeptPictures::Drawable,
        };
        let kept_names = [
            preview_file_name(40, 0, false),
            preview_file_name(40, 1, false),
            preview_file_name(41, 0, true),
        ];
        for name in &kept_names {
            std::fs::write(previews.join(name), b"kept").unwrap();
        }
        for kept in [strip, clip] {
            keep_finished_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, kept)
                .unwrap();
        }
        let orphan = previews.join(preview_file_name(90, 2, false));
        std::fs::write(&orphan, b"left").unwrap();
        let neighbours = [
            "unrelated.avif",
            "07-0.avif",
            "40-0.avif.part",
            "90.mp4.bak",
        ];
        for name in neighbours {
            std::fs::write(previews.join(name), b"kept").unwrap();
        }
        let menu_pictures = previews.join(crate::optical::menu::MENU_FOLDER);
        std::fs::create_dir_all(&menu_pictures).unwrap();
        // A picture of the menu, and one under a preview's own name.
        for name in ["picture.webp", "40-0.avif"] {
            std::fs::write(menu_pictures.join(name), b"drawn").unwrap();
        }
        let index_before = std::fs::read(previews.join(PREVIEW_INDEX_FILE)).unwrap();

        // A new process holds nothing in memory.
        harness.app.optical_previews_state().lock().clear();
        harness.previews().kept.forget(IMPORT_ID);
        harness.app.restore_optical_previews().await;

        assert!(!moved.exists());
        assert!(!orphan.exists());
        for name in kept_names.iter().map(String::as_str).chain(neighbours) {
            assert_eq!(
                std::fs::read(previews.join(name)).unwrap(),
                b"kept",
                "{name}"
            );
        }
        for name in ["picture.webp", "40-0.avif"] {
            assert_eq!(std::fs::read(menu_pictures.join(name)).unwrap(), b"drawn");
        }
        assert_eq!(
            std::fs::read(previews.join(PREVIEW_INDEX_FILE)).unwrap(),
            index_before
        );
        assert_eq!(
            kept(&harness)
                .ready
                .iter()
                .map(|kept| kept.number)
                .collect::<Vec<_>>(),
            [40, 41]
        );
    }

    fn writes(harness: &Harness) -> usize {
        harness
            .imports
            .writes
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    #[tokio::test]
    async fn the_previews_an_import_ends_are_stored_in_one_write() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        two_open(&harness).await;
        let before = writes(&harness);
        harness
            .app
            .end_optical_previews_of(IMPORT_ID, refusal::OpticalReason::CopyExpired)
            .await;
        // Both ends in one write; the dispatch after has nothing to start.
        assert_eq!(writes(&harness), before + 1);
    }

    /// Close the import's row, as a cancel, an expiry or a completion does
    /// before its folder goes.
    fn close_row(harness: &Harness) {
        harness.imports.row.lock().unwrap().as_mut().unwrap().state =
            scryer_domain::OpticalImportState::Cancelled;
    }

    #[tokio::test]
    async fn a_closed_import_takes_no_preview_and_its_folder_is_left_alone() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        let index = std::fs::read(folder.join(PREVIEWS_FOLDER).join(PREVIEW_INDEX_FILE)).ok();
        close_row(&harness);
        let error = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::ImportEnded.code())
        );
        assert!(harness.link.started.lock().unwrap().is_empty());
        assert!(harness.imports.previews.lock().unwrap().is_empty());
        assert_eq!(
            std::fs::read(folder.join(PREVIEWS_FOLDER).join(PREVIEW_INDEX_FILE)).ok(),
            index
        );
        assert_eq!(harness.previews().folders.held(), 0);
    }

    #[tokio::test]
    async fn a_request_waiting_on_a_removal_finds_the_import_closed() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        // A removal holds the import's folder while the request comes.
        let removing = harness.previews().folders.lock(IMPORT_ID).await;
        let (app, admin) = (harness.app.clone(), harness.admin.clone());
        let request = tokio::spawn(async move {
            app.request_optical_title_preview(&admin, IMPORT_ID, strip_of(0))
                .await
        });
        close_row(&harness);
        drop(removing);
        let error = tokio::time::timeout(std::time::Duration::from_secs(60), request)
            .await
            .expect("the request ends once the removal lets go")
            .unwrap()
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::ImportEnded.code())
        );
        assert!(harness.link.started.lock().unwrap().is_empty());
        assert!(harness.imports.previews.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_removed_folder_leaves_nothing_of_its_previews_in_memory() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        two_open(&harness).await;
        close_row(&harness);
        harness.app.remove_optical_folder(IMPORT_ID).await;
        assert!(harness.app.optical_previews_state().lock().is_empty());
        assert!(harness.imports.previews.lock().unwrap().is_empty());
        assert_eq!(harness.previews().folders.held(), 0);
    }

    #[tokio::test]
    async fn work_in_another_imports_folder_does_not_hold_up_a_removal() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        two_open(&harness).await;
        close_row(&harness);
        let previews = harness.previews();
        let _other = previews
            .folders
            .lock("5a6b7c8d-1e2f-4a3b-9c4d-5e6f7a8b9c0d")
            .await;
        tokio::time::timeout(
            std::time::Duration::from_secs(60),
            harness.app.remove_optical_folder(IMPORT_ID),
        )
        .await
        .expect("the removal does not wait on another import's work");
        assert!(
            !folder::import_folder(harness.scratch(), IMPORT_ID)
                .unwrap()
                .exists()
        );
    }

    #[tokio::test]
    async fn a_file_that_arrives_as_its_preview_ends_is_not_kept() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_titles(&harness, 1);
        let previews = folder.join(PREVIEWS_FOLDER);
        std::fs::write(previews.join("unrelated.avif"), b"kept").unwrap();
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        let neighbour = previews.join(preview_file_name(asked.number + 1, 0, false));
        std::fs::write(&neighbour, b"kept").unwrap();
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let avif = drawable();
        let file = uploads.join("r1-s0.avif");
        std::fs::write(&file, &avif).unwrap();
        // The deadline ends the preview while its file moves in.
        let state = harness.app.optical_previews_state();
        let job_id = start.job_id.clone();
        *state.after_file_moved.lock().unwrap() = Some(Box::new({
            let state = state.clone();
            move || {
                state.fail(&job_id, &refusal::OpticalReason::PreviewTimedOut.into());
            }
        }));
        assert!(
            !harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    Target::Still {
                        run: PREVIEW_RUN,
                        index: 0,
                    },
                    &file,
                    avif.len() as u64
                )
                .await
        );
        assert!(
            !previews
                .join(preview_file_name(asked.number, 0, false))
                .exists()
        );
        assert!(!file.exists());
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"kept");
        assert_eq!(
            std::fs::read(previews.join("unrelated.avif")).unwrap(),
            b"kept"
        );
        assert_eq!(harness.previews().folders.held(), 0);
    }

    #[tokio::test]
    async fn no_preview_is_asked_for_before_the_restore_has_run() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        harness
            .previews()
            .restored
            .store(false, std::sync::atomic::Ordering::SeqCst);
        let error = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::PreviewUnavailable.code())
        );
        assert!(harness.imports.previews.lock().unwrap().is_empty());
        harness.app.restore_optical_previews().await;
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(asked.state, OpticalPreviewState::Running);
    }

    #[tokio::test]
    async fn no_preview_is_asked_for_while_the_host_turned_transcoding_off() {
        let mut harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        harness.app = harness.app.with_test_overrides(|services| {
            services.with_transcoding_disabled_by_environment(true)
        });
        let error = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment.code())
        );
        assert!(harness.link.started.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_serve_read_that_a_removal_overtakes_leaves_nothing_held() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_listing(&harness);
        keep_finished_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            KeptPreview {
                number: 0,
                request: strip_of(0),
                files: vec![4],
                pictures: KeptPictures::Drawable,
            },
        )
        .unwrap();
        let state = harness.app.optical_previews_state();
        // A new process holds nothing in memory.
        state.kept.forget(IMPORT_ID);
        // The folder goes and is forgotten while the serve reads its index.
        let scratch = harness.scratch().to_path_buf();
        *state.during_kept_read.lock().unwrap() = Some(Box::new({
            let state = state.clone();
            move || {
                folder::remove_import_folder_blocking(&scratch, IMPORT_ID).unwrap();
                state.kept.forget(IMPORT_ID);
                state.menus.forget(IMPORT_ID);
            }
        }));
        let error = harness
            .app
            .optical_preview_file(&harness.admin, IMPORT_ID, 0, 0)
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::PreviewNotFound.code())
        );
        assert!(state.kept.get(IMPORT_ID).is_none());
        // A serve after the folder went holds nothing either.
        assert!(
            harness
                .app
                .optical_preview_file(&harness.admin, IMPORT_ID, 0, 0)
                .await
                .is_err()
        );
        assert!(state.kept.get(IMPORT_ID).is_none());
    }

    /// Keep one preview per entry of `stored`, numbered in order, as a
    /// version that did not look at stills kept them: strips of one file
    /// each, and an index that says nothing of them.
    fn keep_unchecked(harness: &Harness, stored: &[Vec<u8>]) -> PathBuf {
        let previews = previews_folder(harness.scratch(), IMPORT_ID).unwrap();
        std::fs::create_dir_all(&previews).unwrap();
        let mut ready = Vec::new();
        for (number, bytes) in (0_u32..).zip(stored) {
            std::fs::write(previews.join(preview_file_name(number, 0, false)), bytes).unwrap();
            ready.push(KeptPreview {
                number,
                request: strip_of(number),
                files: vec![bytes.len() as u64],
                pictures: KeptPictures::Unchecked,
            });
        }
        let index = KeptPreviews {
            next: ready.len() as u32,
            ready,
        };
        let mut index = serde_json::to_value(&index).unwrap();
        for entry in index["ready"].as_array_mut().unwrap() {
            assert_eq!(
                entry.as_object_mut().unwrap().remove("pictures"),
                Some("unchecked".into())
            );
        }
        std::fs::write(
            previews.join(PREVIEW_INDEX_FILE),
            serde_json::to_vec(&index).unwrap(),
        )
        .unwrap();
        harness.previews().kept.forget(IMPORT_ID);
        previews
    }

    /// Put the disc's stream file where a read keeps it.
    fn keep_copy(harness: &Harness) {
        let stream = folder::tree_folder(harness.scratch(), IMPORT_ID)
            .unwrap()
            .join(STREAM);
        std::fs::create_dir_all(stream.parent().unwrap()).unwrap();
        std::fs::write(stream, vec![0_u8; STREAM_LENGTH as usize]).unwrap();
    }

    async fn listed(harness: &Harness) -> Vec<OpticalPreview> {
        harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap()
    }

    fn pictures(harness: &Harness) -> Vec<(u32, KeptPictures)> {
        kept(harness)
            .ready
            .iter()
            .map(|kept| (kept.number, kept.pictures))
            .collect()
    }

    #[test]
    fn what_was_found_of_a_preview_is_stored_as_its_code() {
        for pictures in KeptPictures::ALL {
            let stored = serde_json::to_value(pictures).unwrap();
            assert_eq!(stored, pictures.code());
            assert_eq!(
                serde_json::from_value::<KeptPictures>(stored).unwrap(),
                pictures
            );
        }
        // One of another version is looked at again.
        assert_eq!(
            serde_json::from_value::<KeptPictures>("later".into()).unwrap(),
            KeptPictures::Unchecked
        );
    }

    #[tokio::test]
    async fn listing_makes_an_undrawable_preview_again_and_leaves_its_neighbours() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        keep_copy(&harness);
        let previews = keep_unchecked(&harness, &[drawable(), undrawable()]);
        // Files that are not the broken preview's own, some nearly so.
        let neighbours = [
            "unrelated.avif",
            "1-1.avif",
            "1.mp4",
            "01-0.avif",
            "11-0.avif",
        ];
        for name in neighbours {
            std::fs::write(previews.join(name), undrawable()).unwrap();
        }

        let shown = listed(&harness).await;
        assert_eq!(
            shown
                .iter()
                .map(|preview| (preview.number, preview.request.clone(), preview.state))
                .collect::<Vec<_>>(),
            [
                (0, strip_of(0), OpticalPreviewState::Ready),
                (2, strip_of(1), OpticalPreviewState::Running),
            ]
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
        assert_eq!(
            pictures(&harness),
            [(0, KeptPictures::Drawable), (1, KeptPictures::Undrawable)]
        );
        // Only the broken preview's own file went.
        assert!(!previews.join("1-0.avif").exists());
        assert_eq!(
            std::fs::read(previews.join("0-0.avif")).unwrap(),
            drawable()
        );
        for name in neighbours {
            assert_eq!(
                std::fs::read(previews.join(name)).unwrap(),
                undrawable(),
                "{name}"
            );
        }
        assert!(previews.join(PREVIEW_INDEX_FILE).exists());
        // Read again while it is made, nothing more is asked for.
        assert_eq!(listed(&harness).await, shown);
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);

        // Its new files arrive: the broken one leaves the index.
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let file = uploads.join("r1-s0.avif");
        std::fs::write(&file, drawable()).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        assert!(
            harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    target,
                    &file,
                    drawable().len() as u64
                )
                .await
        );
        harness
            .app
            .optical_preview_pass_ended(
                WORKER,
                &start.job_id,
                &pass_end(TranscodePassOutcome::Done),
            )
            .await;
        assert_eq!(
            pictures(&harness),
            [(0, KeptPictures::Drawable), (2, KeptPictures::Drawable)]
        );
        assert!(
            listed(&harness)
                .await
                .iter()
                .all(|preview| preview.state == OpticalPreviewState::Ready)
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_preview_is_looked_at_once() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        keep_copy(&harness);
        let previews = keep_unchecked(&harness, &[drawable()]);
        assert_eq!(listed(&harness).await[0].state, OpticalPreviewState::Ready);
        assert_eq!(pictures(&harness), [(0, KeptPictures::Drawable)]);

        // A second look would find this one broken.
        std::fs::write(previews.join("0-0.avif"), undrawable()).unwrap();
        // The answer outlives the process: it is in the index.
        harness.previews().kept.forget(IMPORT_ID);
        assert_eq!(listed(&harness).await[0].state, OpticalPreviewState::Ready);
        assert!(
            harness
                .app
                .optical_preview_file(&harness.admin, IMPORT_ID, 0, 0)
                .await
                .is_ok()
        );
        assert_eq!(pictures(&harness), [(0, KeptPictures::Drawable)]);
        assert!(harness.link.started.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn serving_looks_at_the_asked_preview_alone_and_refuses_an_undrawable_one() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_listing(&harness);
        let previews = keep_unchecked(&harness, &[undrawable(), undrawable(), drawable()]);
        let serve = |number| {
            harness
                .app
                .optical_preview_file(&harness.admin, IMPORT_ID, number, 0)
        };
        for _ in 0..2 {
            assert_eq!(
                serve(0).await.unwrap_err().reason(),
                Some(refusal::OpticalReason::PreviewNotFound.code())
            );
        }
        assert!(serve(2).await.is_ok());
        assert_eq!(
            pictures(&harness),
            [
                (0, KeptPictures::Undrawable),
                (1, KeptPictures::Unchecked),
                (2, KeptPictures::Drawable)
            ]
        );
        assert!(!previews.join("0-0.avif").exists());
        assert!(previews.join("1-0.avif").exists());
        // Serving asks for nothing.
        assert!(harness.link.started.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_request_makes_an_undrawable_preview_again_and_answers_a_good_one() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        keep_copy(&harness);
        keep_unchecked(&harness, &[drawable(), undrawable()]);
        let ask = |title| {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(title))
        };
        let good = ask(0).await.unwrap();
        assert_eq!((good.number, good.state), (0, OpticalPreviewState::Ready));
        assert!(harness.link.started.lock().unwrap().is_empty());
        let again = ask(1).await.unwrap();
        assert_eq!(
            (again.number, again.state),
            (2, OpticalPreviewState::Running)
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn an_undrawable_preview_without_the_discs_copy_cannot_be_remade() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 2);
        keep_unchecked(&harness, &[drawable(), undrawable()]);
        let refused = refusal::OpticalReason::PreviewCannotBeRemade;
        let code = refused.code();
        for _ in 0..2 {
            let shown = listed(&harness).await;
            assert_eq!(shown.len(), 2);
            assert_eq!(shown[0].state, OpticalPreviewState::Ready);
            assert_eq!(
                shown[1],
                OpticalPreview {
                    number: 1,
                    request: strip_of(1),
                    state: OpticalPreviewState::Failed,
                    reason: Some(refused.into()),
                    files: vec![],
                }
            );
        }
        let error = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(1))
            .await
            .unwrap_err();
        assert_eq!(error.validation_reason(), Some(code));
        assert!(harness.link.started.lock().unwrap().is_empty());

        // The disc is read again: its copy is back, and so is the preview.
        keep_copy(&harness);
        assert_eq!(
            listed(&harness).await[1].state,
            OpticalPreviewState::Running
        );
    }

    #[tokio::test]
    async fn undrawable_previews_past_the_bound_wait_and_are_asked_for_later() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        let count = MAX_OPEN_PREVIEWS_PER_IMPORT + 2;
        keep_titles(&harness, u32::try_from(count).unwrap());
        keep_copy(&harness);
        keep_unchecked(&harness, &vec![undrawable(); count]);
        let shown = listed(&harness).await;
        assert_eq!(shown.len(), count);
        assert!(shown.iter().all(|preview| preview.reason.is_none()
            && matches!(
                preview.state,
                OpticalPreviewState::Waiting | OpticalPreviewState::Running
            )));
        assert_eq!(
            harness.previews().lock().len(),
            MAX_OPEN_PREVIEWS_PER_IMPORT
        );
        // One ends, and the next read asks for one that waited.
        let ended = harness.previews().lock().remove(0);
        assert_eq!(ended.request, strip_of(0));
        assert_eq!(listed(&harness).await.len(), count);
        assert_eq!(
            harness.previews().lock().len(),
            MAX_OPEN_PREVIEWS_PER_IMPORT
        );
    }

    #[tokio::test]
    async fn no_worker_reports_an_undrawable_preview_with_why() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_listing(&harness);
        keep_titles(&harness, 1);
        keep_copy(&harness);
        keep_unchecked(&harness, &[undrawable()]);
        let shown = listed(&harness).await;
        assert_eq!(shown[0].state, OpticalPreviewState::Failed);
        assert_eq!(
            shown[0].reason.as_ref().map(|reason| reason.code()),
            Some(refusal::OpticalReason::PreviewUnavailable.code())
        );
        // A worker connects: the next read makes it.
        harness.link.workers.lock().unwrap().push(WORKER.into());
        assert_eq!(
            listed(&harness).await[0].state,
            OpticalPreviewState::Running
        );
    }

    #[tokio::test]
    async fn an_undrawable_upload_is_refused() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        let (_, start) = harness.link.started.lock().unwrap()[0].clone();
        let uploads = harness.scratch().join(&start.job_id);
        std::fs::create_dir_all(&uploads).unwrap();
        let file = uploads.join("r1-s0.avif");
        std::fs::write(&file, undrawable()).unwrap();
        let target = Target::Still {
            run: PREVIEW_RUN,
            index: 0,
        };
        assert!(
            !harness
                .app
                .record_optical_preview_file(
                    WORKER,
                    &start.job_id,
                    target,
                    &file,
                    undrawable().len() as u64
                )
                .await
        );
        assert!(kept(&harness).ready.is_empty());
    }

    /// An import whose read runs with its one stream file accepted, and a
    /// preview of its one title asked for.
    async fn asked_during_the_read() -> (Harness, crate::transcoding::jobs::TranscodeJob, u32) {
        use crate::optical::test_harness::{piece, read_job};
        let harness = Harness::new(OpticalReadPhase::Reading);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_titles(&harness, 1);
        let mut job = read_job(&[(STREAM, STREAM_LENGTH)]);
        harness.start_read(&job).await;
        let early = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap_err();
        assert_eq!(
            early.validation_reason(),
            Some(refusal::OpticalReason::ImportNotReady.code())
        );
        let accepted = harness.scratch().join("read-job/file");
        job.ledger.pieces.push(piece(0, &accepted, STREAM_LENGTH));
        harness.store_read(&job).await;
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, strip_of(0))
            .await
            .unwrap();
        assert_eq!(asked.state, OpticalPreviewState::Running);
        let start = harness.link.started.lock().unwrap()[0].1.clone();
        assert_eq!(
            start.source,
            TranscodeSource::Extents(vec![SourceExtent {
                path: accepted,
                offset: 0,
                length: STREAM_LENGTH,
            }])
        );
        (harness, job, asked.number)
    }

    async fn only_preview(harness: &Harness) -> OpticalPreview {
        let mut previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(previews.len(), 1);
        previews.remove(0)
    }

    /// The read's end moves the files a preview reads: one that fails on it
    /// waits, and is made once more from the disc folder.
    #[tokio::test]
    async fn a_preview_the_reads_end_cut_short_is_made_from_the_disc_folder_once() {
        let (harness, mut job, number) = asked_during_the_read().await;
        let first = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        job.optical.as_mut().unwrap().placement =
            Some(crate::transcoding::jobs::OpticalPlacement::Moving);
        harness.store_read(&job).await;
        harness
            .app
            .optical_preview_ended_early(WORKER, &first, refusal::OpticalReason::ReadIncomplete)
            .await;
        assert_eq!(
            only_preview(&harness).await.state,
            OpticalPreviewState::Waiting
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);

        harness.set_phase(OpticalReadPhase::Ready);
        harness.app.optical_previews_after_read(IMPORT_ID).await;
        let again = harness.link.started.lock().unwrap()[1].1.clone();
        assert_ne!(again.job_id, first);
        assert_eq!(
            again.source,
            TranscodeSource::Extents(vec![SourceExtent {
                path: crate::optical::folder::tree_folder(harness.scratch(), IMPORT_ID)
                    .unwrap()
                    .join(STREAM),
                offset: 0,
                length: STREAM_LENGTH,
            }])
        );
        let records = harness.imports.previews.lock().unwrap().clone();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].job_id, again.job_id);
        assert_eq!(records[0].state, OpticalPreviewState::Running);

        // From the disc folder a failure is its own.
        harness
            .app
            .optical_preview_ended_early(
                WORKER,
                &again.job_id,
                refusal::OpticalReason::ReadIncomplete,
            )
            .await;
        let failed = only_preview(&harness).await;
        assert_eq!(failed.number, number);
        assert_eq!(failed.state, OpticalPreviewState::Failed);
        assert_eq!(harness.link.started.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn a_preview_held_for_a_read_that_fails_ends_with_it() {
        let (harness, mut job, _) = asked_during_the_read().await;
        let first = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        job.optical.as_mut().unwrap().placement =
            Some(crate::transcoding::jobs::OpticalPlacement::Moving);
        harness.store_read(&job).await;
        harness
            .app
            .optical_preview_ended_early(WORKER, &first, refusal::OpticalReason::ReadIncomplete)
            .await;
        job.state = TranscodeJobState::Failed;
        harness.store_read(&job).await;
        harness.set_phase(OpticalReadPhase::Failed);
        harness.app.optical_previews_after_read(IMPORT_ID).await;
        let failed = only_preview(&harness).await;
        assert_eq!(failed.state, OpticalPreviewState::Failed);
        assert_eq!(
            failed.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::OpticalReason::ImportNotReady.code())
        );
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    /// While the read goes on, a preview that fails has failed.
    #[tokio::test]
    async fn a_preview_that_fails_during_the_read_is_not_held() {
        let (harness, _, _) = asked_during_the_read().await;
        let first = harness.link.started.lock().unwrap()[0].1.job_id.clone();
        harness
            .app
            .optical_preview_pass_ended(WORKER, &first, &pass_end(TranscodePassOutcome::Failed))
            .await;
        assert_eq!(
            only_preview(&harness).await.state,
            OpticalPreviewState::Failed
        );
    }
}

#[cfg(feature = "runtime-media-analysis")]
#[test]
fn a_dvd_title_is_previewed_from_the_sectors_it_plays() {
    use crate::media::disc_pieces::tests::six_episodes;
    use crate::optical::titles::tests::frame;
    let harness = Harness::new(OpticalReadPhase::Ready);
    let files = crate::optical::dvd_fixture::dvd_files(&[six_episodes()]);
    folder::store_navigation_blocking(harness.scratch(), IMPORT_ID, &frame(&files)).unwrap();
    let (source, ..) = prepare::prepare_blocking(
        harness.scratch(),
        IMPORT_ID,
        &OpticalPreviewRequest::ScrubStrip {
            title_id: "1".into(),
        },
        None,
    )
    .unwrap();
    let TranscodeSource::Extents(extents) = source else {
        panic!("a title is read by its extents");
    };
    let tree = folder::tree_folder(harness.scratch(), IMPORT_ID).unwrap();
    let extent = |name: &str, first: u64, count: u64| crate::transcoding::jobs::SourceExtent {
        path: tree.join("VIDEO_TS").join(name),
        offset: first * 2048,
        length: count * 2048,
    };
    assert_eq!(
        extents,
        [
            extent("VTS_01_1.VOB", 4, 5_066),
            extent("VTS_01_2.VOB", 0, 10_000),
            extent("VTS_01_3.VOB", 0, 15_034),
            // The filler every title of the set ends with lies first.
            extent("VTS_01_1.VOB", 0, 4),
        ]
    );
    // A run of the title's chapters is previewed from its own.
    let (source, ..) = prepare::prepare_blocking(
        harness.scratch(),
        IMPORT_ID,
        &OpticalPreviewRequest::ScrubStrip {
            title_id: "1.6-10".into(),
        },
        None,
    )
    .unwrap();
    assert_eq!(
        source,
        TranscodeSource::Extents(vec![
            extent("VTS_01_1.VOB", 5_004, 66),
            extent("VTS_01_2.VOB", 0, 4_934),
        ])
    );
}
