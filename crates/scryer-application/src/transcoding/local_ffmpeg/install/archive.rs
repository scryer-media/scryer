//! Fetching, checking and unpacking one release.
//!
//! In order: the manifest and its Sigstore bundle are fetched, and the
//! bundle is checked against the one signer the release may have; the
//! manifest's schema, version and tag are checked, and this platform's
//! artifact picked; the archive is streamed to a staging file in the managed
//! folder while its size, BLAKE3 and SHA-256 are taken, and checked; then it
//! is read back, entry by entry, refusing anything that is not a plain file
//! or folder at a plain relative path, and only the binary is written out,
//! to a staging file whose size and BLAKE3 are checked before it takes its
//! name. Nothing is held whole in memory but the manifest and the bundle.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::super::refusal;
use super::super::release::{ForkVersion, MANIFEST_SCHEMA};
use super::pipeline::{GlibcVersion, InstallRequest, signature_failure};
use super::{InstallPhase, InstallProgress, binary_file_name, refused};
use crate::disk::{Access, Disk, Open, OwnerOnly, Parents, Replace, Staged};
use crate::{AppError, AppResult, RefusalFact};

/// The largest manifest or bundle read.
const MAX_SIGNED_ASSET_BYTES: usize = 1024 * 1024;
/// The largest archive a manifest may declare.
const MAX_ARCHIVE_BYTES: u64 = 1024 * 1024 * 1024;
/// The largest binary a manifest may declare.
const MAX_BINARY_BYTES: u64 = 1024 * 1024 * 1024;
/// The most bytes an archive may unpack to, all entries together.
const MAX_UNPACKED_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// The most entries an archive may hold.
const MAX_ARCHIVE_ENTRIES: usize = 4096;
/// The archive's chunks waiting for the writer.
const DOWNLOAD_QUEUE: usize = 16;

#[derive(Debug, Deserialize)]
struct ReleaseManifest {
    schema: String,
    version: String,
    tag: String,
    #[allow(dead_code)]
    commit: String,
    #[allow(dead_code)]
    version_line: String,
    artifacts: Vec<ReleaseArtifact>,
}

#[derive(Clone, Debug, Deserialize)]
struct ReleaseArtifact {
    target: String,
    #[allow(dead_code)]
    os: String,
    #[allow(dead_code)]
    arch: String,
    #[allow(dead_code)]
    #[serde(default)]
    libc: Option<String>,
    #[serde(default)]
    libc_min: Option<String>,
    archive: String,
    size: u64,
    blake3: String,
    sha256: String,
    binary: String,
    binary_size: u64,
    binary_blake3: String,
}

/// The artifact to install, checked.
struct Artifact {
    archive: String,
    size: u64,
    blake3: String,
    sha256: String,
    /// The binary's path inside the archive, component by component.
    binary: Vec<String>,
    binary_size: u64,
    binary_blake3: String,
}

pub(super) async fn install_release(request: InstallRequest<'_>) -> AppResult<PathBuf> {
    let InstallRequest {
        dir,
        source,
        version,
        target,
        verify,
        host_glibc,
        progress,
    } = request;
    let client = scryer_outbound_http::release_download_reqwest_client();
    let report = |phase: InstallPhase, downloaded_bytes: u64, total_bytes: u64| {
        progress(InstallProgress {
            version: version.to_string(),
            phase,
            downloaded_bytes,
            total_bytes,
        });
    };
    report(InstallPhase::Verifying, 0, 0);
    let manifest_raw = fetch_signed_asset(&client, &source.manifest_url(version)).await?;
    let bundle_raw = fetch_signed_asset(&client, &source.bundle_url(version)).await?;
    verify(manifest_raw.clone(), bundle_raw, version.signer())
        .await
        .map_err(signature_failure)?;
    let artifact = checked_artifact(&manifest_raw, version, target, host_glibc.as_ref())?;

    report(InstallPhase::Downloading, 0, artifact.size);
    let archive_dest = dir.join(&artifact.archive);
    let archive = download_archive(
        &client,
        &source.archive_url(version, target),
        &archive_dest,
        &artifact,
        &|downloaded| report(InstallPhase::Downloading, downloaded, artifact.size),
    )
    .await?;

    report(InstallPhase::Unpacking, artifact.size, artifact.size);
    let binary_dest = dir.join(binary_file_name(version));
    let folder = dir.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let result = unpack_binary(&archive, &binary_dest, &folder, &artifact);
        drop(archive);
        result.map(|()| binary_dest)
    })
    .await
    .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?
}

async fn fetch_signed_asset(client: &reqwest::Client, url: &str) -> AppResult<Vec<u8>> {
    let mut response = request(client, url).await?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_SIGNED_ASSET_BYTES as u64)
    {
        return Err(refused(
            refusal::RELEASE_MANIFEST_INVALID,
            format!("{url} is larger than a release manifest may be"),
        ));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| unreachable_release(url, error))?
    {
        if body.len() + chunk.len() > MAX_SIGNED_ASSET_BYTES {
            return Err(refused(
                refusal::RELEASE_MANIFEST_INVALID,
                format!("{url} is larger than a release manifest may be"),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

async fn request(client: &reqwest::Client, url: &str) -> AppResult<reqwest::Response> {
    let response = client
        .get(url)
        .header(reqwest::header::USER_AGENT, "scryer")
        .send()
        .await
        .map_err(|error| unreachable_release(url, error))?;
    if !response.status().is_success() {
        return Err(refused(
            refusal::RELEASE_UNREACHABLE,
            format!("{url} answered {}", response.status()),
        ));
    }
    Ok(response)
}

fn unreachable_release(url: &str, error: reqwest::Error) -> crate::AppError {
    refused(
        refusal::RELEASE_UNREACHABLE,
        format!("could not fetch {url}: {error}"),
    )
}

fn manifest_invalid(message: impl Into<String>) -> crate::AppError {
    refused(refusal::RELEASE_MANIFEST_INVALID, message)
}

/// Read the verified manifest and pick this platform's artifact.
fn checked_artifact(
    raw: &[u8],
    version: &ForkVersion,
    target: &str,
    host_glibc: Option<&GlibcVersion>,
) -> AppResult<Artifact> {
    let manifest: ReleaseManifest = scryer_codec::json::from_slice(raw)
        .map_err(|error| manifest_invalid(format!("the release manifest is not valid: {error}")))?;
    if manifest.schema != MANIFEST_SCHEMA {
        return Err(manifest_invalid(format!(
            "the release manifest declares schema {:?}",
            manifest.schema
        )));
    }
    if manifest.version != version.as_str() || manifest.tag != version.tag() {
        return Err(manifest_invalid(format!(
            "the manifest of {} names release {:?} at tag {:?}",
            version, manifest.version, manifest.tag
        )));
    }
    let mut matching = manifest
        .artifacts
        .iter()
        .filter(|artifact| artifact.target == target);
    let Some(artifact) = matching.next() else {
        return Err(refused(
            refusal::PLATFORM_UNSUPPORTED,
            format!("release {version} has no build for {target}"),
        ));
    };
    if matching.next().is_some() {
        return Err(manifest_invalid(format!(
            "the release manifest lists {target} more than once"
        )));
    }
    check_glibc(artifact.libc_min.as_deref(), host_glibc)?;
    if artifact.archive != version.archive_name(target) {
        return Err(manifest_invalid(format!(
            "the release manifest names archive {:?} for {target}",
            artifact.archive
        )));
    }
    if artifact.size == 0 || artifact.size > MAX_ARCHIVE_BYTES {
        return Err(manifest_invalid("the archive size is out of bounds"));
    }
    if artifact.binary_size == 0 || artifact.binary_size > MAX_BINARY_BYTES {
        return Err(manifest_invalid("the binary size is out of bounds"));
    }
    for digest in [&artifact.blake3, &artifact.sha256, &artifact.binary_blake3] {
        if !is_digest(digest) {
            return Err(manifest_invalid(format!(
                "{digest:?} is not a 64-digit lowercase hex digest"
            )));
        }
    }
    let binary = archive_path(artifact.binary.as_bytes())
        .filter(|parts| !parts.is_empty())
        .ok_or_else(|| {
            manifest_invalid(format!(
                "the binary path {:?} is not a plain relative path",
                artifact.binary
            ))
        })?;
    Ok(Artifact {
        archive: artifact.archive.clone(),
        size: artifact.size,
        blake3: artifact.blake3.clone(),
        sha256: artifact.sha256.clone(),
        binary,
        binary_size: artifact.binary_size,
        binary_blake3: artifact.binary_blake3.clone(),
    })
}

/// Refuse a build that needs a newer glibc than the host has, before
/// anything is downloaded. Only a host with glibc is checked, and only
/// against an artifact that names a minimum. On such a host a minimum that
/// is not a glibc version makes the signed manifest invalid: the build's
/// needs cannot be told, so it is not installed on a guess.
fn check_glibc(libc_min: Option<&str>, host: Option<&GlibcVersion>) -> AppResult<()> {
    let (Some(host), Some(libc_min)) = (host, libc_min) else {
        return Ok(());
    };
    let required = GlibcVersion::parse(libc_min).ok_or_else(|| {
        manifest_invalid(format!(
            "the release manifest's libc_min {libc_min:?} is not a glibc version"
        ))
    })?;
    if *host >= required {
        return Ok(());
    }
    Err(AppError::validation_refused_with_facts(
        refusal::GLIBC_TOO_OLD,
        format!(
            "this build of Scryer's ffmpeg needs glibc {required} or newer; this host has {host}"
        ),
        vec![
            RefusalFact::new(refusal::HOST_GLIBC_FACT, host.to_string()),
            RefusalFact::new(refusal::REQUIRED_GLIBC_FACT, required.to_string()),
        ],
    ))
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// A path inside an archive as its components, with `.` dropped; `None`
/// for an absolute path, a `..`, or a component no file name on every
/// platform may hold.
fn archive_path(raw: &[u8]) -> Option<Vec<String>> {
    if raw.first() == Some(&b'/') {
        return None;
    }
    let text = std::str::from_utf8(raw).ok()?;
    let mut parts = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => continue,
            ".." => return None,
            part if part.chars().any(|c| {
                c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            }) =>
            {
                return None;
            }
            part => parts.push(part.to_string()),
        }
    }
    Some(parts)
}

/// The SHA-256 the release manifest carries beside BLAKE3.
// The release manifest fixes SHA-256 as one of the archive's digests; BLAKE3
// is checked too, and is the only digest Scryer chooses.
#[allow(clippy::disallowed_types)]
pub(super) struct ManifestSha256(sha2::Sha256);

#[allow(clippy::disallowed_types)]
impl ManifestSha256 {
    pub(super) fn new() -> Self {
        use sha2::Digest;
        Self(sha2::Sha256::new())
    }

    pub(super) fn update(&mut self, bytes: &[u8]) {
        use sha2::Digest;
        self.0.update(bytes);
    }

    pub(super) fn hex(self) -> String {
        use sha2::Digest;
        self.0
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

/// Stream the archive into a staging file beside `dest` and check it. The
/// staging file is never committed: dropping the returned [`Staged`]
/// removes it.
async fn download_archive(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    artifact: &Artifact,
    progress: &(dyn Fn(u64) + Send + Sync),
) -> AppResult<Staged> {
    let mut response = request(client, url).await?;
    if response
        .content_length()
        .is_some_and(|length| length != artifact.size)
    {
        return Err(refused(
            refusal::ARCHIVE_MISMATCH,
            "the archive's length is not the manifest's",
        ));
    }
    let (chunks, mut queued) = tokio::sync::mpsc::channel::<Vec<u8>>(DOWNLOAD_QUEUE);
    let dest = dest.to_path_buf();
    let writer = tokio::task::spawn_blocking(move || -> AppResult<(Staged, String, String)> {
        let mut staged = Disk::process()
            .stage_blocking(&dest, Parents::MustExist, Access::OwnerOnly)
            .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
        let mut blake3 = blake3::Hasher::new();
        let mut sha256 = ManifestSha256::new();
        while let Some(chunk) = queued.blocking_recv() {
            staged
                .write_all(&chunk)
                .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
            blake3.update(&chunk);
            sha256.update(&chunk);
        }
        Ok((staged, blake3.finalize().to_hex().to_string(), sha256.hex()))
    });
    let mut downloaded: u64 = 0;
    let streamed: AppResult<()> = async {
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| unreachable_release(url, error))?
        {
            downloaded += chunk.len() as u64;
            if downloaded > artifact.size {
                return Err(refused(
                    refusal::ARCHIVE_MISMATCH,
                    "the archive is longer than the manifest says",
                ));
            }
            if chunks.send(chunk.to_vec()).await.is_err() {
                // The writer stopped; its own error is the one reported.
                break;
            }
            progress(downloaded);
        }
        Ok(())
    }
    .await;
    drop(chunks);
    let written = writer
        .await
        .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
    let (staged, blake3, sha256) = match (streamed, written) {
        (Ok(()), Ok(written)) => written,
        (Err(error), written) => {
            discard(written.ok().map(|(staged, ..)| staged)).await;
            return Err(error);
        }
        (Ok(()), Err(error)) => return Err(error),
    };
    if downloaded != artifact.size || blake3 != artifact.blake3 || sha256 != artifact.sha256 {
        discard(Some(staged)).await;
        return Err(refused(
            refusal::ARCHIVE_MISMATCH,
            "the archive does not match the release manifest",
        ));
    }
    Ok(staged)
}

/// Drop a staging file off the runtime: the drop removes it.
async fn discard(staged: Option<Staged>) {
    if let Some(staged) = staged {
        let _ = tokio::task::spawn_blocking(move || drop(staged)).await;
    }
}

fn unsafe_archive(message: impl Into<String>) -> crate::AppError {
    refused(refusal::ARCHIVE_UNSAFE, message)
}

/// Read the checked archive and write its binary to `dest`, checked, as a
/// program only the owner may run.
fn unpack_binary(
    archive: &Staged,
    dest: &Path,
    folder: &Path,
    artifact: &Artifact,
) -> AppResult<()> {
    let disk = Disk::process();
    let file = disk
        .open_blocking(archive.path(), Open::read())
        .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
    let decoder = zstd::stream::read::Decoder::new(file)
        .map_err(|error| unsafe_archive(format!("the archive could not be read: {error}")))?;
    let mut tar = tar::Archive::new(decoder);
    let entries = tar
        .entries()
        .map_err(|error| unsafe_archive(format!("the archive could not be read: {error}")))?;
    let mut binary: Option<(Staged, blake3::Hash)> = None;
    let mut unpacked: u64 = 0;
    for (index, entry) in entries.enumerate() {
        if index >= MAX_ARCHIVE_ENTRIES {
            return Err(unsafe_archive("the archive holds too many entries"));
        }
        let mut entry = entry
            .map_err(|error| unsafe_archive(format!("the archive could not be read: {error}")))?;
        let kind = entry.header().entry_type();
        let parts = archive_path(&entry.path_bytes()).ok_or_else(|| {
            unsafe_archive(format!(
                "the archive holds an entry at {:?}",
                String::from_utf8_lossy(&entry.path_bytes())
            ))
        })?;
        if kind.is_dir() {
            continue;
        }
        if !kind.is_file() {
            return Err(unsafe_archive(format!(
                "the archive holds {:?}, which is not a plain file or folder",
                parts.join("/")
            )));
        }
        let size = entry
            .header()
            .size()
            .map_err(|error| unsafe_archive(format!("the archive could not be read: {error}")))?;
        unpacked = unpacked.saturating_add(size);
        if unpacked > MAX_UNPACKED_BYTES {
            return Err(unsafe_archive("the archive unpacks to too much"));
        }
        if parts != artifact.binary {
            // Only the binary is kept; the rest is read past.
            continue;
        }
        if binary.is_some() {
            return Err(unsafe_archive("the archive holds the binary twice"));
        }
        if size != artifact.binary_size {
            return Err(refused(
                refusal::BINARY_MISMATCH,
                "the binary's size is not the manifest's",
            ));
        }
        binary = Some(write_binary(&disk, &mut entry, dest, size)?);
    }
    let Some((staged, hash)) = binary else {
        return Err(unsafe_archive(format!(
            "the archive does not hold {}",
            artifact.binary.join("/")
        )));
    };
    if hash.to_hex().as_str() != artifact.binary_blake3 {
        return Err(refused(
            refusal::BINARY_MISMATCH,
            "the binary does not match the release manifest",
        ));
    }
    let write_failed =
        |error: crate::disk::DiskError| refused(refusal::INSTALL_WRITE_FAILED, error.to_string());
    disk.restrict_to_owner_blocking(staged.path(), OwnerOnly::Program)
        .map_err(write_failed)?;
    staged
        .commit_blocking(Replace::Allowed)
        .map_err(write_failed)?;
    disk.sync_dir_blocking(folder).map_err(write_failed)?;
    Ok(())
}

/// Copy `size` bytes of `entry` into a staging file for `dest`, hashing them.
fn write_binary(
    disk: &Disk,
    entry: &mut impl Read,
    dest: &Path,
    size: u64,
) -> AppResult<(Staged, blake3::Hash)> {
    let mut staged = disk
        .stage_blocking(dest, Parents::MustExist, Access::OwnerOnly)
        .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; 256 * 1024];
    let mut copied: u64 = 0;
    loop {
        let read = entry
            .read(&mut buffer)
            .map_err(|error| unsafe_archive(format!("the archive could not be read: {error}")))?;
        if read == 0 {
            break;
        }
        copied += read as u64;
        if copied > size {
            return Err(refused(
                refusal::BINARY_MISMATCH,
                "the binary is longer than the manifest says",
            ));
        }
        hasher.update(&buffer[..read]);
        staged
            .write_all(&buffer[..read])
            .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))?;
    }
    if copied != size {
        return Err(refused(
            refusal::BINARY_MISMATCH,
            "the binary is shorter than the manifest says",
        ));
    }
    Ok((staged, hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_paths_are_plain_and_relative() {
        assert_eq!(
            archive_path(b"./bin/ffmpeg"),
            Some(vec!["bin".to_string(), "ffmpeg".to_string()])
        );
        assert_eq!(
            archive_path(b"ffmpeg.exe"),
            Some(vec!["ffmpeg.exe".to_string()])
        );
        for refused in [
            &b"/bin/ffmpeg"[..],
            b"../ffmpeg",
            b"bin/../../ffmpeg",
            b"bin\\ffmpeg",
            b"C:ffmpeg",
            b"ff\nmpeg",
            b"\xff",
        ] {
            assert_eq!(archive_path(refused), None, "{refused:?}");
        }
    }

    fn glibc(text: &str) -> GlibcVersion {
        GlibcVersion::parse(text).expect("glibc version")
    }

    #[test]
    fn glibc_versions_parse_strictly_and_order_numerically() {
        assert!(glibc("2.9") < glibc("2.28"));
        assert!(glibc("2.28") < glibc("2.28.1"));
        assert_eq!(glibc("2.28.0"), glibc("2.28"));
        assert_eq!(glibc("2.39").to_string(), "2.39");
        for other in [
            "", "2", "2.", ".28", "2.28.1.4", "2.28-r1", "v2.28", " 2.28", "2.x",
        ] {
            assert_eq!(GlibcVersion::parse(other), None, "{other:?}");
        }
    }

    #[test]
    fn a_build_needing_a_newer_glibc_is_refused_with_both_versions() {
        let refused = check_glibc(Some("2.28"), Some(&glibc("2.17"))).expect_err("too old");
        assert_eq!(refused.validation_reason(), Some(refusal::GLIBC_TOO_OLD));
        match &refused {
            AppError::ValidationRefused { facts, .. } => assert_eq!(
                facts,
                &vec![
                    RefusalFact::new(refusal::HOST_GLIBC_FACT, "2.17"),
                    RefusalFact::new(refusal::REQUIRED_GLIBC_FACT, "2.28"),
                ]
            ),
            other => panic!("not a coded refusal: {other:?}"),
        }
        // As new or newer passes.
        check_glibc(Some("2.28"), Some(&glibc("2.28"))).expect("same");
        check_glibc(Some("2.28"), Some(&glibc("2.39"))).expect("newer");
        // No minimum, or no glibc on the host: nothing to check.
        check_glibc(None, Some(&glibc("2.17"))).expect("no minimum");
        check_glibc(Some("2.28"), None).expect("no glibc");
        check_glibc(Some("not a version"), None).expect("not checked without glibc");
        // On a glibc host, a minimum that cannot be read is an invalid manifest.
        let unreadable =
            check_glibc(Some("2.28-new"), Some(&glibc("2.39"))).expect_err("unreadable");
        assert_eq!(
            unreadable.validation_reason(),
            Some(refusal::RELEASE_MANIFEST_INVALID)
        );
    }

    /// The manifest published with the default release, as downloaded.
    const PUBLISHED_MANIFEST: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.6.json"
    ));

    #[test]
    fn the_published_default_manifest_names_every_target_the_installer_asks_for() {
        let version = super::super::super::release::default_version();
        let manifest: ReleaseManifest = scryer_codec::json::from_slice(PUBLISHED_MANIFEST)
            .expect("the published manifest parses");
        assert_eq!(manifest.schema, "scryer.ffmpeg.release.v1");
        assert_eq!(manifest.version, "9.1-scryer.6");
        assert_eq!(manifest.tag, "n9.1-scryer.6");

        for (target, binary, host) in [
            ("linux-x86_64", "ffmpeg", Some(glibc("2.28"))),
            ("linux-aarch64", "ffmpeg", Some(glibc("2.28"))),
            ("macos-aarch64", "ffmpeg", None),
            ("windows-x86_64", "ffmpeg.exe", None),
        ] {
            let artifact = checked_artifact(PUBLISHED_MANIFEST, &version, target, host.as_ref())
                .unwrap_or_else(|error| panic!("{target}: {error}"));
            assert_eq!(artifact.archive, version.archive_name(target), "{target}");
            assert_eq!(artifact.binary, vec![binary.to_string()], "{target}");
        }

        // Linux builds name a glibc minimum the host check reads; macOS and
        // Windows none.
        let minimums: Vec<(&str, Option<&str>)> = manifest
            .artifacts
            .iter()
            .map(|artifact| (artifact.target.as_str(), artifact.libc_min.as_deref()))
            .collect();
        assert_eq!(
            minimums,
            vec![
                ("linux-x86_64", Some("2.28")),
                ("linux-aarch64", Some("2.28")),
                ("macos-aarch64", None),
                ("windows-x86_64", None),
            ]
        );
        let too_old = checked_artifact(
            PUBLISHED_MANIFEST,
            &version,
            "linux-aarch64",
            Some(&glibc("2.27")),
        )
        .err()
        .expect("an older glibc is refused");
        assert_eq!(too_old.validation_reason(), Some(refusal::GLIBC_TOO_OLD));

        let unsupported = checked_artifact(PUBLISHED_MANIFEST, &version, "windows-aarch64", None)
            .err()
            .expect("the release has no Windows build for Arm");
        assert_eq!(
            unsupported.validation_reason(),
            Some(refusal::PLATFORM_UNSUPPORTED)
        );
    }
}
