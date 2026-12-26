//! Store-level tests for the US7 merge engine, against a real sqlite database
//! with the full migration set replayed — so the cascades and the partial
//! unique indexes are exercised as they will behave in production, not against
//! a mock.

use super::*;

use scryer_application::location::merge::engine::plan_merge;
use scryer_application::location::merge::map::MergeBlockReason;
use scryer_application::location::merge::roles::RoleChangeReason;
use scryer_infrastructure_sql::domain_event_payload::encode_domain_event_payload;
use sqlx::sqlite::SqlitePoolOptions;

mod bridge_cache;
mod fuzzy_queue;

const SOURCE: &str = "title-source";
const DESTINATION: &str = "title-destination";

async fn test_store() -> (TitleMergeStore, StoreDatastore) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    let datastore = StoreDatastore::Sqlite {
        pool,
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    };
    (TitleMergeStore::new(datastore.clone()), datastore)
}

async fn run(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "merge_test_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

async fn scalar(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) -> i64 {
    SqlRuntime::fetch_optional(datastore.read_exec(), sql, &args)
        .await
        .expect("the count query should run")
        .expect("a count row")
        .i64("row_count")
        .expect("a count column")
}

async fn text(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) -> Option<String> {
    SqlRuntime::fetch_optional(datastore.read_exec(), sql, &args)
        .await
        .expect("the query should run")
        .map(|row| row.text("value").expect("a value column"))
}

async fn insert_title(datastore: &StoreDatastore, id: &str, library_id: &str, tags: &[&str]) {
    insert_title_with_facet(datastore, id, library_id, tags, "series").await;
}

async fn insert_title_with_facet(
    datastore: &StoreDatastore,
    id: &str,
    library_id: &str,
    tags: &[&str],
    facet: &str,
) {
    let tags = serde_json::to_string(&tags.iter().map(|t| t.to_string()).collect::<Vec<_>>())
        .expect("tags encode");
    run(
        datastore,
        // `root_folder_id` is non-null by trigger since migration 0136.
        "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                             external_ids, created_at, library_id, root_folder_id)
         VALUES ({}, {}, {}, {}, 1, 'active', {}, '[]', '2026-01-01T00:00:00Z', {}, {})",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(format!("Title {id}")),
            SqlArg::Text(id.to_string()),
            SqlArg::Text(facet.to_string()),
            SqlArg::Text(tags),
            SqlArg::Text(library_id.to_string()),
            SqlArg::Text(format!("root-{library_id}")),
        ],
    )
    .await;
}

async fn insert_collection(datastore: &StoreDatastore, id: &str, title_id: &str, season: &str) {
    run(
        datastore,
        "INSERT INTO collections (id, title_id, collection_type, collection_index, created_at)
         VALUES ({}, {}, 'season', {}, '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(season.to_string()),
        ],
    )
    .await;
}

async fn insert_episode(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    collection_id: Option<&str>,
    season: &str,
    number: &str,
) {
    run(
        datastore,
        "INSERT INTO episodes (id, title_id, collection_id, episode_type, episode_number,
                               season_number, created_at)
         VALUES ({}, {}, {}, 'standard', {}, {}, '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::OptText(collection_id.map(str::to_string)),
            SqlArg::Text(number.to_string()),
            SqlArg::Text(season.to_string()),
        ],
    )
    .await;
}

async fn insert_media_file(datastore: &StoreDatastore, id: &str, title_id: &str, path: &str) {
    run(
        datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, role,
                                  created_at)
         VALUES ({}, {}, {}, 100, 'complete', 'primary', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(path.to_string()),
        ],
    )
    .await;
}

async fn insert_file_episode(
    datastore: &StoreDatastore,
    file_id: &str,
    episode_id: &str,
    role: MergedMediaRole,
) {
    run(
        datastore,
        "INSERT INTO file_episode_map (file_id, episode_id, role, is_filler)
         VALUES ({}, {}, {}, 0)",
        vec![
            SqlArg::Text(file_id.to_string()),
            SqlArg::Text(episode_id.to_string()),
            SqlArg::Text(role.as_str().to_string()),
        ],
    )
    .await;
}

async fn insert_wanted_item(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    episode_id: &str,
    status: &str,
) {
    run(
        datastore,
        "INSERT INTO wanted_items (id, title_id, episode_id, media_type, status, created_at,
                                   updated_at)
         VALUES ({}, {}, {}, 'episode', {}, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(episode_id.to_string()),
            SqlArg::Text(status.to_string()),
        ],
    )
    .await;
}

async fn insert_external_id(datastore: &StoreDatastore, id: &str, title_id: &str, library: &str) {
    run(
        datastore,
        "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at, facet,
                                         library_id)
         VALUES ({}, {}, 'tvdb', '12345', '2026-01-01T00:00:00Z', 'series', {})",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(library.to_string()),
        ],
    )
    .await;
}

async fn insert_history_event(datastore: &StoreDatastore, id: &str, title_id: &str) {
    run(
        datastore,
        "INSERT INTO history_events (id, event_type, title_id, message, occurred_at, created_at)
         VALUES ({}, 'grabbed', {}, 'grabbed a release', '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
        ],
    )
    .await;
}

async fn insert_release_grabbed_event(
    datastore: &StoreDatastore,
    event_id: &str,
    title_id: &str,
    episode_ids: &[&str],
) {
    let payload = serde_json::json!({
        "type": "release_grabbed",
        "data": {
            "title": {
                "title_name": "Title",
                "facet": "series",
                "external_ids": [],
                "poster_url": null,
                "year": null
            },
            "source_title": "Some.Release.S01E01",
            "source_hint": null,
            "source_provider": null,
            "download_id": "download-1",
            "episode_ids": episode_ids,
        }
    });
    let encoded = encode_domain_event_payload(&payload).expect("the payload should encode");
    run(
        datastore,
        "INSERT INTO domain_events (event_id, occurred_at, actor_kind, actor_display_name,
                                    title_id, schema_version, stream_kind, stream_id, event_type,
                                    payload_json)
         VALUES ({}, '2026-01-01T00:00:00Z', 'system', 'System', {}, 1, 'title', {},
                 'release_grabbed', {})",
        vec![
            SqlArg::Text(event_id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::OptBytes(Some(encoded)),
        ],
    )
    .await;
}

/// The episode ids inside a decoded payload, for the tests that assert on the
/// remap.
fn payload_episode_ids(payload: &Value) -> Vec<String> {
    payload
        .get("data")
        .and_then(|data| data.get("episode_ids"))
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// A two-season series on both sides: seasons 1–2, one episode each, one file
/// per episode on each side.
async fn seed_two_season_series(datastore: &StoreDatastore) {
    insert_title(datastore, SOURCE, "library-a", &["rewatch"]).await;
    insert_title(datastore, DESTINATION, "library-b", &["4k"]).await;

    for (title, prefix) in [(SOURCE, "s"), (DESTINATION, "d")] {
        for season in ["1", "2"] {
            insert_collection(datastore, &format!("{prefix}-c{season}"), title, season).await;
            insert_episode(
                datastore,
                &format!("{prefix}-e{season}"),
                title,
                Some(&format!("{prefix}-c{season}")),
                season,
                "1",
            )
            .await;
            insert_media_file(
                datastore,
                &format!("{prefix}-f{season}"),
                title,
                &format!("/{prefix}/S{season}E01.mkv"),
            )
            .await;
            insert_file_episode(
                datastore,
                &format!("{prefix}-f{season}"),
                &format!("{prefix}-e{season}"),
                MergedMediaRole::Primary,
            )
            .await;
        }
    }
}

async fn plan_for(
    store: &TitleMergeStore,
) -> scryer_application::location::merge::engine::MergePlan {
    let snapshot = store
        .load_merge_snapshot(SOURCE, DESTINATION, None)
        .await
        .expect("the read phase should succeed");
    plan_merge(&snapshot)
}

async fn rows_referencing_source(datastore: &StoreDatastore, table: &str, column: &str) -> i64 {
    scalar(
        datastore,
        &format!("SELECT COUNT(*) AS row_count FROM {table} WHERE {column} = {{}}"),
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await
}

#[tokio::test]
async fn location_changes_transfer_lifecycle_claims_atomically_and_preserve_lease_history() {
    use scryer_application::TitleRepository;
    for merge in [false, true] {
        let (store, datastore) = test_store().await;
        insert_title(&datastore, SOURCE, "library-a", &[]).await;
        insert_title(&datastore, DESTINATION, "library-b", &[]).await;
        run(&datastore,
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ('library-b', 'series', 'B', 'b', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            vec![]).await;
        for state in ["dormant", "active", "expired", "released"] {
            run(
                &datastore,
                "INSERT INTO lifecycle_claims (id, title_id, library_id, producer, producer_ref,
                    kind, state, duration_days, starts_at, expires_at, created_by)
                 VALUES ({}, {}, 'library-a', 'request', {}, 'retain_until', {}, 30,
                    '2026-01-01T00:00:00Z', '2026-01-31T00:00:00Z', 'requester')",
                vec![
                    SqlArg::Text(state.into()),
                    SqlArg::Text(SOURCE.into()),
                    SqlArg::Text(format!("request-{state}")),
                    SqlArg::Text(state.into()),
                ],
            )
            .await;
        }
        run(
            &datastore,
            "CREATE TRIGGER fail_claim_move BEFORE UPDATE ON lifecycle_claims
             BEGIN SELECT RAISE(ABORT, 'injected claim write failure'); END",
            vec![],
        )
        .await;
        let titles = crate::media::titles::store::TitleStore::new(datastore.clone());
        let plan = plan_for(&store).await;
        if merge {
            store
                .execute_title_merge(&plan)
                .await
                .expect_err("claim failure rolls back merge");
        } else {
            titles
                .transfer_to_library(SOURCE, "library-b", "root-library-b", None, &[])
                .await
                .expect_err("claim failure rolls back transfer");
        }
        assert_eq!(
            text(
                &datastore,
                "SELECT library_id AS value FROM titles WHERE id = {}",
                vec![SqlArg::Text(SOURCE.into())]
            )
            .await
            .as_deref(),
            Some("library-a")
        );
        assert_eq!(scalar(&datastore,
            "SELECT COUNT(*) AS row_count FROM lifecycle_claims WHERE title_id = {} AND library_id = 'library-a'",
            vec![SqlArg::Text(SOURCE.into())]).await, 4);
        run(&datastore, "DROP TRIGGER fail_claim_move", vec![]).await;
        if merge {
            store.execute_title_merge(&plan).await.unwrap();
        } else {
            titles
                .transfer_to_library(SOURCE, "library-b", "root-library-b", None, &[])
                .await
                .unwrap();
            titles
                .transfer_to_library(SOURCE, "library-b", "root-library-b", None, &[])
                .await
                .unwrap();
        }
        let survivor = if merge { DESTINATION } else { SOURCE };
        let rows = SqlRuntime::fetch_all(
            datastore.read_exec(),
            "SELECT id, state, producer_ref, duration_days, expires_at, created_by
               FROM lifecycle_claims WHERE title_id = {} AND library_id = 'library-b' ORDER BY id",
            &[SqlArg::Text(survivor.into())],
        )
        .await
        .unwrap();
        assert_eq!(rows.len(), 4);
        for row in rows {
            let state = row.text("id").unwrap();
            assert_eq!(row.text("state").unwrap(), state);
            assert_eq!(
                row.text("producer_ref").unwrap(),
                format!("request-{state}")
            );
            assert_eq!(row.i64("duration_days").unwrap(), 30);
            assert_eq!(row.text("expires_at").unwrap(), "2026-01-31T00:00:00Z");
            assert_eq!(row.text("created_by").unwrap(), "requester");
        }
    }
}

#[tokio::test]
async fn a_two_season_series_carries_its_files_and_history_and_nothing_else() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_external_id(&datastore, "xid-source", SOURCE, "library-a").await;
    insert_external_id(&datastore, "xid-destination", DESTINATION, "library-b").await;
    insert_release_grabbed_event(&datastore, "event-1", SOURCE, &["s-e1", "s-e2"]).await;
    insert_history_event(&datastore, "history-1", SOURCE).await;
    // A row the old per-table disposition list unioned. It retires with the
    // title now.
    insert_wanted_item(&datastore, "wanted-1", SOURCE, "s-e1", "wanted").await;
    run(
        &datastore,
        "INSERT INTO lifecycle_rule_sets (id, name) VALUES ('rule-1', 'Rule')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_candidates (id, rule_set_id, revision_number, source_content_hash,
                                            title_id, library_id, facet, subject_id)
         VALUES ('candidate-1', 'rule-1', 1, 'hash', {}, 'library-a', 'series', {})",
        vec![
            SqlArg::Text(SOURCE.to_string()),
            SqlArg::Text(SOURCE.to_string()),
        ],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_action_runs (id, candidate_id, rule_set_id, revision_number, title_id,
                                           action_kind, match_generation, idempotency_key, attempt, status,
                                           started_at)
         VALUES ('action-run-1', 'candidate-1', 'rule-1', 1, {}, 'delete', 1, 'action-run-key', 1,
                 'succeeded', '2026-01-01T00:00:00Z')",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_action_steps (candidate_id, match_generation, revision_number, step_id,
                                                rule_set_id, title_id, subject_kind, subject_id,
                                                sequence_content_hash, step_kind, state, created_at, updated_at)
         VALUES ('candidate-1', 1, 1, 'step-1', 'rule-1', {}, 'title', {}, 'sequence-hash', 'delete',
                 'succeeded', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(SOURCE.to_string()),
            SqlArg::Text(SOURCE.to_string()),
        ],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_action_step_attempts (id, candidate_id, match_generation, revision_number,
                                                        step_id, attempt, state, started_at, created_at, updated_at)
         VALUES ('step-attempt-1', 'candidate-1', 1, 1, 'step-1', 1, 'succeeded',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_action_job_receipts (candidate_id, match_generation, revision_number, step_id,
                                                       dispatch_attempt, schema_version, logical_request_key,
                                                       request_hash, state, created_at, updated_at)
         VALUES ('candidate-1', 1, 1, 'step-1', 1, 1, 'request-1', 'hash-1', 'completed',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_sequence_terminal_memberships
             (id, candidate_id, rule_set_id, revision_number, source_content_hash, title_id, subject_kind,
              subject_id, match_generation, sequence_content_hash, outcome, created_at)
         VALUES ('terminal-membership-1', 'candidate-1', 'rule-1', 1, 'hash', {}, 'title', {}, 1,
                 'sequence-hash', 'succeeded', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(SOURCE.to_string()),
            SqlArg::Text(SOURCE.to_string()),
        ],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_rule_exclusions (id, title_id, reason)
         VALUES ('exclusion-1', {}, 'merged source')",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO media_server_connections (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ('connection-1', 'jellyfin', 'Server', 'http://server.invalid',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO media_server_user_media_signals (id, connection_id, provider, external_user_id,
                                                       provider_item_id, kind, scryer_title_id)
         VALUES ('signal-1', 'connection-1', 'jellyfin', 'user-1', 'item-1', 'episode', {})",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;

    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    // FR-071: the read phase reads the surviving title's name along with the
    // rest of its row, so the preview can name it instead of quoting its id.
    assert_eq!(
        plan.summary.destination_title_name.as_deref(),
        Some("Title title-destination")
    );
    assert_eq!(plan.summary.media_files_repointed, 2);
    // One `history_events` row plus one `domain_events` row.
    assert_eq!(plan.summary.history_rows_carried, 2);
    // The wanted item and source external id, the six rows of action evidence
    // (including the candidate), and the two non-FK records.
    assert_eq!(plan.summary.source_records_dropped, 10);
    let map = plan.require_identity_map().expect("a complete map");
    assert_eq!(map.episode("s-e1"), Some("d-e1"));
    assert_eq!(map.episode("s-e2"), Some("d-e2"));
    assert_eq!(map.collection("s-c1"), Some("d-c1"));

    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge transaction should commit");
    assert_eq!(outcome.rows_affected.get("files:media_files"), Some(&2));
    assert_eq!(
        outcome.rows_affected.get("history:history_events"),
        Some(&1)
    );
    assert_eq!(outcome.rows_affected.get("retire:titles"), Some(&1));
    for table in [
        "lifecycle_action_step_attempts",
        "lifecycle_action_job_receipts",
        "lifecycle_action_steps",
        "lifecycle_sequence_terminal_memberships",
        "lifecycle_action_runs",
        "lifecycle_candidates",
    ] {
        assert_eq!(
            outcome.rows_affected.get(&format!("retire:{table}")),
            Some(&1),
            "{table} should be explicitly accounted before its parent cascade"
        );
    }

    // The source title is gone, and its files came with it.
    assert_eq!(rows_referencing_source(&datastore, "titles", "id").await, 0);
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM media_files WHERE title_id = {}",
            vec![SqlArg::Text(DESTINATION.to_string())],
        )
        .await,
        4
    );
    // Every incoming file is now mapped onto a destination episode.
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM file_episode_map
              WHERE file_id IN ('s-f1', 's-f2') AND episode_id IN ('d-e1', 'd-e2')",
            vec![],
        )
        .await,
        2
    );
    // Nothing points at the retired title in any of the tables the merge is
    // responsible for.
    for (table, column) in [
        ("history_events", "title_id"),
        ("domain_events", "title_id"),
        ("media_files", "title_id"),
        ("wanted_items", "title_id"),
        ("lifecycle_candidates", "title_id"),
        ("lifecycle_action_runs", "title_id"),
        ("lifecycle_rule_exclusions", "title_id"),
        ("media_server_user_media_signals", "scryer_title_id"),
    ] {
        assert_eq!(
            rows_referencing_source(&datastore, table, column).await,
            0,
            "{table}.{column} still references the retired title"
        );
    }
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM file_episode_map
              WHERE episode_id IN ('s-e1', 's-e2')",
            vec![],
        )
        .await,
        0
    );

    // FR-063: the destination keeps its own tags. Nothing unions.
    let tags = text(
        &datastore,
        "SELECT tags AS value FROM titles WHERE id = {}",
        vec![SqlArg::Text(DESTINATION.to_string())],
    )
    .await
    .expect("the destination title survives");
    assert_eq!(tags, r#"["4k"]"#);
}

#[tokio::test]
async fn a_movie_file_lands_as_additional_beside_a_destination_primary() {
    let (store, datastore) = test_store().await;
    insert_title_with_facet(&datastore, SOURCE, "library-a", &[], "movie").await;
    insert_title_with_facet(&datastore, DESTINATION, "library-b", &[], "movie").await;
    insert_media_file(&datastore, "s-movie", SOURCE, "/s/Film.mkv").await;
    insert_media_file(&datastore, "d-movie", DESTINATION, "/d/Film.mkv").await;

    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    assert_eq!(plan.summary.role_demotions, 1);
    assert_eq!(plan.summary.role_changes.len(), 1);
    assert_eq!(plan.summary.role_changes[0].file_id, "s-movie");
    assert_eq!(
        plan.summary.role_changes[0].reason,
        RoleChangeReason::DestinationPrimaryRetained
    );

    store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert_eq!(
        text(
            &datastore,
            "SELECT role AS value FROM media_files WHERE id = 's-movie'",
            vec![],
        )
        .await
        .as_deref(),
        Some("additional")
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT role AS value FROM media_files WHERE id = 'd-movie'",
            vec![],
        )
        .await
        .as_deref(),
        Some("primary")
    );
}

#[tokio::test]
async fn a_movie_file_stays_primary_when_the_destination_has_no_file() {
    let (store, datastore) = test_store().await;
    insert_title_with_facet(&datastore, SOURCE, "library-a", &[], "movie").await;
    insert_title_with_facet(&datastore, DESTINATION, "library-b", &[], "movie").await;
    insert_media_file(&datastore, "s-movie", SOURCE, "/s/Film.mkv").await;

    let plan = plan_for(&store).await;
    assert!(plan.summary.role_changes.is_empty());
    store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert_eq!(
        text(
            &datastore,
            "SELECT role AS value FROM media_files WHERE id = 's-movie'",
            vec![],
        )
        .await
        .as_deref(),
        Some("primary")
    );
    assert_eq!(
        text(
            &datastore,
            "SELECT title_id AS value FROM media_files WHERE id = 's-movie'",
            vec![],
        )
        .await
        .as_deref(),
        Some(DESTINATION)
    );
}

async fn insert_library(datastore: &StoreDatastore, id: &str) {
    run(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ({}, 'movie', {}, {}, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(format!("Library {id}")),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await;
}

async fn add_library_profile(
    datastore: &StoreDatastore,
    library_id: &str,
    profile_slot: &scryer_domain::ProfileSlot,
) {
    use scryer_application::QualityProfileSlotRepository;
    super::super::profile_slot_store::QualityProfileSlotStore::new(datastore.clone())
        .upsert_library_profile_slot(&scryer_application::LibraryProfileSlot {
            library_id: library_id.to_string(),
            profile_slot: profile_slot.clone(),
            quality_profile_id: "profile-uhd".to_string(),
            position: 1,
            placement: scryer_application::ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("add the quality profile");
}

#[tokio::test]
async fn a_file_kept_for_a_quality_profile_the_destination_lacks_blocks_the_merge() {
    let (store, datastore) = test_store().await;
    let added = scryer_domain::ProfileSlot::new_added();
    insert_library(&datastore, "library-a").await;
    insert_library(&datastore, "library-b").await;
    add_library_profile(&datastore, "library-a", &added).await;
    insert_title_with_facet(&datastore, SOURCE, "library-a", &[], "movie").await;
    insert_title_with_facet(&datastore, DESTINATION, "library-b", &[], "movie").await;
    insert_media_file(&datastore, "s-movie", SOURCE, "/s/Film.mkv").await;
    insert_media_file(&datastore, "s-movie-uhd", SOURCE, "/s/Film.2160p.mkv").await;
    run(
        &datastore,
        "UPDATE media_files SET profile_slot = {} WHERE id = 's-movie-uhd'",
        vec![SqlArg::Text(added.as_str().to_string())],
    )
    .await;
    insert_media_file(&datastore, "d-movie", DESTINATION, "/d/Film.mkv").await;

    let plan = plan_for(&store).await;
    assert!(plan.is_blocked());
    assert_eq!(
        plan.summary
            .quality_profile_blocks
            .iter()
            .map(|block| (block.file_id.as_str(), &block.profile_slot))
            .collect::<Vec<_>>(),
        vec![("s-movie-uhd", &added)]
    );
    assert!(
        store.execute_title_merge(&plan).await.is_err(),
        "a blocked plan never runs"
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM media_files WHERE title_id = {}",
            vec![SqlArg::Text(SOURCE.to_string())],
        )
        .await,
        2
    );

    // Once the destination's library keeps the same quality profile, the
    // merge runs: the main file meets the destination's main Primary and is
    // kept beside it, and the added file stays that quality profile's Primary.
    add_library_profile(&datastore, "library-b", &added).await;
    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    assert_eq!(plan.summary.role_demotions, 1);
    assert_eq!(plan.summary.role_changes[0].file_id, "s-movie");
    store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    for (file_id, role, profile_slot) in [
        ("s-movie", "additional", ""),
        ("s-movie-uhd", "primary", added.as_str()),
        ("d-movie", "primary", ""),
    ] {
        assert_eq!(
            text(
                &datastore,
                "SELECT role || '|' || profile_slot || '|' || title_id AS value
                   FROM media_files WHERE id = {}",
                vec![SqlArg::Text(file_id.to_string())],
            )
            .await
            .as_deref(),
            Some(format!("{role}|{profile_slot}|{DESTINATION}").as_str()),
            "{file_id}"
        );
    }
}

/// FR-066: a slot the merge is carrying something onto has to map. A slot it is
/// carrying nothing onto retires with the title, so it never blocks.
#[tokio::test]
async fn an_unmapped_episode_blocks_only_when_it_carries_a_file() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    // A third source season the destination does not have, wanted by the
    // acquisition loop but carrying nothing the merge moves.
    insert_episode(&datastore, "s-e3", SOURCE, None, "3", "1").await;
    insert_wanted_item(&datastore, "wanted-orphan", SOURCE, "s-e3", "wanted").await;

    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    assert!(
        plan.require_identity_map()
            .expect("a map")
            .episode("s-e3")
            .is_none()
    );

    // Now put a file on it: the merge is carrying something onto a slot it
    // cannot place, so it refuses.
    insert_media_file(&datastore, "s-f3", SOURCE, "/s/S3E01.mkv").await;
    insert_file_episode(&datastore, "s-f3", "s-e3", MergedMediaRole::Primary).await;

    let plan = plan_for(&store).await;
    assert!(plan.is_blocked());
    assert!(plan.identity_map.is_none());
    assert!(
        plan.blocked()
            .iter()
            .all(|record| record.source_id == "s-e3"
                && record.reason == MergeBlockReason::UnmappedEpisode)
    );

    // The block costs no rollback: the execution refuses before it writes.
    let error = store
        .execute_title_merge(&plan)
        .await
        .expect_err("a blocked plan must not execute");
    assert!(error.to_string().contains("s-e3"), "{error}");
    assert_eq!(rows_referencing_source(&datastore, "titles", "id").await, 1);
}

#[tokio::test]
async fn an_incoming_primary_is_demoted_and_the_demotion_reaches_the_preview() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    // A second source file already additional for the same episode — the
    // partial unique index means the source side can only ever have one
    // primary, so this is the "incoming additionals stay additional" half of
    // FR-068.
    insert_media_file(&datastore, "s-f1b", SOURCE, "/s/S1E01.proper.mkv").await;
    insert_file_episode(&datastore, "s-f1b", "s-e1", MergedMediaRole::Additional).await;

    let plan = plan_for(&store).await;
    // Exactly one demotion for the contested slot: the incoming primary. The
    // additional is not a change, so it is not a preview line item.
    let season_one_changes: Vec<&_> = plan
        .summary
        .role_changes
        .iter()
        .filter(|change| change.destination_episode_id.as_deref() == Some("d-e1"))
        .collect();
    assert_eq!(season_one_changes.len(), 1);
    assert_eq!(season_one_changes[0].file_id, "s-f1");
    assert_eq!(
        season_one_changes[0].reason,
        RoleChangeReason::DestinationPrimaryRetained
    );
    assert_eq!(
        season_one_changes[0].previous_role,
        MergedMediaRole::Primary
    );
    assert_eq!(season_one_changes[0].new_role, MergedMediaRole::Additional);

    store
        .execute_title_merge(&plan)
        .await
        .expect("the demotion keeps the partial unique index satisfied");

    // FR-070: the destination file is still the one primary for the slot.
    assert_eq!(
        text(
            &datastore,
            "SELECT file_id AS value FROM file_episode_map
              WHERE episode_id = 'd-e1' AND role = 'primary'",
            vec![],
        )
        .await
        .as_deref(),
        Some("d-f1")
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM file_episode_map
              WHERE episode_id = 'd-e1' AND role = 'additional'",
            vec![],
        )
        .await,
        2
    );
    // FR-069's other half: the season 2 file keeps primary, because that slot
    // had no destination primary conflict of its own.
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM file_episode_map
              WHERE episode_id = 'd-e2' AND role = 'primary'",
            vec![],
        )
        .await,
        1
    );
}

#[tokio::test]
async fn title_external_ids_are_deleted_rather_than_repointed() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_external_id(&datastore, "xid-source", SOURCE, "library-a").await;
    insert_external_id(&datastore, "xid-destination", DESTINATION, "library-b").await;

    let plan = plan_for(&store).await;
    store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    // The destination's row stands; the source's is gone, never repointed.
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM title_external_ids WHERE id = 'xid-destination'",
            vec![],
        )
        .await,
        1
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM title_external_ids WHERE id = 'xid-source'",
            vec![],
        )
        .await,
        0
    );

    // `idx_title_external_ids_library_lookup` is why the repoint is impossible:
    // a second (library_id, source, external_id) is rejected.
    let duplicate = SqlRuntime::execute_write(
        &datastore,
        "merge_test_duplicate_external_id",
        "INSERT INTO title_external_ids (id, title_id, source, external_id, created_at, facet,
                                         library_id)
         VALUES ('xid-duplicate', {}, 'tvdb', '12345', '2026-01-01T00:00:00Z', 'series',
                 'library-b')",
        vec![SqlArg::Text(DESTINATION.to_string())],
    )
    .await;
    assert!(
        duplicate.is_err(),
        "the library-scoped unique index should still reject a duplicate identity"
    );
}

#[tokio::test]
async fn history_keeps_its_title_and_its_episode_ids_are_remapped() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_release_grabbed_event(&datastore, "event-1", SOURCE, &["s-e1", "s-e2"]).await;
    insert_release_grabbed_event(&datastore, "event-2", DESTINATION, &["d-e1"]).await;
    insert_history_event(&datastore, "history-1", SOURCE).await;

    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");
    assert_eq!(outcome.domain_event_payloads_rewritten, 1);

    // The column rewrite: `history_events.title_id`, and `domain_events`'
    // `title_id` and title `stream_id`.
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM domain_events
              WHERE title_id = {} OR (stream_kind = 'title' AND stream_id = {})",
            vec![
                SqlArg::Text(SOURCE.to_string()),
                SqlArg::Text(SOURCE.to_string()),
            ],
        )
        .await,
        0
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM domain_events
              WHERE title_id = {} AND stream_kind = 'title' AND stream_id = {}",
            vec![
                SqlArg::Text(DESTINATION.to_string()),
                SqlArg::Text(DESTINATION.to_string()),
            ],
        )
        .await,
        2
    );
    // `history_events.title_id` is ON DELETE SET NULL, so a missed repoint would
    // read as an orphan rather than dangle.
    assert_eq!(
        text(
            &datastore,
            "SELECT title_id AS value FROM history_events WHERE id = 'history-1'",
            vec![],
        )
        .await
        .as_deref(),
        Some(DESTINATION)
    );

    // The payload rewrite: `$.data.episode_ids[]` now names destination
    // episodes, and the row still round-trips through the zstd codec.
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT event_id, payload_json FROM domain_events WHERE event_id = 'event-1'",
        &[],
    )
    .await
    .expect("the read should run")
    .expect("the event survives");
    let payload = decode_payload(&row)
        .expect("the payload should decode")
        .expect("the payload is not null");
    assert_eq!(
        payload_episode_ids(&payload),
        vec!["d-e1".to_string(), "d-e2".to_string()]
    );
    // The display snapshot is never touched.
    assert_eq!(
        payload["data"]["title"]["title_name"].as_str(),
        Some("Title")
    );
}

/// FR-086 for the merge: a plain move leaves the source title's acquisition rows
/// alone, but a merge retires the source through the delete path, which drops
/// them. So a live download refuses the merge instead.
#[tokio::test]
async fn a_queued_download_on_the_source_blocks_the_merge() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    run(
        &datastore,
        "INSERT INTO downloads (id, origin, created_at)
         VALUES ('submission-1', 'scryer_submission', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO download_submissions (id, title_id, facet, download_client_type,
                                           download_client_item_id, tracked_state, submitted_at)
         VALUES ('submission-1', {}, 'series', 'sabnzbd', 'item-1', 'downloading',
                 '2026-01-01T00:00:00Z')",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;

    let plan = plan_for(&store).await;
    assert!(plan.is_blocked());
    assert_eq!(
        plan.blocked()[0].reason,
        MergeBlockReason::ActiveAcquisitionWork
    );
    assert_eq!(plan.blocked()[0].source_id, "submission-1");

    // A finished download is not a claim.
    run(
        &datastore,
        "UPDATE download_submissions SET tracked_state = 'imported' WHERE id = 'submission-1'",
        vec![],
    )
    .await;
    assert!(!plan_for(&store).await.is_blocked());
}

/// The source title's settled downloads outlive the transaction: the
/// retirement step that runs after it hands them to the destination (or
/// retires the ones it cannot), so the transaction neither deletes nor counts
/// them as dropped records.
#[tokio::test]
async fn the_merge_transaction_leaves_the_source_titles_downloads_for_retirement() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    run(
        &datastore,
        "INSERT INTO downloads (id, origin, created_at)
         VALUES ('submission-1', 'scryer_submission', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO download_submissions (id, title_id, facet, download_client_type,
                                           download_client_item_id, tracked_state, submitted_at)
         VALUES ('submission-1', {}, 'series', 'qbittorrent', 'item-1', 'imported',
                 '2026-01-01T00:00:00Z')",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;

    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    assert_eq!(plan.summary.source_records_dropped, 0);

    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");
    assert_eq!(outcome.rows_affected.get("retire:titles"), Some(&1));
    assert_eq!(
        outcome.rows_affected.get("retire:download_submissions"),
        None
    );
    assert_eq!(
        rows_referencing_source(&datastore, "download_submissions", "title_id").await,
        1
    );
}

/// A failure after the repoint and before the delete leaves the source title
/// whole: one transaction, all or nothing.
#[tokio::test]
async fn a_failure_after_the_repoint_leaves_the_source_intact() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_history_event(&datastore, "history-1", SOURCE).await;

    let mut plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    // Force a failure between the repoint and the delete: a role row naming a
    // file that does not exist fails the `file_episode_map` foreign key after
    // `media_files` has already moved.
    plan.role_plan.rows.push(FileEpisodeRoleRow {
        file_id: "no-such-file".to_string(),
        episode_id: "d-e1".to_string(),
        role: MergedMediaRole::Additional,
        profile_slot: Default::default(),
        is_filler: false,
    });

    store
        .execute_title_merge(&plan)
        .await
        .expect_err("the transaction should abort");

    // Nothing moved: the source title, its files, and its history are all where
    // they were.
    assert_eq!(rows_referencing_source(&datastore, "titles", "id").await, 1);
    assert_eq!(
        rows_referencing_source(&datastore, "media_files", "title_id").await,
        2
    );
    assert_eq!(
        rows_referencing_source(&datastore, "history_events", "title_id").await,
        1
    );
}

#[tokio::test]
async fn a_second_operation_still_holding_the_source_title_blocks_the_merge() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    run(
        &datastore,
        "INSERT INTO location_operations (id, operation_type, execution_mode, state,
                                          plan_fingerprint, verification_depth, created_at,
                                          updated_at)
         VALUES ('op-other', 'cross_library_transfer', 'move_with_scryer', 'moving',
                 'fingerprint', 'quick', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO location_operation_owned_entities (operation_id, entity_type, entity_id)
         VALUES ('op-other', 'title', {})",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;

    let snapshot = store
        .load_merge_snapshot(SOURCE, DESTINATION, None)
        .await
        .expect("the read phase should succeed");
    let plan = plan_merge(&snapshot);
    assert!(plan.is_blocked());
    assert_eq!(
        plan.blocked()[0].reason,
        MergeBlockReason::ResumableOperationHoldsSource
    );
    assert_eq!(plan.blocked()[0].source_id, "op-other");

    // The operation performing the merge legitimately owns the source title, so
    // it is excluded from its own check.
    let snapshot = store
        .load_merge_snapshot(SOURCE, DESTINATION, Some("op-other"))
        .await
        .expect("the read phase should succeed");
    assert!(!plan_merge(&snapshot).is_blocked());
}

/// The merge runs inside the operation that moved the files, *before* that
/// operation's cleanup step. Cleanup drops a source copy only when it finds the
/// row that verified it, so the merging operation's own verification rows must
/// survive the merge — only other operations' rows retire with the title.
#[tokio::test]
async fn the_merging_operations_own_verification_rows_survive_the_merge() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    for operation in ["op-current", "op-earlier"] {
        run(
            &datastore,
            "INSERT INTO location_operations (id, operation_type, execution_mode, state,
                                              plan_fingerprint, verification_depth, created_at,
                                              updated_at)
             VALUES ({}, 'cross_library_transfer', 'move_with_scryer', 'completed',
                     'fingerprint', 'full', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            vec![SqlArg::Text(operation.to_string())],
        )
        .await;
        run(
            &datastore,
            "INSERT INTO location_operation_verifications
                 (id, operation_id, title_id, source_path, destination_path,
                  requested_depth, applied_depth, outcome, detail)
             VALUES ({}, {}, {}, '/old/S1E01.mkv', '/new/S1E01.mkv',
                     'full', 'full', 'verified', 'verified (full)')",
            vec![
                SqlArg::Text(format!("{operation}-ver")),
                SqlArg::Text(operation.to_string()),
                SqlArg::Text(SOURCE.to_string()),
            ],
        )
        .await;
    }

    let snapshot = store
        .load_merge_snapshot(SOURCE, DESTINATION, Some("op-current"))
        .await
        .expect("the read phase should succeed");
    let plan = plan_merge(&snapshot);
    assert_eq!(
        plan.summary.source_records_dropped, 1,
        "only the earlier operation's proof counts as a source record that retires"
    );

    store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    let surviving = text(
        &datastore,
        "SELECT operation_id AS value FROM location_operation_verifications
          WHERE title_id = {} ORDER BY operation_id",
        vec![SqlArg::Text(SOURCE.to_string())],
    )
    .await;
    assert_eq!(
        surviving.as_deref(),
        Some("op-current"),
        "the merging operation keeps the proofs its cleanup still has to read"
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM location_operation_verifications
              WHERE operation_id = 'op-earlier'",
            vec![],
        )
        .await,
        0,
        "an earlier operation's proofs retire with the source title as before"
    );
}

#[tokio::test]
async fn a_merge_advances_the_title_folder_write_counter() {
    let (store, datastore) = test_store().await;
    insert_title_with_facet(&datastore, SOURCE, "library-a", &[], "movie").await;
    insert_title_with_facet(&datastore, DESTINATION, "library-b", &[], "movie").await;
    let plan = plan_for(&store).await;
    let before = crate::media::titles::store::title_folder_write_generation()
        .expect("no folder write is open");
    store.execute_title_merge(&plan).await.unwrap();
    let after = crate::media::titles::store::title_folder_write_generation()
        .expect("the merge's scope has ended");
    assert!(
        after > before,
        "retiring the source title changes the title set"
    );
}

async fn insert_monitor_selection(
    datastore: &StoreDatastore,
    owner_kind: &str,
    owner_id: &str,
    season: &str,
) {
    run(
        datastore,
        "INSERT INTO monitor_selections (owner_kind, owner_id, entry_kind, entry_key, label,
                                         external_ids_json, created_at, updated_at)
         VALUES ({}, {}, 'season', {}, NULL, '[]', '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(owner_kind.to_string()),
            SqlArg::Text(owner_id.to_string()),
            SqlArg::Text(season.to_string()),
        ],
    )
    .await;
}

async fn monitor_selection_seasons(
    datastore: &StoreDatastore,
    owner_kind: &str,
    owner_id: &str,
) -> Vec<String> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT entry_key FROM monitor_selections
          WHERE owner_kind = {} AND owner_id = {}
          ORDER BY entry_key",
        &[
            SqlArg::Text(owner_kind.to_string()),
            SqlArg::Text(owner_id.to_string()),
        ],
    )
    .await
    .expect("the selection query should run")
    .iter()
    .map(|row| row.text("entry_key").expect("an entry key"))
    .collect()
}

async fn insert_media_request_for_title(
    datastore: &StoreDatastore,
    id: &str,
    library_id: &str,
    created_title_id: &str,
) {
    run(
        datastore,
        "INSERT INTO media_requests (id, library_id, facet, status, identity_fingerprint, title,
                                     created_title_id, created_by_user_id, created_at,
                                     updated_at)
         VALUES ({}, {}, 'series', 'approved', {}, {}, {}, 'requester-under-test',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(library_id.to_string()),
            SqlArg::Text(format!("fingerprint-{id}")),
            SqlArg::Text(format!("Request {id}")),
            SqlArg::Text(created_title_id.to_string()),
        ],
    )
    .await;
}

#[tokio::test]
async fn a_merge_clears_the_retired_titles_monitor_selections_and_keeps_the_survivors() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    for (library_id, slug) in [("library-a", "a"), ("library-b", "b")] {
        run(
            &datastore,
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ({}, 'series', {}, {}, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            vec![
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(slug.to_uppercase()),
                SqlArg::Text(slug.to_string()),
            ],
        )
        .await;
    }
    run(
        &datastore,
        "INSERT INTO users (id, username, password_hash, password_change_required, account_kind,
                            status)
         VALUES ('requester-under-test', 'requester-under-test', NULL, 0, 'local', 'active')",
        vec![],
    )
    .await;
    insert_monitor_selection(&datastore, "title", SOURCE, "1").await;
    insert_monitor_selection(&datastore, "title", SOURCE, "2").await;
    insert_monitor_selection(&datastore, "title", DESTINATION, "2").await;
    // The source's request retires with the merge; the destination's stays.
    insert_media_request_for_title(&datastore, "request-source", "library-a", SOURCE).await;
    insert_media_request_for_title(&datastore, "request-destination", "library-b", DESTINATION)
        .await;
    insert_monitor_selection(&datastore, "media_request", "request-source", "1").await;
    insert_monitor_selection(&datastore, "media_request", "request-destination", "2").await;

    let selections_before = scalar(
        &datastore,
        "SELECT COUNT(*) AS row_count FROM monitor_selections",
        vec![],
    )
    .await;
    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    // The preview counts the selections the merge removes, and the outcome
    // records each delete.
    let selections_removed = selections_before
        - scalar(
            &datastore,
            "SELECT COUNT(*) AS row_count FROM monitor_selections",
            vec![],
        )
        .await;
    assert_eq!(selections_removed, 3);
    assert_eq!(
        outcome.rows_affected.get("retire:monitor_selections_title"),
        Some(&2)
    );
    assert_eq!(
        outcome
            .rows_affected
            .get("retire:monitor_selections_media_request"),
        Some(&1)
    );
    let retired_records: u64 = outcome
        .rows_affected
        .iter()
        .filter(|(key, _)| key.starts_with("retire:") && key.as_str() != "retire:titles")
        .map(|(_, rows)| *rows)
        .sum();
    assert_eq!(
        plan.summary.source_records_dropped,
        i64::try_from(retired_records).expect("a small count"),
        "the preview's dropped count matches the rows the merge removed"
    );

    assert_eq!(rows_referencing_source(&datastore, "titles", "id").await, 0);
    assert!(
        monitor_selection_seasons(&datastore, "title", SOURCE)
            .await
            .is_empty(),
        "the retired title keeps no monitor selection"
    );
    assert_eq!(
        monitor_selection_seasons(&datastore, "title", DESTINATION).await,
        vec!["2".to_string()],
        "the surviving title's selection is untouched"
    );
    assert!(
        monitor_selection_seasons(&datastore, "media_request", "request-source")
            .await
            .is_empty(),
        "the retired request keeps no monitor selection"
    );
    assert_eq!(
        monitor_selection_seasons(&datastore, "media_request", "request-destination").await,
        vec!["2".to_string()],
    );
}

fn retired_record_total(outcome: &MergeOutcome) -> i64 {
    let total: u64 = outcome
        .rows_affected
        .iter()
        .filter(|(key, _)| key.starts_with("retire:") && key.as_str() != "retire:titles")
        .map(|(_, rows)| *rows)
        .sum();
    i64::try_from(total).expect("a small count")
}

async fn insert_consumed_manual_import_selection(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    candidate_paths: &[&str],
) {
    run(
        datastore,
        "INSERT INTO manual_import_selections (id, actor_user_id, title_id, source_system,
                                               source_ref, consumed_at, created_at, updated_at)
         VALUES ({}, 'actor-under-test', {}, 'system-under-test', {}, '2026-01-02T00:00:00Z',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(format!("ref-{id}")),
        ],
    )
    .await;
    for path in candidate_paths {
        run(
            datastore,
            "INSERT INTO manual_import_selection_candidates (id, selection_id, canonical_path,
                                                             created_at)
             VALUES ({}, {}, {}, '2026-01-01T00:00:00Z')",
            vec![
                SqlArg::Text(format!("{id}-{path}")),
                SqlArg::Text(id.to_string()),
                SqlArg::Text(path.to_string()),
            ],
        )
        .await;
    }
}

async fn selection_candidate_count(datastore: &StoreDatastore, selection_id: &str) -> i64 {
    scalar(
        datastore,
        "SELECT COUNT(*) AS row_count FROM manual_import_selection_candidates
          WHERE selection_id = {}",
        vec![SqlArg::Text(selection_id.to_string())],
    )
    .await
}

#[tokio::test]
async fn a_merge_deletes_the_candidates_of_the_selections_it_retires() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_consumed_manual_import_selection(
        &datastore,
        "selection-source",
        SOURCE,
        &["/incoming/a.mkv", "/incoming/b.mkv"],
    )
    .await;
    insert_consumed_manual_import_selection(
        &datastore,
        "selection-destination",
        DESTINATION,
        &["/incoming/c.mkv"],
    )
    .await;

    let plan = plan_for(&store).await;
    assert!(!plan.is_blocked(), "blocked: {:?}", plan.blocked());
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert_eq!(
        outcome
            .rows_affected
            .get("retire:manual_import_selection_candidates"),
        Some(&2)
    );
    assert_eq!(
        outcome.rows_affected.get("retire:manual_import_selections"),
        Some(&1)
    );
    assert_eq!(
        plan.summary.source_records_dropped,
        retired_record_total(&outcome),
        "the preview counts the candidates the merge removes"
    );
    assert_eq!(
        selection_candidate_count(&datastore, "selection-source").await,
        0
    );
    assert_eq!(
        selection_candidate_count(&datastore, "selection-destination").await,
        1,
        "the surviving title's selection keeps its candidates"
    );
}

async fn stored_payload(datastore: &StoreDatastore, event_id: &str) -> Vec<u8> {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT payload_json FROM domain_events WHERE event_id = {}",
        &[SqlArg::Text(event_id.to_string())],
    )
    .await
    .expect("the event query should run")
    .expect("the event row")
    .opt_bytes("payload_json")
    .expect("a payload column")
    .expect("a payload")
}

#[tokio::test]
async fn rewritten_history_payloads_store_the_bytes_a_lone_encode_produces() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    let events: [(&str, &[&str]); 4] = [
        ("event-a", &["s-e1"]),
        ("event-b", &["s-e2", "s-e1"]),
        ("event-c", &["s-e1", "s-e2"]),
        ("event-d", &["s-e2"]),
    ];
    let mut expected = Vec::new();
    for (event_id, episode_ids) in events {
        insert_release_grabbed_event(&datastore, event_id, SOURCE, episode_ids).await;
        // The old path: remap the stored payload and encode it on its own.
        let mut payload = decode_domain_event_payload(&stored_payload(&datastore, event_id).await)
            .expect("the seeded payload decodes");
        let remapped: Vec<Value> = episode_ids
            .iter()
            .map(|id| Value::String(id.replacen("s-", "d-", 1)))
            .collect();
        payload["data"]["episode_ids"] = Value::Array(remapped);
        expected.push((
            event_id,
            encode_domain_event_payload(&payload).expect("the payload encodes"),
        ));
    }

    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");
    assert_eq!(outcome.domain_event_payloads_rewritten, 4);
    for (event_id, bytes) in expected {
        assert_eq!(
            stored_payload(&datastore, event_id).await,
            bytes,
            "{event_id} stores exactly what a lone encode of its remapped payload produces"
        );
    }
}

/// One blocklist row: `release` as (name, indexer), `content` as the BLAKE3
/// digest of an otherwise fixed content identity.
async fn insert_blocklist_row(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    release: Option<(&str, &str)>,
    info_hash: Option<&str>,
    content: Option<&str>,
    blocks_imports: bool,
) {
    run(
        datastore,
        "INSERT INTO blocklist (id, title_id, release_name, normalized_release_name, indexer_id,
                                info_hash, reason, created_at, content_scheme,
                                content_size_bytes, content_sample_bytes,
                                content_sample_blake3, content_blocks_imports)
         VALUES ({}, {}, {}, {}, {}, {}, 'bad_file', '2026-01-01T00:00:00Z', {}, {}, {}, {}, {})",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::OptText(release.map(|(name, _)| name.to_string())),
            SqlArg::Text(
                release
                    .map(|(name, _)| name.to_lowercase())
                    .unwrap_or_default(),
            ),
            SqlArg::Text(
                release
                    .map(|(_, indexer)| indexer.to_string())
                    .unwrap_or_default(),
            ),
            SqlArg::OptText(info_hash.map(str::to_string)),
            SqlArg::OptText(content.map(|_| "sample-v1".to_string())),
            SqlArg::OptI64(content.map(|_| 4_000)),
            SqlArg::OptI64(content.map(|_| 2_000)),
            SqlArg::OptText(content.map(str::to_string)),
            SqlArg::Bool(blocks_imports),
        ],
    )
    .await;
}

async fn mark_bad(datastore: &StoreDatastore, file_id: &str, blocklist_id: &str) {
    run(
        datastore,
        "UPDATE media_files SET bad_file_blocklist_id = {} WHERE id = {}",
        vec![
            SqlArg::Text(blocklist_id.to_string()),
            SqlArg::Text(file_id.to_string()),
        ],
    )
    .await;
}

async fn insert_media_issue(
    datastore: &StoreDatastore,
    id: &str,
    file_id: &str,
    blocklist_id: &str,
    episode_ids: &[&str],
) {
    run(
        datastore,
        "INSERT INTO media_issues (id, library_id, title_id, media_file_id, file_path_snapshot,
                                   file_version, content_scheme, size_bytes, sample_bytes,
                                   sample_blake3, reporter_user_id, reason, remediation,
                                   authorized_remediation, status, affected_episode_ids_json,
                                   blocklist_id, execution_status, created_at, updated_at)
         VALUES ({}, 'library-a', {}, {}, '/s/file.mkv', 'v1', 'sample-v1', 4000, 2000,
                 'digest', 'user-1', 'corrupted', 'mark_bad', 'mark_bad', 'approved', {}, {},
                 'none', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(SOURCE.to_string()),
            SqlArg::Text(file_id.to_string()),
            SqlArg::Text(serde_json::to_string(episode_ids).expect("ids encode")),
            SqlArg::Text(blocklist_id.to_string()),
        ],
    )
    .await;
}

async fn blocklist_value(datastore: &StoreDatastore, sql: &str, id: &str) -> Option<String> {
    text(datastore, sql, vec![SqlArg::Text(id.to_string())]).await
}

/// A merge keeps the source's bad-file marks, import gates and reports. A
/// row the destination has no twin of moves as it is; a row whose identity
/// the destination already holds folds into that row, which takes its
/// content identity and gate, and the marks and reports follow.
#[tokio::test]
async fn a_merge_carries_bad_file_marks_and_reports_to_the_destination() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    for (library_id, slug) in [("library-a", "a"), ("library-b", "b")] {
        run(
            &datastore,
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ({}, 'series', {}, {}, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            vec![
                SqlArg::Text(library_id.to_string()),
                SqlArg::Text(slug.to_uppercase()),
                SqlArg::Text(slug.to_string()),
            ],
        )
        .await;
    }
    // Moves as it is: a release and content no destination row holds.
    insert_blocklist_row(
        &datastore,
        "bl-s1",
        SOURCE,
        Some(("Synthetic.Release.A", "indexer-1")),
        None,
        Some("digest-x"),
        true,
    )
    .await;
    // Collides on its info hash with `bl-d2`, which has no content yet.
    insert_blocklist_row(
        &datastore,
        "bl-s2",
        SOURCE,
        None,
        Some("hash-shared"),
        Some("digest-y"),
        true,
    )
    .await;
    // A plain release block with no content carries too.
    insert_blocklist_row(
        &datastore,
        "bl-s3",
        SOURCE,
        Some(("Synthetic.Release.C", "indexer-1")),
        None,
        None,
        false,
    )
    .await;
    insert_blocklist_row(
        &datastore,
        "bl-d2",
        DESTINATION,
        None,
        Some("hash-shared"),
        None,
        false,
    )
    .await;
    // An unrelated destination row is left alone.
    insert_blocklist_row(
        &datastore,
        "bl-d9",
        DESTINATION,
        Some(("Synthetic.Release.Z", "indexer-2")),
        None,
        Some("digest-z"),
        false,
    )
    .await;
    mark_bad(&datastore, "s-f1", "bl-s1").await;
    mark_bad(&datastore, "s-f2", "bl-s2").await;
    insert_media_issue(&datastore, "issue-1", "s-f1", "bl-s1", &["s-e1"]).await;
    insert_media_issue(&datastore, "issue-2", "s-f2", "bl-s2", &["s-e2"]).await;

    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert_eq!(
        rows_referencing_source(&datastore, "blocklist", "title_id").await,
        0
    );
    assert_eq!(
        rows_referencing_source(&datastore, "media_issues", "title_id").await,
        0
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT title_id AS value FROM blocklist WHERE id = {}",
            "bl-s1"
        )
        .await
        .as_deref(),
        Some(DESTINATION)
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT title_id AS value FROM blocklist WHERE id = {}",
            "bl-s3"
        )
        .await
        .as_deref(),
        Some(DESTINATION)
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT id AS value FROM blocklist WHERE id = {}",
            "bl-s2"
        )
        .await,
        None,
        "the colliding row folds into its twin"
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT content_sample_blake3 AS value FROM blocklist WHERE id = {}",
            "bl-d2"
        )
        .await
        .as_deref(),
        Some("digest-y")
    );
    assert_eq!(
        scalar(
            &datastore,
            "SELECT content_blocks_imports AS row_count FROM blocklist WHERE id = {}",
            vec![SqlArg::Text("bl-d2".to_string())],
        )
        .await,
        1
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT content_sample_blake3 AS value FROM blocklist WHERE id = {}",
            "bl-d9"
        )
        .await
        .as_deref(),
        Some("digest-z")
    );
    for (file_id, blocklist_id) in [("s-f1", "bl-s1"), ("s-f2", "bl-d2")] {
        assert_eq!(
            blocklist_value(
                &datastore,
                "SELECT bad_file_blocklist_id AS value FROM media_files WHERE id = {}",
                file_id
            )
            .await
            .as_deref(),
            Some(blocklist_id),
            "{file_id}"
        );
    }
    for (issue_id, blocklist_id, episodes) in [
        ("issue-1", "bl-s1", "[\"d-e1\"]"),
        ("issue-2", "bl-d2", "[\"d-e2\"]"),
    ] {
        let row = SqlRuntime::fetch_optional(
            datastore.read_exec(),
            "SELECT title_id, library_id, blocklist_id, affected_episode_ids_json
               FROM media_issues WHERE id = {}",
            &[SqlArg::Text(issue_id.to_string())],
        )
        .await
        .expect("the read should run")
        .expect("the report survives");
        assert_eq!(row.text("title_id").unwrap(), DESTINATION);
        assert_eq!(row.text("library_id").unwrap(), "library-b");
        assert_eq!(row.text("blocklist_id").unwrap(), blocklist_id);
        assert_eq!(row.text("affected_episode_ids_json").unwrap(), episodes);
    }
    assert_eq!(outcome.rows_affected.get("blocklist:collapsed"), Some(&1));
    assert_eq!(outcome.rows_affected.get("blocklist:blocklist"), Some(&2));
    assert_eq!(outcome.rows_affected.get("retire:blocklist"), None);
}

/// Whether the destination's import gate refuses `digest`: the predicate the
/// gate's content read uses.
async fn destination_gate_refuses(datastore: &StoreDatastore, digest: &str) -> bool {
    scalar(
        datastore,
        "SELECT COUNT(*) AS row_count FROM blocklist
          WHERE title_id = {} AND content_sample_blake3 = {}
            AND content_blocks_imports = {}",
        vec![
            SqlArg::Text(DESTINATION.to_string()),
            SqlArg::Text(digest.to_string()),
            SqlArg::Bool(true),
        ],
    )
    .await
        == 1
}

/// A gated source row whose release one destination row holds and whose
/// content another holds ungated turns the gate on where the content is, and
/// its mark follows that row, whichever of the two has the lower id.
#[tokio::test]
async fn a_merge_gates_the_destination_row_holding_the_content_not_the_release_twin() {
    for (release_row, content_row) in [
        ("bl-d-a-release", "bl-d-b-content"),
        ("bl-d-b-release", "bl-d-a-content"),
    ] {
        let (store, datastore) = test_store().await;
        seed_two_season_series(&datastore).await;
        insert_blocklist_row(
            &datastore,
            "bl-s-rc",
            SOURCE,
            Some(("Synthetic.Release.Gated", "indexer-1")),
            None,
            Some("digest-gated"),
            true,
        )
        .await;
        insert_blocklist_row(
            &datastore,
            release_row,
            DESTINATION,
            Some(("Synthetic.Release.Gated", "indexer-1")),
            None,
            None,
            false,
        )
        .await;
        insert_blocklist_row(
            &datastore,
            content_row,
            DESTINATION,
            None,
            None,
            Some("digest-gated"),
            false,
        )
        .await;
        mark_bad(&datastore, "s-f1", "bl-s-rc").await;

        let plan = plan_for(&store).await;
        store
            .execute_title_merge(&plan)
            .await
            .expect("the merge should commit");

        assert!(
            destination_gate_refuses(&datastore, "digest-gated").await,
            "the row holding the content refuses it ({release_row}, {content_row})"
        );
        assert_eq!(
            blocklist_value(
                &datastore,
                "SELECT bad_file_blocklist_id AS value FROM media_files WHERE id = {}",
                "s-f1"
            )
            .await
            .as_deref(),
            Some(content_row),
            "the mark follows the row holding the content"
        );
        assert_eq!(
            rows_referencing_source(&datastore, "blocklist", "title_id").await,
            0
        );
    }
}

/// A source row sharing its info hash with a destination row that holds other
/// content keeps its own content: it moves as a content row with the hash
/// cleared, so the destination's gate still refuses that content.
#[tokio::test]
async fn a_merge_keeps_gated_content_whose_release_twin_holds_other_content() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_blocklist_row(
        &datastore,
        "bl-s-c",
        SOURCE,
        Some(("Synthetic.Release.Shared", "indexer-1")),
        Some("hash-shared"),
        Some("digest-c"),
        true,
    )
    .await;
    insert_blocklist_row(
        &datastore,
        "bl-d-c2",
        DESTINATION,
        Some(("Synthetic.Release.Shared", "indexer-1")),
        Some("hash-shared"),
        Some("digest-c-other"),
        false,
    )
    .await;
    mark_bad(&datastore, "s-f1", "bl-s-c").await;

    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert!(destination_gate_refuses(&datastore, "digest-c").await);
    assert!(!destination_gate_refuses(&datastore, "digest-c-other").await);
    let kept = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT title_id, info_hash, release_name FROM blocklist WHERE id = {}",
        &[SqlArg::Text("bl-s-c".to_string())],
    )
    .await
    .expect("the read should run")
    .expect("the content row survives");
    assert_eq!(kept.text("title_id").unwrap(), DESTINATION);
    assert_eq!(kept.opt_text("info_hash").unwrap(), None);
    assert_eq!(kept.opt_text("release_name").unwrap(), None);
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT info_hash AS value FROM blocklist WHERE id = {}",
            "bl-d-c2"
        )
        .await
        .as_deref(),
        Some("hash-shared"),
        "the destination's release row is left as it was"
    );
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT bad_file_blocklist_id AS value FROM media_files WHERE id = {}",
            "s-f1"
        )
        .await
        .as_deref(),
        Some("bl-s-c"),
        "the mark stays on the row that holds its content"
    );
    assert_eq!(
        rows_referencing_source(&datastore, "blocklist", "title_id").await,
        0
    );
    assert_eq!(
        outcome.rows_affected.get("blocklist:content_rows_kept"),
        Some(&1)
    );
    assert_eq!(outcome.rows_affected.get("blocklist:collapsed"), None);
}

/// A source row whose content the destination already holds, but whose
/// release it does not, keeps that release as a release-only row; the
/// destination's content row takes the gate, the mark and the report.
#[tokio::test]
async fn a_merge_keeps_the_release_of_a_row_whose_content_the_destination_holds() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    insert_blocklist_row(
        &datastore,
        "bl-s-named",
        SOURCE,
        Some(("Synthetic.Release.Named", "indexer-1")),
        None,
        Some("digest-k"),
        true,
    )
    .await;
    insert_blocklist_row(
        &datastore,
        "bl-s-hashed",
        SOURCE,
        Some(("Synthetic.Release.Hashed", "indexer-1")),
        Some("hash-only-source"),
        Some("digest-m"),
        false,
    )
    .await;
    insert_blocklist_row(
        &datastore,
        "bl-d-k",
        DESTINATION,
        None,
        None,
        Some("digest-k"),
        false,
    )
    .await;
    insert_blocklist_row(
        &datastore,
        "bl-d-m",
        DESTINATION,
        None,
        None,
        Some("digest-m"),
        false,
    )
    .await;
    mark_bad(&datastore, "s-f1", "bl-s-named").await;

    let plan = plan_for(&store).await;
    let outcome = store
        .execute_title_merge(&plan)
        .await
        .expect("the merge should commit");

    assert!(destination_gate_refuses(&datastore, "digest-k").await);
    assert!(
        !destination_gate_refuses(&datastore, "digest-m").await,
        "a gate that was off stays off"
    );
    for (id, name, hash) in [
        ("bl-s-named", "Synthetic.Release.Named", None),
        (
            "bl-s-hashed",
            "Synthetic.Release.Hashed",
            Some("hash-only-source"),
        ),
    ] {
        let row = SqlRuntime::fetch_optional(
            datastore.read_exec(),
            "SELECT title_id, release_name, info_hash, content_sample_blake3,
                    content_blocks_imports
               FROM blocklist WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await
        .expect("the read should run")
        .unwrap_or_else(|| panic!("{id} survives as a release row"));
        assert_eq!(row.text("title_id").unwrap(), DESTINATION, "{id}");
        assert_eq!(
            row.opt_text("release_name").unwrap().as_deref(),
            Some(name),
            "{id}"
        );
        assert_eq!(row.opt_text("info_hash").unwrap().as_deref(), hash, "{id}");
        assert_eq!(row.opt_text("content_sample_blake3").unwrap(), None, "{id}");
        assert!(!row.bool("content_blocks_imports").unwrap(), "{id}");
    }
    assert_eq!(
        blocklist_value(
            &datastore,
            "SELECT bad_file_blocklist_id AS value FROM media_files WHERE id = {}",
            "s-f1"
        )
        .await
        .as_deref(),
        Some("bl-d-k"),
        "the mark follows the content"
    );
    assert_eq!(
        outcome.rows_affected.get("blocklist:release_rows_kept"),
        Some(&2)
    );
    assert_eq!(outcome.rows_affected.get("blocklist:collapsed"), None);
}

/// Two episodes stored under types this version does not know are not known to
/// be the same slot, so a file on one is never carried onto the other.
#[tokio::test]
async fn a_file_on_an_episode_of_an_unknown_type_blocks_the_merge() {
    let (store, datastore) = test_store().await;
    seed_two_season_series(&datastore).await;
    assert!(!plan_for(&store).await.is_blocked());

    run(
        &datastore,
        "UPDATE episodes SET episode_type = 'chapter' WHERE id IN ('s-e1', 'd-e1')",
        vec![],
    )
    .await;

    let plan = plan_for(&store).await;
    assert!(
        plan.blocked()
            .iter()
            .any(|record| record.source_id == "s-e1"
                && record.reason == MergeBlockReason::UnidentifiableEpisode),
        "blocked: {:?}",
        plan.blocked()
    );
}
