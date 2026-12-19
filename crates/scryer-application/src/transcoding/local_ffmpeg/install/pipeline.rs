//! One install of a release into the managed folder, and the sweep of what
//! Scryer left there.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use tracing::{info, warn};

use super::super::refusal;
use super::super::release::{ForkVersion, ReleaseSource};
use super::{InstallProgress, is_leftover, refused};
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
    pub version: &'a ForkVersion,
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

/// Create the managed folder when it is missing.
pub(super) async fn ensure_dir(dir: &Path) -> AppResult<()> {
    Disk::process()
        .create_dir(dir.to_path_buf(), Parents::Create)
        .await
        .map_err(|error| refused(refusal::INSTALL_WRITE_FAILED, error.to_string()))
}

/// Remove what Scryer left in the managed folder: staging files, and every
/// managed binary but `keep`. Only regular files with those exact names
/// are removed; anything else, a link or a folder included, stays. A file
/// that cannot be removed now (a binary still running on Windows) is tried
/// again by the next sweep.
pub(super) async fn sweep_leftovers(dir: &Path, keep: Option<String>) {
    let disk = Disk::process();
    let listed = match disk.list(dir.to_path_buf()).await {
        Ok(listed) => listed,
        Err(error) => {
            warn!(dir = %dir.display(), error = %error, "could not list the managed ffmpeg folder");
            return;
        }
    };
    let names: Vec<std::ffi::OsString> = listed
        .iter()
        .filter_map(|entry| entry.path.file_name())
        .filter(|name| {
            name.to_str()
                .is_some_and(|name| is_leftover(name, keep.as_deref()))
        })
        .map(ToOwned::to_owned)
        .collect();
    if names.is_empty() {
        return;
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
                        info!(file = ?name, "removed a leftover managed ffmpeg file");
                    }
                    FileInFolderRemoval::AlreadyAbsent | FileInFolderRemoval::Kept(_) => {}
                    FileInFolderRemoval::Failed(error) => {
                        warn!(file = ?name, error = %error, "could not remove a leftover managed ffmpeg file");
                    }
                }
            }
        }
        Ok(other) => {
            warn!(dir = %dir.display(), outcome = ?other, "the managed ffmpeg folder could not be held to remove leftovers");
        }
        Err(error) => {
            warn!(error = %error, "the managed ffmpeg sweep did not finish");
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
pub(super) async fn install_release(_request: InstallRequest<'_>) -> AppResult<PathBuf> {
    Err(refused(
        refusal::VERIFICATION_NOT_COMPILED,
        "release verification is not compiled into this build",
    ))
}

/// The reason a failed signature check is reported under.
#[cfg_attr(not(feature = "runtime-plugin-trust"), allow(dead_code))]
pub(super) fn signature_failure(error: AppError) -> AppError {
    if error.validation_reason()
        == Some(crate::error_reasons::plugins::SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET)
    {
        return refused(
            refusal::VERIFICATION_NOT_COMPILED,
            "release verification is not compiled into this build",
        );
    }
    refused(
        refusal::RELEASE_SIGNATURE_INVALID,
        format!("the release manifest's signature was refused: {error}"),
    )
}
