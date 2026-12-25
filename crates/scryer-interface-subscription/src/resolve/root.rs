use crate::*;
use async_graphql::{
    Context, ID,
    futures_util::{
        StreamExt,
        stream::{BoxStream, unfold},
    },
};
use scryer_domain::{DomainEvent, DomainEventPayload, DownloadQueueItem};
use scryer_interface_core::ConnectionUserRevocation;
use scryer_interface_core::{actor_from_ctx, app_from_ctx, auth_runtime_from_ctx};
use scryer_interface_media::mappers::{
    from_download_queue_item, from_job_run, from_library_scan_session,
};
use scryer_interface_media::types;
use scryer_interface_media::types::{
    ActiveImportStreamSyncPayload, DownloadActivityFilterValue, DownloadQueueItemPayload,
    DownloadQueueSyncPayload, IntoApplication, JobRunPayload, LibraryScanProgressPayload, Long,
    MediaRequestChangedPayload, ServiceStatusPayload,
};
use std::collections::{HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};

pub(crate) async fn location_transfer_stream(
    ctx: &Context<'_>,
    id: ID,
    offset: Option<i64>,
    title_id: Option<ID>,
) -> BoxStream<'static, types::LocationTransferSnapshotPayload> {
    let Ok(app) = app_from_ctx(ctx) else {
        return empty_box_stream();
    };
    let Ok(actor) = actor_from_ctx(ctx) else {
        return empty_box_stream();
    };
    // Register first. Changes during the initial database read remain pending
    // on the watch receiver; no event/snapshot handoff can lose them.
    let receiver = app.subscribe_location_transfers();
    let stream = unfold(
        (app, actor, id, title_id, receiver, true, false),
        move |(app, actor, id, title_id, mut receiver, initial, terminal)| async move {
            if terminal {
                return None;
            }
            if !initial {
                tokio::select! {
                    result = receiver.changed() => { if result.is_err() { return None; } },
                    _ = tokio::time::sleep(std::time::Duration::from_secs(15)) => {},
                }
            }
            // Authorization and projection are identical to fallback queries.
            let snapshot = match &title_id {
                Some(title) => {
                    app.location_transfer_files_snapshot(
                        &actor,
                        id.as_str(),
                        title.as_str(),
                        offset.unwrap_or(0),
                    )
                    .await
                }
                None => {
                    app.location_transfer_snapshot(&actor, id.as_str(), offset, 50)
                        .await
                }
            };
            match snapshot {
                Ok(Some(snapshot)) => {
                    let terminal = snapshot.operation.state.is_terminal();
                    Some((
                        scryer_interface_media::mappers::from_location_transfer(snapshot),
                        (app, actor, id, title_id, receiver, false, terminal),
                    ))
                }
                _ => None,
            }
        },
    );
    guard_subscription_stream(ctx, Box::pin(stream))
}

pub(crate) fn guard_subscription_stream<T: Send + 'static>(
    ctx: &Context<'_>,
    stream: BoxStream<'static, T>,
) -> BoxStream<'static, T> {
    let auth_runtime = auth_runtime_from_ctx(ctx);
    let expected_epoch = auth_runtime.snapshot().epoch;
    let epoch_rx = auth_runtime.subscribe_epoch();
    // A revocation of this connection's user ends the stream as well.
    let user_revoked: Pin<Box<dyn Future<Output = ()> + Send>> =
        match ctx.data_opt::<ConnectionUserRevocation>() {
            Some(revocation) if revocation.0.is_revoked() => return empty_box_stream(),
            Some(revocation) => Box::pin(revocation.0.clone().until_revoked()),
            None => Box::pin(std::future::pending()),
        };

    Box::pin(unfold(
        (stream, epoch_rx, expected_epoch, user_revoked),
        move |(mut stream, mut epoch_rx, expected_epoch, mut user_revoked)| async move {
            loop {
                tokio::select! {
                    next = stream.next() => {
                        return next.map(|item| {
                            (item, (stream, epoch_rx, expected_epoch, user_revoked))
                        });
                    }
                    changed = epoch_rx.changed() => {
                        match changed {
                            Ok(()) if *epoch_rx.borrow() == expected_epoch => continue,
                            Ok(()) | Err(_) => return None,
                        }
                    }
                    () = &mut user_revoked => return None,
                }
            }
        },
    ))
}

pub(crate) fn media_request_changed_payload(
    event: DomainEvent,
) -> Option<MediaRequestChangedPayload> {
    let event_id = event.event_id;
    let event_type = event.payload.event_type();

    match event.payload {
        DomainEventPayload::MediaRequestSubmitted(data)
        | DomainEventPayload::MediaRequestUpdated(data)
        | DomainEventPayload::MediaRequestReopened(data) => Some(MediaRequestChangedPayload {
            event_id: event_id.into(),
            event_type: crate::types::DomainEventTypeValue::from_domain(event_type),
            request_id: data.request_id.into(),
            library_id: data.library_id.into(),
        }),
        DomainEventPayload::MediaRequestApproved(data)
        | DomainEventPayload::MediaRequestRejected(data)
        | DomainEventPayload::MediaRequestCanceled(data) => Some(MediaRequestChangedPayload {
            event_id: event_id.into(),
            event_type: crate::types::DomainEventTypeValue::from_domain(event_type),
            request_id: data.request_id.into(),
            library_id: data.library_id.into(),
        }),
        _ => None,
    }
}

pub(crate) fn library_scan_state_stream_from_domain_events(
    receiver: tokio::sync::broadcast::Receiver<scryer_application::LibraryScanSession>,
) -> BoxStream<'static, LibraryScanProgressPayload> {
    let stream = unfold(receiver, move |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(session) => {
                    return Some((from_library_scan_session(session), receiver));
                }
                Err(RecvError::Lagged(n)) => {
                    tracing::debug!(
                        "library_scan_state: receiver lagged, skipped {n} projected updates"
                    );
                }
                Err(RecvError::Closed) => return None,
            }
        }
    });

    Box::pin(stream)
}

pub(crate) async fn job_run_state_stream_from_domain_events(
    receiver: tokio::sync::broadcast::Receiver<scryer_application::JobRun>,
    initial_runs: Vec<scryer_application::JobRun>,
) -> BoxStream<'static, JobRunPayload> {
    let stream = unfold(
        (receiver, VecDeque::from(initial_runs)),
        move |(mut receiver, mut pending)| async move {
            loop {
                if let Some(run) = pending.pop_front() {
                    return Some((from_job_run(run), (receiver, pending)));
                }

                match receiver.recv().await {
                    Ok(run) => {
                        pending.push_back(run);
                    }
                    Err(RecvError::Lagged(n)) => {
                        tracing::debug!(
                            "job_run_state: receiver lagged, skipped {n} tracker updates"
                        );
                    }
                    Err(RecvError::Closed) => return None,
                }
            }
        },
    );

    Box::pin(stream)
}

/// Every service as it is now, read again after the stream lagged.

pub(crate) type ServiceResync = std::sync::Arc<
    dyn Fn() -> Pin<Box<dyn Future<Output = Vec<scryer_application::ServiceStatus>> + Send>>
        + Send
        + Sync,
>;

pub(crate) fn service_status_stream(
    receiver: tokio::sync::broadcast::Receiver<scryer_application::ServiceStatus>,
    initial: Vec<scryer_application::ServiceStatus>,
    resync: ServiceResync,
) -> BoxStream<'static, ServiceStatusPayload> {
    let stream = unfold(
        (receiver, VecDeque::from(initial), resync),
        move |(mut receiver, mut pending, resync)| async move {
            loop {
                if let Some(status) = pending.pop_front() {
                    return Some((
                        ServiceStatusPayload::from_application(status),
                        (receiver, pending, resync),
                    ));
                }

                match receiver.recv().await {
                    Ok(status) => pending.push_back(status),
                    Err(RecvError::Lagged(n)) => {
                        // The changes still queued all came before the read
                        // below, so they are dropped and every service is
                        // sent as it is now in their place.
                        tracing::debug!("service_events: receiver lagged, skipped {n} updates");
                        while let Ok(_) | Err(TryRecvError::Lagged(_)) = receiver.try_recv() {}
                        pending.extend(resync().await);
                    }
                    Err(RecvError::Closed) => return None,
                }
            }
        },
    );

    Box::pin(stream)
}

pub(crate) fn download_queue_state_stream_from_snapshots(
    receiver: tokio::sync::broadcast::Receiver<Vec<DownloadQueueItem>>,
    include_all_activity: bool,
    include_history_only: bool,
    include_import_activity: bool,
    title_id: Option<String>,
    activity_filter: DownloadActivityFilterValue,
) -> BoxStream<'static, Vec<DownloadQueueItemPayload>> {
    let stream = unfold(
        (receiver, VecDeque::<Vec<DownloadQueueItemPayload>>::new()),
        move |(mut receiver, mut pending)| {
            let title_id = title_id.clone();
            async move {
                loop {
                    if let Some(snapshot) = pending.pop_front() {
                        return Some((snapshot, (receiver, pending)));
                    }

                    match receiver.recv().await {
                        Ok(snapshot) => {
                            let payload = filter_download_queue_items(
                                snapshot,
                                include_all_activity,
                                include_history_only,
                                include_import_activity,
                                title_id.as_deref(),
                                activity_filter,
                            )
                            .into_iter()
                            .map(from_download_queue_item)
                            .collect::<Vec<_>>();
                            pending.push_back(payload);
                        }
                        Err(RecvError::Lagged(n)) => {
                            tracing::debug!(
                                "download_queue_state: receiver lagged, skipped {n} snapshots"
                            );
                        }
                        Err(RecvError::Closed) => return None,
                    }
                }
            }
        },
    );

    Box::pin(stream)
}

pub(crate) fn download_queue_sync_stream(
    receiver: tokio::sync::watch::Receiver<scryer_application::DownloadQueueSync>,
) -> BoxStream<'static, DownloadQueueSyncPayload> {
    Box::pin(unfold(
        (receiver, true),
        |(mut receiver, first)| async move {
            if !first && receiver.changed().await.is_err() {
                return None;
            }
            let sync = receiver.borrow_and_update().clone();
            Some((
                DownloadQueueSyncPayload {
                    revision: Long::from_u64_saturating(sync.revision),
                    updated_at: sync.updated_at,
                },
                (receiver, false),
            ))
        },
    ))
}

pub(crate) fn active_import_stream_sync_stream(
    receiver: tokio::sync::watch::Receiver<scryer_application::ActiveImportStreamSync>,
) -> BoxStream<'static, ActiveImportStreamSyncPayload> {
    Box::pin(unfold(
        (receiver, true),
        |(mut receiver, first)| async move {
            if !first && receiver.changed().await.is_err() {
                return None;
            }
            let sync = receiver.borrow_and_update().clone();
            Some((
                ActiveImportStreamSyncPayload {
                    revision: Long::from_u64_saturating(sync.revision),
                    updated_at: sync.updated_at,
                },
                (receiver, false),
            ))
        },
    ))
}

pub(crate) fn filter_download_queue_items(
    items: Vec<scryer_domain::DownloadQueueItem>,
    include_all_activity: bool,
    include_history_only: bool,
    include_import_activity: bool,
    title_id: Option<&str>,
    activity_filter: DownloadActivityFilterValue,
) -> Vec<scryer_domain::DownloadQueueItem> {
    dedupe_download_queue_items(items)
        .into_iter()
        .filter(|item| {
            if let Some(title_id) = title_id
                && item.title_id.as_deref() != Some(title_id)
            {
                return false;
            }

            let matches_queue_filter = scryer_application::matches_download_queue_filter(
                item,
                include_history_only,
                include_import_activity,
                activity_filter.into_application(),
            );
            if include_all_activity {
                return matches_queue_filter;
            }

            item.is_scryer_origin && matches_queue_filter
        })
        .collect()
}

pub(crate) fn dedupe_download_queue_items(
    items: Vec<scryer_domain::DownloadQueueItem>,
) -> Vec<scryer_domain::DownloadQueueItem> {
    let mut seen = HashSet::with_capacity(items.len());
    let mut deduped = Vec::with_capacity(items.len());

    for item in items {
        let key = download_queue_item_identity_key(&item);

        if seen.insert(key) {
            deduped.push(item);
        }
    }

    deduped
}

pub(crate) fn download_queue_item_identity_key(item: &scryer_domain::DownloadQueueItem) -> String {
    if item.client_type.is_empty() && item.download_client_item_id.is_empty() {
        return item.id.clone();
    }

    let client_id = item.client_id.trim();
    if client_id.is_empty() {
        format!("{}:{}", item.client_type, item.download_client_item_id)
    } else {
        format!("{}:{}", client_id, item.download_client_item_id)
    }
}
