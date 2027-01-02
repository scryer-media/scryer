//! Keeping the operator's disc key files: a body streamed into the key
//! folder is kept whole under the name Scryer builds, and every refusal
//! leaves the folder as it was.

use super::*;

fn app_with_key_folder() -> (AppUseCase, Arc<TrackingImportRepo>, tempfile::TempDir) {
    let harness = bootstrap_media_request_app();
    let imports = Arc::new(TrackingImportRepo::default());
    let root = tempfile::tempdir().expect("temp dir");
    let dir = root.path().join("optical-keys");
    let app = harness.app.with_test_overrides(|services| {
        services
            .with_imports(imports.clone())
            .with_optical_keys_dir(dir)
    });
    (app, imports, root)
}

fn body(
    pieces: &[&'static [u8]],
) -> impl futures_util::Stream<Item = Result<&'static [u8], std::convert::Infallible>> {
    futures_util::stream::iter(pieces.iter().copied().map(Ok).collect::<Vec<_>>())
}

/// Every entry in the key folder, by name; empty when it was never made.
fn kept_names(root: &tempfile::TempDir) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(root.path().join("optical-keys")) else {
        return Vec::new();
    };
    let mut names = listing
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();
    names
}

#[tokio::test]
async fn a_streamed_key_file_is_kept_whole_and_recorded() {
    let (app, imports, root) = app_with_key_folder();
    let admin = test_admin_user();

    let file = app
        .add_optical_key_file_streamed(
            &admin,
            "KEYDB.cfg",
            body(&[b"synthetic ", b"key ", b"bytes"]),
        )
        .await
        .expect("the key file is kept");

    assert_eq!(file.name, "KEYDB.cfg");
    assert_eq!(file.size_bytes, 19);
    assert_eq!(
        file.blake3,
        blake3::hash(b"synthetic key bytes").to_hex().to_string()
    );
    assert_eq!(kept_names(&root), [format!("{}.key", file.id)]);
    assert_eq!(
        std::fs::read(
            root.path()
                .join("optical-keys")
                .join(format!("{}.key", file.id))
        )
        .unwrap(),
        b"synthetic key bytes"
    );
    assert_eq!(*imports.optical_key_files.lock().await, [file]);
}

#[tokio::test]
async fn an_empty_streamed_key_file_is_refused_and_leaves_nothing() {
    let (app, imports, root) = app_with_key_folder();
    let error = app
        .add_optical_key_file_streamed(&test_admin_user(), "KEYDB.cfg", body(&[b""]))
        .await
        .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(crate::optical::refusal::OpticalReason::KeyFileEmpty.code())
    );
    assert!(kept_names(&root).is_empty());
    assert!(imports.optical_key_files.lock().await.is_empty());
}

#[tokio::test]
async fn a_seventeenth_key_file_is_refused_before_its_body_is_read() {
    let (app, imports, root) = app_with_key_folder();
    let admin = test_admin_user();
    for index in 0..scryer_domain::MAX_OPTICAL_KEY_FILES {
        app.add_optical_key_file_streamed(&admin, &format!("keys-{index}.cfg"), body(&[b"k"]))
            .await
            .expect("up to the limit is kept");
    }
    let before = kept_names(&root);
    assert_eq!(before.len(), scryer_domain::MAX_OPTICAL_KEY_FILES);

    let read = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let marker = read.clone();
    let watched = futures_util::stream::once(async move {
        marker.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok::<_, std::convert::Infallible>(&b"one too many"[..])
    });
    let error = app
        .add_optical_key_file_streamed(&admin, "extra.cfg", watched)
        .await
        .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(crate::optical::refusal::OpticalReason::KeyFileLimit.code())
    );
    assert!(!read.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(kept_names(&root), before);
    assert_eq!(
        imports.optical_key_files.lock().await.len(),
        scryer_domain::MAX_OPTICAL_KEY_FILES
    );
}

#[tokio::test]
async fn a_streamed_key_file_needs_the_settings_permission() {
    let (app, _imports, root) = app_with_key_folder();
    let viewer = library_permission_user_with_grants("key-file-viewer", &[]);
    let error = app
        .add_optical_key_file_streamed(&viewer, "KEYDB.cfg", body(&[b"k"]))
        .await
        .unwrap_err();
    assert!(
        matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        ),
        "{error:?}"
    );
    assert!(kept_names(&root).is_empty());
}

/// A worker's fetch of a key file reads the optical settings once, not for
/// each piece, and a change of the switch or of the worker's own setting
/// reaches the next piece.
#[tokio::test]
async fn key_file_pieces_read_the_optical_settings_once_until_they_change() {
    let (mut app, _imports, _root) = app_with_key_folder();
    let settings = Arc::new(StoredSettingsRepo::default());
    app.services.config.settings = settings.clone();
    let admin = test_admin_user();
    let on = crate::optical::settings::OpticalSettings {
        enabled: true,
        ..Default::default()
    };
    app.update_optical_settings(&admin, on.clone())
        .await
        .expect("disc import on");
    let file = app
        .add_optical_key_file_streamed(&admin, "KEYDB.cfg", body(&[b"synthetic key bytes"]))
        .await
        .expect("the key file is kept");
    let settings_read = |settings: &StoredSettingsRepo| {
        settings
            .read_log()
            .into_iter()
            .filter(|key| key.starts_with("optical."))
            .count()
    };

    // Turning disc import on tells the workers, which reads the settings;
    // start as after a restart, with none read.
    *app.runtime.imports.optical_key_access.lock().await = None;
    settings.reset_read_log();
    let piece = |offset: u64| {
        let app = app.clone();
        let id = file.id.clone();
        async move {
            app.read_optical_key_file("worker-a", &id, offset, 4)
                .await
                .expect("a piece")
        }
    };
    assert_eq!(piece(0).await, b"synt");
    let first = settings_read(&settings);
    assert!(first > 0, "the first piece reads the settings");
    for offset in [4, 8, 12] {
        assert_eq!(
            piece(offset).await,
            b"synthetic key bytes"[offset as usize..offset as usize + 4]
        );
    }
    assert_eq!(settings_read(&settings), first, "later pieces read none");

    app.set_optical_worker_enabled(&admin, "worker-a", false)
        .await
        .expect("worker off");
    assert!(
        app.read_optical_key_file("worker-a", &file.id, 0, 4)
            .await
            .is_err()
    );
    app.read_optical_key_file("worker-b", &file.id, 0, 4)
        .await
        .expect("another worker still fetches");
    app.set_optical_worker_enabled(&admin, "worker-a", true)
        .await
        .expect("worker on");
    app.read_optical_key_file("worker-a", &file.id, 0, 4)
        .await
        .expect("the worker fetches again");
    app.update_optical_settings(
        &admin,
        crate::optical::settings::OpticalSettings {
            enabled: false,
            ..on
        },
    )
    .await
    .expect("disc import off");
    assert!(
        app.read_optical_key_file("worker-a", &file.id, 0, 4)
            .await
            .is_err()
    );
}

/// A body that sends one piece, then waits for `release` before it ends.
fn held_body(
    release: tokio::sync::oneshot::Receiver<()>,
) -> impl futures_util::Stream<Item = Result<&'static [u8], std::convert::Infallible>> {
    futures_util::stream::unfold((0u8, Some(release)), |(step, release)| async move {
        match step {
            0 => Some((Ok(&b"synthetic key bytes"[..]), (1, release))),
            1 => {
                let _ = release.expect("held once").await;
                None
            }
            _ => None,
        }
    })
}

#[tokio::test]
async fn a_second_key_file_upload_is_told_to_wait_for_the_first() {
    let (app, imports, root) = app_with_key_folder();
    let admin = test_admin_user();
    let (release, held) = tokio::sync::oneshot::channel();
    let first = tokio::spawn({
        let app = app.clone();
        let admin = admin.clone();
        async move {
            app.add_optical_key_file_streamed(&admin, "first.cfg", held_body(held))
                .await
        }
    });
    // The first upload holds the permit once it is running.
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while app
            .runtime
            .imports
            .optical_key_file_upload
            .try_lock()
            .is_ok()
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the first upload starts");

    let read = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let marker = read.clone();
    let watched = futures_util::stream::once(async move {
        marker.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok::<_, std::convert::Infallible>(&b"second"[..])
    });
    let error = app
        .add_optical_key_file_streamed(&admin, "second.cfg", watched)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(crate::optical::refusal::OpticalReason::KeyFileUploadBusy.code())
    );
    assert!(matches!(error, AppError::TemporaryUnavailable { .. }));
    assert!(!read.load(std::sync::atomic::Ordering::SeqCst));

    release.send(()).expect("first upload waits");
    let file = first.await.unwrap().expect("the first upload is kept");
    assert_eq!(kept_names(&root), [format!("{}.key", file.id)]);
    // Once it has finished, the next upload is taken.
    app.add_optical_key_file_streamed(&admin, "second.cfg", body(&[b"second"]))
        .await
        .expect("the next upload is kept");
    assert_eq!(imports.optical_key_files.lock().await.len(), 2);
}

#[tokio::test]
async fn a_dropped_upload_still_records_the_key_file_it_kept() {
    let (app, imports, root) = app_with_key_folder();
    let admin = test_admin_user();
    // Holding the key file list keeps the commit and its row waiting, so the
    // request can be dropped between them.
    let cached = app.runtime.imports.optical_key_files.clone();
    let baseline = Arc::strong_count(&cached);
    let held = cached.lock().await;
    let upload = tokio::spawn({
        let app = app.clone();
        async move {
            app.add_optical_key_file_streamed(&admin, "KEYDB.cfg", body(&[b"synthetic key"]))
                .await
        }
    });
    // The upload's clone of the application is made in the same step as the
    // unit that commits, so a further count means that unit is running.
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while Arc::strong_count(&cached) <= baseline + 1 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the commit unit starts");
    upload.abort();
    assert!(upload.await.unwrap_err().is_cancelled());
    drop(held);

    // The unit finishes on its own and releases the upload permit.
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        loop {
            if app
                .runtime
                .imports
                .optical_key_file_upload
                .try_lock()
                .is_ok()
            {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the commit unit ends");
    let rows = imports.optical_key_files.lock().await.clone();
    assert_eq!(rows.len(), 1);
    assert_eq!(kept_names(&root), [format!("{}.key", rows[0].id)]);
}

/// An older database restored beside a newer key folder leaves a finished
/// key file without its row: it is the operator's, so start-up keeps it,
/// and it is listed and goes only when it is removed by hand.
#[tokio::test]
async fn a_key_file_without_its_row_survives_start_up_until_it_is_removed() {
    use crate::optical::OpticalKeyFileView;

    let (app, imports, root) = app_with_key_folder();
    let admin = test_admin_user();
    let kept = app
        .add_optical_key_file_streamed(&admin, "kept.cfg", body(&[b"synthetic kept"]))
        .await
        .expect("the first key file is kept");
    let lost = app
        .add_optical_key_file_streamed(&admin, "lost.cfg", body(&[b"synthetic lost"]))
        .await
        .expect("the second key file is kept");
    // The restored database is older than the second key file.
    imports
        .optical_key_files
        .lock()
        .await
        .retain(|file| file.id == kept.id);
    let dir = root.path().join("optical-keys");
    let staged = ".scryer-0a1b2c3d4.partial";
    std::fs::write(dir.join(staged), b"synthetic staged upload").unwrap();
    std::fs::write(dir.join("operator-notes.txt"), b"synthetic notes").unwrap();

    app.sweep_optical_key_folder().await;

    let mut expected = vec![
        format!("{}.key", kept.id),
        format!("{}.key", lost.id),
        "operator-notes.txt".to_string(),
    ];
    expected.sort();
    assert_eq!(kept_names(&root), expected);
    assert_eq!(
        std::fs::read(dir.join(format!("{}.key", lost.id))).unwrap(),
        b"synthetic lost"
    );
    let listed = app.optical_key_files(&admin).await.expect("listed");
    assert!(
        matches!(&listed[..], [
            OpticalKeyFileView::Recorded { file, .. },
            OpticalKeyFileView::Unrecorded(found),
        ] if file.id == kept.id && found.id == lost.id && found.size_bytes == Some(14)),
        "{listed:?}"
    );
    // Workers are offered only the recorded one.
    let offered = app.optical_key_file_offer().await.expect("offer").0;
    assert!(offered.iter().all(|file| file.id != lost.id));

    let viewer = library_permission_user_with_grants("key-file-viewer", &[]);
    assert!(
        app.remove_optical_key_file(&viewer, &lost.id)
            .await
            .is_err()
    );
    assert_eq!(kept_names(&root), expected);

    app.remove_optical_key_file(&admin, &lost.id)
        .await
        .expect("removed by hand");
    expected.retain(|name| *name != format!("{}.key", lost.id));
    assert_eq!(kept_names(&root), expected);
    let error = app
        .remove_optical_key_file(&admin, &lost.id)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(crate::optical::refusal::OpticalReason::KeyFileNotFound.code())
    );
}
