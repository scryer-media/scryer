//! Ends a job whose source file was replaced, moved or deleted, from the
//! media-file events, so no worker reads a file the catalog no longer holds
//! at that path. The worker's own size check stays the backstop for a
//! change no event names.

use std::collections::HashSet;

use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType, MediaPathUpdate,
    MediaUpdateType,
};
use tokio::sync::broadcast::error::RecvError;
use tokio_util::sync::CancellationToken;
use tracing::warn;

use super::super::{TranscodeJobState, refusal};
use crate::{AppResult, AppUseCase};

/// The events that say a media file is no longer where a job reads it.
const SOURCE_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileRenamed,
    DomainEventType::MediaFileReassigned,
];

/// Events read per page.
const SOURCE_EVENT_BATCH: usize = 500;

/// The files a page of events names, by what identified each file before
/// the event: its media file id where the event carries one, and its old path.
#[derive(Default)]
struct MovedSources {
    file_ids: HashSet<String>,
    paths: HashSet<String>,
}

/// The paths an event's updates name as the file it replaced or moved away
/// from. A created path is where a file landed, never what a job reads.
fn old_paths(updates: &[MediaPathUpdate]) -> impl Iterator<Item = String> + '_ {
    updates
        .iter()
        .filter(|update| update.update_type != MediaUpdateType::Created)
        .map(|update| update.path.clone())
}

impl MovedSources {
    fn add(&mut self, event: &DomainEvent) {
        match &event.payload {
            // The deleted file's id and path.
            DomainEventPayload::MediaFileDeleted(data) => {
                self.file_ids.extend(data.file_id.iter().cloned());
                self.paths.extend(old_paths(&data.media_updates));
            }
            // The replaced file's id; its path is deleted when the new file
            // landed elsewhere and modified when it landed in its place.
            DomainEventPayload::MediaFileUpgraded(data) => {
                self.file_ids.extend(data.previous_file_id.iter().cloned());
                self.paths.extend(old_paths(&data.media_updates));
            }
            // A rename carries no file id: each file's old path is deleted
            // and its new path created.
            DomainEventPayload::MediaFileRenamed(data) => {
                self.paths.extend(old_paths(&data.media_updates));
            }
            // A reassignment keeps the file id and moves the file only when
            // its name changed.
            DomainEventPayload::MediaFileReassigned(data) => {
                if data.previous_path != data.file_path {
                    self.file_ids.insert(data.file_id.clone());
                    self.paths.insert(data.previous_path.clone());
                }
            }
            _ => {}
        }
    }

    fn is_empty(&self) -> bool {
        self.file_ids.is_empty() && self.paths.is_empty()
    }

    fn names(&self, media_file_id: &str, source_path: &str) -> bool {
        self.file_ids.contains(media_file_id) || self.paths.contains(source_path)
    }
}

/// A job that still reads its source.
fn reads_source(state: TranscodeJobState) -> bool {
    matches!(
        state,
        TranscodeJobState::Queued | TranscodeJobState::Running | TranscodeJobState::Paused
    )
}

impl AppUseCase {
    /// Watch the media-file events until `stop`. Reads events only after the
    /// event log moved and while a job is open; writes only to end a job.
    pub(crate) async fn run_transcode_source_watch(&self, stop: CancellationToken) {
        let events = self.services.events.domain_events.clone();
        let mut wake = self.runtime.events.domain_event_broadcast.subscribe();
        // Events from before this start were acted on, or the worker's size
        // check catches the change.
        let mut after = match events.latest_sequence().await {
            Ok(sequence) => sequence,
            Err(error) => {
                warn!(error = %error, "could not read where the event log stands; transcode sources are watched from its start");
                0
            }
        };
        loop {
            let high_water = tokio::select! {
                () = stop.cancelled() => return,
                received = wake.recv() => match received {
                    Ok(sequence) if sequence <= after => continue,
                    Ok(sequence) => Some(sequence),
                    Err(RecvError::Lagged(_)) => None,
                    Err(RecvError::Closed) => return,
                },
            };
            match self
                .end_transcode_jobs_whose_source_moved(after, high_water)
                .await
            {
                Ok(sequence) => after = sequence,
                Err(error) => {
                    warn!(error = %error, "could not read the media-file events for transcode jobs");
                }
            }
        }
    }

    /// End the open jobs whose source an event after `after` names, a page of
    /// events at a time with one queue lock per page. Returns the sequence
    /// read up to. With no job open nothing is read.
    pub(crate) async fn end_transcode_jobs_whose_source_moved(
        &self,
        after: i64,
        high_water: Option<i64>,
    ) -> AppResult<i64> {
        let queue = self.transcode_queue();
        {
            let state = queue.state.lock().await;
            if state.loaded && !state.jobs.values().any(|job| reads_source(job.state)) {
                return Ok(high_water.unwrap_or(after).max(after));
            }
        }
        let events = self.services.events.domain_events.clone();
        let mut read_to = after;
        loop {
            let batch = events
                .list(&DomainEventFilter {
                    event_types: Some(SOURCE_EVENT_TYPES.to_vec()),
                    after_sequence: Some(read_to),
                    limit: SOURCE_EVENT_BATCH,
                    ..DomainEventFilter::default()
                })
                .await?;
            let Some(last) = batch.last().map(|event| event.sequence) else {
                break;
            };
            let mut moved = MovedSources::default();
            for event in &batch {
                moved.add(event);
            }
            if !moved.is_empty() && !self.end_transcode_jobs_named(&moved).await? {
                // No job reads its source any more; later pages cannot match.
                return Ok(high_water.unwrap_or(read_to).max(read_to).max(last));
            }
            read_to = last;
            if batch.len() < SOURCE_EVENT_BATCH {
                break;
            }
        }
        Ok(read_to.max(high_water.unwrap_or(read_to)))
    }

    /// End the jobs reading a source `moved` names, under one queue lock.
    /// Returns whether a job still reads its source afterwards.
    async fn end_transcode_jobs_named(&self, moved: &MovedSources) -> AppResult<bool> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let hits: Vec<String> = state
            .jobs
            .values()
            .filter(|job| {
                reads_source(job.state)
                    && moved.names(
                        job.subject.media_file_id().unwrap_or_default(),
                        &job.source_path,
                    )
            })
            .map(|job| job.id.clone())
            .collect();
        for job_id in hits {
            self.end_transcode_job(
                &mut state,
                &job_id,
                TranscodeJobState::Cancelled,
                Some(refusal::SOURCE_MOVED),
                Vec::new(),
                None,
                "the source file was replaced, moved or deleted",
            )
            .await?;
        }
        Ok(state.jobs.values().any(|job| reads_source(job.state)))
    }
}
