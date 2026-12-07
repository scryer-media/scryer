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
        include_str!("../../../../scryer/src/db/migrations/0404_transcode_workers.sql"),
        include_str!("../../../../scryer/src/db/migrations/0407_transcode_worker_link.sql"),
        include_str!("../../../../scryer/src/db/migrations/0408_transcode_worker_parked_jobs.sql"),
        include_str!("../../../../scryer/src/db/migrations/0409_transcode_worker_capabilities.sql"),
        include_str!("../../../../scryer/src/db/migrations/0411_transcode_executors.sql"),
        include_str!("../../../../scryer/src/db/migrations/0412_transcode_ssh_host_probes.sql"),
        include_str!("../../../../scryer/src/db/migrations/0413_transcode_executor_threads.sql"),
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
    assert_eq!(clash.validation_reason(), Some(refusal::NAME_TAKEN));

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
    assert_eq!(missing.reason(), Some(refusal::NOT_FOUND));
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
    let worker_at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    workers
        .create(
            scryer_application::transcoding::workers::TranscodeWorker {
                id: "h1".to_string(),
                name: "Worker".to_string(),
                enrolment: scryer_application::transcoding::workers::WorkerEnrolment::Awaiting,
                enrolment_expires_at: Some(worker_at),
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
            },
            "synthetic-token-hash".to_string(),
        )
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
    assert_eq!(missing.reason(), Some(refusal::NOT_FOUND));
    let missing_worker = store
        .replace_storage_mappings(&worker, Vec::new())
        .await
        .expect_err("gone");
    assert_eq!(
        missing_worker.reason(),
        Some(scryer_application::transcoding::workers::refusal::NOT_FOUND)
    );
}

#[tokio::test]
async fn an_ssh_host_keeps_its_last_probe_until_it_is_removed() {
    use scryer_application::transcoding::ssh_hosts::executor::{ScratchCheck, SshProbeFacts};
    use scryer_application::transcoding::workers::capabilities::{
        WorkerCapabilities, WorkerFfmpegListing,
    };

    let (store, _workers, pool) = stores().await;
    store
        .create_ssh_host(host("probe-host-a", "Probe A", "proxy-a", true))
        .await
        .unwrap();
    store
        .create_ssh_host(host("probe-host-b", "Probe B", "proxy-a", true))
        .await
        .unwrap();
    let first = SshFfmpegProbe {
        probed_at: Utc.with_ymd_and_hms(2026, 2, 3, 4, 5, 6).unwrap(),
        reason: Some(refusal::FFMPEG_EXITED_NON_ZERO.to_string()),
        message: Some("ffmpeg exited with status 3".to_string()),
        facts: SshProbeFacts {
            exit_status: Some(3),
            ..SshProbeFacts::default()
        },
    };
    store
        .record_ssh_host_probe("probe-host-a", &first)
        .await
        .unwrap();
    let ids = vec![
        "probe-host-a".to_string(),
        "probe-host-b".to_string(),
        "probe-host-gone".to_string(),
    ];
    let read = store.ssh_host_probes(&ids).await.unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read["probe-host-a"], first);
    // A probe that did not run ffmpeg keeps no capabilities.
    assert!(
        store
            .ssh_host_probe_capabilities(&ids)
            .await
            .unwrap()
            .is_empty()
    );
    let mut capabilities = WorkerCapabilities::default();
    capabilities.ffmpeg.filters = vec!["synthetic_scale".to_string()];
    capabilities.ffmpeg.unavailable = vec![WorkerFfmpegListing::Protocols];

    let second = SshFfmpegProbe {
        probed_at: Utc.with_ymd_and_hms(2026, 2, 3, 5, 0, 0).unwrap(),
        reason: None,
        message: None,
        facts: SshProbeFacts {
            ffmpeg_version: Some("ffmpeg version synthetic".to_string()),
            scratch: ScratchCheck::Writable,
            capabilities: Some(capabilities.clone()),
            ..SshProbeFacts::default()
        },
    };
    store
        .record_ssh_host_probe("probe-host-a", &second)
        .await
        .unwrap();
    // The probe reads back without its capabilities, which are read apart.
    let mut without = second.clone();
    without.facts.capabilities = None;
    assert_eq!(
        store.ssh_host_probes(&ids).await.unwrap()["probe-host-a"],
        without
    );
    let read = store.ssh_host_probe_capabilities(&ids).await.unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read["probe-host-a"], capabilities);

    let unknown = store
        .record_ssh_host_probe("probe-host-gone", &second)
        .await
        .unwrap_err();
    assert_eq!(unknown.reason(), Some(refusal::NOT_FOUND));

    store.remove_ssh_host("probe-host-a").await.unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM transcode_ssh_host_probes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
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
    assert_eq!(missing.reason(), Some(refusal::NOT_FOUND));
}
