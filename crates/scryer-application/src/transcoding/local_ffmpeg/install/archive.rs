//! Fetching, checking and unpacking one release.
//!
//! In order: the manifest and its Sigstore bundle are fetched, and the
//! bundle is checked against the one signer the release may have; the
//! manifest's schema, version and tag are checked, and this platform's
//! artifact picked; the archive is streamed to a staging file in the managed
//! folder while its size, BLAKE3 and SHA-256 are taken, and checked; then it
//! is read back, entry by entry, refusing anything that is not a plain file
//! or folder at a plain relative path, and only the binary, the helpers the
//! product needs beside it and the key files the release may have are written
//! out, each to a staging file. The size and BLAKE3 of the binary and the
//! helpers are checked before any file takes its name; the key files are in
//! no manifest of their own and vouched for by the archive's hashes. Nothing
//! is held whole in memory but the manifest and the bundle.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use tokio_util::sync::CancellationToken;

use super::super::refusal::{self, InstallReasons};
use super::super::release::{ArchiveFormat, Helper, ReleaseVersion, TargetOs};
use super::pipeline::{GlibcVersion, InstallRequest, signature_failure, stopped};
use super::{InstallPhase, InstallProgress, binary_path, install_folder, refused};
use crate::disk::{Access, Disk, Open, OwnerOnly, Parents, Replace, Staged};
use crate::{AppError, AppResult, RefusalFact};

/// The largest manifest or bundle read.
const MAX_SIGNED_ASSET_BYTES: usize = 1024 * 1024;
/// The largest archive a manifest may declare.
const MAX_ARCHIVE_BYTES: u64 = 1024 * 1024 * 1024;
/// The largest binary a manifest may declare.
const MAX_BINARY_BYTES: u64 = 1024 * 1024 * 1024;
/// The largest key file an archive may hold: the most a worker reads.
const MAX_KEY_FILE_BYTES: u64 = 128 * 1024 * 1024;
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
    /// The fork's ffmpeg version line; the worker's manifest has none.
    #[allow(dead_code)]
    #[serde(default)]
    version_line: Option<String>,
    artifacts: Vec<ReleaseArtifact>,
}

#[derive(Clone, Debug, Deserialize)]
struct ReleaseArtifact {
    target: String,
    #[allow(dead_code)]
    #[serde(default)]
    os: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    arch: Option<String>,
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
    /// The program the archive carries beside the binary, at this path; the
    /// worker's FreeMKV helper.
    #[serde(default)]
    helper: Option<String>,
    #[serde(default)]
    helper_size: Option<u64>,
    #[serde(default)]
    helper_blake3: Option<String>,
    /// The worker's MakeMKV helper, in its Linux archives.
    #[serde(default)]
    makemkv_helper: Option<String>,
    #[serde(default)]
    makemkv_helper_size: Option<u64>,
    #[serde(default)]
    makemkv_helper_blake3: Option<String>,
}

impl ReleaseArtifact {
    /// The path, size and BLAKE3 listed for `helper`; `None` unless all are.
    fn helper(&self, helper: Helper) -> Option<(&str, u64, &str)> {
        let (path, size, blake3) = match helper {
            Helper::FreeMkv => (&self.helper, self.helper_size, &self.helper_blake3),
            Helper::MakeMkv => (
                &self.makemkv_helper,
                self.makemkv_helper_size,
                &self.makemkv_helper_blake3,
            ),
        };
        Some((path.as_deref()?, size?, blake3.as_deref()?))
    }
}

/// The artifact to install, checked.
struct Artifact {
    archive: String,
    size: u64,
    blake3: String,
    sha256: String,
    /// The binary, then each helper the product needs beside it.
    files: Vec<Wanted>,
    /// The key files kept when the archive has them.
    key_files: Vec<Offered>,
}

/// One file the archive may hold.
struct Offered {
    /// Its path inside the archive: in the binary's folder.
    parts: Vec<String>,
    /// Where it is installed.
    dest: PathBuf,
}

/// One file the archive must yield.
struct Wanted {
    /// Its path inside the archive, component by component.
    parts: Vec<String>,
    size: u64,
    blake3: String,
    /// Where it is installed.
    dest: PathBuf,
}

pub(super) async fn install_release(request: InstallRequest<'_>) -> AppResult<PathBuf> {
    let InstallRequest {
        dir,
        source,
        version,
        target,
        os,
        verify,
        host_glibc,
        progress,
        stop,
    } = request;
    let reasons = version.product().reasons();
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
    let (manifest_url, bundle_url) = (source.manifest_url(version), source.bundle_url(version));
    let signed = async {
        let manifest = fetch_signed_asset(reasons, &client, &manifest_url).await?;
        let bundle = fetch_signed_asset(reasons, &client, &bundle_url).await?;
        Ok::<_, AppError>((manifest, bundle))
    };
    let (manifest_raw, bundle_raw) = tokio::select! {
        biased;
        () = stop.cancelled() => return Err(stopped(reasons)),
        signed = signed => signed?,
    };
    verify(manifest_raw.clone(), bundle_raw, version.signer())
        .await
        .map_err(|error| signature_failure(reasons, error))?;
    let mut artifact = checked_artifact(&manifest_raw, version, target, os, host_glibc.as_ref())?;
    let folder = install_folder(dir, version);
    artifact.files[0].dest = binary_path(dir, version);
    for wanted in &mut artifact.files[1..] {
        wanted.dest = folder.join(&wanted.dest);
    }
    for offered in &mut artifact.key_files {
        offered.dest = folder.join(&offered.dest);
    }

    report(InstallPhase::Downloading, 0, artifact.size);
    let archive_dest = dir.join(&artifact.archive);
    let archive = download_archive(
        reasons,
        &client,
        &source.archive_url(version, target),
        &archive_dest,
        &artifact,
        &|downloaded| report(InstallPhase::Downloading, downloaded, artifact.size),
        stop,
    )
    .await?;
    if stop.is_cancelled() {
        discard(Some(archive)).await;
        return Err(stopped(reasons));
    }

    report(InstallPhase::Unpacking, artifact.size, artifact.size);
    super::pipeline::ensure_dir(reasons, &folder).await?;
    let binary_dest = artifact.files[0].dest.clone();
    let version_product = version.product();
    tokio::task::spawn_blocking(move || {
        let result = unpack_files(
            version_product.archive_format(),
            reasons,
            &archive,
            &folder,
            &artifact,
        );
        drop(archive);
        result.map(|()| binary_dest)
    })
    .await
    .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?
}

async fn fetch_signed_asset(
    reasons: &'static InstallReasons,
    client: &reqwest::Client,
    url: &str,
) -> AppResult<Vec<u8>> {
    let mut response = request(reasons, client, url).await?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_SIGNED_ASSET_BYTES as u64)
    {
        return Err(refused(
            reasons.release_manifest_invalid,
            format!("{url} is larger than a release manifest may be"),
        ));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| unreachable_release(reasons, url, error))?
    {
        if body.len() + chunk.len() > MAX_SIGNED_ASSET_BYTES {
            return Err(refused(
                reasons.release_manifest_invalid,
                format!("{url} is larger than a release manifest may be"),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

async fn request(
    reasons: &'static InstallReasons,
    client: &reqwest::Client,
    url: &str,
) -> AppResult<reqwest::Response> {
    let response = client
        .get(url)
        .header(reqwest::header::USER_AGENT, "scryer")
        .send()
        .await
        .map_err(|error| unreachable_release(reasons, url, error))?;
    if !response.status().is_success() {
        return Err(refused(
            reasons.release_unreachable,
            format!("{url} answered {}", response.status()),
        ));
    }
    Ok(response)
}

fn unreachable_release(
    reasons: &'static InstallReasons,
    url: &str,
    error: reqwest::Error,
) -> crate::AppError {
    refused(
        reasons.release_unreachable,
        format!("could not fetch {url}: {error}"),
    )
}

fn manifest_invalid(reasons: &InstallReasons, message: impl Into<String>) -> crate::AppError {
    refused(reasons.release_manifest_invalid, message)
}

/// Read the verified manifest and pick this platform's artifact. The
/// files' destinations are left empty for the caller, which knows the
/// folder; a helper's and a key file's is its file name.
fn checked_artifact(
    raw: &[u8],
    version: &ReleaseVersion,
    target: &str,
    os: TargetOs,
    host_glibc: Option<&GlibcVersion>,
) -> AppResult<Artifact> {
    let product = version.product();
    let reasons = product.reasons();
    let invalid = |message: String| manifest_invalid(reasons, message);
    let manifest: ReleaseManifest = scryer_codec::json::from_slice(raw)
        .map_err(|error| invalid(format!("the release manifest is not valid: {error}")))?;
    if manifest.schema != product.manifest_schema() {
        return Err(invalid(format!(
            "the release manifest declares schema {:?}",
            manifest.schema
        )));
    }
    if manifest.version != version.as_str() || manifest.tag != version.tag() {
        return Err(invalid(format!(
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
            reasons.platform_unsupported,
            format!("release {version} has no build for {target}"),
        ));
    };
    if matching.next().is_some() {
        return Err(invalid(format!(
            "the release manifest lists {target} more than once"
        )));
    }
    check_glibc(reasons, artifact.libc_min.as_deref(), host_glibc)?;
    if artifact.archive != version.archive_name(target) {
        return Err(invalid(format!(
            "the release manifest names archive {:?} for {target}",
            artifact.archive
        )));
    }
    if artifact.size == 0 || artifact.size > MAX_ARCHIVE_BYTES {
        return Err(invalid("the archive size is out of bounds".to_string()));
    }
    let wanted = |path: &str, size: u64, blake3: &str, dest: PathBuf| -> AppResult<Wanted> {
        if size == 0 || size > MAX_BINARY_BYTES {
            return Err(invalid(format!("the size of {path:?} is out of bounds")));
        }
        if !is_digest(blake3) {
            return Err(invalid(format!(
                "{blake3:?} is not a 64-digit lowercase hex digest"
            )));
        }
        let parts = archive_path(path.as_bytes())
            .filter(|parts| !parts.is_empty())
            .ok_or_else(|| invalid(format!("the path {path:?} is not a plain relative path")))?;
        Ok(Wanted {
            parts,
            size,
            blake3: blake3.to_string(),
            dest,
        })
    };
    for digest in [&artifact.blake3, &artifact.sha256] {
        if !is_digest(digest) {
            return Err(invalid(format!(
                "{digest:?} is not a 64-digit lowercase hex digest"
            )));
        }
    }
    let mut files = vec![wanted(
        &artifact.binary,
        artifact.binary_size,
        &artifact.binary_blake3,
        PathBuf::new(),
    )?];
    for &helper in product.helpers(os) {
        let name = helper.file_name();
        let Some((path, size, blake3)) = artifact.helper(helper) else {
            return Err(invalid(format!(
                "the release manifest lists no {name} for {target}"
            )));
        };
        let helper = wanted(path, size, blake3, PathBuf::from(name))?;
        if helper.parts.last().map(String::as_str) != Some(name) {
            return Err(invalid(format!(
                "the release manifest's helper {path:?} is not {name}"
            )));
        }
        files.push(helper);
    }
    for (at, file) in files.iter().enumerate() {
        if files[..at]
            .iter()
            .any(|earlier| earlier.parts == file.parts)
        {
            return Err(invalid(format!(
                "the release manifest names {} twice",
                file.parts.join("/")
            )));
        }
    }
    let (_, beside) = files[0]
        .parts
        .split_last()
        .ok_or_else(|| invalid("the release manifest names no binary".to_string()))?;
    let key_files: Vec<Offered> = product
        .key_files()
        .iter()
        .map(|file| Offered {
            parts: beside
                .iter()
                .cloned()
                .chain(std::iter::once(file.file_name().to_string()))
                .collect(),
            dest: PathBuf::from(file.file_name()),
        })
        .collect();
    Ok(Artifact {
        archive: artifact.archive.clone(),
        size: artifact.size,
        blake3: artifact.blake3.clone(),
        sha256: artifact.sha256.clone(),
        files,
        key_files,
    })
}

/// Refuse a build that needs a newer glibc than the host has, before
/// anything is downloaded. Only a host with glibc is checked, and only
/// against an artifact that names a minimum. On such a host a minimum that
/// is not a glibc version makes the signed manifest invalid: the build's
/// needs cannot be told, so it is not installed on a guess.
fn check_glibc(
    reasons: &InstallReasons,
    libc_min: Option<&str>,
    host: Option<&GlibcVersion>,
) -> AppResult<()> {
    let (Some(host), Some(libc_min)) = (host, libc_min) else {
        return Ok(());
    };
    let required = GlibcVersion::parse(libc_min).ok_or_else(|| {
        manifest_invalid(
            reasons,
            format!("the release manifest's libc_min {libc_min:?} is not a glibc version"),
        )
    })?;
    if *host >= required {
        return Ok(());
    }
    Err(AppError::validation_refused_with_facts(
        reasons.glibc_too_old,
        format!("this build needs glibc {required} or newer; this host has {host}"),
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
/// removes it. `stop` ends the download, once the writer let go of the file.
async fn download_archive(
    reasons: &'static InstallReasons,
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    artifact: &Artifact,
    progress: &(dyn Fn(u64) + Send + Sync),
    stop: &CancellationToken,
) -> AppResult<Staged> {
    let mut response = tokio::select! {
        biased;
        () = stop.cancelled() => return Err(stopped(reasons)),
        response = request(reasons, client, url) => response?,
    };
    if response
        .content_length()
        .is_some_and(|length| length != artifact.size)
    {
        return Err(refused(
            reasons.archive_mismatch,
            "the archive's length is not the manifest's",
        ));
    }
    let (chunks, mut queued) = tokio::sync::mpsc::channel::<Vec<u8>>(DOWNLOAD_QUEUE);
    let dest = dest.to_path_buf();
    let writer = tokio::task::spawn_blocking(move || -> AppResult<(Staged, String, String)> {
        let mut staged = Disk::process()
            .stage_blocking(&dest, Parents::MustExist, Access::OwnerOnly)
            .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
        let mut blake3 = blake3::Hasher::new();
        let mut sha256 = ManifestSha256::new();
        while let Some(chunk) = queued.blocking_recv() {
            staged
                .write_all(&chunk)
                .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
            blake3.update(&chunk);
            sha256.update(&chunk);
        }
        Ok((staged, blake3.finalize().to_hex().to_string(), sha256.hex()))
    });
    let mut downloaded: u64 = 0;
    let stream = async {
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| unreachable_release(reasons, url, error))?
        {
            downloaded += chunk.len() as u64;
            if downloaded > artifact.size {
                return Err(refused(
                    reasons.archive_mismatch,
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
    };
    let streamed: AppResult<()> = tokio::select! {
        biased;
        () = stop.cancelled() => Err(stopped(reasons)),
        streamed = stream => streamed,
    };
    drop(chunks);
    let written = writer
        .await
        .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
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
            reasons.archive_mismatch,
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

fn unsafe_archive(reasons: &InstallReasons, message: impl Into<String>) -> crate::AppError {
    refused(reasons.archive_unsafe, message)
}

/// Read the checked archive and write each wanted file to its destination,
/// checked, as a program only the owner may run, and each key file it has as
/// one only the owner may read. None takes its name before every one has been
/// read and checked.
fn unpack_files(
    format: ArchiveFormat,
    reasons: &InstallReasons,
    archive: &Staged,
    folder: &Path,
    artifact: &Artifact,
) -> AppResult<()> {
    let disk = Disk::process();
    let unreadable = |error: std::io::Error| {
        unsafe_archive(reasons, format!("the archive could not be read: {error}"))
    };
    let file = disk
        .open_blocking(archive.path(), Open::read())
        .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
    let decoder: Box<dyn Read> = match format {
        ArchiveFormat::TarZstd => {
            Box::new(zstd::stream::read::Decoder::new(file).map_err(unreadable)?)
        }
        ArchiveFormat::TarGzip => Box::new(flate2::read::GzDecoder::new(file)),
    };
    let mut tar = tar::Archive::new(decoder);
    let entries = tar.entries().map_err(unreadable)?;
    let mut found: Vec<Option<(Staged, blake3::Hash)>> =
        artifact.files.iter().map(|_| None).collect();
    let mut key_files: Vec<Option<Staged>> = artifact.key_files.iter().map(|_| None).collect();
    let mut unpacked: u64 = 0;
    for (index, entry) in entries.enumerate() {
        if index >= MAX_ARCHIVE_ENTRIES {
            return Err(unsafe_archive(
                reasons,
                "the archive holds too many entries",
            ));
        }
        let mut entry = entry.map_err(unreadable)?;
        let kind = entry.header().entry_type();
        let parts = archive_path(&entry.path_bytes()).ok_or_else(|| {
            unsafe_archive(
                reasons,
                format!(
                    "the archive holds an entry at {:?}",
                    String::from_utf8_lossy(&entry.path_bytes())
                ),
            )
        })?;
        if kind.is_dir() {
            continue;
        }
        if !kind.is_file() {
            return Err(unsafe_archive(
                reasons,
                format!(
                    "the archive holds {:?}, which is not a plain file or folder",
                    parts.join("/")
                ),
            ));
        }
        let size = entry.header().size().map_err(unreadable)?;
        unpacked = unpacked.saturating_add(size);
        if unpacked > MAX_UNPACKED_BYTES {
            return Err(unsafe_archive(reasons, "the archive unpacks to too much"));
        }
        // Only the wanted files and the key files are kept; the rest is read
        // past.
        if let Some(at) = artifact
            .key_files
            .iter()
            .position(|file| file.parts == parts)
        {
            if key_files[at].is_some() {
                return Err(unsafe_archive(
                    reasons,
                    format!("the archive holds {} twice", parts.join("/")),
                ));
            }
            if size > MAX_KEY_FILE_BYTES {
                return Err(unsafe_archive(
                    reasons,
                    format!("{} is larger than a key file may be", parts.join("/")),
                ));
            }
            let dest = &artifact.key_files[at].dest;
            key_files[at] = Some(write_file(reasons, &disk, &mut entry, dest, size)?.0);
            continue;
        }
        let Some(at) = artifact.files.iter().position(|file| file.parts == parts) else {
            continue;
        };
        let wanted = &artifact.files[at];
        if found[at].is_some() {
            return Err(unsafe_archive(
                reasons,
                format!("the archive holds {} twice", parts.join("/")),
            ));
        }
        if size != wanted.size {
            return Err(refused(
                reasons.binary_mismatch,
                format!("the size of {} is not the manifest's", parts.join("/")),
            ));
        }
        found[at] = Some(write_file(reasons, &disk, &mut entry, &wanted.dest, size)?);
    }
    let mut staged_files = Vec::with_capacity(found.len());
    for (wanted, found) in artifact.files.iter().zip(found) {
        let Some((staged, hash)) = found else {
            return Err(unsafe_archive(
                reasons,
                format!("the archive does not hold {}", wanted.parts.join("/")),
            ));
        };
        if hash.to_hex().as_str() != wanted.blake3 {
            return Err(refused(
                reasons.binary_mismatch,
                format!(
                    "{} does not match the release manifest",
                    wanted.parts.join("/")
                ),
            ));
        }
        staged_files.push(staged);
    }
    let write_failed =
        |error: crate::disk::DiskError| refused(reasons.install_write_failed, error.to_string());
    // The binary is first; it takes its name last, once all beside it have.
    for staged in staged_files.iter() {
        disk.restrict_to_owner_blocking(staged.path(), OwnerOnly::Program)
            .map_err(write_failed)?;
    }
    for staged in key_files
        .into_iter()
        .flatten()
        .chain(staged_files.into_iter().rev())
    {
        staged
            .commit_blocking(Replace::Allowed)
            .map_err(write_failed)?;
    }
    disk.sync_dir_blocking(folder).map_err(write_failed)?;
    Ok(())
}

/// Copy `size` bytes of `entry` into a staging file for `dest`, hashing them.
fn write_file(
    reasons: &InstallReasons,
    disk: &Disk,
    entry: &mut impl Read,
    dest: &Path,
    size: u64,
) -> AppResult<(Staged, blake3::Hash)> {
    let mut staged = disk
        .stage_blocking(dest, Parents::MustExist, Access::OwnerOnly)
        .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; 256 * 1024];
    let mut copied: u64 = 0;
    loop {
        let read = entry.read(&mut buffer).map_err(|error| {
            unsafe_archive(reasons, format!("the archive could not be read: {error}"))
        })?;
        if read == 0 {
            break;
        }
        copied += read as u64;
        if copied > size {
            return Err(refused(
                reasons.binary_mismatch,
                "a file is longer than the manifest says",
            ));
        }
        hasher.update(&buffer[..read]);
        staged
            .write_all(&buffer[..read])
            .map_err(|error| refused(reasons.install_write_failed, error.to_string()))?;
    }
    if copied != size {
        return Err(refused(
            reasons.binary_mismatch,
            "a file is shorter than the manifest says",
        ));
    }
    Ok((staged, hasher.finalize()))
}

#[cfg(all(test, unit_test_group = "9"))]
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
        let refused = check_glibc(&refusal::FFMPEG_INSTALL, Some("2.28"), Some(&glibc("2.17")))
            .expect_err("too old");
        assert_eq!(
            refused.validation_reason(),
            Some(refusal::LocalFfmpegReason::GlibcTooOld.code())
        );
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
        check_glibc(&refusal::FFMPEG_INSTALL, Some("2.28"), Some(&glibc("2.28"))).expect("same");
        check_glibc(&refusal::FFMPEG_INSTALL, Some("2.28"), Some(&glibc("2.39"))).expect("newer");
        // No minimum, or no glibc on the host: nothing to check.
        check_glibc(&refusal::FFMPEG_INSTALL, None, Some(&glibc("2.17"))).expect("no minimum");
        check_glibc(&refusal::FFMPEG_INSTALL, Some("2.28"), None).expect("no glibc");
        check_glibc(&refusal::FFMPEG_INSTALL, Some("not a version"), None)
            .expect("not checked without glibc");
        // On a glibc host, a minimum that cannot be read is an invalid manifest.
        let unreadable = check_glibc(
            &refusal::FFMPEG_INSTALL,
            Some("2.28-new"),
            Some(&glibc("2.39")),
        )
        .expect_err("unreadable");
        assert_eq!(
            unreadable.validation_reason(),
            Some(refusal::LocalFfmpegReason::ReleaseManifestInvalid.code())
        );
    }

    /// The manifest published with release `9.1-scryer.6`, as downloaded.
    const PUBLISHED_MANIFEST: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test-fixtures/sigstore/scryer-ffmpeg-n9.1-scryer.6.json"
    ));

    #[test]
    fn a_published_manifest_names_every_target_the_installer_asks_for() {
        let version = super::super::super::release::Product::Ffmpeg
            .parse("9.1-scryer.6")
            .expect("a version");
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
            let artifact = checked_artifact(
                PUBLISHED_MANIFEST,
                &version,
                target,
                TargetOs::HOST,
                host.as_ref(),
            )
            .unwrap_or_else(|error| panic!("{target}: {error}"));
            assert_eq!(artifact.archive, version.archive_name(target), "{target}");
            assert_eq!(artifact.files.len(), 1, "{target}");
            assert_eq!(
                artifact.files[0].parts,
                vec![binary.to_string()],
                "{target}"
            );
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
            TargetOs::Linux,
            Some(&glibc("2.27")),
        )
        .err()
        .expect("an older glibc is refused");
        assert_eq!(
            too_old.validation_reason(),
            Some(refusal::LocalFfmpegReason::GlibcTooOld.code())
        );

        let unsupported = checked_artifact(
            PUBLISHED_MANIFEST,
            &version,
            "windows-aarch64",
            TargetOs::Windows,
            None,
        )
        .err()
        .expect("the release has no Windows build for Arm");
        assert_eq!(
            unsupported.validation_reason(),
            Some(refusal::LocalFfmpegReason::PlatformUnsupported.code())
        );
    }

    /// A worker release for each Windows target, as the release workflow
    /// publishes it: a tar.gz like every other target. The helper keeps this
    /// host's name, which the check compares against.
    fn windows_worker_manifest(archive: &str, target: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "schema": "scryer.transcode.worker.release.v1",
            "version": "0.2.7",
            "tag": "v0.2.7",
            "commit": "0123456789abcdef0123456789abcdef01234567",
            "artifacts": [{
                "target": target,
                "archive": archive,
                "size": 1024,
                "blake3": "a".repeat(64),
                "sha256": "b".repeat(64),
                "binary": "scryer-transcode-worker.exe",
                "binary_size": 512,
                "binary_blake3": "c".repeat(64),
                "helper": Helper::FreeMkv.file_name(),
                "helper_size": 256,
                "helper_blake3": "d".repeat(64),
                "notices": [],
            }],
        }))
        .expect("manifest")
    }

    #[test]
    fn a_windows_worker_is_read_from_its_tar_gz_archive() {
        let version = super::super::super::release::Product::Worker.default_version();
        for target in ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"] {
            let archive = format!("scryer-transcode-worker-0.2.7-{target}.tar.gz");
            assert_eq!(version.archive_name(target), archive, "{target}");
            let artifact = checked_artifact(
                &windows_worker_manifest(&archive, target),
                &version,
                target,
                TargetOs::Windows,
                None,
            )
            .unwrap_or_else(|error| panic!("{target}: {error}"));
            assert_eq!(artifact.archive, archive, "{target}");

            // Any other archive, a zip among them, is not the release's.
            let zip = format!("scryer-transcode-worker-0.2.7-{target}.zip");
            let refused = checked_artifact(
                &windows_worker_manifest(&zip, target),
                &version,
                target,
                TargetOs::Windows,
                None,
            )
            .err()
            .expect("a zip archive is refused");
            assert_eq!(
                refused.validation_reason(),
                Some(refusal::worker::ManagedWorkerReason::ReleaseManifestInvalid.code()),
                "{target}"
            );
        }
    }
}
