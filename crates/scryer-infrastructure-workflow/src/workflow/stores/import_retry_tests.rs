use scryer_application::{DownloadCleanupClaim, DownloadSubmissionRepository};
use std::assert_matches;
use scryer_domain::{TrackedDownloadState, download_identity::DownloadId};

async fn assert_preservation_payload_decoding(datastore: StoreDatastore) {
    for (payload, expected) in [
        (Some("{}"), Some(false)),
        (Some(r#"{"archive_processing_pending":false}"#), Some(false)),
        (
            Some(r#"{"archive_processing_pending":true,"archive_hold_reason":"unverified"}"#),
            Some(true),
        ),
        (None, None),
        (Some("unreadable preservation metadata"), None),
    ] {
        let row = SqlRuntime::fetch_optional(
            datastore.read_exec(),
            "SELECT {} AS payload_json",
            &[json_arg_for_datastore(&datastore, payload).unwrap()],
        )
        .await
        .unwrap()
        .unwrap();
        match expected {
            Some(pending) => {
                assert_eq!(archive_import_has_pending_sources(&row).unwrap(), pending);
                let decoded: serde_json::Value =
                    serde_json::from_str(&import_payload_json(&row).unwrap()).unwrap();
                assert_eq!(
                    decoded,
                    serde_json::from_str::<serde_json::Value>(payload.unwrap()).unwrap()
                );
            }
            None => assert!(
                archive_import_has_pending_sources(&row).is_err(),
                "unavailable preservation metadata must not permit cleanup"
            ),
        }
    }
}

#[tokio::test]
async fn sqlite_preservation_payload_decoding() {
    assert_preservation_payload_decoding(store().await.datastore).await;
}

#[tokio::test]
#[ignore = "requires SCRYER_TEST_POSTGRES_URL pointing to an isolated fixture database"]
async fn postgres_preservation_payload_decoding() {
    let url = std::env::var("SCRYER_TEST_POSTGRES_URL").expect("isolated fixture database URL");
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    assert_preservation_payload_decoding(StoreDatastore::Postgres { pool: pool.clone() }).await;
    pool.close().await;
}

async fn retry_fixture() -> (
    ImportStore,
    super::super::download_submission_store::DownloadSubmissionStore,
    ImportRetryClaim,
    chrono::DateTime<Utc>,
) {
    let store = store().await;
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        panic!("SQLite fixture")
    };
    sqlx::raw_sql("CREATE TABLE downloads (id TEXT PRIMARY KEY);
        CREATE TABLE download_submissions (id TEXT PRIMARY KEY, download_client_id TEXT, download_client_type TEXT,
            download_client_item_id TEXT, title_id TEXT, facet TEXT, source_title TEXT, tracked_state TEXT, tracked_state_at TEXT);
        CREATE TABLE download_clients (id TEXT PRIMARY KEY, client_type TEXT);
        CREATE TABLE download_client_bindings (download_id TEXT PRIMARY KEY, client_config_id TEXT,
            client_type_snapshot TEXT, native_item_id TEXT, ended_at TEXT);
        CREATE TABLE download_identity_states (id TEXT PRIMARY KEY, identity_key TEXT UNIQUE, canonical_download_id TEXT,
            download_id TEXT, client_id TEXT, client_type TEXT, download_client_item_id TEXT, tracked_state TEXT, reason TEXT, detail TEXT,
            created_at TEXT, updated_at TEXT);")
        .execute(pool).await.unwrap();
    sqlx::raw_sql(include_str!(
        "../../../../scryer/src/db/migrations/0211_durable_download_cleanup.sql"
    ))
    .execute(pool)
    .await
    .unwrap();
    let download_id = DownloadId::new();
    sqlx::query("INSERT INTO downloads (id) VALUES (?)")
        .bind(download_id.to_string())
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO download_submissions VALUES (?, 'client-1', 'nzbget', 'job-1', 'title-1', 'movie', 'release', 'failed', NULL)")
        .bind(download_id.to_string()).execute(pool).await.unwrap();
    let id = store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{}".into(),
            None,
            Some(&download_id),
        )
        .await
        .unwrap();
    store
        .update_import_status(
            &id,
            ImportStatus::Skipped,
            Some(r#"{"error_message":"original rejection"}"#.into()),
        )
        .await
        .unwrap();
    let record = store.get_import_by_id(&id).await.unwrap().unwrap();
    let expected = chrono::DateTime::parse_from_rfc3339(&record.updated_at)
        .unwrap()
        .with_timezone(&Utc);
    let claim = ImportRetryClaim {
        download_id,
        import_id: id,
        attempt_id: "attempt-1".into(),
        started_at: Utc::now(),
        source: source_identity("job-1"),
        previous_result_json: record.result_json,
    };
    let cleanup = super::super::download_submission_store::DownloadSubmissionStore::new(
        store.datastore.clone(),
    );
    SqlRuntime::run_in_transaction(&store.datastore, "test_cleanup", move |tx| {
        let id = download_id.to_string();
        Box::pin(async move {
            super::super::download_submission_store::enqueue_cleanup_tx(tx, &id, "failed").await
        })
    })
    .await
    .unwrap();
    (store, cleanup, claim, expected)
}

#[tokio::test]
async fn archive_preservation_hold_survives_completion_and_restart_until_released() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    store
        .update_import_status(
            &claim.import_id,
            ImportStatus::Completed,
            Some(r#"{"decision":"imported"}"#.into()),
        )
        .await
        .unwrap();
    let recovered = ImportStore::new(store.datastore.clone());
    assert!(
        recovered
            .archive_processing_pending_for_download(&claim.download_id)
            .await
            .unwrap()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    recovered
        .set_archive_processing_pending(&claim.import_id, false)
        .await
        .unwrap();
    assert!(
        !recovered
            .archive_processing_pending_for_download(&claim.download_id)
            .await
            .unwrap()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
}

// A held download's claim is deferred inside the claim transaction: its row
// leaves the due listing until the recheck, so the cleanup tick stops claiming
// and putting it back every few seconds. A direct claim once the hold clears
// still proceeds at once.
#[tokio::test]
async fn deferred_claim_leaves_the_due_listing_until_its_recheck() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    let due = cleanup.list_due_download_cleanup(100).await.unwrap();
    assert!(due.iter().any(|row| row.download_id == claim.download_id));
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    let deferred_at = Utc::now();
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    let row = SqlRuntime::fetch_optional(
        store.datastore.read_exec(),
        "SELECT next_attempt_at, outcome, attempts, lease_until FROM download_cleanup",
        &[],
    )
    .await
    .unwrap()
    .unwrap();
    assert!(row.timestamp("next_attempt_at").unwrap() >= deferred_at + chrono::Duration::minutes(4));
    assert_eq!(row.opt_text("outcome").unwrap().as_deref(), Some("claim_deferred"));
    assert_eq!(row.opt_i64("attempts").unwrap(), Some(0));
    assert_eq!(row.opt_text("lease_until").unwrap(), None);
    assert!(
        cleanup
            .list_due_download_cleanup(100)
            .await
            .unwrap()
            .is_empty(),
        "the next tick must not claim a deferred row again"
    );

    store
        .set_archive_processing_pending(&claim.import_id, false)
        .await
        .unwrap();
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(record) if record.attempts == 1
    );
}

#[tokio::test]
async fn archive_preservation_hold_survives_retry_payload_replacement() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert!(
        store
            .archive_processing_pending_for_download(&claim.download_id)
            .await
            .unwrap()
    );
    retry_record_result(&store, &claim).await;
    assert!(
        store
            .finish_import_retry(&claim, TrackedDownloadState::ImportBlocked, None, None)
            .await
            .unwrap()
            .is_finalized()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
}

#[tokio::test]
async fn archive_preservation_refuses_active_cleanup_but_accepts_retained_attempts() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    assert!(
        store
            .set_archive_processing_pending(&claim.import_id, true)
            .await
            .is_err()
    );
    cleanup
        .finish_download_cleanup(&claim.download_id, "policy_retained", true, 0, 0, None)
        .await
        .unwrap();
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    assert!(
        store
            .archive_processing_pending_for_download(&claim.download_id)
            .await
            .unwrap()
    );
}

/// That a download's file is the library file is read back with its holds,
/// survives a retry or a requeue replacing the import's payload, and is
/// refused while a cleanup owns the download.
#[tokio::test]
async fn library_file_mark_is_read_with_the_holds_and_survives_a_retry() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        scryer_application::DownloadImportSources::default()
    );
    assert!(
        store
            .record_library_holds_download_payload(&claim.import_id)
            .await
            .unwrap()
    );
    let marked = scryer_application::DownloadImportSources {
        held: false,
        library_holds_payload: true,
        library_file_unsettled: Vec::new(),
    };
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        marked
    );
    assert!(
        !store
            .record_library_holds_download_payload("missing-import")
            .await
            .unwrap()
    );
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        marked
    );
    let requeued = store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert_eq!(requeued, claim.import_id, "the requeue lands on the same import");
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        marked,
        "a requeue replacing the payload keeps the mark"
    );
    drop(cleanup);

    let (store, cleanup, claim, _) = retry_fixture().await;
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    let refused = store
        .record_library_holds_download_payload(&claim.import_id)
        .await
        .expect_err("a cleanup owns the download");
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed.code())
    );
    store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        scryer_application::DownloadImportSources::default(),
        "a requeue adds no mark the import did not carry"
    );
}

/// Library files an import left unsettled are read back with its holds,
/// recorded once each, survive a retry or a requeue replacing the import's
/// payload, are refused while a cleanup owns the download, and are cleared by
/// the cleanup's settlement, which leaves the library-holds mark when one was
/// the download's file. An import without the key reads as settled.
#[tokio::test]
async fn unsettled_library_files_are_read_kept_and_settled_once() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    let first = scryer_application::UnsettledLibraryFile {
        source_path: "/downloads/job-1/sample.mkv".into(),
        library_path: "/library/Sample.Fixture.mkv".into(),
    };
    let second = scryer_application::UnsettledLibraryFile {
        source_path: "/downloads/job-1/other.mkv".into(),
        library_path: "/library/Other.Fixture.mkv".into(),
    };
    for files in [vec![first.clone()], vec![first.clone(), second.clone()]] {
        assert!(
            store
                .record_library_files_unsettled(&claim.import_id, &files)
                .await
                .unwrap()
        );
    }
    let unsettled = scryer_application::DownloadImportSources {
        held: false,
        library_holds_payload: false,
        library_file_unsettled: vec![first.clone(), second.clone()],
    };
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        unsettled
    );
    assert!(
        !store
            .record_library_files_unsettled("missing-import", std::slice::from_ref(&first))
            .await
            .unwrap()
    );
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        unsettled
    );
    store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        unsettled,
        "a requeue replacing the payload keeps the open question"
    );
    store
        .settle_library_files_unsettled(&claim.download_id, true)
        .await
        .unwrap();
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        scryer_application::DownloadImportSources {
            held: false,
            library_holds_payload: true,
            library_file_unsettled: Vec::new(),
        }
    );
    drop(cleanup);

    let (store, cleanup, claim, _) = retry_fixture().await;
    assert!(
        store
            .record_library_files_unsettled(&claim.import_id, std::slice::from_ref(&first))
            .await
            .unwrap()
    );
    store
        .settle_library_files_unsettled(&claim.download_id, false)
        .await
        .unwrap();
    assert_eq!(
        store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap(),
        scryer_application::DownloadImportSources::default(),
        "separate files leave no mark and no question"
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    let refused = store
        .record_library_files_unsettled(&claim.import_id, &[first])
        .await
        .expect_err("a cleanup owns the download");
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed.code())
    );
}

async fn retry_record_result(store: &ImportStore, claim: &ImportRetryClaim) {
    store
        .update_import_status(
            &claim.import_id,
            ImportStatus::Completed,
            Some(r#"{"decision":"imported"}"#.into()),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn import_retry_claim_defers_cleanup_and_preserves_blocked_source_checkpoint() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    cleanup
        .checkpoint_download_cleanup_payload(&claim.download_id, "payload-retained")
        .await
        .unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    retry_record_result(&store, &claim).await;
    assert!(
        store
            .finish_import_retry(
                &claim,
                TrackedDownloadState::ImportBlocked,
                Some("after_import"),
                Some("quality hold")
            )
            .await
            .unwrap()
            .is_finalized()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        unreachable!()
    };
    let row: (String, String) =
        sqlx::query_as("SELECT payload_checkpoint, status FROM download_cleanup")
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(row, ("payload-retained".into(), "pending".into()));
    let record = store
        .get_import_by_id(&claim.import_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(record.status, ImportStatus::Skipped);
    assert!(record.result_json.unwrap().contains("original rejection"));
}

#[tokio::test]
async fn import_retry_cleanup_first_keeps_failed_removal_and_rejects_claim() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    assert!(
        !store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert_eq!(
        store
            .get_import_by_id(&claim.import_id)
            .await
            .unwrap()
            .unwrap()
            .status,
        ImportStatus::Skipped
    );
    // An expired lease is not evidence that its worker stopped touching files.
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        unreachable!()
    };
    sqlx::query("UPDATE download_cleanup SET lease_until = '2000-01-01T00:00:00Z'")
        .execute(pool)
        .await
        .unwrap();
    assert!(
        !store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .unwrap()
            .is_claimed()
    );
}

#[tokio::test]
async fn import_retry_concurrent_claims_have_one_owner_and_fence_obsolete_results() {
    let (store, _, claim, expected) = retry_fixture().await;
    let mut second = claim.clone();
    second.attempt_id = "attempt-2".into();
    let (first, next) = tokio::join!(
        store.claim_import_retry(&claim, expected, "{}"),
        store.claim_import_retry(&second, expected, "{}")
    );
    assert_ne!(first.unwrap(), next.unwrap());
    let owner = store
        .get_import_retry_claim(&claim.download_id)
        .await
        .unwrap()
        .unwrap();
    let stale = if owner.attempt_id == claim.attempt_id {
        &second
    } else {
        &claim
    };
    assert!(
        !store
            .finish_import_retry(stale, TrackedDownloadState::Imported, None, None)
            .await
            .unwrap()
            .is_finalized()
    );
    retry_record_result(&store, &owner).await;
    assert!(
        store
            .finish_import_retry(&owner, TrackedDownloadState::Imported, None, None)
            .await
            .unwrap()
            .is_finalized()
    );
    assert!(
        store
            .get_import_retry_claim(&claim.download_id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn import_retry_finalization_failure_retains_marker_across_repository_restart() {
    let (store, cleanup, claim, expected) = retry_fixture().await;
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"resolved_title\":\"current\"}")
            .await
            .unwrap()
            .is_claimed()
    );
    retry_record_result(&store, &claim).await;
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        unreachable!()
    };
    sqlx::raw_sql(
        "CREATE TRIGGER fail_retry_finish BEFORE UPDATE ON download_identity_states
        WHEN NEW.reason IS NULL BEGIN SELECT RAISE(ABORT, 'injected finalization failure'); END;",
    )
    .execute(pool)
    .await
    .unwrap();
    assert!(
        store
            .finish_import_retry(&claim, TrackedDownloadState::Imported, None, None)
            .await
            .is_err()
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    let restarted = ImportStore::new(store.datastore.clone());
    let pending = restarted
        .list_import_retry_recovery(None, 25)
        .await
        .unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].attempt_id, claim.attempt_id);
    assert!(
        restarted
            .list_import_retry_recovery(Some(&claim.download_id), 25)
            .await
            .unwrap()
            .is_empty()
    );
    sqlx::raw_sql("DROP TRIGGER fail_retry_finish")
        .execute(pool)
        .await
        .unwrap();
    assert!(
        restarted
            .finish_import_retry(&claim, TrackedDownloadState::Imported, None, None)
            .await
            .unwrap()
            .is_finalized()
    );
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(), DownloadCleanupClaim::Claimed(record) if record.tracked_state == "imported"
    );
}

#[tokio::test]
async fn import_retry_rejects_reused_native_id_and_fences_tracker_writes() {
    let (store, submissions, claim, expected) = retry_fixture().await;
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        unreachable!()
    };
    sqlx::query(
        "INSERT INTO download_client_bindings VALUES (?, 'client-1', 'nzbget', 'job-1', NULL)",
    )
    .bind(DownloadId::new().to_string())
    .execute(pool)
    .await
    .unwrap();
    assert!(
        !store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .unwrap()
            .is_claimed()
    );
    sqlx::query("UPDATE download_client_bindings SET ended_at = '2000-01-01T00:00:00Z'")
        .execute(pool)
        .await
        .unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert!(
        submissions
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &scryer_application::DownloadSubmissionIdentity::default(),
                Some(&claim.source),
                "failed",
                Some("import_gate_rejected"),
                None
            )
            .await
            .is_err()
    );
    assert_eq!(
        store
            .get_import_retry_claim(&claim.download_id)
            .await
            .unwrap()
            .unwrap()
            .attempt_id,
        claim.attempt_id
    );
}

#[tokio::test]
async fn import_retry_claim_failure_rolls_back_processing_and_preserves_rejection() {
    let (store, _, claim, expected) = retry_fixture().await;
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        unreachable!()
    };
    sqlx::raw_sql(
        "CREATE TRIGGER fail_retry_claim BEFORE INSERT ON download_identity_states
        BEGIN SELECT RAISE(ABORT, 'injected claim failure'); END;",
    )
    .execute(pool)
    .await
    .unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{}")
            .await
            .is_err()
    );
    let record = store
        .get_import_by_id(&claim.import_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(record.status, ImportStatus::Skipped);
    assert!(record.result_json.unwrap().contains("original rejection"));
    assert!(
        store
            .list_import_retry_recovery(None, 25)
            .await
            .unwrap()
            .is_empty()
    );
}

async fn second_import(store: &ImportStore, claim: &ImportRetryClaim, import_type: &str) -> String {
    store
        .queue_import_request_with_identity_for_download(
            claim.source.clone(),
            import_type.into(),
            "{}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap()
}

async fn complete_held(store: &ImportStore, import_id: &str, reason: &str) {
    store
        .set_archive_processing_pending(import_id, true)
        .await
        .unwrap();
    store
        .record_archive_hold_reason(import_id, reason)
        .await
        .unwrap();
    store
        .update_import_status(
            import_id,
            ImportStatus::Completed,
            Some(r#"{"decision":"imported"}"#.into()),
        )
        .await
        .unwrap();
}

async fn payload_of(store: &ImportStore, import_id: &str) -> serde_json::Value {
    let record = store.get_import_by_id(import_id).await.unwrap().unwrap();
    serde_json::from_str(&record.payload_json).unwrap()
}

#[tokio::test]
async fn hold_reason_only_annotates_an_existing_hold() {
    let (store, _cleanup, claim, _) = retry_fixture().await;
    store
        .record_archive_hold_reason(&claim.import_id, "subtitles_pending")
        .await
        .unwrap();
    assert!(
        payload_of(&store, &claim.import_id).await
            [scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY]
            .is_null()
    );
    complete_held(&store, &claim.import_id, "archive_extraction_failed").await;
    assert_eq!(
        payload_of(&store, &claim.import_id).await
            [scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY],
        "archive_extraction_failed"
    );
}

async fn hold_reason(store: &ImportStore, import_id: &str) -> Option<String> {
    payload_of(store, import_id).await[scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY]
        .as_str()
        .map(str::to_string)
}

#[tokio::test]
async fn hold_reason_keeps_the_most_severe_reason_recorded() {
    let (store, _cleanup, claim, _) = retry_fixture().await;
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    store
        .record_archive_hold_reason(&claim.import_id, "subtitles_pending")
        .await
        .unwrap();
    store
        .record_archive_hold_reason(&claim.import_id, "archive_extraction_failed")
        .await
        .unwrap();
    assert_eq!(
        hold_reason(&store, &claim.import_id).await.as_deref(),
        Some("archive_extraction_failed")
    );
    // A milder reason recorded later never downgrades the hold.
    store
        .record_archive_hold_reason(&claim.import_id, "subtitles_pending")
        .await
        .unwrap();
    store
        .record_archive_hold_reason(&claim.import_id, "source_cleanup_incomplete")
        .await
        .unwrap();
    assert_eq!(
        hold_reason(&store, &claim.import_id).await.as_deref(),
        Some("archive_extraction_failed")
    );
}

#[tokio::test]
async fn import_retry_carries_the_hold_reason_forward() {
    let (store, _cleanup, claim, expected) = retry_fixture().await;
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    store
        .record_archive_hold_reason(&claim.import_id, "archive_extraction_failed")
        .await
        .unwrap();
    let expected = {
        let record = store
            .get_import_by_id(&claim.import_id)
            .await
            .unwrap()
            .unwrap();
        chrono::DateTime::parse_from_rfc3339(&record.updated_at)
            .map(|updated| updated.with_timezone(&Utc))
            .unwrap_or(expected)
    };

    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );

    let payload = payload_of(&store, &claim.import_id).await;
    assert_eq!(payload["replacement"], true);
    assert_eq!(payload["archive_processing_pending"], true);
    assert_eq!(
        payload[scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY],
        "archive_extraction_failed"
    );
}

#[tokio::test]
async fn hold_release_without_a_canonical_download_is_refused_and_changes_nothing() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    complete_held(&store, &claim.import_id, "subtitles_pending").await;

    let error = store
        .release_archive_holds(&claim.source, None, std::slice::from_ref(&claim.import_id))
        .await
        .expect_err("nothing serializes the release against the cleanup claim");

    assert_matches!(error, AppError::Validation(_) | AppError::ValidationRefused { .. }, "{error:?}");
    let payload = payload_of(&store, &claim.import_id).await;
    assert_eq!(payload["archive_processing_pending"], true);
    assert_eq!(
        payload[scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY],
        "subtitles_pending"
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
}

#[tokio::test]
async fn released_holds_clear_together_and_let_the_cleanup_claim_proceed() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    let other = second_import(&store, &claim, "manual_import").await;
    complete_held(&store, &claim.import_id, "subtitles_pending").await;
    complete_held(&store, &other, "source_cleanup_incomplete").await;
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    store
        .release_archive_holds(
            &claim.source,
            Some(&claim.download_id),
            &[claim.import_id.clone(), other.clone()],
        )
        .await
        .unwrap();
    for id in [&claim.import_id, &other] {
        let payload = payload_of(&store, id).await;
        assert!(payload["archive_processing_pending"].is_null());
        assert!(payload[scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY].is_null());
        assert_eq!(
            payload[scryer_application::ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY],
            true
        );
    }
    // Releasing again is a no-op, so an interrupted release can resume.
    store
        .release_archive_holds(
            &claim.source,
            Some(&claim.download_id),
            &[claim.import_id.clone(), other.clone()],
        )
        .await
        .unwrap();
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
}

#[tokio::test]
async fn hold_release_refused_for_an_unlisted_held_import_changes_nothing() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    let other = second_import(&store, &claim, "manual_import").await;
    complete_held(&store, &claim.import_id, "subtitles_pending").await;
    complete_held(&store, &other, "archive_extraction_failed").await;
    assert!(
        store
            .release_archive_holds(
                &claim.source,
                Some(&claim.download_id),
                std::slice::from_ref(&claim.import_id)
            )
            .await
            .is_err()
    );
    for id in [&claim.import_id, &other] {
        assert_eq!(
            payload_of(&store, id).await["archive_processing_pending"],
            true
        );
    }
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
}

#[tokio::test]
async fn hold_release_refused_while_an_import_of_the_download_is_pending() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    complete_held(&store, &claim.import_id, "subtitles_pending").await;
    let _pending = second_import(&store, &claim, "manual_import").await;
    assert!(
        store
            .release_archive_holds(
                &claim.source,
                Some(&claim.download_id),
                std::slice::from_ref(&claim.import_id)
            )
            .await
            .is_err()
    );
    assert_eq!(
        payload_of(&store, &claim.import_id).await["archive_processing_pending"],
        true
    );
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
}

#[tokio::test]
async fn cleanup_claim_waits_for_a_queued_manual_import_of_the_download() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    let manual = second_import(&store, &claim, "manual_import").await;
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Deferred
    );
    store
        .update_import_status(
            &manual,
            ImportStatus::Completed,
            Some(r#"{"decision":"imported"}"#.into()),
        )
        .await
        .unwrap();
    assert_matches!(
        cleanup
            .claim_download_cleanup(&claim.download_id)
            .await
            .unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
}

#[tokio::test]
async fn open_manual_selection_roots_lists_only_unconsumed_selections() {
    let store = store().await;
    for (id, root, workspace, consumed) in [
        (
            "open",
            "/synthetic/open-root",
            Some("/synthetic/open-workspace"),
            None,
        ),
        ("loose", "/synthetic/loose-root", None, None),
        (
            "consumed",
            "/synthetic/consumed-root",
            Some("/synthetic/consumed-workspace"),
            Some(Utc::now()),
        ),
    ] {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO manual_import_selections (id, actor_user_id, title_id, source_client_id, source_system,
               source_ref, trusted_source_root, archive_workspace_root, consumed_at, created_at, updated_at)
             VALUES ({}, 'user-1', 'title-1', 'client-1', 'nzbget', 'job-1', {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(id.into()),
                SqlArg::Text(root.into()),
                SqlArg::OptText(workspace.map(str::to_string)),
                SqlArg::OptTimestamp(consumed),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .unwrap();
    }
    let mut roots = store.open_manual_selection_roots().await.unwrap();
    roots.sort();
    assert_eq!(
        roots,
        [
            "/synthetic/loose-root",
            "/synthetic/open-root",
            "/synthetic/open-workspace"
        ]
    );
}

#[tokio::test]
async fn nzbget_password_holds_block_actual_cleanup_claim_after_store_restart() {
    for reason in [
        scryer_application::DOWNLOAD_PASSWORD_REQUIRED_REASON,
        scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON,
        scryer_application::DOWNLOAD_PASSWORD_AMBIGUOUS_REASON,
    ] {
        let (store, _cleanup, claim, _) = retry_fixture().await;
        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            panic!("SQLite fixture")
        };
        sqlx::query("INSERT INTO download_identity_states (id, identity_key, canonical_download_id, tracked_state, reason) VALUES ('hold', 'hold', ?, 'failed', ?)")
            .bind(claim.download_id.to_string()).bind(reason).execute(pool).await.unwrap();
        for _ in 0..2 {
            let recovered = super::super::download_submission_store::DownloadSubmissionStore::new(
                store.datastore.clone(),
            );
            assert_matches!(
                recovered
                    .claim_download_cleanup(&claim.download_id)
                    .await
                    .unwrap(),
                DownloadCleanupClaim::Deferred,
                "{reason}"
            );
        }
        let attempts: i64 =
            sqlx::query_scalar("SELECT attempts FROM download_cleanup WHERE download_id = ?")
                .bind(claim.download_id.to_string())
                .fetch_one(pool)
                .await
                .unwrap();
        assert_eq!(
            attempts, 0,
            "a password hold must not spend cleanup attempts"
        );
    }
}

/// The cleanup row of a download, as the claim leaves it.
async fn cleanup_row_of(store: &ImportStore) -> (String, Option<String>, String, i64) {
    let row = SqlRuntime::fetch_optional(
        store.datastore.read_exec(),
        "SELECT status, outcome, updated_at, attempts FROM download_cleanup",
        &[],
    )
    .await
    .unwrap()
    .unwrap();
    (
        row.text("status").unwrap(),
        row.opt_text("outcome").unwrap(),
        row.text("updated_at").unwrap(),
        row.opt_i64("attempts").unwrap().unwrap_or_default(),
    )
}

/// A disc import's kept mark holds the download's sources for good: its
/// cleanup is finished once as retained, removing nothing, and no later claim
/// or tick writes it again; an operator's release is refused, and neither
/// the archive hold's end, a retry nor a requeue replacing the payload drops
/// it. The same download without the mark is cleaned at once.
#[tokio::test]
async fn disc_kept_mark_holds_the_download_through_release_retry_and_requeue() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    store.keep_disc_download(&claim.import_id).await.unwrap();
    // Asking again is the same mark.
    store.keep_disc_download(&claim.import_id).await.unwrap();
    // A disc import that placed its file carries the delivery hold too,
    // which never ends on its own: the download is retained all the same.
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    assert!(
        store
            .archive_processing_pending_for_download(&claim.download_id)
            .await
            .unwrap()
    );
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Settled { outcome } if outcome == "policy_retained"
    );
    let retained = cleanup_row_of(&store).await;
    assert_eq!(retained.0, "completed");
    assert_eq!(retained.1.as_deref(), Some("policy_retained"));
    assert_eq!(retained.3, 0, "a retained cleanup was never claimed");
    // Nothing is due, and a later claim answers the same outcome without a
    // write.
    assert!(cleanup.list_due_download_cleanup(100).await.unwrap().is_empty());
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Settled { outcome } if outcome == "policy_retained"
    );
    assert_eq!(cleanup_row_of(&store).await, retained);

    // The archive hold's own end leaves the mark.
    store
        .set_archive_processing_pending(&claim.import_id, true)
        .await
        .unwrap();
    store
        .set_archive_processing_pending(&claim.import_id, false)
        .await
        .unwrap();
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);

    // An operator's release is refused by its code, and changes nothing.
    store
        .update_import_status(
            &claim.import_id,
            ImportStatus::Completed,
            Some(r#"{"decision":"imported"}"#.into()),
        )
        .await
        .unwrap();
    let refused = store
        .release_archive_holds(
            &claim.source,
            Some(&claim.download_id),
            std::slice::from_ref(&claim.import_id),
        )
        .await
        .unwrap_err();
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::WorkflowStoreReason::DiscDownloadKept.code())
    );
    assert_eq!(
        payload_of(&store, &claim.import_id).await[scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY],
        true
    );

    // A requeue replacing the payload keeps it.
    let requeued = store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert_eq!(requeued, claim.import_id);
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    // The requeue leaves the cleanup retained, and a claim after it removes
    // nothing.
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Settled { outcome } if outcome == "policy_retained"
    );
    assert_eq!(cleanup_row_of(&store).await, retained);
    // A tracked state that moves puts the cleanup back to pending once; its
    // next claim retains it again and removes nothing.
    cleanup
        .record_identity_tracked_state_for_download(
            Some(&claim.download_id),
            &scryer_application::DownloadSubmissionIdentity::default(),
            Some(&claim.source),
            "imported",
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(cleanup_row_of(&store).await.0, "pending");
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Settled { outcome } if outcome == "policy_retained"
    );
    let again = cleanup_row_of(&store).await;
    assert_eq!((again.0.as_str(), again.1.as_deref(), again.3), ("completed", Some("policy_retained"), 0));

    // A retry replacing the payload keeps it.
    let (store, cleanup, claim, expected) = retry_fixture().await;
    store.keep_disc_download(&claim.import_id).await.unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Deferred
    );

    // Without the mark the same download is cleaned.
    let (_store, cleanup, claim, _) = retry_fixture().await;
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
}

/// A retry of an import that carries another import's disc hold keeps that
/// hold as it is: the retried import does not become a disc import, nor one
/// that waits for a delivery.
#[tokio::test]
async fn a_retry_keeps_the_disc_hold_of_another_import() {
    let (store, _cleanup, claim, expected) = retry_fixture().await;
    let marked = serde_json::json!({ scryer_application::CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY: true });
    SqlRuntime::execute(
        store.datastore.read_exec(),
        "UPDATE imports SET payload_json = {} WHERE id = {}",
        &[
            SqlArg::Text(marked.to_string()),
            SqlArg::Text(claim.import_id.clone()),
        ],
    )
    .await
    .unwrap();
    assert!(
        store
            .claim_import_retry(&claim, expected, "{\"replacement\":true}")
            .await
            .unwrap()
            .is_claimed()
    );
    assert_eq!(
        payload_of(&store, &claim.import_id).await,
        serde_json::json!({
            "replacement": true,
            scryer_application::CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY: true,
        })
    );
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
}

/// A placed disc import that is let go leaves its download to the ordinary
/// cleanup, also one that settled as retained just before. A new copy or a
/// requeue holds the download again, and letting go twice changes nothing.
#[tokio::test]
async fn a_disc_download_let_go_is_cleaned_once_and_held_again_by_a_new_copy() {
    let placed = || Some(r#"{"decision":"imported","title_id":"title-1"}"#.to_string());
    let (store, cleanup, claim, _) = retry_fixture().await;
    // Not a disc import, and not a stored one.
    assert!(!store.release_disc_download(&claim.import_id).await.unwrap());
    assert!(!store.release_disc_download("missing").await.unwrap());
    store.keep_disc_download(&claim.import_id).await.unwrap();
    store.set_archive_processing_pending(&claim.import_id, true).await.unwrap();
    // Not placed yet.
    assert!(!store.release_disc_download(&claim.import_id).await.unwrap());
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    store.update_import_status(&claim.import_id, ImportStatus::Completed, placed()).await.unwrap();
    // A cleanup between the placement and the release settles as retained.
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Settled { outcome } if outcome == "policy_retained"
    );

    assert!(store.release_disc_download(&claim.import_id).await.unwrap());
    assert!(!store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    assert_eq!(
        payload_of(&store, &claim.import_id).await[scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY],
        true
    );
    assert_eq!(cleanup_row_of(&store).await.0, "pending");

    // A new copy of the same import holds the download again.
    store.keep_disc_download(&claim.import_id).await.unwrap();
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    assert!(store.release_disc_download(&claim.import_id).await.unwrap());
    // So does a requeue that replaces the payload.
    store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
    store.update_import_status(&claim.import_id, ImportStatus::Completed, placed()).await.unwrap();
    assert!(store.release_disc_download(&claim.import_id).await.unwrap());

    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    // The cleanup owns it now, so no copy can start on it, and letting go
    // again leaves a finished cleanup finished.
    assert!(store.keep_disc_download(&claim.import_id).await.is_err());
    cleanup
        .finish_download_cleanup(&claim.download_id, "policy_retained", true, 0, 0, None)
        .await
        .unwrap();
    let finished = cleanup_row_of(&store).await;
    assert!(store.release_disc_download(&claim.import_id).await.unwrap());
    assert_eq!(cleanup_row_of(&store).await, finished);
}

/// Another import of the same download keeps holding it while it can still
/// use the disc: while it runs, waits for its copy, or is for another movie.
/// One whose copy for the same movie ended is let go with the placed one.
#[tokio::test]
async fn another_import_of_the_disc_download_holds_it_until_it_has_no_use_for_it() {
    let ended = |title: &str| {
        Some(format!(
            r#"{{"title_id":"{title}","reason_code":"IMPORT_DISC_REMUX_ENDED","disc_copy_end":{{"job_id":"job","state":"failed"}}}}"#
        ))
    };
    for (status, result, held) in [
        (ImportStatus::Processing, None, true),
        (
            ImportStatus::Skipped,
            Some(r#"{"title_id":"title-1","reason_code":"IMPORT_DISC_REMUX_QUEUED"}"#.to_string()),
            true,
        ),
        (ImportStatus::Skipped, ended("title-2"), true),
        (ImportStatus::Skipped, None, true),
        (ImportStatus::Skipped, ended("title-1"), false),
    ] {
        let case = format!("{status:?} {result:?}");
        let (store, cleanup, claim, _) = retry_fixture().await;
        let other = store
            .queue_import_request_with_identity_for_download(
                source_identity("job-1"),
                "manual_import".into(),
                "{}".into(),
                None,
                Some(&claim.download_id),
            )
            .await
            .unwrap();
        assert_ne!(other, claim.import_id);
        for id in [&claim.import_id, &other] {
            store.keep_disc_download(id).await.unwrap();
        }
        store.update_import_status(&other, status, result).await.unwrap();
        store
            .update_import_status(
                &claim.import_id,
                ImportStatus::Completed,
                Some(r#"{"decision":"imported","title_id":"title-1"}"#.into()),
            )
            .await
            .unwrap();

        assert!(store.release_disc_download(&claim.import_id).await.unwrap(), "{case}");

        assert_eq!(
            store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held,
            held,
            "{case}"
        );
        let claimed = matches!(
            cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Claimed(_)
        );
        assert_eq!(claimed, !held, "{case}");
    }
}

/// A cleanup that already owns the download is not overtaken by the mark:
/// the mark is refused, and the disc job is not queued.
#[tokio::test]
async fn disc_kept_mark_is_refused_while_a_cleanup_owns_the_download() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    assert_matches!(
        cleanup.claim_download_cleanup(&claim.download_id).await.unwrap(),
        DownloadCleanupClaim::Claimed(_)
    );
    let refused = store.keep_disc_download(&claim.import_id).await.unwrap_err();
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed.code())
    );
    assert_ne!(
        payload_of(&store, &claim.import_id).await[scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY],
        true
    );
}

/// An unreadable payload is never read as "not kept": a requeue over it
/// carries the mark.
#[tokio::test]
async fn requeue_over_an_unreadable_payload_keeps_the_download() {
    let (store, _cleanup, claim, _) = retry_fixture().await;
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        panic!("SQLite fixture")
    };
    sqlx::query("UPDATE imports SET payload_json = 'not json' WHERE id = ?")
        .bind(&claim.import_id)
        .execute(pool)
        .await
        .unwrap();
    store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "movie_download".into(),
            "{\"requeued\":true}".into(),
            None,
            Some(&claim.download_id),
        )
        .await
        .unwrap();
    assert!(store.download_import_sources(Some(&claim.download_id), &claim.source).await.unwrap().held);
}

/// A tracked state written without the submission's identity keeps the
/// download id the row already holds; one that names an id replaces it.
#[tokio::test]
async fn identity_state_written_without_an_id_keeps_the_rows_download_id() {
    let (store, cleanup, claim, _) = retry_fixture().await;
    let download_id_of = || async {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT download_id, tracked_state FROM download_identity_states WHERE canonical_download_id = {}",
            &[SqlArg::Text(claim.download_id.to_string())],
        )
        .await
        .unwrap()
        .map(|row| (row.opt_text("download_id").unwrap(), row.text("tracked_state").unwrap()))
    };
    for (identity, state) in [
        (Some("nzo-1"), "import_blocked"),
        (None, "imported"),
    ] {
        cleanup
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &scryer_application::DownloadSubmissionIdentity {
                    download_id: identity.map(str::to_string),
                },
                Some(&claim.source),
                state,
                None,
                None,
            )
            .await
            .unwrap();
    }
    assert_eq!(
        download_id_of().await,
        Some((Some("nzo-1".to_string()), "imported".to_string()))
    );
    cleanup
        .record_identity_tracked_state_for_download(
            Some(&claim.download_id),
            &scryer_application::DownloadSubmissionIdentity {
                download_id: Some("nzo-2".into()),
            },
            Some(&claim.source),
            "failed",
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        download_id_of().await,
        Some((Some("nzo-2".to_string()), "failed".to_string()))
    );
}

/// A manual pick payload of the download `job-1`, mapping `file_path`.
fn manual_pick_payload(file_path: &str, title_id: &str) -> String {
    serde_json::json!({
        "requested_by_user_id": null,
        "title_id": title_id,
        "download_client_item_id": "job-1",
        "client_id": "client-1",
        "client_type": "nzbget",
        "files": [{ "file_path": file_path }],
        "requested_at": "2026-12-15T00:00:00Z",
    })
    .to_string()
}

const DISC_CLIP: &str = "/downloads/Film.2020.BluRay/BDMV/STREAM/00800.m2ts";

async fn queue_manual_pick(store: &ImportStore, file_path: &str, title_id: &str) -> AppResult<String> {
    store
        .queue_import_request_with_identity_for_download(
            source_identity("job-1"),
            "manual_import".into(),
            manual_pick_payload(file_path, title_id),
            None,
            None,
        )
        .await
}

/// A disc import that placed its film is never reopened by a later pick, and
/// one that waits for its copy takes no other pick: the queue refuses with
/// the disc's own code and leaves the import as it was. A copy that ended
/// without its file takes a new pick.
#[tokio::test]
async fn a_disc_pick_never_reopens_or_overwrites_its_import() {
    let store = store().await;
    let id = queue_manual_pick(&store, DISC_CLIP, "title-a").await.unwrap();

    // A second pick while the first is still pending is refused.
    let refused = queue_manual_pick(&store, DISC_CLIP, "title-b").await.unwrap_err();
    assert_eq!(
        refused.validation_reason().and_then(scryer_application::error_reasons::disc::DiscImportReason::parse),
        Some(scryer_application::error_reasons::disc::DiscImportReason::OtherTitleQueued)
    );

    // The copy is queued and the download kept: still refused.
    let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
        panic!("SQLite fixture")
    };
    sqlx::query("UPDATE imports SET payload_json = json_set(payload_json, '$.disc_download_kept', json('true')) WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await
        .unwrap();
    // An automatic result names the wait itself; a manual one, as stored,
    // names it on the picked file.
    for waiting in [
        r#"{"reason_code":"IMPORT_DISC_REMUX_QUEUED"}"#,
        r#"{"status":"skipped","error_code":null,"requires_reconciliation":false,"file_results":[{"file_path":"/downloads/Film.2020.BluRay/BDMV/STREAM/00001.m2ts","success":false,"skipped":false,"error_code":null,"reason_code":"IMPORT_DISC_REMUX_QUEUED"}]}"#,
    ] {
        store
            .update_import_status(&id, ImportStatus::Skipped, Some(waiting.into()))
            .await
            .unwrap();
        let refused = queue_manual_pick(&store, DISC_CLIP, "title-b").await.unwrap_err();
        assert_eq!(
            refused.validation_reason().and_then(scryer_application::error_reasons::disc::DiscImportReason::parse),
            Some(scryer_application::error_reasons::disc::DiscImportReason::OtherTitleQueued),
            "{waiting}"
        );
    }

    // The copy ended without its file: a new pick queues on the same import.
    store
        .update_import_status(
            &id,
            ImportStatus::Skipped,
            Some(r#"{"reason_code":"IMPORT_DISC_REMUX_ENDED"}"#.into()),
        )
        .await
        .unwrap();
    assert_eq!(queue_manual_pick(&store, DISC_CLIP, "title-b").await.unwrap(), id);

    // Placed: every later pick is refused, and the import keeps its title,
    // its status and its result.
    store
        .update_import_status(&id, ImportStatus::Completed, Some(r#"{"decision":"imported"}"#.into()))
        .await
        .unwrap();
    let before = store.get_import_by_id(&id).await.unwrap().unwrap();
    for pick in [DISC_CLIP, "/downloads/Film.2020.BluRay/extras.mkv"] {
        let refused = queue_manual_pick(&store, pick, "title-c").await.unwrap_err();
        assert_eq!(
            refused.validation_reason().and_then(scryer_application::error_reasons::disc::DiscImportReason::parse),
            Some(scryer_application::error_reasons::disc::DiscImportReason::TitleAlreadyPlaced)
        );
    }
    let after = store.get_import_by_id(&id).await.unwrap().unwrap();
    assert_eq!(after.status, ImportStatus::Completed);
    assert_eq!(after.payload_json, before.payload_json);
    assert_eq!(after.result_json, before.result_json);
    assert_eq!(after.updated_at, before.updated_at);
    assert_eq!(payload_of(&store, &id).await["title_id"], "title-b");
}

/// An ordinary pick over one that is queued or runs is never answered as
/// queued unless it asks for the same: the same one gets the import, which
/// keeps its state, and another is refused and changes nothing. Once the
/// import ended, or asks for reconciliation, a new pick replaces it.
#[tokio::test]
async fn an_ordinary_pick_never_drops_or_overwrites_the_one_queued() {
    let refusal = scryer_application::IntegrationReason::ManualImportOtherPickQueued;
    let store = store().await;
    let id = queue_manual_pick(&store, "/downloads/Film.mkv", "title-a").await.unwrap();
    for status in [ImportStatus::Pending, ImportStatus::Processing] {
        store.update_import_status(&id, status, None).await.unwrap();
        assert_eq!(queue_manual_pick(&store, "/downloads/Film.mkv", "title-a").await.unwrap(), id);
        for (file, title) in [
            ("/downloads/Film.mkv", "title-b"),
            ("/downloads/Extras.mkv", "title-a"),
        ] {
            let refused = queue_manual_pick(&store, file, title).await.unwrap_err();
            assert_eq!(refused
                    .validation_reason()
                    .and_then(scryer_application::IntegrationReason::parse),
                Some(refusal), "{status:?} {file} {title}");
        }
        let kept = store.get_import_by_id(&id).await.unwrap().unwrap();
        assert_eq!(kept.status, status, "the queued import goes on as it is");
        assert_eq!(
            kept.payload_json,
            manual_pick_payload("/downloads/Film.mkv", "title-a")
        );
    }

    let reconciles = r#"{"import_id":"import","client_type":"nzbget","download_client_item_id":"job-1","title_id":"title-a","status":"processing","error_code":null,"error_message":null,"requires_reconciliation":true,"file_results":[],"completed_at":"2026-12-15T00:00:00Z"}"#;
    store
        .update_import_status(&id, ImportStatus::Processing, Some(reconciles.into()))
        .await
        .unwrap();
    assert_eq!(queue_manual_pick(&store, "/downloads/Film.mkv", "title-b").await.unwrap(), id);
    assert_eq!(payload_of(&store, &id).await["title_id"], "title-b");

    store.update_import_status(&id, ImportStatus::Failed, None).await.unwrap();
    assert_eq!(queue_manual_pick(&store, "/downloads/Film.mkv", "title-c").await.unwrap(), id);
    assert_eq!(payload_of(&store, &id).await["title_id"], "title-c");
}

/// Two different ordinary picks queued at the same moment: exactly one lands
/// and the other is refused. Two of the same both get the one import.
#[tokio::test]
async fn two_ordinary_picks_queued_at_once_are_both_queued_only_when_they_agree() {
    let store = store().await;
    let (a, b) = tokio::join!(
        queue_manual_pick(&store, "/downloads/Film.mkv", "title-a"),
        queue_manual_pick(&store, "/downloads/Film.mkv", "title-b"),
    );
    let (landed, refused, title) = match (a, b) {
        (Ok(id), Err(error)) => (id, error, "title-a"),
        (Err(error), Ok(id)) => (id, error, "title-b"),
        other => panic!("exactly one pick must land: {other:?}"),
    };
    assert_eq!(
        refused.validation_reason().and_then(scryer_application::IntegrationReason::parse),
        Some(scryer_application::IntegrationReason::ManualImportOtherPickQueued)
    );
    assert_eq!(payload_of(&store, &landed).await["title_id"], title);

    let (a, b) = tokio::join!(
        queue_manual_pick(&store, "/downloads/Film.mkv", title),
        queue_manual_pick(&store, "/downloads/Film.mkv", title),
    );
    assert_eq!((a.unwrap(), b.unwrap()), (landed.clone(), landed));
}

/// Two disc picks queued at the same moment: exactly one lands, the other is
/// refused, and the import holds the one that landed.
#[tokio::test]
async fn two_disc_picks_queued_at_once_land_only_once() {
    let store = store().await;
    let (a, b) = tokio::join!(
        queue_manual_pick(&store, DISC_CLIP, "title-a"),
        queue_manual_pick(&store, DISC_CLIP, "title-b"),
    );
    let (landed, refused, title) = match (a, b) {
        (Ok(id), Err(error)) => (id, error, "title-a"),
        (Err(error), Ok(id)) => (id, error, "title-b"),
        other => panic!("exactly one pick must land: {other:?}"),
    };
    assert_eq!(
        refused.validation_reason().and_then(scryer_application::error_reasons::disc::DiscImportReason::parse),
        Some(scryer_application::error_reasons::disc::DiscImportReason::OtherTitleQueued)
    );
    assert_eq!(payload_of(&store, &landed).await["title_id"], title);
}
