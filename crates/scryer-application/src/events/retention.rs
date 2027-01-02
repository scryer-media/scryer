use scryer_domain::DomainEventType;

pub(crate) const OPERATIONAL_DOMAIN_EVENT_RETENTION_DAYS: i64 = 3;
pub(crate) const ACQUISITION_TELEMETRY_RETENTION_DAYS: i64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DomainEventRetentionClass {
    UserFacingHistory,
    OperationalProjection,
    AcquisitionTelemetry,
}

pub(crate) const fn retention_class_for_domain_event_type(
    event_type: DomainEventType,
) -> DomainEventRetentionClass {
    match event_type {
        DomainEventType::ImportSpaceBlocked
        | DomainEventType::ImportSpaceRestored
        | DomainEventType::TitleAdded
        | DomainEventType::TitleUpdated
        | DomainEventType::TitleRematched
        | DomainEventType::TitleMoved
        | DomainEventType::TitleDeleted
        | DomainEventType::MediaRequestSubmitted
        | DomainEventType::MediaRequestUpdated
        | DomainEventType::MediaRequestReopened
        | DomainEventType::MediaRequestApproved
        | DomainEventType::MediaRequestRejected
        | DomainEventType::MediaRequestCanceled
        | DomainEventType::MediaIssueSubmitted
        | DomainEventType::MediaIssueApproved
        | DomainEventType::MediaIssueRejected
        | DomainEventType::MediaIssueRecycleExecution
        | DomainEventType::MediaIssueUnmarked
        | DomainEventType::ConfigurationChanged
        | DomainEventType::MetadataHydrationUpdated
        | DomainEventType::ReleaseGrabbed
        | DomainEventType::DownloadFailed
        | DomainEventType::ReleaseBlocklisted
        | DomainEventType::ImportCompleted
        | DomainEventType::ImportRejected
        | DomainEventType::DownloadIgnored
        | DomainEventType::DownloadMissing
        | DomainEventType::MediaFileImported
        | DomainEventType::MediaFileAnalyzed
        | DomainEventType::MediaFileRenamed
        | DomainEventType::MediaFileReassigned
        | DomainEventType::MediaFileReleaseRecorded
        | DomainEventType::FilmFileLinked
        | DomainEventType::FilmFileLinkBroken
        | DomainEventType::FilmFileLinkCleared
        | DomainEventType::MediaFileDeleted
        | DomainEventType::MediaFileRestored
        | DomainEventType::MediaFileUpgraded
        | DomainEventType::ImportRequested
        | DomainEventType::ImportRecoveryCompleted
        | DomainEventType::DownloadQueueItemCommandIssued
        | DomainEventType::PostProcessingCompleted
        | DomainEventType::SubtitleDownloaded
        | DomainEventType::SubtitleSearchFailed
        | DomainEventType::SubtitleDeleted
        | DomainEventType::SubtitleBlocklisted
        | DomainEventType::SeedingStarted
        | DomainEventType::SeedingCompleted
        | DomainEventType::ListTitleAdded
        | DomainEventType::ListRequestSubmitted
        | DomainEventType::ListTitleLeft
        | DomainEventType::ListSyncFailed
        | DomainEventType::ListUnfollowed
        | DomainEventType::LifecycleRuleNotified => DomainEventRetentionClass::UserFacingHistory,
        DomainEventType::LibraryScanStarted
        | DomainEventType::LibraryScanTitleDiscovered
        | DomainEventType::LibraryScanDeltaRecorded
        | DomainEventType::LibraryScanProgressed
        | DomainEventType::LibraryScanCompleted
        | DomainEventType::LibraryScanCanceled
        | DomainEventType::LibraryScanFailed
        | DomainEventType::JobRunStarted
        | DomainEventType::JobRunCompleted
        | DomainEventType::JobRunFailed
        | DomainEventType::JobNextRunUpdated
        | DomainEventType::DownloadQueueItemUpserted
        | DomainEventType::DownloadQueueItemRemoved
        | DomainEventType::ListSyncFinished
        | DomainEventType::ListSubscriptionChanged
        | DomainEventType::LifecycleDeletionDatesChanged
        | DomainEventType::TitleArtworkChanged => DomainEventRetentionClass::OperationalProjection,
        DomainEventType::DiscoverySearchCompleted
        | DomainEventType::AcquisitionSearchCompleted
        | DomainEventType::AcquisitionCandidateRejected => {
            DomainEventRetentionClass::AcquisitionTelemetry
        }
    }
}

pub(crate) fn domain_event_types_for_class(
    class: DomainEventRetentionClass,
) -> Vec<DomainEventType> {
    DomainEventType::variants()
        .filter(|event_type| retention_class_for_domain_event_type(*event_type) == class)
        .collect()
}

pub fn user_facing_domain_event_types() -> Vec<DomainEventType> {
    domain_event_types_for_class(DomainEventRetentionClass::UserFacingHistory)
}

/// What the live feed carries to an open page: the history a member can read,
/// and the list and deletion-date announcements a page waits on, which stay
/// out of that history.
pub fn live_feed_domain_event_types() -> Vec<DomainEventType> {
    DomainEventType::variants()
        .filter(|event_type| {
            matches!(
                event_type,
                DomainEventType::ListSyncFinished
                    | DomainEventType::ListSubscriptionChanged
                    | DomainEventType::LifecycleDeletionDatesChanged
            ) || retention_class_for_domain_event_type(*event_type)
                == DomainEventRetentionClass::UserFacingHistory
        })
        .collect()
}

pub(crate) fn operational_domain_event_types() -> Vec<DomainEventType> {
    domain_event_types_for_class(DomainEventRetentionClass::OperationalProjection)
}

pub(crate) fn acquisition_telemetry_domain_event_types() -> Vec<DomainEventType> {
    domain_event_types_for_class(DomainEventRetentionClass::AcquisitionTelemetry)
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn domain_event_retention_classification_covers_known_types_without_duplicates() {
        let mut seen = HashSet::new();
        for event_type in DomainEventType::variants() {
            assert!(
                seen.insert(event_type.as_str()),
                "duplicate domain event type in retention classification: {}",
                event_type.as_str()
            );
        }

        assert_eq!(
            seen.len(),
            user_facing_domain_event_types().len()
                + operational_domain_event_types().len()
                + acquisition_telemetry_domain_event_types().len()
        );

        for event_type in user_facing_domain_event_types() {
            assert_eq!(
                retention_class_for_domain_event_type(event_type),
                DomainEventRetentionClass::UserFacingHistory
            );
        }

        for event_type in operational_domain_event_types() {
            assert_eq!(
                retention_class_for_domain_event_type(event_type),
                DomainEventRetentionClass::OperationalProjection
            );
        }

        assert_eq!(
            acquisition_telemetry_domain_event_types(),
            vec![
                DomainEventType::DiscoverySearchCompleted,
                DomainEventType::AcquisitionSearchCompleted,
                DomainEventType::AcquisitionCandidateRejected,
            ]
        );
    }
}
