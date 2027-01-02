use std::sync::Arc;

use chrono::{TimeZone, Utc};
use scryer_application::transcoding::ssh_hosts::refusal;
use scryer_application::transcoding::workers::TranscodeWorkerRepository;
use sqlx::sqlite::SqlitePoolOptions;

use super::*;
use crate::settings::transcode_worker_store::TranscodeWorkerStore;

async fn stores() -> (
    TranscodeExecutorStore,
    TranscodeWorkerStore,
    sqlx::SqlitePool,
) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    for statement in [
        crate::release_migration::section("transcode_workers"),
        crate::release_migration::section("transcode_worker_parked_jobs"),
        crate::release_migration::section("transcode_worker_capabilities"),
        crate::release_migration::section("transcode_executors"),
        include_str!("../../../../scryer/src/db/migrations/0438_transcode_worker_schedules.sql"),
    ]
    .into_iter()
    // Comment lines go first: their prose may hold a semicolon.
    .map(|migration| {
        migration
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n")
    })
    .flat_map(|migration| {
        migration
            .split(';')
            .map(|statement| statement.trim().to_string())
            .filter(|statement| !statement.is_empty())
            .collect::<Vec<_>>()
    }) {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&pool)
            .await
            .expect("transcode executor schema should apply");
    }
    let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
    (
        TranscodeExecutorStore::new(datastore.clone()),
        TranscodeWorkerStore::new(datastore),
        pool,
    )
}

fn host(id: &str, name: &str, proxy: &str, enabled: bool) -> TranscodeSshHost {
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    TranscodeSshHost {
        id: id.to_string(),
        name: name.to_string(),
        proxy_config_id: proxy.to_string(),
        ffmpeg_path: "ffmpeg".to_string(),
        worker_path: "/opt/synthetic/scryer-transcode-worker".to_string(),
        scratch_dir: "/var/tmp/scratch".to_string(),
        is_enabled: enabled,
        created_at: at,
        updated_at: at,
        cpu_threads: Default::default(),
    }
}

fn mapping(scryer: &str, host: &str) -> StorageMapping {
    StorageMapping {
        scryer_prefix: scryer.to_string(),
        host_prefix: host.to_string(),
    }
}

fn worker(id: &str) -> scryer_application::transcoding::workers::TranscodeWorker {
    let worker_at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    scryer_application::transcoding::workers::TranscodeWorker {
        id: id.to_string(),
        name: "Worker".to_string(),
        enrolment: scryer_application::transcoding::workers::WorkerEnrolment::Awaiting,
        enrolment_expires_at: Some(worker_at),
        approved: false,
        public_key: None,
        created_at: worker_at,
        revoked_at: None,
        last_heartbeat_at: None,
        worker_version: None,
        protocol_version: None,
        protocol_min_version: None,
        ffmpeg_release: None,
        ffmpeg_source: scryer_application::transcoding::workers::FfmpegSource::Unknown,
        current_run_id: None,
        check_in: None,
        cpu_threads: Default::default(),
    }
}

async fn mapping_rows(pool: &sqlx::SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM transcode_storage_mappings")
        .fetch_one(pool)
        .await
        .expect("counted")
}

#[tokio::test]
async fn ssh_hosts_round_trip_and_names_are_unique_ignoring_case() {
    let (store, _, _) = stores().await;
    let first = host("host-1", "Render box", "proxy-a", true);
    store.create_ssh_host(first.clone()).await.expect("created");
    assert_eq!(
        store.get_ssh_host("host-1").await.unwrap(),
        Some(first.clone())
    );

    let clash = store
        .create_ssh_host(host("host-2", "RENDER BOX", "proxy-a", true))
        .await
        .expect_err("taken");
    assert_eq!(
        clash.validation_reason(),
        Some(refusal::SshHostReason::NameTaken.code())
    );

    store
        .create_ssh_host(host("host-2", "attic box", "proxy-b", false))
        .await
        .expect("created");
    let names: Vec<_> = store
        .list_ssh_hosts()
        .await
        .unwrap()
        .into_iter()
        .map(|host| host.name)
        .collect();
    assert_eq!(names, ["attic box", "Render box"]);

    let mut renamed = first.clone();
    renamed.name = "Render box 2".to_string();
    renamed.scratch_dir = "D:\\Scratch".to_string();
    renamed.is_enabled = false;
    store
        .update_ssh_host(renamed.clone())
        .await
        .expect("updated");
    assert_eq!(store.get_ssh_host("host-1").await.unwrap(), Some(renamed));

    let later = Utc.with_ymd_and_hms(2026, 2, 3, 4, 5, 6).unwrap();
    store
        .set_ssh_host_enabled("host-1", true, later)
        .await
        .expect("enabled");
    let stored = store.get_ssh_host("host-1").await.unwrap().unwrap();
    assert!(stored.is_enabled);
    assert_eq!(stored.updated_at, later);

    let missing = store
        .set_ssh_host_enabled("no-such-host", true, later)
        .await
        .expect_err("missing");
    assert_eq!(
        missing.reason(),
        Some(refusal::SshHostReason::NotFound.code())
    );
}

#[tokio::test]
async fn hosts_using_a_proxy_are_named_enabled_only_when_asked() {
    let (store, _, _) = stores().await;
    store
        .create_ssh_host(host("h1", "Zed box", "proxy-a", true))
        .await
        .unwrap();
    store
        .create_ssh_host(host("h2", "Alpha box", "proxy-a", false))
        .await
        .unwrap();
    store
        .create_ssh_host(host("h3", "Other box", "proxy-b", true))
        .await
        .unwrap();
    assert_eq!(
        store
            .ssh_host_names_using_proxy("proxy-a", false)
            .await
            .unwrap(),
        ["Alpha box", "Zed box"]
    );
    assert_eq!(
        store
            .ssh_host_names_using_proxy("proxy-a", true)
            .await
            .unwrap(),
        ["Zed box"]
    );
    assert!(
        store
            .ssh_host_names_using_proxy("proxy-c", false)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn mappings_are_replaced_in_order_and_removed_with_their_executor() {
    let (store, workers, pool) = stores().await;
    store
        .create_ssh_host(host("h1", "Box", "proxy-a", true))
        .await
        .unwrap();
    let ssh = ExecutorRef::SshHost("h1".to_string());
    let first = vec![
        mapping("/media/b", "/mnt/b"),
        mapping("/media/a", "\\\\nas-test\\a"),
    ];
    store
        .replace_storage_mappings(&ssh, first.clone())
        .await
        .expect("saved");
    assert_eq!(store.storage_mappings(&ssh).await.unwrap(), first);
    let second = vec![mapping("/media", "D:\\Media")];
    store
        .replace_storage_mappings(&ssh, second.clone())
        .await
        .expect("replaced");
    assert_eq!(store.storage_mappings(&ssh).await.unwrap(), second);

    // A worker with the same id is another executor.
    workers
        .create(worker("h1"), "synthetic-token-hash".to_string())
        .await
        .expect("worker");
    let worker = ExecutorRef::Worker("h1".to_string());
    store
        .replace_storage_mappings(&worker, first.clone())
        .await
        .expect("saved");
    assert_eq!(store.storage_mappings(&ssh).await.unwrap(), second);
    assert_eq!(mapping_rows(&pool).await, 3);

    store.remove_ssh_host("h1").await.expect("removed");
    assert!(store.storage_mappings(&ssh).await.unwrap().is_empty());
    assert_eq!(store.storage_mappings(&worker).await.unwrap(), first);

    workers.remove("h1").await.expect("worker removed");
    assert_eq!(mapping_rows(&pool).await, 0);

    let missing = store
        .replace_storage_mappings(&ssh, second)
        .await
        .expect_err("gone");
    assert_eq!(
        missing.reason(),
        Some(refusal::SshHostReason::NotFound.code())
    );
    let missing_worker = store
        .replace_storage_mappings(&worker, Vec::new())
        .await
        .expect_err("gone");
    assert_eq!(
        missing_worker.reason(),
        Some(scryer_application::transcoding::workers::refusal::WorkerReason::NotFound.code())
    );
}

#[tokio::test]
async fn an_ssh_host_keeps_its_thread_setting_across_a_settings_update() {
    let (store, _, _) = stores().await;
    let mut first = host("host-1", "Render box", "proxy-a", true);
    first.cpu_threads = ExecutorThreads::Count(3);
    store.create_ssh_host(first.clone()).await.expect("created");
    assert_eq!(
        store
            .get_ssh_host("host-1")
            .await
            .unwrap()
            .unwrap()
            .cpu_threads,
        ExecutorThreads::Count(3)
    );

    store
        .set_ssh_host_cpu_threads("host-1", ExecutorThreads::Count(16))
        .await
        .expect("set");
    // A settings update carries the stored threads in the use case; the
    // store's update leaves the column alone whatever it is handed.
    let mut renamed = first.clone();
    renamed.name = "Render box 2".to_string();
    renamed.cpu_threads = ExecutorThreads::Automatic;
    store.update_ssh_host(renamed).await.expect("updated");
    assert_eq!(
        store
            .get_ssh_host("host-1")
            .await
            .unwrap()
            .unwrap()
            .cpu_threads,
        ExecutorThreads::Count(16)
    );

    store
        .set_ssh_host_cpu_threads("host-1", ExecutorThreads::Automatic)
        .await
        .expect("set");
    assert_eq!(
        store
            .get_ssh_host("host-1")
            .await
            .unwrap()
            .unwrap()
            .cpu_threads,
        ExecutorThreads::Automatic
    );
    let missing = store
        .set_ssh_host_cpu_threads("no-such-host", ExecutorThreads::Count(2))
        .await
        .expect_err("missing");
    assert_eq!(
        missing.reason(),
        Some(refusal::SshHostReason::NotFound.code())
    );
}

#[tokio::test]
async fn a_schedule_is_kept_per_executor_and_goes_with_it() {
    use scryer_application::transcoding::schedule::{TranscodeSchedule, TranscodeWindow};

    let (store, workers, pool) = stores().await;
    store
        .create_ssh_host(host("h1", "Box", "proxy-a", true))
        .await
        .expect("host");
    workers
        .create(worker("h1"), "synthetic-token-hash".to_string())
        .await
        .expect("worker");
    let ssh = ExecutorRef::SshHost("h1".to_string());
    let remote = ExecutorRef::Worker("h1".to_string());
    let own = WorkerSchedule::OwnWindows(TranscodeSchedule {
        windows: vec![TranscodeWindow {
            days: vec![scryer_domain::ScheduleWeekday::Monday],
            start_local: "01:00".to_string(),
            end_local: "05:00".to_string(),
        }],
    });
    let read = || async {
        store
            .worker_schedules()
            .await
            .expect("read")
            .into_iter()
            .collect::<std::collections::HashMap<_, _>>()
    };
    assert!(read().await.is_empty(), "no row until one is chosen");

    for (executor, schedule) in [
        (&ssh, WorkerSchedule::Always),
        (&ssh, own.clone()),
        (&remote, WorkerSchedule::Always),
        (&ExecutorRef::LocalFfmpeg, own.clone()),
    ] {
        store
            .set_worker_schedule(executor, schedule)
            .await
            .expect("saved");
    }
    let stored = read().await;
    assert_eq!(stored.len(), 3);
    assert_eq!(stored[&ssh], own);
    assert_eq!(stored[&remote], WorkerSchedule::Always);
    assert_eq!(stored[&ExecutorRef::LocalFfmpeg], own);

    store
        .set_worker_schedule(&ExecutorRef::LocalFfmpeg, WorkerSchedule::FollowInstance)
        .await
        .expect("saved");
    assert!(!read().await.contains_key(&ExecutorRef::LocalFfmpeg));

    // A mode this release does not know follows the instance.
    sqlx::query(
        "UPDATE transcode_worker_schedules SET mode = 'synthetic' WHERE executor_kind = 'worker'",
    )
    .execute(&pool)
    .await
    .expect("updated");
    assert_eq!(read().await[&remote], WorkerSchedule::FollowInstance);

    store.remove_ssh_host("h1").await.expect("host removed");
    assert_eq!(read().await.len(), 1, "the worker of the same id keeps its");
    workers.remove("h1").await.expect("worker removed");
    assert!(read().await.is_empty());

    for executor in [&ssh, &remote] {
        let gone = store
            .set_worker_schedule(executor, WorkerSchedule::Always)
            .await
            .expect_err("gone");
        assert!(gone.reason().is_some());
    }
    assert!(read().await.is_empty());
}
