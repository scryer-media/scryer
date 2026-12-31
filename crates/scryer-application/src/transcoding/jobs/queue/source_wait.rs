//! Queued jobs that wait for their source. A job whose source cannot be
//! read just now, or whose plan Scryer failed to make, keeps its place and
//! is tried again after a wait that doubles with each failed try, counted in
//! its ledger ([`TranscodePlanDelay`]).
//!
//! While a library root is away (gone, empty as an unmounted folder is, or
//! not answering), every queued job with its source under it waits, unread
//! and unwritten, however long that takes. When the root's wait is over the
//! root itself is looked at, once: the jobs go on only when it lists its
//! entries again. A library scan that lists the root ends the wait at once.
//!
//! A source that cannot be read although its root is there is not waited
//! for without end: its job is refused after [`UNREADABLE_LIMIT`], once
//! [`UNREADABLE_TRIES`] tries failed too. Time in which nothing is tried (a
//! paused queue, a closed schedule, a stopped Scryer) ends no job.
//!
//! The waits are held in memory and run by the task that rechecks what waits
//! for scratch space ([`super::placement_wait`]), which runs only while
//! something waits. After a restart each job is tried at once, with its
//! failed tries still counted.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use tokio::sync::OnceCell;
use tokio::time::Instant;
use tracing::{info, warn};

use super::super::refusal::{self, PlanWait, SourceFolder, StoredTranscodeReason};
use super::super::{
    TranscodeJob, TranscodeJobState, TranscodePlanDelay, TranscodeSourceUnreadable,
};
use super::QueueState;
use super::placement_wait::retry_after;
use crate::stored_paths::stored_path_to_path_buf;
use crate::{AppError, AppUseCase, MediaSourceUnreadable, MediaSourceUnreadableCause, RefusalFact};

/// How long a queued job's source may stay unreadable while its library root
/// is there, before the job is refused.
const UNREADABLE_LIMIT: chrono::Duration = chrono::Duration::hours(24);

/// How many tries must have failed as well. The waits between this many tries
/// add up to 18 hours or more, so a job tried only now and then is not
/// refused for the time in between; and a job tried throughout a day has
/// failed this often by its end, even when each read takes its whole
/// [`QUEUED_ANALYSIS_LIMIT`](super::source_analysis::QUEUED_ANALYSIS_LIMIT).
const UNREADABLE_TRIES: u32 = 24;

/// A queued job whose plan waits to be made again.
pub(super) struct SourceWait {
    due: Instant,
    waiting_for: PlanWait,
    source: PathBuf,
}

/// A library root that is away.
pub(super) struct RootWait {
    /// When the root is looked at again.
    due: Instant,
    /// How often it was found away in a row.
    attempts: u32,
}

/// The queued jobs a pass leaves alone for now, for a pass over many jobs;
/// [`TranscodeQueue::source_hold_of`](super::TranscodeQueue::source_hold_of)
/// answers for one.
pub(super) struct SourceHolds {
    jobs: HashMap<String, PlanWait>,
    roots: Vec<PathBuf>,
}

impl SourceHolds {
    /// What `job` waits for before its source is read again, if it does.
    pub(super) fn reason_for(&self, job: &TranscodeJob) -> Option<PlanWait> {
        self.jobs.get(&job.id).copied().or_else(|| {
            (!self.roots.is_empty())
                .then(|| library_source(job))
                .flatten()
                .filter(|source| self.roots.iter().any(|root| source.starts_with(root)))
                .map(|_| PlanWait::ForSource)
        })
    }
}

/// The library file `job` reads: a disc job reads none.
fn library_source(job: &TranscodeJob) -> Option<PathBuf> {
    job.subject.media_file_id()?;
    Some(stored_path_to_path_buf(&job.source_path))
}

/// Where the library root of a source that could not be read stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SourceRoot {
    /// Gone, empty as an unmounted folder is, or not answering.
    Away(PathBuf),
    /// It lists its entries.
    Present(PathBuf),
    /// The source is in no library folder, or was itself there to read.
    NotAsked,
    /// Not known: the library folders could not be read, or the source was
    /// never tried.
    Unknown,
}

impl SourceRoot {
    /// What it says as a fact beside a reason code.
    pub(super) fn fact(&self) -> Option<RefusalFact> {
        let folder = match self {
            Self::Away(_) => SourceFolder::Away,
            Self::Present(_) => SourceFolder::Present,
            Self::NotAsked | Self::Unknown => return None,
        };
        Some(RefusalFact::new(refusal::SOURCE_FOLDER_FACT, folder.code()))
    }
}

/// What the failed reads of one round, the jobs a pass names for reading,
/// share of the library folders: the roots are read once, and a root found
/// there is looked at once. Readers that ask at the same time wait for one
/// answer. Neither a failure nor a root found away is kept: the next to ask
/// asks anew. It goes with the round.
#[derive(Default)]
pub(super) struct RoundRoots {
    roots: OnceCell<Vec<PathBuf>>,
    there: std::sync::Mutex<HashMap<PathBuf, Arc<OnceCell<()>>>>,
}

impl RoundRoots {
    /// The library root holding the file at `source`, if one does.
    async fn holding(&self, app: &AppUseCase, source: &Path) -> crate::AppResult<Option<PathBuf>> {
        let roots = self.roots.get_or_try_init(|| app.library_roots()).await?;
        Ok(crate::fs_safety::most_specific_containing_root(
            source, roots,
        ))
    }

    /// Whether `root` is there, by `look` unless it was found there before.
    async fn is_there(&self, root: &Path, look: impl Future<Output = bool>) -> bool {
        let known = self
            .there
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .entry(root.to_path_buf())
            .or_default()
            .clone();
        known
            .get_or_try_init(|| async { if look.await { Ok(()) } else { Err(()) } })
            .await
            .is_ok()
    }
}

/// Whether `reason` says a queued job's plan waits to be made.
pub(super) fn is_source_wait(reason: Option<&StoredTranscodeReason>) -> bool {
    reason
        .and_then(StoredTranscodeReason::known)
        .and_then(PlanWait::of)
        .is_some()
}

/// How a source stands that stays unreadable in a folder that is there, after
/// a try that found `root`: `before` is how it stood at the last try.
fn unreadable_after(
    root: &SourceRoot,
    before: Option<TranscodeSourceUnreadable>,
    now: DateTime<Utc>,
) -> Option<TranscodeSourceUnreadable> {
    match root {
        SourceRoot::Away(_) => None,
        SourceRoot::Present(_) | SourceRoot::NotAsked => {
            let (since, tries) = before.map_or((now, 0), |before| (before.since, before.tries));
            Some(TranscodeSourceUnreadable {
                since,
                tries: tries.saturating_add(1),
            })
        }
        SourceRoot::Unknown => before,
    }
}

/// Whether a job is no longer kept for its unreadable source.
fn given_up(unreadable: &TranscodeSourceUnreadable, now: DateTime<Utc>) -> bool {
    unreadable.tries >= UNREADABLE_TRIES && unreadable.since + UNREADABLE_LIMIT <= now
}

/// When the job of an unreadable source ends at the earliest: when the limit
/// has passed and the tries still missing were made, each after its wait.
/// `attempts` tries in a row failed before the one at `now`, and `first` is
/// the wait after the first.
fn give_up_at(
    unreadable: &TranscodeSourceUnreadable,
    attempts: u32,
    first: std::time::Duration,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let missing = UNREADABLE_TRIES.saturating_sub(unreadable.tries);
    let waits: std::time::Duration = (1..=missing)
        .map(|next| retry_after(first, attempts.saturating_add(next)))
        .sum();
    let tried = now + chrono::Duration::from_std(waits).unwrap_or_default();
    tried.max(unreadable.since + UNREADABLE_LIMIT)
}

fn rfc3339(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Whether the library root `root` lists an entry: one bounded look.
async fn root_lists(root: &Path) -> bool {
    matches!(
        crate::disk::Disk::process()
            .has_entries(root.to_path_buf())
            .await,
        Ok(true)
    )
}

/// The facts of a waiting job with its next try and its tries set anew.
fn with_next_try(
    mut facts: Vec<RefusalFact>,
    retry_at: DateTime<Utc>,
    attempts: u32,
) -> Vec<RefusalFact> {
    facts.retain(|fact| {
        fact.key != refusal::RETRY_AT_FACT && fact.key != refusal::SOURCE_ATTEMPTS_FACT
    });
    facts.push(RefusalFact::new(refusal::RETRY_AT_FACT, rfc3339(retry_at)));
    facts.push(RefusalFact::new(
        refusal::SOURCE_ATTEMPTS_FACT,
        attempts.to_string(),
    ));
    facts
}

impl AppUseCase {
    async fn library_roots(&self) -> crate::AppResult<Vec<PathBuf>> {
        Ok(self
            .all_library_root_folders()
            .await?
            .iter()
            .map(|root| stored_path_to_path_buf(&root.path))
            .collect())
    }

    /// The library root holding the file at `source`, if one does.
    pub(super) async fn library_root_of(&self, source: &Path) -> crate::AppResult<Option<PathBuf>> {
        RoundRoots::default().holding(self, source).await
    }

    /// Whether `root`, the library root of a source that could not be read,
    /// is there: one look a round, and a new one while the root is held as
    /// away, whose wait the answer decides.
    async fn source_root_is_there(&self, root: &Path, round: &RoundRoots) -> bool {
        let queue = self.transcode_queue();
        let look = async {
            #[cfg(test)]
            {
                queue.scratch_waits().root_looks += 1;
            }
            root_lists(root).await
        };
        let held = queue.scratch_waits().source_roots.contains_key(root);
        if held {
            look.await
        } else {
            round.is_there(root, look).await
        }
    }

    /// Where the library root of the file at `source` stands after a read
    /// that failed with `cause`: one bounded look at the root, taken only
    /// after such a read and shared by the reads of `round`.
    pub(super) async fn source_root(
        &self,
        source: &str,
        cause: MediaSourceUnreadableCause,
        round: &RoundRoots,
    ) -> SourceRoot {
        match cause {
            MediaSourceUnreadableCause::Changed => return SourceRoot::NotAsked,
            MediaSourceUnreadableCause::ReadersBusy => return SourceRoot::Unknown,
            MediaSourceUnreadableCause::Missing
            | MediaSourceUnreadableCause::Unreachable
            | MediaSourceUnreadableCause::TimedOut
            | MediaSourceUnreadableCause::PermissionDenied
            | MediaSourceUnreadableCause::Io => {}
        }
        let source = stored_path_to_path_buf(source);
        match round.holding(self, &source).await {
            Ok(Some(root)) if self.source_root_is_there(&root, round).await => {
                SourceRoot::Present(root)
            }
            Ok(Some(root)) => SourceRoot::Away(root),
            Ok(None) => SourceRoot::NotAsked,
            Err(error) => {
                warn!(error = %error, "could not read the library folders of a transcode's source");
                SourceRoot::Unknown
            }
        }
    }

    /// Keep a queued job whose source could not be read, and try it again
    /// later: one write of what it waits for. With its library root away, no
    /// other job under that root is tried before then. A source unreadable
    /// for [`UNREADABLE_LIMIT`] and [`UNREADABLE_TRIES`] tries in a root that
    /// is there ends its job.
    pub(super) async fn wait_for_source(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        unreadable: &MediaSourceUnreadable,
        root: SourceRoot,
    ) {
        warn!(job_id = %job.id, cause = unreadable.cause.code(), error = %unreadable.message, "a queued transcode's source could not be read; the job is tried again later");
        let queue = self.transcode_queue();
        if let SourceRoot::Present(root) = &root {
            queue.library_root_listed(root);
        }
        let now = Utc::now();
        let before = job.ledger.plan_delay.get_or_insert_default();
        let unreadable_now = unreadable_after(&root, before.unreadable, now);
        let first = self.placement_retry_first();
        let give_up_at = unreadable_now
            .as_ref()
            .map(|unreadable| give_up_at(unreadable, before.attempts, first, now));
        before.unreadable = unreadable_now;
        let mut facts = vec![unreadable.fact()];
        facts.extend(root.fact());
        let tried = !matches!(root, SourceRoot::Unknown);
        if tried && unreadable_now.is_some_and(|unreadable| given_up(&unreadable, now)) {
            queue.end_job_source_wait(&job);
            let ended = self
                .end_transcode_job_quietly(
                    state,
                    &job.id,
                    TranscodeJobState::Refused,
                    Some(refusal::JobReason::SourceUnreadable.into()),
                    facts.clone(),
                    None,
                    "the source could not be read for a day although its library folder is there",
                )
                .await;
            match ended {
                Ok(()) => return,
                Err(error) => {
                    warn!(job_id = %job.id, error = %error, "could not end a transcode whose source stays unreadable");
                }
            }
        }
        if let Some(at) = give_up_at {
            facts.push(RefusalFact::new(
                refusal::SOURCE_GIVE_UP_AT_FACT,
                rfc3339(at),
            ));
        }
        let away = match root {
            SourceRoot::Away(root) => Some(root),
            SourceRoot::Present(_) | SourceRoot::NotAsked | SourceRoot::Unknown => None,
        };
        // Tried as the limit ends, not up to an hour after it.
        let latest = give_up_at
            .filter(|at| *at > now)
            .and_then(|at| (at - now).to_std().ok());
        self.wait_to_try_again(state, job, PlanWait::ForSource, facts, away, latest)
            .await;
    }

    /// Keep a queued job whose plan Scryer failed to make, and try it again
    /// later.
    pub(super) async fn wait_to_plan(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
        error: &AppError,
    ) {
        warn!(job_id = %job.id, error = %error, "could not plan a queued transcode; the job is tried again later");
        self.wait_to_try_again(state, job, PlanWait::ToPlan, Vec::new(), None, None)
            .await;
    }

    async fn wait_to_try_again(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        waiting_for: PlanWait,
        facts: Vec<RefusalFact>,
        away: Option<PathBuf>,
        latest: Option<std::time::Duration>,
    ) {
        let queue = self.transcode_queue();
        let first = self.placement_retry_first();
        let now = Instant::now();
        let tried = job
            .ledger
            .plan_delay
            .as_ref()
            .map_or(0, |delay| delay.attempts);
        let held = away.as_ref().and_then(|root| {
            queue
                .scratch_waits()
                .source_roots
                .get(root)
                .map(|wait| (wait.due, wait.attempts))
        });
        let (due, attempts) = match held {
            // Another reader found the root away in the same outage: one
            // wait serves both.
            Some((due, attempts)) if due > now => (due, attempts),
            held => {
                let attempts = tried
                    .max(held.map_or(0, |(_, attempts)| attempts))
                    .saturating_add(1);
                let after = retry_after(first, attempts);
                let after = latest.map_or(after, |latest| after.min(latest));
                (now + after, attempts)
            }
        };
        let job_id = job.id.clone();
        let source = stored_path_to_path_buf(&job.source_path);
        self.hold_wait(|waits| {
            waits.sources.insert(
                job_id.clone(),
                SourceWait {
                    due,
                    waiting_for,
                    source,
                },
            );
            if let Some(root) = away {
                waits.source_roots.insert(root, RootWait { due, attempts });
            }
        });
        let retry_at = Utc::now()
            + chrono::Duration::from_std(due.saturating_duration_since(now)).unwrap_or_default();
        job.ledger.plan_delay.get_or_insert_default().attempts = attempts;
        job.reason = Some(waiting_for.reason().into());
        job.reason_facts = with_next_try(facts, retry_at, attempts);
        job.detail = None;
        // The wait stands in memory when it cannot be stored: after a
        // restart the job is tried at once either way.
        if let Err(error) = self.store_transcode_job(state, job).await {
            warn!(job_id = %job_id, error = %error, "could not store what a queued transcode waits for");
        }
        self.note_transcode_waiting(state, &job_id, waiting_for.reason())
            .await;
        queue.note_waiting_changed();
    }

    /// End the waits that are over: a library root's when one look at it
    /// finds it back, and a job's when its time has come. A root still away
    /// waits longer, and so do the jobs that found it so. Returns whether a
    /// wait ended, so the dispatcher has something to do.
    pub(super) async fn recheck_source_waits(&self) -> bool {
        let queue = self.transcode_queue();
        let now = Instant::now();
        let due: Vec<PathBuf> = queue
            .scratch_waits()
            .source_roots
            .iter()
            .filter(|(_, wait)| wait.due <= now)
            .map(|(root, _)| root.clone())
            .collect();
        let looks = due.into_iter().map(|root| async move {
            let lists = root_lists(&root).await;
            (root, lists)
        });
        let mut ended = false;
        for (root, lists) in futures_util::future::join_all(looks).await {
            if lists {
                info!(root = %root.display(), "a library folder is back; the transcodes waiting for it go on");
                ended |= queue.end_root_wait(&root);
            } else {
                self.extend_root_wait(&root).await;
            }
        }
        queue.scratch_waits().end_due_sources(now) || ended
    }

    /// The library root `root` is still away: it is looked at again later,
    /// and the jobs that found it so say when, in one write. Without a
    /// queued job under it the wait goes.
    async fn extend_root_wait(&self, root: &Path) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let wanted = state.jobs.values().any(|job| {
            job.state == TranscodeJobState::Queued
                && job.subject.media_file_id().is_some()
                && stored_path_to_path_buf(&job.source_path).starts_with(root)
        });
        let now = Instant::now();
        let (after, attempts, told) = {
            let first = self.placement_retry_first();
            let mut waits = queue.scratch_waits();
            if !wanted {
                waits.source_roots.remove(root);
                return;
            }
            let Some(wait) = waits.source_roots.get_mut(root) else {
                return;
            };
            wait.attempts = wait.attempts.saturating_add(1);
            let after = retry_after(first, wait.attempts);
            wait.due = now + after;
            let (due, attempts) = (wait.due, wait.attempts);
            let mut told = HashSet::new();
            for (job_id, wait) in &mut waits.sources {
                if wait.waiting_for == PlanWait::ForSource && wait.source.starts_with(root) {
                    wait.due = due;
                    told.insert(job_id.clone());
                }
            }
            (after, attempts, told)
        };
        let retry_at = Utc::now() + chrono::Duration::from_std(after).unwrap_or_default();
        let mut jobs = Vec::with_capacity(told.len());
        for job_id in told {
            let Some(job) = state
                .jobs
                .get(&job_id)
                .filter(|job| job.state == TranscodeJobState::Queued)
            else {
                continue;
            };
            let mut job = job.clone();
            job.ledger.plan_delay = Some(TranscodePlanDelay {
                attempts,
                unreadable: None,
            });
            job.reason_facts =
                with_next_try(std::mem::take(&mut job.reason_facts), retry_at, attempts);
            jobs.push(job);
        }
        if jobs.is_empty() {
            return;
        }
        if let Err(error) = self.store_transcode_jobs(&mut state, jobs).await {
            warn!(root = %root.display(), error = %error, "could not store what queued transcodes wait for");
        }
        queue.note_waiting_changed();
    }

    /// End every wait for a source as if its time had come.
    #[cfg(test)]
    pub(crate) async fn end_source_waits_now(&self) {
        {
            let queue = self.transcode_queue();
            let mut waits = queue.scratch_waits();
            let now = Instant::now();
            for wait in waits.sources.values_mut() {
                wait.due = now;
            }
            for wait in waits.source_roots.values_mut() {
                wait.due = now;
            }
        }
        self.recheck_source_waits().await;
    }
}

impl super::ScratchWaits {
    /// End the jobs' waits that are over at `now`; whether any was.
    fn end_due_sources(&mut self, now: Instant) -> bool {
        let before = self.sources.len();
        self.sources.retain(|_, wait| wait.due > now);
        self.sources.len() < before
    }

    /// Whether a job or a library root waits for its next try.
    pub(super) fn sources_wait(&self) -> bool {
        !self.sources.is_empty() || !self.source_roots.is_empty()
    }
}

impl super::TranscodeQueue {
    /// The jobs and library roots that wait before a source is read again:
    /// the roots found away, and those a read under them hangs in.
    pub(super) fn source_holds(&self) -> SourceHolds {
        let hung: Vec<PathBuf> = self
            .source_reads()
            .hung_in()
            .map(Path::to_path_buf)
            .collect();
        let waits = self.scratch_waits();
        SourceHolds {
            jobs: waits
                .sources
                .iter()
                .map(|(id, wait)| (id.clone(), wait.waiting_for))
                .collect(),
            roots: waits.source_roots.keys().cloned().chain(hung).collect(),
        }
    }

    /// What [`SourceHolds::reason_for`] says of `job`, for one job: nothing
    /// is copied, and only the held folders are gone through.
    pub(super) fn source_hold_of(&self, job: &TranscodeJob) -> Option<PlanWait> {
        let source = {
            let waits = self.scratch_waits();
            if let Some(wait) = waits.sources.get(&job.id) {
                return Some(wait.waiting_for);
            }
            let source = library_source(job)?;
            if waits
                .source_roots
                .keys()
                .any(|root| source.starts_with(root))
            {
                return Some(PlanWait::ForSource);
            }
            source
        };
        self.source_reads()
            .hangs_over(&source)
            .then_some(PlanWait::ForSource)
    }

    /// End the wait of the library root `root`, which lists its entries, and
    /// of the jobs that found it away; whether it waited.
    fn end_root_wait(&self, root: &Path) -> bool {
        let mut waits = self.scratch_waits();
        if waits.source_roots.remove(root).is_none() {
            return false;
        }
        waits.sources.retain(|_, wait| {
            wait.waiting_for != PlanWait::ForSource || !wait.source.starts_with(root)
        });
        true
    }

    /// The library root `root` was just listed: the jobs waiting for it go
    /// on. Costs one look in memory when nothing waits.
    pub(crate) fn library_root_listed(&self, root: &Path) {
        if self.end_root_wait(root) {
            info!(root = %root.display(), "a library folder is back; the transcodes waiting for it go on");
            self.ring();
        }
    }

    /// Forget the wait of `job` alone.
    pub(super) fn end_job_source_wait(&self, job: &TranscodeJob) {
        self.scratch_waits().sources.remove(&job.id);
    }

    /// Forget the wait of `job` and of the library root its source is
    /// under: the source was read.
    pub(super) fn end_source_wait(&self, job: &TranscodeJob) {
        let source = stored_path_to_path_buf(&job.source_path);
        let roots: Vec<PathBuf> = {
            let mut waits = self.scratch_waits();
            waits.sources.remove(&job.id);
            waits
                .source_roots
                .keys()
                .filter(|root| source.starts_with(root))
                .cloned()
                .collect()
        };
        for root in roots {
            self.library_root_listed(&root);
        }
    }

    /// Someone asked for `job` now: its own wait goes, and a library root it
    /// waits for is looked at again at once.
    pub(super) fn try_source_now(&self, job: &TranscodeJob) {
        let source = stored_path_to_path_buf(&job.source_path);
        let look = {
            let mut waits = self.scratch_waits();
            waits.sources.remove(&job.id);
            let now = Instant::now();
            let mut look = false;
            for (root, wait) in &mut waits.source_roots {
                if source.starts_with(root) {
                    wait.due = now;
                    look = true;
                }
            }
            look
        };
        if look {
            self.scratch_recheck.notify_one();
        }
    }

    /// Hold the library root `root` as one found away.
    #[cfg(test)]
    pub(crate) fn note_root_away(&self, root: &Path) {
        self.scratch_waits().source_roots.insert(
            root.to_path_buf(),
            RootWait {
                due: Instant::now() + std::time::Duration::from_secs(3_600),
                attempts: 1,
            },
        );
    }

    /// Hold `job` alone, waiting for `waiting_for`.
    #[cfg(test)]
    pub(crate) fn note_job_waits(&self, job: &TranscodeJob, waiting_for: PlanWait) {
        self.scratch_waits().sources.insert(
            job.id.clone(),
            SourceWait {
                due: Instant::now() + std::time::Duration::from_secs(3_600),
                waiting_for,
                source: stored_path_to_path_buf(&job.source_path),
            },
        );
    }

    /// What `job` waits for: as asked for it alone, and as a pass over all
    /// jobs is told.
    #[cfg(test)]
    pub(crate) fn source_hold_alone_and_in_a_pass(
        &self,
        job: &TranscodeJob,
    ) -> (Option<PlanWait>, Option<PlanWait>) {
        (
            self.source_hold_of(job),
            self.source_holds().reason_for(job),
        )
    }

    /// How many looks failed reads took at their library roots.
    #[cfg(test)]
    pub(crate) fn root_looks(&self) -> u64 {
        self.scratch_waits().root_looks
    }

    /// How often each library root was found away in a row.
    #[cfg(test)]
    pub(crate) fn roots_away(&self) -> Vec<(PathBuf, u32)> {
        self.scratch_waits()
            .source_roots
            .iter()
            .map(|(root, wait)| (root.clone(), wait.attempts))
            .collect()
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    use super::super::placement_wait::PLACEMENT_RETRY_FIRST;
    use super::super::source_analysis::QUEUED_ANALYSIS_LIMIT;

    fn unreadable(since: DateTime<Utc>, tries: u32) -> TranscodeSourceUnreadable {
        TranscodeSourceUnreadable { since, tries }
    }

    /// Only a source that stays unreadable in a folder that is there counts
    /// towards the limit; an outage starts the count over.
    #[test]
    fn an_unreadable_source_counts_only_while_its_folder_is_there() {
        let now = Utc::now();
        let earlier = now - chrono::Duration::hours(3);
        let root = PathBuf::from("/synthetic-library");
        let present = SourceRoot::Present(root.clone());
        let before = Some(unreadable(earlier, 4));
        for (found, before, after) in [
            (&present, None, Some(unreadable(now, 1))),
            (&present, before, Some(unreadable(earlier, 5))),
            (&SourceRoot::NotAsked, before, Some(unreadable(earlier, 5))),
            (&SourceRoot::Unknown, before, before),
            (&SourceRoot::Unknown, None, None),
            (&SourceRoot::Away(root.clone()), before, None),
        ] {
            assert_eq!(unreadable_after(found, before, now), after, "{found:?}");
        }
    }

    /// One failed try, a day and an hour in which nothing was tried, and one
    /// more failed try end no job, and it says a later time.
    #[test]
    fn time_without_tries_does_not_give_a_source_up() {
        let start = Utc::now();
        let present = SourceRoot::Present(PathBuf::from("/synthetic-library"));
        let first = unreadable_after(&present, None, start).expect("counted");
        assert!(!given_up(&first, start));
        assert_eq!(
            give_up_at(&first, 0, PLACEMENT_RETRY_FIRST, start),
            start + UNREADABLE_LIMIT
        );

        let later = start + chrono::Duration::hours(25);
        let second = unreadable_after(&present, Some(first), later).expect("counted");
        assert_eq!(second, unreadable(start, 2));
        assert!(!given_up(&second, later));
        assert!(
            give_up_at(&second, 1, PLACEMENT_RETRY_FIRST, later)
                > later + chrono::Duration::hours(17)
        );
    }

    /// A root found there is looked at once a round; one found away, or whose
    /// look failed, is looked at again by the next to ask.
    #[tokio::test]
    async fn a_round_keeps_only_that_a_root_is_there() {
        let round = RoundRoots::default();
        let looks = std::cell::Cell::new(0);
        let look = |found: bool| {
            let looks = &looks;
            async move {
                looks.set(looks.get() + 1);
                found
            }
        };
        let (one, other) = (Path::new("/synthetic-one"), Path::new("/synthetic-other"));
        assert!(!round.is_there(one, look(false)).await);
        assert!(round.is_there(one, look(true)).await);
        assert_eq!(looks.get(), 2);
        assert!(round.is_there(one, look(false)).await);
        assert_eq!(looks.get(), 2, "shared");
        assert!(!round.is_there(other, look(false)).await);
        assert_eq!(looks.get(), 3, "each root for itself");
    }

    /// Both the day and the tries are asked for.
    #[test]
    fn a_source_is_given_up_after_a_day_and_enough_tries() {
        let now = Utc::now();
        let day_ago = now - UNREADABLE_LIMIT;
        assert!(given_up(&unreadable(day_ago, UNREADABLE_TRIES), now));
        assert!(!given_up(&unreadable(day_ago, UNREADABLE_TRIES - 1), now));
        let less = day_ago + chrono::Duration::seconds(1);
        assert!(!given_up(&unreadable(less, u32::MAX), now));
    }

    /// The tries asked for take most of a day of waits, and a day of tries
    /// without a break makes them however long each read takes.
    #[test]
    fn the_tries_asked_for_span_about_a_day_of_waits() {
        let wait = |tries| retry_after(PLACEMENT_RETRY_FIRST, tries);
        let waits: std::time::Duration = (1..UNREADABLE_TRIES).map(wait).sum();
        assert!(waits >= std::time::Duration::from_secs(18 * 3_600));
        let slowest: std::time::Duration = (1..UNREADABLE_TRIES)
            .map(|tries| wait(tries) + QUEUED_ANALYSIS_LIMIT)
            .sum();
        assert!(slowest <= UNREADABLE_LIMIT.to_std().unwrap());
    }
}
