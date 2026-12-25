use async_graphql::{Enum, ID, InputObject, SimpleObject};
use chrono::{DateTime, Utc};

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

/// When a transcode worker may run jobs, and whether it may at the moment
/// this was read. The pause switch holds every worker, whatever its schedule.
#[derive(SimpleObject)]
#[graphql(name = "TranscodeWorkerSchedule")]
pub struct TranscodeWorkerSchedulePayload {
    /// Identifies the worker to `setTranscodeWorkerSchedule`; not for
    /// display.
    pub(crate) worker_id: ID,
    /// Which schedule it keeps to.
    pub(crate) mode: TranscodeWorkerScheduleModeValue,
    /// Its own weekly windows, with `OWN_WINDOWS`; empty otherwise.
    pub(crate) windows: Vec<TranscodeWindow>,
    /// Whether it may run jobs at the moment this was read.
    pub(crate) allowed_now: bool,
    /// Null while allowed.
    pub(crate) blocked_by: Option<TranscodeBlockValue>,
    /// When the answer next changes on its own; null when it never does.
    pub(crate) changes_at: Option<DateTime<Utc>>,
}

/// The schedule to give a transcode worker.
#[derive(InputObject)]
pub struct TranscodeWorkerScheduleInput {
    /// Which schedule it keeps to.
    pub(crate) mode: TranscodeWorkerScheduleModeValue,
    /// With `OWN_WINDOWS`, 1 to 28 windows in the instance's local time;
    /// omitted or empty otherwise.
    pub(crate) windows: Option<Vec<TranscodeWindow>>,
}
