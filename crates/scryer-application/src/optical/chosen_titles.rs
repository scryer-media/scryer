//! Reading only the chosen titles of a disc: which of them can be read
//! alone, what is asked of the worker for them, and what arrived.
//!
//! A Blu-ray's title is read as the stretches of the clips it plays
//! ([`ranges`]), where the drive's worker has MakeMKV's library. Any other is
//! asked of MakeMKV, which writes an MKV of those its own scan of the disc
//! says it can deliver.
//!
//! A title is matched by the playlist or whole clip it is and the exact
//! clips it plays, never by its runtime or place in a list. The scan is
//! kept in the import's folder, so a read started again needs no other.

use std::path::{Path, PathBuf};

use scryer_domain::{OpticalCopyMode, OpticalHeldCopy, OpticalTitleReason};
use scryer_media_types::{DvdNavigationWarning, UnsupportedTitleCause};
#[cfg(feature = "runtime-media-analysis")]
use scryer_transcode_link::titles::TitleScan;
use scryer_transcode_link::titles::TitleUnmapped;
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

/// A stretch of one of the disc's clips, in a file of its own: in the
/// import's folder, or on the worker that read it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptRange {
    /// The clip's path on the disc.
    pub path: String,
    /// Where in the clip the file starts.
    pub offset: u64,
    pub length: u64,
    /// The BLAKE3 the worker sent, in hex. Scryer checked it of a file that is
    /// in the import's folder.
    pub blake3: String,
}

impl KeptRange {
    /// The name of its file among the import's titles, or in its worker's
    /// copy: built from what it holds, never the clip's own, so two stretches
    /// of one clip have two names.
    pub(crate) fn file_name(&self) -> String {
        let mut name = blake3::Hasher::new();
        name.update(self.path.to_ascii_uppercase().as_bytes());
        name.update(&[0]);
        name.update(&self.offset.to_le_bytes());
        name.update(&self.length.to_le_bytes());
        format!("{}.m2ts", &name.finalize().to_hex().as_str()[..16])
    }
}

/// A chosen title that was read as the stretches of the clips it plays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RangedTitle {
    pub disc_title_id: String,
    pub files: Vec<KeptRange>,
    /// The copy of `files` its worker holds, each by its
    /// [`KeptRange::file_name`]; `None` when they are in the import's folder.
    /// Each title has its own: two reads of one disc are two copies.
    pub held: Option<OpticalHeldCopy>,
}

/// What was read of a chosen title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleHere<'a> {
    /// The MKV MakeMKV wrote of it.
    File(&'a ArrivedTitle),
    /// The stretches of the clips it plays, here or on their worker.
    Ranges(&'a RangedTitle),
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
    /// Why the disc reader could not describe it, each once; empty for any
    /// reason but [`OpticalTitleNotOfferedReason::Unsupported`].
    pub unsupported_causes: Vec<UnsupportedTitleCause>,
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

/// The folder of what arrived of the chosen titles.
pub fn titles_folder(scratch: &Path, id: &str) -> Option<PathBuf> {
    Some(folder::import_folder(scratch, id)?.join(TITLES_FOLDER))
}

/// Where the MKV of the title `disc_title_id` is kept.
pub fn title_path(scratch: &Path, id: &str, disc_title_id: &str) -> Option<PathBuf> {
    Some(titles_folder(scratch, id)?.join(title_file(disc_title_id)))
}

#[cfg(feature = "runtime-media-analysis")]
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

#[cfg(feature = "runtime-media-analysis")]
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

/// What the reads of an import's chosen titles left: the titles that
/// arrived, and why each other title that was asked for did not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitlesRead {
    arrived: Vec<ArrivedTitle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ranged: Vec<RangedTitle>,
    missing: Vec<MissingTitle>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct MissingTitle {
    disc_title_id: String,
    reason: StoredReason<OpticalTitleReason>,
}

impl TitlesRead {
    /// Whether no title arrived.
    pub fn is_empty(&self) -> bool {
        self.arrived.is_empty() && self.ranged.is_empty()
    }

    /// What was read of the title, or why nothing was.
    pub fn of(&self, disc_title_id: &str) -> Result<TitleHere<'_>, OpticalTitleReason> {
        if let Some(arrived) = self
            .arrived
            .iter()
            .find(|title| title.disc_title_id == disc_title_id)
        {
            return Ok(TitleHere::File(arrived));
        }
        if let Some(ranged) = self
            .ranged
            .iter()
            .find(|title| title.disc_title_id == disc_title_id)
        {
            return Ok(TitleHere::Ranges(ranged));
        }
        Err(self
            .missing
            .iter()
            .find(|title| title.disc_title_id == disc_title_id)
            .and_then(|title| title.reason.known())
            .unwrap_or(OpticalTitleReason::NotRead))
    }

    /// Forget what was said of the title.
    fn forget(&mut self, disc_title_id: &str) {
        self.arrived
            .retain(|kept| kept.disc_title_id != disc_title_id);
        self.ranged
            .retain(|kept| kept.disc_title_id != disc_title_id);
        self.missing
            .retain(|kept| kept.disc_title_id != disc_title_id);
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
    let folder = titles_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let mut moves = Vec::with_capacity(titles.len());
    let mut arrived = Vec::with_capacity(titles.len());
    for (from, title) in titles {
        moves.push((
            from,
            folder.join(title_file(&title.disc_title_id)),
            title.size,
        ));
        arrived.push(title);
    }
    keep_blocking(scratch, id, &moves, missing, resuming, |read| {
        for title in arrived {
            read.forget(&title.disc_title_id);
            read.arrived.push(title);
        }
    })
}

/// Move `files`, each from its upload, into the import's folder and note
/// `titles`, which play them, as arrived; all else as
/// [`keep_titles_blocking`] does. Titles whose worker holds their stretches
/// bring no `files`, and are only noted. What an earlier read left of a title
/// stays beside them and goes with the import's folder.
pub(crate) fn keep_ranges_blocking(
    scratch: &Path,
    id: &str,
    files: Vec<(PathBuf, KeptRange)>,
    titles: Vec<RangedTitle>,
    missing: Vec<(String, OpticalTitleReason)>,
    resuming: bool,
) -> Result<(), refusal::OpticalReason> {
    let folder = titles_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let moves: Vec<_> = files
        .into_iter()
        .map(|(from, range)| (from, folder.join(range.file_name()), range.length))
        .collect();
    keep_blocking(scratch, id, &moves, missing, resuming, |read| {
        for title in titles {
            read.forget(&title.disc_title_id);
            read.ranged.push(title);
        }
    })
}

/// Place `moves`, all or none, and note what `arrived` says came with them.
fn keep_blocking(
    scratch: &Path,
    id: &str,
    moves: &[(PathBuf, PathBuf, u64)],
    missing: Vec<(String, OpticalTitleReason)>,
    resuming: bool,
    arrived: impl FnOnce(&mut TitlesRead),
) -> Result<(), refusal::OpticalReason> {
    let folder =
        folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let listed = format!("{TITLES_FOLDER}/{ARRIVED_FILE}");
    folder::create_parents_blocking(&folder, [listed.as_str()])?;
    let mut read = titles_read_blocking(scratch, id)?;
    arrived(&mut read);
    for (disc_title_id, reason) in missing {
        read.missing
            .retain(|kept| kept.disc_title_id != disc_title_id);
        read.missing.push(MissingTitle {
            disc_title_id,
            reason: reason.into(),
        });
    }
    folder::move_all_or_none_blocking(moves, resuming, || {
        write_blocking(&folder.join(listed), &read)
    })
}

#[cfg(feature = "runtime-media-analysis")]
pub(super) use ranges::plan_ranges;

/// Reading a Blu-ray's chosen titles as the stretches of the clips they
/// play.
#[cfg(feature = "runtime-media-analysis")]
mod ranges {
    use std::collections::HashMap;

    use scryer_media_types::DiscMetadata;
    use scryer_transcode_command::ClipRange;

    use super::super::placement::listed_stream_folder;
    use super::super::titles::{disc_files, title_bytes};
    use super::folder;
    use crate::media::disc_selection::{DiscEvidence, film_title, find_title, is_dvd, remux};
    use crate::transcoding::jobs::disc::{HeldRange, HeldRanges};
    use crate::transcoding::jobs::{OpticalRangeTitle, OpticalRangesRead};

    /// A read of chosen titles as stretches of clips.
    pub(in super::super) struct PlannedRanges {
        pub(in super::super) read: OpticalRangesRead,
        /// What the titles play, each counted whole.
        pub(in super::super) titles_bytes: u64,
    }

    /// The read of the titles `ids`, all of what each plays and the copy
    /// reads of it. `None` unless every one of them can be copied from such
    /// stretches as the navigation describes it.
    pub(in super::super) fn plan_ranges(
        disc: &DiscMetadata,
        listing: &folder::Listing,
        ids: &[String],
    ) -> Option<PlannedRanges> {
        if ids.is_empty() || is_dvd(disc) {
            return None;
        }
        let files = disc_files(listing);
        let lengths: HashMap<&str, u64> = listing
            .streams()
            .map(|file| (file.path.as_str(), file.length))
            .collect();
        let mut clips = Vec::new();
        let mut played = Vec::with_capacity(ids.len());
        let mut titles_bytes = 0u64;
        for id in ids {
            let title = find_title(disc, id)?;
            let ranges = files.of_title(disc, title)?;
            for range in &ranges {
                clips.push(ClipRange {
                    path: range.path.to_owned(),
                    clip_length: *lengths.get(range.path)?,
                    offset: range.offset,
                    length: range.length,
                });
            }
            titles_bytes = titles_bytes.saturating_add(title_bytes(title, listing));
            played.push(ranges);
        }
        let mut read = OpticalRangesRead {
            clips,
            titles: Vec::with_capacity(ids.len()),
        };
        let held: Vec<HeldRange> = read
            .merged()?
            .into_iter()
            .map(|range| HeldRange {
                range,
                file: String::new(),
            })
            .collect();
        let held = HeldRanges::new(&held);
        let folder = listed_stream_folder(listing).ok()?;
        for (id, ranges) in ids.iter().zip(played) {
            let mut files = ranges
                .iter()
                .map(|range| {
                    let (index, _) = held.find(range.path, range.offset, range.length)?;
                    u32::try_from(index).ok()
                })
                .collect::<Option<Vec<u32>>>()?;
            files.sort_unstable();
            files.dedup();
            let evidence = DiscEvidence {
                runtime_seconds: None,
                lookup: None,
            };
            let choice = film_title(disc, &evidence, Some(id)).ok()?;
            remux(disc, &choice, String::new(), &folder.dir, &folder.files)
                .ok()?
                .read_from_ranges(&held)
                .ok()?;
            read.titles.push(OpticalRangeTitle {
                disc_title_id: id.clone(),
                files,
            });
        }
        Some(PlannedRanges { read, titles_bytes })
    }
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
    use tokio_util::sync::CancellationToken;
    use tracing::{info, warn};

    use super::super::access::{DEFAULT_OPTICAL_DISC_TITLES_PAGE, MAX_OPTICAL_DISC_TITLES_PAGE};
    use super::super::records::lock;
    use super::*;
    use crate::media::disc_selection::{TitleWithheld, withheld_titles};
    use crate::{AppError, AppResult, AppUseCase};

    impl AppUseCase {
        /// Have the drive's worker scan its disc for the titles MakeMKV
        /// finds, which a read of chosen titles needs, so that what the
        /// start would do is known before it; a start has the disc scanned
        /// by itself. The scan runs behind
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
                    refusal::OpticalReason::Disabled,
                    "Optical imports are disabled.",
                ));
            }
            self.ensure_transcoding_allowed()?;
            if row.state != OpticalImportState::Open {
                return Err(AppError::validation_refused(
                    refusal::OpticalReason::ImportEnded,
                    "The optical import has already ended.",
                ));
            }
            if row.title_scan == OpticalTitleScan::Scanning {
                return Ok(row);
            }
            self.begin_title_scan(&row).await?;
            self.optical_import(actor, id).await
        }

        /// Begin the scan of `row`'s disc behind the caller. Its end goes on
        /// with a start that waits for it. Refuses as
        /// [`Self::scan_optical_titles`] does.
        pub(in super::super) async fn begin_title_scan(
            &self,
            row: &OpticalImport,
        ) -> AppResult<()> {
            self.ensure_optical_worker_takes_work(&row.worker_id)
                .await?;
            self.optical_titles_mode(row)?;
            let fingerprint = row
                .disc_fingerprint
                .as_deref()
                .and_then(|hex| blake3::Hash::from_hex(hex).ok())
                .map(|hash| *hash.as_bytes())
                .ok_or_else(not_ready)?;
            if let Some((generation, _)) = self.optical_drive_now(&row.worker_id, &row.drive_id) {
                self.take_drive_from_menu_fetch(&row.worker_id, &row.drive_id, generation)
                    .await;
            }
            let generation = self.optical_drive_to_scan(&row.worker_id, &row.drive_id)?;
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
                    return Err(super::super::inventory::cannot_scan(
                        refusal::OpticalReason::DriveBusy,
                    ));
                }
            }
            self.announce_optical_import(&row.id).await;
            let app = self.clone();
            let row = row.clone();
            self.transcode_queue()
                .spawn_optical_until(move |stop| async move {
                    app.run_title_scan(&row, generation, fingerprint, &running, &stop)
                        .await;
                    drop(running);
                    app.announce_optical_import(&row.id).await;
                    if !stop.is_cancelled() {
                        app.resume_optical_start(&row.id).await;
                    }
                });
            Ok(())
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
                let refused = asked
                    .into_iter()
                    .filter_map(|(id, asked)| Some((id, asked.err()?)))
                    .chain(
                        pieces
                            .into_iter()
                            .map(|id| (id, OpticalTitleReason::PartOfClip)),
                    )
                    .collect();
                found.extend(
                    self.optical_titles_no_range_reads(&row, refused)
                        .await?
                        .into_iter()
                        .filter(|(id, _)| listed.insert(id.clone()))
                        .map(|(disc_title_id, reason)| OpticalTitleNotOffered {
                            disc_title_id,
                            reason: OpticalTitleNotOfferedReason::Reader(reason),
                            navigation: Vec::new(),
                            unsupported_causes: Vec::new(),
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

        /// Those of `refused`, titles MakeMKV cannot deliver alone, that a
        /// read of the clip stretches they play cannot deliver either.
        async fn optical_titles_no_range_reads(
            &self,
            row: &OpticalImport,
            refused: Vec<(String, OpticalTitleReason)>,
        ) -> AppResult<Vec<(String, OpticalTitleReason)>> {
            if refused.is_empty() || !self.optical_ranges_mode(row) {
                return Ok(refused);
            }
            let scratch = self
                .transcode_scratch()
                .ok_or_else(not_ready)?
                .to_path_buf();
            let id = row.id.clone();
            tokio::task::spawn_blocking(move || {
                let (listing, disc) = super::super::titles::probe_stored_titles_blocking(
                    &scratch,
                    &id,
                    refused.iter().map(|(id, _)| id.as_str()),
                )?;
                Ok(refused
                    .into_iter()
                    .filter(|(id, _)| {
                        plan_ranges(&disc, &listing, std::slice::from_ref(id)).is_none()
                    })
                    .collect())
            })
            .await
            .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
            .map_err(|reason: refusal::OpticalReason| {
                AppError::validation_refused(reason, "The disc's titles could not be read.")
            })
        }

        /// The read of the titles `ids` as the clip stretches they play;
        /// `None` where the drive's worker does not take one, or not of every
        /// one of them.
        pub(in super::super) async fn plan_optical_ranges(
            &self,
            row: &OpticalImport,
            ids: &[String],
        ) -> AppResult<Option<super::ranges::PlannedRanges>> {
            if !self.optical_ranges_mode(row) {
                return Ok(None);
            }
            let scratch = self
                .transcode_scratch()
                .ok_or_else(not_ready)?
                .to_path_buf();
            let (id, ids) = (row.id.clone(), ids.to_vec());
            tokio::task::spawn_blocking(move || {
                let (listing, disc) = super::super::titles::probe_stored_titles_blocking(
                    &scratch,
                    &id,
                    ids.iter().map(String::as_str),
                )?;
                Ok(plan_ranges(&disc, &listing, &ids))
            })
            .await
            .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
            .map_err(|reason: refusal::OpticalReason| {
                AppError::validation_refused(reason, "The disc's titles could not be read.")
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
                    let mut unsupported_causes = Vec::new();
                    let reason = match why {
                        TitleWithheld::Unsupported => {
                            for warning in DvdNavigationWarning::of(title) {
                                if !navigation.contains(&warning) {
                                    navigation.push(warning);
                                }
                            }
                            if navigation.is_empty() {
                                unsupported_causes = UnsupportedTitleCause::of(title);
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
                        unsupported_causes,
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
                AppError::validation_refused(reason, "The disc's titles could not be read.")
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
            refusal::OpticalReason::ImportNotReady,
            "The disc is not inspected, or its read has already started.",
        )
    }

    impl AppUseCase {
        /// What the worker of the import's drive said of its disc work, while
        /// it is connected and takes work.
        fn optical_disc_worker(
            &self,
            row: &OpticalImport,
        ) -> Option<scryer_transcode_link::checkin::Optical> {
            self.services
                .config
                .transcode_worker_connections
                .optical_workers()
                .into_iter()
                .find(|worker| worker.worker_id == row.worker_id && !worker.off)
                .and_then(|worker| worker.optical)
        }

        /// Whether chosen titles of the import's disc can be read as the
        /// clip stretches they play: it is a Blu-ray, and its worker says
        /// that MakeMKV's library and a registration are there. Never where
        /// the operator chose a reader of whole discs. Read from memory.
        pub(in super::super) fn optical_ranges_mode(&self, row: &OpticalImport) -> bool {
            use scryer_domain::OpticalDiscType;
            let bluray = match row.disc_type {
                Some(OpticalDiscType::BluRay | OpticalDiscType::Uhd) => true,
                Some(OpticalDiscType::Dvd) | None => false,
            };
            bluray
                && row
                    .reader_choice
                    .is_none_or(super::super::read::reads_titles_alone)
                && self
                    .optical_disc_worker(row)
                    .is_some_and(|optical| optical.clip_ranges)
        }

        /// Whether MakeMKV can write chosen titles of the import's disc: its
        /// worker has a registered MakeMKV that reads titles. Otherwise
        /// `OPTICAL_WORKER_DISCONNECTED`, `OPTICAL_TITLES_MODE_UNAVAILABLE`
        /// or `OPTICAL_READER_REGISTRATION_REQUIRED`. Read from memory.
        pub fn optical_titles_mode(&self, row: &OpticalImport) -> AppResult<()> {
            use scryer_transcode_link::checkin::{ReaderKind, ReaderMissing, Registration};
            let refused = |reason: refusal::OpticalReason, message: &str| {
                Err(AppError::validation_refused(reason, message.to_owned()))
            };
            if row.disc_type.is_none() {
                return Err(not_ready());
            }
            let Some(optical) = self.optical_disc_worker(row) else {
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
            refusal::OpticalReason::Disabled,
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

        pub(in super::super) async fn begin_title_scan(
            &self,
            _row: &OpticalImport,
        ) -> AppResult<()> {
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

        pub(in super::super) fn optical_ranges_mode(&self, _row: &OpticalImport) -> bool {
            false
        }
    }
}

impl crate::AppUseCase {
    /// Whether the import's disc can be read for chosen titles alone.
    pub async fn optical_copy_choices(
        &self,
        actor: &scryer_domain::User,
        id: &str,
    ) -> crate::AppResult<OpticalCopyChoices> {
        let row = self.optical_import(actor, id).await?;
        Ok(OpticalCopyChoices {
            titles: self.optical_reads_titles_alone(&row),
        })
    }

    /// Whether chosen titles of the import's disc can be read alone, as the
    /// clip stretches they play ([`Self::optical_ranges_mode`]) or by MakeMKV
    /// ([`Self::optical_titles_mode`]).
    pub(super) fn optical_reads_titles_alone(&self, row: &scryer_domain::OpticalImport) -> bool {
        self.optical_ranges_mode(row) || self.optical_titles_mode(row).is_ok()
    }

    /// What the stored navigation and scan of the import's disc say of the
    /// titles `ids`; `None` when the navigation does not read.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn optical_chosen_on_disc(
        &self,
        row: &scryer_domain::OpticalImport,
        titles: &[scryer_domain::OpticalSelectedTitle],
    ) -> Option<ChosenOnDisc> {
        let scratch = self.transcode_scratch()?.to_path_buf();
        let id = row.id.clone();
        let scan_failed = row.title_scan == scryer_domain::OpticalTitleScan::Failed;
        let (by_ranges, by_makemkv) = (
            self.optical_ranges_mode(row),
            self.optical_titles_mode(row).is_ok(),
        );
        let chosen: Vec<String> = titles
            .iter()
            .map(|title| title.disc_title_id.clone())
            .collect();
        tokio::task::spawn_blocking(move || {
            let (listing, disc) = super::titles::probe_stored_titles_blocking(
                &scratch,
                &id,
                chosen.iter().map(String::as_str),
            )
            .ok()?;
            let alone = if by_ranges && plan_ranges(&disc, &listing, &chosen).is_some() {
                TitlesAlone::Delivered
            } else if by_makemkv {
                let scan = read_scan_blocking(&scratch, &id).ok();
                titles_alone(&disc, &listing, scan.as_ref(), scan_failed, &chosen)
            } else {
                TitlesAlone::Refused
            };
            Some(ChosenOnDisc {
                titles_bytes: super::titles::chosen_titles_bytes(&disc, &listing, &chosen),
                data: super::titles::title_data(&disc, &listing, &chosen),
                disc_bytes: listing.stream_bytes(),
                alone,
            })
        })
        .await
        .ok()
        .flatten()
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    pub(super) async fn optical_chosen_on_disc(
        &self,
        _row: &scryer_domain::OpticalImport,
        _titles: &[scryer_domain::OpticalSelectedTitle],
    ) -> Option<ChosenOnDisc> {
        None
    }
}

/// Whether MakeMKV can deliver each title of `chosen` alone, in one read. A
/// run of a title's chapters it never can, scanned or not.
#[cfg(feature = "runtime-media-analysis")]
fn titles_alone(
    disc: &scryer_media_types::DiscMetadata,
    listing: &folder::Listing,
    scan: Option<&TitleScan>,
    scan_failed: bool,
    chosen: &[String],
) -> TitlesAlone {
    use scryer_domain::DiscTitleId;
    if chosen
        .iter()
        .any(|id| matches!(DiscTitleId::parse(id), DiscTitleId::Chapters { .. }))
    {
        return TitlesAlone::Refused;
    }
    let Some(scan) = scan else {
        return if scan_failed {
            TitlesAlone::Refused
        } else {
            TitlesAlone::NotScanned
        };
    };
    let wanted: std::collections::HashSet<&str> = chosen.iter().map(String::as_str).collect();
    let asked: Result<Vec<_>, _> = chosen_requests(disc, listing, scan, |id| wanted.contains(id))
        .into_iter()
        .map(|(_, asked)| asked)
        .collect();
    match asked {
        Ok(titles) => {
            if (scryer_transcode_command::TitleRead { titles }).within() {
                TitlesAlone::Delivered
            } else {
                TitlesAlone::Refused
            }
        }
        Err(_) => TitlesAlone::Refused,
    }
}

/// How much of the disc's title data the chosen titles have to be for the
/// whole disc to be read, in percent: at 80 and more, reading the titles
/// alone would spare little of the read, and what is read of the disc can
/// show its previews.
const WHOLE_DISC_PERCENT: u64 = 80;

/// The bytes the chosen titles play and those all the disc's titles play,
/// what titles share counted once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TitleData {
    pub(super) chosen: u64,
    pub(super) all: u64,
}

/// Whether the chosen titles can be read alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) enum TitlesAlone {
    Delivered,
    /// One of them cannot be, or MakeMKV's scan of the disc failed.
    Refused,
    /// The disc was not scanned, which a read of the titles asks for.
    NotScanned,
}

/// What a disc's navigation and scan say of the titles chosen from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ChosenOnDisc {
    /// What the titles play, each counted whole; `None` when none is chosen
    /// or one's size is not known.
    pub(super) titles_bytes: Option<u64>,
    /// `None` when the size of a chosen title is not known.
    pub(super) data: Option<TitleData>,
    /// Every stream file of the disc.
    pub(super) disc_bytes: u64,
    pub(super) alone: TitlesAlone,
}

/// What a read for the chosen titles copies when nobody names it: the whole
/// disc when the titles are [`WHOLE_DISC_PERCENT`] of its title data or more,
/// when their size is not known, or when they cannot be read alone, by the
/// drive's worker at all (`available`) or as what each of them plays; else the
/// titles alone.
pub(super) fn copy_mode_for(available: bool, chosen: Option<&ChosenOnDisc>) -> OpticalCopyMode {
    let Some(chosen) = chosen.filter(|_| available) else {
        return OpticalCopyMode::WholeDisc;
    };
    match chosen.alone {
        TitlesAlone::Refused => return OpticalCopyMode::WholeDisc,
        TitlesAlone::Delivered | TitlesAlone::NotScanned => {}
    }
    let part = chosen.data.is_some_and(|data| {
        u128::from(data.chosen) * 100 < u128::from(data.all) * u128::from(WHOLE_DISC_PERCENT)
    });
    if part {
        OpticalCopyMode::SelectedTitles
    } else {
        OpticalCopyMode::WholeDisc
    }
}

/// How a disc can be read now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpticalCopyChoices {
    /// Whether chosen titles can be read alone; the whole disc always can.
    pub titles: bool,
}

#[cfg(all(test, unit_test_group = "8"))]
#[path = "chosen_titles_tests.rs"]
mod tests;
