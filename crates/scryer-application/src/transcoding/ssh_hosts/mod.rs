//! SSH transcode hosts: machines that run ffmpeg for Scryer with nothing of
//! Scryer's installed. Scryer reaches one through an SSH tunnel proxy
//! configuration the operator already keeps under proxy settings; the host
//! names that configuration and never copies its address, credentials or
//! host key.
//!
//! An SSH host is one executor, like a worker: it runs one job at a time,
//! keyed by [`ExecutorRef::SshHost`]. It may hold storage mappings, so a pass
//! reads its source from the host's own mount of Scryer's storage.
//!
//! [`SshTranscodeExecutor`] is the seam the executor is built behind;
//! [`executor::ProxySshTranscodeExecutor`] implements it, and
//! [`remote_ffmpeg::RemoteFfmpeg`] runs ffmpeg on a host.

pub mod dispatch;
pub mod executor;
pub mod host_ops;
pub mod readiness;
pub mod refusal;
pub mod remote_ffmpeg;
pub mod run;
pub mod session;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tracing::info;

use crate::transcoding::executors::ExecutorRef;
use crate::transcoding::storage_mappings::{AbsolutePath, StorageMapping};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The most SSH hosts an instance may hold.
pub const MAX_SSH_HOSTS: usize = 256;
/// The longest an SSH host's name may be, in characters.
pub const MAX_NAME_CHARS: usize = 64;
/// The longest an ffmpeg path may be, in characters.
pub const MAX_FFMPEG_PATH_CHARS: usize = 1024;
/// The longest a scratch folder may be, in characters.
pub const MAX_SCRATCH_DIR_CHARS: usize = 4096;
/// The ffmpeg a host runs when none is named: whatever its `PATH` finds.
pub const DEFAULT_FFMPEG_PATH: &str = "ffmpeg";

/// An SSH host as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeSshHost {
    pub id: String,
    pub name: String,
    /// The SSH tunnel proxy configuration the host is reached through.
    pub proxy_config_id: String,
    /// The ffmpeg to run: a bare program name found on the host's `PATH`, or
    /// an absolute path.
    pub ffmpeg_path: String,
    /// The absolute path of the host's `scryer-transcode-worker`; empty for
    /// a host saved before it was asked for, which runs nothing.
    pub worker_path: String,
    /// The folder on the host a pass writes its output to before Scryer
    /// takes it.
    pub scratch_dir: String,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The CPU threads the host gives a pass's software work.
    pub cpu_threads: crate::transcoding::threads::ExecutorThreads,
}

/// An SSH host as shown, with the proxy configuration it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeSshHostView {
    pub host: TranscodeSshHost,
    /// The proxy configuration's name; `None` when it no longer exists or is
    /// no longer an SSH tunnel.
    pub proxy_name: Option<String>,
    /// Whether that proxy configuration is turned on.
    pub proxy_enabled: bool,
}

/// An SSH host's settings as an operator sent them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeSshHostInput {
    pub name: String,
    pub proxy_config_id: String,
    /// `None` or blank runs [`DEFAULT_FFMPEG_PATH`].
    pub ffmpeg_path: Option<String>,
    /// The absolute path of the host's `scryer-transcode-worker`.
    pub worker_path: String,
    pub scratch_dir: String,
    pub is_enabled: bool,
}

pub fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(refusal::NOT_FOUND, format!("SSH transcode host {id}"))
}

pub fn name_taken(name: &str) -> AppError {
    AppError::validation_refused(
        refusal::NAME_TAKEN,
        format!("Another SSH transcode host is named {name:?}."),
    )
}

pub fn limit_reached() -> AppError {
    AppError::validation_refused_with_facts(
        refusal::LIMIT_REACHED,
        format!("At most {MAX_SSH_HOSTS} SSH transcode hosts can be registered."),
        vec![RefusalFact::new(
            refusal::MAX_SSH_HOSTS_FACT,
            MAX_SSH_HOSTS.to_string(),
        )],
    )
}

fn checked_name(name: &str) -> AppResult<String> {
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation_refused(
            refusal::NAME_REQUIRED,
            "An SSH transcode host needs a name.",
        ));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::validation_refused_with_facts(
            refusal::NAME_TOO_LONG,
            format!("An SSH transcode host's name is at most {MAX_NAME_CHARS} characters."),
            vec![RefusalFact::new(
                refusal::MAX_NAME_CHARS_FACT,
                MAX_NAME_CHARS.to_string(),
            )],
        ));
    }
    Ok(name)
}

/// The ffmpeg path as stored: blank becomes [`DEFAULT_FFMPEG_PATH`]; a bare
/// program name or an absolute path is kept as written.
pub fn checked_ffmpeg_path(path: Option<&str>) -> AppResult<String> {
    let path = path.map(str::trim).unwrap_or_default();
    if path.is_empty() {
        return Ok(DEFAULT_FFMPEG_PATH.to_string());
    }
    let invalid = || {
        AppError::validation_refused_with_facts(
            refusal::FFMPEG_PATH_INVALID,
            "The ffmpeg path must be a program name or an absolute path.",
            vec![RefusalFact::new(
                refusal::MAX_PATH_CHARS_FACT,
                MAX_FFMPEG_PATH_CHARS.to_string(),
            )],
        )
    };
    if path.chars().count() > MAX_FFMPEG_PATH_CHARS || path.chars().any(char::is_control) {
        return Err(invalid());
    }
    let bare = !path.contains(['/', '\\']) && !path.contains(':') && path != "." && path != "..";
    if bare || AbsolutePath::parse(path).is_ok() {
        return Ok(path.to_string());
    }
    Err(invalid())
}

/// The worker path as stored: an absolute POSIX or Windows path, written in
/// its own style. It is the first word of the command the host runs, so it
/// may not start with `-` or hold a control character.
pub fn checked_worker_path(path: &str) -> AppResult<String> {
    let path = path.trim();
    if path.is_empty() {
        return Err(AppError::validation_refused(
            refusal::WORKER_PATH_REQUIRED,
            "An SSH transcode host needs the path of its scryer-transcode-worker.",
        ));
    }
    let invalid = || {
        AppError::validation_refused_with_facts(
            refusal::WORKER_PATH_INVALID,
            "The worker path must be an absolute path on the host.",
            vec![RefusalFact::new(
                refusal::MAX_PATH_CHARS_FACT,
                MAX_FFMPEG_PATH_CHARS.to_string(),
            )],
        )
    };
    if path.chars().count() > MAX_FFMPEG_PATH_CHARS
        || path.starts_with('-')
        || path.chars().any(char::is_control)
    {
        return Err(invalid());
    }
    AbsolutePath::parse(path)
        .map(|path| path.render())
        .map_err(|_| invalid())
}

/// The scratch folder as stored: an absolute POSIX or Windows path, written
/// in its own style.
pub fn checked_scratch_dir(dir: &str) -> AppResult<String> {
    let dir = dir.trim();
    if dir.is_empty() {
        return Err(AppError::validation_refused(
            refusal::SCRATCH_DIR_REQUIRED,
            "An SSH transcode host needs a scratch folder.",
        ));
    }
    let invalid = || {
        AppError::validation_refused_with_facts(
            refusal::SCRATCH_DIR_INVALID,
            "The scratch folder must be an absolute path on the host.",
            vec![RefusalFact::new(
                refusal::MAX_PATH_CHARS_FACT,
                MAX_SCRATCH_DIR_CHARS.to_string(),
            )],
        )
    };
    if dir.chars().count() > MAX_SCRATCH_DIR_CHARS {
        return Err(invalid());
    }
    check_scratch_dir_characters(dir)?;
    AbsolutePath::parse(dir)
        .map(|path| path.render())
        .map_err(|_| invalid())
}

/// Refuses a scratch folder holding a character a pass would misread: `%`
/// (ffmpeg's segment template expands it) or a control character such as a
/// newline (the segment list is one file name per line). Checked when the
/// host is saved and again before anything runs in the folder.
pub fn check_scratch_dir_characters(dir: &str) -> AppResult<()> {
    if dir.chars().any(|c| c == '%' || c.is_control()) {
        return Err(AppError::validation_refused(
            refusal::SCRATCH_DIR_UNSAFE,
            "The scratch folder must not contain % or control characters.",
        ));
    }
    Ok(())
}

/// What an SSH pass is given: the host, and its storage mappings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshExecutorTarget {
    pub host: TranscodeSshHost,
    pub mappings: Vec<StorageMapping>,
}

/// The seam an SSH executor is built behind.
///
/// An implementation reaches the host through the proxy configuration the
/// host names, with that configuration's credentials and pinned host key,
/// and runs the host's ffmpeg there. It runs one pass per host at a time;
/// [`ExecutorRef::SshHost`] is the key for that rule, shared with workers.
#[async_trait]
pub trait SshTranscodeExecutor: Send + Sync {
    /// What a probe of the host's ffmpeg reports.
    type Probe: Send;
    /// One pass to run, as the job layer describes it.
    type Pass: Send;
    /// How a pass ended.
    type Outcome: Send;

    /// Probe this host's ffmpeg: run it, and report its version and what it
    /// can encode with. The only thing it writes on the host is one empty
    /// file in the scratch folder, which it removes again.
    async fn probe_ffmpeg(&self, target: &SshExecutorTarget) -> AppResult<Self::Probe>;

    /// Run one pass on this host. A pass whose source the host's mappings
    /// cover reads it from the host's mount after checking it against the
    /// source's content proof; otherwise it reads the source over the
    /// connection. Output goes under the host's scratch folder.
    async fn run_pass(
        &self,
        target: &SshExecutorTarget,
        pass: Self::Pass,
    ) -> AppResult<Self::Outcome>;
}

impl AppUseCase {
    async fn require_ssh_host_admin(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await
    }

    async fn transcode_ssh_host(&self, id: &str) -> AppResult<TranscodeSshHost> {
        self.services
            .config
            .transcode_executors
            .get_ssh_host(id)
            .await?
            .ok_or_else(|| not_found(id))
    }

    /// Check the proxy configuration an SSH host names: it exists, is an SSH
    /// tunnel, and is on when the host is. Call with the proxy assignment
    /// lock held, so it cannot change before the host is written.
    async fn check_ssh_host_proxy(&self, proxy_config_id: &str, enabled: bool) -> AppResult<()> {
        if proxy_config_id.is_empty() {
            return Err(AppError::validation_refused(
                refusal::PROXY_REQUIRED,
                "An SSH transcode host needs an SSH tunnel proxy to be reached through.",
            ));
        }
        let proxy = self
            .services
            .integrations
            .proxy_configs
            .get_for_edit(proxy_config_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::PROXY_NOT_FOUND,
                    format!("No proxy configuration has the id {proxy_config_id}."),
                )
            })?;
        if proxy.provider_type != scryer_domain::ProxyProviderType::SshTunnel {
            return Err(AppError::validation_refused(
                refusal::PROXY_NOT_SSH_TUNNEL,
                "An SSH transcode host is reached through an SSH tunnel proxy.",
            ));
        }
        if enabled && !proxy.is_enabled {
            return Err(AppError::validation_refused(
                refusal::PROXY_DISABLED,
                "An enabled SSH transcode host needs its SSH tunnel proxy turned on.",
            ));
        }
        Ok(())
    }

    /// Refuse to delete, or to disable, a proxy configuration an SSH
    /// transcode host is reached through, naming the first such host.
    /// Refusing rather than clearing the reference follows the indexer and
    /// download client guards: a host left with no way to reach it would
    /// fail every pass without saying why.
    pub(crate) async fn refuse_if_transcode_ssh_hosts_use(
        &self,
        proxy_config_id: &str,
        enabled_only: bool,
    ) -> AppResult<()> {
        let names = self
            .services
            .config
            .transcode_executors
            .ssh_host_names_using_proxy(proxy_config_id, enabled_only)
            .await?;
        let Some(first) = names.first() else {
            return Ok(());
        };
        let (reason, message) = if enabled_only {
            (
                crate::error_reasons::integration::PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS,
                format!(
                    "proxy config is how {} enabled SSH transcode host(s) are reached, {first:?} among them",
                    names.len()
                ),
            )
        } else {
            (
                crate::error_reasons::integration::PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS,
                format!(
                    "proxy config is how {} SSH transcode host(s) are reached, {first:?} among them",
                    names.len()
                ),
            )
        };
        Err(AppError::validation_refused_with_facts(
            reason,
            message,
            vec![
                RefusalFact::new(
                    crate::error_reasons::integration::TRANSCODE_SSH_HOST_NAME_FACT,
                    first.clone(),
                ),
                RefusalFact::new(
                    crate::error_reasons::integration::TRANSCODE_SSH_HOST_COUNT_FACT,
                    names.len().to_string(),
                ),
            ],
        ))
    }

    /// Every SSH host, by name, with the proxy configuration each names. One
    /// read of the SSH tunnel proxies serves the whole list.
    pub async fn list_transcode_ssh_hosts(
        &self,
        actor: &User,
    ) -> AppResult<Vec<TranscodeSshHostView>> {
        self.require_ssh_host_admin(actor).await?;
        let hosts = self
            .services
            .config
            .transcode_executors
            .list_ssh_hosts()
            .await?;
        if hosts.is_empty() {
            return Ok(Vec::new());
        }
        let proxies: std::collections::HashMap<String, (String, bool)> = self
            .services
            .integrations
            .proxy_configs
            .list(Some(scryer_domain::ProxyProviderType::SshTunnel))
            .await?
            .into_iter()
            .map(|proxy| (proxy.id, (proxy.name, proxy.is_enabled)))
            .collect();
        Ok(hosts
            .into_iter()
            .map(|host| {
                let proxy = proxies.get(&host.proxy_config_id);
                TranscodeSshHostView {
                    proxy_name: proxy.map(|(name, _)| name.clone()),
                    proxy_enabled: proxy.is_some_and(|(_, enabled)| *enabled),
                    host,
                }
            })
            .collect())
    }

    async fn transcode_ssh_host_view(
        &self,
        host: TranscodeSshHost,
    ) -> AppResult<TranscodeSshHostView> {
        let proxy = self
            .services
            .integrations
            .proxy_configs
            .get_for_edit(&host.proxy_config_id)
            .await?
            .filter(|proxy| proxy.provider_type == scryer_domain::ProxyProviderType::SshTunnel);
        Ok(TranscodeSshHostView {
            proxy_name: proxy.as_ref().map(|proxy| proxy.name.clone()),
            proxy_enabled: proxy.is_some_and(|proxy| proxy.is_enabled),
            host,
        })
    }

    pub async fn create_transcode_ssh_host(
        &self,
        actor: &User,
        input: TranscodeSshHostInput,
    ) -> AppResult<TranscodeSshHostView> {
        self.require_ssh_host_admin(actor).await?;
        self.ensure_transcoding_allowed()?;
        let name = checked_name(&input.name)?;
        let ffmpeg_path = checked_ffmpeg_path(input.ffmpeg_path.as_deref())?;
        let worker_path = checked_worker_path(&input.worker_path)?;
        let scratch_dir = checked_scratch_dir(&input.scratch_dir)?;
        let proxy_config_id = input.proxy_config_id.trim().to_string();
        let now = Utc::now();
        let host = TranscodeSshHost {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            proxy_config_id,
            ffmpeg_path,
            worker_path,
            scratch_dir,
            is_enabled: input.is_enabled,
            created_at: now,
            updated_at: now,
            cpu_threads: crate::transcoding::threads::ExecutorThreads::Automatic,
        };
        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        self.check_ssh_host_proxy(&host.proxy_config_id, host.is_enabled)
            .await?;
        self.services
            .config
            .transcode_executors
            .create_ssh_host(host.clone())
            .await?;
        drop(proxy_assignment);
        info!(ssh_host_id = %host.id, "registered an SSH transcode host");
        self.reconcile_ssh_workers_after_change().await;
        // The dispatcher acts on host changes at its next pass: wake it.
        self.ring_transcode_queue();
        self.transcode_ssh_host_view(host).await
    }

    /// Replace an SSH host's settings.
    pub async fn update_transcode_ssh_host(
        &self,
        actor: &User,
        id: &str,
        input: TranscodeSshHostInput,
    ) -> AppResult<TranscodeSshHostView> {
        self.require_ssh_host_admin(actor).await?;
        self.ensure_transcoding_allowed()?;
        let name = checked_name(&input.name)?;
        let ffmpeg_path = checked_ffmpeg_path(input.ffmpeg_path.as_deref())?;
        let worker_path = checked_worker_path(&input.worker_path)?;
        let scratch_dir = checked_scratch_dir(&input.scratch_dir)?;
        let proxy_config_id = input.proxy_config_id.trim().to_string();
        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        let stored = self.transcode_ssh_host(id).await?;
        self.check_ssh_host_proxy(&proxy_config_id, input.is_enabled)
            .await?;
        let host = TranscodeSshHost {
            name,
            proxy_config_id,
            ffmpeg_path,
            worker_path,
            scratch_dir,
            is_enabled: input.is_enabled,
            updated_at: Utc::now(),
            ..stored
        };
        self.services
            .config
            .transcode_executors
            .update_ssh_host(host.clone())
            .await?;
        drop(proxy_assignment);
        self.reconcile_ssh_workers_after_change().await;
        self.ring_transcode_queue();
        self.transcode_ssh_host_view(host).await
    }

    /// Turn an SSH host on or off. Turning one on needs its proxy on.
    pub async fn set_transcode_ssh_host_enabled(
        &self,
        actor: &User,
        id: &str,
        enabled: bool,
    ) -> AppResult<TranscodeSshHostView> {
        self.require_ssh_host_admin(actor).await?;
        // Turning a host off only stops; turning one on sets it up.
        if enabled {
            self.ensure_transcoding_allowed()?;
        }
        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        let mut host = self.transcode_ssh_host(id).await?;
        if enabled && !host.is_enabled {
            self.check_ssh_host_proxy(&host.proxy_config_id, true)
                .await?;
        }
        let now = Utc::now();
        self.services
            .config
            .transcode_executors
            .set_ssh_host_enabled(id, enabled, now)
            .await?;
        drop(proxy_assignment);
        self.reconcile_ssh_workers_after_change().await;
        // A host turned off gives its running job back at the next pass.
        self.ring_transcode_queue();
        host.is_enabled = enabled;
        host.updated_at = now;
        self.transcode_ssh_host_view(host).await
    }

    /// Remove an SSH host and its storage mappings.
    pub async fn remove_transcode_ssh_host(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_ssh_host_admin(actor).await?;
        self.services
            .config
            .transcode_executors
            .remove_ssh_host(id)
            .await?;
        // The host's worker goes with it.
        self.remove_ssh_worker_after_host_removed(id);
        info!(ssh_host_id = %id, "removed an SSH transcode host");
        self.ring_transcode_queue();
        Ok(())
    }

    /// Probe an SSH host now, with the readiness checks the dispatcher makes
    /// before it gives the host a job, and keep the result as its last
    /// probe. A probe that ran is kept and returned whatever it found; only
    /// an unknown host or a proxy configuration that cannot be used is
    /// refused. An ffmpeg an earlier Scryer left running is not touched, and
    /// no run folder is removed. Whether the host could open a forward is
    /// kept as its source forward, as a dispatcher probe keeps it.
    pub async fn probe_transcode_ssh_host(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<executor::SshFfmpegProbe> {
        self.require_ssh_host_admin(actor).await?;
        self.ensure_transcoding_allowed()?;
        let host = self.transcode_ssh_host(id).await?;
        let executor = executor::ProxySshTranscodeExecutor::new(
            self.services.integrations.proxy_configs.clone(),
        );
        let queue = self.transcode_queue();
        let floor = queue.ssh.scratch_floor();
        let checked = readiness::check_readiness(&executor, &host, floor).await?;
        queue.ssh.record_forward(&host.id, checked.forward);
        // A forward that opens again lets jobs that read their source over
        // the SSH connection go to the host.
        self.ring_transcode_queue();
        let probe = checked.probe;
        self.services
            .config
            .transcode_executors
            .record_ssh_host_probe(&host.id, &probe)
            .await?;
        info!(
            ssh_host_id = %host.id,
            reason = probe.ready_reason().unwrap_or("ready"),
            "probed an SSH transcode host"
        );
        Ok(probe)
    }

    /// Why each listed host cannot open a forward for reading a source over
    /// its SSH connection, while that stands. Such a host runs only jobs
    /// whose source is mapped on it. Read from this Scryer's memory of its
    /// last probe or run; a host absent from the map opened one, or has not
    /// tried since Scryer started.
    pub async fn transcode_ssh_host_forwards(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, (&'static str, Vec<RefusalFact>)>> {
        self.require_ssh_host_admin(actor).await?;
        let queue = self.transcode_queue();
        Ok(ids
            .iter()
            .filter_map(|id| {
                let hold = queue.ssh.forward_unavailable(id)?;
                Some((id.clone(), (hold.reason, hold.facts)))
            })
            .collect())
    }

    /// The last probe of each of these SSH hosts that has one, by host id.
    /// One read serves the whole list.
    pub async fn transcode_ssh_host_probes(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, executor::SshFfmpegProbe>> {
        self.require_ssh_host_admin(actor).await?;
        if ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        self.services
            .config
            .transcode_executors
            .ssh_host_probes(ids)
            .await
    }

    /// What each of these SSH hosts' ffmpeg could do at its last probe, by
    /// host id. One read serves the whole list.
    pub async fn transcode_ssh_host_probe_capabilities(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<
        std::collections::HashMap<
            String,
            crate::transcoding::workers::capabilities::WorkerCapabilities,
        >,
    > {
        self.require_ssh_host_admin(actor).await?;
        if ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        self.services
            .config
            .transcode_executors
            .ssh_host_probe_capabilities(ids)
            .await
    }

    /// What a pass on this SSH host is given. The caller decides what a
    /// disabled host means for it.
    pub async fn transcode_ssh_executor_target(&self, id: &str) -> AppResult<SshExecutorTarget> {
        let host = self.transcode_ssh_host(id).await?;
        let mappings = self
            .transcode_storage_mappings_for(&ExecutorRef::SshHost(host.id.clone()))
            .await?;
        Ok(SshExecutorTarget { host, mappings })
    }
}

#[cfg(test)]
mod tests;
