//! The subtitle upgrade pass: a subtitle Scryer chose below a full match is
//! searched for again and replaced only by a clearly better one, and only
//! while nobody has changed it.

use super::*;

use std::sync::atomic::Ordering;

use scryer_domain::{ExternalSubtitleSourceKind, SubtitleDownload};

use super::subtitle_circuit::{
    HEALTHY_PROVIDER, ProviderCalls, circuit_fixture_with_stores, only_file,
};
use super::subtitle_permissions::StubSubtitleDownloadRepo;
use crate::subtitles::missing::InMemorySubtitleWantedRepository;
use crate::subtitles::upgrade::SUBTITLE_UPGRADE_INTERVAL_HOURS;

struct UpgradeFixture {
    app: AppUseCase,
    calls: ProviderCalls,
    downloads: Arc<StubSubtitleDownloadRepo>,
    wanted: Arc<InMemorySubtitleWantedRepository>,
    tempdir: tempfile::TempDir,
    now: chrono::DateTime<Utc>,
}

impl UpgradeFixture {
    /// One movie with one file, searched by the healthy provider, which
    /// offers a subtitle scoring 90 plus `bonus`.
    async fn new(bonus: i32) -> Self {
        let downloads = Arc::new(StubSubtitleDownloadRepo::default());
        let wanted = Arc::new(InMemorySubtitleWantedRepository::default());
        let (app, calls, tempdir) = circuit_fixture_with_stores(
            1,
            true,
            &[HEALTHY_PROVIDER],
            Some((downloads.clone(), wanted.clone())),
        )
        .await;
        // Whole seconds, as stored; the fixture's rows were written at the
        // real time, so the clock starts there.
        let now = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0).unwrap();
        app.runtime.environment.set_fixed_now_for_tests(Some(now));
        calls.healthy_score_bonus.store(bonus, Ordering::SeqCst);
        Self {
            app,
            calls,
            downloads,
            wanted,
            tempdir,
            now,
        }
    }

    async fn cycle(&self) {
        self.app
            .run_subtitle_search_job_settled()
            .await
            .expect("subtitle cycle runs");
    }

    fn advance(&mut self, by: chrono::Duration) {
        self.now += by;
        self.app
            .runtime
            .environment
            .set_fixed_now_for_tests(Some(self.now));
    }

    async fn set_upgrades(&self, on: bool) {
        self.save_settings(|settings| settings.upgrade_enabled = Some(on))
            .await;
    }

    async fn set_search_on_import(&self, on: bool) {
        self.save_settings(|settings| settings.auto_download_on_import = on)
            .await;
    }

    async fn save_settings(&self, change: impl FnOnce(&mut UpdateSubtitleSettings)) {
        let current = self.app.subtitle_settings().await.expect("settings");
        let mut settings = UpdateSubtitleSettings {
            enabled: current.enabled,
            languages: current.languages.clone(),
            legacy_exclude_positions: Vec::new(),
            auto_download_on_import: current.auto_download_on_import,
            minimum_score_series: current.minimum_score_series,
            minimum_score_movie: current.minimum_score_movie,
            search_interval_hours: current.search_interval_hours,
            include_ai_translated: current.include_ai_translated,
            include_machine_translated: current.include_machine_translated,
            sync_enabled: current.sync_enabled,
            sync_threshold_series: current.sync_threshold_series,
            sync_threshold_movie: current.sync_threshold_movie,
            sync_max_offset_seconds: current.sync_max_offset_seconds,
            count_embedded_image_subtitles: None,
            upgrade_enabled: None,
            upgrade_window_days: None,
            clean_downloaded_subtitles: None,
            ocr_enabled: None,
            ocr_backlog_time: None,
            ocr_backlog_hours: None,
        };
        change(&mut settings);
        self.app
            .update_subtitle_settings(&test_admin_user(), settings)
            .await
            .expect("save subtitle settings");
    }

    /// Replace the movie's only file with a better one, as an upgrade import
    /// does, then let every background task it started finish. `transcode`
    /// makes the new file a finished encode of the old one instead. Returns
    /// the new file's id.
    async fn upgrade_only_file(&self, transcode: bool) -> String {
        let app = self.app.with_test_overrides(|services| {
            services.with_file_importer(Arc::new(CopyingFileImporter))
        });
        let (title, file) = only_file(&app).await;
        let source = self.tempdir.path().join("Quiet.Meridian.0.2160p.mkv");
        std::fs::write(&source, b"better video").expect("write the better file");
        let dest = Path::new(&file.file_path).with_file_name("Quiet Meridian 0 - 2160p.mkv");
        let recycle = crate::upgrade::resolve_old_file_recycle_context(&app, &title, &file)
            .await
            .expect("recycle context");
        let prepared = crate::post_download_gate::PreparedImportCandidate {
            parsed: crate::parse_release_metadata("Quiet.Meridian.0.2160p.WEB-DL.x265-QUILL"),
            accepted: Box::new(crate::post_download_gate::ImportedFileAcceptance {
                analysis: None,
                scan_error: None,
                rule_file_doc: None,
                audio_language_warning: None,
                container_truncation: None,
            }),
            rescore_changes: Vec::new(),
            source_snapshot: test_import_source_snapshot(&source).expect("source snapshot"),
            release_listing_json: None,
            produced_from: transcode
                .then(|| crate::MediaFileSource::external_encode_of(&file, self.now)),
            paired_link_proof: None,
        };
        let result = crate::upgrade::execute_upgrade(
            &app,
            &test_admin_user(),
            "synthetic-upgrade-import",
            &title,
            &file,
            &file.profile_slot,
            &source,
            &dest,
            &prepared,
            prepared.parsed.quality.as_deref(),
            200,
            100,
            None,
            &[],
            &[],
            Some(&recycle.media_root),
            Some(&recycle.media_root),
            &recycle.recycle_config,
            scryer_domain::ImportMode::HardlinkOrCopy,
            None,
            None,
            &crate::post_download_gate::TitleBadFiles::for_title(&title.id),
        )
        .await
        .expect("upgrade runs");
        let crate::upgrade::UpgradeResult::Upgraded(outcome) = result else {
            panic!("the better file replaces the old one");
        };
        assert_ne!(outcome.new_file_id, file.id);
        within_deadline(
            "the upgrade's background work",
            app.restore_coordinator().tracked_work_finished(),
        )
        .await;
        outcome.new_file_id
    }

    async fn only_download(&self) -> SubtitleDownload {
        let rows = self.downloads.rows.lock().await;
        assert_eq!(rows.len(), 1, "one recorded subtitle: {rows:?}");
        rows[0].clone()
    }

    /// Every file under the fixture's folder, with its bytes.
    fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in std::fs::read_dir(dir).expect("read dir") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    let bytes = std::fs::read(&path).expect("read file");
                    out.push((path, bytes));
                }
            }
        }
        let mut out = Vec::new();
        walk(self.tempdir.path(), &mut out);
        out.sort();
        out
    }
}

fn due_interval() -> chrono::Duration {
    chrono::Duration::hours(SUBTITLE_UPGRADE_INTERVAL_HOURS) + chrono::Duration::seconds(1)
}

#[tokio::test(start_paused = true)]
async fn a_subtitle_below_a_full_match_is_replaced_by_a_clearly_better_one() {
    let mut fixture = UpgradeFixture::new(0).await;
    let (_title, file) = only_file(&fixture.app).await;
    let video_path = PathBuf::from(&file.file_path);
    fixture.cycle().await;

    let first = fixture.only_download().await;
    assert_eq!(first.score, Some(90));
    let rows = fixture.wanted.upgrade_rows();
    assert_eq!(
        rows.len(),
        1,
        "a subtitle below a full match is kept watching"
    );
    assert_eq!(rows[0].subtitle_download_id, first.id);
    let expires_at = rows[0].expires_at;
    let old_bytes = std::fs::read(&first.file_path).expect("read first subtitle");
    let before = fixture.files();

    // Nothing is due yet: the next cycle reads and writes nothing more.
    let writes = fixture.wanted.writes();
    let searches = fixture.calls.healthy_searches.load(Ordering::SeqCst);
    fixture.cycle().await;
    assert_eq!(
        fixture.wanted.writes(),
        writes,
        "an idle cycle writes nothing"
    );
    assert_eq!(
        fixture.calls.healthy_searches.load(Ordering::SeqCst),
        searches
    );

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    let second = fixture.only_download().await;
    assert_ne!(second.id, first.id, "the replacement has its own record");
    assert_eq!(second.score, Some(102));
    assert_eq!(second.source_kind, ExternalSubtitleSourceKind::Downloaded);
    let new_bytes = std::fs::read(&second.file_path).expect("read new subtitle");
    assert_ne!(new_bytes, old_bytes);
    let in_bin = |path: &Path| {
        path.components()
            .any(|part| part.as_os_str() == ".scryer-recycle")
    };
    assert!(!before.iter().any(|(path, _)| in_bin(path)));
    let (recycled, outside): (Vec<_>, Vec<_>) = fixture
        .files()
        .into_iter()
        .partition(|(path, _)| in_bin(path));
    assert!(
        recycled.iter().any(|(_, bytes)| *bytes == old_bytes),
        "the replaced subtitle is in the recycle bin: {recycled:?}"
    );
    // Outside the bin, only the subtitle changed: its path holds the new
    // file and nothing else, and every other file is as it was.
    let mut expected = before
        .into_iter()
        .filter(|(path, _)| path != Path::new(&first.file_path))
        .collect::<Vec<_>>();
    expected.push((PathBuf::from(&second.file_path), new_bytes.clone()));
    expected.sort();
    assert_eq!(outside, expected);
    assert_eq!(
        std::fs::read(&video_path).expect("video survives"),
        b"video"
    );
    let rows = fixture.wanted.upgrade_rows();
    assert_eq!(rows.len(), 1, "still below a full match: {rows:?}");
    assert_eq!(rows[0].subtitle_download_id, second.id);
    assert_eq!(
        rows[0].expires_at, expires_at,
        "the window does not restart"
    );
}

#[tokio::test(start_paused = true)]
async fn an_edited_subtitle_is_left_alone_and_watched_no_more() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    std::fs::write(
        &first.file_path,
        b"1\n00:00:01,000 --> 00:00:02,000\nmy own fix\n",
    )
    .expect("edit subtitle");
    let before = fixture.files();

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    assert_eq!(fixture.files(), before, "nothing moved, written or removed");
    assert_eq!(fixture.only_download().await.id, first.id);
    assert!(fixture.wanted.upgrade_rows().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_subtitle_only_a_little_better_does_not_replace_it() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    let before = fixture.files();
    let downloads = fixture.calls.healthy_downloads.load(Ordering::SeqCst);

    fixture.advance(due_interval());
    fixture.calls.healthy_score_bonus.store(5, Ordering::SeqCst);
    fixture.cycle().await;

    assert_eq!(fixture.files(), before);
    assert_eq!(fixture.only_download().await.id, first.id);
    assert_eq!(
        fixture.calls.healthy_downloads.load(Ordering::SeqCst),
        downloads,
        "nothing clearly better is not fetched"
    );
    let rows = fixture.wanted.upgrade_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].attempts, 1);
    assert!(rows[0].due_at > fixture.now, "searched again later");
}

#[tokio::test(start_paused = true)]
async fn a_full_match_is_not_watched() {
    let fixture = UpgradeFixture::new(29).await;
    fixture.cycle().await;
    assert_eq!(fixture.only_download().await.score, Some(119));
    assert!(fixture.wanted.upgrade_rows().is_empty());
}

#[tokio::test(start_paused = true)]
async fn with_upgrades_off_nothing_is_watched() {
    let fixture = UpgradeFixture::new(0).await;
    fixture.set_upgrades(false).await;
    fixture.cycle().await;
    assert_eq!(fixture.only_download().await.score, Some(90));
    assert!(fixture.wanted.upgrade_rows().is_empty());
}

#[tokio::test(start_paused = true)]
async fn turning_upgrades_off_forgets_what_was_watched_and_on_again_starts_fresh() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    assert_eq!(fixture.wanted.upgrade_rows().len(), 1);

    fixture.set_upgrades(false).await;
    assert!(
        fixture.wanted.upgrade_rows().is_empty(),
        "turning upgrades off clears the watched rows in the same save"
    );
    fixture.set_upgrades(true).await;
    assert!(fixture.wanted.upgrade_rows().is_empty());

    let first = fixture.only_download().await;
    let downloads = fixture.calls.healthy_downloads.load(Ordering::SeqCst);
    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;
    assert_eq!(
        fixture.only_download().await.id,
        first.id,
        "a subtitle chosen before upgrades were off is not searched again"
    );
    assert_eq!(
        fixture.calls.healthy_downloads.load(Ordering::SeqCst),
        downloads
    );
}

#[tokio::test(start_paused = true)]
async fn with_the_recycle_bin_off_no_provider_search_or_download_is_spent() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    fixture
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            crate::SETTINGS_SCOPE_MEDIA,
            crate::RECYCLE_BIN_ENABLED_KEY,
            None,
            "false".to_string(),
            crate::SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("switch the recycle bin off");
    let before = fixture.files();
    let searches = fixture.calls.healthy_searches.load(Ordering::SeqCst);
    let downloads = fixture.calls.healthy_downloads.load(Ordering::SeqCst);

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    assert_eq!(fixture.files(), before, "nothing moved, written or removed");
    assert_eq!(fixture.only_download().await.id, first.id);
    assert_eq!(
        fixture.calls.healthy_searches.load(Ordering::SeqCst),
        searches,
        "no provider search"
    );
    assert_eq!(
        fixture.calls.healthy_downloads.load(Ordering::SeqCst),
        downloads,
        "no provider download"
    );
    let rows = fixture.wanted.upgrade_rows();
    assert_eq!(rows.len(), 1, "kept for when the bin is back: {rows:?}");
    assert!(rows[0].due_at > fixture.now);
}

#[tokio::test(start_paused = true)]
async fn a_new_name_taken_by_another_file_is_refused_once_and_never_fetched_again() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    // The recorded subtitle lives under another name than a new download
    // takes, and a file Scryer did not write holds that new name.
    let taken = PathBuf::from(&first.file_path);
    let old = taken.with_file_name("synthetic-old-name.srt");
    std::fs::rename(&taken, &old).expect("move the recorded subtitle");
    std::fs::write(&taken, b"operator's own subtitle").expect("taken name");
    {
        let mut rows = fixture.downloads.rows.lock().await;
        rows[0].file_path = old.to_string_lossy().into_owned();
    }
    let before = fixture.files();

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    assert_eq!(fixture.files(), before, "nothing moved, written or removed");
    assert!(
        !before.iter().any(|(path, _)| path
            .components()
            .any(|part| part.as_os_str() == ".scryer-recycle")),
        "no recycle entry: {before:?}"
    );
    assert_eq!(fixture.only_download().await.id, first.id);
    assert!(
        fixture.wanted.upgrade_rows().is_empty(),
        "the row is dropped so the same file is not fetched again"
    );
    let downloads = fixture.calls.healthy_downloads.load(Ordering::SeqCst);
    fixture.advance(due_interval());
    fixture.cycle().await;
    assert_eq!(
        fixture.calls.healthy_downloads.load(Ordering::SeqCst),
        downloads
    );
}

#[tokio::test(start_paused = true)]
async fn a_record_that_cannot_be_written_after_the_swap_stops_watching_the_old_one() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    let old_bytes = std::fs::read(&first.file_path).expect("first subtitle");
    fixture
        .downloads
        .fail_upgrade_record
        .store(true, Ordering::SeqCst);

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    let new_bytes = std::fs::read(&first.file_path).expect("new subtitle in place");
    assert_ne!(new_bytes, old_bytes, "the file on disk is the new one");
    assert!(
        fixture.wanted.upgrade_rows().is_empty(),
        "the old row is dropped, not rescheduled"
    );
}

#[tokio::test(start_paused = true)]
async fn a_subtitle_under_no_library_root_is_watched_no_more() {
    let mut fixture = UpgradeFixture::new(0).await;
    fixture.cycle().await;
    let first = fixture.only_download().await;
    // The record now names a copy outside every library root.
    let outside = tempfile::tempdir().expect("outside tempdir");
    let copy = outside.path().join("Synthetic Outside.eng.srt");
    let bytes = std::fs::read(&first.file_path).expect("first subtitle");
    std::fs::write(&copy, &bytes).expect("outside copy");
    {
        let mut rows = fixture.downloads.rows.lock().await;
        rows[0].file_path = copy.to_string_lossy().into_owned();
    }
    let before = fixture.files();
    let searches = fixture.calls.healthy_searches.load(Ordering::SeqCst);

    fixture.advance(due_interval());
    fixture
        .calls
        .healthy_score_bonus
        .store(12, Ordering::SeqCst);
    fixture.cycle().await;

    assert_eq!(fixture.files(), before, "nothing moved, written or removed");
    assert_eq!(std::fs::read(&copy).expect("outside copy survives"), bytes);
    assert_eq!(
        fixture.calls.healthy_searches.load(Ordering::SeqCst),
        searches,
        "no provider search"
    );
    assert!(
        fixture.wanted.upgrade_rows().is_empty(),
        "dropped, not searched again every interval"
    );
}

#[tokio::test(start_paused = true)]
async fn an_upgrade_import_starts_one_subtitle_search_for_the_new_file() {
    let fixture = UpgradeFixture::new(0).await;
    fixture.set_search_on_import(true).await;

    let new_file_id = fixture.upgrade_only_file(false).await;

    assert_eq!(fixture.calls.healthy_searches.load(Ordering::SeqCst), 1);
    assert_eq!(
        fixture.only_download().await.media_file_id,
        new_file_id,
        "the search is for the file that replaced the old one"
    );
}

#[tokio::test(start_paused = true)]
async fn an_upgrade_import_starts_no_subtitle_search_with_the_setting_off() {
    let fixture = UpgradeFixture::new(0).await;
    fixture.set_search_on_import(false).await;

    fixture.upgrade_only_file(false).await;

    assert_eq!(fixture.calls.healthy_searches.load(Ordering::SeqCst), 0);
    assert!(fixture.downloads.rows.lock().await.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_transcode_that_replaces_its_original_starts_no_subtitle_search() {
    let fixture = UpgradeFixture::new(0).await;
    fixture.set_search_on_import(true).await;

    fixture.upgrade_only_file(true).await;

    assert_eq!(fixture.calls.healthy_searches.load(Ordering::SeqCst), 0);
    assert!(fixture.downloads.rows.lock().await.is_empty());
}
