//! The SSH executor against the in-process SSH server double, which runs
//! each command with `/bin/sh -c` on this machine. Small shell scripts stand
//! in for ffmpeg.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use scryer_domain::ProxyConfig;

use super::*;
use crate::transcoding::driven::listings::MAX_VERSION_LINE_CHARS;
use crate::transcoding::workers::capabilities_from_link::ffmpeg_capabilities;
use crate::tunnel_proxy::TunnelHostKeyLedger;

/// A generous bound on every wait, so a missed condition fails rather than
/// hangs. Nothing here waits for time to pass.
const BOUND: Duration = Duration::from_secs(60);

async fn bounded<F: Future>(future: F) -> F::Output {
    tokio::time::timeout(BOUND, future)
        .await
        .expect("the awaited condition did not arrive")
}

/// The one proxy configuration the executor can find, if any.
pub(crate) struct OneProxy(pub(crate) Option<ProxyConfig>);

#[async_trait]
impl ProxyConfigRepository for OneProxy {
    async fn list(
        &self,
        _provider_type: Option<scryer_domain::ProxyProviderType>,
    ) -> AppResult<Vec<ProxyConfig>> {
        Ok(self.0.iter().cloned().collect())
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<ProxyConfig>> {
        Ok(self.0.as_ref().filter(|proxy| proxy.id == id).cloned())
    }
    async fn create(&self, config: ProxyConfig) -> AppResult<ProxyConfig> {
        Ok(config)
    }
    async fn update(&self, config: ProxyConfig) -> AppResult<ProxyConfig> {
        Ok(config)
    }
    async fn delete(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn record_health(
        &self,
        _id: &str,
        _status: scryer_domain::ProxyHealthStatus,
        _error_message: Option<String>,
        _error_at: Option<DateTime<Utc>>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn pin_host_key(
        &self,
        _id: &str,
        _fingerprint: &str,
        _pinned_at: DateTime<Utc>,
        _expected_updated_at: DateTime<Utc>,
    ) -> AppResult<bool> {
        Ok(true)
    }
    async fn clear_host_key(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn count_solvers_reaching_through(
        &self,
        _id: &str,
        _enabled_only: bool,
    ) -> AppResult<u64> {
        Ok(0)
    }
}

pub(crate) fn proxy_for(id: &str, addr: std::net::SocketAddr) -> ProxyConfig {
    let mut config = crate::tunnel_proxy::tests::tunnel_config();
    config.id = id.to_string();
    config.base_url = format!("ssh://{addr}");
    config
}

fn host(proxy_id: &str, ffmpeg_path: &str, scratch_dir: &str) -> TranscodeSshHost {
    let now = Utc::now();
    TranscodeSshHost {
        id: "synthetic-ssh-host".to_string(),
        name: "Synthetic host".to_string(),
        proxy_config_id: proxy_id.to_string(),
        ffmpeg_path: ffmpeg_path.to_string(),
        scratch_dir: scratch_dir.to_string(),
        is_enabled: true,
        created_at: now,
        updated_at: now,
        cpu_threads: Default::default(),
    }
}

/// A proxy id no other test uses, so the shared host-key ledger keeps each
/// test's pin apart; forgotten again when the test's guard drops.
pub(crate) struct LedgerEntry(pub(crate) String);

impl LedgerEntry {
    pub(crate) fn new(name: &str) -> Self {
        Self(format!(
            "ssh-executor-test-{name}-{}",
            uuid::Uuid::new_v4().simple()
        ))
    }
}

impl Drop for LedgerEntry {
    fn drop(&mut self) {
        TunnelHostKeyLedger::shared().forget(&self.0);
    }
}

#[cfg(unix)]
mod unix {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use scryer_tunnel::test_support::{SshServerDouble, SshServerOptions};

    use super::*;
    use crate::transcoding::ssh_hosts::host_ops;
    use crate::transcoding::ssh_hosts::remote_ffmpeg::{
        self, RemoteFfmpeg, RemoteFfmpegEnd, RemoteFfmpegOptions, RemoteRun, SideSink,
    };
    use scryer_transcode_link::listings::Listings;
    use scryer_transcode_link::pass::PassWatch;

    /// Whether a remote command is the ffmpeg supervisor. The supervisor is
    /// named by its own quoted argument; the run folder's marker file
    /// (`.scryer-run`) appears in other commands and must not match.
    fn is_supervisor(command: &str) -> bool {
        command.contains("'scryer-run'")
    }

    /// A temporary folder holding fake ffmpeg scripts and a scratch folder.
    struct Bench {
        dir: tempfile::TempDir,
    }

    impl Bench {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().expect("temp dir"),
            }
        }

        fn script(&self, name: &str, body: &str) -> String {
            let path = self.dir.path().join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write script");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .expect("chmod script");
            path.to_string_lossy().into_owned()
        }

        fn scratch(&self) -> PathBuf {
            let path = self.dir.path().join("scratch");
            std::fs::create_dir_all(&path).expect("scratch dir");
            path
        }

        fn path(&self, name: &str) -> String {
            self.dir.path().join(name).to_string_lossy().into_owned()
        }
    }

    fn entries(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .expect("read scratch")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    async fn exec_server() -> SshServerDouble {
        SshServerDouble::start(SshServerOptions {
            allow_exec: true,
            allow_remote_forwarding: true,
            ..SshServerOptions::default()
        })
        .await
    }

    fn executor(proxy: ProxyConfig) -> ProxySshTranscodeExecutor {
        ProxySshTranscodeExecutor::new(Arc::new(OneProxy(Some(proxy))))
    }

    const VERSION_SCRIPT: &str = "echo 'ffmpeg version 8.1-synthetic Copyright (c) 2000-2026'\n\
         echo 'built with synthetic cc'\n\
         echo 'configuration: --enable-synthetic' >&2";

    #[tokio::test]
    async fn a_probe_reads_the_version_and_checks_the_scratch_folder() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("ok");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
        let scratch = bench.scratch();
        let host = host(&ledger.0, &ffmpeg, &scratch.to_string_lossy());

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert!(probe.ok(), "{probe:?}");
        assert_eq!(
            probe.facts.ffmpeg_version.as_deref(),
            Some("ffmpeg version 8.1-synthetic Copyright (c) 2000-2026")
        );
        assert_eq!(probe.facts.scratch, ScratchCheck::Writable);
        // Every listing printed the version text, which names no encoder.
        let capabilities = probe.facts.capabilities.expect("capabilities");
        assert!(capabilities.ffmpeg.encoders.is_empty());
        assert!(capabilities.ffmpeg.video_encoders.is_empty());
        // The probe's file is gone and nothing else was made or removed.
        assert!(entries(&scratch).is_empty(), "{:?}", entries(&scratch));
        let commands = server.remote_records().exec_commands;
        // The shell is checked first, then ffmpeg's version.
        assert!(
            commands[0].contains("'printf' '%s' 'scryer-shell-ok'"),
            "{commands:?}"
        );
        assert!(commands[1].contains("'-version'"), "{commands:?}");
        assert!(
            commands
                .iter()
                .any(|line| line.contains("'mktemp' ") && line.contains(PROBE_FILE_PREFIX)),
            "{commands:?}"
        );
        assert!(
            commands
                .iter()
                .any(|line| line.contains("'rm' '--' ") && line.contains(PROBE_FILE_PREFIX)),
            "{commands:?}"
        );
        assert!(
            !commands
                .iter()
                .any(|line| line.contains("'-r") || line.contains("'-f'")),
            "{commands:?}"
        );
        assert!(!commands.iter().any(|line| line.contains("ffprobe")));
    }

    #[tokio::test]
    async fn the_scratch_check_leaves_other_files_alone() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("keep");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
        let scratch = bench.scratch();
        std::fs::write(scratch.join("operator-file.mkv"), b"synthetic").expect("seed file");
        let host = host(&ledger.0, &ffmpeg, &scratch.to_string_lossy());

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert!(probe.ok(), "{probe:?}");
        assert_eq!(entries(&scratch), vec!["operator-file.mkv".to_string()]);
    }

    #[tokio::test]
    async fn a_missing_scratch_folder_is_reported() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("noscratch");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
        let host = host(&ledger.0, &ffmpeg, &bench.path("no-such-folder"));

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert_eq!(probe.reason.as_deref(), Some(refusal::SCRATCH_DIR_MISSING));
        assert_eq!(probe.facts.scratch, ScratchCheck::Missing);
        assert!(probe.facts.ffmpeg_version.is_some());
    }

    #[tokio::test]
    async fn an_ffmpeg_below_the_floor_or_of_unknown_release_is_too_old() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("old");
        let bench = Bench::new();
        let scratch = bench.scratch();
        for (name, line) in [
            ("old-ffmpeg", "ffmpeg version 8.0.1-synthetic Copyright"),
            ("git-ffmpeg", "ffmpeg version N-120000-gsynthetic Copyright"),
        ] {
            let ffmpeg = bench.script(name, &format!("echo '{line}'"));
            let host = host(&ledger.0, &ffmpeg, &scratch.to_string_lossy());
            let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
                .await
                .expect("probe");
            assert_eq!(
                probe.reason.as_deref(),
                Some(refusal::FFMPEG_TOO_OLD),
                "{line}"
            );
            assert_eq!(probe.facts.ffmpeg_version.as_deref(), Some(line));
            // No listing ran and nothing was made in the scratch folder.
            assert!(probe.facts.capabilities.is_none());
        }
        assert!(entries(&scratch).is_empty(), "{:?}", entries(&scratch));
        assert!(
            !server
                .remote_records()
                .exec_commands
                .iter()
                .any(|line| line.contains("'mktemp'"))
        );
    }

    #[tokio::test]
    async fn a_host_without_a_posix_scratch_folder_is_not_supported() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("windows");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
        let host = host(&ledger.0, &ffmpeg, "C:\\Scratch");
        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");
        assert_eq!(probe.reason.as_deref(), Some(refusal::HOST_OS_UNSUPPORTED));
        assert!(server.remote_records().exec_commands.is_empty());
    }

    #[tokio::test]
    async fn a_missing_ffmpeg_is_reported() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("missing");
        let bench = Bench::new();
        let host = host(
            &ledger.0,
            &bench.path("no-such-ffmpeg"),
            &bench.scratch().to_string_lossy(),
        );

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert_eq!(probe.reason.as_deref(), Some(refusal::FFMPEG_NOT_FOUND));
        assert_eq!(probe.facts.scratch, ScratchCheck::NotChecked);
        assert!(probe.facts.capabilities.is_none());
    }

    #[tokio::test]
    async fn a_file_that_cannot_run_is_reported() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("noexec");
        let bench = Bench::new();
        let path = bench.path("not-a-program");
        std::fs::write(&path, b"synthetic").expect("write");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("chmod");
        let host = host(&ledger.0, &path, &bench.scratch().to_string_lossy());

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert_eq!(
            probe.reason.as_deref(),
            Some(refusal::FFMPEG_NOT_EXECUTABLE)
        );
    }

    #[tokio::test]
    async fn a_non_zero_exit_is_reported_with_its_status() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("nonzero");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "echo 'synthetic failure' >&2\nexit 3");
        let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert_eq!(
            probe.reason.as_deref(),
            Some(refusal::FFMPEG_EXITED_NON_ZERO)
        );
        assert_eq!(probe.facts.exit_status, Some(3));
    }

    #[tokio::test]
    async fn a_refused_command_is_reported() {
        let server = SshServerDouble::start(SshServerOptions::default()).await;
        let ledger = LedgerEntry::new("refused");
        let host = host(&ledger.0, "ffmpeg", "/synthetic/scratch");

        let probe = bounded(executor(proxy_for(&ledger.0, server.addr())).probe(&host))
            .await
            .expect("probe");

        assert_eq!(probe.reason.as_deref(), Some(refusal::EXEC_REFUSED));
        assert!(probe.message.is_some());
    }

    #[tokio::test]
    async fn output_past_the_bound_ends_the_probe() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("toolarge");
        let bench = Bench::new();
        let ffmpeg = bench.script(
            "fake-ffmpeg",
            "i=0\nwhile [ $i -lt 200 ]; do echo 'ffmpeg version synthetic padding padding padding'; i=$((i+1)); done",
        );
        let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());
        let executor = executor(proxy_for(&ledger.0, server.addr())).with_limits(SshProbeLimits {
            max_output_bytes: 1024,
            ..SshProbeLimits::default()
        });

        let probe = bounded(executor.probe(&host)).await.expect("probe");

        assert_eq!(
            probe.reason.as_deref(),
            Some(refusal::PROBE_OUTPUT_TOO_LARGE)
        );
        assert_eq!(probe.facts.max_output_bytes, Some(1024));
    }

    #[tokio::test]
    async fn a_probe_that_does_not_finish_times_out() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("timeout");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "exec sleep 600");
        let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());
        let executor = executor(proxy_for(&ledger.0, server.addr())).with_limits(SshProbeLimits {
            timeout: Duration::from_secs(2),
            ..SshProbeLimits::default()
        });

        let probe = bounded(executor.probe(&host)).await.expect("probe");

        assert_eq!(probe.reason.as_deref(), Some(refusal::PROBE_TIMED_OUT));
        assert_eq!(probe.facts.timeout_seconds, Some(2));
        // The abandoned command's channel closed, so the double ended it.
        bounded(server.wait_for_remote(|records| (!records.finished.is_empty()).then_some(())))
            .await;
    }

    /// A fake ffmpeg that answers each invocation from the file in `dir`
    /// named after its arguments: `<name>.fail` makes it exit 1, `<name>.hang`
    /// makes it wait for ever, `<name>.big` makes it print 17 MB.
    const LISTING_SCRIPT: &str = r#"name="$(dirname "$0")/out$(printf '%s' "$*" | tr ' =' '__')"
[ -f "$name.fail" ] && exit 1
[ -f "$name.hang" ] && exec tail -f /dev/null
[ -f "$name.big" ] && exec head -c 17000000 /dev/zero
[ -f "$name" ] && cat "$name"
exit 0"#;

    const CANNED_VERSION: &str = "ffmpeg version 8.1.1-synthetic Copyright (c) 2000-2026 the FFmpeg developers\n\
built with synthetic cc\n\
configuration: --enable-gpl --enable-libx265 --enable-libsvtav1 --prefix=/synthetic/prefix\n";
    const CANNED_ENCODERS: &str = "Encoders:\n\
 V..... = Video\n\
 A..... = Audio\n\
 ------\n\
 V....D libx265              libx265 H.265 / HEVC (codec hevc)\n\
 V....D libsvtav1            SVT-AV1(Scalable Video Technology for AV1) encoder (codec av1)\n\
 A....D libopus              libopus Opus (codec opus)\n";
    const CANNED_DECODERS: &str = "Decoders:\n\
 V..... = Video\n\
 ------\n\
 VFS..D hevc                 HEVC (High Efficiency Video Coding)\n\
 V....D h264                 H.264 / AVC / MPEG-4 AVC / MPEG-4 part 10\n\
 A....D opus                 Opus\n";
    const CANNED_HWACCELS: &str = "Hardware acceleration methods:\nvaapi\nvulkan\n\n";
    const CANNED_DEMUXERS: &str = "File formats:\n D. = Demuxing supported\n .E = Muxing supported\n --\n D  matroska,webm     Matroska / WebM\n D  mov,mp4,m4a       QuickTime / MOV\n";
    const CANNED_MUXERS: &str = "File formats:\n D. = Demuxing supported\n .E = Muxing supported\n --\n  E matroska        Matroska\n  E null            raw null video\n";
    const CANNED_FILTERS: &str = "Filters:\n  T.. = Timeline support\n  ------\n ... scale             V->V       Scale the input video size.\n ... zscale            V->V       Apply resizing, colorspace and bit depth conversion.\n";
    const CANNED_BSFS: &str = "Bitstream filters:\nhevc_mp4toannexb\nnull\n";
    const CANNED_PROTOCOLS: &str =
        "Supported file protocols:\nInput:\n  file\n  pipe\nOutput:\n  file\n  pipe\n";
    const CANNED_X265_HELP: &str = "Encoder libx265 [libx265 H.265 / HEVC]:\n\
    General capabilities: dr1 delay threads \n\
    Threading capabilities: other\n\
    Supported pixel formats: yuv420p yuv420p10le yuv444p10le\n\
libx265 AVOptions:\n\
  -profile           <string>     E..V....... set the x265 profile\n";
    const CANNED_SVTAV1_HELP: &str = "Encoder libsvtav1 [SVT-AV1(Scalable Video Technology for AV1) encoder]:\n\
    General capabilities: dr1 delay threads \n\
    Supported pixel formats: yuv420p yuv420p10le\n";

    /// The file the fake ffmpeg answers `query` from.
    fn listing_file(dir: &Path, query: &Query) -> PathBuf {
        let args = query.args().join(" ").replace([' ', '='], "_");
        dir.join(format!("out{args}"))
    }

    /// A bench whose fake ffmpeg answers every query with a canned listing.
    fn canned_bench() -> (Bench, String) {
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", LISTING_SCRIPT);
        let dir = bench.dir.path();
        // The probe's own version command is `-version` alone.
        std::fs::write(dir.join("out-version"), CANNED_VERSION).expect("write");
        std::fs::write(listing_file(dir, &Query::Version), CANNED_VERSION).expect("write");
        for (query, text) in [
            (Query::Encoders, CANNED_ENCODERS),
            (Query::Decoders, CANNED_DECODERS),
            (Query::Hwaccels, CANNED_HWACCELS),
            (Query::Demuxers, CANNED_DEMUXERS),
            (Query::Muxers, CANNED_MUXERS),
            (Query::Filters, CANNED_FILTERS),
            (Query::BitstreamFilters, CANNED_BSFS),
            (Query::Protocols, CANNED_PROTOCOLS),
            (Query::BuildConf, CANNED_VERSION),
        ] {
            std::fs::write(listing_file(dir, &query), text).expect("write");
        }
        for (name, text) in [
            ("libx265", CANNED_X265_HELP),
            ("libsvtav1", CANNED_SVTAV1_HELP),
        ] {
            std::fs::write(dir.join(format!("out-hide_banner_-h_encoder_{name}")), text)
                .expect("write");
        }
        (bench, ffmpeg)
    }

    /// Mark one query's answer: `fail`, `hang` or `big`.
    fn mark(bench: &Bench, query: &Query, how: &str) {
        let mut path = listing_file(bench.dir.path(), query).into_os_string();
        path.push(format!(".{how}"));
        std::fs::write(path, b"").expect("mark");
    }

    /// What `assemble` gives over the bench's own files, read the way the
    /// fake ffmpeg answers them: the same bytes, with no SSH in between.
    fn expected(bench: &Bench, ffmpeg: &str) -> WorkerCapabilities {
        let dir = bench.dir.path();
        let answer = |query: &Query| -> Option<(bool, Vec<u8>)> {
            let file = listing_file(dir, query);
            let marked = |how: &str| {
                let mut path = file.clone().into_os_string();
                path.push(format!(".{how}"));
                Path::new(&path).exists()
            };
            if marked("fail") {
                return Some((false, Vec::new()));
            }
            if marked("hang") {
                return None;
            }
            if marked("big") {
                return Some((true, vec![0; MAX_LISTING + 1]));
            }
            Some((true, std::fs::read(&file).unwrap_or_default()))
        };
        fn out(answer: &Option<(bool, Vec<u8>)>) -> Option<Output<'_>> {
            answer.as_ref().map(|(success, stdout)| Output {
                success: *success,
                stdout,
            })
        }
        let version_answer = answer(&Query::Version);
        let version = listings::read_version(out(&version_answer)).expect("version");
        let a: Vec<_> = LISTINGS.iter().map(answer).collect();
        let encoders = listings::read_encoders(out(&a[0]));
        let help = listings::encoder_help_queries(
            version.dialect(Os::Linux).as_ref(),
            encoders.as_deref().unwrap_or_default(),
        );
        let help_answers: Vec<_> = help.iter().map(answer).collect();
        let read = Listings {
            encoders,
            decoders: listings::read_decoders(out(&a[1])),
            hwaccels: listings::read_hwaccels(out(&a[2])),
            demuxers: listings::read_demuxers(out(&a[3])),
            muxers: listings::read_muxers(out(&a[4])),
            filters: listings::read_filters(out(&a[5])),
            bitstream_filters: listings::read_bitstream_filters(out(&a[6])),
            protocols: listings::read_protocols(out(&a[7])),
            build_configuration: listings::read_build_configuration(out(&a[8])),
            encoder_help: help
                .iter()
                .zip(&help_answers)
                .map(|(query, answer)| listings::read_encoder_help(*query, out(answer)))
                .collect(),
        };
        assert_eq!(
            LISTINGS,
            [
                Query::Encoders,
                Query::Decoders,
                Query::Hwaccels,
                Query::Demuxers,
                Query::Muxers,
                Query::Filters,
                Query::BitstreamFilters,
                Query::Protocols,
                Query::BuildConf,
            ],
            "the order this helper reads the listings in"
        );
        let source = if ffmpeg.starts_with('/') {
            LinkFfmpegSource::Operator
        } else {
            LinkFfmpegSource::Path
        };
        let assembled = listings::assemble(source, &version, read);
        WorkerCapabilities {
            ffmpeg: ffmpeg_capabilities(&assembled.ffmpeg.capabilities),
            hwaccels: assembled.hwaccels,
            ..WorkerCapabilities::default()
        }
    }

    async fn probe_bench(
        server: &SshServerDouble,
        ledger: &LedgerEntry,
        bench: &Bench,
        ffmpeg: &str,
        limits: SshProbeLimits,
    ) -> SshFfmpegProbe {
        let host = host(&ledger.0, ffmpeg, &bench.scratch().to_string_lossy());
        bounded(
            executor(proxy_for(&ledger.0, server.addr()))
                .with_limits(limits)
                .probe(&host),
        )
        .await
        .expect("probe")
    }

    #[tokio::test]
    async fn a_probe_keeps_what_the_listings_say_as_the_link_reads_them() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("listings");
        let (bench, ffmpeg) = canned_bench();

        let probe = probe_bench(&server, &ledger, &bench, &ffmpeg, SshProbeLimits::default()).await;

        assert!(probe.ok(), "{probe:?}");
        let want = expected(&bench, &ffmpeg);
        assert!(want.ffmpeg.unavailable.is_empty(), "{want:?}");
        assert!(!want.ffmpeg.encoders.is_empty(), "{want:?}");
        assert!(!want.ffmpeg.video_encoders.is_empty(), "{want:?}");
        assert_eq!(probe.facts.capabilities.as_ref(), Some(&want));
        // What is stored beside the probe reads back the same, and the probe's
        // own document does not carry it.
        let stored = probe.capabilities_json().expect("encode").expect("stored");
        assert_eq!(
            SshFfmpegProbe::capabilities_from_stored(&stored),
            Some(want)
        );
        assert!(!probe.facts_json().expect("encode").contains("capabilities"));
        let commands = server.remote_records().exec_commands;
        for query in LISTINGS {
            let flag = query.args().pop().expect("flag");
            assert!(
                commands
                    .iter()
                    .any(|line| line.contains(&format!("'{flag}'"))),
                "{flag}: {commands:?}"
            );
        }
        assert!(
            commands
                .iter()
                .any(|line| line.contains("'encoder=libx265'")),
            "{commands:?}"
        );
        assert!(
            !commands.iter().any(|line| line.contains("encoder=libx264")),
            "{commands:?}"
        );
    }

    #[tokio::test]
    async fn a_failed_listing_is_named_unavailable() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("listingfail");
        let (bench, ffmpeg) = canned_bench();
        mark(&bench, &Query::Filters, "fail");

        let probe = probe_bench(&server, &ledger, &bench, &ffmpeg, SshProbeLimits::default()).await;

        assert!(probe.ok(), "{probe:?}");
        let capabilities = probe.facts.capabilities.expect("capabilities");
        assert_eq!(
            capabilities.ffmpeg.unavailable,
            vec![WorkerFfmpegListing::Filters]
        );
        assert!(capabilities.ffmpeg.filters.is_empty());
        assert!(!capabilities.ffmpeg.encoders.is_empty());
        assert_eq!(capabilities, expected(&bench, &ffmpeg));
    }

    #[tokio::test]
    async fn an_oversized_listing_is_bounded_and_named() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("listingbig");
        let (bench, ffmpeg) = canned_bench();
        mark(&bench, &Query::Demuxers, "big");

        let probe = probe_bench(&server, &ledger, &bench, &ffmpeg, SshProbeLimits::default()).await;

        assert!(probe.ok(), "{probe:?}");
        let capabilities = probe.facts.capabilities.expect("capabilities");
        assert_eq!(
            capabilities.ffmpeg.unavailable,
            vec![WorkerFfmpegListing::Demuxers]
        );
        assert_eq!(capabilities, expected(&bench, &ffmpeg));
        // The command was read to its end, not cut off.
        let finished = server.remote_records().finished;
        assert!(
            finished
                .iter()
                .any(|record| record.command.contains("'-demuxers'")
                    && record.outcome == scryer_tunnel::test_support::CommandOutcome::Exited(0)),
            "{finished:?}"
        );
    }

    #[tokio::test]
    async fn a_listing_past_its_time_limit_is_named_and_the_probe_completes() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("listinghang");
        let (bench, ffmpeg) = canned_bench();
        mark(&bench, &Query::Protocols, "hang");

        let probe = probe_bench(
            &server,
            &ledger,
            &bench,
            &ffmpeg,
            SshProbeLimits {
                listing_timeout: Duration::from_secs(3),
                ..SshProbeLimits::default()
            },
        )
        .await;

        assert!(probe.ok(), "{probe:?}");
        let capabilities = probe.facts.capabilities.expect("capabilities");
        assert_eq!(
            capabilities.ffmpeg.unavailable,
            vec![WorkerFfmpegListing::Protocols]
        );
        assert_eq!(capabilities, expected(&bench, &ffmpeg));
        // The command was ended, not left running on the host.
        bounded(server.wait_for_remote(|records| {
            records
                .finished
                .iter()
                .any(|record| record.command.contains("'-protocols'"))
                .then_some(())
        }))
        .await;
    }

    /// A fake ffmpeg that says it started, then waits to be ended: on `TERM`
    /// it writes `marker` and exits 0. Its wait is a child that does not hold
    /// the channel's streams.
    fn waiting_ffmpeg(bench: &Bench, marker: &str) -> String {
        bench.script(
            "fake-ffmpeg",
            &format!(
                "trap 'kill \"$s\" 2>/dev/null; echo stopped > \"{marker}\"; exit 0' TERM\n\
                 sleep 600 </dev/null >/dev/null 2>&1 &\n\
                 s=$!\n\
                 echo started >&2\n\
                 wait \"$s\""
            ),
        )
    }

    /// A fake ffmpeg that ignores `TERM`, so only `KILL` ends it.
    const DEAF_FFMPEG: &str = "trap '' TERM\necho started >&2\nexec sleep 600";

    struct Run {
        session: SshHostSession,
        run_dir: String,
        pid_file: String,
        side_path: PathBuf,
        watch: Arc<PassWatch>,
        quiet: Duration,
        heartbeat: Duration,
    }

    impl Run {
        async fn new(server: &SshServerDouble, ledger: &LedgerEntry, bench: &Bench) -> Self {
            let session = executor(proxy_for(&ledger.0, server.addr()))
                .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
                .await
                .expect("session");
            let run_dir = bench.scratch().join(".scryer-job-synthetic");
            std::fs::create_dir_all(&run_dir).expect("run dir");
            Self {
                session,
                run_dir: run_dir.to_string_lossy().into_owned(),
                pid_file: bench
                    .scratch()
                    .join(".scryer-ffmpeg.pid")
                    .to_string_lossy()
                    .into_owned(),
                side_path: bench.dir.path().join("side.mkv"),
                watch: Arc::new(PassWatch::default()),
                quiet: remote_ffmpeg::DEFAULT_QUIET,
                heartbeat: remote_ffmpeg::DEFAULT_HEARTBEAT,
            }
        }

        async fn start_with(
            &self,
            argv: Vec<String>,
            writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin>,
        ) -> Result<RemoteFfmpeg, SshFailure> {
            bounded(RemoteFfmpeg::start(
                &self.session,
                RemoteRun {
                    run_dir: &self.run_dir,
                    pid_file: &self.pid_file,
                    argv: &argv,
                    grace: Duration::from_secs(1),
                    quiet: self.quiet,
                    stop_margin: remote_ffmpeg::CANCEL_MARGIN,
                },
                SideSink {
                    writer,
                    scan_attachments: false,
                },
                Arc::clone(&self.watch),
                RemoteFfmpegOptions {
                    heartbeat: self.heartbeat,
                    ..RemoteFfmpegOptions::default()
                },
            ))
            .await
        }

        async fn start(&self, argv: Vec<String>) -> RemoteFfmpeg {
            let side = tokio::fs::File::create(&self.side_path)
                .await
                .expect("side file");
            self.start_with(argv, Box::new(side)).await.expect("start")
        }
    }

    async fn wait_for_line(lines: &mut tokio::sync::mpsc::Receiver<String>, wanted: &str) {
        loop {
            let line = bounded(lines.recv()).await.expect("the log ended first");
            if line == wanted {
                return;
            }
        }
    }

    fn crc64(bytes: &[u8]) -> u64 {
        let mut crc = crc_turbo::Digest::new(crc_turbo::CrcAlgorithm::Crc64Nvme);
        crc.update(bytes);
        crc.finalize()
    }

    #[tokio::test]
    async fn a_run_streams_its_side_bytes_and_reads_its_log() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("streams");
        let bench = Bench::new();
        // Bytes a line reader would mangle: line breaks, NUL, high bytes.
        let source: Vec<u8> = (0..300_000u32)
            .map(|index| (index.wrapping_mul(31) % 256) as u8)
            .collect();
        let source_path = bench.path("side-source.bin");
        std::fs::write(&source_path, &source).expect("source");
        let ffmpeg = bench.script(
            "fake-ffmpeg",
            "cat \"$1\"\n\
             printf 'argument: %s\\n' \"$2\" >&2\n\
             pwd -P >&2\n\
             printf 'frame=5\\nout_time_us=1000\\nprogress=continue\\n' >&2\n\
             echo 'last log line' >&2",
        );
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run
            .start(vec![ffmpeg, source_path, "a b; $(c)".to_string()])
            .await;
        let mut lines = running.take_log_lines().expect("lines");

        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Finished);
        assert_eq!(report.end.reason(), refusal::RUN_FINISHED);
        // The side stream arrived byte for byte, and its CRC is the bytes'.
        let side = std::fs::read(&run.side_path).expect("side");
        assert_eq!(side, source);
        assert_eq!(report.side.bytes, source.len() as u64);
        assert_eq!(report.side.crc64, crc64(&source));
        assert_eq!(report.side.write_failed, None);
        assert!(!report.side.cut_short);
        assert_eq!(
            run.watch
                .side_bytes
                .load(std::sync::atomic::Ordering::Relaxed),
            source.len() as u64
        );
        // The progress block went to the watch, not to the log.
        assert_eq!(
            run.watch
                .progress_advances
                .load(std::sync::atomic::Ordering::Relaxed),
            1
        );
        let run_dir = std::fs::canonicalize(&run.run_dir)
            .expect("canonical run dir")
            .to_string_lossy()
            .into_owned();
        let mut log = Vec::new();
        while let Some(line) = bounded(lines.recv()).await {
            log.push(line);
        }
        // The argument reached ffmpeg as one word, and ffmpeg ran in the run
        // folder.
        assert_eq!(
            log,
            vec![
                "argument: a b; $(c)".to_string(),
                run_dir.clone(),
                "last log line".to_string()
            ]
        );
        assert_eq!(report.stderr.lines, 3);
        assert_eq!(report.stderr.dropped_lines, 0);
        assert_eq!(
            report.stderr_tail,
            format!("argument: a b; $(c)\n{run_dir}\nlast log line\n")
        );
        // The pid file names the process, its start and the run folder.
        let pid_file = std::fs::read_to_string(&run.pid_file).expect("pid file");
        let recorded: Vec<&str> = pid_file.lines().collect();
        assert_eq!(recorded.len(), 3, "{pid_file:?}");
        assert!(recorded[0].parse::<u32>().is_ok(), "{pid_file:?}");
        assert_ne!(recorded[1], "none", "{pid_file:?}");
        assert_eq!(recorded[2], run_dir);
        // Only the pid file was written beside the run folder.
        let mut scratch = entries(&bench.scratch());
        scratch.sort();
        assert_eq!(scratch, vec![".scryer-ffmpeg.pid", ".scryer-job-synthetic"]);
    }

    /// A server whose closed channels leave their commands running, as sshd
    /// does without a terminal.
    async fn lingering_server() -> SshServerDouble {
        SshServerDouble::start(SshServerOptions {
            allow_exec: true,
            allow_remote_forwarding: true,
            close_kills_command: false,
            ..SshServerOptions::default()
        })
        .await
    }

    #[tokio::test]
    async fn cancelling_a_run_ends_ffmpeg_and_waits_for_its_exit() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("cancel");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = waiting_ffmpeg(&bench, &marker);
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run.start(vec![ffmpeg]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;

        running.cancel();
        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Cancelled { confirmed: true });
        assert_eq!(report.end.reason(), refusal::RUN_CANCELLED);
        // ffmpeg was sent TERM and had stopped before the run reported.
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "stopped\n"
        );
    }

    #[tokio::test]
    async fn a_closed_channel_ends_ffmpeg_even_when_the_server_does_not() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("closed");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = waiting_ffmpeg(&bench, &marker);
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run.start(vec![ffmpeg]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;

        // Scryer goes away without a word: the channel closes.
        drop(running);

        // The supervisor saw its input end, ended ffmpeg, waited for it and
        // exited as it did.
        let finished = bounded(server.wait_for_remote(|records| {
            records
                .finished
                .iter()
                .find(|record| is_supervisor(&record.command))
                .cloned()
        }))
        .await;
        assert_eq!(
            finished.outcome,
            scryer_tunnel::test_support::CommandOutcome::Exited(0)
        );
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "stopped\n"
        );
    }

    #[tokio::test]
    async fn an_ffmpeg_that_ignores_term_is_killed_after_the_grace() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("deaf");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", DEAF_FFMPEG);
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run.start(vec![ffmpeg]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;

        running.cancel();
        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Cancelled { confirmed: true });
        // ffmpeg died of KILL, and the supervisor passed the signal on.
        let finished = bounded(server.wait_for_remote(|records| {
            records
                .finished
                .iter()
                .find(|record| is_supervisor(&record.command))
                .cloned()
        }))
        .await;
        assert_eq!(
            finished.outcome,
            scryer_tunnel::test_support::CommandOutcome::Signalled(9)
        );
    }

    #[tokio::test]
    async fn a_supervisor_that_hears_nothing_ends_ffmpeg() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("quiet");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = waiting_ffmpeg(&bench, &marker);
        let mut run = Run::new(&server, &ledger, &bench).await;
        // One line as the run starts, then none: the channel stays open and
        // nothing cancels the run.
        run.heartbeat = Duration::from_secs(24 * 60 * 60);
        run.quiet = Duration::from_secs(2);
        let mut running = run.start(vec![ffmpeg]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;

        let report = bounded(running.finish()).await;

        // The host ended ffmpeg with TERM, and the run ended as ffmpeg did.
        assert_eq!(report.end, RemoteFfmpegEnd::Finished);
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "stopped\n"
        );
    }

    #[tokio::test]
    async fn heartbeats_keep_a_run_going_past_the_quiet_limit() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("heard");
        let bench = Bench::new();
        // Ended by TERM this would end as a signal, not as status 0.
        let ffmpeg = bench.script("fake-ffmpeg", "echo started >&2\nsleep 5");
        let mut run = Run::new(&server, &ledger, &bench).await;
        run.heartbeat = Duration::from_millis(50);
        run.quiet = Duration::from_secs(2);
        let running = run.start(vec![ffmpeg]).await;

        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Finished);
    }

    /// A side writer whose every write fails.
    struct FailingWriter;

    impl tokio::io::AsyncWrite for FailingWriter {
        fn poll_write(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
            _buf: &[u8],
        ) -> std::task::Poll<std::io::Result<usize>> {
            std::task::Poll::Ready(Err(std::io::ErrorKind::StorageFull.into()))
        }
        fn poll_flush(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn poll_shutdown(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    #[tokio::test]
    async fn a_side_stream_that_cannot_be_written_stops_the_run() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("sidefail");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = bench.script(
            "fake-ffmpeg",
            &format!(
                "printf 'side bytes'\n\
                 trap 'kill \"$s\" 2>/dev/null; echo stopped > \"{marker}\"; exit 0' TERM\n\
                 sleep 600 </dev/null >/dev/null 2>&1 &\n\
                 s=$!\n\
                 wait \"$s\""
            ),
        );
        let run = Run::new(&server, &ledger, &bench).await;
        let running = run
            .start_with(vec![ffmpeg], Box::new(FailingWriter))
            .await
            .expect("start");

        let report = bounded(running.finish()).await;

        assert_eq!(
            report.end,
            RemoteFfmpegEnd::SideWriteFailed {
                kind: std::io::ErrorKind::StorageFull,
                confirmed: true
            }
        );
        assert_eq!(report.end.reason(), refusal::RUN_SIDE_WRITE_FAILED);
        assert_eq!(
            report.side.write_failed,
            Some(std::io::ErrorKind::StorageFull)
        );
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "stopped\n"
        );
    }

    #[tokio::test]
    async fn a_run_folder_that_cannot_be_entered_is_typed() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("nodir");
        let bench = Bench::new();
        let marker = bench.path("ran");
        let ffmpeg = bench.script("fake-ffmpeg", &format!("echo ran > \"{marker}\""));
        let mut run = Run::new(&server, &ledger, &bench).await;
        run.run_dir = bench.path("missing-run-dir");

        let report = bounded(run.start(vec![ffmpeg]).await.finish()).await;

        assert_eq!(report.end.reason(), refusal::RUN_DIR_UNUSABLE);
        assert!(!Path::new(&marker).exists());
    }

    #[tokio::test]
    async fn a_pid_file_that_cannot_be_written_ends_ffmpeg_at_once() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("nopid");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", DEAF_FFMPEG);
        let mut run = Run::new(&server, &ledger, &bench).await;
        run.pid_file = bench.path("missing-folder/.scryer-ffmpeg.pid");

        let report = bounded(run.start(vec![ffmpeg]).await.finish()).await;

        assert_eq!(report.end.reason(), refusal::RUN_PID_FILE_UNWRITABLE);
        assert!(
            matches!(
                &report.end,
                RemoteFfmpegEnd::Failed(SshFailure {
                    kind: SshFailureKind::ExitStatus {
                        code: remote_ffmpeg::EXIT_PID_FILE
                    },
                    ..
                })
            ),
            "{report:?}"
        );
    }

    #[tokio::test]
    async fn a_non_zero_status_is_typed() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("runstatus");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "exit 4");
        let run = Run::new(&server, &ledger, &bench).await;
        let running = run.start(vec![ffmpeg]).await;

        let report = bounded(running.finish()).await;

        let RemoteFfmpegEnd::Failed(failure) = &report.end else {
            panic!("{report:?}");
        };
        assert_eq!(failure.kind, SshFailureKind::ExitStatus { code: 4 });
        assert_eq!(report.end.reason(), refusal::FFMPEG_EXITED_NON_ZERO);
        assert_eq!(
            failure.facts(),
            vec![RefusalFact::new(refusal::EXIT_STATUS_FACT, "4".to_string())]
        );
    }

    #[tokio::test]
    async fn a_signal_is_typed() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("runsignal");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "kill -TERM $$");
        let run = Run::new(&server, &ledger, &bench).await;
        let running = run.start(vec![ffmpeg]).await;

        let report = bounded(running.finish()).await;

        let RemoteFfmpegEnd::Failed(failure) = &report.end else {
            panic!("{report:?}");
        };
        assert!(
            matches!(&failure.kind, SshFailureKind::Signal { signal, .. } if signal == "TERM"),
            "{failure:?}"
        );
        assert_eq!(report.end.reason(), refusal::FFMPEG_SIGNALLED);
    }

    #[tokio::test]
    async fn a_dropped_connection_is_typed() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("dropped");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = waiting_ffmpeg(&bench, &marker);
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run.start(vec![ffmpeg]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;

        server.drop_connections();
        let report = bounded(running.finish()).await;

        let RemoteFfmpegEnd::Failed(failure) = &report.end else {
            panic!("{report:?}");
        };
        assert_eq!(failure.kind, SshFailureKind::ConnectionLost, "{failure:?}");
        assert_eq!(report.end.reason(), refusal::CONNECTION_LOST);
    }

    #[tokio::test]
    async fn a_refused_run_is_typed() {
        let server = SshServerDouble::start(SshServerOptions::default()).await;
        let ledger = LedgerEntry::new("runrefused");
        let bench = Bench::new();
        let run = Run::new(&server, &ledger, &bench).await;

        let failure = run
            .start_with(vec!["ffmpeg".to_string()], Box::new(tokio::io::sink()))
            .await
            .err()
            .expect("refused");

        assert_eq!(failure.kind, SshFailureKind::ExecRefused);
        assert_eq!(failure.reason(), refusal::EXEC_REFUSED);
    }

    #[tokio::test]
    async fn a_held_forward_hands_connections_to_the_handler() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let server = exec_server().await;
        let ledger = LedgerEntry::new("forward");
        let session = executor(proxy_for(&ledger.0, server.addr()))
            .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
            .await
            .expect("session");
        let forward = bounded(session.forward_remote(|mut connection| async move {
            let _ = connection.stream.write_all(b"from scryer").await;
            let _ = connection.stream.shutdown().await;
        }))
        .await
        .expect("forward");
        let port = forward.port();
        assert_ne!(port, 0);

        // A program on the host connects to the forwarded port.
        let mut remote = bounded(tokio::net::TcpStream::connect(("127.0.0.1", port)))
            .await
            .expect("connect to the forwarded port");
        let mut received = Vec::new();
        bounded(remote.read_to_end(&mut received))
            .await
            .expect("read");
        assert_eq!(received, b"from scryer");

        drop(forward);
        bounded(
            server.wait_for_remote(|records| {
                records.cancelled_forwards.contains(&port).then_some(())
            }),
        )
        .await;
    }

    async fn plain_session(server: &SshServerDouble, ledger: &LedgerEntry) -> SshHostSession {
        executor(proxy_for(&ledger.0, server.addr()))
            .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
            .await
            .expect("session")
    }

    #[tokio::test]
    async fn a_prior_run_still_going_is_tied_to_its_pid_file_and_ended() {
        let server = lingering_server().await;
        let ledger = LedgerEntry::new("prior");
        let bench = Bench::new();
        let marker = bench.path("stopped");
        let ffmpeg = waiting_ffmpeg(&bench, &marker);
        let run = Run::new(&server, &ledger, &bench).await;
        let mut running = run.start(vec![ffmpeg.clone()]).await;
        let mut lines = running.take_log_lines().expect("lines");
        wait_for_line(&mut lines, "started").await;
        let checker = plain_session(&server, &ledger).await;

        // Another ffmpeg path does not tie the process to the run: it is left
        // alone.
        let other = bounded(host_ops::end_prior_run(
            &checker,
            &run.pid_file,
            &bench.path("another-ffmpeg"),
            Duration::from_secs(1),
        ))
        .await
        .expect("prior run");
        assert_eq!(other, host_ops::PriorRun::Unverified);
        assert_eq!(other.reason(), Some(refusal::PRIOR_RUN_UNVERIFIED));
        assert!(!Path::new(&marker).exists());

        // The run's own ffmpeg path, pid, start and folder tie it: it is ended.
        let prior = bounded(host_ops::end_prior_run(
            &checker,
            &run.pid_file,
            &ffmpeg,
            Duration::from_secs(1),
        ))
        .await
        .expect("prior run");
        assert_eq!(prior, host_ops::PriorRun::Ended);
        assert!(prior.clear());
        assert_eq!(
            std::fs::read_to_string(&marker).expect("marker"),
            "stopped\n"
        );
        let report = bounded(running.finish()).await;
        assert_eq!(report.end, RemoteFfmpegEnd::Finished);

        // Once it is gone, the same pid file reads as clear.
        let after = bounded(host_ops::end_prior_run(
            &checker,
            &run.pid_file,
            &ffmpeg,
            Duration::from_secs(1),
        ))
        .await
        .expect("prior run");
        assert_eq!(after, host_ops::PriorRun::Clear);
        // The pid file is kept; it is never removed.
        assert!(Path::new(&run.pid_file).exists());
    }

    #[tokio::test]
    async fn a_pid_file_that_cannot_be_trusted_is_never_acted_on() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("untrusted");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;
        let pid_file = bench.path("pid");
        let ffmpeg = bench.path("fake-ffmpeg");
        let check = async |contents: Option<&str>| {
            match contents {
                Some(contents) => std::fs::write(&pid_file, contents).expect("pid file"),
                None => {
                    let _ = std::fs::remove_file(&pid_file);
                }
            }
            host_ops::end_prior_run(&session, &pid_file, &ffmpeg, Duration::from_secs(1)).await
        };
        // A process this test started and owns.
        let mut own = tokio::process::Command::new("sleep")
            .arg("600")
            .kill_on_drop(true)
            .spawn()
            .expect("spawn");
        let own_pid = own.id().expect("pid");

        assert_eq!(
            bounded(check(None)).await.expect("no file"),
            host_ops::PriorRun::Clear
        );
        assert_eq!(
            bounded(check(Some("not a pid\nx\n/\n")))
                .await
                .expect("garbage"),
            host_ops::PriorRun::Unverified
        );
        assert_eq!(
            bounded(check(Some(""))).await.expect("empty"),
            host_ops::PriorRun::Unverified
        );
        // A live process whose start was never recorded is left alone.
        assert_eq!(
            bounded(check(Some(&format!("{own_pid}\nnone\n/\n"))))
                .await
                .expect("no token"),
            host_ops::PriorRun::Unverified
        );
        // A live process that started at another time is not the run's: the
        // pid was reused.
        assert_eq!(
            bounded(check(Some(&format!("{own_pid}\n0\n/\n"))))
                .await
                .expect("other start"),
            host_ops::PriorRun::Clear
        );
        // The process was never signalled.
        assert!(own.try_wait().expect("try wait").is_none());
        own.kill().await.expect("kill own sleep");
    }

    #[tokio::test]
    async fn the_scratch_space_is_read_from_df() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("df");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;

        let space = bounded(host_ops::scratch_space(
            &session,
            &bench.scratch().to_string_lossy(),
        ))
        .await
        .expect("df");

        assert!(space.total_bytes > 0);
        assert!(space.free_bytes <= space.total_bytes);
        let missing = bounded(host_ops::scratch_space(&session, &bench.path("missing")))
            .await
            .expect_err("missing folder");
        assert_eq!(missing, host_ops::HostStepError::Unreadable);
    }

    mod readiness {
        use super::*;
        use crate::transcoding::ssh_hosts::readiness::{check_forward, check_readiness};

        async fn check(
            server: &SshServerDouble,
            ledger: &LedgerEntry,
            host: &TranscodeSshHost,
            floor: u64,
        ) -> crate::transcoding::ssh_hosts::readiness::SshHostReadiness {
            bounded(check_readiness(
                &executor(proxy_for(&ledger.0, server.addr())),
                host,
                floor,
            ))
            .await
            .expect("readiness")
        }

        #[tokio::test]
        async fn a_host_that_passes_every_check_is_ready() {
            let server = exec_server().await;
            let ledger = LedgerEntry::new("ready");
            let bench = Bench::new();
            let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
            let scratch = bench.scratch();
            let host = host(&ledger.0, &ffmpeg, &scratch.to_string_lossy());

            let readiness = check(&server, &ledger, &host, 0).await;

            let probe = &readiness.probe;
            assert!(probe.ready(), "{probe:?}");
            assert_eq!(probe.ready_reason(), None);
            assert!(probe.facts.connected);
            let facts = &probe.facts.readiness;
            assert!(facts.checked);
            assert_eq!(readiness.forward, Some(Ok(())));
            assert!(facts.scratch_free_bytes.is_some_and(|free| free > 0));
            assert_eq!(facts.scratch_floor_bytes, Some(0));
            // The forward was opened and closed again; the scratch folder
            // holds nothing.
            assert!(entries(&scratch).is_empty(), "{:?}", entries(&scratch));
            let records = server.remote_records();
            assert!(
                records
                    .exec_commands
                    .iter()
                    .any(|line| line.contains("'df' '-Pk'")),
                "{:?}",
                records.exec_commands
            );
            // An operator's probe ends no ffmpeg and removes no run folder.
            assert!(
                !records.exec_commands.iter().any(|line| {
                    line.contains("scryer-prior-run") || line.contains(host_ops::RUN_DIR_PREFIX)
                }),
                "{:?}",
                records.exec_commands
            );
        }

        #[tokio::test]
        async fn scratch_below_the_floor_is_the_reason_with_its_numbers() {
            let server = exec_server().await;
            let ledger = LedgerEntry::new("low");
            let bench = Bench::new();
            let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
            let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());

            let readiness = check(&server, &ledger, &host, u64::MAX).await;

            let probe = &readiness.probe;
            assert!(probe.ok(), "the probe itself passed: {probe:?}");
            assert!(!probe.ready());
            assert_eq!(probe.ready_reason(), Some(refusal::SCRATCH_LOW));
            let facts = &probe.facts.readiness;
            let free = facts.scratch_free_bytes.expect("free bytes");
            assert_eq!(facts.scratch_floor_bytes, Some(u64::MAX));
            assert_eq!(
                probe
                    .ready_message()
                    .map(|message| message.contains(&free.to_string())),
                Some(true)
            );
            // The forward is still checked and reported.
            assert_eq!(readiness.forward, Some(Ok(())));
        }

        #[tokio::test]
        async fn a_host_that_refuses_forwards_is_ready_with_the_cause_reported() {
            let server = SshServerDouble::start(SshServerOptions {
                allow_exec: true,
                allow_remote_forwarding: false,
                ..SshServerOptions::default()
            })
            .await;
            let ledger = LedgerEntry::new("noforward");
            let bench = Bench::new();
            let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
            let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());

            let readiness = check(&server, &ledger, &host, 0).await;

            let probe = &readiness.probe;
            assert!(probe.ok(), "{probe:?}");
            assert!(probe.facts.readiness.scratch_free_bytes.is_some());
            // A host without a forward still runs jobs whose source is
            // mapped there, so it is ready.
            assert!(probe.ready(), "{probe:?}");
            let hold = readiness.forward.expect("checked").expect_err("no forward");
            assert_eq!(hold.reason, refusal::FORWARD_UNAVAILABLE);
            assert!(!hold.until_probe);
            assert_eq!(
                hold.facts,
                vec![
                    RefusalFact::new(refusal::FORWARD_CAUSE_FACT, refusal::FORWARD_REFUSED),
                    RefusalFact::new(refusal::FORWARD_ADDRESS_FACT, "127.0.0.1"),
                ]
            );
        }

        #[tokio::test]
        async fn a_forward_that_does_not_open_in_time_has_its_own_cause() {
            let server = exec_server().await;
            let ledger = LedgerEntry::new("slowforward");
            let bench = Bench::new();
            let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
            let host = host(&ledger.0, &ffmpeg, &bench.scratch().to_string_lossy());
            let session = executor(proxy_for(&ledger.0, server.addr()))
                .session(&host)
                .await
                .expect("session");

            // No time at all: the session has not connected when the bound
            // is reached, so the forward cannot have opened.
            let hold = bounded(check_forward(&session, Duration::ZERO))
                .await
                .expect_err("timed out");

            assert_eq!(hold.reason, refusal::FORWARD_UNAVAILABLE);
            assert_eq!(
                hold.facts,
                vec![
                    RefusalFact::new(refusal::FORWARD_CAUSE_FACT, refusal::FORWARD_TIMED_OUT),
                    RefusalFact::new(refusal::FORWARD_ADDRESS_FACT, "127.0.0.1"),
                    RefusalFact::new(refusal::TIMEOUT_SECONDS_FACT, "0"),
                ]
            );
        }

        #[tokio::test]
        async fn a_failed_probe_skips_the_readiness_checks() {
            let server = exec_server().await;
            let ledger = LedgerEntry::new("notready");
            let bench = Bench::new();
            let ffmpeg = bench.script("fake-ffmpeg", VERSION_SCRIPT);
            let host = host(&ledger.0, &ffmpeg, &bench.path("no-such-folder"));

            let readiness = check(&server, &ledger, &host, 0).await;

            let probe = &readiness.probe;
            assert!(probe.facts.connected);
            assert_eq!(probe.ready_reason(), Some(refusal::SCRATCH_DIR_MISSING));
            assert!(!probe.facts.readiness.checked);
            assert_eq!(readiness.forward, None);
            assert!(
                !server
                    .remote_records()
                    .exec_commands
                    .iter()
                    .any(|line| line.contains("'df'"))
            );
        }
    }

    #[tokio::test]
    async fn only_the_pass_files_are_removed_and_only_an_empty_run_folder() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("cleanup");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;
        let run_dir = host_ops::run_dir(&bench.scratch().to_string_lossy(), "job-1").expect("dir");

        let listed = bounded(host_ops::prepare_run_dir(&session, &run_dir, "job-1"))
            .await
            .expect("prepare");
        // The marker is left out of the listing; it names the job.
        assert!(listed.is_empty());
        assert_eq!(
            std::fs::read_to_string(Path::new(&run_dir).join(host_ops::RUN_MARKER_NAME))
                .expect("marker"),
            "scryer-transcode-run\njob-1\n"
        );
        for name in ["v.csv", "v0000.mkv", "v0001.mkv", "operator.mkv"] {
            std::fs::write(Path::new(&run_dir).join(name), name).expect("file");
        }
        let mut listed = bounded(host_ops::prepare_run_dir(&session, &run_dir, "job-1"))
            .await
            .expect("prepare again");
        listed.sort();
        assert_eq!(listed, ["operator.mkv", "v.csv", "v0000.mkv", "v0001.mkv"]);

        assert_eq!(
            bounded(host_ops::read_segment_list(&session, &run_dir))
                .await
                .expect("list")
                .as_deref(),
            Some("v.csv")
        );
        bounded(host_ops::remove_pass_files(&session, &run_dir, &listed))
            .await
            .expect("remove");

        // A file the pass does not write stays, and so does its folder.
        let mut left = entries(Path::new(&run_dir));
        left.sort();
        assert_eq!(left, vec![host_ops::RUN_MARKER_NAME, "operator.mkv"]);
        assert!(
            !bounded(host_ops::remove_run_dir(&session, &run_dir))
                .await
                .expect("rmdir")
        );
        assert!(Path::new(&run_dir).is_dir());
        assert_eq!(
            bounded(host_ops::read_segment_list(&session, &run_dir))
                .await
                .expect("no list"),
            None
        );
        std::fs::remove_file(Path::new(&run_dir).join("operator.mkv")).expect("test cleanup");
        bounded(host_ops::remove_run_marker(&session, &run_dir))
            .await
            .expect("unmark");
        assert!(
            bounded(host_ops::remove_run_dir(&session, &run_dir))
                .await
                .expect("rmdir")
        );
        assert!(!Path::new(&run_dir).exists());
        // Nothing to remove sends no command.
        let before = server.remote_records().exec_commands.len();
        bounded(host_ops::remove_pass_files(
            &session,
            &run_dir,
            &["operator.mkv".to_string()],
        ))
        .await
        .expect("nothing");
        assert_eq!(server.remote_records().exec_commands.len(), before);
    }

    #[tokio::test]
    async fn a_pulled_file_arrives_byte_for_byte() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("pull");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;
        let run_dir = bench.scratch();
        let bytes: Vec<u8> = (0..200_000u32).map(|index| (index % 251) as u8).collect();
        std::fs::write(run_dir.join("v0000.mkv"), &bytes).expect("segment");

        let mut pulled = Vec::new();
        let stats = bounded(host_ops::pull_file(
            &session,
            &run_dir.to_string_lossy(),
            "v0000.mkv",
            &mut pulled,
            BOUND,
        ))
        .await
        .expect("pull");

        assert_eq!(pulled, bytes);
        assert_eq!(stats.bytes, bytes.len() as u64);
        assert_eq!(stats.crc64, crc64(&bytes));
        let missing = bounded(host_ops::pull_file(
            &session,
            &run_dir.to_string_lossy(),
            "v0001.mkv",
            &mut Vec::new(),
            BOUND,
        ))
        .await;
        assert!(missing.is_err());
    }

    #[tokio::test]
    async fn a_pull_that_brings_nothing_ends_at_its_idle_limit() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("pull-idle");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;
        let run_dir = bench.scratch();
        // A pipe nobody writes to: the host's `cat` waits on it for ever.
        let made = std::process::Command::new("mkfifo")
            .arg(run_dir.join("v0000.mkv"))
            .status()
            .expect("mkfifo");
        assert!(made.success());

        let pulled = bounded(host_ops::pull_file(
            &session,
            &run_dir.to_string_lossy(),
            "v0000.mkv",
            &mut Vec::new(),
            Duration::from_secs(1),
        ))
        .await;

        assert_eq!(
            pulled.map(|pulled| pulled.bytes),
            Err(host_ops::PullError::Host(host_ops::HostStepError::TimedOut))
        );
    }

    fn proof_of(path: &str) -> crate::transcoding::storage_mappings::MappedSource {
        let mut file = std::fs::File::open(path).expect("open");
        let size = file.metadata().expect("size").len();
        let sample = scryer_disk::sample_reader(&mut file, size).expect("sample");
        crate::transcoding::storage_mappings::MappedSource {
            host_path: path.to_string(),
            size_bytes: sample.size_bytes,
            sample_bytes: sample.sample_bytes,
            sample_blake3: *blake3::Hash::from_hex(&sample.sample_blake3)
                .expect("hex")
                .as_bytes(),
        }
    }

    #[tokio::test]
    async fn a_mapped_source_is_checked_against_its_proof() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("mapped");
        let bench = Bench::new();
        let session = plain_session(&server, &ledger).await;
        let large = bench.path("large.mkv");
        let big: Vec<u8> = (0..(2 * 1024 * 1024 + 4096u32))
            .map(|index| (index % 253) as u8)
            .collect();
        std::fs::write(&large, &big).expect("large");
        let small = bench.path("small.mkv");
        std::fs::write(&small, b"a small synthetic source").expect("small");

        let large_proof = proof_of(&large);
        let small_proof = proof_of(&small);
        let before = server.remote_records().exec_commands.len();
        assert_eq!(
            bounded(host_ops::check_mapped_source(&session, &large_proof)).await,
            host_ops::MappedCheck::Matches
        );
        // The size, then the first and the last window: three commands.
        assert_eq!(server.remote_records().exec_commands.len() - before, 3);
        assert_eq!(
            bounded(host_ops::check_mapped_source(&session, &small_proof)).await,
            host_ops::MappedCheck::Matches
        );

        // The last window changed on the host.
        let mut changed = big.clone();
        *changed.last_mut().expect("byte") ^= 0xff;
        std::fs::write(&large, &changed).expect("change");
        assert_eq!(
            bounded(host_ops::check_mapped_source(&session, &large_proof)).await,
            host_ops::MappedCheck::Differs
        );
        // Another size is told by the first command alone.
        std::fs::write(&large, &big[..big.len() - 1]).expect("shorten");
        let before = server.remote_records().exec_commands.len();
        assert_eq!(
            bounded(host_ops::check_mapped_source(&session, &large_proof)).await,
            host_ops::MappedCheck::Differs
        );
        assert_eq!(server.remote_records().exec_commands.len() - before, 1);
        std::fs::remove_file(&large).expect("test cleanup");
        let gone = bounded(host_ops::check_mapped_source(&session, &large_proof)).await;
        assert_eq!(gone, host_ops::MappedCheck::Unreadable);
        assert_eq!(gone.reason(), Some(refusal::MAPPED_SOURCE_UNREADABLE));
    }

    mod passes {
        use std::sync::Mutex;

        use async_trait::async_trait;
        use tokio::sync::{Notify, watch};

        use super::*;
        use crate::transcoding::jobs::plan::{
            PassRate, PassVideo, PlannedBitDepth, PlannedEncoder, PlannedSourceFormat, PlannedTrack,
        };
        use crate::transcoding::jobs::{
            TranscodePass, TranscodePassOutcome, TranscodePiece, TranscodeSourceMode, pass_spec,
        };
        use crate::transcoding::ssh_hosts::run::{
            SshPass, SshPassLimits, SshPassResult, SshPassSink, run_ssh_pass,
        };

        const JOB: &str = "synthetic-job";
        const VERSION: &str = "ffmpeg version 8.1-synthetic Copyright (c) 2000-2026";

        fn spec() -> scryer_transcode_command::PassSpec {
            pass_spec::pass_spec(&TranscodePass {
                resume: None,
                opus: Default::default(),
                remux: None,
                source_format: PlannedSourceFormat::Matroska,
                video: Some(PassVideo {
                    encoder: PlannedEncoder::SvtAv1,
                    rate: PassRate::Crf { value: 30 },
                    preset: None,
                    film_grain: None,
                    key_interval: Some(240),
                    colour: None,
                    hdr: None,
                    bit_depth: PlannedBitDepth::Ten,
                    stream: Some(0),
                    rate_cap: None,
                    crop_even: false,
                    scale: None,
                    dolby_vision: false,
                    dolby_vision_dual_layer: false,
                    tuning: Vec::new(),
                    expert: None,
                }),
                tracks: vec![PlannedTrack::copy(1)],
                attachments: false,
                covers: false,
                stream_ids: Default::default(),
                threads: None,
                audio_arguments: Vec::new(),
                length_us: None,
            })
        }

        /// Takes every piece and keeps a note of what the run reported.
        #[derive(Default)]
        struct Sink {
            pieces: Mutex<Vec<TranscodePiece>>,
            progress: Mutex<Vec<u64>>,
            progress_seen: Notify,
            piece_kept: Notify,
            /// Scryer's scratch has room for this many asks, then none; zero
            /// is always room.
            room_asks: std::sync::atomic::AtomicU32,
            room_for: std::sync::atomic::AtomicU32,
            room_refused: Notify,
        }

        #[async_trait]
        impl SshPassSink for Sink {
            async fn encoded_progress(&self, encoded_us: u64) {
                self.progress.lock().expect("progress").push(encoded_us);
                self.progress_seen.notify_one();
            }
            async fn record_piece(&self, piece: TranscodePiece) -> bool {
                self.pieces.lock().expect("pieces").push(piece);
                self.piece_kept.notify_one();
                true
            }
            async fn scratch_room(&self) -> bool {
                use std::sync::atomic::Ordering;
                let asked = self.room_asks.fetch_add(1, Ordering::Relaxed);
                let room_for = self.room_for.load(Ordering::Relaxed);
                if room_for != 0 && asked >= room_for {
                    self.room_refused.notify_one();
                    return false;
                }
                true
            }
        }

        /// A fake ffmpeg that reads its input (over the forward with curl, or
        /// the mapped file), writes `input` to `seen`, then `body`.
        fn fake(bench: &Bench, seen: &str, body: &str) -> String {
            bench.script(
                "fake-ffmpeg",
                &format!(
                    "input=\nprev=\n\
                     for a in \"$@\"; do [ \"$prev\" = \"-i\" ] && input=$a; prev=$a; done\n\
                     printf '%s\\n' \"$input\" > \"{seen}\"\n\
                     case \"$input\" in\n\
                       http*) curl -sf -o /dev/null \"$input\" || exit 3 ;;\n\
                       *) cat \"${{input#file:}}\" > /dev/null || exit 3 ;;\n\
                     esac\n\
                     {body}"
                ),
            )
        }

        /// Two segments, progress and a side stream, then a clean exit.
        const FINISHING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
             printf 'segment zero' > v0000.mkv\n\
             printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
             printf 'segment one!' > v0001.mkv\n\
             printf 'v0001.mkv,6.0,12.0\\n' >> v.csv\n\
             printf 'frame=2\\nout_time_us=2000000\\nprogress=end\\n' >&2\n\
             printf 'side stream bytes'\n\
             exit 0";

        /// One segment, then a wait to be ended.
        const WAITING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
             printf 'segment zero' > v0000.mkv\n\
             printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
             trap 'kill \"$s\" 2>/dev/null; exit 0' TERM\n\
             sleep 600 </dev/null >/dev/null 2>&1 &\n\
             s=$!\n\
             wait \"$s\"";

        struct Case {
            server: SshServerDouble,
            _ledger: LedgerEntry,
            bench: Bench,
            source: String,
            seen: String,
        }

        impl Case {
            async fn new(name: &str) -> Self {
                let server = exec_server().await;
                let ledger = LedgerEntry::new(name);
                let bench = Bench::new();
                let source = bench.path("source.mkv");
                let bytes: Vec<u8> = (0..300_000u32).map(|index| (index % 241) as u8).collect();
                std::fs::write(&source, bytes).expect("source");
                let seen = bench.path("seen");
                Self {
                    server,
                    _ledger: ledger,
                    bench,
                    source,
                    seen,
                }
            }

            fn host(&self, ffmpeg: &str) -> TranscodeSshHost {
                host(
                    &self._ledger.0,
                    ffmpeg,
                    &self.bench.scratch().to_string_lossy(),
                )
            }

            fn pieces_dir(&self) -> PathBuf {
                self.bench.dir.path().join("pieces")
            }

            async fn run(
                &self,
                ffmpeg: &str,
                mapped: Option<&crate::transcoding::storage_mappings::MappedSource>,
                limits: SshPassLimits,
                sink: &Sink,
                cancel: watch::Receiver<bool>,
            ) -> SshPassResult {
                let session = plain_session(&self.server, &self._ledger).await;
                self.run_on(&session, ffmpeg, mapped, limits, sink, cancel)
                    .await
            }

            async fn run_on(
                &self,
                session: &SshHostSession,
                ffmpeg: &str,
                mapped: Option<&crate::transcoding::storage_mappings::MappedSource>,
                limits: SshPassLimits,
                sink: &Sink,
                cancel: watch::Receiver<bool>,
            ) -> SshPassResult {
                let host = self.host(ffmpeg);
                let spec = spec();
                let pieces_dir = self.pieces_dir();
                bounded(run_ssh_pass(
                    session,
                    SshPass {
                        host: &host,
                        job_id: JOB,
                        run: 1,
                        spec: &spec,
                        source: &crate::transcoding::jobs::TranscodeSource::File {
                            path: PathBuf::from(&self.source),
                            size: 300_000,
                        },
                        mapped,
                        pieces_dir: &pieces_dir,
                        ffmpeg_version: Some(VERSION),
                        capabilities: None,
                    },
                    limits,
                    sink,
                    cancel,
                ))
                .await
            }

            /// Only the host's pid file is left in its scratch folder.
            fn host_scratch_is_clean(&self) {
                let mut left = entries(&self.bench.scratch());
                left.retain(|name| name != host_ops::PID_FILE_NAME);
                assert!(left.is_empty(), "left on the host: {left:?}");
            }

            /// The piece files are exactly the recorded pieces.
            fn pieces_are_the_recorded_ones(&self, sink: &Sink) {
                let mut recorded: Vec<String> = sink
                    .pieces
                    .lock()
                    .expect("pieces")
                    .iter()
                    .map(|piece| {
                        Path::new(&piece.path)
                            .file_name()
                            .expect("name")
                            .to_string_lossy()
                            .into_owned()
                    })
                    .collect();
                recorded.sort();
                let mut on_disk = if self.pieces_dir().exists() {
                    entries(&self.pieces_dir())
                } else {
                    Vec::new()
                };
                on_disk.sort();
                assert_eq!(on_disk, recorded);
            }
        }

        fn limits() -> SshPassLimits {
            SshPassLimits {
                grace: Duration::from_secs(1),
                poll: Duration::from_millis(100),
                ..SshPassLimits::default()
            }
        }

        fn never_cancelled() -> watch::Receiver<bool> {
            let (sender, receiver) = watch::channel(false);
            std::mem::forget(sender);
            receiver
        }

        #[tokio::test]
        async fn a_pass_over_the_forward_brings_every_piece_back_and_leaves_nothing() {
            let case = Case::new("pass-forward").await;
            let ffmpeg = fake(&case.bench, &case.seen, FINISHING);
            let sink = Sink::default();

            let result = case
                .run(&ffmpeg, None, limits(), &sink, never_cancelled())
                .await;

            assert_eq!(result.end.outcome, TranscodePassOutcome::Done, "{result:?}");
            assert_eq!(result.hold, None);
            let used = result.end.source.expect("source use");
            assert_eq!(used.mode, TranscodeSourceMode::Link);
            assert_eq!(used.fallback, None);
            let seen = std::fs::read_to_string(&case.seen).expect("seen");
            assert!(seen.starts_with("http://127.0.0.1:"), "{seen}");

            let mut pieces = sink.pieces.lock().expect("pieces").clone();
            pieces.sort_by_key(|piece| piece.segment);
            let expected: [(Option<u32>, &[u8]); 3] = [
                (None, b"side stream bytes"),
                (Some(0), b"segment zero"),
                (Some(1), b"segment one!"),
            ];
            assert_eq!(pieces.len(), expected.len());
            for (piece, (segment, bytes)) in pieces.iter().zip(expected) {
                assert_eq!(piece.segment, segment);
                assert_eq!(piece.run, 1);
                assert_eq!(piece.size, bytes.len() as u64);
                assert_eq!(piece.crc, Some(crc64(bytes)));
                assert_eq!(std::fs::read(&piece.path).expect("piece"), bytes);
            }
            case.pieces_are_the_recorded_ones(&sink);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_mapped_source_that_matches_is_read_on_the_host() {
            let case = Case::new("pass-mapped").await;
            let ffmpeg = fake(&case.bench, &case.seen, FINISHING);
            let sink = Sink::default();
            let proof = proof_of(&case.source);

            let result = case
                .run(&ffmpeg, Some(&proof), limits(), &sink, never_cancelled())
                .await;

            assert_eq!(result.end.outcome, TranscodePassOutcome::Done, "{result:?}");
            let used = result.end.source.expect("source use");
            assert_eq!(used.mode, TranscodeSourceMode::Mapped);
            assert_eq!(
                std::fs::read_to_string(&case.seen).expect("seen"),
                format!("file:{}\n", case.source)
            );
            assert_eq!(sink.pieces.lock().expect("pieces").len(), 3);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_mapped_source_that_differs_falls_back_to_the_forward_with_a_code() {
            let case = Case::new("pass-differs").await;
            let ffmpeg = fake(&case.bench, &case.seen, FINISHING);
            let sink = Sink::default();
            let mut proof = proof_of(&case.source);
            proof.sample_blake3[0] ^= 0xff;

            let result = case
                .run(&ffmpeg, Some(&proof), limits(), &sink, never_cancelled())
                .await;

            assert_eq!(result.end.outcome, TranscodePassOutcome::Done, "{result:?}");
            let used = result.end.source.expect("source use");
            assert_eq!(used.mode, TranscodeSourceMode::Link);
            assert_eq!(
                used.fallback.as_deref(),
                Some(refusal::MAPPED_SOURCE_DIFFERS)
            );
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_cancelled_pass_ends_ffmpeg_and_removes_what_it_left() {
            let case = Case::new("pass-cancel").await;
            let ffmpeg = fake(&case.bench, &case.seen, WAITING);
            let sink = Sink::default();
            let (cancel, cancelled) = watch::channel(false);

            let run = case.run(&ffmpeg, None, limits(), &sink, cancelled);
            let stop = async {
                bounded(sink.piece_kept.notified()).await;
                cancel.send_replace(true);
            };
            let (result, ()) = tokio::join!(run, stop);

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::Cancelled,
                "{result:?}"
            );
            assert_eq!(result.hold, None);
            // The segment kept before the cancel is the job's to keep or drop.
            assert_eq!(sink.pieces.lock().expect("pieces").len(), 1);
            case.pieces_are_the_recorded_ones(&sink);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn progress_is_the_encoded_time_even_with_the_whole_source_read() {
            let case = Case::new("pass-progress").await;
            // The fake reads the whole 300,000-byte source over the forward
            // before it reports 1 s encoded, as ffmpeg does when it seeks to
            // the end for an index.
            let ffmpeg = fake(&case.bench, &case.seen, WAITING);
            let sink = Sink::default();
            let (cancel, cancelled) = watch::channel(false);
            let limits = SshPassLimits {
                progress_every: Duration::ZERO,
                ..limits()
            };

            let run = case.run(&ffmpeg, None, limits, &sink, cancelled);
            let stop = async {
                bounded(sink.progress_seen.notified()).await;
                cancel.send_replace(true);
            };
            let (result, ()) = tokio::join!(run, stop);

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::Cancelled,
                "{result:?}"
            );
            assert_eq!(*sink.progress.lock().expect("progress"), vec![1_000_000]);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_cancel_after_ffmpeg_ended_stops_the_wait_for_room() {
            let case = Case::new("pass-late-cancel").await;
            let ffmpeg = fake(&case.bench, &case.seen, FINISHING);
            let sink = Sink::default();
            // Room for the pass to start, none for its first segment.
            sink.room_for.store(1, std::sync::atomic::Ordering::Relaxed);
            let (cancel, cancelled) = watch::channel(false);

            let run = case.run(&ffmpeg, None, limits(), &sink, cancelled);
            let stop = async {
                // ffmpeg has exited on the host and a segment waits for room.
                bounded(case.server.wait_for_remote(|records| {
                    records
                        .finished
                        .iter()
                        .find(|record| is_supervisor(&record.command))
                        .cloned()
                }))
                .await;
                bounded(sink.room_refused.notified()).await;
                cancel.send_replace(true);
            };
            let (result, ()) = tokio::join!(run, stop);

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::Cancelled,
                "{result:?}"
            );
            assert!(sink.pieces.lock().expect("pieces").is_empty());
            // The stopped run's side stream stays for the job's next run.
            assert_eq!(entries(&case.pieces_dir()), vec!["r1-side.part"]);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_segment_the_host_stops_sending_ends_the_run_as_a_lost_host() {
            let case = Case::new("pass-pull-idle").await;
            // ffmpeg ends cleanly; its one segment is a pipe nobody writes
            // to, so the host's `cat` never sends a byte.
            let ffmpeg = fake(
                &case.bench,
                &case.seen,
                "printf 'frame=1\\nout_time_us=1000000\\nprogress=end\\n' >&2\n\
                 mkfifo v0000.mkv\n\
                 printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
                 printf 'side stream bytes'\n\
                 exit 0",
            );
            let sink = Sink::default();
            let limits = SshPassLimits {
                stall: Duration::from_secs(1),
                ..limits()
            };

            let result = case
                .run(&ffmpeg, None, limits, &sink, never_cancelled())
                .await;

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::NotHeld,
                "{result:?}"
            );
            assert_eq!(result.end.code, refusal::CONNECTION_LOST);
            assert!(result.hold.is_some(), "{result:?}");
            assert!(sink.pieces.lock().expect("pieces").is_empty());
        }

        #[tokio::test]
        async fn a_pass_that_does_no_work_is_stopped_as_stalled() {
            let case = Case::new("pass-stall").await;
            let ffmpeg = case.bench.script(
                "fake-ffmpeg",
                "trap 'kill \"$s\" 2>/dev/null; exit 0' TERM\n\
                 sleep 600 </dev/null >/dev/null 2>&1 &\n\
                 s=$!\n\
                 wait \"$s\"",
            );
            let sink = Sink::default();
            let limits = SshPassLimits {
                stall: Duration::from_secs(1),
                ..limits()
            };

            let result = case
                .run(&ffmpeg, None, limits, &sink, never_cancelled())
                .await;

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::Failed,
                "{result:?}"
            );
            assert_eq!(result.end.code, refusal::RUN_STALLED);
            assert!(sink.pieces.lock().expect("pieces").is_empty());
            case.pieces_are_the_recorded_ones(&sink);
            case.host_scratch_is_clean();
        }

        /// A relay in front of the server that can stop carrying bytes both
        /// ways while its sockets stay open.
        struct Relay {
            addr: std::net::SocketAddr,
            frozen: watch::Sender<bool>,
        }

        impl Relay {
            async fn start(target: std::net::SocketAddr) -> Self {
                let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
                    .await
                    .expect("relay bind");
                let addr = listener.local_addr().expect("relay address");
                let (frozen, thawed) = watch::channel(false);
                tokio::spawn(async move {
                    while let Ok((inbound, _)) = listener.accept().await {
                        let Ok(outbound) = tokio::net::TcpStream::connect(target).await else {
                            return;
                        };
                        let (from_client, to_client) = inbound.into_split();
                        let (from_server, to_server) = outbound.into_split();
                        tokio::spawn(Self::carry(from_client, to_server, thawed.clone()));
                        tokio::spawn(Self::carry(from_server, to_client, thawed.clone()));
                    }
                });
                Self { addr, frozen }
            }

            fn freeze(&self) {
                self.frozen.send_replace(true);
            }

            async fn carry(
                mut from: tokio::net::tcp::OwnedReadHalf,
                mut to: tokio::net::tcp::OwnedWriteHalf,
                mut frozen: watch::Receiver<bool>,
            ) {
                use tokio::io::{AsyncReadExt, AsyncWriteExt};
                let mut buffer = vec![0u8; 64 * 1024];
                loop {
                    let read = match from.read(&mut buffer).await {
                        Ok(0) | Err(_) => return,
                        Ok(read) => read,
                    };
                    if frozen.wait_for(|frozen| !*frozen).await.is_err() {
                        // The test is over; hold the sockets until dropped.
                        std::future::pending::<()>().await;
                    }
                    if to.write_all(&buffer[..read]).await.is_err() {
                        return;
                    }
                }
            }
        }

        #[tokio::test]
        async fn a_connection_that_stops_carrying_bytes_is_lost_and_the_host_ends_ffmpeg() {
            let case = Case::new("pass-frozen").await;
            let relay = Relay::start(case.server.addr()).await;
            let marker = case.bench.path("stopped");
            // One segment, then progress for as long as it runs, so the pass
            // never stalls while the connection carries it.
            let ffmpeg = fake(
                &case.bench,
                &case.seen,
                &format!(
                    "printf 'segment zero' > v0000.mkv\n\
                     printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
                     trap 'echo stopped > \"{marker}\"; exit 0' TERM\n\
                     i=0\n\
                     while :; do\n\
                       i=$((i + 1))\n\
                       printf 'frame=%s\\nout_time_us=%s000000\\nprogress=continue\\n' \"$i\" \"$i\" >&2\n\
                       sleep 0.1\n\
                     done"
                ),
            );
            let sink = Sink::default();
            let limits = SshPassLimits {
                stall: Duration::from_secs(2),
                stop_margin: Duration::from_secs(1),
                heartbeat: Duration::from_millis(50),
                quiet: Duration::from_secs(5),
                ..limits()
            };
            let session = executor(proxy_for(&case._ledger.0, relay.addr))
                .session(&case.host(&ffmpeg))
                .await
                .expect("session");

            let run = case.run_on(&session, &ffmpeg, None, limits, &sink, never_cancelled());
            let freeze = async {
                bounded(sink.piece_kept.notified()).await;
                relay.freeze();
            };
            let (result, ()) = tokio::join!(run, freeze);

            // The pass stalled and the host never reported the stop: the
            // connection is what went, so the job is not charged with the run.
            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::NotHeld,
                "{result:?}"
            );
            assert_eq!(result.end.code, refusal::CONNECTION_LOST);
            let hold = result.hold.expect("a hold");
            assert!(hold.until_probe);
            assert_eq!(hold.reason, refusal::CONNECTION_LOST);
            assert!(result.end.detail.contains("the host stopped answering"));
            case.pieces_are_the_recorded_ones(&sink);

            // Nothing reached the host after the freeze, yet its supervisor
            // ended ffmpeg once it had heard nothing for the quiet limit.
            let finished = bounded(case.server.wait_for_remote(|records| {
                records
                    .finished
                    .iter()
                    .find(|record| is_supervisor(&record.command))
                    .cloned()
            }))
            .await;
            assert_eq!(
                finished.outcome,
                scryer_tunnel::test_support::CommandOutcome::Exited(0)
            );
            assert_eq!(
                std::fs::read_to_string(&marker).expect("marker"),
                "stopped\n"
            );
        }

        #[tokio::test]
        async fn an_ffmpeg_that_fails_before_any_work_holds_the_host_for_a_probe() {
            let case = Case::new("pass-early").await;
            let ffmpeg = case
                .bench
                .script("fake-ffmpeg", "echo 'Unrecognized option' >&2\nexit 8");
            let sink = Sink::default();

            let result = case
                .run(&ffmpeg, None, limits(), &sink, never_cancelled())
                .await;

            assert_eq!(
                result.end.outcome,
                TranscodePassOutcome::Failed,
                "{result:?}"
            );
            let hold = result.hold.expect("a hold");
            assert!(hold.until_probe);
            assert_eq!(hold.reason, refusal::FFMPEG_EXITED_NON_ZERO);
            assert!(result.end.detail.contains("Unrecognized option"));
            case.pieces_are_the_recorded_ones(&sink);
            case.host_scratch_is_clean();
        }

        #[tokio::test]
        async fn a_host_short_of_scratch_runs_nothing_and_is_held_with_its_facts() {
            let case = Case::new("pass-low").await;
            let ffmpeg = fake(&case.bench, &case.seen, FINISHING);
            let sink = Sink::default();
            let limits = SshPassLimits {
                scratch_floor: u64::MAX,
                ..limits()
            };

            let result = case
                .run(&ffmpeg, None, limits, &sink, never_cancelled())
                .await;

            assert_eq!(result.end.outcome, TranscodePassOutcome::NotHeld);
            assert_eq!(result.end.code, refusal::SCRATCH_LOW);
            let hold = result.hold.expect("a hold");
            assert!(!hold.until_probe);
            let names: Vec<&str> = hold.facts.iter().map(|fact| fact.key).collect();
            assert_eq!(names, [refusal::FREE_BYTES_FACT, refusal::FLOOR_BYTES_FACT]);
            assert!(!Path::new(&case.seen).exists(), "ffmpeg ran");
            case.host_scratch_is_clean();
        }
    }
}

#[tokio::test]
async fn a_missing_proxy_is_refused() {
    let executor = ProxySshTranscodeExecutor::new(Arc::new(OneProxy(None)));
    let error = executor
        .session(&host("synthetic-gone", "ffmpeg", "/synthetic/scratch"))
        .await
        .err()
        .expect("refused");
    assert_eq!(error.validation_reason(), Some(refusal::PROXY_NOT_FOUND));
}

#[tokio::test]
async fn a_disabled_proxy_is_refused() {
    let ledger = LedgerEntry::new("disabled");
    let mut proxy = proxy_for(&ledger.0, "127.0.0.1:9".parse().unwrap());
    proxy.is_enabled = false;
    let executor = ProxySshTranscodeExecutor::new(Arc::new(OneProxy(Some(proxy))));
    let error = executor
        .probe(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
        .await
        .expect_err("refused");
    assert_eq!(error.validation_reason(), Some(refusal::PROXY_DISABLED));
}

#[tokio::test]
async fn a_proxy_that_is_not_an_ssh_tunnel_is_refused() {
    let ledger = LedgerEntry::new("http");
    let mut proxy = proxy_for(&ledger.0, "127.0.0.1:9".parse().unwrap());
    proxy.provider_type = scryer_domain::ProxyProviderType::Http;
    let executor = ProxySshTranscodeExecutor::new(Arc::new(OneProxy(Some(proxy))));
    let error = executor
        .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
        .await
        .err()
        .expect("refused");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::PROXY_NOT_SSH_TUNNEL)
    );
}

#[tokio::test]
async fn an_unusable_proxy_is_refused() {
    let ledger = LedgerEntry::new("unusable");
    let mut proxy = proxy_for(&ledger.0, "127.0.0.1:9".parse().unwrap());
    proxy.username_encrypted = None;
    let executor = ProxySshTranscodeExecutor::new(Arc::new(OneProxy(Some(proxy))));
    let error = executor
        .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
        .await
        .err()
        .expect("refused");
    assert_eq!(error.validation_reason(), Some(refusal::PROXY_UNUSABLE));
}

#[test]
fn every_tunnel_error_has_a_code() {
    let cases = [
        (
            TunnelError::Configuration("synthetic".into()),
            refusal::PROXY_UNUSABLE,
        ),
        (
            TunnelError::HostKeyMismatch {
                host: "h".into(),
                port: 22,
                expected: "a".into(),
                actual: "b".into(),
            },
            refusal::HOST_KEY_MISMATCH,
        ),
        (
            TunnelError::Connect {
                host: "h".into(),
                port: 22,
                detail: "d".into(),
            },
            refusal::CONNECT_FAILED,
        ),
        (
            TunnelError::Auth {
                username: "u".into(),
                host: "h".into(),
                port: 22,
                detail: "d".into(),
            },
            refusal::AUTH_FAILED,
        ),
        (
            TunnelError::Engine("synthetic".into()),
            refusal::CONNECT_FAILED,
        ),
        (
            TunnelError::ForwardRefused {
                host: "h".into(),
                port: 22,
                detail: "d".into(),
            },
            refusal::FORWARD_REFUSED,
        ),
        (
            TunnelError::ChannelClosed {
                host: "h".into(),
                port: 22,
            },
            refusal::CHANNEL_CLOSED,
        ),
        (
            TunnelError::RemoteExitSignal {
                signal: "KILL".into(),
                core_dumped: false,
            },
            refusal::FFMPEG_SIGNALLED,
        ),
    ];
    for (error, reason) in cases {
        assert_eq!(classify_tunnel_error(&error).reason(), reason, "{error:?}");
    }
    let signal = classify_tunnel_error(&TunnelError::RemoteExitSignal {
        signal: "KILL".into(),
        core_dumped: false,
    });
    assert_eq!(
        signal.facts(),
        vec![RefusalFact::new(refusal::SIGNAL_FACT, "KILL".to_string())]
    );
}

#[test]
fn only_the_exact_mktemp_path_counts_as_the_probe_file() {
    let stem = "/scratch/.scryer-probe-0123456789abcdef0123456789abcdef.";
    assert!(is_probe_file(&format!("{stem}Ab3dE5gH"), stem));
    assert!(!is_probe_file(&format!("{stem}Ab3dE5g"), stem));
    assert!(!is_probe_file(&format!("{stem}Ab3dE5gHi"), stem));
    assert!(!is_probe_file(&format!("{stem}Ab3d/5gH"), stem));
    assert!(!is_probe_file(&format!("{stem}Ab3d 5gH"), stem));
    assert!(!is_probe_file("/scratch", stem));
    assert!(!is_probe_file("/other/.scryer-probe-x.Ab3dE5gH", stem));
}

#[test]
fn the_version_line_is_the_first_line_without_control_characters() {
    assert_eq!(
        version_line(b"\n  ffmpeg version 8.0\x1b[0m extra\nnext\n").as_deref(),
        Some("ffmpeg version 8.0[0m extra")
    );
    assert_eq!(version_line(b"\n\n"), None);
    let long = "v".repeat(MAX_VERSION_LINE_CHARS * 2);
    assert_eq!(
        version_line(long.as_bytes()).map(|line| line.chars().count()),
        Some(MAX_VERSION_LINE_CHARS)
    );
}

#[test]
fn a_probe_record_round_trips_through_json() {
    let facts = SshProbeFacts {
        ffmpeg_version: Some("ffmpeg version synthetic".into()),
        scratch: ScratchCheck::Writable,
        ..SshProbeFacts::default()
    };
    let json = serde_json::to_string(&facts).expect("json");
    let back: SshProbeFacts = serde_json::from_str(&json).expect("parse");
    assert_eq!(back, facts);
    // Capabilities are kept beside the document, not in it.
    let with = SshProbeFacts {
        capabilities: Some(version_only_capabilities()),
        ..facts.clone()
    };
    assert_eq!(serde_json::to_string(&with).expect("json"), json);
    let unknown: SshProbeFacts =
        serde_json::from_str(r#"{"scratch":"some_later_state"}"#).expect("parse");
    assert_eq!(unknown.scratch, ScratchCheck::NotChecked);
}
