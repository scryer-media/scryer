use chrono::TimeZone;
use scryer_domain::ScheduleWeekday::{
    self, Friday, Monday, Saturday, Sunday, Thursday, Tuesday, Wednesday,
};

use super::*;
use crate::transcoding::refusal;
use crate::transcoding::schedule::{TranscodeBlock, TranscodeWindow};

const EVERY_DAY: [ScheduleWeekday; 7] = [
    Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday,
];

fn daily(start: &str, end: &str) -> TranscodeSchedule {
    TranscodeSchedule {
        windows: vec![TranscodeWindow {
            days: EVERY_DAY.to_vec(),
            start_local: start.to_string(),
            end_local: end.to_string(),
        }],
    }
}

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 14, hour, 0, 0).unwrap()
}

fn instance(paused: bool, schedule: TranscodeSchedule) -> TranscodeSettings {
    TranscodeSettings { paused, schedule }
}

#[test]
fn a_worker_keeps_to_the_instance_its_own_windows_or_none() {
    let nights = instance(false, daily("01:00", "05:00"));
    let follows = WorkerSchedule::FollowInstance.allowance(&nights, at(12), &Utc);
    assert_eq!(
        follows,
        transcode_allowance(false, &nights.schedule, at(12), &Utc),
        "a worker with no schedule of its own is the instance's"
    );
    assert_eq!(follows.blocked_by, Some(TranscodeBlock::OutsideWindow));

    let own = WorkerSchedule::OwnWindows(daily("11:00", "14:00"));
    let open = own.allowance(&nights, at(12), &Utc);
    assert!(open.allowed);
    assert_eq!(open.changes_at, Some(at(14)));
    let closed = own.allowance(&nights, at(2), &Utc);
    assert_eq!(closed.blocked_by, Some(TranscodeBlock::OutsideWindow));
    assert_eq!(closed.changes_at, Some(at(11)));

    let always = WorkerSchedule::Always.allowance(&nights, at(12), &Utc);
    assert!(always.allowed);
    assert_eq!(always.changes_at, None);
}

#[test]
fn the_pause_switch_wins_over_every_schedule() {
    let paused = instance(true, TranscodeSchedule::default());
    for schedule in [
        WorkerSchedule::FollowInstance,
        WorkerSchedule::OwnWindows(daily("11:00", "14:00")),
        WorkerSchedule::Always,
    ] {
        let allowance = schedule.allowance(&paused, at(12), &Utc);
        assert!(!allowance.allowed, "{schedule:?}");
        assert_eq!(allowance.blocked_by, Some(TranscodeBlock::Paused));
    }
}

#[test]
fn a_choice_takes_windows_only_when_it_is_the_workers_own() {
    let check = |mode, schedule| checked_worker_schedule(WorkerScheduleInput { mode, schedule });
    let reason = |result: AppResult<WorkerSchedule>| {
        result.err().and_then(|error| error.validation_reason())
    };
    let none = TranscodeSchedule::default;
    assert_eq!(
        check(WorkerScheduleMode::FollowInstance, none()).unwrap(),
        WorkerSchedule::FollowInstance
    );
    assert_eq!(
        check(WorkerScheduleMode::Always, none()).unwrap(),
        WorkerSchedule::Always
    );
    assert_eq!(
        check(WorkerScheduleMode::OwnWindows, daily("1:00", "05:00")).unwrap(),
        WorkerSchedule::OwnWindows(daily("01:00", "05:00")),
        "stored as the instance schedule is"
    );
    assert_eq!(
        reason(check(WorkerScheduleMode::OwnWindows, none())),
        Some(WorkerScheduleRefusal::NoWindows.code())
    );
    for mode in [
        WorkerScheduleMode::FollowInstance,
        WorkerScheduleMode::Always,
    ] {
        assert_eq!(
            reason(check(mode, daily("01:00", "05:00"))),
            Some(WorkerScheduleRefusal::WindowsNotTaken.code())
        );
    }
    assert_eq!(
        reason(check(
            WorkerScheduleMode::OwnWindows,
            daily("25:00", "05:00")
        )),
        Some(refusal::ScheduleReason::WindowTimeInvalid.code()),
        "a window is refused as in the instance schedule"
    );
}

#[test]
fn stored_modes_and_refusals_convert_both_ways() {
    for mode in WorkerScheduleMode::ALL {
        assert_eq!(WorkerScheduleMode::from_code(mode.code()), Some(mode));
    }
    assert_eq!(WorkerScheduleMode::from_code("synthetic"), None);
    for refusal in WorkerScheduleRefusal::ALL {
        assert!(refusal.code().starts_with("TRANSCODE_WORKER_SCHEDULE_"));
        assert_eq!(
            WorkerScheduleRefusal::from_code(refusal.code()),
            Some(refusal)
        );
    }
    assert_eq!(WorkerScheduleRefusal::from_code("SYNTHETIC"), None);
}

#[test]
fn a_stored_schedule_that_cannot_be_read_follows_the_instance() {
    let own = daily("01:00", "05:00");
    assert_eq!(
        WorkerSchedule::from_stored("own_windows", Some(own.clone())),
        WorkerSchedule::OwnWindows(own.clone())
    );
    assert_eq!(
        WorkerSchedule::from_stored("always", None),
        WorkerSchedule::Always
    );
    for (mode, windows) in [
        ("follow_instance", None),
        ("synthetic", Some(own)),
        ("own_windows", None),
        ("own_windows", Some(TranscodeSchedule::default())),
        ("own_windows", Some(daily("25:00", "05:00"))),
    ] {
        assert_eq!(
            WorkerSchedule::from_stored(mode, windows),
            WorkerSchedule::FollowInstance,
            "{mode}"
        );
    }
}
