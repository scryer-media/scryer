//! What a starting run keeps of its job's stopped runs, and where it
//! starts. See [`super::super::resume`] for the shape of what is kept.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use tracing::{info, warn};

use super::super::plan::{PassOpus, PassResume, PlannedSourceFormat, PlannedTrack, TranscodePass};
use super::super::resume::{
    CutSide, CutSideEnds, HeldVideo, OpusGrid, PhaseAsk, PhaseMiss, PhaseReader, PieceReadFailure,
    ResumePoint, SegmentTimes, StartedOver, TrackMark, TranscodeResume, place_opus_tracks,
    starts_over,
};
use super::super::worker_title::{PassTitle, WorkerTitle, phase_check};
use super::super::{
    AssemblySide, AssemblySideEnd, AssemblySideTrack, TranscodeAssembler, TranscodeJob,
    TranscodePiece, refusal,
};
use super::{TranscodeQueue, TranscodeRunAnswer, remove_scratch_file};
use scryer_transcode_link::kept_title::PhaseCheck;

use crate::disk::{Disk, Open};
use crate::transcoding::workers::check_in::{FfmpegSource, WorkerFfmpeg};
use crate::{AppResult, AppUseCase};

/// What a starting run keeps, and where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunStart {
    /// Video segments kept, numbered from 0; the run starts at the next.
    pub kept_segments: u32,
    /// Stopped runs' side streams kept.
    pub kept_sides: usize,
    /// Where the run starts; `None` from the source's start.
    pub resume: Option<PassResume>,
    /// Why what the job held was dropped instead, when it was.
    pub started_over: Option<refusal::JobReason>,
}

/// BLAKE3 of what every held piece must have been made with: the pass
/// without where it starts and without its thread count, the executor's
/// ffmpeg, and the source. A pass that cannot be encoded is an error, never
/// an empty input, so two passes can never share a basis that way.
pub(crate) fn resume_basis(
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    let title = worker_title(job).map(|title| title.file.blake3.as_slice());
    resume_basis_of(&job.source_path, job.source_size, title, pass, ffmpeg)
}

#[expect(
    clippy::disallowed_methods,
    reason = "hashed and stored as the basis of what a job holds; the bytes are pinned by a golden test"
)]
fn resume_basis_of(
    source_path: &str,
    source_size: u64,
    title: Option<&[u8]>,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    let mut plain = pass.clone();
    plain.resume = None;
    plain.threads = None;
    // The title's file is the source, hashed below.
    plain.title = None;
    // Each Opus track's grid is the source's, and where it restarts is the
    // run's own.
    plain.opus.clear();
    // What a run's own samples found is what it encoded with: its pieces
    // stay good for the runs that repeat it.
    if let Some(fields) = plain.video.as_mut().and_then(|video| video.fields.as_mut()) {
        fields.found = None;
    }
    let mut hasher = blake3::Hasher::new();
    // serde_json on purpose: hashed and stored as the basis of what a job
    // holds; the bytes are pinned by a golden test.
    hasher.update(&serde_json::to_vec(&plain)?);
    hasher.update(b"\0");
    if let Some(ffmpeg) = ffmpeg {
        hasher.update(ffmpeg_basis(ffmpeg).as_bytes());
    }
    hasher.update(b"\0");
    hasher.update(source_path.as_bytes());
    hasher.update(&source_size.to_le_bytes());
    if let Some(title) = title {
        hasher.update(title);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

/// The executor's ffmpeg as the basis takes it: its release, the fix level
/// of Scryer's build and where it came from. The text is the one stored
/// bases were taken over, spelled out here so it no longer follows how the
/// types print themselves.
fn ffmpeg_basis(ffmpeg: &WorkerFfmpeg) -> String {
    let release = match ffmpeg.release {
        Some(release) => format!(
            "Some(FfmpegRelease {{ major: {}, minor: {} }})",
            release.major, release.minor
        ),
        None => "None".to_string(),
    };
    let fork = match ffmpeg.fork_level {
        Some(level) => format!("Some({level})"),
        None => "None".to_string(),
    };
    let source = match ffmpeg.source {
        FfmpegSource::Bundled => "Bundled",
        FfmpegSource::Operator => "Operator",
        FfmpegSource::Path => "Path",
        FfmpegSource::Jellyfin => "Jellyfin",
        FfmpegSource::Unknown => "Unknown",
    };
    format!("{release}/{fork}/{source}")
}

/// The title `job` encodes that only its worker has.
fn worker_title(job: &TranscodeJob) -> Option<&WorkerTitle> {
    job.disc.as_ref()?.worker_title.as_ref()
}

/// The path of a run's side stream upload, as every executor names it.
fn side_part(scratch: &Path, job_id: &str, run: u32) -> PathBuf {
    scratch.join(job_id).join(format!("r{run}-side.part"))
}

/// The name a stopped run's side stream is kept under.
fn cut_side_path(scratch: &Path, job_id: &str, run: u32) -> PathBuf {
    scratch.join(job_id).join(format!("r{run}-cut.mkv"))
}

/// What deciding a run's start reads, from the scratch and the source:
/// through the assembler with the queue lock released, or not at all under
/// it, noting that something was wanted.
enum Reader<'a> {
    Live(&'a dyn TranscodeAssembler),
    Offline(AtomicBool),
}

/// What became of a stopped run's side stream upload.
enum CutKept {
    Yes,
    Missing,
    Failed,
}

impl Reader<'_> {
    fn assembler(&self) -> Option<&dyn TranscodeAssembler> {
        match self {
            Self::Live(assembler) => Some(*assembler),
            Self::Offline(asked) => {
                asked.store(true, Ordering::Relaxed);
                None
            }
        }
    }

    fn asked(&self) -> bool {
        matches!(self, Self::Offline(asked) if asked.load(Ordering::Relaxed))
    }

    fn unread() -> PieceReadFailure {
        PieceReadFailure {
            code: None,
            detail: "not read under the queue lock".to_string(),
        }
    }

    async fn grid(&self, source: PathBuf, stream: u32) -> Result<OpusGrid, PieceReadFailure> {
        match self.assembler() {
            Some(assembler) => assembler.audio_grid(source, stream).await,
            None => Err(Self::unread()),
        }
    }

    async fn phase(&self, source: PathBuf, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        match self.assembler() {
            Some(assembler) => assembler.audio_phase(source, stream, ask).await,
            None => Err(PhaseMiss::StartOver(Self::unread())),
        }
    }

    async fn cut_side_ends(
        &self,
        cut: PathBuf,
        starts: Vec<Option<TrackMark>>,
    ) -> Result<CutSideEnds, PieceReadFailure> {
        match self.assembler() {
            Some(assembler) => assembler.cut_side_ends(cut, starts).await,
            None => Err(Self::unread()),
        }
    }

    async fn segment_times(&self, path: PathBuf) -> Result<SegmentTimes, PieceReadFailure> {
        match self.assembler() {
            Some(assembler) => assembler.segment_times(path).await,
            None => Err(Self::unread()),
        }
    }

    /// Keep the upload at `part` under `cut`. A cut already there is one an
    /// earlier read of the same start kept.
    async fn keep_cut(&self, part: &Path, cut: &Path) -> CutKept {
        if self.assembler().is_none() {
            return CutKept::Missing;
        }
        // A process still writing the part keeps writing the file it
        // opened, under this name; the part's own name is free again.
        match Disk::process().move_replacing(part, cut).await {
            Ok(_) => CutKept::Yes,
            Err(error) => {
                if std::io::Error::from(error).kind() != std::io::ErrorKind::NotFound {
                    return CutKept::Failed;
                }
                match Disk::process().open(cut, Open::read()).await {
                    Ok(_) => CutKept::Yes,
                    Err(_) => CutKept::Missing,
                }
            }
        }
    }

    async fn size(&self, path: &Path) -> Option<u64> {
        self.assembler()?;
        let file = Disk::process().open(path, Open::read()).await.ok()?;
        file.metadata().await.map(|meta| meta.len()).ok()
    }
}

/// A run's start decided for a job as it stood: what its ledger and pass
/// become, and the scratch files to delete.
#[derive(Clone, Debug)]
pub(crate) struct ResumePlan {
    /// `None` when the key could not be taken; such a plan matches nothing.
    key: Option<String>,
    pieces: Vec<TranscodePiece>,
    resume: Option<TranscodeResume>,
    opus_grids: Option<BTreeMap<usize, OpusGrid>>,
    confirmed_segments: u32,
    pass_resume: Option<PassResume>,
    pass_opus: BTreeMap<usize, PassOpus>,
    /// Where the run takes the decoders of a title only its worker has to
    /// start, for the worker to check.
    phases: Vec<PhaseCheck>,
    start: RunStart,
    remove: Vec<String>,
}

/// A start whose files must be read, with the queue lock released, before
/// it is decided: the job with its run counted, and its pass.
#[derive(Clone, Debug)]
pub(crate) struct ResumeWanted {
    pub job: TranscodeJob,
    pub pass: TranscodePass,
    pub ffmpeg: Option<WorkerFfmpeg>,
}

/// Whether `pass` is still to say if its source goes to film's rate.
fn film_rate_open(pass: &TranscodePass) -> bool {
    pass.video
        .as_ref()
        .and_then(|video| video.fields)
        .is_some_and(|fields| fields.film_rate_open())
}

/// BLAKE3 of everything a start is decided from: the job and its run, what
/// its ledger holds, and the basis. In memory only: it matches a plan read
/// for the job to the job as it stands.
#[expect(clippy::disallowed_methods, reason = "hashed")]
fn resume_key(
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(job.id.as_bytes());
    hasher.update(&job.run.to_le_bytes());
    // serde_json on purpose: hashed.
    hasher.update(&serde_json::to_vec(&job.ledger.pieces)?);
    hasher.update(b"\0");
    // serde_json on purpose: hashed.
    hasher.update(&serde_json::to_vec(&job.ledger.resume)?);
    hasher.update(b"\0");
    // serde_json on purpose: hashed.
    hasher.update(&serde_json::to_vec(&job.ledger.opus_grids)?);
    hasher.update(b"\0");
    if let Some(title) = worker_title(job) {
        // serde_json on purpose: hashed.
        hasher.update(&serde_json::to_vec(&title.phases)?);
        hasher.update(b"\0");
    }
    hasher.update(resume_basis(job, pass, ffmpeg)?.as_bytes());
    // The basis leaves out what samples found, and the start turns on it.
    hasher.update(&[u8::from(film_rate_open(pass))]);
    Ok(hasher.finalize().to_hex().to_string())
}

/// The key, or `None` when it cannot be taken: then no plan read earlier is
/// used, and the start is decided again.
fn resume_key_or_none(
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Option<String> {
    resume_key(job, pass, ffmpeg)
        .inspect_err(|error| {
            warn!(job_id = %job.id, run = job.run, %error, "a transcode run's start could not be keyed; it is decided again");
        })
        .ok()
}

impl TranscodeQueue {
    fn keep_resume_plan(&self, job_id: &str, plan: ResumePlan) {
        self.resume_plans
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .insert(job_id.to_string(), plan);
    }

    /// The plan read for this job, when it was read for the job as it
    /// stands; removed either way. No key matches no plan.
    fn take_resume_plan(&self, job_id: &str, key: Option<&str>) -> Option<ResumePlan> {
        self.resume_plans
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(job_id)
            .filter(|plan| key.is_some() && plan.key.as_deref() == key)
    }

    pub(super) fn prune_resume_plans(
        &self,
        open: &std::collections::HashMap<String, TranscodeJob>,
    ) {
        self.resume_plans
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .retain(|job_id, _| open.contains_key(job_id));
    }

    pub(super) fn want_resume(&self, wanted: ResumeWanted) {
        self.resume_wanted
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .push(wanted);
    }

    pub(super) fn take_resume_wanted(&self) -> Vec<ResumeWanted> {
        std::mem::take(
            &mut *self
                .resume_wanted
                .lock()
                .unwrap_or_else(|poison| poison.into_inner()),
        )
    }
}

impl AppUseCase {
    /// Read what a start needs with the queue lock released, and keep the
    /// start decided from it for the job's start under the lock.
    pub(super) async fn prepare_transcode_resume(&self, wanted: ResumeWanted) {
        let reader = Reader::Live(self.services.config.transcode_assembler.as_ref());
        let plan = plan_with(
            &reader,
            self.transcode_scratch(),
            &wanted.job,
            &wanted.pass,
            wanted.ffmpeg.as_ref(),
        )
        .await;
        self.transcode_queue()
            .keep_resume_plan(&wanted.job.id, plan);
    }

    /// Start the next run of the job `worker_id` holds at `run`, reading
    /// what its start needs with the queue lock released first. A job that
    /// changed meanwhile is read again; one that keeps changing goes back
    /// to the queue, whose dispatcher reads it.
    pub(super) async fn next_transcode_run_read(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
    ) -> AppResult<TranscodeRunAnswer> {
        let queue = self.transcode_queue();
        for _ in 0..3 {
            let wanted = {
                let mut state = queue.state.lock().await;
                self.load_transcode_queue(&mut state).await?;
                let Some(job) = state
                    .running_job(worker_id, job_id)
                    .filter(|job| job.run == run)
                    .cloned()
                else {
                    return Ok(TranscodeRunAnswer::Drop {
                        job_id: job_id.to_string(),
                    });
                };
                self.next_run_wanted(worker_id, job).await?
            };
            if let Some(wanted) = wanted {
                self.prepare_transcode_resume(wanted).await;
            }
            let mut state = queue.state.lock().await;
            self.load_transcode_queue(&mut state).await?;
            let Some(job) = state
                .running_job(worker_id, job_id)
                .filter(|job| job.run == run)
                .cloned()
            else {
                return Ok(TranscodeRunAnswer::Drop {
                    job_id: job_id.to_string(),
                });
            };
            if self.next_run_wanted(worker_id, job).await?.is_none() {
                return self.next_transcode_run(&mut state, worker_id, job_id).await;
            }
        }
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        self.next_transcode_run(&mut state, worker_id, job_id).await
    }

    /// What the next run of `job` on `worker_id` needs read before it
    /// starts; `None` when nothing does, or what was read still holds.
    async fn next_run_wanted(
        &self,
        worker_id: &str,
        mut job: TranscodeJob,
    ) -> AppResult<Option<ResumeWanted>> {
        let Some((mut pass, threads, check_in, _)) =
            self.transcode_pass_for(worker_id, &job).await?
        else {
            return Ok(None);
        };
        job.run += 1;
        super::super::plan::note_encoder(
            &mut job.plan,
            pass.video.as_ref().map(|video| video.encoder),
            Some(&check_in),
        );
        super::give_threads(&mut pass, &mut job, threads, Some(&check_in));
        let ffmpeg = Some(&check_in.ffmpeg);
        let key = resume_key_or_none(&job, &pass, ffmpeg);
        let held = key.is_some()
            && self
                .transcode_queue()
                .resume_plans
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .get(&job.id)
                .is_some_and(|plan| plan.key == key);
        if held
            || plan_offline(self.transcode_scratch(), &job, &pass, ffmpeg)
                .await
                .is_some()
        {
            return Ok(None);
        }
        Ok(Some(ResumeWanted {
            job,
            pass,
            ffmpeg: ffmpeg.cloned(),
        }))
    }
}

/// Give `pass` the start of run `job.run` (already counted), from what was
/// read for it with the queue lock released, or decided at once when it
/// reads nothing. `Err`: the start must be read first, and `job` and
/// `pass` are as they were.
pub(crate) async fn start_run(
    queue: &TranscodeQueue,
    scratch: Option<&Path>,
    job: &mut TranscodeJob,
    pass: &mut TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Result<RunStart, Box<ResumeWanted>> {
    let key = resume_key_or_none(job, pass, ffmpeg);
    let plan = match queue.take_resume_plan(&job.id, key.as_deref()) {
        Some(plan) => plan,
        None => match plan_offline(scratch, job, pass, ffmpeg).await {
            Some(plan) => plan,
            None => {
                return Err(Box::new(ResumeWanted {
                    job: job.clone(),
                    pass: pass.clone(),
                    ffmpeg: ffmpeg.cloned(),
                }));
            }
        },
    };
    Ok(apply_plan(scratch, job, pass, plan).await)
}

/// The start decided without reading anything; `None` when it needs reads.
async fn plan_offline(
    scratch: Option<&Path>,
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> Option<ResumePlan> {
    let reader = Reader::Offline(AtomicBool::new(false));
    let plan = plan_with(&reader, scratch, job, pass, ffmpeg).await;
    (!reader.asked()).then_some(plan)
}

async fn plan_with(
    reader: &Reader<'_>,
    scratch: Option<&Path>,
    job: &TranscodeJob,
    pass: &TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
) -> ResumePlan {
    let key = resume_key_or_none(job, pass, ffmpeg);
    let mut job = job.clone();
    let mut pass = pass.clone();
    let mut remove = Vec::new();
    let start = decide(reader, scratch, &mut job, &mut pass, ffmpeg, &mut remove).await;
    ResumePlan {
        key,
        pieces: job.ledger.pieces,
        resume: job.ledger.resume,
        opus_grids: job.ledger.opus_grids,
        confirmed_segments: job.confirmed_segments,
        pass_resume: pass.resume,
        pass_opus: pass.opus,
        phases: match pass.title {
            Some(PassTitle::Use(title)) => title.phases,
            Some(PassTitle::Build) | None => Vec::new(),
        },
        start,
        remove,
    }
}

/// Make `plan` the job's and the pass's, and delete what it drops.
async fn apply_plan(
    scratch: Option<&Path>,
    job: &mut TranscodeJob,
    pass: &mut TranscodePass,
    plan: ResumePlan,
) -> RunStart {
    for path in &plan.remove {
        remove_scratch_file(scratch, &job.id, path).await;
    }
    job.ledger.pieces = plan.pieces;
    job.ledger.resume = plan.resume;
    job.ledger.opus_grids = plan.opus_grids;
    job.confirmed_segments = plan.confirmed_segments;
    pass.resume = plan.pass_resume;
    pass.opus = plan.pass_opus;
    if let Some(title) = job
        .disc
        .as_mut()
        .and_then(|disc| disc.worker_title.as_mut())
    {
        title.ask(&plan.phases);
    }
    if let Some(PassTitle::Use(title)) = &mut pass.title {
        title.phases = plan.phases;
    }
    plan.start
}

/// Drop every piece the job holds.
fn drop_pieces(job: &mut TranscodeJob, remove: &mut Vec<String>) {
    remove.extend(job.ledger.pieces.drain(..).map(|piece| piece.path));
    job.confirmed_segments = job.ledger.video_segments(job.run).len() as u32;
}

/// Decide what run `job.run` (already counted) keeps of the job's stopped
/// runs and where it starts, and give `pass` that start; the files it
/// drops go to `remove`.
///
/// Kept: the video segments numbered from 0 with none missing, each from
/// the newest run that made it, and the side stream each stopped run left,
/// up to where every copied track in it can be continued. Everything else
/// the job held is deleted by its recorded path. All of it is dropped, and
/// the run starts over, when it was made with another pass, ffmpeg or
/// source than this run's. A disc job's copy pass keeps nothing, and so
/// does the pass in which a title's worker makes its file.
async fn decide(
    reader: &Reader<'_>,
    scratch: Option<&Path>,
    job: &mut TranscodeJob,
    pass: &mut TranscodePass,
    ffmpeg: Option<&WorkerFfmpeg>,
    remove: &mut Vec<String>,
) -> RunStart {
    let run = job.run;
    let prev = run.saturating_sub(1);
    let mut start = RunStart {
        kept_segments: 0,
        kept_sides: 0,
        resume: None,
        started_over: None,
    };
    pass.resume = None;
    pass.opus.clear();
    if let Some(PassTitle::Use(title)) = &mut pass.title {
        title.phases.clear();
    }
    // A basis that cannot be taken matches nothing held: the run starts over
    // and records no basis.
    let basis = resume_basis(job, pass, ffmpeg)
        .inspect_err(|error| {
            warn!(job_id = %job.id, run, %error, "a transcode run's resume basis could not be encoded; it starts over");
        })
        .ok();
    if job
        .ledger
        .resume
        .as_ref()
        .is_some_and(|prior| basis.as_deref() != Some(prior.basis.as_str()))
    {
        // Another source, perhaps: its streams are measured again.
        job.ledger.opus_grids = None;
    }
    let copies = pass.remux.is_some() || pass.builds_title();
    if !copies {
        let grids = opus_grids(reader, job, pass).await;
        pass.opus = grids
            .into_iter()
            .map(|(index, grid)| {
                (
                    index,
                    PassOpus {
                        grid,
                        trim_samples: None,
                        preroll_packets: 0,
                    },
                )
            })
            .collect();
    }
    if copies {
        // A DVD title keeps the pieces of the items it copied; the item this
        // run copies is copied from its start.
        let kept = job.disc.as_ref().map_or(0, |disc| disc.copied_items());
        let (keep, drop): (Vec<TranscodePiece>, Vec<TranscodePiece>) =
            std::mem::take(&mut job.ledger.pieces)
                .into_iter()
                .partition(|piece| piece.item.is_some_and(|item| (item as usize) < kept));
        remove.extend(drop.into_iter().map(|piece| piece.path));
        job.ledger.pieces = keep;
        job.confirmed_segments = 0;
        if let Some(root) = scratch {
            remove.push(
                side_part(root, &job.id, prev)
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        job.ledger.resume = None;
        return start;
    }
    let tracks = pass.tracks.len();
    let prior = job.ledger.resume.take();
    let fresh = |started_over| {
        basis.as_ref().map(|basis| TranscodeResume {
            basis: basis.clone(),
            run,
            starts: vec![None; tracks],
            cuts: Vec::new(),
            started_over,
        })
    };
    let Some(root) = scratch else {
        drop_pieces(job, remove);
        job.ledger.resume = fresh(None);
        return start;
    };
    let part = side_part(root, &job.id, prev);
    // Whether a run that said nothing gave the source film's rate is not
    // known, and this one may answer otherwise: nothing it left is joined.
    let open = film_rate_open(pass);
    let same = prior.as_ref().is_some_and(|prior| {
        !open && basis.as_deref() == Some(prior.basis.as_str()) && prior.starts.len() == tracks
    });
    if !same {
        let held = !job.ledger.pieces.is_empty();
        drop_pieces(job, remove);
        remove.push(part.to_string_lossy().into_owned());
        let started_over = (held && prior.is_some()).then(|| {
            start.started_over = Some(refusal::JobReason::ResumeSettingsChanged);
            info!(job_id = %job.id, run, reason = refusal::JobReason::ResumeSettingsChanged.code(), "a transcode run starts over: what the job held was made with other settings, another ffmpeg or another source");
            StartedOver {
                run,
                reason: refusal::JobReason::ResumeSettingsChanged.into(),
            }
        });
        job.ledger.resume = fresh(started_over.or(prior.and_then(|p| p.started_over)));
        return start;
    }
    let (Some(mut held), Some(basis)) = (prior, basis) else {
        return start;
    };

    // The side stream the previous run left, when it stopped before its end.
    if held.run == prev && prev > 0 {
        if let Some(cut) =
            adopt_cut_side(reader, root, job, pass, &held.starts, prev, &part, remove).await
        {
            held.cuts.push(cut);
        }
    } else {
        remove.push(part.to_string_lossy().into_owned());
    }

    // Video segments from 0 with none missing; any other is deleted.
    let mut chain: Vec<TranscodePiece> = Vec::new();
    for piece in job.ledger.held_segments() {
        if piece.segment != Some(chain.len() as u32) {
            break;
        }
        chain.push(piece.clone());
    }
    let mut times = None;
    while let Some(last) = chain.last() {
        match reader.segment_times(PathBuf::from(&last.path)).await {
            Ok(span) => {
                times = Some(span);
                break;
            }
            Err(failure) => {
                if reader.asked() {
                    break;
                }
                warn!(job_id = %job.id, path = %last.path, reason = failure.code.as_ref().map_or("", |reason| reason.code()), detail = %failure.detail, "a held transcode segment could not be read; it is made again");
                chain.pop();
            }
        }
    }
    let first_video_ts = match chain.first() {
        Some(_) if chain.len() == 1 => times.map(|span| span.first_ts),
        Some(first) => reader
            .segment_times(PathBuf::from(&first.path))
            .await
            .ok()
            .map(|span| span.first_ts),
        None => None,
    };

    // Pieces outside what is kept leave the ledger and the scratch.
    let kept_paths: HashSet<String> = chain
        .iter()
        .map(|piece| piece.path.clone())
        .chain(held.cuts.iter().filter_map(|cut| {
            job.ledger
                .pieces
                .iter()
                .find(|piece| piece.run == cut.run && piece.segment.is_none())
                .map(|piece| piece.path.clone())
        }))
        .collect();
    let (keep, drop): (Vec<TranscodePiece>, Vec<TranscodePiece>) =
        std::mem::take(&mut job.ledger.pieces)
            .into_iter()
            .partition(|piece| kept_paths.contains(&piece.path));
    remove.extend(drop.into_iter().map(|piece| piece.path));
    job.ledger.pieces = keep;
    held.cuts.retain(|cut| {
        job.ledger
            .pieces
            .iter()
            .any(|piece| piece.run == cut.run && piece.segment.is_none())
    });

    let kept_segments = chain.len() as u32;
    let held_video = times.map(|span| HeldVideo {
        segments: kept_segments,
        first_ts: first_video_ts.unwrap_or(span.first_ts),
        last_ts: span.last_ts,
    });
    let point = place_opus(reader, job, pass, held_video, &mut held.cuts).await;
    for index in 0..pass.tracks.len() {
        if starts_over(pass, index) && point.resume.is_some() {
            info!(job_id = %job.id, run, track = index, "an Opus track of a transcode run is made again from the source's start");
        }
    }
    let phases = asked_phases(job, pass, &point);
    pass.opus = point.opus;
    if let Some(PassTitle::Use(title)) = &mut pass.title {
        title.phases = phases;
    }
    let starts = point.starts;
    let held_any = point.resume.is_some();
    pass.resume = point.resume;
    start.resume = point.resume;
    start.kept_segments = kept_segments;
    start.kept_sides = held.cuts.len();
    job.confirmed_segments = kept_segments;
    job.ledger.resume = Some(TranscodeResume {
        basis,
        run,
        starts,
        cuts: held.cuts,
        started_over: held.started_over,
    });
    if held_any && !reader.asked() {
        info!(job_id = %job.id, run, kept_segments, kept_sides = start.kept_sides, seek_cs = start.resume.map_or(0, |r| r.seek_cs), "a transcode run goes on from what earlier runs finished");
    }
    start
}

/// Where the run starts, with each resumed Opus track's decoder placed on
/// the phase its source packets have near the seek.
async fn place_opus(
    reader: &Reader<'_>,
    job: &TranscodeJob,
    pass: &mut TranscodePass,
    video: Option<HeldVideo>,
    cuts: &mut [CutSide],
) -> ResumePoint {
    let placed = match worker_title(job) {
        Some(title) => place_opus_tracks(&title, &job.source_path, pass, video, cuts).await,
        None => place_opus_tracks(reader, &job.source_path, pass, video, cuts).await,
    };
    let (point, over) = placed;
    if !reader.asked() {
        for (index, failure) in over {
            info!(job_id = %job.id, run = job.run, track = index, reason = failure.code.as_ref().map_or("", |reason| reason.code()), detail = %failure.detail, "an Opus track of a transcode run is made again from the source's start: its source packets near where the run goes on lie on no one phase");
        }
    }
    point
}

/// Where a run that starts at `point` takes the decoder of each Opus track
/// it goes on with to start.
fn asked_phases(job: &TranscodeJob, pass: &TranscodePass, point: &ResumePoint) -> Vec<PhaseCheck> {
    let (Some(resume), Some(origin)) = (point.resume, point.origin_ms) else {
        return Vec::new();
    };
    // From the source's first packet the decoder starts where the track's
    // own grid was measured.
    if resume.seek_cs == 0 {
        return Vec::new();
    }
    point
        .opus
        .iter()
        .filter(|(_, entry)| entry.trim_samples.is_some())
        .filter_map(|(index, entry)| {
            let PlannedTrack::Opus { stream, .. } = pass.tracks.get(*index)? else {
                return None;
            };
            let ask = PhaseAsk {
                seek_ms: origin + i64::from(resume.seek_cs) * 10,
                seam_ms: point.starts.get(*index).copied().flatten()?.ts(),
                grid: *job.ledger.opus_grids.as_ref()?.get(index)?,
            };
            Some(phase_check(*stream, ask, entry.grid.key_offset))
        })
        .collect()
}

#[async_trait]
impl PhaseReader for &WorkerTitle {
    async fn phase(&self, _: PathBuf, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        WorkerTitle::phase(self, stream, ask)
    }
}

#[async_trait]
impl PhaseReader for Reader<'_> {
    async fn phase(&self, source: PathBuf, stream: u32, ask: PhaseAsk) -> Result<i64, PhaseMiss> {
        Reader::phase(self, source, stream, ask).await
    }
}

/// Keep the side stream run `prev` left at `part`, as far as it can be
/// continued, under its kept name; `None` when it holds nothing to keep.
#[allow(clippy::too_many_arguments)]
async fn adopt_cut_side(
    reader: &Reader<'_>,
    root: &Path,
    job: &mut TranscodeJob,
    pass: &TranscodePass,
    starts: &[Option<TrackMark>],
    prev: u32,
    part: &Path,
    remove: &mut Vec<String>,
) -> Option<CutSide> {
    let cut = cut_side_path(root, &job.id, prev);
    let cut_text = cut.to_string_lossy().into_owned();
    match reader.keep_cut(part, &cut).await {
        CutKept::Yes => {}
        CutKept::Missing => return None,
        CutKept::Failed => {
            warn!(job_id = %job.id, run = prev, "could not keep a stopped transcode run's side stream");
            remove.push(part.to_string_lossy().into_owned());
            return None;
        }
    }
    let ends = match reader.cut_side_ends(cut.clone(), starts.to_vec()).await {
        Ok(ends) => ends,
        Err(failure) => {
            warn!(job_id = %job.id, run = prev, reason = failure.code.as_ref().map_or("", |reason| reason.code()), detail = %failure.detail, "a stopped transcode run's side stream could not be read; its tracks are made again");
            remove.push(cut_text);
            return None;
        }
    };
    let mut track_ends = ends.ends;
    track_ends.resize(pass.tracks.len(), None);
    for (track, end) in track_ends.iter_mut().enumerate() {
        if starts_over(pass, track) {
            *end = None;
        }
    }
    let size = reader.size(&cut).await;
    if track_ends.iter().all(Option::is_none) || size.is_none() {
        remove.push(cut_text);
        return None;
    }
    job.ledger.pieces.retain(|piece| piece.path != cut_text);
    job.ledger.pieces.push(TranscodePiece {
        run: prev,
        segment: None,
        path: cut_text,
        size: size.unwrap_or_default(),
        crc: None,
        item: None,
        blake3: None,
    });
    Some(CutSide {
        run: prev,
        starts: starts.to_vec(),
        ends: track_ends,
        first_ts: ends.first_ts,
    })
}

/// The grid of the source stream of each Opus track of `pass`, measured
/// the first time a run of the job starts and kept on its ledger, so every
/// run is placed on the same one. A track whose grid cannot be measured is
/// left out, and is made again from the start in every run.
async fn opus_grids(
    reader: &Reader<'_>,
    job: &mut TranscodeJob,
    pass: &TranscodePass,
) -> BTreeMap<usize, OpusGrid> {
    if let Some(grids) = &job.ledger.opus_grids {
        return grids.clone();
    }
    let opus: Vec<(usize, u32)> = pass
        .tracks
        .iter()
        .enumerate()
        .filter_map(|(index, track)| match track {
            PlannedTrack::Opus { stream, .. } => Some((index, *stream)),
            _ => None,
        })
        .collect();
    let mut grids = BTreeMap::new();
    if opus.is_empty() {
        job.ledger.opus_grids = Some(grids.clone());
        return grids;
    }
    if pass.source_format != PlannedSourceFormat::Matroska {
        info!(job_id = %job.id, tracks = ?opus.iter().map(|(index, _)| *index).collect::<Vec<_>>(), "the Opus tracks of a transcode job are made again from the start after a stop: only a Matroska source's audio packets are read for where a decoder can start");
        job.ledger.opus_grids = Some(grids.clone());
        return grids;
    }
    for (index, stream) in opus {
        let measured = match worker_title(job) {
            Some(title) => title.grid(stream),
            None => reader.grid(PathBuf::from(&job.source_path), stream).await,
        };
        match measured {
            Ok(grid) => {
                grids.insert(index, grid);
            }
            Err(failure) => {
                if reader.asked() {
                    break;
                }
                info!(job_id = %job.id, track = index, stream, reason = failure.code.as_ref().map_or("", |reason| reason.code()), detail = %failure.detail, "an Opus track of a transcode job is made again from the start after a stop: its source stream's packets give no place a decoder can start");
            }
        }
    }
    job.ledger.opus_grids = Some(grids.clone());
    grids
}

/// The side streams a finished job joins, in order: each kept stopped
/// run's, then the finished run's.
pub(crate) fn assembly_sides(job: &TranscodeJob) -> Vec<AssemblySide> {
    let tracks = job.plan.tracks.len();
    let side_of = |run: u32| {
        job.ledger
            .pieces
            .iter()
            .find(|piece| piece.run == run && piece.segment.is_none())
            .map(|piece| PathBuf::from(&piece.path))
    };
    let Some(resume) = job
        .ledger
        .resume
        .as_ref()
        .filter(|resume| resume.run == job.run)
    else {
        return side_of(job.run)
            .map(|path| AssemblySide::whole(path, tracks as u32))
            .into_iter()
            .collect();
    };
    let mut sides: Vec<AssemblySide> = resume
        .cuts
        .iter()
        .filter_map(|cut| {
            Some(AssemblySide {
                path: side_of(cut.run)?,
                tracks: (0..tracks)
                    .map(|track| AssemblySideTrack {
                        start: cut.starts.get(track).copied().flatten(),
                        end: match cut.ends.get(track).copied().flatten() {
                            Some(end) => AssemblySideEnd::Before(end),
                            None => AssemblySideEnd::Nothing,
                        },
                    })
                    .collect(),
            })
        })
        .collect();
    if let Some(path) = side_of(job.run) {
        sides.push(AssemblySide {
            path,
            tracks: (0..tracks)
                .map(|track| AssemblySideTrack {
                    start: resume.starts.get(track).copied().flatten(),
                    end: AssemblySideEnd::All,
                })
                .collect(),
        });
    }
    sides
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(key: &str) -> ResumePlan {
        ResumePlan {
            key: Some(key.to_string()),
            pieces: Vec::new(),
            resume: None,
            opus_grids: None,
            phases: Vec::new(),
            confirmed_segments: 3,
            pass_resume: None,
            pass_opus: BTreeMap::new(),
            start: RunStart {
                kept_segments: 3,
                kept_sides: 0,
                resume: None,
                started_over: None,
            },
            remove: Vec::new(),
        }
    }

    #[test]
    fn a_start_read_for_a_job_as_it_stood_is_used_only_while_it_still_stands() {
        let queue = TranscodeQueue::default();
        queue.keep_resume_plan("job-a", plan("run-2"));
        assert!(queue.take_resume_plan("job-a", Some("run-3")).is_none());
        // A plan for another start is dropped, not kept for later.
        assert!(queue.take_resume_plan("job-a", Some("run-2")).is_none());
        queue.keep_resume_plan("job-a", plan("run-3"));
        let taken = queue
            .take_resume_plan("job-a", Some("run-3"))
            .expect("the plan read");
        assert_eq!(taken.start.kept_segments, 3);
        assert!(queue.take_resume_plan("job-a", Some("run-3")).is_none());
    }

    /// A start whose key could not be taken uses no plan read earlier, and
    /// a plan stored without a key matches nothing.
    #[test]
    fn a_start_without_a_key_takes_no_plan() {
        let queue = TranscodeQueue::default();
        queue.keep_resume_plan("job-a", plan("run-3"));
        assert!(queue.take_resume_plan("job-a", None).is_none());
        let mut keyless = plan("run-3");
        keyless.key = None;
        queue.keep_resume_plan("job-a", keyless);
        assert!(queue.take_resume_plan("job-a", None).is_none());
    }

    /// The basis is stored with what a job holds and compared on its next
    /// run; its encoding is pinned, with and without the executor's ffmpeg
    /// and with each of the ffmpeg's optional parts both ways.
    /// What a run's own samples found does not part it from the runs that
    /// repeat it; whether a run was asked for film's rate does.
    #[test]
    fn a_found_field_treatment_does_not_change_the_basis() {
        use super::super::super::plan::{FieldTreatment, FoundFields, PlannedFields};
        use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
        let basis = |film_rate, found| {
            let mut pass = crate::transcoding::jobs::pass_spec::tests::pass(
                super::super::super::plan::PlannedEncoder::SvtAv1,
            );
            pass.video.as_mut().expect("encoded").fields = Some(PlannedFields {
                film_rate,
                found,
                ..PlannedFields::sampled(1_331_500_000)
            });
            resume_basis_of("/media/Source Film (2001).mkv", 1, None, &pass, None).unwrap()
        };
        let found = Some(FoundFields {
            class: FieldsOutcome::SoftTelecine,
            treatment: FieldTreatment::FilmRate { first_frame_us: 7 },
            film_rate: Some(FilmRateOutcome::Applied),
        });
        assert_eq!(basis(true, None), basis(true, found));
        assert_ne!(basis(true, None), basis(false, None));
    }

    #[test]
    fn resume_basis_is_pinned() {
        use crate::transcoding::workers::ffmpeg::FfmpegRelease;

        let pass = crate::transcoding::jobs::pass_spec::tests::pass(
            super::super::super::plan::PlannedEncoder::SvtAv1,
        );
        assert_eq!(
            String::from_utf8(serde_json::to_vec(&pass).unwrap()).unwrap(),
            r#"{"source_format":"mov","video":{"encoder":"svt_av1","rate":{"kind":"crf","value":30},"preset":{"kind":"svt_av1","level":6},"film_grain":8,"key_interval":240,"colour":{"primaries":"bt2020","transfer":"smpte2084","matrix":"bt2020_nc","range":"tv"},"hdr":{"mastering":null,"content_light":[1000,400]},"bit_depth":"ten","stream":0},"tracks":[{"kind":"copy","stream":2},{"kind":"opus","stream":1,"channels":6,"bits_per_second":256000}],"attachments":true}"#
        );
        let mut started = pass.clone();
        started.threads = Some(12);
        let full = WorkerFfmpeg {
            release: Some(FfmpegRelease::new(7, 1)),
            fork_level: Some(3),
            source: FfmpegSource::Bundled,
            ..WorkerFfmpeg::default()
        };
        let bare = WorkerFfmpeg {
            release: None,
            fork_level: None,
            source: FfmpegSource::Unknown,
            ..WorkerFfmpeg::default()
        };
        assert_eq!(
            ffmpeg_basis(&full),
            "Some(FfmpegRelease { major: 7, minor: 1 })/Some(3)/Bundled"
        );
        assert_eq!(ffmpeg_basis(&bare), "None/None/Unknown");
        for (source, token) in [
            (FfmpegSource::Bundled, "Bundled"),
            (FfmpegSource::Operator, "Operator"),
            (FfmpegSource::Path, "Path"),
            (FfmpegSource::Jellyfin, "Jellyfin"),
            (FfmpegSource::Unknown, "Unknown"),
        ] {
            let ffmpeg = WorkerFfmpeg {
                source,
                ..full.clone()
            };
            assert_eq!(
                ffmpeg_basis(&ffmpeg),
                format!("Some(FfmpegRelease {{ major: 7, minor: 1 }})/Some(3)/{token}")
            );
        }
        let source = "/media/Source Film (2001).mkv";
        let basis = |pass: &TranscodePass, ffmpeg| {
            resume_basis_of(source, 12_345_678_901, None, pass, ffmpeg).unwrap()
        };
        assert_eq!(
            basis(&pass, Some(&full)),
            "afd8e7cde89a8785a121aa99ea9326a47651b66ce557499f2ab9123373b5c400"
        );
        assert_eq!(
            basis(&pass, Some(&bare)),
            "b3abcca593a161bb611be2031a9af852f2b976120664916f067a33afb5b2d9f2"
        );
        assert_eq!(
            basis(&pass, None),
            "5eb8bdf5018c394da9c891758afd3857b9036eed28884764308307eec5c086eb"
        );
        // Where the run starts and its thread count are not part of it.
        assert_eq!(basis(&started, Some(&full)), basis(&pass, Some(&full)));
    }
}
