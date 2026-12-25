use crate::types::post_processing::*;
use scryer_domain::{ScheduleWeekday, ScriptLanguage, ScriptSchedule, ScriptTrigger};

impl From<ScriptLanguage> for ScriptLanguageValue {
    fn from(value: ScriptLanguage) -> Self {
        match value {
            ScriptLanguage::Shell => Self::Shell,
            ScriptLanguage::Python => Self::Python,
            ScriptLanguage::PowerShell => Self::PowerShell,
            ScriptLanguage::Batch => Self::Batch,
            ScriptLanguage::Go => Self::Go,
        }
    }
}

impl From<ScriptLanguageValue> for ScriptLanguage {
    fn from(value: ScriptLanguageValue) -> Self {
        match value {
            ScriptLanguageValue::Shell => Self::Shell,
            ScriptLanguageValue::Python => Self::Python,
            ScriptLanguageValue::PowerShell => Self::PowerShell,
            ScriptLanguageValue::Batch => Self::Batch,
            ScriptLanguageValue::Go => Self::Go,
        }
    }
}

impl From<ScriptTrigger> for ScriptTriggerValue {
    fn from(value: ScriptTrigger) -> Self {
        match value {
            ScriptTrigger::PostImport => Self::PostImport,
            ScriptTrigger::Schedule => Self::Schedule,
        }
    }
}

impl From<ScriptTriggerValue> for ScriptTrigger {
    fn from(value: ScriptTriggerValue) -> Self {
        match value {
            ScriptTriggerValue::PostImport => Self::PostImport,
            ScriptTriggerValue::Schedule => Self::Schedule,
        }
    }
}

impl From<ScheduleWeekday> for ScheduleWeekdayValue {
    fn from(value: ScheduleWeekday) -> Self {
        match value {
            ScheduleWeekday::Monday => Self::Monday,
            ScheduleWeekday::Tuesday => Self::Tuesday,
            ScheduleWeekday::Wednesday => Self::Wednesday,
            ScheduleWeekday::Thursday => Self::Thursday,
            ScheduleWeekday::Friday => Self::Friday,
            ScheduleWeekday::Saturday => Self::Saturday,
            ScheduleWeekday::Sunday => Self::Sunday,
        }
    }
}

impl From<ScheduleWeekdayValue> for ScheduleWeekday {
    fn from(value: ScheduleWeekdayValue) -> Self {
        match value {
            ScheduleWeekdayValue::Monday => Self::Monday,
            ScheduleWeekdayValue::Tuesday => Self::Tuesday,
            ScheduleWeekdayValue::Wednesday => Self::Wednesday,
            ScheduleWeekdayValue::Thursday => Self::Thursday,
            ScheduleWeekdayValue::Friday => Self::Friday,
            ScheduleWeekdayValue::Saturday => Self::Saturday,
            ScheduleWeekdayValue::Sunday => Self::Sunday,
        }
    }
}

impl ScriptScheduleInput {
    /// The domain schedule, or the name of the field the chosen kind is missing.
    pub fn into_domain(self) -> Result<ScriptSchedule, &'static str> {
        Ok(match self.kind {
            ScriptScheduleKindValue::Manual => ScriptSchedule::Manual,
            ScriptScheduleKindValue::Interval => ScriptSchedule::Interval {
                every_seconds: i64::from(self.every_seconds.ok_or("everySeconds")?),
            },
            ScriptScheduleKindValue::Daily => ScriptSchedule::Daily {
                time_local: self.time_local.ok_or("timeLocal")?,
            },
            ScriptScheduleKindValue::Weekly => ScriptSchedule::Weekly {
                days: self
                    .days
                    .ok_or("days")?
                    .into_iter()
                    .map(ScheduleWeekday::from)
                    .collect(),
                time_local: self.time_local.ok_or("timeLocal")?,
            },
            ScriptScheduleKindValue::Cron => ScriptSchedule::Cron {
                expression: self.expression.ok_or("expression")?,
            },
        })
    }
}

impl From<ScriptSchedule> for ScriptSchedulePayload {
    fn from(value: ScriptSchedule) -> Self {
        let empty = Self {
            kind: ScriptScheduleKindValue::Manual,
            every_seconds: None,
            time_local: None,
            days: None,
            expression: None,
        };
        match value {
            ScriptSchedule::Manual => empty,
            ScriptSchedule::Interval { every_seconds } => Self {
                kind: ScriptScheduleKindValue::Interval,
                every_seconds: Some(i32::try_from(every_seconds).unwrap_or(i32::MAX)),
                ..empty
            },
            ScriptSchedule::Daily { time_local } => Self {
                kind: ScriptScheduleKindValue::Daily,
                time_local: Some(time_local),
                ..empty
            },
            ScriptSchedule::Weekly { days, time_local } => Self {
                kind: ScriptScheduleKindValue::Weekly,
                time_local: Some(time_local),
                days: Some(days.into_iter().map(ScheduleWeekdayValue::from).collect()),
                ..empty
            },
            ScriptSchedule::Cron { expression } => Self {
                kind: ScriptScheduleKindValue::Cron,
                expression: Some(expression),
                ..empty
            },
        }
    }
}
