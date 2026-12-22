//! Runs over the real schema. "Old" is past a 30-day retention, "recent" is not.

use std::sync::Arc;

use chrono::Duration;
use scryer_application::{ClientJobLocator, ImportRepository};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::super::import_store::ImportStore;
use super::*;

struct Fixture {
    pool: SqlitePool,
    datastore: StoreDatastore,
    store: ImportStore,
    now: DateTime<Utc>,
    cutoffs: ImportExpiryCutoffs,
}

impl Fixture {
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
        let now = Utc::now();
        let fixture = Self {
            pool,
            store: ImportStore::new(datastore.clone()),
            datastore,
            now,
            cutoffs: ImportExpiryCutoffs::new(now, 30),
        };
        // One client that still answers, and one that went quiet long ago.
        for client in ["answering", "quiet"] {
            fixture
                .run(&format!(
                    "INSERT INTO download_clients
                         (id, name, client_type, config_json, created_at, updated_at)
                     VALUES ('{client}', '{client}', 'nzbget', '{{}}', 'x', 'x')"
                ))
                .await;
        }
        fixture.download("other", "answering", 0).await;
        fixture
    }

    async fn run(&self, sql: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_string()))
            .execute(&self.pool)
            .await
            .unwrap_or_else(|error| panic!("{sql}: {error}"));
    }

    fn days_ago(&self, days: i64) -> String {
        (self.now - Duration::days(days)).to_rfc3339()
    }

    /// A download its client last listed `seen_days_ago`.
    async fn download(&self, id: &str, client: &str, seen_days_ago: i64) {
        let created = self.days_ago(200);
        let seen = self.days_ago(seen_days_ago);
        self.run(&format!(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ('{id}', 'scryer_submission', '{created}');
             INSERT INTO download_client_bindings
                 (download_id, client_config_id, client_type_snapshot, native_item_id,
                  created_at, last_seen_at)
             VALUES ('{id}', '{client}', 'nzbget', 'job-{id}', '{created}', '{seen}')"
        ))
        .await;
    }

    /// An import of `download`, last changed `changed_days_ago`.
    async fn import(&self, id: &str, download: &str, kind: &str, changed_days_ago: i64) {
        let changed = self.days_ago(changed_days_ago);
        self.run(&format!(
            "INSERT INTO imports
                 (id, source_client_id, source_system, source_ref, import_type, status,
                  payload_json, canonical_download_id, import_transfer_phase,
                  created_at, updated_at)
             VALUES ('{id}', 'answering', 'nzbget', 'job-{id}', '{kind}', 'pending',
                 '{{}}', '{download}', 'copying', '{changed}', '{changed}')"
        ))
        .await;
    }

    /// A download last seen 100 days ago, with an import untouched as long.
    async fn abandoned(&self, id: &str) {
        self.download(id, "answering", 100).await;
        self.import(id, id, "movie_download", 100).await;
    }

    async fn state(&self, download: &str, state: &str, reason: &str, days_ago: i64) {
        let at = self.days_ago(days_ago);
        self.run(&format!(
            "INSERT INTO download_identity_states
                 (id, identity_key, canonical_download_id, tracked_state, reason,
                  created_at, updated_at)
             VALUES ('{download}-{days_ago}', '{download}-{days_ago}', '{download}',
                 '{state}', '{reason}', '{at}', '{at}')"
        ))
        .await;
    }

    async fn listed(&self) -> Vec<String> {
        let page = self
            .store
            .list_untracked_pending_imports(&self.cutoffs, None, 100)
            .await
            .unwrap();
        assert!(page.next_after.is_none());
        page.imports.into_iter().map(|record| record.id).collect()
    }

    async fn expire(&self, ids: &[&str]) -> u64 {
        let expired: Vec<_> = ids
            .iter()
            .map(|id| ExpiredImport {
                import_id: id.to_string(),
                result_json: r#"{"reason_code":"X"}"#.into(),
            })
            .collect();
        self.store
            .expire_untracked_pending_imports(&self.cutoffs, &expired)
            .await
            .unwrap()
    }

    /// `id` is neither listed nor changed when it is asked to expire.
    async fn assert_stays(&self, id: &str, why: &str) {
        assert!(
            !self.listed().await.iter().any(|listed| listed == id),
            "{why}"
        );
        assert_eq!(self.expire(&[id]).await, 0, "{why}");
        let record = self.store.get_import_by_id(id).await.unwrap().unwrap();
        assert_eq!(record.status, ImportStatus::Pending, "{why}");
    }
}

#[tokio::test]
async fn an_import_whose_download_is_gone_expires_once() {
    let f = Fixture::new().await;
    f.abandoned("absent").await;
    f.abandoned("series").await;
    f.run("UPDATE imports SET import_type = 'series_download' WHERE id = 'series'")
        .await;
    // Ended by Scryer, or found missing: the client need not have answered.
    for id in ["ended", "terminal", "missing", "removed", "unbound"] {
        f.download(id, "quiet", 100).await;
        f.import(id, id, "movie_download", 100).await;
    }
    f.run("UPDATE download_client_bindings SET ended_at = 'x' WHERE download_id = 'ended';
           UPDATE downloads SET terminal_at = 'x' WHERE id = 'terminal';
           UPDATE download_client_bindings SET client_config_id = 'deleted' WHERE download_id = 'removed';
           DELETE FROM download_client_bindings WHERE download_id = 'unbound'")
        .await;
    f.state("missing", "missing", "", 90).await;

    let mut listed = f.listed().await;
    listed.sort();
    let all = [
        "absent", "ended", "missing", "removed", "series", "terminal", "unbound",
    ];
    assert_eq!(listed, all);
    assert_eq!(f.expire(&all).await, 7);
    let record = f.store.get_import_by_id("absent").await.unwrap().unwrap();
    assert_eq!(record.status, ImportStatus::Failed);
    assert_eq!(
        record.result_json.as_deref(),
        Some(r#"{"reason_code":"X"}"#)
    );
    assert!(record.finished_at.is_some());
    assert!(record.import_transfer_phase.is_none());
    assert!(record.updated_at > f.days_ago(1), "kept one more retention");

    assert!(f.listed().await.is_empty());
    assert_eq!(f.expire(&all).await, 0);
}

#[tokio::test]
async fn an_import_not_proven_abandoned_stays() {
    let f = Fixture::new().await;

    f.download("recent", "answering", 100).await;
    f.import("recent", "recent", "movie_download", 5).await;
    f.assert_stays("recent", "changed within the retention")
        .await;

    f.download("listed", "answering", 5).await;
    f.import("listed", "listed", "movie_download", 100).await;
    f.assert_stays("listed", "its client still lists the download")
        .await;

    f.download("silent", "quiet", 100).await;
    f.import("silent", "silent", "movie_download", 100).await;
    f.assert_stays("silent", "its client has not answered since")
        .await;

    f.abandoned("manual").await;
    f.run("UPDATE imports SET import_type = 'manual_import' WHERE id = 'manual'")
        .await;
    f.assert_stays("manual", "a manual import").await;

    f.abandoned("unidentified").await;
    f.run("UPDATE imports SET canonical_download_id = NULL WHERE id = 'unidentified'")
        .await;
    f.assert_stays("unidentified", "no download id proves nothing")
        .await;

    f.abandoned("blocked").await;
    f.state("blocked", "missing", "", 95).await;
    f.state("blocked", "import_blocked", "", 90).await;
    f.assert_stays("blocked", "blocked, waiting for the operator")
        .await;

    for (id, reason) in [
        ("retry", IMPORT_RETRY_TRACKED_STATE_REASON),
        ("password", DOWNLOAD_PASSWORD_RETRY_REASON),
    ] {
        f.abandoned(id).await;
        f.state(id, "import_pending", reason, 95).await;
        f.state(id, "missing", "", 90).await;
        f.assert_stays(id, "a retry is in progress").await;
    }

    f.abandoned("cleanup").await;
    f.run(
        "INSERT INTO download_cleanup
               (download_id, client_id, client_type, item_id, tracked_state, status,
                next_attempt_at, created_at, updated_at)
           VALUES ('cleanup', 'answering', 'nzbget', 'job', 'imported', 'pending', 'x', 'x', 'x')",
    )
    .await;
    f.assert_stays("cleanup", "a cleanup is in progress").await;
    f.run("UPDATE download_cleanup SET status = 'completed'")
        .await;
    assert_eq!(f.listed().await, ["cleanup"], "the cleanup finished");
}

#[tokio::test]
async fn an_import_stays_while_its_download_holds_sources() {
    let f = Fixture::new().await;
    f.abandoned("own").await;
    f.run(r#"UPDATE imports SET payload_json = '{"archive_processing_pending":true}' WHERE id = 'own'"#)
        .await;
    f.abandoned("unreadable").await;
    f.run("UPDATE imports SET payload_json = 'not json' WHERE id = 'unreadable'")
        .await;
    f.abandoned("sibling").await;
    f.import("holder", "sibling", "manual_import", 100).await;
    f.run(
        r#"UPDATE imports SET status = 'completed',
                 payload_json = '{"archive_processing_pending":true}' WHERE id = 'holder'"#,
    )
    .await;
    assert!(f.listed().await.is_empty());

    f.run("UPDATE imports SET payload_json = '{}' WHERE id = 'holder'")
        .await;
    assert_eq!(f.listed().await, ["sibling"]);
}

#[tokio::test]
async fn an_import_that_moved_on_after_it_was_listed_is_kept() {
    let f = Fixture::new().await;
    f.abandoned("a").await;
    f.abandoned("b").await;
    assert_eq!(f.listed().await.len(), 2);
    f.run("UPDATE imports SET status = 'processing' WHERE id = 'a'")
        .await;
    assert_eq!(f.expire(&["a", "b"]).await, 1);
    let kept = f.store.get_import_by_id("a").await.unwrap().unwrap();
    assert_eq!(kept.status, ImportStatus::Processing);
}

#[tokio::test]
async fn an_expired_download_can_be_imported_again() {
    let f = Fixture::new().await;
    f.abandoned("again").await;
    assert_eq!(f.expire(&["again"]).await, 1);
    let id = f
        .store
        .queue_import_request(
            ClientJobLocator::new(Some("answering"), "nzbget", "job-again"),
            "movie_download".into(),
            "{}".into(),
        )
        .await
        .unwrap();
    let record = f.store.get_import_by_id(&id).await.unwrap().unwrap();
    assert_eq!(record.status, ImportStatus::Pending);
}

#[tokio::test]
async fn pages_cover_every_import_once_past_equal_and_older_timestamps() {
    let f = Fixture::new().await;
    for index in 0..7 {
        f.abandoned(&format!("i{index}")).await;
    }
    // The form older migrations wrote for the same instant.
    f.run("UPDATE imports SET updated_at = '2020-01-01T00:00:00Z' WHERE id < 'i4'")
        .await;
    let mut seen = Vec::new();
    let mut after = None;
    loop {
        let page = f
            .store
            .list_untracked_pending_imports(&f.cutoffs, after.as_ref(), 2)
            .await
            .unwrap();
        seen.extend(page.imports.into_iter().map(|record| record.id));
        assert!(seen.len() <= 7, "a page repeated: {seen:?}");
        after = page.next_after;
        if after.is_none() {
            break;
        }
    }
    seen.sort();
    assert_eq!(seen, ["i0", "i1", "i2", "i3", "i4", "i5", "i6"]);
}

#[tokio::test]
async fn the_page_query_is_served_by_indexes() {
    let f = Fixture::new().await;
    let cursor = PendingImportCursor {
        updated_at: f.days_ago(100),
        import_id: "x".into(),
    };
    for after in [None, Some(&cursor)] {
        let (sql, args) = page_query(&f.datastore, &f.cutoffs, after, 100).unwrap();
        let plan: Vec<String> = SqlRuntime::fetch_all(
            f.datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await
        .unwrap()
        .iter()
        .map(|row| row.text("detail").unwrap())
        .collect();
        let plan = plan.join("\n");
        assert!(
            plan.contains("SEARCH i USING INDEX idx_imports_status_updated_at"),
            "{plan}"
        );
        for table in ["i", "d", "b", "c", "fence", "st", "client"] {
            assert!(!plan.contains(&format!("SCAN {table} ")), "{plan}");
            assert!(!plan.ends_with(&format!("SCAN {table}")), "{plan}");
        }
    }
}
