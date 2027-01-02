//! Stills of a disc's titles that come ahead of its read. The pass that
//! fetches a disc's menu ([`super::early_menu`]) also samples the titles, and
//! sends each still as it is made: it is checked, kept in the import's
//! `previews/` under a name Scryer builds from its title, part and place, and
//! recorded on its own, so that it is listed before the pass ends. The files
//! go with the import's folder and the rows with them.

use std::path::{Path, PathBuf};
use std::time::Duration;

use scryer_disk::{Access, Disk, Remove, Replace};
#[cfg(feature = "runtime-media-analysis")]
use scryer_domain::OpticalMenuFetch;
use scryer_domain::{
    DiscTitleId, OpticalDiscType, OpticalEarlyMiss, OpticalEarlyPreviewFault, OpticalEarlyPreviews,
    OpticalEarlyPreviewsEnd, OpticalEarlyPreviewsState, OpticalEarlyStill, OpticalEarlyStillId,
};
use scryer_transcode_link::early_previews::{
    EarlyPreview, EarlyPreviewFault, EarlyPreviewsReport, EarlyPreviewsState, MAX_PREVIEWS,
    MAX_SAMPLES,
};

use super::avif;
use super::previews::{OpticalPreviewFile, ensure_previews_folder_blocking, previews_folder};
use super::refusal::OpticalReason;
use crate::{AppError, AppResult, AppUseCase, User};

/// The most stills an import holds: those of one pass.
pub const MAX_EARLY_STILLS: usize = MAX_PREVIEWS;
/// How often an import is announced as its stills come: the first at once,
/// then at most this often, and once more when the last came.
pub(super) const STILLS_TOLD_EVERY: Duration = Duration::from_secs(2);

fn fault_of(fault: &EarlyPreviewFault) -> OpticalEarlyPreviewFault {
    match fault {
        EarlyPreviewFault::Stopped => OpticalEarlyPreviewFault::Stopped,
        EarlyPreviewFault::NotSupported => OpticalEarlyPreviewFault::NotSupported,
        EarlyPreviewFault::NoRegistration => OpticalEarlyPreviewFault::NoRegistration,
        EarlyPreviewFault::LibraryMissing => OpticalEarlyPreviewFault::LibraryMissing,
        EarlyPreviewFault::LibraryNotLoaded => OpticalEarlyPreviewFault::LibraryNotLoaded,
        EarlyPreviewFault::DiscNotOpened => OpticalEarlyPreviewFault::DiscNotOpened,
        EarlyPreviewFault::DiscUnreadable => OpticalEarlyPreviewFault::DiscUnreadable,
        EarlyPreviewFault::DiscChanged => OpticalEarlyPreviewFault::DiscChanged,
        EarlyPreviewFault::DriveBusy => OpticalEarlyPreviewFault::DriveBusy,
        EarlyPreviewFault::NoTitles => OpticalEarlyPreviewFault::NoTitles,
        EarlyPreviewFault::TitleLimit => OpticalEarlyPreviewFault::TitleLimit,
        EarlyPreviewFault::Scrambled => OpticalEarlyPreviewFault::Scrambled,
        EarlyPreviewFault::NoAccessPoint => OpticalEarlyPreviewFault::NoAccessPoint,
        EarlyPreviewFault::ClipNotFound => OpticalEarlyPreviewFault::ClipNotFound,
        EarlyPreviewFault::ClipUnreadable => OpticalEarlyPreviewFault::ClipUnreadable,
        EarlyPreviewFault::DecryptFailed => OpticalEarlyPreviewFault::DecryptFailed,
        EarlyPreviewFault::NotDecoded => OpticalEarlyPreviewFault::NotDecoded,
        EarlyPreviewFault::TooLarge => OpticalEarlyPreviewFault::TooLarge,
        EarlyPreviewFault::NoRoom => OpticalEarlyPreviewFault::NoRoom,
        EarlyPreviewFault::TimedOut => OpticalEarlyPreviewFault::TimedOut,
        EarlyPreviewFault::HelperFailed => OpticalEarlyPreviewFault::HelperFailed,
        EarlyPreviewFault::UploadFailed => OpticalEarlyPreviewFault::UploadFailed,
        EarlyPreviewFault::Unknown(_) => OpticalEarlyPreviewFault::Unknown,
    }
}

/// How a worker says its work on a disc's early previews ended.
pub fn reported_end(report: &EarlyPreviewsReport) -> OpticalEarlyPreviewsEnd {
    if !report.is_valid() {
        return failed(OpticalEarlyPreviewFault::Unknown);
    }
    OpticalEarlyPreviewsEnd {
        state: match report.state {
            EarlyPreviewsState::Complete => OpticalEarlyPreviewsState::Complete,
            EarlyPreviewsState::Partial => OpticalEarlyPreviewsState::Partial,
            EarlyPreviewsState::Failed => OpticalEarlyPreviewsState::Failed,
            EarlyPreviewsState::Unknown(_) => OpticalEarlyPreviewsState::Unknown,
        },
        cause: report.cause.as_ref().map(fault_of),
        missing: report
            .missing
            .iter()
            .map(|missing| OpticalEarlyMiss {
                id: OpticalEarlyStillId {
                    title: missing.title,
                    part: missing.part,
                    sample: missing.sample,
                },
                fault: fault_of(&missing.fault),
            })
            .collect(),
    }
}

/// The end of a work on early previews that made none, for `cause`.
pub(super) fn failed(cause: OpticalEarlyPreviewFault) -> OpticalEarlyPreviewsEnd {
    OpticalEarlyPreviewsEnd {
        state: OpticalEarlyPreviewsState::Failed,
        cause: Some(cause),
        missing: Vec::new(),
    }
}

#[cfg(feature = "runtime-media-analysis")]
/// Why no more stills came of a pass that told nothing of them, from how its
/// work on the menu ended.
pub(super) fn untold(menu: OpticalMenuFetch) -> OpticalEarlyPreviewsEnd {
    failed(match menu {
        OpticalMenuFetch::NoRegistration => OpticalEarlyPreviewFault::NoRegistration,
        OpticalMenuFetch::NotSupported | OpticalMenuFetch::WorkerFfmpegUnsupported => {
            OpticalEarlyPreviewFault::NotSupported
        }
        OpticalMenuFetch::LibraryMissing => OpticalEarlyPreviewFault::LibraryMissing,
        OpticalMenuFetch::LibraryNotLoaded => OpticalEarlyPreviewFault::LibraryNotLoaded,
        OpticalMenuFetch::OpenFailed => OpticalEarlyPreviewFault::DiscNotOpened,
        OpticalMenuFetch::TimedOut | OpticalMenuFetch::Stalled => {
            OpticalEarlyPreviewFault::TimedOut
        }
        OpticalMenuFetch::DecryptFailed => OpticalEarlyPreviewFault::DecryptFailed,
        OpticalMenuFetch::Scrambled => OpticalEarlyPreviewFault::Scrambled,
        OpticalMenuFetch::DiscUnreadable => OpticalEarlyPreviewFault::DiscUnreadable,
        OpticalMenuFetch::NoRoom => OpticalEarlyPreviewFault::NoRoom,
        OpticalMenuFetch::DriveBusy => OpticalEarlyPreviewFault::DriveBusy,
        OpticalMenuFetch::DriveNeeded => OpticalEarlyPreviewFault::Stopped,
        OpticalMenuFetch::HelperFailed => OpticalEarlyPreviewFault::HelperFailed,
        // Of the menu alone, or nothing at all.
        OpticalMenuFetch::Fetched
        | OpticalMenuFetch::ClipNotFound
        | OpticalMenuFetch::TooLarge
        | OpticalMenuFetch::NoMenu
        | OpticalMenuFetch::Undrawable
        | OpticalMenuFetch::Failed => OpticalEarlyPreviewFault::Unknown,
    })
}

#[cfg(any(test, feature = "runtime-media-analysis"))]
/// What `end` says once it is known whether any still is `here`: Scryer may
/// have kept fewer than the worker sent, or hold some of an earlier pass.
fn as_kept(mut end: OpticalEarlyPreviewsEnd, here: bool) -> OpticalEarlyPreviewsEnd {
    match (end.state, here) {
        (OpticalEarlyPreviewsState::Failed, true) => {
            end.state = OpticalEarlyPreviewsState::Partial;
        }
        (OpticalEarlyPreviewsState::Complete | OpticalEarlyPreviewsState::Partial, false) => {
            end.state = OpticalEarlyPreviewsState::Failed;
            end.cause = end.cause.or(Some(OpticalEarlyPreviewFault::UploadFailed));
        }
        (OpticalEarlyPreviewsState::Failed | OpticalEarlyPreviewsState::Unknown, false)
        | (
            OpticalEarlyPreviewsState::Complete
            | OpticalEarlyPreviewsState::Partial
            | OpticalEarlyPreviewsState::Unknown,
            true,
        ) => {}
    }
    end
}

/// The id of the title, or the part of one, that `still` shows, as the disc
/// reader names it on a disc of `disc_type`.
pub fn title_of(still: OpticalEarlyStillId, disc_type: OpticalDiscType) -> DiscTitleId {
    let whole = match disc_type {
        OpticalDiscType::BluRay | OpticalDiscType::Uhd => format!("{:05}", still.title),
        OpticalDiscType::Dvd => still.title.to_string(),
    };
    match still.part {
        Some(place) => DiscTitleId::PlayItem {
            parent: whole,
            place,
        },
        None => DiscTitleId::Whole(whole),
    }
}

/// The name of a still's file in `previews/`, built from its numbers.
fn file_name(id: OpticalEarlyStillId) -> String {
    format!(
        "early-{}-{}-{}.avif",
        id.title,
        id.part.unwrap_or(0),
        id.sample
    )
}

/// Whether a browser can draw `still`, by its header.
fn drawable(still: &[u8]) -> bool {
    let checked = avif::check(still.len() as u64, |at, buffer| {
        let held = usize::try_from(at)
            .ok()
            .and_then(|at| still.get(at..at.checked_add(buffer.len())?));
        if let Some(held) = held {
            buffer.copy_from_slice(held);
        }
        Ok::<_, std::convert::Infallible>(held.is_some())
    });
    matches!(checked, Ok(Ok(())))
}

/// Keep `still` as the file of `id` in the import's `previews/`.
fn keep_blocking(
    scratch: &Path,
    import: &str,
    id: OpticalEarlyStillId,
    still: &[u8],
) -> Result<PathBuf, OpticalReason> {
    let path = ensure_previews_folder_blocking(scratch, import)?.join(file_name(id));
    Disk::process()
        .write_durable_blocking(&path, still, Replace::Allowed, Access::OwnerOnly)
        .map_err(|_| OpticalReason::ReadIncomplete)?;
    Ok(path)
}

/// What is told of an import's early previews.
#[derive(Clone, Debug)]
pub struct EarlyPreviewsStatus {
    /// Whether more may come now.
    pub running: bool,
    /// The disc's kind, which says how its titles are named.
    pub disc_type: Option<OpticalDiscType>,
    pub previews: OpticalEarlyPreviews,
}

impl AppUseCase {
    /// The stills of the disc's titles that came ahead of its read, whether
    /// more may come, and how the work on them ended, for a caller who may
    /// see the import.
    pub async fn optical_early_previews(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<EarlyPreviewsStatus> {
        let row = self.optical_import(actor, import_id).await?;
        // Asked before the rows are read, so that a still on its way is told
        // as one or the other.
        let running = self
            .runtime
            .imports
            .optical_menu_fetches
            .makes_previews(&row.id);
        let previews = self
            .services
            .workflow
            .imports
            .optical_early_previews(&row.id)
            .await?;
        Ok(EarlyPreviewsStatus {
            running,
            disc_type: row.disc_type,
            previews,
        })
    }

    /// The file of one early still, for a caller who may see the import.
    /// Refused with `OPTICAL_PREVIEW_NOT_FOUND` for one it does not have.
    pub async fn optical_early_preview_file(
        &self,
        actor: &User,
        import_id: &str,
        id: OpticalEarlyStillId,
    ) -> AppResult<OpticalPreviewFile> {
        let row = self.optical_import(actor, import_id).await?;
        let not_found = || {
            AppError::not_found_reason(
                OpticalReason::PreviewNotFound,
                "The import has no such preview.".to_string(),
            )
        };
        let still = self
            .services
            .workflow
            .imports
            .optical_early_preview(&row.id, id)
            .await?
            .ok_or_else(not_found)?;
        let previews = self
            .transcode_scratch()
            .and_then(|scratch| previews_folder(scratch, &row.id))
            .ok_or_else(not_found)?;
        Ok(OpticalPreviewFile {
            path: previews.join(file_name(id)),
            size: still.size_bytes,
            media_type: "image/avif",
        })
    }

    /// Keep a still `worker_id` sent of the disc whose menu it fetches as
    /// `job`, and announce its import, at a bounded rate. Returns whether more
    /// are wanted: not of a fetch that was stopped, nor once they cannot be
    /// kept. One no browser can draw is passed over.
    pub async fn keep_optical_early_preview(
        &self,
        worker_id: &str,
        job: &str,
        preview: EarlyPreview,
    ) -> bool {
        let fetches = &self.runtime.imports.optical_menu_fetches;
        let Some(import) = fetches.import_of(worker_id, job) else {
            return false;
        };
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return false;
        };
        let EarlyPreview { facts, still } = preview;
        if facts.sample as usize >= MAX_SAMPLES {
            return false;
        }
        let kept = OpticalEarlyStill {
            id: OpticalEarlyStillId {
                title: facts.title,
                part: facts.part,
                sample: facts.sample,
            },
            samples: facts.samples,
            at_ms: facts.at_ms,
            length_ms: facts.length_ms,
            chapter: facts.chapter,
            size_bytes: still.len() as u64,
        };
        if !drawable(&still) {
            tracing::warn!(optical_import_id = %import, "an early preview no browser can draw was passed over");
            return true;
        }
        // Held until its row is written, so the folder does not go between.
        let folder = self.optical_previews_state().folders.lock(&import).await;
        // A fetch that ended while this waited has said how.
        if fetches.import_of(worker_id, job).is_none() {
            return false;
        }
        match self.optical_import_under_lock(&import).await {
            Ok(row) if !super::menu::is_ended(row.state) => {}
            Ok(_) | Err(_) => return false,
        }
        let named = import.clone();
        let written =
            tokio::task::spawn_blocking(move || keep_blocking(&scratch, &named, kept.id, &still))
                .await
                .unwrap_or(Err(OpticalReason::ReadIncomplete));
        let path = match written {
            Ok(path) => path,
            Err(reason) => {
                tracing::warn!(
                    optical_import_id = %import,
                    reason = reason.code(),
                    "an early preview was not kept"
                );
                return false;
            }
        };
        let imports = &self.services.workflow.imports;
        match imports.keep_optical_early_preview(&import, &kept).await {
            Ok(true) => {}
            Ok(false) => {
                // The import holds the most it may, and none by this name.
                let _ = tokio::task::spawn_blocking(move || {
                    Disk::process().remove_blocking(&path, Remove::File)
                })
                .await;
                return false;
            }
            Err(error) => {
                tracing::warn!(optical_import_id = %import, error = %error, "could not record an early preview");
                return false;
            }
        }
        drop(folder);
        if fetches.still_to_tell(&import) {
            self.announce_optical_import(&import).await;
        }
        true
    }

    /// Whether the import's early previews are still to be asked for: all of
    /// them have not come yet.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn wants_early_previews(&self, import_id: &str) -> bool {
        let imports = &self.services.workflow.imports;
        match imports.optical_early_previews(import_id).await {
            Ok(kept) => kept
                .end
                .is_none_or(|end| end.state != OpticalEarlyPreviewsState::Complete),
            Err(_) => false,
        }
    }

    /// Record how the work on the import's early previews ended.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn end_early_previews(&self, import_id: &str, end: OpticalEarlyPreviewsEnd) {
        let imports = &self.services.workflow.imports;
        // No still is on its way to the store past this.
        let _folder = self.optical_previews_state().folders.lock(import_id).await;
        let ended = async {
            let here = imports.optical_early_previews(import_id).await?;
            let end = as_kept(end, !here.stills.is_empty());
            tracing::info!(
                optical_import_id = import_id,
                state = end.state.as_str(),
                cause = end.cause.map(OpticalEarlyPreviewFault::as_str),
                stills = here.stills.len(),
                "a disc's early previews ended"
            );
            imports
                .end_optical_early_previews(import_id, &end, chrono::Utc::now())
                .await
        }
        .await;
        if let Err(error) = ended {
            tracing::warn!(optical_import_id = import_id, error = %error, "could not record how early previews ended");
        }
    }
}

#[cfg(all(test, unit_test_group = "8"))]
#[path = "early_previews_tests.rs"]
mod tests;
