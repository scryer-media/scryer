//! When transcoding is allowed to run.
//!
//! A schedule is a list of weekly windows in the instance's local time. With
//! no windows transcoding is always allowed; with windows it is allowed only
//! inside one. A window whose end is not after its start runs past midnight
//! into the next day, and one whose end equals its start lasts a full day.
//!
//! [`transcode_allowance`] answers "is transcoding allowed at this instant,
//! and when does that next change", pure over the stored settings and a
//! supplied instant and zone. Local times follow the script schedule's
//! daylight-saving rules: a time inside a spring-forward gap slides to the
//! first minute that exists, and a time that occurs twice resolves to the
//! earlier instant.
//!
//! The rule it serves: a job running when a blocked time begins is paused and
//! resumes when the block lifts, and a queued job does not start during a
//! blocked time.

use chrono::{DateTime, Datelike, NaiveDate, TimeDelta, TimeZone, Utc};
use scryer_domain::ScheduleWeekday;
use serde::{Deserialize, Serialize};

use crate::scripts::schedule::{
    parse_local_time_of_day, resolve_scheduled_time_in, to_chrono_weekday,
};

/// The most windows a schedule may hold.
pub const MAX_WINDOWS: usize = 28;

/// One weekly window: on each listed day from `start_local` to `end_local`
/// (`HH:MM`, instance-local).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeWindow {
    pub days: Vec<ScheduleWeekday>,
    pub start_local: String,
    pub end_local: String,
}

/// The stored schedule. No windows means always allowed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeSchedule {
    #[serde(default)]
    pub windows: Vec<TranscodeWindow>,
}

/// Why transcoding is not allowed at an instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscodeBlock {
    /// The pause switch is on. Only an operator lifts it.
    Paused,
    /// The instant is outside every window.
    OutsideWindow,
}

/// Whether transcoding is allowed at an instant, and when that next changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscodeAllowance {
    pub allowed: bool,
    pub blocked_by: Option<TranscodeBlock>,
    /// The next instant the answer flips; `None` when it never does on its
    /// own (no windows, windows that cover the whole week, or paused).
    pub changes_at: Option<DateTime<Utc>>,
}

/// Local days read on each side of the instant. A window starts at most one
/// day before the day it ends, and a week of windows repeats, so this span
/// holds the window around the instant and the next change after it.
const DAYS_BEFORE: i64 = 2;
const DAYS_AFTER: i64 = 9;

/// Whether transcoding is allowed at `now` in zone `tz`, given the pause
/// switch and a schedule that has passed [`validate_schedule`].
pub fn transcode_allowance<Tz: TimeZone>(
    paused: bool,
    schedule: &TranscodeSchedule,
    now: DateTime<Utc>,
    tz: &Tz,
) -> TranscodeAllowance {
    if paused {
        return TranscodeAllowance {
            allowed: false,
            blocked_by: Some(TranscodeBlock::Paused),
            changes_at: None,
        };
    }
    if schedule.windows.is_empty() {
        return always_allowed();
    }
    let intervals = merged_intervals(schedule, now, tz);
    let horizon_start = intervals.first().map(|(start, _)| *start);
    if let Some((start, end)) = intervals
        .iter()
        .find(|(start, end)| *start <= now && now < *end)
    {
        // An interval that runs over the whole span read never closes:
        // the windows cover every hour of the week.
        let span_end = now + TimeDelta::days(DAYS_AFTER - 1);
        if Some(*start) == horizon_start && *end >= span_end {
            return always_allowed();
        }
        return TranscodeAllowance {
            allowed: true,
            blocked_by: None,
            changes_at: Some(*end),
        };
    }
    TranscodeAllowance {
        allowed: false,
        blocked_by: Some(TranscodeBlock::OutsideWindow),
        changes_at: intervals
            .iter()
            .map(|(start, _)| *start)
            .find(|start| *start > now),
    }
}

fn always_allowed() -> TranscodeAllowance {
    TranscodeAllowance {
        allowed: true,
        blocked_by: None,
        changes_at: None,
    }
}

/// The allowed intervals around `now`, sorted and with overlapping or
/// touching intervals joined.
fn merged_intervals<Tz: TimeZone>(
    schedule: &TranscodeSchedule,
    now: DateTime<Utc>,
    tz: &Tz,
) -> Vec<(DateTime<Utc>, DateTime<Utc>)> {
    let today = now.with_timezone(tz).date_naive();
    let mut intervals = Vec::new();
    for offset in -DAYS_BEFORE..=DAYS_AFTER {
        let Some(date) = today.checked_add_signed(TimeDelta::days(offset)) else {
            continue;
        };
        for window in &schedule.windows {
            if !window
                .days
                .iter()
                .any(|day| to_chrono_weekday(*day) == date.weekday())
            {
                continue;
            }
            if let Some(interval) = window_interval(window, date, tz) {
                intervals.push(interval);
            }
        }
    }
    intervals.sort();
    let mut merged: Vec<(DateTime<Utc>, DateTime<Utc>)> = Vec::with_capacity(intervals.len());
    for (start, end) in intervals {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    merged
}

/// The instants a window covers when it starts on `date`.
fn window_interval<Tz: TimeZone>(
    window: &TranscodeWindow,
    date: NaiveDate,
    tz: &Tz,
) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    let (start_hour, start_minute) = parse_local_time_of_day(&window.start_local).ok()?;
    let (end_hour, end_minute) = parse_local_time_of_day(&window.end_local).ok()?;
    let end_date = if (end_hour, end_minute) > (start_hour, start_minute) {
        date
    } else {
        date.succ_opt()?
    };
    let start = resolve_scheduled_time_in(tz, date, start_hour, start_minute)?;
    let end = resolve_scheduled_time_in(tz, end_date, end_hour, end_minute)?;
    let (start, end) = (start.with_timezone(&Utc), end.with_timezone(&Utc));
    (start < end).then_some((start, end))
}

/// Why a schedule is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleProblem {
    TooManyWindows,
    NoDays,
    TimeInvalid,
}

/// The first problem with `schedule` and the index of the window it is in.
pub fn validate_schedule(schedule: &TranscodeSchedule) -> Result<(), (ScheduleProblem, usize)> {
    if schedule.windows.len() > MAX_WINDOWS {
        return Err((ScheduleProblem::TooManyWindows, MAX_WINDOWS));
    }
    for (index, window) in schedule.windows.iter().enumerate() {
        if window.days.is_empty() {
            return Err((ScheduleProblem::NoDays, index));
        }
        if parse_local_time_of_day(&window.start_local).is_err()
            || parse_local_time_of_day(&window.end_local).is_err()
        {
            return Err((ScheduleProblem::TimeInvalid, index));
        }
    }
    Ok(())
}

/// The schedule as stored: days in week order without repeats, times
/// trimmed and zero-padded.
pub fn normalized(schedule: TranscodeSchedule) -> TranscodeSchedule {
    TranscodeSchedule {
        windows: schedule
            .windows
            .into_iter()
            .map(|window| {
                let mut days = window.days;
                days.sort();
                days.dedup();
                TranscodeWindow {
                    days,
                    start_local: padded(&window.start_local),
                    end_local: padded(&window.end_local),
                }
            })
            .collect(),
    }
}

fn padded(value: &str) -> String {
    parse_local_time_of_day(value)
        .map(|(hour, minute)| format!("{hour:02}:{minute:02}"))
        .unwrap_or_else(|_| value.trim().to_string())
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
