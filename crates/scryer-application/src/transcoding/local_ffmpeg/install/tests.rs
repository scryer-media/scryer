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
use crate::plugins::catalog::RequiredSigner;
use crate::transcoding::local_ffmpeg::release;

#[cfg(test)]
mod fixture_reasons {
    crate::reason_codes! {
        /// A reason another crate defines, or one only these tests know.
        pub(super) enum FixtureReason {
            /// The one refusal the fixture answers with.
            SignatureRefused => "TEST_SIGNATURE_REFUSED",
        }
    }
}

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

fn v(text: &str) -> ReleaseVersion {
    Product::Ffmpeg.parse(text).expect("version")
}

fn target() -> &'static str {
    Product::Ffmpeg
        .this_target()
        .expect("the tests run on a platform the fork builds for")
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
                fixture_reasons::FixtureReason::SignatureRefused,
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
fn binary_of(version: &ReleaseVersion) -> Vec<u8> {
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
    version: ReleaseVersion,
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

    fn of(version: ReleaseVersion, archive: Vec<u8>, binary: &[u8], binary_path: &str) -> Self {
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

/// Store a yes or no setting directly, as an earlier run left it.
async fn store_switch(app: &AppUseCase, key: &str, value: bool) {
    app.services
        .config
        .settings
        .upsert_global_settings_json(
            crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
            &[(
                key.to_string(),
                serde_json::to_string(&value).expect("value"),
            )],
            crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("stored");
}

/// Transcoding on this machine is on and auto-update off, so a test starts
/// each install and lookup itself.
async fn transcoding_here_without_auto_update(app: &AppUseCase) {
    store_switch(app, super::super::LOCAL_FFMPEG_ENABLED_KEY, true).await;
    store_switch(app, MANAGED_AUTO_UPDATE_KEY, false).await;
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
        let server = MockServer::start().await;
        let state = app.managed_install();
        state.set_source(ReleaseSource::at(&server.uri()));
        state.set_verifier(synthetic_verifier);
        // Serves no worker, so nothing here reaches the published releases.
        app.managed_state(Product::Worker)
            .set_source(ReleaseSource::at(&server.uri()));
        transcoding_here_without_auto_update(&app).await;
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

    async fn install(&self) -> ManagedInstallStatus {
        self.app
            .install_transcode_managed_ffmpeg(&self.admin)
            .await
            .expect("install started");
        self.settle().await;
        self.status().await
    }

    async fn status(&self) -> ManagedInstallStatus {
        self.app
            .transcode_managed_ffmpeg_status(&self.admin)
            .await
            .expect("status")
    }

    fn active(&self) -> Option<PathBuf> {
        self.app.services.config.managed_ffmpeg.active()
    }

    fn binary(&self, version: &str) -> PathBuf {
        self.managed.join(binary_file_name(&v(version)))
    }

    /// Files Scryer never made, and look-alikes of what it makes.
    fn plant_neighbours(&self) {
        std::fs::create_dir_all(&self.managed).expect("managed dir");
        std::fs::write(self.managed.join("operator-notes.txt"), b"keep").expect("notes");
        std::fs::write(self.managed.join("ffmpeg-notaversion"), b"keep").expect("lookalike");
        std::fs::write(self.managed.join("ffmpeg-9.1-scryer.7.bak"), b"keep").expect("backup");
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
            "ffmpeg-9.1-scryer.7.bak",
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
        self.status()
            .await
            .last_failure
            .map(|failure| failure.code.code())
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
    let version = v("9.1-scryer.7");
    let name = binary_file_name(&version);
    assert_eq!(binary_version(&name), Some(version.clone()));
    for other in [
        "ffmpeg",
        "ffmpeg-",
        "ffmpeg-9.1",
        "ffmpeg-notaversion",
        "ffmpeg-9.1-scryer.7.bak",
        "ffmpeg-9.1-scryer.06",
        "xffmpeg-9.1-scryer.7",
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
    assert!(!is_leftover(Product::Ffmpeg, &name, Some(&version)));
    assert!(is_leftover(Product::Ffmpeg, &name, None));
    assert!(is_leftover(
        Product::Ffmpeg,
        &name,
        Some(&v("9.1-scryer.8"))
    ));
    assert!(is_leftover(
        Product::Ffmpeg,
        ".scryer-0123abcde.partial",
        Some(&version)
    ));
    assert!(!is_leftover(Product::Ffmpeg, "operator-notes.txt", None));
    assert_eq!(folder_version(Product::Ffmpeg, "ffmpeg-9.0-scryer.2"), None);
}

#[test]
fn an_update_never_goes_back() {
    let installed = v("9.1-scryer.7");
    assert_eq!(update_target(&installed, None), None);
    assert_eq!(update_target(&installed, Some(v("9.1-scryer.2"))), None);
    assert_eq!(
        update_target(&installed, Some(v("9.1-scryer.8"))),
        Some(v("9.1-scryer.8"))
    );
    assert_eq!(
        update_target(&v("9.1-scryer.1"), None),
        Some(Product::Ffmpeg.default_version())
    );
}

/// An installed ffmpeg below the level disc and menu work needs is reported as
/// outdated with the default release offered, goes on encoding, and is
/// replaced only when the operator asks while automatic updates are off.
#[tokio::test]
async fn an_ffmpeg_below_the_disc_level_is_held_until_it_is_updated() {
    for by_update in [true, false] {
        let bench = Bench::new().await;
        std::fs::create_dir_all(&bench.managed).expect("managed dir");
        let old = bench.binary("9.1-scryer.6");
        std::fs::write(&old, binary_of(&v("9.1-scryer.6"))).expect("old");
        bench
            .app
            .record_managed_install(&v("9.1-scryer.6"), target())
            .await
            .expect("recorded");
        bench.app.load_managed_ffmpeg().await.expect("loaded");
        Release::good(release::FFMPEG_DEFAULT_VERSION)
            .publish(&bench.server)
            .await;

        bench.app.managed_auto_update_pass().await;
        bench.settle().await;

        let held = bench.status().await;
        assert!(!held.auto_update);
        assert_eq!(
            held.held_reason,
            Some(refusal::LocalFfmpegReason::Outdated.into())
        );
        assert_eq!(held.installed_version.as_deref(), Some("9.1-scryer.6"));
        assert_eq!(
            held.update_version.as_deref(),
            Some(release::FFMPEG_DEFAULT_VERSION)
        );
        assert_eq!(
            bench.active().as_deref(),
            Some(old.as_path()),
            "it still encodes"
        );
        assert_eq!(
            bench
                .server
                .received_requests()
                .await
                .expect("recorded")
                .len(),
            0,
            "nothing is downloaded unasked"
        );

        let status = if by_update {
            bench
                .app
                .update_transcode_managed_ffmpeg(&bench.admin)
                .await
                .expect("update started");
            bench.settle().await;
            bench.status().await
        } else {
            bench.install().await
        };
        assert_eq!(status.last_failure, None);
        assert_eq!(status.held_reason, None);
        assert_eq!(
            status.installed_version.as_deref(),
            Some(release::FFMPEG_DEFAULT_VERSION)
        );
        assert!(!old.exists());
    }
}

#[tokio::test]
async fn an_install_verifies_the_release_and_keeps_only_its_binary() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    // Left by an install that was cut short: a staging file and a binary no
    // record names.
    std::fs::write(bench.managed.join(".scryer-0123abcde.partial"), b"partial").expect("partial");
    std::fs::write(bench.binary("9.0-scryer.1"), b"orphan").expect("orphan");
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
    assert!(status.enabled);
    assert!(status.available);
    assert_eq!(status.progress, None);
    let binary = bench.binary("9.1-scryer.7");
    assert_eq!(status.path.as_deref(), Some(binary.as_path()));
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.7"))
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
            "ffmpeg-9.1-scryer.7",
            "ffmpeg-9.1-scryer.7.bak",
            "ffmpeg-notaversion",
            "operator-notes.txt",
        ]
    );
    // The record survives a restart: a fresh read of the settings finds it.
    bench
        .app
        .managed_install()
        .with(|live| live.installed = None);
    bench.app.services.config.managed_ffmpeg.set_active(None);
    bench.app.load_managed_ffmpeg().await.expect("loaded");
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));

    let again = bench
        .app
        .install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("already installed");
    assert_eq!(
        again.validation_reason(),
        Some(refusal::LocalFfmpegReason::AlreadyInstalled.code())
    );
}

#[tokio::test]
async fn an_update_replaces_the_binary_and_keeps_the_neighbours() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;

    let early = bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("nothing newer known");
    assert_eq!(
        early.validation_reason(),
        Some(refusal::LocalFfmpegReason::NoUpdate.code())
    );

    Release::good("9.1-scryer.8").publish(&bench.server).await;
    answer_latest(&bench.server, "n9.1-scryer.8").await;
    let checked = bench
        .app
        .check_transcode_managed_ffmpeg_update(&bench.admin)
        .await
        .expect("checked");
    assert_eq!(checked.latest_version.as_deref(), Some("9.1-scryer.8"));
    assert_eq!(checked.update_version.as_deref(), Some("9.1-scryer.8"));
    assert!(checked.last_checked_at.is_some());

    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.8"));
    assert_eq!(status.update_version, None);
    let binary = bench.binary("9.1-scryer.8");
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.8"))
    );
    bench.neighbours_survive();
    assert_eq!(
        names(&bench.managed),
        vec![
            ".scryer-ABCDEF012.partial",
            ".scryer-xyz.partial",
            "ffmpeg-9.0-scryer.2",
            "ffmpeg-9.1-scryer.7.bak",
            "ffmpeg-9.1-scryer.8",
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
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let before = names(&bench.managed);
    let old = bench.binary("9.1-scryer.7");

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
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
    assert_eq!(status.progress, None);
    assert_eq!(bench.active().as_deref(), Some(old.as_path()));
    assert_eq!(
        std::fs::read(&old).expect("old binary"),
        binary_of(&v("9.1-scryer.7"))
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
        (
            &b"#!/bin/sh\nexit 1\n"[..],
            refusal::LocalFfmpegReason::ProbeFailed.code(),
        ),
        (
            &b"#!/bin/sh\necho 'ffmpeg version 6.1 Copyright (c) 2000-2023'\nexit 0\n"[..],
            refusal::LocalFfmpegReason::FfmpegTooOld.code(),
        ),
        (
            &b"#!/bin/sh\necho 'ffmpeg version n9.1-scryer.6-scryer Copyright (c) 2000-2026'\nexit 0\n"[..],
            refusal::LocalFfmpegReason::Outdated.code(),
        ),
        (
            &b"#!/bin/sh\necho 'ffmpeg version 9.1 Copyright (c) 2000-2026'\nexit 0\n"[..],
            refusal::LocalFfmpegReason::Outdated.code(),
        ),
    ] {
        let broken = Release::with_binary("9.1-scryer.8", binary);
        a_failed_update_leaves_the_old_binary(
            broken,
            refusal::LocalFfmpegReason::NewBinaryCheckFailed.code(),
        )
        .await;
        // The failure's facts, read on a bench of their own.
        let bench = Bench::new().await;
        Release::good(release::FFMPEG_DEFAULT_VERSION)
            .publish(&bench.server)
            .await;
        bench.install().await;
        let broken = Release::with_binary("9.1-scryer.8", binary);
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
        assert_eq!(
            failure.code.code(),
            refusal::LocalFfmpegReason::NewBinaryCheckFailed.code()
        );
        assert_eq!(failure.version.as_deref(), Some("9.1-scryer.8"));
        assert_eq!(failure.kept_version.as_deref(), Some("9.1-scryer.7"));
        assert_eq!(
            failure.check_reason.map(|reason| reason.code()),
            Some(reason)
        );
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
    Release::with_binary(release::FFMPEG_DEFAULT_VERSION, b"#!/bin/sh\nexit 1\n")
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("failure");
    assert_eq!(
        failure.code.code(),
        refusal::LocalFfmpegReason::NewBinaryCheckFailed.code()
    );
    assert_eq!(failure.kept_version, None);
    assert_eq!(
        failure.check_reason.map(|reason| reason.code()),
        Some(refusal::LocalFfmpegReason::ProbeFailed.code())
    );
    assert_eq!(status.installed_version, None);
    assert_eq!(bench.active(), None);
    bench.neighbours_survive();
    assert_eq!(names(&bench.managed), before);
}

#[tokio::test]
async fn an_archive_that_does_not_match_its_digest_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.artifact()["blake3"] = serde_json::json!("0".repeat(64));
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::ArchiveMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn an_archive_whose_sha256_differs_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.artifact()["sha256"] = serde_json::json!("f".repeat(64));
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::ArchiveMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn an_archive_shorter_than_its_manifest_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    let size = broken.archive.len() + 1;
    broken.artifact()["size"] = serde_json::json!(size);
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::ArchiveMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn a_binary_that_does_not_match_its_digest_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.artifact()["binary_blake3"] = serde_json::json!("0".repeat(64));
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::BinaryMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn an_archive_with_a_link_is_refused() {
    let version = v("9.1-scryer.8");
    let binary = binary_of(&version);
    let archive = tar_zst(&[
        Entry::File(b"bin/ffmpeg", &binary),
        Entry::Symlink(b"bin/ffprobe", b"/etc/passwd"),
    ]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::LocalFfmpegReason::ArchiveUnsafe.code())
        .await;
}

#[tokio::test]
async fn an_archive_that_climbs_out_is_refused() {
    let version = v("9.1-scryer.8");
    let binary = binary_of(&version);
    let archive = tar_zst(&[
        Entry::File(b"../ffmpeg-9.1-scryer.7", b"overwrite"),
        Entry::File(b"bin/ffmpeg", &binary),
    ]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::LocalFfmpegReason::ArchiveUnsafe.code())
        .await;
}

#[tokio::test]
async fn an_archive_with_an_absolute_path_is_refused() {
    let version = v("9.1-scryer.8");
    let binary = binary_of(&version);
    let archive = tar_zst(&[Entry::File(b"/bin/ffmpeg", &binary)]);
    let broken = Release::of(version, archive, &binary, "bin/ffmpeg");
    a_failed_update_leaves_the_old_binary(broken, refusal::LocalFfmpegReason::ArchiveUnsafe.code())
        .await;
}

#[tokio::test]
async fn a_manifest_for_another_release_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.manifest["version"] = serde_json::json!("9.1-scryer.9");
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::ReleaseManifestInvalid.code(),
    )
    .await;
}

#[tokio::test]
async fn a_manifest_of_another_schema_is_refused() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.manifest["schema"] = serde_json::json!("scryer.ffmpeg.release.v2");
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::ReleaseManifestInvalid.code(),
    )
    .await;
}

#[tokio::test]
async fn a_release_without_this_platform_is_refused_cleanly() {
    let mut broken = Release::good("9.1-scryer.8");
    broken.artifact()["target"] = serde_json::json!("plan9-mips");
    a_failed_update_leaves_the_old_binary(
        broken,
        refusal::LocalFfmpegReason::PlatformUnsupported.code(),
    )
    .await;
}

#[tokio::test]
async fn a_signature_by_anyone_else_is_refused() {
    let broken = Release::good("9.1-scryer.8");
    let bench_manifest = serde_json::to_vec(&broken.manifest).expect("manifest");
    // Signed at another tag: the signer the release must have does not match.
    let bundle = synthetic_bundle(&bench_manifest, "refs/tags/n9.1-scryer.7");
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let before = names(&bench.managed);
    answer_latest(&bench.server, "n9.1-scryer.8").await;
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
        Some(refusal::LocalFfmpegReason::ReleaseSignatureInvalid.code())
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
        Product::Ffmpeg.default_version().signer(),
    )
    .await
    .expect_err("another signer");
    assert_eq!(
        pipeline::signature_failure(&refusal::FFMPEG_INSTALL, refused).validation_reason(),
        Some(refusal::LocalFfmpegReason::ReleaseSignatureInvalid.code())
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
    let release = Release::good(release::FFMPEG_DEFAULT_VERSION);
    release
        .publish_signed(&bench.server, manifest, bundle)
        .await;
    let status = bench.install().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::ReleaseSignatureInvalid.code())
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
        Some(refusal::LocalFfmpegReason::ReleaseUnreachable.code())
    );
    let status = bench.status().await;
    assert_eq!(status.latest_version, None);
    assert_eq!(status.last_checked_at, None);
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::ReleaseUnreachable.code())
    );

    // An install whose release is missing fails the same way.
    let status = bench.install().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::ReleaseUnreachable.code())
    );
    assert_eq!(status.installed_version, None);
}

#[tokio::test]
async fn one_install_runs_at_a_time() {
    let bench = Bench::new().await;
    let flight = bench
        .app
        .take_install_flight(Product::Ffmpeg)
        .expect("flight");
    let refused = bench
        .app
        .install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("in progress");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::LocalFfmpegReason::InstallInProgress.code())
    );
    drop(flight);
    let refused = bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect_err("not installed");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::LocalFfmpegReason::NotInstalled.code())
    );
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
        bench.app.managed_auto_update_pass().await;
        Release::good(release::FFMPEG_DEFAULT_VERSION)
            .publish(&bench.server)
            .await;
        bench.install().await;
        bench.app.managed_auto_update_pass().await;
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
        bench.app.managed_auto_update_pass().await;
        // The answer is kept: a second pass makes no request.
        bench.app.managed_auto_update_pass().await;
    }
    let status = bench.status().await;
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
    assert_eq!(status.update_version, None);
}

#[tokio::test]
async fn auto_update_moves_to_a_newer_release() {
    let bench = Bench::new().await;
    bench.plant_neighbours();
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    bench
        .app
        .set_transcode_managed_ffmpeg_auto_update(&bench.admin, true)
        .await
        .expect("auto-update on");
    Release::good("9.1-scryer.8").publish(&bench.server).await;
    answer_latest(&bench.server, "n9.1-scryer.8").await;

    bench.app.managed_auto_update_pass().await;

    let status = bench.status().await;
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.8"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("9.1-scryer.8").as_path())
    );
    assert!(!bench.binary("9.1-scryer.7").exists());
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
            tag: "n9.1-scryer.8",
        })
        .expect(1)
        .mount(&gate)
        .await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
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
        async move { app.managed_auto_update_pass().await }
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
    let current = bench.binary("9.1-scryer.7");
    assert_eq!(bench.active().as_deref(), Some(current.as_path()));
    assert!(!bench.binary("9.1-scryer.2").exists());

    release_tx.send(()).expect("release the lookup");
    bounded(pass).await.expect("the pass ended");
    bench.settle().await;

    // The pass tried the announced release and failed, and its sweep kept
    // the binary the record names.
    let status = bench.status().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::ReleaseUnreachable.code())
    );
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
    assert!(!status.binary_missing);
    assert_eq!(bench.active().as_deref(), Some(current.as_path()));
    assert_eq!(
        std::fs::read(&current).expect("the active binary"),
        binary_of(&v("9.1-scryer.7"))
    );
}

#[tokio::test]
async fn a_missing_binary_is_reported_and_put_back() {
    let bench = Bench::new().await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    assert!(!bench.install().await.binary_missing);
    let binary = bench.binary("9.1-scryer.7");

    std::fs::remove_file(&binary).expect("binary gone");
    let status = bench.status().await;
    assert!(status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));

    // Install puts the recorded release back.
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert!(!status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
    assert_eq!(
        std::fs::read(&binary).expect("binary"),
        binary_of(&v("9.1-scryer.7"))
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
        binary_of(&v("9.1-scryer.7"))
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// Recording an installed ffmpeg fails.
    RecordWrite,
    /// Whether transcoding on this machine is on cannot be read.
    SwitchRead,
}

/// The app's settings, except for one fault.
struct FaultySettings(Arc<dyn crate::SettingsRepository>, Fault);

impl FaultySettings {
    fn read(&self, key_name: &str) -> AppResult<()> {
        if self.1 == Fault::SwitchRead && key_name == super::super::LOCAL_FFMPEG_ENABLED_KEY {
            return Err(AppError::Repository(
                "the settings store is unreadable".into(),
            ));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl crate::SettingsRepository for FaultySettings {
    async fn get_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        self.read(key_name)?;
        self.0.get_setting_json(scope, key_name, scope_id).await
    }

    async fn get_setting_json_explicit(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        self.read(key_name)?;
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
        if self.1 == Fault::RecordWrite
            && values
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
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let settings = bench.app.services.config.settings.clone();
    let app = bench.app.with_test_overrides(|builder| {
        builder.with_settings(Arc::new(FaultySettings(settings, Fault::RecordWrite)))
    });

    app.install_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("install started");
    bench.settle().await;

    let status = app
        .transcode_managed_ffmpeg_status(&bench.admin)
        .await
        .expect("status");
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::InstallWriteFailed.code())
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
                .set_body_json(serde_json::json!({ "tag_name": "n9.1-scryer.7" })),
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
    assert_eq!(second.latest_version.as_deref(), Some("9.1-scryer.7"));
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
        Some(refusal::LocalFfmpegReason::ReleaseUnreachable.code())
    );
    {
        let _up = answer_latest_once(&bench.server, "n9.1-scryer.7").await;
        bench
            .app
            .check_transcode_managed_ffmpeg_update(&bench.admin)
            .await
            .expect("checked");
    }
    assert_eq!(bench.failure_code().await, None);

    // A failed update stays while its release is still the one to take.
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let mut broken = Release::good("9.1-scryer.8");
    broken.artifact()["blake3"] = serde_json::json!("0".repeat(64));
    broken.publish(&bench.server).await;
    {
        let _four = answer_latest_once(&bench.server, "n9.1-scryer.8").await;
        bench
            .app
            .look_up_latest_managed(Product::Ffmpeg, Duration::ZERO)
            .await
            .expect("looked up");
    }
    bench
        .app
        .update_transcode_managed_ffmpeg(&bench.admin)
        .await
        .expect("update started");
    bench.settle().await;
    assert_eq!(
        bench.failure_code().await,
        Some(refusal::LocalFfmpegReason::ArchiveMismatch.code())
    );
    {
        let _four = answer_latest_once(&bench.server, "n9.1-scryer.8").await;
        bench
            .app
            .look_up_latest_managed(Product::Ffmpeg, Duration::ZERO)
            .await
            .expect("looked up");
    }
    assert_eq!(
        bench.failure_code().await,
        Some(refusal::LocalFfmpegReason::ArchiveMismatch.code())
    );

    // A newer release replaces it as the one to take, which settles it.
    {
        let _five = answer_latest_once(&bench.server, "n9.1-scryer.9").await;
        bench
            .app
            .look_up_latest_managed(Product::Ffmpeg, Duration::ZERO)
            .await
            .expect("looked up");
    }
    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.update_version.as_deref(), Some("9.1-scryer.9"));
}

#[tokio::test]
async fn an_older_glibc_is_refused_before_the_archive_is_downloaded() {
    let bench = Bench::new().await;
    bench.app.managed_install().set_host_glibc(Some("2.17"));
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("refused");
    assert_eq!(
        failure.code.code(),
        refusal::LocalFfmpegReason::GlibcTooOld.code()
    );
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
    assert_eq!(status.installed_version.as_deref(), Some("9.1-scryer.7"));
}

/// The manifest and Sigstore bundle published with release
/// `9.1-scryer.6`, as downloaded.
const PUBLISHED_MANIFEST: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.6.json"
));
const PUBLISHED_BUNDLE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.6.sigstore.json"
));

/// A published release passes the shared verifier as that release's signer, against the trust root the build embeds; a changed
/// manifest, another tag, another workflow or another repository is refused.
#[tokio::test]
async fn a_published_release_passes_the_real_signature_check() {
    use crate::plugins::catalog::verify_signed_blob;

    let signer = v("9.1-scryer.6").signer();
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
    let other_tag = v("9.1-scryer.7").signer();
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
            refused
                .validation_reason()
                .and_then(crate::PluginReason::parse),
            Some(crate::PluginReason::ArtifactUntrusted),
            "{case}: {refused}"
        );
        assert_eq!(
            pipeline::signature_failure(&refusal::FFMPEG_INSTALL, refused).validation_reason(),
            Some(refusal::LocalFfmpegReason::ReleaseSignatureInvalid.code()),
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
    let version = Product::Ffmpeg.default_version();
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
    pipeline::ensure_dir(&refusal::FFMPEG_INSTALL, &managed)
        .await
        .expect("managed dir");
    let source = ReleaseSource::at(&server.uri());
    let progress = |_: InstallProgress| {};
    let binary = bounded(pipeline::install_release(pipeline::InstallRequest {
        dir: &managed,
        source: &source,
        version: &version,
        target,
        os: TargetOs::HOST,
        verify: pipeline::verify_manifest_signature,
        host_glibc: pipeline::GlibcVersion::parse("2.28"),
        progress: &progress,
        stop: &CancellationToken::new(),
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

// The managed worker: the same pipeline, with the worker's release shape
// (a `.tar.gz` holding the worker and its optical helper in one folder).

fn w(text: &str) -> ReleaseVersion {
    Product::Worker.parse(text).expect("worker version")
}

fn worker_target() -> &'static str {
    Product::Worker
        .this_target()
        .expect("the tests run on a platform the worker builds for")
}

/// Stands in for the signature check of the worker's release workflow.
fn synthetic_worker_verifier(
    manifest: Vec<u8>,
    bundle: Vec<u8>,
    signer: RequiredSigner,
) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send>> {
    let ok = signer.github_repository == "scryer-media/scryer-transcode"
        && signer.github_workflow.as_deref() == Some(".github/workflows/release.yml")
        && signer
            .github_ref
            .as_deref()
            .is_some_and(|tag_ref| bundle == synthetic_bundle(&manifest, tag_ref));
    Box::pin(async move {
        if ok {
            Ok(())
        } else {
            Err(AppError::validation_refused(
                fixture_reasons::FixtureReason::SignatureRefused,
                "the synthetic signature does not match",
            ))
        }
    })
}

/// A `.tar.gz` of `entries`, with names written as given, unchecked.
fn tar_gz(entries: &[Entry<'_>]) -> Vec<u8> {
    use std::io::Write;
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
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(&tar).expect("gzip");
    encoder.finish().expect("gzip")
}

/// A synthetic worker that passes the new binary's check: it prints its
/// banner for `--version`.
fn worker_of(version: &ReleaseVersion) -> Vec<u8> {
    format!(
        "#!/bin/sh\ncase \" $* \" in *' --version '*) \
         echo 'scryer-transcode-worker {version} (link protocol 1)' ;; esac\nexit 0\n"
    )
    .into_bytes()
}

fn helper_of(helper: release::Helper, version: &ReleaseVersion) -> Vec<u8> {
    let name = helper.file_name();
    format!("#!/bin/sh\n# synthetic {name} {version}\nexit 0\n").into_bytes()
}

/// A synthetic key file: no real key.
fn key_file_of(file: release::KeyFile, version: &ReleaseVersion) -> Vec<u8> {
    format!("; synthetic {} {version}\n", file.file_name()).into_bytes()
}

/// The helpers a worker installed on this machine has beside it.
fn host_helpers() -> &'static [release::Helper] {
    Product::Worker.helpers(TargetOs::HOST)
}

/// All a worker release's folder holds on `os`, sorted.
fn worker_files(os: TargetOs) -> Vec<String> {
    let mut files: Vec<String> = managed_file_names(Product::Worker, os)
        .into_iter()
        .map(str::to_string)
        .collect();
    files.sort();
    files
}

/// The release manifest's field for `helper`, and the start of the names of
/// its size's and hash's.
fn helper_field(helper: release::Helper) -> &'static str {
    match helper {
        release::Helper::FreeMkv => "helper",
        release::Helper::MakeMkv => "makemkv_helper",
    }
}

/// A worker release as the mock serves it, in the shape the worker's
/// release workflow publishes.
struct WorkerRelease {
    version: ReleaseVersion,
    target: &'static str,
    archive: Vec<u8>,
    manifest: serde_json::Value,
}

impl WorkerRelease {
    fn good(version: &str) -> Self {
        let version = w(version);
        let worker = worker_of(&version);
        Self::with_worker(version.as_str(), &worker)
    }

    fn with_worker(version: &str, worker: &[u8]) -> Self {
        Self::for_target(version, worker, worker_target(), host_helpers())
    }

    /// A release for `target` whose archive and manifest both have `helpers`,
    /// and whose archive has the key files.
    fn for_target(
        version: &str,
        worker: &[u8],
        target: &'static str,
        helpers: &[release::Helper],
    ) -> Self {
        Self::with_key_files(
            version,
            worker,
            target,
            helpers,
            &[release::KeyFile::Keys, release::KeyFile::Source],
        )
    }

    /// [`Self::for_target`] whose archive has `key_files`.
    fn with_key_files(
        version: &str,
        worker: &[u8],
        target: &'static str,
        helpers: &[release::Helper],
        key_files: &[release::KeyFile],
    ) -> Self {
        let version = w(version);
        let top = format!("scryer-transcode-worker-{version}-{target}");
        let binary_path = format!("{top}/{WORKER_BINARY}");
        let helpers: Vec<_> = helpers
            .iter()
            .map(|&helper| {
                let path = format!("{top}/{}", helper.file_name());
                (helper, path, helper_of(helper, &version))
            })
            .collect();
        let key_files: Vec<_> = key_files
            .iter()
            .map(|&file| {
                let path = format!("{top}/{}", file.file_name());
                (path, key_file_of(file, &version))
            })
            .collect();
        // The name in another folder of the archive is no key file.
        let elsewhere = format!("{top}/ffmpeg/{}", release::KeyFile::Keys.file_name());
        let dir = format!("{top}/");
        let licence = format!("{top}/LICENSE");
        let notices = format!("{top}/THIRD-PARTY-NOTICES.txt");
        let mut entries = vec![
            Entry::Dir(dir.as_bytes()),
            Entry::File(binary_path.as_bytes(), worker),
        ];
        entries.extend(
            helpers
                .iter()
                .map(|(_, path, bytes)| Entry::File(path.as_bytes(), bytes)),
        );
        entries.push(Entry::File(elsewhere.as_bytes(), b"another file"));
        entries.extend(
            key_files
                .iter()
                .map(|(path, bytes)| Entry::File(path.as_bytes(), bytes)),
        );
        entries.extend([
            Entry::File(licence.as_bytes(), b"synthetic licence"),
            Entry::File(notices.as_bytes(), b"synthetic notices"),
        ]);
        let archive = tar_gz(&entries);
        let mut artifact = serde_json::json!({
            "target": target,
            "archive": version.archive_name(target),
            "size": archive.len(),
            "blake3": blake3::hash(&archive).to_hex().to_string(),
            "sha256": sha256_hex(&archive),
            "binary": binary_path,
            "binary_size": worker.len(),
            "binary_blake3": blake3::hash(worker).to_hex().to_string(),
            "notices": notices,
        });
        for (helper, path, bytes) in &helpers {
            let field = helper_field(*helper);
            artifact[field] = serde_json::json!(path);
            artifact[format!("{field}_size")] = serde_json::json!(bytes.len());
            artifact[format!("{field}_blake3")] =
                serde_json::json!(blake3::hash(bytes).to_hex().to_string());
        }
        let manifest = serde_json::json!({
            "schema": "scryer.transcode.worker.release.v1",
            "version": version.as_str(),
            "tag": version.tag(),
            "commit": "0123456789abcdef0123456789abcdef01234567",
            "artifacts": [artifact],
        });
        Self {
            version,
            target,
            archive,
            manifest,
        }
    }

    /// The manifest lists no `helper`.
    fn unlist(&mut self, helper: release::Helper) {
        let field = helper_field(helper);
        let artifact = self.artifact().as_object_mut().expect("artifact");
        for key in [
            field.to_string(),
            format!("{field}_size"),
            format!("{field}_blake3"),
        ] {
            artifact.remove(&key).expect("a listed helper");
        }
    }

    fn artifact(&mut self) -> &mut serde_json::Value {
        &mut self.manifest["artifacts"][0]
    }

    async fn publish(&self, server: &MockServer) {
        let manifest = serde_json::to_vec(&self.manifest).expect("manifest");
        let bundle = synthetic_bundle(&manifest, &format!("refs/tags/{}", self.version.tag()));
        self.publish_signed(server, manifest, bundle).await;
    }

    async fn publish_signed(&self, server: &MockServer, manifest: Vec<u8>, bundle: Vec<u8>) {
        let tag = self.version.tag();
        for (asset, body) in [
            ("scryer-transcode-worker.json".to_string(), manifest),
            (
                "scryer-transcode-worker.json.sigstore.json".to_string(),
                bundle,
            ),
            (self.version.archive_name(self.target), self.archive.clone()),
        ] {
            Mock::given(method("GET"))
                .and(path(format!("/download/{tag}/{asset}")))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
                .mount(server)
                .await;
        }
    }
}

struct WorkerBench {
    app: AppUseCase,
    admin: User,
    _dir: tempfile::TempDir,
    managed: PathBuf,
    server: MockServer,
}

impl WorkerBench {
    async fn new() -> Self {
        let dir = tempfile::tempdir().expect("dir");
        let config = dir.path().join("config");
        let (mut app, admin, _) = crate::lib_tests::bootstrap_application_upgrade(config.clone());
        let server = MockServer::start().await;
        // The worker's newest release is the shared worker release lookup's.
        app.services.config.transcode_worker_releases =
            Arc::new(crate::transcoding::workers::WorkerReleaseLookup::new(
                format!("{}/latest", server.uri()),
            ));
        let state = app.managed_state(Product::Worker);
        state.set_source(ReleaseSource::at(&server.uri()));
        state.set_verifier(synthetic_worker_verifier);
        let ffmpeg = app.managed_install();
        ffmpeg.set_source(
            ReleaseSource::at(&server.uri())
                .with_latest_url(format!("{}/latest-ffmpeg", server.uri())),
        );
        ffmpeg.set_verifier(synthetic_verifier);
        transcoding_here_without_auto_update(&app).await;
        Self {
            app,
            admin,
            _dir: dir,
            managed: config.join("managed-transcode-worker"),
            server,
        }
    }

    async fn settle(&self) {
        drop(
            bounded(
                self.app
                    .managed_state(Product::Worker)
                    .flight
                    .clone()
                    .lock_owned(),
            )
            .await,
        );
    }

    async fn install(&self) -> ManagedInstallStatus {
        self.app
            .install_managed_for(&self.admin, Product::Worker)
            .await
            .expect("install started");
        self.settle().await;
        self.status().await
    }

    async fn update(&self) -> ManagedInstallStatus {
        self.app
            .check_managed_update_for(&self.admin, Product::Worker)
            .await
            .expect("checked");
        self.app
            .update_managed_for(&self.admin, Product::Worker)
            .await
            .expect("update started");
        self.settle().await;
        self.status().await
    }

    async fn status(&self) -> ManagedInstallStatus {
        self.app
            .managed_status(Product::Worker)
            .await
            .expect("status")
    }

    fn active(&self) -> Option<PathBuf> {
        self.app.services.config.managed_worker.active()
    }

    fn folder(&self, version: &str) -> PathBuf {
        install_folder(&self.managed, &w(version))
    }

    fn binary(&self, version: &str) -> PathBuf {
        binary_path(&self.managed, &w(version))
    }

    /// Files Scryer never made, look-alikes of what it makes, an operator's
    /// file inside a superseded release's folder, and a linked folder with a
    /// release's name.
    fn plant_neighbours(&self) {
        std::fs::create_dir_all(&self.managed).expect("managed dir");
        std::fs::write(self.managed.join("operator-notes.txt"), b"keep").expect("notes");
        std::fs::write(self.managed.join("scryer-transcode-worker"), b"keep").expect("bare");
        let lookalike = self.managed.join("scryer-transcode-worker-0.2.7.bak");
        std::fs::create_dir_all(&lookalike).expect("lookalike");
        std::fs::write(lookalike.join(WORKER_BINARY), b"keep").expect("lookalike binary");
        let keys = release::KeyFile::Keys.file_name();
        std::fs::write(lookalike.join(keys), b"keep").expect("lookalike key file");
        std::fs::write(self.managed.join(keys), b"keep").expect("bare key file");
        let stale = self.folder("0.2.1");
        std::fs::create_dir_all(&stale).expect("stale");
        std::fs::write(stale.join(WORKER_BINARY), b"old").expect("stale binary");
        for helper in host_helpers() {
            std::fs::write(stale.join(helper.file_name()), b"old").expect("stale helper");
        }
        for file in Product::Worker.key_files() {
            std::fs::write(stale.join(file.file_name()), b"old").expect("stale key file");
        }
        std::fs::write(stale.join("operator-file"), b"keep").expect("operator file");
        #[cfg(unix)]
        {
            let outside = self._dir.path().join("outside");
            std::fs::create_dir_all(&outside).expect("outside");
            std::fs::write(outside.join(WORKER_BINARY), b"keep").expect("outside binary");
            std::os::unix::fs::symlink(&outside, self.folder("0.2.2")).expect("linked folder");
        }
    }

    fn neighbours_survive(&self) {
        for path in [
            self.managed.join("operator-notes.txt"),
            self.managed.join("scryer-transcode-worker"),
            self.managed.join(release::KeyFile::Keys.file_name()),
            self.managed
                .join("scryer-transcode-worker-0.2.7.bak")
                .join(release::KeyFile::Keys.file_name()),
            self.managed
                .join("scryer-transcode-worker-0.2.7.bak")
                .join(WORKER_BINARY),
            self.folder("0.2.1").join("operator-file"),
        ] {
            assert_eq!(
                std::fs::read(&path).expect("neighbour"),
                b"keep",
                "{path:?}"
            );
        }
        // Scryer's own files of the superseded release are gone; the folder
        // stays for the operator's file in it.
        assert_eq!(names(&self.folder("0.2.1")), vec!["operator-file"]);
        #[cfg(unix)]
        assert_eq!(
            std::fs::read(self._dir.path().join("outside").join(WORKER_BINARY))
                .expect("outside binary"),
            b"keep"
        );
    }

    async fn failure_code(&self) -> Option<&'static str> {
        self.status()
            .await
            .last_failure
            .map(|failure| failure.code.code())
    }
}

#[test]
fn worker_names_are_exact() {
    let version = w("0.2.7");
    let folder = format!("scryer-transcode-worker-{version}");
    assert_eq!(
        folder_version(Product::Worker, &folder),
        Some(version.clone())
    );
    for other in [
        "scryer-transcode-worker",
        "scryer-transcode-worker-",
        "scryer-transcode-worker-0.2",
        "scryer-transcode-worker-0.2.7.bak",
        "scryer-transcode-worker-0.2.05",
        "scryer-transcode-worker-v0.2.7",
        "xscryer-transcode-worker-0.2.7",
    ] {
        assert_eq!(folder_version(Product::Worker, other), None, "{other}");
    }
    assert!(!is_leftover(Product::Worker, &folder, None));
    assert!(!is_leftover(
        Product::Worker,
        "scryer-transcode-worker",
        None
    ));
    assert!(is_leftover(
        Product::Worker,
        ".scryer-0123abcde.partial",
        Some(&version)
    ));
    let (freemkv, makemkv) = (
        release::Helper::FreeMkv.file_name(),
        release::Helper::MakeMkv.file_name(),
    );
    let (keys, source) = ("findvuk-keydb.cfg", "findvuk-keydb.txt");
    for (os, names) in [
        (
            TargetOs::Linux,
            vec![WORKER_BINARY, freemkv, makemkv, keys, source],
        ),
        (TargetOs::MacOs, vec![WORKER_BINARY, freemkv, keys, source]),
        (
            TargetOs::Windows,
            vec![WORKER_BINARY, freemkv, keys, source],
        ),
    ] {
        assert_eq!(managed_file_names(Product::Worker, os), names, "{os:?}");
    }
}

#[tokio::test]
async fn a_worker_install_places_the_worker_and_its_helpers_in_one_folder() {
    let bench = WorkerBench::new().await;
    bench.plant_neighbours();
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(status.default_version, "0.2.7");
    assert!(!status.binary_missing);
    let binary = bench.binary("0.2.7");
    assert_eq!(binary, bench.folder("0.2.7").join(WORKER_BINARY));
    assert_eq!(status.path.as_deref(), Some(binary.as_path()));
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));
    assert_eq!(
        std::fs::read(&binary).expect("worker"),
        worker_of(&w("0.2.7"))
    );
    for &helper in host_helpers() {
        let installed = bench.folder("0.2.7").join(helper.file_name());
        assert_eq!(
            std::fs::read(&installed).expect("helper"),
            helper_of(helper, &w("0.2.7"))
        );
        #[cfg(unix)]
        assert_eq!(mode(&installed), 0o700);
    }
    for file in [release::KeyFile::Keys, release::KeyFile::Source] {
        let installed = bench.folder("0.2.7").join(file.file_name());
        assert_eq!(
            std::fs::read(&installed).expect("key file"),
            key_file_of(file, &w("0.2.7"))
        );
        #[cfg(unix)]
        assert_eq!(mode(&installed), 0o600);
    }
    // Only what the worker runs or reads is kept: not the licence or notices.
    assert_eq!(names(&bench.folder("0.2.7")), worker_files(TargetOs::HOST));
    #[cfg(unix)]
    assert_eq!(mode(&binary), 0o700);
    bench.neighbours_survive();

    // The record survives a restart.
    bench
        .app
        .managed_state(Product::Worker)
        .with(|live| live.installed = None);
    bench.app.services.config.managed_worker.set_active(None);
    bench.app.load_managed_worker().await.expect("loaded");
    assert_eq!(bench.active().as_deref(), Some(binary.as_path()));

    let again = bench
        .app
        .install_managed_for(&bench.admin, Product::Worker)
        .await
        .expect_err("already installed");
    assert_eq!(
        again.validation_reason(),
        Some(refusal::worker::ManagedWorkerReason::AlreadyInstalled.code())
    );
    // The ffmpeg's install is a separate thing.
    assert_eq!(
        bench
            .app
            .managed_install()
            .with(|live| live.installed.clone()),
        None
    );
}

/// Install the default release, then fail an update to `broken`: the
/// installed worker stays recorded, active and in place, and nothing of the
/// failed update stays.
async fn a_failed_worker_update_leaves_the_old_worker(broken: WorkerRelease, code: &'static str) {
    let bench = WorkerBench::new().await;
    bench.plant_neighbours();
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let before = names(&bench.managed);
    let old = bench.binary("0.2.7");

    answer_latest(&bench.server, &broken.version.tag()).await;
    broken.publish(&bench.server).await;
    let status = bench.update().await;

    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(code)
    );
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(status.progress, None);
    assert_eq!(bench.active().as_deref(), Some(old.as_path()));
    assert_eq!(
        std::fs::read(&old).expect("old worker"),
        worker_of(&w("0.2.7"))
    );
    bench.neighbours_survive();
    assert_eq!(names(&bench.managed), before);
}

#[tokio::test]
async fn a_worker_archive_with_a_bad_hash_is_refused() {
    let mut broken = WorkerRelease::good("0.2.8");
    broken.artifact()["sha256"] = serde_json::json!("0".repeat(64));
    a_failed_worker_update_leaves_the_old_worker(
        broken,
        refusal::worker::ManagedWorkerReason::ArchiveMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn a_worker_helper_with_a_bad_hash_is_refused() {
    let mut broken = WorkerRelease::good("0.2.8");
    broken.artifact()["helper_blake3"] = serde_json::json!("0".repeat(64));
    a_failed_worker_update_leaves_the_old_worker(
        broken,
        refusal::worker::ManagedWorkerReason::BinaryMismatch.code(),
    )
    .await;
}

#[tokio::test]
async fn a_worker_release_without_its_helper_is_refused() {
    let mut broken = WorkerRelease::good("0.2.8");
    broken.unlist(release::Helper::FreeMkv);
    a_failed_worker_update_leaves_the_old_worker(
        broken,
        refusal::worker::ManagedWorkerReason::ReleaseManifestInvalid.code(),
    )
    .await;
}

const LINUX_TARGET: &str = "x86_64-unknown-linux-musl";

/// Install `release`, made for Linux, from a server of its own into `dir`.
async fn install_on_linux(dir: &Path, release: &WorkerRelease) -> AppResult<PathBuf> {
    let server = MockServer::start().await;
    release.publish(&server).await;
    bounded(pipeline::install_release(pipeline::InstallRequest {
        dir,
        source: &ReleaseSource::at(&server.uri()),
        version: &release.version,
        target: LINUX_TARGET,
        os: TargetOs::Linux,
        verify: synthetic_worker_verifier,
        host_glibc: None,
        stop: &CancellationToken::new(),
        progress: &|_| {},
    }))
    .await
}

fn linux_release(version: &str, helpers: &[release::Helper]) -> WorkerRelease {
    WorkerRelease::for_target(version, &worker_of(&w(version)), LINUX_TARGET, helpers)
}

/// A release whose archive has no key files, or only one, installs what it
/// has, and one that names a key file twice is refused.
#[tokio::test]
async fn a_worker_release_installs_with_the_key_files_it_has() {
    use release::KeyFile::{Keys, Source};
    let helpers = Product::Worker.helpers(TargetOs::Linux);
    let programs = [
        "scryer-optical-freemkv",
        "scryer-optical-makemkv",
        WORKER_BINARY,
    ];
    for key_files in [&[][..], &[Keys]] {
        let release = WorkerRelease::with_key_files(
            "0.2.7",
            &worker_of(&w("0.2.7")),
            LINUX_TARGET,
            helpers,
            key_files,
        );
        let dir = tempfile::tempdir().expect("dir");
        let binary = install_on_linux(dir.path(), &release)
            .await
            .expect("installed");
        let folder = install_folder(dir.path(), &w("0.2.7"));
        assert_eq!(binary, folder.join(WORKER_BINARY));
        let mut expected: Vec<&str> = key_files.iter().map(|file| file.file_name()).collect();
        expected.extend(programs);
        assert_eq!(names(&folder), expected);
    }
    let twice = WorkerRelease::with_key_files(
        "0.2.7",
        &worker_of(&w("0.2.7")),
        LINUX_TARGET,
        helpers,
        &[Keys, Source, Keys],
    );
    let dir = tempfile::tempdir().expect("dir");
    let refused = install_on_linux(dir.path(), &twice)
        .await
        .expect_err("refused");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::worker::ManagedWorkerReason::ArchiveUnsafe.code())
    );
    assert!(names(&install_folder(dir.path(), &w("0.2.7"))).is_empty());
}

/// On Linux the MakeMKV helper is checked, placed and given its mode as the
/// FreeMKV one is.
#[tokio::test]
async fn a_linux_worker_install_places_the_makemkv_helper_beside_the_worker() {
    let dir = tempfile::tempdir().expect("dir");
    let helpers = Product::Worker.helpers(TargetOs::Linux);
    let binary = install_on_linux(dir.path(), &linux_release("0.2.7", helpers))
        .await
        .expect("installed");
    let folder = install_folder(dir.path(), &w("0.2.7"));
    assert_eq!(binary, folder.join(WORKER_BINARY));
    assert_eq!(names(&folder), worker_files(TargetOs::Linux));
    for &helper in helpers {
        let installed = folder.join(helper.file_name());
        assert_eq!(
            std::fs::read(&installed).expect("helper"),
            helper_of(helper, &w("0.2.7"))
        );
        #[cfg(unix)]
        assert_eq!(mode(&installed), 0o700);
    }
}

/// A Linux release without the MakeMKV helper, in its manifest or in its
/// archive, or with other bytes for it, is refused with its reason and
/// installs nothing. The same archive is whole on macOS and Windows.
#[tokio::test]
async fn a_linux_worker_release_without_a_good_makemkv_helper_is_refused() {
    use refusal::worker::ManagedWorkerReason;
    let both = Product::Worker.helpers(TargetOs::Linux);
    let mut unlisted = linux_release("0.2.7", both);
    unlisted.unlist(release::Helper::MakeMkv);
    // The manifest lists it, and the archive does not hold it.
    let mut absent = linux_release("0.2.7", &[release::Helper::FreeMkv]);
    let listed = linux_release("0.2.7", both);
    for key in [
        "makemkv_helper",
        "makemkv_helper_size",
        "makemkv_helper_blake3",
    ] {
        absent.artifact()[key] = listed.manifest["artifacts"][0][key].clone();
    }
    let mut changed = linux_release("0.2.7", both);
    changed.artifact()["makemkv_helper_blake3"] = serde_json::json!("0".repeat(64));
    let mut renamed = linux_release("0.2.7", both);
    renamed.artifact()["makemkv_helper"] = renamed.artifact()["helper"].clone();
    for (release, reason) in [
        (unlisted, ManagedWorkerReason::ReleaseManifestInvalid),
        (absent, ManagedWorkerReason::ArchiveUnsafe),
        (changed, ManagedWorkerReason::BinaryMismatch),
        (renamed, ManagedWorkerReason::ReleaseManifestInvalid),
    ] {
        let dir = tempfile::tempdir().expect("dir");
        let refused = install_on_linux(dir.path(), &release)
            .await
            .expect_err("refused");
        assert_eq!(refused.validation_reason(), Some(reason.code()));
        let folder = install_folder(dir.path(), &release.version);
        assert!(!folder.exists() || names(&folder).is_empty(), "{reason:?}");
    }
}

/// A superseded release's MakeMKV helper goes with its worker on Linux.
/// The operator's files stay, one under that name outside a release's folder
/// among them, and elsewhere, where Scryer never installs it, so does the
/// name itself.
#[tokio::test]
async fn a_superseded_linux_worker_goes_with_its_makemkv_helper_and_nothing_else() {
    let makemkv = release::Helper::MakeMkv.file_name();
    for (os, goes) in [(TargetOs::Linux, true), (TargetOs::MacOs, false)] {
        let dir = tempfile::tempdir().expect("dir");
        let (stale, shared, kept) = (
            install_folder(dir.path(), &w("0.2.3")),
            install_folder(dir.path(), &w("0.2.4")),
            install_folder(dir.path(), &w("0.2.7")),
        );
        let lookalike = dir.path().join("scryer-transcode-worker-0.2.4.bak");
        for folder in [&stale, &shared, &kept, &lookalike] {
            std::fs::create_dir_all(folder).expect("folder");
            for name in managed_file_names(Product::Worker, TargetOs::Linux) {
                std::fs::write(folder.join(name), b"keep").expect("file");
            }
        }
        std::fs::write(dir.path().join(makemkv), b"keep").expect("bare");
        for name in ["operator-file", "scryer-optical-makemkv.conf"] {
            std::fs::write(shared.join(name), b"keep").expect("operator file");
        }

        pipeline::sweep_release_files(
            Product::Worker,
            &managed_file_names(Product::Worker, os),
            dir.path(),
            Some(&w("0.2.7")),
        )
        .await;

        assert_eq!(stale.exists(), !goes, "{os:?}");
        let mut left = vec!["operator-file", "scryer-optical-makemkv.conf"];
        if !goes {
            left.insert(1, makemkv);
        }
        assert_eq!(names(&shared), left, "{os:?}");
        for folder in [&kept, &lookalike] {
            assert_eq!(names(folder), worker_files(TargetOs::Linux), "{os:?}");
        }
        assert_eq!(
            std::fs::read(dir.path().join(makemkv)).expect("bare"),
            b"keep"
        );
    }
}

#[tokio::test]
async fn a_worker_archive_under_another_name_is_refused() {
    let mut broken = WorkerRelease::good("0.2.8");
    broken.artifact()["archive"] = serde_json::json!(format!(
        "scryer-transcode-worker-0.2.8-{}.zip",
        worker_target()
    ));
    a_failed_worker_update_leaves_the_old_worker(
        broken,
        refusal::worker::ManagedWorkerReason::ReleaseManifestInvalid.code(),
    )
    .await;
}

#[tokio::test]
async fn a_worker_release_with_a_bad_signature_is_refused() {
    let broken = WorkerRelease::good("0.2.8");
    let bench = WorkerBench::new().await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    answer_latest(&bench.server, &broken.version.tag()).await;
    let manifest = serde_json::to_vec(&broken.manifest).expect("manifest");
    // Signed for another tag than the release's.
    let bundle = synthetic_bundle(&manifest, "refs/tags/v0.2.7");
    broken.publish_signed(&bench.server, manifest, bundle).await;

    let status = bench.update().await;

    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::worker::ManagedWorkerReason::ReleaseSignatureInvalid.code())
    );
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
    assert_eq!(names(&bench.managed), vec!["scryer-transcode-worker-0.2.7"]);
}

/// A new worker whose banner names another release is never made active.
#[cfg(unix)]
#[tokio::test]
async fn a_worker_update_that_reports_another_version_keeps_the_old_one() {
    let wrong = worker_of(&w("0.2.3"));
    let broken = WorkerRelease::with_worker("0.2.8", &wrong);
    let bench = WorkerBench::new().await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    answer_latest(&bench.server, &broken.version.tag()).await;
    broken.publish(&bench.server).await;

    let status = bench.update().await;

    let failure = status.last_failure.expect("failed");
    assert_eq!(
        failure.code.code(),
        refusal::worker::ManagedWorkerReason::NewBinaryCheckFailed.code()
    );
    assert_eq!(
        failure.check_reason.map(|reason| reason.code()),
        Some(refusal::worker::ManagedWorkerReason::NewBinaryWrongVersion.code())
    );
    assert_eq!(failure.kept_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
    assert_eq!(names(&bench.managed), vec!["scryer-transcode-worker-0.2.7"]);
}

#[tokio::test]
async fn a_worker_update_switches_to_the_new_folder_and_removes_the_old_one() {
    let bench = WorkerBench::new().await;
    bench.plant_neighbours();
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    answer_latest(&bench.server, "v0.2.8").await;
    WorkerRelease::good("0.2.8").publish(&bench.server).await;

    let status = bench.update().await;

    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.8"));
    assert_eq!(status.update_version, None);
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.8").as_path())
    );
    assert!(
        !bench.folder("0.2.7").exists(),
        "the replaced release's folder"
    );
    bench.neighbours_survive();
}

/// Turning "Transcode on this machine" on installs the worker it needs; an
/// instance that already has an older worker installed takes the release
/// Scryer is built against at the next pass, as one upgraded from a release
/// without the managed worker does at start.
#[tokio::test]
async fn transcoding_on_this_machine_installs_and_upgrades_the_worker() {
    let bench = WorkerBench::new().await;
    WorkerRelease::good("0.2.3").publish(&bench.server).await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    // Off: a pass installs nothing.
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    assert!(!bench.app.ensure_managed(Product::Worker).await);
    assert_eq!(bench.status().await.installed_version, None);

    // An older release in place, as left by an earlier build of Scryer.
    let older = w("0.2.3");
    {
        let _flight = bench
            .app
            .take_install_flight(Product::Worker)
            .expect("flight");
        bench
            .app
            .install_managed_release(&older, worker_target())
            .await
            .expect("older installed");
    }
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.3").as_path())
    );

    bench
        .app
        .set_transcode_local_ffmpeg_enabled(&bench.admin, true)
        .await
        .expect("enabled");
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
    assert!(!bench.folder("0.2.3").exists());

    // In place: the next pass does nothing.
    assert!(!bench.app.ensure_managed(Product::Worker).await);

    // The binary gone: the next pass puts it back.
    std::fs::remove_dir_all(bench.folder("0.2.7")).expect("removed");
    assert!(bench.status().await.binary_missing);
    assert!(bench.app.ensure_managed(Product::Worker).await);
    bench.settle().await;
    let status = bench.status().await;
    assert!(!status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
}

/// Offline, the install fails with a code the status shows, nothing is
/// recorded, and local jobs keep waiting for a worker.
#[tokio::test]
async fn an_unreachable_worker_release_leaves_a_clear_failure() {
    let bench = WorkerBench::new().await;
    bench
        .app
        .set_transcode_local_ffmpeg_enabled(&bench.admin, true)
        .await
        .expect("enabled");
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(
        status.last_failure.map(|failure| failure.code.code()),
        Some(refusal::worker::ManagedWorkerReason::ReleaseUnreachable.code())
    );
    assert_eq!(status.installed_version, None);
    assert_eq!(bench.active(), None);
    assert_eq!(bench.app.local_worker_wanted().await.expect("wanted"), None);
    assert_eq!(
        bench.failure_code().await,
        Some(refusal::worker::ManagedWorkerReason::ReleaseUnreachable.code())
    );
}

impl WorkerBench {
    /// Put `version` in place as an earlier build of Scryer left it, then
    /// start again: the record is read from the settings anew and the
    /// installed worker loaded as at startup.
    async fn installed_by_an_earlier_build(&self, version: &str) {
        WorkerRelease::good(version).publish(&self.server).await;
        {
            let _flight = self
                .app
                .take_install_flight(Product::Worker)
                .expect("flight");
            self.app
                .install_managed_release(&w(version), worker_target())
                .await
                .expect("installed");
        }
        self.restart().await;
    }

    async fn restart(&self) {
        self.app
            .managed_state(Product::Worker)
            .with(|live| *live = Live::default());
        self.app.services.config.managed_worker.set_active(None);
        self.app.load_managed_worker().await.expect("loaded");
    }

    async fn transcode_here(&self) {
        store_switch(&self.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, true).await;
    }
}

/// A worker older than the release Scryer is built against is never made
/// active: at startup the pinned release is installed, and only that one is
/// started.
#[tokio::test]
async fn an_older_installed_worker_is_replaced_by_the_pinned_release_before_it_starts() {
    let bench = WorkerBench::new().await;
    bench.installed_by_an_earlier_build("0.2.3").await;
    bench.transcode_here().await;

    assert_eq!(bench.active(), None, "the older worker is not started");
    let held = bench.status().await;
    assert_eq!(held.installed_version.as_deref(), Some("0.2.3"));
    assert_eq!(
        held.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );

    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    assert!(bench.app.ensure_managed(Product::Worker).await);
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.held_reason, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
    assert!(!bench.folder("0.2.3").exists());
}

/// When the pinned release cannot be installed, the older worker stays
/// installed but is not started, and the status says why; the operator's
/// install retries it.
#[tokio::test]
async fn a_failed_pinned_install_does_not_start_the_older_worker() {
    let bench = WorkerBench::new().await;
    bench.installed_by_an_earlier_build("0.2.3").await;
    bench.transcode_here().await;

    // The pinned release is not published: the install fails.
    assert!(bench.app.ensure_managed(Product::Worker).await);
    bench.settle().await;

    let status = bench.status().await;
    assert_eq!(
        status.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );
    assert_eq!(
        status
            .last_failure
            .as_ref()
            .map(|failure| failure.code.code()),
        Some(refusal::worker::ManagedWorkerReason::ReleaseUnreachable.code())
    );
    assert_eq!(status.installed_version.as_deref(), Some("0.2.3"));
    assert_eq!(bench.active(), None);
    assert_eq!(bench.app.local_worker_wanted().await.expect("wanted"), None);
    assert_eq!(
        std::fs::read(bench.binary("0.2.3")).expect("older worker kept"),
        worker_of(&w("0.2.3"))
    );

    // The retry the status offers: an install takes the pinned release.
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.held_reason, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
}

/// A pinned release that fails its own check while an older worker is held
/// does not name the older one as staying in use: it is not started.
#[cfg(unix)]
#[tokio::test]
async fn a_pinned_release_that_fails_its_check_names_no_worker_in_use() {
    let wrong = worker_of(&w("0.2.3"));
    let broken = WorkerRelease::with_worker(release::WORKER_DEFAULT_VERSION, &wrong);
    let bench = WorkerBench::new().await;
    bench.installed_by_an_earlier_build("0.2.3").await;
    broken.publish(&bench.server).await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("failed");
    assert_eq!(
        failure.code.code(),
        refusal::worker::ManagedWorkerReason::NewBinaryCheckFailed.code()
    );
    assert_eq!(failure.kept_version, None);
    assert_eq!(
        status.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );
    assert_eq!(status.installed_version.as_deref(), Some("0.2.3"));
    assert_eq!(bench.active(), None);
}

/// A worker at the pinned release or newer is started as it is: nothing is
/// installed or looked up.
#[tokio::test]
async fn a_worker_at_or_past_the_pin_is_used_as_is() {
    for version in [release::WORKER_DEFAULT_VERSION, "0.2.8"] {
        let bench = WorkerBench::new().await;
        bench.installed_by_an_earlier_build(version).await;
        bench.transcode_here().await;
        let before = bench
            .server
            .received_requests()
            .await
            .expect("recorded")
            .len();

        assert!(
            !bench.app.ensure_managed(Product::Worker).await,
            "{version}"
        );

        let status = bench.status().await;
        assert_eq!(status.held_reason, None, "{version}");
        assert_eq!(status.last_failure, None, "{version}");
        assert_eq!(status.installed_version.as_deref(), Some(version));
        assert_eq!(
            bench.active().as_deref(),
            Some(bench.binary(version).as_path()),
            "{version}"
        );
        assert_eq!(
            bench
                .server
                .received_requests()
                .await
                .expect("recorded")
                .len(),
            before,
            "{version}: no request"
        );
    }
}

/// With nothing installed and transcoding on this machine off, the startup
/// check does nothing: no request, no record, nothing held.
#[tokio::test]
async fn nothing_installed_and_no_local_transcoding_does_nothing() {
    let bench = WorkerBench::new().await;
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    bench.restart().await;

    assert!(!bench.app.ensure_managed(Product::Worker).await);

    let status = bench.status().await;
    assert_eq!(status.installed_version, None);
    assert_eq!(status.held_reason, None);
    assert_eq!(status.last_failure, None);
    assert_eq!(status.progress, None);
    assert_eq!(bench.active(), None);
    assert_eq!(
        bench
            .server
            .received_requests()
            .await
            .expect("recorded")
            .len(),
        0
    );
    assert!(!bench.managed.exists());
}

/// A repair whose binary fails its check leaves nothing of that release
/// active or on disk: the active path is cleared, the local worker is not
/// wanted, the failed files go by their built names, and the record stays so
/// the status shows the binary missing and an install puts it back.
#[cfg(unix)]
#[tokio::test]
async fn a_worker_repair_that_fails_its_check_leaves_nothing_active() {
    let bench = WorkerBench::new().await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    bench.plant_neighbours();
    std::fs::remove_file(bench.binary("0.2.7")).expect("binary gone");
    // The same release, now serving a binary that reports another version.
    bench.server.reset().await;
    WorkerRelease::with_worker(release::WORKER_DEFAULT_VERSION, &worker_of(&w("0.2.3")))
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("failed");
    assert_eq!(
        failure.code.code(),
        refusal::worker::ManagedWorkerReason::NewBinaryCheckFailed.code()
    );
    assert_eq!(failure.kept_version, None);
    assert_eq!(bench.active(), None);
    assert_eq!(bench.app.local_worker_wanted().await.expect("wanted"), None);
    assert!(status.binary_missing);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert!(!bench.folder("0.2.7").exists(), "the failed files are gone");
    bench.neighbours_survive();

    // An install with a good release puts it back.
    bench.server.reset().await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert!(!status.binary_missing);
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
}

/// The same for ffmpeg: a repair that fails its check clears the active
/// path and removes the failed binary, and nothing else.
#[cfg(unix)]
#[tokio::test]
async fn an_ffmpeg_repair_that_fails_its_check_leaves_nothing_active() {
    let bench = Bench::new().await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    bench.plant_neighbours();
    let binary = bench.binary("9.1-scryer.7");
    std::fs::remove_file(&binary).expect("binary gone");
    bench.server.reset().await;
    Release::with_binary(release::FFMPEG_DEFAULT_VERSION, b"#!/bin/sh\nexit 1\n")
        .publish(&bench.server)
        .await;

    let status = bench.install().await;

    let failure = status.last_failure.expect("failed");
    assert_eq!(
        failure.code.code(),
        refusal::LocalFfmpegReason::NewBinaryCheckFailed.code()
    );
    assert_eq!(failure.kept_version, None);
    assert_eq!(bench.active(), None);
    assert!(status.binary_missing);
    assert!(!binary.exists(), "the failed binary is gone");
    bench.neighbours_survive();
}

/// A missing helper counts as a missing binary: the status says so, and the
/// startup check and an install put the release back.
#[tokio::test]
async fn a_missing_worker_helper_is_reported_and_put_back() {
    let bench = WorkerBench::new().await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    assert!(!bench.install().await.binary_missing);
    let helper = bench
        .folder("0.2.7")
        .join(release::Helper::FreeMkv.file_name());

    std::fs::remove_file(&helper).expect("helper gone");
    assert!(bench.status().await.binary_missing);
    bench.transcode_here().await;
    assert!(
        bench.app.ensure_managed(Product::Worker).await,
        "repaired at startup"
    );
    bench.settle().await;
    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert!(!status.binary_missing);
    assert_eq!(
        std::fs::read(&helper).expect("helper"),
        helper_of(release::Helper::FreeMkv, &w("0.2.7"))
    );

    std::fs::remove_file(&helper).expect("helper gone again");
    let status = bench.install().await;
    assert_eq!(status.last_failure, None);
    assert!(!status.binary_missing);
    assert!(helper.exists());
}

fn manifest_requests(requests: &[wiremock::Request]) -> usize {
    requests
        .iter()
        .filter(|request| {
            request
                .url
                .path()
                .ends_with("/scryer-transcode-worker.json")
        })
        .count()
}

/// A worker held back after its start-up install failed is installed again
/// by the auto-update tick: one attempt per tick, none while an install
/// holds the flight, and it stops once the worker Scryer needs is in place.
#[tokio::test]
async fn a_held_worker_is_retried_once_per_auto_update_tick() {
    let bench = WorkerBench::new().await;
    bench.installed_by_an_earlier_build("0.2.3").await;
    bench.transcode_here().await;
    assert!(bench.app.ensure_managed(Product::Worker).await);
    bench.settle().await;
    assert_eq!(
        bench.status().await.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );
    bench.server.reset().await;

    // Still unreachable: one attempt, and the worker stays held.
    bench.app.managed_auto_update_pass().await;
    bench.settle().await;
    let requests = bench.server.received_requests().await.expect("recorded");
    assert_eq!(manifest_requests(&requests), 1);
    assert_eq!(
        bench.status().await.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );

    // An install in flight: the tick starts nothing.
    bench.server.reset().await;
    {
        let _flight = bench
            .app
            .take_install_flight(Product::Worker)
            .expect("flight");
        bench.app.managed_auto_update_pass().await;
    }
    assert_eq!(
        bench
            .server
            .received_requests()
            .await
            .expect("recorded")
            .len(),
        0
    );

    // Published: the next tick puts it in place.
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.app.managed_auto_update_pass().await;
    bench.settle().await;
    let status = bench.status().await;
    assert_eq!(status.held_reason, None);
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version.as_deref(), Some("0.2.7"));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
}

/// The app's settings, counting writes.
struct CountingWrites(
    Arc<dyn crate::SettingsRepository>,
    Arc<std::sync::atomic::AtomicUsize>,
);

impl CountingWrites {
    fn wrote(&self) {
        self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

#[async_trait::async_trait]
impl crate::SettingsRepository for CountingWrites {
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
        self.wrote();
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
        self.wrote();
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
        self.wrote();
        self.0.delete_setting_value(scope, key_name, scope_id).await
    }

    async fn delete_values_for_scope_id(&self, scope_id: &str) -> AppResult<u32> {
        self.wrote();
        self.0.delete_values_for_scope_id(scope_id).await
    }
}

/// With nothing held, the tick is the auto-update alone: while that is off
/// it makes no request and writes nothing, whatever release is installed.
#[tokio::test]
async fn a_tick_with_nothing_held_makes_no_request_and_no_write() {
    for version in [None, Some(release::WORKER_DEFAULT_VERSION), Some("0.2.8")] {
        let bench = WorkerBench::new().await;
        match version {
            Some(version) => bench.installed_by_an_earlier_build(version).await,
            None => bench.restart().await,
        }
        bench.transcode_here().await;
        bench.server.reset().await;
        let writes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let settings = bench.app.services.config.settings.clone();
        let app = bench.app.with_test_overrides(|builder| {
            builder.with_settings(Arc::new(CountingWrites(settings, writes.clone())))
        });

        app.managed_auto_update_pass().await;
        bench.settle().await;

        assert_eq!(
            bench
                .server
                .received_requests()
                .await
                .expect("recorded")
                .len(),
            0,
            "{version:?}: no request"
        );
        assert_eq!(
            writes.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "{version:?}: no write"
        );
        assert_eq!(bench.status().await.progress, None, "{version:?}");
    }
}

/// The start-up sweep: staging files, releases no record names and folders
/// of installs cut short go by Scryer's own names; the recorded release, the
/// operator's files and look-alikes stay. Skipped while an install holds the
/// flight.
#[tokio::test]
async fn the_startup_sweep_removes_only_what_earlier_runs_left() {
    let bench = WorkerBench::new().await;
    bench
        .installed_by_an_earlier_build(release::WORKER_DEFAULT_VERSION)
        .await;
    bench.plant_neighbours();
    // Left by runs cut short.
    std::fs::write(bench.managed.join(".scryer-0123abcde.partial"), b"partial").expect("partial");
    let cut_short = bench.folder("0.2.8");
    std::fs::create_dir_all(&cut_short).expect("cut short");
    std::fs::write(cut_short.join(".scryer-0123abcdf.partial"), b"partial").expect("partial");
    std::fs::write(cut_short.join(WORKER_BINARY), b"partial").expect("partial binary");
    let active = bench.folder("0.2.7");
    std::fs::write(active.join(".scryer-0123abce0.partial"), b"partial").expect("partial");
    // The managed ffmpeg's folder, with nothing recorded there.
    let ffmpeg = bench
        .managed
        .parent()
        .expect("config")
        .join("managed-ffmpeg");
    std::fs::create_dir_all(&ffmpeg).expect("ffmpeg dir");
    std::fs::write(ffmpeg.join("ffmpeg-9.0-scryer.1"), b"orphan").expect("orphan");
    std::fs::write(ffmpeg.join(".scryer-0123abcde.partial"), b"partial").expect("partial");
    std::fs::write(ffmpeg.join("ffmpeg-9.0-scryer.1.bak"), b"keep").expect("lookalike");
    std::fs::write(ffmpeg.join("operator-notes.txt"), b"keep").expect("notes");

    // While an install holds a flight, its folder is left alone.
    let before = names(&bench.managed);
    {
        let _flight = bench
            .app
            .take_install_flight(Product::Worker)
            .expect("flight");
        bench.app.sweep_managed_installs().await;
    }
    assert_eq!(names(&bench.managed), before);
    assert_eq!(
        names(&ffmpeg),
        vec!["ffmpeg-9.0-scryer.1.bak", "operator-notes.txt"]
    );

    bench.app.sweep_managed_installs().await;

    bench.neighbours_survive();
    assert!(!cut_short.exists());
    assert!(!bench.managed.join(".scryer-0123abcde.partial").exists());
    assert_eq!(names(&active), worker_files(TargetOs::HOST));
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("0.2.7").as_path())
    );
    assert!(!bench.status().await.binary_missing);
}

/// The sweep keeps a worker held back as outdated: an install replaces it.
#[tokio::test]
async fn the_startup_sweep_keeps_a_held_worker() {
    let bench = WorkerBench::new().await;
    bench.installed_by_an_earlier_build("0.2.3").await;

    bench.app.sweep_managed_installs().await;

    assert_eq!(
        std::fs::read(bench.binary("0.2.3")).expect("held worker kept"),
        worker_of(&w("0.2.3"))
    );
    assert_eq!(
        bench.status().await.held_reason,
        Some(refusal::worker::ManagedWorkerReason::Outdated.into())
    );
}

/// For ffmpeg the sweep keeps the recorded binary and removes the others.
#[tokio::test]
async fn the_startup_sweep_keeps_the_recorded_ffmpeg() {
    let bench = Bench::new().await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    bench.plant_neighbours();
    std::fs::write(bench.binary("9.0-scryer.1"), b"orphan").expect("orphan");
    std::fs::write(bench.managed.join(".scryer-0123abcde.partial"), b"partial").expect("partial");

    bench.app.sweep_managed_installs().await;

    bench.neighbours_survive();
    assert!(!bench.binary("9.0-scryer.1").exists());
    assert!(!bench.managed.join(".scryer-0123abcde.partial").exists());
    assert_eq!(
        std::fs::read(bench.binary("9.1-scryer.7")).expect("recorded binary"),
        binary_of(&v("9.1-scryer.7"))
    );
    assert_eq!(
        bench.active().as_deref(),
        Some(bench.binary("9.1-scryer.7").as_path())
    );
}

/// With nothing ever installed the sweep makes no folder.
#[tokio::test]
async fn the_startup_sweep_makes_nothing_when_nothing_is_installed() {
    let bench = WorkerBench::new().await;
    bench.app.sweep_managed_installs().await;
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    bench.app.sweep_managed_installs().await;
    assert!(!bench.managed.exists());
    assert!(
        !bench
            .managed
            .parent()
            .expect("config")
            .join("managed-ffmpeg")
            .exists()
    );
}

/// What transcoding on this machine is refused with while it is off.
const SWITCHED_OFF: &str = "TRANSCODE_LOCAL_WORKER_SWITCHED_OFF";

impl WorkerBench {
    /// The managed ffmpeg's folder.
    fn ffmpeg_dir(&self) -> PathBuf {
        self.managed
            .parent()
            .expect("config")
            .join("managed-ffmpeg")
    }

    fn ffmpeg_binary(&self) -> PathBuf {
        self.ffmpeg_dir()
            .join(binary_file_name(&v(release::FFMPEG_DEFAULT_VERSION)))
    }

    async fn publish_both(&self) {
        Release::good(release::FFMPEG_DEFAULT_VERSION)
            .publish(&self.server)
            .await;
        WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
            .publish(&self.server)
            .await;
    }

    /// Turn transcoding on this machine on or off and wait for the installs
    /// or removals it starts.
    async fn switch(&self, enabled: bool) -> TranscodeLocalStatus {
        self.app
            .set_transcode_local_enabled(&self.admin, enabled)
            .await
            .expect("switched");
        self.ended().await
    }

    async fn ended(&self) -> TranscodeLocalStatus {
        bounded(self.app.transcode_queue().local.tasks_ended()).await;
        self.local().await
    }

    async fn local(&self) -> TranscodeLocalStatus {
        self.app
            .transcode_local_status(&self.admin)
            .await
            .expect("status")
    }

    async fn requests(&self) -> usize {
        self.server
            .received_requests()
            .await
            .expect("recorded")
            .len()
    }

    /// Start again: nothing in memory is kept, the records are read anew.
    async fn restart_both(&self) {
        self.app
            .managed_install()
            .with(|live| *live = Live::default());
        self.app.services.config.managed_ffmpeg.set_active(None);
        self.app.load_managed_ffmpeg().await.expect("loaded");
        self.restart().await;
    }

    fn both_in_place(&self, status: &TranscodeLocalStatus) {
        assert_eq!(status.ffmpeg.last_failure, None);
        assert_eq!(status.worker.last_failure, None);
        assert_eq!(
            status.ffmpeg.installed_version.as_deref(),
            Some(release::FFMPEG_DEFAULT_VERSION)
        );
        assert_eq!(
            status.worker.installed_version.as_deref(),
            Some(release::WORKER_DEFAULT_VERSION)
        );
        assert_eq!(
            self.app.services.config.managed_ffmpeg.active(),
            Some(self.ffmpeg_binary())
        );
        assert_eq!(
            self.active(),
            Some(self.binary(release::WORKER_DEFAULT_VERSION))
        );
        assert!(!status.ffmpeg.binary_missing && !status.worker.binary_missing);
    }

    fn both_removed(&self, status: &TranscodeLocalStatus) {
        assert!(!status.removing);
        for product in [&status.ffmpeg, &status.worker] {
            assert_eq!(product.last_failure, None);
            assert_eq!(product.installed_version, None);
            assert_eq!(product.path, None);
        }
        assert_eq!(self.app.services.config.managed_ffmpeg.active(), None);
        assert_eq!(self.active(), None);
        assert!(!self.ffmpeg_binary().exists());
        assert!(!self.binary(release::WORKER_DEFAULT_VERSION).exists());
    }
}

fn reason(result: AppResult<impl std::fmt::Debug>) -> String {
    result
        .expect_err("refused")
        .validation_reason()
        .expect("a coded refusal")
        .to_string()
}

/// One switch installs both; doing it again retries the one that failed and
/// leaves the one in place alone.
#[tokio::test]
async fn turning_transcoding_here_on_installs_both_and_again_retries_a_failure() {
    let bench = WorkerBench::new().await;
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;

    let status = bench.switch(true).await;

    assert!(status.enabled && status.available && !status.removing);
    assert_eq!(
        status.ffmpeg.installed_version.as_deref(),
        Some(release::FFMPEG_DEFAULT_VERSION)
    );
    assert_eq!(status.worker.installed_version, None);
    assert_eq!(
        status
            .worker
            .last_failure
            .as_ref()
            .map(|failure| failure.code.code()),
        Some(refusal::worker::ManagedWorkerReason::ReleaseUnreachable.code())
    );
    assert_eq!(
        bench.app.local_worker_wanted().await.expect("wanted"),
        None,
        "jobs wait while the worker is missing"
    );

    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);

    // Everything in place: on again downloads nothing.
    let before = bench.requests().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    assert_eq!(bench.requests().await, before);
}

/// Turning it off removes both by the names Scryer builds and clears their
/// records. Every other file stays: beside the releases, inside a release's
/// folder and behind a link.
#[tokio::test]
async fn turning_transcoding_here_off_removes_both_and_nothing_else() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    bench.plant_neighbours();
    let folder = bench.folder(release::WORKER_DEFAULT_VERSION);
    std::fs::write(folder.join("operator-file"), b"keep").expect("inside the release");
    std::fs::write(bench.managed.join(".scryer-0123abcde.partial"), b"partial").expect("partial");
    let ffmpeg = bench.ffmpeg_dir();
    std::fs::write(ffmpeg.join("operator-notes.txt"), b"keep").expect("notes");
    std::fs::write(ffmpeg.join("ffmpeg-9.1-scryer.7.bak"), b"keep").expect("lookalike");
    std::fs::write(ffmpeg.join("ffmpeg-9.0-scryer.1"), b"orphan").expect("orphan");
    std::fs::create_dir(ffmpeg.join("ffmpeg-9.0-scryer.2")).expect("a folder of that name");
    std::fs::write(ffmpeg.join("ffmpeg-9.0-scryer.2/inside"), b"keep").expect("inside");

    // The removal waits for what holds the worker's flight.
    let flight = bench
        .app
        .take_install_flight(Product::Worker)
        .expect("flight");
    let status = bench
        .app
        .set_transcode_local_enabled(&bench.admin, false)
        .await
        .expect("off");
    assert!(!status.enabled);
    assert!(status.removing);
    drop(flight);
    let status = bench.ended().await;

    bench.both_removed(&status);
    bench.neighbours_survive();
    assert_eq!(names(&folder), vec!["operator-file"]);
    assert!(!bench.managed.join(".scryer-0123abcde.partial").exists());
    assert_eq!(
        names(&ffmpeg),
        vec![
            "ffmpeg-9.0-scryer.2",
            "ffmpeg-9.1-scryer.7.bak",
            "operator-notes.txt"
        ]
    );
    assert_eq!(
        std::fs::read(ffmpeg.join("ffmpeg-9.0-scryer.2/inside")).expect("inside"),
        b"keep"
    );

    // The cleared records survive a restart, and on again installs both.
    bench.restart_both().await;
    bench.both_removed(&bench.local().await);
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
}

/// A removal that cannot be made keeps the record and says so; the next pass
/// tries again. A managed folder replaced by a link is never followed.
#[cfg(unix)]
#[tokio::test]
async fn a_removal_that_fails_is_reported_and_tried_again() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    let elsewhere = bench._dir.path().join("elsewhere");
    std::fs::rename(bench.ffmpeg_dir(), &elsewhere).expect("moved");
    std::os::unix::fs::symlink(&elsewhere, bench.ffmpeg_dir()).expect("linked");

    let status = bench.switch(false).await;

    assert!(!status.removing);
    assert_eq!(
        status
            .ffmpeg
            .last_failure
            .as_ref()
            .map(|failure| failure.code.code()),
        Some(refusal::LocalFfmpegReason::RemoveFailed.code())
    );
    assert_eq!(
        status.ffmpeg.installed_version.as_deref(),
        Some(release::FFMPEG_DEFAULT_VERSION),
        "the record stays until the files are gone"
    );
    assert_eq!(bench.app.services.config.managed_ffmpeg.active(), None);
    assert_eq!(
        names(&elsewhere),
        vec![binary_file_name(&v(release::FFMPEG_DEFAULT_VERSION))]
    );
    assert_eq!(status.worker.installed_version, None);
    assert_eq!(status.worker.last_failure, None);

    std::fs::remove_file(bench.ffmpeg_dir()).expect("the link");
    std::fs::rename(&elsewhere, bench.ffmpeg_dir()).expect("moved back");
    bench.app.managed_auto_update_pass().await;
    bench.both_removed(&bench.ended().await);
}

/// A removal whose record cannot be cleared is a failed one too.
#[tokio::test]
async fn a_removal_that_cannot_be_recorded_is_reported() {
    let bench = Bench::new().await;
    Release::good(release::FFMPEG_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    bench.install().await;
    let settings = bench.app.services.config.settings.clone();
    let app = bench.app.with_test_overrides(|builder| {
        builder.with_settings(Arc::new(FaultySettings(settings, Fault::RecordWrite)))
    });
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;

    app.sweep_managed_installs().await;
    assert_eq!(
        bench.failure_code().await,
        Some(refusal::LocalFfmpegReason::RemoveFailed.code())
    );
    assert!(!bench.binary(release::FFMPEG_DEFAULT_VERSION).exists());

    // The store writes again: the next pass finishes.
    bench.app.managed_auto_update_pass().await;
    let status = bench.status().await;
    assert_eq!(status.last_failure, None);
    assert_eq!(status.installed_version, None);
}

/// At startup with the switch off everything Scryer installed goes: an
/// ffmpeg an older Scryer kept installed with the switch off, and what a
/// removal that was cut short left without a record.
#[tokio::test]
async fn a_start_with_transcoding_here_off_removes_what_is_installed() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    bench.plant_neighbours();
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    bench
        .app
        .store_managed_record(Product::Worker, None)
        .await
        .expect("the worker's record is gone, its files are not");
    bench.restart_both().await;

    bench.app.sweep_managed_installs().await;

    bench.both_removed(&bench.local().await);
    bench.neighbours_survive();
    assert!(!bench.folder(release::WORKER_DEFAULT_VERSION).exists());
    assert!(!bench.app.ensure_transcode_local().await);
}

/// When the switch cannot be read, nothing is removed or installed.
#[tokio::test]
async fn an_unreadable_switch_removes_nothing() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    let settings = bench.app.services.config.settings.clone();
    let app = bench.app.with_test_overrides(|builder| {
        builder.with_settings(Arc::new(FaultySettings(settings, Fault::SwitchRead)))
    });
    let before = bench.requests().await;

    app.sweep_managed_installs().await;
    app.managed_auto_update_pass().await;
    assert!(!app.ensure_transcode_local().await);

    let status = bench.ended().await;
    bench.both_in_place(&status);
    assert_eq!(bench.requests().await, before);
}

/// Turning it off while an install runs ends the install at once: nothing of
/// it stays, and it is no failure.
#[tokio::test]
async fn turning_transcoding_here_off_ends_a_running_install() {
    let bench = WorkerBench::new().await;
    // The ffmpeg's release is served by its own server, which holds it.
    let gate = MockServer::start().await;
    bench
        .app
        .managed_install()
        .set_source(ReleaseSource::at(&gate.uri()));
    let (arrived_tx, mut arrived) = tokio::sync::mpsc::unbounded_channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    Mock::given(method("GET"))
        .respond_with(HeldLatest {
            arrived: arrived_tx,
            release: std::sync::Mutex::new(release_rx),
            tag: "n9.1-scryer.7",
        })
        .mount(&gate)
        .await;
    WorkerRelease::good(release::WORKER_DEFAULT_VERSION)
        .publish(&bench.server)
        .await;
    let status = bench
        .app
        .set_transcode_local_enabled(&bench.admin, true)
        .await
        .expect("on");
    assert!(status.ffmpeg.progress.is_some());
    bounded(arrived.recv()).await.expect("the install asked");

    let status = bench.switch(false).await;

    bench.both_removed(&status);
    assert_eq!(status.ffmpeg.progress, None);
    // Lets the held answer go, for a request nobody waits for any more.
    release_tx.send(()).expect("release the answer");
}

/// The last choice wins: turned off and on again before the removal ran,
/// both stay installed.
#[tokio::test]
async fn off_and_on_again_leaves_both_installed() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(true).await;
    bench.both_in_place(&status);
    let flights = Product::ALL.map(|product| {
        bench
            .app
            .take_install_flight(product)
            .expect("nothing is running")
    });
    for enabled in [false, true] {
        bench
            .app
            .set_transcode_local_enabled(&bench.admin, enabled)
            .await
            .expect("switched");
    }
    drop(flights);

    let status = bench.ended().await;
    assert!(status.enabled && !status.removing);
    bench.both_in_place(&status);
}

/// Auto-update is on until it is turned off, and covers both; with
/// transcoding here off a pass asks nothing.
#[tokio::test]
async fn auto_update_is_on_by_default_and_covers_both() {
    let bench = WorkerBench::new().await;
    bench
        .app
        .services
        .config
        .settings
        .delete_setting_value(
            crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
            MANAGED_AUTO_UPDATE_KEY,
            None,
        )
        .await
        .expect("nothing stored");
    bench.publish_both().await;
    let status = bench.switch(true).await;
    assert!(status.auto_update && status.ffmpeg.auto_update && status.worker.auto_update);

    Release::good("9.1-scryer.8").publish(&bench.server).await;
    WorkerRelease::good("0.2.8").publish(&bench.server).await;
    Mock::given(method("GET"))
        .and(path("/latest-ffmpeg"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "tag_name": "n9.1-scryer.8" })),
        )
        .mount(&bench.server)
        .await;
    answer_latest(&bench.server, "v0.2.8").await;
    bench.app.managed_auto_update_pass().await;
    let status = bench.ended().await;
    assert_eq!(
        status.ffmpeg.installed_version.as_deref(),
        Some("9.1-scryer.8")
    );
    assert_eq!(status.worker.installed_version.as_deref(), Some("0.2.8"));

    // One setting for both, changed through either operation.
    let status = bench
        .app
        .set_transcode_local_auto_update(&bench.admin, false)
        .await
        .expect("auto-update off");
    assert!(!status.auto_update && !status.ffmpeg.auto_update && !status.worker.auto_update);
    bench
        .app
        .set_transcode_managed_ffmpeg_auto_update(&bench.admin, true)
        .await
        .expect("auto-update on");
    assert!(bench.local().await.worker.auto_update);

    let status = bench.switch(false).await;
    assert!(status.auto_update, "the setting is kept");
    let before = bench.requests().await;
    bench.app.managed_auto_update_pass().await;
    bench.ended().await;
    assert_eq!(bench.requests().await, before);
}

/// The newest releases of both are looked up and installed together, and
/// each refusal has its own code.
#[tokio::test]
async fn both_are_checked_and_updated_together() {
    let bench = WorkerBench::new().await;
    bench.publish_both().await;
    let status = bench.switch(false).await;
    assert!(!status.enabled);
    assert_eq!(
        reason(bench.app.update_transcode_local(&bench.admin).await),
        SWITCHED_OFF
    );
    assert_eq!(
        reason(
            bench
                .app
                .install_transcode_managed_ffmpeg(&bench.admin)
                .await
        ),
        SWITCHED_OFF
    );
    assert_eq!(
        reason(
            bench
                .app
                .update_transcode_managed_ffmpeg(&bench.admin)
                .await
        ),
        SWITCHED_OFF
    );
    assert_eq!(bench.requests().await, 0);

    bench.switch(true).await;
    assert_eq!(
        reason(bench.app.update_transcode_local(&bench.admin).await),
        refusal::LocalFfmpegReason::NoUpdate.code()
    );
    Mock::given(method("GET"))
        .and(path("/latest-ffmpeg"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "tag_name": "n9.1-scryer.7" })),
        )
        .mount(&bench.server)
        .await;
    answer_latest(&bench.server, "v0.2.8").await;
    WorkerRelease::good("0.2.8").publish(&bench.server).await;
    let status = bench
        .app
        .check_transcode_local_update(&bench.admin)
        .await
        .expect("checked");
    assert_eq!(status.ffmpeg.update_version, None);
    assert_eq!(status.worker.update_version.as_deref(), Some("0.2.8"));

    bench
        .app
        .update_transcode_local(&bench.admin)
        .await
        .expect("update started");
    let status = bench.ended().await;
    assert_eq!(status.worker.installed_version.as_deref(), Some("0.2.8"));
    assert_eq!(
        status.ffmpeg.installed_version.as_deref(),
        Some(release::FFMPEG_DEFAULT_VERSION)
    );
}

/// Off with nothing installed, a pass writes nothing.
#[tokio::test]
async fn a_pass_with_transcoding_here_off_writes_nothing() {
    let bench = WorkerBench::new().await;
    store_switch(&bench.app, super::super::LOCAL_FFMPEG_ENABLED_KEY, false).await;
    let writes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let settings = bench.app.services.config.settings.clone();
    let app = bench.app.with_test_overrides(|builder| {
        builder.with_settings(Arc::new(CountingWrites(settings, writes.clone())))
    });

    app.sweep_managed_installs().await;
    app.managed_auto_update_pass().await;
    bench.ended().await;

    assert_eq!(writes.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(bench.requests().await, 0);
}
