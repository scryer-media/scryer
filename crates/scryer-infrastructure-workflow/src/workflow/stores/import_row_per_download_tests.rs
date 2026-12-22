//! Which import a request by download id lands on when two grabs share one
//! client job. Runs over the real schema.

use std::sync::Arc;

use scryer_application::{ImportExpiryReason, ImportRepository, LIBRARY_HOLDS_PAYLOAD_KEY};
use scryer_domain::ImportResult;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::super::import_store::ImportStore;
use super::*;

const JOB: &str = "0123456789abcdef0123456789abcdef01234567";

struct Fixture {
    pool: SqlitePool,
    store: ImportStore,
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
        let fixture = Self {
            store: ImportStore::new(StoreDatastore::Sqlite {
                pool: pool.clone(),
                writer_gate: Arc::new(tokio::sync::Mutex::new(())),
            }),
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
        self.store
            .queue_import_request_with_identity_for_download(
                ClientJobLocator::new(Some("client-1"), "qbittorrent", JOB),
                ImportType::MovieDownload.as_str().to_string(),
                format!(r#"{{"title_id":"{title}"}}"#),
                Some(DownloadSubmissionIdentity {
                    download_id: Some(JOB.to_string()),
                }),
                download.as_ref(),
            )
            .await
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

    async fn library_holds(&self, download: DownloadId) -> bool {
        self.store
            .download_import_sources(&download)
            .await
            .unwrap()
            .library_holds_payload
    }

    async fn assert_second_is_refused(&self, case: &str) {
        let error = self
            .queue("title-b", Some(self.second))
            .await
            .expect_err(case);
        assert_eq!(
            error.reason(),
            Some(scryer_application::error_reasons::import::DOWNLOAD_ALREADY_BEING_IMPORTED),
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
        assert_eq!(queued.payload_json, r#"{"title_id":"title-b"}"#, "{case}");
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
