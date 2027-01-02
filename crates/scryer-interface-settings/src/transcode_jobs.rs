use crate::resolve::*;
use graphql_turbo::{ComplexObject, Context, Enum, ID, Object, Result as GqlResult, SimpleObject};

pub use scryer_interface_media::types::TranscodeJobFactPayload;
use scryer_interface_media::types::{
    JobRunProgressPayload, JobSubjectPayload, JobTriggerSourceValue, Long,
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

/// Something a transcode job's output will not carry from its source. It
/// does not stop the job.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJobNotice")]
pub struct TranscodeJobNoticePayload {
    /// Stable code, prefixed `TRANSCODE_PLAN_`.
    pub(crate) code: String,
    /// The facts behind it.
    pub(crate) facts: Vec<TranscodeJobFactPayload>,
}

/// A transcode job: one media file encoded with one transcode profile.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJob")]
pub struct TranscodeJobPayload {
    /// The job's id.
    pub(crate) id: ID,
    /// The media file being encoded; null for a job that copies a disc
    /// folder for an import.
    pub(crate) media_file_id: Option<ID>,
    /// The held import whose disc folder the job copies into one file;
    /// null for a media file's job.
    pub(crate) import_id: Option<ID>,
    /// The title the media file belongs to.
    pub(crate) title_id: ID,
    /// The episode the media file belongs to; null for a movie.
    pub(crate) episode_id: Option<ID>,
    /// The transcode profile the job was planned from. A disc title remuxed
    /// because its quality profile names no transcode profile has
    /// `built-in-remux`, which is no saved profile.
    pub(crate) profile_id: ID,
    /// The revision of the transcode profile the job was planned from.
    pub(crate) profile_revision: Long,
    /// The kind of executor the job was last given to; null until it first
    /// starts.
    pub(crate) executor: Option<TranscodeExecutorValue>,
    /// Where the job is.
    pub(crate) state: TranscodeJobStateValue,
    /// The worker the job is given to, while it has one.
    pub(crate) worker_id: Option<ID>,
    /// The current run; 0 until the job first starts.
    pub(crate) run: Long,
    /// Runs that ended in a failure a new run may get past.
    pub(crate) failed_runs: i32,
    /// Encoded video segments of the current run Scryer holds.
    pub(crate) confirmed_segments: i32,
    /// The source file's size in bytes when the job was queued.
    pub(crate) source_size: Long,
    /// The joined file's size in bytes, once assembled.
    pub(crate) output_size: Option<Long>,
    /// BLAKE3 of the joined file, hex, once assembled.
    pub(crate) output_blake3: Option<String>,
    /// Stable code, prefixed `TRANSCODE_JOB_`: why the job failed, was
    /// refused, is paused or is waiting. A queued job whose last run an SSH
    /// host could not start or lost carries that run's code, prefixed
    /// `TRANSCODE_SSH_HOST_`, with its facts and detail, until its next run
    /// starts.
    pub(crate) reason: Option<String>,
    /// The facts behind the reason.
    pub(crate) reason_facts: Vec<TranscodeJobFactPayload>,
    /// Runs lost in a row to their host or connection without new finished
    /// segments; the job fails with `TRANSCODE_JOB_RUNS_KEPT_BEING_LOST`
    /// when this reaches the limit.
    pub(crate) lost_runs: i32,
    /// Times Scryer stopped without a clean shutdown while it ran part of
    /// this job itself. A few are let pass under each part; one more fails
    /// the job with `TRANSCODE_JOB_DIED_WITH_SCRYER`.
    pub(crate) scryer_deaths: i32,
    /// What the output will not carry from the source.
    pub(crate) notices: Vec<TranscodeJobNoticePayload>,
    /// The last error as ffmpeg or the worker reported it, for people to read.
    pub(crate) detail: Option<String>,
    /// How the pass that failed the job ended, when a pass did: the
    /// worker's end code (`PASS_FFMPEG_FAILED`, `PASS_STALLED` and the rest).
    pub(crate) failure_pass_end: Option<String>,
    /// ffmpeg's exit status in the pass that failed the job, when it exited
    /// with one.
    pub(crate) failure_exit_code: Option<i32>,
    /// The job run Activity shows it under, from its first start; null
    /// before, while Activity lists it among the waiting transcode jobs.
    pub(crate) job_run_id: Option<ID>,
    /// When the job was queued.
    pub(crate) queued_at: chrono::DateTime<chrono::Utc>,
    /// When the job first started; null until then.
    pub(crate) started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the job last changed.
    pub(crate) updated_at: chrono::DateTime<chrono::Utc>,
    /// When the job reached a final state; null until then.
    pub(crate) finished_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub(crate) fn count(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

pub(crate) fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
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
    pub(crate) id: ID,
    /// The media file to encode; null for a job that copies a disc folder
    /// for an import.
    pub(crate) media_file_id: Option<ID>,
    /// The held import whose disc folder the job copies into one file;
    /// null for a media file's job.
    pub(crate) import_id: Option<ID>,
    /// The title the media file belongs to.
    pub(crate) title_id: ID,
    /// The episode the media file belongs to; null for a movie.
    pub(crate) episode_id: Option<ID>,
    /// `QUEUED` or `PAUSED`.
    pub(crate) state: TranscodeJobStateValue,
    /// Stable code, prefixed `TRANSCODE_JOB_`: why a paused job is paused,
    /// or why a queued one waits when its last try left one.
    pub(crate) reason: Option<String>,
    /// The facts behind `reason`, such as `retryAt`; empty when it has
    /// none.
    pub(crate) reason_facts: Vec<TranscodeJobFactPayload>,
    /// Stable code, prefixed `TRANSCODE_JOB_WAITING_`, such as
    /// `TRANSCODE_JOB_WAITING_FOR_WORKER` or
    /// `TRANSCODE_JOB_WAITING_TO_PLAN`: what a queued job waits for, as the
    /// dispatcher last found it; null before it has looked.
    pub(crate) waiting_for: Option<String>,
    /// The user who queued the job; null for a job a rule queued.
    pub(crate) queued_by: Option<ID>,
    /// When the job was queued.
    pub(crate) queued_at: chrono::DateTime<chrono::Utc>,
    /// What queued the job, as a job run's trigger.
    pub(crate) started_by: JobTriggerSourceValue,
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

/// What an open transcode job does now.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeJobStage")]
pub enum TranscodeJobStageValue {
    /// It waits for a worker, the schedule or the jobs ahead of it.
    Queued,
    /// It waits to be resumed.
    Paused,
    /// A disc title's streams are copied out of the disc into its file.
    Copying,
    /// A worker encodes its source.
    Encoding,
    /// Its finished parts are joined and the file is checked.
    Joining,
    /// Its joined file is verified and placed in the library.
    Placing,
}

/// What a queued transcode job waits for.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "TranscodeWaitingFor")]
pub enum TranscodeWaitingForValue {
    /// An allowed weekly window, of Scryer or of the workers that could run it.
    Schedule,
    /// The pause switch to be turned off.
    PauseSwitch,
    /// A worker that is connected and takes jobs.
    Worker,
    /// A worker that could run it to be free.
    FreeWorker,
    /// A worker that can run the profile's encoder.
    CapableWorker,
    /// A worker whose encoder lists 10-bit output.
    TenBitEncoder,
    /// A worker whose encoder lists Dolby Vision coding.
    DolbyVisionEncoder,
    /// A worker new enough to read what the job asks of it.
    NewerWorker,
    /// A worker whose ffmpeg has the fixes the job needs.
    FfmpegFix,
    /// The jobs ahead of it in the queue.
    EarlierJobs,
    /// Its own worker to connect again.
    WorkerReturn,
    /// Free space in the transcode scratch folder.
    ScratchSpace,
    /// Its next run, after the last one lost its host or connection.
    LostRunRetry,
    /// Its disc to be put back in the drive.
    Disc,
    /// The next attempt of a disc read that failed.
    DiscReadRetry,
    /// The worker that holds its disc to connect and offer the copy.
    DiscCopyWorker,
    /// Room in the scratch folder of the worker that holds its disc.
    WorkerScratch,
    /// Free space in the library folder its file goes to.
    PlacementSpace,
    /// The next try at placing its file in the library.
    PlacementRetry,
    /// Its source file to be readable again.
    Source,
    /// Its source file to be read again and the job planned from it.
    Planning,
    /// Transcoding to be allowed: the host turned it off.
    TranscodingDisabled,
    /// A reason this list does not name, or one its next look at the queue
    /// replaces.
    Unknown,
}

/// How many queued transcode jobs wait for the same thing.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWaitingCount")]
pub struct TranscodeWaitingCountPayload {
    /// What they wait for.
    pub(crate) waiting_for: TranscodeWaitingForValue,
    /// The jobs that wait for it.
    pub(crate) jobs: Long,
}

/// How many open transcode jobs are in each state.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeJobCounts")]
pub struct TranscodeJobCountsPayload {
    /// Jobs being encoded, copied, joined or placed.
    pub(crate) running: Long,
    /// Jobs in the queue.
    pub(crate) queued: Long,
    /// Jobs that wait to be resumed.
    pub(crate) paused: Long,
    /// What the queued jobs wait for, most jobs first. A job the dispatcher
    /// has not looked at yet is in no entry.
    pub(crate) waiting: Vec<TranscodeWaitingCountPayload>,
}

/// A transcode job that runs now.
#[derive(SimpleObject)]
#[graphql(name = "RunningTranscodeJob", complex)]
pub struct RunningTranscodeJobPayload {
    /// The job's id.
    pub(crate) id: ID,
    /// The job run Activity shows it under.
    pub(crate) job_run_id: Option<ID>,
    /// What it does now.
    pub(crate) stage: TranscodeJobStageValue,
    /// What its run last reported; null before the first report.
    pub(crate) progress: Option<JobRunProgressPayload>,
    #[graphql(skip)]
    pub(crate) title_id: String,
    #[graphql(skip)]
    pub(crate) episode_id: Option<String>,
}

#[ComplexObject]
impl RunningTranscodeJobPayload {
    /// The title and episode it works on, or null when they are not
    /// available to the caller.
    async fn subject(&self, ctx: &Context<'_>) -> GqlResult<Option<JobSubjectPayload>> {
        JobSubjectPayload::load(ctx, Some(&self.title_id), self.episode_id.as_deref()).await
    }
}

/// How many enrolled transcode workers are connected.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerCounts")]
pub struct TranscodeWorkerCountsPayload {
    /// Workers with a connection now.
    pub(crate) online: Long,
    /// Enrolled workers with none.
    pub(crate) offline: Long,
}

pub struct TranscodeSummaryPayload;

/// The transcode queue at a glance. Each field is read only when asked for
/// and checks the permission it names. Reads of discs are left out of the
/// jobs: `opticalImports` shows them.
#[Object(name = "TranscodeSummary")]
impl TranscodeSummaryPayload {
    /// How many open jobs are in each state. Needs the system settings
    /// permission.
    async fn jobs(&self, ctx: &Context<'_>) -> GqlResult<TranscodeJobCountsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.transcode_job_counts(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// The jobs that run now, longest running first; `jobs.running` counts
    /// them all. Needs the system settings permission.
    async fn running_jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "At most this many; 5 when not given, and never more than 25.")]
        limit: Option<i32>,
    ) -> GqlResult<Vec<RunningTranscodeJobPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let limit = limit.map(|limit| usize::try_from(limit.max(1)).unwrap_or(1));
        let jobs = app
            .running_transcode_jobs(&actor, limit)
            .await
            .map_err(to_gql_error)?;
        Ok(jobs.into_iter().map(Into::into).collect())
    }

    /// How many failed transcode and disc read runs nobody dismissed, as
    /// Activity lists them. Needs the system settings permission.
    async fn failed_count(&self, ctx: &Context<'_>) -> GqlResult<Long> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.count_failed_transcode_runs(&actor)
            .await
            .map(long)
            .map_err(to_gql_error)
    }

    /// How many enrolled workers are connected and how many are not, those
    /// Scryer starts itself included. Needs the catalog settings permission.
    async fn workers(&self, ctx: &Context<'_>) -> GqlResult<TranscodeWorkerCountsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.count_transcode_workers(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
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

    /// The transcode queue at a glance: counts, the jobs that run now and
    /// the workers. Each field checks its own permission.
    async fn transcode_summary(&self) -> TranscodeSummaryPayload {
        TranscodeSummaryPayload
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
