//! A real Blu-ray folder imported end to end, by hand: the completed
//! download's import reads the disc and queues its disc job, the dispatcher
//! gives the job to Scryer's own worker (a built worker program, started as
//! "transcode on this machine" starts the managed worker, with Scryer's own
//! ffmpeg), each play item's copy is joined into the title's file with the shipped join,
//! and the import places it. Ignored, and skipped unless these are set:
//!
//! - `SCRYER_DISC_E2E_ROOT`: the completed download's folder, which holds the
//!   disc folder (the directory with `BDMV`). Only read; the test makes no
//!   file under it and refuses any import from it.
//! - `SCRYER_DISC_E2E_FFMPEG`: the ffmpeg Scryer manages.
//! - `SCRYER_DISC_E2E_WORKER`: the `scryer-transcode-worker` program Scryer
//!   starts as its own worker, built from the revision Scryer pins.
//! - `SCRYER_DISC_E2E_OUT`: an empty folder for the library, Scryer's
//!   scratch and the report. It must not be under `/Volumes/Media`.
//!
//! Optional: `SCRYER_DISC_E2E_PROFILE` (`remux`, the default, or `av1`),
//! `SCRYER_DISC_E2E_RUNTIME_MINUTES` (the movie's runtime, default 135),
//! `SCRYER_DISC_E2E_ENCODE_MINUTES` (for `av1`: how long the encode runs
//! before the job is cancelled, default 45), `SCRYER_DISC_E2E_FINISH` (for
//! `av1`: `1` lets the encode finish and the file be placed instead),
//! `SCRYER_DISC_E2E_PICK` (a playlist id, `00800`: the automatic import is
//! expected to hold the disc, and the copy starts from the operator's pick
//! of that title in manual import), `SCRYER_DISC_E2E_REFERENCE` (a placed
//! copy of the same title, whose video timeline and audio block counts the
//! placed file must match) and `SCRYER_DISC_E2E_HOURS` (the bound on the
//! whole run, default 8).
//!
//! The placed file is read once more with the walk in `disc_e2e_inspect`:
//! its frame count, every seam's video step and audio gap, Dolby Vision on
//! every frame, and its chapter times. That report is `inspect.json`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use scryer_application::testing::AppUseCaseTestExt;
use scryer_application::transcode_profiles::{
    TranscodeEffort, TranscodeHdr, TranscodeLevel, TranscodeOriginal, TranscodeProfileDraft,
    TranscodeProfileKind, TranscodeVideo,
};
use scryer_application::transcoding::jobs::disc::{DiscRemux, DiscStage, DiscTrackKind};
use scryer_application::transcoding::jobs::resume::{
    CutSideEnds, OpusGrid, PhaseAsk, PhaseMiss, PieceReadFailure, SegmentTimes, TrackMark,
};
use scryer_application::transcoding::jobs::{
    AssembledFile, AssemblyFailure, AssemblyRequest, DiscAppendFailure, DiscAppendRequest,
    DiscAppended, JoinProgress, TranscodeAssembler, TranscodeJob, TranscodeJobQuery,
    TranscodeJobState,
};
use scryer_application::transcoding::local_ffmpeg::{LOCAL_FFMPEG_ENABLED_KEY, ManagedBinary};
use scryer_application::{
    AcquisitionScopeState, AcquisitionScopeStateRepository, AcquisitionScopeStatus, AppError,
    AppResult, ClientJobLocator, DownloadClient, DownloadClientAddRequest, DownloadGrabResult,
    DownloadRegistryRepository, DownloadSourceKind, DownloadSubmission, DownloadSubmissionPurpose,
    DownloadSubmissionRepository, FileImporter, ImportRepository, LibraryRepository,
    LibraryRootDraft, ManualImportCandidateMapping, ManualImportExecutionResult,
    ManualImportRequestPayload, MediaFileRepository, ObservationResolution, ObservedClientJob,
    SaveQualityProfileSettings, SubmissionScope, TitleRepository,
};
use scryer_domain::{CompletedDownload, Id, MediaFacet, NewDownloadClientConfig, NewTitle};
use scryer_infrastructure_sql::types::SettingDefinitionSeed;
use scryer_infrastructure_workflow::workflow::file_importer::FsFileImporter;
use scryer_infrastructure_workflow::workflow::stores::{
    DownloadRegistryStore, DownloadSubmissionStore, ImportStore,
};
use scryer_interface_transcode_link::MatroskaJoinAssembler;
use scryer_interface_transcode_link::link::accept::ServeLimits;
use serde_json::Value;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::common::TestContext;

#[path = "disc_e2e_inspect.rs"]
mod inspect;

/// The tree this test may never write under.
const MEDIA_VOLUME: &str = "/Volumes/Media";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Remux,
    Av1,
}

struct Env {
    root: PathBuf,
    ffmpeg: PathBuf,
    worker: PathBuf,
    out: PathBuf,
    mode: Mode,
    runtime_minutes: i32,
    encode_limit: Duration,
    finish_encode: bool,
    pick: Option<String>,
    reference: Option<PathBuf>,
    bound: Duration,
}

fn env() -> Option<Env> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let number = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    };
    Some(Env {
        root: var("SCRYER_DISC_E2E_ROOT")?,
        ffmpeg: var("SCRYER_DISC_E2E_FFMPEG")?,
        worker: var("SCRYER_DISC_E2E_WORKER")?,
        out: var("SCRYER_DISC_E2E_OUT")?,
        mode: match std::env::var("SCRYER_DISC_E2E_PROFILE").as_deref() {
            Ok("av1") => Mode::Av1,
            _ => Mode::Remux,
        },
        runtime_minutes: number("SCRYER_DISC_E2E_RUNTIME_MINUTES", 135) as i32,
        encode_limit: Duration::from_secs(number("SCRYER_DISC_E2E_ENCODE_MINUTES", 45) * 60),
        finish_encode: std::env::var("SCRYER_DISC_E2E_FINISH").as_deref() == Ok("1"),
        pick: std::env::var("SCRYER_DISC_E2E_PICK")
            .ok()
            .filter(|pick| !pick.is_empty()),
        reference: var("SCRYER_DISC_E2E_REFERENCE"),
        bound: Duration::from_secs(number("SCRYER_DISC_E2E_HOURS", 8) * 3600),
    })
}

/// Refuses an output folder under the media volume, by its spelling alone.
fn refuse_media_volume(out: &Path) {
    assert!(
        out.is_absolute() && !out.starts_with(MEDIA_VOLUME),
        "SCRYER_DISC_E2E_OUT must be an absolute path outside {MEDIA_VOLUME}: {}",
        out.display()
    );
}

/// Every file under `root`, by path relative to it: its size and its
/// modification time in nanoseconds.
fn manifest(root: &Path) -> std::collections::BTreeMap<String, (u64, u128)> {
    let mut found = std::collections::BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("listed") {
            let entry = entry.expect("entry");
            let metadata = entry.metadata().expect("metadata");
            if metadata.is_dir() {
                dirs.push(entry.path());
            } else {
                let modified = metadata
                    .modified()
                    .ok()
                    .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |at| at.as_nanos());
                found.insert(
                    entry
                        .path()
                        .strip_prefix(root)
                        .expect("under root")
                        .to_string_lossy()
                        .into_owned(),
                    (metadata.len(), modified),
                );
            }
        }
    }
    found
}

/// The completed download, as the client reports it; it submits nothing.
struct DiscDownload {
    completed: CompletedDownload,
}

#[async_trait]
impl DownloadClient for DiscDownload {
    async fn submit_download(
        &self,
        _request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        Err(AppError::Repository(
            "the end-to-end download client submits nothing".to_string(),
        ))
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        Ok(vec![self.completed.clone()])
    }

    async fn get_completed_download_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        Ok((self.completed.client_id == client_id
            && self.completed.client_type == client_type
            && self.completed.download_client_item_id == download_client_item_id)
            .then(|| self.completed.clone()))
    }
}

/// Moves and hard-links on one volume and never copies, so a title of tens
/// of gigabytes is not read whole. Refuses every file under the disc's
/// download, which an import of a disc must never place, move or remove.
/// Snapshots are the shipped importer's.
struct NoCopyImporter {
    download: PathBuf,
    scratch: PathBuf,
    snapshots: FsFileImporter,
}

impl NoCopyImporter {
    fn refuse_download(&self, path: &Path) -> AppResult<()> {
        if path.starts_with(&self.download) {
            return Err(AppError::Repository(format!(
                "the end-to-end importer refuses a file of the disc's download: {}",
                path.display()
            )));
        }
        Ok(())
    }
}

#[async_trait]
impl FileImporter for NoCopyImporter {
    async fn snapshot_import_source(
        &self,
        source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        self.snapshots.snapshot_import_source(source).await
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        self.refuse_download(source)?;
        let snapshot = self.snapshots.snapshot_import_source(source).await?;
        if expected_source.is_some_and(|expected| *expected != snapshot) {
            return Err(AppError::Repository(format!(
                "import source changed after validation: {}",
                source.display()
            )));
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| AppError::Repository(error.to_string()))?;
        }
        // As the shipped importer places a file on the same volume: a hard
        // link, and for a move a guard the import later removes the source
        // with.
        std::fs::hard_link(source, dest)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let size_bytes = std::fs::metadata(dest).map_or(0, |metadata| metadata.len());
        let moved = mode == scryer_domain::ImportMode::Move;
        Ok(scryer_domain::ImportFileResult {
            strategy: if moved {
                scryer_domain::ImportStrategy::Move
            } else {
                scryer_domain::ImportStrategy::HardLink
            },
            source_path: source.to_path_buf(),
            dest_path: dest.to_path_buf(),
            size_bytes,
            destination_disposition: scryer_domain::ImportDestinationDisposition::Created,
            source_disposition: scryer_domain::ImportSourceDisposition::Retained,
            source_cleanup: moved.then(|| scryer_domain::ImportSourceCleanupGuard {
                source_path: source.to_path_buf(),
                dest_path: dest.to_path_buf(),
                size_bytes,
                source_identity: snapshot.identity,
                source_proof: None,
                dest_proof: None,
                depth: None,
                adopted_destination_mark: None,
            }),
            verification: None,
            library_file_unsettled: false,
            link_fallback: None,
        })
    }

    /// Removes only a working file in Scryer's scratch, the one place this
    /// test's imports move from.
    async fn remove_import_source_after_verified_import(
        &self,
        guard: scryer_domain::ImportSourceCleanupGuard,
        _final_dest_path: &Path,
    ) -> AppResult<()> {
        self.refuse_download(&guard.source_path)?;
        if !guard.source_path.starts_with(&self.scratch) {
            return Err(AppError::Repository(format!(
                "the end-to-end importer removes only scratch files: {}",
                guard.source_path.display()
            )));
        }
        std::fs::remove_file(&guard.source_path)
            .map_err(|error| AppError::Repository(error.to_string()))
    }
}

/// The shipped join; each join's wall time is kept.
#[derive(Default)]
struct TimedJoin {
    calls: std::sync::Mutex<Vec<(String, Duration)>>,
}

impl TimedJoin {
    fn record<T, E: std::fmt::Debug>(&self, what: String, started: Instant, result: &Result<T, E>) {
        let took = started.elapsed();
        eprintln!(
            "[e2e] join {what} ({:.1}s){}",
            took.as_secs_f64(),
            match result {
                Ok(_) => String::new(),
                Err(error) => format!(": {error:?}"),
            }
        );
        self.calls.lock().unwrap().push((what, took));
    }
}

#[async_trait]
impl TranscodeAssembler for TimedJoin {
    fn available(&self) -> bool {
        MatroskaJoinAssembler.available()
    }

    async fn assemble(
        &self,
        request: AssemblyRequest,
        progress: JoinProgress,
    ) -> Result<AssembledFile, AssemblyFailure> {
        let what = format!("assemble {}", request.job_id);
        let started = Instant::now();
        let result = MatroskaJoinAssembler.assemble(request, progress).await;
        self.record(what, started, &result);
        result
    }

    async fn cut_side_ends(
        &self,
        path: PathBuf,
        starts: Vec<Option<TrackMark>>,
    ) -> Result<CutSideEnds, PieceReadFailure> {
        MatroskaJoinAssembler.cut_side_ends(path, starts).await
    }

    async fn segment_times(&self, path: PathBuf) -> Result<SegmentTimes, PieceReadFailure> {
        MatroskaJoinAssembler.segment_times(path).await
    }

    async fn audio_grid(&self, source: PathBuf, stream: u32) -> Result<OpusGrid, PieceReadFailure> {
        MatroskaJoinAssembler.audio_grid(source, stream).await
    }

    async fn audio_phase(
        &self,
        source: PathBuf,
        stream: u32,
        ask: PhaseAsk,
    ) -> Result<i64, PhaseMiss> {
        MatroskaJoinAssembler.audio_phase(source, stream, ask).await
    }

    async fn append_disc(
        &self,
        request: DiscAppendRequest,
        progress: JoinProgress,
    ) -> Result<DiscAppended, DiscAppendFailure> {
        let what = format!("append item {}", request.item);
        let started = Instant::now();
        let result = MatroskaJoinAssembler.append_disc(request, progress).await;
        self.record(what, started, &result);
        result
    }
}

/// One check of the result, kept for the report.
#[derive(serde::Serialize)]
struct Check {
    name: &'static str,
    passed: bool,
    detail: String,
}

fn check(checks: &mut Vec<Check>, name: &'static str, passed: bool, detail: impl Into<String>) {
    let detail = detail.into();
    eprintln!(
        "[e2e] {} {name}: {detail}",
        if passed { "PASS" } else { "FAIL" }
    );
    checks.push(Check {
        name,
        passed,
        detail,
    });
}

/// A file's analysis, as the probe Scryer analyses files with writes it.
async fn probe(path: &Path) -> Value {
    let path = path.to_path_buf();
    let details = tokio::task::spawn_blocking(move || scryer_application::probe_media_file(&path))
        .await
        .expect("probe")
        .expect("the file probes");
    serde_json::to_value(details).expect("the analysis serializes")
}

fn codec(stream: &Value) -> String {
    stream["codec"].as_str().unwrap_or("?").to_string()
}

/// The streams of one kind (`video`, `audio`, `subtitle`).
fn streams<'a>(details: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    details["streams"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |stream| stream["kind"] == kind)
}

/// The audio or subtitle streams of `details`, as `codec:language`.
fn streams_of(details: &Value, kind: &str) -> Vec<String> {
    streams(details, kind)
        .map(|stream| {
            format!(
                "{}:{}",
                codec(stream),
                stream["language"].as_str().unwrap_or("-")
            )
        })
        .collect()
}

fn write_json(path: &Path, value: &impl serde::Serialize) {
    std::fs::write(path, serde_json::to_vec_pretty(value).expect("json")).expect("written");
}

fn terminal(state: TranscodeJobState) -> bool {
    matches!(
        state,
        TranscodeJobState::Placed
            | TranscodeJobState::Failed
            | TranscodeJobState::Refused
            | TranscodeJobState::Cancelled
    )
}

/// The jobs not yet ended.
async fn open_jobs(
    app: &scryer_application::AppUseCase,
    user: &scryer_domain::User,
) -> Vec<TranscodeJob> {
    app.list_transcode_jobs(
        user,
        TranscodeJobQuery {
            states: Vec::new(),
            media_file_id: None,
            limit: None,
            offset: None,
        },
    )
    .await
    .expect("jobs listed")
    .jobs
    .into_iter()
    .filter(|job| !terminal(job.state))
    .collect()
}

/// The disc's AV1 profile: its video encoded, Dolby Vision kept.
fn av1_draft() -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: "AV1".to_string(),
        kind: TranscodeProfileKind::Encode,
        level: Some(TranscodeLevel::Intermediate),
        video: Some(TranscodeVideo {
            format: scryer_application::transcode_profiles::TranscodeVideoFormat::Av1,
            resolution: scryer_application::transcode_profiles::TranscodeResolution::SameAsSource,
            quality_preset: None,
            quality_scale: Some(5),
            hdr: TranscodeHdr::Keep,
            bit_depth: scryer_application::transcode_profiles::TranscodeBitDepth::Ten,
            effort: TranscodeEffort::Fast,
            hardware: scryer_application::transcode_profiles::TranscodeHardware::PreferGpu,
            by_content: false,
        }),
        audio: None,
        expert: None,
    }
}

/// The disc's remux profile: every track copied.
fn remux_draft() -> TranscodeProfileDraft {
    TranscodeProfileDraft {
        name: "Remux".to_string(),
        kind: TranscodeProfileKind::Remux,
        level: None,
        video: None,
        audio: None,
        expert: None,
    }
}

/// The definitions the settings this test writes need.
async fn define_settings(ctx: &TestContext) {
    let seed = |category: &str, key: &str, data_type: &str, default: &str| SettingDefinitionSeed {
        category: category.into(),
        scope: "system".into(),
        key_name: key.into(),
        data_type: data_type.into(),
        default_value_json: default.into(),
        is_sensitive: false,
        validation_json: None,
    };
    ctx.settings_store
        .batch_ensure_setting_definitions(vec![
            seed("media", "quality.profiles", "json", "[]"),
            seed("media", "quality.profile_id", "string", "\"1080p\""),
            seed("transcoding", LOCAL_FFMPEG_ENABLED_KEY, "boolean", "false"),
        ])
        .await
        .expect("the settings are defined");
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "runs on a real disc; see the module's header"]
async fn a_real_disc_is_imported_through_its_disc_job() {
    let Some(env) = env() else {
        eprintln!("[e2e] skipped: SCRYER_DISC_E2E_* is not set");
        return;
    };
    refuse_media_volume(&env.out);
    let started = Instant::now();
    let library_root = env.out.join("library");
    let scratch = env.out.join("scratch");
    for dir in [&library_root, &scratch] {
        std::fs::create_dir_all(dir).expect("output folders");
    }
    let disc_before = manifest(&env.root);
    eprintln!("[e2e] the download holds {} files", disc_before.len());

    // The application over the harness's real stores, with the real disc
    // reader and analyzer, Scryer's own worker and ffmpeg, the shipped join,
    // and the link and scratch in the output folder so the placed file is a
    // hard link of the joined one.
    let ctx = TestContext::new().await;
    define_settings(&ctx).await;
    let user = ctx.app.find_or_create_default_user().await.expect("admin");
    ctx.app
        .save_quality_profile_settings(
            &user,
            SaveQualityProfileSettings {
                profiles: vec![
                    scryer_application::builtin_default_quality_profile(),
                    scryer_application::builtin_4k_profile(),
                ],
                replace_existing: true,
                global_profile_id: Some(scryer_application::builtin_4k_profile().id),
                category_selections: Vec::new(),
                global_scoring_persona: None,
                category_persona_selections: Vec::new(),
            },
        )
        .await
        .expect("the quality profiles");
    let config = ctx
        .app
        .create_download_client_config(
            &user,
            NewDownloadClientConfig {
                name: "Primary NZBGet".to_string(),
                client_type: "nzbget".to_string(),
                config_json: "{}".to_string(),
                client_priority: 1,
                is_enabled: true,
                proxy_config_id: None,
            },
        )
        .await
        .expect("the download client");

    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let movie_library = ctx
        .libraries
        .get_by_id(&movie_library_id)
        .await
        .expect("library lookup")
        .expect("movie library exists");
    ctx.libraries
        .update(
            &movie_library.id,
            movie_library.name.clone(),
            movie_library.slug.clone(),
            vec![LibraryRootDraft {
                id: None,
                path: library_root.to_string_lossy().into_owned(),
                is_default: true,
            }],
        )
        .await
        .expect("the movie library's root");
    let name = "Synthetic Disc Film";
    let release_title = "Synthetic.Disc.Film.2026.2160p.UHD.BluRay.DoVi.HDR10.HEVC.TrueHD-SYNTH";
    let title = ctx
        .app
        .add_title(
            &user,
            NewTitle {
                name: name.to_string(),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2026),
                runtime_minutes: Some(env.runtime_minutes),
                ..Default::default()
            },
        )
        .await
        .expect("the movie");
    let title_folder = library_root.join(name);
    ctx.titles
        .set_folder_path(&title.id, &title_folder.to_string_lossy())
        .await
        .expect("the title's folder");
    ctx.library_state
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_facet: Some(MediaFacet::Movie.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            media_type: "movie".to_string(),
            status: AcquisitionScopeStatus::Grabbed,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
            title_slug: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            last_search_at: None,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("the grabbed scope");
    let item_id = "synthetic-disc-film-1".to_string();
    DownloadSubmissionStore::new(ctx.db.datastore())
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some(config.id.clone()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: item_id.clone(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: Some(DownloadSourceKind::NzbUrl),
            source_title: Some(release_title.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("the submission");
    let completed = CompletedDownload {
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        client_job_protocol: None,
        subtitle_paths: Vec::new(),
        client_type: "nzbget".to_string(),
        client_id: config.id.clone(),
        download_client_item_id: item_id.clone(),
        download_id: None,
        name: release_title.to_string(),
        release_name: None,
        dest_dir: env.root.to_string_lossy().into_owned(),
        category: Some("movie".to_string()),
        size_bytes: None,
        completed_at: Some(chrono::Utc::now()),
        parameters: Vec::new(),
        posted_file_names: Vec::new(),
    };
    // Observed as the download poller observes it, which binds it to its
    // download before its import starts.
    let observed = DownloadRegistryStore::new(ctx.db.datastore())
        .resolve_observation(&ObservedClientJob {
            locator: ClientJobLocator::new(
                Some(completed.client_id.as_str()),
                completed.client_type.as_str(),
                completed.download_client_item_id.as_str(),
            ),
            wire_token: None,
            observed_name: Some(completed.name.clone()),
            observed_at: chrono::Utc::now(),
        })
        .await
        .expect("observe the client job");
    assert!(
        matches!(observed, ObservationResolution::Resolved { .. }),
        "the client job binds: {observed:?}"
    );

    let link = Arc::new(
        scryer_interface_transcode_link::TranscodeLink::new().with_scratch(scratch.clone()),
    );
    let assembler = Arc::new(TimedJoin::default());
    let app = ctx.app.with_test_overrides(|services| {
        services
            .with_download_client(Arc::new(DiscDownload {
                completed: completed.clone(),
            }))
            .with_file_importer(Arc::new(NoCopyImporter {
                download: env.root.clone(),
                scratch: scratch.clone(),
                snapshots: FsFileImporter::new(),
            }))
            .with_transcode_worker_connections(link.clone())
            .with_transcode_assembler(assembler.clone())
            .with_transcode_scratch(Some(scratch.clone()))
            // Never reached: nothing here looks the newest worker release up.
            .with_transcode_worker_releases(Arc::new(
                scryer_application::transcoding::workers::WorkerReleaseLookup::new(
                    "http://127.0.0.1:9/unused",
                ),
            ))
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(
        link.start_on(
            app.clone(),
            listener,
            address.to_string(),
            ServeLimits::default(),
        )
        .await
        .expect("the link listens"),
    );

    // The quality profile hands discs to a transcode profile that copies the
    // title, or encodes its video to AV1 and keeps Dolby Vision.
    let profile = app
        .create_transcode_profile(
            &user,
            match env.mode {
                Mode::Remux => remux_draft(),
                Mode::Av1 => av1_draft(),
            },
        )
        .await
        .expect("the transcode profile");
    app.set_quality_profile_transcoding(
        &user,
        &scryer_application::builtin_4k_profile().id,
        Some((profile.id.clone(), Some(TranscodeOriginal::Keep))),
    )
    .await
    .expect("the policy");
    ctx.managed_worker.set_active(Some(env.worker.clone()));
    ctx.managed_ffmpeg.set_active(Some(env.ffmpeg.clone()));
    app.set_transcode_local_ffmpeg_enabled(&user, true)
        .await
        .expect("Scryer's own worker turned on");

    let stop = CancellationToken::new();
    let dispatcher = {
        let app = app.clone();
        let stop = stop.clone();
        tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
    };

    let import_started = Instant::now();
    let result = scryer_application::import_completed_download(&app, &user, &completed)
        .await
        .expect("the import runs to a decision");
    eprintln!(
        "[e2e] import decided in {:.1}s: {:?} {:?} {:?}",
        import_started.elapsed().as_secs_f64(),
        result.decision,
        result.reason_code,
        result.error_message
    );
    write_json(&env.out.join("import-result.json"), &result);
    let disc_remux_queued =
        scryer_application::error_reasons::disc::DiscImportReason::RemuxQueued.code();
    let mut checks = Vec::new();
    if let Some(pick) = env.pick.as_deref() {
        let open = open_jobs(&app, &user).await;
        let held = open.is_empty() && result.reason_code.as_deref() != Some(disc_remux_queued);
        check(
            &mut checks,
            "the automatic import holds the disc and queues no job",
            held,
            format!(
                "{:?} {:?} {:?}, {} open jobs",
                result.decision,
                result.reason_code,
                result.error_message,
                open.len()
            ),
        );
        if !held {
            stop.cancel();
            panic!("the automatic import did not hold the disc: {result:?}");
        }
        // The manual import, as the operator sends it: the dialog opens a
        // selection whose largest clip lists the disc's titles, the pick
        // names one of them, and the queued record runs as the manual-import
        // poller runs it, as the user who asked for it.
        let preview = scryer_application::begin_manual_import_selection(
            &app,
            &user,
            &completed.client_id,
            &completed.client_type,
            &completed.download_client_item_id,
            &title.id,
            false,
            true,
        )
        .await
        .expect("the manual import dialog opens");
        let disc_file = preview.files.iter().find(|file| file.disc_folder.is_some());
        let folder = disc_file.and_then(|file| file.disc_folder.as_ref());
        let picked = folder.and_then(|folder| folder.titles.iter().find(|title| title.id == pick));
        write_json(
            &env.out.join("listing.json"),
            &serde_json::json!({
                "files": preview.files.len(),
                "disc_clip": disc_file.map(|file| file.file_name.clone()),
                "hold_reason": folder.and_then(|folder| folder.hold_reason).map(|reason| reason.code()),
                "automatic_title_id": folder.and_then(|folder| folder.automatic_title_id.clone()),
                "title_count": folder.map(|folder| folder.title_count),
                "titles": folder.map(|folder| folder.titles.iter().map(|title| serde_json::json!({
                    "id": title.id,
                    "seconds": title.duration_seconds,
                    "clips": title.clip_count,
                    "chapters": title.chapter_count,
                    "angles": title.angle_count,
                    "audio": title.audio.len(),
                    "subtitles": title.subtitles.len(),
                    "dolby_vision": title.dolby_vision,
                })).collect::<Vec<_>>()),
            }),
        );
        check(
            &mut checks,
            "the pick dialog lists the picked title",
            picked.is_some(),
            format!(
                "hold {:?}, {pick}: {:?}",
                folder
                    .and_then(|folder| folder.hold_reason)
                    .map(|reason| reason.code()),
                picked.map(|title| (title.duration_seconds, title.clip_count, title.dolby_vision))
            ),
        );
        let mut mapping = ManualImportCandidateMapping {
            candidate_id: disc_file
                .expect("the dialog lists a disc clip")
                .candidate_id
                .clone(),
            episode_ids: Vec::new(),
            series_movie_link_id: None,
            disc_selection: Some(Default::default()),
            profile_slot: None,
        };
        if let Some(selection) = mapping.disc_selection.as_mut() {
            selection.title_id = Some(pick.to_string());
        }
        let queued = app
            .queue_manual_import_selection(&user, preview.selection_id.clone(), vec![mapping])
            .await
            .expect("the pick is queued");
        let record = ImportStore::new(ctx.db.datastore())
            .get_import_by_id(&queued.import_id)
            .await
            .expect("the manual import's record")
            .expect("the manual import's record exists");
        let payload: ManualImportRequestPayload =
            serde_json::from_str(&record.payload_json).expect("the queued payload");
        let (status, result_json) =
            scryer_application::execute_queued_manual_import(&app, &queued.import_id, &payload)
                .await
                .expect("the manual import runs");
        app.update_import_status_and_notify(&queued.import_id, status, result_json.clone())
            .await
            .expect("the manual import's result is stored");
        let executed = result_json
            .as_deref()
            .and_then(|json| serde_json::from_str::<ManualImportExecutionResult>(json).ok());
        let results = executed
            .as_ref()
            .map(|executed| executed.file_results.clone())
            .unwrap_or_default();
        write_json(
            &env.out.join("pick-result.json"),
            &serde_json::json!({
                "status": format!("{status:?}"),
                "download_id": record.download_id.as_ref().map(|id| format!("{id:?}")),
                "results": format!("{results:?}"),
            }),
        );
        check(
            &mut checks,
            "the pick queues the disc job",
            results.len() == 1
                && results[0].reason_code.as_deref() == Some(disc_remux_queued)
                && results[0].error_code.is_none(),
            format!("{status:?} {results:?}"),
        );
    } else {
        check(
            &mut checks,
            "import queues the disc job",
            result.reason_code.as_deref() == Some(disc_remux_queued),
            format!("{:?} {:?}", result.decision, result.reason_code),
        );
    }
    let Some(job) = open_jobs(&app, &user).await.into_iter().next() else {
        stop.cancel();
        panic!("no disc job was queued: {result:?}");
    };
    let disc = job.disc.clone().expect("a disc job");
    write_json(&env.out.join("disc-job.json"), &disc);
    eprintln!(
        "[e2e] job {}: title {}, {} items, {} tracks, {} chapters, Dolby Vision layer {:?}, {} bytes",
        job.id,
        disc.title_id,
        disc.items.len(),
        disc.tracks.len(),
        disc.chapters.len(),
        disc.dolby_vision_layer,
        disc.total_bytes()
    );

    // The job runs until it ends; an AV1 encode is cancelled once it has run
    // for the limit. Progress is read every ten seconds, bounded by the
    // whole run's bound.
    let mut last = String::new();
    let mut encode_started: Option<Instant> = None;
    let mut copy_ended: Option<Duration> = None;
    let mut ticker = tokio::time::interval(Duration::from_secs(10));
    let ended: TranscodeJob = loop {
        ticker.tick().await;
        let now = app.transcode_job(&user, &job.id).await.expect("job read");
        let stage = now.disc.as_ref().map(|disc| (disc.stage, disc.appended));
        let line = format!(
            "{:?} {:?} run {} segments {} reason {:?}",
            now.state,
            stage,
            now.run,
            now.ledger.video_segments(now.run).len(),
            now.reason
        );
        if line != last {
            eprintln!("[e2e] {:>7.1}s {line}", started.elapsed().as_secs_f64());
            last = line;
        }
        if terminal(now.state) {
            break now;
        }
        let encoding = stage.is_some_and(|(stage, _)| stage == DiscStage::Encode);
        if encoding && copy_ended.is_none() {
            copy_ended = Some(started.elapsed());
        }
        if encoding && now.state == TranscodeJobState::Running {
            let since = *encode_started.get_or_insert_with(Instant::now);
            if env.mode == Mode::Av1 && !env.finish_encode && since.elapsed() >= env.encode_limit {
                // The finished segments are copied aside before the cancel
                // removes them with the job's folder.
                let kept = env.out.join("segments");
                std::fs::create_dir_all(&kept).expect("segments folder");
                for segment in now.ledger.video_segments(now.run) {
                    let from = PathBuf::from(&segment.path);
                    let to = kept.join(from.file_name().expect("segment name"));
                    std::fs::copy(&from, &to).expect("segment kept");
                }
                eprintln!(
                    "[e2e] cancelling after {:.1} minutes of encode with {} segments",
                    since.elapsed().as_secs_f64() / 60.0,
                    now.ledger.video_segments(now.run).len()
                );
                app.cancel_transcode_job(&user, &job.id)
                    .await
                    .expect("cancelled");
            }
        }
        if started.elapsed() > env.bound {
            app.cancel_transcode_job(&user, &job.id).await.ok();
            stop.cancel();
            panic!("the job did not end within the bound: {line}", line = last);
        }
    };
    app.set_transcode_local_ffmpeg_enabled(&user, false)
        .await
        .expect("Scryer's own worker turned off");
    stop.cancel();
    dispatcher.await.ok();
    let total = started.elapsed();
    write_json(
        &env.out.join("job-end.json"),
        &serde_json::json!({
            "state": format!("{:?}", ended.state),
            "reason": ended.reason,
            "facts": ended.reason_facts.iter().map(|fact| format!("{fact:?}")).collect::<Vec<_>>(),
            "detail": ended.detail,
            "seconds_total": total.as_secs_f64(),
            "seconds_to_encode_stage": copy_ended.map(|at| at.as_secs_f64()),
            "joins": assembler.calls.lock().unwrap().iter().map(|(what, took)| (what.clone(), took.as_secs_f64())).collect::<Vec<_>>(),
        }),
    );

    // What the disc's playlist says the title is, as the import read it:
    // its play items' windows, its output tracks and its chapter marks.
    let disc_duration: f64 = disc
        .items
        .iter()
        .map(|item| f64::from(item.out_45k.saturating_sub(item.in_45k)) / 45_000.0)
        .sum();
    let disc_tracks = |kind: DiscTrackKind| {
        disc.tracks
            .iter()
            .filter(|track| track.kind == kind)
            .map(|track| {
                let codec = match track.codec_id.as_str() {
                    "V_MPEGH/ISO/HEVC" => "hevc",
                    "V_MPEG4/ISO/AVC" => "h264",
                    "A_TRUEHD" => "truehd",
                    "A_DTS" => "dts",
                    "A_AC3" => "ac3",
                    "A_EAC3" => "eac3",
                    "A_FLAC" => "flac",
                    "S_HDMV/PGS" => "hdmv_pgs_subtitle",
                    other => other,
                };
                format!("{codec}:{}", track.language.as_deref().unwrap_or("-"))
            })
            .collect::<Vec<_>>()
    };

    if env.mode == Mode::Av1 && !env.finish_encode {
        check(
            &mut checks,
            "the encode was cancelled by the product's cancel",
            ended.state == TranscodeJobState::Cancelled,
            format!("{:?} {:?}", ended.state, ended.reason),
        );
        let kept = env.out.join("segments");
        let mut segments: Vec<PathBuf> = std::fs::read_dir(&kept)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                    .collect()
            })
            .unwrap_or_default();
        segments.sort();
        let mut probed = Vec::new();
        for segment in &segments {
            let details = probe(segment).await;
            let video = streams(&details, "video").next();
            probed.push(serde_json::json!({
                "segment": segment.file_name().map(|name| name.to_string_lossy().into_owned()),
                "bytes": std::fs::metadata(segment).map(|metadata| metadata.len()).unwrap_or(0),
                "seconds": details["duration_seconds"],
                "codec": video.map(codec),
                "height": video.map(|video| video["height"].clone()),
                "dovi": video.map(|video| video["metadata"]["hdr"]["dovi"].clone()),
                "hdr10": video.map(|video| video["metadata"]["hdr"]["hdr10"].clone()),
            }));
        }
        write_json(&env.out.join("segments.json"), &probed);
        let all_profile_10 = !probed.is_empty()
            && probed
                .iter()
                .all(|segment| segment["dovi"]["profile"] == serde_json::json!(10));
        check(
            &mut checks,
            "every finished segment is AV1 with a Dolby Vision profile 10 record",
            all_profile_10
                && probed
                    .iter()
                    .all(|segment| segment["codec"] == serde_json::json!("av1")),
            format!("{} segments", probed.len()),
        );
    } else {
        check(
            &mut checks,
            "the job ends placed",
            ended.state == TranscodeJobState::Placed,
            format!(
                "{:?} {:?} {:?} {:?}",
                ended.state, ended.reason, ended.reason_facts, ended.detail
            ),
        );
        let placed: Vec<_> = ctx
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("media files")
            .into_iter()
            .filter(|file| file.role.is_primary())
            .collect();
        check(
            &mut checks,
            "one primary file is placed in the title's folder",
            placed.len() == 1
                && placed
                    .iter()
                    .all(|file| Path::new(&file.file_path).starts_with(&title_folder)),
            format!(
                "{:?}",
                placed
                    .iter()
                    .map(|file| &file.file_path)
                    .collect::<Vec<_>>()
            ),
        );
        if let Some(file) = placed.first() {
            let path = PathBuf::from(&file.file_path);
            let size = std::fs::metadata(&path)
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            let details = probe(&path).await;
            write_json(&env.out.join("placed-probe.json"), &details);
            eprintln!("[e2e] placed {} ({size} bytes)", path.display());
            let video = streams(&details, "video").next();
            let duration = details["duration_seconds"].as_f64().unwrap_or(0.0);
            check(
                &mut checks,
                "the file's duration is the disc title's within a second",
                (duration - disc_duration).abs() <= 1.0,
                format!("file {duration:.3}s, disc {disc_duration:.3}s"),
            );
            let (expected_codec, codec_name) = match env.mode {
                Mode::Remux => ("hevc", "the video is 2160p HEVC"),
                Mode::Av1 => ("av1", "the video is 2160p AV1"),
            };
            check(
                &mut checks,
                codec_name,
                video
                    .is_some_and(|video| codec(video) == expected_codec && video["height"] == 2160),
                format!(
                    "{:?}",
                    video.map(|video| (codec(video), &video["width"], &video["height"]))
                ),
            );
            let dovi = video.map_or(Value::Null, |video| {
                video["metadata"]["hdr"]["dovi"].clone()
            });
            match env.mode {
                Mode::Remux if disc.has_dolby_vision() => check(
                    &mut checks,
                    "the video carries a Dolby Vision profile 7 record with its enhancement layer",
                    dovi["profile"] == 7 && dovi["enhancement_layer_present"] == true,
                    format!("{dovi}"),
                ),
                Mode::Remux => check(
                    &mut checks,
                    "the disc title has no Dolby Vision layer and the video no Dolby Vision record",
                    dovi.is_null(),
                    format!("{dovi}"),
                ),
                Mode::Av1 => check(
                    &mut checks,
                    "the video carries a Dolby Vision profile 10 record",
                    dovi["profile"] == 10,
                    format!("{dovi}"),
                ),
            }
            if env.mode == Mode::Av1 {
                let pixel_format =
                    video.and_then(|video| video["metadata"]["pixel_format"].as_str());
                check(
                    &mut checks,
                    "the AV1 video is 10-bit (probe)",
                    pixel_format.is_some_and(|format| format.contains("10")),
                    format!("{pixel_format:?}"),
                );
            }
            let hdr10 = video.map(|video| &video["metadata"]["hdr"]["hdr10"]);
            check(
                &mut checks,
                "the video is HDR10",
                hdr10.is_some_and(|hdr10| *hdr10 == true),
                format!("{hdr10:?}"),
            );
            check(
                &mut checks,
                "exactly one video track",
                streams(&details, "video").count() == 1,
                String::new(),
            );
            let audio = streams_of(&details, "audio");
            let disc_audio = disc_tracks(DiscTrackKind::Audio);
            check(
                &mut checks,
                "the audio tracks are the disc title's, in order, with languages",
                audio == disc_audio,
                format!("file {audio:?}, disc {disc_audio:?}"),
            );
            check(
                &mut checks,
                "a TrueHD track leads and no AC-3 core is written",
                audio
                    .first()
                    .is_some_and(|first| first.starts_with("truehd"))
                    && audio
                        .iter()
                        .filter(|track| track.starts_with("ac3"))
                        .count()
                        == disc_audio
                            .iter()
                            .filter(|track| track.starts_with("ac3"))
                            .count(),
                format!("{audio:?}"),
            );
            let subtitles = streams_of(&details, "subtitle");
            let disc_subtitles = disc_tracks(DiscTrackKind::Subtitle);
            check(
                &mut checks,
                "the PGS subtitles are the disc title's, in order",
                subtitles == disc_subtitles
                    && subtitles.iter().all(|track| track.starts_with("hdmv_pgs")),
                format!("file {subtitles:?}, disc {disc_subtitles:?}"),
            );
            // The probe counts Matroska chapters without listing them; their
            // times are compared by the inspection below.
            let file_chapters = details["chapter_count"].as_u64().map_or_else(
                || details["chapters"].as_array().map_or(0, Vec::len),
                |count| count as usize,
            );
            check(
                &mut checks,
                "the file has as many chapters as the disc title",
                file_chapters == disc.chapters.len(),
                format!(
                    "file {file_chapters} chapters, disc {} chapters",
                    disc.chapters.len()
                ),
            );
            write_json(
                &env.out.join("placed.json"),
                &serde_json::json!({"path": path, "bytes": size}),
            );
            inspect_placed(&env, &disc, &path, &mut checks).await;
        }
        let left: Vec<String> = std::fs::read_dir(&scratch)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        check(
            &mut checks,
            "nothing of the job is left in scratch",
            left.iter().all(|name| !name.starts_with(&job.id)),
            format!("{left:?}"),
        );
    }

    let disc_after = manifest(&env.root);
    check(
        &mut checks,
        "the disc's download is unchanged: files, sizes and times",
        disc_after == disc_before,
        format!(
            "{} files before, {} after",
            disc_before.len(),
            disc_after.len()
        ),
    );
    eprintln!("[e2e] total {:.1} minutes", total.as_secs_f64() / 60.0);
    write_json(&env.out.join("checks.json"), &checks);
    let failed: Vec<&str> = checks
        .iter()
        .filter(|check| !check.passed)
        .map(|check| check.name)
        .collect();
    assert!(failed.is_empty(), "failed checks: {failed:?}");
}

/// The placed file read once more with the test's own walk: its frames,
/// seams, Dolby Vision on every frame and chapter times, against the disc
/// title, and against a reference copy of the title when one is given.
async fn inspect_placed(env: &Env, disc: &DiscRemux, path: &Path, checks: &mut Vec<Check>) {
    let read = |path: PathBuf| async move {
        let started = Instant::now();
        let file = tokio::task::spawn_blocking(move || inspect::inspect(&path))
            .await
            .expect("inspection")
            .expect("the file reads");
        eprintln!("[e2e] inspected in {:.1}s", started.elapsed().as_secs_f64());
        file
    };
    let file = read(path.to_path_buf()).await;
    let scale = file.timestamp_scale;
    let tick_ms = scale as f64 / 1e6;
    let ns_45k = |ticks: u64| ticks as f64 * 200_000.0 / 9.0;
    let windows: Vec<u64> = disc
        .items
        .iter()
        .map(|item| u64::from(item.out_45k.saturating_sub(item.in_45k)))
        .collect();
    let title_ns = ns_45k(windows.iter().sum());
    let mut seams_ns = Vec::new();
    let mut at = 0u64;
    for window in &windows[..windows.len().saturating_sub(1)] {
        at += window;
        seams_ns.push(ns_45k(at));
    }
    let video = file
        .tracks
        .values()
        .find(|track| track.kind == 1)
        .expect("a video track");
    let frame = inspect::frame_ticks(video, scale).expect("a frame duration");
    let frame_ms = frame * tick_ms;
    let expected_frames = title_ns / 1e6 / frame_ms;
    let frames = video.blocks;
    check(
        checks,
        "the frame count is the title's length in frames, to within one per play item",
        (frames as f64 - expected_frames).abs() <= windows.len() as f64,
        format!(
            "{frames} frames, title {:.3}s at {frame_ms:.4} ms per frame is {expected_frames:.2}, {} items",
            title_ns / 1e9,
            windows.len()
        ),
    );
    let first = video.times.iter().min().copied().unwrap_or(0);
    let last = video.times.iter().max().copied().unwrap_or(0);
    let end_ms = last as f64 * tick_ms + frame_ms;
    check(
        checks,
        "the video starts at zero and ends within one frame of the title's length",
        first == 0 && (end_ms - title_ns / 1e6).abs() <= frame_ms,
        format!(
            "first {first} ticks, end {end_ms:.3} ms, title {:.3} ms",
            title_ns / 1e6
        ),
    );
    let (irregular, listed) = inspect::irregular_video_steps(&file, &seams_ns, 32);
    check(
        checks,
        "every video presentation step is one frame (to one tick; at a seam, to half a frame)",
        irregular == 0,
        format!("{irregular} irregular steps, first {listed:?}"),
    );
    let audio = inspect::audio_irregularities(&file, tick_ms + 0.01, 100_000);
    let seam_gaps = inspect::seam_gaps(&file, &seams_ns);
    let mut seam_faults = Vec::new();
    for gaps in &seam_gaps {
        if let Some(video_ms) = gaps.video_ms
            && video_ms.abs() >= frame_ms / 2.0
        {
            seam_faults.push(format!("seam {} video {video_ms:.3} ms", gaps.seam));
        }
        // The join's contract, on the output grid: a seam's audio overlaps
        // the last block kept, at its rounded duration, by at most one
        // tick, so by under two ticks against the frame's true length; the
        // gap stays under one frame plus a tick.
        for (((number, mean_ms, _, _), gap), grid) in
            audio.iter().zip(&gaps.audio_ms).zip(&gaps.audio_grid_ms)
        {
            match (gap, grid) {
                (Some(gap), Some(grid))
                    if *grid < -(tick_ms + 0.01)
                        || *gap < -(2.0 * tick_ms + 0.01)
                        || *gap > mean_ms + tick_ms =>
                {
                    seam_faults.push(format!(
                        "seam {} track {number} {gap:.3} ms (grid {grid:.3} ms)",
                        gaps.seam
                    ));
                }
                (Some(_), Some(_)) => {}
                _ => seam_faults.push(format!("seam {} track {number} not measured", gaps.seam)),
            }
        }
    }
    let gap_line = |gaps: &inspect::SeamGaps| {
        format!(
            "#{} at {:.3}s: video {} | audio {}",
            gaps.seam,
            gaps.at_ms / 1e3,
            gaps.video_ms
                .map_or_else(|| "-".to_string(), |ms| format!("{ms:+.3}")),
            gaps.audio_ms
                .iter()
                .zip(&gaps.audio_grid_ms)
                .map(|(gap, grid)| {
                    let ms = |v: &Option<f64>| {
                        v.map_or_else(|| "-".to_string(), |ms| format!("{ms:+.3}"))
                    };
                    format!("{}/{}", ms(gap), ms(grid))
                })
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    for gaps in &seam_gaps {
        eprintln!("[e2e] seam {}", gap_line(gaps));
    }
    check(
        checks,
        "every seam: video within half a frame, audio overlap at most one tick on the output grid and a gap under one frame",
        seam_faults.is_empty(),
        format!(
            "{} seams, tick {tick_ms} ms; faults {seam_faults:?}",
            seam_gaps.len()
        ),
    );
    // Audio steps away from the seams are each the track's mean step to
    // within one tick; any other step is a gap or overlap inside an item.
    let near_seam = |at_ms: f64| {
        seams_ns
            .iter()
            .any(|seam| (seam / 1e6 - at_ms).abs() <= 2.0 * frame_ms)
    };
    let inner: Vec<String> = audio
        .iter()
        .flat_map(|(number, _, _, listed)| {
            listed
                .iter()
                .filter(|(at_ms, _)| !near_seam(*at_ms))
                .map(move |(at_ms, step)| {
                    format!("track {number} at {at_ms:.3} ms step {step:.3} ms")
                })
        })
        .collect();
    check(
        checks,
        "no audio gap or overlap away from the seams",
        inner.is_empty(),
        format!(
            "{} found, first {:?}; mean steps {:?}",
            inner.len(),
            inner.iter().take(16).collect::<Vec<_>>(),
            audio
                .iter()
                .map(|(number, mean, count, _)| (number, *mean, *count))
                .collect::<Vec<_>>()
        ),
    );
    match env.mode {
        Mode::Av1 => {
            check(
                checks,
                "every AV1 frame carries a Dolby Vision RPU (T.35 metadata OBU)",
                video.rpu_frames == frames && frames > 0,
                format!("{} of {frames} frames", video.rpu_frames),
            );
            check(
                checks,
                "the av1C says 10-bit and the track maps a Dolby Vision profile 10 record",
                video.av1_bit_depth == Some(10) && video.dv_profile == Some(10),
                format!("{:?} {:?}", video.av1_bit_depth, video.mappings),
            );
        }
        Mode::Remux if disc.has_dolby_vision() => check(
            checks,
            "every HEVC frame carries a Dolby Vision RPU and its enhancement layer",
            video.rpu_frames == frames
                && (video.el_frames == frames || video.addition_blocks == frames)
                && frames > 0,
            format!(
                "RPU {}, EL NAL {} and BlockAdditions {} of {frames} frames; {:?}",
                video.rpu_frames, video.el_frames, video.addition_blocks, video.mappings
            ),
        ),
        Mode::Remux => {}
    }
    let disc_chapters: Vec<f64> = disc
        .chapters
        .iter()
        .map(|chapter| ns_45k(chapter.at_45k))
        .collect();
    let chapter_error_ms = file
        .chapters_ns
        .iter()
        .zip(&disc_chapters)
        .map(|(file, disc)| ((*file as f64) - disc).abs() / 1e6)
        .fold(0.0f64, f64::max);
    check(
        checks,
        "the chapter starts are the disc title's to within a millisecond",
        file.chapters_ns.len() == disc_chapters.len() && chapter_error_ms < 1.0,
        format!(
            "{} chapters in the file, {} on the disc, largest difference {chapter_error_ms:.6} ms",
            file.chapters_ns.len(),
            disc_chapters.len()
        ),
    );
    let tracks: Vec<&inspect::Track> = file.tracks.values().collect();
    let mut report = serde_json::json!({
        "timestamp_scale": scale,
        "frame_ms": frame_ms,
        "tracks": tracks,
        "chapters_ns": file.chapters_ns,
        "disc_chapters_ns": disc_chapters,
        "seams": seam_gaps,
        "audio_irregular_steps": audio.iter().map(|(number, mean, count, listed)| serde_json::json!({
            "track": number, "mean_step_ms": mean, "count": count,
            "first": listed.iter().take(64).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "video_frames": inspect::video_timeline(&file).map(|times| times.len()),
    });
    if let Some(reference) = &env.reference {
        let other = read(reference.clone()).await;
        let ours = inspect::video_timeline(&file);
        let theirs = inspect::video_timeline(&other);
        let frames = |times: &Option<Vec<i64>>| times.as_ref().map(Vec::len);
        let first_difference = match (&ours, &theirs) {
            (Some(ours), Some(theirs)) => ours
                .iter()
                .zip(theirs)
                .position(|(ours, theirs)| ours != theirs),
            _ => None,
        };
        check(
            checks,
            "the video timeline (every frame's time) is the reference copy's",
            ours.is_some() && ours == theirs && other.timestamp_scale == scale,
            format!(
                "{:?} frames against {:?}, first difference at frame {first_difference:?}",
                frames(&ours),
                frames(&theirs)
            ),
        );
        let counts = |file: &inspect::Inspected| {
            file.tracks
                .values()
                .filter(|track| track.kind != 1)
                .map(|track| (track.codec_id.clone(), track.blocks))
                .collect::<Vec<_>>()
        };
        check(
            checks,
            "every audio and subtitle track has the reference copy's block count",
            counts(&file) == counts(&other),
            format!("{:?} against {:?}", counts(&file), counts(&other)),
        );
        report["reference_video_frames"] = serde_json::json!(frames(&theirs));
        report["first_timeline_difference"] = serde_json::json!(first_difference);
    }
    write_json(&env.out.join("inspect.json"), &report);
}

/// The inspection alone, over a file an earlier run placed: ignored, and
/// skipped unless `SCRYER_DISC_E2E_INSPECT` (the placed file),
/// `SCRYER_DISC_E2E_DISC_JOB` (that run's `disc-job.json`) and
/// `SCRYER_DISC_E2E_OUT` (where `inspect.json` goes) are set.
/// `SCRYER_DISC_E2E_PROFILE` and `SCRYER_DISC_E2E_REFERENCE` apply as in
/// the full run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "reads a real placed file; see the test's doc"]
async fn a_placed_disc_title_is_inspected() {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let (Some(path), Some(job), Some(out)) = (
        var("SCRYER_DISC_E2E_INSPECT"),
        var("SCRYER_DISC_E2E_DISC_JOB"),
        var("SCRYER_DISC_E2E_OUT"),
    ) else {
        eprintln!("[e2e] skipped: SCRYER_DISC_E2E_INSPECT is not set");
        return;
    };
    refuse_media_volume(&out);
    let disc: DiscRemux =
        serde_json::from_slice(&std::fs::read(job).expect("the disc job")).expect("parses");
    let env = Env {
        root: PathBuf::new(),
        ffmpeg: PathBuf::new(),
        worker: PathBuf::new(),
        out,
        mode: match std::env::var("SCRYER_DISC_E2E_PROFILE").as_deref() {
            Ok("av1") => Mode::Av1,
            _ => Mode::Remux,
        },
        runtime_minutes: 0,
        encode_limit: Duration::ZERO,
        finish_encode: true,
        pick: None,
        reference: var("SCRYER_DISC_E2E_REFERENCE"),
        bound: Duration::ZERO,
    };
    let mut checks = Vec::new();
    inspect_placed(&env, &disc, &path, &mut checks).await;
    write_json(&env.out.join("inspect-checks.json"), &checks);
    let failed: Vec<&str> = checks
        .iter()
        .filter(|check| !check.passed)
        .map(|check| check.name)
        .collect();
    assert!(failed.is_empty(), "failed checks: {failed:?}");
}
