use crate::types::request_rules::*;

impl From<scryer_domain::MediaIssueRemediation> for MediaIssueRemediationValue {
    fn from(value: scryer_domain::MediaIssueRemediation) -> Self {
        match value {
            scryer_domain::MediaIssueRemediation::MarkBad => Self::MarkBad,
            scryer_domain::MediaIssueRemediation::RecycleAndSearch => Self::RecycleAndSearch,
        }
    }
}

impl From<MediaIssueRemediationValue> for scryer_domain::MediaIssueRemediation {
    fn from(value: MediaIssueRemediationValue) -> Self {
        match value {
            MediaIssueRemediationValue::MarkBad => Self::MarkBad,
            MediaIssueRemediationValue::RecycleAndSearch => Self::RecycleAndSearch,
        }
    }
}
