//! A comparison of a profile's encode with its source: a machine copies a
//! stretch of a library file's video as it is, encodes that copy with the
//! profile as a job would, and sends both back. The browser plays the two
//! side by side.
//!
//! A comparison runs as a job the queue does not hold: its id is
//! [`COMPARE_PREFIX`] and a UUID, it is leased to its worker over the link
//! as a job is, and it reads its source the way a job on that machine does.
//! It holds its machine's trial slot while it runs, so no job and no test
//! start there meanwhile.
//!
//! Each user has at most one comparison, kept in memory: a new one replaces
//! it. Its two files live in its own folder in Scryer's transcode scratch,
//! under names Scryer builds, and are removed [`KEPT_FOR`] after it ends,
//! when it is replaced, and at start-up.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use scryer_transcode_command::compare::{
    COMPARE_WALL_SECONDS, Compare, CompareCodec, MAX_COMPARE_US,
};
use scryer_transcode_link::api::Target;
use tracing::{debug, info, warn};

use crate::disk::{Disk, Remove};
use crate::reason_codes::StoredReason;
use crate::transcode_profiles::arguments_test::{TestMachine, refusal, unavailable_refusal};
use crate::transcode_profiles::{TranscodeLevel, TranscodeProfile, TranscodeProfileDraft};
use crate::transcoding::jobs::executor_ref;
use crate::transcoding::jobs::refusal::PassEndCode;
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassGuard, TranscodePassOutcome, TranscodeRunAnswer,
    TranscodeSource, inside_transcode_scratch, pass_spec, plan,
};
use crate::transcoding::local_ffmpeg;
use crate::transcoding::storage_mappings::{self, MappedSource};
use crate::transcoding::trials::{TrialSlot, TrialUnavailable};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The start of every comparison's id, and of its scratch folder's name.
pub const COMPARE_PREFIX: &str = "compare-";
/// How long a comparison copies and encodes.
pub const COMPARE_LENGTH_US: u64 = 30_000_000;
/// How long a comparison's files are kept after it ends.
pub const KEPT_FOR: Duration = Duration::from_secs(60 * 60);
/// How long a comparison may run before it is stopped: the worker's own
/// limit for one, and a minute for its uploads and its end to arrive.
pub const COMPARE_DEADLINE: Duration = Duration::from_secs(COMPARE_WALL_SECONDS + 60);
/// The most a comparison's two files may hold together, whatever its
/// source's size.
pub const COMPARE_OUTPUT_BUDGET: u64 = 4 << 30;
/// The run every comparison is: it has no other.
pub const COMPARE_RUN: u32 = 1;
/// Longest error text a failed comparison keeps.
const MAX_DETAIL: usize = 4096;

const _: () = assert!(COMPARE_LENGTH_US <= MAX_COMPARE_US);

/// Whether `job_id` names a comparison: [`COMPARE_PREFIX`] and a UUID.
pub fn is_compare_job(job_id: &str) -> bool {
    job_id
        .strip_prefix(COMPARE_PREFIX)
        .is_some_and(|rest| uuid::Uuid::try_parse(rest).is_ok())
}

/// The two files of a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompareHalf {
    /// The stretch of the source, copied as it is.
    Source,
    /// The copy, encoded with the profile.
    Encode,
}

impl CompareHalf {
    /// The half an upload target is, when it is one.
    pub fn of_target(target: Target) -> Option<Self> {
        match target {
            Target::CompareSource { .. } => Some(Self::Source),
            Target::CompareEncode { .. } => Some(Self::Encode),
            _ => None,
        }
    }

    /// The name of the half's file in its comparison's folder.
    pub fn file_name(self) -> String {
        format!("{}.mp4", self.target().name())
    }

    fn target(self) -> Target {
        match self {
            Self::Source => Target::CompareSource { run: COMPARE_RUN },
            Self::Encode => Target::CompareEncode { run: COMPARE_RUN },
        }
    }
}

/// Every name Scryer builds in a comparison's folder: each half's upload
/// and its finished file. Only these are ever removed.
fn built_names() -> Vec<String> {
    [CompareHalf::Source, CompareHalf::Encode]
        .into_iter()
        .flat_map(|half| {
            let name = half.target().name();
            [format!("{name}.part"), format!("{name}.mp4")]
        })
        .collect()
}

/// What the operator asks to compare.
#[derive(Clone, Debug, PartialEq)]
pub struct ComparisonRequest {
    pub media_file_id: String,
    /// The profile's settings as the operator has them, saved or not.
    pub profile: TranscodeProfileDraft,
    /// Where the stretch starts, in seconds from the source's start.
    pub start_seconds: f64,
    pub machine: TestMachine,
}

/// Where a comparison stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonState {
    Running,
    Ready,
    Failed,
}

/// A comparison as the client is told it.
#[derive(Clone, Debug, PartialEq)]
pub struct TranscodeComparison {
    pub id: String,
    pub state: ComparisonState,
    /// Where the stretch was asked to start, in seconds.
    pub start_seconds: f64,
    /// How long the stretch is, in seconds.
    pub length_seconds: f64,
    /// How much of the stretch the encode has got through, in seconds.
    pub encoded_seconds: f64,
    pub source_bytes: Option<u64>,
    pub encode_bytes: Option<u64>,
    /// Why a comparison failed.
    pub reason: Option<ComparisonReason>,
    /// What the worker said of a failure, for people.
    pub error_output: Option<String>,
}

#[derive(Clone, Debug)]
struct HalfFile {
    path: PathBuf,
    size: u64,
}

struct Comparison {
    id: String,
    worker_id: String,
    start_seconds: f64,
    length_us: u64,
    /// The furthest output time the worker has reported for the encode.
    encoded_us: u64,
    state: ComparisonState,
    halves: HashMap<CompareHalf, HalfFile>,
    reason: Option<ComparisonReason>,
    error_output: Option<String>,
    /// The worker held while the comparison runs.
    slot: Option<TrialSlot>,
    /// The task that ends the comparison at its deadline while it runs, or
    /// removes it once it has been kept long enough. It goes with the
    /// comparison: replacing or removing the comparison stops it.
    timer: Option<OwnedTimer>,
}

/// A timer task the comparison store owns: dropping it stops the task.
struct OwnedTimer(Option<tokio::task::AbortHandle>);

impl OwnedTimer {
    /// Let the task run on without its owner, for the task itself, which
    /// removes the comparison that owns it.
    fn disarm(mut self) {
        self.0 = None;
    }
}

impl Drop for OwnedTimer {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            handle.abort();
        }
    }
}

impl Comparison {
    fn view(&self) -> TranscodeComparison {
        TranscodeComparison {
            id: self.id.clone(),
            state: self.state,
            start_seconds: self.start_seconds,
            length_seconds: self.length_us as f64 / 1_000_000.0,
            encoded_seconds: self.encoded_us.min(self.length_us) as f64 / 1_000_000.0,
            source_bytes: self.halves.get(&CompareHalf::Source).map(|half| half.size),
            encode_bytes: self.halves.get(&CompareHalf::Encode).map(|half| half.size),
            reason: self.reason.clone(),
            error_output: self.error_output.clone(),
        }
    }
}

#[derive(Default)]
struct Inner {
    /// Each user's comparison, by user id.
    by_user: HashMap<String, Comparison>,
    /// The user each comparison is of, by comparison id.
    users: HashMap<String, String>,
}

/// Every user's comparison, in memory.
#[derive(Default)]
pub struct Comparisons {
    inner: Mutex<Inner>,
}

/// Why a comparison failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComparisonReason {
    /// A condition of the area.
    Test(refusal::ArgumentsTestReason),
    /// How its pass ended on the worker.
    PassEnd(StoredReason<PassEndCode>),
    /// The guard of the command builder that refused its pass, as the worker
    /// named it.
    Guard(TranscodePassGuard),
}

impl ComparisonReason {
    /// The stable code clients read.
    pub fn code(&self) -> &str {
        match self {
            Self::Test(reason) => reason.code(),
            Self::PassEnd(end) => end.code(),
            Self::Guard(guard) => guard.code(),
        }
    }
}

/// How a comparison ended, as it is recorded.
enum Ending {
    Ready,
    Failed {
        reason: ComparisonReason,
        error_output: Option<String>,
    },
}

impl Comparisons {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Put `comparison` in as its user's, and return the one it replaces.
    fn replace(&self, user_id: &str, comparison: Comparison) -> Option<Comparison> {
        let mut inner = self.lock();
        inner
            .users
            .insert(comparison.id.clone(), user_id.to_string());
        let old = inner.by_user.insert(user_id.to_string(), comparison);
        if let Some(old) = &old {
            inner.users.remove(&old.id);
        }
        old
    }

    /// Take the comparison `id` out, whatever its state.
    fn take(&self, id: &str) -> Option<Comparison> {
        let mut inner = self.lock();
        let user = inner.users.remove(id)?;
        inner.by_user.remove(&user)
    }

    /// Take the user's comparison out while it still runs: the one `id`
    /// names, or whichever it has when `id` is `None`.
    fn take_running(&self, user_id: &str, id: Option<&str>) -> Option<Comparison> {
        let mut inner = self.lock();
        let running = inner.by_user.get(user_id).is_some_and(|comparison| {
            comparison.state == ComparisonState::Running && id.is_none_or(|id| comparison.id == id)
        });
        if !running {
            return None;
        }
        let comparison = inner.by_user.remove(user_id)?;
        inner.users.remove(&comparison.id);
        Some(comparison)
    }

    fn worker_of(&self, id: &str) -> Option<String> {
        let inner = self.lock();
        let user = inner.users.get(id)?;
        inner
            .by_user
            .get(user)
            .map(|comparison| comparison.worker_id.clone())
    }

    /// Give the comparison `id` the timer task `handle`, stopping the one it
    /// had. With `while_running`, only a comparison still running takes it.
    /// A timer no comparison takes is stopped at once.
    fn set_timer(&self, id: &str, handle: tokio::task::AbortHandle, while_running: bool) {
        let timer = OwnedTimer(Some(handle));
        let mut inner = self.lock();
        let Some(user) = inner.users.get(id).cloned() else {
            return;
        };
        if let Some(comparison) = inner
            .by_user
            .get_mut(&user)
            .filter(|comparison| !while_running || comparison.state == ComparisonState::Running)
        {
            comparison.timer = Some(timer);
        }
    }

    /// Stop every comparison's timer task, for shutdown.
    pub(crate) fn stop_timers(&self) {
        let mut inner = self.lock();
        for comparison in inner.by_user.values_mut() {
            comparison.timer = None;
        }
    }

    fn view_of(&self, user_id: &str) -> Option<TranscodeComparison> {
        self.lock().by_user.get(user_id).map(Comparison::view)
    }

    /// Record how far the running comparison `id` has encoded, when
    /// `worker_id` runs it and `run` is its pass. It only moves forward.
    fn encoded(&self, worker_id: &str, id: &str, run: u32, encoded_us: u64) {
        if run != COMPARE_RUN {
            return;
        }
        self.with_running(worker_id, id, |comparison| {
            comparison.encoded_us = comparison.encoded_us.max(encoded_us);
        });
    }

    /// Run `change` on the running comparison `id` that `worker_id` runs.
    fn with_running<T>(
        &self,
        worker_id: &str,
        id: &str,
        change: impl FnOnce(&mut Comparison) -> T,
    ) -> Option<T> {
        let mut inner = self.lock();
        let user = inner.users.get(id)?.clone();
        inner
            .by_user
            .get_mut(&user)
            .filter(|comparison| {
                comparison.worker_id == worker_id && comparison.state == ComparisonState::Running
            })
            .map(change)
    }

    /// End the running comparison `id`; its worker is let go. Returns
    /// whether it was running.
    fn end(&self, worker_id: Option<&str>, id: &str, ending: Ending) -> bool {
        let mut inner = self.lock();
        let Some(user) = inner.users.get(id).cloned() else {
            return false;
        };
        let Some(comparison) = inner.by_user.get_mut(&user).filter(|comparison| {
            comparison.state == ComparisonState::Running
                && worker_id.is_none_or(|worker| comparison.worker_id == worker)
        }) else {
            return false;
        };
        match ending {
            Ending::Ready => comparison.state = ComparisonState::Ready,
            Ending::Failed {
                reason,
                error_output,
            } => {
                comparison.state = ComparisonState::Failed;
                comparison.reason = Some(reason);
                comparison.error_output = error_output;
            }
        }
        comparison.slot = None;
        true
    }

    /// The file of `half` of the user's comparison `id`, once it is ready.
    fn ready_file(&self, user_id: &str, id: &str, half: CompareHalf) -> Option<(PathBuf, u64)> {
        self.lock()
            .by_user
            .get(user_id)
            .filter(|comparison| comparison.id == id && comparison.state == ComparisonState::Ready)
            .and_then(|comparison| comparison.halves.get(&half))
            .map(|file| (file.path.clone(), file.size))
    }
}

/// What a worker's pass end makes of a comparison.
fn ending_of(end: &TranscodePassEnd, both_halves: bool) -> Ending {
    let detail = || {
        let detail = end.detail.trim();
        (!detail.is_empty()).then(|| bounded(detail))
    };
    match end.outcome {
        TranscodePassOutcome::Done if both_halves => Ending::Ready,
        TranscodePassOutcome::Done => Ending::Failed {
            reason: ComparisonReason::Test(refusal::ArgumentsTestReason::NoAnswer),
            error_output: None,
        },
        TranscodePassOutcome::Refused => Ending::Failed {
            reason: end.guard.clone().map_or_else(
                || ComparisonReason::PassEnd(end.code.into()),
                ComparisonReason::Guard,
            ),
            error_output: detail(),
        },
        TranscodePassOutcome::NotHeld | TranscodePassOutcome::Cancelled => Ending::Failed {
            reason: ComparisonReason::Test(refusal::ArgumentsTestReason::ConnectionLost),
            error_output: None,
        },
        TranscodePassOutcome::MappedReadFailed
        | TranscodePassOutcome::CopyLost(_)
        | TranscodePassOutcome::TitleChanged
        | TranscodePassOutcome::TitleNoRoom
        | TranscodePassOutcome::TitleJoinFailed(_)
        | TranscodePassOutcome::AudioPhase
        | TranscodePassOutcome::Failed => Ending::Failed {
            reason: ComparisonReason::PassEnd(end.code.into()),
            error_output: detail(),
        },
    }
}

fn bounded(text: &str) -> String {
    if text.len() <= MAX_DETAIL {
        return text.to_string();
    }
    let mut end = MAX_DETAIL;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// The codec a comparison copies, when a browser plays it.
fn compare_codec(codec: Option<&scryer_media_types::Codec>) -> Option<CompareCodec> {
    use scryer_media_types::Codec;
    match codec? {
        Codec::H264 => Some(CompareCodec::H264),
        Codec::Hevc => Some(CompareCodec::Hevc),
        Codec::Av1 => Some(CompareCodec::Av1),
        Codec::Vp9 => Some(CompareCodec::Vp9),
        _ => None,
    }
}

/// A job's pass for the worker, made a comparison: the video alone, from
/// `seek_cs`, for `length_us`, into two MP4 files.
pub fn compare_spec(
    mut spec: scryer_transcode_command::PassSpec,
    seek_cs: u32,
    length_us: u64,
    source_codec: CompareCodec,
) -> scryer_transcode_command::PassSpec {
    spec.kind = scryer_transcode_command::PassKind::Compare;
    // A job's pass always carries its file source.
    if let Some(source) = spec.source.as_mut() {
        source.seek_cs = seek_cs;
    }
    spec.tracks.clear();
    spec.attachments = false;
    spec.covers = false;
    spec.audio_arguments.clear();
    spec.length_us = Some(length_us);
    spec.compare = Some(Compare { source_codec });
    if let Some(video) = spec.video.as_mut() {
        video.trim_us = None;
        video.key_frames_us.clear();
        video.cuts_us.clear();
        video.first_segment = 0;
        video.cut_every_us = None;
    }
    spec
}

/// What a comparison's worker is given: the comparison as a job, its pass,
/// and the source as that worker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct CompareStart {
    pub job_id: String,
    pub source: TranscodeSource,
    pub spec: scryer_transcode_command::PassSpec,
    pub mapped: Option<MappedSource>,
    /// The most its uploads may hold together.
    pub output_budget: u64,
}

/// Remove a comparison's files and its folder, by the names Scryer builds.
/// Anything else in the folder is left, and so is the folder then.
async fn remove_comparison_files(scratch: Option<&Path>, id: &str) {
    let Some(scratch) = scratch else {
        return;
    };
    if !is_compare_job(id) {
        return;
    }
    let folder = scratch.join(id);
    if !inside_transcode_scratch(scratch, &folder) {
        return;
    }
    let disk = Disk::process();
    for name in built_names() {
        if let Err(error) = disk.remove(folder.join(&name), Remove::File).await {
            warn!(comparison = id, file = %name, reason = error.reason(), error = %error, "could not remove a comparison's file");
        }
    }
    if let Err(error) = disk.remove(&folder, Remove::EmptyDir).await {
        debug!(comparison = id, reason = error.reason(), error = %error, "kept a comparison's folder");
    }
}

/// Remove the comparison folders an earlier run of Scryer left in
/// `scratch`: each folder named as a comparison, by the names Scryer builds
/// in it.
pub async fn sweep_comparisons(scratch: &Path) {
    let listed = match Disk::process().list(scratch).await {
        Ok(listed) => listed,
        Err(error) => {
            debug!(reason = error.reason(), error = %error, "could not list the transcode scratch for comparisons");
            return;
        }
    };
    for entry in listed {
        let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if is_compare_job(name) {
            remove_comparison_files(Some(scratch), name).await;
        }
    }
}

impl AppUseCase {
    /// Start a comparison of `request`'s profile on its file, replacing the
    /// actor's last one. Returns once its worker has it; its end is read
    /// with [`Self::transcode_comparison`].
    pub async fn start_transcode_comparison(
        &self,
        actor: &User,
        request: ComparisonRequest,
    ) -> AppResult<TranscodeComparison> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.ensure_transcoding_allowed()?;
        let worker_id = match &request.machine {
            TestMachine::RemoteWorker(worker_id) => worker_id.clone(),
            TestMachine::ScryerFfmpeg => local_ffmpeg::LOCAL_EXECUTOR_ID.to_string(),
            // An SSH host runs the worker Scryer starts there.
            TestMachine::SshHost(host_id) if host_id.is_empty() => String::new(),
            TestMachine::SshHost(host_id) => crate::transcoding::ssh_workers::executor_id(host_id),
        };
        if worker_id.is_empty() {
            return Err(unavailable_refusal(TrialUnavailable::UnknownWorker));
        }
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&request.media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::transcoding::jobs::refusal::JobReason::MediaFileNotFound,
                    format!("media file {}", request.media_file_id),
                )
            })?;
        // A file of a facet turned off for the instance is frozen: no
        // encode starts for it, as no job is queued for it.
        let facet = self
            .services
            .catalog
            .titles
            .list_title_content_signals(std::slice::from_ref(&file.title_id))
            .await?
            .into_iter()
            .next()
            .map(|signals| signals.facet);
        if let Some(facet) = &facet {
            self.ensure_facet_enabled(facet, "Transcoding a file")
                .await?;
        }
        // The settings are checked as a save checks them, and nothing is
        // stored: the comparison is of the form as it stands.
        let draft = request.profile.clone().normalized();
        draft.validate_settings()?;
        if draft.level == Some(TranscodeLevel::Expert) {
            self.ensure_may_write_expert_arguments(actor).await?;
        }
        let now = chrono::Utc::now();
        let profile = TranscodeProfile {
            id: String::new(),
            name: draft.name,
            kind: draft.kind,
            level: draft.level,
            video: draft.video,
            audio: draft.audio,
            expert: draft.expert,
            revision: 0,
            created_at: now,
            updated_at: now,
        };
        if plan::changes_nothing(&profile) {
            return Err(no_video_encode());
        }
        let (file, planned) = self
            .plan_from_current_analysis(file, &profile, |file| {
                plan::compose_file(&profile, file, &[])
            })
            .await?;
        let Some(planned_video) = planned.video.as_ref() else {
            return Err(no_video_encode());
        };
        // The stream the job's pass encodes, which the copy carries too.
        let video = usize::try_from(planned_video.stream)
            .ok()
            .and_then(|index| file.analysis_details.streams.get(index));
        let codec = video.and_then(|stream| stream.codec.as_ref());
        let Some(source_codec) = compare_codec(codec) else {
            return Err(AppError::validation_refused_with_facts(
                refusal::ArgumentsTestReason::SourceNotPlayable,
                "The source video's codec is not one a comparison shows.",
                vec![RefusalFact::new(
                    refusal::CODEC_FACT,
                    codec.map_or("none", |codec| codec.as_str()),
                )],
            ));
        };
        if let Some(profile) = video
            .and_then(|stream| stream.metadata.hdr.dovi.as_ref())
            .and_then(|dovi| dovi.profile)
            .filter(|profile| matches!(*profile, 5 | 7))
        {
            return Err(AppError::validation_refused_with_facts(
                refusal::ArgumentsTestReason::SourceDolbyVision,
                "A comparison does not show Dolby Vision of this profile.",
                vec![RefusalFact::new(refusal::PROFILE_FACT, profile.to_string())],
            ));
        }
        let start_us = start_us(request.start_seconds, planned.duration_us)?;
        let length_us = planned.duration_us.map_or(COMPARE_LENGTH_US, |duration| {
            duration.saturating_sub(start_us).min(COMPARE_LENGTH_US)
        });

        // The machine: known, connected, and reading the comparison's pass.
        let Some(worker) = self
            .services
            .config
            .transcode_workers
            .get(&worker_id)
            .await?
            .filter(|worker| worker.revoked_at.is_none())
        else {
            return Err(unavailable_refusal(TrialUnavailable::UnknownWorker));
        };
        let connections = self.services.config.transcode_worker_connections.clone();
        if !connections.live().contains_key(&worker_id) {
            return Err(unavailable_refusal(TrialUnavailable::NotConnected));
        }
        // A machine paused where it stands takes no pass.
        if self.transcode_worker_paused(&worker_id) {
            return Err(unavailable_refusal(TrialUnavailable::BusyWithJob));
        }
        let Some(check_in) = worker.check_in.as_ref() else {
            return Err(unavailable_refusal(TrialUnavailable::NotConnected));
        };
        let depths = self
            .transcode_queue()
            .encoder_depths(&worker_id)
            .unwrap_or_default();
        let Some(encoder) = plan::choose_encoder(&planned, check_in, Some(depths.as_ref())) else {
            return Err(AppError::validation_refused(
                refusal::ArgumentsTestReason::MachineCannotEncode,
                "The machine has no encoder that runs the profile's video.",
            ));
        };
        let mut pass = plan::resolve_on(&planned, encoder, check_in);
        if let Some(video) = pass.video.as_mut() {
            video.fields = video.fields.and_then(|fields| fields.for_comparison());
        }
        pass.with_threads(worker.cpu_threads, check_in);
        let spec = compare_spec(
            pass_spec::pass_spec(&pass),
            u32::try_from(start_us / 10_000).map_err(|_| out_of_range(planned.duration_us))?,
            length_us,
            source_codec,
        );
        let read = pass_spec::fields_of(&spec).is_some_and(|fields| {
            fields
                .into_iter()
                .all(|field| plan::reads_field(check_in, field))
        });
        if !read {
            return Err(unavailable_refusal(TrialUnavailable::TooOld));
        }

        let source = TranscodeSource::File {
            path: crate::stored_paths::stored_path_to_path_buf(&file.file_path),
            size: u64::try_from(file.size_bytes).unwrap_or(0),
        };
        let mapped = self.comparison_mapped_source(&worker_id, &source).await;
        // The actor's own comparison that still runs is stopped for this
        // one. On the same machine this one takes over its hold, so no job
        // is given to the machine between the two.
        let queue = self.transcode_queue();
        let mut held = None;
        if let Some(mut running) = queue.compares.take_running(&actor.id, None) {
            if running.worker_id == worker_id {
                held = running.slot.take();
            }
            self.drop_comparison(running).await;
        }
        let slot = match held {
            Some(slot) => slot,
            None => self
                .hold_transcode_trial_slot(&worker_id)
                .await
                .map_err(unavailable_refusal)?,
        };
        let id = format!("{COMPARE_PREFIX}{}", uuid::Uuid::new_v4());
        let comparison = Comparison {
            id: id.clone(),
            worker_id: worker_id.clone(),
            start_seconds: request.start_seconds,
            length_us,
            encoded_us: 0,
            state: ComparisonState::Running,
            halves: HashMap::new(),
            reason: None,
            error_output: None,
            slot: Some(slot),
            timer: None,
        };
        let view = comparison.view();
        if let Some(old) = queue.compares.replace(&actor.id, comparison) {
            self.drop_comparison(old).await;
        }
        let start = CompareStart {
            job_id: id.clone(),
            output_budget: source.size().saturating_mul(2).min(COMPARE_OUTPUT_BUDGET),
            source,
            spec,
            mapped,
        };
        info!(worker_id = %worker_id, comparison = %id, "pushing a comparison to a transcode worker");
        if !connections.start_transcode_compare(&worker_id, &start) {
            if let Some(taken) = queue.compares.take(&id) {
                self.drop_comparison(taken).await;
            }
            return Err(unavailable_refusal(TrialUnavailable::NotConnected));
        }
        let app = self.clone();
        let timed = id.clone();
        let deadline = tokio::spawn(async move {
            tokio::time::sleep(COMPARE_DEADLINE).await;
            app.comparison_timed_out(&timed).await;
        });
        // Owned by the comparison: an end, a replacement or a cancel before
        // the deadline stops it.
        queue.compares.set_timer(&id, deadline.abort_handle(), true);
        Ok(view)
    }

    /// Stop the actor's comparison `id` while it runs: its worker stops the
    /// pass and is let go, and the comparison and its files are removed.
    /// Returns whether one was stopped; one that has ended is left as it is.
    pub async fn cancel_transcode_comparison(&self, actor: &User, id: &str) -> AppResult<bool> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let Some(comparison) = self
            .transcode_queue()
            .compares
            .take_running(&actor.id, Some(id))
        else {
            return Ok(false);
        };
        info!(worker_id = %comparison.worker_id, comparison = id, "a comparison was cancelled");
        self.drop_comparison(comparison).await;
        Ok(true)
    }

    /// The actor's comparison, if it has one.
    pub async fn transcode_comparison(
        &self,
        actor: &User,
    ) -> AppResult<Option<TranscodeComparison>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        Ok(self.transcode_queue().compares.view_of(&actor.id))
    }

    /// The file of `half` of the actor's comparison `id`, and its size, once
    /// the comparison is ready.
    pub async fn transcode_comparison_file(
        &self,
        actor: &User,
        id: &str,
        half: CompareHalf,
    ) -> AppResult<Option<(PathBuf, u64)>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        Ok(self
            .transcode_queue()
            .compares
            .ready_file(&actor.id, id, half))
    }

    /// A half of a running comparison arrived. Returns false when the
    /// comparison is not running on this worker; the link then removes the
    /// file.
    pub fn record_comparison_half(
        &self,
        worker_id: &str,
        id: &str,
        half: CompareHalf,
        path: &Path,
        size: u64,
    ) -> bool {
        let inside = self
            .transcode_scratch()
            .is_some_and(|scratch| inside_transcode_scratch(scratch, path));
        inside
            && self
                .transcode_queue()
                .compares
                .with_running(worker_id, id, |comparison| {
                    comparison.halves.insert(
                        half,
                        HalfFile {
                            path: path.to_path_buf(),
                            size,
                        },
                    );
                })
                .is_some()
    }

    /// A comparison's pass ended on its worker: it is ready when both halves
    /// arrived. The worker drops it either way.
    pub fn comparison_pass_ended(
        &self,
        worker_id: &str,
        id: &str,
        end: &TranscodePassEnd,
    ) -> TranscodeRunAnswer {
        let compares = &self.transcode_queue().compares;
        let both = compares
            .with_running(worker_id, id, |comparison| comparison.halves.len() == 2)
            .unwrap_or(false);
        if compares.end(Some(worker_id), id, ending_of(end, both)) {
            info!(worker_id, comparison = id, code = %end.code, "a comparison ended");
            self.expire_comparison_later(id);
        }
        TranscodeRunAnswer::Drop {
            job_id: id.to_string(),
        }
    }

    /// A comparison ended on its worker without a pass end: the worker
    /// refused it, its source changed, or the worker no longer holds it.
    pub fn comparison_ended_early(
        &self,
        worker_id: &str,
        id: &str,
        reason: refusal::ArgumentsTestReason,
    ) {
        let ending = Ending::Failed {
            reason: ComparisonReason::Test(reason),
            error_output: None,
        };
        if self
            .transcode_queue()
            .compares
            .end(Some(worker_id), id, ending)
        {
            info!(
                worker_id,
                comparison = id,
                reason = reason.code(),
                "a comparison ended early"
            );
            self.expire_comparison_later(id);
        }
    }

    /// Remove the comparison folders an earlier run left in the scratch.
    /// How far a worker's running comparison has encoded: the output time
    /// ffmpeg reports for its pass, in microseconds. Kept in memory; a
    /// report for another worker, run or comparison is ignored.
    pub fn transcode_comparison_encoded_progress(
        &self,
        worker_id: &str,
        id: &str,
        run: u32,
        encoded_us: u64,
    ) {
        self.transcode_queue()
            .compares
            .encoded(worker_id, id, run, encoded_us);
    }

    pub async fn sweep_transcode_comparisons(&self) {
        if let Some(scratch) = self.transcode_scratch() {
            sweep_comparisons(scratch).await;
        }
    }

    async fn comparison_timed_out(&self, id: &str) {
        let compares = &self.transcode_queue().compares;
        let worker = compares.worker_of(id);
        let ending = Ending::Failed {
            reason: ComparisonReason::Test(refusal::ArgumentsTestReason::NoAnswer),
            error_output: None,
        };
        if compares.end(None, id, ending) {
            if let Some(worker) = worker {
                self.services
                    .config
                    .transcode_worker_connections
                    .stop_transcode_job(&worker, id);
            }
            info!(
                comparison = id,
                "a comparison did not end in time and was stopped"
            );
            self.expire_comparison_later(id);
        }
    }

    /// Remove the comparison `id`, if it is still kept, once [`KEPT_FOR`]
    /// has passed. The timer is the comparison's own and replaces its
    /// deadline timer; the deadline task calls this last, with nothing
    /// after it to stop.
    fn expire_comparison_later(&self, id: &str) {
        let app = self.clone();
        let expired = id.to_string();
        let expiry = tokio::spawn(async move {
            tokio::time::sleep(KEPT_FOR).await;
            if let Some(mut comparison) = app.transcode_queue().compares.take(&expired) {
                if let Some(timer) = comparison.timer.take() {
                    timer.disarm();
                }
                app.drop_comparison(comparison).await;
            }
        });
        self.transcode_queue()
            .compares
            .set_timer(id, expiry.abort_handle(), false);
    }

    /// Stop a comparison taken out of the store, when it still runs, and
    /// remove its files.
    async fn drop_comparison(&self, comparison: Comparison) {
        if comparison.state == ComparisonState::Running {
            self.services
                .config
                .transcode_worker_connections
                .stop_transcode_job(&comparison.worker_id, &comparison.id);
        }
        drop(comparison.slot);
        remove_comparison_files(self.transcode_scratch(), &comparison.id).await;
    }

    /// The source as the worker reads it on its own host, as a job's is:
    /// Scryer's own worker reads over its link, and another reads the
    /// mapped file when its machine's storage mappings hold the source.
    async fn comparison_mapped_source(
        &self,
        worker_id: &str,
        source: &TranscodeSource,
    ) -> Option<MappedSource> {
        if local_ffmpeg::is_local(worker_id) {
            return None;
        }
        let TranscodeSource::File { path, .. } = source else {
            return None;
        };
        let mappings = match self
            .transcode_storage_mappings_for(&executor_ref(worker_id))
            .await
        {
            Ok(mappings) => mappings,
            Err(error) => {
                warn!(worker_id, error = %error, "could not read a transcode worker's storage mappings");
                return None;
            }
        };
        let path = path.to_string_lossy();
        let proof = storage_mappings::mapped_source(&mappings, &path, None);
        match storage_mappings::within_proof_limit(proof).await {
            Ok(mapped) => Some(mapped),
            Err(why) => {
                debug!(
                    worker_id,
                    reason = why.code(),
                    "a comparison reads its source over the link"
                );
                None
            }
        }
    }
}

fn out_of_range(duration_us: Option<u64>) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::ArgumentsTestReason::StartOutOfRange,
        "The start is not inside the source.",
        vec![RefusalFact::new(
            refusal::DURATION_FACT,
            duration_us.map_or(0, |us| us / 1_000_000).to_string(),
        )],
    )
}

fn no_video_encode() -> AppError {
    AppError::validation_refused(
        refusal::ArgumentsTestReason::NoVideoEncode,
        "The profile does not encode the video, so there is nothing to compare.",
    )
}

/// Where the stretch starts, in microseconds: inside the source, when its
/// length is known.
fn start_us(start_seconds: f64, duration_us: Option<u64>) -> AppResult<u64> {
    let out_of_range = || out_of_range(duration_us);
    if !start_seconds.is_finite() || start_seconds < 0.0 {
        return Err(out_of_range());
    }
    let start = (start_seconds * 1_000_000.0).round();
    if start >= u64::MAX as f64 {
        return Err(out_of_range());
    }
    let start = start as u64;
    match duration_us {
        Some(duration) if start >= duration => Err(out_of_range()),
        _ => Ok(start),
    }
}

#[cfg(all(test, unit_test_group = "9"))]
#[path = "compare_tests.rs"]
mod tests;
