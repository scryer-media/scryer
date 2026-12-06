//! The SSH executor against the in-process SSH server double, which runs
//! each command with `/bin/sh -c` on this machine. Small shell scripts stand
//! in for ffmpeg.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use scryer_domain::ProxyConfig;

use super::*;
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
struct OneProxy(Option<ProxyConfig>);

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

fn proxy_for(id: &str, addr: std::net::SocketAddr) -> ProxyConfig {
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
    }
}

/// A proxy id no other test uses, so the shared host-key ledger keeps each
/// test's pin apart; forgotten again when the test's guard drops.
struct LedgerEntry(String);

impl LedgerEntry {
    fn new(name: &str) -> Self {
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
    use crate::transcoding::ssh_hosts::remote_ffmpeg::{
        RemoteFfmpeg, RemoteFfmpegEnd, RemoteFfmpegOptions,
    };
    use scryer_transcode_link::listings::Listings;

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

    async fn run(
        server: &SshServerDouble,
        ledger: &LedgerEntry,
        argv: Vec<String>,
    ) -> RemoteFfmpeg {
        let session = executor(proxy_for(&ledger.0, server.addr()))
            .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
            .await
            .expect("session");
        bounded(RemoteFfmpeg::start(
            &session,
            &argv,
            RemoteFfmpegOptions::default(),
        ))
        .await
        .expect("start")
    }

    #[tokio::test]
    async fn a_run_delivers_lines_from_both_streams() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("lines");
        let bench = Bench::new();
        let ffmpeg = bench.script(
            "fake-ffmpeg",
            "echo \"argument: $1\"\nprintf 'frame=1\\rframe=2\\n' >&2\necho done",
        );
        let mut running = run(&server, &ledger, vec![ffmpeg, "a b; $(c)".to_string()]).await;
        let mut stdout = running.take_stdout_lines().expect("stdout");
        let mut stderr = running.take_stderr_lines().expect("stderr");

        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Finished);
        assert_eq!(report.end.reason(), refusal::RUN_FINISHED);
        let mut out = Vec::new();
        while let Some(line) = bounded(stdout.recv()).await {
            out.push(line);
        }
        let mut err = Vec::new();
        while let Some(line) = bounded(stderr.recv()).await {
            err.push(line);
        }
        // The argument reached the program as one word, untouched by a shell.
        assert_eq!(out, vec!["argument: a b; $(c)", "done"]);
        assert_eq!(err, vec!["frame=1", "frame=2"]);
        assert_eq!(report.stdout.lines, 2);
        assert_eq!(report.stderr.lines, 2);
        assert_eq!(report.stdout.dropped_lines, 0);
    }

    #[tokio::test]
    async fn cancelling_a_run_ends_the_remote_process() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("cancel");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "echo started\nexec sleep 600");
        let mut running = run(&server, &ledger, vec![ffmpeg]).await;
        let mut stdout = running.take_stdout_lines().expect("stdout");
        assert_eq!(bounded(stdout.recv()).await.as_deref(), Some("started"));

        running.cancel();
        let report = bounded(running.finish()).await;

        assert_eq!(report.end, RemoteFfmpegEnd::Cancelled);
        assert_eq!(report.end.reason(), refusal::RUN_CANCELLED);
        let finished =
            bounded(server.wait_for_remote(|records| records.finished.first().cloned())).await;
        assert_ne!(
            finished.outcome,
            scryer_tunnel::test_support::CommandOutcome::Exited(0)
        );
    }

    #[tokio::test]
    async fn a_non_zero_status_is_typed() {
        let server = exec_server().await;
        let ledger = LedgerEntry::new("runstatus");
        let bench = Bench::new();
        let ffmpeg = bench.script("fake-ffmpeg", "exit 4");
        let running = run(&server, &ledger, vec![ffmpeg]).await;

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
        let running = run(&server, &ledger, vec![ffmpeg]).await;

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
        let ffmpeg = bench.script("fake-ffmpeg", "echo started\nexec sleep 600");
        let mut running = run(&server, &ledger, vec![ffmpeg]).await;
        let mut stdout = running.take_stdout_lines().expect("stdout");
        assert_eq!(bounded(stdout.recv()).await.as_deref(), Some("started"));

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
        let session = executor(proxy_for(&ledger.0, server.addr()))
            .session(&host(&ledger.0, "ffmpeg", "/synthetic/scratch"))
            .await
            .expect("session");

        let failure = bounded(RemoteFfmpeg::start(
            &session,
            &["ffmpeg".to_string()],
            RemoteFfmpegOptions::default(),
        ))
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
        .err()
        .expect("refused");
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
