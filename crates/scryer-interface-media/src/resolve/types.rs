use crate::types::*;
use chrono::{DateTime, Utc};
use graphql_turbo::ID;
use scryer_interface_media_types::*;

impl From<scryer_application::FileScoreEvaluationView> for FileScoreEvaluationPayload {
    fn from(view: scryer_application::FileScoreEvaluationView) -> Self {
        let evaluation = view.evaluation;
        Self {
            score: evaluation.score,
            evaluated_at: evaluation.evaluated_at,
            needs_refresh: view.stale,
            time_sensitive: evaluation.time_sensitive,
            entries: evaluation
                .entries
                .into_iter()
                .map(|entry| ScoreEvaluationEntryPayload {
                    code: entry.code,
                    delta: entry.delta,
                    kind: entry.kind,
                    source: entry.source,
                    origin: entry.origin,
                })
                .collect(),
            rejection_codes: evaluation.rejection_codes,
        }
    }
}

impl From<scryer_domain::MediaIssueStatus> for MediaIssueStatusValue {
    fn from(value: scryer_domain::MediaIssueStatus) -> Self {
        match value {
            scryer_domain::MediaIssueStatus::Pending => Self::Pending,
            scryer_domain::MediaIssueStatus::Approved => Self::Approved,
            scryer_domain::MediaIssueStatus::Rejected => Self::Rejected,
            scryer_domain::MediaIssueStatus::Canceled => Self::Canceled,
        }
    }
}

impl From<scryer_domain::MediaIssueExecutionStatus> for MediaIssueExecutionStatusValue {
    fn from(value: scryer_domain::MediaIssueExecutionStatus) -> Self {
        match value {
            scryer_domain::MediaIssueExecutionStatus::None => Self::None,
            scryer_domain::MediaIssueExecutionStatus::Blocked => Self::Blocked,
            scryer_domain::MediaIssueExecutionStatus::Recycling => Self::Recycling,
            scryer_domain::MediaIssueExecutionStatus::RecycleFailed => Self::RecycleFailed,
            scryer_domain::MediaIssueExecutionStatus::NoEligibleRelease => Self::NoEligibleRelease,
            scryer_domain::MediaIssueExecutionStatus::DownloadQueued => Self::DownloadQueued,
            scryer_domain::MediaIssueExecutionStatus::ReplacementImported => {
                Self::ReplacementImported
            }
            scryer_domain::MediaIssueExecutionStatus::Searching => Self::Searching,
        }
    }
}

impl MediaIssuePayload {
    pub fn from_domain(issue: scryer_domain::MediaIssue) -> graphql_turbo::Result<Self> {
        let parse_timestamp = |value: &str, field: &str| {
            DateTime::parse_from_rfc3339(value)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|error| {
                    graphql_turbo::Error::new(format!("invalid {field} timestamp: {error}"))
                })
        };
        Ok(Self {
            id: issue.id.into(),
            library_id: issue.library_id.into(),
            title_id: issue.title_id.into(),
            media_file_id: issue.media_file_id.into(),
            file_name: Some(scryer_application::stored_paths::stored_file_name(
                &issue.file_path_snapshot,
            )),
            reporter_user_id: issue.reporter_user_id.into(),
            reason_code: issue.reason.as_str().to_string(),
            details: issue.details,
            remediation: issue.remediation.into(),
            authorized_remediation: issue.authorized_remediation.map(Into::into),
            status: issue.status.into(),
            affected_episode_ids: issue
                .affected_episode_ids
                .into_iter()
                .map(ID::from)
                .collect(),
            affected_series_movie_link_ids: issue
                .affected_series_movie_link_ids
                .into_iter()
                .map(ID::from)
                .collect(),
            rule_decision_id: issue.rule_decision_id.map(ID::from),
            blocklist_entry_id: issue.blocklist_id.map(ID::from),
            reviewed_by_user_id: issue.reviewed_by_user_id.map(ID::from),
            reviewed_at: issue
                .reviewed_at
                .map(|value| parse_timestamp(&value, "media issue reviewed_at"))
                .transpose()?,
            execution_status: issue.execution_status.into(),
            execution_error_code: issue.execution_error_code,
            created_at: parse_timestamp(&issue.created_at, "media issue created_at")?,
            updated_at: parse_timestamp(&issue.updated_at, "media issue updated_at")?,
        })
    }
}

impl From<ToastToneValue> for scryer_interface_core::toast_history::ToastTone {
    fn from(value: ToastToneValue) -> Self {
        match value {
            ToastToneValue::Success => Self::Success,
            ToastToneValue::Error => Self::Error,
            ToastToneValue::Warning => Self::Warning,
            ToastToneValue::Info => Self::Info,
            ToastToneValue::Neutral => Self::Neutral,
        }
    }
}

impl From<scryer_interface_core::toast_history::ToastTone> for ToastToneValue {
    fn from(value: scryer_interface_core::toast_history::ToastTone) -> Self {
        use scryer_interface_core::toast_history::ToastTone;
        match value {
            ToastTone::Success => Self::Success,
            ToastTone::Error => Self::Error,
            ToastTone::Warning => Self::Warning,
            ToastTone::Info => Self::Info,
            ToastTone::Neutral => Self::Neutral,
        }
    }
}

impl From<scryer_interface_core::toast_history::ToastTitleCard> for ToastTitleCardPayload {
    fn from(card: scryer_interface_core::toast_history::ToastTitleCard) -> Self {
        Self {
            name: card.name,
            year: card.year,
            poster_url: card.poster_url,
            release_name: card.release_name,
            title_path: card.title_path,
            activity_path: card.activity_path,
        }
    }
}

impl From<ToastTitleCardInput> for scryer_interface_core::toast_history::ToastTitleCard {
    fn from(card: ToastTitleCardInput) -> Self {
        Self {
            name: card.name,
            year: card.year,
            poster_url: card.poster_url,
            release_name: card.release_name,
            title_path: card.title_path,
            activity_path: card.activity_path,
        }
    }
}

impl From<scryer_interface_core::toast_history::ToastHistory> for ToastHistoryPayload {
    fn from(history: scryer_interface_core::toast_history::ToastHistory) -> Self {
        Self {
            unseen_count: i32::try_from(history.unseen_count).unwrap_or(i32::MAX),
            entries: history
                .entries
                .into_iter()
                .map(|entry| ToastHistoryEntryPayload {
                    key: entry.key,
                    tone: entry.tone.into(),
                    title: entry.title,
                    description: entry.description,
                    card: entry.card.map(Into::into),
                    dismissed_at: DateTime::<Utc>::from(entry.dismissed_at),
                    seen: entry.seen,
                })
                .collect(),
        }
    }
}

impl From<RecordToastInput> for scryer_interface_core::toast_history::RecordToastInput {
    fn from(input: RecordToastInput) -> Self {
        Self {
            key: input.key,
            tone: input.tone.into(),
            title: input.title,
            description: input.description,
            card: input.card.map(Into::into),
        }
    }
}
