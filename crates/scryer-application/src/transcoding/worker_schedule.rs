//! When each transcode worker may run jobs.
//!
//! A worker follows the instance schedule until it is given its own weekly
//! windows or is always allowed. Its windows are the instance schedule's type
//! ([`TranscodeSchedule`]), checked, stored and read in the instance's local
//! time the same way. The pause switch is the instance's: while it is on, no
//! worker may run, whatever its schedule.
//!
//! The setting belongs to the executor and not to its worker record, which a
//! worker Scryer starts gets anew whenever its key changes.

use std::collections::HashMap;

use chrono::{DateTime, Local, TimeZone, Utc};

use super::TranscodeSettings;
use super::executors::ExecutorRef;
use super::jobs::executor_ref;
use super::schedule::{
    TranscodeAllowance, TranscodeSchedule, normalized, transcode_allowance, validate_schedule,
};
use super::settings::schedule_refusal;
use crate::{AppError, AppResult, AppUseCase, User};

/// Which schedule a worker keeps to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkerScheduleMode {
    /// The instance schedule.
    #[default]
    FollowInstance,
    /// The worker's own weekly windows.
    OwnWindows,
    /// Allowed at any time.
    Always,
}

impl WorkerScheduleMode {
    pub const ALL: [Self; 3] = [Self::FollowInstance, Self::OwnWindows, Self::Always];

    /// The mode as stored.
    pub const fn code(self) -> &'static str {
        match self {
            Self::FollowInstance => "follow_instance",
            Self::OwnWindows => "own_windows",
            Self::Always => "always",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.code() == code)
    }
}

/// A worker's schedule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum WorkerSchedule {
    /// The instance schedule.
    #[default]
    FollowInstance,
    /// The worker's own windows; never empty.
    OwnWindows(TranscodeSchedule),
    /// Allowed at any time.
    Always,
}

impl WorkerSchedule {
    pub fn mode(&self) -> WorkerScheduleMode {
        match self {
            Self::FollowInstance => WorkerScheduleMode::FollowInstance,
            Self::OwnWindows(_) => WorkerScheduleMode::OwnWindows,
            Self::Always => WorkerScheduleMode::Always,
        }
    }

    /// The worker's own windows, when it has them.
    pub fn own_windows(&self) -> Option<&TranscodeSchedule> {
        match self {
            Self::OwnWindows(schedule) => Some(schedule),
            Self::FollowInstance | Self::Always => None,
        }
    }

    /// The schedule from its stored form. An unknown mode, and own windows
    /// that are missing or no longer validate, read as following the
    /// instance until the schedule is saved again.
    pub fn from_stored(mode: &str, windows: Option<TranscodeSchedule>) -> Self {
        match WorkerScheduleMode::from_code(mode) {
            Some(WorkerScheduleMode::Always) => Self::Always,
            Some(WorkerScheduleMode::OwnWindows) => windows
                .filter(|schedule| {
                    !schedule.windows.is_empty() && validate_schedule(schedule).is_ok()
                })
                .map_or(Self::FollowInstance, Self::OwnWindows),
            Some(WorkerScheduleMode::FollowInstance) | None => Self::FollowInstance,
        }
    }

    /// Whether a worker with this schedule may run jobs at `now`, and when
    /// that next changes, under the instance's settings.
    pub fn allowance<Tz: TimeZone>(
        &self,
        instance: &TranscodeSettings,
        now: DateTime<Utc>,
        tz: &Tz,
    ) -> TranscodeAllowance {
        match self {
            Self::FollowInstance => {
                transcode_allowance(instance.paused, &instance.schedule, now, tz)
            }
            Self::OwnWindows(own) => transcode_allowance(instance.paused, own, now, tz),
            // A schedule with no windows is always allowed.
            Self::Always => {
                transcode_allowance(instance.paused, &TranscodeSchedule::default(), now, tz)
            }
        }
    }
}

/// A worker's schedule as an operator sent it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkerScheduleInput {
    pub mode: WorkerScheduleMode,
    pub schedule: TranscodeSchedule,
}

/// Why a worker's schedule is refused, apart from a problem in one of its
/// windows, which is refused as in the instance schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerScheduleRefusal {
    /// Own windows were chosen and none was sent. A worker that may always
    /// run has its own choice.
    NoWindows,
    /// Windows were sent with a choice that has none of its own.
    WindowsNotTaken,
}

impl WorkerScheduleRefusal {
    pub const ALL: [Self; 2] = [Self::NoWindows, Self::WindowsNotTaken];

    /// Every reason owned by worker schedules, for the registry of reasons.
    pub const CODES: &'static [&'static str] =
        &[Self::NoWindows.code(), Self::WindowsNotTaken.code()];

    pub const fn code(self) -> &'static str {
        match self {
            Self::NoWindows => "TRANSCODE_WORKER_SCHEDULE_NO_WINDOWS",
            Self::WindowsNotTaken => "TRANSCODE_WORKER_SCHEDULE_WINDOWS_NOT_TAKEN",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|refusal| refusal.code() == code)
    }

    fn error(self) -> AppError {
        AppError::validation_refused(
            self.code(),
            match self {
                Self::NoWindows => "A worker's own schedule needs at least one window.",
                Self::WindowsNotTaken => "Only a worker's own schedule takes windows.",
            },
        )
    }
}

/// Check an operator's choice and give it its stored form.
pub fn checked_worker_schedule(input: WorkerScheduleInput) -> AppResult<WorkerSchedule> {
    let empty = input.schedule.windows.is_empty();
    match input.mode {
        WorkerScheduleMode::FollowInstance if empty => Ok(WorkerSchedule::FollowInstance),
        WorkerScheduleMode::Always if empty => Ok(WorkerSchedule::Always),
        WorkerScheduleMode::FollowInstance | WorkerScheduleMode::Always => {
            Err(WorkerScheduleRefusal::WindowsNotTaken.error())
        }
        WorkerScheduleMode::OwnWindows if empty => Err(WorkerScheduleRefusal::NoWindows.error()),
        WorkerScheduleMode::OwnWindows => {
            validate_schedule(&input.schedule).map_err(schedule_refusal)?;
            Ok(WorkerSchedule::OwnWindows(normalized(input.schedule)))
        }
    }
}

/// A worker's schedule and whether it may run jobs at the moment it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerScheduleState {
    pub schedule: WorkerSchedule,
    pub allowance: TranscodeAllowance,
}

/// The instance's settings and every schedule a worker has of its own, read
/// together at one instant.
#[derive(Clone, Debug)]
pub struct WorkerSchedules {
    settings: TranscodeSettings,
    own: HashMap<ExecutorRef, WorkerSchedule>,
    now: DateTime<Utc>,
}

impl WorkerSchedules {
    /// Whether the instance's pause switch is on.
    pub(crate) fn paused(&self) -> bool {
        self.settings.paused
    }

    /// The instance's own allowance.
    pub(crate) fn instance(&self) -> TranscodeAllowance {
        WorkerSchedule::FollowInstance.allowance(&self.settings, self.now, &Local)
    }

    /// The schedule of the worker with the dispatcher's id `worker_id`.
    pub fn of(&self, worker_id: &str) -> WorkerScheduleState {
        let schedule = self
            .own
            .get(&executor_ref(worker_id))
            .cloned()
            .unwrap_or_default();
        let allowance = schedule.allowance(&self.settings, self.now, &Local);
        WorkerScheduleState {
            schedule,
            allowance,
        }
    }
}

impl AppUseCase {
    /// Every worker's schedule: one read of the settings and one of the
    /// schedules, however many workers there are. For a caller that already
    /// checked the actor's permission.
    pub async fn transcode_worker_schedules(&self) -> AppResult<WorkerSchedules> {
        let settings = self.load_transcode_settings().await?;
        let own = self
            .services
            .config
            .transcode_executors
            .worker_schedules()
            .await?
            .into_iter()
            .collect();
        Ok(WorkerSchedules {
            settings,
            own,
            now: self.transcode_queue().now(),
        })
    }

    /// Set the schedule of the worker with the dispatcher's id `worker_id`.
    /// Editing a worker's schedule takes the permission editing that worker
    /// takes.
    pub async fn set_transcode_worker_schedule(
        &self,
        actor: &User,
        worker_id: &str,
        input: WorkerScheduleInput,
    ) -> AppResult<WorkerScheduleState> {
        let executor = executor_ref(worker_id);
        self.require_transcode_executor_admin(actor, &executor)
            .await?;
        self.ensure_transcoding_allowed()?;
        // The local worker is always there; the others may be gone.
        if executor != ExecutorRef::LocalFfmpeg {
            self.require_transcode_executor(&executor).await?;
        }
        let schedule = checked_worker_schedule(input)?;
        self.services
            .config
            .transcode_executors
            .set_worker_schedule(&executor, schedule.clone())
            .await?;
        self.ring_transcode_queue();
        self.transcode_queue().note_workers_changed();
        tracing::info!(
            executor_kind = executor.kind_str(),
            executor_id = executor.id(),
            mode = schedule.mode().code(),
            "saved a transcode worker's schedule"
        );
        Ok(self.transcode_worker_schedules().await?.of(worker_id))
    }
}

#[cfg(test)]
mod tests;
