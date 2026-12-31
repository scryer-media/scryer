//! How far a disc import has come, from its disc to the library: where each
//! chosen title stands, and where the import stands as a whole. Derived from
//! the import, its titles and their copies' jobs; nothing of it is stored.

use std::collections::HashMap;

use scryer_domain::{
    DiscImportTitle, DiscImportTitleCount, DiscImportTitleState, OpticalCopyMode, OpticalImport,
    OpticalImportState, OpticalReadPhase, OpticalReread, OpticalSelectionPhase,
    OpticalTitleEvidence, OpticalTitleScan,
};

use crate::transcoding::jobs::TranscodeJobStage;
use crate::{AppResult, AppUseCase, JobRunProgress, User};

/// Where one chosen title stands on its way from the disc to the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OpticalTitleStage {
    /// What it plays is not read from the disc yet.
    WaitingForDisc,
    /// Its disc is read and it waits for its turn.
    Queued,
    /// Its copy is paused and goes on when it is resumed.
    Paused,
    /// Its streams are copied out of the disc into one file.
    Copying,
    /// Its file is encoded as the profile says.
    Encoding,
    /// Its finished parts are joined and checked.
    Joining,
    /// Its file is verified and moved into the library.
    Placing,
    /// It is in the library.
    Placed,
    /// It waits for the operator; its reason says why.
    Held,
    /// It ended without its file; its reason says why.
    Failed,
    /// Its copy was cancelled.
    Cancelled,
}

impl OpticalTitleStage {
    /// The stage of a title in `state`, whose copy is at `job`, of an import
    /// whose read stands at `read`.
    fn of(
        state: DiscImportTitleState,
        job: Option<TranscodeJobStage>,
        read: OpticalReadPhase,
    ) -> Self {
        match state {
            DiscImportTitleState::Pending => match read {
                OpticalReadPhase::Ready => Self::Queued,
                OpticalReadPhase::None
                | OpticalReadPhase::Navigating
                | OpticalReadPhase::NavigationFailed
                | OpticalReadPhase::Queued
                | OpticalReadPhase::Reading
                | OpticalReadPhase::HeldForDisc
                | OpticalReadPhase::WaitingForWorker
                | OpticalReadPhase::Failed
                | OpticalReadPhase::Paused => Self::WaitingForDisc,
            },
            DiscImportTitleState::Running => match job {
                // The job is not open: it has not started yet, or it ended
                // and the title's own state is about to say how.
                None | Some(TranscodeJobStage::Queued) => Self::Queued,
                Some(TranscodeJobStage::Paused) => Self::Paused,
                Some(TranscodeJobStage::Copying) => Self::Copying,
                Some(TranscodeJobStage::Encoding) => Self::Encoding,
                Some(TranscodeJobStage::Joining) => Self::Joining,
                Some(TranscodeJobStage::Placing) => Self::Placing,
            },
            DiscImportTitleState::Placed => Self::Placed,
            DiscImportTitleState::Held => Self::Held,
            DiscImportTitleState::Failed => Self::Failed,
            DiscImportTitleState::Cancelled => Self::Cancelled,
        }
    }

    /// Whether the title goes no further until the operator does something.
    fn needs_operator(self) -> bool {
        match self {
            Self::Paused | Self::Held | Self::Failed => true,
            Self::WaitingForDisc
            | Self::Queued
            | Self::Copying
            | Self::Encoding
            | Self::Joining
            | Self::Placing
            | Self::Placed
            | Self::Cancelled => false,
        }
    }
}

/// Where a disc import stands as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalImportOverall {
    /// It goes on by itself; nothing is asked of the operator.
    Running,
    /// Some of it goes no further until the operator does something, though
    /// other titles may still go on.
    NeedsYou,
    /// Every chosen title is in the library, but for those the operator
    /// cancelled.
    Done,
    /// It was cancelled, expired or failed, or every chosen title was
    /// cancelled.
    Ended,
}

impl OpticalImportOverall {
    /// Where `row` stands with titles at `stages`.
    fn of(row: &OpticalImport, stages: &[(OpticalTitleStage, u64)]) -> Self {
        match row.state {
            OpticalImportState::Completed => return Self::Done,
            OpticalImportState::Cancelled
            | OpticalImportState::Expired
            | OpticalImportState::Failed => return Self::Ended,
            OpticalImportState::Open => {}
        }
        match row.read_phase {
            OpticalReadPhase::Navigating => return Self::Running,
            // An inspected disc waits for its start, unless its titles are
            // still being listed.
            OpticalReadPhase::None => {
                return match row.title_scan {
                    OpticalTitleScan::Scanning => Self::Running,
                    OpticalTitleScan::None | OpticalTitleScan::Ready | OpticalTitleScan::Failed => {
                        Self::NeedsYou
                    }
                };
            }
            OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::HeldForDisc
            | OpticalReadPhase::Failed
            | OpticalReadPhase::Paused => return Self::NeedsYou,
            // A worker that went away takes the read up again by itself.
            OpticalReadPhase::Queued
            | OpticalReadPhase::Reading
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Ready => {}
        }
        match row.selection_phase {
            OpticalSelectionPhase::Awaiting => return Self::NeedsYou,
            OpticalSelectionPhase::Confirmed => {}
        }
        if stages.iter().any(|(stage, _)| stage.needs_operator()) {
            return Self::NeedsYou;
        }
        let some = |wanted| stages.iter().any(|(stage, _)| *stage == wanted);
        let ended = stages.iter().all(|(stage, _)| {
            matches!(
                stage,
                OpticalTitleStage::Placed | OpticalTitleStage::Cancelled
            )
        });
        if ended && some(OpticalTitleStage::Placed) {
            Self::Done
        } else if ended && some(OpticalTitleStage::Cancelled) {
            Self::Ended
        } else {
            Self::Running
        }
    }
}

/// How far a disc import has come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalImportProgress {
    pub overall: OpticalImportOverall,
    /// How many chosen titles stand at each stage, in the stages' order; a
    /// stage no title is at is left out.
    pub stages: Vec<(OpticalTitleStage, u64)>,
}

/// Where one chosen title stands, and how far that stage has come.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalTitleProgress {
    pub stage: OpticalTitleStage,
    /// What its copy last reported; `None` while no copy of it runs.
    pub copy: Option<JobRunProgress>,
}

/// What to read beside an import's chosen titles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalImportTitleParts {
    pub progress: bool,
    pub evidence: bool,
}

/// One title chosen from a read disc, with what was asked for beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalImportTitleView {
    pub title: DiscImportTitle,
    /// Where it stands; `None` when not asked for.
    pub progress: Option<OpticalTitleProgress>,
    /// What was found of its bytes; `None` when not asked for, and when the
    /// read's bytes were not looked at.
    pub evidence: Option<OpticalTitleEvidence>,
    /// What came of reading the disc again after a check failed, with
    /// `evidence`.
    pub reread: Option<OpticalReread>,
}

impl AppUseCase {
    /// The titles chosen from the read disc `id`, with the state of each and
    /// the asked-for `parts`: where each stands, which is its job's own stage
    /// and progress, read from memory in one go, and what the worker found of
    /// its bytes, one read for all of them.
    pub async fn optical_import_titles(
        &self,
        actor: &User,
        id: &str,
        parts: OpticalImportTitleParts,
    ) -> AppResult<Vec<OpticalImportTitleView>> {
        let row = self.optical_import(actor, id).await?;
        let Some(import_id) = row.import_id.as_deref() else {
            return Ok(Vec::new());
        };
        let imports = &self.services.workflow.imports;
        let titles = imports.disc_import_titles(import_id).await?;
        // No title is judged before the whole of its read is here.
        let read = row.copy_mode == OpticalCopyMode::WholeDisc
            && row.read_phase == OpticalReadPhase::Ready;
        let evidence = if parts.evidence && read && !titles.is_empty() {
            imports.optical_read_evidence(&row.id).await?
        } else {
            None
        };
        let mut jobs = if parts.progress {
            let running: Vec<&str> = titles
                .iter()
                .filter(|title| title.state == DiscImportTitleState::Running)
                .filter_map(|title| title.job_id.as_deref())
                .collect();
            self.transcode_job_standings(&running).await
        } else {
            Default::default()
        };
        Ok(titles
            .into_iter()
            .map(|title| {
                let progress = parts.progress.then(|| {
                    let job = title.job_id.as_deref().and_then(|job| jobs.remove(job));
                    let stage = OpticalTitleStage::of(
                        title.state,
                        job.as_ref().map(|job| job.stage),
                        row.read_phase,
                    );
                    let copy = job.and_then(|job| job.progress);
                    OpticalTitleProgress { stage, copy }
                });
                OpticalImportTitleView {
                    progress,
                    evidence: evidence
                        .as_ref()
                        .map(|evidence| evidence.of(&title.disc_title_id)),
                    reread: evidence.as_ref().and_then(|evidence| evidence.reread),
                    title,
                }
            })
            .collect())
    }

    /// How far each of `rows` has come, by the id of the row, for rows this
    /// caller was already given. One read of the titles and one look at the
    /// running copies' jobs for all rows.
    pub async fn optical_import_progress(
        &self,
        rows: &[OpticalImport],
    ) -> AppResult<HashMap<String, OpticalImportProgress>> {
        let mut counted = self.counted_optical_titles(rows).await?;
        let jobs = {
            let running: Vec<&str> = counted
                .values()
                .flatten()
                .filter_map(|count| count.running_job_id.as_deref())
                .collect();
            self.transcode_job_stages(&running).await
        };
        Ok(rows
            .iter()
            .map(|row| {
                let counts = counted.remove(&row.id).unwrap_or_default();
                let mut stages = std::collections::BTreeMap::new();
                for count in &counts {
                    let job = count
                        .running_job_id
                        .as_deref()
                        .and_then(|job| jobs.get(job).copied());
                    *stages
                        .entry(OpticalTitleStage::of(count.state, job, row.read_phase))
                        .or_default() += count.titles;
                }
                let stages: Vec<(OpticalTitleStage, u64)> = stages.into_iter().collect();
                let progress = OpticalImportProgress {
                    overall: OpticalImportOverall::of(row, &stages),
                    stages,
                };
                (row.id.clone(), progress)
            })
            .collect())
    }

    async fn counted_optical_titles(
        &self,
        rows: &[OpticalImport],
    ) -> AppResult<HashMap<String, Vec<DiscImportTitleCount>>> {
        let optical_ids: HashMap<&str, &str> = rows
            .iter()
            .filter_map(|row| Some((row.import_id.as_deref()?, row.id.as_str())))
            .collect();
        let mut counted: HashMap<String, Vec<DiscImportTitleCount>> = HashMap::new();
        if optical_ids.is_empty() {
            return Ok(counted);
        }
        let import_ids: Vec<String> = optical_ids.keys().map(|id| (*id).to_owned()).collect();
        for count in self
            .services
            .workflow
            .imports
            .disc_import_title_counts(&import_ids)
            .await?
        {
            if let Some(id) = optical_ids.get(count.import_id.as_str()) {
                counted.entry((*id).to_owned()).or_default().push(count);
            }
        }
        Ok(counted)
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::OpticalImportOverall as Overall;
    use super::OpticalTitleStage as Stage;
    use super::*;

    fn import(read_phase: OpticalReadPhase) -> OpticalImport {
        let now = chrono::Utc::now();
        OpticalImport {
            read_phase,
            selection_phase: OpticalSelectionPhase::Confirmed,
            ..OpticalImport::navigating(
                "disc".into(),
                "owner".into(),
                "worker".into(),
                "drive".into(),
                now,
            )
        }
    }

    #[test]
    fn a_title_stands_where_the_read_its_job_or_its_end_says() {
        use DiscImportTitleState::*;
        use OpticalReadPhase::{Paused as ReadPaused, Reading, Ready};
        for (state, job, read, stage) in [
            (Pending, None, Reading, Stage::WaitingForDisc),
            (Pending, None, ReadPaused, Stage::WaitingForDisc),
            (Pending, None, Ready, Stage::Queued),
            (Running, None, Ready, Stage::Queued),
            (
                Running,
                Some(TranscodeJobStage::Queued),
                Ready,
                Stage::Queued,
            ),
            (
                Running,
                Some(TranscodeJobStage::Paused),
                Ready,
                Stage::Paused,
            ),
            (
                Running,
                Some(TranscodeJobStage::Copying),
                Ready,
                Stage::Copying,
            ),
            (
                Running,
                Some(TranscodeJobStage::Encoding),
                Ready,
                Stage::Encoding,
            ),
            (
                Running,
                Some(TranscodeJobStage::Joining),
                Ready,
                Stage::Joining,
            ),
            (
                Running,
                Some(TranscodeJobStage::Placing),
                Ready,
                Stage::Placing,
            ),
            (Placed, None, Ready, Stage::Placed),
            (Held, None, Ready, Stage::Held),
            (Failed, None, Ready, Stage::Failed),
            (Cancelled, None, Ready, Stage::Cancelled),
        ] {
            assert_eq!(
                Stage::of(state, job, read),
                stage,
                "{state:?} {job:?} {read:?}"
            );
        }
    }

    #[test]
    fn an_import_asks_for_the_operator_only_where_it_cannot_go_on() {
        use OpticalReadPhase::*;
        for (phase, overall) in [
            (None, Overall::NeedsYou),
            (Navigating, Overall::Running),
            (NavigationFailed, Overall::NeedsYou),
            (Queued, Overall::Running),
            (Reading, Overall::Running),
            (HeldForDisc, Overall::NeedsYou),
            (WaitingForWorker, Overall::Running),
            (Ready, Overall::Running),
            (Failed, Overall::NeedsYou),
            (Paused, Overall::NeedsYou),
        ] {
            assert_eq!(Overall::of(&import(phase), &[]), overall, "{phase:?}");
        }
        let scanning = OpticalImport {
            title_scan: OpticalTitleScan::Scanning,
            ..import(None)
        };
        assert_eq!(Overall::of(&scanning, &[]), Overall::Running);
        let unchosen = OpticalImport {
            selection_phase: OpticalSelectionPhase::Awaiting,
            ..import(Reading)
        };
        assert_eq!(Overall::of(&unchosen, &[]), Overall::NeedsYou);
    }

    #[test]
    fn a_read_disc_stands_where_its_titles_do() {
        let ready = import(OpticalReadPhase::Ready);
        for (stages, overall) in [
            (
                vec![(Stage::Encoding, 1), (Stage::Placed, 3)],
                Overall::Running,
            ),
            (vec![(Stage::Placed, 4)], Overall::Done),
            // Others still go on, and one waits all the same.
            (
                vec![(Stage::Encoding, 1), (Stage::Held, 1)],
                Overall::NeedsYou,
            ),
            (
                vec![(Stage::Placed, 3), (Stage::Failed, 1)],
                Overall::NeedsYou,
            ),
            (vec![(Stage::Paused, 1)], Overall::NeedsYou),
            // What the operator cancelled asks nothing more of them.
            (
                vec![(Stage::Encoding, 1), (Stage::Cancelled, 1)],
                Overall::Running,
            ),
            (
                vec![(Stage::Placed, 1), (Stage::Cancelled, 1)],
                Overall::Done,
            ),
            (vec![(Stage::Cancelled, 2)], Overall::Ended),
        ] {
            assert_eq!(Overall::of(&ready, &stages), overall, "{stages:?}");
        }
        for (state, overall) in [
            (OpticalImportState::Completed, Overall::Done),
            (OpticalImportState::Cancelled, Overall::Ended),
            (OpticalImportState::Expired, Overall::Ended),
            (OpticalImportState::Failed, Overall::Ended),
        ] {
            let closed = OpticalImport {
                state,
                ..import(OpticalReadPhase::Ready)
            };
            assert_eq!(
                Overall::of(&closed, &[(Stage::Held, 1)]),
                overall,
                "{state:?}"
            );
        }
    }
}
