use async_graphql::{
    ComplexObject, Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject,
};
use chrono::{DateTime, Utc};
use scryer_application::transcoding::executors::ExecutorRef;
use scryer_application::transcoding::local_ffmpeg::install::{
    InstallFailure, InstallPhase, InstallProgress, ManagedFfmpegStatus,
};
use scryer_application::transcoding::ssh_hosts::executor::{ScratchCheck, SshFfmpegProbe};
use scryer_application::transcoding::ssh_hosts::{TranscodeSshHostInput, TranscodeSshHostView};
use scryer_application::transcoding::storage_mappings::{StorageMapping, StorageMappingInput};
use scryer_application::transcoding::threads::{ExecutorThreads, ExecutorThreadsInput};
use scryer_application::transcoding::workers::WorkerCapabilities;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};

use crate::transcode_jobs::TranscodeJobFactPayload;
use crate::transcode_worker_capabilities::{
    TranscodeWorkerCapabilitiesPayload, TranscodeWorkerFfmpegListingValue,
};

/// Which kind of transcode executor.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeExecutorKindValue {
    /// A transcode worker, connected over the worker link.
    Worker,
    /// An SSH transcode host, reached through an SSH tunnel proxy.
    SshHost,
}

fn executor(kind: TranscodeExecutorKindValue, id: ID) -> ExecutorRef {
    match kind {
        TranscodeExecutorKindValue::Worker => ExecutorRef::Worker(id.to_string()),
        TranscodeExecutorKindValue::SshHost => ExecutorRef::SshHost(id.to_string()),
    }
}

/// How an executor's thread setting is chosen.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeThreadsModeValue {
    /// Each library on the executor chooses for itself.
    Automatic,
    /// At most `count` threads.
    Count,
}

/// The CPU threads an executor gives a pass's software work: decoding,
/// filters, and a software encoder. SVT-AV1 takes a level of parallelism
/// rather than a thread count, so for it the count is approximate.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeExecutorThreads")]
pub struct TranscodeExecutorThreadsPayload {
    /// Whether the count is chosen automatically or set.
    mode: TranscodeThreadsModeValue,
    /// The count, 1 to 1024; null when automatic.
    count: Option<i32>,
}

impl From<ExecutorThreads> for TranscodeExecutorThreadsPayload {
    fn from(threads: ExecutorThreads) -> Self {
        match threads {
            ExecutorThreads::Automatic => Self {
                mode: TranscodeThreadsModeValue::Automatic,
                count: None,
            },
            ExecutorThreads::Count(count) => Self {
                mode: TranscodeThreadsModeValue::Count,
                count: Some(i32::from(count)),
            },
        }
    }
}

/// The CPU threads to give an executor's software work.
#[derive(InputObject)]
pub struct TranscodeExecutorThreadsInput {
    /// Choose the count automatically, or use `count`.
    mode: TranscodeThreadsModeValue,
    /// With `COUNT`, the count, 1 to 1024; omitted with `AUTOMATIC`.
    count: Option<i32>,
}

impl From<TranscodeExecutorThreadsInput> for ExecutorThreadsInput {
    fn from(input: TranscodeExecutorThreadsInput) -> Self {
        Self {
            automatic: input.mode == TranscodeThreadsModeValue::Automatic,
            count: input.count.map(i64::from),
        }
    }
}

/// One storage mapping: a path prefix as Scryer sees it, and the same storage
/// as the executor sees it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeStorageMapping")]
pub struct TranscodeStorageMappingPayload {
    /// The prefix as Scryer sees it, written in its own style.
    scryer_prefix: String,
    /// The same storage as the executor sees it, POSIX or Windows.
    host_prefix: String,
}

impl From<StorageMapping> for TranscodeStorageMappingPayload {
    fn from(mapping: StorageMapping) -> Self {
        Self {
            scryer_prefix: mapping.scryer_prefix,
            host_prefix: mapping.host_prefix,
        }
    }
}

/// One storage mapping: the same storage as Scryer and the executor see it.
#[derive(InputObject)]
pub struct TranscodeStorageMappingInput {
    /// An absolute path prefix as Scryer sees it.
    scryer_prefix: String,
    /// An absolute path prefix on the executor: POSIX, a Windows drive path,
    /// or a UNC share.
    host_prefix: String,
}

/// What a probe learned about an SSH host's scratch folder.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeSshScratchCheckValue {
    /// The probe created an empty file in it and removed that file again.
    Writable,
    /// It is not a folder on the host.
    Missing,
    /// It is a folder, and no file could be created in it.
    NotWritable,
    /// Not checked: the probe stopped earlier, or the folder is a Windows
    /// path.
    NotChecked,
}

impl From<ScratchCheck> for TranscodeSshScratchCheckValue {
    fn from(value: ScratchCheck) -> Self {
        match value {
            ScratchCheck::Writable => Self::Writable,
            ScratchCheck::Missing => Self::Missing,
            ScratchCheck::NotWritable => Self::NotWritable,
            ScratchCheck::NotChecked => Self::NotChecked,
        }
    }
}

/// Where a probe's capabilities come from.
#[allow(clippy::large_enum_variant)]
enum ProbeCapabilities {
    /// In hand: from a probe that just ran, or read ahead for a list.
    Known(Option<WorkerCapabilities>),
    /// Kept beside this host's stored probe, read when asked for.
    Stored(String),
}

/// A probe of an SSH host: it runs `ffmpeg -version` and ffmpeg's listings
/// over SSH and checks the scratch folder.
pub struct TranscodeSshHostProbePayload {
    probe: SshFfmpegProbe,
    capabilities: ProbeCapabilities,
}

impl TranscodeSshHostProbePayload {
    /// A probe that just ran, with what it found.
    fn fresh(mut probe: SshFfmpegProbe) -> Self {
        let capabilities = ProbeCapabilities::Known(probe.facts.capabilities.take());
        Self {
            probe,
            capabilities,
        }
    }

    /// A host's stored probe, whose capabilities are read when asked for.
    fn stored(host_id: String, probe: SshFfmpegProbe) -> Self {
        Self {
            probe,
            capabilities: ProbeCapabilities::Stored(host_id),
        }
    }
}

/// What a probe of an SSH host found: whether it connected, its ffmpeg,
/// its scratch folder and whether it is ready for jobs. Whether the host
/// could open a forward is the host's `sourceForward`.
#[Object(name = "TranscodeSshHostProbe")]
impl TranscodeSshHostProbePayload {
    /// When the probe ran.
    async fn probed_at(&self) -> DateTime<Utc> {
        self.probe.probed_at
    }

    /// Whether every check passed.
    async fn ok(&self) -> bool {
        self.probe.ok()
    }

    /// The stable code of the first check that failed (a
    /// `TRANSCODE_SSH_HOST_*` reason); null when every check passed.
    async fn reason(&self) -> Option<&str> {
        self.probe.reason.as_deref()
    }

    /// The sentence for that failure.
    async fn message(&self) -> Option<&str> {
        self.probe.message.as_deref()
    }

    /// The first line `ffmpeg -version` printed.
    async fn ffmpeg_version(&self) -> Option<&str> {
        self.probe.facts.ffmpeg_version.as_deref()
    }

    /// The status ffmpeg exited with, when that was the failure.
    async fn exit_status(&self) -> Option<i64> {
        self.probe.facts.exit_status.map(i64::from)
    }

    /// The signal that ended ffmpeg, without the `SIG` prefix, when that was
    /// the failure.
    async fn signal(&self) -> Option<&str> {
        self.probe.facts.signal.as_deref()
    }

    /// The output bound a probe command went past, in bytes.
    async fn max_output_bytes(&self) -> Option<i64> {
        self.probe
            .facts
            .max_output_bytes
            .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX))
    }

    /// The time bound the probe went past, in seconds.
    async fn timeout_seconds(&self) -> Option<i64> {
        self.probe
            .facts
            .timeout_seconds
            .map(|seconds| i64::try_from(seconds).unwrap_or(i64::MAX))
    }

    /// Whether the probe created a file in the scratch folder and removed it
    /// again.
    async fn scratch_check(&self) -> TranscodeSshScratchCheckValue {
        self.probe.facts.scratch.into()
    }

    /// Whether a command ran on the host: the SSH session came up and the
    /// host answered.
    async fn connected(&self) -> bool {
        self.probe.facts.connected
    }

    /// Whether ffmpeg ran at the ffmpeg path and printed a version line.
    async fn ffmpeg_found(&self) -> bool {
        self.probe.facts.ffmpeg_version.is_some()
    }

    /// The video encoders the host's ffmpeg lists that a pass may name.
    async fn listed_video_encoders(&self) -> &[String] {
        &self.probe.facts.listed_video_encoders
    }

    /// The ffmpeg listings the probe could not read.
    async fn unavailable_listings(&self) -> Vec<TranscodeWorkerFfmpegListingValue> {
        self.probe
            .facts
            .unavailable_listings
            .iter()
            .copied()
            .map(Into::into)
            .collect()
    }

    /// The free bytes in the scratch folder's file system; null when not
    /// read.
    async fn scratch_free_bytes(&self) -> Option<i64> {
        self.probe
            .facts
            .readiness
            .scratch_free_bytes
            .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX))
    }

    /// The free bytes the scratch folder must keep for a run to start; null
    /// when the readiness checks did not run.
    async fn scratch_floor_bytes(&self) -> Option<i64> {
        self.probe
            .facts
            .readiness
            .scratch_floor_bytes
            .map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX))
    }

    /// Whether the readiness checks after the probe ran. They run only when
    /// the probe passed.
    async fn readiness_checked(&self) -> bool {
        self.probe.facts.readiness.checked
    }

    /// Whether every check the dispatcher makes before it gives the host a
    /// job passed.
    async fn ready(&self) -> bool {
        self.probe.ready()
    }

    /// The stable code of the first check that keeps the host from jobs (a
    /// `TRANSCODE_SSH_HOST_*` reason); null when the host is ready.
    async fn ready_reason(&self) -> Option<&str> {
        self.probe.ready_reason()
    }

    /// The sentence for that check.
    async fn ready_message(&self) -> Option<&str> {
        self.probe.ready_message()
    }

    /// What the host's ffmpeg can do, from a probe that ran it: its
    /// version, listings and encoder options. A listing that could not be
    /// read is named in `ffmpeg.unavailable`. No hardware is probed on an
    /// SSH host, so no hardware path is offered. Read only when asked for.
    async fn capabilities(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<TranscodeWorkerCapabilitiesPayload>> {
        let id = match &self.capabilities {
            ProbeCapabilities::Known(known) => return Ok(known.clone().map(Into::into)),
            ProbeCapabilities::Stored(id) => id,
        };
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let mut found = app
            .transcode_ssh_host_probe_capabilities(&actor, std::slice::from_ref(id))
            .await
            .map_err(to_gql_error)?;
        Ok(found.remove(id).map(Into::into))
    }
}

/// An SSH transcode host.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeSshHost", complex)]
pub struct TranscodeSshHostPayload {
    /// The host's id.
    id: ID,
    /// The host's name.
    name: String,
    /// The SSH tunnel proxy configuration the host is reached through.
    proxy_config_id: ID,
    /// That configuration's name; null when it no longer exists or is not an
    /// SSH tunnel.
    proxy_name: Option<String>,
    /// Whether that configuration is turned on.
    proxy_enabled: bool,
    /// The ffmpeg the host runs: a program name on its PATH, or an absolute
    /// path.
    ffmpeg_path: String,
    /// The folder on the host a pass writes its output to.
    scratch_dir: String,
    /// Whether jobs may run on the host.
    is_enabled: bool,
    /// When the host was registered.
    created_at: DateTime<Utc>,
    /// When the host's settings last changed.
    updated_at: DateTime<Utc>,
    /// The CPU threads the host gives a pass's software work.
    cpu_threads: TranscodeExecutorThreadsPayload,
    /// The last probe, read ahead for a list; `None` when not read.
    #[graphql(skip)]
    preloaded_probe: Option<Option<SshFfmpegProbe>>,
    /// Its capabilities, read ahead for a list; `None` when not read.
    #[graphql(skip)]
    preloaded_capabilities: Option<Option<WorkerCapabilities>>,
}

#[ComplexObject]
impl TranscodeSshHostPayload {
    /// The host's last probe; null before its first. Read only when asked
    /// for.
    async fn last_probe(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<TranscodeSshHostProbePayload>> {
        if let Some(preloaded) = &self.preloaded_probe {
            let id = self.id.to_string();
            return Ok(preloaded
                .clone()
                .map(|probe| match &self.preloaded_capabilities {
                    Some(capabilities) => TranscodeSshHostProbePayload {
                        probe,
                        capabilities: ProbeCapabilities::Known(capabilities.clone()),
                    },
                    None => TranscodeSshHostProbePayload::stored(id, probe),
                }));
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = self.id.to_string();
        let mut found = app
            .transcode_ssh_host_probes(&actor, std::slice::from_ref(&id))
            .await
            .map_err(to_gql_error)?;
        Ok(found
            .remove(&id)
            .map(|probe| TranscodeSshHostProbePayload::stored(id, probe)))
    }

    /// Why the host cannot open a forward on its loopback, from its last
    /// probe or run that tried one; null when it opened one, or has not
    /// tried since Scryer started. While this stands the host runs only jobs
    /// whose source is mapped on it.
    async fn source_forward(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<TranscodeSshHostConditionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = self.id.to_string();
        let mut found = app
            .transcode_ssh_host_forwards(&actor, std::slice::from_ref(&id))
            .await
            .map_err(to_gql_error)?;
        Ok(found
            .remove(&id)
            .map(|(reason, facts)| TranscodeSshHostConditionPayload {
                reason: reason.to_string(),
                facts: facts.into_iter().map(Into::into).collect(),
            }))
    }
}

/// A condition on an SSH transcode host, as a stable code and its facts.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeSshHostCondition")]
pub struct TranscodeSshHostConditionPayload {
    /// Stable `TRANSCODE_SSH_HOST_` reason code.
    reason: String,
    /// The facts behind it, such as `forwardCause` and `forwardAddress`.
    facts: Vec<TranscodeJobFactPayload>,
}

impl From<TranscodeSshHostView> for TranscodeSshHostPayload {
    fn from(view: TranscodeSshHostView) -> Self {
        let host = view.host;
        Self {
            id: host.id.into(),
            name: host.name,
            proxy_config_id: host.proxy_config_id.into(),
            proxy_name: view.proxy_name,
            proxy_enabled: view.proxy_enabled,
            ffmpeg_path: host.ffmpeg_path,
            scratch_dir: host.scratch_dir,
            is_enabled: host.is_enabled,
            created_at: host.created_at,
            updated_at: host.updated_at,
            cpu_threads: host.cpu_threads.into(),
            preloaded_probe: None,
            preloaded_capabilities: None,
        }
    }
}

/// The settings of an SSH transcode host.
#[derive(InputObject)]
pub struct TranscodeSshHostSettingsInput {
    /// At most 64 characters and unique ignoring case.
    name: String,
    /// An SSH tunnel proxy configuration. An enabled host needs it turned on.
    proxy_config_id: ID,
    /// A program name on the host's PATH, or an absolute path; `ffmpeg` when
    /// omitted or blank.
    ffmpeg_path: Option<String>,
    /// An absolute folder on the host.
    scratch_dir: String,
    /// Whether jobs may run on the host.
    is_enabled: bool,
}

impl From<TranscodeSshHostSettingsInput> for TranscodeSshHostInput {
    fn from(input: TranscodeSshHostSettingsInput) -> Self {
        Self {
            name: input.name,
            proxy_config_id: input.proxy_config_id.to_string(),
            ffmpeg_path: input.ffmpeg_path,
            scratch_dir: input.scratch_dir,
            is_enabled: input.is_enabled,
        }
    }
}

/// Where an install or update of the managed ffmpeg is.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeManagedFfmpegPhaseValue {
    /// Fetching and verifying the signed release manifest.
    Verifying,
    /// Downloading the archive.
    Downloading,
    /// Checking the archive and taking the binary out of it.
    Unpacking,
}

impl From<InstallPhase> for TranscodeManagedFfmpegPhaseValue {
    fn from(phase: InstallPhase) -> Self {
        match phase {
            InstallPhase::Verifying => Self::Verifying,
            InstallPhase::Downloading => Self::Downloading,
            InstallPhase::Unpacking => Self::Unpacking,
        }
    }
}

/// An install or update of the managed ffmpeg that is running.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpegProgress")]
pub struct TranscodeManagedFfmpegProgressPayload {
    /// The release being installed.
    version: String,
    /// What the install is doing.
    phase: TranscodeManagedFfmpegPhaseValue,
    /// Bytes of the archive downloaded so far.
    downloaded_bytes: i64,
    /// The archive's size; 0 until the manifest is read.
    total_bytes: i64,
}

impl From<InstallProgress> for TranscodeManagedFfmpegProgressPayload {
    fn from(progress: InstallProgress) -> Self {
        Self {
            version: progress.version,
            phase: progress.phase.into(),
            downloaded_bytes: i64::try_from(progress.downloaded_bytes).unwrap_or(i64::MAX),
            total_bytes: i64::try_from(progress.total_bytes).unwrap_or(i64::MAX),
        }
    }
}

/// The last install, update or check of the managed ffmpeg that failed.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpegFailure")]
pub struct TranscodeManagedFfmpegFailurePayload {
    /// A `TRANSCODE_LOCAL_FFMPEG_` reason code.
    code: String,
    /// For people.
    message: String,
    /// When it failed.
    at: DateTime<Utc>,
    /// The host's glibc version, beside `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`.
    host_glibc: Option<String>,
    /// The glibc version the build needs, beside
    /// `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`.
    required_glibc: Option<String>,
    /// The release the install or update was for; absent for a check of
    /// the latest release.
    version: Option<String>,
    /// The installed release that stays in use, beside
    /// `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`; absent when none
    /// is installed.
    kept_version: Option<String>,
    /// Why the new binary failed its check, beside
    /// `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`: a
    /// `TRANSCODE_LOCAL_FFMPEG_` reason code.
    check_reason: Option<String>,
}

impl From<InstallFailure> for TranscodeManagedFfmpegFailurePayload {
    fn from(failure: InstallFailure) -> Self {
        Self {
            code: failure.code.to_string(),
            message: failure.message,
            at: failure.at,
            host_glibc: failure.host_glibc,
            required_glibc: failure.required_glibc,
            version: failure.version,
            kept_version: failure.kept_version,
            check_reason: failure.check_reason,
        }
    }
}

/// Scryer's managed ffmpeg: what is installed, what an install or update
/// would take, and how the last one went. Progress, the last check and the
/// last failure are kept in memory and forgotten on restart.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpeg")]
pub struct TranscodeManagedFfmpegPayload {
    /// The release target of Scryer's platform; null where no build of
    /// Scryer's ffmpeg is made.
    target: Option<String>,
    /// The installed release; null when none is.
    installed_version: Option<String>,
    /// The installed binary.
    path: Option<String>,
    /// The installed release's binary is gone from the managed folder; an
    /// install or update puts it back.
    binary_missing: bool,
    /// The release an install takes.
    default_version: String,
    /// The newest published release, from the last lookup that succeeded.
    latest_version: Option<String>,
    /// The release an update would install; null when none is newer.
    update_version: Option<String>,
    /// Whether newer releases are installed without being asked.
    auto_update: bool,
    /// The install or update running; null when none is.
    progress: Option<TranscodeManagedFfmpegProgressPayload>,
    /// When the published releases were last looked up.
    last_checked_at: Option<DateTime<Utc>>,
    /// The last install, update or check that failed.
    last_failure: Option<TranscodeManagedFfmpegFailurePayload>,
    /// Whether Scryer's own ffmpeg takes transcode jobs. Off by default, and
    /// installing it never turns it on. It may be on before an install: it
    /// takes jobs once one is installed.
    enabled: bool,
    /// False on a host too small to transcode itself, where it cannot be
    /// turned on.
    available: bool,
}

impl From<ManagedFfmpegStatus> for TranscodeManagedFfmpegPayload {
    fn from(status: ManagedFfmpegStatus) -> Self {
        Self {
            target: status.target.map(str::to_string),
            installed_version: status.installed_version,
            path: status.path.map(|path| path.display().to_string()),
            binary_missing: status.binary_missing,
            default_version: status.default_version,
            latest_version: status.latest_version,
            update_version: status.update_version,
            auto_update: status.auto_update,
            progress: status.progress.map(Into::into),
            last_checked_at: status.last_checked_at,
            last_failure: status.last_failure.map(Into::into),
            enabled: status.enabled,
            available: status.available,
        }
    }
}

/// Scryer's own transcode worker, which runs while transcoding on this
/// machine is on and a managed ffmpeg is installed. Its encoders, hardware
/// and problems come from its check-in, as any worker's do.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeLocalWorker")]
pub struct TranscodeLocalWorkerPayload {
    /// Its worker record; null before it first started.
    worker: Option<crate::transcode_workers::TranscodeWorkerPayload>,
    /// How its last process ended, as a stable code
    /// (`TRANSCODE_LOCAL_WORKER_EXIT_*`); null before one ended. Kept in
    /// memory and forgotten on restart.
    last_exit_reason: Option<String>,
    /// When it is started again, while it waits after ending.
    restarting_at: Option<DateTime<Utc>>,
}

impl From<scryer_application::transcoding::workers::LocalWorkerStatus>
    for TranscodeLocalWorkerPayload
{
    fn from(status: scryer_application::transcoding::workers::LocalWorkerStatus) -> Self {
        Self {
            worker: status.worker.map(Into::into),
            last_exit_reason: status.last_exit_reason.map(str::to_string),
            restarting_at: status.restarting_at,
        }
    }
}

#[derive(Default)]
pub struct TranscodeExecutorQueries;

#[Object]
impl TranscodeExecutorQueries {
    /// Every SSH transcode host, by name.
    async fn transcode_ssh_hosts(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TranscodeSshHostPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let mut hosts: Vec<TranscodeSshHostPayload> = app
            .list_transcode_ssh_hosts(&actor)
            .await
            .map(|hosts| hosts.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)?;
        // One read for every host's last probe, and only when asked for.
        let last_probe = ctx.look_ahead().field("lastProbe");
        if last_probe.exists() {
            let ids = hosts
                .iter()
                .map(|host| host.id.to_string())
                .collect::<Vec<_>>();
            let mut found = app
                .transcode_ssh_host_probes(&actor, &ids)
                .await
                .map_err(to_gql_error)?;
            let mut capabilities = if last_probe.field("capabilities").exists() {
                Some(
                    app.transcode_ssh_host_probe_capabilities(&actor, &ids)
                        .await
                        .map_err(to_gql_error)?,
                )
            } else {
                None
            };
            for host in &mut hosts {
                host.preloaded_probe = Some(found.remove(host.id.as_str()));
                host.preloaded_capabilities = capabilities
                    .as_mut()
                    .map(|found| found.remove(host.id.as_str()));
            }
        }
        Ok(hosts)
    }

    /// One SSH transcode host's last probe; null before its first.
    async fn transcode_ssh_host_probe(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host.")] ssh_host_id: ID,
    ) -> GqlResult<Option<TranscodeSshHostProbePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = ssh_host_id.to_string();
        let mut found = app
            .transcode_ssh_host_probes(&actor, std::slice::from_ref(&id))
            .await
            .map_err(to_gql_error)?;
        Ok(found
            .remove(&id)
            .map(|probe| TranscodeSshHostProbePayload::stored(id, probe)))
    }

    /// Scryer's own transcode worker: its record, how it last ended and when
    /// it starts again. `localTranscodeWorkerChanged` says when to read it
    /// again.
    async fn transcode_local_worker(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeLocalWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_local_worker(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Scryer's managed ffmpeg. Reads the settings and memory only; it never
    /// looks a release up.
    async fn transcode_managed_ffmpeg(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_managed_ffmpeg_status(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// A transcode executor's storage mappings, in the order they were saved.
    async fn transcode_storage_mappings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Which kind of executor.")] executor_kind: TranscodeExecutorKindValue,
        #[graphql(desc = "The worker's or SSH host's id.")] executor_id: ID,
    ) -> GqlResult<Vec<TranscodeStorageMappingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_storage_mappings(&actor, &executor(executor_kind, executor_id))
            .await
            .map(|mappings| mappings.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }
}

#[derive(Default)]
pub struct TranscodeExecutorMutations;

#[Object]
impl TranscodeExecutorMutations {
    /// Replace all of a transcode executor's storage mappings; an empty list
    /// removes them. At most 64, each path absolute and at most 4096
    /// characters, and no Scryer prefix twice.
    async fn set_transcode_storage_mappings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Which kind of executor.")] executor_kind: TranscodeExecutorKindValue,
        #[graphql(desc = "The worker's or SSH host's id.")] executor_id: ID,
        #[graphql(desc = "The mappings, in the order to keep them.")] mappings: Vec<
            TranscodeStorageMappingInput,
        >,
    ) -> GqlResult<Vec<TranscodeStorageMappingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let inputs = mappings
            .into_iter()
            .map(|mapping| StorageMappingInput {
                scryer_prefix: mapping.scryer_prefix,
                host_prefix: mapping.host_prefix,
            })
            .collect();
        app.set_transcode_storage_mappings(&actor, &executor(executor_kind, executor_id), inputs)
            .await
            .map(|mappings| mappings.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// Set the CPU threads a transcode executor gives a pass's software
    /// work. Passes started afterwards carry it; a worker that does not read
    /// the setting runs its passes without it.
    async fn set_transcode_executor_threads(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Which kind of executor.")] executor_kind: TranscodeExecutorKindValue,
        #[graphql(desc = "The worker's or SSH host's id.")] executor_id: ID,
        #[graphql(desc = "The threads to give it.")] threads: TranscodeExecutorThreadsInput,
    ) -> GqlResult<TranscodeExecutorThreadsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_executor_threads(
            &actor,
            &executor(executor_kind, executor_id),
            threads.into(),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// Install Scryer's ffmpeg: download the default release of the
    /// scryer-ffmpeg fork from its GitHub releases, verify its signature and
    /// digests, and keep the binary in Scryer's managed folder. It runs in
    /// the background; `progress` and `lastFailure` follow it. Refused when
    /// one is installed, one is running, or no build is made for this
    /// platform.
    async fn install_transcode_managed_ffmpeg(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.install_transcode_managed_ffmpeg(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Look the newest release of Scryer's ffmpeg up now; an answer under a
    /// minute old is reused.
    async fn check_transcode_managed_ffmpeg_update(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.check_transcode_managed_ffmpeg_update(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Update Scryer's ffmpeg to `updateVersion`. It runs in the background;
    /// the installed binary stays in use until the new one is verified and
    /// in place, and stays installed if the update fails.
    async fn update_transcode_managed_ffmpeg(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_managed_ffmpeg(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn auto-update of Scryer's ffmpeg on or off. While on, Scryer looks
    /// the newest release up every few hours and installs it when it is
    /// newer.
    async fn set_transcode_managed_ffmpeg_auto_update(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Whether newer releases are installed without being asked.")]
        enabled: bool,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_managed_ffmpeg_auto_update(&actor, enabled)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn Scryer's own ffmpeg on or off as a transcode executor. Jobs
    /// dispatched afterwards see the change; turning it off puts a job it
    /// runs back in the queue. Refused with
    /// `TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL` when turned on on a small host.
    async fn set_transcode_local_ffmpeg_enabled(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Whether Scryer's own ffmpeg takes transcode jobs.")] enabled: bool,
    ) -> GqlResult<TranscodeManagedFfmpegPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_local_ffmpeg_enabled(&actor, enabled)
            .await
            .map_err(to_gql_error)?;
        app.transcode_managed_ffmpeg_status(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Register an SSH transcode host.
    async fn create_transcode_ssh_host(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The new host's settings.")] input: TranscodeSshHostSettingsInput,
    ) -> GqlResult<TranscodeSshHostPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.create_transcode_ssh_host(&actor, input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Replace an SSH transcode host's settings.
    async fn update_transcode_ssh_host(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host to change.")] id: ID,
        #[graphql(desc = "The host's new settings, replacing the old ones.")]
        input: TranscodeSshHostSettingsInput,
    ) -> GqlResult<TranscodeSshHostPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_ssh_host(&actor, id.as_str(), input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn an SSH transcode host on or off. Turning one on needs its proxy on.
    async fn set_transcode_ssh_host_enabled(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host to change.")] id: ID,
        #[graphql(desc = "Whether jobs may run on the host.")] enabled: bool,
    ) -> GqlResult<TranscodeSshHostPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_ssh_host_enabled(&actor, id.as_str(), enabled)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Probe an SSH transcode host now: connect through its proxy, run
    /// `ffmpeg -version` and its listings, check that the scratch folder
    /// takes a file (an empty file the probe creates and removes), then make
    /// the check the dispatcher makes before it gives the host a job: the
    /// scratch free space against the floor. `ready` and `readyReason` give
    /// the verdict. It also tries a port forward on the host's loopback and
    /// keeps what it found as the host's `sourceForward`; a host that cannot
    /// open one is still ready, for jobs whose source is mapped there. The
    /// result is kept as the host's `lastProbe` whatever it found; only an
    /// unknown host or an unusable proxy configuration is refused.
    async fn probe_transcode_ssh_host(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host to probe.")] id: ID,
    ) -> GqlResult<TranscodeSshHostProbePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.probe_transcode_ssh_host(&actor, id.as_str())
            .await
            .map(TranscodeSshHostProbePayload::fresh)
            .map_err(to_gql_error)
    }

    /// Remove an SSH transcode host, its storage mappings and its last probe.
    async fn remove_transcode_ssh_host(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host to remove.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_transcode_ssh_host(&actor, id.as_str())
            .await
            .map(|()| true)
            .map_err(to_gql_error)
    }
}
