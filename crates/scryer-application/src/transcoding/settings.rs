use chrono::{DateTime, Local, Utc};

use super::refusal;
use super::schedule::{
    MAX_WINDOWS, ScheduleProblem, TranscodeAllowance, TranscodeSchedule, normalized,
    transcode_allowance, validate_schedule,
};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// Whether transcoding is paused. Default off.
pub const TRANSCODE_PAUSED_KEY: &str = "transcode.paused";
/// The weekly windows transcoding may run in. Default none: always allowed.
pub const TRANSCODE_SCHEDULE_KEY: &str = "transcode.schedule";

/// The stored transcoding settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeSettings {
    pub paused: bool,
    pub schedule: TranscodeSchedule,
}

/// The settings with the allowance they give at the moment they were read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeSettingsState {
    pub settings: TranscodeSettings,
    pub allowance: TranscodeAllowance,
}

impl AppUseCase {
    pub(crate) async fn load_transcode_settings(&self) -> AppResult<TranscodeSettings> {
        Ok(TranscodeSettings {
            paused: self
                .read_setting_bool_value(TRANSCODE_PAUSED_KEY, None)
                .await?
                .unwrap_or(false),
            schedule: self
                .read_setting_json_value::<TranscodeSchedule>(TRANSCODE_SCHEDULE_KEY, None)
                .await?
                // A stored schedule that no longer validates is not enforced
                // half-way; it reads as none until it is saved again.
                .filter(|schedule| validate_schedule(schedule).is_ok())
                .unwrap_or_default(),
        })
    }

    fn transcode_settings_state(
        settings: TranscodeSettings,
        now: DateTime<Utc>,
    ) -> TranscodeSettingsState {
        let allowance = transcode_allowance(settings.paused, &settings.schedule, now, &Local);
        TranscodeSettingsState {
            settings,
            allowance,
        }
    }

    /// The transcoding settings and whether transcoding is allowed now.
    pub async fn get_transcode_settings(&self, actor: &User) -> AppResult<TranscodeSettingsState> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let settings = self.load_transcode_settings().await?;
        Ok(Self::transcode_settings_state(settings, Utc::now()))
    }

    /// Validate and save the transcoding settings.
    pub async fn update_transcode_settings(
        &self,
        actor: &User,
        input: TranscodeSettings,
    ) -> AppResult<TranscodeSettingsState> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        validate_schedule(&input.schedule).map_err(schedule_refusal)?;
        let schedule = normalized(input.schedule);
        // While the host turned transcoding off, the only save taken is one
        // that pauses and leaves the schedule as it is: it only stops.
        if self.transcoding_disabled_by_environment()
            && !(input.paused && self.load_transcode_settings().await?.schedule == schedule)
        {
            self.ensure_transcoding_allowed()?;
        }
        let values = vec![
            (
                TRANSCODE_PAUSED_KEY.to_string(),
                scryer_codec::json::to_string(&input.paused)
                    .map_err(|error| AppError::Repository(error.to_string()))?,
            ),
            (
                TRANSCODE_SCHEDULE_KEY.to_string(),
                scryer_codec::json::to_string(&schedule)
                    .map_err(|error| AppError::Repository(error.to_string()))?,
            ),
        ];
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &values,
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;

        self.ring_transcode_queue();
        // A worker on the instance schedule may run at other times now.
        self.transcode_queue().note_workers_changed();
        self.emit_configuration_changed_event(
            actor,
            "transcode_settings",
            None,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        let _ = self.runtime.events.settings_changed_broadcast.send(vec![
            TRANSCODE_PAUSED_KEY.to_string(),
            TRANSCODE_SCHEDULE_KEY.to_string(),
        ]);
        let settings = self.load_transcode_settings().await?;
        Ok(Self::transcode_settings_state(settings, Utc::now()))
    }
}

/// The refusal of a schedule with a problem in one of its windows.
pub(super) fn schedule_refusal((problem, index): (ScheduleProblem, usize)) -> AppError {
    match problem {
        ScheduleProblem::TooManyWindows => AppError::validation_refused_with_facts(
            refusal::ScheduleReason::TooManyWindows.code(),
            format!("A transcoding schedule holds at most {MAX_WINDOWS} windows."),
            vec![RefusalFact::new(
                refusal::MAX_WINDOWS_FACT,
                MAX_WINDOWS.to_string(),
            )],
        ),
        ScheduleProblem::NoDays => AppError::validation_refused_with_facts(
            refusal::ScheduleReason::WindowWithoutDays.code(),
            format!("Transcoding window {} names no day.", index + 1),
            vec![RefusalFact::new(
                refusal::WINDOW_INDEX_FACT,
                index.to_string(),
            )],
        ),
        ScheduleProblem::TimeInvalid => AppError::validation_refused_with_facts(
            refusal::ScheduleReason::WindowTimeInvalid.code(),
            format!(
                "Transcoding window {} needs a start and end time between 00:00 and 23:59.",
                index + 1
            ),
            vec![RefusalFact::new(
                refusal::WINDOW_INDEX_FACT,
                index.to_string(),
            )],
        ),
    }
}
