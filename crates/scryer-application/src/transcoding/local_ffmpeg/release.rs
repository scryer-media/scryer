//! The releases Scryer installs on its own machine, and everything that
//! names them.
//!
//! Two products are installed the same way: the scryer-ffmpeg fork, and the
//! transcode worker that runs it, each from its own repository's GitHub
//! releases. To point Scryer at another release of either, change its
//! default version: the tag, the download URLs and the signer identity are
//! all derived from a version by the functions here, and no other file
//! spells one.

use std::cmp::Ordering;
use std::fmt;

use super::refusal::{self, InstallReasons};
use crate::plugins::catalog::RequiredSigner;

/// The OIDC issuer of a release's signature. The shared verifier accepts
/// GitHub Actions' issuer only, which is this one.
pub const OIDC_ISSUER: &str = "https://token.actions.githubusercontent.com";

/// The ffmpeg release an install takes, and the oldest an update offers.
pub const FFMPEG_DEFAULT_VERSION: &str = "9.1-scryer.7";
/// The worker release an install takes, and the oldest an update offers: the
/// release whose link crates Scryer is built against.
pub const WORKER_DEFAULT_VERSION: &str = "0.2.7";

/// The longest version accepted.
const MAX_VERSION_LEN: usize = 48;

/// A program Scryer installs and keeps up to date on its own machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Product {
    /// The scryer-ffmpeg fork the local worker runs.
    Ffmpeg,
    /// The transcode worker, with its disc-reading helpers beside it.
    Worker,
}

impl Product {
    /// Everything "Transcode on this machine" needs installed.
    pub const ALL: [Self; 2] = [Self::Ffmpeg, Self::Worker];

    /// The repository whose releases carry the product.
    pub const fn repository(self) -> &'static str {
        match self {
            Self::Ffmpeg => "scryer-media/scryer-ffmpeg",
            Self::Worker => "scryer-media/scryer-transcode",
        }
    }

    /// The workflow that signs a release's manifest, keyless, at the
    /// release's tag.
    pub const fn workflow(self) -> &'static str {
        match self {
            Self::Ffmpeg => ".github/workflows/scryer-release.yml",
            Self::Worker => ".github/workflows/release.yml",
        }
    }

    /// The schema a release manifest declares.
    pub const fn manifest_schema(self) -> &'static str {
        match self {
            Self::Ffmpeg => "scryer.ffmpeg.release.v1",
            Self::Worker => "scryer.transcode.worker.release.v1",
        }
    }

    /// The manifest asset of a release.
    const fn manifest_asset(self) -> &'static str {
        match self {
            Self::Ffmpeg => "scryer-ffmpeg.json",
            Self::Worker => "scryer-transcode-worker.json",
        }
    }

    /// The Sigstore bundle over the manifest.
    const fn bundle_asset(self) -> &'static str {
        match self {
            Self::Ffmpeg => "scryer-ffmpeg.json.sigstore.json",
            Self::Worker => "scryer-transcode-worker.json.sigstore.json",
        }
    }

    /// Points the releases at a local mock, for tests and development builds
    /// only. It is not an operator setting.
    pub const fn release_url_env(self) -> &'static str {
        match self {
            Self::Ffmpeg => "SCRYER_MANAGED_FFMPEG_RELEASE_URL",
            Self::Worker => "SCRYER_MANAGED_TRANSCODE_WORKER_RELEASE_URL",
        }
    }

    /// What a release's tag puts before its version.
    const fn tag_prefix(self) -> &'static str {
        match self {
            Self::Ffmpeg => "n",
            Self::Worker => "v",
        }
    }

    /// What an archive's name starts with.
    const fn archive_stem(self) -> &'static str {
        match self {
            Self::Ffmpeg => "scryer-ffmpeg",
            Self::Worker => "scryer-transcode-worker",
        }
    }

    /// What the product is called in logs, sentences and rate-limit scopes.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ffmpeg => "Scryer's ffmpeg",
            Self::Worker => "Scryer's transcode worker",
        }
    }

    /// The refusals an install, update or check of the product raises.
    pub const fn reasons(self) -> &'static InstallReasons {
        match self {
            Self::Ffmpeg => &refusal::FFMPEG_INSTALL,
            Self::Worker => &refusal::worker::INSTALL,
        }
    }

    /// The default version's text.
    pub const fn default_version_text(self) -> &'static str {
        match self {
            Self::Ffmpeg => FFMPEG_DEFAULT_VERSION,
            Self::Worker => WORKER_DEFAULT_VERSION,
        }
    }

    /// The release an install takes.
    pub fn default_version(self) -> ReleaseVersion {
        self.parse(self.default_version_text())
            .expect("a product's default release is one of its versions")
    }

    /// A version of this product, as its releases spell one: for ffmpeg
    /// `<base>-scryer.<n>`, the upstream release then the fork's own count on
    /// it; for the worker `<major>.<minor>.<patch>`. Only digits and dots
    /// (and the fork's `-scryer.`), so a version is always safe in a file
    /// name and a URL.
    pub fn parse(self, value: &str) -> Option<ReleaseVersion> {
        if value.len() > MAX_VERSION_LEN {
            return None;
        }
        let number = |part: &str| {
            (!part.is_empty()
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part == "0" || !part.starts_with('0')))
            .then(|| part.parse::<u32>().ok())
            .flatten()
        };
        let (base, fork) = match self {
            Self::Ffmpeg => {
                let (base, fork) = value.split_once("-scryer.")?;
                (base, Some(number(fork)?))
            }
            Self::Worker => (value, None),
        };
        let base = base.split('.').map(number).collect::<Option<Vec<_>>>()?;
        let parts_allowed = match self {
            Self::Ffmpeg => 1..=4,
            Self::Worker => 3..=3,
        };
        if !parts_allowed.contains(&base.len()) {
            return None;
        }
        Some(ReleaseVersion {
            product: self,
            base,
            fork,
            text: value.to_string(),
        })
    }

    /// The release a tag names.
    pub fn from_tag(self, tag: &str) -> Option<ReleaseVersion> {
        self.parse(tag.trim().strip_prefix(self.tag_prefix())?)
    }

    /// [`Self::from_tag`] as a plain function, for the latest-release lookup.
    pub fn tag_parser(self) -> fn(&str) -> Option<ReleaseVersion> {
        match self {
            Self::Ffmpeg => |tag| Self::Ffmpeg.from_tag(tag),
            Self::Worker => |tag| Self::Worker.from_tag(tag),
        }
    }

    /// The manifest target of this build's platform; `None` where no build of
    /// the product is made. A target this returns may still be missing from
    /// a release's manifest.
    pub fn this_target(self) -> Option<&'static str> {
        match self {
            // The fork is built against glibc on Linux, and not for Intel
            // macOS or Windows on Arm.
            Self::Ffmpeg => {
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
            // The worker's releases name targets by Rust target triple, and
            // build Linux static with musl, so it runs with any libc.
            Self::Worker => {
                if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
                    Some("x86_64-unknown-linux-musl")
                } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
                    Some("aarch64-unknown-linux-musl")
                } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
                    Some("x86_64-pc-windows-msvc")
                } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
                    Some("aarch64-pc-windows-msvc")
                } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
                    Some("aarch64-apple-darwin")
                } else {
                    None
                }
            }
        }
    }

    /// How a release's archives are compressed: the fork's are `.tar.zst`,
    /// the worker's `.tar.gz`.
    pub const fn archive_format(self) -> ArchiveFormat {
        match self {
            Self::Ffmpeg => ArchiveFormat::TarZstd,
            Self::Worker => ArchiveFormat::TarGzip,
        }
    }

    /// The programs a release's archive must carry beside the product's
    /// binary on `os`, installed in the same folder under their own names:
    /// the worker finds its disc-reading helpers beside its own executable.
    pub const fn helpers(self, os: TargetOs) -> &'static [Helper] {
        match (self, os) {
            (Self::Ffmpeg, _) => &[],
            (Self::Worker, TargetOs::Linux) => &[Helper::FreeMkv, Helper::MakeMkv],
            // Only the Linux archives carry the MakeMKV helper.
            (Self::Worker, TargetOs::MacOs | TargetOs::Windows) => &[Helper::FreeMkv],
        }
    }

    /// The disc key files a release's archive may carry beside the product's
    /// binary, installed in the same folder under their own names. The
    /// signed manifest does not list them, and a release may have none.
    pub const fn key_files(self) -> &'static [KeyFile] {
        match self {
            Self::Ffmpeg => &[],
            Self::Worker => &[KeyFile::Keys, KeyFile::Source],
        }
    }
}

/// An operating system releases are made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetOs {
    Linux,
    MacOs,
    Windows,
}

impl TargetOs {
    /// The one this build runs on. Where no release is made for
    /// ([`Product::this_target`]) nothing is installed, so it says nothing.
    pub const HOST: Self = if cfg!(windows) {
        Self::Windows
    } else if cfg!(target_os = "macos") {
        Self::MacOs
    } else {
        Self::Linux
    };
}

/// A program the worker runs from beside its own executable to read discs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helper {
    /// Reads with the FreeMKV code built into it.
    FreeMkv,
    /// Reads with MakeMKV. Linux archives only.
    MakeMkv,
}

impl Helper {
    /// The file name the worker looks for.
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::FreeMkv if cfg!(windows) => "scryer-optical-freemkv.exe",
            Self::FreeMkv => "scryer-optical-freemkv",
            Self::MakeMkv => "scryer-optical-makemkv",
        }
    }
}

/// A file of FindVUK's community disc keys. The worker looks for it beside
/// its own executable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyFile {
    /// The keys, which FreeMKV is given after the operator's own.
    Keys,
    /// Where the keys are from, and their date.
    Source,
}

impl KeyFile {
    /// The file name the worker looks for.
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Keys => "findvuk-keydb.cfg",
            Self::Source => "findvuk-keydb.txt",
        }
    }
}

/// How a release archive is compressed. Both are tar archives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveFormat {
    TarZstd,
    TarGzip,
}

impl ArchiveFormat {
    const fn extension(self) -> &'static str {
        match self {
            Self::TarZstd => "tar.zst",
            Self::TarGzip => "tar.gz",
        }
    }
}

/// A release version of one [`Product`].
#[derive(Clone, Debug)]
pub struct ReleaseVersion {
    product: Product,
    base: Vec<u32>,
    fork: Option<u32>,
    text: String,
}

impl ReleaseVersion {
    pub fn product(&self) -> Product {
        self.product
    }

    /// Whether it is an ffmpeg at the level disc and menu work needs. The
    /// release's own count is the level its version line reports.
    pub fn does_disc_and_menu_work(&self) -> bool {
        match self.product {
            Product::Ffmpeg => scryer_transcode_command::ForkLevel::DISC_AND_MENU_WORK
                .reached_by(self.fork.map(scryer_transcode_command::ForkLevel)),
            Product::Worker => false,
        }
    }

    /// The version as the release spells it.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The release's git tag.
    pub fn tag(&self) -> String {
        format!("{}{}", self.product.tag_prefix(), self.text)
    }

    /// The only identity whose signature over this release's manifest is
    /// accepted: the product's workflow in its repository at this release's
    /// tag.
    pub fn signer(&self) -> RequiredSigner {
        RequiredSigner {
            github_repository: self.product.repository().to_string(),
            github_workflow: Some(self.product.workflow().to_string()),
            github_ref: Some(format!("refs/tags/{}", self.tag())),
        }
    }

    /// The archive of this release for `target`.
    pub fn archive_name(&self, target: &str) -> String {
        format!(
            "{}-{}-{target}.{}",
            self.product.archive_stem(),
            self.text,
            self.product.archive_format().extension()
        )
    }
}

impl Ord for ReleaseVersion {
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

impl PartialEq for ReleaseVersion {
    fn eq(&self, other: &Self) -> bool {
        self.product == other.product && self.cmp(other).is_eq()
    }
}

impl Eq for ReleaseVersion {}

impl PartialOrd for ReleaseVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ReleaseVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Where a product's releases are read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSource {
    /// Assets are under `<download_base>/<tag>/<asset>`.
    download_base: String,
    /// The GitHub "latest release" answer for the repository.
    latest_url: String,
}

impl ReleaseSource {
    /// The product's repository's GitHub releases.
    pub fn github(product: Product) -> Self {
        let repository = product.repository();
        Self {
            download_base: format!("https://github.com/{repository}/releases/download"),
            latest_url: format!("https://api.github.com/repos/{repository}/releases/latest"),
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

    /// [`Self::github`], unless the product's release URL variable names a
    /// mock.
    pub fn from_env(product: Product) -> Self {
        std::env::var(product.release_url_env())
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .map_or_else(|| Self::github(product), |base| Self::at(&base))
    }

    fn asset_url(&self, version: &ReleaseVersion, asset: &str) -> String {
        format!("{}/{}/{asset}", self.download_base, version.tag())
    }

    pub fn manifest_url(&self, version: &ReleaseVersion) -> String {
        self.asset_url(version, version.product().manifest_asset())
    }

    pub fn bundle_url(&self, version: &ReleaseVersion) -> String {
        self.asset_url(version, version.product().bundle_asset())
    }

    pub fn archive_url(&self, version: &ReleaseVersion, target: &str) -> String {
        self.asset_url(version, &version.archive_name(target))
    }

    pub fn latest_url(&self) -> &str {
        &self.latest_url
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    #[test]
    fn the_default_release_derives_its_tag_urls_and_signer() {
        let version = Product::Ffmpeg.default_version();
        assert_eq!(version.tag(), "n9.1-scryer.7");
        assert!(version.does_disc_and_menu_work());
        let source = ReleaseSource::github(Product::Ffmpeg);
        assert_eq!(
            source.manifest_url(&version),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.7/scryer-ffmpeg.json"
        );
        assert_eq!(
            source.bundle_url(&version),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.7/scryer-ffmpeg.json.sigstore.json"
        );
        assert_eq!(
            source.archive_url(&version, "linux-x86_64"),
            "https://github.com/scryer-media/scryer-ffmpeg/releases/download/n9.1-scryer.7/scryer-ffmpeg-9.1-scryer.7-linux-x86_64.tar.zst"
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
            "https://github.com/scryer-media/scryer-ffmpeg/.github/workflows/scryer-release.yml@refs/tags/n9.1-scryer.7"
        );
    }

    #[test]
    fn the_default_worker_release_derives_its_tag_urls_and_signer() {
        let version = Product::Worker.default_version();
        assert_eq!(version.tag(), "v0.2.7");
        let source = ReleaseSource::github(Product::Worker);
        assert_eq!(
            source.manifest_url(&version),
            "https://github.com/scryer-media/scryer-transcode/releases/download/v0.2.7/scryer-transcode-worker.json"
        );
        assert_eq!(
            source.bundle_url(&version),
            "https://github.com/scryer-media/scryer-transcode/releases/download/v0.2.7/scryer-transcode-worker.json.sigstore.json"
        );
        assert_eq!(
            source.archive_url(&version, "x86_64-unknown-linux-musl"),
            "https://github.com/scryer-media/scryer-transcode/releases/download/v0.2.7/scryer-transcode-worker-0.2.7-x86_64-unknown-linux-musl.tar.gz"
        );
        assert_eq!(
            source.latest_url(),
            "https://api.github.com/repos/scryer-media/scryer-transcode/releases/latest"
        );
        let signer = version.signer();
        assert_eq!(
            format!(
                "https://github.com/{}/{}@{}",
                signer.github_repository,
                signer.github_workflow.as_deref().unwrap(),
                signer.github_ref.as_deref().unwrap()
            ),
            "https://github.com/scryer-media/scryer-transcode/.github/workflows/release.yml@refs/tags/v0.2.7"
        );
    }

    /// Only the worker's Linux archives carry the MakeMKV helper.
    #[test]
    fn the_worker_needs_the_makemkv_helper_on_linux_only() {
        for os in [TargetOs::Linux, TargetOs::MacOs, TargetOs::Windows] {
            let helpers = Product::Worker.helpers(os);
            assert!(helpers.contains(&Helper::FreeMkv), "{os:?}");
            assert_eq!(
                helpers.contains(&Helper::MakeMkv),
                os == TargetOs::Linux,
                "{os:?}"
            );
            assert!(Product::Ffmpeg.helpers(os).is_empty(), "{os:?}");
        }
    }

    #[test]
    fn versions_parse_strictly_and_order_by_base_then_fork() {
        let ffmpeg = |text: &str| Product::Ffmpeg.parse(text);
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
            assert!(ffmpeg(refused).is_none(), "{refused}");
        }
        let v = |text: &str| ffmpeg(text).unwrap();
        assert!(v("9.1-scryer.3") < v("9.1-scryer.4"));
        assert!(v("9.1-scryer.10") > v("9.1-scryer.9"));
        assert!(v("9.1-scryer.9") < v("9.1.1-scryer.0"));
        assert!(v("9.1-scryer.9") < v("10.0-scryer.1"));
        assert_eq!(v("9.1-scryer.3").cmp(&v("9.1.0-scryer.3")), Ordering::Equal);
        assert_eq!(
            Product::Ffmpeg.from_tag("n9.1-scryer.4"),
            Some(v("9.1-scryer.4"))
        );
        assert_eq!(Product::Ffmpeg.from_tag("9.1-scryer.4"), None);
    }

    #[test]
    fn worker_versions_are_plain_three_part_releases() {
        let worker = |text: &str| Product::Worker.parse(text);
        for refused in [
            "0.2",
            "0.2.4.1",
            "0.2.04",
            "v0.2.4",
            "0.2.4-rc.1",
            "0.2.4+build",
            "0.2.4-scryer.1",
            "../0.2.4",
            "",
        ] {
            assert!(worker(refused).is_none(), "{refused}");
        }
        let v = |text: &str| worker(text).unwrap();
        assert!(v("0.2.4") < v("0.2.10"));
        assert!(v("0.2.10") < v("0.3.0"));
        assert_eq!(Product::Worker.from_tag("v0.3.1"), Some(v("0.3.1")));
        assert_eq!(Product::Worker.from_tag("n0.3.1"), None);
        assert_eq!((Product::Worker.tag_parser())("v0.3.1"), Some(v("0.3.1")));
        // A version of one product is never another's.
        assert_ne!(
            Product::Worker.parse("9.1.0"),
            Product::Ffmpeg.parse("9.1.0-scryer.0")
        );
    }

    #[test]
    fn a_mock_source_serves_every_asset_under_its_base() {
        let source = ReleaseSource::at("http://127.0.0.1:9/");
        let version = Product::Ffmpeg.default_version();
        assert_eq!(
            source.manifest_url(&version),
            "http://127.0.0.1:9/download/n9.1-scryer.7/scryer-ffmpeg.json"
        );
        assert_eq!(source.latest_url(), "http://127.0.0.1:9/latest");
    }
}
