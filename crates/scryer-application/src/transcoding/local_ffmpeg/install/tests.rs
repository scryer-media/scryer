//! Installs and updates against synthetic releases a local mock serves, in a
//! temporary config folder. Nothing waits for time to pass: an install that
//! runs in the background is awaited through the install flight it holds,
//! bounded so a missed end fails.
#![cfg(feature = "runtime-plugin-trust")]

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::archive::ManifestSha256;
use super::*;
use crate::host_tier::HostTier;
use crate::plugins::catalog::RequiredSigner;

const BOUND: Duration = Duration::from_secs(60);

async fn bounded<F: Future>(future: F) -> F::Output {
    tokio::time::timeout(BOUND, future)
        .await
        .expect("the awaited condition did not arrive")
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn v(text: &str) -> ForkVersion {
    ForkVersion::parse(text).expect("version")
}

fn target() -> &'static str {
    release::this_target().expect("the tests run on a platform the fork builds for")
}

/// The synthetic signature over `manifest` by `signer`'s ref.
fn synthetic_bundle(manifest: &[u8], tag_ref: &str) -> Vec<u8> {
    format!("synthetic {tag_ref} {}", blake3::hash(manifest).to_hex()).into_bytes()
}

/// Stands in for the signature check: accepts only the synthetic signature
/// over the manifest by the fork's release workflow at the release's tag.
fn synthetic_verifier(
    manifest: Vec<u8>,
    bundle: Vec<u8>,
    signer: RequiredSigner,
) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send>> {
    let ok = signer.github_repository == "scryer-media/scryer-ffmpeg"
        && signer.github_workflow.as_deref() == Some(".github/workflows/scryer-release.yml")
        && signer
            .github_ref
            .as_deref()
            .is_some_and(|tag_ref| bundle == synthetic_bundle(&manifest, tag_ref));
    Box::pin(async move {
        if ok {
            Ok(())
        } else {
            Err(AppError::validation_refused(
                "TEST_SIGNATURE_REFUSED",
                "the synthetic signature does not match",
            ))
        }
    })
}

enum Entry<'a> {
    Dir(&'a [u8]),
    File(&'a [u8], &'a [u8]),
    Symlink(&'a [u8], &'a [u8]),
}

/// A `.tar.zst` of `entries`, with names written as given, unchecked.
fn tar_zst(entries: &[Entry<'_>]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for entry in entries {
        let mut header = tar::Header::new_gnu();
        let (name, data, kind): (&[u8], &[u8], tar::EntryType) = match entry {
            Entry::Dir(name) => (name, b"", tar::EntryType::Directory),
            Entry::File(name, data) => (name, data, tar::EntryType::Regular),
            Entry::Symlink(name, _) => (name, b"", tar::EntryType::Symlink),
        };
        header.as_old_mut().name[..name.len()].copy_from_slice(name);
        if let Entry::Symlink(_, to) = entry {
            header.as_old_mut().linkname[..to.len()].copy_from_slice(to);
        }
        header.set_entry_type(kind);
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append(&header, data).expect("tar entry");
    }
    let tar = builder.into_inner().expect("tar");
    zstd::stream::encode_all(&tar[..], 3).expect("zstd")
}

/// A synthetic ffmpeg that passes the new binary's check: it prints its
/// version line for `-version` and empty listings for the rest.
fn binary_of(version: &ForkVersion) -> Vec<u8> {
    format!(
        "#!/bin/sh\ncase \" $* \" in *' -version '*) \
         echo 'ffmpeg version {version} Copyright (c) 2000-2026' ;; esac\nexit 0\n"
    )
    .into_bytes()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = ManifestSha256::new();
    hasher.update(bytes);
    hasher.hex()
}

/// A release as the mock serves it.
struct Release {
    version: ForkVersion,
    archive: Vec<u8>,
    manifest: serde_json::Value,
}

impl Release {
    /// A good release: its binary at `bin/ffmpeg` under a top folder.
    fn good(version: &str) -> Self {
        let version = v(version);
        let binary = binary_of(&version);
        let archive = tar_zst(&[
            Entry::Dir(b"scryer-ffmpeg/"),
            Entry::Dir(b"scryer-ffmpeg/bin/"),
            Entry::File(b"scryer-ffmpeg/bin/ffmpeg", &binary),
            Entry::File(b"scryer-ffmpeg/LICENSE", b"synthetic licence"),
        ]);
        Self::of(version, archive, &binary, "scryer-ffmpeg/bin/ffmpeg")
    }

    /// A release whose verified binary is `binary`.
    #[cfg(unix)]
    fn with_binary(version: &str, binary: &[u8]) -> Self {
        let archive = tar_zst(&[
            Entry::Dir(b"scryer-ffmpeg/"),
            Entry::Dir(b"scryer-ffmpeg/bin/"),
            Entry::File(b"scryer-ffmpeg/bin/ffmpeg", binary),
        ]);
        Self::of(v(version), archive, binary, "scryer-ffmpeg/bin/ffmpeg")
    }

    fn of(version: ForkVersion, archive: Vec<u8>, binary: &[u8], binary_path: &str) -> Self {
        let manifest = serde_json::json!({
            "schema": "scryer.ffmpeg.release.v1",
            "version": version.as_str(),
            "tag": version.tag(),
            "commit": "0123456789abcdef0123456789abcdef01234567",
            "version_line": format!("ffmpeg version {version}"),
            "artifacts": [{
                "target": target(),
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
                "libc": "glibc",
                "libc_min": "2.28",
                "archive": version.archive_name(target()),
                "size": archive.len(),
                "blake3": blake3::hash(&archive).to_hex().to_string(),
                "sha256": sha256_hex(&archive),
                "binary": binary_path,
                "binary_size": binary.len(),
                "binary_blake3": blake3::hash(binary).to_hex().to_string(),
            }],
        });
        Self {
            version,
            archive,
            manifest,
        }
    }

    fn artifact(&mut self) -> &mut serde_json::Value {
        &mut self.manifest["artifacts"][0]
    }

    async fn publish(&self, server: &MockServer) {
        let tag = self.version.tag();
        let manifest = serde_json::to_vec(&self.manifest).expect("manifest");
        let bundle = synthetic_bundle(&manifest, &format!("refs/tags/{tag}"));
        self.publish_signed(server, manifest, bundle).await;
    }

    async fn publish_signed(&self, server: &MockServer, manifest: Vec<u8>, bundle: Vec<u8>) {
        let tag = self.version.tag();
        for (asset, body) in [
            ("scryer-ffmpeg.json".to_string(), manifest),
            ("scryer-ffmpeg.json.sigstore.json".to_string(), bundle),
            (self.version.archive_name(target()), self.archive.clone()),
        ] {
            Mock::given(method("GET"))
                .and(path(format!("/download/{tag}/{asset}")))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
                .mount(server)
                .await;
        }
    }
}

async fn answer_latest(server: &MockServer, tag: &str) {
    Mock::given(method("GET"))
        .and(path("/latest"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "tag_name": tag })),
        )
        .mount(server)
        .await;
}

struct Bench {
    app: AppUseCase,
    admin: User,
    _dir: tempfile::TempDir,
    managed: PathBuf,
    server: MockServer,
}

impl Bench {
    async fn new() -> Self {
        let dir = tempfile::tempdir().expect("dir");
        let config = dir.path().join("config");
        let (app, admin, _) = crate::lib_tests::bootstrap_application_upgrade(config.clone());
        app.transcode_queue()
            .local
            .set_host_tier(HostTier::Standard);
        let server = MockServer::start().await;
        let state = app.managed_install();
        state.set_source(ReleaseSource::at(&server.uri()));
        state.set_verifier(synthetic_verifier);
        Self {
            app,
            admin,
            _dir: dir,
            managed: config.join("managed-ffmpeg"),
            server,
        }
    }

    /// Wait for the install running in the background to end.
    async fn settle(&self) {
        drop(bounded(self.app.managed_install().flight.clone().lock_owned()).await);
    }

    async fn install(&self) -> ManagedFfmpegStatus {
        self.app
            .install_transcode_managed_ffmpeg(&self.admin)
            .await
            .expect("install started");
        self.settle().await;
        self.status().await
    }

    async fn status(&self) -> ManagedFfmpegStatus {
        self.app
            .transcode_managed_ffmpeg_status(&self.admin)
            .await
            .expect("status")
    }

    fn active(&self) -> Option<PathBuf> {
        self.app.services.config.managed_ffmpeg.active_ffmpeg()
    }

    fn binary(&self, version: &str) -> PathBuf {
        self.managed.join(binary_file_name(&v(version)))
    }

    /// Files Scryer never made, and look-alikes of what it makes.
    fn plant_neighbours(&self) {
        std::fs::create_dir_all(&self.managed).expect("managed dir");
        std::fs::write(self.managed.join("operator-notes.txt"), b"keep").expect("notes");
        std::fs::write(self.managed.join("ffmpeg-notaversion"), b"keep").expect("lookalike");
        std::fs::write(self.managed.join("ffmpeg-9.1-scryer.5.bak"), b"keep").expect("backup");
        std::fs::write(self.managed.join(".scryer-xyz.partial"), b"keep").expect("odd partial");
        std::fs::write(self.managed.join(".scryer-ABCDEF012.partial"), b"keep")
            .expect("upper partial");
        let folder = self.managed.join("ffmpeg-9.0-scryer.2");
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::write(folder.join("inside"), b"keep").expect("inside");
    }

    fn neighbours_survive(&self) {
        for name in [
            "operator-notes.txt",
            "ffmpeg-notaversion",
            "ffmpeg-9.1-scryer.5.bak",
            ".scryer-xyz.partial",
            ".scryer-ABCDEF012.partial",
        ] {
            assert_eq!(
                std::fs::read(self.managed.join(name)).expect(name),
                b"keep",
                "{name}"
            );
        }
        assert_eq!(
            std::fs::read(self.managed.join("ffmpeg-9.0-scryer.2/inside")).expect("inside"),
            b"keep"
        );
    }

    async fn failure_code(&self) -> Option<&'static str> {
        self.status().await.last_failure.map(|failure| failure.code)
    }
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777
}

#[test]
fn managed_names_are_exact() {
    let version = v("9.1-scryer.5");
    let name = binary_file_name(&version);
    assert_eq!(binary_version(&name), Some(version));
    for other in [
        "ffmpeg",
        "ffmpeg-",
        "ffmpeg-9.1",
        "ffmpeg-notaversion",
        "ffmpeg-9.1-scryer.5.bak",
        "ffmpeg-9.1-scryer.05",
        "xffmpeg-9.1-scryer.5",
    ] {
        assert_eq!(binary_version(other), None, "{other}");
    }
    assert!(is_staging_name(".scryer-0123abcde.partial"));
    for other in [
        ".scryer-0123abcd.partial",
        ".scryer-0123abcdef.partial",
        ".scryer-ABCDEF012.partial",
        ".scryer-xyz.partial",
        ".scry-sf-0123abcde.partial",
    ] {
        assert!(!is_staging_name(other), "{other}");
    }
    assert!(!is_leftover(&name, Some(&name)));
    assert!(is_leftover(&name, None));
    assert!(is_leftover(".scryer-0123abcde.partial", Some(&name)));
    assert!(!is_leftover("operator-notes.txt", None));
}

#[test]
fn an_update_never_goes_back() {
    let installed = v("9.1-scryer.5");
    assert_eq!(update_target(&installed, None), None);
    assert_eq!(update_target(&installed, Some(v("9.1-scryer.2"))), None);
    assert_eq!(
        update_target(&installed, Some(v("9.1-scryer.6"))),
        Some(v("9.1-scryer.6"))
    );
    assert_eq!(
        update_target(&v("9.1-scryer.1"), None),
        Some(release::default_version())
    );
}

#[tokio::test]
async fn an_install_verifies_the_release_and_keeps_only_its_binary() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    // Left by an install that was cut short: a staging file and a binary no
    // record names.
    std::fs::write(bench.managed.join(".scryer-0123abcde.partial"), b"partial").expect("partial");
    std::fs::write(bench.binary("9.0-scryer.1"), b"orphan").expect("orphan");
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
    // Installing never turns Scryer's own ffmpeg on.
    assert!(!status.enabled);
    assert!(status.available);
    assert_eq!(status.progress, None);
    let binary = bench.binary("9.1-scryer.5");
    assert_eq!(status.path.as_deref(), Some(binary.as_path()));
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.5"))
    );
    #[cfg(unix)]
    assert_eq!(mode(&binary), 0o700);
    bench.neighbours_survive();
    assert_eq!(
        names(&bench.managed),
        vec![
            ".scryer-ABCDEF012.partial",
            ".scryer-xyz.partial",
            "ffmpeg-9.0-scryer.2",
            "ffmpeg-9.1-scryer.5",
            "ffmpeg-9.1-scryer.5.bak",
            "ffmpeg-notaversion",
            "operator-notes.txt",
        ]
    );
    // The record survives a restart: a fresh read of the settings finds it.
    bench
        .app
        .managed_install()
        .with(|live| live.installed = None);
    bench
        .app
        .services
        .config
        .managed_ffmpeg
        .set_active_ffmpeg(None);
    bench.app.load_managed_ffmpeg().await.expect("loaded");
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));

    let again = bench
        .app
        .install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("already installed");
    assert_eq!(again.validation_reason(), Some(refusal::ALREADY_INSTALLED));
}

#[tokio::test]
async fn an_update_replaces_the_binary_and_keeps_the_neighbours() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;

    let early = bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("nothing newer known");
    assert_eq!(early.validation_reason(), Some(refusal::NO_UPDATE));

    Release::good("9.1-scryer.6").publish(&bench.server).await;
    answer_latest(&bench.server, "n9.1-scryer.6").await;
    let checked = bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked");
    assert_eq!(checked.latest_version.as_deref(), Some("9.1-scryer.6"));
    assert_eq!(checked.update_version.as_deref(), Some("9.1-scryer.6"));
    assert!(checked.last_checked_at.is_some());

    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.6"));
    assert_eq!(status.update_version, None);
    let binary = bench.binary("9.1-scryer.6");
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.6"))
    );
    bench.neighbours_survive();
    assert_eq!(
        names(&bench.managed),
        vec![
            ".scryer-ABCDEF012.partial",
            ".scryer-xyz.partial",
            "ffmpeg-9.0-scryer.2",
            "ffmpeg-9.1-scryer.5.bak",
            "ffmpeg-9.1-scryer.6",
            "ffmpeg-notaversion",
            "operator-notes.txt",
        ]
    );
}

/// Install the default release, then fail an update to `broken`, and check
/// the installed binary is untouched, still active and still recorded.
async fn a_failed_update_leaves_the_old_binary(broken: Release, code: &'static str) {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let before = names(&bench.managed);
    let old = bench.binary("9.1-scryer.5");

    answer_latest(&bench.server, &broken.version.tag()).await;
    broken.publish(&bench.server).await;
    bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked");
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;

    assert_eq!(bench.failure_code().await, Some(code));
    let status = bench.status().await;
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
    assert_eq!(status.progress, None);
    assert_eq!(bench.active().as_deref(), Some(old.as_path()));
    assert_eq!(
        std::fs::read(&old).expect("old binary"),
        binary_of(&v("9.1-scryer.5"))
    );
    bench.neighbours_survive();
    // Nothing of the failed update is left: no staging file, no binary.
    assert_eq!(names(&bench.managed), before);
}

/// A new binary that does not pass its own check is never made active: the
/// installed one stays recorded, active and in place, the failure names both
/// releases, and the new binary does not stay.
#[cfg(unix)]
#[tokio::test]
async fn an_update_whose_binary_fails_its_check_keeps_the_old_one() {
    for (binary, reason) in [
        (&b"#!/bin/sh\nexit 1\n"[..], refusal::PROBE_FAILED),
        (
            &b"#!/bin/sh\necho 'ffmpeg version 6.1 Copyright (c) 2000-2023'\nexit 0\n"[..],
            refusal::FFMPEG_TOO_OLD,
        ),
    ] {
        let broken = Release::with_binary("9.1-scryer.6", binary);
        a_failed_update_leaves_the_old_binary(broken, refusal::NEW_BINARY_CHECK_FAILED).await;
        // The failure's facts, read on a bench of their own.
        let bench = Bench::new().await;
        Release::good(release::DEFAULT_VERSION)
            .publish(&bench.server)
            .await;
        bench.install().await;
        let broken = Release::with_binary("9.1-scryer.6", binary);
        answer_latest(&bench.server, &broken.version.tag()).await;
        broken.publish(&bench.server).await;
        bench
            .app
            .check_transcode_managed_ffmpeg_update(&bench.admin)
            .await
            .expect("checked");
        bench
            .app
            .update_transcode_managed_ffmpeg(&bench.admin)
            .await
            .expect("update started");
        bench.settle().await;
        let failure = bench.status().await.last_failure.expect("failure");
        assert_eq!(failure.code, refusal::NEW_BINARY_CHECK_FAILED);
        assert_eq!(failure.version.as_deref(), Some("9.1-scryer.6"));
        assert_eq!(failure.kept_version.as_deref(), Some("9.1-scryer.5"));
        assert_eq!(failure.check_reason.as_deref(), Some(reason));
    }
}

/// A first install whose binary fails its check leaves nothing active and
/// nothing of its own behind.
#[cfg(unix)]
#[tokio::test]
async fn an_install_whose_binary_fails_its_check_leaves_nothing_active() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    let before = names(&bench.managed);
    Release::with_binary(release::DEFAULT_VERSION, b"#!/bin/sh\nexit 1\n")
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("failure");
    assert_eq!(failure.code, refusal::NEW_BINARY_CHECK_FAILED);
    assert_eq!(failure.kept_version, None);
    assert_eq!(failure.check_reason.as_deref(), Some(refusal::PROBE_FAILED));
    assert_eq!(status.installed_version, None);
    assert_eq!(bench.active(), None);
    bench.neighbours_survive();
    assert_eq!(names(&bench.managed), before);
}

#[tokio::test]
async fn an_archive_that_does_not_match_its_digest_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.artifact()["blake3"] = serde_json::json!("0".repeat(64));
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_MISMATCH).await;
}

#[tokio::test]
async fn an_archive_whose_sha256_differs_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.artifact()["sha256"] = serde_json::json!("f".repeat(64));
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_MISMATCH).await;
}

#[tokio::test]
async fn an_archive_shorter_than_its_manifest_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    let size = broken.archive.len() + 1;
    broken.artifact()["size"] = serde_json::json!(size);
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_MISMATCH).await;
}

#[tokio::test]
async fn a_binary_that_does_not_match_its_digest_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.artifact()["binary_blake3"] = serde_json::json!("0".repeat(64));
    a_failed_update_leaves_the_old_binary(broken, refusal::BINARY_MISMATCH).await;
}

#[tokio::test]
async fn an_archive_with_a_link_is_refused() {
    let version = v("9.1-scryer.6");
    let binary = binary_of(&version);
    let archive = tar_zst(&[
        Entry::File(b"bin/ffmpeg", &binary),
        Entry::Symlink(b"bin/ffprobe", b"/etc/passwd"),
    ]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_UNSAFE).await;
}

#[tokio::test]
async fn an_archive_that_climbs_out_is_refused() {
    let version = v("9.1-scryer.6");
    let binary = binary_of(&version);
    let archive = tar_zst(&[
        Entry::File(b"../ffmpeg-9.1-scryer.5", b"overwrite"),
        Entry::File(b"bin/ffmpeg", &binary),
    ]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_UNSAFE).await;
}

#[tokio::test]
async fn an_archive_with_an_absolute_path_is_refused() {
    let version = v("9.1-scryer.6");
    let binary = binary_of(&version);
    let archive = tar_zst(&[Entry::File(b"/bin/ffmpeg", &binary)]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::ARCHIVE_UNSAFE).await;
}

#[tokio::test]
async fn a_manifest_for_another_release_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.manifest["version"] = serde_json::json!("9.1-scryer.7");
    a_failed_update_leaves_the_old_binary(broken, refusal::RELEASE_MANIFEST_INVALID).await;
}

#[tokio::test]
async fn a_manifest_of_another_schema_is_refused() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.manifest["schema"] = serde_json::json!("scryer.ffmpeg.release.v2");
    a_failed_update_leaves_the_old_binary(broken, refusal::RELEASE_MANIFEST_INVALID).await;
}

#[tokio::test]
async fn a_release_without_this_platform_is_refused_cleanly() {
    let mut broken = Release::good("9.1-scryer.6");
    broken.artifact()["target"] = serde_json::json!("plan9-mips");
    a_failed_update_leaves_the_old_binary(broken, refusal::PLATFORM_UNSUPPORTED).await;
}

#[tokio::test]
async fn a_signature_by_anyone_else_is_refused() {
    let broken = Release::good("9.1-scryer.6");
    let bench_manifest = serde_json::to_vec(&broken.manifest).expect("manifest");
    // Signed at another tag: the signer the release must have does not match.
    let bundle = synthetic_bundle(&bench_manifest, "refs/tags/n9.1-scryer.5");
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let before = names(&bench.managed);
    answer_latest(&bench.server, "n9.1-scryer.6").await;
    broken
        .publish_signed(&bench.server, bench_manifest, bundle)
        .await;
    bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked");
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;

    assert_eq!(
        bench.failure_code().await,
        Some(refusal::RELEASE_SIGNATURE_INVALID)
    );
    assert_eq!(names(&bench.managed), before);
    bench.neighbours_survive();
}

#[tokio::test]
async fn the_real_verifier_refuses_a_bundle_signed_for_another_repository() {
    // A genuine Sigstore bundle, for Scryer's own upgrade manifest: valid,
    // but not signed by the fork's release workflow.
    let manifest =
        include_bytes!("../../../../test-fixtures/sigstore/scryer-upgrade-manifest-v0.19.3.json")
            .to_vec();
    let bundle = include_bytes!(
        "../../../../test-fixtures/sigstore/scryer-upgrade-manifest-v0.19.3.sigstore.json"
    )
    .to_vec();
    let refused = pipeline::verify_manifest_signature(
        manifest.clone(),
        bundle.clone(),
        release::default_version().signer(),
    )
    .await
    .expect_err("another signer");
    assert_eq!(
        pipeline::signature_failure(refused).validation_reason(),
        Some(refusal::RELEASE_SIGNATURE_INVALID)
    );

    // And an install that runs the real verifier refuses the release and
    // keeps nothing.
    let bench = Bench::new().await;
    *bench
        .app
        .managed_install()
        .verify
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = None;
    let release = Release::good(release::DEFAULT_VERSION);
    release
        .publish_signed(&bench.server, manifest, bundle)
        .await;
    let status = bench.install().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code),
        Some(refusal::RELEASE_SIGNATURE_INVALID)
    );
    assert_eq!(status.installed_version, None);
    assert_eq!(bench.active(), None);
    assert_eq!(names(&bench.managed), Vec::<String>::new());
}

#[tokio::test]
async fn an_unreachable_release_is_reported_and_not_kept() {
    let bench = Bench::new().await;
    Mock::given(method("GET"))
        .and(path("/latest"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&bench.server)
        .await;
    let refused = bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect_err("unreachable");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::RELEASE_UNREACHABLE)
    );
    let status = bench.status().await;
    assert_eq!(status.latest_version, None);
    assert_eq!(status.last_checked_at, None);
    assert_eq!(
        status.last_failure.map(|failure| failure.code),
        Some(refusal::RELEASE_UNREACHABLE)
    );

    // An install whose release is missing fails the same way.
    let status = bench.install().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code),
        Some(refusal::RELEASE_UNREACHABLE)
    );
    assert_eq!(status.installed_version, None);
}

#[tokio::test]
async fn one_install_runs_at_a_time() {
    let bench = Bench::new().await;
    let flight = bench.app.take_install_flight().expect("flight");
    let refused = bench
        .app
        .install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("in progress");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::INSTALL_IN_PROGRESS)
    );
    drop(flight);
    let refused = bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("not installed");
    assert_eq!(refused.validation_reason(), Some(refusal::NOT_INSTALLED));
}

#[tokio::test]
async fn a_small_host_cannot_install() {
    let bench = Bench::new().await;
    bench
        .app
        .transcode_queue()
        .local
        .set_host_tier(HostTier::Small);
    let refused = bench
        .app
        .install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("small host");
    assert_eq!(refused.validation_reason(), Some(refusal::HOST_TOO_SMALL));
}

#[tokio::test]
async fn auto_update_is_idle_until_turned_on_and_never_goes_back() {
    let bench = Bench::new().await;
    // Nothing installed and auto-update off: no request.
    {
        let _never = Mock::given(method("GET"))
            .and(path("/latest"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount_as_scoped(&bench.server)
            .await;
        bench.app.managed_ffmpeg_auto_update_pass().await;
        Release::good(release::DEFAULT_VERSION)
            .publish(&bench.server)
            .await;
        bench.install().await;
        bench.app.managed_ffmpeg_auto_update_pass().await;
    }
    assert!(!bench.status().await.auto_update);

    // On, with an older release published as the newest: nothing changes.
    let status = bench
        .app
        .set_transcode_managed_ffmpeg_auto_update(&bench.admin, true)
        .await
        .expect("auto-update on");
    assert!(status.auto_update);
    {
        let _older = Mock::given(method("GET"))
            .and(path("/latest"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "tag_name": "n9.1-scryer.2" })),
            )
            .expect(1)
            .mount_as_scoped(&bench.server)
            .await;
        bench.app.managed_ffmpeg_auto_update_pass().await;
        // The answer is kept: a second pass makes no request.
        bench.app.managed_ffmpeg_auto_update_pass().await;
    }
    let status = bench.status().await;
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
    assert_eq!(status.update_version, None);
}

#[tokio::test]
async fn auto_update_moves_to_a_newer_release() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    bench
        .app
        .set_transcode_managed_ffmpeg_auto_update(&bench.admin, true)
        .await
        .expect("auto-update on");
    Release::good("9.1-scryer.6").publish(&bench.server).await;
    answer_latest(&bench.server, "n9.1-scryer.6").await;

    bench.app.managed_ffmpeg_auto_update_pass().await;

    let status = bench.status().await;
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.6"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("9.1-scryer.6").as_path())
    );
    assert!(!bench.binary("9.1-scryer.5").exists());
    bench.neighbours_survive();
}

/// Answers the latest-release lookup only once the test lets it, so a test
/// can act while an update pass waits on its lookup.
struct HeldLatest {
    arrived: tokio::sync::mpsc::UnboundedSender<()>,
    release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    tag: &'static str,
}

impl wiremock::Respond for HeldLatest {
    fn respond(&self, _request: &wiremock::Request) -> ResponseTemplate {
        let _ = self.arrived.send(());
        self.release
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .recv_timeout(BOUND)
            .expect("the test releases the lookup");
        ResponseTemplate::new(200).set_body_json(serde_json::json!({ "tag_name": self.tag }))
    }
}

#[tokio::test]
async fn an_update_pass_that_waited_keeps_the_binary_installed_meanwhile() {
    let bench = Bench::new().await;
    // The lookup is answered by its own server, which holds it.
    let gate = MockServer::start().await;
    bench.app.managed_install().set_source(
        ReleaseSource::at(&bench.server.uri()).with_latest_url(format!("{}/latest", gate.uri())),
    );
    let (arrived_tx, mut arrived) = tokio::sync::mpsc::unbounded_channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    // A newer release is announced whose assets are not published, so the
    // pass's install fails after its sweep has run.
    Mock::given(method("GET"))
        .and(path("/latest"))
        .respond_with(HeldLatest {
            arrived: arrived_tx,
            release: std::sync::Mutex::new(release_rx),
            tag: "n9.1-scryer.6",
        })
        .expect(1)
        .mount(&gate)
        .await;
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    // An older release is installed and active, with auto-update on.
    std::fs::create_dir_all(&bench.managed).expect("managed dir");
    std::fs::write(bench.binary("9.1-scryer.2"), binary_of(&v("9.1-scryer.2"))).expect("old");
    bench
        .app
        .record_managed_install(&v("9.1-scryer.2"), target())
        .await
        .expect("recorded");
    bench.app.load_managed_ffmpeg().await.expect("loaded");
    bench
        .app
        .set_transcode_managed_ffmpeg_auto_update(&bench.admin, true)
        .await
        .expect("auto-update on");

    let pass = tokio::spawn({
        let app = bench.app.clone();
        async move { app.managed_ffmpeg_auto_update_pass().await }
    });
    bounded(arrived.recv()).await.expect("the pass looked up");
    // While the pass waits on its lookup, the operator updates to the
    // default release.
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;
    let current = bench.binary("9.1-scryer.5");
    assert_eq!(bench.active().as_deref(), Some(current.as_path()));
    assert!(!bench.binary("9.1-scryer.2").exists());

    release_tx.send(()).expect("release the lookup");
    bounded(pass).await.expect("the pass ended");
    bench.settle().await;

    // The pass tried the announced release and failed, and its sweep kept
    // the binary the record names.
    let status = bench.status().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code),
        Some(refusal::RELEASE_UNREACHABLE)
    );
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
    assert!(!status.binary_missing);
    assert_eq!(bench.active().as_deref(), Some(current.as_path()));
    assert_eq!(
        std::fs::read(&current).expect("the active binary"),
        binary_of(&v("9.1-scryer.5"))
    );
}

#[tokio::test]
async fn a_missing_binary_is_reported_and_put_back() {
    let bench = Bench::new().await;
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    assert!(!bench.install().await.binary_missing);
    let binary = bench.binary("9.1-scryer.5");

    std::fs::remove_file(&binary).expect("binary gone");
    let status = bench.status().await;
    assert!(status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));

    // Install puts the recorded release back.
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert!(!status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.5"))
    );

    // So does update, with nothing newer known.
    std::fs::remove_file(&binary).expect("binary gone again");
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("repair started");
    bench.settle().await;
    let status = bench.status().await;
    assert!(!status.binary_missing);
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.5"))
    );
}

/// The app's settings, except that recording an installed release fails.
struct RecordWriteFails(Arc<dyn crate::SettingsRepository>);

#[async_trait::async_trait]
impl crate::SettingsRepository for RecordWriteFails {
    async fn get_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        self.0.get_setting_json(scope, key_name, scope_id).await
    }

    async fn get_setting_json_explicit(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        self.0
            .get_setting_json_explicit(scope, key_name, scope_id)
            .await
    }

    async fn upsert_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
        value_json: String,
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<()> {
        self.0
            .upsert_setting_json(
                scope,
                key_name,
                scope_id,
                value_json,
                source,
                updated_by_user_id,
            )
            .await
    }

    async fn upsert_global_settings_json(
        &self,
        scope: &str,
        values: &[(String, String)],
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<()> {
        if values
            .iter()
            .any(|(key, _)| key == MANAGED_FFMPEG_INSTALLED_KEY)
        {
            return Err(AppError::Repository(
                "the settings store is read-only".into(),
            ));
        }
        self.0
            .upsert_global_settings_json(scope, values, source, updated_by_user_id)
            .await
    }

    async fn delete_setting_value(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<()> {
        self.0.delete_setting_value(scope, key_name, scope_id).await
    }

    async fn delete_values_for_scope_id(&self, scope_id: &str) -> AppResult<u32> {
        self.0.delete_values_for_scope_id(scope_id).await
    }
}

#[tokio::test]
async fn a_record_that_cannot_be_written_is_reported_as_such() {
    let bench = Bench::new().await;
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let settings = bench.app.services.config.settings.clone();
    let app = bench
        .app
        .with_test_overrides(|builder| builder.with_settings(Arc::new(RecordWriteFails(settings))));

    app.install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("install started");
    bench.settle().await;

    let status = app
        .transcode_managed_ffmpeg_status(&bench.admin)
        .await
        .expect("status");
    assert_eq!(
        status.last_failure.map(|failure| failure.code),
        Some(refusal::INSTALL_WRITE_FAILED)
    );
    assert_eq!(status.installed_version, None);
    assert_eq!(bench.active(), None);
}

#[tokio::test]
async fn only_a_lookup_that_asked_moves_the_last_check() {
    let bench = Bench::new().await;
    Mock::given(method("GET"))
        .and(path("/latest"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "tag_name": "n9.1-scryer.5" })),
        )
        .expect(1)
        .mount(&bench.server)
        .await;
    let first = bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked")
        .last_checked_at
        .expect("a check that asked is recorded");
    // Asked again at once, the kept answer is reused and the last check stays.
    let second = bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked again");
    assert_eq!(second.last_checked_at, Some(first));
    assert_eq!(second.latest_version.as_deref(), Some("9.1-scryer.5"));
}

async fn answer_latest_once(server: &MockServer, tag: &str) -> wiremock::MockGuard {
    Mock::given(method("GET"))
        .and(path("/latest"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "tag_name": tag })),
        )
        .expect(1)
        .mount_as_scoped(server)
        .await
}

#[tokio::test]
async fn a_failure_settles_once_a_later_check_shows_it_no_longer_holds() {
    let bench = Bench::new().await;
    // A failed lookup is settled by the next lookup that succeeds.
    {
        let _down = Mock::given(method("GET"))
            .and(path("/latest"))
            .respond_with(ResponseTemplate::new(503))
            .mount_as_scoped(&bench.server)
            .await;
        bench
            .app
            .check_transcode_managed_ffmpeg_update(&bench.admin)
            .await
            .expect_err("unreachable");
    }
    assert_eq!(
        bench.failure_code().await,
        Some(refusal::RELEASE_UNREACHABLE)
    );
    {
        let _up = answer_latest_once(&bench.server, "n9.1-scryer.5").await;
        bench
            .app
            .check_transcode_managed_ffmpeg_update(&bench.admin)
            .await
            .expect("checked");
    }
    assert_eq!(bench.failure_code().await, None);

    // A failed update stays while its release is still the one to take.
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let mut broken = Release::good("9.1-scryer.6");
    broken.artifact()["blake3"] = serde_json::json!("0".repeat(64));
    broken.publish(&bench.server).await;
    {
        let _four = answer_latest_once(&bench.server, "n9.1-scryer.6").await;
        bench
            .app
            .look_up_latest_managed_ffmpeg(Duration::ZERO)
            .await
            .expect("looked up");
    }
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;
    assert_eq!(bench.failure_code().await, Some(refusal::ARCHIVE_MISMATCH));
    {
        let _four = answer_latest_once(&bench.server, "n9.1-scryer.6").await;
        bench
            .app
            .look_up_latest_managed_ffmpeg(Duration::ZERO)
            .await
            .expect("looked up");
    }
    assert_eq!(bench.failure_code().await, Some(refusal::ARCHIVE_MISMATCH));

    // A newer release replaces it as the one to take, which settles it.
    {
        let _five = answer_latest_once(&bench.server, "n9.1-scryer.7").await;
        bench
            .app
            .look_up_latest_managed_ffmpeg(Duration::ZERO)
            .await
            .expect("looked up");
    }
    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.update_version.as_deref(), Some("9.1-scryer.7"));
}

#[tokio::test]
async fn an_older_glibc_is_refused_before_the_archive_is_downloaded() {
    let bench = Bench::new().await;
    bench.app.managed_install().set_host_glibc(Some("2.17"));
    Release::good(release::DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("refused");
    assert_eq!(failure.code, refusal::GLIBC_TOO_OLD);
    assert_eq!(failure.host_glibc.as_deref(), Some("2.17"));
    assert_eq!(failure.required_glibc.as_deref(), Some("2.28"));
    assert_eq!(status.installed_version, None);
    let requests = bench.server.received_requests().await.expect("recorded");
    assert!(
        requests
            .iter()
            .all(|request| !request.url.path().ends_with(".tar.zst")),
        "the archive was requested"
    );

    // A host that meets the minimum installs the same release.
    bench.app.managed_install().set_host_glibc(Some("2.28"));
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.5"));
}

/// The manifest and Sigstore bundle published with the default release, as
/// downloaded.
const PUBLISHED_MANIFEST: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.5.json"
));
const PUBLISHED_BUNDLE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.5.sigstore.json"
));

/// The published default release passes the shared verifier as the default
/// release's signer, against the trust root the build embeds; a changed
/// manifest, another tag, another workflow or another repository is refused.
#[tokio::test]
async fn the_published_default_release_passes_the_real_signature_check() {
    use crate::plugins::catalog::verify_signed_blob;

    let signer = release::default_version().signer();
    verify_signed_blob(
        PUBLISHED_MANIFEST.to_vec(),
        PUBLISHED_BUNDLE.to_vec(),
        signer.clone(),
    )
    .await
    .expect("the published release verifies");
    // The check an install makes is the same verifier.
    bounded(pipeline::verify_manifest_signature(
        PUBLISHED_MANIFEST.to_vec(),
        PUBLISHED_BUNDLE.to_vec(),
        signer.clone(),
    ))
    .await
    .expect("the install's check accepts the published release");

    let mut altered = PUBLISHED_MANIFEST.to_vec();
    let at = altered
        .iter()
        .position(|byte| *byte == b'3')
        .expect("a digit to change");
    altered[at] = b'4';
    let other_tag = v("9.1-scryer.6").signer();
    let other_workflow = RequiredSigner {
        github_workflow: Some(".github/workflows/release.yml".to_string()),
        ..signer.clone()
    };
    let other_repository = RequiredSigner {
        github_repository: "scryer-media/scryer".to_string(),
        ..signer.clone()
    };
    for (case, manifest, signer) in [
        ("changed manifest", altered, signer.clone()),
        ("other tag", PUBLISHED_MANIFEST.to_vec(), other_tag),
        (
            "other workflow",
            PUBLISHED_MANIFEST.to_vec(),
            other_workflow,
        ),
        (
            "other repository",
            PUBLISHED_MANIFEST.to_vec(),
            other_repository,
        ),
    ] {
        let refused = verify_signed_blob(manifest, PUBLISHED_BUNDLE.to_vec(), signer)
            .await
            .expect_err(case);
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::plugins::ARTIFACT_UNTRUSTED),
            "{case}: {refused}"
        );
        assert_eq!(
            pipeline::signature_failure(refused).validation_reason(),
            Some(refusal::RELEASE_SIGNATURE_INVALID),
            "{case}"
        );
    }
}

/// Names a folder holding a downloaded copy of the published default
/// release's manifest, bundle and linux-aarch64 archive, under their asset
/// names, for the test below.
const PUBLISHED_RELEASE_DIR_ENV: &str = "SCRYER_TEST_PUBLISHED_FFMPEG_RELEASE_DIR";

/// Runs one install of the published default release for linux-aarch64
/// through the production pipeline, real signature check included: a local
/// mock serves the downloaded assets, and the archive's size, BLAKE3 and
/// SHA-256 and the unpacked binary's size and BLAKE3 are checked against the
/// signed manifest. The archive is too large for the repository, so this is
/// run by hand with [`PUBLISHED_RELEASE_DIR_ENV`] set; unset, it passes
/// without checking anything. It makes no call past the loopback mock, and
/// the binary is never run.
#[tokio::test]
#[ignore = "needs a downloaded copy of the published release"]
async fn the_published_default_release_installs_for_linux_aarch64() {
    let Some(assets) = std::env::var_os(PUBLISHED_RELEASE_DIR_ENV).map(PathBuf::from) else {
        eprintln!("{PUBLISHED_RELEASE_DIR_ENV} is unset; nothing checked");
        return;
    };
    let version = release::default_version();
    let target = "linux-aarch64";
    let read = |name: &str| std::fs::read(assets.join(name)).expect(name);
    let manifest = read("scryer-ffmpeg.json");
    assert_eq!(
        manifest, PUBLISHED_MANIFEST,
        "the downloaded manifest is the fixture"
    );
    let server = MockServer::start().await;
    let tag = version.tag();
    for (asset, body) in [
        ("scryer-ffmpeg.json".to_string(), manifest),
        (
            "scryer-ffmpeg.json.sigstore.json".to_string(),
            read("scryer-ffmpeg.json.sigstore.json"),
        ),
        (
            version.archive_name(target),
            read(&version.archive_name(target)),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/download/{tag}/{asset}")))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
            .mount(&server)
            .await;
    }

    let work = tempfile::tempdir().expect("work dir");
    let managed = work.path().join("managed-ffmpeg");
    pipeline::ensure_dir(&managed).await.expect("managed dir");
    let source = ReleaseSource::at(&server.uri());
    let progress = |_: InstallProgress| {};
    let binary = bounded(pipeline::install_release(pipeline::InstallRequest {
        dir: &managed,
        source: &source,
        version: &version,
        target,
        verify: pipeline::verify_manifest_signature,
        host_glibc: pipeline::GlibcVersion::parse("2.28"),
        progress: &progress,
    }))
    .await
    .expect("the published release installs");

    let name = binary_file_name(&version);
    assert_eq!(binary, managed.join(&name));
    // The staged archive is gone; only the binary is left.
    assert_eq!(names(&managed), vec![name]);
    let bytes = std::fs::read(&binary).expect("binary");
    let hash = blake3::hash(&bytes).to_hex().to_string();
    assert_eq!(bytes.len(), 29_588_688);
    assert_eq!(
        hash,
        "3191505cd78e1d61ee642c677618ac2d5ae92b2e2d9a2742e9782a43cbdc391c"
    );
    // A 64-bit little-endian ELF for aarch64 (e_machine 183).
    assert_eq!(&bytes[..6], b"\x7fELF\x02\x01");
    assert_eq!(u16::from_le_bytes([bytes[18], bytes[19]]), 183);
    #[cfg(unix)]
    assert_eq!(mode(&binary) & 0o077, 0, "only the owner may run it");
    eprintln!(
        "installed {} ({} bytes, BLAKE3 {hash})",
        binary.display(),
        bytes.len()
    );
}
