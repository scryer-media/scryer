//! A real Blu-ray folder imported end to end, by hand: the completed
//! download's import reads the disc and queues its disc job, the dispatcher
//! gives the job to Scryer's own ffmpeg, each play item's copy is joined into
//! the title's file, and the import places it. Ignored, and skipped unless
//! these are set:
//!
//! - `SCRYER_DISC_E2E_ROOT`: the completed download's folder, which holds the
//!   disc folder (the directory with `BDMV`). Only read; the test makes no
//!   file under it and refuses any import from it.
//! - `SCRYER_DISC_E2E_FFMPEG`: the ffmpeg Scryer manages.
//! - `SCRYER_DISC_E2E_JOIN`: the `disc_join_shim` example of
//!   `scryer-interface-transcode-link`, which runs the shipped join (this
//!   crate cannot link it).
//! - `SCRYER_DISC_E2E_OUT`: an empty folder for the library, Scryer's
//!   scratch and the report.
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

use super::*;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[path = "disc_e2e_inspect.rs"]
mod inspect;

use crate::transcoding::jobs::{
    AssembledFile, AssemblyFailure, AssemblyRequest, DiscAppendFailure, DiscAppendFault,
    DiscAppendRequest, DiscAppended, TranscodeAssembler, TranscodeJob, TranscodeJobState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Remux,
    Av1,
}

struct Env {
    root: PathBuf,
    ffmpeg: PathBuf,
    join: PathBuf,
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
        join: var("SCRYER_DISC_E2E_JOIN")?,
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

/// Moves and hard-links on one volume and never copies, so a title of tens
/// of gigabytes is not read whole. Refuses every file under the disc's
/// download, which an import of a disc must never place, move or remove.
struct NoCopyImporter {
    download: PathBuf,
    scratch: PathBuf,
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

/// The size, identity and a BLAKE3 of the first mebibyte.
fn sampled_snapshot(path: &Path) -> AppResult<scryer_domain::ImportSourceSnapshot> {
    use std::io::Read as _;
    use std::os::unix::fs::MetadataExt as _;
    let metadata =
        std::fs::metadata(path).map_err(|error| AppError::Repository(error.to_string()))?;
    let mut sample = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(1 << 20).read_to_end(&mut sample))
        .map_err(|error| AppError::Repository(error.to_string()))?;
    Ok(scryer_domain::ImportSourceSnapshot {
        identity: scryer_domain::ImportSourceIdentity {
            file: scryer_domain::ImportFileIdentity {
                len: metadata.len(),
                modified: metadata.modified().ok(),
                dev: metadata.dev(),
                ino: metadata.ino(),
            },
            kind: scryer_domain::ImportSourceIdentityKind::Regular,
        },
        proof: scryer_domain::ImportContentProof {
            size_bytes: metadata.len(),
            sample_bytes: sample.len() as u64,
            sample_blake3: blake3::hash(&sample).to_hex().to_string(),
        },
    })
}

#[async_trait::async_trait]
impl FileImporter for NoCopyImporter {
    async fn snapshot_import_source(
        &self,
        source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        sampled_snapshot(source)
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        self.refuse_download(source)?;
        if let Some(expected) = expected_source
            && &sampled_snapshot(source)? != expected
        {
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
        let snapshot = sampled_snapshot(source)?;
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

/// The shipped join, run as the `disc_join_shim` command; each call's wall
/// time is kept.
struct ShimAssembler {
    join: PathBuf,
    work: PathBuf,
    calls: std::sync::Mutex<Vec<(String, Duration)>>,
}

impl ShimAssembler {
    async fn run(&self, what: String, args: Vec<std::ffi::OsString>) -> Result<String, String> {
        let started = Instant::now();
        let output = tokio::process::Command::new(&self.join)
            .args(&args)
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|error| format!("the join command did not run: {error}"))?;
        self.calls
            .lock()
            .unwrap()
            .push((what.clone(), started.elapsed()));
        let line = String::from_utf8_lossy(&output.stdout).trim().to_string();
        eprintln!(
            "[e2e] join {what}: {line} ({:.1}s){}",
            started.elapsed().as_secs_f64(),
            if output.status.success() {
                String::new()
            } else {
                format!(" stderr: {}", String::from_utf8_lossy(&output.stderr))
            }
        );
        if output.status.success() {
            Ok(line)
        } else {
            Err(format!(
                "the join command failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }
}

fn finished_file(words: &[&str]) -> Option<AssembledFile> {
    Some(AssembledFile {
        size: words.first()?.parse().ok()?,
        blake3: (*words.get(1)?).to_string(),
        tracks: None,
        source_edges: None,
        copy_mismatch: None,
    })
}

#[async_trait::async_trait]
impl TranscodeAssembler for ShimAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(&self, request: AssemblyRequest) -> Result<AssembledFile, AssemblyFailure> {
        let path = |path: &Option<PathBuf>| {
            path.as_ref()
                .map_or_else(|| "-".into(), |path| path.clone().into_os_string())
        };
        let mut args: Vec<std::ffi::OsString> = vec![
            "assemble".into(),
            request.job_id.clone().into(),
            request.output.clone().into_os_string(),
            path(&request.side.first().map(|side| side.path.clone())),
            request.side_tracks.to_string().into(),
            path(
                &request
                    .metadata
                    .as_ref()
                    .map(|metadata| metadata.source.clone()),
            ),
            if request
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata.attachments)
            {
                "1".into()
            } else {
                "0".into()
            },
        ];
        args.extend(
            request
                .video_segments
                .iter()
                .map(|segment| segment.clone().into_os_string()),
        );
        let line = self
            .run(format!("assemble {}", request.job_id), args)
            .await
            .map_err(|detail| AssemblyFailure { code: None, detail })?;
        let words: Vec<&str> = line.split(' ').collect();
        match words.first() {
            Some(&"assembled") => finished_file(&words[1..]).ok_or_else(|| AssemblyFailure {
                code: None,
                detail: line.clone(),
            }),
            _ => Err(AssemblyFailure {
                code: words
                    .get(2)
                    .filter(|code| **code != "-")
                    .map(|code| code.to_string()),
                detail: line.clone(),
            }),
        }
    }

    async fn append_disc(
        &self,
        request: DiscAppendRequest,
    ) -> Result<DiscAppended, DiscAppendFailure> {
        let other = |detail: String| DiscAppendFailure {
            fault: DiscAppendFault::Other,
            code: None,
            track: None,
            detail,
        };
        let description = self.work.join(format!(
            "disc-{}-item-{}.json",
            request.job_id, request.item
        ));
        let bytes = crate::transcoding::jobs::encode_link_json(&request.disc)
            .ok_or_else(|| other("the disc description did not encode".into()))?;
        std::fs::write(&description, bytes).map_err(|error| other(error.to_string()))?;
        let args: Vec<std::ffi::OsString> = vec![
            "append".into(),
            request.job_id.clone().into(),
            description.clone().into_os_string(),
            request.item.to_string().into(),
            request
                .piece
                .clone()
                .map_or_else(|| "-".into(), PathBuf::into_os_string),
            request.output.clone().into_os_string(),
            request.record.clone().into_os_string(),
        ];
        let line = self
            .run(format!("append item {}", request.item), args)
            .await
            .map_err(other)?;
        let words: Vec<&str> = line.split(' ').collect();
        match words.first() {
            Some(&"appended") => words
                .get(1)
                .and_then(|next| next.parse().ok())
                .map(|next| DiscAppended::Appended { next })
                .ok_or_else(|| other(line.clone())),
            Some(&"finished") => finished_file(&words[1..])
                .map(DiscAppended::Finished)
                .ok_or_else(|| other(line.clone())),
            _ => Err(DiscAppendFailure {
                fault: match words.get(1) {
                    Some(&"seam_check") => DiscAppendFault::SeamCheck,
                    Some(&"tracks") => DiscAppendFault::Tracks,
                    Some(&"dolby_vision") => DiscAppendFault::DolbyVision,
                    _ => DiscAppendFault::Other,
                },
                code: words
                    .get(2)
                    .filter(|code| **code != "-")
                    .map(|code| code.to_string()),
                track: words.get(3).and_then(|track| track.parse().ok()),
                detail: line.clone(),
            }),
        }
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

fn codec(stream: &scryer_media_types::StreamDetail) -> String {
    stream
        .codec
        .as_ref()
        .map_or_else(|| "?".to_string(), |codec| codec.as_str().to_string())
}

/// The audio or subtitle streams of `details`, as `codec:language`.
fn streams_of(
    details: &scryer_media_types::AnalysisDetails,
    kind: scryer_media_types::StreamKind,
) -> Vec<String> {
    details
        .streams
        .iter()
        .filter(|stream| stream.kind == kind)
        .map(|stream| {
            format!(
                "{}:{}",
                codec(stream),
                stream.language.as_deref().unwrap_or("-")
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "runs on a real disc; see the module's header"]
async fn a_real_disc_is_imported_through_its_disc_job() {
    let Some(env) = env() else {
        eprintln!("[e2e] skipped: SCRYER_DISC_E2E_* is not set");
        return;
    };
    let started = Instant::now();
    let library_root = env.out.join("library");
    let scratch = env.out.join("scratch");
    let work = env.out.join("work");
    for dir in [&library_root, &scratch, &work] {
        std::fs::create_dir_all(dir).expect("output folders");
    }
    let disc_before = manifest(&env.root);
    eprintln!("[e2e] the download holds {} files", disc_before.len());

    // The application, as `disposition_fixture` builds it, with the real
    // disc reader, analyzer and disk service, Scryer's own ffmpeg and the
    // shipped join.
    let download_client = Arc::new(StubDownloadClient::default());
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (base_app, user) = bootstrap_with_cleanup_tracking(
        download_client.clone(),
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
    );
    let media_files = Arc::new(MockMediaFileRepo::default());
    let import_repo = Arc::new(TrackingImportRepo::default());
    let mut app = base_app.with_test_overrides(|services| {
        services
            .with_imports(import_repo.clone())
            .with_file_importer(Arc::new(NoCopyImporter {
                download: env.root.clone(),
                scratch: scratch.clone(),
            }))
            .with_media_files(media_files.clone())
    });
    let assembler = Arc::new(ShimAssembler {
        join: env.join.clone(),
        work: work.clone(),
        calls: Default::default(),
    });
    app.services.config.transcode_assembler = assembler.clone();
    app.services.config.transcode_scratch = Some(scratch.clone());
    app.services.config.managed_ffmpeg = Arc::new(
        crate::transcoding::local_ffmpeg::InMemoryManagedFfmpeg::new(Some(env.ffmpeg.clone())),
    );
    // Never reached: nothing here looks the newest worker release up.
    app.services.config.transcode_worker_releases = Arc::new(
        crate::transcoding::workers::WorkerReleaseLookup::new("http://127.0.0.1:9/unused"),
    );

    let config =
        create_enabled_download_client_config(&app, &user, "Primary NZBGet", "nzbget").await;
    let movie_library = app
        .services
        .catalog
        .libraries
        .default_for_facet(MediaFacet::Movie)
        .await
        .expect("library lookup")
        .expect("movie library exists");
    app.services
        .catalog
        .libraries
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
    let title = app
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
    app.services
        .catalog
        .titles
        .set_folder_path(&title.id, &title_folder.to_string_lossy())
        .await
        .expect("the title's folder");
    app.services
        .workflow
        .acquisition_scope_states
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: Id::new().0,
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_facet: Some(MediaFacet::Movie.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            media_type: "movie".to_string(),
            status: AcquisitionScopeStatus::Grabbed,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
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
    download_submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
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
    let mut completed = completed_download_fixture_item(
        &item_id,
        &title.id,
        release_title,
        env.root.to_string_lossy().as_ref(),
    );
    completed.client_id = config.id.clone();
    completed.parameters.clear();
    *download_client.completed_downloads.lock().await = vec![completed.clone()];

    // The quality profile hands discs to a transcode profile that copies the
    // title, or encodes its video to AV1 and keeps Dolby Vision.
    let draft = match env.mode {
        Mode::Remux => crate::transcode_profiles::TranscodeProfileDraft {
            name: "Remux".to_string(),
            encoder: crate::transcode_profiles::TranscodeEncoder::RemoteWorker,
            level: crate::transcode_profiles::TranscodeLevel::Intermediate,
            video: None,
            audio: None,
        },
        Mode::Av1 => {
            let mut video = crate::transcode_profiles::tests::simple_video();
            video.quality_preset = None;
            video.quality_scale = Some(5);
            video.hdr = crate::transcode_profiles::TranscodeHdr::Keep;
            video.effort = crate::transcode_profiles::TranscodeEffort::Fast;
            video.by_content = false;
            crate::transcode_profiles::TranscodeProfileDraft {
                name: "AV1".to_string(),
                encoder: crate::transcode_profiles::TranscodeEncoder::RemoteWorker,
                level: crate::transcode_profiles::TranscodeLevel::Intermediate,
                video: Some(video),
                audio: None,
            }
        }
    };
    let profile = app
        .create_transcode_profile(&user, draft)
        .await
        .expect("the transcode profile");
    let quality_profile = app
        .resolve_quality_profile_for_title(&title)
        .await
        .expect("the quality profile");
    app.services
        .config
        .transcode_profiles
        .set_quality_profile_transcoding(crate::transcode_profiles::QualityProfileTranscoding {
            quality_profile_id: quality_profile.id.clone(),
            transcode_profile_id: profile.id.clone(),
            original: crate::transcode_profiles::TranscodeOriginal::Keep,
        })
        .await
        .expect("the policy");
    app.set_transcode_local_ffmpeg_enabled(&user, true)
        .await
        .expect("Scryer's own ffmpeg turned on");

    eprintln!(
        "[e2e] host tier {:?}",
        app.transcode_queue().local.host_tier()
    );
    let stop = tokio_util::sync::CancellationToken::new();
    let dispatcher = {
        let app = app.clone();
        let stop = stop.clone();
        tokio::spawn(async move { app.run_transcode_dispatcher(stop).await })
    };

    let import_started = Instant::now();
    let result = crate::import_workflow::import_completed_download(&app, &user, &completed)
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
    let mut checks = Vec::new();
    if let Some(pick) = env.pick.as_deref() {
        let open = app
            .services
            .config
            .transcode_jobs
            .list_open(100)
            .await
            .expect("open jobs");
        let held = open.is_empty()
            && result.reason_code.as_deref()
                != Some(crate::error_reasons::import::DISC_REMUX_QUEUED);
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
        app.services
            .identity
            .users
            .create(user.clone())
            .await
            .expect("seed the manual import's actor");
        let preview = crate::begin_manual_import_selection(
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
                "hold_reason": folder.and_then(|folder| folder.hold_reason),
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
                folder.and_then(|folder| folder.hold_reason),
                picked.map(|title| (title.duration_seconds, title.clip_count, title.dolby_vision))
            ),
        );
        let candidate_id = disc_file
            .expect("the dialog lists a disc clip")
            .candidate_id
            .clone();
        let queued = app
            .queue_manual_import_selection(
                &user,
                preview.selection_id.clone(),
                vec![crate::ManualImportCandidateMapping {
                    candidate_id,
                    episode_ids: Vec::new(),
                    series_movie_link_id: None,
                    disc_selection: Some(scryer_media_types::DiscSelection {
                        title_id: Some(pick.to_string()),
                        episode_mappings: Vec::new(),
                    }),
                    profile_slot: None,
                }],
            )
            .await
            .expect("the pick is queued");
        let record = app
            .services
            .workflow
            .imports
            .get_import_by_id(&queued.import_id)
            .await
            .expect("the manual import's record")
            .expect("the manual import's record exists");
        let payload: crate::ManualImportRequestPayload =
            serde_json::from_str(&record.payload_json).expect("the queued payload");
        let (status, result_json) =
            crate::execute_queued_manual_import(&app, &queued.import_id, &payload)
                .await
                .expect("the manual import runs");
        app.update_import_status_and_notify(&queued.import_id, status, result_json.clone())
            .await
            .expect("the manual import's result is stored");
        let executed = result_json
            .as_deref()
            .and_then(|json| serde_json::from_str::<crate::ManualImportExecutionResult>(json).ok());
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
                && results[0].reason_code.as_deref()
                    == Some(crate::error_reasons::import::DISC_REMUX_QUEUED)
                && results[0].error_code.is_none(),
            format!("{status:?} {results:?}"),
        );
    } else {
        check(
            &mut checks,
            "import queues the disc job",
            result.reason_code.as_deref() == Some(crate::error_reasons::import::DISC_REMUX_QUEUED),
            format!("{:?} {:?}", result.decision, result.reason_code),
        );
    }
    let jobs = app
        .services
        .config
        .transcode_jobs
        .list_open(100)
        .await
        .expect("open jobs");
    let Some(job) = jobs.into_iter().next() else {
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
    // for the limit.
    let mut last = String::new();
    let mut encode_started: Option<Instant> = None;
    let mut copy_ended: Option<Duration> = None;
    let mut ticker = tokio::time::interval(Duration::from_secs(10));
    let ended: TranscodeJob = loop {
        ticker.tick().await;
        let now: TranscodeJob = app
            .services
            .config
            .transcode_jobs
            .get(&job.id)
            .await
            .expect("job read")
            .expect("job kept");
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
        let encoding = stage
            .is_some_and(|(stage, _)| stage == crate::transcoding::jobs::disc::DiscStage::Encode);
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
    let disc_tracks = |kind: crate::transcoding::jobs::disc::DiscTrackKind| {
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
            let path = segment.clone();
            let details = tokio::task::spawn_blocking(move || mediaprobe::probe(&path))
                .await
                .expect("probe")
                .expect("the segment probes");
            let video = details
                .streams
                .iter()
                .find(|stream| stream.kind == scryer_media_types::StreamKind::Video);
            probed.push(serde_json::json!({
                "segment": segment.file_name().map(|name| name.to_string_lossy().into_owned()),
                "bytes": std::fs::metadata(segment).map(|metadata| metadata.len()).unwrap_or(0),
                "seconds": details.duration_seconds,
                "codec": video.map(codec),
                "height": video.and_then(|video| video.height),
                "dovi": video.and_then(|video| video.metadata.hdr.dovi.clone()),
                "hdr10": video.and_then(|video| video.metadata.hdr.hdr10),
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
        let placed: Vec<_> = media_files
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
            let details = {
                let path = path.clone();
                tokio::task::spawn_blocking(move || mediaprobe::probe(&path))
                    .await
                    .expect("probe")
                    .expect("the placed file probes")
            };
            write_json(&env.out.join("placed-probe.json"), &details);
            eprintln!("[e2e] placed {} ({size} bytes)", path.display());
            let video = details
                .streams
                .iter()
                .find(|stream| stream.kind == scryer_media_types::StreamKind::Video);
            let duration = details.duration_seconds.unwrap_or(0.0);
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
                video.is_some_and(|video| {
                    codec(video) == expected_codec && video.height == Some(2160)
                }),
                format!(
                    "{:?}",
                    video.map(|video| (codec(video), video.width, video.height))
                ),
            );
            let dovi = video.and_then(|video| video.metadata.hdr.dovi.clone());
            match env.mode {
                Mode::Remux if disc.has_dolby_vision() => check(
                    &mut checks,
                    "the video carries a Dolby Vision profile 7 record with its enhancement layer",
                    dovi.as_ref().is_some_and(|dovi| {
                        dovi.profile == Some(7) && dovi.enhancement_layer_present == Some(true)
                    }),
                    format!("{dovi:?}"),
                ),
                Mode::Remux => check(
                    &mut checks,
                    "the disc title has no Dolby Vision layer and the video no Dolby Vision record",
                    dovi.is_none(),
                    format!("{dovi:?}"),
                ),
                Mode::Av1 => check(
                    &mut checks,
                    "the video carries a Dolby Vision profile 10 record",
                    dovi.as_ref().is_some_and(|dovi| dovi.profile == Some(10)),
                    format!("{dovi:?}"),
                ),
            }
            if env.mode == Mode::Av1 {
                check(
                    &mut checks,
                    "the AV1 video is 10-bit (probe)",
                    video.is_some_and(|video| {
                        video
                            .metadata
                            .pixel_format
                            .as_deref()
                            .is_some_and(|format| format.contains("10"))
                    }),
                    format!("{:?}", video.map(|video| &video.metadata.pixel_format)),
                );
            }
            check(
                &mut checks,
                "the video is HDR10",
                video.is_some_and(|video| video.metadata.hdr.hdr10 == Some(true)),
                format!("{:?}", video.map(|video| video.metadata.hdr.hdr10)),
            );
            check(
                &mut checks,
                "exactly one video track",
                details
                    .streams
                    .iter()
                    .filter(|stream| stream.kind == scryer_media_types::StreamKind::Video)
                    .count()
                    == 1,
                String::new(),
            );
            let audio = streams_of(&details, scryer_media_types::StreamKind::Audio);
            let disc_audio = disc_tracks(crate::transcoding::jobs::disc::DiscTrackKind::Audio);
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
            let subtitles = streams_of(&details, scryer_media_types::StreamKind::Subtitle);
            let disc_subtitles =
                disc_tracks(crate::transcoding::jobs::disc::DiscTrackKind::Subtitle);
            check(
                &mut checks,
                "the PGS subtitles are the disc title's, in order",
                subtitles == disc_subtitles
                    && subtitles.iter().all(|track| track.starts_with("hdmv_pgs")),
                format!("file {subtitles:?}, disc {disc_subtitles:?}"),
            );
            // mediaprobe counts Matroska chapters without listing them; their
            // times are compared outside this test.
            let file_chapters = details
                .chapter_count
                .map_or(details.chapters.len(), |count| count as usize);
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
async fn inspect_placed(
    env: &Env,
    disc: &crate::transcoding::jobs::disc::DiscRemux,
    path: &Path,
    checks: &mut Vec<Check>,
) {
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
        "video_timeline": inspect::video_timeline_digest(&file),
    });
    if let Some(reference) = &env.reference {
        let other = read(reference.clone()).await;
        let ours = inspect::video_timeline_digest(&file);
        let theirs = inspect::video_timeline_digest(&other);
        check(
            checks,
            "the video timeline (every frame's time) is the reference copy's",
            ours.is_some() && ours == theirs && other.timestamp_scale == scale,
            format!("{ours:?} against {theirs:?}"),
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
        report["reference_video_timeline"] = serde_json::json!(theirs);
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
    let disc: crate::transcoding::jobs::disc::DiscRemux =
        serde_json::from_slice(&std::fs::read(job).expect("the disc job")).expect("parses");
    let env = Env {
        root: PathBuf::new(),
        ffmpeg: PathBuf::new(),
        join: PathBuf::new(),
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
