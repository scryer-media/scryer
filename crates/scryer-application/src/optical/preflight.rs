//! What is checked before a disc's read starts, so an import that was
//! answered ahead can be left alone: whether what it needs is there, and
//! what the operator should hear before pressing start. A refusal stops the
//! start; a warning does not.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use scryer_domain::{
    OpticalDiscType, OpticalExistingFiles, OpticalImport, OpticalReaderKind,
    OpticalReaderRegistration, OpticalSelectedTitle, Title, User,
};
use scryer_transcode_link::checkin::{Reader, ReaderMissing};

use super::makemkv_key::reader_registration;
use super::read::{OpticalReadChoice, PreparedStart};
use super::refusal::{self, OpticalReason};
use crate::transcode_profiles::TranscodeProfile;
use crate::transcoding::schedule::{TranscodeAllowance, TranscodeBlock};
use crate::{AppError, AppResult, AppUseCase, RefusalFact};

/// The transcode profile no worker can run, by its name.
const PROFILE_FACT: &str = "transcodeProfile";
/// The video format it asks for.
const FORMAT_FACT: &str = "videoFormat";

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

/// What a start of an import as it is mapped and answered would meet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalStartCheck {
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
        OpticalReaderKind::FreeMkv => ReaderKind::FreeMkv,
        OpticalReaderKind::MakeMkv => ReaderKind::MakeMkv,
    }
}

impl AppUseCase {
    /// What [`Self::start_optical_import`] would do with the same
    /// arguments, starting nothing: every check it makes, without the last
    /// word on scratch space, which the start has when it reserves it.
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
        let titles = if choice.titles.is_empty() {
            self.optical_titles_to_read(&row).await?
        } else {
            choice.titles.clone()
        };
        let refusal = match self
            .prepare_optical_start(actor, id, title_id, quality_profile_id, choice)
            .await
        {
            Ok(PreparedStart::Ready(ready)) => ready.short_of_scratch(),
            Ok(PreparedStart::Started(_)) => Some(super::read::not_ready()),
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
            ..OpticalStartCheck::default()
        };
        if titles.is_empty() {
            return Ok(check);
        }
        if let Some(title) = self.services.catalog.titles.get_by_id(title_id).await? {
            check.titles_with_files = self.optical_titles_with_files(&title, &titles).await?;
            // A title with no profile to copy with, or a disc that does not
            // read, is a refusal above.
            if let Ok(profile) = self
                .optical_transcode_profile(
                    &title,
                    quality_profile_id.or(row.quality_profile_id.as_deref()),
                )
                .await
            {
                check.titles_losing_dolby_vision = self
                    .optical_titles_losing_dolby_vision(&row, &profile, &titles)
                    .await
                    .unwrap_or_default();
            }
        }
        Ok(check)
    }

    /// What holds back the encodes of the worker `worker_id`, whose drive has
    /// the disc.
    async fn optical_start_warnings(&self, worker_id: &str) -> AppResult<Vec<OpticalStartWarning>> {
        let schedule = self.transcode_worker_schedules().await?.of(worker_id);
        Ok(schedule_warning(&schedule.allowance).into_iter().collect())
    }

    /// The transcode profile the quality profile of
    /// [`Self::optical_quality_profile`] copies `title` with.
    pub(super) async fn optical_transcode_profile(
        &self,
        title: &Title,
        quality_profile_id: Option<&str>,
    ) -> AppResult<TranscodeProfile> {
        let choice = self
            .optical_profile_choice(title, quality_profile_id)
            .await?;
        self.services
            .config
            .transcode_profiles
            .get(&choice.transcode_profile_id)
            .await?
            .ok_or_else(super::read::no_transcode_policy)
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
            OpticalReason::ProfileNotEncodable.code(),
            "No connected worker can encode with the quality profile's transcode profile.",
            vec![
                RefusalFact::new(PROFILE_FACT, profile.name.clone()),
                RefusalFact::new(FORMAT_FACT, needs.format.as_str()),
            ],
        ))
    }

    /// What accepting an unvouched read starts as while the operator has not
    /// answered, for an import of the worker `worker_id`: accepted when that
    /// worker reports MakeMKV with a registration, its own or the one Scryer
    /// hands it. Nothing is accepted until the answer is given.
    pub fn optical_unvouched_default(&self, worker_id: &str) -> bool {
        has_registered_makemkv(&self.reported_optical_readers(worker_id))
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

    /// Refuse a read none of whose `readers` its worker reports ready, with
    /// what the first of them misses that is installed. A reader the worker
    /// says nothing of is taken as ready: the read says why when it is not.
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
            let missing = reported
                .iter()
                .find(|reported| reported.kind == kind)
                .map_or(ReaderMissing::None, |reported| reported.missing);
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
        match lacking.or(absent.then_some(refusal::OpticalReason::ReaderUnavailable)) {
            None => Ok(()),
            Some(reason) => Err(AppError::validation_refused_with_facts(
                reason.code(),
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
            OpticalReason::ExistingFilesUnanswered.code(),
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
            OpticalReason::DolbyVisionLost.code(),
            "The quality profile would lose the Dolby Vision of a chosen title.",
            vec![RefusalFact::list(refusal::TITLE_IDS_FACT, losing)],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcoding::schedule::{TranscodeSchedule, TranscodeWindow, transcode_allowance};

    /// Only a MakeMKV that runs with a registration, the worker's own or the
    /// one Scryer hands it, counts.
    #[test]
    fn a_registered_makemkv_is_one_that_lacks_nothing_and_names_its_registration() {
        use scryer_transcode_link::checkin::{ReaderKind, Registration};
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
}
