//! Reading only the chosen titles of a disc, with MakeMKV: which of the
//! disc's titles it can deliver, as its own scan of the disc says, what is
//! asked of it for each, and the MKVs that arrived.
//!
//! A title is matched by the playlist or whole clip it is and the exact
//! clips it plays, never by its runtime or place in a list. The scan is
//! kept in the import's folder, so a read started again needs no other.

use std::path::{Path, PathBuf};

use scryer_domain::{OpticalCopyMode, OpticalTitleReason};
use scryer_media_types::DvdNavigationWarning;
use scryer_transcode_link::titles::{TitleScan, TitleUnmapped};
use serde::{Deserialize, Serialize};

use super::{folder, refusal};
use crate::disk::{Access, Disk, IfPresent, Replace};
use crate::reason_codes::StoredReason;

/// MakeMKV's titles of the disc, in the import's folder.
pub const SCAN_FILE: &str = "title-scan.json";
/// The folder of the chosen titles' MKVs, in the import's folder.
pub const TITLES_FOLDER: &str = "titles";
/// Which titles arrived, beside their MKVs.
const ARRIVED_FILE: &str = "arrived.json";

/// How long a scan may take. MakeMKV opens the disc for it, about a minute,
/// and longer on a slow drive or damaged disc.
#[cfg(feature = "runtime-media-analysis")]
const SCAN_DEADLINE: std::time::Duration = std::time::Duration::from_secs(30 * 60);

/// A chosen title whose MKV is in the import's folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrivedTitle {
    pub disc_title_id: String,
    pub size: u64,
    /// The BLAKE3 the worker sent and Scryer checked, in hex.
    pub blake3: String,
}

/// Why a title of a disc is not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalTitleNotOfferedReason {
    /// Scryer could not follow the title's navigation, so it cannot tell
    /// what the title plays.
    NavigationUnsupported,
    /// Scryer cannot read what the title plays.
    Unsupported,
    /// The title is a still picture.
    Still,
    /// The title plays one of its clips more than once, as a loop behind a
    /// menu does.
    RepeatsClip,
    /// MakeMKV cannot deliver the title alone.
    Reader(OpticalTitleReason),
}

/// A title of a disc that is not offered, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalTitleNotOffered {
    pub disc_title_id: String,
    pub reason: OpticalTitleNotOfferedReason,
    /// What of its navigation Scryer could not follow, each once; empty for
    /// any reason but [`OpticalTitleNotOfferedReason::NavigationUnsupported`].
    pub navigation: Vec<DvdNavigationWarning>,
    /// Known for a title the inspection withholds.
    pub duration_seconds: Option<f64>,
}

/// A page of the titles of an import's disc that are not offered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpticalTitlesNotOfferedPage {
    /// Whether MakeMKV's scan of the disc is among what they rest on.
    pub scanned: bool,
    pub titles: Vec<OpticalTitleNotOffered>,
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}

/// Why a title has no match among MakeMKV's, in the import's terms.
pub fn unmapped_reason(unmapped: TitleUnmapped) -> OpticalTitleReason {
    match unmapped {
        TitleUnmapped::NotListed => OpticalTitleReason::NotListed,
        TitleUnmapped::ClipNotOffered => OpticalTitleReason::ClipNotOffered,
        TitleUnmapped::ListedMoreThanOnce => OpticalTitleReason::ListedMoreThanOnce,
        TitleUnmapped::ClipsDiffer => OpticalTitleReason::ClipsDiffer,
        TitleUnmapped::ClipsUnknown => OpticalTitleReason::ClipsUnknown,
        TitleUnmapped::OutputUnnamed => OpticalTitleReason::OutputUnnamed,
        TitleUnmapped::Unknown => OpticalTitleReason::NotMapped,
    }
}

/// The name of a title's MKV: built from the title's id, never the id
/// itself.
fn title_file(disc_title_id: &str) -> String {
    let name = blake3::hash(disc_title_id.as_bytes()).to_hex();
    format!("{}.mkv", &name.as_str()[..16])
}

/// Where the MKV of the title `disc_title_id` is kept.
pub fn title_path(scratch: &Path, id: &str, disc_title_id: &str) -> Option<PathBuf> {
    Some(
        folder::import_folder(scratch, id)?
            .join(TITLES_FOLDER)
            .join(title_file(disc_title_id)),
    )
}

/// Keep a scan in the import's folder, in place of an earlier one. A folder
/// that is gone is not made again.
pub(super) fn store_scan_blocking(
    scratch: &Path,
    id: &str,
    scan: &TitleScan,
) -> Result<(), refusal::OpticalReason> {
    let folder =
        folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    folder::create_parents_blocking(&folder, [SCAN_FILE])?;
    write_blocking(&folder.join(SCAN_FILE), scan)
}

/// The import's scan, read back.
pub(super) fn read_scan_blocking(
    scratch: &Path,
    id: &str,
) -> Result<TitleScan, refusal::OpticalReason> {
    let file = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(SCAN_FILE);
    let bytes = Disk::process()
        .read_blocking(&file)
        .map_err(|_| refusal::OpticalReason::TitleScanRequired)?;
    scryer_codec::json::from_slice::<TitleScan>(&bytes)
        .ok()
        .filter(|scan| scan.validate().is_ok())
        .ok_or(refusal::OpticalReason::TitleScanRequired)
}

fn write_blocking<T: Serialize>(path: &Path, value: &T) -> Result<(), refusal::OpticalReason> {
    let encoded =
        scryer_codec::json::to_vec(value).map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    Disk::process()
        .write_durable_blocking(path, &encoded, Replace::Allowed, Access::OwnerOnly)
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)
}

/// What the reads of an import's chosen titles left: the MKVs that arrived,
/// and why each other title that was asked for did not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitlesRead {
    pub arrived: Vec<ArrivedTitle>,
    missing: Vec<MissingTitle>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct MissingTitle {
    disc_title_id: String,
    reason: StoredReason<OpticalTitleReason>,
}

impl TitlesRead {
    /// The title's MKV, or why there is none.
    pub fn of(&self, disc_title_id: &str) -> Result<&ArrivedTitle, OpticalTitleReason> {
        if let Some(arrived) = self
            .arrived
            .iter()
            .find(|title| title.disc_title_id == disc_title_id)
        {
            return Ok(arrived);
        }
        Err(self
            .missing
            .iter()
            .find(|title| title.disc_title_id == disc_title_id)
            .and_then(|title| title.reason.known())
            .unwrap_or(OpticalTitleReason::NotRead))
    }
}

/// What the import's reads of chosen titles left so far; nothing before the
/// first.
pub fn titles_read_blocking(
    scratch: &Path,
    id: &str,
) -> Result<TitlesRead, refusal::OpticalReason> {
    let file = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(TITLES_FOLDER)
        .join(ARRIVED_FILE);
    match Disk::process().read_blocking(&file).if_present() {
        Ok(Some(bytes)) => scryer_codec::json::from_slice(&bytes)
            .map_err(|_| refusal::OpticalReason::ReadIncomplete),
        Ok(None) => Ok(TitlesRead::default()),
        Err(_) => Err(refusal::OpticalReason::ReadIncomplete),
    }
}

/// Move the MKVs of `titles`, each from its upload, into the import's
/// folder and note them as arrived, and note why each of `missing` did not.
/// An MKV an earlier read left for the same title is replaced; one it left
/// for a title that did not arrive this time stands. With `resuming`, a move
/// cut short before goes on: an upload that is gone while a file of its
/// length is in its title's place was moved then. What a failure leaves
/// moved goes back, so the next read finds it where it was accepted.
pub(crate) fn keep_titles_blocking(
    scratch: &Path,
    id: &str,
    titles: Vec<(PathBuf, ArrivedTitle)>,
    missing: Vec<(String, OpticalTitleReason)>,
    resuming: bool,
) -> Result<(), refusal::OpticalReason> {
    let folder =
        folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let listed = format!("{TITLES_FOLDER}/{ARRIVED_FILE}");
    folder::create_parents_blocking(&folder, [listed.as_str()])?;
    let mut read = titles_read_blocking(scratch, id)?;
    let mut moves = Vec::with_capacity(titles.len());
    for (from, title) in titles {
        let to = title_path(scratch, id, &title.disc_title_id)
            .ok_or(refusal::OpticalReason::ReadIncomplete)?;
        moves.push((from, to, title.size));
        read.arrived
            .retain(|kept| kept.disc_title_id != title.disc_title_id);
        read.missing
            .retain(|kept| kept.disc_title_id != title.disc_title_id);
        read.arrived.push(title);
    }
    for (disc_title_id, reason) in missing {
        read.missing
            .retain(|kept| kept.disc_title_id != disc_title_id);
        read.missing.push(MissingTitle {
            disc_title_id,
            reason: reason.into(),
        });
    }
    folder::move_all_or_none_blocking(&moves, resuming, || {
        write_blocking(&folder.join(listed), &read)
    })
}

#[cfg(feature = "runtime-media-analysis")]
pub(super) use mapping::chosen_requests;
#[cfg(feature = "runtime-media-analysis")]
mod mapping {
    use std::collections::HashMap;

    use scryer_domain::DiscTitleId;
    use scryer_media_types::{DiscMetadata, DiscTitle};
    use scryer_transcode_command::{TitleRequest, TitleSource};
    use scryer_transcode_link::titles::{map, title_cap};

    use super::super::titles::title_bytes;
    use super::*;
    use crate::media::disc_selection::clip_number;

    /// A Blu-ray stream file is padded to whole units of this many bytes.
    const ALIGNED_UNIT: u64 = 6144;

    /// What MakeMKV is asked for the title: a DVD's by its number and every
    /// cell it plays, a Blu-ray's by its playlist, or for a title made of one
    /// play item the clip that item plays whole. The cap is not known yet.
    fn request(
        title: &DiscTitle,
        lengths: &HashMap<String, u64>,
    ) -> Result<TitleRequest, OpticalTitleReason> {
        // MakeMKV writes a title whole.
        if matches!(DiscTitleId::parse(&title.id), DiscTitleId::Chapters { .. }) {
            return Err(OpticalTitleReason::PartOfClip);
        }
        if !title.segments.is_empty() && title.segments.iter().all(|cell| cell.dvd_cell.is_some()) {
            // MakeMKV names a DVD title's cells by their place, from 1.
            let cells =
                u32::try_from(title.segments.len()).map_err(|_| OpticalTitleReason::NotMapped)?;
            return Ok(TitleRequest {
                source: TitleSource::Title {
                    number: title
                        .id
                        .parse()
                        .map_err(|_| OpticalTitleReason::NotMapped)?,
                },
                clips: (1..=cells).collect(),
                max_bytes: 1,
            });
        }
        let clips = title
            .segments
            .iter()
            .map(|segment| clip_number(&segment.path))
            .collect::<Option<Vec<u32>>>()
            .filter(|clips| !clips.is_empty())
            .ok_or(OpticalTitleReason::NotMapped)?;
        let source = if title.part_of.is_none() {
            TitleSource::Playlist {
                number: title
                    .id
                    .parse()
                    .map_err(|_| OpticalTitleReason::NotMapped)?,
            }
        } else {
            let ([item], [segment], [number]) = (
                title.play_items.as_slice(),
                title.segments.as_slice(),
                clips.as_slice(),
            ) else {
                return Err(OpticalTitleReason::NotMapped);
            };
            let listed = lengths.get(&segment.path.to_ascii_uppercase());
            let whole = item.byte_offset == Some(0)
                && item
                    .byte_length
                    .zip(listed)
                    .is_some_and(|(played, held)| played <= *held && *held - played < ALIGNED_UNIT);
            if !whole {
                return Err(OpticalTitleReason::PartOfClip);
            }
            TitleSource::Clip { number: *number }
        };
        Ok(TitleRequest {
            source,
            clips,
            max_bytes: 1,
        })
    }

    /// For each title of `disc` whose id `wanted` takes, in the disc's
    /// order: what MakeMKV is asked for, its size bounded by MakeMKV's own
    /// estimate, or by the bytes the title plays when it gave none; or why
    /// it cannot deliver the title.
    pub(in super::super) fn chosen_requests(
        disc: &DiscMetadata,
        listing: &folder::Listing,
        scan: &TitleScan,
        wanted: impl Fn(&str) -> bool,
    ) -> Vec<(String, Result<TitleRequest, OpticalTitleReason>)> {
        let lengths: HashMap<String, u64> = listing
            .files
            .iter()
            .map(|file| (file.path.to_ascii_uppercase(), file.length))
            .collect();
        let estimates: HashMap<u32, Option<u64>> = scan
            .titles
            .iter()
            .map(|title| (title.index, title.bytes))
            .collect();
        disc.titles
            .iter()
            .filter(|title| wanted(&title.id))
            .map(|title| {
                let asked = request(title, &lengths).and_then(|mut request| {
                    let index = map(std::slice::from_ref(&request), &scan.titles)
                        .pop()
                        .unwrap_or(Err(TitleUnmapped::Unknown))
                        .map_err(unmapped_reason)?;
                    let bytes = estimates
                        .get(&index)
                        .copied()
                        .flatten()
                        .filter(|bytes| *bytes > 0)
                        .unwrap_or_else(|| title_bytes(title, listing));
                    request.max_bytes = title_cap(bytes);
                    Ok(request)
                });
                (title.id.clone(), asked)
            })
            .collect()
    }
}

#[cfg(feature = "runtime-media-analysis")]
mod scan {
    use std::collections::HashSet;

    use chrono::Utc;
    use scryer_domain::{
        OpticalImport, OpticalImportState, OpticalTitleScan, OpticalTitleScanStart, User,
    };
    use scryer_transcode_link::checkin::DriveState;
    use tokio_util::sync::CancellationToken;
    use tracing::{info, warn};

    use super::super::access::{DEFAULT_OPTICAL_DISC_TITLES_PAGE, MAX_OPTICAL_DISC_TITLES_PAGE};
    use super::super::records::lock;
    use super::*;
    use crate::media::disc_selection::{TitleWithheld, withheld_titles};
    use crate::{AppError, AppResult, AppUseCase};

    impl AppUseCase {
        /// Have the drive's worker scan its disc for the titles MakeMKV
        /// finds, which a read of chosen titles needs. The scan runs behind
        /// the request and holds the drive; its outcome is recorded on the
        /// import (`title_scan`, `title_scan_code`) and announced. A scan
        /// already running is left to run. Refuses with
        /// `OPTICAL_IMPORT_NOT_READY` unless a read could be started, with
        /// `OPTICAL_WORKER_FFMPEG_UNSUPPORTED` where the worker's ffmpeg does
        /// no disc work, with `OPTICAL_WORKER_PAUSED` while the worker is
        /// paused on its machine, with the worker's reason from
        /// [`Self::optical_titles_mode`], and with the drive's when it holds
        /// no ready disc.
        pub async fn scan_optical_titles(
            &self,
            actor: &User,
            id: &str,
        ) -> AppResult<OpticalImport> {
            let row = self.optical_import(actor, id).await?;
            if !self.optical_enabled().await? {
                return Err(AppError::validation_refused(
                    refusal::OpticalReason::Disabled.code(),
                    "Optical imports are disabled.",
                ));
            }
            self.ensure_transcoding_allowed()?;
            if row.state != OpticalImportState::Open {
                return Err(AppError::validation_refused(
                    refusal::OpticalReason::ImportEnded.code(),
                    "The optical import has already ended.",
                ));
            }
            if row.title_scan == OpticalTitleScan::Scanning {
                return Ok(row);
            }
            self.ensure_optical_worker_takes_work(&row.worker_id)
                .await?;
            self.optical_titles_mode(&row)?;
            let fingerprint = row
                .disc_fingerprint
                .as_deref()
                .and_then(|hex| blake3::Hash::from_hex(hex).ok())
                .map(|hash| *hash.as_bytes())
                .ok_or_else(not_ready)?;
            let refused = |reason: refusal::OpticalReason| {
                AppError::validation_refused(reason.code(), "The drive cannot scan its disc now.")
            };
            if let Some((generation, _)) = self.optical_drive_now(&row.worker_id, &row.drive_id) {
                self.take_drive_from_menu_fetch(&row.worker_id, &row.drive_id, generation)
                    .await;
            }
            let generation = match self.optical_drive_now(&row.worker_id, &row.drive_id) {
                Some((generation, DriveState::Ready)) => generation,
                Some((_, DriveState::Reading | DriveState::Loading)) => {
                    return Err(refused(refusal::OpticalReason::DriveBusy));
                }
                Some((_, DriveState::PermissionDenied)) => {
                    return Err(refused(refusal::OpticalReason::DrivePermissionDenied));
                }
                Some((_, DriveState::Empty)) => {
                    return Err(refused(refusal::OpticalReason::DiscRemoved));
                }
                Some((_, DriveState::Unavailable | DriveState::Faulted | DriveState::Unknown)) => {
                    return Err(refused(refusal::OpticalReason::DiscUnreadable));
                }
                None => return Err(refused(refusal::OpticalReason::WorkerDisconnected)),
            };
            // Counted as running before the row says so, so no
            // reconciliation takes this scan for one an earlier process left.
            let running = Running::begin(self, &row.id);
            match self
                .services
                .workflow
                .imports
                .start_optical_title_scan(&row.id, Utc::now())
                .await?
            {
                OpticalTitleScanStart::Started => {}
                OpticalTitleScanStart::NotReady => return Err(not_ready()),
                OpticalTitleScanStart::DriveBusy => {
                    return Err(refused(refusal::OpticalReason::DriveBusy));
                }
            }
            self.announce_optical_import(&row.id).await;
            let app = self.clone();
            self.transcode_queue()
                .spawn_optical_until(move |stop| async move {
                    app.run_title_scan(&row, generation, fingerprint, &running, &stop)
                        .await;
                    drop(running);
                    app.announce_optical_import(&row.id).await;
                });
            self.optical_import(actor, id).await
        }

        async fn run_title_scan(
            &self,
            row: &OpticalImport,
            generation: u64,
            fingerprint: [u8; 32],
            running: &Running,
            stop: &CancellationToken,
        ) {
            // One that began before the row said the scan runs.
            self.take_drive_from_menu_fetch(&row.worker_id, &row.drive_id, generation)
                .await;
            let job = super::super::navigation_job_id();
            // Leaving the wait has the worker stop the scan and free the
            // drive.
            let scanned = tokio::select! {
                biased;
                // The next start ends the scan as one nothing runs.
                () = stop.cancelled() => return,
                () = running.cancel.cancelled() => return,
                scanned = tokio::time::timeout(SCAN_DEADLINE, self
                    .services
                    .config
                    .transcode_worker_connections
                    .optical_title_scan(
                        &row.worker_id,
                        &job,
                        &row.drive_id,
                        generation,
                        fingerprint,
                    )) => match scanned {
                        Ok(scanned) => scanned.map_err(refusal::DriveRequestError::reason),
                        Err(_) => Err(refusal::OpticalReason::TitleScanTimedOut),
                    },
            };
            let kept = match scanned {
                Ok(scan) => self.keep_title_scan(row, scan).await,
                Err(reason) => Err(reason),
            };
            match &kept {
                Ok(titles) => {
                    info!(optical_import_id = %row.id, titles, "scanned a disc for MakeMKV's titles")
                }
                Err(reason) => {
                    warn!(optical_import_id = %row.id, worker_id = %row.worker_id, reason = reason.code(), "could not scan a disc for MakeMKV's titles")
                }
            }
            if let Err(error) = self
                .services
                .workflow
                .imports
                .finish_optical_title_scan(&row.id, kept.err(), Utc::now())
                .await
            {
                warn!(optical_import_id = %row.id, error = %error, "could not record a disc's title scan");
            }
        }

        /// Keep the scan in the import's folder, under the folder's lock.
        async fn keep_title_scan(
            &self,
            row: &OpticalImport,
            scan: TitleScan,
        ) -> Result<usize, refusal::OpticalReason> {
            let scratch = self
                .transcode_scratch()
                .ok_or(refusal::OpticalReason::ReadIncomplete)?
                .to_path_buf();
            let _folder = self.optical_previews_state().folders.lock(&row.id).await;
            let (id, titles) = (row.id.clone(), scan.titles.len());
            tokio::task::spawn_blocking(move || store_scan_blocking(&scratch, &id, &scan))
                .await
                .map_err(|_| refusal::OpticalReason::ReadIncomplete)??;
            Ok(titles)
        }

        /// The titles of the import's disc that are not offered, each with
        /// why: `first` (default 50, at most 200) after the title id
        /// `after`.
        ///
        /// First, for a series, those as long as an episode that Scryer
        /// itself leaves out of the disc's titles, in the disc's order. Then,
        /// once MakeMKV scanned the disc, those it cannot deliver alone, as
        /// its scan says, and the parts the disc's menu splits a title into.
        /// A title is listed once. Until the import has a library title of
        /// its own they are for `title_id`'s, as the disc's titles are.
        /// Refuses with `OPTICAL_IMPORT_NOT_READY` for a series before the
        /// disc is inspected.
        pub async fn optical_titles_not_offered(
            &self,
            actor: &User,
            id: &str,
            first: Option<usize>,
            after: Option<&str>,
            title_id: Option<&str>,
        ) -> AppResult<OpticalTitlesNotOfferedPage> {
            let mut row = self.optical_import(actor, id).await?;
            if row.title_id.is_none()
                && let Some(title_id) = title_id
            {
                self.require_library_of(actor, title_id).await?;
                row.title_id = Some(title_id.to_owned());
            }
            let mut found = self.optical_titles_withheld(&row).await?;
            let scanned = row.title_scan == OpticalTitleScan::Ready;
            if scanned {
                let mut listed: HashSet<String> = found
                    .iter()
                    .map(|title| title.disc_title_id.clone())
                    .collect();
                let asked = self.optical_title_requests(&row, None).await?;
                let pieces = self.optical_menu_piece_ids(&row).await?;
                found.extend(
                    asked
                        .into_iter()
                        .filter_map(|(id, asked)| Some((id, asked.err()?)))
                        .chain(
                            pieces
                                .into_iter()
                                .map(|id| (id, OpticalTitleReason::PartOfClip)),
                        )
                        .filter(|(id, _)| listed.insert(id.clone()))
                        .map(|(disc_title_id, reason)| OpticalTitleNotOffered {
                            disc_title_id,
                            reason: OpticalTitleNotOfferedReason::Reader(reason),
                            navigation: Vec::new(),
                            duration_seconds: None,
                        }),
                );
            }
            let start = match after {
                None => 0,
                Some(after) => {
                    found
                        .iter()
                        .position(|title| title.disc_title_id == after)
                        .ok_or_else(|| {
                            AppError::validation_refused(
                                refusal::OpticalReason::CursorInvalid.code(),
                                "The page cursor is not valid.",
                            )
                        })?
                        + 1
                }
            };
            let limit = first
                .unwrap_or(DEFAULT_OPTICAL_DISC_TITLES_PAGE)
                .clamp(1, MAX_OPTICAL_DISC_TITLES_PAGE);
            let mut titles: Vec<_> = found.into_iter().skip(start).take(limit + 1).collect();
            let has_next_page = titles.len() > limit;
            titles.truncate(limit);
            Ok(OpticalTitlesNotOfferedPage {
                scanned,
                end_cursor: titles.last().map(|title| title.disc_title_id.clone()),
                titles,
                has_next_page,
            })
        }

        /// The titles of a series import's disc as long as an episode that
        /// are left out of its titles; none for an import that is not of a
        /// series.
        async fn optical_titles_withheld(
            &self,
            row: &OpticalImport,
        ) -> AppResult<Vec<OpticalTitleNotOffered>> {
            let Some(title_id) = row.title_id.as_deref() else {
                return Ok(Vec::new());
            };
            let title = self.services.catalog.titles.get_by_id(title_id).await?;
            let Some(series) =
                title.filter(|title| crate::facet_definition(&title.facet).has_episodes)
            else {
                return Ok(Vec::new());
            };
            let floor_seconds = self.optical_episode_floor_seconds(&series.id).await?;
            let disc = self.optical_probed_disc(row).await?;
            let mut listed = HashSet::new();
            Ok(withheld_titles(&disc, floor_seconds)
                .filter(|(title, _)| listed.insert(title.id.as_str()))
                .map(|(title, why)| {
                    let mut navigation = Vec::new();
                    let reason = match why {
                        TitleWithheld::Unsupported => {
                            for warning in DvdNavigationWarning::of(title) {
                                if !navigation.contains(&warning) {
                                    navigation.push(warning);
                                }
                            }
                            if navigation.is_empty() {
                                OpticalTitleNotOfferedReason::Unsupported
                            } else {
                                OpticalTitleNotOfferedReason::NavigationUnsupported
                            }
                        }
                        TitleWithheld::Still => OpticalTitleNotOfferedReason::Still,
                        TitleWithheld::RepeatsClip => OpticalTitleNotOfferedReason::RepeatsClip,
                    };
                    OpticalTitleNotOffered {
                        disc_title_id: title.id.clone(),
                        reason,
                        navigation,
                        duration_seconds: title.duration_seconds,
                    }
                })
                .collect())
        }

        /// What MakeMKV is asked for each title of `ids`, or of the whole
        /// disc, from the stored navigation and scan.
        pub(in super::super) async fn optical_title_requests(
            &self,
            row: &OpticalImport,
            ids: Option<Vec<String>>,
        ) -> AppResult<
            Vec<(
                String,
                Result<scryer_transcode_command::TitleRequest, OpticalTitleReason>,
            )>,
        > {
            let scratch = self
                .transcode_scratch()
                .ok_or_else(not_ready)?
                .to_path_buf();
            let id = row.id.clone();
            tokio::task::spawn_blocking(move || {
                let scan = read_scan_blocking(&scratch, &id)?;
                let (listing, disc) = super::super::titles::probe_stored_titles_blocking(
                    &scratch,
                    &id,
                    ids.iter().flatten().map(String::as_str),
                )?;
                let ids: Option<std::collections::HashSet<String>> =
                    ids.map(|ids| ids.into_iter().collect());
                Ok(chosen_requests(&disc, &listing, &scan, |id| {
                    ids.as_ref().is_none_or(|ids| ids.contains(id))
                }))
            })
            .await
            .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
            .map_err(|reason: refusal::OpticalReason| {
                AppError::validation_refused(reason.code(), "The disc's titles could not be read.")
            })
        }
    }

    /// A scan this process runs, until it is dropped.
    struct Running {
        app: AppUseCase,
        id: String,
        cancel: CancellationToken,
    }

    impl Running {
        fn begin(app: &AppUseCase, id: &str) -> Self {
            let cancel = CancellationToken::new();
            lock(&app.runtime.imports.optical_inspections).insert(id.to_owned());
            lock(&app.runtime.imports.optical_title_scans).insert(id.to_owned(), cancel.clone());
            Self {
                app: app.clone(),
                id: id.to_owned(),
                cancel,
            }
        }
    }

    impl Drop for Running {
        fn drop(&mut self) {
            lock(&self.app.runtime.imports.optical_inspections).remove(&self.id);
            lock(&self.app.runtime.imports.optical_title_scans).remove(&self.id);
        }
    }

    fn not_ready() -> AppError {
        AppError::validation_refused(
            refusal::OpticalReason::ImportNotReady.code(),
            "The disc is not inspected, or its read has already started.",
        )
    }

    impl AppUseCase {
        /// Whether the titles of the import's disc can be read alone: its
        /// worker has a registered MakeMKV that reads titles. Otherwise
        /// `OPTICAL_WORKER_DISCONNECTED`, `OPTICAL_TITLES_MODE_UNAVAILABLE`
        /// or `OPTICAL_READER_REGISTRATION_REQUIRED`. Read from memory.
        pub fn optical_titles_mode(&self, row: &OpticalImport) -> AppResult<()> {
            use scryer_transcode_link::checkin::{ReaderKind, ReaderMissing, Registration};
            let refused = |reason: refusal::OpticalReason, message: &str| {
                Err(AppError::validation_refused(
                    reason.code(),
                    message.to_owned(),
                ))
            };
            if row.disc_type.is_none() {
                return Err(not_ready());
            }
            let optical = self
                .services
                .config
                .transcode_worker_connections
                .optical_workers()
                .into_iter()
                .find(|worker| worker.worker_id == row.worker_id && !worker.off)
                .and_then(|worker| worker.optical);
            let Some(optical) = optical else {
                return refused(
                    refusal::OpticalReason::WorkerDisconnected,
                    "The drive's worker is not connected.",
                );
            };
            if !optical.title_read() {
                return refused(
                    refusal::OpticalReason::TitlesModeUnavailable,
                    "The drive's worker has no MakeMKV that reads chosen titles.",
                );
            }
            // A worker that says nothing of its registration is asked: its
            // scan ends with the reason.
            let unregistered = optical.readers.iter().any(|reader| {
                reader.kind == ReaderKind::MakeMkv
                    && (reader.missing == ReaderMissing::Registration
                        || reader.registration == Some(Registration::None))
            });
            if unregistered {
                return refused(
                    refusal::OpticalReason::ReaderRegistrationRequired,
                    "The worker has no MakeMKV registration.",
                );
            }
            Ok(())
        }
    }
}

#[cfg(not(feature = "runtime-media-analysis"))]
mod no_scan {
    use scryer_domain::{OpticalImport, User};

    use super::*;
    use crate::{AppError, AppResult, AppUseCase};

    fn no_discs<T>() -> AppResult<T> {
        Err(AppError::validation_refused(
            refusal::OpticalReason::Disabled.code(),
            "This build of Scryer does not read discs.",
        ))
    }

    impl AppUseCase {
        pub async fn scan_optical_titles(
            &self,
            _actor: &User,
            _id: &str,
        ) -> AppResult<OpticalImport> {
            no_discs()
        }

        pub async fn optical_titles_not_offered(
            &self,
            _actor: &User,
            _id: &str,
            _first: Option<usize>,
            _after: Option<&str>,
            _title_id: Option<&str>,
        ) -> AppResult<OpticalTitlesNotOfferedPage> {
            Ok(OpticalTitlesNotOfferedPage::default())
        }

        pub(in super::super) async fn optical_title_requests(
            &self,
            _row: &OpticalImport,
            _ids: Option<Vec<String>>,
        ) -> AppResult<
            Vec<(
                String,
                Result<scryer_transcode_command::TitleRequest, OpticalTitleReason>,
            )>,
        > {
            no_discs()
        }

        pub fn optical_titles_mode(&self, _row: &OpticalImport) -> AppResult<()> {
            no_discs()
        }
    }
}

impl crate::AppUseCase {
    /// What a read of the import's disc copies when its start does not say,
    /// and whether it can be of chosen titles alone
    /// ([`Self::optical_titles_mode`]).
    pub async fn optical_copy_choices(
        &self,
        actor: &scryer_domain::User,
        id: &str,
    ) -> crate::AppResult<OpticalCopyChoices> {
        let row = self.optical_import(actor, id).await?;
        let titles = self.optical_titles_mode(&row).is_ok();
        Ok(OpticalCopyChoices {
            default: if titles {
                self.optical_copy_mode().await?
            } else {
                OpticalCopyMode::WholeDisc
            },
            titles,
        })
    }
}

/// How a disc can be read now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpticalCopyChoices {
    pub default: OpticalCopyMode,
    /// Whether chosen titles can be read alone; the whole disc always can.
    pub titles: bool,
}

#[cfg(test)]
#[path = "chosen_titles_tests.rs"]
mod tests;
