//! A disc's menu fetched ahead of its read: once a disc is inspected, its
//! worker is asked for the menu. It reads the menu's files from the disc,
//! decrypted with the installed MakeMKV where they are encrypted, draws the
//! pages from them and sends those, which are kept as the import's menu
//! ([`super::menu_pages`]). The same pass then samples the disc's titles,
//! where its worker can ([`super::early_previews`]); the menu is kept as soon
//! as it came, not only once those did.
//!
//! A fetch holds the drive, so everything else that wants the drive stops it
//! first ([`MenuFetches::stop_on`]): a read is never kept waiting past the
//! worker letting go of the drive. How a fetch ended is kept on the import
//! as an [`OpticalMenuFetch`]; none of its ends touches the read.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
#[cfg(feature = "runtime-media-analysis")]
use std::path::Path;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use scryer_domain::{
    OpticalEarlyPreviewsEnd, OpticalIoFaultKind, OpticalMenuFetch, OpticalReadCause,
};
use scryer_transcode_link::menu_clips::{MenuClipsFault, MenuClipsReason};
use tokio_util::sync::CancellationToken;

use super::menu_pages::{OpticalMenuPagesFault, OpticalMenuPagesState};
use super::records::lock;
use super::refusal::{DriveRequestError, PassReason};
use crate::AppUseCase;

/// How the fetch a worker reported a fault for ended.
pub fn faulted_fetch(reason: &MenuClipsReason) -> OpticalMenuFetch {
    let fault = match reason {
        MenuClipsReason::Known(fault) => *fault,
        MenuClipsReason::Unknown(code) => {
            tracing::warn!(
                code,
                "a worker fetched no menu for a reason this build does not know"
            );
            return OpticalMenuFetch::Failed;
        }
    };
    match fault {
        MenuClipsFault::NoRegistration => OpticalMenuFetch::NoRegistration,
        MenuClipsFault::NotSupported => OpticalMenuFetch::NotSupported,
        MenuClipsFault::LibraryMissing => OpticalMenuFetch::LibraryMissing,
        MenuClipsFault::LibraryNotLoaded => OpticalMenuFetch::LibraryNotLoaded,
        MenuClipsFault::OpenFailed => OpticalMenuFetch::OpenFailed,
        MenuClipsFault::TimedOut => OpticalMenuFetch::TimedOut,
        MenuClipsFault::Stalled => OpticalMenuFetch::Stalled,
        MenuClipsFault::ClipNotFound => OpticalMenuFetch::ClipNotFound,
        MenuClipsFault::DecryptFailed => OpticalMenuFetch::DecryptFailed,
        MenuClipsFault::Scrambled => OpticalMenuFetch::Scrambled,
        MenuClipsFault::DiscUnreadable => OpticalMenuFetch::DiscUnreadable,
        MenuClipsFault::TooLarge => OpticalMenuFetch::TooLarge,
        MenuClipsFault::NoRoom => OpticalMenuFetch::NoRoom,
        MenuClipsFault::NoMenu => OpticalMenuFetch::NoMenu,
        MenuClipsFault::DriveBusy => OpticalMenuFetch::DriveBusy,
        MenuClipsFault::HelperFailed => OpticalMenuFetch::HelperFailed,
    }
}

/// What a worker made of a disc's menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchedMenu {
    /// How its report says its work ended; `None` while only the pages came,
    /// which tell it themselves.
    pub state: Option<OpticalMenuPagesState>,
    /// The pages, one frame of [`scryer_transcode_link::menu_pages`] of at
    /// most that contract's size; `None` when there are none.
    pub pages: Option<Bytes>,
    /// Without pages, what failed and at which file, where its worker told.
    pub cause: Option<Box<OpticalReadCause>>,
}

/// What the pass that fetches a disc's menu brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuAnswer {
    pub menu: Result<FetchedMenu, MenuFetchEnd>,
    /// How its work on the titles' early previews ended; `None` when it was
    /// not asked for them, or said nothing of them.
    pub previews: Option<OpticalEarlyPreviewsEnd>,
}

impl From<Result<FetchedMenu, MenuFetchEnd>> for MenuAnswer {
    fn from(menu: Result<FetchedMenu, MenuFetchEnd>) -> Self {
        Self {
            menu,
            previews: None,
        }
    }
}

impl From<OpticalMenuFetch> for MenuAnswer {
    fn from(outcome: OpticalMenuFetch) -> Self {
        Self::from(Err(outcome.into()))
    }
}

/// How a fetch ended whose request of the drive failed before the worker
/// told of the menu itself.
pub fn refused_fetch(error: DriveRequestError) -> OpticalMenuFetch {
    match error {
        DriveRequestError::DriveBusy | DriveRequestError::Pass(PassReason::WorkerBusy) => {
            OpticalMenuFetch::DriveBusy
        }
        DriveRequestError::Pass(PassReason::DiscUnreadable) => OpticalMenuFetch::DiscUnreadable,
        DriveRequestError::DiscCopyProtected => OpticalMenuFetch::Scrambled,
        DriveRequestError::Pass(PassReason::ReaderUnavailable) => OpticalMenuFetch::NotSupported,
        DriveRequestError::Pass(PassReason::WorkerFfmpegUnsupported) => {
            OpticalMenuFetch::WorkerFfmpegUnsupported
        }
        DriveRequestError::Pass(_)
        | DriveRequestError::DriveNotFound
        | DriveRequestError::DrivePermissionDenied
        | DriveRequestError::TitlesModeUnavailable
        | DriveRequestError::UploadVerificationFailed => OpticalMenuFetch::Failed,
    }
}

/// How a fetch ended, and why where its worker told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuFetchEnd {
    pub outcome: OpticalMenuFetch,
    /// How the worker's work on the menu's pages ended, when it told that too.
    pub state: Option<OpticalMenuPagesState>,
    /// What ended the fetch and its facts.
    pub cause: Option<Box<OpticalReadCause>>,
}

impl From<OpticalMenuFetch> for MenuFetchEnd {
    fn from(outcome: OpticalMenuFetch) -> Self {
        Self {
            outcome,
            state: None,
            cause: None,
        }
    }
}

impl MenuFetchEnd {
    /// The end of a fetch that brought no pages: `told` is what its worker
    /// said of the menu's files, `state` of its pages. The files come first,
    /// for without them no page is made; only a menu that needs none of them
    /// has its pages tell more.
    pub fn without_pages(
        told: Option<OpticalMenuFetch>,
        state: Option<OpticalMenuPagesState>,
        cause: Option<OpticalReadCause>,
    ) -> Self {
        let outcome = match (told, &state) {
            (Some(OpticalMenuFetch::NoMenu) | None, Some(state)) => pageless(state),
            (Some(told), _) => told,
            (None, None) => OpticalMenuFetch::Failed,
        };
        let refused_by_drive = cause
            .as_ref()
            .and_then(|cause| cause.navigation?.io)
            .is_some_and(|io| io.kind == OpticalIoFaultKind::CopyProtected);
        Self {
            outcome: if refused_by_drive {
                copy_protected(outcome)
            } else {
                outcome
            },
            state,
            cause: cause.map(Box::new),
        }
    }
}

/// How a fetch ended whose worker made no page of the menu.
fn pageless(state: &OpticalMenuPagesState) -> OpticalMenuFetch {
    match state {
        OpticalMenuPagesState::Failed(OpticalMenuPagesFault::NoMenu) => OpticalMenuFetch::NoMenu,
        OpticalMenuPagesState::Failed(_)
        | OpticalMenuPagesState::Complete
        | OpticalMenuPagesState::Partial(_)
        | OpticalMenuPagesState::Unknown(_) => OpticalMenuFetch::Undrawable,
    }
}

/// `outcome` where the drive kept back what copy protection covers. An end
/// that names something else to put right stays.
fn copy_protected(outcome: OpticalMenuFetch) -> OpticalMenuFetch {
    match outcome {
        OpticalMenuFetch::OpenFailed
        | OpticalMenuFetch::ClipNotFound
        | OpticalMenuFetch::DecryptFailed
        | OpticalMenuFetch::Scrambled
        | OpticalMenuFetch::DiscUnreadable
        | OpticalMenuFetch::HelperFailed
        | OpticalMenuFetch::Undrawable
        | OpticalMenuFetch::Failed => OpticalMenuFetch::Scrambled,
        OpticalMenuFetch::Fetched
        | OpticalMenuFetch::NoRegistration
        | OpticalMenuFetch::NotSupported
        | OpticalMenuFetch::WorkerFfmpegUnsupported
        | OpticalMenuFetch::LibraryMissing
        | OpticalMenuFetch::LibraryNotLoaded
        | OpticalMenuFetch::TimedOut
        | OpticalMenuFetch::Stalled
        | OpticalMenuFetch::TooLarge
        | OpticalMenuFetch::NoRoom
        | OpticalMenuFetch::NoMenu
        | OpticalMenuFetch::DriveBusy
        | OpticalMenuFetch::DriveNeeded => outcome,
    }
}

/// What the worker of a running menu fetch does that takes long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuFetchPhase {
    /// It reads a protected menu from the disc.
    ReadingProtectedMenu,
}

/// How far a phase of a running menu fetch has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuFetchProgress {
    pub phase: MenuFetchPhase,
    /// The bytes it has, at most `total_bytes`.
    pub read_bytes: u64,
    /// The bytes it needs.
    pub total_bytes: u64,
}

impl MenuFetchProgress {
    pub fn new(phase: MenuFetchPhase, read_bytes: u64, total_bytes: u64) -> Self {
        Self {
            phase,
            read_bytes: read_bytes.min(total_bytes),
            total_bytes,
        }
    }
}

/// What is told of an import's menu fetch ahead of its read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuFetchStatus {
    /// Whether one runs now.
    pub running: bool,
    /// How far the long part the one that runs is in has come; `None` while
    /// it is in none.
    pub progress: Option<MenuFetchProgress>,
    /// How the last one ended; `None` when none ended.
    pub outcome: Option<OpticalMenuFetch>,
    /// Why, as its worker told it. Held only by the process the fetch ran
    /// in, for its most recent imports.
    pub cause: Option<OpticalReadCause>,
}

/// One fetch this process runs.
struct Fetch {
    worker_id: String,
    drive_id: String,
    /// The job its worker is asked under.
    job: String,
    /// What its worker told last.
    progress: Option<MenuFetchProgress>,
    /// The menu language it asked for.
    language: Option<&'static str>,
    /// Whether early previews of the titles may come of it.
    previews: bool,
    /// When its import was last announced for a still.
    still_told: Option<tokio::time::Instant>,
    cancel: CancellationToken,
    /// Cancelled once it no longer uses the drive.
    drive_free: CancellationToken,
}

/// The fetches this process runs, by import: at most one per drive.
#[derive(Default)]
pub struct MenuFetches(Mutex<HashMap<String, Fetch>>);

impl MenuFetches {
    /// Whether the menu of the import `id` is being fetched or kept.
    pub fn runs(&self, id: &str) -> bool {
        lock(&self.0).contains_key(id)
    }

    /// How far the fetch of the import `id` has come; the outer `None` when
    /// none runs.
    fn progress(&self, id: &str) -> Option<Option<MenuFetchProgress>> {
        lock(&self.0).get(id).map(|fetch| fetch.progress)
    }

    /// Note what `worker_id` told of the fetch it does as `job`: how far its
    /// long part has come, or `None` when it does something else. A part
    /// that is all done is over, though its worker may say so long before it
    /// tells of anything after it. Returns the fetch's import when that is
    /// news; a job no fetch here runs as is ignored.
    fn note_progress(
        &self,
        worker_id: &str,
        job: &str,
        progress: Option<MenuFetchProgress>,
    ) -> Option<String> {
        let progress = progress.filter(|progress| progress.read_bytes < progress.total_bytes);
        // At most one fetch per drive runs, so there are few to look through.
        let mut fetches = lock(&self.0);
        let (id, fetch) = fetches
            .iter_mut()
            .find(|(_, fetch)| fetch.job == job && fetch.worker_id == worker_id)?;
        let news = std::mem::replace(&mut fetch.progress, progress) != progress;
        news.then(|| id.clone())
    }

    /// Whether early previews of the import `id` may still come.
    pub(super) fn makes_previews(&self, id: &str) -> bool {
        lock(&self.0)
            .get(id)
            .is_some_and(|fetch| fetch.previews && !fetch.drive_free.is_cancelled())
    }

    /// The import whose disc `worker_id` works on as `job`; `None` once
    /// nothing more is taken of it.
    pub(super) fn import_of(&self, worker_id: &str, job: &str) -> Option<String> {
        self.asked_as(worker_id, job).map(|(id, _)| id)
    }

    /// [`Self::import_of`], with the menu language it was asked for in.
    fn asked_as(&self, worker_id: &str, job: &str) -> Option<(String, Option<&'static str>)> {
        lock(&self.0)
            .iter()
            .find(|(_, fetch)| fetch.job == job && fetch.worker_id == worker_id)
            .filter(|(_, fetch)| !fetch.cancel.is_cancelled() && !fetch.drive_free.is_cancelled())
            .map(|(id, fetch)| (id.clone(), fetch.language))
    }

    /// Whether a still of the import `id` that was just kept is announced:
    /// the first is, then one every [`super::early_previews::STILLS_TOLD_EVERY`].
    pub(super) fn still_to_tell(&self, id: &str) -> bool {
        let now = tokio::time::Instant::now();
        lock(&self.0).get_mut(id).is_some_and(|fetch| {
            let due = fetch.still_told.is_none_or(|told| {
                now.duration_since(told) >= super::early_previews::STILLS_TOLD_EVERY
            });
            if due {
                fetch.still_told = Some(now);
            }
            due
        })
    }

    /// Stop the fetch of the import `id`, when one runs.
    pub(crate) fn cancel(&self, id: &str) {
        if let Some(fetch) = lock(&self.0).get(id) {
            fetch.cancel.cancel();
        }
    }

    /// Stop any fetch on a drive and wait until it asked its worker to let
    /// the drive go, which it does as it is stopped. Returns whether one
    /// was using the drive.
    pub(crate) async fn stop_on(&self, worker_id: &str, drive_id: &str) -> bool {
        let using: Vec<CancellationToken> = lock(&self.0)
            .values()
            .filter(|fetch| {
                fetch.worker_id == worker_id
                    && fetch.drive_id == drive_id
                    && !fetch.drive_free.is_cancelled()
            })
            .map(|fetch| {
                fetch.cancel.cancel();
                fetch.drive_free.clone()
            })
            .collect();
        for free in &using {
            free.cancelled().await;
        }
        !using.is_empty()
    }
}

/// A fetch's place among those this process runs, until it is dropped.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
struct Running {
    fetches: Arc<MenuFetches>,
    id: String,
    job: String,
    cancel: CancellationToken,
    drive_free: CancellationToken,
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
impl Running {
    /// `None` when one of the import runs already.
    fn begin(
        fetches: &Arc<MenuFetches>,
        id: &str,
        worker_id: &str,
        drive_id: &str,
    ) -> Option<Self> {
        let (cancel, drive_free) = (CancellationToken::new(), CancellationToken::new());
        let job = super::navigation_job_id();
        match lock(&fetches.0).entry(id.to_owned()) {
            Entry::Occupied(_) => return None,
            Entry::Vacant(place) => place.insert(Fetch {
                worker_id: worker_id.to_owned(),
                drive_id: drive_id.to_owned(),
                job: job.clone(),
                progress: None,
                language: None,
                previews: true,
                still_told: None,
                cancel: cancel.clone(),
                drive_free: drive_free.clone(),
            }),
        };
        Some(Self {
            fetches: fetches.clone(),
            id: id.to_owned(),
            job,
            cancel,
            drive_free,
        })
    }

    fn note(&self, change: impl FnOnce(&mut Fetch)) {
        if let Some(fetch) = lock(&self.fetches.0).get_mut(&self.id) {
            change(fetch);
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.drive_free.cancel();
        lock(&self.fetches.0).remove(&self.id);
    }
}

impl AppUseCase {
    /// Whether the menu of an import is being fetched ahead of its read
    /// now, and how the last such fetch ended, for a caller who may see the
    /// import.
    pub async fn optical_menu_fetch(
        &self,
        actor: &scryer_domain::User,
        import_id: &str,
    ) -> crate::AppResult<MenuFetchStatus> {
        let row = self.optical_import(actor, import_id).await?;
        let running = self.runtime.imports.optical_menu_fetches.progress(&row.id);
        let kept = &self.runtime.imports.optical_previews.menu_fetch_causes;
        Ok(MenuFetchStatus {
            running: running.is_some(),
            progress: running.flatten(),
            outcome: row.menu_fetch,
            // One of another end is not this one's.
            cause: kept
                .get(&row.id)
                .filter(|(outcome, _)| Some(*outcome) == row.menu_fetch)
                .map(|(_, cause)| cause),
        })
    }

    /// Note how far the long part of the menu fetch `worker_id` does as `job`
    /// has come, `None` when it is in none, and announce its import when that
    /// is news. Kept in memory only, until the
    /// fetch ends.
    pub async fn optical_menu_fetch_progress(
        &self,
        worker_id: &str,
        job: &str,
        progress: Option<MenuFetchProgress>,
    ) {
        let fetches = &self.runtime.imports.optical_menu_fetches;
        if let Some(id) = fetches.note_progress(worker_id, job, progress) {
            self.announce_optical_import(&id).await;
        }
    }

    /// Keep the finished pages `worker_id` sent of the menu it fetches as
    /// `job`, behind the caller, while its pass goes on with the titles'
    /// early previews.
    pub fn keep_optical_menu_pages(&self, worker_id: &str, job: &str, pages: Bytes) {
        #[cfg(feature = "runtime-media-analysis")]
        {
            let fetches = &self.runtime.imports.optical_menu_fetches;
            let Some((import, language)) = fetches.asked_as(worker_id, job) else {
                return;
            };
            let menu = FetchedMenu {
                state: None,
                pages: Some(pages),
                cause: None,
            };
            let app = self.clone();
            self.transcode_queue().spawn_optical(async move {
                app.keep_optical_menu_brought(&import, language, menu).await;
            });
        }
        #[cfg(not(feature = "runtime-media-analysis"))]
        let _ = (worker_id, job, pages);
    }

    /// Stop a menu fetch on a drive something else needs, and wait until its
    /// worker let the drive go. Returns whether one was using it.
    pub(crate) async fn take_drive_from_menu_fetch(
        &self,
        worker_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> bool {
        let fetches = &self.runtime.imports.optical_menu_fetches;
        if !fetches.stop_on(worker_id, drive_id).await {
            return false;
        }
        self.drive_ready_after_read(worker_id, drive_id, generation)
            .await;
        true
    }
}

#[cfg(feature = "runtime-media-analysis")]
mod fetching {
    use super::*;
    use crate::optical::MENU_FETCH_DEADLINE;
    use crate::optical::early_previews;
    use crate::optical::menu::{self, OpticalDiscMenu};
    use crate::optical::menu_pages::receiving::keep_blocking;
    use scryer_domain::{
        OpticalDiscType, OpticalEarlyPreviewFault, OpticalImport, OpticalImportState,
        OpticalReadPhase,
    };

    /// What a fetch came to.
    enum Ended {
        /// How it ended, which the import keeps.
        Known(MenuFetchEnd),
        /// The process stops, the import ended, or the disc has no menu:
        /// there is nothing to tell.
        Untold,
    }

    /// Whether an import in `phase` leaves the drive to a menu fetch: its
    /// read has not begun, or has ended.
    fn leaves_drive(phase: OpticalReadPhase) -> bool {
        match phase {
            OpticalReadPhase::None | OpticalReadPhase::Ready | OpticalReadPhase::Failed => true,
            OpticalReadPhase::Navigating
            | OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::Queued
            | OpticalReadPhase::Reading
            | OpticalReadPhase::HeldForDisc
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Paused => false,
        }
    }

    impl AppUseCase {
        /// Fetch the menu of the import `row`, whose disc was just inspected
        /// at `generation`, behind the caller, unless it is being fetched. It
        /// counts as running when this returns, and until its pages are kept.
        pub(crate) fn fetch_optical_menu_ahead(&self, row: OpticalImport, generation: u64) {
            let Some(running) = Running::begin(
                &self.runtime.imports.optical_menu_fetches,
                &row.id,
                &row.worker_id,
                &row.drive_id,
            ) else {
                return;
            };
            let app = self.clone();
            self.transcode_queue()
                .spawn_optical_until(move |stop| async move {
                    let wanted = app.wants_early_previews(&row.id).await;
                    if !wanted {
                        running.note(|fetch| fetch.previews = false);
                    }
                    let (ended, previews) =
                        app.fetch_menu(&row, generation, wanted, &running, &stop).await;
                    if let Ended::Known(MenuFetchEnd { outcome, cause, .. }) = ended {
                        if wanted {
                            let end = previews.unwrap_or_else(|| early_previews::untold(outcome));
                            app.end_early_previews(&row.id, end).await;
                        }
                        tracing::info!(
                            optical_import_id = %row.id,
                            outcome = outcome.as_str(),
                            cause = cause.as_ref().map(|cause| cause.kind.code()),
                            "a disc's menu fetch ahead of its read ended"
                        );
                        let causes = &app.runtime.imports.optical_previews.menu_fetch_causes;
                        match cause {
                            Some(cause) => causes.put(&row.id, (outcome, *cause)),
                            None => causes.forget(&row.id),
                        }
                        if let Err(error) = app
                            .services
                            .workflow
                            .imports
                            .note_optical_menu_fetch(&row.id, outcome, chrono::Utc::now())
                            .await
                        {
                            tracing::warn!(optical_import_id = %row.id, error = %error, "could not record how a menu fetch ended");
                        }
                    }
                    drop(running);
                    app.announce_optical_import(&row.id).await;
                });
        }

        async fn fetch_menu(
            &self,
            row: &OpticalImport,
            generation: u64,
            previews: bool,
            running: &Running,
            stop: &CancellationToken,
        ) -> (Ended, Option<OpticalEarlyPreviewsEnd>) {
            let fetched = tokio::select! {
                biased;
                () = stop.cancelled() => return (Ended::Untold, None),
                () = running.cancel.cancelled() => Err(Ended::Known(OpticalMenuFetch::DriveNeeded.into())),
                fetched = tokio::time::timeout(MENU_FETCH_DEADLINE, self.ask_for_menu(row, generation, previews, running)) =>
                    fetched.unwrap_or(Err(Ended::Known(OpticalMenuFetch::TimedOut.into()))),
            };
            // Whatever comes now leaves the drive alone.
            running.drive_free.cancel();
            match fetched {
                Ok((MenuAnswer { menu, previews }, language)) => (
                    self.keep_fetched_menu(&row.id, menu, language).await,
                    previews,
                ),
                Err(ended) => (ended, None),
            }
        }

        /// Ask again for `menu`, the kept one of `row`, behind the caller when
        /// it was asked for in another language than the metadata language of
        /// now: once for each language, and only where the disc the import
        /// read is still in its drive and nothing reads it. The kept pages
        /// stay until others come.
        pub(in crate::optical) async fn ask_for_menu_in_language(
            &self,
            row: &OpticalImport,
            menu: &OpticalDiscMenu,
        ) {
            use scryer_transcode_link::checkin::DriveState;
            let language = self.optical_menu_language().await;
            if menu.pages.is_empty()
                || menu.asked_language.as_deref() == language
                || row.state != OpticalImportState::Open
                || !leaves_drive(row.read_phase)
                || self.runtime.imports.optical_menu_fetches.runs(&row.id)
                || self.optical_worker_lacks_ffmpeg(&row.worker_id)
                || self.transcode_worker_paused(&row.worker_id)
            {
                return;
            }
            let asked = &self.runtime.imports.optical_previews.menu_asked;
            if asked.get(&row.id) == Some(language) {
                return;
            }
            let Some((generation, DriveState::Ready)) =
                self.optical_drive_now(&row.worker_id, &row.drive_id)
            else {
                return;
            };
            asked.put(&row.id, language);
            self.fetch_optical_menu_ahead(row.clone(), generation);
        }

        /// The menu as the worker made it, or how its work on it ended without
        /// pages, and the menu language it was asked for in, with how its work
        /// on the titles' early previews ended where `previews` asks for them.
        /// Dropping the future has the worker let the drive go.
        async fn ask_for_menu(
            &self,
            row: &OpticalImport,
            generation: u64,
            previews: bool,
            running: &Running,
        ) -> Result<(MenuAnswer, Option<&'static str>), Ended> {
            let known = |outcome: OpticalMenuFetch| Err(Ended::Known(outcome.into()));
            match row.disc_type {
                Some(OpticalDiscType::BluRay | OpticalDiscType::Uhd | OpticalDiscType::Dvd) => {}
                // No disc of a kind that has a menu.
                None => return Err(Ended::Untold),
            }
            let Some(fingerprint) = row
                .disc_fingerprint
                .as_deref()
                .and_then(|hex| blake3::Hash::from_hex(hex).ok())
            else {
                return known(OpticalMenuFetch::Failed);
            };
            if self.optical_worker_lacks_ffmpeg(&row.worker_id) {
                return known(OpticalMenuFetch::WorkerFfmpegUnsupported);
            }
            // A paused worker takes nothing new, as one whose drive is in use.
            if self.transcode_worker_paused(&row.worker_id) {
                return known(OpticalMenuFetch::DriveBusy);
            }
            let connections = &self.services.config.transcode_worker_connections;
            let offered = connections
                .optical_workers()
                .into_iter()
                .find(|worker| worker.worker_id == row.worker_id)
                .and_then(|worker| worker.optical);
            let samples_titles = offered
                .as_ref()
                .is_some_and(|optical| optical.early_previews);
            if !offered.is_some_and(|optical| optical.menu_clips && optical.menu_pages) {
                return known(OpticalMenuFetch::NotSupported);
            }
            if self.transcode_scratch().is_none() {
                return known(OpticalMenuFetch::Failed);
            }
            // The inspection's own pass may not have let the drive go yet.
            if !self
                .drive_ready_after_read(&row.worker_id, &row.drive_id, generation)
                .await
            {
                return known(OpticalMenuFetch::DriveBusy);
            }
            // What took the drive since this fetch began looked for it
            // before it did, so it shows on the rows.
            let imports = &self.services.workflow.imports;
            match imports.optical_import_summary(&row.id).await {
                Ok(Some(now)) if now.state != OpticalImportState::Open => {
                    return Err(Ended::Untold);
                }
                Ok(Some(now)) if leaves_drive(now.read_phase) => {}
                Ok(Some(_)) => return known(OpticalMenuFetch::DriveNeeded),
                Ok(None) => return Err(Ended::Untold),
                Err(_) => return known(OpticalMenuFetch::Failed),
            }
            match imports
                .optical_drive_busy(&row.worker_id, &row.drive_id)
                .await
            {
                Ok(false) => {}
                Ok(true) => return known(OpticalMenuFetch::DriveNeeded),
                Err(_) => return known(OpticalMenuFetch::Failed),
            }
            let language = self.optical_menu_language().await;
            let previews_made = previews && samples_titles;
            running.note(|fetch| {
                fetch.language = language;
                fetch.previews = previews_made;
            });
            let mut answer = connections
                .optical_menu_clips(
                    &row.worker_id,
                    &running.job,
                    &row.drive_id,
                    generation,
                    *fingerprint.as_bytes(),
                    language,
                    previews_made,
                )
                .await;
            if previews && !samples_titles {
                answer.previews = Some(early_previews::failed(
                    OpticalEarlyPreviewFault::NotSupported,
                ));
            }
            Ok((answer, language))
        }

        /// Keep what the worker made of the menu, asked for in `language`,
        /// under the import's folder lock: its pages, or why it has none.
        async fn keep_fetched_menu(
            &self,
            id: &str,
            answer: Result<FetchedMenu, MenuFetchEnd>,
            language: Option<&'static str>,
        ) -> Ended {
            let (menu, end) = match answer {
                Ok(menu) => {
                    let end = match (&menu.pages, &menu.state) {
                        (Some(_), _) => OpticalMenuFetch::Fetched,
                        (None, Some(state)) => pageless(state),
                        (None, None) => OpticalMenuFetch::Undrawable,
                    };
                    let end = MenuFetchEnd {
                        cause: menu.cause.clone().filter(|_| menu.pages.is_none()),
                        ..end.into()
                    };
                    (menu, end)
                }
                Err(mut end) => {
                    let Some(state) = end.state.take() else {
                        return Ended::Known(end);
                    };
                    let menu = FetchedMenu {
                        state: Some(state),
                        pages: None,
                        cause: end.cause.clone(),
                    };
                    (menu, end)
                }
            };
            let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
                return Ended::Known(OpticalMenuFetch::Failed.into());
            };
            let previews = self.runtime.imports.optical_previews.clone();
            let folder_lock = previews.folders.lock(id).await;
            match self.optical_import_under_lock(id).await {
                Ok(row) if menu::is_ended(row.state) => return Ended::Untold,
                Ok(_) => {}
                Err(_) => return Ended::Known(OpticalMenuFetch::Failed.into()),
            }
            let import = id.to_owned();
            let kept = tokio::task::spawn_blocking(move || {
                let kept = keep_blocking(&previews, &scratch, &import, language, menu);
                drop(folder_lock);
                kept
            })
            .await;
            Ended::Known(match kept {
                Ok(Ok(_)) => end,
                Ok(Err(reason)) => {
                    tracing::warn!(
                        optical_import_id = id,
                        reason = reason.code(),
                        "a menu fetched ahead of its disc's read was not kept"
                    );
                    OpticalMenuFetch::Undrawable.into()
                }
                Err(_) => OpticalMenuFetch::Failed.into(),
            })
        }
    }
}

#[cfg(test)]
#[path = "early_menu_tests.rs"]
pub(super) mod tests;
