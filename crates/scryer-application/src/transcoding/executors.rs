//! The places a transcode pass can run: a remote worker, which connects to
//! Scryer over the worker link; an SSH host, which Scryer reaches through
//! one of its SSH tunnel proxies and runs ffmpeg on directly; or Scryer's own
//! machine, which runs the managed ffmpeg itself.
//!
//! Each executor runs one job at a time; [`ExecutorRef`] is the key that rule
//! is kept by, whichever kind the executor is.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tokio::sync::Mutex;

use crate::AppResult;
use crate::transcoding::ssh_hosts::executor::SshFfmpegProbe;
use crate::transcoding::ssh_hosts::{self, MAX_SSH_HOSTS, TranscodeSshHost};
use crate::transcoding::storage_mappings::StorageMapping;
use crate::transcoding::workers::WorkerCapabilities;

/// One executor, by kind and id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ExecutorRef {
    /// A transcode worker, by its id.
    Worker(String),
    /// An SSH transcode host, by its id.
    SshHost(String),
    /// The managed ffmpeg on Scryer's own machine. There is one per
    /// instance.
    LocalFfmpeg,
}

impl ExecutorRef {
    /// The kind as stored beside a storage mapping.
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Worker(_) => "worker",
            Self::SshHost(_) => "ssh_host",
            Self::LocalFfmpeg => "local_ffmpeg",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Worker(id) | Self::SshHost(id) => id,
            Self::LocalFfmpeg => crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID,
        }
    }
}

/// Storage for SSH hosts and for every executor's storage mappings.
/// A worker's mappings are deleted with the worker by the worker store; an
/// SSH host's with the host here.
#[async_trait]
pub trait TranscodeExecutorRepository: Send + Sync {
    /// Every SSH host, by name, at most [`MAX_SSH_HOSTS`].
    async fn list_ssh_hosts(&self) -> AppResult<Vec<TranscodeSshHost>>;
    async fn get_ssh_host(&self, id: &str) -> AppResult<Option<TranscodeSshHost>>;
    /// Store a new SSH host. Refuses a taken name and a full instance.
    async fn create_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()>;
    /// Replace an SSH host's settings. Refuses a taken name and an unknown id.
    async fn update_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()>;
    /// Turn an SSH host on or off. Refuses an unknown id.
    async fn set_ssh_host_enabled(
        &self,
        id: &str,
        enabled: bool,
        at: DateTime<Utc>,
    ) -> AppResult<()>;
    /// Set an SSH host's thread setting. Refuses an unknown id.
    async fn set_ssh_host_cpu_threads(
        &self,
        id: &str,
        threads: crate::transcoding::threads::ExecutorThreads,
    ) -> AppResult<()>;
    /// Delete an SSH host, its storage mappings and its last probe. Refuses
    /// an unknown id.
    async fn remove_ssh_host(&self, id: &str) -> AppResult<()>;
    /// The names of the SSH hosts reached through this proxy configuration,
    /// only enabled ones when `enabled_only`, by name.
    async fn ssh_host_names_using_proxy(
        &self,
        proxy_config_id: &str,
        enabled_only: bool,
    ) -> AppResult<Vec<String>>;

    /// The executor's storage mappings, in the order they were saved.
    async fn storage_mappings(&self, executor: &ExecutorRef) -> AppResult<Vec<StorageMapping>>;
    /// Replace all of the executor's storage mappings in one transaction.
    /// Refuses an executor that does not exist.
    async fn replace_storage_mappings(
        &self,
        executor: &ExecutorRef,
        mappings: Vec<StorageMapping>,
    ) -> AppResult<()>;

    /// Keep `probe` as the SSH host's last probe, replacing the one before.
    /// Refuses an unknown id.
    async fn record_ssh_host_probe(&self, id: &str, probe: &SshFfmpegProbe) -> AppResult<()>;
    /// The last probe of each of these SSH hosts that has one, by host id.
    /// The last probe of each of these SSH hosts that has one, by host id,
    /// without what the host's ffmpeg can do.
    async fn ssh_host_probes(&self, ids: &[String]) -> AppResult<HashMap<String, SshFfmpegProbe>>;
    /// What each of these SSH hosts' ffmpeg could do at its last probe, for
    /// the hosts whose probe ran ffmpeg, by host id.
    async fn ssh_host_probe_capabilities(
        &self,
        ids: &[String],
    ) -> AppResult<HashMap<String, WorkerCapabilities>>;
}

/// Executors kept in memory, for tests and an instance with no database. It
/// does not know the workers, so it takes mappings for any worker id.
#[derive(Default)]
pub struct InMemoryTranscodeExecutorRepository {
    hosts: Mutex<HashMap<String, TranscodeSshHost>>,
    mappings: Mutex<HashMap<ExecutorRef, Vec<StorageMapping>>>,
    probes: Mutex<HashMap<String, SshFfmpegProbe>>,
}

impl InMemoryTranscodeExecutorRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

fn name_clash(hosts: &HashMap<String, TranscodeSshHost>, host: &TranscodeSshHost) -> bool {
    let lower = host.name.to_lowercase();
    hosts
        .values()
        .any(|other| other.id != host.id && other.name.to_lowercase() == lower)
}

fn sorted_by_name(mut hosts: Vec<TranscodeSshHost>) -> Vec<TranscodeSshHost> {
    hosts.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    hosts
}

#[async_trait]
impl TranscodeExecutorRepository for InMemoryTranscodeExecutorRepository {
    async fn list_ssh_hosts(&self) -> AppResult<Vec<TranscodeSshHost>> {
        let hosts = self.hosts.lock().await;
        let mut list = sorted_by_name(hosts.values().cloned().collect());
        list.truncate(MAX_SSH_HOSTS);
        Ok(list)
    }

    async fn get_ssh_host(&self, id: &str) -> AppResult<Option<TranscodeSshHost>> {
        Ok(self.hosts.lock().await.get(id).cloned())
    }

    async fn create_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()> {
        let mut hosts = self.hosts.lock().await;
        if hosts.len() >= MAX_SSH_HOSTS {
            return Err(ssh_hosts::limit_reached());
        }
        if name_clash(&hosts, &host) {
            return Err(ssh_hosts::name_taken(&host.name));
        }
        hosts.insert(host.id.clone(), host);
        Ok(())
    }

    async fn update_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()> {
        let mut hosts = self.hosts.lock().await;
        if !hosts.contains_key(&host.id) {
            return Err(ssh_hosts::not_found(&host.id));
        }
        if name_clash(&hosts, &host) {
            return Err(ssh_hosts::name_taken(&host.name));
        }
        hosts.insert(host.id.clone(), host);
        Ok(())
    }

    async fn set_ssh_host_enabled(
        &self,
        id: &str,
        enabled: bool,
        at: DateTime<Utc>,
    ) -> AppResult<()> {
        let mut hosts = self.hosts.lock().await;
        let host = hosts.get_mut(id).ok_or_else(|| ssh_hosts::not_found(id))?;
        host.is_enabled = enabled;
        host.updated_at = at;
        Ok(())
    }

    async fn set_ssh_host_cpu_threads(
        &self,
        id: &str,
        threads: crate::transcoding::threads::ExecutorThreads,
    ) -> AppResult<()> {
        let mut hosts = self.hosts.lock().await;
        let host = hosts.get_mut(id).ok_or_else(|| ssh_hosts::not_found(id))?;
        host.cpu_threads = threads;
        Ok(())
    }

    async fn remove_ssh_host(&self, id: &str) -> AppResult<()> {
        if self.hosts.lock().await.remove(id).is_none() {
            return Err(ssh_hosts::not_found(id));
        }
        self.mappings
            .lock()
            .await
            .remove(&ExecutorRef::SshHost(id.to_string()));
        self.probes.lock().await.remove(id);
        Ok(())
    }

    async fn ssh_host_names_using_proxy(
        &self,
        proxy_config_id: &str,
        enabled_only: bool,
    ) -> AppResult<Vec<String>> {
        let hosts = self.hosts.lock().await;
        Ok(sorted_by_name(
            hosts
                .values()
                .filter(|host| host.proxy_config_id == proxy_config_id)
                .filter(|host| !enabled_only || host.is_enabled)
                .cloned()
                .collect(),
        )
        .into_iter()
        .map(|host| host.name)
        .collect())
    }

    async fn storage_mappings(&self, executor: &ExecutorRef) -> AppResult<Vec<StorageMapping>> {
        Ok(self
            .mappings
            .lock()
            .await
            .get(executor)
            .cloned()
            .unwrap_or_default())
    }

    async fn replace_storage_mappings(
        &self,
        executor: &ExecutorRef,
        mappings: Vec<StorageMapping>,
    ) -> AppResult<()> {
        if let ExecutorRef::SshHost(id) = executor
            && !self.hosts.lock().await.contains_key(id)
        {
            return Err(ssh_hosts::not_found(id));
        }
        if *executor == ExecutorRef::LocalFfmpeg {
            return Err(crate::transcoding::local_ffmpeg::no_storage_mappings());
        }
        let mut stored = self.mappings.lock().await;
        if mappings.is_empty() {
            stored.remove(executor);
        } else {
            stored.insert(executor.clone(), mappings);
        }
        Ok(())
    }

    async fn record_ssh_host_probe(&self, id: &str, probe: &SshFfmpegProbe) -> AppResult<()> {
        let hosts = self.hosts.lock().await;
        if !hosts.contains_key(id) {
            return Err(ssh_hosts::not_found(id));
        }
        self.probes
            .lock()
            .await
            .insert(id.to_string(), probe.clone());
        Ok(())
    }

    async fn ssh_host_probes(&self, ids: &[String]) -> AppResult<HashMap<String, SshFfmpegProbe>> {
        let probes = self.probes.lock().await;
        Ok(ids
            .iter()
            .filter_map(|id| {
                probes.get(id).map(|probe| {
                    let mut probe = probe.clone();
                    probe.facts.capabilities = None;
                    (id.clone(), probe)
                })
            })
            .collect())
    }

    async fn ssh_host_probe_capabilities(
        &self,
        ids: &[String],
    ) -> AppResult<HashMap<String, WorkerCapabilities>> {
        let probes = self.probes.lock().await;
        Ok(ids
            .iter()
            .filter_map(|id| {
                let capabilities = probes.get(id)?.facts.capabilities.clone()?;
                Some((id.clone(), capabilities))
            })
            .collect())
    }
}
