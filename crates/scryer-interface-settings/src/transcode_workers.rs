use async_graphql::{ComplexObject, Context, Enum, ID, Object, Result as GqlResult, SimpleObject};
use scryer_application::transcoding::workers::{
    self as domain,
    check_in::{
        FfmpegSource, ScratchWriteTest, WorkerDistribution, WorkerFfmpegBuild, WorkerRuntime,
    },
    listener::{LinkFailure, LinkListener},
    pairing::{PairingPlatform, WaitingPairing},
};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;

use crate::transcode_worker_capabilities::TranscodeWorkerCapabilitiesPayload;
use crate::transcode_worker_schedules::{
    TranscodeWorkerScheduleInput, TranscodeWorkerSchedulePayload,
};

/// A worker's state, from what Scryer has stored about it.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerStatusValue {
    /// Revoked; it can no longer connect.
    Revoked,
    /// Registered; its enrolment token has not been used yet.
    AwaitingEnrolment,
    /// Its enrolment token expired unused.
    EnrolmentExpired,
    /// Enrolled but it has not checked in.
    NeverConnected,
    /// It has checked in; see `lastSeenAt` and `connected`.
    Seen,
}

impl From<domain::WorkerStatus> for TranscodeWorkerStatusValue {
    fn from(value: domain::WorkerStatus) -> Self {
        match value {
            domain::WorkerStatus::Revoked => Self::Revoked,
            domain::WorkerStatus::AwaitingEnrolment => Self::AwaitingEnrolment,
            domain::WorkerStatus::EnrolmentExpired => Self::EnrolmentExpired,
            domain::WorkerStatus::NeverConnected => Self::NeverConnected,
            domain::WorkerStatus::Seen => Self::Seen,
        }
    }
}

/// Where a worker's version stands against the newest release.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerStandingValue {
    /// It has not reported a version.
    NotReported,
    /// Its link protocol is older than Scryer accepts; it needs an upgrade before it is used.
    Refused,
    /// Its oldest link protocol is newer than Scryer speaks; Scryer needs an upgrade before it is used.
    TooNew,
    /// The newest release is not known, so the version is not judged.
    LatestUnknown,
    /// At or ahead of the newest release.
    Current,
    /// A newer release exists; the worker is still used.
    Behind,
}

impl From<domain::WorkerVersionStanding> for TranscodeWorkerStandingValue {
    fn from(value: domain::WorkerVersionStanding) -> Self {
        match value {
            domain::WorkerVersionStanding::NotReported => Self::NotReported,
            domain::WorkerVersionStanding::Refused => Self::Refused,
            domain::WorkerVersionStanding::TooNew => Self::TooNew,
            domain::WorkerVersionStanding::LatestUnknown => Self::LatestUnknown,
            domain::WorkerVersionStanding::Current => Self::Current,
            domain::WorkerVersionStanding::Behind => Self::Behind,
        }
    }
}

/// How a worker runs.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerRuntimeValue {
    /// In a container.
    Container,
    /// Directly on its host.
    Native,
    /// Not reported.
    Unknown,
}

/// Which worker distribution it is.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerDistributionValue {
    /// The container with the worker, ffmpeg and the GPU libraries.
    Container,
    /// The worker binary with an ffmpeg the operator provides.
    Standalone,
    /// Not reported.
    Unknown,
}

/// The result of a worker's write test on its scratch folder.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerScratchTestValue {
    /// A file was written and read back.
    Passed,
    /// The write test failed.
    Failed,
    /// No test was reported.
    NotRun,
}

/// Where a worker's ffmpeg came from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerFfmpegSourceValue {
    /// Shipped in the container distribution.
    Bundled,
    /// A binary the operator named in the worker's settings.
    Operator,
    /// Found on the worker's search path.
    Path,
    /// Jellyfin's ffmpeg build.
    Jellyfin,
    /// Not reported, or a source this Scryer does not know.
    Unknown,
}

impl From<FfmpegSource> for TranscodeWorkerFfmpegSourceValue {
    fn from(value: FfmpegSource) -> Self {
        match value {
            FfmpegSource::Bundled => Self::Bundled,
            FfmpegSource::Operator => Self::Operator,
            FfmpegSource::Path => Self::Path,
            FfmpegSource::Jellyfin => Self::Jellyfin,
            FfmpegSource::Unknown => Self::Unknown,
        }
    }
}

/// Whose build a worker's ffmpeg is. Reading discs, drawing their menus and
/// making previews need Scryer's own build at a recent enough level.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerFfmpegBuildValue {
    /// Scryer's own build, recent enough for disc and menu work.
    Current,
    /// Scryer's own build, too old for disc and menu work.
    Outdated,
    /// A build that is not Scryer's: it does no disc or menu work.
    Outside,
    /// No ffmpeg was reported.
    Unknown,
}

impl From<WorkerFfmpegBuild> for TranscodeWorkerFfmpegBuildValue {
    fn from(value: WorkerFfmpegBuild) -> Self {
        match value {
            WorkerFfmpegBuild::Current => Self::Current,
            WorkerFfmpegBuild::Outdated => Self::Outdated,
            WorkerFfmpegBuild::Outside => Self::Outside,
            WorkerFfmpegBuild::Unknown => Self::Unknown,
        }
    }
}

/// What is known about the newest worker release.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerReleaseStateValue {
    /// No lookup has succeeded yet.
    Unknown,
    /// The worker repository has no published release.
    NoReleases,
    /// The newest release is known; see `latestVersion`.
    Known,
}

/// A worker's last check-in. Bounded on arrival; holds no paths, host names
/// or addresses.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCheckIn")]
pub struct TranscodeWorkerCheckInPayload {
    /// How the worker runs.
    runtime: TranscodeWorkerRuntimeValue,
    /// Which distribution it is.
    distribution: TranscodeWorkerDistributionValue,
    /// Operating system name.
    os_name: Option<String>,
    /// Operating system version.
    os_version: Option<String>,
    /// CPU architecture.
    architecture: Option<String>,
    /// CPU model.
    cpu_model: Option<String>,
    /// Logical CPU threads.
    cpu_threads: Option<i32>,
    /// Total memory in bytes.
    memory_total_bytes: Option<Long>,
    /// Scratch space size in bytes.
    scratch_total_bytes: Option<Long>,
    /// Free scratch space in bytes.
    scratch_free_bytes: Option<Long>,
    /// The scratch folder write test.
    scratch_write_test: TranscodeWorkerScratchTestValue,
    /// Whether free scratch space is below the worker's floor.
    scratch_below_floor: bool,
    /// Whether ffmpeg was found.
    ffmpeg_found: bool,
    /// The ffmpeg version.
    ffmpeg_version: Option<String>,
    /// Encoders the worker's ffmpeg offers.
    encoders_offered: Vec<String>,
    /// Hardware encoders that passed the worker's probe.
    hardware_encoders_passed: Vec<String>,
    /// Whether the worker takes only jobs that use a hardware encoder.
    hardware_only: bool,
    /// Stable health problem codes, prefixed `WORKER_`.
    health_problems: Vec<String>,
    /// Jobs the worker parked since its state folder was made. The ones
    /// Scryer holds are `TranscodeWorker.parkedJobCount`.
    parked_total: Long,
}

fn long(value: Option<u64>) -> Option<Long> {
    value.map(|value| Long(i64::try_from(value).unwrap_or(i64::MAX)))
}

impl From<domain::WorkerCheckIn> for TranscodeWorkerCheckInPayload {
    fn from(value: domain::WorkerCheckIn) -> Self {
        Self {
            runtime: match value.runtime {
                WorkerRuntime::Container => TranscodeWorkerRuntimeValue::Container,
                WorkerRuntime::Native => TranscodeWorkerRuntimeValue::Native,
                WorkerRuntime::Unknown => TranscodeWorkerRuntimeValue::Unknown,
            },
            distribution: match value.distribution {
                WorkerDistribution::Container => TranscodeWorkerDistributionValue::Container,
                WorkerDistribution::Standalone => TranscodeWorkerDistributionValue::Standalone,
                WorkerDistribution::Unknown => TranscodeWorkerDistributionValue::Unknown,
            },
            os_name: value.os_name,
            os_version: value.os_version,
            architecture: value.arch.name().map(str::to_string),
            cpu_model: value.cpu_model,
            cpu_threads: value
                .cpu_threads
                .map(|threads| i32::try_from(threads).unwrap_or(i32::MAX)),
            memory_total_bytes: long(value.memory_total_bytes),
            scratch_total_bytes: long(value.scratch_total_bytes),
            scratch_free_bytes: long(value.scratch_free_bytes),
            scratch_write_test: match value.scratch_write_test {
                ScratchWriteTest::Passed => TranscodeWorkerScratchTestValue::Passed,
                ScratchWriteTest::Failed => TranscodeWorkerScratchTestValue::Failed,
                ScratchWriteTest::NotRun => TranscodeWorkerScratchTestValue::NotRun,
            },
            scratch_below_floor: value.scratch_below_floor,
            ffmpeg_found: value.ffmpeg.found,
            ffmpeg_version: value.ffmpeg.version,
            encoders_offered: value.ffmpeg.encoders,
            hardware_encoders_passed: value.hardware_encoders_passed,
            hardware_only: value.hardware_only,
            health_problems: value
                .health_problems
                .iter()
                .map(|problem| problem.code().to_string())
                .collect(),
            parked_total: Long(i64::try_from(value.parked_total).unwrap_or(i64::MAX)),
        }
    }
}

/// A problem Scryer found in a worker's check-in, with the facts behind it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerProblem")]
pub struct TranscodeWorkerProblemPayload {
    /// Stable code, prefixed `WORKER_`.
    code: String,
    /// The ffmpeg release the worker reported, as `major.minor`; null when it
    /// reported none.
    ffmpeg_release: Option<String>,
    /// The oldest ffmpeg release Scryer uses, as `major.minor`.
    minimum_ffmpeg_release: String,
}

impl From<domain::WorkerProblem> for TranscodeWorkerProblemPayload {
    fn from(value: domain::WorkerProblem) -> Self {
        Self {
            code: value.code.code().to_string(),
            ffmpeg_release: value.ffmpeg_release.map(|release| release.to_string()),
            minimum_ffmpeg_release: value.minimum_ffmpeg_release.to_string(),
        }
    }
}

/// A registered transcode worker.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorker", complex)]
pub struct TranscodeWorkerPayload {
    /// Identifies the worker to the mutations; not for display.
    id: ID,
    /// The name an administrator gave it.
    name: String,
    /// Its state from stored facts.
    status: TranscodeWorkerStatusValue,
    /// Its version against the newest release.
    standing: TranscodeWorkerStandingValue,
    /// When it was registered.
    created_at: chrono::DateTime<chrono::Utc>,
    /// When its enrolment token stops working; null once enrolled.
    enrolment_expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When it was revoked.
    revoked_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When it last checked in or sent a heartbeat.
    last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Whether it is connected to Scryer now.
    connected: bool,
    /// Bytes of disc reads it keeps in its scratch folder, so that a read
    /// started again does not begin from nothing. They make way for a job
    /// that needs the room. 0 while it is not connected.
    scratch_kept_bytes: Long,
    /// The version it reported.
    worker_version: Option<String>,
    /// The link protocol version it reported.
    protocol_version: Option<Long>,
    /// Whether it reported a job in progress.
    busy: bool,
    /// Whether it may be given jobs; false while it is paused on its machine.
    /// A worker that may not stays listed; `problems`, `standing` and
    /// `status` say why.
    takes_jobs: bool,
    /// Problems Scryer found in its check-in. Its own reports are in
    /// `checkIn.healthProblems`.
    problems: Vec<TranscodeWorkerProblemPayload>,
    /// The release of the ffmpeg it chose, as `major.minor`; null when it
    /// reported none or the release could not be read.
    ffmpeg_release: Option<String>,
    /// Where the ffmpeg it chose came from.
    ffmpeg_source: TranscodeWorkerFfmpegSourceValue,
    /// Whether the ffmpeg it chose is Scryer's own build, recent enough for
    /// reading discs, drawing their menus and making previews.
    ffmpeg_build: TranscodeWorkerFfmpegBuildValue,
    /// Its last check-in.
    check_in: Option<TranscodeWorkerCheckInPayload>,
    /// Jobs it parked that wait for an administrator to release them; see
    /// `transcodeWorkerParkedJobs`.
    parked_job_count: i32,
    /// Whether the dispatcher may give it jobs: false once it holds more
    /// than three parked jobs, or after it failed five passes in a row
    /// across different jobs, until it checks in again. `takesJobs` covers
    /// its version and ffmpeg.
    accepts_dispatch: bool,
    /// Why `acceptsDispatch` is false, as a stable reason code
    /// (`TRANSCODE_WORKER_TOO_MANY_PARKED_JOBS`,
    /// `TRANSCODE_WORKER_PARKED_AFTER_FAILED_PASSES`); null when it is true.
    dispatch_refusal_reason: Option<String>,
    /// The CPU threads the worker gives a pass's software work.
    cpu_threads: crate::transcode_executors::TranscodeExecutorThreadsPayload,
    /// Capabilities read ahead for a list; `None` when not read.
    #[graphql(skip)]
    preloaded_capabilities: Option<Option<domain::WorkerCapabilities>>,
}

#[ComplexObject]
impl TranscodeWorkerPayload {
    /// When it may run jobs, and whether it may now.
    async fn schedule(&self, ctx: &Context<'_>) -> GqlResult<TranscodeWorkerSchedulePayload> {
        TranscodeWorkerSchedulePayload::load(ctx, self.id.to_string()).await
    }

    /// What its ffmpeg and hardware can do, as it reported at its last
    /// check-in: codecs, formats, filters, the ffmpeg build, GPUs and every
    /// hardware probe. Null before its first check-in that carried them.
    /// Read only when asked for.
    async fn capabilities(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Option<TranscodeWorkerCapabilitiesPayload>> {
        if let Some(preloaded) = &self.preloaded_capabilities {
            return Ok(preloaded.clone().map(Into::into));
        }
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = self.id.to_string();
        let mut found = app
            .transcode_worker_capabilities(&actor, std::slice::from_ref(&id))
            .await
            .map_err(to_gql_error)?;
        Ok(found.remove(&id).map(Into::into))
    }
}

impl From<domain::TranscodeWorkerView> for TranscodeWorkerPayload {
    fn from(value: domain::TranscodeWorkerView) -> Self {
        let dispatch_refusal_reason = value.dispatch_refusal_reason();
        let parked_job_count = i32::try_from(value.parked_jobs.unwrap_or(0)).unwrap_or(i32::MAX);
        let worker = value.worker;
        Self {
            id: ID(worker.id),
            name: worker.name,
            status: value.status.into(),
            standing: value.standing.into(),
            created_at: worker.created_at,
            enrolment_expires_at: worker.enrolment_expires_at,
            revoked_at: worker.revoked_at,
            last_seen_at: worker.last_heartbeat_at,
            connected: value.connected,
            scratch_kept_bytes: long(Some(value.scratch_kept_bytes)).unwrap_or(Long(0)),
            worker_version: worker.worker_version,
            protocol_version: worker.protocol_version.map(Long),
            busy: worker.current_run_id.is_some(),
            takes_jobs: value.takes_jobs,
            problems: value.problems.into_iter().map(Into::into).collect(),
            ffmpeg_release: worker.ffmpeg_release.map(|release| release.to_string()),
            ffmpeg_source: worker.ffmpeg_source.into(),
            ffmpeg_build: worker
                .check_in
                .as_ref()
                .map_or(WorkerFfmpegBuild::Unknown, |check_in| {
                    check_in.ffmpeg.build()
                })
                .into(),
            check_in: worker.check_in.map(Into::into),
            cpu_threads: worker.cpu_threads.into(),
            parked_job_count,
            accepts_dispatch: dispatch_refusal_reason.is_none(),
            dispatch_refusal_reason: dispatch_refusal_reason
                .map(|reason| reason.code().to_string()),
            preloaded_capabilities: None,
        }
    }
}

/// The registered workers and the newest release they are judged against.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkers")]
pub struct TranscodeWorkersPayload {
    /// Every worker, by name.
    workers: Vec<TranscodeWorkerPayload>,
    /// What is known about the newest worker release.
    latest_release_state: TranscodeWorkerReleaseStateValue,
    /// The newest worker release's version, when known.
    latest_version: Option<String>,
    /// The oldest link protocol version Scryer accepts.
    minimum_protocol_version: Long,
    /// The oldest ffmpeg release a worker may run and be given jobs, as
    /// `major.minor`.
    minimum_ffmpeg_release: String,
    /// The listener workers connect to.
    link: TranscodeWorkerLinkPayload,
}

/// Where the listener that transcode workers connect to stands.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerLinkState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerLinkStateValue {
    /// Not started: it starts when transcoding is first turned on.
    Off,
    /// Workers can connect.
    Listening,
    /// It could not start, or ended; `failure` says why.
    Failed,
}

/// Why Scryer does not listen for transcode workers.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    name = "TranscodeWorkerLinkFailure",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TranscodeWorkerLinkFailureValue {
    /// Another program has the port.
    PortInUse,
    /// The system does not let Scryer open the port.
    NotPermitted,
    /// The address to listen on is not one of the host's.
    AddressUnavailable,
    /// The environment's link settings cannot be used.
    SettingInvalid,
    /// Scryer's link key could not be loaded or created.
    IdentityUnavailable,
    /// The port could not be opened for another reason.
    NotOpened,
    /// The listener ended while Scryer runs.
    Stopped,
}

impl From<LinkFailure> for TranscodeWorkerLinkFailureValue {
    fn from(value: LinkFailure) -> Self {
        match value {
            LinkFailure::PortInUse => Self::PortInUse,
            LinkFailure::NotPermitted => Self::NotPermitted,
            LinkFailure::AddressUnavailable => Self::AddressUnavailable,
            LinkFailure::SettingInvalid => Self::SettingInvalid,
            LinkFailure::IdentityUnavailable => Self::IdentityUnavailable,
            LinkFailure::NotOpened => Self::NotOpened,
            LinkFailure::Stopped => Self::Stopped,
        }
    }
}

/// The listener that transcode workers connect to.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerLink")]
pub struct TranscodeWorkerLinkPayload {
    /// Whether workers can connect.
    state: TranscodeWorkerLinkStateValue,
    /// The TCP port it listens on, or could not open. Null while it is off,
    /// and when no port is known.
    port: Option<i32>,
    /// Why it does not listen; null unless it failed.
    failure: Option<TranscodeWorkerLinkFailureValue>,
}

impl From<LinkListener> for TranscodeWorkerLinkPayload {
    fn from(value: LinkListener) -> Self {
        let (state, port, failure) = match value {
            LinkListener::Off => (TranscodeWorkerLinkStateValue::Off, None, None),
            LinkListener::Listening { port } => {
                (TranscodeWorkerLinkStateValue::Listening, Some(port), None)
            }
            LinkListener::Failed { failure, port } => {
                (TranscodeWorkerLinkStateValue::Failed, port, Some(failure))
            }
        };
        Self {
            state,
            port: port.map(i32::from),
            failure: failure.map(Into::into),
        }
    }
}

impl From<domain::TranscodeWorkers> for TranscodeWorkersPayload {
    fn from(value: domain::TranscodeWorkers) -> Self {
        let (latest_release_state, latest_version) = match value.latest_release {
            domain::LatestWorkerRelease::Unknown => {
                (TranscodeWorkerReleaseStateValue::Unknown, None)
            }
            domain::LatestWorkerRelease::NoReleases => {
                (TranscodeWorkerReleaseStateValue::NoReleases, None)
            }
            domain::LatestWorkerRelease::Known(version) => (
                TranscodeWorkerReleaseStateValue::Known,
                Some(version.to_string()),
            ),
        };
        Self {
            workers: value.workers.into_iter().map(Into::into).collect(),
            latest_release_state,
            latest_version,
            minimum_protocol_version: Long(domain::MIN_LINK_PROTOCOL_VERSION),
            minimum_ffmpeg_release: domain::MIN_FFMPEG_RELEASE.to_string(),
            link: value.link.into(),
        }
    }
}

/// A job a worker parked: its passes kept failing in a way retrying does
/// not fix, so the worker stopped working on it. It stays until an
/// administrator releases it or the worker is removed.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerParkedJob")]
pub struct TranscodeWorkerParkedJobPayload {
    /// The worker holding it.
    worker_id: ID,
    /// The parked job.
    job_id: String,
    /// The run whose passes failed.
    run: Long,
    /// The worker's stable reason code: `WORKER_PANIC_LOOP`,
    /// `WORKER_CRASH_LOOP`, or `UNKNOWN` for one this Scryer does not know.
    reason: String,
    /// Failures in a row that parked it.
    strikes: i32,
    /// The last failure, as the worker reported it.
    error: String,
    /// When the worker parked it.
    parked_at: chrono::DateTime<chrono::Utc>,
    /// When Scryer received the report.
    received_at: chrono::DateTime<chrono::Utc>,
    /// What the job transcodes; null when the job or its title is gone.
    subject: Option<TranscodeJobSubjectPayload>,
}

/// What a transcode job transcodes, as people name it.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJobSubject")]
pub struct TranscodeJobSubjectPayload {
    /// The title's name.
    title_name: String,
    /// The episode's season number, for an episode.
    season_number: Option<String>,
    /// The episode's number, for an episode.
    episode_number: Option<String>,
}

impl From<scryer_application::transcoding::jobs::TranscodeJobSubject>
    for TranscodeJobSubjectPayload
{
    fn from(value: scryer_application::transcoding::jobs::TranscodeJobSubject) -> Self {
        Self {
            title_name: value.title_name,
            season_number: value.season_number,
            episode_number: value.episode_number,
        }
    }
}

impl From<domain::ParkedJob> for TranscodeWorkerParkedJobPayload {
    fn from(value: domain::ParkedJob) -> Self {
        Self {
            worker_id: ID(value.worker_id),
            job_id: value.job_id,
            run: Long(i64::from(value.run)),
            reason: value.reason,
            strikes: i32::try_from(value.strikes).unwrap_or(i32::MAX),
            error: value.error,
            parked_at: value.parked_at,
            received_at: value.received_at,
            subject: None,
        }
    }
}

/// A newly registered worker and its enrolment token.
#[derive(SimpleObject)]
pub struct RegisterTranscodeWorkerPayload {
    /// The worker, awaiting enrolment.
    worker: TranscodeWorkerPayload,
    /// The single-use enrolment token. Returned only here and never again;
    /// Scryer keeps only its hash.
    enrolment_token: String,
    /// What the worker is given to enrol: Scryer's link address, the
    /// fingerprint of its link key and the token. Null while the worker link
    /// is not listening. Returned only here and never again.
    enrolment_string: Option<String>,
}

/// What kind of machine a waiting worker says it runs on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerPlatformValue {
    /// Windows.
    Windows,
    /// macOS.
    Macos,
    /// Linux.
    Linux,
}

impl From<PairingPlatform> for TranscodeWorkerPlatformValue {
    fn from(value: PairingPlatform) -> Self {
        match value {
            PairingPlatform::Windows => Self::Windows,
            PairingPlatform::Macos => Self::Macos,
            PairingPlatform::Linux => Self::Linux,
        }
    }
}

/// A desktop transcode worker that asked to connect and waits for an
/// administrator to compare its code. Everything but the code is what the
/// worker says about itself.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerPairing")]
pub struct TranscodeWorkerPairingPayload {
    /// The pairing to approve or deny.
    id: ID,
    /// What the worker calls itself; null when it sent no name.
    name: Option<String>,
    /// What it runs on.
    platform: TranscodeWorkerPlatformValue,
    /// Its version.
    version: String,
    /// The network address the request came from.
    address: Option<String>,
    /// The six digits the worker shows as well. Approve only when they match.
    code: String,
    /// When it stops waiting.
    expires_at: chrono::DateTime<chrono::Utc>,
}

impl From<WaitingPairing> for TranscodeWorkerPairingPayload {
    fn from(value: WaitingPairing) -> Self {
        Self {
            id: ID(value.id),
            name: value.name,
            platform: value.platform.into(),
            version: value.version,
            address: value.address.map(|address| address.to_string()),
            code: value.code,
            expires_at: value.expires_at,
        }
    }
}

#[derive(Default)]
pub struct TranscodeWorkerQueries;

#[Object]
impl TranscodeWorkerQueries {
    /// Every registered transcode worker and the newest release, as last looked up.
    async fn transcode_workers(&self, ctx: &Context<'_>) -> GqlResult<TranscodeWorkersPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let workers = ctx.look_ahead().field("workers");
        let count_parked = workers.field("parkedJobCount").exists()
            || workers.field("acceptsDispatch").exists()
            || workers.field("dispatchRefusalReason").exists();
        let mut payload: TranscodeWorkersPayload = app
            .list_transcode_workers_with(&actor, count_parked)
            .await
            .map(Into::into)
            .map_err(to_gql_error)?;
        // One read for every worker's document, and only when asked for.
        if workers.field("capabilities").exists() {
            let ids = payload
                .workers
                .iter()
                .map(|worker| worker.id.to_string())
                .collect::<Vec<_>>();
            let mut found = app
                .transcode_worker_capabilities(&actor, &ids)
                .await
                .map_err(to_gql_error)?;
            for worker in &mut payload.workers {
                worker.preloaded_capabilities = Some(found.remove(worker.id.as_str()));
            }
        }
        Ok(payload)
    }

    /// The desktop workers waiting for an administrator to compare their code,
    /// oldest first; never more than eight. Needs the transcode worker admin
    /// permission. Changes ride on `transcodeWorkerPairingsChanged`.
    async fn transcode_worker_pairings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TranscodeWorkerPairingPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_transcode_worker_pairings(&actor)
            .await
            .map(|waiting| waiting.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// What one transcode worker's ffmpeg and hardware can do, as it
    /// reported at its last check-in. Null before its first check-in that
    /// carried them, and for a worker that is not registered.
    async fn transcode_worker_capabilities(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker whose capabilities to read.")] worker_id: ID,
    ) -> GqlResult<Option<TranscodeWorkerCapabilitiesPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let id = worker_id.to_string();
        let mut found = app
            .transcode_worker_capabilities(&actor, std::slice::from_ref(&id))
            .await
            .map_err(to_gql_error)?;
        Ok(found.remove(&id).map(Into::into))
    }

    /// A page of a transcode worker's parked jobs, newest first.
    async fn transcode_worker_parked_jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker whose parked jobs to list.")] worker_id: ID,
        #[graphql(desc = "At most this many; 50 when not given, and never more than 500.")]
        limit: Option<i32>,
        #[graphql(desc = "Skip this many first.", default = 0)] offset: i32,
    ) -> GqlResult<Vec<TranscodeWorkerParkedJobPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.map(|limit| usize::try_from(limit.max(1)).unwrap_or(1));
        let offset = usize::try_from(offset.max(0)).unwrap_or(0);
        let mut jobs: Vec<TranscodeWorkerParkedJobPayload> = app
            .list_transcode_worker_parked_jobs(&actor, worker_id.as_str(), limit, offset)
            .await
            .map(|jobs| jobs.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)?;
        // One lookup for the page, and only when asked for.
        if ctx.look_ahead().field("subject").exists() && !jobs.is_empty() {
            let ids: Vec<String> = jobs.iter().map(|job| job.job_id.clone()).collect();
            let mut subjects = app
                .transcode_job_subjects(&actor, &ids)
                .await
                .map_err(to_gql_error)?;
            for job in &mut jobs {
                job.subject = subjects.remove(&job.job_id).map(Into::into);
            }
        }
        Ok(jobs)
    }
}

#[derive(Default)]
pub struct TranscodeWorkerMutations;

#[Object]
impl TranscodeWorkerMutations {
    /// Register a transcode worker and issue its single-use enrolment token.
    /// The enrolment string names the host this request was made to, unless
    /// the environment names the address workers connect to.
    async fn register_transcode_worker(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker's name, at most 64 characters and unique ignoring case.")]
        name: String,
    ) -> GqlResult<RegisterTranscodeWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let registered = app
            .register_transcode_worker(
                &actor,
                &name,
                scryer_interface_core::request_host_from_ctx(ctx).as_deref(),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(RegisterTranscodeWorkerPayload {
            worker: registered.worker.into(),
            enrolment_token: registered.enrolment_token,
            enrolment_string: registered.enrolment_string,
        })
    }

    /// Approve a waiting desktop worker whose code matches: it is registered
    /// and can enrol, with the key the code was computed for and no other.
    async fn approve_transcode_worker_pairing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The pairing to approve.")] id: ID,
        #[graphql(
            desc = "The worker's name, at most 64 characters and unique ignoring case. Omit to use the name the worker sent; required when it sent none."
        )]
        name: Option<String>,
    ) -> GqlResult<TranscodeWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.approve_transcode_worker_pairing(&actor, id.as_str(), name.as_deref())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn a waiting desktop worker away.
    async fn deny_transcode_worker_pairing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The pairing to deny.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.deny_transcode_worker_pairing(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }

    /// Rename a transcode worker.
    async fn rename_transcode_worker(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker to rename.")] id: ID,
        #[graphql(desc = "The new name, at most 64 characters and unique ignoring case.")]
        name: String,
    ) -> GqlResult<TranscodeWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.rename_transcode_worker(&actor, id.as_str(), &name)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Revoke a transcode worker: its enrolment token stops working and its
    /// live connections end. The record is kept until it is removed.
    async fn revoke_transcode_worker(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker to revoke.")] id: ID,
    ) -> GqlResult<TranscodeWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.revoke_transcode_worker(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Set when a transcode worker may run jobs: on the instance's schedule,
    /// in its own weekly windows, or at any time. A pass running when its
    /// worker's window ends is paused, and the job goes on when a worker that
    /// can run it is allowed to. Disc reads keep to no schedule. Takes the
    /// permission that changing the worker takes.
    async fn set_transcode_worker_schedule(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker, by the `workerId` of its schedule.")] worker_id: ID,
        #[graphql(desc = "The schedule to give it.")] schedule: TranscodeWorkerScheduleInput,
    ) -> GqlResult<TranscodeWorkerSchedulePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let state = app
            .set_transcode_worker_schedule(&actor, worker_id.as_str(), schedule.into())
            .await
            .map_err(to_gql_error)?;
        Ok(TranscodeWorkerSchedulePayload::new(
            worker_id.to_string(),
            state,
        ))
    }

    /// Release a job a transcode worker parked: it no longer counts against
    /// the worker, and the worker may take it again. A connected worker is
    /// told now, one that is not when it next connects.
    async fn release_transcode_worker_parked_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker holding the job.")] worker_id: ID,
        #[graphql(desc = "The parked job to release.")] job_id: String,
    ) -> GqlResult<TranscodeWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.release_transcode_worker_parked_job(&actor, worker_id.as_str(), &job_id)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Remove a transcode worker's record. Its live connections end first.
    async fn remove_transcode_worker(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker to remove.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_transcode_worker(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(true)
    }
}
