use super::*;
use crate::workflow::stores::WorkflowOperationStore;
use scryer_application::{
    JobKey, JobRunRecord, JobRunRepository, JobRunStatus, JobTriggerSource, UserRepository,
};
use scryer_domain::User;

fn workflow_operation_store(services: &SqliteServices) -> WorkflowOperationStore {
    WorkflowOperationStore::new(services.datastore())
}

fn test_job_run_record(
    id: &str,
    job_key: JobKey,
    status: JobRunStatus,
    started_at: chrono::DateTime<chrono::Utc>,
    created_at: chrono::DateTime<chrono::Utc>,
    actor_user_id: Option<&str>,
) -> JobRunRecord {
    let completed_at = status.is_terminal().then_some(started_at);
    JobRunRecord {
        activity: Default::default(),
        id: id.to_string(),
        job_key,
        operation_type: format!("{}:test", job_key.as_str()),
        status,
        trigger_source: JobTriggerSource::Manual,
        actor_user_id: actor_user_id.map(str::to_string),
        progress_json: None,
        summary_json: None,
        summary_text: None,
        error_text: None,
        started_at,
        completed_at,
        created_at,
        updated_at: created_at,
    }
}

async fn seed_user(users: &UserStore, id: &str) {
    users
        .create(
            User {
                id: id.to_string(),
                username: id.to_string(),
                password_hash: None,
                password_change_required: false,
                account_kind: Default::default(),
                authorization: Default::default(),
            },
            Default::default(),
        )
        .await
        .expect("seed user");
}

#[tokio::test]
async fn many_job_runs_are_created_in_one_batch_keeping_their_ids_and_order() {
    let (services, _db) = temp_services("workflow_operation_batch_create").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    // More than two insert chunks, so the batch spans several statements.
    let runs: Vec<JobRunRecord> = (0..1_201)
        .rev()
        .map(|index| {
            let mut run = test_job_run_record(
                &format!("batch-run-{index:04}"),
                JobKey::Transcode,
                JobRunStatus::Queued,
                now,
                now,
                None,
            );
            run.activity.progress.phase = Some(format!("SYNTHETIC_PHASE_{index}"));
            run
        })
        .collect();

    let created = store.create_job_runs(&runs).await.expect("batch created");

    assert_eq!(created.len(), runs.len());
    for (made, asked) in created.iter().zip(&runs) {
        assert_eq!(
            made.id, asked.id,
            "each run keeps its id, in the order given"
        );
        assert_eq!(made.status, JobRunStatus::Queued);
        assert_eq!(made.activity.progress.phase, asked.activity.progress.phase);
    }
    assert!(
        store
            .create_job_runs(&[])
            .await
            .expect("an empty batch")
            .is_empty()
    );
}

#[tokio::test]
async fn job_run_history_orders_by_started_at_not_created_at() {
    let (services, _db) = temp_services("workflow_operation_started_order").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();

    store
        .create_job_run(&test_job_run_record(
            "started-later",
            JobKey::Housekeeping,
            JobRunStatus::Completed,
            now,
            now - chrono::Duration::seconds(60),
            None,
        ))
        .await
        .expect("create later-started run");
    store
        .create_job_run(&test_job_run_record(
            "started-earlier",
            JobKey::Housekeeping,
            JobRunStatus::Completed,
            now - chrono::Duration::seconds(60),
            now,
            None,
        ))
        .await
        .expect("create earlier-started run");

    let all_runs = store
        .list_job_runs(None, 10)
        .await
        .expect("list all job runs");
    let job_runs = store
        .list_job_runs(Some(JobKey::Housekeeping), 10)
        .await
        .expect("list per-job runs");

    assert_eq!(all_runs.len(), 2);
    assert_eq!(all_runs[0].started_at, now);
    assert_eq!(all_runs[1].started_at, now - chrono::Duration::seconds(60));
    assert_eq!(job_runs.len(), 2);
    assert_eq!(job_runs[0].started_at, now);
    assert_eq!(job_runs[1].started_at, now - chrono::Duration::seconds(60));
}

#[tokio::test]
async fn actor_job_run_history_remains_actor_scoped_and_started_ordered() {
    let (services, _db) = temp_services("workflow_operation_actor_order").await;
    let store = workflow_operation_store(&services);
    let users = user_store(&services);
    let now = Utc::now();
    seed_user(&users, "actor-a").await;
    seed_user(&users, "actor-b").await;

    store
        .create_job_run(&test_job_run_record(
            "actor-a-later",
            JobKey::TitleDeletion,
            JobRunStatus::Completed,
            now,
            now - chrono::Duration::seconds(120),
            Some("actor-a"),
        ))
        .await
        .expect("create actor a later run");
    store
        .create_job_run(&test_job_run_record(
            "actor-a-earlier",
            JobKey::TitleDeletion,
            JobRunStatus::Completed,
            now - chrono::Duration::seconds(60),
            now,
            Some("actor-a"),
        ))
        .await
        .expect("create actor a earlier run");
    store
        .create_job_run(&test_job_run_record(
            "actor-b-run",
            JobKey::TitleDeletion,
            JobRunStatus::Completed,
            now + chrono::Duration::seconds(60),
            now + chrono::Duration::seconds(60),
            Some("actor-b"),
        ))
        .await
        .expect("create actor b run");

    let actor_runs = store
        .list_job_runs_for_actor(Some(JobKey::TitleDeletion), "actor-a", 10)
        .await
        .expect("list actor job runs");

    assert_eq!(actor_runs.len(), 2);
    assert!(
        actor_runs
            .iter()
            .all(|run| run.actor_user_id.as_deref() == Some("actor-a"))
    );
    assert_eq!(actor_runs[0].started_at, now);
    assert_eq!(
        actor_runs[1].started_at,
        now - chrono::Duration::seconds(60)
    );
}

#[tokio::test]
async fn active_job_runs_order_by_started_at_ascending() {
    let (services, _db) = temp_services("workflow_operation_active_order").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();

    store
        .create_job_run(&test_job_run_record(
            "active-newer",
            JobKey::Housekeeping,
            JobRunStatus::Running,
            now,
            now,
            None,
        ))
        .await
        .expect("create newer active run");
    store
        .create_job_run(&test_job_run_record(
            "active-older",
            JobKey::LibraryScanMovies,
            JobRunStatus::Queued,
            now - chrono::Duration::seconds(60),
            now + chrono::Duration::seconds(60),
            None,
        ))
        .await
        .expect("create older active run");

    let active_runs = store
        .list_active_job_runs()
        .await
        .expect("list active job runs");

    assert_eq!(active_runs.len(), 2);
    assert_eq!(
        active_runs[0].started_at,
        now - chrono::Duration::seconds(60)
    );
    assert_eq!(active_runs[1].started_at, now);
}

#[tokio::test]
async fn reconcile_interrupted_job_runs_fails_running_rows_and_leaves_terminal_untouched() {
    let (services, _db) = temp_services("workflow_operation_reconcile_interrupted").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();

    // A persisted running run whose worker died is unfinishable after a restart.
    let mut interrupted = test_job_run_record(
        "interrupted-acquisition",
        JobKey::AcquisitionSearch,
        JobRunStatus::Running,
        now,
        now,
        None,
    );
    interrupted.progress_json = Some("{\"state\":\"running\",\"total\":3}".to_string());
    // The store mints its own id, so track the persisted ids for lookup.
    let interrupted_id = store
        .create_job_run(&interrupted)
        .await
        .expect("create interrupted run")
        .id;
    store
        .create_job_run(&test_job_run_record(
            "queued-title-deletion",
            JobKey::TitleDeletion,
            JobRunStatus::Queued,
            now,
            now,
            None,
        ))
        .await
        .expect("create queued run");
    // A run that already reached a terminal state must be left alone.
    let completed_id = store
        .create_job_run(&test_job_run_record(
            "already-completed",
            JobKey::Housekeeping,
            JobRunStatus::Completed,
            now,
            now,
            None,
        ))
        .await
        .expect("create completed run")
        .id;

    let reconciled = store
        .reconcile_interrupted_job_runs(&[])
        .await
        .expect("reconcile interrupted job runs");
    assert_eq!(reconciled, 2);

    let interrupted = store
        .get_job_run(&interrupted_id)
        .await
        .expect("load interrupted run")
        .expect("interrupted run present");
    assert_eq!(interrupted.status, JobRunStatus::Failed);
    assert_eq!(
        interrupted.error_text.as_deref(),
        Some("interrupted by restart")
    );
    assert!(interrupted.progress_json.is_none());
    assert!(interrupted.completed_at.is_some());

    let completed = store
        .get_job_run(&completed_id)
        .await
        .expect("load completed run")
        .expect("completed run present");
    assert_eq!(completed.status, JobRunStatus::Completed);
    assert!(completed.error_text.is_none());

    // No non-terminal rows should remain, so nothing polls as "running" forever.
    let active = store
        .list_active_job_runs()
        .await
        .expect("list active job runs");
    assert!(active.is_empty());

    // Reconciliation is idempotent once everything is terminal.
    let second_pass = store
        .reconcile_interrupted_job_runs(&[])
        .await
        .expect("reconcile again");
    assert_eq!(second_pass, 0);
}

#[tokio::test]
async fn reconcile_keeps_an_interrupted_rule_import_report_and_purges_its_connection() {
    let (services, _db) = temp_services("workflow_operation_reconcile_rule_import").await;
    *services
        .encryption_key_state()
        .write()
        .expect("encryption key lock should not be poisoned") =
        Some(crate::encryption::EncryptionKey::from_bytes([23; 32]));
    let store = WorkflowOperationStore::new(services.datastore())
        .with_encryption_key(services.encryption_key_state());
    let users = user_store(&services);
    seed_user(&users, "rule-import-actor").await;
    let now = Utc::now();
    let report =
        "{\"phase\":\"SAVING\",\"items\":[{\"key\":\"customformat:1\",\"state\":\"SAVED\"}]}";
    let mut run = test_job_run_record(
        "interrupted-rule-import",
        JobKey::ExternalRuleImport,
        JobRunStatus::Running,
        now,
        now,
        Some("rule-import-actor"),
    );
    run.progress_json = Some(report.to_string());
    let (run, created) = store
        .accept_private_job(
            &run,
            "rule-import:restart",
            "{\"apiKey\":\"synthetic-key\"}",
        )
        .await
        .expect("accept rule import");
    assert!(created);
    // Another private job's connection is not this purge's to touch.
    let mut other = test_job_run_record(
        "interrupted-source-import",
        JobKey::SourceImport,
        JobRunStatus::Running,
        now,
        now,
        Some("rule-import-actor"),
    );
    other.progress_json = Some("{\"items\":[]}".to_string());
    let (other, _) = store
        .accept_private_job(&other, "source-import:restart", "[]")
        .await
        .expect("accept source import");

    store
        .reconcile_interrupted_job_runs(&[])
        .await
        .expect("reconcile");

    let reconciled = store
        .get_job_run(&run.id)
        .await
        .expect("load rule import")
        .expect("rule import present");
    assert_eq!(reconciled.status, JobRunStatus::Failed);
    let kept: serde_json::Value =
        serde_json::from_str(reconciled.progress_json.as_deref().expect("report kept"))
            .expect("report json");
    assert_eq!(kept["items"][0]["state"], "SAVED");
    assert!(
        store
            .private_job_input(&run.id, "rule-import-actor")
            .await
            .expect("read input")
            .is_none(),
        "the connection is purged"
    );
    assert!(
        store
            .find_private_job("rule-import-actor", "rule-import:restart")
            .await
            .expect("receipt lookup")
            .is_some(),
        "the receipt still answers a repeated request key"
    );
    assert!(
        store
            .private_job_input(&other.id, "rule-import-actor")
            .await
            .expect("read other input")
            .is_some()
    );
}

/// A spared list longer than one statement's share of binds is matched
/// against the active runs instead, and fails the same runs the short
/// path does.
#[tokio::test]
async fn reconcile_interrupted_job_runs_spares_a_list_past_the_chunk_size() {
    async fn reconcile(name: &str, chunk: usize) -> Vec<(String, JobRunStatus)> {
        let (services, _db) = temp_services(name).await;
        let store = workflow_operation_store(&services);
        let now = Utc::now();
        let mut ids = Vec::new();
        for index in 0..5 {
            let id = store
                .create_job_run(&test_job_run_record(
                    &format!("synthetic-run-{index}"),
                    JobKey::Housekeeping,
                    JobRunStatus::Running,
                    now,
                    now,
                    None,
                ))
                .await
                .expect("create running run")
                .id;
            ids.push(id);
        }
        let done = store
            .create_job_run(&test_job_run_record(
                "synthetic-done",
                JobKey::Housekeeping,
                JobRunStatus::Completed,
                now,
                now,
                None,
            ))
            .await
            .expect("create completed run")
            .id;
        // Three active runs spared, and two ids no run has.
        let mut spared: Vec<String> = ids[..3].to_vec();
        spared.push("synthetic-missing-a".to_string());
        spared.push("synthetic-missing-b".to_string());
        let reconciled = store
            .reconcile_interrupted_job_runs_in_chunks(&spared, chunk)
            .await
            .expect("reconcile interrupted job runs");
        assert_eq!(reconciled, 2, "chunk {chunk}");
        let mut statuses = Vec::new();
        for (index, id) in ids.iter().chain(std::iter::once(&done)).enumerate() {
            let run = store.get_job_run(id).await.expect("load run").expect("run");
            statuses.push((format!("run-{index}"), run.status));
        }
        statuses
    }

    let long = reconcile("workflow_operation_reconcile_chunked", 2).await;
    let short = reconcile("workflow_operation_reconcile_one_statement", 500).await;
    assert_eq!(long, short);
    assert_eq!(
        long.iter().map(|(_, status)| *status).collect::<Vec<_>>(),
        vec![
            JobRunStatus::Running,
            JobRunStatus::Running,
            JobRunStatus::Running,
            JobRunStatus::Failed,
            JobRunStatus::Failed,
            JobRunStatus::Completed,
        ]
    );
}

#[tokio::test]
async fn reconcile_interrupted_job_runs_preserves_a_reboot_required_upgrade_run() {
    let (services, _db) = temp_services("workflow_operation_reconcile_excluded").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let upgrade_id = store
        .create_job_run(&test_job_run_record(
            "reboot-required-upgrade",
            JobKey::ApplicationUpgrade,
            JobRunStatus::Running,
            now,
            now,
            None,
        ))
        .await
        .expect("create reboot-required upgrade run")
        .id;
    let interrupted_id = store
        .create_job_run(&test_job_run_record(
            "ordinary-interrupted-run",
            JobKey::Housekeeping,
            JobRunStatus::Running,
            now,
            now,
            None,
        ))
        .await
        .expect("create interrupted run")
        .id;

    let reconciled = store
        .reconcile_interrupted_job_runs(std::slice::from_ref(&upgrade_id))
        .await
        .expect("reconcile interrupted job runs");
    assert_eq!(reconciled, 1);
    assert_eq!(
        store
            .get_job_run(&upgrade_id)
            .await
            .expect("load upgrade run")
            .expect("upgrade run")
            .status,
        JobRunStatus::Running
    );
    assert_eq!(
        store
            .get_job_run(&interrupted_id)
            .await
            .expect("load interrupted run")
            .expect("interrupted run")
            .status,
        JobRunStatus::Failed
    );
}

async fn seed_workflow_operation(
    services: &SqliteServices,
    id: &str,
    job_key: Option<&str>,
    status: &str,
    started_at: chrono::DateTime<chrono::Utc>,
) {
    seed_workflow_operation_of_type(services, id, job_key, "retention-test", status, started_at)
        .await;
}

async fn seed_workflow_operation_of_type(
    services: &SqliteServices,
    id: &str,
    job_key: Option<&str>,
    operation_type: &str,
    status: &str,
    started_at: chrono::DateTime<chrono::Utc>,
) {
    sqlx::query(
        "INSERT INTO workflow_operations
         (id, operation_type, status, started_at, completed_at, created_at, updated_at,
          job_key, trigger_source)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'manual')",
    )
    .bind(id)
    .bind(operation_type)
    .bind(status)
    .bind(started_at)
    .bind(started_at)
    .bind(started_at)
    .bind(started_at)
    .bind(job_key)
    .execute(&services.pool)
    .await
    .expect("seed workflow operation");
}

#[tokio::test]
async fn housekeeping_prunes_stale_terminal_job_runs_and_preserves_each_job_latest() {
    let (services, _db) = temp_services("workflow_operation_retention").await;
    let now = Utc::now();
    for (id, job_key, status, started_at) in [
        (
            "completed-cutoff",
            Some("job-a"),
            "completed",
            now - chrono::Duration::days(7),
        ),
        (
            "completed-new",
            Some("job-a"),
            "completed",
            now - chrono::Duration::days(1),
        ),
        (
            "failed-old",
            Some("job-b"),
            "failed",
            now - chrono::Duration::days(31),
        ),
        (
            "warning-cutoff",
            Some("job-b"),
            "warning",
            now - chrono::Duration::days(30),
        ),
        (
            "mixed-new",
            Some("job-b"),
            "completed",
            now - chrono::Duration::days(2),
        ),
        (
            "tie-a",
            Some("job-c"),
            "completed",
            now - chrono::Duration::days(100),
        ),
        (
            "tie-z",
            Some("job-c"),
            "failed",
            now - chrono::Duration::days(100),
        ),
        (
            "only-terminal",
            Some("job-d"),
            "completed",
            now - chrono::Duration::days(100),
        ),
        (
            "queued-old",
            Some("job-e"),
            "queued",
            now - chrono::Duration::days(100),
        ),
        (
            "discovering-old",
            Some("job-e"),
            "discovering",
            now - chrono::Duration::days(100),
        ),
        (
            "running-old",
            Some("job-e"),
            "running",
            now - chrono::Duration::days(100),
        ),
        (
            "explicit-operation",
            None,
            "completed",
            now - chrono::Duration::days(100),
        ),
    ] {
        seed_workflow_operation(&services, id, job_key, status, started_at).await;
    }

    let deleted = housekeeping_store(&services)
        .delete_stale_workflow_operations(7, 30)
        .await
        .expect("prune stale workflow operations");
    assert_eq!(deleted, 4);

    let remaining =
        sqlx::query_scalar::<_, String>("SELECT id FROM workflow_operations ORDER BY id ASC")
            .fetch_all(&services.pool)
            .await
            .expect("list retained workflow operations")
            .into_iter()
            .collect::<HashSet<_>>();
    assert_eq!(
        remaining,
        HashSet::from([
            "completed-new".to_string(),
            "mixed-new".to_string(),
            "tie-z".to_string(),
            "only-terminal".to_string(),
            "queued-old".to_string(),
            "discovering-old".to_string(),
            "running-old".to_string(),
            "explicit-operation".to_string(),
        ])
    );
}

#[tokio::test]
async fn housekeeping_prunes_cancelled_runs_like_warnings_and_failures() {
    let (services, _db) = temp_services("workflow_operation_cancelled_retention").await;
    let now = Utc::now();
    let days_ago = |days| now - chrono::Duration::days(days);
    for (id, job_key, status, started_at) in [
        // Older than the warning and failure window: pruned.
        ("cancelled-old", "job-cancel", "cancelled", days_ago(31)),
        // Inside it: kept.
        ("cancelled-recent", "job-cancel", "cancelled", days_ago(10)),
        // The newest terminal run of its job, cancelled: kept whatever its age.
        (
            "cancelled-only",
            "job-cancel-only",
            "cancelled",
            days_ago(100),
        ),
        // Still active: never pruned.
        ("paused-old", "job-active", "paused", days_ago(100)),
        ("cancelling-old", "job-active", "cancelling", days_ago(100)),
    ] {
        seed_workflow_operation(&services, id, Some(job_key), status, started_at).await;
    }

    let deleted = housekeeping_store(&services)
        .delete_stale_workflow_operations(7, 30)
        .await
        .expect("prune stale workflow operations");
    assert_eq!(deleted, 1);

    let remaining =
        sqlx::query_scalar::<_, String>("SELECT id FROM workflow_operations ORDER BY id ASC")
            .fetch_all(&services.pool)
            .await
            .expect("list retained workflow operations")
            .into_iter()
            .collect::<HashSet<_>>();
    assert_eq!(
        remaining,
        HashSet::from([
            "cancelled-recent".to_string(),
            "cancelled-only".to_string(),
            "paused-old".to_string(),
            "cancelling-old".to_string(),
        ])
    );
}

#[tokio::test]
async fn housekeeping_keeps_the_latest_run_of_each_custom_job() {
    let (services, _db) = temp_services("workflow_operation_custom_job_retention").await;
    let now = Utc::now();
    let days_ago = |days| now - chrono::Duration::days(days);
    for (id, job_key, operation_type, started_at) in [
        // A weekly script whose last run is older than a daily one's.
        (
            "weekly-old",
            "custom_job",
            "custom_job:weekly",
            days_ago(40),
        ),
        (
            "weekly-latest",
            "custom_job",
            "custom_job:weekly",
            days_ago(20),
        ),
        ("daily-old", "custom_job", "custom_job:daily", days_ago(12)),
        (
            "daily-latest",
            "custom_job",
            "custom_job:daily",
            days_ago(10),
        ),
        // A built-in key still keeps one run whatever its operation types.
        ("builtin-old", "housekeeping", "housekeeping", days_ago(30)),
        (
            "builtin-other",
            "housekeeping",
            "housekeeping:other",
            days_ago(20),
        ),
        (
            "builtin-latest",
            "housekeeping",
            "housekeeping",
            days_ago(10),
        ),
    ] {
        seed_workflow_operation_of_type(
            &services,
            id,
            Some(job_key),
            operation_type,
            "completed",
            started_at,
        )
        .await;
    }

    let deleted = housekeeping_store(&services)
        .delete_stale_workflow_operations(7, 30)
        .await
        .expect("prune stale workflow operations");
    assert_eq!(deleted, 4);

    let remaining =
        sqlx::query_scalar::<_, String>("SELECT id FROM workflow_operations ORDER BY id ASC")
            .fetch_all(&services.pool)
            .await
            .expect("list retained workflow operations")
            .into_iter()
            .collect::<HashSet<_>>();
    assert_eq!(
        remaining,
        HashSet::from([
            "weekly-latest".to_string(),
            "daily-latest".to_string(),
            "builtin-latest".to_string(),
        ])
    );
}

#[tokio::test]
async fn latest_run_per_operation_type_reads_each_custom_job_once() {
    let (services, _db) = temp_services("workflow_operation_latest_per_type").await;
    let now = Utc::now();
    let days_ago = |days| now - chrono::Duration::days(days);
    for (id, job_key, operation_type, started_at) in [
        ("a-old", "custom_job", "custom_job:a", days_ago(3)),
        ("a-new", "custom_job", "custom_job:a", days_ago(1)),
        ("b-only", "custom_job", "custom_job:b", days_ago(5)),
        // Equal start times break on id, newest id first.
        ("c-1", "custom_job", "custom_job:c", days_ago(2)),
        ("c-2", "custom_job", "custom_job:c", days_ago(2)),
        ("builtin", "housekeeping", "housekeeping", days_ago(0)),
    ] {
        seed_workflow_operation_of_type(
            &services,
            id,
            Some(job_key),
            operation_type,
            "completed",
            started_at,
        )
        .await;
    }

    let latest = workflow_operation_store(&services)
        .list_latest_job_run_per_operation_type(JobKey::CustomJob)
        .await
        .expect("latest per operation type");
    let ids = latest.iter().map(|run| run.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids, vec!["a-new", "c-2", "b-only"]);

    let c_runs = workflow_operation_store(&services)
        .list_job_runs_by_operation_type(JobKey::CustomJob, "custom_job:c", 10)
        .await
        .expect("runs of one custom job");
    assert_eq!(
        c_runs.iter().map(|run| run.id.as_str()).collect::<Vec<_>>(),
        vec!["c-2", "c-1"]
    );
}

#[tokio::test]
async fn latest_run_per_job_key_matches_one_read_per_key() {
    let (services, _db) = temp_services("workflow_operation_latest_per_key").await;
    let now = Utc::now();
    let days_ago = |days| now - chrono::Duration::days(days);
    for (id, job_key, started_at) in [
        ("emberfall-old", Some(JobKey::Housekeeping), days_ago(4)),
        ("emberfall-new", Some(JobKey::Housekeeping), days_ago(1)),
        ("cinderwake-only", Some(JobKey::RssSync), days_ago(9)),
        ("ashgrove-old", Some(JobKey::ListSync), days_ago(6)),
        ("ashgrove-new", Some(JobKey::ListSync), days_ago(2)),
        ("not-a-job", None, days_ago(0)),
    ] {
        seed_workflow_operation(
            &services,
            id,
            job_key.map(|key| key.as_str()),
            "completed",
            started_at,
        )
        .await;
    }
    let store = workflow_operation_store(&services);
    // Out of order, with a key that has no runs in the middle.
    let keys = [
        JobKey::ListSync,
        JobKey::AutoBackup,
        JobKey::Housekeeping,
        JobKey::RssSync,
    ];

    let mut one_read_per_key = Vec::new();
    for key in keys {
        one_read_per_key.extend(
            store
                .list_job_runs(Some(key), 1)
                .await
                .expect("latest run of one key"),
        );
    }
    let batched = store
        .list_latest_job_run_per_job_key(&keys)
        .await
        .expect("latest run of every key");

    let ids = |runs: &[JobRunRecord]| runs.iter().map(|run| run.id.clone()).collect::<Vec<_>>();
    assert_eq!(
        ids(&batched),
        vec!["ashgrove-new", "emberfall-new", "cinderwake-only"]
    );
    assert_eq!(ids(&batched), ids(&one_read_per_key));
    assert_eq!(
        batched.iter().map(|run| run.job_key).collect::<Vec<_>>(),
        one_read_per_key
            .iter()
            .map(|run| run.job_key)
            .collect::<Vec<_>>()
    );
    assert!(
        store
            .list_latest_job_run_per_job_key(&[])
            .await
            .expect("no keys")
            .is_empty()
    );
}

#[tokio::test]
async fn operation_type_keyset_paging_reaches_older_runs_without_skipping_timestamp_ties() {
    let (services, _db) = temp_services("workflow_operation_type_keyset_paging").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    // Four runs share a timestamp and cross a page boundary. An older active
    // task must remain reachable even when completed history fills page one.
    for (id, started_at, status) in [
        ("match-b", now, "completed"),
        ("old-active", now - chrono::Duration::seconds(60), "running"),
        ("match-d", now, "completed"),
        ("match-a", now, "completed"),
        ("match-c", now, "completed"),
    ] {
        seed_workflow_operation_of_type(
            &services,
            id,
            Some(JobKey::LocationOperation.as_str()),
            "pending_import_conflicts",
            status,
            started_at,
        )
        .await;
    }
    for (id, job_key, operation_type) in [
        (
            "different-type",
            JobKey::LocationOperation,
            "other_location_operation",
        ),
        (
            "different-key",
            JobKey::Housekeeping,
            "pending_import_conflicts",
        ),
    ] {
        seed_workflow_operation_of_type(
            &services,
            id,
            Some(job_key.as_str()),
            operation_type,
            "completed",
            now + chrono::Duration::seconds(60),
        )
        .await;
    }

    let mut before = None;
    let mut pages = Vec::new();
    for _ in 0..4 {
        let page = store
            .list_job_runs_by_operation_type_before(
                JobKey::LocationOperation,
                "pending_import_conflicts",
                before,
                2,
            )
            .await
            .expect("read next page of conflict tasks");
        let ids = page.iter().map(|run| run.id.clone()).collect::<Vec<_>>();
        before = page.last().map(|run| (run.started_at, run.id.clone()));
        pages.push(ids);
    }
    assert_eq!(
        pages,
        vec![
            vec!["match-d", "match-c"],
            vec!["match-b", "match-a"],
            vec!["old-active"],
            Vec::<&str>::new(),
        ]
    );
    let ids = pages.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(
        ids.len(),
        ids.iter().collect::<HashSet<_>>().len(),
        "no task is repeated across timestamp ties"
    );
    assert_eq!(
        store
            .get_job_run("old-active")
            .await
            .unwrap()
            .unwrap()
            .status,
        JobRunStatus::Running
    );
}

#[tokio::test]
async fn migration_registers_job_run_listing_indexes() {
    let services = SqliteServices::new("sqlite::memory:")
        .await
        .expect("in-memory db should initialize");
    let rows = sqlx::query("PRAGMA index_list('workflow_operations')")
        .fetch_all(&services.pool)
        .await
        .expect("list workflow operation indexes");
    let index_names = rows
        .iter()
        .map(|row| row.get::<String, _>("name"))
        .collect::<HashSet<_>>();

    for expected in [
        "idx_workflow_operations_job_recent_started",
        "idx_workflow_operations_actor_recent_started",
        "idx_workflow_operations_actor_job_started",
        "idx_workflow_operations_active_job_started",
        "idx_workflow_operations_status_started",
        "idx_workflow_operations_job_operation_started",
    ] {
        assert!(index_names.contains(expected), "missing index {expected}");
    }

    for removed in [
        "idx_operations_status_time",
        "idx_workflow_operations_job_key_status",
    ] {
        assert!(!index_names.contains(removed), "unexpected index {removed}");
    }

    for index_name in [
        "idx_workflow_operations_actor_recent_started",
        "idx_workflow_operations_actor_job_started",
    ] {
        let definition: String =
            sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?")
                .bind(index_name)
                .fetch_one(&services.pool)
                .await
                .expect("load workflow operation index definition");
        assert!(definition.contains("actor_user_id IS NOT NULL"));
    }

    let domain_event_indexes = sqlx::query("PRAGMA index_list('domain_events')")
        .fetch_all(&services.pool)
        .await
        .expect("list domain event indexes")
        .into_iter()
        .map(|row| row.get::<String, _>("name"))
        .collect::<HashSet<_>>();
    assert!(domain_event_indexes.contains("idx_domain_events_event_type_sequence"));
    assert!(domain_event_indexes.contains("idx_domain_events_event_type_occurred_at"));
    assert!(!domain_event_indexes.contains("idx_domain_events_occurred_at"));
    assert!(!domain_event_indexes.contains("idx_domain_events_facet_sequence"));

    let title_index_definition: String = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master
          WHERE type = 'index' AND name = 'idx_domain_events_title_sequence'",
    )
    .fetch_one(&services.pool)
    .await
    .expect("load domain event title index definition");
    assert!(title_index_definition.contains("title_id IS NOT NULL"));
}

#[tokio::test]
async fn job_run_activity_fields_round_trip_and_active_states_stay_active() {
    let (services, _db) = temp_services("workflow_operation_activity_round_trip").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let finish_at = now + chrono::Duration::seconds(90);

    let mut run = test_job_run_record(
        "activity-run",
        JobKey::CustomJob,
        JobRunStatus::Running,
        now,
        now,
        None,
    );
    run.trigger_source = JobTriggerSource::Rule;
    run.activity = scryer_application::JobRunActivity {
        trigger_ref_id: Some("rule-fixture".to_string()),
        runs_on: scryer_application::JobRunsOn::Worker("worker-fixture".to_string()),
        subject: scryer_application::JobRunSubject::default(),
        progress: scryer_application::JobRunProgress {
            done: Some(3),
            total: Some(10),
            unit: Some(scryer_application::JobProgressUnit::Files),
            rate: Some(1.5),
            estimated_finish_at: Some(finish_at),
            phase: Some("COPYING".to_string()),
        },
        outcome_reason: None,
        outcome_facts: Vec::new(),
        queue: None,
        source_read: None,
        transcode_job_id: Some("transcode-job-fixture".to_string()),
    };
    let created = store.create_job_run(&run).await.expect("create run");
    assert_eq!(
        created.activity.transcode_job_id.as_deref(),
        Some("transcode-job-fixture")
    );
    assert_eq!(created.trigger_source, JobTriggerSource::Rule);
    assert_eq!(
        created.activity.trigger_ref_id.as_deref(),
        Some("rule-fixture")
    );
    assert_eq!(
        created.activity.runs_on,
        scryer_application::JobRunsOn::Worker("worker-fixture".to_string())
    );
    assert_eq!(created.activity.progress.done, Some(3));
    assert_eq!(created.activity.progress.total, Some(10));
    assert_eq!(
        created.activity.progress.unit,
        Some(scryer_application::JobProgressUnit::Files)
    );
    assert_eq!(created.activity.progress.rate, Some(1.5));
    assert_eq!(
        created
            .activity
            .progress
            .estimated_finish_at
            .map(|value| value.timestamp()),
        Some(finish_at.timestamp())
    );
    assert_eq!(created.activity.progress.phase.as_deref(), Some("COPYING"));

    // A write without typed progress keeps the stored progress.
    let mut plain = created.clone();
    plain.activity.progress = Default::default();
    plain.progress_json = Some("{\"step\":1}".to_string());
    let updated = store.update_job_run(&plain).await.expect("plain update");
    assert_eq!(updated.activity.progress.done, Some(3));

    // A narrow progress write replaces the typed progress only.
    store
        .update_job_run_progress(
            &created.id,
            &scryer_application::JobRunProgress {
                done: Some(7),
                total: Some(10),
                ..Default::default()
            },
        )
        .await
        .expect("progress update");
    let reread = store
        .get_job_run(&created.id)
        .await
        .expect("reread")
        .expect("run present");
    assert_eq!(reread.activity.progress.done, Some(7));
    assert_eq!(reread.activity.progress.unit, None);
    assert_eq!(reread.progress_json.as_deref(), Some("{\"step\":1}"));

    // Cancelling holds against the job's own running write, and stays active.
    assert!(
        store
            .update_job_run_control_status(&created.id, JobRunStatus::Cancelling)
            .await
            .expect("cancelling")
    );
    let mut running_write = reread.clone();
    running_write.status = JobRunStatus::Running;
    let held = store
        .update_job_run(&running_write)
        .await
        .expect("running write");
    assert_eq!(held.status, JobRunStatus::Cancelling);
    let active = store.list_active_job_runs().await.expect("list active");
    assert!(active.iter().any(|active| active.id == created.id));

    // The run's end still lands, with its outcome reason.
    let mut ended = held.clone();
    ended.status = JobRunStatus::Cancelled;
    ended.completed_at = Some(Utc::now());
    ended.activity.outcome_reason = Some("JOB_RUN_CANCELLED".to_string());
    // A write that does not name the run's transcode job leaves it stored.
    ended.activity.transcode_job_id = None;
    let ended = store.update_job_run(&ended).await.expect("end run");
    assert_eq!(ended.status, JobRunStatus::Cancelled);
    assert_eq!(
        ended.activity.transcode_job_id.as_deref(),
        Some("transcode-job-fixture"),
        "an ended run keeps its transcode job"
    );
    assert_eq!(
        ended.activity.outcome_reason.as_deref(),
        Some("JOB_RUN_CANCELLED")
    );
    assert!(
        !store
            .update_job_run_control_status(&created.id, JobRunStatus::Paused)
            .await
            .expect("control write after end"),
        "an ended run takes no control status"
    );
    assert!(
        store
            .list_active_job_runs()
            .await
            .expect("list active")
            .is_empty()
    );
}

#[tokio::test]
async fn reconcile_interrupted_job_runs_fails_paused_and_cancelling_rows() {
    let (services, _db) = temp_services("workflow_operation_reconcile_control_held").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let mut ids = Vec::new();
    for (name, status) in [
        ("paused-fixture", JobRunStatus::Paused),
        ("cancelling-fixture", JobRunStatus::Cancelling),
    ] {
        ids.push(
            store
                .create_job_run(&test_job_run_record(
                    name,
                    JobKey::Housekeeping,
                    status,
                    now,
                    now,
                    None,
                ))
                .await
                .expect("create run")
                .id,
        );
    }
    assert_eq!(
        store
            .reconcile_interrupted_job_runs(&[])
            .await
            .expect("reconcile"),
        2
    );
    for id in ids {
        let run = store
            .get_job_run(&id)
            .await
            .expect("load")
            .expect("present");
        assert_eq!(run.status, JobRunStatus::Failed);
    }
}

#[tokio::test]
async fn active_job_run_index_covers_paused_and_cancelling() {
    let services = SqliteServices::new("sqlite::memory:")
        .await
        .expect("in-memory db should initialize");
    let definition: String =
        sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?")
            .bind("idx_workflow_operations_active_job_started")
            .fetch_one(&services.pool)
            .await
            .expect("load active index definition");
    assert!(definition.contains("'paused'"));
    assert!(definition.contains("'cancelling'"));
}

#[tokio::test]
async fn job_run_history_can_leave_service_passes_out() {
    let (services, _db) = temp_services("workflow_operation_history_service_passes").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let at = |seconds: i64| now - chrono::Duration::seconds(seconds);
    let runs = [
        ("p-1", JobKey::WantedWalk, at(10)),
        ("p-2", JobKey::RssSync, at(20)),
        ("p-3", JobKey::PosterOverlayReconcile, at(30)),
        ("p-4", JobKey::MediaServerPlaybackReconcile, at(40)),
        ("p-5", JobKey::Housekeeping, at(50)),
    ];
    for (id, key, started) in runs {
        let run = test_job_run_record(id, key, JobRunStatus::Completed, started, started, None);
        store.create_job_run(&run).await.expect("create run");
    }
    let ids = |runs: Vec<JobRunRecord>| runs.into_iter().map(|run| run.id).collect::<Vec<_>>();

    let without = scryer_application::JobRunHistoryFilter {
        exclude_service_passes: true,
        ..Default::default()
    };
    let first = store
        .list_job_run_history(&without, None, 1)
        .await
        .expect("first page");
    assert_eq!(ids(first.clone()), ["p-2"]);
    let last = first.last().unwrap();
    let rest = store
        .list_job_run_history(&without, Some((last.started_at, last.id.clone())), 10)
        .await
        .expect("second page");
    assert_eq!(ids(rest), ["p-5"]);

    // Naming a service pass shows its runs even with the exclusion set.
    let walk = scryer_application::JobRunHistoryFilter {
        job_key: Some(JobKey::WantedWalk),
        exclude_service_passes: true,
        ..Default::default()
    };
    let walks = store
        .list_job_run_history(&walk, None, 10)
        .await
        .expect("walk runs");
    assert_eq!(ids(walks), ["p-1"]);

    let everything = store
        .list_job_run_history(&Default::default(), None, 10)
        .await
        .expect("every run");
    assert_eq!(ids(everything), ["p-1", "p-2", "p-3", "p-4", "p-5"]);
}

#[tokio::test]
async fn undismissed_failures_are_listed_until_dismissed() {
    let (services, _db) = temp_services("workflow_operation_failure_dismissal").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let at = |seconds: i64| now - chrono::Duration::seconds(seconds);
    let users = UserStore::new(services.datastore());
    for user in ["user-a", "user-b"] {
        seed_user(&users, user).await;
    }
    for (id, key, status, started, actor) in [
        (
            "f-1",
            JobKey::Transcode,
            JobRunStatus::Failed,
            at(10),
            "user-a",
        ),
        (
            "f-2",
            JobKey::Transcode,
            JobRunStatus::Completed,
            at(20),
            "user-a",
        ),
        (
            "f-3",
            JobKey::LibraryScanMovies,
            JobRunStatus::Failed,
            at(30),
            "user-b",
        ),
        (
            "f-4",
            JobKey::RssSync,
            JobRunStatus::Failed,
            at(40),
            "user-a",
        ),
        (
            "f-5",
            JobKey::TitleRename,
            JobRunStatus::Failed,
            at(50),
            "user-a",
        ),
    ] {
        let run = test_job_run_record(id, key, status, started, started, Some(actor));
        store.create_job_run(&run).await.expect("create run");
    }
    let keys = scryer_application::LONG_RUNNING_JOB_KEYS;
    let list = async |actor: Option<&str>, limit: usize| {
        store
            .list_undismissed_failed_job_runs(&keys, actor, limit)
            .await
            .expect("list failures")
            .into_iter()
            .map(|run| run.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(list(None, 10).await, ["f-1", "f-3", "f-5"]);
    assert_eq!(
        list(None, 2).await,
        ["f-1", "f-3"],
        "the limit keeps the newest"
    );
    assert_eq!(list(Some("user-a"), 10).await, ["f-1", "f-5"]);
    let count = async |keys: &[JobKey], actor: Option<&str>| {
        store
            .count_undismissed_failed_job_runs(keys, actor)
            .await
            .expect("count failures")
    };
    assert_eq!(count(&keys, None).await, 3);
    assert_eq!(count(&keys, Some("user-a")).await, 2);
    assert_eq!(count(&[JobKey::Transcode], None).await, 1);
    assert_eq!(count(&[], None).await, 0);

    let ids = ["f-1", "f-2", "f-3", "missing"].map(str::to_string);
    assert_eq!(
        store
            .dismiss_failed_job_runs(&ids, Some("user-a"))
            .await
            .expect("dismiss own"),
        1,
        "another user's failure and a completed run are left alone"
    );
    assert_eq!(list(None, 10).await, ["f-3", "f-5"]);
    assert_eq!(
        store
            .dismiss_failed_job_runs(&ids, None)
            .await
            .expect("dismiss any"),
        1
    );
    assert_eq!(list(None, 10).await, ["f-5"]);
    assert_eq!(count(&keys, None).await, 1, "dismissed runs do not count");
    assert_eq!(
        store
            .dismiss_failed_job_runs(&[], None)
            .await
            .expect("dismiss nothing"),
        0
    );
    let history = store
        .list_job_run_history(&Default::default(), None, 10)
        .await
        .expect("history");
    assert_eq!(history.len(), 5, "dismissed runs stay in the history");

    for owner in ["", " AND (actor_user_id || '') = 'user-a'"] {
        let plan: Vec<String> =
            sqlx::query_as::<_, (i64, i64, i64, String)>(sqlx::AssertSqlSafe(format!(
                "EXPLAIN QUERY PLAN SELECT * FROM workflow_operations
                 WHERE job_key IS NOT NULL AND status = 'failed' AND dismissed_at IS NULL
                   AND (job_key || '') IN (?, ?){owner}
                 ORDER BY started_at DESC, id DESC LIMIT ?"
            )))
            .bind("transcode")
            .bind("title_rename")
            .bind(10)
            .fetch_all(&services.pool)
            .await
            .expect("plan")
            .into_iter()
            .map(|row| row.3)
            .collect();
        assert!(
            plan.iter()
                .any(|step| step.contains("idx_workflow_operations_undismissed_failures"))
                && !plan.iter().any(|step| step.contains("TEMP B-TREE")),
            "failures are read from their index in order: {plan:?}"
        );
    }
}

#[tokio::test]
async fn job_run_history_filters_and_pages_newest_first() {
    let (services, _db) = temp_services("workflow_operation_history_filter").await;
    let store = workflow_operation_store(&services);
    let now = Utc::now();
    let at = |seconds: i64| now - chrono::Duration::seconds(seconds);

    let mut runs = vec![
        test_job_run_record(
            "h-1",
            JobKey::RssSync,
            JobRunStatus::Completed,
            at(10),
            at(10),
            None,
        ),
        test_job_run_record(
            "h-2",
            JobKey::RssSync,
            JobRunStatus::Failed,
            at(20),
            at(20),
            None,
        ),
        test_job_run_record(
            "h-3",
            JobKey::Housekeeping,
            JobRunStatus::Completed,
            at(30),
            at(30),
            None,
        ),
        test_job_run_record(
            "h-4",
            JobKey::RssSync,
            JobRunStatus::Running,
            at(40),
            at(40),
            None,
        ),
        test_job_run_record(
            "h-5",
            JobKey::RssSync,
            JobRunStatus::Cancelled,
            at(50),
            at(50),
            None,
        ),
        // Same start as h-5: the id breaks the tie.
        test_job_run_record(
            "h-6",
            JobKey::RssSync,
            JobRunStatus::Completed,
            at(50),
            at(50),
            None,
        ),
    ];
    runs[0].trigger_source = JobTriggerSource::ScheduledInterval;
    runs[5].trigger_source = JobTriggerSource::ScheduledInterval;
    for run in &runs {
        store.create_job_run(run).await.expect("create run");
    }
    let ids = |runs: Vec<JobRunRecord>| runs.into_iter().map(|run| run.id).collect::<Vec<_>>();

    let ended = scryer_application::JobRunHistoryFilter {
        job_key: Some(JobKey::RssSync),
        statuses: vec![
            JobRunStatus::Completed,
            JobRunStatus::Failed,
            JobRunStatus::Cancelled,
        ],
        trigger_sources: Vec::new(),
        exclude_service_passes: false,
    };
    let first = store
        .list_job_run_history(&ended, None, 2)
        .await
        .expect("first page");
    assert_eq!(ids(first.clone()), ["h-1", "h-2"]);
    let last = first.last().unwrap();
    let second = store
        .list_job_run_history(&ended, Some((last.started_at, last.id.clone())), 2)
        .await
        .expect("second page");
    assert_eq!(ids(second.clone()), ["h-6", "h-5"]);
    let last = second.last().unwrap();
    let third = store
        .list_job_run_history(&ended, Some((last.started_at, last.id.clone())), 2)
        .await
        .expect("third page");
    assert!(third.is_empty());

    let scheduled = scryer_application::JobRunHistoryFilter {
        trigger_sources: vec![JobTriggerSource::ScheduledInterval],
        ..Default::default()
    };
    let scheduled_runs = store
        .list_job_run_history(&scheduled, None, 10)
        .await
        .expect("scheduled runs");
    assert_eq!(ids(scheduled_runs), ["h-1", "h-6"]);

    let everything = store
        .list_job_run_history(&Default::default(), None, 10)
        .await
        .expect("every run");
    assert_eq!(ids(everything), ["h-1", "h-2", "h-3", "h-4", "h-6", "h-5"]);
}

#[tokio::test]
async fn job_run_trigger_index_is_registered() {
    let services = SqliteServices::new("sqlite::memory:")
        .await
        .expect("in-memory db should initialize");
    let definition: String =
        sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?")
            .bind("idx_workflow_operations_trigger_started")
            .fetch_one(&services.pool)
            .await
            .expect("load trigger index definition");
    assert!(definition.contains("trigger_source"));
    assert!(definition.contains("job_key IS NOT NULL"));
}

/// A compatibility-API command goes, with its run rows, once none of its
/// runs remain; a command with any run kept stays whole, and the id map is
/// never touched.
#[tokio::test]
async fn housekeeping_prunes_only_commands_whose_runs_are_gone() {
    let (services, _db) = temp_services("workflow_operation_arr_compat_commands").await;
    let now = Utc::now();
    seed_workflow_operation(&services, "kept-run", Some("job-a"), "running", now).await;
    seed_workflow_operation(
        &services,
        "pruned-run",
        Some("job-b"),
        "completed",
        now - chrono::Duration::days(100),
    )
    .await;
    // The latest run of a job is always kept, so the old one has a newer one.
    seed_workflow_operation(&services, "job-b-latest", Some("job-b"), "completed", now).await;
    let commands: [&[&str]; 5] = [
        &["kept-run"],
        &["never-run", "kept-run"],
        &["pruned-run"],
        &["never-run"],
        &["pruned-run", "never-run"],
    ];
    for (index, runs) in commands.iter().enumerate() {
        let command_id = index as i64 + 1;
        sqlx::query("INSERT INTO arr_compat_commands (id, actor_user_id) VALUES (?, 'user-1')")
            .bind(command_id)
            .execute(&services.pool)
            .await
            .expect("seed command");
        for (position, run_id) in runs.iter().enumerate() {
            sqlx::query(
                "INSERT INTO arr_compat_command_runs (command_id, position, run_id)
                 VALUES (?, ?, ?)",
            )
            .bind(command_id)
            .bind(position as i64)
            .bind(*run_id)
            .execute(&services.pool)
            .await
            .expect("seed command run");
        }
    }
    sqlx::query("INSERT INTO arr_compat_ids (kind, scryer_id) VALUES ('title', 'pruned-run')")
        .execute(&services.pool)
        .await
        .expect("seed arr compat id");

    let remaining = || async {
        let commands: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM arr_compat_commands ORDER BY id")
                .fetch_all(&services.pool)
                .await
                .expect("list commands");
        let runs = sqlx::query_as::<_, (i64, String)>(
            "SELECT command_id, run_id FROM arr_compat_command_runs
              ORDER BY command_id, position",
        )
        .fetch_all(&services.pool)
        .await
        .expect("list command runs");
        let ids: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM arr_compat_ids")
            .fetch_one(&services.pool)
            .await
            .expect("count arr compat ids");
        (commands, runs, ids)
    };
    let expected = (
        vec![1, 2],
        [(1, "kept-run"), (2, "never-run"), (2, "kept-run")]
            .map(|(id, run)| (id, run.to_string()))
            .to_vec(),
        1,
    );

    housekeeping_store(&services)
        .delete_stale_workflow_operations(7, 30)
        .await
        .expect("prune stale workflow operations");
    assert_eq!(remaining().await, expected);

    // A second pass with nothing left to prune changes nothing.
    housekeeping_store(&services)
        .delete_stale_workflow_operations(7, 30)
        .await
        .expect("prune again");
    assert_eq!(remaining().await, expected);
}
