//! A disc's menu fetched ahead of its read: once a disc is inspected, its
//! worker is asked for the files the menu is drawn from, decrypted with the
//! installed MakeMKV where they are encrypted, and the menu is drawn from
//! them with the reader and renderer a read's own files go through.
//!
//! The clips are never files of a read. They are kept as the worker sent
//! them, one verified frame in [`MENU_CLIPS_FILE`], never looked up as an
//! arrived file, and removed by that name once the read's own files drew the
//! menu.
//!
//! A fetch holds the drive, so everything else that wants the drive stops it
//! first ([`MenuFetches::stop_on`]): a read is never kept waiting past the
//! worker letting go of the drive. How a fetch ended is kept on the import
//! as an [`OpticalMenuFetch`]; none of its ends touches the read.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use scryer_domain::OpticalMenuFetch;
use scryer_transcode_link::menu_clips::{MenuClipsFault, MenuClipsReason};
use tokio_util::sync::CancellationToken;

use super::folder;
use super::previews::OpticalPreviewRequest;
use super::records::lock;
use super::refusal::{DriveRequestError, OpticalReason, PassReason};
use crate::AppUseCase;
use crate::transcoding::jobs::{SourceExtent, TranscodeSource};

/// The menu's clips as their worker sent them, in the import's folder.
pub const MENU_CLIPS_FILE: &str = "menu-clips.bin";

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
        MenuClipsFault::OpenFailed => OpticalMenuFetch::OpenFailed,
        MenuClipsFault::TimedOut => OpticalMenuFetch::TimedOut,
        MenuClipsFault::ClipNotFound => OpticalMenuFetch::ClipNotFound,
        MenuClipsFault::DecryptFailed => OpticalMenuFetch::DecryptFailed,
        MenuClipsFault::Scrambled => OpticalMenuFetch::Scrambled,
        MenuClipsFault::DiscUnreadable => OpticalMenuFetch::DiscUnreadable,
        MenuClipsFault::TooLarge => OpticalMenuFetch::TooLarge,
        MenuClipsFault::NoMenu => OpticalMenuFetch::NoMenu,
        MenuClipsFault::DriveBusy => OpticalMenuFetch::DriveBusy,
        MenuClipsFault::HelperFailed => OpticalMenuFetch::HelperFailed,
    }
}

/// How a fetch ended whose request of the drive failed before the worker
/// told of the clips themselves.
pub fn refused_fetch(error: DriveRequestError) -> OpticalMenuFetch {
    match error {
        DriveRequestError::DriveBusy | DriveRequestError::Pass(PassReason::WorkerBusy) => {
            OpticalMenuFetch::DriveBusy
        }
        DriveRequestError::Pass(PassReason::DiscUnreadable) => OpticalMenuFetch::DiscUnreadable,
        DriveRequestError::Pass(PassReason::ReaderUnavailable) => OpticalMenuFetch::NotSupported,
        DriveRequestError::Pass(_)
        | DriveRequestError::DriveNotFound
        | DriveRequestError::DrivePermissionDenied
        | DriveRequestError::TitlesModeUnavailable
        | DriveRequestError::UploadVerificationFailed => OpticalMenuFetch::Failed,
    }
}

/// One fetch this process runs.
struct Fetch {
    worker_id: String,
    drive_id: String,
    cancel: CancellationToken,
    /// Cancelled once it no longer uses the drive.
    drive_free: CancellationToken,
}

/// The fetches this process runs, by import: at most one per drive.
#[derive(Default)]
pub struct MenuFetches(Mutex<HashMap<String, Fetch>>);

impl MenuFetches {
    /// Whether the menu of the import `id` is being fetched or drawn.
    pub fn runs(&self, id: &str) -> bool {
        lock(&self.0).contains_key(id)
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
    cancel: CancellationToken,
    drive_free: CancellationToken,
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
impl Running {
    fn begin(fetches: &Arc<MenuFetches>, id: &str, worker_id: &str, drive_id: &str) -> Self {
        let (cancel, drive_free) = (CancellationToken::new(), CancellationToken::new());
        lock(&fetches.0).insert(
            id.to_owned(),
            Fetch {
                worker_id: worker_id.to_owned(),
                drive_id: drive_id.to_owned(),
                cancel: cancel.clone(),
                drive_free: drive_free.clone(),
            },
        );
        Self {
            fetches: fetches.clone(),
            id: id.to_owned(),
            cancel,
            drive_free,
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.drive_free.cancel();
        lock(&self.fetches.0).remove(&self.id);
    }
}

/// Remove the menu's clips from the import's folder, where the read's own
/// files drew the menu.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn remove_clips_blocking(scratch: &Path, id: &str) {
    let Some(folder) = folder::import_folder(scratch, id) else {
        return;
    };
    match scryer_disk::Disk::process()
        .remove_blocking(&folder.join(MENU_CLIPS_FILE), scryer_disk::Remove::File)
    {
        Ok(_) => {}
        Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
        Err(error) => {
            tracing::warn!(
                optical_import_id = id,
                reason = error.reason(),
                "could not remove the menu clips fetched ahead of a read"
            );
        }
    }
}

/// The clips fetched ahead of an import's read, as they lie in their file:
/// a menu page's background is made from them, and no other preview.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) struct EarlyClips {
    file: PathBuf,
    /// Each clip's disc path, and where the file has what is held of it: its
    /// start on, and not always to its end.
    clips: Vec<(String, std::ops::Range<u64>)>,
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
impl EarlyClips {
    /// Those of the import `id`; `None` when none are here.
    pub(super) fn of_blocking(scratch: &Path, id: &str) -> Option<Self> {
        let file = folder::import_folder(scratch, id)?.join(MENU_CLIPS_FILE);
        let frame = scryer_disk::Disk::process().read_blocking(&file).ok()?;
        let clips = scryer_transcode_link::menu_clips::decode(&frame).ok()?;
        // The clips end the frame, one after another.
        let total: u64 = clips.iter().map(|(clip, _)| clip.length).sum();
        let mut at = (frame.len() as u64).checked_sub(total)?;
        let clips = clips
            .iter()
            .map(|(clip, _)| {
                let end = at.checked_add(clip.length)?;
                let held = (clip.path.clone(), at..end);
                at = end;
                Some(held)
            })
            .collect::<Option<_>>()?;
        Some(Self { file, clips })
    }

    /// Where `played`, a page's clip as the disc folder `tree` names it, is
    /// among them.
    pub(super) fn extent(&self, played: &SourceExtent, tree: &Path) -> Option<SourceExtent> {
        let wanted = played.path.strip_prefix(tree).ok()?.to_str()?;
        let (_, held) = self
            .clips
            .iter()
            .find(|(path, _)| path.eq_ignore_ascii_case(wanted))?;
        let offset = held.start.checked_add(played.offset)?;
        Some(SourceExtent {
            path: self.file.clone(),
            offset,
            length: held.end.checked_sub(offset)?.min(played.length),
        })
    }
}

/// `source`, the clip a menu page's background is made from as the disc
/// folder `tree` names it, where the clips fetched ahead of the read have
/// it. `None` for any other preview: only a menu is drawn from them.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn background_source_blocking(
    scratch: &Path,
    id: &str,
    request: &OpticalPreviewRequest,
    source: &TranscodeSource,
    tree: &Path,
) -> Option<TranscodeSource> {
    let (OpticalPreviewRequest::Background { .. }, TranscodeSource::Extents(extents)) =
        (request, source)
    else {
        return None;
    };
    let [played] = extents.as_slice() else {
        return None;
    };
    let clips = EarlyClips::of_blocking(scratch, id)?;
    Some(TranscodeSource::Extents(vec![clips.extent(played, tree)?]))
}

impl AppUseCase {
    /// Whether the menu of an import is being fetched ahead of its read
    /// now, and how the last such fetch ended, for a caller who may see the
    /// import. `None` when none ended.
    pub async fn optical_menu_fetch(
        &self,
        actor: &scryer_domain::User,
        import_id: &str,
    ) -> crate::AppResult<(bool, Option<OpticalMenuFetch>)> {
        let row = self.optical_import(actor, import_id).await?;
        let running = self.runtime.imports.optical_menu_fetches.runs(&row.id);
        Ok((running, row.menu_fetch))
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
    use crate::optical::menu::{
        self, MENU_DRAW_DEADLINE, OpticalMenuOrigin, OpticalMenuStatus, reading,
    };
    use crate::optical::titles::{ArrivingRead, StreamsHere};
    use crate::optical::{NAVIGATION_DEADLINE, navigation_job_id};
    use scryer_domain::{OpticalDiscType, OpticalImport, OpticalImportState, OpticalReadPhase};

    /// What a fetch came to.
    enum Ended {
        /// How it ended, which the import keeps.
        Known(OpticalMenuFetch),
        /// The process stops, the import ended, or the disc has no menu
        /// Scryer draws: there is nothing to tell.
        Untold,
    }

    impl AppUseCase {
        /// Fetch the menu of the import `row`, whose disc was just inspected
        /// at `generation`, behind the caller. It counts as running when
        /// this returns.
        pub(crate) fn fetch_optical_menu_ahead(&self, row: OpticalImport, generation: u64) {
            let running = Running::begin(
                &self.runtime.imports.optical_menu_fetches,
                &row.id,
                &row.worker_id,
                &row.drive_id,
            );
            let app = self.clone();
            self.transcode_queue()
                .spawn_optical_until(move |stop| async move {
                    let ended = app.fetch_menu(&row, generation, &running, &stop).await;
                    if let Ended::Known(outcome) = ended {
                        tracing::info!(optical_import_id = %row.id, outcome = outcome.as_str(), "a disc's menu fetch ahead of its read ended");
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
            running: &Running,
            stop: &CancellationToken,
        ) -> Ended {
            let fetched = tokio::select! {
                biased;
                () = stop.cancelled() => return Ended::Untold,
                () = running.cancel.cancelled() => Err(Ended::Known(OpticalMenuFetch::DriveNeeded)),
                fetched = tokio::time::timeout(NAVIGATION_DEADLINE, self.ask_for_menu(row, generation)) =>
                    fetched.unwrap_or(Err(Ended::Known(OpticalMenuFetch::TimedOut))),
            };
            // Whatever comes now leaves the drive alone.
            running.drive_free.cancel();
            match fetched {
                Ok(frame) => self.draw_fetched_menu(&row.id, frame).await,
                Err(ended) => ended,
            }
        }

        /// The clips' frame. Dropping the future has the worker let the
        /// drive go.
        async fn ask_for_menu(
            &self,
            row: &OpticalImport,
            generation: u64,
        ) -> Result<Vec<u8>, Ended> {
            let known = |outcome| Err(Ended::Known(outcome));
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
            let connections = &self.services.config.transcode_worker_connections;
            let offered = connections
                .optical_workers()
                .into_iter()
                .find(|worker| worker.worker_id == row.worker_id)
                .and_then(|worker| worker.optical)
                .is_some_and(|optical| optical.menu_clips);
            if !offered {
                return known(OpticalMenuFetch::NotSupported);
            }
            let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
                return known(OpticalMenuFetch::Failed);
            };
            let (previews, id) = (
                self.runtime.imports.optical_previews.clone(),
                row.id.clone(),
            );
            let status = tokio::task::spawn_blocking(move || {
                previews
                    .navigation
                    .read_through(&id, || {
                        Ok::<_, ()>(reading::navigation_status_blocking(&scratch, &id))
                    })
                    .ok()
                    .flatten()
            })
            .await;
            match status {
                Ok(Some(OpticalMenuStatus::Java | OpticalMenuStatus::None)) => {
                    return Err(Ended::Untold);
                }
                Ok(_) => {}
                Err(_) => return known(OpticalMenuFetch::Failed),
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
                Ok(Some(now)) if now.read_phase == OpticalReadPhase::None => {}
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
            connections
                .optical_menu_clips(
                    &row.worker_id,
                    &navigation_job_id(),
                    &row.drive_id,
                    generation,
                    *fingerprint.as_bytes(),
                )
                .await
                .map_err(Ended::Known)
        }

        /// Keep the clips and draw the menu from them, under the import's
        /// folder lock, unless the read's own files drew it meanwhile.
        async fn draw_fetched_menu(&self, id: &str, frame: Vec<u8>) -> Ended {
            let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
                return Ended::Known(OpticalMenuFetch::Failed);
            };
            let language = self.optical_menu_language().await;
            let previews = self.runtime.imports.optical_previews.clone();
            let folder_lock = previews.folders.lock(id).await;
            match self.optical_import_under_lock(id).await {
                Ok(row) if menu::is_ended(row.state) => return Ended::Untold,
                Ok(_) => {}
                Err(_) => return Ended::Known(OpticalMenuFetch::Failed),
            }
            let drawing = previews.drawing.clone().lock_owned().await;
            let import = id.to_owned();
            let drawn = tokio::task::spawn_blocking(move || {
                let drawn = draw_blocking(&previews, &scratch, &import, &frame, language);
                if let Err(reason) = drawn {
                    tracing::warn!(
                        optical_import_id = %import,
                        reason = reason.code(),
                        "a menu fetched ahead of its read was not drawn"
                    );
                    remove_clips_blocking(&scratch, &import);
                }
                drop(drawing);
                drop(folder_lock);
                drawn
            })
            .await;
            Ended::Known(match drawn {
                Ok(Ok(())) => OpticalMenuFetch::Fetched,
                Ok(Err(_)) => OpticalMenuFetch::Undrawable,
                Err(_) => OpticalMenuFetch::Failed,
            })
        }
    }

    fn draw_blocking(
        previews: &crate::optical::previews::OpticalPreviews,
        scratch: &Path,
        id: &str,
        frame: &[u8],
        language: Option<&'static str>,
    ) -> Result<(), OpticalReason> {
        use crate::optical::refusal;
        if menu::cached_menu_blocking(previews, scratch, id)?.is_some() {
            return Ok(());
        }
        // Every clip's digest is checked here, before a byte is used.
        let clips = scryer_transcode_link::menu_clips::decode(frame)
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
        let listing = folder::read_listing_blocking(scratch, id)?;
        let listed: HashMap<&str, u64> = listing
            .streams()
            .map(|file| (file.path.as_str(), file.length))
            .collect();
        if clips.iter().any(|(clip, _)| {
            clip.length > clip.listed || listed.get(clip.path.as_str()) != Some(&clip.listed)
        }) {
            return Err(refusal::OpticalReason::DiscChanged);
        }
        let deadline = std::time::Instant::now() + MENU_DRAW_DEADLINE;
        let streams = StreamsHere::Ahead(&clips);
        let menu =
            match reading::read_arriving_menu_blocking(scratch, id, streams, language, deadline)? {
                ArrivingRead::Whole(menu) => menu,
                ArrivingRead::Needs(_) => return Err(refusal::OpticalReason::ReadIncomplete),
                ArrivingRead::Lapsed => return Err(refusal::OpticalReason::MenuTimedOut),
            };
        if menu.status != scryer_media_types::DiscMenuStatus::Available {
            return Err(refusal::OpticalReason::ReadIncomplete);
        }
        // Kept for the pages' backgrounds, before the menu that names them.
        let folder =
            folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        scryer_disk::Disk::process()
            .write_durable_blocking(
                &folder.join(MENU_CLIPS_FILE),
                frame,
                scryer_disk::Replace::Allowed,
                scryer_disk::Access::OwnerOnly,
            )
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
        let disc = reading::navigation_disc_blocking(scratch, id);
        let cached = reading::cache_menu_until_blocking(
            previews,
            scratch,
            id,
            &menu,
            &disc,
            language,
            OpticalMenuOrigin::LibraryFetch,
            Some(deadline),
        )?;
        if cached.drawn {
            previews.note_menu_drawn();
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "early_menu_tests.rs"]
pub(super) mod tests;
