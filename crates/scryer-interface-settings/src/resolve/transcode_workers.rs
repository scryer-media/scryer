use crate::transcode_workers::*;
use graphql_turbo::ID;
use scryer_application::transcoding::workers::{
    self as app_workers,
    check_in::{
        FfmpegSource, ScratchWriteTest, WorkerDistribution, WorkerFfmpegBuild, WorkerRuntime,
    },
    listener::{LinkFailure, LinkListener},
    pairing::{PairingPlatform, WaitingPairing},
};
use scryer_interface_media::types::Long;

impl From<app_workers::WorkerStatus> for TranscodeWorkerStatusValue {
    fn from(value: app_workers::WorkerStatus) -> Self {
        match value {
            app_workers::WorkerStatus::Revoked => Self::Revoked,
            app_workers::WorkerStatus::AwaitingEnrolment => Self::AwaitingEnrolment,
            app_workers::WorkerStatus::EnrolmentExpired => Self::EnrolmentExpired,
            app_workers::WorkerStatus::NeverConnected => Self::NeverConnected,
            app_workers::WorkerStatus::Seen => Self::Seen,
        }
    }
}

impl From<app_workers::WorkerVersionStanding> for TranscodeWorkerStandingValue {
    fn from(value: app_workers::WorkerVersionStanding) -> Self {
        match value {
            app_workers::WorkerVersionStanding::NotReported => Self::NotReported,
            app_workers::WorkerVersionStanding::Refused => Self::Refused,
            app_workers::WorkerVersionStanding::TooNew => Self::TooNew,
            app_workers::WorkerVersionStanding::LatestUnknown => Self::LatestUnknown,
            app_workers::WorkerVersionStanding::Current => Self::Current,
            app_workers::WorkerVersionStanding::Behind => Self::Behind,
        }
    }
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

impl From<app_workers::WorkerCheckIn> for TranscodeWorkerCheckInPayload {
    fn from(value: app_workers::WorkerCheckIn) -> Self {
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

impl From<app_workers::WorkerProblem> for TranscodeWorkerProblemPayload {
    fn from(value: app_workers::WorkerProblem) -> Self {
        Self {
            code: value.code.code().to_string(),
            ffmpeg_release: value.ffmpeg_release.map(|release| release.to_string()),
            minimum_ffmpeg_release: value.minimum_ffmpeg_release.to_string(),
        }
    }
}

impl From<app_workers::TranscodeWorkerView> for TranscodeWorkerPayload {
    fn from(value: app_workers::TranscodeWorkerView) -> Self {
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

impl From<app_workers::TranscodeWorkers> for TranscodeWorkersPayload {
    fn from(value: app_workers::TranscodeWorkers) -> Self {
        let (latest_release_state, latest_version) = match value.latest_release {
            app_workers::LatestWorkerRelease::Unknown => {
                (TranscodeWorkerReleaseStateValue::Unknown, None)
            }
            app_workers::LatestWorkerRelease::NoReleases => {
                (TranscodeWorkerReleaseStateValue::NoReleases, None)
            }
            app_workers::LatestWorkerRelease::Known(version) => (
                TranscodeWorkerReleaseStateValue::Known,
                Some(version.to_string()),
            ),
        };
        Self {
            workers: value.workers.into_iter().map(Into::into).collect(),
            latest_release_state,
            latest_version,
            minimum_protocol_version: Long(app_workers::MIN_LINK_PROTOCOL_VERSION),
            minimum_ffmpeg_release: app_workers::MIN_FFMPEG_RELEASE.to_string(),
            link: value.link.into(),
        }
    }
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

impl From<PairingPlatform> for TranscodeWorkerPlatformValue {
    fn from(value: PairingPlatform) -> Self {
        match value {
            PairingPlatform::Windows => Self::Windows,
            PairingPlatform::Macos => Self::Macos,
            PairingPlatform::Linux => Self::Linux,
        }
    }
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

impl From<app_workers::ParkedJob> for TranscodeWorkerParkedJobPayload {
    fn from(value: app_workers::ParkedJob) -> Self {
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
