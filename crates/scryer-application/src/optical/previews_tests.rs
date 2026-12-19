use super::*;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};

const STREAM: &str = "BDMV/STREAM/00001.m2ts";
const WORKER: &str = "worker-previews";

fn store_listing(harness: &Harness) -> PathBuf {
    let folder = harness.import_folder();
    let listing = Listing {
        files: vec![ListedFile {
            path: STREAM.into(),
            length: 4096,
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
    read_kept_blocking(harness.scratch(), IMPORT_ID).unwrap()
}

#[cfg(feature = "runtime-media-analysis")]
fn pass_end(outcome: TranscodePassOutcome) -> TranscodePassEnd {
    TranscodePassEnd {
        outcome,
        code: "DONE".into(),
        facts: vec![],
        guard: None,
        detail: String::new(),
        source: None,
        attachments: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
        ran: None,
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
        Some(refusal::PREVIEW_UNAVAILABLE)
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
            OpticalPreviewRequest::Background { page: 0 },
        )
        .await
        .unwrap_err();
    assert_eq!(error.validation_reason(), Some(refusal::IMPORT_NOT_READY));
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
                OpticalPreviewRequest::Background { page: 0 },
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
            error.reason(),
            Some(crate::error_reasons::integration::LIBRARY_ACCESS_DENIED)
        );
    }
    assert!(harness.link.started.lock().unwrap().is_empty());
}

#[tokio::test]
async fn previews_past_the_bytes_an_import_may_hold_are_refused() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    harness.link.workers.lock().unwrap().push(WORKER.into());
    store_listing(&harness);
    write_kept_blocking(
        harness.scratch(),
        IMPORT_ID,
        &KeptPreviews {
            next: 1,
            ready: vec![KeptPreview {
                number: 0,
                request: OpticalPreviewRequest::ScrubStrip {
                    title_id: "00001".into(),
                },
                files: vec![MAX_IMPORT_PREVIEW_BYTES - STILLS_BUDGET + 1],
            }],
        },
    )
    .unwrap();
    let error = harness
        .app
        .request_optical_title_preview(
            &harness.admin,
            IMPORT_ID,
            OpticalPreviewRequest::ChapterFrames {
                title_id: "00001".into(),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(error.validation_reason(), Some(refusal::PREVIEW_LIMIT));
    assert!(harness.link.started.lock().unwrap().is_empty());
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
    };
    std::fs::write(previews.join(preview_file_name(0, 0, false)), b"jpeg").unwrap();
    keep_finished_blocking(harness.scratch(), IMPORT_ID, still).unwrap();
    for number in 1..=(MAX_PREVIEW_CLIPS as u32 + 1) {
        std::fs::write(previews.join(preview_file_name(number, 0, true)), b"mp4").unwrap();
        let clip = KeptPreview {
            number,
            request: OpticalPreviewRequest::Clip {
                title_id: "00001".into(),
                start_ms: u64::from(number) * 1000,
            },
            files: vec![3],
        };
        keep_finished_blocking(harness.scratch(), IMPORT_ID, clip).unwrap();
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
        b"jpeg"
    );
    assert_eq!(kept.next, MAX_PREVIEW_CLIPS as u32 + 2);
}

#[cfg(feature = "runtime-media-analysis")]
mod made {
    use super::*;
    use scryer_media_types::{DiscMenu, DiscMenuStatus, DiscMetadata, MenuBackground, MenuPage};

    /// Keep a menu of `pages` pages, each over the stream file.
    fn keep_menu(harness: &Harness, pages: u8) {
        let menu = DiscMenu {
            status: DiscMenuStatus::Available,
            pages: (0..pages)
                .map(|id| MenuPage {
                    id,
                    width: 32,
                    height: 16,
                    background: MenuBackground {
                        clip: STREAM.into(),
                        time: f64::from(id),
                    },
                    ..Default::default()
                })
                .collect(),
        };
        crate::optical::menu::cache_menu_blocking(
            harness.scratch(),
            IMPORT_ID,
            &menu,
            &DiscMetadata::default(),
        )
        .unwrap();
    }

    fn background(page: u32) -> OpticalPreviewRequest {
        OpticalPreviewRequest::Background { page }
    }

    #[tokio::test]
    async fn a_background_is_made_received_and_served_by_number() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        let folder = store_listing(&harness);
        keep_menu(&harness, 1);
        let asked = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, background(0))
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
            TranscodeSource::File {
                path: folder.join("tree").join(STREAM),
                size: 4096,
            }
        );
        // Asked again while it runs, the same preview answers.
        let again = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, background(0))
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
        // Not a JPEG: refused, and left for the link to remove.
        let bad = uploads.join("r1-s0.jpg");
        std::fs::write(&bad, b"not a picture").unwrap();
        assert!(
            !harness
                .app
                .record_optical_preview_file(WORKER, &start.job_id, target, &bad, 13)
                .await
        );
        // Another worker's upload is not wanted.
        let jpeg = b"\xff\xd8\xff\xe0 synthetic";
        std::fs::write(&bad, jpeg).unwrap();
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
                .record_optical_preview_file(WORKER, &start.job_id, target, &bad, jpeg.len() as u64)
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
        assert_eq!(
            answer,
            TranscodeRunAnswer::Drop {
                job_id: start.job_id.clone()
            }
        );
        assert!(!uploads.exists());

        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(previews.len(), 1);
        assert_eq!(previews[0].state, OpticalPreviewState::Ready);
        assert_eq!(previews[0].files, vec![jpeg.len() as u64]);
        let file = harness
            .app
            .optical_preview_file(&harness.admin, IMPORT_ID, asked.number, 0)
            .await
            .unwrap();
        assert_eq!(file.media_type, "image/jpeg");
        assert_eq!(std::fs::read(&file.path).unwrap(), jpeg);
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
            assert_eq!(error.reason(), Some(refusal::PREVIEW_NOT_FOUND));
        }
        // Kept, it is answered without another pass.
        let kept = harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, background(0))
            .await
            .unwrap();
        assert_eq!(kept.state, OpticalPreviewState::Ready);
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn one_import_has_at_most_four_previews_open_and_one_runs_per_worker() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_menu(&harness, 6);
        let mut states = Vec::new();
        for page in 0..MAX_OPEN_PREVIEWS_PER_IMPORT as u32 {
            states.push(
                harness
                    .app
                    .request_optical_title_preview(&harness.admin, IMPORT_ID, background(page))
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
            .request_optical_title_preview(&harness.admin, IMPORT_ID, background(5))
            .await
            .unwrap_err();
        assert_eq!(error.validation_reason(), Some(refusal::PREVIEW_LIMIT));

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
        assert_eq!(failed[0].reason.as_deref(), Some("DONE"));
        // A failed preview no longer counts against the import.
        harness
            .app
            .request_optical_title_preview(&harness.admin, IMPORT_ID, background(5))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn waiting_previews_fail_when_no_worker_makes_previews_any_more() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        harness.link.workers.lock().unwrap().push(WORKER.into());
        store_listing(&harness);
        keep_menu(&harness, 2);
        for page in 0..2 {
            harness
                .app
                .request_optical_title_preview(&harness.admin, IMPORT_ID, background(page))
                .await
                .unwrap();
        }
        harness.link.workers.lock().unwrap().clear();
        harness.app.dispatch_optical_previews();
        let previews = harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        let reasons: Vec<_> = previews
            .iter()
            .map(|preview| (preview.state, preview.reason.as_deref()))
            .collect();
        assert_eq!(
            reasons,
            vec![
                (
                    OpticalPreviewState::Failed,
                    Some(refusal::WORKER_DISCONNECTED)
                ),
                (
                    OpticalPreviewState::Failed,
                    Some(refusal::PREVIEW_UNAVAILABLE)
                ),
            ]
        );
    }

    #[tokio::test]
    async fn the_previews_go_with_the_import_folder_and_neighbours_stay() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        let folder = store_listing(&harness);
        keep_menu(&harness, 1);
        keep_finished_blocking(
            harness.scratch(),
            IMPORT_ID,
            KeptPreview {
                number: 0,
                request: background(0),
                files: vec![4],
            },
        )
        .unwrap();
        std::fs::write(folder.join(PREVIEWS_FOLDER).join("0-0.jpg"), b"jpeg").unwrap();
        let neighbour_id = "5a6b7c8d-1e2f-4a3b-9c4d-5e6f7a8b9c0d";
        let neighbour =
            folder::create_import_folder_blocking(harness.scratch(), neighbour_id).unwrap();
        std::fs::create_dir_all(neighbour.join(PREVIEWS_FOLDER)).unwrap();
        std::fs::write(neighbour.join(PREVIEWS_FOLDER).join("0-0.jpg"), b"kept").unwrap();
        // A job folder of the transcode scratch beside the optical folder.
        let job = harness
            .scratch()
            .join(format!("{PREVIEW_JOB_PREFIX}{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&job).unwrap();
        std::fs::write(job.join("unrelated.bin"), b"kept").unwrap();

        folder::remove_import_folder_blocking(harness.scratch(), IMPORT_ID).unwrap();
        assert!(!folder.exists());
        assert_eq!(
            std::fs::read(neighbour.join(PREVIEWS_FOLDER).join("0-0.jpg")).unwrap(),
            b"kept"
        );

        // A job's own cleanup removes only the names the link builds there.
        std::fs::write(job.join("r1-s0.jpg"), b"jpeg").unwrap();
        std::fs::write(job.join("r1-s1.part"), b"part").unwrap();
        remove_job_files_blocking(
            harness.scratch(),
            job.file_name().unwrap().to_str().unwrap(),
            2,
            false,
        );
        assert!(!job.join("r1-s0.jpg").exists());
        assert!(!job.join("r1-s1.part").exists());
        assert_eq!(std::fs::read(job.join("unrelated.bin")).unwrap(), b"kept");
    }
}
