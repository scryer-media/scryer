//! What is checked before a disc's read starts, so an import that was
//! answered ahead can be left alone: whether what it needs is there, and
//! what the operator should hear before pressing start. A refusal stops the
//! start; a warning does not.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use scryer_domain::{
    OpticalCopyMode, OpticalDiscType, OpticalExistingFiles, OpticalImport, OpticalReaderKind,
    OpticalReaderRegistration, OpticalSelectedTitle, OpticalTitleScan, Title, User,
};
use scryer_transcode_link::checkin::{Reader, ReaderMissing};

use super::makemkv_key::reader_registration;
use super::read::{OpticalReadChoice, PreparedStart};
use super::refusal::{self, OpticalFactKey, OpticalReason};
use crate::transcode_profiles::TranscodeProfile;
use crate::transcoding::schedule::{TranscodeAllowance, TranscodeBlock};
use crate::{AppError, AppResult, AppUseCase, RefusalFact};

/// Why a start would be refused now, as the start itself refuses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalStartRefusal {
    pub code: &'static str,
    pub facts: Vec<RefusalFact>,
}

/// What does not stop a start, and makes its encodes wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalStartWarning {
    /// Transcoding is paused: nothing is encoded until it is turned on.
    TranscodingPaused,
    /// The schedule of the worker that reads the disc, its own or the
    /// instance's, allows nothing now. `opens_at` is when it next does,
    /// `None` when it never does.
    OutsideSchedule { opens_at: Option<DateTime<Utc>> },
}

/// What becomes of the chosen titles between the disc and the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalPlannedWork {
    /// Their streams are copied into the file that is imported; nothing is
    /// encoded.
    Remux,
    /// They are transcoded as the quality profile's transcode profile says,
    /// and the result is imported.
    Transcode,
}

impl OpticalPlannedWork {
    fn of(profile: &TranscodeProfile) -> Self {
        if profile.is_remux() {
            Self::Remux
        } else {
            Self::Transcode
        }
    }
}

/// The transcode profile titles are transcoded with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalStartProfile {
    pub id: String,
    pub name: String,
}

/// What a start of an import as it is mapped and answered would meet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalStartCheck {
    /// `None` when the quality profile does not exist.
    pub planned_work: Option<OpticalPlannedWork>,
    /// The transcode profile the titles are transcoded with; `None` unless
    /// they are.
    pub transcode_profile: Option<OpticalStartProfile>,
    /// The bytes the chosen titles take on the disc, by its navigation;
    /// `None` when no title is chosen or the navigation does not say of
    /// each. A remux's files come to about as much.
    pub chosen_titles_bytes: Option<u64>,
    /// What the read would copy: the mode the start names, or the one Scryer
    /// decides on. `None` when the start names one that is not possible.
    pub copy_mode: Option<OpticalCopyMode>,
    /// The bytes that read takes from the disc, by its navigation, with what
    /// an earlier read left counted too; `None` when it does not say.
    pub read_bytes: Option<u64>,
    /// `None` when the read would start.
    pub refusal: Option<OpticalStartRefusal>,
    pub warnings: Vec<OpticalStartWarning>,
    /// The chosen disc titles whose episode or film has a file already.
    pub titles_with_files: Vec<String>,
    /// The chosen disc titles whose Dolby Vision the quality profile would
    /// lose.
    pub titles_losing_dolby_vision: Vec<String>,
}

/// What a worker's schedule and the pause switch give reason to say.
fn schedule_warning(allowance: &TranscodeAllowance) -> Option<OpticalStartWarning> {
    Some(match allowance.blocked_by? {
        TranscodeBlock::Paused => OpticalStartWarning::TranscodingPaused,
        TranscodeBlock::OutsideWindow => OpticalStartWarning::OutsideSchedule {
            opens_at: allowance.changes_at,
        },
    })
}

/// Whether one of `readers` is a MakeMKV that lacks nothing and says where
/// its registration comes from.
fn has_registered_makemkv(readers: &[Reader]) -> bool {
    readers
        .iter()
        .filter(|reader| reader.missing == ReaderMissing::None)
        .filter_map(reader_registration)
        .any(|registration| match registration {
            OpticalReaderRegistration::Worker | OpticalReaderRegistration::Scryer => true,
            OpticalReaderRegistration::Unregistered
            | OpticalReaderRegistration::Unsupported
            | OpticalReaderRegistration::Unknown => false,
        })
}

/// `reader` as a worker's check-in names it.
pub(super) fn checked_in_kind(
    reader: OpticalReaderKind,
) -> scryer_transcode_link::checkin::ReaderKind {
    use scryer_transcode_link::checkin::ReaderKind;
    match reader {
        OpticalReaderKind::DvdCss => ReaderKind::DvdCss,
        OpticalReaderKind::FreeMkv => ReaderKind::FreeMkv,
        OpticalReaderKind::MakeMkv => ReaderKind::MakeMkv,
    }
}

impl AppUseCase {
    /// What [`Self::start_optical_import`] would do with the same
    /// arguments, starting nothing: every check it makes, without the last
    /// word on scratch space, which the start has when it reserves it. A
    /// start that would have the disc scanned first is refused only for what
    /// keeps that scan from starting.
    /// Refuses only a caller who may not see the import or import into the
    /// title's library.
    pub async fn optical_start_check(
        &self,
        actor: &User,
        id: &str,
        title_id: &str,
        quality_profile_id: Option<&str>,
        choice: OpticalReadChoice,
    ) -> AppResult<OpticalStartCheck> {
        self.require_library_of(actor, title_id).await?;
        let row = self.optical_import(actor, id).await?;
        let named = match self
            .optical_titles_named(&row, title_id, choice.titles.clone())
            .await
        {
            Ok(named) => named,
            // The start refuses them below.
            Err(error) if error.validation_reason().is_some() => Vec::new(),
            Err(error) => return Err(error),
        };
        let copy_mode = self.optical_read_mode(&row, choice.mode, &named).await.ok();
        let titles = if named.is_empty() {
            self.optical_titles_to_read(&row).await?
        } else {
            named
        };
        let refusal = match self
            .prepare_optical_start(actor, id, title_id, quality_profile_id, choice)
            .await
        {
            Ok(PreparedStart::Ready(ready)) => ready.short_of_scratch(),
            Ok(PreparedStart::Started(_)) => Some(super::read::not_ready()),
            Ok(PreparedStart::Scan(_)) => self.scan_refusal(&row).await?,
            Err(error) => Some(error),
        };
        let refusal = refusal
            .map(|error| match error.validation_reason() {
                Some(code) => Ok(OpticalStartRefusal {
                    code,
                    facts: error.refusal_facts().to_vec(),
                }),
                None => Err(error),
            })
            .transpose()?;
        let mut check = OpticalStartCheck {
            refusal,
            warnings: self.optical_start_warnings(&row.worker_id).await?,
            copy_mode,
            ..OpticalStartCheck::default()
        };
        if let Some(chosen) = self.optical_chosen_on_disc(&row, &titles).await {
            if !titles.is_empty() {
                check.chosen_titles_bytes = chosen.titles_bytes;
            }
            check.read_bytes = match copy_mode {
                Some(OpticalCopyMode::WholeDisc) => Some(chosen.disc_bytes),
                Some(OpticalCopyMode::SelectedTitles) => check.chosen_titles_bytes,
                None => None,
            };
        }
        let Some(title) = self.services.catalog.titles.get_by_id(title_id).await? else {
            return Ok(check);
        };
        // A quality profile that does not exist, or a disc that does not
        // read, is a refusal above.
        let requested = quality_profile_id.or(row.quality_profile_id.as_deref());
        let profile = match self.optical_quality_profile(&title, requested).await {
            Ok(id) => self.optical_transcode_profile(&id).await.ok(),
            Err(_) => None,
        };
        check.planned_work = profile.as_ref().map(OpticalPlannedWork::of);
        check.transcode_profile =
            profile
                .as_ref()
                .filter(|profile| !profile.is_remux())
                .map(|profile| OpticalStartProfile {
                    id: profile.id.clone(),
                    name: profile.name.clone(),
                });
        if titles.is_empty() {
            return Ok(check);
        }
        check.titles_with_files = self.optical_titles_with_files(&title, &titles).await?;
        if let Some(profile) = &profile {
            check.titles_losing_dolby_vision = self
                .optical_titles_losing_dolby_vision(&row, profile, &titles)
                .await
                .unwrap_or_default();
        }
        Ok(check)
    }

    /// Why the scan a start of `row` would begin with cannot begin now. A
    /// drive another job holds is not one: Scryer may hold it for the disc's
    /// menu, which gives way.
    async fn scan_refusal(&self, row: &OpticalImport) -> AppResult<Option<AppError>> {
        if row.title_scan == OpticalTitleScan::Scanning {
            return Ok(None);
        }
        let refused = match self.ensure_optical_worker_takes_work(&row.worker_id).await {
            Ok(()) => self
                .optical_drive_to_scan(&row.worker_id, &row.drive_id)
                .err(),
            Err(error) => Some(error),
        };
        match refused {
            Some(error) if error.validation_reason().is_none() => Err(error),
            Some(error) if error.validation_reason() == Some(OpticalReason::DriveBusy.code()) => {
                Ok(None)
            }
            refused => Ok(refused),
        }
    }

    /// What holds back the encodes of the worker `worker_id`, whose drive has
    /// the disc.
    async fn optical_start_warnings(&self, worker_id: &str) -> AppResult<Vec<OpticalStartWarning>> {
        let schedule = self.transcode_worker_schedules().await?.of(worker_id);
        Ok(schedule_warning(&schedule.allowance).into_iter().collect())
    }

    /// Refuse a profile that no connected worker can encode with, naming
    /// it and its format. While no worker is connected nothing is known of
    /// what they encode: a read whose files are all held needs none to end,
    /// and any other waits for its drive's worker.
    pub(super) async fn ensure_optical_profile_encodable(
        &self,
        profile: &TranscodeProfile,
    ) -> AppResult<()> {
        let Some(needs) = crate::transcoding::jobs::plan::EncoderNeeds::least_of(profile)? else {
            return Ok(());
        };
        if self.connected_worker_encodes(&needs).await? != Some(false) {
            return Ok(());
        }
        Err(AppError::validation_refused_with_facts(
            OpticalReason::ProfileNotEncodable,
            "No connected worker can encode with the quality profile's transcode profile.",
            vec![
                RefusalFact::new(
                    OpticalFactKey::TranscodeProfile.code(),
                    profile.name.clone(),
                ),
                RefusalFact::new(OpticalFactKey::VideoFormat.code(), needs.format.as_str()),
            ],
        ))
    }

    /// What accepting an unvouched read starts as while the operator has not
    /// answered, for an import of the worker `worker_id`: accepted when that
    /// worker reports MakeMKV with a registration, its own or the one Scryer
    /// hands it. Nothing is accepted until the answer is given.
    pub fn optical_unvouched_default(&self, worker_id: &str) -> bool {
        self.optical_makemkv_registered(worker_id)
    }

    /// Whether the worker `worker_id` reports a MakeMKV that is ready and
    /// registered; not while it is away.
    pub(crate) fn optical_makemkv_registered(&self, worker_id: &str) -> bool {
        has_registered_makemkv(&self.reported_optical_readers(worker_id))
    }

    /// Leave out of a list of several `readers` those a run on the worker
    /// `worker_id` cannot use now: libdvdcss it does not report ready, which
    /// it refuses the list for, and MakeMKV it does not report registered,
    /// which can end the run before a later reader starts. A list none of
    /// whose readers is left stays as it is, so the run says why.
    pub(crate) fn drop_unusable_optical_readers(
        &self,
        worker_id: &str,
        readers: &mut Vec<OpticalReaderKind>,
    ) {
        if readers.len() < 2 {
            return;
        }
        let usable: Vec<OpticalReaderKind> = readers
            .iter()
            .copied()
            .filter(|reader| match reader {
                OpticalReaderKind::DvdCss => self.optical_dvdcss_ready(worker_id),
                OpticalReaderKind::FreeMkv => true,
                OpticalReaderKind::MakeMkv => self.optical_makemkv_registered(worker_id),
            })
            .collect();
        if !usable.is_empty() {
            *readers = usable;
        }
    }

    /// The readers the worker `worker_id` last reported, none while it is
    /// away.
    pub(super) fn reported_optical_readers(&self, worker_id: &str) -> Vec<Reader> {
        self.services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .filter(|worker| worker.worker_id == worker_id)
            .filter_map(|worker| worker.optical)
            .flat_map(|optical| optical.readers)
            .collect()
    }

    /// Whether the worker `worker_id` reads a disc of `disc_type` with its
    /// built-in libdvdcss: a DVD, on a worker that reports it ready.
    pub(super) fn optical_reads_with_dvdcss(
        &self,
        worker_id: &str,
        disc_type: Option<OpticalDiscType>,
    ) -> bool {
        disc_type == Some(OpticalDiscType::Dvd) && self.optical_dvdcss_ready(worker_id)
    }

    /// The readers a read of the import's whole disc tries, in order: the one
    /// the operator named alone, or the default ones, among them MakeMKV when
    /// the worker reports it registered.
    pub(super) fn whole_disc_readers(&self, row: &OpticalImport) -> Vec<OpticalReaderKind> {
        match row.reader_choice {
            Some(reader) => vec![reader],
            None => super::read::default_readers(
                self.optical_reads_with_dvdcss(&row.worker_id, row.disc_type),
                self.optical_makemkv_registered(&row.worker_id),
            ),
        }
    }

    /// Whether the worker `worker_id` last reported its built-in libdvdcss
    /// ready.
    pub(crate) fn optical_dvdcss_ready(&self, worker_id: &str) -> bool {
        let kind = checked_in_kind(OpticalReaderKind::DvdCss);
        self.reported_optical_readers(worker_id)
            .iter()
            .any(|reader| reader.kind == kind && reader.ready)
    }

    /// Refuse a read none of whose `readers` its worker reports ready, with
    /// what the first of them misses that is installed. A reader the worker
    /// says nothing of is taken as ready, and the read says why when it is
    /// not; but a worker with libdvdcss built in says so, and it reads DVDs
    /// only. When the operator named no reader and those tried are only not
    /// installed, a MakeMKV that lacks its registration alone is what to
    /// mend.
    pub(super) fn ensure_optical_reader_ready(
        &self,
        row: &OpticalImport,
        readers: &[OpticalReaderKind],
    ) -> AppResult<()> {
        let reported = self.reported_optical_readers(&row.worker_id);
        let mut lacking = None;
        let mut absent = false;
        for reader in readers {
            let kind = checked_in_kind(*reader);
            let said = reported
                .iter()
                .find(|reported| reported.kind == kind)
                .map(|reported| reported.missing);
            let missing = match reader {
                OpticalReaderKind::DvdCss if row.disc_type == Some(OpticalDiscType::Dvd) => {
                    said.unwrap_or(ReaderMissing::Executable)
                }
                OpticalReaderKind::DvdCss => ReaderMissing::Executable,
                OpticalReaderKind::FreeMkv | OpticalReaderKind::MakeMkv => {
                    said.unwrap_or(ReaderMissing::None)
                }
            };
            let lacks = match missing {
                ReaderMissing::None | ReaderMissing::Unknown => return Ok(()),
                // A DVD is read without a key file.
                ReaderMissing::Keys if row.disc_type == Some(OpticalDiscType::Dvd) => {
                    return Ok(());
                }
                ReaderMissing::Keys => refusal::OpticalReason::ReaderKeysMissing,
                ReaderMissing::Registration => refusal::OpticalReason::ReaderRegistrationRequired,
                ReaderMissing::Executable => {
                    absent = true;
                    continue;
                }
            };
            lacking = lacking.or(Some(lacks));
        }
        let lacking = lacking.or_else(|| {
            (row.reader_choice.is_none()
                && self.optical_reader_missing_registration(&row.worker_id))
            .then_some(refusal::OpticalReason::ReaderRegistrationRequired)
        });
        match lacking.or(absent.then_some(refusal::OpticalReason::ReaderUnavailable)) {
            None => Ok(()),
            Some(reason) => Err(AppError::validation_refused_with_facts(
                reason,
                "The drive's worker reports that no reader of this read is ready.",
                vec![RefusalFact::new("workerId", row.worker_id.clone())],
            )),
        }
    }

    /// The titles of `titles` whose episode, or whose film, has its own file
    /// in the library already. One read for all of them.
    pub(super) async fn optical_titles_with_files(
        &self,
        title: &Title,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<Vec<String>> {
        let files = &self.services.library.media_files;
        if !crate::facet_definition(&title.facet).has_episodes {
            let has_file = files
                .list_film_files_for_title(&title.id, None)
                .await?
                .iter()
                .any(|file| file.role.is_primary());
            return Ok(if has_file {
                titles.iter().map(|t| t.disc_title_id.clone()).collect()
            } else {
                Vec::new()
            });
        }
        let ids: Vec<String> = titles
            .iter()
            .flat_map(|title| title.episode_ids.iter().cloned())
            .collect();
        let held: HashSet<String> = files
            .list_live_media_files_for_episode_ids(&title.id, &ids)
            .await?
            .into_iter()
            .flat_map(|file| file.primary_episode_ids)
            .collect();
        Ok(titles
            .iter()
            .filter(|title| title.episode_ids.iter().any(|id| held.contains(id)))
            .map(|title| title.disc_title_id.clone())
            .collect())
    }

    /// Refuse a mapping onto an episode or film with a file when nobody said
    /// what becomes of that file.
    pub(super) async fn ensure_existing_files_answered(
        &self,
        title: &Title,
        titles: &[OpticalSelectedTitle],
        answered: Option<OpticalExistingFiles>,
    ) -> AppResult<()> {
        if answered.is_some() {
            return Ok(());
        }
        let with_files = self.optical_titles_with_files(title, titles).await?;
        if with_files.is_empty() {
            return Ok(());
        }
        Err(AppError::validation_refused_with_facts(
            OpticalReason::ExistingFilesUnanswered,
            "A chosen episode or film has a file already: say whether it is replaced.",
            vec![RefusalFact::list(refusal::TITLE_IDS_FACT, with_files)],
        ))
    }

    /// The titles of `titles` whose Dolby Vision `profile` would lose, by
    /// what the stored navigation says of them.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn optical_titles_losing_dolby_vision(
        &self,
        row: &OpticalImport,
        profile: &TranscodeProfile,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<Vec<String>> {
        if !crate::transcoding::jobs::disc::dolby_vision_lost_by(profile) {
            return Ok(Vec::new());
        }
        let chosen: HashSet<&str> = titles
            .iter()
            .map(|title| title.disc_title_id.as_str())
            .collect();
        Ok(self
            .optical_navigation_disc(row, titles)
            .await?
            .titles
            .iter()
            .filter(|title| chosen.contains(title.id.as_str()))
            .filter(|title| crate::media::disc_selection::plays_dolby_vision_layer(title))
            .map(|title| title.id.clone())
            .collect())
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    pub(super) async fn optical_titles_losing_dolby_vision(
        &self,
        _row: &OpticalImport,
        _profile: &TranscodeProfile,
        _titles: &[OpticalSelectedTitle],
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    /// Refuse a profile that would lose a chosen title's Dolby Vision.
    pub(super) async fn ensure_dolby_vision_kept(
        &self,
        row: &OpticalImport,
        profile: &TranscodeProfile,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<()> {
        let losing = self
            .optical_titles_losing_dolby_vision(row, profile, titles)
            .await?;
        if losing.is_empty() {
            return Ok(());
        }
        Err(AppError::validation_refused_with_facts(
            OpticalReason::DolbyVisionLost,
            "The quality profile would lose the Dolby Vision of a chosen title.",
            vec![RefusalFact::list(refusal::TITLE_IDS_FACT, losing)],
        ))
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use crate::transcoding::schedule::{TranscodeSchedule, TranscodeWindow, transcode_allowance};
    use scryer_transcode_link::checkin::Registration;

    /// Only a MakeMKV that runs with a registration, the worker's own or the
    /// one Scryer hands it, counts.
    #[test]
    fn a_registered_makemkv_is_one_that_lacks_nothing_and_names_its_registration() {
        use scryer_transcode_link::checkin::ReaderKind;
        let reader = |kind, missing, registration| Reader {
            kind,
            version: Some("1".into()),
            ready: missing == ReaderMissing::None,
            missing,
            registration,
            title_read: false,
            key_unused: false,
        };
        let free = reader(ReaderKind::FreeMkv, ReaderMissing::None, None);
        assert!(!has_registered_makemkv(&[]));
        assert!(!has_registered_makemkv(std::slice::from_ref(&free)));
        for (missing, registration, expected) in [
            (ReaderMissing::None, Some(Registration::Worker), true),
            (ReaderMissing::None, Some(Registration::Core), true),
            (ReaderMissing::None, Some(Registration::None), false),
            (ReaderMissing::None, Some(Registration::Unknown), false),
            (ReaderMissing::None, None, false),
            (ReaderMissing::Registration, Some(Registration::None), false),
            (ReaderMissing::Executable, Some(Registration::Worker), false),
        ] {
            let makemkv = reader(ReaderKind::MakeMkv, missing, registration);
            assert_eq!(
                has_registered_makemkv(&[free.clone(), makemkv]),
                expected,
                "{missing:?} {registration:?}"
            );
        }
    }

    /// Outside every window, the warning says when one opens; the pause
    /// switch comes before the schedule, and nothing is said while encodes
    /// may run.
    #[test]
    fn a_schedule_that_holds_encodes_back_says_when_it_opens() {
        use chrono::TimeZone;
        // A Monday; the window is that day from 22:00 to 23:00.
        let at = |hour| Utc.with_ymd_and_hms(2026, 1, 5, hour, 30, 0).unwrap();
        let schedule = TranscodeSchedule {
            windows: vec![TranscodeWindow {
                days: vec![scryer_domain::ScheduleWeekday::Monday],
                start_local: "22:00".into(),
                end_local: "23:00".into(),
            }],
        };
        let warning = |paused, hour| {
            schedule_warning(&transcode_allowance(paused, &schedule, at(hour), &Utc))
        };
        assert_eq!(
            warning(false, 9),
            Some(OpticalStartWarning::OutsideSchedule {
                opens_at: Some(Utc.with_ymd_and_hms(2026, 1, 5, 22, 0, 0).unwrap()),
            })
        );
        assert_eq!(warning(false, 22), None);
        assert_eq!(
            warning(true, 22),
            Some(OpticalStartWarning::TranscodingPaused)
        );
    }

    /// A reader as a worker reports it: what it misses, and whether it holds
    /// a registration.
    type Said = (
        scryer_transcode_link::checkin::ReaderKind,
        ReaderMissing,
        Option<Registration>,
    );

    /// A harness whose worker reports `readers`, each ready or missing what
    /// it says, and an import of a `disc` in that worker's drive.
    fn reporting(
        disc: OpticalDiscType,
        readers: &[Said],
    ) -> (super::super::test_harness::Harness, OpticalImport) {
        use scryer_transcode_link::checkin::{OPTICAL_CONTRACT, Optical};
        let h = super::super::test_harness::Harness::new(scryer_domain::OpticalReadPhase::None);
        let mut row = h.imports.row.lock().unwrap().clone().expect("an import");
        row.disc_type = Some(disc);
        *h.link.optical.lock().unwrap() = vec![super::super::inventory::OpticalWorker {
            worker_id: row.worker_id.clone(),
            name: "Drive".into(),
            off: false,
            started_at: None,
            optical: Some(Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: readers
                    .iter()
                    .map(|&(kind, missing, registration)| Reader {
                        kind,
                        version: None,
                        ready: missing == ReaderMissing::None,
                        missing,
                        registration,
                        title_read: false,
                        key_unused: false,
                    })
                    .collect(),
                drives: vec![],
            }),
        }];
        (h, row)
    }

    #[tokio::test]
    async fn libdvdcss_comes_first_for_a_dvd_its_worker_reports_it_for() {
        use OpticalReaderKind::{DvdCss, FreeMkv};
        use scryer_transcode_link::checkin::ReaderKind;
        let ready = (ReaderKind::DvdCss, ReaderMissing::None, None);
        let broken = (ReaderKind::DvdCss, ReaderMissing::Executable, None);
        let other = (ReaderKind::FreeMkv, ReaderMissing::None, None);
        for (disc, readers, first) in [
            (OpticalDiscType::Dvd, vec![other, ready], true),
            (OpticalDiscType::Dvd, vec![other, broken], false),
            (OpticalDiscType::Dvd, vec![other], false),
            (OpticalDiscType::Dvd, vec![], false),
            (OpticalDiscType::BluRay, vec![other, ready], false),
            (OpticalDiscType::Uhd, vec![other, ready], false),
        ] {
            let (h, row) = reporting(disc, &readers);
            let expected = |rest: &[OpticalReaderKind]| {
                let mut all = if first { vec![DvdCss] } else { vec![] };
                all.extend_from_slice(rest);
                all
            };
            assert_eq!(
                h.app.whole_disc_readers(&row),
                expected(&[FreeMkv]),
                "{disc:?} {readers:?}"
            );
        }
        // A disc not inspected yet is no DVD.
        let (h, mut row) = reporting(OpticalDiscType::Dvd, &[ready]);
        row.disc_type = None;
        assert_eq!(h.app.whole_disc_readers(&row), [FreeMkv]);
    }

    /// A registered MakeMKV comes before FreeMKV, after libdvdcss for a DVD.
    /// Without a registration no list has it. No setting has a say.
    #[tokio::test]
    async fn a_registered_makemkv_comes_before_freemkv() {
        use OpticalReaderKind::{DvdCss, FreeMkv, MakeMkv};
        use scryer_transcode_link::checkin::ReaderKind;
        let dvdcss = (ReaderKind::DvdCss, ReaderMissing::None, None);
        let freemkv = (ReaderKind::FreeMkv, ReaderMissing::None, None);
        let makemkv = |missing, said| (ReaderKind::MakeMkv, missing, Some(said));
        let (none, lacks) = (ReaderMissing::None, ReaderMissing::Registration);
        let dvd = OpticalDiscType::Dvd;
        for (disc, makemkv, order) in [
            (
                dvd,
                makemkv(none, Registration::Core),
                &[DvdCss, MakeMkv, FreeMkv][..],
            ),
            (
                dvd,
                makemkv(none, Registration::Worker),
                &[DvdCss, MakeMkv, FreeMkv],
            ),
            (dvd, makemkv(lacks, Registration::None), &[DvdCss, FreeMkv]),
            (
                OpticalDiscType::BluRay,
                makemkv(none, Registration::Core),
                &[MakeMkv, FreeMkv],
            ),
            (
                OpticalDiscType::BluRay,
                makemkv(lacks, Registration::None),
                &[FreeMkv],
            ),
            (
                OpticalDiscType::BluRay,
                makemkv(none, Registration::Worker),
                &[MakeMkv, FreeMkv],
            ),
            (
                OpticalDiscType::Uhd,
                makemkv(none, Registration::Worker),
                &[MakeMkv, FreeMkv],
            ),
            (
                OpticalDiscType::Uhd,
                makemkv(none, Registration::Unknown),
                &[FreeMkv],
            ),
        ] {
            let (h, row) = reporting(disc, &[freemkv, makemkv, dvdcss]);
            assert_eq!(
                h.app.whole_disc_readers(&row),
                order,
                "{disc:?} {makemkv:?}"
            );
        }
    }

    /// A reader the operator named is the only one tried, whatever else the
    /// worker reports ready and registered.
    #[tokio::test]
    async fn a_named_reader_is_the_only_one_tried() {
        use OpticalReaderKind::{DvdCss, FreeMkv, MakeMkv};
        use scryer_transcode_link::checkin::ReaderKind;
        let reported = [
            (ReaderKind::DvdCss, ReaderMissing::None, None),
            (ReaderKind::FreeMkv, ReaderMissing::None, None),
            (
                ReaderKind::MakeMkv,
                ReaderMissing::None,
                Some(Registration::Core),
            ),
        ];
        for (disc, named) in [
            (OpticalDiscType::Dvd, DvdCss),
            (OpticalDiscType::Dvd, FreeMkv),
            (OpticalDiscType::Dvd, MakeMkv),
            (OpticalDiscType::BluRay, FreeMkv),
            (OpticalDiscType::BluRay, MakeMkv),
        ] {
            let (h, mut row) = reporting(disc, &reported);
            row.reader_choice = Some(named);
            assert_eq!(h.app.whole_disc_readers(&row), [named], "{disc:?}");
        }
    }

    /// Whether a Blu-ray needs a key file added is what its worker reports of
    /// FreeMKV, not whether the operator added one: none is added here.
    #[tokio::test]
    async fn a_blu_ray_without_an_added_key_file_follows_the_workers_report() {
        use scryer_transcode_link::checkin::ReaderKind;
        let lacks_keys = Some(OpticalReason::ReaderKeysMissing.code());
        for disc in [OpticalDiscType::BluRay, OpticalDiscType::Uhd] {
            for (missing, refused) in [
                (ReaderMissing::None, None),
                (ReaderMissing::Keys, lacks_keys),
            ] {
                let (h, row) = reporting(disc, &[(ReaderKind::FreeMkv, missing, None)]);
                let readers = h.app.whole_disc_readers(&row);
                let ready = h.app.ensure_optical_reader_ready(&row, &readers);
                assert_eq!(
                    ready.err().and_then(|error| error.reason()),
                    refused,
                    "{disc:?} {missing:?}"
                );
            }
        }
    }

    /// With libdvdcss alone ready, a DVD needs no MakeMKV registration and no
    /// key file; a Blu-ray is refused for what its own readers miss.
    #[tokio::test]
    async fn a_dvd_is_ready_to_read_with_libdvdcss_alone() {
        use OpticalReaderKind::DvdCss;
        use scryer_transcode_link::checkin::ReaderKind;
        let dvdcss = (ReaderKind::DvdCss, ReaderMissing::None, None);
        let others = [
            (ReaderKind::FreeMkv, ReaderMissing::Executable, None),
            (
                ReaderKind::MakeMkv,
                ReaderMissing::Registration,
                Some(Registration::None),
            ),
        ];
        let all = [dvdcss, others[0], others[1]];
        let refused = |disc, reported: &[_], chosen: Option<OpticalReaderKind>| {
            let (h, mut row) = reporting(disc, reported);
            row.reader_choice = chosen;
            let readers = h.app.whole_disc_readers(&row);
            h.app
                .ensure_optical_reader_ready(&row, &readers)
                .err()
                .and_then(|error| error.reason())
        };
        let unregistered = Some(OpticalReason::ReaderRegistrationRequired.code());
        let unavailable = Some(OpticalReason::ReaderUnavailable.code());
        assert_eq!(refused(OpticalDiscType::Dvd, &all, None), None);
        assert_eq!(refused(OpticalDiscType::Dvd, &all, Some(DvdCss)), None);
        assert_eq!(refused(OpticalDiscType::Dvd, &others, None), unregistered);
        assert_eq!(
            refused(OpticalDiscType::Dvd, &others, Some(DvdCss)),
            unavailable,
            "a worker that has libdvdcss says so"
        );
        for disc in [OpticalDiscType::BluRay, OpticalDiscType::Uhd] {
            assert_eq!(refused(disc, &all, None), unregistered, "{disc:?}");
            assert_eq!(refused(disc, &all, Some(DvdCss)), unavailable, "{disc:?}");
        }
    }
}
