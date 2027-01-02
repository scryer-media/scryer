use crate::ports::{NOTIFICATION_REQUEST_SCHEMA_VERSION, NotificationMediaRequestPayload};
use crate::url_redaction::redact_optional_url_credentials;
use crate::{
    AppUseCase, NotificationActorPayload, NotificationAppPayload, NotificationDownloadPayload,
    NotificationEpisodePayload, NotificationExternalIdsPayload, NotificationFilePayload,
    NotificationImportPayload, NotificationMediaFilePayload, NotificationMediaUpdatePayload,
    NotificationMediaUpdateTypePayload, NotificationPayload, NotificationReleasePayload,
    NotificationSeverityPayload, NotificationTitleMovePayload, NotificationTitlePayload,
};
use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType, DomainExternalIds,
    DownloadFailedEventData, Episode, ExternalId, ImportCompletedEventData,
    ImportRejectedEventData, LifecycleRuleNotifiedEventData, ListRequestSubmittedEventData,
    ListSyncFailedEventData, ListTitleAddedEventData, ListTitleLeftEventData,
    ListUnfollowedEventData, MediaFileDeletedEventData, MediaFileDeletedReason,
    MediaFileRenamedEventData, MediaFileRestoredEventData, MediaFileUpgradedEventData,
    MediaPathUpdate, MediaRequestResolvedEventData, MediaRequestSubmittedEventData,
    MediaUpdateType, NotificationEventType, NotificationTargetKind,
    PostProcessingCompletedEventData, PostProcessingResult, ReleaseGrabbedEventData,
    SubtitleDownloadedEventData, SubtitleSearchFailedEventData, Title, TitleAddedEventData,
    TitleContextSnapshot, TitleDeletedEventData, TitleMovedEventData,
};
use std::collections::{BTreeMap, BTreeSet};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info, warn};

const NOTIFICATION_SUBSCRIBER: &str = "notification_dispatcher";
const NOTIFICATION_BATCH_LIMIT: usize = 100;

macro_rules! notification_event_mappings {
    ($macro:ident $(, $extra:expr)*) => {
        $macro! {
            $($extra,)*
            import_space_blocked => DomainEventPayload::ImportSpaceBlocked(_) => DomainEventPayload::ImportSpaceBlocked(data) => DomainEventType::ImportSpaceBlocked => NotificationEventType::HealthIssue => build_import_space_notification(data),
            import_space_restored => DomainEventPayload::ImportSpaceRestored(_) => DomainEventPayload::ImportSpaceRestored(data) => DomainEventType::ImportSpaceRestored => NotificationEventType::HealthRestored => build_import_space_notification(data),
            title_added => DomainEventPayload::TitleAdded(_) => DomainEventPayload::TitleAdded(data) => DomainEventType::TitleAdded => NotificationEventType::TitleAdded => build_title_added_notification(data),
            title_deleted => DomainEventPayload::TitleDeleted(_) => DomainEventPayload::TitleDeleted(data) => DomainEventType::TitleDeleted => NotificationEventType::TitleDeleted => build_title_deleted_notification(data),
            title_moved => DomainEventPayload::TitleMoved(_) => DomainEventPayload::TitleMoved(data) => DomainEventType::TitleMoved => NotificationEventType::TitleMoved => build_title_moved_notification(data),
            release_grabbed => DomainEventPayload::ReleaseGrabbed(_) => DomainEventPayload::ReleaseGrabbed(data) => DomainEventType::ReleaseGrabbed => NotificationEventType::Grab => build_release_grabbed_notification(data),
            download_failed => DomainEventPayload::DownloadFailed(_) => DomainEventPayload::DownloadFailed(data) => DomainEventType::DownloadFailed => NotificationEventType::Download => build_download_failed_notification(data),
            import_completed => DomainEventPayload::ImportCompleted(_) => DomainEventPayload::ImportCompleted(data) => DomainEventType::ImportCompleted => NotificationEventType::ImportComplete => build_import_completed_notification(data),
            import_rejected => DomainEventPayload::ImportRejected(_) => DomainEventPayload::ImportRejected(data) => DomainEventType::ImportRejected => NotificationEventType::ImportRejected => build_import_rejected_notification(data),
            media_file_upgraded => DomainEventPayload::MediaFileUpgraded(_) => DomainEventPayload::MediaFileUpgraded(data) => DomainEventType::MediaFileUpgraded => NotificationEventType::Upgrade => build_media_file_upgraded_notification(data),
            media_file_renamed => DomainEventPayload::MediaFileRenamed(_) => DomainEventPayload::MediaFileRenamed(data) => DomainEventType::MediaFileRenamed => NotificationEventType::Rename => build_media_file_renamed_notification(data),
            media_file_deleted_upgrade => DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData { reason: MediaFileDeletedReason::UpgradeCleanup | MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade, .. }) => DomainEventPayload::MediaFileDeleted(data @ MediaFileDeletedEventData { reason: MediaFileDeletedReason::UpgradeCleanup | MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade, .. }) => DomainEventType::MediaFileDeleted => NotificationEventType::FileDeletedForUpgrade => build_media_file_deleted_notification(data, NotificationEventType::FileDeletedForUpgrade),
            media_file_deleted => DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData { reason: MediaFileDeletedReason::Deleted | MediaFileDeletedReason::MissingOnDisk | MediaFileDeletedReason::RecycleBinPurged, .. }) => DomainEventPayload::MediaFileDeleted(data @ MediaFileDeletedEventData { reason: MediaFileDeletedReason::Deleted | MediaFileDeletedReason::MissingOnDisk | MediaFileDeletedReason::RecycleBinPurged, .. }) => DomainEventType::MediaFileDeleted => NotificationEventType::FileDeleted => build_media_file_deleted_notification(data, NotificationEventType::FileDeleted),
            media_file_restored => DomainEventPayload::MediaFileRestored(_) => DomainEventPayload::MediaFileRestored(data) => DomainEventType::MediaFileRestored => NotificationEventType::FileRestored => build_media_file_restored_notification(data),
            post_processing_completed => DomainEventPayload::PostProcessingCompleted(_) => DomainEventPayload::PostProcessingCompleted(data) => DomainEventType::PostProcessingCompleted => NotificationEventType::PostProcessingCompleted => build_post_processing_completed_notification(data),
            subtitle_downloaded => DomainEventPayload::SubtitleDownloaded(_) => DomainEventPayload::SubtitleDownloaded(data) => DomainEventType::SubtitleDownloaded => NotificationEventType::SubtitleDownloaded => build_subtitle_downloaded_notification(data),
            subtitle_search_failed => DomainEventPayload::SubtitleSearchFailed(_) => DomainEventPayload::SubtitleSearchFailed(data) => DomainEventType::SubtitleSearchFailed => NotificationEventType::SubtitleSearchFailed => build_subtitle_search_failed_notification(data),
            media_request_submitted => DomainEventPayload::MediaRequestSubmitted(_) => DomainEventPayload::MediaRequestSubmitted(data) => DomainEventType::MediaRequestSubmitted => NotificationEventType::MediaRequestSubmitted => build_media_request_submitted_notification(data),
            media_request_approved => DomainEventPayload::MediaRequestApproved(_) => DomainEventPayload::MediaRequestApproved(data) => DomainEventType::MediaRequestApproved => NotificationEventType::MediaRequestApproved => build_media_request_resolved_notification(data, NotificationEventType::MediaRequestApproved),
            media_request_rejected => DomainEventPayload::MediaRequestRejected(_) => DomainEventPayload::MediaRequestRejected(data) => DomainEventType::MediaRequestRejected => NotificationEventType::MediaRequestRejected => build_media_request_resolved_notification(data, NotificationEventType::MediaRequestRejected),
            media_request_canceled => DomainEventPayload::MediaRequestCanceled(_) => DomainEventPayload::MediaRequestCanceled(data) => DomainEventType::MediaRequestCanceled => NotificationEventType::MediaRequestCanceled => build_media_request_resolved_notification(data, NotificationEventType::MediaRequestCanceled),
            list_title_added => DomainEventPayload::ListTitleAdded(_) => DomainEventPayload::ListTitleAdded(data) => DomainEventType::ListTitleAdded => NotificationEventType::ListTitleAdded => build_list_title_added_notification(data),
            list_item_held => DomainEventPayload::ListRequestSubmitted(ListRequestSubmittedEventData { held: true, .. }) => DomainEventPayload::ListRequestSubmitted(data @ ListRequestSubmittedEventData { held: true, .. }) => DomainEventType::ListRequestSubmitted => NotificationEventType::ListItemHeld => build_list_request_submitted_notification(data, NotificationEventType::ListItemHeld),
            list_request_submitted => DomainEventPayload::ListRequestSubmitted(ListRequestSubmittedEventData { held: false, .. }) => DomainEventPayload::ListRequestSubmitted(data @ ListRequestSubmittedEventData { held: false, .. }) => DomainEventType::ListRequestSubmitted => NotificationEventType::ListRequestSubmitted => build_list_request_submitted_notification(data, NotificationEventType::ListRequestSubmitted),
            list_title_left => DomainEventPayload::ListTitleLeft(_) => DomainEventPayload::ListTitleLeft(data) => DomainEventType::ListTitleLeft => NotificationEventType::ListTitleLeft => build_list_title_left_notification(data),
            list_sync_failed => DomainEventPayload::ListSyncFailed(_) => DomainEventPayload::ListSyncFailed(data) => DomainEventType::ListSyncFailed => NotificationEventType::ListSyncFailed => build_list_sync_failed_notification(data),
            list_unfollowed => DomainEventPayload::ListUnfollowed(_) => DomainEventPayload::ListUnfollowed(data) => DomainEventType::ListUnfollowed => NotificationEventType::ListUnfollowed => build_list_unfollowed_notification(data),
            lifecycle_rule_notified => DomainEventPayload::LifecycleRuleNotified(_) => DomainEventPayload::LifecycleRuleNotified(data) => DomainEventType::LifecycleRuleNotified => NotificationEventType::LifecycleRuleNotified => build_lifecycle_rule_notified_notification(data),
        }
    };
}

macro_rules! notification_domain_event_type_list {
    ($( $name:ident => $type_pattern:pat => $build_pattern:pat => $domain_event_type:expr => $notification_event_type:expr => $builder:expr, )*) => {
        const NOTIFICATION_DOMAIN_EVENT_TYPES: &[DomainEventType] = &[
            $( $domain_event_type, )*
        ];
    };
}

notification_event_mappings!(notification_domain_event_type_list);

macro_rules! notification_supported_event_type_list {
    ($( $name:ident => $type_pattern:pat => $build_pattern:pat => $domain_event_type:expr => $notification_event_type:expr => $builder:expr, )*) => {
        const SUPPORTED_NOTIFICATION_EVENT_TYPES: &[NotificationEventType] = &[
            $( $notification_event_type, )*
        ];
    };
}

notification_event_mappings!(notification_supported_event_type_list);

macro_rules! notification_event_type_match {
    ($payload:expr, $( $name:ident => $type_pattern:pat => $build_pattern:pat => $domain_event_type:expr => $notification_event_type:expr => $builder:expr, )*) => {
        match $payload {
            $( $type_pattern => Some($notification_event_type), )*
            _ => None,
        }
    };
}

macro_rules! notification_build_match {
    ($payload:expr, $( $name:ident => $type_pattern:pat => $build_pattern:pat => $domain_event_type:expr => $notification_event_type:expr => $builder:expr, )*) => {
        match $payload {
            $( $build_pattern => Some($builder), )*
            _ => None,
        }
    };
}

pub async fn start_notification_dispatcher(app: AppUseCase, cancel: CancellationToken) {
    info!("notification dispatcher started");
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::Notifications);
    let repo = app.services.events.domain_events.clone();
    let mut rx = app.runtime.events.notification_event_broadcast.subscribe();
    let mut last_sequence = match repo.get_subscriber_offset(NOTIFICATION_SUBSCRIBER).await {
        Ok(sequence) => sequence,
        Err(error) => {
            warn!(error = %error, "failed to load notification subscriber offset; starting at 0");
            0
        }
    };
    // Send-side filtering keeps operational bursts from waking this dispatcher, but persisted
    // filtered replay stays authoritative. The broadcast payload is only a high-water hint used
    // to avoid needless catch-up queries when we already processed that range.
    let mut should_poll = true;
    let mut space_retry = tokio::time::interval(std::time::Duration::from_secs(30));
    space_retry.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    space_retry.reset();
    if let Err(error) = repo.reconcile_import_space_incidents().await {
        warn!(%error, "import space incident reconciliation will retry");
    }

    loop {
        if should_poll {
            let mut failure = None;
            if let Err(error) = dispatch_pending_space_events(&app).await {
                warn!(%error, "import space notification delivery will retry");
                failure = Some(error.to_string());
            }
            match dispatch_pending_events(&app, last_sequence).await {
                Ok(sequence) => last_sequence = sequence,
                Err(error) => {
                    warn!(error = %error, "notification dispatcher failed to process pending events");
                    failure = Some(error.to_string());
                }
            }
            match failure {
                Some(error) => services.failing(crate::ServiceKey::Notifications, &error, None),
                None => services.idle(crate::ServiceKey::Notifications, None),
            }
        }
        tokio::select! {
            _ = space_retry.tick() => {
                if let Err(error) = reconcile_and_dispatch_space_events(&app).await {
                    warn!(%error, "import space notification delivery will retry");
                }
                should_poll = false;
            }
            _ = cancel.cancelled() => {
                info!("notification dispatcher shutting down");
                break;
            }
            result = rx.recv() => {
                match result {
                    Ok(high_water_sequence) => {
                        should_poll = high_water_sequence > last_sequence;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        warn!(skipped = n, "notification dispatcher lagged, resyncing from persisted domain events");
                        should_poll = true;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                        info!("notification event broadcast closed, notification dispatcher exiting");
                        break;
                    }
                }
            }
        }
    }
}

async fn dispatch_pending_events(
    app: &AppUseCase,
    mut after_sequence: i64,
) -> crate::AppResult<i64> {
    let repo = app.services.events.domain_events.clone();

    loop {
        let events = repo
            .list(&DomainEventFilter {
                event_types: Some(
                    NOTIFICATION_DOMAIN_EVENT_TYPES
                        .iter()
                        .copied()
                        .filter(|event_type| !is_import_space_event(*event_type))
                        .collect(),
                ),
                after_sequence: Some(after_sequence),
                limit: NOTIFICATION_BATCH_LIMIT,
                ..DomainEventFilter::default()
            })
            .await?;
        if events.is_empty() {
            break;
        }

        for event in events {
            dispatch_event(app, &event).await;
            after_sequence = event.sequence;
            repo.set_subscriber_offset(NOTIFICATION_SUBSCRIBER, after_sequence)
                .await?;
        }
    }

    Ok(after_sequence)
}

pub(crate) fn notification_event_type(
    payload: &DomainEventPayload,
) -> Option<NotificationEventType> {
    notification_event_mappings!(notification_event_type_match, payload)
}

pub(crate) fn supported_notification_event_types() -> &'static [NotificationEventType] {
    SUPPORTED_NOTIFICATION_EVENT_TYPES
}

async fn dispatch_event(app: &AppUseCase, event: &DomainEvent) {
    let _ = try_dispatch_event(app, event).await;
}

/// Whether this event travels the durable, retrying delivery path.
///
/// Durability is a property of the event, not a gap waiting to be filled. An event belongs here only
/// when it describes a state that is still true when the retry lands: "imports are blocked for disk
/// space" stays true until it is not, so re-sending it after a channel outage is correct. A one-shot
/// event — a grab, a subtitle search failure — is a moment whose value decays, so retrying it either
/// announces stale news or multiplies a high-volume family into a storm. Everything else stays
/// fire-and-forget: the failure is logged and the offset moves on.
///
/// Widening this predicate also widens its head-of-line behaviour. `dispatch_pending_space_events`
/// returns on the first failure without advancing its offset, so a single broken channel holds back
/// every event behind it until the attempt ceiling abandons it. That is tolerable while the blast
/// radius is one family; applied to every event it would let one misconfigured webhook stall the
/// whole notification pipeline.
fn is_import_space_event(event_type: DomainEventType) -> bool {
    matches!(
        event_type,
        DomainEventType::ImportSpaceBlocked | DomainEventType::ImportSpaceRestored
    )
}

async fn reconcile_and_dispatch_space_events(app: &AppUseCase) -> crate::AppResult<()> {
    app.services
        .events
        .domain_events
        .reconcile_import_space_incidents()
        .await?;
    dispatch_pending_space_events(app).await
}

/// A disk-space notification that still fails after this many passes (about
/// ten minutes at the 30 s retry tick), or this long after it happened, is
/// abandoned so one broken channel cannot hold back every later one.
const SPACE_NOTIFICATION_MAX_ATTEMPTS: i64 = 20;
const SPACE_NOTIFICATION_MAX_AGE_HOURS: i64 = 24;

async fn dispatch_pending_space_events(app: &AppUseCase) -> crate::AppResult<()> {
    const SUBSCRIBER: &str = "import_space_notifications";
    let repo = &app.services.events.domain_events;
    let offset = repo.get_subscriber_offset(SUBSCRIBER).await?;
    let events = repo
        .list(&DomainEventFilter {
            event_types: Some(vec![
                DomainEventType::ImportSpaceBlocked,
                DomainEventType::ImportSpaceRestored,
            ]),
            after_sequence: Some(offset),
            limit: NOTIFICATION_BATCH_LIMIT,
            ..Default::default()
        })
        .await?;
    for event in events {
        if let Err(dispatch_error) = try_dispatch_event(app, &event).await {
            // Targets that already succeeded hold receipts and are not re-sent.
            let attempts = repo
                .record_import_space_notification_attempt(&event.event_id)
                .await?;
            let expired = chrono::Utc::now() - event.occurred_at
                > chrono::Duration::hours(SPACE_NOTIFICATION_MAX_AGE_HOURS);
            if attempts < SPACE_NOTIFICATION_MAX_ATTEMPTS && !expired {
                return Err(dispatch_error);
            }
            error!(
                event_id = event.event_id.as_str(),
                event_type = event.payload.event_type().as_str(),
                attempts,
                error = %dispatch_error,
                "abandoning import space notification after {attempts} attempts"
            );
        }
        repo.set_subscriber_offset(SUBSCRIBER, event.sequence)
            .await?;
    }
    Ok(())
}

async fn try_dispatch_event(app: &AppUseCase, event: &DomainEvent) -> crate::AppResult<()> {
    let durable = is_import_space_event(event.payload.event_type());
    let mut delivery_error = None;
    let Some(notification) = build_notification(event) else {
        return Ok(());
    };
    let notification = enrich_notification(app, event, notification).await;

    let sub_repo = match app.notification_subscriptions_repo() {
        Ok(repo) => repo,
        Err(error) => return if durable { Err(error) } else { Ok(()) },
    };
    let ch_repo = match app.notification_channels_repo() {
        Ok(repo) => repo,
        Err(error) => return if durable { Err(error) } else { Ok(()) },
    };

    let event_type = event.payload.event_type();
    debug!(
        event_type = event_type.as_str(),
        title_id = ?event.title_id,
        sequence = event.sequence,
        "dispatching domain-event-backed notification"
    );

    let scope_title_id = notification_scope_title_id(event);
    let scope_facet = notification_scope_facet(event);

    // A notification reaches only the channels subscribed to its own event type.
    // "File Deleted" and "File Deleted for Upgrade" are independent toggles in
    // settings, so an upgrade cleanup must not reach a plain-delete subscriber.
    let mut subscriptions = match sub_repo
        .list_subscriptions_for_event(notification.payload.event_type)
        .await
    {
        Ok(matching) => matching,
        Err(error) => {
            warn!(
                error = %error,
                event_type = notification.payload.event_type.as_str(),
                "failed to list notification subscriptions"
            );
            return if durable { Err(error) } else { Ok(()) };
        }
    };
    subscriptions.sort_by(|left, right| left.id.cmp(&right.id));
    subscriptions.dedup_by(|left, right| left.id == right.id);
    let mut dispatched_targets = BTreeSet::new();

    // A recycle-bin purge removes a copy that an upgrade had already replaced,
    // not the file currently at the original path: by the time the recycled
    // copy expires that path can hold the replacement. Forwarding the deletion
    // as a media-server refresh would tell Jellyfin/Plex/Emby to drop a path
    // that is still in use, so purge notifications stay off media-server
    // targets. Channel subscribers keep the file payload and are told about the
    // purge itself.
    let media_file_purge = matches!(
        &event.payload,
        DomainEventPayload::MediaFileDeleted(data) if data.reason.is_recycle_bin_purge()
    );

    for subscription in subscriptions {
        if !subscription.is_enabled {
            continue;
        }

        if !matches_scope(
            &subscription.scope,
            subscription.scope_id.as_deref(),
            scope_title_id,
            scope_facet,
        ) {
            continue;
        }

        if media_file_purge
            && subscription.target_kind == NotificationTargetKind::MediaServerConnection
        {
            debug!(
                subscription_id = subscription.id.as_str(),
                target_id = subscription.target_id.as_str(),
                "skipping media-server refresh for a recycle-bin purge"
            );
            continue;
        }

        if !dispatched_targets.insert((
            subscription.target_kind.as_str(),
            subscription.target_id.clone(),
        )) {
            continue;
        }

        let target_key = format!(
            "{}:{}",
            subscription.target_kind.as_str(),
            subscription.target_id
        );
        if durable
            && app
                .services
                .events
                .domain_events
                .import_space_notification_delivered(&event.event_id, &target_key)
                .await?
        {
            continue;
        }

        let channel = match subscription.target_kind {
            NotificationTargetKind::PluginChannel => {
                let Some(channel_id) = subscription.channel_id.as_deref() else {
                    warn!(
                        subscription_id = subscription.id.as_str(),
                        target_id = subscription.target_id.as_str(),
                        "plugin notification subscription is missing channel_id"
                    );
                    continue;
                };
                match ch_repo.get_channel(channel_id).await {
                    Ok(Some(channel)) if channel.is_enabled => channel,
                    Ok(_) => continue,
                    Err(error) => {
                        warn!(
                            subscription_id = subscription.id.as_str(),
                            channel_id,
                            error = %error,
                            "failed to load notification channel"
                        );
                        if durable {
                            delivery_error = Some(error);
                        }
                        continue;
                    }
                }
            }
            NotificationTargetKind::MediaServerConnection => match app
                .notification_channel_for_media_server_target(&subscription.target_id)
                .await
            {
                Ok(channel) if channel.is_enabled => channel,
                Ok(_) => continue,
                Err(error) => {
                    warn!(
                        subscription_id = subscription.id.as_str(),
                        target_id = subscription.target_id.as_str(),
                        error = %error,
                        "failed to resolve media server notification target"
                    );
                    if durable {
                        delivery_error = Some(error);
                    }
                    continue;
                }
            },
        };
        let channel = match app
            .notification_channel_with_resolved_media_server_config(channel)
            .await
        {
            Ok(channel) => channel,
            Err(error) => {
                warn!(
                    target_kind = subscription.target_kind.as_str(),
                    target_id = subscription.target_id.as_str(),
                    error = %error,
                    "failed to resolve notification target configuration"
                );
                if durable {
                    delivery_error = Some(error);
                }
                continue;
            }
        };

        let Some(provider) = app.services.notifications.notification_provider() else {
            return if durable {
                Err(crate::AppError::Repository(
                    "notification provider unavailable".into(),
                ))
            } else {
                Ok(())
            };
        };
        let supported_events =
            provider.supported_events_for_provider(channel.channel_type.as_str());
        if !supported_events.is_empty()
            && !supported_events.contains(&notification.payload.event_type)
        {
            warn!(
                channel_type = channel.channel_type.as_str(),
                channel_name = channel.name.as_str(),
                event_type = notification.payload.event_type.as_str(),
                "notification plugin no longer supports subscribed event"
            );
            continue;
        }

        let client = match provider.client_for_channel(&channel) {
            Some(client) => client,
            None => {
                warn!(
                    channel_type = channel.channel_type.as_str(),
                    channel_name = channel.name.as_str(),
                    "no notification plugin available for channel type"
                );
                if durable {
                    delivery_error = Some(crate::AppError::Repository(
                        "notification plugin unavailable".into(),
                    ));
                }
                continue;
            }
        };

        match client.send_notification(&notification.payload).await {
            Ok(()) => {
                if durable {
                    app.services
                        .events
                        .domain_events
                        .mark_import_space_notification_delivered(&event.event_id, &target_key)
                        .await?;
                }
                info!(
                    event_type = event_type.as_str(),
                    plugin_event_type = notification.payload.event_type.as_str(),
                    channel = channel.name.as_str(),
                    "notification dispatched"
                );
            }
            Err(error) => {
                warn!(
                    event_type = event_type.as_str(),
                    plugin_event_type = notification.payload.event_type.as_str(),
                    channel = channel.name.as_str(),
                    error = %error,
                    "notification dispatch failed"
                );
                if durable {
                    delivery_error = Some(error);
                }
            }
        }
    }
    delivery_error.map_or(Ok(()), Err)
}

struct BuiltNotification {
    payload: NotificationPayload,
}

fn build_notification(event: &DomainEvent) -> Option<BuiltNotification> {
    // Notification channels are instance-wide. Private member facts have no
    // channel read path, including after durable replay or a restart.
    if matches!(event.stream, scryer_domain::DomainEventStream::User { .. }) {
        return None;
    }
    notification_event_mappings!(notification_build_match, &event.payload)
}

/// Binary units with one decimal, as a person reads a disk: `512 B`, `1.5 KiB`, `3.4 GiB`.
fn format_bytes(bytes: u128) -> String {
    const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

fn build_import_space_notification(
    data: &scryer_domain::import_space::SpaceIncidentEvent,
) -> BuiltNotification {
    let (event_type, summary, status) = if data.recovered {
        (
            NotificationEventType::HealthRestored,
            "Import disk space restored",
            "restored",
        )
    } else {
        (
            NotificationEventType::HealthIssue,
            "Imports waiting for disk space",
            "blocked",
        )
    };
    let message = format!(
        "{}: {} available, {} required. {} {} waiting for disk space. Open Imports to inspect affected downloads.",
        data.measurement.destination,
        format_bytes(u128::from(data.measurement.available_bytes)),
        format_bytes(data.measurement.required_bytes),
        data.affected_import_count,
        if data.affected_import_count == 1 {
            "import"
        } else {
            "imports"
        },
    );
    let mut payload =
        base_notification_payload(event_type, summary.into(), message.clone(), None, &[], &[]);
    payload.health = Some(crate::NotificationHealthPayload {
        status: Some(status.into()),
        message: Some(message),
        severity: Some(if data.recovered { "info" } else { "warning" }.into()),
        code: Some("import_disk_space".into()),
        details: Some(format!("Incident {}", data.incident_id)),
    });
    BuiltNotification { payload }
}

fn build_title_added_notification(data: &TitleAddedEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::TitleAdded,
            format!("Added: {}", data.title.title_name),
            format!("Added '{}' to Scryer.", data.title.title_name),
            Some(&data.title),
            &[],
            &[],
        ),
    }
}

fn build_title_deleted_notification(data: &TitleDeletedEventData) -> BuiltNotification {
    // The removed files ride the same `file.media_updates` a single-file
    // delete uses, so media-server channels refresh the paths that went away.
    let deleted = data
        .deleted_paths
        .iter()
        .map(|path| MediaPathUpdate {
            path: path.clone(),
            update_type: MediaUpdateType::Deleted,
        })
        .collect::<Vec<_>>();
    let message = if deleted.is_empty() {
        format!("Deleted '{}' from Scryer.", data.title.title_name)
    } else {
        format!(
            "Deleted '{}' from Scryer and {} media file{} from disk.",
            data.title.title_name,
            deleted.len(),
            if deleted.len() == 1 { "" } else { "s" }
        )
    };
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::TitleDeleted,
            format!("Deleted: {}", data.title.title_name),
            message,
            Some(&data.title),
            &[],
            &deleted,
        ),
    }
}

fn build_title_moved_notification(data: &TitleMovedEventData) -> BuiltNotification {
    let destination = data
        .destination_path
        .as_deref()
        .unwrap_or(data.destination_library_name.as_str());
    let message = if data.source_library_id == data.destination_library_id {
        format!("Moved '{}' to {destination}.", data.title.title_name)
    } else {
        format!(
            "Moved '{}' from {} to {} ({destination}).",
            data.title.title_name, data.source_library_name, data.destination_library_name
        )
    };
    let mut payload = base_notification_payload(
        NotificationEventType::TitleMoved,
        format!("Moved: {}", data.title.title_name),
        message,
        Some(&data.title),
        &[],
        &data.media_updates,
    );
    payload.title_move = Some(NotificationTitleMovePayload {
        operation_id: Some(data.operation_id.clone()),
        operation_type: Some(data.operation_type.clone()),
        mode: Some(data.mode.clone()),
        source_library_id: Some(data.source_library_id.clone()),
        source_library_name: Some(data.source_library_name.clone()),
        destination_library_id: Some(data.destination_library_id.clone()),
        destination_library_name: Some(data.destination_library_name.clone()),
        source_path: data.source_path.clone(),
        destination_path: data.destination_path.clone(),
        completed_with_warnings: data.completed_with_warnings,
        detail: data.detail.clone(),
    });
    BuiltNotification { payload }
}

fn build_release_grabbed_notification(data: &ReleaseGrabbedEventData) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::Grab,
        format!("Grabbed: {}", data.title.title_name),
        data.source_title
            .as_ref()
            .map(|source_title| {
                format!(
                    "Grabbed '{}' for '{}'.",
                    source_title, data.title.title_name
                )
            })
            .unwrap_or_else(|| format!("Grabbed a release for '{}'.", data.title.title_name)),
        Some(&data.title),
        &data.episode_ids,
        &[],
    );
    let facts = data.release_facts.clone().unwrap_or_default();
    payload.release = Some(NotificationReleasePayload {
        source_title: data.source_title.clone(),
        // Grab events keep the live indexer URL; a webhook must not carry the
        // indexer key to a third party.
        source_hint: redact_optional_url_credentials(data.source_hint.clone()),
        quality: facts.quality,
        release_group: facts.release_group,
        protocol: facts.protocol,
        indexer: facts.indexer.or_else(|| data.source_provider.clone()),
        languages: facts.audio_languages,
        ..Default::default()
    });
    payload.download = Some(NotificationDownloadPayload {
        download_id: data.download_id.clone(),
        client_name: facts.download_client_name,
        size_bytes: facts.size_bytes,
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_download_failed_notification(data: &DownloadFailedEventData) -> BuiltNotification {
    let title = data
        .title
        .as_ref()
        .map(|title| title.title_name.as_str())
        .unwrap_or("Unknown title");
    let mut payload = base_notification_payload(
        NotificationEventType::Download,
        format!("Download failed: {title}"),
        data.reason
            .clone()
            .unwrap_or_else(|| "Download failed.".to_string()),
        data.title.as_ref(),
        &data.episode_ids,
        &[],
    );
    payload.release = Some(NotificationReleasePayload {
        source_title: data.source_title.clone(),
        source_hint: redact_optional_url_credentials(data.source_hint.clone()),
        quality: data.quality.clone(),
        ..Default::default()
    });
    payload.download = Some(NotificationDownloadPayload {
        download_id: data.download_id.clone(),
        client_id: data.client_id.clone(),
        client_name: data.client_name.clone(),
        client_type: data.client_type.clone(),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_import_completed_notification(data: &ImportCompletedEventData) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::ImportComplete,
        format!("Import complete: {}", data.title.title_name),
        format!(
            "Imported {} file{} for '{}'.",
            data.imported_count,
            if data.imported_count == 1 { "" } else { "s" },
            data.title.title_name
        ),
        Some(&data.title),
        &data.episode_ids,
        &data.media_updates,
    );
    payload.release = Some(NotificationReleasePayload {
        source_title: data.source_title.clone(),
        quality: data.quality.clone(),
        ..Default::default()
    });
    payload.download = Some(NotificationDownloadPayload {
        client_name: data.source_system.clone(),
        ..Default::default()
    });
    payload.import = Some(NotificationImportPayload {
        import_id: data.import_id.clone(),
        source_system: data.source_system.clone(),
        source_ref: data.source_ref.clone(),
        source_title: data.source_title.clone(),
        source_path: data.source_path.clone(),
        dest_path: data.dest_path.clone(),
        imported_count: Some(data.imported_count),
        status: Some("completed".to_string()),
        upgrade: data.upgrade,
        deleted_paths: media_update_paths(&data.media_updates, MediaUpdateType::Deleted),
        replaced_paths: media_update_paths(&data.media_updates, MediaUpdateType::Modified),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_import_rejected_notification(data: &ImportRejectedEventData) -> BuiltNotification {
    let title = data
        .title
        .as_ref()
        .map(|title| title.title_name.as_str())
        .unwrap_or("Unknown title");
    let mut payload = base_notification_payload(
        NotificationEventType::ImportRejected,
        format!("Import rejected: {title}"),
        data.reason
            .clone()
            .unwrap_or_else(|| "Import was rejected.".to_string()),
        data.title.as_ref(),
        &data.episode_ids,
        &[],
    );
    payload.release = Some(NotificationReleasePayload {
        source_title: data.source_title.clone(),
        quality: data.quality.clone(),
        ..Default::default()
    });
    payload.import = Some(NotificationImportPayload {
        import_id: data.import_id.clone(),
        source_system: data.source_system.clone(),
        source_ref: data.source_ref.clone(),
        source_title: data.source_title.clone(),
        source_path: data.source_path.clone(),
        dest_path: data.dest_path.clone(),
        status: Some(data.status.as_str().to_string()),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_media_file_upgraded_notification(data: &MediaFileUpgradedEventData) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::Upgrade,
        format!("Upgraded: {}", data.title.title_name),
        format!("Upgraded file for '{}'.", data.title.title_name),
        Some(&data.title),
        &data.episode_ids,
        &data.media_updates,
    );
    // Carry the same import identity as the import-complete notification so a
    // receiver can correlate the two. Upgrades recorded before the event held
    // these ids keep their previous payload shape.
    if data.import_id.is_some() || data.source_ref.is_some() {
        payload.import = Some(NotificationImportPayload {
            import_id: data.import_id.clone(),
            source_ref: data.source_ref.clone(),
            upgrade: true,
            ..Default::default()
        });
    }
    BuiltNotification { payload }
}

fn build_media_file_renamed_notification(data: &MediaFileRenamedEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::Rename,
            format!("Renamed: {}", data.title.title_name),
            format!(
                "Renamed {} file(s) for '{}'.",
                data.renamed_count, data.title.title_name
            ),
            Some(&data.title),
            &data.episode_ids,
            &data.media_updates,
        ),
    }
}

fn build_media_file_deleted_notification(
    data: &MediaFileDeletedEventData,
    event_type: NotificationEventType,
) -> BuiltNotification {
    let first_path = data
        .media_updates
        .first()
        .map(|update| update.path.as_str());
    let title = match data.reason {
        MediaFileDeletedReason::UpgradeCleanup
        | MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade => {
            format!("Deleted for upgrade: {}", data.title.title_name)
        }
        MediaFileDeletedReason::RecycleBinPurged => {
            format!("Recycle bin purged: {}", data.title.title_name)
        }
        MediaFileDeletedReason::Deleted | MediaFileDeletedReason::MissingOnDisk => {
            format!("File deleted: {}", data.title.title_name)
        }
    };
    let body = match data.reason {
        MediaFileDeletedReason::UpgradeCleanup => format!(
            "Removed old media file during upgrade: {}",
            first_path.unwrap_or("(path unavailable)")
        ),
        MediaFileDeletedReason::RecycleBinPurged => format!(
            "Permanently deleted recycled media file: {}",
            first_path.unwrap_or("(path unavailable)")
        ),
        MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade => format!(
            "Permanently deleted the recycled copy an upgrade had replaced: {}",
            first_path.unwrap_or("(path unavailable)")
        ),
        MediaFileDeletedReason::Deleted | MediaFileDeletedReason::MissingOnDisk => {
            format!(
                "Deleted media file from disk: {}",
                first_path.unwrap_or("(path unavailable)")
            )
        }
    };

    BuiltNotification {
        payload: base_notification_payload(
            event_type,
            title,
            body,
            Some(&data.title),
            &data.episode_ids,
            &data.media_updates,
        ),
    }
}

fn build_media_file_restored_notification(data: &MediaFileRestoredEventData) -> BuiltNotification {
    let restored_path = data
        .media_updates
        .first()
        .map(|update| update.path.as_str())
        .unwrap_or("(path unavailable)");
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::FileRestored,
            format!("File restored: {}", data.title.title_name),
            format!("Restored media file from the recycle bin: {restored_path}"),
            Some(&data.title),
            &data.episode_ids,
            &data.media_updates,
        ),
    }
}

fn build_post_processing_completed_notification(
    data: &PostProcessingCompletedEventData,
) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::PostProcessingCompleted,
        format!("Post-processing: {}", data.title.title_name),
        match data.result {
            PostProcessingResult::Succeeded => format!(
                "Post-processing '{}' succeeded for '{}'.",
                data.script_name, data.title.title_name
            ),
            PostProcessingResult::TimedOut => format!(
                "Post-processing '{}' timed out for '{}'.",
                data.script_name, data.title.title_name
            ),
            PostProcessingResult::Failed => format!(
                "Post-processing '{}' failed for '{}'.",
                data.script_name, data.title.title_name
            ),
        },
        Some(&data.title),
        &[],
        &[],
    );
    payload.severity = Some(post_processing_severity(data.result));
    payload.import = Some(NotificationImportPayload {
        status: Some(
            match data.result {
                PostProcessingResult::Succeeded => "succeeded",
                PostProcessingResult::TimedOut => "timed_out",
                PostProcessingResult::Failed => "failed",
            }
            .to_string(),
        ),
        ..Default::default()
    });
    BuiltNotification { payload }
}

/// A script that timed out or failed is not routine news, and the event type alone cannot say which
/// one happened.
fn post_processing_severity(result: PostProcessingResult) -> NotificationSeverityPayload {
    match result {
        PostProcessingResult::Succeeded => NotificationSeverityPayload::Info,
        PostProcessingResult::TimedOut => NotificationSeverityPayload::Warning,
        PostProcessingResult::Failed => NotificationSeverityPayload::Error,
    }
}

fn build_subtitle_downloaded_notification(data: &SubtitleDownloadedEventData) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::SubtitleDownloaded,
        format!("Subtitle downloaded: {}", data.title.title_name),
        data.language.as_deref().map_or_else(
            || format!("Downloaded subtitle for '{}'.", data.title.title_name),
            |language| {
                format!(
                    "Downloaded {language} subtitle for '{}'.",
                    data.title.title_name
                )
            },
        ),
        Some(&data.title),
        &[],
        &[],
    );
    payload.release = Some(NotificationReleasePayload {
        provider: data.provider.clone(),
        language: data.language.clone(),
        ..Default::default()
    });
    // Media servers refresh the paths in `media_updates`; the subtitle file is
    // the one that changed.
    payload.file = Some(NotificationFilePayload {
        primary_path: data.subtitle_path.clone(),
        media_updates: data
            .subtitle_path
            .iter()
            .map(|path| NotificationMediaUpdatePayload {
                path: path.clone(),
                update_type: NotificationMediaUpdateTypePayload::Created,
            })
            .collect(),
    });
    BuiltNotification { payload }
}

fn build_subtitle_search_failed_notification(
    data: &SubtitleSearchFailedEventData,
) -> BuiltNotification {
    let mut payload = base_notification_payload(
        NotificationEventType::SubtitleSearchFailed,
        format!("Subtitle search failed: {}", data.title.title_name),
        data.reason
            .clone()
            .unwrap_or_else(|| format!("Subtitle search failed for '{}'.", data.title.title_name)),
        Some(&data.title),
        &[],
        &[],
    );
    payload.release = Some(NotificationReleasePayload {
        language: data.language.clone(),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_media_request_submitted_notification(
    data: &MediaRequestSubmittedEventData,
) -> BuiltNotification {
    let title = media_request_submitted_title_context(data);
    // Each request rule `notify` message follows on its own line, attributed
    // to the rule set that sent it.
    let mut message = format!("Submitted media request for '{}'.", data.title_name);
    for notification in &data.rule_notifications {
        message.push_str(&format!(
            "\n{}: {}",
            notification.rule_set_name, notification.text
        ));
    }
    let mut payload = base_notification_payload(
        NotificationEventType::MediaRequestSubmitted,
        format!("Media request submitted: {}", data.title_name),
        message,
        Some(&title),
        &[],
        &[],
    );
    payload.media_request = Some(NotificationMediaRequestPayload {
        request_id: Some(data.request_id.clone()),
        library_id: Some(data.library_id.clone()),
        status: Some("pending".to_string()),
        facet: Some(data.facet.as_str().to_string()),
        requested_quality_profile_id: data.requested_quality_profile_id.clone(),
        requested_quality_profile_name: data.requested_quality_profile_name.clone(),
        requested_monitor_type: data.requested_monitor_type.clone(),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_media_request_resolved_notification(
    data: &MediaRequestResolvedEventData,
    event_type: NotificationEventType,
) -> BuiltNotification {
    let title = media_request_resolved_title_context(data);
    let (status, verb) = match event_type {
        NotificationEventType::MediaRequestApproved => ("approved", "Approved"),
        NotificationEventType::MediaRequestRejected => ("rejected", "Rejected"),
        NotificationEventType::MediaRequestCanceled => ("canceled", "Canceled"),
        _ => ("resolved", "Resolved"),
    };
    let mut payload = base_notification_payload(
        event_type,
        format!("Media request {status}: {}", data.title_name),
        format!("{verb} media request for '{}'.", data.title_name),
        Some(&title),
        &[],
        &[],
    );
    payload.media_request = Some(NotificationMediaRequestPayload {
        request_id: Some(data.request_id.clone()),
        library_id: Some(data.library_id.clone()),
        status: Some(status.to_string()),
        facet: Some(data.facet.as_str().to_string()),
        requested_quality_profile_id: data.requested_quality_profile_id.clone(),
        requested_quality_profile_name: data.requested_quality_profile_name.clone(),
        requested_monitor_type: data.requested_monitor_type.clone(),
        approved_quality_profile_id: data.approved_quality_profile_id.clone(),
        approved_quality_profile_name: data.approved_quality_profile_name.clone(),
        created_title_id: data.created_title_id.clone(),
    });
    BuiltNotification { payload }
}

fn build_list_title_added_notification(data: &ListTitleAddedEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::ListTitleAdded,
            format!("Added from a list: {}", data.title.title_name),
            format!(
                "The list '{}' added '{}'.",
                data.list.list_name, data.title.title_name
            ),
            Some(&data.title),
            &[],
            &[],
        ),
    }
}

fn build_list_request_submitted_notification(
    data: &ListRequestSubmittedEventData,
    event_type: NotificationEventType,
) -> BuiltNotification {
    let title = TitleContextSnapshot {
        title_name: data.title_name.clone(),
        facet: data.facet.clone(),
        external_ids: DomainExternalIds::default(),
        poster_url: None,
        year: data.year,
    };
    let summary_title = if data.held {
        format!("List item waiting for review: {}", data.title_name)
    } else {
        format!("Requested from a list: {}", data.title_name)
    };
    let mut payload = base_notification_payload(
        event_type,
        summary_title,
        crate::events::event_views::list_request_submitted_message(data),
        Some(&title),
        &[],
        &[],
    );
    payload.media_request = Some(NotificationMediaRequestPayload {
        request_id: Some(data.request_id.clone()),
        library_id: Some(data.library_id.clone()),
        status: Some("pending".to_string()),
        facet: Some(data.facet.as_str().to_string()),
        ..Default::default()
    });
    BuiltNotification { payload }
}

fn build_list_title_left_notification(data: &ListTitleLeftEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::ListTitleLeft,
            format!("Left a list: {}", data.title.title_name),
            crate::events::event_views::list_title_left_message(data),
            Some(&data.title),
            &[],
            &[],
        ),
    }
}

fn build_list_sync_failed_notification(data: &ListSyncFailedEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::ListSyncFailed,
            format!("List sync failed: {}", data.list.list_name),
            format!(
                "The list '{}' could not sync: {}",
                data.list.list_name, data.reason
            ),
            None,
            &[],
            &[],
        ),
    }
}

fn build_list_unfollowed_notification(data: &ListUnfollowedEventData) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::ListUnfollowed,
            format!("List unfollowed: {}", data.list.list_name),
            format!(
                "Stopped following the list '{}'. Titles it added stay in the library.",
                data.list.list_name
            ),
            None,
            &[],
            &[],
        ),
    }
}

/// A lifecycle rule's own message, named by the rule and the subject it
/// acted on. The message is the operator's, sent as the rule wrote it.
fn build_lifecycle_rule_notified_notification(
    data: &LifecycleRuleNotifiedEventData,
) -> BuiltNotification {
    BuiltNotification {
        payload: base_notification_payload(
            NotificationEventType::LifecycleRuleNotified,
            format!("{}: {}", data.rule_name, data.subject_label),
            data.message.clone(),
            Some(&data.title),
            &[],
            &[],
        ),
    }
}

fn base_notification_payload(
    event_type: NotificationEventType,
    summary_title: String,
    summary_message: String,
    title: Option<&TitleContextSnapshot>,
    episode_ids: &[String],
    updates: &[MediaPathUpdate],
) -> NotificationPayload {
    NotificationPayload {
        schema_version: NOTIFICATION_REQUEST_SCHEMA_VERSION,
        event_type,
        event_id: None,
        occurred_at: None,
        correlation_id: None,
        actor: None,
        severity: None,
        is_test: matches!(event_type, NotificationEventType::Test),
        summary_title,
        summary_message,
        app: NotificationAppPayload {
            name: "Scryer".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
        title: title.map(title_payload_from_context),
        episode: episode_payload(episode_ids),
        episodes: Vec::new(),
        release: None,
        download: None,
        import: None,
        health: None,
        file: file_payload(updates),
        media_files: Vec::new(),
        application_update: None,
        manual_interaction: None,
        media_request: None,
        title_move: None,
        quality_profile_name: None,
    }
}

fn title_payload_from_context(title: &TitleContextSnapshot) -> NotificationTitlePayload {
    NotificationTitlePayload {
        id: None,
        name: title.title_name.clone(),
        facet: title.facet.as_str().to_string(),
        year: title.year,
        slug: None,
        path: None,
        overview: None,
        sort_title: None,
        poster_url: notification_artwork_url(None, title.poster_url.as_deref()),
        background_url: None,
        tags: Vec::new(),
        aliases: Vec::new(),
        original_language: None,
        original_country: None,
        release_date: None,
        runtime_minutes: None,
        studio: None,
        network: None,
        content_status: None,
        external_ids: NotificationExternalIdsPayload {
            tmdb_id: title.external_ids.tmdb_id.clone(),
            imdb_id: title.external_ids.imdb_id.clone(),
            tvdb_id: title.external_ids.tvdb_id.clone(),
            anidb_id: title.external_ids.anidb_id.clone(),
            tvmaze_id: None,
            anilist_ids: Vec::new(),
            mal_ids: Vec::new(),
            kitsu_ids: Vec::new(),
            by_source: external_ids_by_source_from_snapshot(title),
            // The snapshot has no kind to build one from; see the helper above.
            by_source_key: BTreeMap::new(),
        },
    }
}

/// Artwork URL for a notification payload: the first of `source` and `display`
/// that is an absolute http(s) URL. Receivers such as Discord run outside
/// Scryer and cannot resolve a Scryer-local cache path like `/images/...`
/// (Discord rejects the whole message over one), so a cached title sends its
/// provider URL and a value with no absolute form is left out.
fn notification_artwork_url(source: Option<&str>, display: Option<&str>) -> Option<String> {
    [source, display]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|value| {
            let lower = value.to_ascii_lowercase();
            (lower.starts_with("http://") && lower.len() > "http://".len())
                || (lower.starts_with("https://") && lower.len() > "https://".len())
        })
        .map(str::to_string)
}

fn media_request_submitted_title_context(
    data: &MediaRequestSubmittedEventData,
) -> TitleContextSnapshot {
    TitleContextSnapshot {
        title_name: data.title_name.clone(),
        facet: data.facet.clone(),
        external_ids: media_request_external_ids(&data.external_ids),
        poster_url: data.poster_url.clone(),
        year: data.year,
    }
}

fn media_request_resolved_title_context(
    data: &MediaRequestResolvedEventData,
) -> TitleContextSnapshot {
    TitleContextSnapshot {
        title_name: data.title_name.clone(),
        facet: data.facet.clone(),
        external_ids: media_request_external_ids(&data.external_ids),
        poster_url: None,
        year: None,
    }
}

fn media_request_external_ids(external_ids: &[ExternalId]) -> DomainExternalIds {
    let mut out = DomainExternalIds::default();
    for external_id in external_ids {
        match external_id.source.as_str() {
            "imdb" => out.imdb_id = Some(external_id.value.clone()),
            "tmdb" => out.tmdb_id = Some(external_id.value.clone()),
            "tvdb" => out.tvdb_id = Some(external_id.value.clone()),
            "anidb" => out.anidb_id = Some(external_id.value.clone()),
            _ => {}
        }
    }
    out
}

fn episode_payload(episode_ids: &[String]) -> Option<NotificationEpisodePayload> {
    (!episode_ids.is_empty()).then(|| NotificationEpisodePayload {
        episode_ids: episode_ids.to_vec(),
        display: None,
        ..Default::default()
    })
}

fn media_update_paths(updates: &[MediaPathUpdate], update_type: MediaUpdateType) -> Vec<String> {
    updates
        .iter()
        .filter(|update| update.update_type == update_type)
        .map(|update| update.path.clone())
        .collect()
}

fn file_payload(updates: &[MediaPathUpdate]) -> Option<NotificationFilePayload> {
    if updates.is_empty() {
        return None;
    }

    // The primary file is the one that now exists: a replacement's new file,
    // not the old one it deleted. Delete-only events fall back to the first.
    let primary = updates
        .iter()
        .find(|update| update.update_type == MediaUpdateType::Created)
        .or_else(|| {
            updates
                .iter()
                .find(|update| update.update_type == MediaUpdateType::Modified)
        })
        .or_else(|| updates.first());

    Some(NotificationFilePayload {
        primary_path: primary.map(|update| update.path.clone()),
        media_updates: updates
            .iter()
            .map(|update| NotificationMediaUpdatePayload {
                path: update.path.clone(),
                update_type: match update.update_type {
                    MediaUpdateType::Created => NotificationMediaUpdateTypePayload::Created,
                    MediaUpdateType::Modified => NotificationMediaUpdateTypePayload::Modified,
                    MediaUpdateType::Deleted => NotificationMediaUpdateTypePayload::Deleted,
                },
            })
            .collect(),
    })
}

async fn enrich_notification(
    app: &AppUseCase,
    event: &DomainEvent,
    mut notification: BuiltNotification,
) -> BuiltNotification {
    notification.payload.schema_version = NOTIFICATION_REQUEST_SCHEMA_VERSION;
    notification.payload.event_id = Some(event.event_id.clone());
    notification.payload.occurred_at = Some(event.occurred_at.to_rfc3339());
    notification.payload.correlation_id = event.correlation_id.clone();
    notification.payload.actor =
        event
            .actor_user_id
            .as_ref()
            .map(|user_id| NotificationActorPayload {
                user_id: Some(user_id.clone()),
            });
    notification.payload.severity = Some(resolve_severity(&notification.payload));
    notification.payload.is_test =
        matches!(notification.payload.event_type, NotificationEventType::Test);

    notification.payload.title =
        resolve_notification_title(app, event, notification.payload.title.take()).await;
    notification.payload.episodes =
        resolve_notification_episodes(app, notification.payload.episode.as_ref()).await;
    if let Some(summary) = notification.payload.episode.as_mut()
        && summary.display.is_none()
    {
        summary.display = notification
            .payload
            .episodes
            .first()
            .and_then(|episode| episode.display.clone());
    }
    notification.payload.media_files =
        resolve_notification_media_files(app, event, notification.payload.file.as_ref()).await;
    enrich_episode_media_file_associations(app, event, &mut notification.payload).await;
    enrich_release_from_media_files(&mut notification.payload);
    notification.payload.quality_profile_name =
        resolve_notification_quality_profile_name(app, event).await;

    notification
}

/// The payload a channel receives for `event`, built and enriched as a
/// dispatch builds it.
#[cfg(test)]
pub(crate) async fn enriched_notification_payload(
    app: &AppUseCase,
    event: &DomainEvent,
) -> Option<NotificationPayload> {
    let notification = build_notification(event)?;
    Some(enrich_notification(app, event, notification).await.payload)
}

/// The quality profile key of an event about one release or one file's
/// import, upgrade or deletion.
fn notification_profile_slot(event: &DomainEvent) -> Option<&scryer_domain::ProfileSlot> {
    match &event.payload {
        DomainEventPayload::ReleaseGrabbed(data) => Some(&data.profile_slot),
        DomainEventPayload::ImportCompleted(data) => Some(&data.profile_slot),
        DomainEventPayload::MediaFileUpgraded(data) => Some(&data.profile_slot),
        DomainEventPayload::MediaFileDeleted(data) => Some(&data.profile_slot),
        _ => None,
    }
}

/// The name of the added quality profile the event belongs to: the title's
/// own choice for the key, else the profile its library adds there. A main
/// quality profile event reads nothing and carries no name; an added one
/// reads the title's quality profiles and the catalog once.
async fn resolve_notification_quality_profile_name(
    app: &AppUseCase,
    event: &DomainEvent,
) -> Option<String> {
    let profile_slot = notification_profile_slot(event).filter(|slot| !slot.is_main())?;
    let title_id = notification_scope_title_id(event)?;
    let mut rows = match app
        .services
        .library
        .quality_profile_slots
        .title_profile_slot_rows(&[title_id.to_string()])
        .await
    {
        Ok(rows) => rows,
        Err(error) => {
            warn!(title_id, error = %error, "failed to load notification quality profiles");
            return None;
        }
    };
    let rows = rows.remove(title_id)?;
    let profile_id = rows
        .title_choices
        .iter()
        .find(|choice| &choice.profile_slot == profile_slot)
        .and_then(|choice| choice.quality_profile_id.clone())
        .or_else(|| {
            rows.library_slots
                .iter()
                .find(|slot| &slot.profile_slot == profile_slot)
                .map(|slot| slot.quality_profile_id.clone())
        })?;
    match app.quality_profile_by_catalog_id(&profile_id).await {
        Ok(profile) => Some(profile.name),
        Err(error) => {
            warn!(title_id, error = %error, "failed to name notification quality profile");
            None
        }
    }
}

/// A builder that knows more than the event type — a post-processing result, say — may set severity
/// itself. An explicit value wins; otherwise severity stays a pure function of the event type.
fn resolve_severity(payload: &NotificationPayload) -> NotificationSeverityPayload {
    payload
        .severity
        .unwrap_or_else(|| notification_severity(payload.event_type))
}

fn notification_severity(event_type: NotificationEventType) -> NotificationSeverityPayload {
    match event_type {
        NotificationEventType::Download
        | NotificationEventType::ImportRejected
        | NotificationEventType::SubtitleSearchFailed => NotificationSeverityPayload::Error,
        NotificationEventType::HealthIssue | NotificationEventType::ListSyncFailed => {
            NotificationSeverityPayload::Warning
        }
        _ => NotificationSeverityPayload::Info,
    }
}

async fn resolve_notification_title(
    app: &AppUseCase,
    event: &DomainEvent,
    mut fallback: Option<NotificationTitlePayload>,
) -> Option<NotificationTitlePayload> {
    let Some(title_id) = notification_scope_title_id(event) else {
        return fallback;
    };

    if let Some(fallback) = fallback.as_mut()
        && fallback.id.is_none()
    {
        fallback.id = Some(title_id.to_string());
    }

    match app.services.catalog.titles.get_by_id(title_id).await {
        Ok(Some(title)) => Some(title_payload_from_title(&title)),
        Ok(None) => fallback,
        Err(error) => {
            warn!(title_id, error = %error, "failed to load notification title metadata");
            fallback
        }
    }
}

async fn resolve_notification_episodes(
    app: &AppUseCase,
    summary: Option<&NotificationEpisodePayload>,
) -> Vec<NotificationEpisodePayload> {
    let Some(summary) = summary else {
        return Vec::new();
    };
    if summary.episode_ids.is_empty() {
        return Vec::new();
    }

    let mut episodes = Vec::new();
    for episode_id in &summary.episode_ids {
        match app
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await
        {
            Ok(Some(episode)) => episodes.push(episode_payload_from_episode(&episode)),
            Ok(None) => {}
            Err(error) => warn!(
                episode_id,
                error = %error,
                "failed to load notification episode metadata"
            ),
        }
    }
    episodes
}

async fn resolve_notification_media_files(
    app: &AppUseCase,
    event: &DomainEvent,
    file_summary: Option<&NotificationFilePayload>,
) -> Vec<NotificationMediaFilePayload> {
    let mut media_files = Vec::new();
    let mut seen_paths = BTreeSet::new();

    for file_id in notification_file_ids(event) {
        match app
            .services
            .library
            .media_files
            .get_media_file_by_id(&file_id)
            .await
        {
            Ok(Some(media_file)) => {
                if seen_paths.insert(media_file.file_path.clone()) {
                    media_files.push(media_file_payload_from_record(&media_file));
                }
            }
            Ok(None) => {}
            Err(error) => warn!(
                file_id,
                error = %error,
                "failed to load notification media file by id"
            ),
        }
    }

    // A downloaded subtitle is a changed path for media servers to refresh, not
    // a media file.
    if matches!(event.payload, DomainEventPayload::SubtitleDownloaded(_)) {
        return media_files;
    }
    let paths = notification_media_update_paths(file_summary);
    if paths.is_empty() {
        return media_files;
    }
    // One batch read per notification: a title delete or move can carry
    // hundreds of paths. Results are keyed by the requested path and walked in
    // entry order, so each entry resolves exactly as a single lookup would.
    // When the batch read fails every path is still reported, path-only, as it
    // would be for a path with no tracked file.
    let tracked = match app
        .services
        .library
        .media_files
        .list_media_files_by_paths(&paths)
        .await
    {
        Ok(found) => {
            let mut by_path = BTreeMap::new();
            for (requested, media_file) in found {
                by_path.entry(requested).or_insert(media_file);
            }
            by_path
        }
        Err(error) => {
            warn!(
                paths = paths.len(),
                error = %error,
                "failed to load notification media files by path"
            );
            BTreeMap::new()
        }
    };
    for path in paths {
        match tracked.get(&path) {
            Some(media_file) => {
                if seen_paths.insert(media_file.file_path.clone()) {
                    media_files.push(media_file_payload_from_record(media_file));
                }
            }
            None => {
                if seen_paths.insert(path.clone()) {
                    media_files.push(NotificationMediaFilePayload {
                        path,
                        ..NotificationMediaFilePayload::default()
                    });
                }
            }
        }
    }

    media_files
}

async fn enrich_episode_media_file_associations(
    app: &AppUseCase,
    event: &DomainEvent,
    payload: &mut NotificationPayload,
) {
    let Some(title_id) = event.title_id.as_deref() else {
        return;
    };

    let mut episode_ids = BTreeSet::new();
    if let Some(summary) = payload.episode.as_ref() {
        episode_ids.extend(summary.episode_ids.iter().cloned());
    }
    for episode in &payload.episodes {
        if let Some(id) = episode.id.as_ref() {
            episode_ids.insert(id.clone());
        }
        episode_ids.extend(episode.episode_ids.iter().cloned());
    }
    if episode_ids.is_empty() {
        return;
    }

    let episode_id_list = episode_ids.iter().cloned().collect::<Vec<_>>();
    let scoped_files = match app
        .services
        .library
        .media_files
        .list_live_media_file_summaries_for_episode_ids(title_id, &episode_id_list)
        .await
    {
        Ok(scoped_files) => scoped_files,
        Err(error) => {
            warn!(
                title_id,
                error = %error,
                "failed to load notification media file episode associations"
            );
            return;
        }
    };

    let mut associations: BTreeMap<String, Option<(String, String)>> = BTreeMap::new();
    for scoped_file in scoped_files {
        let media_file_id = scoped_file.media_file.id.clone();
        let media_file_path = scoped_file.media_file.file_path.clone();
        for episode_id in scoped_file.episode_ids {
            if !episode_ids.contains(&episode_id) {
                continue;
            }

            match associations.get_mut(&episode_id) {
                Some(Some((existing_file_id, _))) if existing_file_id != &media_file_id => {
                    associations.insert(episode_id, None);
                }
                Some(_) => {}
                None => {
                    associations.insert(
                        episode_id,
                        Some((media_file_id.clone(), media_file_path.clone())),
                    );
                }
            }
        }
    }

    if let Some(summary) = payload.episode.as_mut() {
        apply_episode_media_file_association(summary, &associations);
    }
    for episode in &mut payload.episodes {
        apply_episode_media_file_association(episode, &associations);
    }
}

fn apply_episode_media_file_association(
    episode: &mut NotificationEpisodePayload,
    associations: &BTreeMap<String, Option<(String, String)>>,
) {
    let Some((media_file_id, media_file_path)) =
        notification_episode_media_file_association(episode, associations)
    else {
        return;
    };

    episode.media_file_id = Some(media_file_id.clone());
    episode.media_file_path = Some(media_file_path.clone());
}

fn notification_episode_media_file_association<'a>(
    episode: &NotificationEpisodePayload,
    associations: &'a BTreeMap<String, Option<(String, String)>>,
) -> Option<&'a (String, String)> {
    if let Some(id) = episode.id.as_deref() {
        match associations.get(id) {
            Some(Some(association)) => return Some(association),
            Some(None) => return None,
            None => {}
        }
    }

    let mut selected = None;
    for episode_id in &episode.episode_ids {
        match associations.get(episode_id) {
            Some(Some(association)) => {
                if selected.is_some_and(|existing| existing != association) {
                    return None;
                }
                selected = Some(association);
            }
            Some(None) => return None,
            None => {}
        }
    }
    selected
}

#[cfg(all(test, unit_test_group = "5"))]
mod media_file_association_tests {
    use super::*;

    fn association(file_id: &str, path: &str) -> Option<(String, String)> {
        Some((file_id.to_string(), path.to_string()))
    }

    #[test]
    fn episode_media_file_association_uses_exact_episode_id() {
        let mut associations = BTreeMap::new();
        associations.insert(
            "episode-1".to_string(),
            association("file-1", "/show/e1.mkv"),
        );
        let mut episode = NotificationEpisodePayload {
            id: Some("episode-1".to_string()),
            episode_ids: vec!["episode-1".to_string()],
            ..NotificationEpisodePayload::default()
        };

        apply_episode_media_file_association(&mut episode, &associations);

        assert_eq!(episode.media_file_id.as_deref(), Some("file-1"));
        assert_eq!(episode.media_file_path.as_deref(), Some("/show/e1.mkv"));
    }

    #[test]
    fn episode_media_file_association_allows_multi_episode_same_file() {
        let mut associations = BTreeMap::new();
        associations.insert(
            "episode-1".to_string(),
            association("file-1", "/show/e1e2.mkv"),
        );
        associations.insert(
            "episode-2".to_string(),
            association("file-1", "/show/e1e2.mkv"),
        );
        let mut episode = NotificationEpisodePayload {
            episode_ids: vec!["episode-1".to_string(), "episode-2".to_string()],
            ..NotificationEpisodePayload::default()
        };

        apply_episode_media_file_association(&mut episode, &associations);

        assert_eq!(episode.media_file_id.as_deref(), Some("file-1"));
        assert_eq!(episode.media_file_path.as_deref(), Some("/show/e1e2.mkv"));
    }

    #[test]
    fn episode_media_file_association_rejects_ambiguous_files() {
        let mut associations = BTreeMap::new();
        associations.insert(
            "episode-1".to_string(),
            association("file-1", "/show/e1.mkv"),
        );
        associations.insert(
            "episode-2".to_string(),
            association("file-2", "/show/e2.mkv"),
        );
        let mut episode = NotificationEpisodePayload {
            episode_ids: vec!["episode-1".to_string(), "episode-2".to_string()],
            ..NotificationEpisodePayload::default()
        };

        apply_episode_media_file_association(&mut episode, &associations);

        assert_eq!(episode.media_file_id, None);
        assert_eq!(episode.media_file_path, None);
    }
}

fn enrich_release_from_media_files(payload: &mut NotificationPayload) {
    let Some(release) = payload.release.as_mut() else {
        return;
    };
    let Some(first_media_file) = payload.media_files.first() else {
        return;
    };

    if release.quality.is_none() {
        release.quality = first_media_file.quality.clone();
    }
    if release.release_group.is_none() {
        release.release_group = first_media_file.release_group.clone();
    }
    if release.languages.is_empty() {
        release.languages = first_media_file.audio_languages.clone();
    }
}

fn title_payload_from_title(title: &Title) -> NotificationTitlePayload {
    NotificationTitlePayload {
        id: Some(title.id.clone()),
        name: title.name.clone(),
        facet: title.facet.as_str().to_string(),
        year: title.year,
        slug: title.slug.clone(),
        path: title.folder_path.clone(),
        overview: title.overview.clone(),
        sort_title: title.sort_title.clone(),
        poster_url: notification_artwork_url(
            title.poster_source_url.as_deref(),
            title.poster_url.as_deref(),
        ),
        background_url: notification_artwork_url(
            title.background_source_url.as_deref(),
            title.background_url.as_deref(),
        ),
        // The labels and the settings as tag entries, the strings
        // notification plugins have always received.
        tags: title.legacy_tag_bag(),
        aliases: title_aliases(title),
        original_language: title.language.clone(),
        original_country: title.country.clone(),
        release_date: notification_release_date(title),
        runtime_minutes: title.runtime_minutes,
        studio: title.studio.clone(),
        network: title.network.clone(),
        content_status: title.content_status.clone(),
        external_ids: external_ids_payload_from_title(title),
    }
}

/// The date a media server shows as the title's premiere, matching the NFO
/// writer: a movie prefers its digital release over the first-aired date, a
/// series uses its first-aired date.
fn notification_release_date(title: &Title) -> Option<String> {
    fn present(value: Option<&str>) -> Option<&str> {
        value.map(str::trim).filter(|value| !value.is_empty())
    }
    let digital = if crate::facet_definition(&title.facet).has_release_windows {
        present(title.digital_release_date.as_deref())
    } else {
        None
    };
    digital
        .or_else(|| present(title.first_aired.as_deref()))
        .map(str::to_string)
}

fn title_aliases(title: &Title) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut aliases = Vec::new();
    for alias in &title.aliases {
        if seen.insert(alias.clone()) {
            aliases.push(alias.clone());
        }
    }
    for alias in &title.tagged_aliases {
        if seen.insert(alias.name.clone()) {
            aliases.push(alias.name.clone());
        }
    }
    aliases
}

fn external_ids_payload_from_title(title: &Title) -> NotificationExternalIdsPayload {
    let mut payload = NotificationExternalIdsPayload::default();
    if let Some(imdb_id) = &title.imdb_id {
        payload.imdb_id = Some(imdb_id.clone());
        payload
            .by_source
            .entry("imdb".to_string())
            .or_default()
            .push(imdb_id.clone());
        // A bare `imdb_id` column has no kind of its own, so the key omits that segment.
        payload
            .by_source_key
            .entry("imdb".to_string())
            .or_default()
            .push(ExternalId::new("imdb", imdb_id.clone()).key());
    }

    for external_id in &title.external_ids {
        push_external_id(&mut payload, external_id);
    }

    payload
}

fn push_external_id(payload: &mut NotificationExternalIdsPayload, external_id: &ExternalId) {
    let source = external_id.source.trim().to_ascii_lowercase();
    if source == "smg" {
        // SMG identifies Scryer's metadata source; third-party provider payloads must not expose it.
        return;
    }
    payload
        .by_source
        .entry(source.clone())
        .or_default()
        .push(external_id.value.clone());
    // `key()` normalises the kind and omits the segment when it is unknown, so this stays a valid
    // unambiguous identifier even for ids that predate the kind field.
    payload
        .by_source_key
        .entry(source.clone())
        .or_default()
        .push(external_id.key());

    match source.as_str() {
        "tmdb" if payload.tmdb_id.is_none() => payload.tmdb_id = Some(external_id.value.clone()),
        "imdb" if payload.imdb_id.is_none() => payload.imdb_id = Some(external_id.value.clone()),
        "tvdb" if payload.tvdb_id.is_none() => payload.tvdb_id = Some(external_id.value.clone()),
        "anidb" if payload.anidb_id.is_none() => payload.anidb_id = Some(external_id.value.clone()),
        "tvmaze" if payload.tvmaze_id.is_none() => {
            payload.tvmaze_id = Some(external_id.value.clone())
        }
        "anilist" => payload.anilist_ids.push(external_id.value.clone()),
        "mal" => payload.mal_ids.push(external_id.value.clone()),
        "kitsu" => payload.kitsu_ids.push(external_id.value.clone()),
        _ => {}
    }
}

/// The event snapshot carries no entity kind, so `by_source_key` cannot be built from this path.
/// Events that only have the snapshot — media requests, and the fallback title context — therefore
/// still report the ambiguous `(source, value)` pair, and nothing here can change that without
/// widening `DomainExternalIds`, which is persisted inside every domain event.
fn external_ids_by_source_from_snapshot(
    title: &TitleContextSnapshot,
) -> BTreeMap<String, Vec<String>> {
    let mut by_source = BTreeMap::new();
    if let Some(tmdb_id) = &title.external_ids.tmdb_id {
        by_source.insert("tmdb".to_string(), vec![tmdb_id.clone()]);
    }
    if let Some(imdb_id) = &title.external_ids.imdb_id {
        by_source.insert("imdb".to_string(), vec![imdb_id.clone()]);
    }
    if let Some(tvdb_id) = &title.external_ids.tvdb_id {
        by_source.insert("tvdb".to_string(), vec![tvdb_id.clone()]);
    }
    if let Some(anidb_id) = &title.external_ids.anidb_id {
        by_source.insert("anidb".to_string(), vec![anidb_id.clone()]);
    }
    by_source
}

fn episode_payload_from_episode(episode: &Episode) -> NotificationEpisodePayload {
    NotificationEpisodePayload {
        id: Some(episode.id.clone()),
        episode_ids: vec![episode.id.clone()],
        media_file_id: None,
        media_file_path: None,
        display: episode_display(episode),
        collection_id: episode.collection_id.clone(),
        season_number: episode.season_number.clone(),
        episode_number: episode.episode_number.clone(),
        absolute_number: episode.absolute_number.clone(),
        title: episode.title.clone(),
        overview: episode.overview.clone(),
        air_date: episode.air_date.clone(),
        air_date_utc: None,
        episode_type: Some(episode.episode_type.as_str().to_string()),
        finale_type: None,
        tvdb_id: episode.tvdb_id.clone(),
    }
}

fn episode_display(episode: &Episode) -> Option<String> {
    match (&episode.season_number, &episode.episode_number) {
        (Some(season_number), Some(episode_number)) => Some(format!(
            "S{}E{}",
            padded_number(season_number),
            padded_number(episode_number)
        )),
        _ => episode
            .absolute_number
            .as_ref()
            .map(|absolute_number| format!("#{absolute_number}")),
    }
}

fn padded_number(value: &str) -> String {
    value
        .parse::<u32>()
        .map(|parsed| format!("{parsed:02}"))
        .unwrap_or_else(|_| value.to_string())
}

fn notification_file_ids(event: &DomainEvent) -> Vec<String> {
    match &event.payload {
        DomainEventPayload::MediaFileDeleted(data) => {
            data.file_id.iter().cloned().collect::<Vec<_>>()
        }
        DomainEventPayload::MediaFileRestored(data) => {
            data.file_id.iter().cloned().collect::<Vec<_>>()
        }
        DomainEventPayload::MediaFileUpgraded(data) => {
            let mut file_ids = Vec::new();
            if let Some(previous_file_id) = &data.previous_file_id {
                file_ids.push(previous_file_id.clone());
            }
            if let Some(current_file_id) = &data.current_file_id {
                file_ids.push(current_file_id.clone());
            }
            file_ids
        }
        _ => Vec::new(),
    }
}

fn notification_media_update_paths(file_summary: Option<&NotificationFilePayload>) -> Vec<String> {
    let Some(file_summary) = file_summary else {
        return Vec::new();
    };

    file_summary
        .media_updates
        .iter()
        .map(|update| update.path.clone())
        .collect()
}

fn media_file_payload_from_record(
    media_file: &crate::types::TitleMediaFile,
) -> NotificationMediaFilePayload {
    NotificationMediaFilePayload {
        id: Some(media_file.id.clone()),
        path: media_file.file_path.clone(),
        previous_path: media_file.original_file_path.clone(),
        recycle_bin_path: None,
        size_bytes: Some(media_file.size_bytes),
        quality: crate::media::release_labels::quality_from_video_dimensions(
            media_file.video_width,
            media_file.video_height,
        )
        .map(str::to_string)
        .or_else(|| media_file.quality_label.clone())
        .or_else(|| media_file.resolution.clone()),
        release_group: media_file.release_group.clone(),
        scene_name: media_file.scene_name.clone(),
        audio_languages: media_file.audio_languages.clone(),
        subtitle_languages: media_file.subtitle_languages.clone(),
        video_codec: media_file
            .video_codec
            .as_ref()
            .map(ToString::to_string)
            .or_else(|| {
                media_file
                    .video_codec_parsed
                    .as_ref()
                    .map(ToString::to_string)
            }),
        audio_codec: media_file
            .audio_codec
            .clone()
            .or_else(|| media_file.audio_codec_parsed.clone()),
        audio_channels: media_file
            .audio_channels
            .map(|channels| channels.to_string())
            .or_else(|| media_file.audio_channels_parsed.clone()),
        video_width: media_file.video_width,
        video_height: media_file.video_height,
        video_bit_depth: media_file.video_bit_depth,
        video_hdr_format: media_file.video_hdr_format.clone(),
        video_frame_rate: media_file.video_frame_rate.clone(),
        container_format: media_file.container_format.clone(),
        edition: media_file.edition.clone(),
    }
}

fn notification_scope_title_id(event: &DomainEvent) -> Option<&str> {
    event.title_id.as_deref().or(match &event.payload {
        DomainEventPayload::MediaRequestApproved(data) => data.created_title_id.as_deref(),
        _ => None,
    })
}

fn notification_scope_facet(event: &DomainEvent) -> Option<&str> {
    event
        .facet
        .as_ref()
        .map(|facet| facet.as_str())
        .or_else(|| match &event.payload {
            DomainEventPayload::MediaRequestSubmitted(data) => Some(data.facet.as_str()),
            DomainEventPayload::ListRequestSubmitted(data) => Some(data.facet.as_str()),
            DomainEventPayload::MediaRequestApproved(data)
            | DomainEventPayload::MediaRequestRejected(data)
            | DomainEventPayload::MediaRequestCanceled(data) => Some(data.facet.as_str()),
            _ => None,
        })
}

fn matches_scope(
    scope: &str,
    scope_id: Option<&str>,
    event_title_id: Option<&str>,
    event_facet: Option<&str>,
) -> bool {
    match scope {
        "global" => true,
        "facet" => match (scope_id, event_facet) {
            (Some(scope_id), Some(facet)) => scope_id
                .split(',')
                .map(str::trim)
                .filter(|candidate| !candidate.is_empty())
                .any(|candidate| candidate.eq_ignore_ascii_case(facet)),
            _ => false,
        },
        "title" => match (scope_id, event_title_id) {
            (Some(scope_id), Some(title_id)) => scope_id == title_id,
            _ => false,
        },
        _ => false,
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use crate::domain_events::new_global_domain_event;
    use crate::lib_tests::bootstrap;
    use chrono::Utc;
    use scryer_domain::{
        DomainEventActorKind, DomainExternalIds, DownloadFailedEventData, ImportCompletedEventData,
        ImportRejectedEventData, ImportStatus, LibraryScanProgressedEventData, MediaFacet,
        MediaFileDeletedEventData, MediaFileRenamedEventData, MediaFileUpgradedEventData,
        MediaUpdateType, PostProcessingCompletedEventData, ReleaseGrabbedEventData,
        SubtitleDownloadedEventData, SubtitleSearchFailedEventData, TitleAddedEventData,
        TitleDeletedEventData, TitleMovedEventData,
    };

    fn title_context(name: &str, facet: MediaFacet) -> TitleContextSnapshot {
        TitleContextSnapshot {
            title_name: name.to_string(),
            facet,
            external_ids: DomainExternalIds {
                imdb_id: Some("tt1234567".to_string()),
                tmdb_id: Some("987".to_string()),
                tvdb_id: Some("123".to_string()),
                anidb_id: None,
            },
            poster_url: Some("https://example.invalid/poster.jpg".to_string()),
            year: Some(2024),
        }
    }

    fn media_request_test_external_ids() -> Vec<ExternalId> {
        vec![
            ExternalId::new("imdb".to_string(), "tt7654321".to_string()),
            ExternalId::new("tvdb".to_string(), "456".to_string()),
        ]
    }

    fn artwork_title(
        poster_url: Option<&str>,
        poster_source_url: Option<&str>,
        background_url: Option<&str>,
        background_source_url: Option<&str>,
    ) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: "Example Show".to_string(),
            facet: MediaFacet::Series,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![ExternalId::new("tvdb".to_string(), "123".to_string())],
            created_by: None,
            created_at: Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: poster_url.map(str::to_string),
            poster_source_url: poster_source_url.map(str::to_string),
            background_url: background_url.map(str::to_string),
            background_source_url: background_source_url.map(str::to_string),
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    #[test]
    fn cached_title_artwork_sends_provider_urls() {
        let title = artwork_title(
            Some("/images/titles/title-1/poster/w250?v=abc"),
            Some("https://artworks.thetvdb.com/banners/example.jpg"),
            Some("/images/titles/title-1/fanart/w1280?v=abc"),
            Some("https://artworks.thetvdb.com/banners/example-fanart.jpg"),
        );

        let payload = title_payload_from_title(&title);

        assert_eq!(
            payload.poster_url.as_deref(),
            Some("https://artworks.thetvdb.com/banners/example.jpg")
        );
        assert_eq!(
            payload.background_url.as_deref(),
            Some("https://artworks.thetvdb.com/banners/example-fanart.jpg")
        );
    }

    #[test]
    fn title_payload_carries_media_server_metadata_fields() {
        let mut title = artwork_title(None, None, None, None);
        title.first_aired = Some("2024-04-01".to_string());
        title.digital_release_date = Some("2024-04-02".to_string());
        title.runtime_minutes = Some(24);
        title.studio = Some("Studio".to_string());
        title.network = Some("Network".to_string());
        title.content_status = Some("Continuing".to_string());

        let payload = title_payload_from_title(&title);
        // A series premieres on its first-aired date.
        assert_eq!(payload.release_date.as_deref(), Some("2024-04-01"));
        title.facet = MediaFacet::Anime;
        assert_eq!(
            title_payload_from_title(&title).release_date.as_deref(),
            Some("2024-04-01")
        );
        assert_eq!(payload.runtime_minutes, Some(24));
        assert_eq!(payload.studio.as_deref(), Some("Studio"));
        assert_eq!(payload.network.as_deref(), Some("Network"));
        assert_eq!(payload.content_status.as_deref(), Some("Continuing"));

        // A movie prefers its digital release.
        title.facet = MediaFacet::Movie;
        assert_eq!(
            title_payload_from_title(&title).release_date.as_deref(),
            Some("2024-04-02")
        );

        // No digital release: fall back to first-aired; blank dates are absent.
        title.digital_release_date = Some("  ".to_string());
        assert_eq!(
            title_payload_from_title(&title).release_date.as_deref(),
            Some("2024-04-01")
        );
        title.first_aired = None;
        assert_eq!(title_payload_from_title(&title).release_date, None);

        // Snapshot-only events carry no extra metadata.
        let snapshot = title_payload_from_context(&title_context("Example", MediaFacet::Series));
        assert_eq!(snapshot.release_date, None);
        assert_eq!(snapshot.runtime_minutes, None);
        assert_eq!(snapshot.studio, None);
    }

    #[test]
    fn local_only_title_artwork_is_left_out() {
        let title = artwork_title(
            Some("/images/titles/title-1/poster/w250?v=abc"),
            None,
            Some("/images/titles/title-1/fanart/w1280?v=abc"),
            Some("   "),
        );

        let payload = title_payload_from_title(&title);

        assert_eq!(payload.poster_url, None);
        assert_eq!(payload.background_url, None);
    }

    #[test]
    fn uncached_title_artwork_keeps_absolute_urls() {
        let title = artwork_title(
            Some("https://example.invalid/poster.jpg"),
            None,
            Some("HTTPS://example.invalid/fanart.jpg"),
            None,
        );

        let payload = title_payload_from_title(&title);

        assert_eq!(
            payload.poster_url.as_deref(),
            Some("https://example.invalid/poster.jpg")
        );
        assert_eq!(
            payload.background_url.as_deref(),
            Some("HTTPS://example.invalid/fanart.jpg")
        );
    }

    #[test]
    fn context_snapshot_drops_local_poster_path() {
        let mut snapshot = title_context("Example Show", MediaFacet::Series);
        snapshot.poster_url = Some("/images/titles/title-1/poster/w250?v=abc".to_string());

        let payload = title_payload_from_context(&snapshot);

        assert_eq!(payload.poster_url, None);
    }

    #[test]
    fn context_snapshot_keeps_absolute_poster_url() {
        let snapshot = title_context("Example Show", MediaFacet::Series);

        let payload = title_payload_from_context(&snapshot);

        assert_eq!(
            payload.poster_url.as_deref(),
            Some("https://example.invalid/poster.jpg")
        );
    }

    #[test]
    fn supported_notification_event_types_include_media_request_lifecycle() {
        let supported = supported_notification_event_types();
        assert!(supported.contains(&NotificationEventType::MediaRequestSubmitted));
        assert!(supported.contains(&NotificationEventType::MediaRequestApproved));
        assert!(supported.contains(&NotificationEventType::MediaRequestRejected));
        assert!(supported.contains(&NotificationEventType::MediaRequestCanceled));
    }

    /// Event types that are wired through the enum, the plugin SDK, the plugin descriptor and the
    /// settings labels, but that no domain event produces yet. Keeping them declared is deliberate:
    /// a published plugin may already ask for them. Nothing can send one, so nothing subscribes.
    const RESERVED_NOTIFICATION_EVENT_TYPES: &[NotificationEventType] = &[
        // Reserved for the application self-update flow.
        NotificationEventType::ApplicationUpdate,
        // Reserved for work that needs an operator to intervene before it can proceed.
        NotificationEventType::ManualInteractionRequired,
    ];

    /// Every event type must be exactly one of: produced by a domain event, deliberately reserved, or
    /// the test button's own value. A new enum variant fails this until it is placed, and a reserved
    /// variant that becomes producible fails it too - which is how health_issue and health_restored
    /// should have been reclassified when the disk-space family landed.
    #[test]
    fn every_notification_event_type_is_classified() {
        let dispatchable = supported_notification_event_types();

        for event_type in NotificationEventType::all() {
            let buckets = [
                dispatchable.contains(event_type),
                RESERVED_NOTIFICATION_EVENT_TYPES.contains(event_type),
                *event_type == NotificationEventType::Test,
            ];
            let matched = buckets.iter().filter(|in_bucket| **in_bucket).count();
            assert_eq!(
                matched,
                1,
                "{} is classified {} times; it must be dispatchable, reserved, or test-only",
                event_type.as_str(),
                matched
            );
        }
    }

    /// Reserved values and the test value must stay unsubscribable, or the settings surface offers
    /// events that can never fire.
    #[test]
    fn reserved_and_test_event_types_are_not_subscribable() {
        let subscribable = supported_notification_event_types();
        for event_type in RESERVED_NOTIFICATION_EVENT_TYPES
            .iter()
            .chain(std::iter::once(&NotificationEventType::Test))
        {
            assert!(
                !subscribable.contains(event_type),
                "{} must not be subscribable",
                event_type.as_str()
            );
        }
    }

    #[test]
    fn matches_scope_accepts_any_selected_facet_in_csv_scope_id() {
        assert!(matches_scope(
            "facet",
            Some("movie, series"),
            None,
            Some("movie")
        ));
        assert!(matches_scope(
            "facet",
            Some("movie, series"),
            None,
            Some("series")
        ));
        assert!(!matches_scope(
            "facet",
            Some("movie, series"),
            None,
            Some("anime")
        ));
    }

    fn post_processing_event(result: PostProcessingResult) -> DomainEvent {
        DomainEvent {
            sequence: 12,
            event_id: "evt-post-processing".to_string(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: Some("title-1".to_string()),
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Global,
            payload: DomainEventPayload::PostProcessingCompleted(
                PostProcessingCompletedEventData {
                    title: title_context("Post Processed Movie", MediaFacet::Movie),
                    script_name: "notify.sh".to_string(),
                    result,
                    exit_code: Some(1),
                },
            ),
        }
    }

    /// A script that failed used to be announced with the same severity as one that succeeded,
    /// because severity was derived from the event type alone.
    #[test]
    fn post_processing_severity_follows_the_script_result() {
        for (result, expected) in [
            (
                PostProcessingResult::Succeeded,
                NotificationSeverityPayload::Info,
            ),
            (
                PostProcessingResult::TimedOut,
                NotificationSeverityPayload::Warning,
            ),
            (
                PostProcessingResult::Failed,
                NotificationSeverityPayload::Error,
            ),
        ] {
            let built = build_notification(&post_processing_event(result))
                .expect("post-processing payload should build a notification");
            assert_eq!(
                resolve_severity(&built.payload),
                expected,
                "post-processing result {result:?} was announced as the wrong severity"
            );
        }
    }

    /// Only a builder that knows more than the event type may set a severity. Everything else stays
    /// unset, so `resolve_severity` keeps deriving it from the event type.
    #[test]
    fn only_the_post_processing_builder_sets_an_explicit_severity() {
        for event in notification_sample_events() {
            let built = build_notification(&event).expect("sample payload should build");
            let is_post_processing =
                built.payload.event_type == NotificationEventType::PostProcessingCompleted;
            assert_eq!(
                built.payload.severity.is_some(),
                is_post_processing,
                "unexpected explicit severity for {}",
                built.payload.event_type.as_str()
            );
        }
    }

    #[test]
    fn resolve_severity_prefers_an_explicit_value_and_falls_back_to_the_event_type() {
        let mut payload = base_notification_payload(
            NotificationEventType::PostProcessingCompleted,
            "summary".to_string(),
            "message".to_string(),
            None,
            &[],
            &[],
        );
        assert_eq!(
            resolve_severity(&payload),
            NotificationSeverityPayload::Info
        );

        payload.severity = Some(NotificationSeverityPayload::Error);
        assert_eq!(
            resolve_severity(&payload),
            NotificationSeverityPayload::Error
        );

        let submitted = base_notification_payload(
            NotificationEventType::SubtitleSearchFailed,
            "summary".to_string(),
            "message".to_string(),
            None,
            &[],
            &[],
        );
        assert_eq!(
            resolve_severity(&submitted),
            NotificationSeverityPayload::Error
        );
    }

    fn path_update(path: &str, update_type: MediaUpdateType) -> MediaPathUpdate {
        MediaPathUpdate {
            path: path.to_string(),
            update_type,
        }
    }

    fn primary_path_of(updates: &[MediaPathUpdate]) -> Option<String> {
        file_payload(updates).and_then(|payload| payload.primary_path)
    }

    /// A rename reports the old path first and the new one second (library/rename.rs), so taking the
    /// first update would hand plugins the path of a file that no longer exists.
    #[test]
    fn a_renames_primary_path_is_the_surviving_file() {
        let old = path_update("/library/Old/movie.mkv", MediaUpdateType::Deleted);
        let new = path_update("/library/New/movie.mkv", MediaUpdateType::Created);

        assert_eq!(
            primary_path_of(&[old.clone(), new.clone()]),
            Some(new.path.clone())
        );
        assert_eq!(
            primary_path_of(&[new.clone(), old]),
            Some(new.path.clone()),
            "the created path wins whatever order the producer reported"
        );
    }

    /// A rename must keep reporting both paths; only the primary path changes meaning.
    #[test]
    fn a_rename_still_reports_every_path_in_order() {
        let payload = file_payload(&[
            path_update("/library/Old/movie.mkv", MediaUpdateType::Deleted),
            path_update("/library/New/movie.mkv", MediaUpdateType::Created),
        ])
        .expect("two updates should produce a file section");

        assert_eq!(
            payload.primary_path.as_deref(),
            Some("/library/New/movie.mkv")
        );
        assert_eq!(
            payload
                .media_updates
                .iter()
                .map(|update| update.path.as_str())
                .collect::<Vec<_>>(),
            vec!["/library/Old/movie.mkv", "/library/New/movie.mkv"]
        );
    }

    /// Events without a created update — import, upgrade, delete — keep reporting the first path.
    #[test]
    fn a_primary_path_falls_back_to_the_first_update() {
        for update_type in [
            MediaUpdateType::Created,
            MediaUpdateType::Modified,
            MediaUpdateType::Deleted,
        ] {
            assert_eq!(
                primary_path_of(&[path_update("/library/movie.mkv", update_type)]),
                Some("/library/movie.mkv".to_string()),
                "single {update_type:?} update should be the primary path"
            );
        }

        assert_eq!(
            primary_path_of(&[
                path_update("/library/one.mkv", MediaUpdateType::Deleted),
                path_update("/library/two.mkv", MediaUpdateType::Deleted),
            ]),
            Some("/library/one.mkv".to_string()),
            "with no created update the first path still wins"
        );

        assert_eq!(
            primary_path_of(&[]),
            None,
            "no updates means no file section"
        );
    }

    fn notification_sample_events() -> Vec<DomainEvent> {
        vec![
            DomainEvent {
                sequence: 1,
                event_id: "evt-title-added".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::TitleAdded(TitleAddedEventData {
                    title: title_context("Example Movie", MediaFacet::Movie),
                }),
            },
            DomainEvent {
                sequence: 2,
                event_id: "evt-title-deleted".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::TitleDeleted(TitleDeletedEventData {
                    title: title_context("Deleted Movie", MediaFacet::Movie),
                    deleted_paths: vec![
                        "/library/Deleted Movie (2024)/Deleted.Movie.2024.mkv".to_string(),
                    ],
                }),
            },
            DomainEvent {
                sequence: 3,
                event_id: "evt-release-grabbed".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Series),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: title_context("Example Show", MediaFacet::Series),
                    source_title: Some("Example.Show.S01E01.1080p".to_string()),
                    source_hint: Some("rss".to_string()),
                    source_provider: Some("rss".to_string()),
                    download_id: Some("grab-1".to_string()),
                    episode_ids: vec!["episode-1".to_string()],
                    release_facts: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
            },
            DomainEvent {
                sequence: 4,
                event_id: "evt-download-failed".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::DownloadFailed(DownloadFailedEventData {
                    canonical_download_id: None,
                    title: Some(title_context("Broken Download", MediaFacet::Movie)),
                    source_title: Some("Broken.Download.2024".to_string()),
                    source_hint: Some("manual".to_string()),
                    download_id: None,
                    client_id: None,
                    client_name: None,
                    client_type: None,
                    quality: None,
                    reason_code: None,
                    reason: Some("archive corrupt".to_string()),
                    episode_ids: Vec::new(),
                    collection_id: None,
                }),
            },
            DomainEvent {
                sequence: 5,
                event_id: "evt-import-completed".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Series),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                    title: title_context("Imported Show", MediaFacet::Series),
                    media_updates: vec![MediaPathUpdate {
                        path: "/library/Imported Show/S01E01.mkv".to_string(),
                        update_type: MediaUpdateType::Created,
                    }],
                    imported_count: 1,
                    import_id: None,
                    source_system: Some("download_client".to_string()),
                    source_ref: Some("queue-1".to_string()),
                    source_title: Some("Imported.Show.S01E01.1080p".to_string()),
                    source_path: Some("/downloads/Imported.Show.S01E01.1080p.mkv".to_string()),
                    dest_path: Some("/library/Imported Show/S01E01.mkv".to_string()),
                    quality: Some("1080p".to_string()),
                    episode_ids: vec!["episode-1".to_string()],
                    size_bytes: Some(3_221_225_472),
                    upgrade: false,
                    file_placements: Vec::new(),
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
            },
            DomainEvent {
                sequence: 6,
                event_id: "evt-import-rejected".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::ImportRejected(ImportRejectedEventData {
                    title: Some(title_context("Rejected Movie", MediaFacet::Movie)),
                    status: ImportStatus::Failed,
                    import_id: None,
                    source_system: Some("download_client".to_string()),
                    source_ref: Some("queue-2".to_string()),
                    source_title: Some("Rejected.Movie.1080p".to_string()),
                    source_path: Some("/downloads/rejected.mkv".to_string()),
                    dest_path: None,
                    quality: Some("1080p".to_string()),
                    reason: Some("not parsable".to_string()),
                    skip_reason: None,
                    episode_ids: Vec::new(),
                    reason_code: None,
                    source_fault: None,
                }),
            },
            DomainEvent {
                sequence: 7,
                event_id: "evt-media-upgraded".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaFileUpgraded(MediaFileUpgradedEventData {
                    title: title_context("Upgraded Movie", MediaFacet::Movie),
                    media_updates: vec![MediaPathUpdate {
                        path: "/library/Upgraded Movie/Upgraded Movie.mkv".to_string(),
                        update_type: MediaUpdateType::Modified,
                    }],
                    episode_ids: Vec::new(),
                    previous_file_id: Some("file-old".to_string()),
                    current_file_id: Some("file-new".to_string()),
                    old_score: Some(10),
                    new_score: Some(15),
                    size_bytes: Some(8_589_934_592),
                    import_id: None,
                    source_ref: None,
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
            },
            DomainEvent {
                sequence: 8,
                event_id: "evt-media-renamed".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Series),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaFileRenamed(MediaFileRenamedEventData {
                    title: title_context("Renamed Show", MediaFacet::Series),
                    media_updates: vec![
                        MediaPathUpdate {
                            path: "/library/Renamed Show/Old.mkv".to_string(),
                            update_type: MediaUpdateType::Deleted,
                        },
                        MediaPathUpdate {
                            path: "/library/Renamed Show/New.mkv".to_string(),
                            update_type: MediaUpdateType::Created,
                        },
                    ],
                    renamed_count: 1,
                    episode_ids: vec!["episode-1".to_string()],
                }),
            },
            DomainEvent {
                sequence: 9,
                event_id: "evt-media-deleted".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                    title: title_context("Deleted Movie", MediaFacet::Movie),
                    media_updates: vec![MediaPathUpdate {
                        path: "/library/Deleted Movie/Deleted Movie.old.mkv".to_string(),
                        update_type: MediaUpdateType::Deleted,
                    }],
                    file_id: Some("file-old".to_string()),
                    reason: MediaFileDeletedReason::UpgradeCleanup,
                    episode_ids: Vec::new(),
                    profile_slot: scryer_domain::ProfileSlot::main(),
                }),
            },
            DomainEvent {
                sequence: 10,
                event_id: "evt-post-processing".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::PostProcessingCompleted(
                    PostProcessingCompletedEventData {
                        title: title_context("Post Processed Movie", MediaFacet::Movie),
                        script_name: "notify.sh".to_string(),
                        result: PostProcessingResult::Succeeded,
                        exit_code: Some(0),
                    },
                ),
            },
            DomainEvent {
                sequence: 11,
                event_id: "evt-subtitle-downloaded".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Series),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::SubtitleDownloaded(SubtitleDownloadedEventData {
                    title: title_context("Subtitle Show", MediaFacet::Series),
                    subtitle_path: Some("/library/Subtitle Show/S01E01.en.srt".to_string()),
                    language: Some("English".to_string()),
                    provider: Some("opensubtitles".to_string()),
                    media_file_id: None,
                    episode_ids: Vec::new(),
                    sync_applied: None,
                    sync_offset_ms: None,
                }),
            },
            DomainEvent {
                sequence: 12,
                event_id: "evt-subtitle-search-failed".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Series),
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::SubtitleSearchFailed(SubtitleSearchFailedEventData {
                    title: title_context("Subtitle Failure", MediaFacet::Series),
                    language: Some("English".to_string()),
                    reason: Some("provider timeout".to_string()),
                    media_file_id: None,
                    episode_ids: Vec::new(),
                }),
            },
            DomainEvent {
                sequence: 13,
                event_id: "evt-media-request-submitted".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::User,
                actor_user_id: Some("requester-1".to_string()),
                actor_display_name: "requester-1".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaRequestSubmitted(
                    MediaRequestSubmittedEventData {
                        requested_lease_days: None,
                        rule_notifications: Vec::new(),
                        request_id: "request-1".to_string(),
                        library_id: "library-series".to_string(),
                        facet: MediaFacet::Series,
                        title_name: "Requested Show".to_string(),
                        external_ids: media_request_test_external_ids(),
                        poster_url: Some("https://example.invalid/request.jpg".to_string()),
                        year: Some(2025),
                        requested_quality_profile_id: Some("quality-1".to_string()),
                        requested_quality_profile_name: Some("HD".to_string()),
                        requested_monitor_type: Some("missingAndFutureEpisodes".to_string()),
                    },
                ),
            },
            DomainEvent {
                sequence: 14,
                event_id: "evt-media-request-approved".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::User,
                actor_user_id: Some("admin-1".to_string()),
                actor_display_name: "admin-1".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaRequestApproved(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-1".to_string(),
                    library_id: "library-series".to_string(),
                    facet: MediaFacet::Series,
                    title_name: "Requested Show".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: Some("title-requested-show".to_string()),
                    requested_quality_profile_id: Some("quality-1".to_string()),
                    requested_quality_profile_name: Some("HD".to_string()),
                    requested_monitor_type: Some("missingAndFutureEpisodes".to_string()),
                    approved_quality_profile_id: Some("quality-2".to_string()),
                    approved_quality_profile_name: Some("HD Approved".to_string()),
                }),
            },
            DomainEvent {
                sequence: 15,
                event_id: "evt-media-request-rejected".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::User,
                actor_user_id: Some("admin-1".to_string()),
                actor_display_name: "admin-1".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaRequestRejected(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-2".to_string(),
                    library_id: "library-movie".to_string(),
                    facet: MediaFacet::Movie,
                    title_name: "Rejected Movie".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: None,
                    requested_quality_profile_id: Some("quality-1".to_string()),
                    requested_quality_profile_name: Some("HD".to_string()),
                    requested_monitor_type: None,
                    approved_quality_profile_id: None,
                    approved_quality_profile_name: None,
                }),
            },
            DomainEvent {
                sequence: 16,
                event_id: "evt-media-request-canceled".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::User,
                actor_user_id: Some("requester-1".to_string()),
                actor_display_name: "requester-1".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::MediaRequestCanceled(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-3".to_string(),
                    library_id: "library-anime".to_string(),
                    facet: MediaFacet::Anime,
                    title_name: "Canceled Anime".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: None,
                    requested_quality_profile_id: Some("quality-1".to_string()),
                    requested_quality_profile_name: Some("HD".to_string()),
                    requested_monitor_type: Some("futureEpisodes".to_string()),
                    approved_quality_profile_id: None,
                    approved_quality_profile_name: None,
                }),
            },
            DomainEvent {
                sequence: 17,
                event_id: "evt-title-moved".to_string(),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::System,
                actor_user_id: None,
                actor_display_name: "System".to_string(),
                title_id: Some("title-1".to_string()),
                facet: Some(MediaFacet::Movie),
                correlation_id: Some("operation-1".to_string()),
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload: DomainEventPayload::TitleMoved(title_moved_sample()),
            },
            list_sample_event(
                18,
                DomainEventPayload::ListTitleAdded(scryer_domain::ListTitleAddedEventData {
                    list: list_sample_subject(),
                    title: title_context("Listed Movie", MediaFacet::Movie),
                    library_id: "library-movies".to_string(),
                }),
            ),
            list_sample_event(19, list_sample_request(false)),
            list_sample_event(20, list_sample_request(true)),
            list_sample_event(
                21,
                DomainEventPayload::ListTitleLeft(scryer_domain::ListTitleLeftEventData {
                    list: list_sample_subject(),
                    title: title_context("Listed Movie", MediaFacet::Movie),
                    action: scryer_domain::ListOnLeave::Unmonitor,
                }),
            ),
            list_sample_event(
                22,
                DomainEventPayload::ListSyncFailed(scryer_domain::ListSyncFailedEventData {
                    list: list_sample_subject(),
                    reason: "The list no longer exists or is private.".to_string(),
                    failure_class: "not_found".to_string(),
                }),
            ),
            list_sample_event(
                23,
                DomainEventPayload::ListUnfollowed(scryer_domain::ListUnfollowedEventData {
                    list: list_sample_subject(),
                }),
            ),
            list_sample_event(
                24,
                DomainEventPayload::LifecycleRuleNotified(
                    scryer_domain::LifecycleRuleNotifiedEventData {
                        title: title_context("Kept Movie", MediaFacet::Movie),
                        rule_set_id: "rule-1".to_string(),
                        rule_name: "Archive finished".to_string(),
                        subject_kind: "title".to_string(),
                        subject_id: "title-1".to_string(),
                        subject_label: "Kept Movie".to_string(),
                        message: "Moved to the archive.".to_string(),
                    },
                ),
            ),
        ]
    }

    fn title_moved_sample() -> TitleMovedEventData {
        TitleMovedEventData {
            title: title_context("Moved Movie", MediaFacet::Movie),
            operation_id: "operation-1".to_string(),
            operation_type: "cross_library_transfer".to_string(),
            mode: "move_with_scryer".to_string(),
            source_title_id: "title-1".to_string(),
            source_title_name: "Moved Movie".to_string(),
            source_library_id: "library-a".to_string(),
            source_library_name: "Library A".to_string(),
            destination_library_id: "library-b".to_string(),
            destination_library_name: "Library B".to_string(),
            source_root_id: "root-a".to_string(),
            destination_root_id: "root-b".to_string(),
            source_path: Some("/root-a/Moved Movie (2024)".to_string()),
            destination_path: Some("/root-b/Moved Movie (2024)".to_string()),
            completed_with_warnings: false,
            detail: None,
            media_updates: vec![
                MediaPathUpdate {
                    path: "/root-a/Moved Movie (2024)/Moved.Movie.2024.mkv".to_string(),
                    update_type: MediaUpdateType::Deleted,
                },
                MediaPathUpdate {
                    path: "/root-b/Moved Movie (2024)/Moved.Movie.2024.mkv".to_string(),
                    update_type: MediaUpdateType::Created,
                },
            ],
        }
    }

    fn list_sample_subject() -> scryer_domain::ListEventSubject {
        scryer_domain::ListEventSubject {
            subscription_id: "list-1".to_string(),
            list_name: "Fixture Picks".to_string(),
            provider: "fixture-lists".to_string(),
        }
    }

    fn list_sample_request(held: bool) -> DomainEventPayload {
        DomainEventPayload::ListRequestSubmitted(ListRequestSubmittedEventData {
            list: list_sample_subject(),
            request_id: format!("request-list-{held}"),
            library_id: "library-movies".to_string(),
            facet: MediaFacet::Movie,
            title_name: "Listed Movie".to_string(),
            year: Some(2031),
            held,
        })
    }

    fn list_sample_event(sequence: i64, payload: DomainEventPayload) -> DomainEvent {
        DomainEvent {
            sequence,
            event_id: format!("evt-list-{sequence}"),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: None,
            facet: None,
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Global,
            payload,
        }
    }

    #[test]
    fn private_user_stream_has_no_notification_during_durable_replay() {
        let mut private = list_sample_event(
            1,
            DomainEventPayload::ListSyncFailed(ListSyncFailedEventData {
                list: scryer_domain::ListEventSubject {
                    subscription_id: "private-subscription".into(),
                    list_name: "Private fixture list".into(),
                    provider: "trakt".into(),
                },
                reason: "provider unavailable".into(),
                failure_class: "provider_unavailable".into(),
            }),
        );
        assert!(build_notification(&private).is_some());
        private.stream = scryer_domain::DomainEventStream::User {
            user_id: "member-owner".into(),
        };
        assert!(build_notification(&private).is_none());
    }

    #[test]
    fn title_moved_maps_to_its_notification_with_paths() {
        let data = title_moved_sample();
        let payload = DomainEventPayload::TitleMoved(data.clone());
        assert_eq!(
            notification_event_type(&payload),
            Some(NotificationEventType::TitleMoved)
        );
        assert_eq!(NotificationEventType::TitleMoved.as_str(), "title_moved");
        assert!(supported_notification_event_types().contains(&NotificationEventType::TitleMoved));

        let built = build_title_moved_notification(&data).payload;
        assert_eq!(built.event_type, NotificationEventType::TitleMoved);
        let title_move = built.title_move.expect("move context");
        assert_eq!(
            title_move.operation_type.as_deref(),
            Some("cross_library_transfer")
        );
        assert_eq!(title_move.mode.as_deref(), Some("move_with_scryer"));
        assert_eq!(title_move.source_library_name.as_deref(), Some("Library A"));
        assert_eq!(
            title_move.destination_library_name.as_deref(),
            Some("Library B")
        );
        assert_eq!(
            title_move.source_path.as_deref(),
            Some("/root-a/Moved Movie (2024)")
        );
        assert_eq!(
            title_move.destination_path.as_deref(),
            Some("/root-b/Moved Movie (2024)")
        );
        let file = built.file.expect("moved files");
        assert_eq!(
            file.primary_path.as_deref(),
            Some("/root-b/Moved Movie (2024)/Moved.Movie.2024.mkv")
        );
        assert_eq!(
            file.media_updates
                .iter()
                .map(|update| (update.path.as_str(), update.update_type))
                .collect::<Vec<_>>(),
            vec![
                (
                    "/root-a/Moved Movie (2024)/Moved.Movie.2024.mkv",
                    NotificationMediaUpdateTypePayload::Deleted
                ),
                (
                    "/root-b/Moved Movie (2024)/Moved.Movie.2024.mkv",
                    NotificationMediaUpdateTypePayload::Created
                ),
            ]
        );
    }

    #[test]
    fn title_deleted_notification_carries_deleted_paths() {
        let data = TitleDeletedEventData {
            title: title_context("Deleted Movie", MediaFacet::Movie),
            deleted_paths: vec![
                "/library/Deleted Movie (2024)/a.mkv".to_string(),
                "/library/Deleted Movie (2024)/b.mkv".to_string(),
            ],
        };
        let built = build_title_deleted_notification(&data).payload;
        let file = built.file.expect("deleted files");
        assert_eq!(
            file.media_updates
                .iter()
                .map(|update| (update.path.clone(), update.update_type))
                .collect::<Vec<_>>(),
            data.deleted_paths
                .iter()
                .map(|path| (path.clone(), NotificationMediaUpdateTypePayload::Deleted))
                .collect::<Vec<_>>()
        );
        assert!(built.summary_message.contains("2 media files"));

        let catalog_only = TitleDeletedEventData {
            deleted_paths: Vec::new(),
            ..data
        };
        let built = build_title_deleted_notification(&catalog_only).payload;
        assert!(built.file.is_none());
        assert_eq!(
            built.summary_message,
            "Deleted 'Deleted Movie' from Scryer."
        );
    }

    #[test]
    fn list_events_build_plain_words_notifications() {
        let events = notification_sample_events();
        let built = events[17..23]
            .iter()
            .map(|event| build_notification(event).expect("list event builds"))
            .map(|built| {
                (
                    built.payload.event_type,
                    built.payload.summary_message.clone(),
                )
            })
            .collect::<Vec<_>>();

        assert_eq!(
            built,
            vec![
                (
                    NotificationEventType::ListTitleAdded,
                    "The list 'Fixture Picks' added 'Listed Movie'.".to_string()
                ),
                (
                    NotificationEventType::ListRequestSubmitted,
                    "The list 'Fixture Picks' requested 'Listed Movie'.".to_string()
                ),
                (
                    NotificationEventType::ListItemHeld,
                    "The list 'Fixture Picks' requested 'Listed Movie'; the request waits for review."
                        .to_string()
                ),
                (
                    NotificationEventType::ListTitleLeft,
                    "'Listed Movie' left the list 'Fixture Picks'; it is no longer monitored."
                        .to_string()
                ),
                (
                    NotificationEventType::ListSyncFailed,
                    "The list 'Fixture Picks' could not sync: The list no longer exists or is private."
                        .to_string()
                ),
                (
                    NotificationEventType::ListUnfollowed,
                    "Stopped following the list 'Fixture Picks'. Titles it added stay in the library."
                        .to_string()
                ),
            ]
        );
        assert_eq!(
            notification_severity(NotificationEventType::ListSyncFailed),
            NotificationSeverityPayload::Warning
        );
        assert_eq!(notification_scope_facet(&events[18]), Some("movie"));
    }

    #[test]
    fn media_request_scope_context_uses_payload_when_event_envelope_is_global() {
        let events = notification_sample_events();
        let media_request_events = &events[12..16];

        assert_eq!(
            notification_scope_facet(&media_request_events[0]),
            Some("series")
        );
        assert_eq!(
            notification_scope_facet(&media_request_events[1]),
            Some("series")
        );
        assert_eq!(
            notification_scope_facet(&media_request_events[2]),
            Some("movie")
        );
        assert_eq!(
            notification_scope_facet(&media_request_events[3]),
            Some("anime")
        );
        assert_eq!(
            notification_scope_title_id(&media_request_events[1]),
            Some("title-requested-show")
        );
    }

    #[test]
    fn notification_external_ids_exclude_smg_source() {
        let mut payload = NotificationExternalIdsPayload::default();
        push_external_id(
            &mut payload,
            &ExternalId::new("smg".to_string(), "101".to_string()),
        );
        push_external_id(
            &mut payload,
            &ExternalId::new("tmdb".to_string(), "603".to_string()),
        );

        assert!(!payload.by_source.contains_key("smg"));
        assert_eq!(payload.tmdb_id.as_deref(), Some("603"));
    }

    /// `by_source` keeps the ambiguous pair on purpose: it is the shape plugins already receive, so it
    /// is not worth breaking. `by_source_key` is the form that survives the ambiguity the domain
    /// documents for `ExternalId`.
    #[test]
    fn external_id_keys_carry_the_entity_kind() {
        let mut payload = NotificationExternalIdsPayload::default();
        push_external_id(
            &mut payload,
            &ExternalId::with_kind("tvdb", "series", "307111"),
        );
        push_external_id(
            &mut payload,
            &ExternalId::with_kind("tvdb", "movie", "7373"),
        );

        assert_eq!(
            payload.by_source.get("tvdb"),
            Some(&vec!["307111".to_string(), "7373".to_string()])
        );
        assert_eq!(
            payload.by_source_key.get("tvdb"),
            Some(&vec![
                "tvdb:series:307111".to_string(),
                "tvdb:movie:7373".to_string()
            ])
        );
        assert_eq!(payload.tvdb_id.as_deref(), Some("307111"));
    }

    /// Ids written before the kind field existed must still produce a usable key.
    #[test]
    fn an_external_id_without_a_kind_still_gets_a_key() {
        let mut payload = NotificationExternalIdsPayload::default();
        push_external_id(&mut payload, &ExternalId::new("imdb", "tt0111161"));

        assert_eq!(
            payload.by_source_key.get("imdb"),
            Some(&vec!["imdb:tt0111161".to_string()])
        );
    }

    fn sample_event(event_id: &str) -> DomainEvent {
        notification_sample_events()
            .into_iter()
            .find(|event| event.event_id == event_id)
            .expect("sample event should exist")
    }

    #[test]
    fn import_completed_upgrade_reports_replaced_file_and_new_primary_path() {
        let mut event = sample_event("evt-import-completed");
        let DomainEventPayload::ImportCompleted(data) = &mut event.payload else {
            panic!("sample should be an import completed event");
        };
        data.upgrade = true;
        data.media_updates = vec![
            MediaPathUpdate {
                path: "/library/Imported Show/S01E01 - 720p.mkv".to_string(),
                update_type: MediaUpdateType::Deleted,
            },
            MediaPathUpdate {
                path: "/library/Imported Show/S01E01 - 1080p.mkv".to_string(),
                update_type: MediaUpdateType::Created,
            },
        ];

        let payload = build_notification(&event)
            .expect("import completed should build a notification")
            .payload;
        let import = payload.import.expect("import payload");
        assert!(import.upgrade);
        assert_eq!(
            import.deleted_paths,
            vec!["/library/Imported Show/S01E01 - 720p.mkv".to_string()]
        );
        assert!(import.replaced_paths.is_empty());
        assert_eq!(
            payload.file.expect("file payload").primary_path.as_deref(),
            Some("/library/Imported Show/S01E01 - 1080p.mkv")
        );
    }

    #[test]
    fn import_completed_in_place_upgrade_reports_replaced_path() {
        let mut event = sample_event("evt-import-completed");
        let DomainEventPayload::ImportCompleted(data) = &mut event.payload else {
            panic!("sample should be an import completed event");
        };
        data.upgrade = true;
        data.media_updates = vec![MediaPathUpdate {
            path: "/library/Imported Show/S01E01.mkv".to_string(),
            update_type: MediaUpdateType::Modified,
        }];

        let payload = build_notification(&event)
            .expect("import completed should build a notification")
            .payload;
        let import = payload.import.expect("import payload");
        assert!(import.upgrade);
        assert!(import.deleted_paths.is_empty());
        assert_eq!(
            import.replaced_paths,
            vec!["/library/Imported Show/S01E01.mkv".to_string()]
        );
    }

    #[test]
    fn plain_import_completed_is_not_an_upgrade() {
        let payload = build_notification(&sample_event("evt-import-completed"))
            .expect("import completed should build a notification")
            .payload;
        let import = payload.import.expect("import payload");
        assert!(!import.upgrade);
        assert!(import.deleted_paths.is_empty());
        assert!(import.replaced_paths.is_empty());
    }

    #[test]
    fn media_file_upgraded_uses_new_file_as_primary_path_and_carries_episodes() {
        let mut event = sample_event("evt-media-upgraded");
        let DomainEventPayload::MediaFileUpgraded(data) = &mut event.payload else {
            panic!("sample should be a media file upgraded event");
        };
        data.media_updates = vec![
            MediaPathUpdate {
                path: "/library/Upgraded Show/S01E02 - 720p.mkv".to_string(),
                update_type: MediaUpdateType::Deleted,
            },
            MediaPathUpdate {
                path: "/library/Upgraded Show/S01E02 - 1080p.mkv".to_string(),
                update_type: MediaUpdateType::Created,
            },
        ];
        data.episode_ids = vec!["episode-2".to_string()];

        let payload = build_notification(&event)
            .expect("upgrade should build a notification")
            .payload;
        let file = payload.file.expect("file payload");
        assert_eq!(
            file.primary_path.as_deref(),
            Some("/library/Upgraded Show/S01E02 - 1080p.mkv")
        );
        assert_eq!(file.media_updates.len(), 2);
        assert_eq!(
            payload.episode.expect("episode payload").episode_ids,
            vec!["episode-2".to_string()]
        );
    }

    #[test]
    fn media_file_upgraded_carries_the_import_identity_of_its_import() {
        let mut event = sample_event("evt-media-upgraded");
        let DomainEventPayload::MediaFileUpgraded(data) = &mut event.payload else {
            panic!("sample should be a media file upgraded event");
        };
        data.import_id = Some("import-upgrade-1".to_string());
        data.source_ref = Some("client-item-1".to_string());

        let payload = build_notification(&event)
            .expect("upgrade should build a notification")
            .payload;
        let import = payload.import.expect("import payload");
        assert_eq!(import.import_id.as_deref(), Some("import-upgrade-1"));
        assert_eq!(import.source_ref.as_deref(), Some("client-item-1"));
        assert!(import.upgrade);
    }

    #[test]
    fn media_file_upgraded_recorded_without_import_identity_keeps_its_payload_shape() {
        let stored = serde_json::json!({
            "title": serde_json::to_value(title_context("Upgraded Movie", MediaFacet::Movie))
                .expect("title snapshot"),
            "media_updates": [],
            "previous_file_id": "file-old",
            "current_file_id": "file-new",
            "old_score": 10,
            "new_score": 15,
        });
        let data: MediaFileUpgradedEventData =
            serde_json::from_value(stored).expect("older upgrade event should deserialize");
        assert_eq!(data.import_id, None);
        assert_eq!(data.source_ref, None);

        let mut event = sample_event("evt-media-upgraded");
        event.payload = DomainEventPayload::MediaFileUpgraded(data);
        let payload = build_notification(&event)
            .expect("upgrade should build a notification")
            .payload;
        assert!(payload.import.is_none());
    }

    #[test]
    fn delete_only_file_payload_keeps_first_path_as_primary() {
        let file = file_payload(&[
            MediaPathUpdate {
                path: "/library/Deleted Movie/first.mkv".to_string(),
                update_type: MediaUpdateType::Deleted,
            },
            MediaPathUpdate {
                path: "/library/Deleted Movie/second.mkv".to_string(),
                update_type: MediaUpdateType::Deleted,
            },
        ])
        .expect("file payload");
        assert_eq!(
            file.primary_path.as_deref(),
            Some("/library/Deleted Movie/first.mkv")
        );
    }

    #[tokio::test]
    async fn dispatch_pending_events_replays_only_notification_events() {
        let (app, _) = bootstrap();
        let operational = new_global_domain_event(
            None,
            DomainEventPayload::LibraryScanProgressed(LibraryScanProgressedEventData {
                session_id: "scan-1".to_string(),
                status: scryer_domain::LibraryScanStatus::Running,
                found_titles: 1,
                title_match_completed: 0,
                title_match_total_known: false,
                titles_completed: 1,
                titles_total: Some(10),
                files_completed: 1,
                files_total: Some(10),
                warning_message: None,
            }),
        );
        let notification = new_global_domain_event(
            None,
            DomainEventPayload::TitleAdded(TitleAddedEventData {
                title: title_context("Replay Fixture", MediaFacet::Movie),
            }),
        );

        app.append_domain_events(vec![operational, notification])
            .await
            .expect("events should append");

        let last_sequence = dispatch_pending_events(&app, 0)
            .await
            .expect("dispatch should replay");

        assert_eq!(last_sequence, 2);
        let offset = app
            .services
            .events
            .domain_events
            .get_subscriber_offset(NOTIFICATION_SUBSCRIBER)
            .await
            .expect("offset should load");
        assert_eq!(offset, 2);
    }

    #[test]
    fn space_notification_sizes_read_in_binary_units() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2.0 MiB");
        assert_eq!(format_bytes(3_650_722_202), "3.4 GiB");
    }

    #[test]
    fn space_notification_counts_its_waiting_imports_in_words() {
        let event = |count: usize| scryer_domain::import_space::SpaceIncidentEvent {
            incident_id: "fixture".into(),
            measurement: scryer_domain::import_space::SpaceMeasurement {
                destination_key: "device:fixture".into(),
                destination: "/library".into(),
                available_bytes: 1536,
                required_bytes: 3_650_722_202,
            },
            affected_import_count: count,
            recovered: false,
        };
        let message = |count| {
            build_import_space_notification(&event(count))
                .payload
                .health
                .and_then(|health| health.message)
                .expect("health message")
        };
        assert_eq!(
            message(1),
            "/library: 1.5 KiB available, 3.4 GiB required. 1 import waiting for disk space. Open Imports to inspect affected downloads."
        );
        assert!(message(4).contains("4 imports waiting"));
    }

    #[test]
    fn notification_filter_list_matches_buildable_payloads() {
        let mut supported_events = notification_sample_events();
        supported_events.push(DomainEvent {
            sequence: 9,
            event_id: "evt-media-restored".to_string(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: Some("title-1".to_string()),
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Global,
            payload: DomainEventPayload::MediaFileRestored(MediaFileRestoredEventData {
                title: title_context("Restored Movie", MediaFacet::Movie),
                media_updates: vec![MediaPathUpdate {
                    path: "/library/Restored Movie/Restored Movie.mkv".to_string(),
                    update_type: MediaUpdateType::Created,
                }],
                file_id: Some("file-restored".to_string()),
                original_path: Some("/library/Restored Movie/Restored Movie.mkv".to_string()),
                recycle_entry_id: Some("entry-1".to_string()),
                episode_ids: Vec::new(),
            }),
        });
        for recovered in [false, true] {
            let mut event = supported_events[0].clone();
            let data = scryer_domain::import_space::SpaceIncidentEvent {
                incident_id: "fixture".into(),
                measurement: scryer_domain::import_space::SpaceMeasurement {
                    destination_key: "device:fixture".into(),
                    destination: "/library".into(),
                    available_bytes: 5,
                    required_bytes: 10,
                },
                affected_import_count: usize::from(!recovered),
                recovered,
            };
            event.payload = if recovered {
                DomainEventPayload::ImportSpaceRestored(data)
            } else {
                DomainEventPayload::ImportSpaceBlocked(data)
            };
            supported_events.push(event);
        }
        let configured_event_types = NOTIFICATION_DOMAIN_EVENT_TYPES
            .iter()
            .map(|event_type| event_type.as_str().to_string())
            .collect::<std::collections::HashSet<_>>();
        let buildable_event_types = supported_events
            .iter()
            .map(|event| {
                let built = build_notification(event)
                    .expect("supported payload should build a notification");
                assert!(
                    notification_event_type(&event.payload) == Some(built.payload.event_type),
                    "notification type helper should mirror notification classification"
                );
                event.payload.event_type().as_str().to_string()
            })
            .collect::<std::collections::HashSet<_>>();

        assert_eq!(buildable_event_types, configured_event_types);

        let unsupported = DomainEvent {
            sequence: 99,
            event_id: "evt-scan".to_string(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: None,
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Global,
            payload: DomainEventPayload::LibraryScanProgressed(LibraryScanProgressedEventData {
                session_id: "scan-unsupported".to_string(),
                status: scryer_domain::LibraryScanStatus::Running,
                found_titles: 1,
                title_match_completed: 0,
                title_match_total_known: false,
                titles_completed: 1,
                titles_total: Some(5),
                files_completed: 1,
                files_total: Some(5),
                warning_message: None,
            }),
        };
        assert!(notification_event_type(&unsupported.payload).is_none());
        assert!(build_notification(&unsupported).is_none());
    }

    #[tokio::test]
    async fn media_request_notifications_include_typed_context() {
        let cases = [
            (
                DomainEventPayload::MediaRequestSubmitted(MediaRequestSubmittedEventData {
                    requested_lease_days: None,
                    rule_notifications: Vec::new(),
                    request_id: "request-submitted".to_string(),
                    library_id: "library-series".to_string(),
                    facet: MediaFacet::Series,
                    title_name: "Requested Show".to_string(),
                    external_ids: media_request_test_external_ids(),
                    poster_url: Some("https://example.invalid/request.jpg".to_string()),
                    year: Some(2025),
                    requested_quality_profile_id: Some("quality-requested".to_string()),
                    requested_quality_profile_name: Some("Requested HD".to_string()),
                    requested_monitor_type: Some("missingAndFutureEpisodes".to_string()),
                }),
                NotificationEventType::MediaRequestSubmitted,
                "pending",
                None,
            ),
            (
                DomainEventPayload::MediaRequestApproved(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-approved".to_string(),
                    library_id: "library-movie".to_string(),
                    facet: MediaFacet::Movie,
                    title_name: "Approved Movie".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: Some("title-approved".to_string()),
                    requested_quality_profile_id: Some("quality-requested".to_string()),
                    requested_quality_profile_name: Some("Requested HD".to_string()),
                    requested_monitor_type: None,
                    approved_quality_profile_id: Some("quality-approved".to_string()),
                    approved_quality_profile_name: Some("Approved HD".to_string()),
                }),
                NotificationEventType::MediaRequestApproved,
                "approved",
                Some("title-approved"),
            ),
            (
                DomainEventPayload::MediaRequestRejected(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-rejected".to_string(),
                    library_id: "library-movie".to_string(),
                    facet: MediaFacet::Movie,
                    title_name: "Rejected Movie".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: None,
                    requested_quality_profile_id: Some("quality-requested".to_string()),
                    requested_quality_profile_name: Some("Requested HD".to_string()),
                    requested_monitor_type: None,
                    approved_quality_profile_id: None,
                    approved_quality_profile_name: None,
                }),
                NotificationEventType::MediaRequestRejected,
                "rejected",
                None,
            ),
            (
                DomainEventPayload::MediaRequestCanceled(MediaRequestResolvedEventData {
                    decided_by_rule_set_ids: Vec::new(),
                    decision_reason_codes: Vec::new(),
                    approved_lease_days: None,
                    policy_tags: Vec::new(),
                    request_id: "request-canceled".to_string(),
                    library_id: "library-anime".to_string(),
                    facet: MediaFacet::Anime,
                    title_name: "Canceled Anime".to_string(),
                    external_ids: media_request_test_external_ids(),
                    created_title_id: None,
                    requested_quality_profile_id: Some("quality-requested".to_string()),
                    requested_quality_profile_name: Some("Requested HD".to_string()),
                    requested_monitor_type: Some("futureEpisodes".to_string()),
                    approved_quality_profile_id: None,
                    approved_quality_profile_name: None,
                }),
                NotificationEventType::MediaRequestCanceled,
                "canceled",
                None,
            ),
        ];

        for (payload, expected_event_type, expected_status, expected_created_title_id) in cases {
            let event = DomainEvent {
                sequence: 100,
                event_id: format!("evt-{}", expected_event_type.as_str()),
                occurred_at: Utc::now(),
                actor_kind: DomainEventActorKind::User,
                actor_user_id: Some("actor-1".to_string()),
                actor_display_name: "actor-1".to_string(),
                title_id: None,
                facet: None,
                correlation_id: None,
                causation_id: None,
                schema_version: 1,
                stream: scryer_domain::DomainEventStream::Global,
                payload,
            };

            let built =
                build_notification(&event).expect("media request notification should build");
            let (app, _) = bootstrap();
            let enriched = enrich_notification(&app, &event, built).await;
            assert_eq!(enriched.payload.event_type, expected_event_type);
            assert_eq!(
                enriched
                    .payload
                    .actor
                    .as_ref()
                    .and_then(|actor| actor.user_id.as_deref()),
                Some("actor-1")
            );
            let title = enriched.payload.title.as_ref().expect("title context");
            assert_eq!(title.external_ids.imdb_id.as_deref(), Some("tt7654321"));
            let request = enriched
                .payload
                .media_request
                .as_ref()
                .expect("media request context");
            assert_eq!(request.status.as_deref(), Some(expected_status));
            assert_eq!(
                request.requested_quality_profile_name.as_deref(),
                Some("Requested HD")
            );
            assert_eq!(
                request.created_title_id.as_deref(),
                expected_created_title_id
            );
        }
    }

    #[test]
    fn grab_notification_redacts_a_stored_indexer_key_and_carries_release_facts() {
        let mut event = sample_event("evt-release-grabbed");
        let DomainEventPayload::ReleaseGrabbed(data) = &mut event.payload else {
            panic!("sample should be a release grabbed event");
        };
        // An event persisted before redaction existed still holds the key.
        data.source_hint = Some(
            "https://indexer.invalid/api?t=get&id=harbor-lights&apikey=stored-indexer-key"
                .to_string(),
        );
        data.release_facts = Some(scryer_domain::GrabbedReleaseFacts {
            scoring: None,
            quality: Some("1080p".to_string()),
            release_group: Some("NOGRP".to_string()),
            audio_languages: vec!["eng".to_string(), "jpn".to_string()],
            dual_audio: Some(true),
            size_bytes: Some(2_147_483_648),
            protocol: Some("usenet".to_string()),
            indexer: Some("Synthetic Indexer".to_string()),
            download_client_name: Some("Synthetic Client".to_string()),
        });

        let payload = build_notification(&event)
            .expect("grab should build a notification")
            .payload;
        let release = payload.release.expect("release payload");
        assert_eq!(
            release.source_hint.as_deref(),
            Some("https://indexer.invalid/api?t=get&id=harbor-lights&apikey=[redacted]")
        );
        assert_eq!(release.quality.as_deref(), Some("1080p"));
        assert_eq!(release.release_group.as_deref(), Some("NOGRP"));
        assert_eq!(
            release.languages,
            vec!["eng".to_string(), "jpn".to_string()]
        );
        assert_eq!(release.protocol.as_deref(), Some("usenet"));
        assert_eq!(release.indexer.as_deref(), Some("Synthetic Indexer"));
        let download = payload.download.expect("download payload");
        assert_eq!(download.client_name.as_deref(), Some("Synthetic Client"));
        assert_eq!(download.size_bytes, Some(2_147_483_648));
        assert_eq!(download.download_id.as_deref(), Some("grab-1"));
    }

    #[test]
    fn grab_notification_without_release_facts_leaves_them_absent() {
        let mut event = sample_event("evt-release-grabbed");
        let DomainEventPayload::ReleaseGrabbed(data) = &mut event.payload else {
            panic!("sample should be a release grabbed event");
        };
        data.source_provider = None;
        data.release_facts = None;

        let payload = build_notification(&event)
            .expect("grab should build a notification")
            .payload;
        let release = payload.release.expect("release payload");
        assert_eq!(
            release.source_title.as_deref(),
            Some("Example.Show.S01E01.1080p")
        );
        assert_eq!(release.source_hint.as_deref(), Some("rss"));
        assert_eq!(release.quality, None);
        assert_eq!(release.release_group, None);
        assert_eq!(release.protocol, None);
        assert_eq!(release.indexer, None);
        assert!(release.languages.is_empty());
        let download = payload.download.expect("download payload");
        assert_eq!(download.client_name, None);
        assert_eq!(download.size_bytes, None);
    }

    #[test]
    fn download_failed_notification_redacts_the_indexer_key() {
        let mut event = sample_event("evt-download-failed");
        let DomainEventPayload::DownloadFailed(data) = &mut event.payload else {
            panic!("sample should be a download failed event");
        };
        data.source_hint =
            Some("https://tracker.invalid/dl/9.torrent?passkey=stored-passkey".to_string());

        let payload = build_notification(&event)
            .expect("download failed should build a notification")
            .payload;
        assert_eq!(
            payload
                .release
                .expect("release payload")
                .source_hint
                .as_deref(),
            Some("https://tracker.invalid/dl/9.torrent?passkey=[redacted]")
        );
    }

    #[test]
    fn grab_event_without_release_facts_serialises_without_them_and_legacy_rows_decode() {
        let event = sample_event("evt-release-grabbed");
        let DomainEventPayload::ReleaseGrabbed(mut data) = event.payload else {
            panic!("sample should be a release grabbed event");
        };
        data.release_facts = None;

        let json = serde_json::to_value(&data).expect("grab event serialises");
        assert!(json.get("release_facts").is_none());
        let decoded: ReleaseGrabbedEventData =
            serde_json::from_value(json).expect("a row without release facts decodes");
        assert_eq!(decoded.release_facts, None);

        data.release_facts = Some(scryer_domain::GrabbedReleaseFacts {
            quality: Some("720p".to_string()),
            ..Default::default()
        });
        let json = serde_json::to_value(&data).expect("grab event serialises");
        assert_eq!(
            json["release_facts"],
            serde_json::json!({ "quality": "720p" }),
            "unknown facts are left out rather than written as null"
        );
    }

    #[test]
    fn a_submitted_request_message_carries_each_rule_notification() {
        let mut data = MediaRequestSubmittedEventData {
            request_id: "request-1".to_string(),
            library_id: "library-movie".to_string(),
            facet: MediaFacet::Movie,
            title_name: "Fixture Film".to_string(),
            external_ids: media_request_test_external_ids(),
            poster_url: None,
            year: None,
            requested_quality_profile_id: None,
            requested_quality_profile_name: None,
            requested_monitor_type: None,
            requested_lease_days: None,
            rule_notifications: Vec::new(),
        };
        let plain = build_media_request_submitted_notification(&data).payload;
        assert_eq!(
            plain.summary_message,
            "Submitted media request for 'Fixture Film'."
        );
        assert!(
            serde_json::to_value(&data).expect("event serialises")["rule_notifications"].is_null(),
            "an event without notifications keeps its old shape"
        );

        data.rule_notifications = vec![
            scryer_domain::RequestRuleNotification {
                rule_set_id: "rule-a".to_string(),
                rule_set_name: "Kids".to_string(),
                text: "Check the rating".to_string(),
            },
            scryer_domain::RequestRuleNotification {
                rule_set_id: "rule-b".to_string(),
                rule_set_name: "Big files".to_string(),
                text: "Short lease set".to_string(),
            },
        ];
        let noted = build_media_request_submitted_notification(&data).payload;
        assert_eq!(
            noted.summary_message,
            "Submitted media request for 'Fixture Film'.\nKids: Check the rating\nBig files: Short lease set"
        );
    }

    #[test]
    fn subtitle_downloaded_notification_asks_media_servers_to_refresh_the_subtitle() {
        let built = build_subtitle_downloaded_notification(&SubtitleDownloadedEventData {
            title: title_context("Fixture Show", MediaFacet::Series),
            subtitle_path: Some("/library/Fixture Show/S01E01.eng.srt".to_string()),
            language: Some("eng".to_string()),
            provider: Some("fixture-provider".to_string()),
            media_file_id: None,
            episode_ids: Vec::new(),
            sync_applied: None,
            sync_offset_ms: None,
        });
        let file = built.payload.file.expect("file payload");
        assert_eq!(
            file.primary_path.as_deref(),
            Some("/library/Fixture Show/S01E01.eng.srt")
        );
        assert_eq!(file.media_updates.len(), 1);
        assert_eq!(
            file.media_updates[0].path,
            "/library/Fixture Show/S01E01.eng.srt"
        );
        assert!(matches!(
            file.media_updates[0].update_type,
            NotificationMediaUpdateTypePayload::Created
        ));
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod file_delete_subscription_tests {
    use super::*;
    use crate::AppResult;
    use crate::lib_tests::bootstrap;
    use crate::ports::{NotificationClient, NotificationPluginProvider};
    use async_trait::async_trait;
    use chrono::Utc;
    use scryer_domain::{
        ChannelType, DomainEventActorKind, MediaFacet, NotificationChannelConfig,
        NotificationSubscription,
    };
    use std::sync::{Arc, Mutex};

    const FIXTURE_CHANNEL_TYPE: &str = "fixturenotify";

    #[derive(Default)]
    struct RecordingNotificationClient {
        sent: Arc<Mutex<Vec<NotificationEventType>>>,
        fail: Arc<std::sync::atomic::AtomicBool>,
    }

    #[async_trait]
    impl NotificationClient for RecordingNotificationClient {
        async fn send_notification(&self, payload: &NotificationPayload) -> AppResult<()> {
            if self.fail.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(crate::AppError::Repository(
                    "injected notification failure".into(),
                ));
            }
            self.sent.lock().expect("sent log").push(payload.event_type);
            Ok(())
        }
    }

    #[derive(Default)]
    struct RecordingNotificationProvider {
        sent: Arc<Mutex<Vec<NotificationEventType>>>,
        fail: Arc<std::sync::atomic::AtomicBool>,
    }

    impl RecordingNotificationProvider {
        fn sent(&self) -> Vec<NotificationEventType> {
            self.sent.lock().expect("sent log").clone()
        }
    }

    impl NotificationPluginProvider for RecordingNotificationProvider {
        fn client_for_channel(
            &self,
            config: &NotificationChannelConfig,
        ) -> Option<Arc<dyn NotificationClient>> {
            (config.channel_type.as_str() == FIXTURE_CHANNEL_TYPE).then(|| {
                Arc::new(RecordingNotificationClient {
                    sent: Arc::clone(&self.sent),
                    fail: Arc::clone(&self.fail),
                }) as Arc<dyn NotificationClient>
            })
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec![FIXTURE_CHANNEL_TYPE.to_string()]
        }

        fn config_fields_for_provider(&self, _: &str) -> Vec<scryer_domain::ConfigFieldDef> {
            Vec::new()
        }

        fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String> {
            (provider_type == FIXTURE_CHANNEL_TYPE).then(|| "Fixture Notifier".to_string())
        }
    }

    #[derive(Default)]
    struct InMemoryNotificationStore {
        channels: Mutex<Vec<NotificationChannelConfig>>,
        subscriptions: Mutex<Vec<NotificationSubscription>>,
    }

    impl InMemoryNotificationStore {
        fn seed_channel(&self, id: &str) -> NotificationChannelConfig {
            let channel = NotificationChannelConfig {
                id: id.to_string(),
                name: format!("Channel {id}"),
                channel_type: ChannelType::parse(FIXTURE_CHANNEL_TYPE).expect("channel type"),
                config_json: "{}".to_string(),
                media_server_connection_id: None,
                is_enabled: true,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            };
            self.channels
                .lock()
                .expect("channels")
                .push(channel.clone());
            channel
        }

        fn seed_subscription(&self, id: &str, channel_id: &str, event_type: NotificationEventType) {
            self.subscriptions
                .lock()
                .expect("subscriptions")
                .push(NotificationSubscription {
                    id: id.to_string(),
                    channel_id: Some(channel_id.to_string()),
                    target_kind: NotificationTargetKind::PluginChannel,
                    target_id: channel_id.to_string(),
                    event_type,
                    scope: "global".to_string(),
                    scope_id: None,
                    is_enabled: true,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                });
        }
    }

    #[async_trait]
    impl crate::NotificationChannelRepository for InMemoryNotificationStore {
        async fn list_channels(&self) -> AppResult<Vec<NotificationChannelConfig>> {
            Ok(self.channels.lock().expect("channels").clone())
        }

        async fn get_channel(&self, id: &str) -> AppResult<Option<NotificationChannelConfig>> {
            Ok(self
                .channels
                .lock()
                .expect("channels")
                .iter()
                .find(|channel| channel.id == id)
                .cloned())
        }

        async fn create_channel(
            &self,
            config: NotificationChannelConfig,
        ) -> AppResult<NotificationChannelConfig> {
            self.channels.lock().expect("channels").push(config.clone());
            Ok(config)
        }

        async fn update_channel(
            &self,
            config: NotificationChannelConfig,
        ) -> AppResult<NotificationChannelConfig> {
            Ok(config)
        }

        async fn delete_channel(&self, _: &str) -> AppResult<()> {
            Ok(())
        }
    }

    #[async_trait]
    impl crate::NotificationSubscriptionRepository for InMemoryNotificationStore {
        async fn list_subscriptions(&self) -> AppResult<Vec<NotificationSubscription>> {
            Ok(self.subscriptions.lock().expect("subscriptions").clone())
        }

        async fn list_subscriptions_for_channel(
            &self,
            channel_id: &str,
        ) -> AppResult<Vec<NotificationSubscription>> {
            Ok(self
                .subscriptions
                .lock()
                .expect("subscriptions")
                .iter()
                .filter(|sub| sub.channel_id.as_deref() == Some(channel_id))
                .cloned()
                .collect())
        }

        async fn list_subscriptions_for_target(
            &self,
            target_kind: NotificationTargetKind,
            target_id: &str,
        ) -> AppResult<Vec<NotificationSubscription>> {
            Ok(self
                .subscriptions
                .lock()
                .expect("subscriptions")
                .iter()
                .filter(|sub| sub.target_kind == target_kind && sub.target_id == target_id)
                .cloned()
                .collect())
        }

        async fn list_subscriptions_for_event(
            &self,
            event_type: NotificationEventType,
        ) -> AppResult<Vec<NotificationSubscription>> {
            Ok(self
                .subscriptions
                .lock()
                .expect("subscriptions")
                .iter()
                .filter(|sub| sub.event_type == event_type)
                .cloned()
                .collect())
        }

        async fn create_subscription(
            &self,
            sub: NotificationSubscription,
        ) -> AppResult<NotificationSubscription> {
            self.subscriptions
                .lock()
                .expect("subscriptions")
                .push(sub.clone());
            Ok(sub)
        }

        async fn update_subscription(
            &self,
            sub: NotificationSubscription,
        ) -> AppResult<NotificationSubscription> {
            Ok(sub)
        }

        async fn delete_subscription(&self, _: &str) -> AppResult<()> {
            Ok(())
        }
    }

    fn media_file_deleted_event(event_id: &str, reason: MediaFileDeletedReason) -> DomainEvent {
        DomainEvent {
            sequence: 1,
            event_id: event_id.to_string(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".to_string(),
            title_id: Some("title-fixture".to_string()),
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Global,
            payload: DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                title: TitleContextSnapshot {
                    title_name: "Harbor Lantern".to_string(),
                    facet: MediaFacet::Movie,
                    external_ids: DomainExternalIds::default(),
                    poster_url: None,
                    year: Some(2024),
                },
                media_updates: vec![MediaPathUpdate {
                    path: "/library/Harbor Lantern (2024)/harbor-lantern.mkv".to_string(),
                    update_type: MediaUpdateType::Deleted,
                }],
                file_id: Some("file-fixture".to_string()),
                reason,
                episode_ids: Vec::new(),
                profile_slot: scryer_domain::ProfileSlot::main(),
            }),
        }
    }

    fn space_blocked_event(incident_id: &str) -> scryer_domain::NewDomainEvent {
        crate::domain_events::new_global_domain_event(
            None,
            DomainEventPayload::ImportSpaceBlocked(
                scryer_domain::import_space::SpaceIncidentEvent {
                    incident_id: incident_id.into(),
                    measurement: scryer_domain::import_space::SpaceMeasurement {
                        destination_key: format!("device:{incident_id}"),
                        destination: "/library".into(),
                        available_bytes: 5,
                        required_bytes: 10,
                    },
                    affected_import_count: 1,
                    recovered: false,
                },
            ),
        )
    }

    async fn space_offset(app: &AppUseCase) -> i64 {
        app.services
            .events
            .domain_events
            .get_subscriber_offset("import_space_notifications")
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_permanently_failing_space_notification_is_abandoned_after_its_ceiling() {
        let store = Arc::new(InMemoryNotificationStore::default());
        let channel = store.seed_channel("space-channel");
        store.seed_subscription("blocked", &channel.id, NotificationEventType::HealthIssue);
        let provider = Arc::new(RecordingNotificationProvider::default());
        let (app, _) = bootstrap();
        let app = app.with_test_overrides(|services| {
            services
                .with_notification_store(store.clone())
                .with_notification_provider(provider.clone())
        });
        let stuck = app
            .append_domain_event(space_blocked_event("incident-stuck"))
            .await
            .unwrap();
        let next = app
            .append_domain_event(space_blocked_event("incident-next"))
            .await
            .unwrap();
        provider
            .fail
            .store(true, std::sync::atomic::Ordering::SeqCst);

        for tick in 1..SPACE_NOTIFICATION_MAX_ATTEMPTS {
            assert!(
                dispatch_pending_space_events(&app).await.is_err(),
                "tick {tick} retries"
            );
            assert_eq!(space_offset(&app).await, 0, "tick {tick} holds the offset");
        }
        // The ceiling tick abandons the stuck event and moves on; the next
        // event gets its own attempts.
        assert!(dispatch_pending_space_events(&app).await.is_err());
        assert_eq!(space_offset(&app).await, stuck.sequence);

        provider
            .fail
            .store(false, std::sync::atomic::Ordering::SeqCst);
        dispatch_pending_space_events(&app).await.unwrap();
        assert_eq!(space_offset(&app).await, next.sequence);
        assert_eq!(
            provider.sent(),
            vec![NotificationEventType::HealthIssue],
            "only the event after the abandoned one is delivered"
        );
    }

    #[tokio::test]
    async fn a_failing_space_notification_older_than_a_day_is_abandoned_at_once() {
        let store = Arc::new(InMemoryNotificationStore::default());
        let channel = store.seed_channel("space-channel");
        store.seed_subscription("blocked", &channel.id, NotificationEventType::HealthIssue);
        let provider = Arc::new(RecordingNotificationProvider::default());
        let (app, _) = bootstrap();
        let app = app.with_test_overrides(|services| {
            services
                .with_notification_store(store.clone())
                .with_notification_provider(provider.clone())
        });
        let mut aged = space_blocked_event("incident-aged");
        aged.occurred_at =
            Utc::now() - chrono::Duration::hours(SPACE_NOTIFICATION_MAX_AGE_HOURS + 1);
        let aged = app.append_domain_event(aged).await.unwrap();
        provider
            .fail
            .store(true, std::sync::atomic::Ordering::SeqCst);

        dispatch_pending_space_events(&app).await.unwrap();
        assert_eq!(space_offset(&app).await, aged.sequence);
    }

    #[tokio::test]
    async fn import_space_notifications_respect_subscriptions_and_deduplicate_delivery() {
        use scryer_domain::import_space::{SpaceIncidentEvent, SpaceMeasurement};
        let store = Arc::new(InMemoryNotificationStore::default());
        let channel = store.seed_channel("space-channel");
        store.seed_subscription("blocked", &channel.id, NotificationEventType::HealthIssue);
        store.seed_subscription("duplicate", &channel.id, NotificationEventType::HealthIssue);
        let provider = Arc::new(RecordingNotificationProvider::default());
        let (app, _) = bootstrap();
        let app =
            app.with_test_overrides(|services| services.with_notification_store(store.clone()));
        let data = SpaceIncidentEvent {
            incident_id: "incident-fixture".into(),
            measurement: SpaceMeasurement {
                destination_key: "device:fixture".into(),
                destination: "/library".into(),
                available_bytes: 5,
                required_bytes: 10,
            },
            affected_import_count: 4,
            recovered: false,
        };
        let event = app
            .append_domain_event(crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::ImportSpaceBlocked(data.clone()),
            ))
            .await
            .unwrap();
        assert!(app.services.notifications.notification_provider().is_none());
        assert!(dispatch_pending_space_events(&app).await.is_err());
        assert_eq!(
            app.services
                .events
                .domain_events
                .get_subscriber_offset("import_space_notifications")
                .await
                .unwrap(),
            0
        );
        let unavailable_app = app.clone();
        let app = app
            .with_test_overrides(|services| services.with_notification_provider(provider.clone()));
        provider
            .fail
            .store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(dispatch_pending_space_events(&app).await.is_err());
        assert_eq!(
            app.services
                .events
                .domain_events
                .get_subscriber_offset("import_space_notifications")
                .await
                .unwrap(),
            0
        );
        provider
            .fail
            .store(false, std::sync::atomic::Ordering::SeqCst);
        dispatch_pending_space_events(&app).await.unwrap();
        dispatch_pending_space_events(&app).await.unwrap();
        try_dispatch_event(&app, &event).await.unwrap();
        try_dispatch_event(&app, &event).await.unwrap();
        try_dispatch_event(&unavailable_app, &event).await.unwrap();
        assert_eq!(provider.sent(), vec![NotificationEventType::HealthIssue]);
        let mut restored = data;
        restored.recovered = true;
        restored.affected_import_count = 0;
        let event = app
            .append_domain_event(crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::ImportSpaceRestored(restored),
            ))
            .await
            .unwrap();
        try_dispatch_event(&app, &event).await.unwrap();
        assert_eq!(
            provider.sent(),
            vec![NotificationEventType::HealthIssue],
            "recovery requires its own subscription"
        );
        store.seed_subscription(
            "restored",
            &channel.id,
            NotificationEventType::HealthRestored,
        );
        try_dispatch_event(&app, &event).await.unwrap();
        try_dispatch_event(&app, &event).await.unwrap();
        assert_eq!(
            provider.sent(),
            vec![
                NotificationEventType::HealthIssue,
                NotificationEventType::HealthRestored
            ]
        );
        let payload = build_notification(&event).unwrap().payload;
        assert_eq!(payload.health.unwrap().status.as_deref(), Some("restored"));
    }

    #[tokio::test]
    async fn dispatch_pending_events_saves_the_offset_after_every_event() {
        let store = Arc::new(InMemoryNotificationStore::default());
        let channel = store.seed_channel("channel-fixture");
        store.seed_subscription(
            "sub-fixture",
            &channel.id,
            NotificationEventType::FileDeleted,
        );
        let provider = Arc::new(RecordingNotificationProvider::default());
        let domain_events = Arc::new(crate::lib_tests::MockDomainEventRepo::default());
        let (app, _) = bootstrap();
        let app = app.with_test_overrides(|services| {
            services
                .with_domain_events(domain_events.clone())
                .with_notification_store(store.clone())
                .with_notification_provider(provider.clone())
        });
        let title_added = |name: &str| {
            crate::domain_events::new_global_domain_event(
                None,
                DomainEventPayload::TitleAdded(TitleAddedEventData {
                    title: TitleContextSnapshot {
                        title_name: name.to_string(),
                        facet: MediaFacet::Movie,
                        external_ids: DomainExternalIds::default(),
                        poster_url: None,
                        year: Some(2024),
                    },
                }),
            )
        };
        let deleted = crate::domain_events::new_global_domain_event(
            None,
            media_file_deleted_event("evt-emberfall-deleted", MediaFileDeletedReason::Deleted)
                .payload,
        );
        app.append_domain_events(vec![
            title_added("Emberfall"),
            title_added("Cinderwake"),
            deleted,
            title_added("Ashgrove"),
            title_added("Emberfall II"),
        ])
        .await
        .expect("events should append");

        let last_sequence = dispatch_pending_events(&app, 0)
            .await
            .expect("dispatch should replay");

        assert_eq!(last_sequence, 5);
        assert_eq!(provider.sent(), vec![NotificationEventType::FileDeleted]);
        // Saved after each event, whether or not it reached a target.
        assert_eq!(
            domain_events
                .subscriber_offset_writes
                .lock()
                .expect("offset writes")
                .clone(),
            (1_i64..=5)
                .map(|sequence| (NOTIFICATION_SUBSCRIBER.to_string(), sequence))
                .collect::<Vec<_>>()
        );

        // Nothing new: no offset write at all.
        domain_events
            .subscriber_offset_writes
            .lock()
            .expect("offset writes")
            .clear();
        assert_eq!(dispatch_pending_events(&app, 5).await.unwrap(), 5);
        assert!(
            domain_events
                .subscriber_offset_writes
                .lock()
                .expect("offset writes")
                .is_empty()
        );
    }

    async fn dispatched_event_types(
        subscribed_to: NotificationEventType,
        reason: MediaFileDeletedReason,
    ) -> Vec<NotificationEventType> {
        let store = Arc::new(InMemoryNotificationStore::default());
        let channel = store.seed_channel("channel-fixture");
        store.seed_subscription("sub-fixture", &channel.id, subscribed_to);
        let provider = Arc::new(RecordingNotificationProvider::default());

        let (app, _) = bootstrap();
        let app = app.with_test_overrides(|services| {
            services
                .with_notification_store(Arc::clone(&store))
                .with_notification_provider(provider.clone())
        });

        dispatch_event(&app, &media_file_deleted_event("evt-fixture", reason)).await;
        provider.sent()
    }

    #[tokio::test]
    async fn media_file_paths_survive_a_failed_path_lookup() {
        let media_files = Arc::new(crate::lib_tests::MockMediaFileRepo::default());
        media_files
            .fail_get_media_file_by_path("path lookup unavailable")
            .await;
        let (app, _) = bootstrap();
        let app = app.with_test_overrides(|services| services.with_media_files(media_files));
        let event = media_file_deleted_event("evt-fixture", MediaFileDeletedReason::Deleted);
        let built = build_notification(&event).expect("file deleted builds a notification");

        let media_files =
            resolve_notification_media_files(&app, &event, built.payload.file.as_ref()).await;

        assert_eq!(
            media_files
                .iter()
                .map(|file| file.path.as_str())
                .collect::<Vec<_>>(),
            vec!["/library/Harbor Lantern (2024)/harbor-lantern.mkv"],
            "each deleted path is still reported when the batch lookup fails"
        );
        assert!(media_files[0].id.is_none());
    }

    #[tokio::test]
    async fn file_deleted_subscription_skips_upgrade_cleanup_deletions() {
        assert_eq!(
            dispatched_event_types(
                NotificationEventType::FileDeleted,
                MediaFileDeletedReason::Deleted
            )
            .await,
            vec![NotificationEventType::FileDeleted]
        );

        assert!(
            dispatched_event_types(
                NotificationEventType::FileDeleted,
                MediaFileDeletedReason::UpgradeCleanup
            )
            .await
            .is_empty(),
            "an upgrade cleanup must not reach a plain File Deleted subscriber"
        );
    }

    #[tokio::test]
    async fn file_deleted_for_upgrade_subscription_skips_plain_deletions() {
        assert_eq!(
            dispatched_event_types(
                NotificationEventType::FileDeletedForUpgrade,
                MediaFileDeletedReason::UpgradeCleanup
            )
            .await,
            vec![NotificationEventType::FileDeletedForUpgrade]
        );

        assert!(
            dispatched_event_types(
                NotificationEventType::FileDeletedForUpgrade,
                MediaFileDeletedReason::Deleted
            )
            .await
            .is_empty(),
            "a plain deletion must not reach a File Deleted for Upgrade subscriber"
        );
    }

    /// A file destroyed for good is still a file deletion, so it must reach File Deleted subscribers —
    /// unless it was recycled because an upgrade replaced it, which is what that subscriber did not
    /// ask about.
    #[tokio::test]
    async fn recycle_bin_purge_is_delivered_to_file_deleted_subscribers() {
        assert_eq!(
            dispatched_event_types(
                NotificationEventType::FileDeleted,
                MediaFileDeletedReason::RecycleBinPurged
            )
            .await,
            vec![NotificationEventType::FileDeleted]
        );

        assert!(
            dispatched_event_types(
                NotificationEventType::FileDeletedForUpgrade,
                MediaFileDeletedReason::RecycleBinPurged
            )
            .await
            .is_empty(),
            "a permanent purge is not an upgrade cleanup"
        );

        // A purge that removes the copy an upgrade replaced keeps that origin:
        // someone subscribed to upgrade deletions wants to hear about it, and
        // someone subscribed to plain deletions did not ask.
        assert_eq!(
            dispatched_event_types(
                NotificationEventType::FileDeletedForUpgrade,
                MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade
            )
            .await,
            vec![NotificationEventType::FileDeletedForUpgrade]
        );

        assert!(
            dispatched_event_types(
                NotificationEventType::FileDeleted,
                MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade
            )
            .await
            .is_empty(),
            "an upgrade-origin purge must not reach a plain File Deleted subscriber"
        );
    }

    /// Every deletion reason must classify into a notification. A reason with no dispatch arm is
    /// dropped silently, which is how the recycle bin purge went unannounced.
    #[test]
    fn every_media_file_deleted_reason_builds_a_notification() {
        let cases = [
            (
                MediaFileDeletedReason::Deleted,
                NotificationEventType::FileDeleted,
                "File deleted: Harbor Lantern",
                "Deleted media file from disk: ",
            ),
            (
                MediaFileDeletedReason::MissingOnDisk,
                NotificationEventType::FileDeleted,
                "File deleted: Harbor Lantern",
                "Deleted media file from disk: ",
            ),
            (
                MediaFileDeletedReason::RecycleBinPurged,
                NotificationEventType::FileDeleted,
                "Recycle bin purged: Harbor Lantern",
                "Permanently deleted recycled media file: ",
            ),
            (
                MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade,
                NotificationEventType::FileDeletedForUpgrade,
                "Deleted for upgrade: Harbor Lantern",
                "Permanently deleted the recycled copy an upgrade had replaced: ",
            ),
            (
                MediaFileDeletedReason::UpgradeCleanup,
                NotificationEventType::FileDeletedForUpgrade,
                "Deleted for upgrade: Harbor Lantern",
                "Removed old media file during upgrade: ",
            ),
        ];

        for (reason, expected_event_type, expected_title, expected_message_prefix) in cases {
            let built = build_notification(&media_file_deleted_event("evt-fixture", reason))
                .unwrap_or_else(|| {
                    panic!(
                        "deletion reason '{}' built no notification",
                        reason.as_str()
                    )
                });

            assert_eq!(
                built.payload.event_type,
                expected_event_type,
                "deletion reason '{}' classified as the wrong event type",
                reason.as_str()
            );
            assert_eq!(built.payload.summary_title, expected_title);
            assert!(
                built
                    .payload
                    .summary_message
                    .starts_with(expected_message_prefix),
                "deletion reason '{}' produced '{}'",
                reason.as_str(),
                built.payload.summary_message
            );
        }
    }
}
