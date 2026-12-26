use super::*;
use crate::transcoding::TranscodeSettings;
use crate::transcoding::refusal;
use crate::transcoding::schedule::{TranscodeBlock, TranscodeSchedule, TranscodeWindow};
use scryer_domain::ScheduleWeekday;

fn window(days: &[ScheduleWeekday], start: &str, end: &str) -> TranscodeWindow {
    TranscodeWindow {
        days: days.to_vec(),
        start_local: start.to_string(),
        end_local: end.to_string(),
    }
}

fn update(paused: bool, windows: Vec<TranscodeWindow>) -> TranscodeSettings {
    TranscodeSettings {
        paused,
        schedule: TranscodeSchedule { windows },
    }
}

fn window_index(error: &AppError) -> Option<RefusalFactValue> {
    error
        .refusal_facts()
        .iter()
        .find(|fact| fact.key == refusal::WINDOW_INDEX_FACT)
        .map(|fact| fact.value.clone())
}

#[tokio::test]
async fn transcoding_defaults_to_running_at_any_time() {
    let (app, admin) = bootstrap();
    let state = app.get_transcode_settings(&admin).await.expect("read");
    assert!(!state.settings.paused);
    assert!(state.settings.schedule.windows.is_empty());
    assert!(state.allowance.allowed);
    assert_eq!(state.allowance.changes_at, None);
}

#[tokio::test]
async fn transcoding_settings_save_tidied_and_report_the_pause() {
    let (app, admin) = bootstrap();
    let saved = app
        .update_transcode_settings(
            &admin,
            update(
                true,
                vec![window(
                    &[
                        ScheduleWeekday::Sunday,
                        ScheduleWeekday::Monday,
                        ScheduleWeekday::Sunday,
                    ],
                    "1:00",
                    "7:30",
                )],
            ),
        )
        .await
        .expect("saved");
    let expected = vec![window(
        &[ScheduleWeekday::Monday, ScheduleWeekday::Sunday],
        "01:00",
        "07:30",
    )];
    assert_eq!(saved.settings.schedule.windows, expected);
    assert!(saved.settings.paused);
    assert_eq!(saved.allowance.blocked_by, Some(TranscodeBlock::Paused));

    let read = app.get_transcode_settings(&admin).await.expect("read");
    assert_eq!(read.settings, saved.settings);
}

#[tokio::test]
async fn transcoding_schedule_refusals_name_the_window() {
    let (app, admin) = bootstrap();
    let error = app
        .update_transcode_settings(
            &admin,
            update(
                false,
                vec![
                    window(&[ScheduleWeekday::Monday], "09:00", "17:00"),
                    window(&[], "09:00", "17:00"),
                ],
            ),
        )
        .await
        .expect_err("a window without days");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ScheduleReason::WindowWithoutDays.code())
    );
    assert_eq!(
        window_index(&error),
        Some(RefusalFactValue::Text("1".to_string()))
    );

    let error = app
        .update_transcode_settings(
            &admin,
            update(
                false,
                vec![window(&[ScheduleWeekday::Monday], "9", "17:00")],
            ),
        )
        .await
        .expect_err("a start that is not a time");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ScheduleReason::WindowTimeInvalid.code())
    );
    assert_eq!(
        window_index(&error),
        Some(RefusalFactValue::Text("0".to_string()))
    );

    let error = app
        .update_transcode_settings(
            &admin,
            update(
                false,
                vec![
                    window(&[ScheduleWeekday::Monday], "09:00", "17:00");
                    crate::transcoding::schedule::MAX_WINDOWS + 1
                ],
            ),
        )
        .await
        .expect_err("too many windows");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ScheduleReason::TooManyWindows.code())
    );

    // Nothing refused was stored.
    let read = app.get_transcode_settings(&admin).await.expect("read");
    assert!(read.settings.schedule.windows.is_empty());
}

#[tokio::test]
async fn transcoding_settings_need_catalog_settings_permission() {
    let (app, _admin) = bootstrap();
    let mut actor = test_admin_user();
    actor.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    assert!(app.get_transcode_settings(&actor).await.is_err());
    assert!(
        app.update_transcode_settings(&actor, update(true, Vec::new()))
            .await
            .is_err()
    );
}
