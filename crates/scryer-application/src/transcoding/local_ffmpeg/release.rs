//! The scryer-ffmpeg release Scryer installs, and everything that names it.
//!
//! Scryer installs only the scryer-ffmpeg fork, from that repository's GitHub
//! releases. To point Scryer at another release, change [`DEFAULT_VERSION`]:
//! the tag, the download URLs and the signer identity are all derived from a
//! version by the functions here, and no other file spells one.

use std::cmp::Ordering;
use std::fmt;

use crate::plugins::catalog::RequiredSigner;

/// The repository whose releases carry the managed ffmpeg.
pub const REPOSITORY: &str = "scryer-media/scryer-ffmpeg";
/// The workflow that signs a release's manifest, keyless, at the release's tag.
pub const WORKFLOW: &str = ".github/workflows/scryer-release.yml";
/// The OIDC issuer of that signature. The shared verifier accepts GitHub
/// Actions' issuer only, which is this one.
pub const OIDC_ISSUER: &str = "https://token.actions.githubusercontent.com";
/// The schema a release manifest declares.
pub const MANIFEST_SCHEMA: &str = "scryer.ffmpeg.release.v1";
/// The release an install takes, and the oldest an update offers.
pub const DEFAULT_VERSION: &str = "9.1-scryer.3";

/// The manifest asset of a release.
const MANIFEST_ASSET: &str = "scryer-ffmpeg.json";
/// The Sigstore bundle over the manifest.
const BUNDLE_ASSET: &str = "scryer-ffmpeg.json.sigstore.json";

/// Points the releases at a local mock, for tests and development builds
/// only. It is not an operator setting.
pub const RELEASE_URL_ENV: &str = "SCRYER_MANAGED_FFMPEG_RELEASE_URL";

/// A release version, `<base>-scryer.<n>`: the upstream ffmpeg release, then
/// the fork's own count on it. Only digits and dots in the base, so a version
/// is always safe in a file name and a URL.
#[derive(Clone, Debug)]
pub struct ForkVersion {
    base: Vec<u32>,
    fork: u32,
    text: String,
}

/// The longest version accepted.
const MAX_VERSION_LEN: usize = 48;

impl ForkVersion {
    pub fn parse(value: &str) -> Option<Self> {
        if value.len() > MAX_VERSION_LEN {
            return None;
        }
        let (base, fork) = value.split_once("-scryer.")?;
        let number = |part: &str| {
            (!part.is_empty()
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part == "0" || !part.starts_with('0')))
            .then(|| part.parse::<u32>().ok())
            .flatten()
        };
        let base = base.split('.').map(number).collect::<Option<Vec<_>>>()?;
        if base.is_empty() || base.len() > 4 {
            return None;
        }
        Some(Self {
            base,
            fork: number(fork)?,
            text: value.to_string(),
        })
    }

    /// The version as the release spells it.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The release's git tag.
    pub fn tag(&self) -> String {
        format!("n{}", self.text)
    }

    /// The release a tag names.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::parse(tag.trim().strip_prefix('n')?)
    }

    /// The only identity whose signature over this release's manifest is
    /// accepted: [`WORKFLOW`] in [`REPOSITORY`] at this release's tag.
    pub fn signer(&self) -> RequiredSigner {
        RequiredSigner {
            github_repository: REPOSITORY.to_string(),
            github_workflow: Some(WORKFLOW.to_string()),
            github_ref: Some(format!("refs/tags/{}", self.tag())),
        }
    }

    /// The archive of this release for `target`.
    pub fn archive_name(&self, target: &str) -> String {
        format!("scryer-ffmpeg-{}-{target}.tar.zst", self.text)
    }
}

impl Ord for ForkVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        let width = self.base.len().max(other.base.len());
        let part = |version: &Self, at: usize| version.base.get(at).copied().unwrap_or(0);
        (0..width)
            .map(|at| part(self, at).cmp(&part(other, at)))
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
            .then(self.fork.cmp(&other.fork))
    }
}

impl PartialEq for ForkVersion {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for ForkVersion {}

impl PartialOrd for ForkVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ForkVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// The release an install takes.
pub fn default_version() -> ForkVersion {
    ForkVersion::parse(DEFAULT_VERSION).expect("the default release is a fork version")
}

/// The manifest target of this build's platform; `None` where no build of
/// the fork is made (Intel macOS, musl, and the rest). A target this returns
/// may still be missing from a release's manifest.
pub fn this_target() -> Option<&'static str> {
    if cfg!(all(
        target_os = "linux",
        target_env = "gnu",
        target_arch = "x86_64"
    )) {
        Some("linux-x86_64")
    } else if cfg!(all(
        target_os = "linux",
        target_env = "gnu",
        target_arch = "aarch64"
    )) {
        Some("linux-aarch64")
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-aarch64")
    } else {
        None
    }
}

/// Where the releases are read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSource {
    /// Assets are under `<download_base>/<tag>/<asset>`.
    download_base: String,
    /// The GitHub "latest release" answer for the repository.
    latest_url: String,
}

impl ReleaseSource {
    /// The repository's GitHub releases.
    pub fn github() -> Self {
        Self {
            download_base: format!("https://github.com/{REPOSITORY}/releases/download"),
            latest_url: format!("https://api.github.com/repos/{REPOSITORY}/releases/latest"),
        }
    }

    /// A mock at `base`: assets under `<base>/download/<tag>/<asset>`, and the
    /// latest release answered at `<base>/latest`.
    pub fn at(base: &str) -> Self {
        let base = base.trim_end_matches('/');
        Self {
            download_base: format!("{base}/download"),
            latest_url: format!("{base}/latest"),
        }
    }

    /// This source with the latest release answered at `url`, for tests that
    /// hold the lookup apart from the downloads.
    #[cfg(test)]
    pub fn with_latest_url(mut self, url: impl Into<String>) -> Self {
        self.latest_url = url.into();
        self
    }

    /// [`Self::github`], unless [`RELEASE_URL_ENV`] names a mock.
    pub fn from_env() -> Self {
        std::env::var(RELEASE_URL_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .map_or_else(Self::github, |base| Self::at(&base))
    }

    fn asset_url(&self, version: &ForkVersion, asset: &str) -> String {
        format!("{}/{}/{asset}", self.download_base, version.tag())
    }

    pub fn manifest_url(&self, version: &ForkVersion) -> String {
        self.asset_url(version, MANIFEST_ASSET)
    }

    pub fn bundle_url(&self, version: &ForkVersion) -> String {
        self.asset_url(version, BUNDLE_ASSET)
    }

    pub fn archive_url(&self, version: &ForkVersion, target: &str) -> String {
        self.asset_url(version, &version.archive_name(target))
    }

    pub fn latest_url(&self) -> &str {
        &self.latest_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_release_derives_its_tag_urls_and_signer() {
        let version = default_version();
        assert_eq!(version.tag(), "n9.1-scryer.3");
        let source = ReleaseSource::github();
        assert_eq!(
            source.manifest_url(&version),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.3/scryer-ffmpeg.json"
        );
        assert_eq!(
            source.bundle_url(&version),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.3/scryer-ffmpeg.json.sigstore.json"
        );
        assert_eq!(
            source.archive_url(&version, "linux-x86_64"),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.3/scryer-ffmpeg-9.1-scryer.3-linux-x86_64.tar.zst"
        );
        assert_eq!(
            source.latest_url(),
            "https://api.github.com/repos/scryer-media/scryer-ffmpeg/releases/latest"
        );
        let signer = version.signer();
        assert_eq!(signer.github_repository, "scryer-media/scryer-ffmpeg");
        assert_eq!(
            format!(
                "https://github.com/{}/{}@{}",
                signer.github_repository,
                signer.github_workflow.as_deref().unwrap(),
                signer.github_ref.as_deref().unwrap()
            ),
            "https://github.com/scryer-media/scryer-ffmpeg/.github/workflows/scryer-release.yml@refs/tags/n9.1-scryer.3"
        );
    }

    #[test]
    fn versions_parse_strictly_and_order_by_base_then_fork() {
        for refused in [
            "9.1",
            "9.1-scryer.",
            "9.1-scryer.x",
            "9.1-scryer.03",
            "09.1-scryer.3",
            "9..1-scryer.3",
            "9.1-scryer.3/..",
            "../9.1-scryer.3",
            "9.1-SCRYER.3",
            "",
        ] {
            assert!(ForkVersion::parse(refused).is_none(), "{refused}");
        }
        let v = |text: &str| ForkVersion::parse(text).unwrap();
        assert!(v("9.1-scryer.3") < v("9.1-scryer.4"));
        assert!(v("9.1-scryer.10") > v("9.1-scryer.9"));
        assert!(v("9.1-scryer.9") < v("9.1.1-scryer.0"));
        assert!(v("9.1-scryer.9") < v("10.0-scryer.1"));
        assert_eq!(v("9.1-scryer.3").cmp(&v("9.1.0-scryer.3")), Ordering::Equal);
        assert_eq!(
            ForkVersion::from_tag("n9.1-scryer.4"),
            Some(v("9.1-scryer.4"))
        );
        assert_eq!(ForkVersion::from_tag("9.1-scryer.4"), None);
    }

    #[test]
    fn a_mock_source_serves_every_asset_under_its_base() {
        let source = ReleaseSource::at("http://127.0.0.1:9/");
        let version = default_version();
        assert_eq!(
            source.manifest_url(&version),
            "http://127.0.0.1:9/download/n9.1-scryer.3/scryer-ffmpeg.json"
        );
        assert_eq!(source.latest_url(), "http://127.0.0.1:9/latest");
    }
}
