//! Which disc titles can be previewed now. A disc's files reach Scryer one
//! by one, each checked whole before it is accepted, and go into the
//! import's `tree/` together once all are here. A title's preview needs
//! only the files that title plays, so it can be made from the accepted
//! files before the others arrive.
//!
//! A preview imports nothing, so it never waits for the operator to accept
//! a disc its reader could not read whole: that decides only whether its
//! titles are copied.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_domain::{
    DiscTitleId, OpticalCopyMode, OpticalDiscPlace, OpticalImport, OpticalReadPhase,
};

use super::refusal;
use crate::transcoding::jobs::{
    TranscodeJob, TranscodeJobState, TranscodeSource, inside_transcode_scratch,
};
use crate::{AppError, AppResult, AppUseCase, User};

/// The most titles one question about previews names.
pub const MAX_PREVIEW_AVAILABILITY_TITLES: usize = 200;

/// Whether a disc title can be previewed, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalPreviewAvailability {
    /// Every file the title plays is here.
    Available,
    /// A file the title plays has not arrived yet.
    NotCopiedYet,
    /// The disc could not be read.
    ReadFailed,
    /// Only chosen titles are read, so the disc's own files never arrive.
    SelectedTitlesOnly,
    /// The disc stays on the worker that reads it, so its files never
    /// arrive.
    DiscOnWorker,
    /// The import completed, expired or was cancelled.
    ImportEnded,
}

/// One disc title's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalTitlePreviewAvailability {
    pub title_id: String,
    pub availability: OpticalPreviewAvailability,
}

/// The files each disc title plays, by title id: disc paths in upper case,
/// each once.
pub(crate) type TitleFiles = BTreeMap<String, Vec<String>>;

/// The stream files of a running whole-disc read Scryer accepted, by their
/// disc path in upper case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ArrivedFiles {
    by_path: HashMap<String, PathBuf>,
}

impl ArrivedFiles {
    /// The files the read `job` of the import `import_id` delivered so far,
    /// below `scratch`. None unless the job runs, reads the whole disc and
    /// has not begun to place its files: a file counts only when its
    /// current run's upload was accepted at its listed length.
    pub(crate) fn of(job: &TranscodeJob, import_id: &str, scratch: &Path) -> Self {
        let Some(read) = job.optical.as_ref().filter(|read| {
            job.state == TranscodeJobState::Running
                && job.subject.optical_import_id() == Some(import_id)
                && !read.reads_chosen()
                && read.placement.is_none()
        }) else {
            return Self::default();
        };
        let by_path = job
            .ledger
            .pieces
            .iter()
            .filter(|piece| piece.run == job.run)
            .filter_map(|piece| {
                let file = read.files.get(usize::try_from(piece.item?).ok()?)?;
                let path = PathBuf::from(&piece.path);
                (piece.size == file.length && inside_transcode_scratch(scratch, &path))
                    .then(|| (file.path.to_ascii_uppercase(), path))
            })
            .collect();
        Self { by_path }
    }

    /// Whether no file arrived.
    pub(crate) fn is_empty(&self) -> bool {
        self.by_path.is_empty()
    }

    /// Where the accepted file of the disc path `path` is.
    pub(crate) fn get(&self, path: &str) -> Option<&PathBuf> {
        self.by_path.get(&path.to_ascii_uppercase())
    }

    /// `source`, whose files are named in the disc folder `tree`, over the
    /// accepted files instead; `None` when one of them is not here.
    pub(crate) fn source(&self, source: &TranscodeSource, tree: &Path) -> Option<TranscodeSource> {
        let here = |path: &Path| self.get(path.strip_prefix(tree).ok()?.to_str()?).cloned();
        Some(match source {
            TranscodeSource::File { path, size } => TranscodeSource::File {
                path: here(path)?,
                size: *size,
            },
            TranscodeSource::Extents(extents) => TranscodeSource::Extents(
                extents
                    .iter()
                    .map(|extent| {
                        Some(crate::transcoding::jobs::SourceExtent {
                            path: here(&extent.path)?,
                            ..extent.clone()
                        })
                    })
                    .collect::<Option<_>>()?,
            ),
            // Nothing of it is Scryer's.
            TranscodeSource::Kept(_) => return None,
        })
    }
}

/// Whether a title that plays `files` can be previewed.
pub(crate) fn availability_of(
    row: &OpticalImport,
    files: &[String],
    arrived: &ArrivedFiles,
) -> OpticalPreviewAvailability {
    if super::menu::is_ended(row.state) {
        return OpticalPreviewAvailability::ImportEnded;
    }
    match row.copy_mode {
        OpticalCopyMode::SelectedTitles => return OpticalPreviewAvailability::SelectedTitlesOnly,
        OpticalCopyMode::WholeDisc => {}
    }
    let on_worker = match row.disc_place.place {
        OpticalDiscPlace::Worker => true,
        OpticalDiscPlace::Scryer => false,
    };
    match row.read_phase {
        OpticalReadPhase::NavigationFailed
        | OpticalReadPhase::Failed
        | OpticalReadPhase::Paused => OpticalPreviewAvailability::ReadFailed,
        _ if on_worker => OpticalPreviewAvailability::DiscOnWorker,
        OpticalReadPhase::Ready => OpticalPreviewAvailability::Available,
        OpticalReadPhase::None
        | OpticalReadPhase::Navigating
        | OpticalReadPhase::Queued
        | OpticalReadPhase::Reading
        | OpticalReadPhase::HeldForDisc
        | OpticalReadPhase::WaitingForWorker => {
            if !files.is_empty() && files.iter().all(|file| arrived.get(file).is_some()) {
                OpticalPreviewAvailability::Available
            } else {
                OpticalPreviewAvailability::NotCopiedYet
            }
        }
    }
}

/// The files each title of the import `id` plays, and each run of a title's
/// chapters that `ids` name, from its stored navigation files.
#[cfg(feature = "runtime-media-analysis")]
fn title_files_blocking(
    scratch: &Path,
    id: &str,
    ids: &[String],
) -> Result<TitleFiles, refusal::OpticalReason> {
    let (listing, disc) =
        super::titles::probe_stored_titles_blocking(scratch, id, ids.iter().map(String::as_str))?;
    let listed = super::titles::disc_files(&listing);
    Ok(disc
        .titles
        .iter()
        .map(|title| {
            let mut files: Vec<String> = listed
                .names(&disc, title)
                .iter()
                .map(|path| path.to_ascii_uppercase())
                .collect();
            files.sort_unstable();
            (title.id.clone(), files)
        })
        .collect())
}

/// Without the disc reader no title is known.
#[cfg(not(feature = "runtime-media-analysis"))]
fn title_files_blocking(
    _: &Path,
    _: &str,
    _: &[String],
) -> Result<TitleFiles, refusal::OpticalReason> {
    Err(refusal::OpticalReason::Disabled)
}

impl AppUseCase {
    /// The read job of the import `row`, while the disc is still on its way.
    pub(crate) async fn optical_read_on_its_way(
        &self,
        row: &OpticalImport,
    ) -> AppResult<Option<TranscodeJob>> {
        match (row.read_phase, row.read_job_id.as_deref()) {
            (OpticalReadPhase::Reading, Some(job_id)) => {
                self.services.config.transcode_jobs.get(job_id).await
            }
            _ => Ok(None),
        }
    }

    /// The files of the import `row` that arrived before its read ended.
    pub(crate) async fn optical_files_arrived(
        &self,
        row: &OpticalImport,
        scratch: &Path,
    ) -> AppResult<ArrivedFiles> {
        Ok(self
            .optical_read_on_its_way(row)
            .await?
            .map(|job| ArrivedFiles::of(&job, &row.id, scratch))
            .unwrap_or_default())
    }

    /// Whether each of the disc titles `title_ids` can be previewed now,
    /// for a caller who may see the import, in the order asked. A title the
    /// disc does not have is left out. The files a title plays are read
    /// from the stored navigation once and held, and again when a part of a
    /// title is asked about that is not among them; what arrived is read
    /// from the read's own record.
    pub async fn optical_preview_availability(
        &self,
        actor: &User,
        import_id: &str,
        title_ids: &[String],
    ) -> AppResult<Vec<OpticalTitlePreviewAvailability>> {
        let row = self.optical_import(actor, import_id).await?;
        if title_ids.len() > MAX_PREVIEW_AVAILABILITY_TITLES {
            return Err(AppError::validation_refused_with_facts(
                refusal::OpticalReason::PreviewLimit,
                "Too many titles were asked about at once.",
                vec![crate::RefusalFact::new(
                    "titles",
                    MAX_PREVIEW_AVAILABILITY_TITLES.to_string(),
                )],
            ));
        }
        let unreadable = |reason: refusal::OpticalReason| {
            AppError::validation_refused(reason, "The disc's titles could not be read.")
        };
        let scratch = self
            .transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or_else(|| unreadable(refusal::OpticalReason::Disabled))?;
        let arrived = self.optical_files_arrived(&row, &scratch).await?;
        let state = self.optical_previews_state();
        let id = row.id.clone();
        let holds_all = |titles: &TitleFiles| {
            title_ids.iter().all(|title| {
                titles.contains_key(title)
                    || !matches!(DiscTitleId::parse(title), DiscTitleId::Chapters { .. })
            })
        };
        let held = state.title_files.get(&id);
        let titles = match held.filter(|titles| holds_all(titles)) {
            Some(titles) => titles,
            None => {
                let ids = title_ids.to_vec();
                tokio::task::spawn_blocking(move || {
                    state.title_files.forget(&id);
                    state.title_files.read_through(&id, || {
                        title_files_blocking(&scratch, &id, &ids)
                            .map(|titles| Some(Arc::new(titles)))
                    })
                })
            }
            .await
            .map_err(|_| unreadable(refusal::OpticalReason::ReadIncomplete))?
            .map_err(unreadable)?
            .unwrap_or_default(),
        };
        Ok(title_ids
            .iter()
            .filter_map(|title_id| {
                Some(OpticalTitlePreviewAvailability {
                    title_id: title_id.clone(),
                    availability: availability_of(&row, titles.get(title_id)?, &arrived),
                })
            })
            .collect())
    }
}

#[cfg(all(test, unit_test_group = "8"))]
#[path = "preview_availability_tests.rs"]
mod tests;
