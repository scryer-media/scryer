//! What a caller may read of optical imports and do to them. Every read
//! goes through here: an import not started yet is visible to anyone who
//! may resolve imports in some library; a started one only to those who may
//! in its title's library. An import a caller may not see is not found.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use scryer_domain::{
    DEFAULT_OPTICAL_IMPORTS_PAGE, LibraryPermission, MAX_OPTICAL_IMPORTS_PAGE, OpticalDiscEject,
    OpticalDiscRelease, OpticalEjectCode, OpticalImport, OpticalImportListing, OpticalImportState,
    OpticalReadPhase, OpticalReaderTried,
};
use scryer_transcode_link::checkin::{Drive, OPTICAL_CONTRACT, Reader};
use tracing::info;

use super::OpticalTitlePieces;
use super::refusal::{self, OpticalFactKey};
#[cfg(feature = "runtime-media-analysis")]
use crate::media::disc_pieces::add_named_pieces;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// How long Scryer waits for a worker to say how an eject went.
const EJECT_DEADLINE: std::time::Duration = std::time::Duration::from_secs(120);
/// How long a disc waits after its read for its worker to report the drive
/// free. A worker says so within seconds.
const DRIVE_RELEASE_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

/// Who is looking at optical imports, read once for a request: decides
/// what they may do to each import without a read per import.
#[derive(Clone, Debug)]
pub struct OpticalImportViewer {
    actor_id: String,
    administrator: bool,
}

impl OpticalImportViewer {
    /// Whether the viewer may cancel `row`: its owner or an administrator.
    /// The one rule [`AppUseCase::cancel_optical_import`] applies.
    pub fn may_cancel(&self, row: &OpticalImport) -> bool {
        self.administrator || row.created_by == self.actor_id
    }

    /// Whether the viewer may see an import that has no library yet, so no
    /// library permission decides: its owner or an administrator, as the
    /// reads by id and the listing decide it.
    pub fn may_see_unplaced(&self, created_by: &str) -> bool {
        self.administrator || created_by == self.actor_id
    }
}

/// Which optical imports a listing returns.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalImportsFilter {
    /// Only imports in this state; every state when `None`.
    pub state: Option<OpticalImportState>,
}

/// A page of optical imports, newest first. Imports carry no selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalImportPage {
    pub items: Vec<OpticalImport>,
    /// The cursor to pass as `after` for the next page; `None` when the
    /// page is empty.
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}

/// Whether a worker reads discs, as it reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalWorkerReading {
    /// The worker reads discs and speaks this build's contract.
    On,
    /// The worker understands disc reading and has it turned off.
    Off,
    /// The worker does not report disc reading, or reports a contract this
    /// build does not speak.
    NotUnderstood,
    /// The worker is not connected, so Scryer does not know.
    Disconnected,
}

/// One worker's disc reading, for its detail screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalWorkerView {
    pub worker_id: String,
    /// The worker's name: as it reports it, or as its record keeps it while
    /// it is not connected. `None` for a worker Scryer has no record of.
    pub name: Option<String>,
    /// Whether it is Scryer's own worker.
    pub own: bool,
    /// Scryer's own switch: whether it reads discs on this worker. On
    /// unless an administrator turned it off.
    pub enabled: bool,
    pub reading: OpticalWorkerReading,
    /// Whether its ffmpeg does disc and menu work: Scryer's own build, recent
    /// enough. A worker whose ffmpeg does not is asked for none, however it
    /// reports its readers. `None` while it is not connected.
    pub does_disc_and_menu_work: Option<bool>,
    /// The readers the worker has, each with its version, whether it is
    /// ready, and what it misses. Empty unless `reading` is `On`.
    pub readers: Vec<Reader>,
    /// The drives the worker reports, with their states. Empty unless
    /// `reading` is `On`.
    pub drives: Vec<Drive>,
}

/// A page of the titles an operator picks from on an inspected disc.
#[derive(Debug, Clone, PartialEq)]
pub struct OpticalDiscTitlePage {
    /// Why automatic selection holds the disc, as an `import` reason code;
    /// `None` when the disc names its film on its own.
    pub hold_reason: Option<crate::error_reasons::disc::DiscHoldReason>,
    /// The title automatic selection chooses; `None` when it holds.
    pub automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not.
    pub title_count: usize,
    /// The listed titles of this page, longest first.
    pub titles: Vec<crate::DiscFolderTitle>,
    /// The cursor to pass as `after` for the next page.
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}

/// The readers an import's read tried, in order. A stored list that does
/// not read is no list.
pub fn optical_readers_tried(row: &OpticalImport) -> Vec<OpticalReaderTried> {
    scryer_codec::json::from_str(&row.readers_tried_json).unwrap_or_default()
}

/// A stored fact's value, by its shape.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum StoredFact {
    Text(String),
    List(Vec<String>),
    /// A shape no fact has.
    Other(serde::de::IgnoredAny),
}

/// The facts stored with a code, as a JSON object of name to a string or a
/// list of strings. A name no code carries, or a value of another shape,
/// is left out.
fn stored_facts(json: Option<&str>) -> Vec<RefusalFact> {
    let Some(mut facts) = json.and_then(|json| {
        scryer_codec::json::from_str::<std::collections::HashMap<String, StoredFact>>(json).ok()
    }) else {
        return Vec::new();
    };
    OpticalFactKey::ALL
        .iter()
        .map(|key| key.code())
        .filter_map(|key| match facts.remove(key)? {
            StoredFact::Text(value) => Some(RefusalFact::new(key, value)),
            StoredFact::List(values) => Some(RefusalFact::list(key, values)),
            StoredFact::Other(_) => None,
        })
        .collect()
}

/// The facts beside a chosen title's reason code, as stored with it: the
/// files a title held with one of [`refusal::FILE_HOLD_REASONS`] plays that
/// its read could not read whole or that two attempts differ on, and how much
/// of it is bad and where the first of that is, when that was looked for.
pub fn disc_title_reason_facts(title: &scryer_domain::DiscImportTitle) -> Vec<RefusalFact> {
    if title.reason_code.is_none() {
        return Vec::new();
    }
    stored_facts(title.reason_facts_json.as_deref())
}

/// The facts beside an import's attention code: those stored with it, and
/// the worker or drive a code names, from the row itself.
pub fn optical_attention_facts(row: &OpticalImport) -> Vec<RefusalFact> {
    if row.attention_code.is_none() {
        return Vec::new();
    }
    let mut facts = stored_facts(row.attention_facts_json.as_deref());
    let has = |facts: &[RefusalFact], key: OpticalFactKey| {
        facts.iter().any(|fact| fact.key == key.code())
    };
    let Some(reason) = row
        .attention_code
        .as_deref()
        .and_then(refusal::OpticalReason::parse)
    else {
        return facts;
    };
    let names_worker = matches!(
        reason,
        refusal::OpticalReason::WorkerDisconnected
            | refusal::OpticalReason::WorkerFfmpegUnsupported
            | refusal::OpticalReason::WorkerPaused
    );
    if names_worker && !has(&facts, OpticalFactKey::WorkerId) {
        facts.push(RefusalFact::new(
            OpticalFactKey::WorkerId.code(),
            row.worker_id.clone(),
        ));
    }
    let names_drive = matches!(
        reason,
        refusal::OpticalReason::DriveNotFound
            | refusal::OpticalReason::DriveBusy
            | refusal::OpticalReason::DrivePermissionDenied
            | refusal::OpticalReason::DiscChanged
            | refusal::OpticalReason::DiscRemoved
            | refusal::OpticalReason::DiscUnreadable
            | refusal::OpticalReason::DiscCopyProtected
            | refusal::OpticalReason::DriveReadError
            | refusal::OpticalReason::ReaderAuthRefused
            | refusal::OpticalReason::ReaderDriveUnresolved
    );
    if names_drive && !has(&facts, OpticalFactKey::DriveId) {
        facts.push(RefusalFact::new(
            OpticalFactKey::DriveId.code(),
            format!("{}:{}", row.worker_id, row.drive_id),
        ));
    }
    facts
}

fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(
        refusal::OpticalReason::ImportNotFound,
        format!("optical import {id}"),
    )
}

fn encode_cursor(row: &OpticalImport) -> String {
    format!(
        "{}|{}",
        row.created_at
            .to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
        row.id
    )
}

fn decode_cursor(cursor: &str) -> AppResult<(DateTime<Utc>, String)> {
    let invalid = || {
        AppError::validation_refused(
            refusal::OpticalReason::CursorInvalid,
            "The page cursor is not valid.",
        )
    };
    let (at, id) = cursor.split_once('|').ok_or_else(invalid)?;
    let at = DateTime::parse_from_rfc3339(at).map_err(|_| invalid())?;
    if id.is_empty() {
        return Err(invalid());
    }
    Ok((at.with_timezone(&Utc), id.to_owned()))
}

/// A worker's disc reading from what it reports, `None` when it is not
/// connected, Scryer's switch for it, and whether its ffmpeg does disc and
/// menu work.
fn optical_worker_view(
    worker_id: &str,
    reported: Option<super::inventory::OpticalWorker>,
    stored_name: Option<String>,
    enabled: bool,
    does_disc_and_menu_work: bool,
) -> OpticalWorkerView {
    let does_disc_and_menu_work = reported.is_some().then_some(does_disc_and_menu_work);
    let name = reported
        .as_ref()
        .map(|worker| worker.name.clone())
        .filter(|name| !name.is_empty())
        .or(stored_name);
    let (reading, readers, drives) = match reported {
        None => (OpticalWorkerReading::Disconnected, Vec::new(), Vec::new()),
        Some(worker) if worker.off => (OpticalWorkerReading::Off, Vec::new(), Vec::new()),
        Some(worker) => match worker.optical {
            Some(optical) if optical.contract == OPTICAL_CONTRACT => {
                (OpticalWorkerReading::On, optical.readers, optical.drives)
            }
            _ => (OpticalWorkerReading::NotUnderstood, Vec::new(), Vec::new()),
        },
    };
    OpticalWorkerView {
        worker_id: worker_id.to_owned(),
        name,
        own: crate::transcoding::local_ffmpeg::is_local(worker_id),
        enabled,
        reading,
        does_disc_and_menu_work,
        readers,
        drives,
    }
}

/// The disc titles a page holds when the caller names no size.
pub const DEFAULT_OPTICAL_DISC_TITLES_PAGE: usize = 50;
/// The most disc titles one page holds.
pub const MAX_OPTICAL_DISC_TITLES_PAGE: usize = 200;

impl AppUseCase {
    /// The import `id` without its selection, when the caller may see it.
    /// Refuses with `OPTICAL_IMPORT_NOT_FOUND` otherwise.
    pub async fn optical_import(&self, actor: &User, id: &str) -> AppResult<OpticalImport> {
        self.require_any_library_permission(actor, LibraryPermission::ResolveImports)
            .await?;
        let row = self
            .services
            .workflow
            .imports
            .optical_import_summary(id)
            .await?
            .ok_or_else(|| not_found(id))?;
        let visible = match row.library_id.as_deref() {
            Some(library_id) => {
                self.has_library_permission(actor, library_id, LibraryPermission::ResolveImports)
                    .await?
            }
            // No library decides yet: its owner or an administrator.
            None => row.created_by == actor.id || self.is_administrator(actor).await?,
        };
        if !visible {
            return Err(not_found(id));
        }
        Ok(row)
    }

    /// Those of the imports `ids` that [`Self::optical_import`] gives the
    /// caller. One read for all of them.
    pub async fn visible_optical_imports(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<HashSet<String>> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let libraries: HashSet<String> = self
            .authorized_library_ids(actor, None, LibraryPermission::ResolveImports)
            .await?
            .into_iter()
            .collect();
        if libraries.is_empty() {
            return Ok(HashSet::new());
        }
        let viewer = self.optical_import_viewer(actor).await?;
        let found = self
            .services
            .workflow
            .imports
            .optical_import_access(ids)
            .await?;
        Ok(found
            .into_iter()
            .filter(|import| match &import.library_id {
                Some(library) => libraries.contains(library),
                None => viewer.may_see_unplaced(&import.created_by),
            })
            .map(|import| import.id)
            .collect())
    }

    /// A page of the imports the caller may see, newest first: `first`
    /// (default 50, at most 200) after the cursor `after`.
    pub async fn optical_imports(
        &self,
        actor: &User,
        first: Option<usize>,
        after: Option<&str>,
        filter: &OpticalImportsFilter,
    ) -> AppResult<OpticalImportPage> {
        let libraries = self
            .authorized_library_ids(actor, None, LibraryPermission::ResolveImports)
            .await?;
        if libraries.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ));
        }
        let limit = first
            .unwrap_or(DEFAULT_OPTICAL_IMPORTS_PAGE)
            .clamp(1, MAX_OPTICAL_IMPORTS_PAGE);
        let listing = OpticalImportListing {
            state: filter.state,
            library_ids: Some(libraries),
            // An import with no library yet is listed to its owner, or to
            // an administrator.
            unplaced_owner: (!self.is_administrator(actor).await?).then(|| actor.id.clone()),
            after: after.map(decode_cursor).transpose()?,
            limit: limit + 1,
        };
        let mut items = self
            .services
            .workflow
            .imports
            .list_optical_imports(&listing)
            .await?;
        let has_next_page = items.len() > limit;
        items.truncate(limit);
        Ok(OpticalImportPage {
            end_cursor: items.last().map(encode_cursor),
            items,
            has_next_page,
        })
    }

    /// The titles of the import's disc that an operator picks from, read
    /// from its navigation files, or from the read folder once the read is
    /// ready: `first` (default 50, at most 200) after the title id `after`.
    /// A film's are the titles that could be the film; a series' those
    /// that could hold an episode. `ids` lists only the titles it names that
    /// could be offered at all, whatever their length, at most 200.
    ///
    /// A title of a series disc that holds several episodes is listed with
    /// its parts, each a run of its chapters: those `pieces` asks for, else
    /// those the disc's menu gives. They come right after the title and can
    /// be chosen like any other.
    ///
    /// Refuses with `OPTICAL_IMPORT_NOT_READY` before the disc is inspected,
    /// with `OPTICAL_SELECTION_TOO_LARGE` for more ids or parts than are
    /// listed at once, with the reason a part cannot be made
    /// ([`scryer_domain::OpticalPieceReason`]), with
    /// `OPTICAL_SELECTION_INVALID` for parts of a film's titles, and with
    /// `OPTICAL_DISABLED` in a build without media analysis.
    #[allow(clippy::too_many_arguments)]
    pub async fn optical_disc_titles(
        &self,
        actor: &User,
        import_id: &str,
        first: Option<usize>,
        after: Option<&str>,
        ids: Option<&[String]>,
        title_id: Option<&str>,
        pieces: Vec<OpticalTitlePieces>,
    ) -> AppResult<OpticalDiscTitlePage> {
        let parts: usize = pieces
            .iter()
            .map(|title| title.first_chapters.len().max(1))
            .sum();
        if parts > MAX_OPTICAL_DISC_TITLES_PAGE
            || ids.is_some_and(|ids| ids.len() > MAX_OPTICAL_DISC_TITLES_PAGE)
        {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::SelectionTooLarge,
                "Too many disc titles are asked for at once.",
            ));
        }
        let mut row = self.optical_import(actor, import_id).await?;
        if row.title_id.is_none()
            && let Some(title_id) = title_id
        {
            self.require_library_of(actor, title_id).await?;
            row.title_id = Some(title_id.to_owned());
        }
        let listed = self.optical_listed_titles(&row, ids, pieces).await?;
        let start = match after {
            None => 0,
            Some(after) => {
                listed
                    .titles
                    .iter()
                    .position(|title| title.id == after)
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            refusal::OpticalReason::CursorInvalid,
                            "The page cursor is not valid.",
                        )
                    })?
                    + 1
            }
        };
        let limit = first
            .unwrap_or(DEFAULT_OPTICAL_DISC_TITLES_PAGE)
            .clamp(1, MAX_OPTICAL_DISC_TITLES_PAGE);
        let mut titles: Vec<_> = listed
            .titles
            .into_iter()
            .skip(start)
            .take(limit + 1)
            .collect();
        let has_next_page = titles.len() > limit;
        titles.truncate(limit);
        Ok(OpticalDiscTitlePage {
            hold_reason: listed.hold_reason,
            automatic_title_id: listed.automatic_title_id,
            title_count: listed.title_count,
            end_cursor: titles.last().map(|title| title.id.clone()),
            titles,
            has_next_page,
        })
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn optical_listed_titles(
        &self,
        row: &OpticalImport,
        ids: Option<&[String]>,
        pieces: Vec<OpticalTitlePieces>,
    ) -> AppResult<crate::DiscFolderTitles> {
        use crate::import::disc_folder_pick;
        use crate::media::disc_selection::DiscEvidence;
        let disc = self.optical_probed_disc(row).await?;
        let title = match row.title_id.as_deref() {
            Some(title_id) => self.services.catalog.titles.get_by_id(title_id).await?,
            None => None,
        };
        if let Some(series) = title
            .as_ref()
            .filter(|title| crate::facet_definition(&title.facet).has_episodes)
        {
            // Titles named by id are listed whatever their length; the
            // floor still says which titles the play-alls are judged among.
            let floor_seconds = self.optical_episode_floor_seconds(&series.id).await?;
            let menu = self.optical_menu_now(row).await;
            let split = self
                .optical_title_splits(
                    series,
                    &tokio::sync::OnceCell::new(),
                    disc,
                    menu,
                    pieces,
                    false,
                )
                .await?;
            let mut disc = split.disc;
            split.splits.add_to(&mut disc);
            if let Some(ids) = ids {
                // A part named by its id is listed whoever made it; one the
                // title does not have is not listed, as no other unknown id
                // is.
                add_named_pieces(&mut disc, ids.iter().map(String::as_str));
            }
            let mut listed = disc_folder_pick::list_series_titles(
                &disc,
                floor_seconds,
                ids,
                &split.menu.play_alls(),
            );
            for title in &mut listed.titles {
                title.split = split.splits.shown(&title.id);
                // Its episodes are its parts, whatever is left over.
                if split.splits.part_count(&title.id) > 1 {
                    title.play_all = true;
                    title.possible_play_all = false;
                }
            }
            return Ok(listed);
        }
        if !pieces.is_empty() {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::SelectionInvalid,
                "Only a series disc's titles are split into episodes.",
            ));
        }
        let runtime_seconds = title
            .as_ref()
            .and_then(crate::import::workflow::disc_import::title_runtime_seconds);
        let mut listed = disc_folder_pick::list_titles(
            &disc,
            &DiscEvidence {
                runtime_seconds,
                lookup: None,
            },
        );
        if let Some(ids) = ids {
            listed.titles.retain(|title| ids.contains(&title.id));
        }
        Ok(listed)
    }

    /// The import's disc as its titles are offered: from the read folder
    /// once the read is ready, from the stored navigation files before.
    /// Refuses with `OPTICAL_IMPORT_NOT_READY` before the disc is inspected.
    #[cfg(feature = "runtime-media-analysis")]
    pub(crate) async fn optical_probed_disc(
        &self,
        row: &OpticalImport,
    ) -> AppResult<scryer_media_types::DiscMetadata> {
        let not_ready = || {
            AppError::validation_refused(
                refusal::OpticalReason::ImportNotReady,
                "The disc is not inspected yet.",
            )
        };
        if row.disc_fingerprint.is_none() || row.read_phase == OpticalReadPhase::Navigating {
            return Err(not_ready());
        }
        let scratch = self
            .transcode_scratch()
            .ok_or_else(not_ready)?
            .to_path_buf();
        let id = row.id.clone();
        // A read of chosen titles leaves no disc folder: its disc is known
        // from the stored navigation throughout.
        let read = row.disc_is_here();
        tokio::task::spawn_blocking(move || {
            if read {
                super::titles::probe_tree_blocking(&scratch, &id)
            } else {
                super::titles::probe_stored_navigation_blocking(&scratch, &id).map(|(_, disc)| disc)
            }
        })
        .await
        .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
        .map_err(|reason| {
            AppError::validation_refused(reason, "The disc's titles could not be read.")
        })
    }

    /// The ids of the titles the stored navigation files of the import `id`
    /// list, whatever became of its read; `None` when they cannot be read.
    #[cfg(feature = "runtime-media-analysis")]
    pub(crate) async fn optical_navigation_title_ids(&self, id: &str) -> Option<Vec<String>> {
        let scratch = self.transcode_scratch()?.to_path_buf();
        let import = id.to_owned();
        let read = tokio::task::spawn_blocking(move || {
            super::titles::probe_stored_navigation_blocking(&scratch, &import)
        })
        .await;
        match read {
            Ok(Ok((_, disc))) => Some(disc.titles.into_iter().map(|title| title.id).collect()),
            Ok(Err(reason)) => {
                tracing::warn!(
                    optical_import_id = id,
                    reason = reason.code(),
                    "could not list a disc's titles beside what was found of them"
                );
                None
            }
            Err(error) => {
                tracing::warn!(optical_import_id = id, error = %error, "could not list a disc's titles beside what was found of them");
                None
            }
        }
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    pub(crate) async fn optical_navigation_title_ids(&self, _id: &str) -> Option<Vec<String>> {
        None
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    async fn optical_listed_titles(
        &self,
        _row: &OpticalImport,
        _ids: Option<&[String]>,
        _pieces: Vec<OpticalTitlePieces>,
    ) -> AppResult<crate::DiscFolderTitles> {
        Err(AppError::validation_refused(
            refusal::OpticalReason::Disabled,
            "This build of Scryer does not read discs.",
        ))
    }

    /// Cancel the import `id`: its read ends, the import closes cancelled
    /// and its folder goes. A cancelled import is returned as it is. Only
    /// the import's owner or an administrator may. Refuses with
    /// `OPTICAL_IMPORT_ENDED` for one that completed or expired.
    pub async fn cancel_optical_import(&self, actor: &User, id: &str) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        if !self.optical_import_viewer(actor).await?.may_cancel(&row) {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::ActionPermissionDenied,
                "Only the import's owner or an administrator can cancel this import.",
            ));
        }
        let locks = &self.runtime.imports.optical_import_locks;
        // Closed under the import's lock, held only for that: the row read
        // again, no title of it is queued and no placement or read of it
        // starts while it closes.
        let (row, closed) = {
            let _titles = locks.lock(id).await;
            let row = self.optical_import(actor, id).await?;
            match row.state {
                OpticalImportState::Cancelled => {
                    // A cancel whose folder removal did not finish finishes it.
                    drop(_titles);
                    locks.placements_ended(id).await;
                    self.remove_optical_folder(id).await;
                    return Ok(row);
                }
                OpticalImportState::Open | OpticalImportState::Failed => {}
                OpticalImportState::Completed | OpticalImportState::Expired => {
                    return Err(AppError::validation_refused(
                        refusal::OpticalReason::ImportEnded,
                        "The optical import has already ended.",
                    ));
                }
            }
            // The row closes first: from then on nothing of the read writes
            // to it, and no placement of it starts. A placement already
            // running is told to stop; one past the point where its file
            // lands finishes.
            let closed = self
                .services
                .workflow
                .imports
                .cancel_optical_import(id, Utc::now())
                .await?;
            if let Some(import_id) = row.import_id.as_deref() {
                self.runtime
                    .imports
                    .active_streams
                    .close_import(import_id)
                    .await;
            }
            // A fetch of its menu and a scan of its titles free the drive now.
            self.runtime.imports.optical_menu_fetches.cancel(id);
            if let Some(scan) =
                super::records::lock(&self.runtime.imports.optical_title_scans).get(id)
            {
                scan.cancel();
            }
            if let Some(job_id) = row.read_job_id.as_deref() {
                self.cancel_transcode_job_now(job_id).await?;
            }
            if let Some(import_id) = row.import_id.as_deref() {
                self.cancel_disc_import_jobs_now(import_id).await?;
            }
            (row, closed)
        };
        // The titles end once every placement has stopped or landed, so a
        // title that landed stays placed; then the folder goes.
        locks.placements_ended(id).await;
        if let Some(import_id) = row.import_id.as_deref() {
            self.end_optical_titles_for_cancel(import_id).await?;
            self.runtime
                .imports
                .active_streams
                .forget_closed_import(import_id)
                .await;
        }
        self.remove_optical_folder(id).await;
        if closed {
            info!(optical_import_id = id, "an optical import was cancelled");
            self.announce_optical_import(id).await;
        }
        self.optical_import(actor, id).await
    }

    /// The copies of a cancelled import's titles end, and every title not
    /// yet ended ends cancelled with them, in one write.
    async fn end_optical_titles_for_cancel(&self, import_id: &str) -> AppResult<()> {
        use scryer_domain::{DiscImportTitleChange, DiscImportTitleState};
        // A copy whose placement stopped ends with the others.
        self.cancel_disc_import_jobs_now(import_id).await?;
        let imports = &self.services.workflow.imports;
        let at = Utc::now();
        let changes: Vec<DiscImportTitleChange> = imports
            .disc_import_titles(import_id)
            .await?
            .into_iter()
            .filter(|title| !title.state.is_ended())
            .map(|title| DiscImportTitleChange {
                import_id: title.import_id,
                disc_title_id: title.disc_title_id,
                from: vec![DiscImportTitleState::Pending, DiscImportTitleState::Running],
                state: DiscImportTitleState::Cancelled,
                job_id: title.job_id,
                reason_code: Some(refusal::OpticalReason::ImportCancelled.code().to_owned()),
                reason_facts_json: None,
                result_json: None,
                at,
            })
            .collect();
        if !changes.is_empty() {
            imports.change_disc_import_titles(&changes).await?;
        }
        Ok(())
    }

    /// Eject the disc in the drive `drive_id` and return once the worker
    /// says the tray opened. While an import is open on the drive only its
    /// owner or an administrator may; while it inspects or reads, no one
    /// may (`OPTICAL_DRIVE_BUSY`). A worker that could not eject refuses
    /// with its reason, or `OPTICAL_EJECT_FAILED` for one Scryer does not
    /// know.
    pub async fn eject_optical_disc(&self, actor: &User, drive_id: &str) -> AppResult<()> {
        let drives = self.optical_drives(actor).await?;
        let Some(drive) = drives.into_iter().find(|drive| drive.id == drive_id) else {
            return Err(self.unlisted_drive_refusal(drive_id).await?);
        };
        let open = self
            .services
            .workflow
            .imports
            .open_optical_import_on_drive(&drive.worker_id, &drive.drive.id)
            .await?;
        if let Some((_, owner, phase)) = &open {
            let (owner, phase) = (owner.as_str(), *phase);
            if matches!(
                phase,
                OpticalReadPhase::Navigating | OpticalReadPhase::Queued | OpticalReadPhase::Reading
            ) {
                return Err(AppError::validation_refused_with_facts(
                    refusal::OpticalReason::DriveBusy,
                    "The drive is busy.",
                    vec![RefusalFact::new("driveId", drive_id)],
                ));
            }
            if owner != actor.id.as_str() && !self.is_administrator(actor).await? {
                return Err(AppError::unauthorized_reason(
                    crate::AuthorizationReason::ActionPermissionDenied,
                    "Only the import's owner or an administrator can eject this disc.",
                ));
            }
        }
        self.take_drive_from_menu_fetch(&drive.worker_id, &drive.drive.id, drive.drive.generation)
            .await;
        let ejected = self
            .eject_disc_in(&drive.worker_id, &drive.drive.id, drive.drive.generation)
            .await;
        let code: OpticalEjectCode = match ejected {
            Ok(()) => {
                if let Some((id, _, OpticalReadPhase::Ready)) = open
                    && self
                        .disc_is_the_reads_own(&id, drive.drive.generation)
                        .await
                {
                    self.note_disc_eject(&id, OpticalDiscEject::Ejected, None)
                        .await;
                }
                return Ok(());
            }
            Err(code) => code,
        };
        Err(AppError::validation_refused_with_facts(
            code,
            "The disc was not ejected.",
            vec![RefusalFact::new("driveId", drive_id)],
        ))
    }

    /// Whether the disc at `generation` in the drive is the one the files
    /// of import `id` came from. A disc that cannot be told is not: the
    /// import then says its disc can be removed, as before.
    async fn disc_is_the_reads_own(&self, id: &str, generation: u64) -> bool {
        let read_job = match self
            .services
            .workflow
            .imports
            .optical_import_summary(id)
            .await
        {
            Ok(row) => row.and_then(|row| row.read_job_id),
            Err(error) => {
                tracing::warn!(optical_import_id = id, error = %error, "could not read an import whose drive was ejected");
                return false;
            }
        };
        let Some(read_job) = read_job else {
            return false;
        };
        match self.services.config.transcode_jobs.get(&read_job).await {
            Ok(job) => job
                .and_then(|job| job.optical)
                .is_some_and(|read| read.read_generation == Some(generation)),
            Err(error) => {
                tracing::warn!(optical_import_id = id, error = %error, "could not read the read of an import whose drive was ejected");
                false
            }
        }
    }

    /// Eject the disc at `generation` in the drive, and wait for the worker
    /// to say how it went: `Err` with why when it did not.
    async fn eject_disc_in(
        &self,
        worker_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> Result<(), OpticalEjectCode> {
        let request = scryer_domain::Id::new().0;
        tokio::time::timeout(
            EJECT_DEADLINE,
            self.services
                .config
                .transcode_worker_connections
                .eject_optical_disc(worker_id, drive_id, generation, &request),
        )
        .await
        .unwrap_or(Err(OpticalEjectCode::WorkerDisconnected))
    }

    /// Keep on the import what became of its disc. A failure to keep it
    /// is logged: the eject itself is done.
    async fn note_disc_eject(
        &self,
        id: &str,
        eject: OpticalDiscEject,
        code: Option<OpticalEjectCode>,
    ) {
        if let Err(error) = self
            .services
            .workflow
            .imports
            .note_optical_disc_eject(id, eject, code, Utc::now())
            .await
        {
            tracing::warn!(optical_import_id = id, error = %error, "could not keep what became of a disc");
        }
    }

    /// The operator's choice settled what the read of `row` could not read:
    /// when that kept its disc in the drive, eject it now, as the read's
    /// end would have. Runs beside the request.
    pub(super) fn eject_disc_once_settled(&self, row: &OpticalImport) {
        if !row.unreadable_pending {
            return;
        }
        let Some(job_id) = row.read_job_id.clone() else {
            return;
        };
        let (app, id) = (self.clone(), row.id.clone());
        self.transcode_queue()
            .spawn_optical_until(|stop| async move {
                match app.services.config.transcode_jobs.get(&job_id).await {
                    Ok(Some(job)) => {
                        if let Some(read) = job.optical {
                            app.eject_disc_after_read(&id, &read, &stop).await;
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        tracing::warn!(optical_import_id = %id, error = %error, "could not read the read of a settled import");
                    }
                }
            });
    }

    /// After a read that ended with every file, eject its disc when the
    /// operator asked for that and the import needs it no more: not while a
    /// title waits for the operator to accept what could not be read. Only
    /// the disc the read's files came from is ejected, and only while its
    /// drive is idle and ready: a drive being read or inspected, holding
    /// another disc, or whose worker is away is left alone. The worker
    /// refuses too while any job holds the drive. A failed eject, or one
    /// Scryer stopped before it was done (`stop`), is kept on the import
    /// and logged; the import goes on.
    pub(crate) async fn eject_disc_after_read(
        &self,
        id: &str,
        read: &crate::transcoding::jobs::OpticalRead,
        stop: &tokio_util::sync::CancellationToken,
    ) {
        match self
            .read_setting_bool_value(super::settings::EJECT_AFTER_READ, None)
            .await
        {
            Ok(Some(true)) => {}
            Ok(Some(false) | None) => return,
            Err(error) => {
                tracing::warn!(optical_import_id = id, error = %error, "could not read whether to eject after a read");
                return;
            }
        }
        let Some(generation) = read.read_generation else {
            return;
        };
        match self
            .services
            .workflow
            .imports
            .optical_import_summary(id)
            .await
        {
            Ok(Some(row)) if row.disc_release() == OpticalDiscRelease::Removable => {}
            Ok(_) => {
                info!(
                    optical_import_id = id,
                    "the disc was not ejected after its read: its import still needs it"
                );
                return;
            }
            Err(error) => {
                tracing::warn!(optical_import_id = id, error = %error, "could not read whether an import still needs its disc");
                return;
            }
        }
        let eject = async {
            if self
                .drive_ready_after_read(&read.worker_id, &read.drive_id, generation)
                .await
            {
                let ejected = self.eject_disc_in(&read.worker_id, &read.drive_id, generation);
                Some(ejected.await)
            } else {
                None
            }
        };
        let ejected = tokio::select! {
            biased;
            () = stop.cancelled() => Some(Err(OpticalEjectCode::Failed)),
            ejected = eject => ejected,
        };
        let Some(ejected) = ejected else {
            info!(
                optical_import_id = id,
                "the disc was not ejected after its read: its drive no longer holds it ready"
            );
            return;
        };
        match ejected {
            Ok(()) => {
                self.note_disc_eject(id, OpticalDiscEject::Ejected, None)
                    .await
            }
            Err(code) => {
                tracing::warn!(
                    optical_import_id = id,
                    code = code.as_str(),
                    "the disc was not ejected after its read"
                );
                self.note_disc_eject(id, OpticalDiscEject::Failed, Some(code))
                    .await
            }
        }
    }

    /// Whether the drive holds the disc at `generation` ready. A drive its
    /// worker has not let go of yet is waited for, at most
    /// [`DRIVE_RELEASE_WAIT`]; any other state answers at once.
    pub(super) async fn drive_ready_after_read(
        &self,
        worker_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> bool {
        use scryer_transcode_link::checkin::DriveState;
        let mut reports = self.transcode_queue().drive_reports();
        let released = async {
            loop {
                match self.optical_drive_now(worker_id, drive_id) {
                    Some((now, state)) if now == generation => match state {
                        DriveState::Ready => return true,
                        DriveState::Reading | DriveState::Loading => {}
                        DriveState::Empty
                        | DriveState::PermissionDenied
                        | DriveState::Unavailable
                        | DriveState::Faulted
                        | DriveState::Unknown => {
                            return false;
                        }
                    },
                    _ => return false,
                }
                if reports.changed().await.is_err() {
                    return false;
                }
            }
        };
        tokio::time::timeout(DRIVE_RELEASE_WAIT, released)
            .await
            .unwrap_or(false)
    }

    /// The worker's disc reading for its detail screen, the same for every
    /// worker, Scryer's own included: Scryer's switch, and what the worker
    /// reports.
    pub async fn optical_worker(
        &self,
        actor: &User,
        worker_id: &str,
    ) -> AppResult<OpticalWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        let reported = self
            .services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .find(|worker| worker.worker_id == worker_id);
        let enabled = self.optical_worker_enabled(worker_id).await?;
        // A worker that is not connected reports no name: its record has it.
        let stored_name = if reported.is_none() {
            self.services
                .config
                .transcode_workers
                .get(worker_id)
                .await?
                .map(|worker| worker.name)
        } else {
            None
        };
        let able = self
            .services
            .config
            .transcode_worker_connections
            .disc_and_menu_workers()
            .iter()
            .any(|id| id == worker_id);
        Ok(optical_worker_view(
            worker_id,
            reported,
            stored_name,
            enabled,
            able,
        ))
    }

    /// The disc reading of every connected worker that reports any, Scryer's
    /// own included, by worker id, as [`Self::optical_worker`] gives each.
    /// Requires the transcode worker administration permission.
    pub async fn optical_workers(&self, actor: &User) -> AppResult<Vec<OpticalWorkerView>> {
        self.require_transcode_worker_admin(actor).await?;
        let disabled = self.optical_disabled_workers().await?;
        let able: std::collections::HashSet<String> = self
            .services
            .config
            .transcode_worker_connections
            .disc_and_menu_workers()
            .into_iter()
            .collect();
        let mut views: Vec<OpticalWorkerView> = self
            .services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .map(|worker| {
                let id = worker.worker_id.clone();
                let enabled = !disabled.contains(&id);
                optical_worker_view(&id, Some(worker), None, enabled, able.contains(&id))
            })
            .collect();
        views.sort_by(|a, b| a.worker_id.cmp(&b.worker_id));
        views.dedup_by(|a, b| a.worker_id == b.worker_id);
        Ok(views)
    }

    /// A build without media analysis inspects no disc: the entry point
    /// stays so callers need no feature of their own.
    #[cfg(not(feature = "runtime-media-analysis"))]
    pub async fn inspect_optical_disc(&self, actor: &User, _drive_id: &str) -> AppResult<String> {
        self.require_any_library_permission(actor, LibraryPermission::ResolveImports)
            .await?;
        Err(AppError::validation_refused(
            refusal::OpticalReason::Disabled,
            "This build of Scryer does not read discs.",
        ))
    }

    /// The caller as a viewer of optical imports, read once for any number
    /// of them.
    pub async fn optical_import_viewer(&self, actor: &User) -> AppResult<OpticalImportViewer> {
        Ok(OpticalImportViewer {
            actor_id: actor.id.clone(),
            administrator: self.is_administrator(actor).await?,
        })
    }

    /// Whether the caller holds every app permission an administrator has.
    async fn is_administrator(&self, actor: &User) -> AppResult<bool> {
        let authorization = self.authorization_for_actor(actor).await?;
        Ok(
            crate::identity::authorization::holds_every_administrator_app_permission(
                &authorization,
            ),
        )
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use crate::RefusalFactValue;

    fn row() -> OpticalImport {
        OpticalImport::navigating(
            "id-1".into(),
            "owner".into(),
            "worker".into(),
            "drive".into(),
            DateTime::from_timestamp(1_750_000_000, 123_456_789).unwrap(),
        )
    }

    #[test]
    fn stored_facts_keep_known_names_with_text_or_a_list_of_text() {
        let stored = r#"{"other":"x","titleIds":["1","2"],"driveId":"sr0","files":["a",1],
            "bytes":7,"reader":null,"discType":{"a":[1]}}"#;
        assert_eq!(
            stored_facts(Some(stored)),
            [
                RefusalFact::new("driveId", "sr0"),
                RefusalFact::list("titleIds", vec!["1".into(), "2".into()]),
            ]
        );
        for none in [None, Some("[]"), Some("not json")] {
            assert!(stored_facts(none).is_empty());
        }
    }

    #[test]
    fn a_cursor_reads_back_and_a_bad_one_is_refused() {
        let row = row();
        let (at, id) = decode_cursor(&encode_cursor(&row)).unwrap();
        assert_eq!((at, id.as_str()), (row.created_at, row.id.as_str()));
        for bad in ["", "no-bar", "nonsense|id", "2026-01-01T00:00:00Z|"] {
            let error = decode_cursor(bad).unwrap_err();
            assert_eq!(
                error.validation_reason(),
                Some(refusal::OpticalReason::CursorInvalid.code())
            );
        }
    }

    #[test]
    fn attention_facts_name_the_worker_or_drive_the_code_is_about() {
        let mut row = row();
        assert!(optical_attention_facts(&row).is_empty());
        row.attention_code = Some(refusal::OpticalReason::WorkerDisconnected.code().into());
        let facts = optical_attention_facts(&row);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].key, "workerId");
        assert_eq!(facts[0].value, RefusalFactValue::Text("worker".into()));
        row.attention_code = Some(refusal::OpticalReason::DiscRemoved.code().into());
        row.attention_facts_json =
            Some(r#"{"files":["BDMV/STREAM/00001.m2ts"],"other":"x"}"#.into());
        let facts = optical_attention_facts(&row);
        let keys: Vec<&str> = facts.iter().map(|fact| fact.key).collect();
        assert_eq!(keys, ["files", "driveId"]);
        assert_eq!(
            facts[0].value,
            RefusalFactValue::List(vec!["BDMV/STREAM/00001.m2ts".into()])
        );
        assert_eq!(
            facts[1].value,
            RefusalFactValue::Text("worker:drive".into())
        );
    }

    #[test]
    fn readers_tried_read_back_and_a_bad_list_is_none() {
        let mut row = row();
        assert!(optical_readers_tried(&row).is_empty());
        row.readers_tried_json =
            r#"[{"reader":"free_mkv","end":"OPTICAL_READER_FAILED"},{"reader":"make_mkv"}]"#.into();
        let tried = optical_readers_tried(&row);
        assert_eq!(tried.len(), 2);
        assert_eq!(
            tried[0].end.as_deref(),
            Some(refusal::OpticalReason::ReaderFailed.code())
        );
        assert_eq!(tried[1].end, None);
        // An entry stored before the byte counts, or without them, has none.
        assert_eq!((tried[0].read_bytes, tried[0].total_bytes), (None, None));
        row.readers_tried_json =
            r#"[{"reader":"free_mkv","end":"OPTICAL_READER_FAILED","read_bytes":0,"total_bytes":9}]"#
                .into();
        let tried = optical_readers_tried(&row);
        assert_eq!(
            (tried[0].read_bytes, tried[0].total_bytes),
            (Some(0), Some(9))
        );
        row.readers_tried_json = "not json".into();
        assert!(optical_readers_tried(&row).is_empty());
    }

    #[test]
    fn a_worker_view_names_the_worker_and_marks_scryers_own() {
        let reported = |id: &str, name: &str| super::super::inventory::OpticalWorker {
            worker_id: id.into(),
            name: name.into(),
            off: true,
            started_at: None,
            optical: None,
        };
        let own = optical_worker_view(
            crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID,
            Some(reported("local", "Scryer")),
            None,
            true,
            true,
        );
        assert_eq!((own.name.as_deref(), own.own), (Some("Scryer"), true));
        assert_eq!(own.does_disc_and_menu_work, Some(true));
        let enrolled = optical_worker_view(
            "worker-1",
            Some(reported("worker-1", "Den")),
            None,
            true,
            false,
        );
        assert_eq!(
            (enrolled.name.as_deref(), enrolled.own),
            (Some("Den"), false)
        );
        let gone = optical_worker_view("worker-1", None, Some("Den".into()), true, false);
        // Nothing is said of the ffmpeg of a worker that is not connected.
        assert_eq!(enrolled.does_disc_and_menu_work, Some(false));
        assert_eq!(gone.does_disc_and_menu_work, None);
        assert_eq!(
            (gone.name.as_deref(), gone.reading),
            (Some("Den"), OpticalWorkerReading::Disconnected)
        );
        assert_eq!(
            optical_worker_view("unknown", None, None, true, false).name,
            None
        );
    }
}
