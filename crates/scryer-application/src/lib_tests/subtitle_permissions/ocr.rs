//! Automatic OCR of embedded image subtitles: which missing rows wait for
//! it, the immediate lane, the nightly job, and provider search yielding to
//! both.

use super::*;
use crate::subtitles::missing::{
    InMemorySubtitleWantedRepository, SubtitleOcrOrigin, SubtitleOcrState,
};
use std::sync::atomic::Ordering;
use tokio_util::sync::CancellationToken;

const BOUND: std::time::Duration = std::time::Duration::from_mins(1);

struct OcrFixture {
    base: SubtitleFixture,
    wanted: Arc<InMemorySubtitleWantedRepository>,
    movie_title_id: String,
}

/// A Matroska file with one PGS track and one empty segment in it.
fn synthetic_pgs_matroska() -> Vec<u8> {
    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack};
    let mut pgs = SynthTrack::subtitles(1, 10);
    pgs.codec_id = "S_HDMV/PGS".into();
    pgs.language = Some("swe".into());
    pgs.flag_forced = Some(false);
    let synth = SynthFile {
        scale: 1_000_000,
        tracks: vec![pgs],
        ..SynthFile::default()
    };
    synth.to_bytes(&[SynthPacket::simple(1, 1_000, true, vec![0x80, 0, 0])])
}

fn swedish_pgs_stream() -> crate::SubtitleStreamDetail {
    crate::SubtitleStreamDetail {
        codec: Some("hdmv_pgs_subtitle".to_string()),
        language: Some("swe".to_string()),
        name: None,
        forced: false,
        default: false,
        commentary: false,
        hearing_impaired: false,
    }
}

/// Records a Swedish PGS track on the file. With `readable`, the video on
/// disk really holds that track; otherwise reading it fails.
async fn give_swedish_pgs(fixture: &SubtitleFixture, media_file_id: &str, readable: bool) {
    let mut files = fixture.media_files.store.lock().await;
    let file = files
        .iter_mut()
        .find(|file| file.id == media_file_id)
        .expect("seeded file");
    if readable {
        let bytes = synthetic_pgs_matroska();
        std::fs::write(&file.file_path, &bytes).unwrap();
        file.size_bytes = bytes.len() as i64;
    }
    file.subtitle_streams = vec![swedish_pgs_stream()];
}

fn ocr_settings(ocr_enabled: bool, count_image_subtitles: bool) -> UpdateSubtitleSettings {
    UpdateSubtitleSettings {
        count_embedded_image_subtitles: Some(count_image_subtitles),
        ocr_enabled: Some(ocr_enabled),
        ..subtitle_settings_with(&["swe", "eng"])
    }
}

/// Both seeded files carry a Swedish PGS track, English is recorded for
/// both, and a generator is installed. The stored list is worked out with
/// the given settings.
async fn seed_ocr(ocr_enabled: bool, readable: bool) -> OcrFixture {
    seed_ocr_with(ocr_settings(ocr_enabled, false), readable, false).await
}

/// As [`seed_ocr`] with OCR on, but the movie's track is recorded only after
/// the list was worked out, as when its file arrives by an import.
async fn seed_ocr_import(readable: bool) -> OcrFixture {
    let fixture = seed_ocr_with(ocr_settings(true, false), readable, true).await;
    give_swedish_pgs(&fixture.base, &fixture.base.movie_media_file_id, readable).await;
    fixture
}

async fn seed_ocr_with(
    settings: UpdateSubtitleSettings,
    readable: bool,
    movie_arrives_later: bool,
) -> OcrFixture {
    let mut base = seed_fixture(true, StubProviders::Ready).await;
    let wanted = Arc::new(InMemorySubtitleWantedRepository::default());
    base.app = base
        .app
        .with_test_overrides(|services| services.with_subtitle_wanted(wanted.clone()));
    *base.search_control.generator_output.lock().unwrap() = Some(RECOGNISED_SRT.to_vec());
    let mut files = vec![base.series_media_file_id.clone()];
    if !movie_arrives_later {
        files.push(base.movie_media_file_id.clone());
    }
    for file in files {
        give_swedish_pgs(&base, &file, readable).await;
    }
    base.app
        .update_subtitle_settings(&base.admin, settings)
        .await
        .expect("save subtitle settings");
    base.app
        .repair_subtitle_missing(&CancellationToken::new())
        .await
        .expect("work out the list");
    let movie_title_id = title_of(&base, &base.movie_media_file_id).await;
    OcrFixture {
        base,
        wanted,
        movie_title_id,
    }
}

async fn title_of(fixture: &SubtitleFixture, media_file_id: &str) -> String {
    fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(media_file_id)
        .await
        .unwrap()
        .unwrap()
        .title_id
}

impl OcrFixture {
    fn app(&self) -> &AppUseCase {
        &self.base.app
    }

    async fn row(
        &self,
        media_file_id: &str,
    ) -> Option<crate::subtitles::missing::SubtitleMissingRow> {
        self.wanted
            .list_subtitle_missing_for_files(&[media_file_id.to_string()])
            .await
            .unwrap()
            .into_iter()
            .next()
    }

    async fn state(
        &self,
        media_file_id: &str,
    ) -> Option<(Option<SubtitleOcrState>, Option<String>)> {
        self.row(media_file_id)
            .await
            .map(|row| (row.ocr_state, row.ocr_failure_reason))
    }

    /// Works the movie's title out as an import into it does.
    async fn import_movie(&self) {
        let origin = SubtitleOcrOrigin {
            titles: [self.movie_title_id.clone()].into(),
            files: Default::default(),
        };
        self.app()
            .recompute_subtitle_missing_from(std::slice::from_ref(&self.movie_title_id), &origin)
            .await
            .expect("recompute after import");
    }

    fn generations(&self) -> usize {
        self.base
            .search_control
            .generated_from
            .lock()
            .unwrap()
            .len()
    }

    fn swedish_searches_for(&self, title: &str) -> usize {
        self.base
            .search_control
            .searches()
            .into_iter()
            .filter(|(name, language)| name == title && language == "swe")
            .count()
    }

    async fn immediate_pass(&self) -> usize {
        tokio::time::timeout(
            BOUND,
            self.app()
                .run_subtitle_ocr_immediate_pass(&CancellationToken::new()),
        )
        .await
        .expect("the pass ends")
        .expect("the pass runs")
    }
}

#[tokio::test]
async fn with_ocr_off_no_row_waits_nothing_runs_and_manual_generation_is_refused() {
    let fixture = seed_ocr(false, true).await;
    let movie = fixture.base.movie_media_file_id.clone();
    assert_eq!(fixture.state(&movie).await, Some((None, None)));
    fixture.import_movie().await;
    assert_eq!(fixture.state(&movie).await, Some((None, None)));

    let writes = fixture.wanted.writes();
    assert_eq!(fixture.immediate_pass().await, 0);
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(
            &CancellationToken::new(),
            Utc::now() + chrono::Duration::hours(5),
            &Utc::now,
        )
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (0, 0, 0));
    assert!(!fixture.app().subtitle_ocr_backlog_tick_has_work().await);
    assert_eq!(fixture.wanted.writes(), writes);
    assert_eq!(fixture.generations(), 0);

    let error = fixture
        .app()
        .start_subtitle_generation(
            &fixture.base.admin,
            &movie,
            "embedded:0",
            Some("swe".into()),
        )
        .await
        .expect_err("OCR is off");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::GenerateDisabled)
    );
    assert_eq!(fixture.generations(), 0);
}

#[tokio::test]
async fn counted_image_subtitles_leave_nothing_for_ocr() {
    let fixture = seed_ocr_with(ocr_settings(true, true), true, false).await;
    // The Swedish image track counts, so neither file misses anything.
    assert_eq!(fixture.row(&fixture.base.movie_media_file_id).await, None);
    assert_eq!(fixture.row(&fixture.base.series_media_file_id).await, None);
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.generations(), 0);
}

#[tokio::test]
async fn an_imported_file_is_made_at_once_and_its_language_is_not_searched() {
    let fixture = seed_ocr_import(true).await;
    let movie = fixture.base.movie_media_file_id.clone();
    // A rebuild leaves every file OCR serves for the nightly run.
    assert_eq!(
        fixture.state(&fixture.base.series_media_file_id).await,
        Some((Some(SubtitleOcrState::Backlog), None))
    );
    assert_eq!(fixture.state(&movie).await, Some((None, None)));
    fixture.import_movie().await;
    assert_eq!(
        fixture.state(&movie).await,
        Some((Some(SubtitleOcrState::Immediate), None))
    );
    tokio::time::timeout(
        BOUND,
        fixture.app().runtime.plugins.subtitle_ocr_wake.notified(),
    )
    .await
    .expect("the import woke the worker");

    // Provider search leaves Swedish to OCR while the file waits.
    fixture
        .app()
        .run_subtitle_search_job_settled()
        .await
        .unwrap();
    assert_eq!(fixture.swedish_searches_for("Lumen Drift"), 0);
    assert_eq!(fixture.swedish_searches_for("Harbor Lantern"), 0);

    assert_eq!(fixture.immediate_pass().await, 1);
    assert_eq!(fixture.generations(), 1);
    assert_eq!(fixture.row(&movie).await, None);
    let video = std::path::PathBuf::from(
        fixture
            .app()
            .services
            .library
            .media_files
            .get_media_file_by_id(&movie)
            .await
            .unwrap()
            .unwrap()
            .file_path,
    );
    assert_eq!(
        std::fs::read(video.with_extension("swe.srt")).expect("generated subtitle"),
        RECOGNISED_SRT
    );
    let rows = fixture.base.subtitle_downloads.rows.lock().await;
    let made = rows
        .iter()
        .filter(|row| row.media_file_id == movie && row.language == "swe")
        .collect::<Vec<_>>();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].source_kind, ExternalSubtitleSourceKind::Generated);
    drop(rows);

    // The series file still waits for the nightly run, untouched.
    assert_eq!(
        fixture.state(&fixture.base.series_media_file_id).await,
        Some((Some(SubtitleOcrState::Backlog), None))
    );
    // A second pass finds nothing and does nothing.
    let writes = fixture.wanted.writes();
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.generations(), 1);
    assert_eq!(fixture.wanted.writes(), writes);
}

/// A file that arrived while no generator was installed waits; installing one
/// wakes the worker for it.
#[tokio::test]
async fn installing_a_generator_wakes_the_worker_for_files_already_waiting() {
    let fixture = seed_ocr_import(true).await;
    let movie = fixture.base.movie_media_file_id.clone();
    let control = &fixture.base.search_control;
    let output = control.generator_output.lock().unwrap().take();
    let wake = fixture.app().runtime.plugins.subtitle_ocr_wake.clone();
    fixture.import_movie().await;
    tokio::time::timeout(BOUND, wake.notified())
        .await
        .expect("the import woke the worker");
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(
        fixture.state(&movie).await,
        Some((Some(SubtitleOcrState::Immediate), None))
    );

    // A reload that installs no generator wakes nothing: a wake it left
    // would be taken by this first poll.
    fixture.app().reload_plugin_providers().await.unwrap();
    assert!(
        tokio::time::timeout(std::time::Duration::ZERO, wake.notified())
            .await
            .is_err()
    );

    *control.generator_on_reload.lock().unwrap() = output;
    fixture.app().reload_plugin_providers().await.unwrap();
    tokio::time::timeout(BOUND, wake.notified())
        .await
        .expect("the installed generator woke the worker");
    assert_eq!(fixture.immediate_pass().await, 1);
    assert_eq!(fixture.row(&movie).await, None);

    // The same generators again are no news.
    fixture.app().reload_plugin_providers().await.unwrap();
    assert!(
        tokio::time::timeout(std::time::Duration::ZERO, wake.notified())
            .await
            .is_err()
    );
}

/// Working one file's row out again reads that file, not its whole title.
#[tokio::test]
async fn both_lanes_work_out_only_the_rows_of_the_files_they_worked() {
    let fixture = seed_ocr_import(true).await;
    let movie = fixture.base.movie_media_file_id.clone();
    let series = fixture.base.series_media_file_id.clone();
    fixture.import_movie().await;
    let title_reads = fixture.wanted.title_reads();

    assert_eq!(fixture.immediate_pass().await, 1);
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(
            &CancellationToken::new(),
            Utc::now() + chrono::Duration::hours(5),
            &Utc::now,
        )
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (1, 0, 0));
    assert_eq!(fixture.row(&movie).await, None);
    assert_eq!(fixture.row(&series).await, None);
    assert_eq!(fixture.wanted.title_reads(), title_reads);
}

#[tokio::test]
async fn an_idle_pass_writes_nothing() {
    let fixture = seed_ocr(true, true).await;
    let writes = fixture.wanted.writes();
    // Only backlog rows: the immediate lane has nothing to do.
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.wanted.writes(), writes);
    assert_eq!(fixture.generations(), 0);
}

#[tokio::test]
async fn a_language_no_generator_reads_goes_to_providers_without_a_run() {
    let fixture = seed_ocr_import(true).await;
    *fixture
        .base
        .search_control
        .generator_languages
        .lock()
        .unwrap() = vec!["eng".to_string()];
    let movie = fixture.base.movie_media_file_id.clone();
    fixture.import_movie().await;
    let runs = fixture
        .app()
        .list_job_runs(&fixture.base.admin, JobKey::SubtitleSearch, 100)
        .await
        .unwrap()
        .len();

    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.generations(), 0);
    assert_eq!(
        fixture.state(&movie).await,
        Some((
            Some(SubtitleOcrState::Failed),
            Some(
                crate::SubtitleReason::GenerateGeneratorUnavailable
                    .code()
                    .to_string()
            )
        ))
    );
    assert_eq!(
        fixture
            .app()
            .list_job_runs(&fixture.base.admin, JobKey::SubtitleSearch, 100)
            .await
            .unwrap()
            .len(),
        runs,
        "nothing was tried, so no run is recorded"
    );

    fixture
        .app()
        .run_subtitle_search_job_settled()
        .await
        .unwrap();
    assert_eq!(fixture.swedish_searches_for("Lumen Drift"), 1);
}

#[tokio::test]
async fn a_failure_is_recorded_once_and_providers_are_searched_again() {
    let fixture = seed_ocr_import(false).await;
    let movie = fixture.base.movie_media_file_id.clone();
    fixture.import_movie().await;
    let recorded_as = format!(
        "subtitle_generation:{}:{movie}",
        fixture.base.movie_library_id
    );
    let mut runs = fixture.app().runtime.jobs.job_run_tracker.subscribe();
    assert_eq!(fixture.immediate_pass().await, 0);

    let (state, reason) = fixture.state(&movie).await.expect("the row stays");
    assert_eq!(state, Some(SubtitleOcrState::Failed));
    let reason = reason.expect("a failure reason");
    assert!(
        crate::error_reasons::subtitles::ALL.contains(&reason.as_str()),
        "{reason}"
    );
    // The pass recorded the file's run as failed, with the reason.
    let failed_run = tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            let run = runs.recv().await.expect("the run stream stays open");
            if run.completed_at.is_some() && run.operation_type == recorded_as {
                break run;
            }
        }
    })
    .await
    .expect("the failed run is announced");
    assert_eq!(
        failed_run.activity.outcome_reason.as_deref(),
        Some(reason.as_str())
    );

    // No retry: later passes and rebuilds leave the failed row alone.
    let writes = fixture.wanted.writes();
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.wanted.writes(), writes);
    fixture
        .app()
        .repair_subtitle_missing(&CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(
        fixture.state(&movie).await,
        Some((Some(SubtitleOcrState::Failed), Some(reason)))
    );

    // Providers are searched for the failed file, not for the waiting one.
    fixture
        .app()
        .run_subtitle_search_job_settled()
        .await
        .unwrap();
    assert_eq!(fixture.swedish_searches_for("Lumen Drift"), 1);
    assert_eq!(fixture.swedish_searches_for("Harbor Lantern"), 0);

    // The provider's subtitle filled the language.
    assert_eq!(fixture.state(&movie).await, None);
}

#[tokio::test]
async fn the_nightly_run_works_the_backlog_until_its_window_ends() {
    let fixture = seed_ocr(true, true).await;
    let movie = fixture.base.movie_media_file_id.clone();
    let series = fixture.base.series_media_file_id.clone();
    assert!(fixture.app().subtitle_ocr_backlog_tick_has_work().await);

    // Backlog rows wait for the job: the immediate lane leaves them.
    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.generations(), 0);

    // The clock reads the window's end after the first file.
    let start = Utc::now();
    let deadline = start + chrono::Duration::hours(5);
    let reads = std::sync::atomic::AtomicUsize::new(0);
    let now = move || {
        if reads.fetch_add(1, Ordering::SeqCst) == 0 {
            start
        } else {
            deadline
        }
    };
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(&CancellationToken::new(), deadline, &now)
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (1, 0, 1));
    assert_eq!(
        summary.outcome,
        Some(crate::SubtitleReason::OcrBacklogWindowEnded)
    );
    assert_eq!(fixture.generations(), 1);
    let waiting = [
        fixture.row(&movie).await.is_some(),
        fixture.row(&series).await.is_some(),
    ];
    assert_eq!(waiting.iter().filter(|waits| **waits).count(), 1);

    // A cancelled run stops before the next file.
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(&cancelled, deadline, &Utc::now)
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (0, 0, 1));
    assert_eq!(fixture.generations(), 1);

    // A full window finishes the rest.
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(
            &CancellationToken::new(),
            Utc::now() + chrono::Duration::hours(5),
            &Utc::now,
        )
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (1, 0, 0));
    assert_eq!(summary.outcome, None);
    assert_eq!(fixture.row(&movie).await, None);
    assert_eq!(fixture.row(&series).await, None);
    assert!(!fixture.app().subtitle_ocr_backlog_tick_has_work().await);
}

#[tokio::test]
async fn the_nightly_run_counts_failures() {
    let fixture = seed_ocr(true, false).await;
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(
            &CancellationToken::new(),
            Utc::now() + chrono::Duration::hours(5),
            &Utc::now,
        )
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (0, 2, 0));
    assert_eq!(
        summary.outcome,
        Some(crate::SubtitleReason::OcrBacklogFilesFailed)
    );
    for file in [
        &fixture.base.movie_media_file_id,
        &fixture.base.series_media_file_id,
    ] {
        assert_eq!(
            fixture.state(file).await.and_then(|(state, _)| state),
            Some(SubtitleOcrState::Failed)
        );
    }
}

/// The state of both seeded files, the failed one last.
async fn both_states(fixture: &OcrFixture) -> Vec<(Option<SubtitleOcrState>, Option<String>)> {
    let mut states = Vec::new();
    for file in [
        &fixture.base.movie_media_file_id,
        &fixture.base.series_media_file_id,
    ] {
        states.push(fixture.state(file).await.expect("the row is kept"));
    }
    states.sort_by_key(|(_, reason)| reason.is_some());
    states
}

/// A file the plugin cannot get is missing for every video: one pass asks for
/// it once and leaves the other videos waiting, and the next pass asks again.
#[tokio::test]
async fn a_pass_asks_once_for_a_generator_whose_files_are_unavailable() {
    let fixture = seed_ocr(true, true).await;
    let reason = crate::SubtitleReason::GenerateResourceUnavailable;
    let refusal = fixture.base.search_control.generate_refusal.clone();
    *refusal.lock().unwrap() = Some(reason);
    let nightly = async || {
        let summary = fixture
            .app()
            .run_subtitle_ocr_backlog_until(
                &CancellationToken::new(),
                Utc::now() + chrono::Duration::hours(5),
                &Utc::now,
            )
            .await
            .unwrap();
        (summary.made, summary.failed, summary.left)
    };

    assert_eq!(nightly().await, (0, 1, 1));
    assert_eq!(fixture.generations(), 1);
    assert_eq!(
        both_states(&fixture).await,
        [
            (Some(SubtitleOcrState::Backlog), None),
            (
                Some(SubtitleOcrState::Failed),
                Some(reason.code().to_string())
            ),
        ]
    );

    *refusal.lock().unwrap() = None;
    assert_eq!(nightly().await, (1, 0, 0));
    assert_eq!(fixture.generations(), 2);
}

/// What is wrong with one video says nothing about the next.
#[tokio::test]
async fn a_pass_tries_every_file_when_the_failure_is_the_files_own() {
    let fixture = seed_ocr(true, true).await;
    *fixture.base.search_control.generate_refusal.lock().unwrap() =
        Some(crate::SubtitleReason::GenerateNoText);
    let summary = fixture
        .app()
        .run_subtitle_ocr_backlog_until(
            &CancellationToken::new(),
            Utc::now() + chrono::Duration::hours(5),
            &Utc::now,
        )
        .await
        .unwrap();
    assert_eq!((summary.made, summary.failed, summary.left), (0, 2, 0));
    assert_eq!(fixture.generations(), 2);
}

#[tokio::test]
async fn an_immediate_pass_asks_once_for_a_generator_whose_files_are_unavailable() {
    let fixture = seed_ocr(true, true).await;
    let reason = crate::SubtitleReason::GenerateResourceUnavailable;
    let refusal = fixture.base.search_control.generate_refusal.clone();
    *refusal.lock().unwrap() = Some(reason);
    for file in [
        &fixture.base.movie_media_file_id,
        &fixture.base.series_media_file_id,
    ] {
        fixture
            .wanted
            .set_subtitle_missing_ocr_state(file, Some(SubtitleOcrState::Immediate), None)
            .await
            .unwrap();
    }

    assert_eq!(fixture.immediate_pass().await, 0);
    assert_eq!(fixture.generations(), 1);
    assert_eq!(
        both_states(&fixture).await,
        [
            (Some(SubtitleOcrState::Immediate), None),
            (
                Some(SubtitleOcrState::Failed),
                Some(reason.code().to_string())
            ),
        ]
    );

    *refusal.lock().unwrap() = None;
    assert_eq!(fixture.immediate_pass().await, 1);
    assert_eq!(fixture.generations(), 2);
}

#[tokio::test]
async fn the_two_lanes_never_generate_at_once() {
    let fixture = seed_ocr_import(true).await;
    let control = fixture.base.search_control.clone();
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    *control.generate_gate.lock().unwrap() = Some(gate.clone());
    fixture.import_movie().await;
    assert_eq!(
        fixture.state(&fixture.base.series_media_file_id).await,
        Some((Some(SubtitleOcrState::Backlog), None))
    );

    let immediate_app = fixture.app().clone();
    let immediate = tokio::spawn(async move {
        immediate_app
            .run_subtitle_ocr_immediate_pass(&CancellationToken::new())
            .await
    });
    tokio::time::timeout(BOUND, control.generate_entered.notified())
        .await
        .expect("the immediate lane started generating");
    let nightly_app = fixture.app().clone();
    let nightly = tokio::spawn(async move {
        nightly_app
            .run_subtitle_ocr_backlog_until(
                &CancellationToken::new(),
                Utc::now() + chrono::Duration::hours(5),
                &Utc::now,
            )
            .await
    });
    // Enough permits for both to run at once if nothing held them apart.
    gate.add_permits(2);
    let made = tokio::time::timeout(BOUND, immediate)
        .await
        .expect("the immediate lane ends")
        .unwrap()
        .unwrap();
    let summary = tokio::time::timeout(BOUND, nightly)
        .await
        .expect("the nightly run ends")
        .unwrap()
        .unwrap();
    assert_eq!(made, 1);
    assert_eq!(summary.made, 1);
    assert_eq!(fixture.generations(), 2);
    assert_eq!(control.most_generating.load(Ordering::SeqCst), 1);
}
