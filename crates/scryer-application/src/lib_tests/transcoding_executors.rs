use chrono::Utc;
use tokio::sync::Mutex as AsyncMutex;

use super::*;
use crate::transcoding::executors::{ExecutorRef, InMemoryTranscodeExecutorRepository};
use crate::transcoding::ssh_hosts::{
    DEFAULT_FFMPEG_PATH, TranscodeSshHostInput, refusal as ssh_refusal,
};
use crate::transcoding::storage_mappings::{StorageMappingInput, refusal as mapping_refusal};

/// SSH hosts reach these proxies; nothing connects anywhere.
#[derive(Default)]
struct Proxies(AsyncMutex<Vec<scryer_domain::ProxyConfig>>);

impl Proxies {
    async fn add(&self, id: &str, name: &str, kind: scryer_domain::ProxyProviderType, on: bool) {
        let now = Utc::now();
        self.0.lock().await.push(scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: id.to_string(),
            name: name.to_string(),
            provider_type: kind,
            protocol: None,
            // A started worker's session is refused on this machine at
            // once: these tests reach no host.
            base_url: "ssh://127.0.0.1:1".to_string(),
            request_timeout_seconds: 60,
            is_enabled: on,
            username_encrypted: Some("synthetic-user".to_string()),
            password_encrypted: None,
            remote_dns: false,
            private_key_encrypted: Some(
                scryer_tunnel::test_support::CLIENT_ED25519_PEM.to_string(),
            ),
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
        });
    }
}

#[async_trait::async_trait]
impl crate::ProxyConfigRepository for Proxies {
    async fn list(
        &self,
        provider_type: Option<scryer_domain::ProxyProviderType>,
    ) -> AppResult<Vec<scryer_domain::ProxyConfig>> {
        Ok(self
            .0
            .lock()
            .await
            .iter()
            .filter(|proxy| provider_type.is_none_or(|kind| proxy.provider_type == kind))
            .cloned()
            .collect())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::ProxyConfig>> {
        Ok(self.0.lock().await.iter().find(|p| p.id == id).cloned())
    }

    async fn create(
        &self,
        config: scryer_domain::ProxyConfig,
    ) -> AppResult<scryer_domain::ProxyConfig> {
        self.0.lock().await.push(config.clone());
        Ok(config)
    }

    async fn update(
        &self,
        config: scryer_domain::ProxyConfig,
    ) -> AppResult<scryer_domain::ProxyConfig> {
        let mut proxies = self.0.lock().await;
        let entry = proxies
            .iter_mut()
            .find(|p| p.id == config.id)
            .expect("known proxy");
        *entry = config.clone();
        Ok(config)
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.0.lock().await.retain(|p| p.id != id);
        Ok(())
    }

    async fn record_health(
        &self,
        _id: &str,
        _status: scryer_domain::ProxyHealthStatus,
        _error_message: Option<String>,
        _error_at: Option<chrono::DateTime<Utc>>,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn pin_host_key(
        &self,
        _id: &str,
        _fingerprint: &str,
        _pinned_at: chrono::DateTime<Utc>,
        _expected_updated_at: chrono::DateTime<Utc>,
    ) -> AppResult<bool> {
        Ok(true)
    }

    async fn clear_host_key(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }

    async fn count_solvers_reaching_through(&self, _id: &str, _enabled: bool) -> AppResult<u64> {
        Ok(0)
    }
}

struct Fixture {
    app: AppUseCase,
    admin: User,
    proxies: Arc<Proxies>,
}

async fn fixture() -> Fixture {
    let (base, admin) = bootstrap();
    let proxies = Arc::new(Proxies::default());
    proxies
        .add(
            "transcode-test-tunnel-a",
            "Tunnel A",
            scryer_domain::ProxyProviderType::SshTunnel,
            true,
        )
        .await;
    proxies
        .add(
            "transcode-test-tunnel-off",
            "Tunnel Off",
            scryer_domain::ProxyProviderType::SshTunnel,
            false,
        )
        .await;
    proxies
        .add(
            "http-proxy",
            "Plain HTTP",
            scryer_domain::ProxyProviderType::Http,
            true,
        )
        .await;
    let mut app =
        base.with_test_overrides(|services| services.with_proxy_config_store(proxies.clone()));
    app.services.config.transcode_executors = Arc::new(InMemoryTranscodeExecutorRepository::new());
    Fixture {
        app,
        admin,
        proxies,
    }
}

fn host_input(name: &str, proxy: &str) -> TranscodeSshHostInput {
    TranscodeSshHostInput {
        name: name.to_string(),
        proxy_config_id: proxy.to_string(),
        ffmpeg_path: None,
        worker_path: "/opt/synthetic/scryer-transcode-worker".to_string(),
        scratch_dir: "/var/tmp/scryer-scratch/".to_string(),
        is_enabled: true,
    }
}

fn reason(error: &AppError) -> &'static str {
    error.validation_reason().expect("coded refusal")
}

fn fact(error: &AppError, key: &str) -> Option<String> {
    error
        .refusal_facts()
        .iter()
        .find_map(|fact| match &fact.value {
            crate::RefusalFactValue::Text(value) if fact.key == key => Some(value.clone()),
            _ => None,
        })
}

#[tokio::test]
async fn an_ssh_host_is_created_with_defaults_and_listed_with_its_proxy() {
    let f = fixture().await;
    let view = f
        .app
        .create_transcode_ssh_host(
            &f.admin,
            host_input("  Render\u{7} box ", "transcode-test-tunnel-a"),
        )
        .await
        .expect("created");
    assert_eq!(view.host.name, "Render box");
    assert_eq!(view.host.ffmpeg_path, DEFAULT_FFMPEG_PATH);
    assert_eq!(view.host.scratch_dir, "/var/tmp/scryer-scratch");
    assert_eq!(view.proxy_name.as_deref(), Some("Tunnel A"));
    assert!(view.proxy_enabled);

    let listed = f
        .app
        .list_transcode_ssh_hosts(&f.admin)
        .await
        .expect("list");
    assert_eq!(listed, vec![view]);
}

#[tokio::test]
async fn ssh_host_settings_are_checked_with_codes() {
    let f = fixture().await;
    let refused = |input| {
        let app = f.app.clone();
        let admin = f.admin.clone();
        async move {
            app.create_transcode_ssh_host(&admin, input)
                .await
                .expect_err("refused")
        }
    };
    assert_eq!(
        reason(&refused(host_input(" ", "transcode-test-tunnel-a")).await),
        ssh_refusal::SshHostReason::NameRequired.code()
    );
    assert_eq!(
        reason(&refused(host_input(&"n".repeat(65), "transcode-test-tunnel-a")).await),
        ssh_refusal::SshHostReason::NameTooLong.code()
    );
    assert_eq!(
        reason(&refused(host_input("Box", " ")).await),
        ssh_refusal::SshHostReason::ProxyRequired.code()
    );
    assert_eq!(
        reason(&refused(host_input("Box", "no-such-proxy")).await),
        ssh_refusal::SshHostReason::ProxyNotFound.code()
    );
    assert_eq!(
        reason(&refused(host_input("Box", "http-proxy")).await),
        ssh_refusal::SshHostReason::ProxyNotSshTunnel.code()
    );
    assert_eq!(
        reason(&refused(host_input("Box", "transcode-test-tunnel-off")).await),
        ssh_refusal::SshHostReason::ProxyDisabled.code()
    );
    let mut relative_scratch = host_input("Box", "transcode-test-tunnel-a");
    relative_scratch.scratch_dir = "scratch".to_string();
    assert_eq!(
        reason(&refused(relative_scratch).await),
        ssh_refusal::SshHostReason::ScratchDirInvalid.code()
    );
    let mut no_scratch = host_input("Box", "transcode-test-tunnel-a");
    no_scratch.scratch_dir = String::new();
    assert_eq!(
        reason(&refused(no_scratch).await),
        ssh_refusal::SshHostReason::ScratchDirRequired.code()
    );
    let mut relative_ffmpeg = host_input("Box", "transcode-test-tunnel-a");
    relative_ffmpeg.ffmpeg_path = Some("bin/ffmpeg".to_string());
    assert_eq!(
        reason(&refused(relative_ffmpeg).await),
        ssh_refusal::SshHostReason::FfmpegPathInvalid.code()
    );

    // A disabled host may name a disabled proxy, and a Windows host is fine.
    let mut parked = host_input("Windows box", "transcode-test-tunnel-off");
    parked.is_enabled = false;
    parked.scratch_dir = "d:/Scratch".to_string();
    parked.ffmpeg_path = Some("C:\\Tools\\ffmpeg.exe".to_string());
    let view = f
        .app
        .create_transcode_ssh_host(&f.admin, parked)
        .await
        .expect("created");
    assert_eq!(view.host.scratch_dir, "D:\\Scratch");
    assert!(!view.proxy_enabled);

    let taken = f
        .app
        .create_transcode_ssh_host(
            &f.admin,
            host_input("windows BOX", "transcode-test-tunnel-a"),
        )
        .await
        .expect_err("taken");
    assert_eq!(reason(&taken), ssh_refusal::SshHostReason::NameTaken.code());
}

#[tokio::test]
async fn enabling_an_ssh_host_needs_its_proxy_on() {
    let f = fixture().await;
    let mut input = host_input("Box", "transcode-test-tunnel-off");
    input.is_enabled = false;
    let host = f
        .app
        .create_transcode_ssh_host(&f.admin, input)
        .await
        .expect("created")
        .host;
    let error = f
        .app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, true)
        .await
        .expect_err("refused");
    assert_eq!(
        reason(&error),
        ssh_refusal::SshHostReason::ProxyDisabled.code()
    );

    let updated = f
        .app
        .update_transcode_ssh_host(&f.admin, &host.id, {
            let mut input = host_input("Box renamed", "transcode-test-tunnel-a");
            input.is_enabled = false;
            input
        })
        .await
        .expect("updated");
    assert_eq!(updated.host.created_at, host.created_at);
    let enabled = f
        .app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, true)
        .await
        .expect("enabled");
    assert!(enabled.host.is_enabled);
    assert_eq!(enabled.host.name, "Box renamed");
}

#[tokio::test]
async fn a_proxy_an_ssh_host_uses_cannot_be_deleted_or_disabled() {
    let f = fixture().await;
    f.app
        .create_transcode_ssh_host(
            &f.admin,
            host_input("Render box", "transcode-test-tunnel-a"),
        )
        .await
        .expect("created");

    let error = f
        .app
        .delete_proxy_config(&f.admin, "transcode-test-tunnel-a")
        .await
        .expect_err("refused");
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::ProxyConfigUsedByTranscodeSshHosts)
    );
    assert_eq!(
        fact(
            &error,
            crate::error_reasons::integration::TRANSCODE_SSH_HOST_NAME_FACT
        )
        .as_deref(),
        Some("Render box")
    );
    assert_eq!(
        fact(
            &error,
            crate::error_reasons::integration::TRANSCODE_SSH_HOST_COUNT_FACT
        )
        .as_deref(),
        Some("1")
    );

    let error = f
        .app
        .update_proxy_config(
            &f.admin,
            crate::ProxyConfigUpdate {
                id: "transcode-test-tunnel-a".to_string(),
                is_enabled: Some(false),
                ..Default::default()
            },
        )
        .await
        .expect_err("refused");
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::ProxyConfigUsedByEnabledTranscodeSshHosts)
    );
    assert!(
        f.proxies
            .0
            .lock()
            .await
            .iter()
            .any(|p| p.id == "transcode-test-tunnel-a" && p.is_enabled)
    );
}

#[tokio::test]
async fn a_disabled_ssh_host_lets_its_proxy_be_disabled_but_not_deleted() {
    let f = fixture().await;
    let mut input = host_input("Idle box", "transcode-test-tunnel-a");
    input.is_enabled = false;
    f.app
        .create_transcode_ssh_host(&f.admin, input)
        .await
        .expect("created");
    f.app
        .update_proxy_config(
            &f.admin,
            crate::ProxyConfigUpdate {
                id: "transcode-test-tunnel-a".to_string(),
                is_enabled: Some(false),
                ..Default::default()
            },
        )
        .await
        .expect("disabled");
    let error = f
        .app
        .delete_proxy_config(&f.admin, "transcode-test-tunnel-a")
        .await
        .expect_err("refused");
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::ProxyConfigUsedByTranscodeSshHosts)
    );
}

#[tokio::test]
async fn storage_mappings_are_replaced_and_go_with_their_ssh_host() {
    let f = fixture().await;
    let host = f
        .app
        .create_transcode_ssh_host(&f.admin, host_input("Box", "transcode-test-tunnel-a"))
        .await
        .expect("created")
        .host;
    let executor = ExecutorRef::SshHost(host.id.clone());
    let saved = f
        .app
        .set_transcode_storage_mappings(
            &f.admin,
            &executor,
            vec![
                StorageMappingInput {
                    scryer_prefix: "/media/films/".to_string(),
                    host_prefix: "//nas-test/films".to_string(),
                },
                StorageMappingInput {
                    scryer_prefix: "/media/shows".to_string(),
                    host_prefix: "/mnt/shows".to_string(),
                },
            ],
        )
        .await
        .expect("saved");
    assert_eq!(saved[0].scryer_prefix, "/media/films");
    assert_eq!(saved[0].host_prefix, "\\\\nas-test\\films");
    assert_eq!(
        f.app
            .transcode_storage_mappings(&f.admin, &executor)
            .await
            .expect("read"),
        saved
    );

    let refused = f
        .app
        .set_transcode_storage_mappings(
            &f.admin,
            &executor,
            vec![StorageMappingInput {
                scryer_prefix: "media".to_string(),
                host_prefix: "/mnt".to_string(),
            }],
        )
        .await
        .expect_err("refused");
    assert_eq!(
        reason(&refused),
        mapping_refusal::StorageMappingReason::PathNotAbsolute.code()
    );
    assert_eq!(
        f.app
            .transcode_storage_mappings(&f.admin, &executor)
            .await
            .expect("read")
            .len(),
        2
    );

    f.app
        .remove_transcode_ssh_host(&f.admin, &host.id)
        .await
        .expect("removed");
    assert!(
        f.app
            .transcode_storage_mappings_for(&executor)
            .await
            .expect("read")
            .is_empty()
    );
    let missing = f
        .app
        .transcode_storage_mappings(&f.admin, &executor)
        .await
        .expect_err("gone");
    assert_eq!(
        missing.reason(),
        Some(ssh_refusal::SshHostReason::NotFound.code())
    );
}

#[tokio::test]
async fn mappings_for_an_unknown_worker_are_refused() {
    let f = fixture().await;
    let error = f
        .app
        .set_transcode_storage_mappings(
            &f.admin,
            &ExecutorRef::Worker("no-such-worker".to_string()),
            Vec::new(),
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error.reason(),
        Some(crate::transcoding::workers::refusal::WorkerReason::NotFound.code())
    );
}

#[cfg(unix)]
#[tokio::test]
async fn changing_an_ssh_host_wakes_the_dispatcher() {
    let f = fixture().await;
    let queue = f.app.transcode_queue();
    let host = f
        .app
        .create_transcode_ssh_host(&f.admin, host_input("Box", "transcode-test-tunnel-a"))
        .await
        .expect("created")
        .host;
    assert!(queue.take_ring().await, "a new host wakes the dispatcher");
    // Its worker, once kept running, wakes it too (it can take a job); the
    // two rings may have been taken as one.
    let worker = crate::transcoding::ssh_workers::executor_id(&host.id);
    settled_ssh_workers(&f.app, vec![worker]).await;
    let _ = queue.take_ring().await;
    assert!(!queue.take_ring().await);

    f.app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, false)
        .await
        .expect("disabled");
    assert!(
        queue.take_ring().await,
        "a host turned off gives its job back at the next pass"
    );

    f.app
        .update_transcode_ssh_host(
            &f.admin,
            &host.id,
            host_input("Box", "transcode-test-tunnel-a"),
        )
        .await
        .expect("updated");
    assert!(
        queue.take_ring().await,
        "a changed host wakes the dispatcher"
    );

    f.app
        .remove_transcode_ssh_host(&f.admin, &host.id)
        .await
        .expect("removed");
    assert!(
        queue.take_ring().await,
        "a removed host wakes the dispatcher"
    );
}

#[tokio::test]
async fn a_disabled_ssh_host_s_worker_is_not_started_and_a_host_turned_off_stops_it() {
    let f = fixture().await;
    let mut input = host_input("Box", "transcode-test-tunnel-a");
    input.is_enabled = false;
    let host = f
        .app
        .create_transcode_ssh_host(&f.admin, input)
        .await
        .expect("created")
        .host;
    let started = &f.app.transcode_queue().started;
    f.app.reconcile_ssh_workers().await.expect("reconciled");
    assert!(started.ids().is_empty(), "a disabled host runs nothing");

    // Turning the host on starts its worker, on a task of its own.
    f.app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, true)
        .await
        .expect("enabled");
    let worker = crate::transcoding::ssh_workers::executor_id(&host.id);
    crate::test_wait::wait_until("the host's worker to be kept running", || async {
        started.ids() == vec![worker.clone()]
    })
    .await;

    f.app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, false)
        .await
        .expect("disabled");
    crate::test_wait::wait_until("the host's worker to stop", || async {
        started.ids().is_empty()
    })
    .await;
}

/// Wait until the SSH hosts' workers kept running are `expected`, then
/// until every reconcile already asked for has run, and check they still
/// are: the order lock is fair, so taking it waits for those before it.
async fn settled_ssh_workers(app: &AppUseCase, expected: Vec<String>) {
    let started = &app.transcode_queue().started;
    crate::test_wait::wait_until("the hosts' workers to settle", || async {
        started.ids() == expected
    })
    .await;
    drop(started.ssh_reconcile.lock().await);
    assert_eq!(started.ids(), expected, "a late reconcile changed them");
}

#[tokio::test(start_paused = true)]
async fn concurrent_ssh_host_changes_end_as_the_last_one_left_them() {
    let f = fixture().await;
    let host = f
        .app
        .create_transcode_ssh_host(&f.admin, host_input("Box", "transcode-test-tunnel-a"))
        .await
        .expect("created")
        .host;
    let worker = crate::transcoding::ssh_workers::executor_id(&host.id);
    settled_ssh_workers(&f.app, vec![worker.clone()]).await;

    // Off and on in quick turns, each change reconciling on its own task:
    // the host ends off, so nothing runs.
    for enabled in [false, true, false, true, false] {
        f.app
            .set_transcode_ssh_host_enabled(&f.admin, &host.id, enabled)
            .await
            .expect("saved");
    }
    let extra = f.app.clone();
    let reconciling = tokio::spawn(async move { extra.reconcile_ssh_workers().await });
    settled_ssh_workers(&f.app, Vec::new()).await;
    reconciling.await.expect("joined").expect("reconciled");

    // On again, then removed while reconciles for the turn-on are still
    // waiting: none of them starts the removed host's worker again.
    f.app
        .set_transcode_ssh_host_enabled(&f.admin, &host.id, true)
        .await
        .expect("enabled");
    let extra = f.app.clone();
    let reconciling = tokio::spawn(async move { extra.reconcile_ssh_workers().await });
    f.app
        .remove_transcode_ssh_host(&f.admin, &host.id)
        .await
        .expect("removed");
    settled_ssh_workers(&f.app, Vec::new()).await;
    reconciling.await.expect("joined").expect("reconciled");
    assert!(f.app.transcode_queue().started.ids().is_empty());
}
