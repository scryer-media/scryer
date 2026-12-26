//! Ends a job whose source file was replaced or deleted, and moves a job
//! whose source Scryer renamed or moved within its title to the file's new
//! path, from the media-file events, so no worker reads a file the catalog
//! no longer holds at that path. The worker's own size check stays the
//! backstop for a change no event names.

use std::collections::{HashMap, HashSet};

use scryer_domain::{
    DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType, MediaPathUpdate,
    MediaUpdateType,
};
use tokio::sync::broadcast::error::RecvError;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use super::super::{TranscodeJobState, refusal};
use crate::{AppResult, AppUseCase};

/// The events that say a media file is no longer where a job reads it.
const SOURCE_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileRenamed,
    DomainEventType::MediaFileReassigned,
    DomainEventType::TitleMoved,
];

/// Events read per page.
const SOURCE_EVENT_BATCH: usize = 500;

/// The files a page of events names, by what identified each file before
/// the event: its media file id where the event carries one, and its old path.
#[derive(Default)]
struct MovedSources {
    file_ids: HashSet<String>,
    paths: HashSet<String>,
    /// Old paths of files Scryer renamed or moved with their title: a job
    /// reading one follows the file when the catalog has it, unchanged, at
    /// one of `landed`.
    followable: HashSet<String>,
    /// The paths those files landed at.
    landed: Vec<String>,
}

/// The paths an event's updates name as the file it replaced or moved away
/// from. A created path is where a file landed, never what a job reads.
fn old_paths(updates: &[MediaPathUpdate]) -> impl Iterator<Item = String> + '_ {
    updates
        .iter()
        .filter(|update| update.update_type != MediaUpdateType::Created)
        .map(|update| update.path.clone())
}

fn new_paths(updates: &[MediaPathUpdate]) -> impl Iterator<Item = String> + '_ {
    updates
        .iter()
        .filter(|update| update.update_type == MediaUpdateType::Created)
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
            // A rename, or a move of the title to another folder or
            // library, carries no file id: each file's old path is deleted
            // and its new path created. The file is the same file.
            DomainEventPayload::MediaFileRenamed(data) => {
                self.add_followable(&data.media_updates);
            }
            DomainEventPayload::TitleMoved(data) => {
                self.add_followable(&data.media_updates);
            }
            // A reassignment keeps the file id and moves the file only when
            // its name changed. The file now serves other episodes than the
            // job was queued for, so the job ends.
            DomainEventPayload::MediaFileReassigned(data)
                if data.previous_path != data.file_path =>
            {
                self.file_ids.insert(data.file_id.clone());
                self.paths.insert(data.previous_path.clone());
            }
            _ => {}
        }
    }

    fn add_followable(&mut self, updates: &[MediaPathUpdate]) {
        self.paths.extend(old_paths(updates));
        self.followable.extend(old_paths(updates));
        self.landed.extend(new_paths(updates));
    }

    fn is_empty(&self) -> bool {
        self.file_ids.is_empty() && self.paths.is_empty()
    }

    fn names(&self, media_file_id: &str, source_path: &str) -> bool {
        self.file_ids.contains(media_file_id) || self.paths.contains(source_path)
    }

    /// Whether a job reading `source_path` of `media_file_id` may follow
    /// the file: only a rename or move names it, never a deletion,
    /// replacement or reassignment.
    fn follows(&self, media_file_id: &str, source_path: &str) -> bool {
        self.followable.contains(source_path) && !self.file_ids.contains(media_file_id)
    }
}

/// Where a renamed or moved source now is: its new path, by media file id,
/// for a file the catalog holds there under the same title and size.
struct Landed {
    by_file_id: HashMap<String, (String, String, i64)>,
}

impl Landed {
    fn new_path(&self, media_file_id: &str, title_id: &str, size: u64) -> Option<&str> {
        let (row_title, path, row_size) = self.by_file_id.get(media_file_id)?;
        (row_title == title_id && u64::try_from(*row_size).ok() == Some(size))
            .then_some(path.as_str())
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
    /// read up to. With no job following its source nothing is read.
    pub(crate) async fn end_transcode_jobs_whose_source_moved(
        &self,
        after: i64,
        high_water: Option<i64>,
    ) -> AppResult<i64> {
        let queue = self.transcode_queue();
        {
            let state = queue.state.lock().await;
            if state.loaded && !state.jobs.values().any(|job| follows_source(job.state)) {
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
                // No job follows its source any more; later pages cannot match.
                return Ok(high_water.unwrap_or(read_to).max(read_to).max(last));
            }
            read_to = last;
            if batch.len() < SOURCE_EVENT_BATCH {
                break;
            }
        }
        Ok(read_to.max(high_water.unwrap_or(read_to)))
    }

    /// End the jobs reading a source `moved` names, and move the jobs whose
    /// source Scryer renamed or moved within its title to its new path.
    /// The new paths are read once per page, only when an open job follows
    /// one. Returns whether a job still follows its source afterwards.
    async fn end_transcode_jobs_named(&self, moved: &MovedSources) -> AppResult<bool> {
        let queue = self.transcode_queue();
        let wants_landing = {
            let mut state = queue.state.lock().await;
            self.load_transcode_queue(&mut state).await?;
            !moved.landed.is_empty()
                && state.jobs.values().any(|job| {
                    follows_source(job.state)
                        && moved.follows(
                            job.subject.media_file_id().unwrap_or_default(),
                            &job.source_path,
                        )
                })
        };
        let landed = Landed {
            by_file_id: if wants_landing {
                self.services
                    .library
                    .media_files
                    .list_media_file_summaries_by_paths(&moved.landed)
                    .await?
                    .into_iter()
                    .map(|(_, file)| (file.id, (file.title_id, file.file_path, file.size_bytes)))
                    .collect()
            } else {
                HashMap::new()
            },
        };
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let mut followed = Vec::new();
        let mut ended = Vec::new();
        for job in state.jobs.values() {
            let file_id = job.subject.media_file_id().unwrap_or_default();
            if follows_source(job.state) && moved.follows(file_id, &job.source_path) {
                match landed.new_path(file_id, &job.title_id, job.source_size) {
                    Some(path) => followed.push((job.id.clone(), path.to_string())),
                    None if reads_source(job.state) => ended.push(job.id.clone()),
                    None => {}
                }
            } else if reads_source(job.state) && moved.names(file_id, &job.source_path) {
                ended.push(job.id.clone());
            }
        }
        self.follow_transcode_sources(&mut state, followed).await?;
        self.end_transcode_jobs(
            &mut state,
            &ended,
            TranscodeJobState::Cancelled,
            Some(refusal::JobReason::SourceMoved.into()),
            "the source file was replaced, moved or deleted",
        )
        .await?;
        Ok(state.jobs.values().any(|job| follows_source(job.state)))
    }

    /// Give each open job of `followed`, `(job id, new path)`, its source's
    /// new path, every job in one write. A running pass may be reading the
    /// old path: it is stopped and the job queued again in that write, so
    /// its next run reads the new path; the pieces it confirmed are kept and
    /// the stop is not counted against it. A job joining its pieces keeps
    /// joining, and places from the new path. A queued job that waited for
    /// its source is tried now, from the new path. The dispatcher is rung
    /// once when a job was queued again or no longer waits.
    async fn follow_transcode_sources(
        &self,
        state: &mut super::QueueState,
        followed: Vec<(String, String)>,
    ) -> AppResult<()> {
        let mut jobs = Vec::with_capacity(followed.len());
        // The jobs queued again, with the worker each was on.
        let mut requeued = Vec::new();
        // The jobs that waited for their source, as they were and as they are.
        let mut waited = Vec::new();
        let queue = self.transcode_queue();
        let holds = queue.source_holds();
        for (job_id, path) in followed {
            let Some(mut job) = state.jobs.get(&job_id).cloned() else {
                continue;
            };
            info!(job_id, from = %job.source_path, to = %path, "a transcode follows its source to the path Scryer moved it to");
            let waits = job.state == TranscodeJobState::Queued && holds.reason_for(&job).is_some();
            if waits {
                waited.push(job.clone());
                job.ledger.plan_delay = None;
                if super::source_wait::is_source_wait(job.reason.as_ref()) {
                    job.reason = None;
                    job.reason_facts.clear();
                    job.detail = None;
                }
            }
            job.source_path = path;
            if waits {
                // The folder it is in now is there as well.
                waited.push(job.clone());
            }
            if job.state == TranscodeJobState::Running {
                requeued.push((job_id, super::prepare_transcode_requeue(&mut job, None)));
            }
            jobs.push(job);
        }
        if jobs.is_empty() {
            return Ok(());
        }
        self.store_transcode_jobs(state, jobs).await?;
        for (job_id, worker) in &requeued {
            self.finish_transcode_requeue(state, job_id, worker.as_deref(), true)
                .await;
        }
        // Scryer moved these files, so the folders they were and are in were there.
        for job in &waited {
            queue.end_source_wait(job);
        }
        if !requeued.is_empty() || !waited.is_empty() {
            queue.ring();
        }
        Ok(())
    }
}

/// A job whose source path is followed when Scryer moves the file: every
/// open job, including one joining its pieces, which places from the path.
fn follows_source(state: TranscodeJobState) -> bool {
    reads_source(state) || state == TranscodeJobState::Assembling
}
