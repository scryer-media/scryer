use super::*;

async fn store() -> (ArrCompatStore, sqlx::SqlitePool) {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .unwrap();
    let store = ArrCompatStore::new(StoreDatastore::Sqlite {
        pool: pool.clone(),
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    });
    (store, pool)
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

async fn row_count(pool: &sqlx::SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM arr_compat_ids")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ids_are_allocated_once_in_order_and_kept() {
    let (store, pool) = store().await;
    let first = store
        .arr_ids(ArrIdKind::Title, &ids(&["quiet", "lantern", "quiet"]))
        .await
        .unwrap();
    assert_eq!(first.len(), 2);
    assert!(first["quiet"] < first["lantern"]);
    assert_eq!(row_count(&pool).await, 2);

    // A second read of the same records writes nothing and returns the same ids.
    let again = store
        .arr_ids(ArrIdKind::Title, &ids(&["lantern", "quiet"]))
        .await
        .unwrap();
    assert_eq!(again, first);
    assert_eq!(row_count(&pool).await, 2);

    // A store over the same database resolves the same ids both ways.
    let reopened = ArrCompatStore::new(store.datastore.clone());
    assert_eq!(
        reopened
            .arr_ids(ArrIdKind::Title, &ids(&["quiet"]))
            .await
            .unwrap()["quiet"],
        first["quiet"]
    );
    assert_eq!(
        reopened
            .scryer_id(ArrIdKind::Title, first["lantern"])
            .await
            .unwrap()
            .as_deref(),
        Some("lantern")
    );
}

#[tokio::test]
async fn kinds_never_share_an_id_and_lookups_check_the_kind() {
    let (store, _pool) = store().await;
    let title = store
        .arr_ids(ArrIdKind::Title, &ids(&["same"]))
        .await
        .unwrap()["same"];
    let file = store
        .arr_ids(ArrIdKind::MediaFile, &ids(&["same"]))
        .await
        .unwrap()["same"];
    let episode = store
        .arr_ids(ArrIdKind::Episode, &ids(&["same"]))
        .await
        .unwrap()["same"];
    assert!(title != file && file != episode && title != episode);
    assert_eq!(
        store.scryer_id(ArrIdKind::MediaFile, title).await.unwrap(),
        None
    );
    assert_eq!(
        store
            .scryer_id(ArrIdKind::MediaFile, file)
            .await
            .unwrap()
            .as_deref(),
        Some("same")
    );
    assert_eq!(
        store.scryer_id(ArrIdKind::Title, 999_999).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn an_id_is_never_reissued_after_its_row_is_gone() {
    let (store, pool) = store().await;
    let old = store
        .arr_ids(ArrIdKind::Title, &ids(&["harbour"]))
        .await
        .unwrap()["harbour"];
    sqlx::query("DELETE FROM arr_compat_ids")
        .execute(&pool)
        .await
        .unwrap();
    let new = store
        .arr_ids(ArrIdKind::Title, &ids(&["paper"]))
        .await
        .unwrap()["paper"];
    assert!(new > old);
}

#[tokio::test]
async fn lists_longer_than_one_statement_are_split() {
    let (store, pool) = store().await;
    let names: Vec<String> = (0..7).map(|n| format!("title-{n}")).collect();
    let _lowered = crate::media::id_list_statements::lower_max_binds_for_tests(3);
    let allocated = store.arr_ids(ArrIdKind::Title, &names).await.unwrap();
    assert_eq!(allocated.len(), 7);
    assert_eq!(row_count(&pool).await, 7);
    let again = store.arr_ids(ArrIdKind::Title, &names).await.unwrap();
    assert_eq!(again, allocated);
    let distinct: HashSet<i64> = allocated.values().copied().collect();
    assert_eq!(distinct.len(), 7);
}

#[tokio::test]
async fn a_command_naming_the_most_ids_is_stored_and_read_back_in_order() {
    let (store, _pool) = store().await;
    let run_ids: Vec<String> = (0..scryer_application::arr_compat::ARR_COMMAND_MAX_IDS)
        .rev()
        .map(|n| format!("{n:08x}-0000-4000-8000-{n:012x}"))
        .collect();
    let first = store.create_command("user-a", &run_ids).await.unwrap();
    let record = store.command(first).await.unwrap().expect("stored command");
    assert_eq!(record.actor_user_id, "user-a");
    assert_eq!(record.run_ids, run_ids);

    // The same runs posted again make a new command, never a conflict.
    let second = store.create_command("user-b", &run_ids).await.unwrap();
    assert_ne!(second, first);
    assert_eq!(
        store.command(second).await.unwrap().unwrap().actor_user_id,
        "user-b"
    );
    assert_eq!(store.command(second + 1).await.unwrap(), None);
}

mod history {
    use scryer_application::HousekeepingRepository;
    use scryer_application::arr_compat::{
        ArrHistoryEpisode, ArrHistoryEvent, ArrHistoryFilter, ArrHistoryQuery,
    };

    use super::*;
    use crate::media::arr_compat_history::{HistoryDialect, history_statements};

    fn query(events: &[ArrHistoryEvent], filter: ArrHistoryFilter) -> ArrHistoryQuery {
        ArrHistoryQuery {
            events: events.to_vec(),
            filter,
            library_ids: ids(&["lib-a", "lib-b"]),
            facets: ids(&["series", "anime"]),
            offset: 20,
            limit: 10,
        }
    }

    async fn plan(pool: &sqlx::SqlitePool, sql: &str, args: Vec<SqlArg>) -> Vec<String> {
        let datastore = StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        };
        SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await
        .unwrap()
        .iter()
        .map(|row| row.text("detail").unwrap())
        .collect()
    }

    /// Every statement of one shape, each line of their plans.
    async fn plans(pool: &sqlx::SqlitePool, query: &ArrHistoryQuery) -> Vec<String> {
        let statements = history_statements(query, HistoryDialect::Sqlite);
        let (page, page_args) = statements.page;
        let mut lines = plan(pool, &page, page_args).await;
        if let Some((total, total_args)) = statements.total {
            lines.extend(plan(pool, &total, total_args).await);
        }
        lines
    }

    fn assert_uses(lines: &[String], expected: &[&str]) {
        for index in expected {
            assert!(
                lines.iter().any(|line| line.contains(index)),
                "{index} must serve the read: {lines:#?}"
            );
        }
        for table in [
            "s",
            "a",
            "l",
            "s2",
            "t",
            "d",
            "d2",
            "mf",
            "download_submissions",
            "download_import_artifacts",
            "titles",
            "downloads",
        ] {
            assert!(
                !lines.iter().any(|line| line == &format!("SCAN {table}")),
                "{table} must not be scanned without an index: {lines:#?}"
            );
        }
    }

    #[tokio::test]
    async fn every_history_shape_is_served_by_an_index() {
        let (_store, pool) = store().await;
        let all = ArrHistoryEvent::ALL;
        let by_download = ArrHistoryFilter {
            download_id: Some("job-1".into()),
            ..Default::default()
        };
        // A filtered read keeps its exact count.
        let filtered =
            history_statements(&query(&all, by_download.clone()), HistoryDialect::Sqlite);
        assert!(filtered.total.is_some());
        assert_eq!(filtered.fetch, 10);
        let lines = plans(&pool, &query(&all, by_download)).await;
        println!("downloadId: {lines:#?}");
        assert_uses(
            &lines,
            &[
                "idx_download_submissions_client_item_id",
                "idx_download_import_artifacts_canonical_download",
            ],
        );

        let by_episode = ArrHistoryFilter {
            episode: Some(ArrHistoryEpisode {
                episode_id: "ep-1".into(),
                title_id: "series-1".into(),
            }),
            ..Default::default()
        };
        let lines = plans(&pool, &query(&all, by_episode.clone())).await;
        println!("episode: {lines:#?}");
        assert_uses(
            &lines,
            &[
                "idx_download_submissions_episode_submitted_at",
                "idx_download_submission_episode_links_episode_download",
                "idx_download_import_artifacts_episode",
            ],
        );
        // One episode's own grabs and failures are sought by the episode,
        // not through every grab of its series.
        for event in [ArrHistoryEvent::Grabbed, ArrHistoryEvent::DownloadFailed] {
            let lines = plans(&pool, &query(&[event], by_episode.clone())).await;
            assert_uses(&lines, &["idx_download_submissions_episode_submitted_at"]);
            assert!(
                !lines
                    .iter()
                    .any(|line| line.contains("idx_download_submissions_title_request_signature")),
                "{event:?} by episode must not seek the series: {lines:#?}"
            );
        }

        let by_movie = ArrHistoryFilter {
            title_ids: Some(ids(&["movie-1", "movie-2"])),
            ..Default::default()
        };
        let lines = plans(&pool, &query(&all, by_movie)).await;
        println!("movies: {lines:#?}");
        assert_uses(
            &lines,
            &[
                "idx_download_submissions_title_request_signature",
                "idx_download_import_artifacts_title",
            ],
        );

        for (event, index) in [
            (
                ArrHistoryEvent::Grabbed,
                "idx_download_submissions_submitted_at",
            ),
            (
                ArrHistoryEvent::DownloadFailed,
                "idx_download_submissions_tracked_state_at",
            ),
            (
                ArrHistoryEvent::DownloadFolderImported,
                "idx_download_import_artifacts_retention",
            ),
        ] {
            let unfiltered = query(&[event], ArrHistoryFilter::default());
            let lines = plans(&pool, &unfiltered).await;
            println!("unfiltered {event:?}: {lines:#?}");
            // The page walks the date index newest first and stops one row
            // past the page; nothing counts the event's rows.
            let statements = history_statements(&unfiltered, HistoryDialect::Sqlite);
            assert!(statements.total.is_none(), "{event:?} must not be counted");
            assert_eq!(statements.fetch, unfiltered.limit + 1);
            let (page, args) = statements.page;
            assert!(!page.contains("COUNT("), "{page}");
            let page_lines = plan(&pool, &page, args).await;
            assert_uses(&page_lines, &[index]);
            // Walked in date order: no sort of the whole branch, only of
            // ties on the date.
            assert!(
                !page_lines
                    .iter()
                    .any(|line| line == "USE TEMP B-TREE FOR ORDER BY"),
                "{event:?} must walk {index} newest first: {page_lines:#?}"
            );
        }
    }

    async fn exec(pool: &sqlx::SqlitePool, sql: &str) {
        sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
            .execute(pool)
            .await
            .unwrap();
    }

    /// History ids go once the grab or import they name is gone; every other
    /// id stays, and a pass with nothing to prune takes no write.
    #[tokio::test]
    async fn history_ids_are_pruned_with_their_sources() {
        let (store, pool) = store().await;
        for id in ["kept-grab", "gone-grab"] {
            exec(
                &pool,
                &format!(
                    "INSERT INTO downloads (id, origin, created_at)
                     VALUES ('{id}', 'scryer_submission', '2024-01-01T00:00:00Z')"
                ),
            )
            .await;
        }
        exec(
            &pool,
            "INSERT INTO download_submissions
                 (id, title_id, facet, download_client_type, download_client_item_id)
             VALUES ('kept-grab', '', '', 'sabnzbd', 'job-kept')",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO download_import_artifacts
                 (id, source_system, source_ref, normalized_file_name, media_kind, result,
                  created_at)
             VALUES ('kept-import', 'sabnzbd', 'job-1', 'file.mkv', 'episode', 'imported',
                     '2024-01-01T00:00:00Z')",
        )
        .await;
        store
            .arr_ids(ArrIdKind::HistoryGrab, &ids(&["kept-grab", "gone-grab"]))
            .await
            .unwrap();
        store
            .arr_ids(ArrIdKind::HistoryFailed, &ids(&["kept-grab", "gone-grab"]))
            .await
            .unwrap();
        store
            .arr_ids(
                ArrIdKind::HistoryImport,
                &ids(&["kept-import", "gone-import"]),
            )
            .await
            .unwrap();
        // Other kinds are kept forever, whatever they name.
        store
            .arr_ids(ArrIdKind::Title, &ids(&["gone-grab", "gone-import"]))
            .await
            .unwrap();

        let datastore = store.datastore.clone();
        let housekeeping =
            crate::media::libraries::state_store::HousekeepingStore::new(datastore.clone());
        housekeeping
            .delete_stale_workflow_operations(7, 30)
            .await
            .unwrap();
        let left: Vec<(String, String)> =
            sqlx::query_as("SELECT kind, scryer_id FROM arr_compat_ids ORDER BY kind, scryer_id")
                .fetch_all(&pool)
                .await
                .unwrap();
        let expected: Vec<(String, String)> = [
            ("history_failed", "kept-grab"),
            ("history_grab", "kept-grab"),
            ("history_import", "kept-import"),
            ("title", "gone-grab"),
            ("title", "gone-import"),
        ]
        .map(|(kind, id)| (kind.to_owned(), id.to_owned()))
        .to_vec();
        assert_eq!(left, expected);

        // With nothing orphaned the pass only reads: it finishes while the
        // single writer is held, which any write would wait on.
        let StoreDatastore::Sqlite { writer_gate, .. } = &datastore else {
            unreachable!("the fixture is SQLite");
        };
        let held = writer_gate.clone().lock_owned().await;
        tokio::time::timeout(
            std::time::Duration::from_secs(120),
            housekeeping.delete_stale_workflow_operations(7, 30),
        )
        .await
        .expect("a pass with nothing to prune must not wait for the writer")
        .unwrap();
        drop(held);
        let again: Vec<(String, String)> =
            sqlx::query_as("SELECT kind, scryer_id FROM arr_compat_ids ORDER BY kind, scryer_id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(again, expected);
    }

    #[tokio::test]
    async fn the_history_id_prune_probe_seeks_the_kind() {
        let (_store, pool) = store().await;
        for predicate in [
            crate::media::arr_compat_store::ORPHANED_SUBMISSION_HISTORY_ID_PREDICATE,
            crate::media::arr_compat_store::ORPHANED_IMPORT_HISTORY_ID_PREDICATE,
        ] {
            let lines = plan(
                &pool,
                &format!("SELECT 1 AS present FROM arr_compat_ids WHERE {predicate} LIMIT 1"),
                Vec::new(),
            )
            .await;
            println!("probe: {lines:#?}");
            assert!(
                lines
                    .iter()
                    .any(|line| line.starts_with("SEARCH arr_compat_ids USING")
                        && line.contains("sqlite_autoindex_arr_compat_ids_1 (kind=?)")),
                "the probe must seek the unique key by kind: {lines:#?}"
            );
        }
    }
}

mod queue_ids {
    use super::*;

    /// The walk visits one kind's records in key order, page by page, and the
    /// delete drops only the named records of that kind.
    #[tokio::test]
    async fn queue_ids_are_walked_in_pages_and_dropped_by_kind() {
        let (store, pool) = store().await;
        let keys = ids(&["c:3", "a:1", "b:2", "d:4", "e:5"]);
        store.arr_ids(ArrIdKind::Queue, &keys).await.unwrap();
        // Another kind naming the same records is never walked or dropped.
        store.arr_ids(ArrIdKind::Title, &keys).await.unwrap();

        let mut walked = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = store
                .arr_id_records_after(ArrIdKind::Queue, after.as_deref(), 2)
                .await
                .unwrap();
            let last = page.len() < 2;
            after = page.last().cloned();
            walked.extend(page);
            if last {
                break;
            }
        }
        assert_eq!(walked, ids(&["a:1", "b:2", "c:3", "d:4", "e:5"]));

        assert_eq!(
            store.delete_arr_ids(ArrIdKind::Queue, &[]).await.unwrap(),
            0
        );
        let deleted = store
            .delete_arr_ids(ArrIdKind::Queue, &ids(&["b:2", "d:4", "never-allocated"]))
            .await
            .unwrap();
        assert_eq!(deleted, 2);
        assert_eq!(
            store
                .arr_id_records_after(ArrIdKind::Queue, None, 100)
                .await
                .unwrap(),
            ids(&["a:1", "c:3", "e:5"])
        );
        assert_eq!(row_count(&pool).await, 8);
    }

    #[tokio::test]
    async fn a_delete_longer_than_one_statement_is_split() {
        let (store, pool) = store().await;
        let keys: Vec<String> = (0..1_200).map(|n| format!("job:{n:05}")).collect();
        store.arr_ids(ArrIdKind::Queue, &keys).await.unwrap();
        let deleted = store
            .delete_arr_ids(ArrIdKind::Queue, &keys[..1_100])
            .await
            .unwrap();
        assert_eq!(deleted, 1_100);
        assert_eq!(row_count(&pool).await, 100);
    }

    #[tokio::test]
    async fn the_queue_id_walk_seeks_the_unique_key() {
        let (_store, pool) = store().await;
        let datastore = StoreDatastore::Sqlite {
            pool: pool.clone(),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        };
        for (sql, args) in [
            (
                ARR_ID_RECORDS_FIRST_SQL,
                vec![SqlArg::Text("queue".into()), SqlArg::I64(1_000)],
            ),
            (
                ARR_ID_RECORDS_AFTER_SQL,
                vec![
                    SqlArg::Text("queue".into()),
                    SqlArg::Text("job:1".into()),
                    SqlArg::I64(1_000),
                ],
            ),
        ] {
            let lines: Vec<String> = SqlRuntime::fetch_all(
                datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {sql}"),
                &args,
            )
            .await
            .unwrap()
            .iter()
            .map(|row| row.text("detail").unwrap())
            .collect();
            assert!(
                lines
                    .iter()
                    .any(|line| line.starts_with("SEARCH arr_compat_ids USING")
                        && line.contains("sqlite_autoindex_arr_compat_ids_1 (kind=?")),
                "the walk must seek the unique key by kind: {lines:#?}"
            );
            assert!(
                !lines.iter().any(|line| line.contains("TEMP B-TREE")),
                "the walk must read in key order: {lines:#?}"
            );
        }
    }
}

/// A run's stored status is decoded here, and one Scryer never writes is
/// refused rather than the run quietly dropped.
#[tokio::test]
async fn command_runs_carry_a_decoded_status_and_refuse_an_unknown_one() {
    let (store, pool) = store().await;
    for (id, status) in [("run-done", "completed"), ("run-paused", "paused")] {
        sqlx::query(
            "INSERT INTO workflow_operations (id, operation_type, status, created_at, updated_at)
             VALUES (?, 'synthetic', ?, '2024-01-01T00:00:00Z', '2024-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(status)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut runs = store
        .command_runs(&ids(&["run-done", "run-paused"]))
        .await
        .unwrap();
    runs.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(
        runs.iter().map(|run| run.status).collect::<Vec<_>>(),
        vec![JobRunStatus::Completed, JobRunStatus::Paused]
    );

    sqlx::query(
        "INSERT INTO workflow_operations (id, operation_type, status, created_at, updated_at)
         VALUES ('run-odd', 'synthetic', 'synthetic-status', '2024-01-01T00:00:00Z',
                 '2024-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(matches!(
        store.command_runs(&ids(&["run-odd"])).await,
        Err(AppError::Repository(_))
    ));
}
