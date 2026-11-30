use std::collections::BTreeSet;
use std::time::Duration;

use scryer_domain::{DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType};
use tokio_util::sync::CancellationToken;

use crate::AppUseCase;

pub(crate) const POSTER_OVERLAY_SUBSCRIBER: &str = "poster_overlays";
const OVERLAY_EVENT_BATCH_LIMIT: usize = 500;
const OVERLAY_EVENT_RETRY_DELAY: Duration = Duration::from_secs(30);

/// Events after which a title's badges or existence may have changed. Probe
/// data lands with `MediaFileAnalyzed`, not with the import itself. A
/// lifecycle deletion date that moved, appeared or went away, and the local
/// midnight that moves every countdown on, change the countdown badge.
const OVERLAY_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileImported,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileRestored,
    DomainEventType::TitleDeleted,
    DomainEventType::LifecycleDeletionDatesChanged,
];

/// The posters a batch of events asks to be brought up to date.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OverlayEventScope {
    /// Titles named by an event.
    pub(crate) titles: BTreeSet<String>,
    /// Libraries whose every title is checked: a deletion-date change that
    /// named its library but not its titles.
    pub(crate) libraries: BTreeSet<String>,
    /// Every title: a deletion-date change that named no library.
    pub(crate) everything: bool,
}

impl OverlayEventScope {
    pub(crate) fn add(&mut self, event: &DomainEvent) {
        self.add_payload(event.title_id.as_deref(), &event.payload);
    }

    fn add_payload(&mut self, title_id: Option<&str>, payload: &DomainEventPayload) {
        match payload {
            DomainEventPayload::LifecycleDeletionDatesChanged(data) => {
                if !data.title_ids.is_empty() {
                    self.titles.extend(data.title_ids.iter().cloned());
                } else if let Some(library_id) = &data.library_id {
                    self.libraries.insert(library_id.clone());
                } else {
                    self.everything = true;
                }
            }
            _ => {
                if let Some(title_id) = title_id {
                    self.titles.insert(title_id.to_string());
                }
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.titles.is_empty() && self.libraries.is_empty() && !self.everything
    }
}

/// Rebuild posters on import, analysis, upgrade and delete events, and run a
/// slow library-wide reconcile as a safety net (it is also the only way new
/// upstream artwork is noticed, since image refreshes emit no event).
pub async fn start_poster_overlay_worker(app: AppUseCase, token: CancellationToken) {
    let Some(overlays) = app.poster_overlays().cloned() else {
        return;
    };
    let repository = overlays.repository.clone();
    let events = app.services.events.domain_events.clone();
    let mut event_rx = app.runtime.events.domain_event_broadcast.subscribe();

    let settings = repository.get_settings().await.unwrap_or_default();
    if let Err(error) = overlays.refresh_enabled_flag().await {
        tracing::warn!(%error, "failed to read poster overlay libraries");
    }

    // A fresh install starts at the head of the log: the startup reconcile
    // covers everything that happened before.
    let mut last_sequence = match events
        .get_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER)
        .await
    {
        Ok(0) => match events.latest_sequence().await {
            Ok(latest) => {
                let _ = events
                    .set_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER, latest)
                    .await;
                latest
            }
            Err(_) => 0,
        },
        Ok(sequence) => sequence,
        Err(error) => {
            tracing::warn!(%error, "failed to load poster overlay event offset; starting at 0");
            0
        }
    };

    let mut reconcile_every = Duration::from_secs(settings.reconcile_interval_seconds);
    let mut next_reconcile = tokio::time::Instant::now();
    let mut poll_events = true;

    loop {
        if poll_events {
            match drain_overlay_events(&app, last_sequence).await {
                Ok(sequence) => {
                    last_sequence = sequence;
                    poll_events = false;
                }
                Err(error) => {
                    tracing::warn!(%error, "poster overlay event poll failed; will retry");
                }
            }
        }

        let retry_at = poll_events.then(|| tokio::time::Instant::now() + OVERLAY_EVENT_RETRY_DELAY);
        // Plex changes held back by a maintenance window run when it ends.
        let plex_resume_at = overlays
            .plex_resume_at()
            .map(tokio::time::Instant::from_std);
        tokio::select! {
            _ = token.cancelled() => return,
            _ = tokio::time::sleep_until(next_reconcile) => {
                reconcile(&app).await;
                sync_collections(&app).await;
                if let Ok(settings) = repository.get_settings().await {
                    reconcile_every = Duration::from_secs(settings.reconcile_interval_seconds);
                }
                next_reconcile = tokio::time::Instant::now() + reconcile_every;
            }
            _ = overlays.collections_wake.notified() => sync_collections(&app).await,
            _ = overlays.wake.notified() => {
                reconcile(&app).await;
            }
            result = event_rx.recv() => match result {
                Ok(high_water) => poll_events = poll_events || high_water > last_sequence,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => poll_events = true,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
            },
            _ = async {
                match plex_resume_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {
                overlays.take_plex_resume_at();
                reconcile(&app).await;
                sync_collections(&app).await;
            }
            _ = async {
                match retry_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {}
        }
    }
}

/// One library-wide pass, leaving out facets turned off for the instance.
async fn reconcile(app: &AppUseCase) {
    if let Err(error) = app.reconcile_poster_overlays().await {
        tracing::warn!(%error, "poster overlay reconcile failed");
    }
}

/// Mirror switched-on public lists into their Plex collections.
async fn sync_collections(app: &AppUseCase) {
    if let Err(error) = app.sync_plex_list_collections().await {
        tracing::warn!(%error, "Plex list collection sync failed");
    }
}

/// Process every overlay-relevant event after `after_sequence`, advancing
/// the durable offset batch by batch. Returns the new offset.
pub async fn drain_overlay_events(
    app: &AppUseCase,
    mut after_sequence: i64,
) -> crate::AppResult<i64> {
    let events = app.services.events.domain_events.clone();
    let mut pass: Option<super::OverlayPass> = None;
    loop {
        let batch = events
            .list(&DomainEventFilter {
                event_types: Some(OVERLAY_EVENT_TYPES.to_vec()),
                after_sequence: Some(after_sequence),
                limit: OVERLAY_EVENT_BATCH_LIMIT,
                ..DomainEventFilter::default()
            })
            .await?;
        let Some(last) = batch.last().map(|event| event.sequence) else {
            return Ok(after_sequence);
        };
        let mut scope = OverlayEventScope::default();
        for event in &batch {
            scope.add(event);
        }
        if !scope.is_empty()
            && let Some(overlays) = app.poster_overlays()
        {
            if pass.is_none() {
                pass = Some(app.overlay_pass().await?);
            }
            let pass = pass.as_ref().expect("pass read above");
            if scope.everything {
                // A library-wide pass covers every title named as well.
                overlays.request_pass();
            } else {
                let mut summary = overlays
                    .process_titles_in(scope.titles.into_iter().collect(), pass)
                    .await;
                for library_id in &scope.libraries {
                    summary.merge(overlays.process_library_titles(library_id, pass).await?);
                }
                if summary.rendered > 0 {
                    tracing::info!(
                        rendered = summary.rendered,
                        "rebuilt poster overlays after media or lifecycle changes"
                    );
                }
            }
        }
        events
            .set_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER, last)
            .await?;
        after_sequence = last;
    }
}

#[cfg(test)]
mod tests {
    use scryer_domain::LifecycleDeletionDatesChangedEventData;

    use super::*;

    fn dates_changed(library_id: Option<&str>, title_ids: &[&str]) -> DomainEventPayload {
        DomainEventPayload::LifecycleDeletionDatesChanged(LifecycleDeletionDatesChangedEventData {
            library_id: library_id.map(str::to_string),
            title_ids: title_ids.iter().map(|id| id.to_string()).collect(),
        })
    }

    fn set(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn named_titles_rebuild_only_those_titles() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(
            None,
            &dates_changed(Some("library-1"), &["title-1", "title-2"]),
        );
        assert_eq!(
            scope,
            OverlayEventScope {
                titles: set(&["title-1", "title-2"]),
                ..OverlayEventScope::default()
            }
        );
    }

    #[test]
    fn a_library_without_titles_rebuilds_that_library() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(None, &dates_changed(Some("library-1"), &[]));
        assert_eq!(
            scope,
            OverlayEventScope {
                libraries: set(&["library-1"]),
                ..OverlayEventScope::default()
            }
        );
    }

    #[test]
    fn no_library_rebuilds_everything() {
        let mut scope = OverlayEventScope::default();
        assert!(scope.is_empty());
        scope.add_payload(None, &dates_changed(None, &[]));
        assert!(scope.everything);
        assert!(scope.titles.is_empty() && scope.libraries.is_empty());
        assert!(!scope.is_empty());
    }

    #[test]
    fn shapes_in_one_batch_add_up() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(None, &dates_changed(Some("library-1"), &["title-1"]));
        scope.add_payload(None, &dates_changed(Some("library-2"), &[]));
        scope.add_payload(
            None,
            &dates_changed(Some("library-1"), &["title-1", "title-3"]),
        );
        assert_eq!(
            scope,
            OverlayEventScope {
                titles: set(&["title-1", "title-3"]),
                libraries: set(&["library-2"]),
                everything: false,
            }
        );
    }
}
