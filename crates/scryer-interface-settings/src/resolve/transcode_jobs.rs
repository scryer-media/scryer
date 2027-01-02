use crate::transcode_jobs::*;
use graphql_turbo::ID;
use scryer_application::transcoding::jobs::{
    RunningTranscodeJob, TranscodeExecutorKind, TranscodeJob, TranscodeJobCounts,
    TranscodeJobStage, TranscodeJobState, TranscodeWaitingFor, WaitingTranscodeJob,
};
use scryer_application::transcoding::workers::TranscodeWorkerCounts;
use scryer_interface_media::mappers::from_job_run_progress;
use scryer_interface_media::types::TranscodeJobFactPayload;
use scryer_interface_media::types::{FromApplication, JobTriggerSourceValue, Long};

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

impl From<TranscodeExecutorKind> for TranscodeExecutorValue {
    fn from(value: TranscodeExecutorKind) -> Self {
        match value {
            TranscodeExecutorKind::ScryerFfmpeg => Self::ScryerFfmpeg,
            TranscodeExecutorKind::SshHost => Self::SshHost,
            TranscodeExecutorKind::RemoteWorker => Self::RemoteWorker,
        }
    }
}

impl From<scryer_application::transcoding::jobs::notice::PlanNotice> for TranscodeJobNoticePayload {
    fn from(notice: scryer_application::transcoding::jobs::notice::PlanNotice) -> Self {
        Self {
            code: notice.code.code().to_owned(),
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
            reason: job.reason.as_ref().map(|reason| reason.code().to_owned()),
            reason_facts: job.reason_facts.into_iter().map(Into::into).collect(),
            lost_runs: count(job.ledger.lost.as_ref().map_or(0, |lost| lost.count)),
            scryer_deaths: count(job.ledger.scryer_deaths()),
            notices: job.plan.notices.into_iter().map(Into::into).collect(),
            detail: job.detail,
            failure_pass_end: job
                .failure
                .as_ref()
                .map(|failure| failure.pass_end.code().to_owned()),
            failure_exit_code: job.failure.and_then(|failure| failure.exit_code),
            job_run_id: job.job_run_id.map(ID),
            queued_at: job.queued_at,
            started_at: job.started_at,
            updated_at: job.updated_at,
            finished_at: job.finished_at,
        }
    }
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
            reason: job.reason.as_ref().map(|reason| reason.code().to_owned()),
            reason_facts: job.reason_facts.into_iter().map(Into::into).collect(),
            waiting_for: job.waiting_for.map(|reason| reason.code().to_owned()),
            queued_by: job.queued_by.map(ID),
            queued_at: job.queued_at,
            started_by: JobTriggerSourceValue::from_application(job.started_by),
        }
    }
}

impl From<TranscodeJobStage> for TranscodeJobStageValue {
    fn from(value: TranscodeJobStage) -> Self {
        match value {
            TranscodeJobStage::Queued => Self::Queued,
            TranscodeJobStage::Paused => Self::Paused,
            TranscodeJobStage::Copying => Self::Copying,
            TranscodeJobStage::Encoding => Self::Encoding,
            TranscodeJobStage::Joining => Self::Joining,
            TranscodeJobStage::Placing => Self::Placing,
        }
    }
}

impl From<TranscodeWaitingFor> for TranscodeWaitingForValue {
    fn from(value: TranscodeWaitingFor) -> Self {
        match value {
            TranscodeWaitingFor::Schedule => Self::Schedule,
            TranscodeWaitingFor::PauseSwitch => Self::PauseSwitch,
            TranscodeWaitingFor::Worker => Self::Worker,
            TranscodeWaitingFor::FreeWorker => Self::FreeWorker,
            TranscodeWaitingFor::CapableWorker => Self::CapableWorker,
            TranscodeWaitingFor::TenBitEncoder => Self::TenBitEncoder,
            TranscodeWaitingFor::DolbyVisionEncoder => Self::DolbyVisionEncoder,
            TranscodeWaitingFor::NewerWorker => Self::NewerWorker,
            TranscodeWaitingFor::FfmpegFix => Self::FfmpegFix,
            TranscodeWaitingFor::EarlierJobs => Self::EarlierJobs,
            TranscodeWaitingFor::WorkerReturn => Self::WorkerReturn,
            TranscodeWaitingFor::ScratchSpace => Self::ScratchSpace,
            TranscodeWaitingFor::LostRunRetry => Self::LostRunRetry,
            TranscodeWaitingFor::Disc => Self::Disc,
            TranscodeWaitingFor::DiscReadRetry => Self::DiscReadRetry,
            TranscodeWaitingFor::DiscCopyWorker => Self::DiscCopyWorker,
            TranscodeWaitingFor::WorkerScratch => Self::WorkerScratch,
            TranscodeWaitingFor::PlacementSpace => Self::PlacementSpace,
            TranscodeWaitingFor::PlacementRetry => Self::PlacementRetry,
            TranscodeWaitingFor::Source => Self::Source,
            TranscodeWaitingFor::Planning => Self::Planning,
            TranscodeWaitingFor::TranscodingDisabled => Self::TranscodingDisabled,
            TranscodeWaitingFor::Unknown => Self::Unknown,
        }
    }
}

impl From<TranscodeJobCounts> for TranscodeJobCountsPayload {
    fn from(counts: TranscodeJobCounts) -> Self {
        Self {
            running: long(counts.running),
            queued: long(counts.queued),
            paused: long(counts.paused),
            waiting: counts
                .waiting
                .into_iter()
                .map(|entry| TranscodeWaitingCountPayload {
                    waiting_for: entry.waiting_for.into(),
                    jobs: long(entry.jobs),
                })
                .collect(),
        }
    }
}

impl From<RunningTranscodeJob> for RunningTranscodeJobPayload {
    fn from(job: RunningTranscodeJob) -> Self {
        Self {
            id: ID(job.id),
            job_run_id: job.job_run_id.map(ID),
            stage: job.stage.into(),
            progress: job.progress.map(from_job_run_progress),
            title_id: job.title_id,
            episode_id: job.episode_id,
        }
    }
}

impl From<TranscodeWorkerCounts> for TranscodeWorkerCountsPayload {
    fn from(counts: TranscodeWorkerCounts) -> Self {
        Self {
            online: long(counts.online),
            offline: long(counts.offline),
        }
    }
}
