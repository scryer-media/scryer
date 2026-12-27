use crate::resolve::*;
use crate::transcode_worker_schedules::TranscodeWorkerSchedulePayload;
use crate::transcode_workers::TranscodeWorkerPayload;
use chrono::{DateTime, Utc};
use graphql_turbo::{
    ComplexObject, Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject,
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
    pub(crate) mode: TranscodeThreadsModeValue,
    /// The count, 1 to 1024; null when automatic.
    pub(crate) count: Option<i32>,
}

/// The CPU threads to give an executor's software work.
#[derive(InputObject)]
pub struct TranscodeExecutorThreadsInput {
    /// Choose the count automatically, or use `count`.
    pub(crate) mode: TranscodeThreadsModeValue,
    /// With `COUNT`, the count, 1 to 1024; omitted with `AUTOMATIC`.
    pub(crate) count: Option<i32>,
}

/// One storage mapping: a path prefix as Scryer sees it, and the same storage
/// as the executor sees it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeStorageMapping")]
pub struct TranscodeStorageMappingPayload {
    /// The prefix as Scryer sees it, written in its own style.
    pub(crate) scryer_prefix: String,
    /// The same storage as the executor sees it, POSIX or Windows.
    pub(crate) host_prefix: String,
}

/// One storage mapping: the same storage as Scryer and the executor see it.
#[derive(InputObject)]
pub struct TranscodeStorageMappingInput {
    /// An absolute path prefix as Scryer sees it.
    pub(crate) scryer_prefix: String,
    /// An absolute path prefix on the executor: POSIX, a Windows drive path,
    /// or a UNC share.
    pub(crate) host_prefix: String,
}

/// An SSH transcode host.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeSshHost", complex)]
pub struct TranscodeSshHostPayload {
    /// The host's id.
    pub(crate) id: ID,
    /// The host's name.
    pub(crate) name: String,
    /// The SSH tunnel proxy configuration the host is reached through.
    pub(crate) proxy_config_id: ID,
    /// That configuration's name; null when it no longer exists or is not an
    /// SSH tunnel.
    pub(crate) proxy_name: Option<String>,
    /// Whether that configuration is turned on.
    pub(crate) proxy_enabled: bool,
    /// The ffmpeg the host's worker runs: `ffmpeg` for the one shipped with
    /// the worker, or the absolute path of another, which is not supported
    /// and does no disc or menu work.
    pub(crate) ffmpeg_path: String,
    /// The absolute path of `scryer-transcode-worker` on the host, in the
    /// folder its release archive unpacks to: the worker runs the ffmpeg in
    /// the `ffmpeg` folder beside it.
    pub(crate) worker_path: String,
    /// The folder on the host a pass writes its output to.
    pub(crate) scratch_dir: String,
    /// Whether jobs may run on the host.
    pub(crate) is_enabled: bool,
    /// When the host was registered.
    pub(crate) created_at: DateTime<Utc>,
    /// When the host's settings last changed.
    pub(crate) updated_at: DateTime<Utc>,
    /// The CPU threads the host gives a pass's software work.
    pub(crate) cpu_threads: TranscodeExecutorThreadsPayload,
    /// The host's worker, read with every other host's when the list asks
    /// for it; `None` when not read.
    #[cfg(feature = "resolvers")]
    #[graphql(skip)]
    pub(crate) preloaded_worker: Option<Option<TranscodeWorkerView>>,
}

#[ComplexObject]
impl TranscodeSshHostPayload {
    /// When the host's worker may run jobs, and whether it may now. It is the
    /// host's own, there before the worker first starts.
    async fn schedule(&self, ctx: &Context<'_>) -> GqlResult<TranscodeWorkerSchedulePayload> {
        let worker_id = scryer_application::transcoding::ssh_workers::executor_id(self.id.as_str());
        TranscodeWorkerSchedulePayload::load(ctx, worker_id).await
    }

    /// The worker Scryer starts on the host, once it has started there:
    /// whether it is connected, its status and its check-in. Read only when
    /// asked for; the host list reads every host's in one go.
    async fn worker(&self, ctx: &Context<'_>) -> GqlResult<Option<TranscodeWorkerPayload>> {
        if let Some(preloaded) = &self.preloaded_worker {
            return Ok(preloaded.clone().map(Into::into));
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let mut workers = app
            .transcode_ssh_host_workers(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(workers.remove(self.id.as_str()).map(Into::into))
    }

    /// Why the host's worker last ended with a failure: a stable
    /// `TRANSCODE_SSH_WORKER_`, `TRANSCODE_STARTED_WORKER_` or
    /// `TRANSCODE_SSH_HOST_` code. Null after a clean end, or before its
    /// first run since Scryer started.
    async fn worker_exit_reason(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        let app = app_from_ctx(ctx)?;
        Ok(app
            .transcode_ssh_host_worker_state(self.id.as_str())
            .last_exit_reason
            .map(|reason| reason.code().to_string()))
    }

    /// That failure's sentence, for people; shown only when the code is not
    /// known.
    async fn worker_exit_message(&self, ctx: &Context<'_>) -> GqlResult<Option<String>> {
        let app = app_from_ctx(ctx)?;
        Ok(app
            .transcode_ssh_host_worker_state(self.id.as_str())
            .last_exit_message)
    }

    /// When Scryer starts the host's worker again, while it waits to.
    async fn worker_starting_again_at(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<DateTime<Utc>>> {
        let app = app_from_ctx(ctx)?;
        Ok(app
            .transcode_ssh_host_worker_state(self.id.as_str())
            .starting_again_at)
    }
}

/// The settings of an SSH transcode host.
#[derive(InputObject)]
pub struct TranscodeSshHostSettingsInput {
    /// At most 64 characters and unique ignoring case.
    pub(crate) name: String,
    /// An SSH tunnel proxy configuration. An enabled host needs it turned on.
    pub(crate) proxy_config_id: ID,
    /// The absolute path of an ffmpeg to use in place of the one shipped with
    /// the worker. Omitted, blank or `ffmpeg` uses the shipped one, which
    /// disc and menu work needs.
    pub(crate) ffmpeg_path: Option<String>,
    /// The absolute path of `scryer-transcode-worker` on the host.
    pub(crate) worker_path: String,
    /// An absolute folder on the host.
    pub(crate) scratch_dir: String,
    /// Whether jobs may run on the host.
    pub(crate) is_enabled: bool,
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

/// An install or update of the managed ffmpeg that is running.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpegProgress")]
pub struct TranscodeManagedFfmpegProgressPayload {
    /// The release being installed.
    pub(crate) version: String,
    /// What the install is doing.
    pub(crate) phase: TranscodeManagedFfmpegPhaseValue,
    /// Bytes of the archive downloaded so far.
    pub(crate) downloaded_bytes: i64,
    /// The archive's size; 0 until the manifest is read.
    pub(crate) total_bytes: i64,
}

/// The last install, update, check or removal of the managed ffmpeg or
/// worker that failed.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpegFailure")]
pub struct TranscodeManagedFfmpegFailurePayload {
    /// A `TRANSCODE_LOCAL_FFMPEG_` reason code; for the worker a
    /// `TRANSCODE_MANAGED_WORKER_` one.
    pub(crate) code: String,
    /// For people.
    pub(crate) message: String,
    /// When it failed.
    pub(crate) at: DateTime<Utc>,
    /// The host's glibc version, beside `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`.
    pub(crate) host_glibc: Option<String>,
    /// The glibc version the build needs, beside
    /// `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`.
    pub(crate) required_glibc: Option<String>,
    /// The release the install or update was for; absent for a check of
    /// the latest release.
    pub(crate) version: Option<String>,
    /// The installed release that stays in use, beside
    /// `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`; absent when none
    /// is installed.
    pub(crate) kept_version: Option<String>,
    /// Why the new binary failed its check, beside
    /// `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`: a
    /// `TRANSCODE_LOCAL_FFMPEG_` reason code.
    pub(crate) check_reason: Option<String>,
}

/// Scryer's managed ffmpeg: what is installed, what an install or update
/// would take, and how the last one went. Progress, the last check and the
/// last failure are kept in memory and forgotten on restart.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedFfmpeg")]
pub struct TranscodeManagedFfmpegPayload {
    /// The release target of Scryer's platform; null where no build of
    /// Scryer's ffmpeg is made.
    pub(crate) target: Option<String>,
    /// The installed release; null when none is.
    pub(crate) installed_version: Option<String>,
    /// The installed binary.
    pub(crate) path: Option<String>,
    /// The installed release's binary is gone from the managed folder; an
    /// install or update puts it back.
    pub(crate) binary_missing: bool,
    /// The release an install takes.
    pub(crate) default_version: String,
    /// Why the installed ffmpeg does no disc or menu work, as a stable code:
    /// `TRANSCODE_LOCAL_FFMPEG_OUTDATED` while it is below the level that
    /// work needs. It still encodes; installing or updating to
    /// `defaultVersion` clears it. Null otherwise.
    pub(crate) held_reason: Option<String>,
    /// The newest published release, from the last lookup that succeeded.
    pub(crate) latest_version: Option<String>,
    /// The release an update would install; null when none is newer.
    pub(crate) update_version: Option<String>,
    /// Whether newer releases are installed without being asked: one setting
    /// for the ffmpeg and the worker.
    pub(crate) auto_update: bool,
    /// The install or update running; null when none is.
    pub(crate) progress: Option<TranscodeManagedFfmpegProgressPayload>,
    /// When the published releases were last looked up.
    pub(crate) last_checked_at: Option<DateTime<Utc>>,
    /// The last install, update, check or removal that failed.
    pub(crate) last_failure: Option<TranscodeManagedFfmpegFailurePayload>,
    /// Whether transcoding on this machine is on; the same as
    /// `TranscodeLocal.enabled`.
    pub(crate) enabled: bool,
    /// Always true. Scryer 0.24.0 answered false on a host with little memory
    /// or few cores. `TranscodeLocal.available` says whether a build is made
    /// for the platform.
    pub(crate) available: bool,
}

/// The managed transcode worker Scryer installs and runs for "Transcode on
/// this machine": what is installed, what an install or update would take,
/// and how the last one went. Scryer installs it while transcoding on this
/// machine is on; local jobs wait until it is in place. Progress, the last
/// check and the last failure are kept in memory and forgotten on restart;
/// failures carry `TRANSCODE_MANAGED_WORKER_*` codes.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeManagedWorker")]
pub struct TranscodeManagedWorkerPayload {
    /// The release target of Scryer's platform; null where no build of the
    /// worker is made.
    pub(crate) target: Option<String>,
    /// The installed release; null when none is.
    pub(crate) installed_version: Option<String>,
    /// The installed binary.
    pub(crate) path: Option<String>,
    /// The installed release's binary, or the helper it runs beside itself,
    /// is gone from the managed folder; an install or update puts it back.
    pub(crate) binary_missing: bool,
    /// The release this build of Scryer is made against; an install takes
    /// it, and an older installed release is replaced by it.
    pub(crate) default_version: String,
    /// Why the installed worker is not started, as a stable code:
    /// `TRANSCODE_MANAGED_WORKER_OUTDATED` while it is older than
    /// `defaultVersion`. Installing `defaultVersion` clears it. Null when the
    /// installed worker is started.
    pub(crate) held_reason: Option<String>,
    /// The newest published release, from the last lookup that succeeded.
    pub(crate) latest_version: Option<String>,
    /// The release an update would install; null when none is newer.
    pub(crate) update_version: Option<String>,
    /// Whether newer releases are installed without being asked: one setting
    /// for the ffmpeg and the worker.
    pub(crate) auto_update: bool,
    /// The install or update running; null when none is.
    pub(crate) progress: Option<TranscodeManagedFfmpegProgressPayload>,
    /// When the published releases were last looked up.
    pub(crate) last_checked_at: Option<DateTime<Utc>>,
    /// The last install, update, check or removal that failed.
    pub(crate) last_failure: Option<TranscodeManagedFfmpegFailurePayload>,
}

/// "Transcode on this machine": one switch over the software Scryer installs
/// to run a transcode worker of its own, its ffmpeg and that worker. Turning
/// it on installs both and turning it off removes both; local jobs wait until
/// both are in place. `localTranscodeWorkerChanged` rings when an install or
/// a removal ends.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeLocal")]
pub struct TranscodeLocalPayload {
    /// Whether Scryer transcodes on its own machine. Off by default.
    pub(crate) enabled: bool,
    /// Whether newer releases of both are installed without being asked,
    /// while `enabled`. On by default.
    pub(crate) auto_update: bool,
    /// Whether a build of both is made for Scryer's platform; `enabled`
    /// cannot be turned on otherwise.
    pub(crate) available: bool,
    /// The ffmpeg: what is installed, and how its install goes.
    pub(crate) ffmpeg: TranscodeManagedFfmpegPayload,
    /// The transcode worker: what is installed, and how its install goes.
    pub(crate) worker: TranscodeManagedWorkerPayload,
    /// Whether the installed software is being removed after `enabled` was
    /// turned off. A removal that failed is in the `lastFailure` of the one
    /// it was for, and is tried again on its own.
    pub(crate) removing: bool,
}

/// Scryer's own transcode worker, which runs while transcoding on this
/// machine is on and the managed ffmpeg and worker are installed. Its encoders, hardware
/// and problems come from its check-in, as any worker's do.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeLocalWorker", complex)]
pub struct TranscodeLocalWorkerPayload {
    /// Its worker record; null before it first started.
    pub(crate) worker: Option<crate::transcode_workers::TranscodeWorkerPayload>,
    /// How its last process ended, as a stable code
    /// (`TRANSCODE_LOCAL_WORKER_EXIT_*`); null before one ended. Kept in
    /// memory and forgotten on restart.
    pub(crate) last_exit_reason: Option<String>,
    /// When it is started again, while it waits after ending.
    pub(crate) restarting_at: Option<DateTime<Utc>>,
}

#[ComplexObject]
impl TranscodeLocalWorkerPayload {
    /// When it may run jobs, and whether it may now. It is there before the
    /// worker first starts.
    async fn schedule(&self, ctx: &Context<'_>) -> GqlResult<TranscodeWorkerSchedulePayload> {
        let worker_id = scryer_application::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID;
        TranscodeWorkerSchedulePayload::load(ctx, worker_id.to_string()).await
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
        let hosts = app
            .list_transcode_ssh_hosts(&actor)
            .await
            .map_err(to_gql_error)?;
        let mut workers = if ctx.look_ahead().field("worker").exists() && !hosts.is_empty() {
            Some(
                app.transcode_ssh_host_workers(&actor)
                    .await
                    .map_err(to_gql_error)?,
            )
        } else {
            None
        };
        Ok(hosts
            .into_iter()
            .map(|view| {
                let worker = workers
                    .as_mut()
                    .map(|workers| workers.remove(view.host.id.as_str()));
                let mut payload = TranscodeSshHostPayload::from(view);
                payload.preloaded_worker = worker;
                payload
            })
            .collect())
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

    /// Transcoding on this machine: its switch, and the ffmpeg and worker it
    /// installs. Reads the settings and memory only; it never looks a release
    /// up.
    async fn transcode_local(&self, ctx: &Context<'_>) -> GqlResult<TranscodeLocalPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_local_status(&actor)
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

    /// Stop Scryer's own transcode worker and start it again at once. It is
    /// carried out in the background; `localTranscodeWorkerChanged` rings as
    /// it goes. A job the worker is running goes back to the queue and
    /// starts over. Refused when transcoding on this machine is off, or the
    /// managed worker or ffmpeg is not installed yet.
    async fn restart_transcode_local_worker(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeLocalWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.restart_transcode_local_worker(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn transcoding on this machine on or off. On installs Scryer's
    /// ffmpeg and its transcode worker, each verified against its signed
    /// release, where they are missing, too old or gone from disk; calling it
    /// again retries an install that failed. Off puts the jobs Scryer's own
    /// worker runs back in the queue, stops that worker, and removes both.
    /// Either goes on in the background; `progress`, `removing` and
    /// `lastFailure` follow it. Turning it on is refused where no build is
    /// made for the platform.
    async fn set_transcode_local_enabled(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Whether Scryer transcodes on its own machine.")] enabled: bool,
    ) -> GqlResult<TranscodeLocalPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_local_enabled(&actor, enabled)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn auto-update of Scryer's ffmpeg and transcode worker on or off.
    /// While it and transcoding on this machine are on, Scryer looks their
    /// newest releases up every few hours and installs the newer ones.
    async fn set_transcode_local_auto_update(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Whether newer releases are installed without being asked.")]
        enabled: bool,
    ) -> GqlResult<TranscodeLocalPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_transcode_local_auto_update(&actor, enabled)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Look the newest releases of Scryer's ffmpeg and transcode worker up
    /// now; an answer under a minute old is reused.
    async fn check_transcode_local_update(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<TranscodeLocalPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.check_transcode_local_update(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Update Scryer's ffmpeg and transcode worker, whichever has an
    /// `updateVersion` or is not in place. It runs in the background; what is
    /// installed stays in use until the new release is verified and in place,
    /// and stays installed if the update fails. Refused while transcoding on
    /// this machine is off, and when neither has anything to update.
    async fn update_transcode_local(&self, ctx: &Context<'_>) -> GqlResult<TranscodeLocalPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_transcode_local(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Install Scryer's ffmpeg: download the default release of the
    /// scryer-ffmpeg fork from its GitHub releases, verify its signature and
    /// digests, and keep the binary in Scryer's managed folder. It runs in
    /// the background; `progress` and `lastFailure` follow it. Refused when
    /// one is installed, one is running, transcoding on this machine is off,
    /// or no build is made for this platform.
    #[graphql(deprecation = "use setTranscodeLocalEnabled, which installs what is missing")]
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
    #[graphql(deprecation = "use checkTranscodeLocalUpdate")]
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
    /// in place, and stays installed if the update fails. Refused while
    /// transcoding on this machine is off.
    #[graphql(deprecation = "use updateTranscodeLocal")]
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

    /// Turn auto-update on or off, for Scryer's ffmpeg and transcode worker
    /// alike.
    #[graphql(deprecation = "use setTranscodeLocalAutoUpdate")]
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

    /// Turn transcoding on this machine on or off, as
    /// `setTranscodeLocalEnabled` does.
    #[graphql(deprecation = "use setTranscodeLocalEnabled")]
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

    /// Forget the key the SSH host's worker presented, so its next start
    /// keeps the key that worker presents then: after its state folder was
    /// lost or the host was rebuilt. Its live connection ends and its
    /// running job goes back to the queue.
    async fn reset_transcode_ssh_host_worker_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The SSH host whose worker's key to forget.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.reset_transcode_ssh_host_worker_key(&actor, id.as_str())
            .await
            .map(|()| true)
            .map_err(to_gql_error)
    }

    /// Remove an SSH transcode host, its storage mappings and its worker.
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
