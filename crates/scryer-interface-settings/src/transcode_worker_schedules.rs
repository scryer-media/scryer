use async_graphql::{Context, Enum, ID, InputObject, Result as GqlResult, SimpleObject};
use chrono::{DateTime, Utc};
use scryer_application::transcoding::schedule::TranscodeSchedule;
use scryer_application::transcoding::worker_schedule::{
    WorkerScheduleInput, WorkerScheduleMode, WorkerScheduleState,
};
use scryer_interface_core::loaders::loaders_from_ctx;
use scryer_interface_core::{app_from_ctx, to_gql_error};

use crate::transcode_profiles::{TranscodeBlockValue, TranscodeWindow};

/// Which schedule a transcode worker keeps to.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum TranscodeWorkerScheduleModeValue {
    /// The instance's transcoding schedule.
    FollowInstance,
    /// The worker's own weekly windows.
    OwnWindows,
    /// Allowed at any time.
    Always,
}

impl From<WorkerScheduleMode> for TranscodeWorkerScheduleModeValue {
    fn from(mode: WorkerScheduleMode) -> Self {
        match mode {
            WorkerScheduleMode::FollowInstance => Self::FollowInstance,
            WorkerScheduleMode::OwnWindows => Self::OwnWindows,
            WorkerScheduleMode::Always => Self::Always,
        }
    }
}

impl From<TranscodeWorkerScheduleModeValue> for WorkerScheduleMode {
    fn from(mode: TranscodeWorkerScheduleModeValue) -> Self {
        match mode {
            TranscodeWorkerScheduleModeValue::FollowInstance => Self::FollowInstance,
            TranscodeWorkerScheduleModeValue::OwnWindows => Self::OwnWindows,
            TranscodeWorkerScheduleModeValue::Always => Self::Always,
        }
    }
}

/// When a transcode worker may run jobs, and whether it may at the moment
/// this was read. The pause switch holds every worker, whatever its schedule.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerSchedule")]
pub struct TranscodeWorkerSchedulePayload {
    /// Identifies the worker to `setTranscodeWorkerSchedule`; not for
    /// display.
    worker_id: ID,
    /// Which schedule it keeps to.
    mode: TranscodeWorkerScheduleModeValue,
    /// Its own weekly windows, with `OWN_WINDOWS`; empty otherwise.
    windows: Vec<TranscodeWindow>,
    /// Whether it may run jobs at the moment this was read.
    allowed_now: bool,
    /// Null while allowed.
    blocked_by: Option<TranscodeBlockValue>,
    /// When the answer next changes on its own; null when it never does.
    changes_at: Option<DateTime<Utc>>,
}

impl TranscodeWorkerSchedulePayload {
    pub(crate) fn new(worker_id: String, state: WorkerScheduleState) -> Self {
        Self {
            worker_id: ID(worker_id),
            mode: state.schedule.mode().into(),
            windows: state
                .schedule
                .own_windows()
                .map(|schedule| schedule.windows.iter().cloned().map(Into::into).collect())
                .unwrap_or_default(),
            allowed_now: state.allowance.allowed,
            blocked_by: state.allowance.blocked_by.map(Into::into),
            changes_at: state.allowance.changes_at,
        }
    }

    /// The schedule of the worker with the dispatcher's id `worker_id`. Every
    /// worker a request asks about shares one read. The payload that holds
    /// the field was given only to an actor who may see the worker.
    pub(crate) async fn load(ctx: &Context<'_>, worker_id: String) -> GqlResult<Self> {
        let loaded = match loaders_from_ctx(ctx) {
            Some(loaders) => {
                loaders
                    .transcode_worker_schedule
                    .load_one(worker_id.clone())
                    .await?
            }
            None => None,
        };
        let state = match loaded {
            Some(state) => state,
            None => app_from_ctx(ctx)?
                .transcode_worker_schedules()
                .await
                .map_err(to_gql_error)?
                .of(&worker_id),
        };
        Ok(Self::new(worker_id, state))
    }
}

/// The schedule to give a transcode worker.
#[derive(InputObject)]
pub struct TranscodeWorkerScheduleInput {
    /// Which schedule it keeps to.
    mode: TranscodeWorkerScheduleModeValue,
    /// With `OWN_WINDOWS`, 1 to 28 windows in the instance's local time;
    /// omitted or empty otherwise.
    windows: Option<Vec<TranscodeWindow>>,
}

impl From<TranscodeWorkerScheduleInput> for WorkerScheduleInput {
    fn from(input: TranscodeWorkerScheduleInput) -> Self {
        Self {
            mode: input.mode.into(),
            schedule: TranscodeSchedule {
                windows: input
                    .windows
                    .unwrap_or_default()
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            },
        }
    }
}
