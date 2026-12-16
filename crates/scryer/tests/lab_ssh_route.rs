//! Lab harness for the SSH transcode route against a real host.
//!
//! Ignored, and a no-op unless `SCRYER_LAB_SSH_ADDR` is set, so it never runs
//! in CI. It assembles Scryer the way `main` does (SQLite datastore, the real
//! services, the Matroska join) and drives jobs through the real dispatcher,
//! executor, source server, piece pulls and join. SSH reaches the host
//! through a local TCP relay the harness owns, so a case can cut or freeze the
//! connection from this side.
//!
//! Every value comes from the environment; nothing about a real host is kept
//! here. The examples below are invented.
//!
//! - `SCRYER_LAB_SSH_ADDR`: the host's `ip:port`, e.g. `192.0.2.10:22`.
//! - `SCRYER_LAB_SSH_USER`: the login, e.g. `lab-runner`.
//! - `SCRYER_LAB_SSH_KEY_FILE`: the private key for that login, e.g.
//!   `/path/to/lab-key`. It is read at run time into memory and from there
//!   into the run's proxy configuration, encrypted with a key made for the
//!   run, inside `SCRYER_LAB_WORK`; nothing else keeps it.
//! - `SCRYER_LAB_SSH_HOST_KEY`: the expected `SHA256:` host key fingerprint,
//!   e.g. `SHA256:AAAAexampleexampleexampleexampleexampleexample`; the run
//!   stops when the pin taken on first connect differs.
//! - `SCRYER_LAB_SSH_INSPECT`: the `ssh` destination used only to list the
//!   test folder and its processes and to copy fixtures in, e.g.
//!   `lab-runner@lab-host.example`.
//! - `SCRYER_LAB_REMOTE_DIR`: the host's test folder, holding `ffmpeg`,
//!   `scratch/` and `lib/`, e.g. `/srv/scryer-lab`.
//! - `SCRYER_LAB_FIXTURES`: a local folder of synthetic sources
//!   (`hevc10_short.mkv`, `hevc10_long.mkv`, `twoaudio.mkv`,
//!   `hevc10_short_differs.mkv`), e.g. `/path/to/lab-fixtures`.
//! - `SCRYER_LAB_WORK`: a local folder for the database and library, e.g.
//!   `/path/to/lab-work`; emptied by the caller after the run.
//! - `SCRYER_LAB_CASES`: comma-separated case names; all when unset.
//! - `SCRYER_LAB_ACT_AFTER`, `SCRYER_LAB_RESUME`: set by the cases that need
//!   them; see where they are read.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use scryer_application::transcode_profiles::{
    TranscodeAudio, TranscodeAudioAction, TranscodeAudioChannels, TranscodeAudioFormat,
    TranscodeAudioLanguages, TranscodeBitDepth, TranscodeEffort, TranscodeEncoder,
    TranscodeHardware, TranscodeHdr, TranscodeLevel, TranscodeLosslessAudio, TranscodeProfileDraft,
    TranscodeResolution, TranscodeVideo, TranscodeVideoFormat,
};
use scryer_application::transcoding::executors::ExecutorRef;
use scryer_application::transcoding::jobs::{TranscodeJob, TranscodeJobState};
use scryer_application::transcoding::ssh_hosts::TranscodeSshHostInput;
use scryer_application::transcoding::storage_mappings::StorageMappingInput;
use scryer_application::{
    AppUseCase, FacetRegistry, InsertMediaFileInput, JobKey, JwtAuthConfig, MediaFileAnalysis,
    MediaFileRepository, MovieFacetHandler, NewProxyConfig, SeriesFacetHandler, TitleRepository,
};
use scryer_domain::{MediaFacet, ProxyProviderType, Title, User};
use scryer_infrastructure_library::media::{
    search::media_file_store::MediaFileStore, titles::store::TitleStore,
};
use scryer_infrastructure_runtime::{DatastoreAssembly, DatastoreConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

const POLL: Duration = Duration::from_millis(500);

struct LabConfig {
    addr: SocketAddr,
    user: String,
    key_file: PathBuf,
    host_key: String,
    inspect: String,
    remote_dir: String,
    fixtures: PathBuf,
    work: PathBuf,
    cases: Option<HashSet<String>>,
}

impl LabConfig {
    fn from_env() -> Option<Self> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let addr = var("SCRYER_LAB_SSH_ADDR")?;
        Some(Self {
            addr: addr.parse().expect("SCRYER_LAB_SSH_ADDR is ip:port"),
            user: var("SCRYER_LAB_SSH_USER").expect("SCRYER_LAB_SSH_USER"),
            key_file: var("SCRYER_LAB_SSH_KEY_FILE")
                .expect("SCRYER_LAB_SSH_KEY_FILE")
                .into(),
            host_key: var("SCRYER_LAB_SSH_HOST_KEY").expect("SCRYER_LAB_SSH_HOST_KEY"),
            inspect: var("SCRYER_LAB_SSH_INSPECT").expect("SCRYER_LAB_SSH_INSPECT"),
            remote_dir: var("SCRYER_LAB_REMOTE_DIR").expect("SCRYER_LAB_REMOTE_DIR"),
            fixtures: var("SCRYER_LAB_FIXTURES")
                .expect("SCRYER_LAB_FIXTURES")
                .into(),
            work: var("SCRYER_LAB_WORK").expect("SCRYER_LAB_WORK").into(),
            cases: var("SCRYER_LAB_CASES")
                .map(|list| list.split(',').map(|s| s.trim().to_string()).collect()),
        })
    }

    fn wants(&self, case: &str) -> bool {
        self.cases.as_ref().is_none_or(|cases| cases.contains(case))
    }
}

/// Local wall clock, for the log, labelled with its offset from UTC.
fn now() -> String {
    clock(chrono::Local::now())
}

fn clock(at: chrono::DateTime<chrono::Local>) -> String {
    at.format("%H:%M:%S (UTC%:z)").to_string()
}

macro_rules! say {
    ($($arg:tt)*) => {{
        println!("[{}] {}", now(), format!($($arg)*));
    }};
}

// ---------------------------------------------------------------------------
// The relay: SSH goes through it, so a case can cut or freeze the connection.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Pass,
    /// Close every relayed connection and refuse new ones.
    Cut,
    /// Stop carrying bytes, keeping the sockets open.
    Freeze,
    /// Carry bytes from the host at [`SLOW_RATE`], so a segment being
    /// brought back is still in flight when a case acts.
    Slow,
}

/// Bytes per second from the host while the relay is [`Mode::Slow`].
const SLOW_RATE: u64 = 32 * 1024;

struct Relay {
    addr: SocketAddr,
    mode: watch::Sender<Mode>,
    _rt: Runtime,
}

impl Relay {
    /// A relay on `port` (0 picks one).
    fn start(target: SocketAddr, port: u16) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("relay runtime");
        let listener = rt
            .block_on(TcpListener::bind(("127.0.0.1", port)))
            .expect("relay bind");
        let addr = listener.local_addr().expect("relay address");
        let (mode, rx) = watch::channel(Mode::Pass);
        rt.spawn(async move {
            loop {
                let Ok((inbound, _)) = listener.accept().await else {
                    return;
                };
                if *rx.borrow() == Mode::Cut {
                    drop(inbound);
                    continue;
                }
                tokio::spawn(pipe(inbound, target, rx.clone()));
            }
        });
        Self {
            addr,
            mode,
            _rt: rt,
        }
    }

    fn set(&self, mode: Mode) {
        self.mode.send_replace(mode);
    }
}

async fn pipe(inbound: TcpStream, target: SocketAddr, rx: watch::Receiver<Mode>) {
    let Ok(outbound) = TcpStream::connect(target).await else {
        return;
    };
    let _ = inbound.set_nodelay(true);
    let _ = outbound.set_nodelay(true);
    let (ri, wi) = inbound.into_split();
    let (ro, wo) = outbound.into_split();
    tokio::select! {
        _ = carry(ri, wo, rx.clone(), false) => {}
        _ = carry(ro, wi, rx.clone(), true) => {}
        _ = until_cut(rx) => {}
    }
}

async fn carry(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    mut rx: watch::Receiver<Mode>,
    from_host: bool,
) {
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = match from.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        loop {
            let mode = *rx.borrow_and_update();
            match mode {
                Mode::Pass => break,
                Mode::Slow => {
                    if from_host {
                        // The relay's own rate limit, not a wait in a test.
                        let pace = Duration::from_secs_f64(n as f64 / SLOW_RATE as f64);
                        tokio::time::sleep(pace).await;
                    }
                    break;
                }
                Mode::Cut => return,
                Mode::Freeze => {
                    if rx.changed().await.is_err() {
                        return;
                    }
                }
            }
        }
        if to.write_all(&buf[..n]).await.is_err() {
            return;
        }
    }
}

async fn until_cut(mut rx: watch::Receiver<Mode>) {
    loop {
        if *rx.borrow_and_update() == Mode::Cut {
            return;
        }
        if rx.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

// ---------------------------------------------------------------------------
// Scryer, assembled as `main` assembles it.

struct NoIndexers;

#[async_trait::async_trait]
impl scryer_application::IndexerClient for NoIndexers {}

struct NoDownloads;

#[async_trait::async_trait]
impl scryer_application::DownloadClient for NoDownloads {
    async fn submit_download(
        &self,
        _request: &scryer_application::DownloadClientAddRequest,
    ) -> scryer_application::AppResult<scryer_application::DownloadGrabResult> {
        Err(scryer_application::AppError::Validation(
            "the lab has no download client".to_string(),
        ))
    }
}

struct Scryer {
    rt: Runtime,
    app: AppUseCase,
    titles: TitleStore,
    media_files: MediaFileStore,
    stop: CancellationToken,
}

impl Scryer {
    fn start(work: &Path) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("app runtime");
        let data_dir = work.join("data");
        std::fs::create_dir_all(&data_dir).expect("data dir");
        let (app, titles, media_files) = rt.block_on(async {
            scryer_infrastructure_datastore::keystore::disable_platform_keystore_for_tests();
            let datastore = DatastoreAssembly::connect(DatastoreConfig::sqlite(
                format!("sqlite://{}", data_dir.join("scryer.db").display()),
                &data_dir,
                scryer_infrastructure_datastore::MigrationMode::Apply,
            ))
            .await
            .expect("datastore");
            datastore
                .bootstrap_encryption()
                .await
                .expect("encryption");
            // The transcode route never reaches the metadata gateway; it
            // points at a closed local port so nothing outside is called.
            let metadata_gateway =
                scryer_infrastructure_metadata::metadata::gateway::client::MetadataGatewayClient::new_with_enrollment_store(
                    "http://127.0.0.1:9/graphql".to_string(),
                    datastore.settings_store(),
                    scryer_infrastructure_metadata::metadata::gateway::client::SmgEnrollmentConfig {
                        registration_secret: None,
                    },
                );
            let services = datastore
                .app_services_builder(Arc::new(NoIndexers), Arc::new(NoDownloads))
                .with_metadata_gateway(Arc::new(metadata_gateway))
                .with_library_scanner(Arc::new(
                    scryer_infrastructure_library::media::libraries::scanner::FileSystemLibraryScanner::new(),
                ))
                .with_transcode_assembler(Arc::new(
                    scryer_interface_transcode_link::MatroskaJoinAssembler,
                ))
                .build();
            let mut registry = FacetRegistry::new();
            registry.register(Arc::new(MovieFacetHandler));
            registry.register(Arc::new(SeriesFacetHandler::new(MediaFacet::Series)));
            registry.register(Arc::new(SeriesFacetHandler::new(MediaFacet::Anime)));
            let app = AppUseCase::new(
                services,
                JwtAuthConfig {
                    issuer: "scryer-lab".to_string(),
                    jwt_signing_salt: "lab-salt".to_string(),
                    session_signing_salt: "lab-session-salt".to_string(),
                },
                Arc::new(registry),
            );
            (
                app,
                TitleStore::new(datastore.datastore()),
                MediaFileStore::new(datastore.datastore()),
            )
        });
        let stop = CancellationToken::new();
        {
            let app = app.clone();
            let stop = stop.clone();
            rt.spawn(async move { app.run_transcode_dispatcher(stop).await });
        }
        Self {
            rt,
            app,
            titles,
            media_files,
            stop,
        }
    }

    fn block<F: std::future::Future>(&self, f: F) -> F::Output {
        self.rt.block_on(f)
    }

    fn admin(&self) -> User {
        self.block(self.app.find_or_create_default_user())
            .expect("admin")
    }

    fn job(&self, admin: &User, id: &str) -> TranscodeJob {
        self.block(self.app.transcode_job(admin, id))
            .expect("job read")
    }

    /// The progress the job's activity run shows now.
    fn progress(&self, admin: &User, job: &TranscodeJob) -> Option<String> {
        let run_id = job.job_run_id.as_deref()?;
        let runs = self
            .block(self.app.list_job_runs(admin, JobKey::Transcode, 50))
            .ok()?;
        let run = runs.into_iter().find(|run| run.id == run_id)?;
        let p = &run.activity.progress;
        Some(format!(
            "done={:?} total={:?} rate={:?} phase={:?} eta={:?}",
            p.done,
            p.total,
            p.rate.map(|r| r.round()),
            p.phase,
            p.estimated_finish_at
                .map(|at| clock(at.with_timezone(&chrono::Local)))
        ))
    }

    /// Stop the dispatcher and drop the runtime, ending every task and
    /// connection it holds, as a process exit would.
    fn kill(self) {
        self.stop.cancel();
        drop(self.app);
        self.rt.shutdown_timeout(Duration::from_secs(5));
    }
}

// ---------------------------------------------------------------------------
// The host, inspected over plain ssh: listings, processes, nice values.

struct Host<'a> {
    cfg: &'a LabConfig,
}

impl Host<'_> {
    fn sh(&self, script: &str) -> String {
        let mut child = Command::new("ssh")
            .arg(&self.cfg.inspect)
            .arg("nice -n 19 bash -s")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("ssh");
        {
            use std::io::Write;
            let mut stdin = child.stdin.take().expect("stdin");
            stdin.write_all(script.as_bytes()).expect("script");
        }
        let out = child.wait_with_output().expect("ssh output");
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        text
    }

    /// `ls -la` of the test folder, its scratch and run folders, and every
    /// process on the scratch path with its nice value and threads.
    fn inspect(&self, label: &str) {
        let d = &self.cfg.remote_dir;
        let out = self.sh(&format!(
            r###"D='{d}'
echo "## ls -la $D"; ls -la "$D"
echo "## ls -la $D/scratch"; ls -la "$D/scratch"
for r in "$D"/scratch/.scryer-job-*; do [ -d "$r" ] && {{ echo "## ls -la $r"; ls -la "$r"; }}; done
echo "## pgrep -af ssh-route-test"; pgrep -af ssh-route-test || echo "(none)"
echo "## segment pulls"; pgrep -u "$(id -u)" -af '^cat -- v[0-9]+[.]mkv$' || echo "(none)"
echo "## ps -o pid,ppid,ni,nlwp,psr,etimes,args"
for p in $(pgrep -f ssh-route-test); do ps -o pid=,ppid=,ni=,nlwp=,psr=,etimes=,args= -p "$p" | cut -c1-400; done
for p in $(pgrep -f "^$D/ffmpeg"); do echo "affinity: $(taskset -pc "$p" 2>/dev/null)"; done
"###
        ));
        say!("--- host: {label}\n{out}--- end host: {label}");
    }

    /// Pids of the ffmpeg runs on the scratch path, the probe's short runs
    /// included.
    fn ffmpeg_pids(&self) -> Vec<String> {
        let d = &self.cfg.remote_dir;
        self.sh(&format!("pgrep -f '^{d}/ffmpeg' || true\n"))
            .split_whitespace()
            .map(str::to_string)
            .collect()
    }

    /// Whether a segment is being brought back (the pull's `cat` of a
    /// `v<n>.mkv`) while no ffmpeg of the pass runs.
    /// Seconds from `since` until the job's run folder is gone, polled once
    /// a second up to `bound`; None when it is still there.
    fn run_dir_gone_after(&self, job: &str, since: Instant, bound: Duration) -> Option<f64> {
        let dir = format!("{}/scratch/.scryer-job-{job}", self.cfg.remote_dir);
        while since.elapsed() < bound {
            if self
                .sh(&format!("[ -e '{dir}' ] || echo gone\n"))
                .contains("gone")
            {
                return Some(since.elapsed().as_secs_f64());
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        None
    }

    fn pull_in_flight(&self) -> bool {
        let d = &self.cfg.remote_dir;
        let out = self.sh(&format!(
            "pgrep -f '^{d}/ffmpeg' >/dev/null && echo ffmpeg\n\
             pgrep -u \"$(id -u)\" -f '^cat -- v[0-9]+[.]mkv$' >/dev/null && echo pull\n"
        ));
        !out.contains("ffmpeg") && out.contains("pull")
    }

    /// Whether an ffmpeg on the scratch path has run for at least `secs`
    /// seconds: a pass's, not one of the probe's short runs.
    fn pass_ffmpeg_up(&self, secs: u64) -> bool {
        let d = &self.cfg.remote_dir;
        let out = self.sh(&format!(
            "for p in $(pgrep -f '^{d}/ffmpeg'); do ps -o etimes= -p \"$p\"; done\n"
        ));
        out.split_whitespace()
            .filter_map(|t| t.parse::<u64>().ok())
            .any(|t| t >= secs)
    }

    /// Seconds from `since` until no ffmpeg of the pass runs, polling the
    /// host; `None` when it still ran after `bound`.
    fn ffmpeg_gone_after(&self, since: Instant, bound: Duration) -> Option<f64> {
        loop {
            if self.ffmpeg_pids().is_empty() {
                return Some(since.elapsed().as_secs_f64());
            }
            if since.elapsed() > bound {
                return None;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    fn copy_in(&self, local: &Path, remote_name: &str) {
        let dest = format!(
            "{}:{}/lib/{}",
            self.cfg.inspect, self.cfg.remote_dir, remote_name
        );
        let status = Command::new("scp")
            .arg("-q")
            .arg(local)
            .arg(&dest)
            .status()
            .expect("scp");
        assert!(status.success(), "copy to the host failed");
    }
}

// ---------------------------------------------------------------------------
// Seeding.

fn analysis_of(path: &Path) -> serde_json::Value {
    let details = scryer_application::probe_media_file(path).expect("mediaprobe reads the file");
    serde_json::to_value(details).expect("analysis as json")
}

/// The parts of an analysis a reader checks: container, duration, and per
/// stream its kind, codec, size, depth, channels, language and frames.
fn summary(details: &serde_json::Value) -> String {
    let mut out = String::new();
    let get = |v: &serde_json::Value, keys: &[&str]| -> Option<String> {
        keys.iter()
            .find_map(|k| v.get(*k).filter(|x| !x.is_null()).map(|x| x.to_string()))
    };
    out.push_str(&format!(
        "container={} duration={} ",
        get(details, &["container_format", "container"]).unwrap_or_default(),
        get(details, &["duration_seconds", "duration"]).unwrap_or_default(),
    ));
    if let Some(streams) = details.get("streams").and_then(|s| s.as_array()) {
        for (i, s) in streams.iter().enumerate() {
            // Every plain field the probe filled in.
            let fields: Vec<String> = s
                .as_object()
                .map(|map| {
                    let scalar =
                        |v: &serde_json::Value| !(v.is_null() || v.is_object() || v.is_array());
                    let mut fields = Vec::new();
                    for (k, v) in map {
                        if scalar(v) {
                            fields.push(format!("{k}={v}"));
                        } else if let Some(inner) = v.as_object() {
                            // One level down, where counts such as frames sit.
                            for (ik, iv) in inner.iter().filter(|(_, iv)| scalar(iv)) {
                                fields.push(format!("{k}.{ik}={iv}"));
                            }
                        }
                    }
                    fields
                })
                .unwrap_or_default();
            out.push_str(&format!("\n    #{i}: {}", fields.join(" ")));
        }
    }
    out
}

fn seed_source(scryer: &Scryer, file: &Path, name: &str) -> String {
    let details = analysis_of(file);
    let title_id = format!("title-{name}");
    scryer
        .block(scryer.titles.create(Title {
            id: title_id.clone(),
            name: format!("Synthetic Film {name}"),
            facet: MediaFacet::Movie,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: chrono::Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            root_folder_id: scryer_domain::root_folder_id_for_path("/synthetic-library"),
            folder_path: None,
        }))
        .expect("title stored");
    let size = std::fs::metadata(file).expect("source size").len();
    let file_id = scryer
        .block(scryer.media_files.insert_media_file(&InsertMediaFileInput {
            title_id,
            file_path: file.to_string_lossy().into_owned(),
            size_bytes: size as i64,
            ..Default::default()
        }))
        .expect("media file stored");
    let analysis: MediaFileAnalysis =
        serde_json::from_value(serde_json::json!({ "details": details })).expect("an analysis");
    scryer
        .block(
            scryer
                .media_files
                .update_media_file_analysis(&file_id, analysis),
        )
        .expect("analysis stored");
    file_id
}

fn profile(
    scryer: &Scryer,
    admin: &User,
    name: &str,
    format: TranscodeVideoFormat,
    effort: TranscodeEffort,
) -> String {
    scryer
        .block(scryer.app.create_transcode_profile(
            admin,
            TranscodeProfileDraft {
                name: name.to_string(),
                encoder: TranscodeEncoder::RemoteWorker,
                level: TranscodeLevel::Intermediate,
                video: Some(TranscodeVideo {
                    format,
                    resolution: TranscodeResolution::SameAsSource,
                    quality_preset: None,
                    quality_scale: Some(7),
                    hdr: TranscodeHdr::Keep,
                    bit_depth: TranscodeBitDepth::Ten,
                    effort,
                    hardware: TranscodeHardware::CpuOnly,
                    by_content: true,
                    ffmpeg: None,
                    rav1e: None,
                }),
                audio: Some(TranscodeAudio {
                    action: TranscodeAudioAction::ConvertEveryTrack,
                    format: TranscodeAudioFormat::Opus,
                    quality_preset: None,
                    bitrate_per_channel_kbps: Some(64),
                    channels: TranscodeAudioChannels::SameAsSource,
                    lossless: TranscodeLosslessAudio::Keep,
                    languages: TranscodeAudioLanguages::All,
                    ffmpeg: None,
                }),
            },
        ))
        .expect("profile created")
        .id
}

// ---------------------------------------------------------------------------
// Watching a job.

fn line(job: &TranscodeJob) -> String {
    format!(
        "state={:?} run={} failed_runs={} segments={} pieces={} reason={:?} facts={:?} detail={:?}",
        job.state,
        job.run,
        job.failed_runs,
        job.confirmed_segments,
        job.ledger.pieces.len(),
        job.reason,
        job.reason_facts,
        job.detail
            .as_deref()
            .map(|d| d.chars().take(300).collect::<String>()),
    )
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

/// Poll the job until `done` holds or `bound` passes, logging each change
/// and the progress the job run shows.
fn watch_job(
    scryer: &Scryer,
    admin: &User,
    id: &str,
    bound: Duration,
    mut done: impl FnMut(&TranscodeJob) -> bool,
) -> (TranscodeJob, bool) {
    let start = Instant::now();
    let mut last = String::new();
    let mut last_progress = String::new();
    loop {
        let job = scryer.job(admin, id);
        let now_line = line(&job);
        if now_line != last {
            say!(
                "  job {id} +{:.1}s {now_line}",
                start.elapsed().as_secs_f64()
            );
            last = now_line;
        }
        if let Some(p) = scryer.progress(admin, &job)
            && p != last_progress
        {
            say!("  progress +{:.1}s {p}", start.elapsed().as_secs_f64());
            last_progress = p;
        }
        if done(&job) {
            return (job, true);
        }
        if start.elapsed() > bound {
            return (job, false);
        }
        std::thread::sleep(POLL);
    }
}

fn report_output(job: &TranscodeJob) {
    say!(
        "  sources={:?} output={:?} size={:?} blake3={:?}",
        job.ledger.sources,
        job.output_path,
        job.output_size,
        job.output_blake3
    );
    if let Some(path) = &job.output_path {
        let details = analysis_of(Path::new(path));
        say!("  mediaprobe(output): {}", summary(&details));
    }
}

fn running(job: &TranscodeJob) -> bool {
    job.state == TranscodeJobState::Running
}

/// Wait for the job's pass to run on the host: the job running and the
/// pass's ffmpeg up for a few seconds. Inspect the host then, so the
/// listing shows ffmpeg's nice value and threads, and return the job.
fn mid_pass(scryer: &Scryer, admin: &User, host: &Host, id: &str) -> Option<TranscodeJob> {
    let (job, ok) = watch_job(scryer, admin, id, Duration::from_secs(600), |job| {
        running(job) || terminal(job.state)
    });
    if !ok || !running(&job) {
        return None;
    }
    // `SCRYER_LAB_ACT_AFTER`: how long the pass's ffmpeg has run before a
    // case acts, in seconds; 4 when unset. A value past the supervisor's
    // quiet limit shows a healthy run is not ended by it.
    let act_after = std::env::var("SCRYER_LAB_ACT_AFTER")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(4);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120 + act_after) {
        if host.pass_ffmpeg_up(act_after) {
            host.inspect(&format!("{id} running"));
            let job = scryer.job(admin, id);
            say!("  job {id} mid-pass: {}", line(&job));
            if let Some(p) = scryer.progress(admin, &job) {
                say!("  progress mid-pass {p}");
            }
            return running(&job).then_some(job);
        }
        std::thread::sleep(POLL);
    }
    None
}

// ---------------------------------------------------------------------------

#[test]
#[ignore = "lab only: drives a real SSH host"]
fn ssh_route_lab() {
    let Some(cfg) = LabConfig::from_env() else {
        println!("SCRYER_LAB_SSH_ADDR is not set; nothing to do");
        return;
    };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(false)
        .try_init();
    // One master key for the process, held only in its environment: a
    // restart inside this run reads the same key, and nothing keeps it after.
    // SAFETY: set once, before any thread that reads the environment starts.
    // A launcher that runs the restart's second process gives both processes
    // the same key in the environment; otherwise one is made here.
    if std::env::var_os("SCRYER_ENCRYPTION_KEY").is_none() {
        unsafe {
            std::env::set_var(
                "SCRYER_ENCRYPTION_KEY",
                scryer_infrastructure_crypto::EncryptionKey::generate().to_base64(),
            );
        }
    }
    let host = Host { cfg: &cfg };
    if let Ok(resume) = std::env::var("SCRYER_LAB_RESUME") {
        restart_second_process(&cfg, &host, &resume);
        return;
    }
    let relay = Relay::start(cfg.addr, 0);
    let library = cfg.work.join("library");
    let mapped_dir = library.join("mapped");
    std::fs::create_dir_all(&mapped_dir).expect("library");
    let copy = |name: &str, to: &Path| -> PathBuf {
        let dest = to.join(format!("Synthetic.{name}.2024.mkv"));
        std::fs::copy(cfg.fixtures.join(format!("{name}.mkv")), &dest).expect("fixture copy");
        dest
    };

    let scryer = Scryer::start(&cfg.work);
    let admin = scryer.admin();
    let key = std::fs::read_to_string(&cfg.key_file).expect("key file");
    let proxy = scryer
        .block(scryer.app.create_proxy_config(
            &admin,
            NewProxyConfig {
                name: "Lab SSH host".to_string(),
                provider_type: ProxyProviderType::SshTunnel,
                protocol: None,
                base_url: format!("ssh://{}", relay.addr),
                request_timeout_seconds: None,
                is_enabled: true,
                username: Some(cfg.user.clone()),
                password: None,
                remote_dns: None,
                private_key: Some(key),
                private_key_passphrase: None,
                peer_public_key: None,
                preshared_key: None,
                tunnel_addresses: None,
                tunnel_dns_servers: None,
                tunnel_mtu: None,
                tunnel_keepalive_seconds: None,
                reach_through_proxy_config_id: None,
            },
        ))
        .expect("proxy config");
    let ssh_host = scryer
        .block(scryer.app.create_transcode_ssh_host(
            &admin,
            TranscodeSshHostInput {
                name: "Lab host".to_string(),
                proxy_config_id: proxy.id.clone(),
                ffmpeg_path: Some(format!("{}/ffmpeg", cfg.remote_dir)),
                worker_path: format!("{}/scryer-transcode-worker", cfg.remote_dir),
                scratch_dir: format!("{}/scratch", cfg.remote_dir),
                is_enabled: true,
            },
        ))
        .expect("ssh host")
        .host;
    say!("ssh host {} via relay {}", ssh_host.id, relay.addr);
    scryer
        .block(scryer.app.set_transcode_storage_mappings(
            &admin,
            &ExecutorRef::SshHost(ssh_host.id.clone()),
            vec![StorageMappingInput {
                scryer_prefix: mapped_dir.to_string_lossy().into_owned(),
                host_prefix: format!("{}/lib", cfg.remote_dir),
            }],
        ))
        .expect("mapping");

    let av1_fast = profile(
        &scryer,
        &admin,
        "Lab AV1 fast",
        TranscodeVideoFormat::Av1,
        TranscodeEffort::Fast,
    );
    let hevc_fast = profile(
        &scryer,
        &admin,
        "Lab HEVC fast",
        TranscodeVideoFormat::Hevc,
        TranscodeEffort::Fast,
    );
    let av1_slow = profile(
        &scryer,
        &admin,
        "Lab AV1 slow",
        TranscodeVideoFormat::Av1,
        TranscodeEffort::Slow,
    );

    for name in ["hevc10_short", "hevc10_long", "twoaudio"] {
        let path = cfg.fixtures.join(format!("{name}.mkv"));
        say!(
            "mediaprobe(source {name}): {}",
            summary(&analysis_of(&path))
        );
    }
    host.inspect("start");

    let mut seq = 0u32;
    let mut queue = |scryer: &Scryer, fixture: &str, dir: &Path, profile: &str| -> String {
        seq += 1;
        let name = format!("{fixture}-{seq}");
        let file = copy(fixture, dir);
        let file = {
            let renamed = dir.join(format!("Synthetic.{name}.2024.mkv"));
            std::fs::rename(&file, &renamed).expect("rename");
            renamed
        };
        let media_file = seed_source(scryer, &file, &name);
        let job = scryer
            .block(scryer.app.queue_transcode_job(&admin, &media_file, profile))
            .expect("queued");
        say!("queued job {} for {} ({})", job.id, file.display(), profile);
        job.id
    };

    // Whole jobs to a joined MKV, source over the forward.
    for (case, fixture, profile) in [
        ("whole-av1", "hevc10_short", &av1_fast),
        ("whole-x265", "hevc10_short", &hevc_fast),
        ("two-audio", "twoaudio", &av1_fast),
    ] {
        if !cfg.wants(case) {
            continue;
        }
        say!("=== case {case}");
        let started = Instant::now();
        let id = queue(&scryer, fixture, &library, profile);
        let mut seen_running = false;
        let (job, ok) = watch_job(&scryer, &admin, &id, Duration::from_secs(1800), |job| {
            if job.state == TranscodeJobState::Running && !seen_running {
                seen_running = true;
                host.inspect(&format!("{case} running"));
            }
            terminal(job.state)
        });
        say!(
            "case {case}: job {id} ended={ok} after {:.1}s: {}",
            started.elapsed().as_secs_f64(),
            line(&job)
        );
        report_output(&job);
        host.inspect(&format!("{case} after"));
    }

    // Mapped source, then a mapped file whose bytes differ.
    if cfg.wants("mapped") {
        say!("=== case mapped");
        let local = copy("hevc10_short", &mapped_dir);
        let name = local.file_name().unwrap().to_string_lossy().into_owned();
        host.copy_in(&local, &name);
        host.inspect("mapped before");
        let media_file = seed_source(&scryer, &local, "mapped");
        let started = Instant::now();
        let id = scryer
            .block(
                scryer
                    .app
                    .queue_transcode_job(&admin, &media_file, &av1_fast),
            )
            .expect("queued")
            .id;
        let (job, ok) = watch_job(&scryer, &admin, &id, Duration::from_secs(1800), |job| {
            terminal(job.state)
        });
        say!(
            "case mapped: job {id} ended={ok} after {:.1}s: {}",
            started.elapsed().as_secs_f64(),
            line(&job)
        );
        report_output(&job);
        host.inspect("mapped after");
    }
    if cfg.wants("mapped-differs") {
        say!("=== case mapped-differs");
        let local = copy("hevc10_short", &mapped_dir);
        let renamed = mapped_dir.join("Synthetic.differs.2024.mkv");
        std::fs::rename(&local, &renamed).expect("rename");
        host.copy_in(
            &cfg.fixtures.join("hevc10_short_differs.mkv"),
            "Synthetic.differs.2024.mkv",
        );
        host.inspect("mapped-differs before");
        let media_file = seed_source(&scryer, &renamed, "differs");
        let started = Instant::now();
        let id = scryer
            .block(
                scryer
                    .app
                    .queue_transcode_job(&admin, &media_file, &av1_fast),
            )
            .expect("queued")
            .id;
        let (job, ok) = watch_job(&scryer, &admin, &id, Duration::from_secs(1800), |job| {
            terminal(job.state)
        });
        say!(
            "case mapped-differs: job {id} ended={ok} after {:.1}s: {}",
            started.elapsed().as_secs_f64(),
            line(&job)
        );
        report_output(&job);
        host.inspect("mapped-differs after");
    }

    // Interruptions of a long pass.
    type Act<'a> = Box<dyn FnOnce(&Scryer, &str) + 'a>;
    let interruptions: Vec<(&str, Act)> = vec![
        (
            "cancel",
            Box::new(|scryer: &Scryer, id: &str| {
                scryer
                    .block(scryer.app.cancel_transcode_job(&admin, id))
                    .expect("cancelled");
            }),
        ),
        (
            "disable",
            Box::new(|scryer: &Scryer, _id: &str| {
                scryer
                    .block(
                        scryer
                            .app
                            .set_transcode_ssh_host_enabled(&admin, &ssh_host.id, false),
                    )
                    .expect("disabled");
            }),
        ),
        (
            "lost",
            Box::new(|_scryer: &Scryer, _id: &str| relay.set(Mode::Cut)),
        ),
        (
            "stall",
            Box::new(|_scryer: &Scryer, _id: &str| relay.set(Mode::Freeze)),
        ),
    ];
    for (case, act) in interruptions {
        if !cfg.wants(case) {
            continue;
        }
        say!("=== case {case}");
        let id = queue(&scryer, "hevc10_long", &library, &av1_slow);
        let Some(job) = mid_pass(&scryer, &admin, &host, &id) else {
            say!("case {case}: the pass never ran on the host");
            continue;
        };
        host.inspect(&format!("{case} running"));
        let run_before = job.run;
        let acted = Instant::now();
        say!("case {case}: acting at run {run_before}");
        act(&scryer, &id);
        // The job leaves this run: it ends, or a new run takes over.
        let (job, ok) = watch_job(&scryer, &admin, &id, Duration::from_secs(300), |job| {
            job.state != TranscodeJobState::Running || job.run != run_before
        });
        let job_after = acted.elapsed().as_secs_f64();
        say!(
            "case {case}: job {id} left run {run_before} ({ok}) after {job_after:.1}s: {}",
            line(&job)
        );
        let gone = host.ffmpeg_gone_after(acted, Duration::from_secs(300));
        say!("case {case}: remote ffmpeg gone after {gone:?}s from the act");
        host.inspect(&format!("{case} after act"));
        // Undo the interruption and see where the job goes from there.
        match case {
            "lost" | "stall" => relay.set(Mode::Pass),
            "disable" => {
                scryer
                    .block(
                        scryer
                            .app
                            .set_transcode_ssh_host_enabled(&admin, &ssh_host.id, true),
                    )
                    .expect("enabled");
            }
            _ => {}
        }
        if !terminal(job.state) {
            let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(240), |job| {
                terminal(job.state) || (job.run != run_before && running(job))
            });
            say!("case {case}: afterwards: {}", line(&job));
            if !terminal(job.state) {
                let _ = scryer.block(scryer.app.cancel_transcode_job(&admin, &id));
                let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(120), |job| {
                    terminal(job.state)
                });
                say!("case {case}: cancelled to clean up: {}", line(&job));
            }
        }
        let gone = host.ffmpeg_gone_after(Instant::now(), Duration::from_secs(120));
        say!("case {case}: host idle check, ffmpeg gone: {gone:?}");
        host.inspect(&format!("{case} cleaned up"));
    }

    // After ffmpeg has ended, while a segment is being brought back over a
    // slowed link: the link freezes (the pull must end at the stall limit),
    // or the job is cancelled (the run must end without waiting for it).
    for case in ["pull-freeze", "pull-cancel"] {
        if !cfg.wants(case) {
            continue;
        }
        say!("=== case {case}");
        relay.set(Mode::Slow);
        let id = queue(&scryer, "hevc10_short", &library, &av1_fast);
        let started = Instant::now();
        let mut in_flight = false;
        while started.elapsed() < Duration::from_secs(600) {
            let job = scryer.job(&admin, &id);
            if terminal(job.state) {
                break;
            }
            if running(&job) && host.pull_in_flight() {
                in_flight = true;
                break;
            }
            std::thread::sleep(POLL);
        }
        if !in_flight {
            say!("case {case}: no pull was seen in flight after ffmpeg ended");
            relay.set(Mode::Pass);
            continue;
        }
        let job = scryer.job(&admin, &id);
        host.inspect(&format!("{case} pulling"));
        let run_before = job.run;
        let acted = Instant::now();
        say!("case {case}: acting at run {run_before}: {}", line(&job));
        if case == "pull-freeze" {
            relay.set(Mode::Freeze);
        } else {
            scryer
                .block(scryer.app.cancel_transcode_job(&admin, &id))
                .expect("cancelled");
        }
        let (job, ok) = watch_job(&scryer, &admin, &id, Duration::from_secs(400), |job| {
            job.state != TranscodeJobState::Running || job.run != run_before
        });
        say!(
            "case {case}: job {id} left run {run_before} ({ok}) after {:.1}s: {}",
            acted.elapsed().as_secs_f64(),
            line(&job)
        );
        host.inspect(&format!("{case} after act"));
        if case == "pull-freeze" && !terminal(job.state) {
            // The link stays frozen: a held host must not be given the job
            // again until it answers a probe.
            let held = Instant::now();
            let (job, moved) = watch_job(&scryer, &admin, &id, Duration::from_secs(90), |job| {
                job.run != run_before || running(job)
            });
            say!(
                "case {case}: frozen hold check over {:.1}s, another run started: {moved}: {}",
                held.elapsed().as_secs_f64(),
                line(&job)
            );
            host.inspect(&format!("{case} still frozen"));
        }
        let thawed = Instant::now();
        relay.set(Mode::Pass);
        say!("case {case}: link thawed");
        if !terminal(job.state) {
            let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(240), |job| {
                terminal(job.state) || (job.run != run_before && running(job))
            });
            say!(
                "case {case}: afterwards ({:.1}s after the thaw): {}",
                thawed.elapsed().as_secs_f64(),
                line(&job)
            );
            if !terminal(job.state) {
                let _ = scryer.block(scryer.app.cancel_transcode_job(&admin, &id));
                let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(120), |job| {
                    terminal(job.state)
                });
                say!("case {case}: cancelled to clean up: {}", line(&job));
            }
        }
        let gone = host.ffmpeg_gone_after(Instant::now(), Duration::from_secs(120));
        say!("case {case}: host idle check, ffmpeg gone: {gone:?}");
        let dir_gone = host.run_dir_gone_after(&id, acted, Duration::from_secs(400));
        say!("case {case}: run folder gone {dir_gone:?}s after the act");
        host.inspect(&format!("{case} cleaned up"));
    }

    // A host scratch below the floor: the space a run reads before it
    // starts. A running pass reads it once a minute, longer than a pass of
    // these sources lasts.
    if cfg.wants("scratch-low") {
        say!("=== case scratch-low");
        scryer.app.set_transcode_ssh_scratch_floor(1 << 50);
        let started = Instant::now();
        let id = queue(&scryer, "hevc10_short", &library, &av1_fast);
        let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(90), |job| {
            terminal(job.state)
        });
        say!(
            "case scratch-low: job {id} after {:.1}s with the floor raised: {}",
            started.elapsed().as_secs_f64(),
            line(&job)
        );
        host.inspect("scratch-low held");
        scryer.app.set_transcode_ssh_scratch_floor(10 << 30);
        let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(90), |job| {
            terminal(job.state)
        });
        say!(
            "case scratch-low: 90s after the floor came back: {}",
            line(&job)
        );
        if !terminal(job.state) {
            let _ = scryer.block(scryer.app.cancel_transcode_job(&admin, &id));
            let (job, _) = watch_job(&scryer, &admin, &id, Duration::from_secs(120), |job| {
                terminal(job.state)
            });
            say!("case scratch-low: cancelled to clean up: {}", line(&job));
        }
        host.inspect("scratch-low cleaned up");
    }

    // Scryer restarts mid-job.
    if cfg.wants("restart") {
        say!("=== case restart");
        let id = queue(&scryer, "hevc10_long", &library, &av1_slow);
        if let Some(job) = mid_pass(&scryer, &admin, &host, &id) {
            host.inspect("restart running");
            report_pin(&scryer, &admin, &proxy.id, &cfg);
            // Scryer A ends as a killed process does: no shutdown, no
            // cleanup. The launcher starts Scryer B on the same database.
            say!(
                "case restart: Scryer A exits now at run {}; RESUME={id}:{}:{}",
                job.run,
                job.run,
                relay.addr.port()
            );
            std::process::exit(0);
        } else {
            say!("case restart: the pass never ran on the host");
        }
    }

    report_pin(&scryer, &admin, &proxy.id, &cfg);
    scryer.kill();
}

/// The pin taken on first connect must be the host's known key.
fn report_pin(scryer: &Scryer, admin: &User, proxy_id: &str, cfg: &LabConfig) {
    let pinned = scryer
        .block(scryer.app.list_proxy_configs(admin))
        .ok()
        .and_then(|list| list.into_iter().find(|p| p.id == proxy_id))
        .and_then(|p| p.host_key_fingerprint);
    say!(
        "host key pinned {:?}, expected {}, match={}",
        pinned,
        cfg.host_key,
        pinned.as_deref() == Some(cfg.host_key.as_str())
    );
}

/// Scryer B of the restart case: a new process on Scryer A's database,
/// with the relay back on A's port. `resume` is `job:run:port`.
fn restart_second_process(cfg: &LabConfig, host: &Host, resume: &str) {
    let mut parts = resume.split(':');
    let (Some(id), Some(run), Some(port)) = (parts.next(), parts.next(), parts.next()) else {
        panic!("SCRYER_LAB_RESUME is job:run:port");
    };
    let run_before: u32 = run.parse().expect("run");
    let _relay = Relay::start(cfg.addr, port.parse().expect("port"));
    say!("=== case restart (Scryer B)");
    host.inspect("restart before B");
    let started = Instant::now();
    let scryer = Scryer::start(&cfg.work);
    let admin = scryer.admin();
    let job = scryer.job(&admin, id);
    say!("case restart: Scryer B reads the job as {}", line(&job));
    let (job, ok) = watch_job(&scryer, &admin, id, Duration::from_secs(600), |job| {
        terminal(job.state) || (job.run != run_before && running(job))
    });
    say!(
        "case restart: after {:.1}s ({ok}): {}",
        started.elapsed().as_secs_f64(),
        line(&job)
    );
    host.inspect("restart after B");
    if !terminal(job.state) {
        let _ = scryer.block(scryer.app.cancel_transcode_job(&admin, id));
        let (job, _) = watch_job(&scryer, &admin, id, Duration::from_secs(120), |job| {
            terminal(job.state)
        });
        say!("case restart: cancelled to clean up: {}", line(&job));
    }
    let gone = host.ffmpeg_gone_after(Instant::now(), Duration::from_secs(120));
    say!("case restart: host idle check, ffmpeg gone: {gone:?}");
    host.inspect("restart cleaned up");
    if let Some(proxy) = scryer
        .block(scryer.app.list_proxy_configs(&admin))
        .ok()
        .and_then(|list| list.into_iter().next())
    {
        report_pin(&scryer, &admin, &proxy.id, cfg);
    }
    scryer.kill();
}
