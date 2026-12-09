use super::*;
use std::assert_matches;

#[tokio::test]
async fn catalog_write_failure_preserves_move_source_and_retry_imports_once() {
    exercise_catalog_write_retry(false).await;
}

#[tokio::test]
async fn catalog_write_retry_refuses_changed_bytes_and_preserves_both_files() {
    exercise_catalog_write_retry(true).await;
}

/// A separate file an earlier run left at the destination without a catalog
/// record, such as a copy, is this import's own when it holds the source's
/// bytes: a retry adopts it as the import's result, records one row for it,
/// and keeps the source. A file of other bytes at that name is refused with
/// its reason, and both files are kept.
#[tokio::test]
async fn retry_adopts_its_own_uncataloged_copy_and_refuses_another_file() {
    let ctx = TestContext::new().await;
    let app = app_with_real_imports(&ctx).await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let source_dir = tempfile::tempdir().unwrap();
    let source = copy_fixture(
        source_dir.path(),
        "h264_aac.mkv",
        "Adopted.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let bytes = std::fs::read(&source).unwrap();
    let dest_root = tempfile::tempdir().unwrap();
    let title = add_movie_title(
        &ctx,
        "adopted-import-title",
        "Adopted Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let run = |name: &'static str| {
        let completed = scryer_completed(
            name,
            source_dir.path().to_str().unwrap(),
            &title.id,
            "movie",
        );
        let (app, user, title_id, source, source_dir) = (
            &app,
            &user,
            title.id.clone(),
            source.clone(),
            source_dir.path().to_path_buf(),
        );
        let ctx = &ctx;
        async move {
            let import_id = queue_import_record(ctx, &completed).await;
            scryer_application::execute_manual_import(
                app,
                user,
                &import_id,
                &title_id,
                Some(&completed),
                vec![movie_manual_mapping(&source)],
                Some(source_dir),
            )
            .await
        }
    };

    let first = run("adopted-import-first").await.unwrap();
    assert!(first[0].success, "{first:#?}");
    let dest = std::path::PathBuf::from(first[0].dest_path.clone().expect("placed"));
    let neighbour = dest.with_file_name("keep-me.nfo");
    std::fs::write(&neighbour, b"unrelated").unwrap();
    // The destination becomes a file of its own with the same bytes, as a
    // copy leaves it, and its catalog record is lost.
    put_separate_file(&dest, &bytes);
    sqlx::query("DELETE FROM media_files WHERE title_id = ?")
        .bind(&title.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();

    let retried = run("adopted-import-retry").await.unwrap();
    assert!(retried[0].success, "{retried:#?}");
    let files = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(std::path::Path::new(&files[0].file_path), dest);
    assert_eq!(std::fs::read(&dest).unwrap(), bytes);
    assert_eq!(
        std::fs::read(&source).unwrap(),
        bytes,
        "a copy keeps its source"
    );
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"unrelated");

    // Another file at the name is not this import's.
    sqlx::query("DELETE FROM media_files WHERE title_id = ?")
        .bind(&title.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    let mut other = bytes.clone();
    let last = other.len() - 1;
    other[last] ^= 1;
    put_separate_file(&dest, &other);
    let refused = run("adopted-import-other").await;
    let refused_reason = match &refused {
        Err(error) => error.reason().map(str::to_owned),
        Ok(results) => results[0].reason_code.clone(),
    };
    assert_eq!(
        refused_reason.as_deref(),
        Some(scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS),
        "{refused:#?}"
    );
    assert_eq!(std::fs::read(&dest).unwrap(), other);
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    assert!(
        ctx.media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap()
            .is_empty()
    );
}

/// Puts `bytes` at `path` as a file of its own, never through a link the
/// path may share with the import's source.
fn put_separate_file(path: &std::path::Path, bytes: &[u8]) {
    let staged = path.with_extension("staged");
    std::fs::write(&staged, bytes).unwrap();
    std::fs::rename(&staged, path).unwrap();
}

async fn exercise_catalog_write_retry(change_source: bool) {
    let ctx = TestContext::new().await;
    let app = app_with_real_imports(&ctx).await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![SettingDefinitionSeed {
            category: "media".into(),
            scope: "system".into(),
            key_name: "import.mode".into(),
            data_type: "string".into(),
            default_value_json: "\"hardlink_or_copy\"".into(),
            is_sensitive: false,
            validation_json: None,
        }])
        .await
        .unwrap();
    ctx.settings_store
        .upsert_setting_value("system", "import.mode", None, "\"move\"", "test", None)
        .await
        .unwrap();
    let source_dir = tempfile::tempdir().unwrap();
    let source = copy_fixture(
        source_dir.path(),
        "h264_aac.mkv",
        "Durable.Movie.2024.1080p.WEB-DL.H264.mkv",
    );
    let bytes = std::fs::read(&source).unwrap();
    let dest_root = tempfile::tempdir().unwrap();
    let title = add_movie_title(
        &ctx,
        "durable-import-title",
        "Durable Movie",
        dest_root.path().to_str().unwrap(),
    )
    .await;
    let completed = scryer_completed(
        "durable-import",
        source_dir.path().to_str().unwrap(),
        &title.id,
        "movie",
    );
    let import_id = queue_import_record(&ctx, &completed).await;
    sqlx::raw_sql(
        "CREATE TRIGGER reject_import_catalog_write BEFORE INSERT ON media_files
        BEGIN SELECT RAISE(ABORT, 'synthetic catalog write failure'); END",
    )
    .execute(ctx.db.pool())
    .await
    .unwrap();
    let results = scryer_application::execute_manual_import(
        &app,
        &user,
        &import_id,
        &title.id,
        Some(&completed),
        vec![movie_manual_mapping(&source)],
        Some(source_dir.path().to_path_buf()),
    )
    .await
    .unwrap();
    assert_eq!(results.len(), 1);
    assert!(!results[0].success, "{results:#?}");
    assert!(
        results[0]
            .error_message
            .as_deref()
            .unwrap_or_default()
            .contains("synthetic catalog write failure"),
        "{results:#?}"
    );
    assert_eq!(
        std::fs::read(&source).unwrap(),
        bytes,
        "failed catalog write must retain the original source"
    );
    assert!(
        ctx.media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap()
            .is_empty()
    );
    sqlx::raw_sql("DROP TRIGGER reject_import_catalog_write")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    if change_source {
        let mut changed = bytes.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        // Move placement may hardlink the source until cleanup. Replace its
        // directory entry so this mutation cannot also change the destination.
        let replacement = source.with_extension("replacement");
        std::fs::write(&replacement, &changed).unwrap();
        std::fs::rename(&replacement, &source).unwrap();
        let error = scryer_application::execute_manual_import(
            &app,
            &user,
            &import_id,
            &title.id,
            Some(&completed),
            vec![movie_manual_mapping(&source)],
            Some(source_dir.path().to_path_buf()),
        )
        .await
        .expect_err("changed content must require reconciliation");
        assert_matches!(
            &error,
            scryer_application::AppError::ManualReconciliationRefused { reason, .. }
                if *reason == scryer_application::error_reasons::import::DESTINATION_CONTENT_DIFFERS,
            "{error}"
        );
        assert_eq!(std::fs::read(&source).unwrap(), changed);
        assert!(
            ctx.media_files
                .list_media_files_for_title(&title.id)
                .await
                .unwrap()
                .is_empty()
        );
        // Restoring the original source permits recovery against the untouched
        // destination, proving the rejected retry did not overwrite it.
        std::fs::write(&source, &bytes).unwrap();
    }
    let results = scryer_application::execute_manual_import(
        &app,
        &user,
        &import_id,
        &title.id,
        Some(&completed),
        vec![movie_manual_mapping(&source)],
        Some(source_dir.path().to_path_buf()),
    )
    .await
    .unwrap();
    assert!(results[0].success, "{results:#?}");
    let files = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(std::fs::read(&files[0].file_path).unwrap(), bytes);
    assert!(
        !source.exists(),
        "successful move removes the source only after catalog persistence"
    );
}
