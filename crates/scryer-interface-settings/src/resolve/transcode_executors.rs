use crate::transcode_executors::*;
use graphql_turbo::ID;
use scryer_application::transcoding::executors::ExecutorRef;
use scryer_application::transcoding::local_ffmpeg::install::{
    InstallFailure, InstallPhase, InstallProgress, ManagedInstallStatus, TranscodeLocalStatus,
};
use scryer_application::transcoding::ssh_hosts::{TranscodeSshHostInput, TranscodeSshHostView};
use scryer_application::transcoding::storage_mappings::StorageMapping;
use scryer_application::transcoding::threads::{ExecutorThreads, ExecutorThreadsInput};

pub(crate) fn executor(kind: TranscodeExecutorKindValue, id: ID) -> ExecutorRef {
    match kind {
        TranscodeExecutorKindValue::Worker => ExecutorRef::Worker(id.to_string()),
        TranscodeExecutorKindValue::SshHost => ExecutorRef::SshHost(id.to_string()),
    }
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

impl From<TranscodeExecutorThreadsInput> for ExecutorThreadsInput {
    fn from(input: TranscodeExecutorThreadsInput) -> Self {
        Self {
            automatic: input.mode == TranscodeThreadsModeValue::Automatic,
            count: input.count.map(i64::from),
        }
    }
}

impl From<StorageMapping> for TranscodeStorageMappingPayload {
    fn from(mapping: StorageMapping) -> Self {
        Self {
            scryer_prefix: mapping.scryer_prefix,
            host_prefix: mapping.host_prefix,
        }
    }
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
            worker_path: host.worker_path,
            scratch_dir: host.scratch_dir,
            is_enabled: host.is_enabled,
            created_at: host.created_at,
            updated_at: host.updated_at,
            cpu_threads: host.cpu_threads.into(),
            preloaded_worker: None,
        }
    }
}

impl From<TranscodeSshHostSettingsInput> for TranscodeSshHostInput {
    fn from(input: TranscodeSshHostSettingsInput) -> Self {
        Self {
            name: input.name,
            proxy_config_id: input.proxy_config_id.to_string(),
            ffmpeg_path: input.ffmpeg_path,
            worker_path: input.worker_path,
            scratch_dir: input.scratch_dir,
            is_enabled: input.is_enabled,
        }
    }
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

impl From<InstallFailure> for TranscodeManagedFfmpegFailurePayload {
    fn from(failure: InstallFailure) -> Self {
        Self {
            code: failure.code.code().to_string(),
            message: failure.message,
            at: failure.at,
            host_glibc: failure.host_glibc,
            required_glibc: failure.required_glibc,
            version: failure.version,
            kept_version: failure.kept_version,
            check_reason: failure.check_reason.map(|reason| reason.code().to_string()),
        }
    }
}

impl From<ManagedInstallStatus> for TranscodeManagedFfmpegPayload {
    fn from(status: ManagedInstallStatus) -> Self {
        Self {
            target: status.target.map(str::to_string),
            installed_version: status.installed_version,
            path: status.path.map(|path| path.display().to_string()),
            binary_missing: status.binary_missing,
            default_version: status.default_version,
            held_reason: status.held_reason.map(|reason| reason.code().to_owned()),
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

impl From<TranscodeLocalStatus> for TranscodeLocalPayload {
    fn from(status: TranscodeLocalStatus) -> Self {
        Self {
            enabled: status.enabled,
            auto_update: status.auto_update,
            available: status.available,
            ffmpeg: status.ffmpeg.into(),
            worker: status.worker.into(),
            removing: status.removing,
        }
    }
}

impl From<ManagedInstallStatus> for TranscodeManagedWorkerPayload {
    fn from(status: ManagedInstallStatus) -> Self {
        Self {
            target: status.target.map(str::to_string),
            installed_version: status.installed_version,
            path: status.path.map(|path| path.display().to_string()),
            binary_missing: status.binary_missing,
            default_version: status.default_version,
            held_reason: status.held_reason.map(|reason| reason.code().to_owned()),
            latest_version: status.latest_version,
            update_version: status.update_version,
            auto_update: status.auto_update,
            progress: status.progress.map(Into::into),
            last_checked_at: status.last_checked_at,
            last_failure: status.last_failure.map(Into::into),
        }
    }
}

impl From<scryer_application::transcoding::workers::LocalWorkerStatus>
    for TranscodeLocalWorkerPayload
{
    fn from(status: scryer_application::transcoding::workers::LocalWorkerStatus) -> Self {
        Self {
            worker: status.worker.map(Into::into),
            last_exit_reason: status.last_exit.map(|exit| exit.code().to_string()),
            restarting_at: status.restarting_at,
        }
    }
}
