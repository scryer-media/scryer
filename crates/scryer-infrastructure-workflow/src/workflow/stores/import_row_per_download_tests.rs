//! Which import a request by download id lands on when two grabs share one
//! client job. Runs over the real schema.

use std::sync::Arc;

use scryer_application::{
    CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY, DISC_DOWNLOAD_KEPT_PAYLOAD_KEY, DownloadCleanupClaim,
    DownloadImportSources, DownloadSubmissionRepository, ImportExpiryReason, ImportRepository,
    LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY, LIBRARY_HOLDS_PAYLOAD_KEY, UnsettledLibraryFile,
};
use scryer_domain::ImportResult;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::super::download_submission_store::{CLEANUP_CLAIM_IMPORTS_SQL, DownloadSubmissionStore};
use super::super::import_store::{
    CLIENT_JOB_IMPORT_PAYLOADS_SQL, DOWNLOAD_IMPORT_PAYLOADS_SQL, ImportStore,
};
use super::*;

const JOB: &str = "0123456789abcdef0123456789abcdef01234567";

struct Fixture {
    pool: SqlitePool,
    store: ImportStore,
    cleanups: DownloadSubmissionStore,
    first: DownloadId,
    second: DownloadId,
}

impl Fixture {
    /// One client job grabbed as `first`, then as `second`.
    async fn new() -> Self {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(sqlx::sqlite::SqliteConnectOptions::new().foreign_keys(false))
            .await
            .unwrap();
        // The baseline is not written in reference order.
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/baselines/0341_baseline.sql"
        ))
        .execute(&pool)
        .await
        .unwrap();
        sqlx::raw_sql("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .unwrap();
        let datastore = StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        };
        let fixture = Self {
            store: ImportStore::new(datastore.clone()),
            cleanups: DownloadSubmissionStore::new(datastore),
            pool,
            first: DownloadId::new(),
            second: DownloadId::new(),
        };
        for id in [fixture.first, fixture.second] {
            fixture
                .run(&format!(
                    "INSERT INTO downloads (id, origin, created_at)
                     VALUES ('{id}', 'scryer_submission', '2026-01-01T00:00:00Z')"
                ))
                .await;
        }
        let first = fixture.first;
        fixture
            .run(&format!(
                "INSERT INTO download_client_bindings
                     (download_id, client_type_snapshot, native_item_id, created_at)
                 VALUES ('{first}', 'qbittorrent', '{JOB}', '2026-01-01T00:00:00Z')"
            ))
            .await;
        fixture
    }

    async fn run(&self, sql: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string()))
            .execute(&self.pool)
            .await
            .unwrap_or_else(|error| panic!("{sql}: {error}"));
    }

    async fn track_first_as(&self, state: &str) {
        let first = self.first;
        self.run(&format!(
            "INSERT INTO download_identity_states
                 (id, identity_key, canonical_download_id, tracked_state,
                  created_at, updated_at)
             VALUES ('state', 'state', '{first}', '{state}',
                 '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z')"
        ))
        .await;
    }

    async fn queue(&self, title: &str, download: Option<DownloadId>) -> AppResult<String> {
        self.queue_payload(
            ImportType::MovieDownload,
            &format!(r#"{{"title_id":"{title}"}}"#),
            Some(JOB),
            download,
        )
        .await
    }

    async fn queue_payload(
        &self,
        import_type: ImportType,
        payload: &str,
        client_download_id: Option<&str>,
        download: Option<DownloadId>,
    ) -> AppResult<String> {
        self.store
            .queue_import_request_with_identity_for_download(
                ClientJobLocator::new(Some("client-1"), "qbittorrent", JOB),
                import_type.as_str().to_string(),
                payload.to_string(),
                client_download_id.map(|id| DownloadSubmissionIdentity {
                    download_id: Some(id.to_string()),
                }),
                download.as_ref(),
            )
            .await
    }

    async fn set_payload(&self, import: &str, payload: &JsonValue) {
        self.run(&format!(
            "UPDATE imports SET payload_json = '{payload}' WHERE id = '{import}'"
        ))
        .await;
    }

    async fn payload(&self, import: &str) -> JsonValue {
        serde_json::from_str(&self.record(import).await.payload_json).unwrap()
    }

    async fn another_download(&self) -> DownloadId {
        let id = DownloadId::new();
        self.run(&format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{id}', 'scryer_submission', '2026-01-01T00:00:00Z')"
        ))
        .await;
        id
    }

    async fn record(&self, id: &str) -> ImportRecord {
        self.store.get_import_by_id(id).await.unwrap().unwrap()
    }

    async fn canonical(&self, id: &str) -> Option<DownloadId> {
        self.store
            .canonical_download_id_for_import(id)
            .await
            .unwrap()
    }

    async fn sources(&self, download: DownloadId, job: &str) -> AppResult<DownloadImportSources> {
        self.store
            .download_import_sources(
                Some(&download),
                &ClientJobLocator::new(Some("client-1"), "qbittorrent", job),
            )
            .await
    }

    async fn library_holds(&self, download: DownloadId) -> bool {
        self.sources(download, JOB)
            .await
            .unwrap()
            .library_holds_payload
    }

    /// The first download imported and ended, then the second one imported and
    /// due for cleanup. Returns the two imports.
    async fn both_imported(&self) -> (String, String) {
        let first_import = self.queue("title-a", Some(self.first)).await.unwrap();
        self.finish(&first_import).await;
        self.track_first_as("ignored").await;
        let second_import = self.queue("title-b", Some(self.second)).await.unwrap();
        self.finish(&second_import).await;
        assert_ne!(first_import, second_import);
        self.cleanup_due(self.second, JOB).await;
        (first_import, second_import)
    }

    async fn finish(&self, import: &str) {
        self.store
            .update_import_status(import, ImportStatus::Completed, None)
            .await
            .unwrap();
    }

    /// The import as a restart leaves one that ran: no worker, and nothing
    /// written since.
    async fn left_running(&self, import: &str, status: ImportStatus) {
        self.store
            .update_import_status(import, status, None)
            .await
            .unwrap();
        self.run(&format!(
            "UPDATE imports SET updated_at = '2026-01-01T00:00:00+00:00' WHERE id = '{import}'"
        ))
        .await;
    }

    async fn cleanup_due(&self, download: DownloadId, job: &str) {
        self.run(&format!(
            "INSERT INTO download_cleanup
                 (download_id, client_id, client_type, item_id, tracked_state,
                  next_attempt_at, created_at, updated_at)
             VALUES ('{download}', 'client-1', 'qbittorrent', '{job}', 'imported',
                 '2026-01-03T00:00:00Z', '2026-01-03T00:00:00Z', '2026-01-03T00:00:00Z')"
        ))
        .await;
    }

    async fn claim(&self, download: DownloadId) -> DownloadCleanupClaim {
        self.cleanups
            .claim_download_cleanup(&download)
            .await
            .unwrap()
    }

    async fn assert_second_is_refused(&self, case: &str) {
        let error = self
            .queue("title-b", Some(self.second))
            .await
            .expect_err(case);
        assert_eq!(
            scryer_application::ImportReason::of(&error),
            Some(scryer_application::ImportReason::DownloadAlreadyBeingImported),
            "{case}: {error:?}"
        );
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM imports")
            .fetch_one(&self.pool)
            .await
            .unwrap();
        assert_eq!(rows, 1, "{case}");
    }
}

/// A download is over when it was ignored, or when its removal or a later
/// grab of the job ended it.
#[tokio::test]
async fn a_second_grab_gets_its_own_import_once_the_first_download_is_over() {
    for case in ["ignored", "ended", "ended binding"] {
        let fixture = Fixture::new().await;
        let (first, second) = (fixture.first, fixture.second);
        let first_import = fixture.queue("title-a", Some(first)).await.unwrap();
        assert!(
            fixture
                .store
                .record_library_holds_download_payload(&first_import)
                .await
                .unwrap()
        );
        let before = fixture.record(&first_import).await;
        match case {
            "ignored" => fixture.track_first_as("ignored").await,
            "ended" => {
                fixture
                    .run(&format!(
                        "UPDATE downloads SET terminal_at = '2026-01-02T00:00:00Z'
                         WHERE id = '{first}'"
                    ))
                    .await
            }
            _ => {
                fixture
                    .run(&format!(
                        "UPDATE download_client_bindings SET ended_at = '2026-01-02T00:00:00Z'
                         WHERE download_id = '{first}'"
                    ))
                    .await
            }
        }

        let second_import = fixture.queue("title-b", Some(second)).await.expect(case);

        assert_ne!(second_import, first_import, "{case}");
        let queued = fixture.record(&second_import).await;
        assert_eq!(queued.status, ImportStatus::Pending, "{case}");
        // The new import's own request, with what the first one knew about the
        // torrent's files.
        assert_eq!(
            serde_json::from_str::<JsonValue>(&queued.payload_json).unwrap(),
            serde_json::json!({ "title_id": "title-b", LIBRARY_HOLDS_PAYLOAD_KEY: true }),
            "{case}"
        );
        assert_eq!(fixture.canonical(&second_import).await, Some(second));

        let settled = fixture.record(&first_import).await;
        assert_eq!(settled.status, ImportStatus::Failed, "{case}");
        assert!(settled.finished_at.is_some(), "{case}");
        assert_eq!(settled.payload_json, before.payload_json, "{case}");
        let payload: JsonValue = serde_json::from_str(&settled.payload_json).unwrap();
        assert_eq!(payload["title_id"], "title-a", "{case}");
        assert_eq!(payload[LIBRARY_HOLDS_PAYLOAD_KEY], true, "{case}");
        assert_eq!(fixture.canonical(&first_import).await, Some(first));
        assert!(fixture.library_holds(first).await, "{case}");
        let result: ImportResult =
            serde_json::from_str(settled.result_json.as_deref().unwrap()).unwrap();
        assert_eq!(result.title_id.as_deref(), Some("title-a"), "{case}");
        assert_eq!(
            result.reason_code.as_deref(),
            Some(ImportExpiryReason::DownloadNoLongerTracked.as_str()),
            "{case}"
        );

        // A mark the second import records is found under its own download.
        assert!(
            fixture
                .store
                .record_library_holds_download_payload(&second_import)
                .await
                .unwrap()
        );
        assert!(fixture.library_holds(second).await, "{case}");

        // The second download queued again keeps its record.
        assert_eq!(
            fixture.queue("title-b", Some(second)).await.unwrap(),
            second_import,
            "{case}"
        );
    }
}

#[tokio::test]
async fn a_second_grab_is_refused_while_the_first_download_is_not_over() {
    for state in [None, Some("import_pending"), Some("import_blocked")] {
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        if let Some(state) = state {
            fixture.track_first_as(state).await;
        }

        fixture
            .assert_second_is_refused(state.unwrap_or("untracked"))
            .await;

        let kept = fixture.record(&first_import).await;
        assert_eq!(kept.status, ImportStatus::Pending, "{state:?}");
        assert_eq!(kept.result_json, None, "{state:?}");
        assert_eq!(fixture.canonical(&first_import).await, Some(fixture.first));
    }
}

/// An import that runs is never settled under its worker, even when its
/// download is over. Once it finishes the second grab is queued.
#[tokio::test]
async fn a_second_grab_waits_for_the_first_downloads_running_import() {
    for status in [ImportStatus::Running, ImportStatus::Processing] {
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture.track_first_as("ignored").await;
        fixture
            .store
            .update_import_status(&first_import, status, None)
            .await
            .unwrap();

        fixture.assert_second_is_refused(status.as_str()).await;
        assert_eq!(fixture.record(&first_import).await.status, status);

        fixture
            .store
            .update_import_status(&first_import, ImportStatus::Completed, None)
            .await
            .unwrap();
        let second_import = fixture
            .queue("title-b", Some(fixture.second))
            .await
            .expect("the first import finished");
        assert_ne!(second_import, first_import);
        assert_eq!(
            fixture.record(&first_import).await.status,
            ImportStatus::Completed
        );
    }
}

/// The same download queued again, one queued without an id, and one whose
/// import has no id yet all land on the active import.
#[tokio::test]
async fn an_import_is_reused_unless_it_belongs_to_another_download() {
    let fixture = Fixture::new().await;
    let import = fixture.queue("title-a", None).await.unwrap();
    assert_eq!(fixture.canonical(&import).await, None);

    for download in [Some(fixture.first), Some(fixture.first), None] {
        assert_eq!(fixture.queue("title-a", download).await.unwrap(), import);
        assert_eq!(fixture.canonical(&import).await, Some(fixture.first));
    }
}

/// The first import found the torrent's file is the library file. The second
/// download's cleanup reads that too: removing the torrent with its data would
/// take the first title's library file.
#[tokio::test]
async fn a_library_file_mark_is_read_by_every_download_of_the_client_job() {
    let fixture = Fixture::new().await;
    let (first_import, _) = fixture.both_imported().await;
    assert!(!fixture.library_holds(fixture.second).await);
    assert!(
        fixture
            .store
            .record_library_holds_download_payload(&first_import)
            .await
            .unwrap()
    );

    assert!(fixture.library_holds(fixture.first).await);
    assert!(fixture.library_holds(fixture.second).await);
}

/// A delivery that still reads the first download's files defers the second
/// download's cleanup.
#[tokio::test]
async fn a_cleanup_claim_waits_for_a_delivery_of_the_same_client_job() {
    let fixture = Fixture::new().await;
    let (first_import, _) = fixture.both_imported().await;
    fixture
        .store
        .set_archive_processing_pending(&first_import, true)
        .await
        .unwrap();
    assert!(matches!(
        fixture.claim(fixture.second).await,
        DownloadCleanupClaim::Deferred
    ));

    fixture
        .store
        .set_archive_processing_pending(&first_import, false)
        .await
        .unwrap();
    assert!(matches!(
        fixture.claim(fixture.second).await,
        DownloadCleanupClaim::Claimed(_)
    ));
}

/// The first download's cleanup reads the second's mark as well.
#[tokio::test]
async fn the_first_download_reads_a_mark_the_second_import_made() {
    let fixture = Fixture::new().await;
    let (_, second_import) = fixture.both_imported().await;
    assert!(
        fixture
            .store
            .record_library_holds_download_payload(&second_import)
            .await
            .unwrap()
    );

    assert!(fixture.library_holds(fixture.first).await);
}

/// A manual import reading the first download's files defers the second's
/// cleanup until it ends.
#[tokio::test]
async fn a_cleanup_claim_waits_for_a_manual_import_of_the_same_client_job() {
    let fixture = Fixture::new().await;
    let (first_import, _) = fixture.both_imported().await;
    fixture
        .run(&format!(
            "UPDATE imports SET import_type = 'manual_import', status = 'running'
             WHERE id = '{first_import}'"
        ))
        .await;
    assert!(matches!(
        fixture.claim(fixture.second).await,
        DownloadCleanupClaim::Deferred
    ));

    fixture.finish(&first_import).await;
    assert!(matches!(
        fixture.claim(fixture.second).await,
        DownloadCleanupClaim::Claimed(_)
    ));
}

/// Another client job's marks and deliveries hold nothing here.
#[tokio::test]
async fn an_unrelated_client_job_is_not_held() {
    const OTHER_JOB: &str = "fedcba9876543210fedcba9876543210fedcba98";
    let fixture = Fixture::new().await;
    let (first_import, second_import) = fixture.both_imported().await;
    for import in [&first_import, &second_import] {
        assert!(
            fixture
                .store
                .record_library_holds_download_payload(import)
                .await
                .unwrap()
        );
        fixture
            .store
            .set_archive_processing_pending(import, true)
            .await
            .unwrap();
    }
    let unrelated = DownloadId::new();
    fixture
        .run(&format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{unrelated}', 'scryer_submission', '2026-01-01T00:00:00Z')"
        ))
        .await;
    fixture.cleanup_due(unrelated, OTHER_JOB).await;

    assert_eq!(
        fixture.sources(unrelated, OTHER_JOB).await.unwrap(),
        DownloadImportSources::default()
    );
    assert!(matches!(
        fixture.claim(unrelated).await,
        DownloadCleanupClaim::Claimed(_)
    ));
}

/// An import of the job whose payload does not read is an error, never an
/// answer that nothing is held.
#[tokio::test]
async fn an_unreadable_import_of_the_client_job_releases_nothing() {
    let fixture = Fixture::new().await;
    let (first_import, _) = fixture.both_imported().await;
    fixture
        .run(&format!(
            "UPDATE imports SET payload_json = 'unreadable' WHERE id = '{first_import}'"
        ))
        .await;

    assert!(fixture.sources(fixture.second, JOB).await.is_err());
    assert!(
        fixture
            .cleanups
            .claim_download_cleanup(&fixture.second)
            .await
            .is_err()
    );
}

/// The reads of a client job's import history search it by index.
#[tokio::test]
async fn reads_of_a_client_job_use_its_indexes() {
    let fixture = Fixture::new().await;
    for (sql, indexes) in [
        (
            CLIENT_JOB_IMPORT_PAYLOADS_SQL,
            vec!["idx_imports_source_identity"],
        ),
        (
            DOWNLOAD_IMPORT_PAYLOADS_SQL,
            vec![
                "idx_imports_source_identity",
                "idx_imports_canonical_download_id",
            ],
        ),
        (
            FINISHED_IMPORTS_OF_OTHER_DOWNLOADS_SQL,
            vec!["idx_imports_source_identity"],
        ),
        (
            CLEANUP_CLAIM_IMPORTS_SQL,
            vec![
                "idx_imports_source_identity",
                "idx_imports_canonical_download_id",
            ],
        ),
    ] {
        let mut query = sqlx::query_as::<_, (i64, i64, i64, String)>(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {}",
            sql.replace("{}", "?")
        )));
        for _ in 0..sql.matches("{}").count() {
            query = query.bind("value");
        }
        let plan: Vec<String> = query
            .fetch_all(&fixture.pool)
            .await
            .unwrap()
            .into_iter()
            .map(|(_, _, _, detail)| detail)
            .collect();
        for index in indexes {
            assert!(plan.iter().any(|line| line.contains(index)), "{plan:?}");
        }
        assert!(
            !plan.iter().any(|line| line.starts_with("SCAN")),
            "{plan:?}"
        );
    }
}

/// An import a restart cut off has no worker left to end it. Once it is past
/// the age a running import may stay silent and its download is over, a grab of
/// the same client job settles it.
#[tokio::test]
async fn a_second_grab_replaces_an_import_left_running_by_a_restart() {
    for status in [ImportStatus::Running, ImportStatus::Processing] {
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture.left_running(&first_import, status).await;

        // Its download may still finish it.
        fixture.assert_second_is_refused("not over").await;
        assert_eq!(fixture.record(&first_import).await.status, status);

        fixture.track_first_as("ignored").await;
        let second_import = fixture
            .queue("title-b", Some(fixture.second))
            .await
            .unwrap_or_else(|error| panic!("{}: {error}", status.as_str()));
        assert_ne!(second_import, first_import);
        assert_eq!(
            fixture.canonical(&second_import).await,
            Some(fixture.second)
        );
        let settled = fixture.record(&first_import).await;
        assert_eq!(settled.status, ImportStatus::Failed);
        let result: ImportResult =
            serde_json::from_str(settled.result_json.as_deref().unwrap()).unwrap();
        assert_eq!(
            result.reason_code.as_deref(),
            Some(ImportExpiryReason::DownloadNoLongerTracked.as_str())
        );
    }
}

/// An import retry that is still being recovered owns its import, however old.
#[tokio::test]
async fn a_second_grab_waits_for_an_import_whose_retry_is_being_recovered() {
    let fixture = Fixture::new().await;
    let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
    fixture
        .left_running(&first_import, ImportStatus::Processing)
        .await;
    fixture.track_first_as("ignored").await;
    fixture
        .run(&format!(
            "UPDATE download_identity_states SET reason = '{}'",
            scryer_application::IMPORT_RETRY_TRACKED_STATE_REASON
        ))
        .await;

    fixture.assert_second_is_refused("retry recovery").await;
    assert_eq!(
        fixture.record(&first_import).await.status,
        ImportStatus::Processing
    );
}

/// The same download takes its own cut-off import up again, over or not.
#[tokio::test]
async fn a_download_reuses_its_own_import_left_running_by_a_restart() {
    for over in [false, true] {
        let fixture = Fixture::new().await;
        let import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture
            .left_running(&import, ImportStatus::Processing)
            .await;
        if over {
            fixture.track_first_as("ignored").await;
        }

        assert_eq!(
            fixture.queue("title-a", Some(fixture.first)).await.unwrap(),
            import
        );
        assert_eq!(
            fixture.record(&import).await.status,
            ImportStatus::Processing
        );
    }
}

/// What the settled import knew about the torrent's files moves to the import
/// that takes its place, so it outlives the settled record.
#[tokio::test]
async fn a_settled_import_hands_its_file_marks_to_the_next_one() {
    let fixture = Fixture::new().await;
    let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
    let unsettled = UnsettledLibraryFile {
        source_path: "/downloads/example/title-a.mkv".into(),
        library_path: "/library/title-a.mkv".into(),
    };
    fixture
        .run(&format!(
            "UPDATE imports SET payload_json = '{}' WHERE id = '{first_import}'",
            serde_json::json!({
                "title_id": "title-a",
                LIBRARY_HOLDS_PAYLOAD_KEY: true,
                LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY: [&unsettled],
                DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true,
            })
        ))
        .await;
    fixture.track_first_as("ignored").await;

    let second_import = fixture
        .queue("title-b", Some(fixture.second))
        .await
        .unwrap();
    let payload: JsonValue =
        serde_json::from_str(&fixture.record(&second_import).await.payload_json).unwrap();
    assert_eq!(payload["title_id"], "title-b");
    // The settled import was the disc import; this one is not.
    assert_eq!(payload[CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY], true);
    assert!(payload[DISC_DOWNLOAD_KEPT_PAYLOAD_KEY].is_null());

    // The settled record is gone, as after its retention.
    fixture
        .run(&format!("DELETE FROM imports WHERE id = '{first_import}'"))
        .await;
    assert_eq!(
        fixture.sources(fixture.second, JOB).await.unwrap(),
        DownloadImportSources {
            held: true,
            library_holds_payload: true,
            library_file_unsettled: vec![unsettled],
        }
    );
}

/// An attempt that placed its files and could not remove their sources keeps
/// its result when it is settled. Whether the torrent's file is the library
/// file was still open, so the next import holds the torrent's data.
#[tokio::test]
async fn a_settled_import_keeps_what_became_of_it() {
    for flag in ["source_cleanup_failed", "needs_reconciliation"] {
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        let mut stored = serde_json::json!({
            "import_id": first_import,
            "decision": "failed",
            "title_id": "title-a",
            "source_path": "/downloads/example",
            "error_message": "the source could not be removed",
            "reason_code": "IMPORT_EXAMPLE_REASON",
        });
        stored[flag] = true.into();
        fixture
            .run(&format!(
                "UPDATE imports SET result_json = '{stored}' WHERE id = '{first_import}'"
            ))
            .await;
        fixture.track_first_as("ignored").await;

        let second_import = fixture
            .queue("title-b", Some(fixture.second))
            .await
            .unwrap();

        let settled = fixture.record(&first_import).await;
        assert_eq!(settled.status, ImportStatus::Failed, "{flag}");
        assert_eq!(
            serde_json::from_str::<JsonValue>(settled.result_json.as_deref().unwrap()).unwrap(),
            stored,
            "{flag}"
        );
        let payload: JsonValue =
            serde_json::from_str(&fixture.record(&second_import).await.payload_json).unwrap();
        assert_eq!(payload[LIBRARY_HOLDS_PAYLOAD_KEY], true, "{flag}");
        assert_eq!(payload["title_id"], "title-b", "{flag}");
    }
}

/// A waiting import without an id becomes the import of the download that
/// takes it up, title included. A request without an id changes nothing on an
/// import that has one.
#[tokio::test]
async fn an_import_without_an_id_takes_the_request_that_names_its_download() {
    let fixture = Fixture::new().await;
    let import = fixture.queue("title-a", None).await.unwrap();
    fixture
        .run(&format!(
            "UPDATE imports SET payload_json = '{}' WHERE id = '{import}'",
            serde_json::json!({
                "title_id": "title-a",
                LIBRARY_HOLDS_PAYLOAD_KEY: true,
                "archive_processing_pending": true,
            })
        ))
        .await;

    let taken = fixture
        .store
        .queue_import_request_with_identity_for_download(
            ClientJobLocator::new(Some("client-1"), "qbittorrent", JOB),
            ImportType::SeriesDownload.as_str().to_string(),
            r#"{"title_id":"title-b"}"#.to_string(),
            Some(DownloadSubmissionIdentity {
                download_id: Some(JOB.to_string()),
            }),
            Some(&fixture.second),
        )
        .await
        .unwrap();
    assert_eq!(taken, import);

    for title in ["title-b", "title-a"] {
        if title == "title-a" {
            assert_eq!(fixture.queue(title, None).await.unwrap(), import);
        }
        let record = fixture.record(&import).await;
        let payload: JsonValue = serde_json::from_str(&record.payload_json).unwrap();
        assert_eq!(payload["title_id"], "title-b", "{title}");
        assert_eq!(payload[LIBRARY_HOLDS_PAYLOAD_KEY], true, "{title}");
        assert!(fixture.sources(fixture.second, JOB).await.unwrap().held);
        assert_eq!(record.import_type, ImportType::SeriesDownload, "{title}");
        assert_eq!(fixture.canonical(&import).await, Some(fixture.second));
    }
}

/// An import that runs keeps the request it was started with.
#[tokio::test]
async fn a_running_import_without_an_id_keeps_its_request() {
    let fixture = Fixture::new().await;
    let import = fixture.queue("title-a", None).await.unwrap();
    fixture
        .store
        .update_import_status(&import, ImportStatus::Processing, None)
        .await
        .unwrap();

    assert_eq!(
        fixture
            .queue("title-b", Some(fixture.second))
            .await
            .unwrap(),
        import
    );
    let payload: JsonValue =
        serde_json::from_str(&fixture.record(&import).await.payload_json).unwrap();
    assert_eq!(payload["title_id"], "title-a");
}

/// A download id with space around it names the same import.
#[tokio::test]
async fn an_untrimmed_download_id_lands_on_the_active_import() {
    let fixture = Fixture::new().await;
    let queue = async |download_id: String| {
        fixture
            .store
            .queue_import_request_with_identity_for_download(
                ClientJobLocator::new(Some("client-1"), "qbittorrent", JOB),
                ImportType::MovieDownload.as_str().to_string(),
                r#"{"title_id":"title-a"}"#.to_string(),
                Some(DownloadSubmissionIdentity {
                    download_id: Some(download_id),
                }),
                Some(&fixture.first),
            )
            .await
    };
    let import = queue(format!(" {JOB} ")).await.unwrap();
    for download_id in [format!(" {JOB} "), JOB.to_string()] {
        assert_eq!(queue(download_id).await.unwrap(), import);
    }
}

fn unsettled_file(name: &str) -> UnsettledLibraryFile {
    UnsettledLibraryFile {
        source_path: format!("/downloads/example/{name}.mkv"),
        library_path: format!("/library/{name}.mkv"),
    }
}

/// An import of the first download that ended before the second one is queued
/// hands its marks on, however it ended.
#[tokio::test]
async fn a_finished_import_hands_its_file_marks_to_the_next_download() {
    let marks = serde_json::json!({
        "title_id": "title-a",
        LIBRARY_HOLDS_PAYLOAD_KEY: true,
        LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY: [unsettled_file("title-a")],
        DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true,
        "archive_processing_pending": true,
    });
    for status in [
        ImportStatus::Completed,
        ImportStatus::Failed,
        ImportStatus::Skipped,
    ] {
        let case = status.as_str();
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture.set_payload(&first_import, &marks).await;
        fixture
            .store
            .update_import_status(&first_import, status, None)
            .await
            .unwrap();

        let second_import = fixture
            .queue("title-b", Some(fixture.second))
            .await
            .expect(case);
        let expected = serde_json::json!({
            "title_id": "title-b",
            LIBRARY_HOLDS_PAYLOAD_KEY: true,
            LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY: [unsettled_file("title-a")],
            CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY: true,
        });
        assert_eq!(fixture.payload(&second_import).await, expected, "{case}");

        // Queued again it lands on its own import, which stays as it is.
        let before = fixture.record(&second_import).await.payload_json;
        assert_eq!(
            fixture
                .queue("title-b", Some(fixture.second))
                .await
                .unwrap(),
            second_import,
            "{case}"
        );
        assert_eq!(
            fixture.record(&second_import).await.payload_json,
            before,
            "{case}"
        );

        // The first import still reads as it did, and once it is gone the
        // second download's cleanup keeps the disc download.
        assert_eq!(fixture.payload(&first_import).await, marks, "{case}");
        fixture
            .run(&format!("DELETE FROM imports WHERE id = '{first_import}'"))
            .await;
        fixture.finish(&second_import).await;
        fixture.cleanup_due(fixture.second, JOB).await;
        assert!(
            !matches!(
                fixture.claim(fixture.second).await,
                DownloadCleanupClaim::Claimed(_)
            ),
            "{case}"
        );
    }
}

/// That another import of the job keeps a disc download travels on from import
/// to import, each time after the one before is gone, and always holds the
/// job. A payload that does not read hands on the same mark. A request that
/// lands on its own import again keeps it, and an import that then copies a
/// disc itself gets its own mark beside it.
#[tokio::test]
async fn a_disc_download_kept_by_another_import_holds_the_job_for_every_later_one() {
    for first_payload in [
        serde_json::json!({ DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true }).to_string(),
        "not json".to_string(),
    ] {
        let fixture = Fixture::new().await;
        let mut previous = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture
            .run(&format!(
                "UPDATE imports SET payload_json = '{first_payload}' WHERE id = '{previous}'"
            ))
            .await;
        fixture.finish(&previous).await;

        let last = fixture.another_download().await;
        for download in [fixture.second, last] {
            let import = fixture.queue("title-b", Some(download)).await.unwrap();
            fixture
                .run(&format!("DELETE FROM imports WHERE id = '{previous}'"))
                .await;
            assert_eq!(
                fixture.payload(&import).await,
                serde_json::json!({
                    "title_id": "title-b",
                    CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY: true,
                }),
                "{first_payload}"
            );
            assert!(fixture.sources(download, JOB).await.unwrap().held);
            fixture.finish(&import).await;
            previous = import;
        }
        fixture.cleanup_due(last, JOB).await;
        assert!(!matches!(
            fixture.claim(last).await,
            DownloadCleanupClaim::Claimed(_)
        ));

        // Its own disc copy adds its own mark, and letting that one go leaves
        // the other import's hold.
        let own = |payload: JsonValue| payload[DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] == true;
        assert!(!own(fixture.payload(&previous).await));
        assert!(
            !fixture
                .store
                .release_disc_download(&previous)
                .await
                .unwrap()
        );
        fixture.run("DELETE FROM download_cleanup").await;
        fixture.store.keep_disc_download(&previous).await.unwrap();
        assert!(own(fixture.payload(&previous).await));
        assert!(
            fixture
                .store
                .release_disc_download(&previous)
                .await
                .unwrap()
        );
        assert!(fixture.sources(last, JOB).await.unwrap().held);
    }
}

/// Queued again without a client download id, an import replaces itself: a
/// disc import stays one, and a mark from another import stays that.
#[tokio::test]
async fn an_import_queued_again_keeps_each_disc_mark_as_it_is() {
    for key in [
        DISC_DOWNLOAD_KEPT_PAYLOAD_KEY,
        CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY,
    ] {
        let fixture = Fixture::new().await;
        let queue = async || {
            fixture
                .queue_payload(
                    ImportType::MovieDownload,
                    r#"{"title_id":"title-a"}"#,
                    None,
                    Some(fixture.first),
                )
                .await
                .unwrap()
        };
        let import = queue().await;
        fixture
            .set_payload(&import, &serde_json::json!({ key: true }))
            .await;
        fixture.finish(&import).await;
        assert_eq!(queue().await, import);
        assert_eq!(
            fixture.payload(&import).await,
            serde_json::json!({ "title_id": "title-a", key: true })
        );
    }
}

/// Each file the job's imports left to settle is carried once, however many
/// of them name it.
#[tokio::test]
async fn marks_of_several_finished_imports_add_up_once() {
    let fixture = Fixture::new().await;
    let mut downloads = vec![fixture.first];
    downloads.push(fixture.another_download().await);
    downloads.push(fixture.another_download().await);
    for (download, files) in downloads.iter().zip([
        vec![unsettled_file("one")],
        vec![unsettled_file("one"), unsettled_file("two")],
        vec![unsettled_file("two")],
    ]) {
        let import = fixture.queue("title-a", Some(*download)).await.unwrap();
        fixture
            .set_payload(
                &import,
                &serde_json::json!({ LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY: files }),
            )
            .await;
        fixture.finish(&import).await;
    }

    let second_import = fixture
        .queue("title-b", Some(fixture.second))
        .await
        .unwrap();
    let mut files = UnsettledLibraryFile::from_payload(&fixture.payload(&second_import).await);
    files.sort_by(|left, right| left.source_path.cmp(&right.source_path));
    assert_eq!(files, [unsettled_file("one"), unsettled_file("two")]);
}

/// The request is stored exactly as it came when the job's other imports left
/// no mark, when the only marks are another job's or the download's own, and
/// when a disc download was already let go.
#[tokio::test]
async fn a_request_with_nothing_to_carry_is_stored_as_it_came() {
    let held = serde_json::json!({ LIBRARY_HOLDS_PAYLOAD_KEY: true });
    let released = serde_json::json!({
        DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: true,
        scryer_application::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY: true,
    });
    for case in ["no import", "no marks", "other job", "own", "released"] {
        let fixture = Fixture::new().await;
        if case != "no import" {
            let owner = if case == "own" {
                fixture.second
            } else {
                fixture.first
            };
            let import = fixture.queue("title-a", Some(owner)).await.unwrap();
            match case {
                "released" => fixture.set_payload(&import, &released).await,
                "no marks" => {}
                _ => fixture.set_payload(&import, &held).await,
            }
            fixture.finish(&import).await;
            if case == "other job" {
                fixture
                    .run(&format!(
                        "UPDATE imports SET source_ref = 'another-job' WHERE id = '{import}'"
                    ))
                    .await;
            }
        }

        // Spacing a rewrite would lose.
        let request = r#"{ "title_id" : "title-b" }"#;
        let import = fixture
            .queue_payload(
                ImportType::MovieDownload,
                request,
                Some(JOB),
                Some(fixture.second),
            )
            .await
            .unwrap();
        assert_eq!(
            fixture.record(&import).await.payload_json,
            request,
            "{case}"
        );
    }
}

/// Without a client download id an automatic request carries the marks too,
/// and a manual pick still takes nothing from the job's other imports.
#[tokio::test]
async fn a_request_without_a_client_download_id_carries_marks_unless_it_is_a_pick() {
    for (import_type, carried) in [
        (ImportType::SeriesDownload, true),
        (ImportType::ManualImport, false),
    ] {
        let fixture = Fixture::new().await;
        let first_import = fixture.queue("title-a", Some(fixture.first)).await.unwrap();
        fixture
            .set_payload(
                &first_import,
                &serde_json::json!({ LIBRARY_HOLDS_PAYLOAD_KEY: true }),
            )
            .await;
        fixture.finish(&first_import).await;

        let import = fixture
            .queue_payload(
                import_type,
                r#"{"title_id":"title-b"}"#,
                None,
                Some(fixture.second),
            )
            .await
            .unwrap();
        assert_ne!(import, first_import);
        assert_eq!(
            fixture.payload(&import).await[LIBRARY_HOLDS_PAYLOAD_KEY] == true,
            carried,
            "{import_type:?}"
        );
    }
}
