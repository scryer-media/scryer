use chrono::{TimeZone, Utc};
use chrono_tz::America::New_York;
use scryer_domain::ScheduleWeekday::{self, *};

use super::*;

fn window(days: &[ScheduleWeekday], start: &str, end: &str) -> TranscodeWindow {
    TranscodeWindow {
        days: days.to_vec(),
        start_local: start.to_string(),
        end_local: end.to_string(),
    }
}

fn schedule(windows: Vec<TranscodeWindow>) -> TranscodeSchedule {
    TranscodeSchedule { windows }
}

fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

fn allowed_until(at: DateTime<Utc>) -> TranscodeAllowance {
    TranscodeAllowance {
        allowed: true,
        blocked_by: None,
        changes_at: Some(at),
    }
}

fn blocked_until(at: DateTime<Utc>) -> TranscodeAllowance {
    TranscodeAllowance {
        allowed: false,
        blocked_by: Some(TranscodeBlock::OutsideWindow),
        changes_at: Some(at),
    }
}

// 2026-12-07 is a Monday.

#[test]
fn no_windows_is_always_allowed() {
    let allowance = transcode_allowance(
        false,
        &TranscodeSchedule::default(),
        utc(2026, 12, 7, 3, 0),
        &Utc,
    );
    assert_eq!(allowance, always_allowed());
}

#[test]
fn the_pause_switch_blocks_with_no_change_of_its_own() {
    let workday = schedule(vec![window(&[Monday], "09:00", "17:00")]);
    for schedule in [TranscodeSchedule::default(), workday] {
        let allowance = transcode_allowance(true, &schedule, utc(2026, 12, 7, 10, 0), &Utc);
        assert_eq!(
            allowance,
            TranscodeAllowance {
                allowed: false,
                blocked_by: Some(TranscodeBlock::Paused),
                changes_at: None,
            }
        );
    }
}

#[test]
fn a_day_window_opens_and_closes_on_its_day() {
    let workday = schedule(vec![window(&[Monday], "09:00", "17:00")]);
    let at = |now| transcode_allowance(false, &workday, now, &Utc);

    assert_eq!(
        at(utc(2026, 12, 7, 10, 0)),
        allowed_until(utc(2026, 12, 7, 17, 0))
    );
    assert_eq!(
        at(utc(2026, 12, 7, 9, 0)),
        allowed_until(utc(2026, 12, 7, 17, 0))
    );
    // The end is the first blocked minute.
    assert_eq!(
        at(utc(2026, 12, 7, 17, 0)),
        blocked_until(utc(2026, 12, 14, 9, 0))
    );
    assert_eq!(
        at(utc(2026, 12, 7, 8, 59)),
        blocked_until(utc(2026, 12, 7, 9, 0))
    );
    // Late Sunday waits for Monday morning across the week boundary.
    assert_eq!(
        at(utc(2026, 12, 13, 23, 30)),
        blocked_until(utc(2026, 12, 14, 9, 0))
    );
}

#[test]
fn a_window_past_midnight_runs_into_the_next_day() {
    let nights = schedule(vec![window(&[Friday], "22:00", "06:00")]);
    let at = |now| transcode_allowance(false, &nights, now, &Utc);

    // Friday 2026-12-11.
    assert_eq!(
        at(utc(2026, 12, 11, 21, 0)),
        blocked_until(utc(2026, 12, 11, 22, 0))
    );
    assert_eq!(
        at(utc(2026, 12, 11, 23, 0)),
        allowed_until(utc(2026, 12, 12, 6, 0))
    );
    // Saturday's early hours belong to Friday's window.
    assert_eq!(
        at(utc(2026, 12, 12, 3, 0)),
        allowed_until(utc(2026, 12, 12, 6, 0))
    );
    assert_eq!(
        at(utc(2026, 12, 12, 6, 0)),
        blocked_until(utc(2026, 12, 18, 22, 0))
    );
}

#[test]
fn windows_that_meet_at_midnight_join() {
    let evenings = schedule(vec![
        window(&[Monday], "18:00", "00:00"),
        window(&[Tuesday], "00:00", "08:00"),
    ]);
    assert_eq!(
        transcode_allowance(false, &evenings, utc(2026, 12, 7, 20, 0), &Utc),
        allowed_until(utc(2026, 12, 8, 8, 0))
    );
}

#[test]
fn windows_covering_the_whole_week_never_close() {
    let every_day = [
        Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday,
    ];
    let whole_days = schedule(vec![window(&every_day, "00:00", "00:00")]);
    let shifted = schedule(vec![window(&every_day, "07:30", "07:30")]);
    for schedule in [whole_days, shifted] {
        assert_eq!(
            transcode_allowance(false, &schedule, utc(2026, 12, 9, 7, 30), &Utc),
            always_allowed()
        );
    }
}

#[test]
fn a_week_with_one_gap_reports_the_gap() {
    let every_day_but = schedule(vec![
        window(
            &[Monday, Tuesday, Wednesday, Thursday, Friday, Saturday],
            "00:00",
            "00:00",
        ),
        window(&[Sunday], "00:00", "12:00"),
    ]);
    assert_eq!(
        transcode_allowance(false, &every_day_but, utc(2026, 12, 9, 10, 0), &Utc),
        allowed_until(utc(2026, 12, 13, 12, 0))
    );
    assert_eq!(
        transcode_allowance(false, &every_day_but, utc(2026, 12, 13, 15, 0), &Utc),
        blocked_until(utc(2026, 12, 14, 0, 0))
    );
}

#[test]
fn local_days_follow_the_instance_zone() {
    let workday = schedule(vec![window(&[Monday], "09:00", "17:00")]);
    // Monday 2026-12-07 09:00 EST is 14:00 UTC.
    assert_eq!(
        transcode_allowance(false, &workday, utc(2026, 12, 7, 13, 0), &New_York),
        blocked_until(utc(2026, 12, 7, 14, 0))
    );
    // 02:00 UTC on Tuesday is still Monday evening in New York.
    assert_eq!(
        transcode_allowance(false, &workday, utc(2026, 12, 8, 2, 0), &New_York),
        blocked_until(utc(2026, 12, 14, 14, 0))
    );
}

#[test]
fn spring_forward_shortens_a_window_and_slides_a_start_in_the_gap() {
    // Sunday 2026-03-08: 02:00 EST jumps to 03:00 EDT.
    let early = schedule(vec![window(&[Sunday], "01:00", "04:00")]);
    // 01:00 EST is 06:00 UTC; 04:00 EDT is 08:00 UTC: two real hours.
    assert_eq!(
        transcode_allowance(false, &early, utc(2026, 3, 8, 6, 30), &New_York),
        allowed_until(utc(2026, 3, 8, 8, 0))
    );

    let in_gap = schedule(vec![window(&[Sunday], "02:30", "05:00")]);
    // 02:30 does not exist; the window opens at 03:00 EDT, 07:00 UTC.
    assert_eq!(
        transcode_allowance(false, &in_gap, utc(2026, 3, 8, 6, 45), &New_York),
        blocked_until(utc(2026, 3, 8, 7, 0))
    );
}

#[test]
fn fall_back_lengthens_a_window_and_takes_the_earlier_repeated_time() {
    // Sunday 2026-11-01: 02:00 EDT falls back to 01:00 EST.
    let early = schedule(vec![window(&[Sunday], "00:00", "03:00")]);
    // 00:00 EDT is 04:00 UTC; 03:00 EST is 08:00 UTC: four real hours.
    assert_eq!(
        transcode_allowance(false, &early, utc(2026, 11, 1, 7, 30), &New_York),
        allowed_until(utc(2026, 11, 1, 8, 0))
    );

    let repeated = schedule(vec![window(&[Sunday], "01:30", "05:00")]);
    // 01:30 happens twice; the window opens at the first, 05:30 UTC (EDT).
    assert_eq!(
        transcode_allowance(false, &repeated, utc(2026, 11, 1, 5, 0), &New_York),
        blocked_until(utc(2026, 11, 1, 5, 30))
    );
}

#[test]
fn validation_names_the_window_and_normalizing_tidies_it() {
    assert_eq!(
        validate_schedule(&schedule(vec![
            window(&[Monday], "09:00", "17:00"),
            window(&[], "09:00", "17:00"),
        ])),
        Err((ScheduleProblem::NoDays, 1))
    );
    assert_eq!(
        validate_schedule(&schedule(vec![window(&[Monday], "25:00", "17:00")])),
        Err((ScheduleProblem::TimeInvalid, 0))
    );
    assert_eq!(
        validate_schedule(&schedule(vec![
            window(&[Monday], "09:00", "17:00");
            MAX_WINDOWS + 1
        ])),
        Err((ScheduleProblem::TooManyWindows, MAX_WINDOWS))
    );
    assert_eq!(
        normalized(schedule(vec![window(
            &[Friday, Monday, Friday],
            " 9:05",
            "17:00"
        )])),
        schedule(vec![window(&[Monday, Friday], "09:05", "17:00")])
    );
}

#[test]
fn the_stored_schedule_reads_back_from_json() {
    let stored =
        r#"{"windows":[{"days":["monday","sunday"],"start_local":"22:00","end_local":"06:00"}]}"#;
    let parsed: TranscodeSchedule = serde_json::from_str(stored).expect("parses");
    assert_eq!(
        parsed,
        schedule(vec![window(&[Monday, Sunday], "22:00", "06:00")])
    );
    assert_eq!(
        serde_json::from_str::<TranscodeSchedule>("{}").expect("parses"),
        TranscodeSchedule::default()
    );
}
