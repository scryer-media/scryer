//! How long torrents have gone without downloading anything.
//!
//! A clock counts the time a download was *observed* without progress, never
//! the wall time since it last moved. An observation adds at most
//! [`MAX_STEP`], so a client that did not answer, a paused poller or a stopped
//! Scryer can add one step and no more. The clocks live in memory; the stored
//! record only carries a long stall across a restart, and a torrent that
//! makes progress is never written.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use scryer_domain::{
    DownloadQueueState, MediaFacet, TrackedDownloadState, download_identity::DownloadId,
};

use crate::tracked_downloads::{
    DownloadJobProtocol, TrackedDownload, TrackedDownloadService, TrackedStatusMessageKind,
};
use crate::{AppUseCase, DownloadStallRecord};

/// The most stalled time one observation can add.
pub(crate) const MAX_STEP: Duration = Duration::from_secs(10 * 60);

const SECONDS_PER_HOUR: u64 = 60 * 60;

/// One download's clock.
#[derive(Clone, Debug, Default)]
pub(crate) struct StallClock {
    stalled: Duration,
    /// The bytes done that later observations are measured against.
    bytes_done: i64,
    /// `None` until the clock has been observed since it last started.
    last_observed: Option<Instant>,
    /// What the download's row holds.
    stored: Option<DownloadStallRecord>,
    /// The download was failed on this clock.
    fired: bool,
}

impl StallClock {
    /// A clock for a download with `bytes_done`, continuing `stored` when the
    /// download has not moved since it was written.
    fn start(bytes_done: i64, stored: Option<DownloadStallRecord>) -> Self {
        Self {
            stalled: stored
                .filter(|record| record.bytes_done == bytes_done)
                .map(|record| {
                    Duration::from_secs(u64::try_from(record.stalled_seconds).unwrap_or(0))
                })
                .unwrap_or_default(),
            bytes_done,
            last_observed: None,
            stored,
            fired: false,
        }
    }

    fn reset(&mut self) {
        self.stalled = Duration::ZERO;
        self.last_observed = None;
        self.fired = false;
    }

    /// Count the time since the last observation, or start over when the
    /// download moved.
    fn observe(&mut self, bytes_done: i64, now: Instant) {
        if self.fired {
            // The failure was not carried out and the download went back to
            // the client's care, so it gets a whole timeout again.
            self.reset();
        }
        if bytes_done > self.bytes_done {
            self.stalled = Duration::ZERO;
        } else if let Some(last_observed) = self.last_observed {
            self.stalled += now.saturating_duration_since(last_observed).min(MAX_STEP);
        }
        // Also when it fell: a recheck drops bytes, and fetching them again
        // is progress.
        self.bytes_done = bytes_done;
        self.last_observed = Some(now);
    }

    fn whole_hours(&self) -> u64 {
        self.stalled.as_secs() / SECONDS_PER_HOUR
    }

    /// What the row should hold, when that is not what it holds: a record at
    /// each whole hour, and none once the clock starts over.
    fn pending_write(&self) -> Option<Option<DownloadStallRecord>> {
        let hours = self.whole_hours();
        if hours == 0 {
            return self.stored.map(|_| None);
        }
        let stored_hours = self
            .stored
            .and_then(|record| u64::try_from(record.stalled_seconds).ok())
            .map(|seconds| seconds / SECONDS_PER_HOUR);
        (stored_hours != Some(hours)).then(|| {
            Some(DownloadStallRecord {
                stalled_seconds: i64::try_from(self.stalled.as_secs()).unwrap_or(i64::MAX),
                bytes_done: self.bytes_done,
            })
        })
    }

    /// Nothing is counted and nothing is stored, so the clock can go.
    fn is_spent(&self) -> bool {
        self.last_observed.is_none() && self.stored.is_none()
    }
}

/// What the clock does with one download on one pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StallPhase {
    /// Downloading, with this many bytes done.
    Counting { bytes_done: i64 },
    /// Failed by the clock and waiting for the failure to be carried out.
    Held,
    /// Not a download the clock counts.
    Reset,
}

fn stall_phase(
    td: &TrackedDownload,
    is_torrent: bool,
    disabled_facets: &[MediaFacet],
) -> StallPhase {
    match td.state {
        TrackedDownloadState::Downloading => {}
        TrackedDownloadState::FailedPending => {
            return if failed_by_stall(td) {
                StallPhase::Held
            } else {
                StallPhase::Reset
            };
        }
        TrackedDownloadState::ImportPending
        | TrackedDownloadState::Importing
        | TrackedDownloadState::ImportBlocked
        | TrackedDownloadState::Imported
        | TrackedDownloadState::ImportedSeeding
        | TrackedDownloadState::Failed
        | TrackedDownloadState::Ignored
        | TrackedDownloadState::ImportDismissed
        | TrackedDownloadState::Missing => return StallPhase::Reset,
    }
    match td.client_item.state {
        DownloadQueueState::Downloading => {}
        DownloadQueueState::Queued
        | DownloadQueueState::Paused
        | DownloadQueueState::Completed
        | DownloadQueueState::ImportPending
        | DownloadQueueState::Failed
        | DownloadQueueState::Verifying
        | DownloadQueueState::Repairing
        | DownloadQueueState::Extracting
        | DownloadQueueState::Warning => return StallPhase::Reset,
    }
    // A facet turned off for the instance is frozen: nothing new is done for
    // its titles, and a failure would search for a replacement.
    let facet_disabled = td
        .facet
        .as_stored()
        .and_then(MediaFacet::parse)
        .is_some_and(|facet| disabled_facets.contains(&facet));
    if !td.client_item.is_scryer_origin
        || !is_torrent
        || td.blocklist_confirmation_failed
        || facet_disabled
        // A client can call a torrent downloading that has all of its data,
        // in a state its plugin does not know. No more bytes will come.
        || crate::seeding_gate::item_has_nothing_left_to_download(&td.client_item)
    {
        return StallPhase::Reset;
    }
    td.client_item
        .downloaded_bytes
        .map_or(StallPhase::Reset, |bytes_done| StallPhase::Counting {
            bytes_done,
        })
}

/// Whether the stall clock failed this download.
pub(crate) fn failed_by_stall(td: &TrackedDownload) -> bool {
    td.status_messages
        .iter()
        .any(|message| message.kind == TrackedStatusMessageKind::DownloadStalled)
}

/// Advance the clocks of the downloads this pass listed, and fail the ones
/// that went the configured time without progress.
///
/// `seen` holds only downloads whose client answered. One whose client did
/// not keeps its clock as it was. `now` comes from the caller, so the logic
/// reads no clock of its own.
pub(crate) async fn observe_stalled_torrents(
    app: &AppUseCase,
    tracker: &mut TrackedDownloadService,
    seen: &[DownloadId],
    now: Instant,
) {
    // Usenet never counts, so an instance without torrents reads nothing.
    let torrents = seen
        .iter()
        .copied()
        .filter(|id| {
            tracker.get_by_download_id(*id).is_some_and(|td| {
                td.job_protocol != DownloadJobProtocol::Usenet
                    && crate::seeding_gate::download_job_is_torrent(
                        app,
                        &td.client_type,
                        td.job_protocol,
                    )
            })
        })
        .collect::<HashSet<_>>();
    if torrents.is_empty() && tracker.stall_clocks.is_empty() {
        return;
    }

    let (timeout, disabled_facets) = match (
        app.stalled_torrent_timeout().await,
        app.disabled_facets().await,
    ) {
        (Ok(timeout), Ok(disabled_facets)) => (timeout, disabled_facets),
        (Err(error), _) | (_, Err(error)) => {
            tracing::warn!(%error, "could not read the stalled torrent settings; skipping this pass");
            return;
        }
    };

    if let Some(timeout) = timeout {
        let phases = seen
            .iter()
            .filter_map(|id| {
                let td = tracker.get_by_download_id(*id)?;
                Some((
                    *id,
                    stall_phase(td, torrents.contains(id), &disabled_facets),
                ))
            })
            .collect::<Vec<_>>();
        let mut stored = load_missing_records(app, tracker, &phases).await;
        for (id, phase) in phases {
            match phase {
                StallPhase::Counting { bytes_done } => {
                    let clock = match tracker.stall_clocks.entry(id) {
                        Entry::Occupied(clock) => clock.into_mut(),
                        Entry::Vacant(slot) => {
                            // An unread record is asked for again on the next pass.
                            let Some(stored) = stored.as_mut() else {
                                continue;
                            };
                            slot.insert(StallClock::start(bytes_done, stored.remove(&id)))
                        }
                    };
                    clock.observe(bytes_done, now);
                    if clock.stalled < timeout {
                        continue;
                    }
                    clock.fired = true;
                    let hours = clock.whole_hours();
                    if tracker.fail_stalled_download(id, hours) {
                        tracing::info!(
                            download_id = %id,
                            hours,
                            "tracked: torrent made no progress; queueing failed-download handling"
                        );
                    }
                }
                StallPhase::Held => {}
                StallPhase::Reset => {
                    if let Some(clock) = tracker.stall_clocks.get_mut(&id) {
                        clock.reset();
                    }
                }
            }
        }
        tracker.reset_ended_stall_clocks();
    } else {
        for clock in tracker.stall_clocks.values_mut() {
            clock.reset();
        }
    }

    save_changed_records(app, tracker).await;
    tracker.stall_clocks.retain(|_, clock| !clock.is_spent());
}

/// The stored records of the downloads that count but have no clock yet, in
/// one read. `None` when they could not be read.
async fn load_missing_records(
    app: &AppUseCase,
    tracker: &TrackedDownloadService,
    phases: &[(DownloadId, StallPhase)],
) -> Option<HashMap<DownloadId, DownloadStallRecord>> {
    let missing = phases
        .iter()
        .filter(|(id, phase)| {
            matches!(phase, StallPhase::Counting { .. }) && !tracker.stall_clocks.contains_key(id)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return Some(HashMap::new());
    }
    match app
        .services
        .workflow
        .download_submissions
        .list_download_stall_records(&missing)
        .await
    {
        Ok(records) => Some(records),
        Err(error) => {
            tracing::warn!(%error, "could not read how long downloads have stalled");
            None
        }
    }
}

/// Write every record that changed in one transaction. A failed write leaves
/// the clocks as they are, so the next pass writes the same records.
async fn save_changed_records(app: &AppUseCase, tracker: &mut TrackedDownloadService) {
    let changes = tracker
        .stall_clocks
        .iter()
        .filter_map(|(id, clock)| clock.pending_write().map(|record| (*id, record)))
        .collect::<Vec<_>>();
    if changes.is_empty() {
        return;
    }
    if let Err(error) = app
        .services
        .workflow
        .download_submissions
        .save_download_stall_records(&changes)
        .await
    {
        tracing::warn!(%error, "could not store how long downloads have stalled");
        return;
    }
    for (id, record) in changes {
        if let Some(clock) = tracker.stall_clocks.get_mut(&id) {
            clock.stored = record;
        }
    }
}

impl TrackedDownloadService {
    /// Hand a stalled download to the existing failed-download path.
    ///
    /// `burned_by_import_gate` stays false: nothing was imported or refused.
    /// Cleanup knows the download by its message kind.
    fn fail_stalled_download(&mut self, download_id: DownloadId, hours: u64) -> bool {
        let Some(tracked) = self.get_mut_by_download_id(download_id) else {
            return false;
        };
        tracked.state = TrackedDownloadState::FailedPending;
        tracked.status = scryer_domain::TrackedDownloadStatus::Error;
        tracked.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            TrackedStatusMessageKind::DownloadStalled,
            format!("download stalled: no progress for {hours} h"),
        )];
        true
    }

    /// Start over the clocks of downloads that ended, or that the tracker let
    /// go of, without being listed.
    fn reset_ended_stall_clocks(&mut self) {
        let mut clocks = std::mem::take(&mut self.stall_clocks);
        for (id, clock) in &mut clocks {
            if self
                .get_by_download_id(*id)
                .is_none_or(|td| td.state.is_terminal())
            {
                clock.reset();
            }
        }
        self.stall_clocks = clocks;
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn progress_starts_the_clock_over_and_a_recheck_does_not() {
        let start = Instant::now();
        let mut clock = StallClock::start(100, None);
        clock.observe(100, start);
        assert_eq!(clock.stalled, Duration::ZERO, "nothing was observed yet");
        clock.observe(100, start + 5 * MINUTE);
        assert_eq!(clock.stalled, 5 * MINUTE);

        clock.observe(40, start + 10 * MINUTE);
        assert_eq!(clock.stalled, 10 * MINUTE, "dropped bytes are not progress");
        clock.observe(41, start + 15 * MINUTE);
        assert_eq!(clock.stalled, Duration::ZERO, "fetching them again is");
    }

    #[test]
    fn a_long_gap_adds_one_step() {
        let start = Instant::now();
        let mut clock = StallClock::start(100, None);
        clock.observe(100, start);
        clock.observe(100, start + 72 * 60 * MINUTE);
        assert_eq!(clock.stalled, MAX_STEP);
    }

    #[test]
    fn a_stored_record_continues_only_where_the_download_still_stands() {
        let stored = DownloadStallRecord {
            stalled_seconds: 7200,
            bytes_done: 100,
        };
        let same = StallClock::start(100, Some(stored));
        assert_eq!(same.stalled, Duration::from_secs(7200));
        assert_eq!(same.pending_write(), None);

        let moved = StallClock::start(101, Some(stored));
        assert_eq!(moved.stalled, Duration::ZERO);
        assert_eq!(moved.pending_write(), Some(None), "the old record goes");
    }

    #[test]
    fn only_a_new_whole_hour_or_an_outdated_record_is_written() {
        let start = Instant::now();
        let mut clock = StallClock::start(100, None);
        let mut writes = Vec::new();
        for step in 0..=13 {
            clock.observe(100, start + step * MAX_STEP);
            if let Some(record) = clock.pending_write() {
                writes.push((step, record));
                clock.stored = record;
            }
        }
        clock.observe(200, start + 14 * MAX_STEP);
        writes.extend(clock.pending_write().map(|record| (14, record)));
        let record = |stalled_seconds| {
            Some(DownloadStallRecord {
                stalled_seconds,
                bytes_done: 100,
            })
        };
        assert_eq!(
            writes,
            vec![(6, record(3600)), (12, record(7200)), (14, None)]
        );
    }
}
