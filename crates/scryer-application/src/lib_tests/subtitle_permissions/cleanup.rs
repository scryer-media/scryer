//! Fixing recognition errors in a recorded subtitle with a plugin's cleanup
//! rules: the preview writes nothing, and the apply follows the same path
//! and guards as a shift.

use super::*;

const FIXED_SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nSynthetic fixed line\n";

fn with_cleanup(fixture: &SubtitleFixture, output: &[u8]) {
    *fixture.search_control.cleanup_output.lock().unwrap() = Some(output.to_vec());
}

#[tokio::test]
async fn a_cleanup_preview_writes_nothing_and_its_apply_puts_it_in_place() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let manager = subtitle_manager_for(&fixture.movie_library_id);

    let preview = fixture
        .app
        .preview_subtitle_cleanup(&manager, &fixture.movie_subtitle_id)
        .await
        .expect("preview");
    assert_eq!(preview.text.as_bytes(), FIXED_SRT);
    assert_eq!(preview.cleanup_changes, Some(1));
    assert_eq!(
        preview.content_hash,
        crate::subtitles::upgrade::subtitle_content_hash(FIXED_SRT)
    );
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());

    let applied = fixture
        .app
        .apply_subtitle_cleanup(&manager, &fixture.movie_subtitle_id, &preview.content_hash)
        .await
        .expect("apply");
    assert_eq!(applied.id, fixture.movie_subtitle_id);
    assert_eq!(std::fs::read(&path).unwrap(), FIXED_SRT);
    assert_eq!(recycled_with(fixture._tempdir.path(), SYNTHETIC_SRT), 1);
    assert_eq!(
        *fixture.subtitle_downloads.adjusted.lock().await,
        vec![(fixture.movie_subtitle_id.clone(), None)]
    );
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn a_cleanup_is_refused_without_rules_for_the_language_or_on_a_failure() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let manager = subtitle_manager_for(&fixture.movie_library_id);

    // No cleanup plugin has rules for English.
    let error = fixture
        .app
        .preview_subtitle_cleanup(&manager, &fixture.movie_subtitle_id)
        .await
        .expect_err("no rules");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::CleanupLanguageUnsupported)
    );

    with_cleanup(&fixture, CLEANUP_FAILS);
    let error = fixture
        .app
        .apply_subtitle_cleanup(&manager, &fixture.movie_subtitle_id, "not-reached")
        .await
        .expect_err("the plugin fails");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::CleanupFailed)
    );

    // The rules change nothing: there is nothing to apply.
    with_cleanup(&fixture, SYNTHETIC_SRT);
    let preview = fixture
        .app
        .preview_subtitle_cleanup(&manager, &fixture.movie_subtitle_id)
        .await
        .expect("preview");
    let error = fixture
        .app
        .apply_subtitle_cleanup(&manager, &fixture.movie_subtitle_id, &preview.content_hash)
        .await
        .expect_err("unchanged");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyUnchanged)
    );

    // The rules now give something other than what was previewed.
    with_cleanup(&fixture, FIXED_SRT);
    let error = fixture
        .app
        .apply_subtitle_cleanup(&manager, &fixture.movie_subtitle_id, &preview.content_hash)
        .await
        .expect_err("preview changed");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyPreviewChanged)
    );

    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn a_cleanup_of_a_subtitle_that_is_not_utf8_srt_is_refused() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, _neighbours) = adjustable_movie(&fixture).await;
    std::fs::write(&path, [0xFF, 0xFE, 0x31, 0x00]).unwrap();
    let error = fixture
        .app
        .preview_subtitle_cleanup(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_subtitle_id,
        )
        .await
        .expect_err("not UTF-8");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::CleanupFormatUnsupported)
    );
    assert!(fixture.search_control.cleaned.lock().unwrap().is_empty());
}

#[tokio::test]
async fn with_the_recycle_bin_off_a_cleanup_apply_is_refused_and_nothing_is_touched() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, neighbours) = adjustable_movie(&fixture).await;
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
    let error = fixture
        .app
        .apply_subtitle_cleanup(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_subtitle_id,
            "not-reached",
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyRecycleBinUnavailable)
    );
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert!(fixture.search_control.cleaned.lock().unwrap().is_empty());
    assert_neighbours_kept(&neighbours);
}

#[cfg(unix)]
#[tokio::test]
async fn a_linked_subtitle_is_never_cleaned() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let target = fixture._tempdir.path().join("elsewhere.eng.srt");
    std::fs::write(&target, SYNTHETIC_SRT).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let error = fixture
        .app
        .apply_subtitle_cleanup(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_subtitle_id,
            "not-reached",
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::SidecarSymlinkForbidden)
    );
    assert_eq!(std::fs::read_link(&path).unwrap(), target);
    assert_eq!(std::fs::read(&target).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn a_failed_cleanup_placement_puts_the_old_subtitle_back() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let folder = path.parent().unwrap().to_path_buf();
    let manager = subtitle_manager_for(&fixture.movie_library_id);
    let preview = fixture
        .app
        .preview_subtitle_cleanup(&manager, &fixture.movie_subtitle_id)
        .await
        .expect("preview");
    crate::subtitles::upgrade::set_before_placement_hook_for_tests(move || {
        crate::subtitles::upgrade::remove_staged_partials_for_tests(&folder)
    });
    fixture
        .app
        .apply_subtitle_cleanup(&manager, &fixture.movie_subtitle_id, &preview.content_hash)
        .await
        .expect_err("placement fails");
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert_eq!(recycled_with(fixture._tempdir.path(), SYNTHETIC_SRT), 0);
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn cleanup_needs_manage_subtitles_on_the_library() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let (path, _neighbours) = adjustable_movie(&fixture).await;
    for actor in [
        viewer_for(&fixture.movie_library_id),
        subtitle_manager_for(&fixture.series_library_id),
    ] {
        assert_unauthorized(
            fixture
                .app
                .preview_subtitle_cleanup(&actor, &fixture.movie_subtitle_id)
                .await,
            "cleanup preview",
        );
        assert_unauthorized(
            fixture
                .app
                .apply_subtitle_cleanup(&actor, &fixture.movie_subtitle_id, "not-reached")
                .await
                .map(|record| record.id),
            "cleanup apply",
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
}

#[tokio::test]
async fn an_uploaded_srt_is_cleaned_when_cleaning_is_on() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    with_cleanup(&fixture, FIXED_SRT);
    let upload = |language: &str| crate::subtitles::manual::UploadSubtitleRequest {
        media_file_id: fixture.movie_media_file_id.clone(),
        language: language.to_string(),
        forced: false,
        hearing_impaired: false,
        file_name: "synthetic.srt".to_string(),
        content: SYNTHETIC_SRT.to_vec(),
    };
    // Off: the upload is saved as it came.
    let kept = fixture
        .app
        .upload_subtitle(&fixture.admin, upload("fra"))
        .await
        .expect("upload");
    assert_eq!(std::fs::read(&kept.file_path).unwrap(), SYNTHETIC_SRT);
    assert!(fixture.search_control.cleaned.lock().unwrap().is_empty());

    fixture
        .app
        .upsert_system_setting_json("subtitles.clean_downloaded_subtitles", &true, None)
        .await
        .expect("turn cleaning on");
    let cleaned = fixture
        .app
        .upload_subtitle(&fixture.admin, upload("deu"))
        .await
        .expect("upload");
    assert_eq!(std::fs::read(&cleaned.file_path).unwrap(), FIXED_SRT);

    // A failed cleanup keeps the upload as it came.
    with_cleanup(&fixture, CLEANUP_FAILS);
    let failed = fixture
        .app
        .upload_subtitle(&fixture.admin, upload("ita"))
        .await
        .expect("upload");
    assert_eq!(std::fs::read(&failed.file_path).unwrap(), SYNTHETIC_SRT);
}
