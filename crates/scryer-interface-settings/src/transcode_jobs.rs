use async_graphql::{ComplexObject, Context, Enum, ID, Object, Result as GqlResult, SimpleObject};
use scryer_application::transcoding::jobs::{
    TranscodeExecutorKind, TranscodeJob, TranscodeJobQuery, TranscodeJobState, WaitingTranscodeJob,
};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
pub use scryer_interface_media::types::TranscodeJobFactPayload;
use scryer_interface_media::types::{
    FromApplication, JobSubjectPayload, JobTriggerSourceValue, Long,
};

use crate::transcode_records::TranscodeRecordPayload;

/// Where a transcode job is.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeJobState")]
pub enum TranscodeJobStateValue {
    /// Waiting for a worker, the schedule or the jobs ahead of it.
    Queued,
    /// Given to a worker. A worker that drops off leaves the job waiting for it.
    Running,
    /// Stopped by an administrator, a blocked schedule window or the pause
    /// switch; it goes back to the queue when resumed or allowed again.
    Paused,
    /// Every piece is in Scryer's scratch and they are being joined.
    Assembling,
    /// The joined file passed verification and is in the library. The
    /// `placedMediaFile` and `original` reason facts say which file it
    /// became and whether the original was kept or removed.
    Placed,
    /// Stopped by a failure; `reason` says why.
    Failed,
    /// Refused before it ran: the profile or the source cannot be served.
    Refused,
    /// Cancelled, by an administrator or because its source file was
    /// replaced, moved or deleted.
    Cancelled,
}

impl From<TranscodeJobState> for TranscodeJobStateValue {
    fn from(value: TranscodeJobState) -> Self {
        match value {
            TranscodeJobState::Queued => Self::Queued,
            TranscodeJobState::Running => Self::Running,
            TranscodeJobState::Paused => Self::Paused,
            TranscodeJobState::Assembling => Self::Assembling,
            TranscodeJobState::Placed => Self::Placed,
            TranscodeJobState::Failed => Self::Failed,
            TranscodeJobState::Refused => Self::Refused,
            TranscodeJobState::Cancelled => Self::Cancelled,
        }
    }
}

impl From<TranscodeJobStateValue> for TranscodeJobState {
    fn from(value: TranscodeJobStateValue) -> Self {
        match value {
            TranscodeJobStateValue::Queued => Self::Queued,
            TranscodeJobStateValue::Running => Self::Running,
            TranscodeJobStateValue::Paused => Self::Paused,
            TranscodeJobStateValue::Assembling => Self::Assembling,
            TranscodeJobStateValue::Placed => Self::Placed,
            TranscodeJobStateValue::Failed => Self::Failed,
            TranscodeJobStateValue::Refused => Self::Refused,
            TranscodeJobStateValue::Cancelled => Self::Cancelled,
        }
    }
}

/// What runs a transcode job's ffmpeg.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeExecutor")]
pub enum TranscodeExecutorValue {
    /// Scryer's own managed ffmpeg.
    ScryerFfmpeg,
    /// An SSH transcode host.
    SshHost,
    /// An enrolled remote worker, over the worker link.
    RemoteWorker,
}

impl From<TranscodeExecutorKind> for TranscodeExecutorValue {
    fn from(value: TranscodeExecutorKind) -> Self {
        match value {
            TranscodeExecutorKind::ScryerFfmpeg => Self::ScryerFfmpeg,
            TranscodeExecutorKind::SshHost => Self::SshHost,
            TranscodeExecutorKind::RemoteWorker => Self::RemoteWorker,
        }
    }
}

/// Something a transcode job's output will not carry from its source. It
/// does not stop the job.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJobNotice")]
pub struct TranscodeJobNoticePayload {
    /// Stable code, prefixed `TRANSCODE_PLAN_`.
    code: String,
    /// The facts behind it.
    facts: Vec<TranscodeJobFactPayload>,
}

impl From<scryer_application::transcoding::jobs::notice::PlanNotice> for TranscodeJobNoticePayload {
    fn from(notice: scryer_application::transcoding::jobs::notice::PlanNotice) -> Self {
        Self {
            code: notice.code,
            facts: notice
                .facts
                .into_iter()
                .map(|fact| TranscodeJobFactPayload {
                    key: fact.key,
                    value: fact.value,
                    values: fact.values,
                })
                .collect(),
        }
    }
}

/// A transcode job: one media file encoded with one transcode profile.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJob")]
pub struct TranscodeJobPayload {
    /// The job's id.
    id: ID,
    /// The media file being encoded; null for a job that copies a disc
    /// folder for an import.
    media_file_id: Option<ID>,
    /// The held import whose disc folder the job copies into one file;
    /// null for a media file's job.
    import_id: Option<ID>,
    /// The title the media file belongs to.
    title_id: ID,
    /// The episode the media file belongs to; null for a movie.
    episode_id: Option<ID>,
    /// The transcode profile the job was planned from.
    profile_id: ID,
    /// The revision of the transcode profile the job was planned from.
    profile_revision: Long,
    /// The kind of executor the job was last given to; null until it first
    /// starts.
    executor: Option<TranscodeExecutorValue>,
    /// Where the job is.
    state: TranscodeJobStateValue,
    /// The worker the job is given to, while it has one.
    worker_id: Option<ID>,
    /// The current run; 0 until the job first starts.
    run: Long,
    /// Runs that ended in a failure a new run may get past.
    failed_runs: i32,
    /// Encoded video segments of the current run Scryer holds.
    confirmed_segments: i32,
    /// The source file's size in bytes when the job was queued.
    source_size: Long,
    /// The joined file's size in bytes, once assembled.
    output_size: Option<Long>,
    /// BLAKE3 of the joined file, hex, once assembled.
    output_blake3: Option<String>,
    /// Stable code, prefixed `TRANSCODE_JOB_`: why the job failed, was
    /// refused, is paused or is waiting. A queued job whose last run an SSH
    /// host could not start or lost carries that run's code, prefixed
    /// `TRANSCODE_SSH_HOST_`, with its facts and detail, until its next run
    /// starts.
    reason: Option<String>,
    /// The facts behind the reason.
    reason_facts: Vec<TranscodeJobFactPayload>,
    /// Runs lost in a row to their host or connection without new finished
    /// segments; the job fails with `TRANSCODE_JOB_RUNS_KEPT_BEING_LOST`
    /// when this reaches the limit.
    lost_runs: i32,
    /// Times Scryer stopped without a clean shutdown while it ran part of
    /// this job itself. A few are let pass under each part; one more fails
    /// the job with `TRANSCODE_JOB_DIED_WITH_SCRYER`.
    scryer_deaths: i32,
    /// What the output will not carry from the source.
    notices: Vec<TranscodeJobNoticePayload>,
    /// The last error as ffmpeg or the worker reported it, for people to read.
    detail: Option<String>,
    /// How the pass that failed the job ended, when a pass did: the
    /// worker's end code (`PASS_FFMPEG_FAILED`, `PASS_STALLED` and the rest).
    failure_pass_end: Option<String>,
    /// ffmpeg's exit status in the pass that failed the job, when it exited
    /// with one.
    failure_exit_code: Option<i32>,
    /// The job run Activity shows it under, from its first start; null
    /// before, while Activity lists it among the waiting transcode jobs.
    job_run_id: Option<ID>,
    /// When the job was queued.
    queued_at: chrono::DateTime<chrono::Utc>,
    /// When the job first started; null until then.
    started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the job last changed.
    updated_at: chrono::DateTime<chrono::Utc>,
    /// When the job reached a final state; null until then.
    finished_at: Option<chrono::DateTime<chrono::Utc>>,
}

fn count(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

impl From<TranscodeJob> for TranscodeJobPayload {
    fn from(job: TranscodeJob) -> Self {
        Self {
            id: ID(job.id),
            media_file_id: job.subject.media_file_id().map(|id| ID(id.to_string())),
            import_id: job.subject.import_id().map(|id| ID(id.to_string())),
            title_id: ID(job.title_id),
            episode_id: job.episode_id.map(ID),
            profile_id: ID(job.profile_id),
            profile_revision: Long(job.profile_revision),
            executor: (job.run > 0).then(|| job.executor.into()),
            state: job.state.into(),
            worker_id: job.worker_id.map(ID),
            run: Long(i64::from(job.run)),
            failed_runs: count(job.failed_runs),
            confirmed_segments: count(job.confirmed_segments),
            source_size: long(job.source_size),
            output_size: job.output_size.map(long),
            output_blake3: job.output_blake3,
            reason: job.reason.map(|reason| reason.code().to_string()),
            reason_facts: job.reason_facts.into_iter().map(Into::into).collect(),
            lost_runs: count(job.ledger.lost.as_ref().map_or(0, |lost| lost.count)),
            scryer_deaths: count(job.ledger.scryer_deaths()),
            notices: job.plan.notices.into_iter().map(Into::into).collect(),
            detail: job.detail,
            failure_pass_end: job.failure.as_ref().map(|failure| failure.pass_end.clone()),
            failure_exit_code: job.failure.and_then(|failure| failure.exit_code),
            job_run_id: job.job_run_id.map(ID),
            queued_at: job.queued_at,
            started_at: job.started_at,
            updated_at: job.updated_at,
            finished_at: job.finished_at,
        }
    }
}

/// A page of transcode jobs.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJobPage")]
pub struct TranscodeJobPagePayload {
    /// The jobs on this page.
    jobs: Vec<TranscodeJobPayload>,
    /// Whether more jobs follow this page.
    has_more: bool,
}

/// A transcode job no run shows yet: queued or paused before its first
/// start. Activity lists these beside the job runs.
#[derive(SimpleObject)]
#[graphql(name = "WaitingTranscodeJob", complex)]
pub struct WaitingTranscodeJobPayload {
    /// The job's id.
    id: ID,
    /// The media file to encode; null for a job that copies a disc folder
    /// for an import.
    media_file_id: Option<ID>,
    /// The held import whose disc folder the job copies into one file;
    /// null for a media file's job.
    import_id: Option<ID>,
    /// The title the media file belongs to.
    title_id: ID,
    /// The episode the media file belongs to; null for a movie.
    episode_id: Option<ID>,
    /// `QUEUED` or `PAUSED`.
    state: TranscodeJobStateValue,
    /// Stable code, prefixed `TRANSCODE_JOB_`: why a paused job is paused,
    /// or why a queued one waits when its last try left one.
    reason: Option<String>,
    /// The facts behind `reason`, such as `retryAt`; empty when it has
    /// none.
    reason_facts: Vec<TranscodeJobFactPayload>,
    /// Stable code, prefixed `TRANSCODE_JOB_WAITING_FOR_`: what a queued
    /// job waits for, as the dispatcher last found it; null before it has
    /// looked.
    waiting_for: Option<String>,
    /// The user who queued the job; null for a job a rule queued.
    queued_by: Option<ID>,
    /// When the job was queued.
    queued_at: chrono::DateTime<chrono::Utc>,
    /// What queued the job, as a job run's trigger.
    started_by: JobTriggerSourceValue,
}

impl From<WaitingTranscodeJob> for WaitingTranscodeJobPayload {
    fn from(job: WaitingTranscodeJob) -> Self {
        Self {
            id: ID(job.id),
            media_file_id: job.subject.media_file_id().map(|id| ID(id.to_string())),
            import_id: job.subject.import_id().map(|id| ID(id.to_string())),
            title_id: ID(job.title_id),
            episode_id: job.episode_id.map(ID),
            state: job.state.into(),
            reason: job.reason.map(|reason| reason.code().to_string()),
            reason_facts: job.reason_facts.into_iter().map(Into::into).collect(),
            waiting_for: job.waiting_for.map(|wait| wait.code().to_string()),
            queued_by: job.queued_by.map(ID),
            queued_at: job.queued_at,
            started_by: JobTriggerSourceValue::from_application(job.started_by),
        }
    }
}

/// A page of the transcode jobs no run shows yet, in queue order.
#[derive(SimpleObject)]
#[graphql(name = "WaitingTranscodeJobPage", complex)]
pub struct WaitingTranscodeJobPagePayload {
    /// The jobs on this page.
    jobs: Vec<WaitingTranscodeJobPayload>,
    /// Whether more jobs follow this page.
    has_more: bool,
}

#[ComplexObject]
impl WaitingTranscodeJobPayload {
    /// The title and episode the media file belongs to, or null when they are
    /// not available to the caller.
    async fn subject(&self, ctx: &Context<'_>) -> GqlResult<Option<JobSubjectPayload>> {
        JobSubjectPayload::load(
            ctx,
            Some(&self.title_id),
            self.episode_id.as_ref().map(|id| id.as_str()),
        )
        .await
    }
}

#[ComplexObject]
impl WaitingTranscodeJobPagePayload {
    /// How many waiting jobs the caller sees over every page.
    async fn total_count(&self, ctx: &Context<'_>) -> GqlResult<Long> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let count = app
            .count_waiting_transcode_jobs(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(Long(i64::try_from(count).unwrap_or(i64::MAX)))
    }
}

#[derive(Default)]
pub struct TranscodeJobQueries;

#[Object]
impl TranscodeJobQueries {
    /// A page of transcode jobs, newest queued first.
    async fn transcode_jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Only jobs in these states; every state when empty or not given.")]
        states: Option<Vec<TranscodeJobStateValue>>,
        #[graphql(desc = "Only the jobs of this media file.")] media_file_id: Option<ID>,
        #[graphql(desc = "At most this many; 50 when not given, and never more than 500.")]
        limit: Option<i32>,
        #[graphql(desc = "Skip this many first.", default = 0)] offset: i32,
    ) -> GqlResult<TranscodeJobPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let query = TranscodeJobQuery {
            states: states
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
            media_file_id: media_file_id.map(|id| id.to_string()),
            limit: limit.map(|limit| usize::try_from(limit.max(1)).unwrap_or(1)),
            offset: Some(usize::try_from(offset.max(0)).unwrap_or(0)),
        };
        let page = app
            .list_transcode_jobs(&actor, query)
            .await
            .map_err(to_gql_error)?;
        Ok(TranscodeJobPagePayload {
            jobs: page.jobs.into_iter().map(Into::into).collect(),
            has_more: page.has_more,
        })
    }

    /// A page of the transcode jobs no run shows yet, queued or paused
    /// before their first start, in queue order. A system settings manager
    /// reads every user's; anyone else the jobs they queued.
    async fn waiting_transcode_jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "At most this many; 50 when not given, and never more than 500.")]
        limit: Option<i32>,
        #[graphql(desc = "Skip this many first.", default = 0)] offset: i32,
    ) -> GqlResult<WaitingTranscodeJobPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let page = app
            .waiting_transcode_jobs(
                &actor,
                limit.map(|limit| usize::try_from(limit.max(1)).unwrap_or(1)),
                usize::try_from(offset.max(0)).unwrap_or(0),
            )
            .await
            .map_err(to_gql_error)?;
        Ok(WaitingTranscodeJobPagePayload {
            jobs: page.jobs.into_iter().map(Into::into).collect(),
            has_more: page.has_more,
        })
    }

    /// One transcode job.
    async fn transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The job to read.")] id: ID,
    ) -> GqlResult<TranscodeJobPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_job(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// What a transcode job is made with: the record its current run wrote,
    /// or the profile and plan before a run starts.
    async fn transcode_job_record(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The job whose record to read.")] id: ID,
    ) -> GqlResult<TranscodeRecordPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_job_record(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// What a placed transcode was made with; null for a file that keeps no
    /// transcode record.
    async fn media_file_transcode_record(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The transcoded media file.")] media_file_id: ID,
    ) -> GqlResult<Option<TranscodeRecordPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.media_file_transcode_record(&actor, media_file_id.as_str())
            .await
            .map(|record| record.map(Into::into))
            .map_err(to_gql_error)
    }
}

#[derive(Default)]
pub struct TranscodeJobMutations;

#[Object]
impl TranscodeJobMutations {
    /// Queue a media file to be encoded with a transcode profile. A file
    /// holds at most one job that has not ended.
    async fn queue_transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The media file to encode.")] media_file_id: ID,
        #[graphql(desc = "The transcode profile to encode it with.")] profile_id: ID,
        #[graphql(
            desc = "Keep the original beside the transcode, or delete it once the transcode is verified and placed. When not given, the title's quality profile decides, and the original is kept when it names no choice."
        )]
        original: Option<crate::transcode_profiles::TranscodeOriginalValue>,
    ) -> GqlResult<TranscodeJobPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.queue_transcode_job_choosing(
            &actor,
            media_file_id.as_str(),
            profile_id.as_str(),
            original.map(Into::into),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// Queue a failed or cancelled transcode job again as a new job: the
    /// same media file and choice for the original, with the transcode
    /// profile as it is now.
    /// Refused when the file is gone or changed since the job was queued.
    async fn retry_transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The failed or cancelled job to queue again.")] id: ID,
    ) -> GqlResult<TranscodeJobPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.retry_transcode_job(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Cancel a transcode job. A queued job leaves the queue; a running one
    /// is stopped on its worker. The source file is never touched.
    async fn cancel_transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The job to cancel.")] id: ID,
    ) -> GqlResult<TranscodeJobPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.cancel_transcode_job(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Pause a transcode job, for the user who queued it or a system
    /// settings manager. A started job is paused through its job run.
    /// Returns true once the job is paused.
    async fn pause_transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The job to pause.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.pause_transcode_job(&actor, id.as_str())
            .await
            .map(|job| job.state == TranscodeJobState::Paused)
            .map_err(to_gql_error)
    }

    /// Put a paused transcode job back in the queue, for the user who
    /// queued it or a system settings manager. Returns true once the job is
    /// no longer paused.
    async fn resume_transcode_job(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The job to resume.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.resume_transcode_job(&actor, id.as_str())
            .await
            .map(|job| job.state != TranscodeJobState::Paused)
            .map_err(to_gql_error)
    }
}
