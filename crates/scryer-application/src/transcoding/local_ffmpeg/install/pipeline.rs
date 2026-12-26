//! One install of a release into the managed folder, and the sweep of what
//! Scryer left there.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use tracing::{info, warn};

use super::super::refusal::InstallReasons;
use super::super::release::{Product, ReleaseSource, ReleaseVersion};
use super::{
    InstallProgress, folder_version, is_leftover, is_staging_name, managed_file_names, refused,
};
use crate::disk::{Disk, FileInFolderRemoval, FolderFilesRemoval, Parents};
use crate::plugins::catalog::RequiredSigner;
use crate::{AppError, AppResult};

/// Checks a release manifest's Sigstore bundle against the signer the
/// release must have.
pub type VerifyManifest =
    fn(Vec<u8>, Vec<u8>, RequiredSigner) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send>>;

/// The check every install makes: the shared artifact verifier.
pub(super) fn verify_manifest_signature(
    manifest: Vec<u8>,
    bundle: Vec<u8>,
    signer: RequiredSigner,
) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send>> {
    Box::pin(crate::plugins::catalog::verify_signed_blob(
        manifest, bundle, signer,
    ))
}

/// What one install needs.
#[cfg_attr(not(feature = "runtime-plugin-trust"), allow(dead_code))]
pub(super) struct InstallRequest<'a> {
    pub dir: &'a Path,
    pub source: &'a ReleaseSource,
    pub version: &'a ReleaseVersion,
    pub target: &'static str,
    pub verify: VerifyManifest,
    /// The host's glibc, on Linux with glibc; `None` elsewhere.
    pub host_glibc: Option<GlibcVersion>,
    pub progress: &'a (dyn Fn(InstallProgress) + Send + Sync),
}

/// A glibc release: `major.minor`, or `major.minor.patch`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct GlibcVersion(Vec<u32>);

impl GlibcVersion {
    /// Two or three dot-separated decimal numbers; anything else is `None`.
    #[cfg_attr(
        not(any(
            all(test, feature = "runtime-plugin-trust"),
            all(target_os = "linux", target_env = "gnu")
        )),
        allow(dead_code)
    )]
    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut parts = text
            .split('.')
            .map(|part| {
                (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
                    .then(|| part.parse::<u32>().ok())
                    .flatten()
            })
            .collect::<Option<Vec<u32>>>()?;
        if !(2..=3).contains(&parts.len()) {
            return None;
        }
        // 2.28.0 is 2.28.
        if parts.len() == 3 && parts[2] == 0 {
            parts.pop();
        }
        Some(Self(parts))
    }
}

impl std::fmt::Display for GlibcVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let parts: Vec<String> = self.0.iter().map(u32::to_string).collect();
        f.write_str(&parts.join("."))
    }
}

/// The glibc Scryer runs on, read from the loaded C library itself; no
/// file is read. `None` when the version text is not one [`GlibcVersion`]
/// reads.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub(super) fn host_glibc_version() -> Option<GlibcVersion> {
    // SAFETY: gnu_get_libc_version returns a pointer to a static,
    // NUL-terminated string that lives as long as the process.
    let text = unsafe { std::ffi::CStr::from_ptr(libc::gnu_get_libc_version()) };
    GlibcVersion::parse(text.to_str().ok()?)
}

/// Only Linux builds with glibc have a glibc to check.
#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub(super) fn host_glibc_version() -> Option<GlibcVersion> {
    None
}

/// Create a managed folder when it is missing.
pub(super) async fn ensure_dir(reasons: &InstallReasons, dir: &Path) -> AppResult<()> {
    Disk::process()
        .create_dir(dir.to_path_buf(), Parents::Create)
        .await
        .map_err(|error| refused(reasons.install_write_failed, error.to_string()))
}

/// Remove what Scryer left in `product`'s managed folder: staging files,
/// and every installed release but `keep`. Only regular files with the
/// exact names Scryer builds are removed; anything else, a link or a folder
/// included, stays. A release kept in its own folder (the worker's) has the
/// names Scryer put there removed, then the folder itself only once it is
/// empty, so anything else in it keeps the folder too. A file that cannot
/// be removed now (a binary still running on Windows) is tried again by the
/// next sweep.
pub(super) async fn sweep_leftovers(product: Product, dir: &Path, keep: Option<&ReleaseVersion>) {
    let disk = Disk::process();
    let listed = match disk.list(dir.to_path_buf()).await {
        Ok(listed) => listed,
        // Nothing was ever installed here: nothing to sweep.
        Err(error) if error.reason() == crate::disk::reason::DISK_PATH_MISSING => return,
        Err(error) => {
            warn!(dir = %dir.display(), error = %error, "could not list a managed install folder");
            return;
        }
    };
    let file_names: Vec<String> = listed
        .iter()
        .filter_map(|entry| entry.path.file_name()?.to_str().map(str::to_string))
        .collect();
    let names: Vec<std::ffi::OsString> = file_names
        .iter()
        .filter(|name| is_leftover(product, name, keep))
        .map(Into::into)
        .collect();
    if !names.is_empty() {
        remove_files(dir, names).await;
    }
    for name in &file_names {
        let Some(version) = folder_version(product, name) else {
            continue;
        };
        let folder = dir.join(name);
        let stale = keep != Some(&version);
        let inside = match disk.list(folder.clone()).await {
            Ok(inside) => inside,
            Err(error) => {
                warn!(dir = %folder.display(), error = %error, "could not list a managed release folder");
                continue;
            }
        };
        let ours = managed_file_names(product);
        let names: Vec<std::ffi::OsString> = inside
            .iter()
            .filter_map(|entry| entry.path.file_name()?.to_str())
            .filter(|name| is_staging_name(name) || (stale && ours.iter().any(|ours| ours == name)))
            .map(Into::into)
            .collect();
        let held = remove_files(&folder, names).await;
        if stale && held {
            match disk
                .remove(folder.clone(), crate::disk::Remove::EmptyDir)
                .await
            {
                Ok(_) => info!(dir = %folder.display(), "removed a replaced managed release"),
                Err(error) => {
                    warn!(dir = %folder.display(), error = %error, "kept a replaced managed release folder that is not empty");
                }
            }
        }
    }
}

/// Remove the regular files `names` from `dir`, never through a link at
/// `dir`. Whether `dir` was held as a folder: `false` for a link or
/// anything else there, which is then left alone.
async fn remove_files(dir: &Path, names: Vec<std::ffi::OsString>) -> bool {
    let disk = Disk::process();
    if names.is_empty() {
        // Nothing to remove; whether it is a folder is still asked, so a
        // link is never taken for an empty folder.
        let held_dir = dir.to_path_buf();
        return matches!(
            tokio::task::spawn_blocking(move || {
                disk.remove_files_in_folder_unfollowed_blocking(&held_dir, &[])
            })
            .await,
            Ok(FolderFilesRemoval::Held(_))
        );
    }
    let held_dir = dir.to_path_buf();
    let asked = names.clone();
    let removal = tokio::task::spawn_blocking(move || {
        disk.remove_files_in_folder_unfollowed_blocking(&held_dir, &asked)
    })
    .await;
    match removal {
        Ok(FolderFilesRemoval::Held(outcomes)) => {
            for (name, outcome) in names.iter().zip(outcomes) {
                match outcome {
                    FileInFolderRemoval::Removed => {
                        info!(file = ?name, "removed a leftover managed install file");
                    }
                    FileInFolderRemoval::AlreadyAbsent | FileInFolderRemoval::Kept(_) => {}
                    FileInFolderRemoval::Failed(error) => {
                        warn!(file = ?name, error = %error, "could not remove a leftover managed install file");
                    }
                }
            }
            true
        }
        Ok(other) => {
            warn!(dir = %dir.display(), outcome = ?other, "a managed install folder could not be held to remove leftovers");
            false
        }
        Err(error) => {
            warn!(error = %error, "a managed install sweep did not finish");
            false
        }
    }
}

/// Install the release `request` names and return the binary's path. Every
/// check passes before the binary takes its final name; a failure leaves
/// nothing behind but what the next sweep removes.
#[cfg(feature = "runtime-plugin-trust")]
pub(super) async fn install_release(request: InstallRequest<'_>) -> AppResult<PathBuf> {
    super::archive::install_release(request).await
}

/// Without the shared verifier compiled in, nothing can be installed.
#[cfg(not(feature = "runtime-plugin-trust"))]
pub(super) async fn install_release(request: InstallRequest<'_>) -> AppResult<PathBuf> {
    Err(refused(
        request
            .version
            .product()
            .reasons()
            .verification_not_compiled,
        "release verification is not compiled into this build",
    ))
}

/// The reason a failed signature check is reported under.
#[cfg_attr(not(feature = "runtime-plugin-trust"), allow(dead_code))]
pub(super) fn signature_failure(reasons: &InstallReasons, error: AppError) -> AppError {
    if error
        .validation_reason()
        .and_then(crate::PluginReason::parse)
        == Some(crate::PluginReason::SignatureVerificationNotCompiledIntoTarget)
    {
        return refused(
            reasons.verification_not_compiled,
            "release verification is not compiled into this build",
        );
    }
    refused(
        reasons.release_signature_invalid,
        format!("the release manifest's signature was refused: {error}"),
    )
}
