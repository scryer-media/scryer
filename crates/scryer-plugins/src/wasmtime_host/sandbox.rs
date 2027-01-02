//! WASI sandbox and store limits for the component hosts.
//!
//! Per invocation: a memory cap enforced by a tracking `ResourceLimiter`, and a
//! WASI context whose only authority is the spec's preopened directories plus a
//! private rw scratch dir (`TMPDIR`). Stdio is host-owned and captured for
//! diagnostics — never inherited. No network, no env beyond `TMPDIR`.

use scryer_application::disk::{Disk, FolderPin, PinnedFolder, PinnedOpen, ScratchDir};
use scryer_application::{AppError, AppResult};
use wasmtime_wasi::{FsPerms, WasiCtx};

use super::wasi::{self, CapturedOutput, WasiGenerations};
use crate::runtime_backing::{ClientFolderOrigin, PreopenSpec};

/// Provisional default memory cap for an archive instance: 1 GiB.
///
/// Open question: the real sizing driver is solid-RAR dictionaries;
/// a benchmark against the real fixture finalises this. Operator-overridable
/// via `PluginInstanceSpec::memory_max_bytes`.
pub(crate) const DEFAULT_ARCHIVE_MEMORY_CAP_BYTES: usize = 1024 * 1024 * 1024;

/// Default memory cap for one indexer component Store: 128 MiB.
///
/// An indexer guest holds at most one upstream HTTP body at a time, and the
/// host caps each body at 50 MiB (`DEFAULT_MAX_HTTP_RESPONSE_BYTES` in
/// `component_host`). Parsing a feed into results and serializing the response
/// costs roughly another body's worth, so ~100 MiB covers the worst legitimate
/// single page plus allocator slack; anything beyond that is accumulation, not
/// a page. The archive 1 GiB cap is sized for solid-RAR dictionaries and must
/// not be inherited by indexers: one Store is retained per configured indexer,
/// so a 1 GiB ceiling let three indexers grow a 4 GiB host into the OOM killer.
/// `SCRYER_INDEXER_PLUGIN_MEMORY_MAX_MIB` overrides it.
pub(crate) const DEFAULT_INDEXER_MEMORY_CAP_BYTES: usize = 128 * 1024 * 1024;

/// Default retention watermark for an indexer component Store: 32 MiB.
///
/// Wasm linear memory never shrinks, so a retained Store keeps its peak
/// resident for the life of the process. A Store whose linear memory exceeds
/// this after an invocation is dropped and re-instantiated on the next call;
/// instantiation from the pre-linked component costs milliseconds.
/// `SCRYER_INDEXER_PLUGIN_RETAIN_WATERMARK_MIB` overrides it.
pub(crate) const DEFAULT_INDEXER_RETAIN_WATERMARK_BYTES: usize = 32 * 1024 * 1024;

pub(crate) const INDEXER_MEMORY_CAP_ENV: &str = "SCRYER_INDEXER_PLUGIN_MEMORY_MAX_MIB";
const INDEXER_RETAIN_WATERMARK_ENV: &str = "SCRYER_INDEXER_PLUGIN_RETAIN_WATERMARK_MIB";

/// Memory bounds for indexer component Stores: the hard per-Store cap enforced
/// by [`HostLimits`] and the watermark above which the adapter releases a
/// retained Store after an invocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct IndexerMemoryPolicy {
    pub(crate) cap_bytes: usize,
    pub(crate) retain_watermark_bytes: usize,
}

impl Default for IndexerMemoryPolicy {
    fn default() -> Self {
        Self {
            cap_bytes: DEFAULT_INDEXER_MEMORY_CAP_BYTES,
            retain_watermark_bytes: DEFAULT_INDEXER_RETAIN_WATERMARK_BYTES,
        }
    }
}

impl IndexerMemoryPolicy {
    /// The process-wide policy, read once from the environment.
    pub(crate) fn from_env() -> Self {
        static POLICY: std::sync::OnceLock<IndexerMemoryPolicy> = std::sync::OnceLock::new();
        *POLICY.get_or_init(|| {
            Self::from_values(
                std::env::var(INDEXER_MEMORY_CAP_ENV).ok().as_deref(),
                std::env::var(INDEXER_RETAIN_WATERMARK_ENV).ok().as_deref(),
            )
        })
    }

    /// Parse MiB overrides; unset, empty, zero or malformed values keep the
    /// default. The watermark never exceeds the cap.
    pub(crate) fn from_values(cap_mib: Option<&str>, watermark_mib: Option<&str>) -> Self {
        let parse = |value: Option<&str>| {
            value
                .and_then(|value| value.trim().parse::<usize>().ok())
                .filter(|mib| *mib > 0)
                .and_then(|mib| mib.checked_mul(1024 * 1024))
        };
        let cap_bytes = parse(cap_mib).unwrap_or(DEFAULT_INDEXER_MEMORY_CAP_BYTES);
        let retain_watermark_bytes = parse(watermark_mib)
            .unwrap_or(DEFAULT_INDEXER_RETAIN_WATERMARK_BYTES)
            .min(cap_bytes);
        Self {
            cap_bytes,
            retain_watermark_bytes,
        }
    }
}

/// Table-element ceiling for an archive instance. The shipped guest never grows
/// its function table; a finite cap stops a buggy/hostile (still-signed) artifact
/// from allocating host memory via `table.grow` in a loop — the dimension a
/// memory-only cap leaves open.
pub(crate) const DEFAULT_ARCHIVE_TABLE_ELEMENTS: usize = 1_000_000;

/// Guest path (and `TMPDIR` value) for the per-invocation scratch dir used for
/// large-member spill.
pub(crate) const SCRATCH_GUEST_PATH: &str = "/tmp";

/// The program name every guest sees as `argv[0]`, whatever its family. Guests
/// can read it through WASI, so the value does not change.
const GUEST_ARGV0: &str = "scryer-archive-plugin";

/// `argv[1]` of a describe invocation. The host calls the world's `describe`
/// export; the argument only lets a guest see through WASI which kind of
/// invocation it is in, so the value does not change.
const DESCRIBE_ARG: &str = "describe";

/// stdout capacity (diagnostic only); a write past this bound traps and is
/// reported as a plugin failure.
const STDOUT_CAPACITY_BYTES: usize = 64 * 1024 * 1024;
/// stderr capacity (diagnostic only; the logged/attached portion is tailed).
const STDERR_CAPACITY_BYTES: usize = 4 * 1024 * 1024;

/// Memory-cap limiter that also records the first denial, so the error mapper
/// can attribute an OOM/limit trap to the resource limit rather than a generic
/// fault. A superset of `StoreLimits::memory_size`.
///
/// It also records how large the Store's linear memory got: wasmtime reports
/// every memory's creation (`current == 0`) and growth here, and linear memory
/// never shrinks, so the sum of granted growth is the Store's resident linear
/// memory and also its peak. The cap bounds that sum as well as each single
/// memory, so a component with several core memories cannot multiply it.
pub(crate) struct HostLimits {
    max_memory_bytes: usize,
    pub(crate) memory_denied: bool,
    /// Largest single linear memory granted.
    largest_memory_bytes: usize,
    /// Linear memory granted across every memory in the Store.
    resident_memory_bytes: usize,
}

impl HostLimits {
    pub(crate) fn new(max_memory_bytes: Option<usize>) -> Self {
        Self::with_cap(max_memory_bytes.unwrap_or(DEFAULT_ARCHIVE_MEMORY_CAP_BYTES))
    }

    pub(crate) fn with_cap(max_memory_bytes: usize) -> Self {
        Self {
            max_memory_bytes,
            memory_denied: false,
            largest_memory_bytes: 0,
            resident_memory_bytes: 0,
        }
    }

    pub(crate) const fn max_memory_bytes(&self) -> usize {
        self.max_memory_bytes
    }

    pub(crate) const fn largest_memory_bytes(&self) -> usize {
        self.largest_memory_bytes
    }

    pub(crate) const fn resident_memory_bytes(&self) -> usize {
        self.resident_memory_bytes
    }
}

impl wasmtime::ResourceLimiter for HostLimits {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        // The cap is per Store, not per memory: a component may instantiate
        // several core memories, and checking each on its own would let N of
        // them reach N times the cap. Deny growth that would take either one
        // memory or the Store's total past it.
        let growth = desired.saturating_sub(current);
        let projected_resident = self.resident_memory_bytes.saturating_add(growth);
        if desired > self.max_memory_bytes || projected_resident > self.max_memory_bytes {
            self.memory_denied = true;
            return Ok(false);
        }
        self.largest_memory_bytes = self.largest_memory_bytes.max(desired);
        self.resident_memory_bytes = projected_resident;
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(desired <= DEFAULT_ARCHIVE_TABLE_ELEMENTS)
    }
}

/// A built WASI context for one component invocation.
///
/// The request and the response travel through the world's `process` export, so
/// stdio is diagnostics only: stdin is empty
/// and stdout/stderr are captured for the failure message.
pub(crate) struct PreparedComponentSandbox {
    pub(crate) wasi: WasiCtx,
    pub(crate) stdout: CapturedOutput,
    pub(crate) stderr: CapturedOutput,
    /// Kept alive for the invocation; dropped (and removed) afterwards.
    pub(crate) _scratch: ScratchDir,
}

/// [`build_component_sandbox`] away from the async worker: creating the scratch
/// folder and opening the preopens are blocking filesystem calls.
pub(crate) async fn prepare_component_sandbox(
    generations: WasiGenerations,
    preopens: &[PreopenSpec],
) -> AppResult<PreparedComponentSandbox> {
    let preopens = preopens.to_vec();
    tokio::task::spawn_blocking(move || build_component_sandbox(generations, &preopens))
        .await
        .map_err(|error| {
            AppError::Repository(format!("plugin sandbox setup did not finish: {error}"))
        })?
}

/// Build the WASI sandbox for one invocation of a component that imports
/// `generations`.
///
/// Directory authority is exactly the spec's preopens (read-only source,
/// writable output) plus a private rw scratch dir exposed at `TMPDIR`. Nothing
/// else is reachable — no network, no host env, no inherited stdio.
pub(crate) fn build_component_sandbox(
    generations: WasiGenerations,
    preopens: &[PreopenSpec],
) -> AppResult<PreparedComponentSandbox> {
    let scratch = Disk::process()
        .scratch_dir_blocking(".scry-sc-")
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to create archive plugin scratch dir: {}",
                error.words()
            ))
        })?;

    let stdout = CapturedOutput::new(STDOUT_CAPACITY_BYTES);
    let stderr = CapturedOutput::new(STDERR_CAPACITY_BYTES);

    let mut builder = wasi::context_builder(generations, &stdout, &stderr);
    builder
        .args(&[GUEST_ARGV0])
        .env("TMPDIR", SCRATCH_GUEST_PATH);

    // Held until every folder is open, so none is opened from under its pin.
    let pinned = pin_client_folders(preopens)?;
    for (preopen, pinned) in preopens.iter().zip(&pinned) {
        let perms = if preopen.writable {
            FsPerms::ReadWrite
        } else {
            FsPerms::ReadOnly
        };
        let open_as = pinned.as_ref().map(PinnedFolder::open_as);
        let host_path = match &open_as {
            Some(PinnedOpen::Held(path) | PinnedOpen::ByName(path)) => path,
            None => &preopen.host_path,
        };
        builder
            .preopened_dir(host_path, &preopen.guest_path, perms)
            .map_err(|error| match &preopen.client_folder {
                Some(origin) => client_folder_unreachable(
                    &origin.setting,
                    &origin.folder,
                    error
                        .downcast_ref::<std::io::Error>()
                        .map(std::io::Error::kind),
                ),
                None => AppError::Repository(format!(
                    "failed to preopen '{}' as '{}' for archive plugin: {error}",
                    preopen.host_path.display(),
                    preopen.guest_path
                )),
            })?;
        // Opened by name: the name must still lead to the folder that was
        // checked, or what was opened is another one.
        if let (Some(origin), Some(pinned), Some(PinnedOpen::ByName(path))) =
            (&preopen.client_folder, pinned, &open_as)
            && !Disk::process()
                .pin_still_named_blocking(pinned)
                .map_err(|error| unopened(origin, error))?
        {
            return Err(client_folder_behind_link(origin, &preopen.host_path, path));
        }
    }

    builder
        .preopened_dir(scratch.path(), SCRATCH_GUEST_PATH, FsPerms::ReadWrite)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to preopen archive plugin scratch dir: {error}"
            ))
        })?;

    Ok(PreparedComponentSandbox {
        wasi: builder.build(),
        stdout,
        stderr,
        _scratch: scratch,
    })
}

/// Reaches each preopen that is a client's own folder without following a
/// link, and holds it; `None` for a folder Scryer chose itself.
///
/// A plugin may have put links in any folder a client was ever granted, so a
/// link at a granted folder, or on the way to it, is refused rather than
/// followed. The folders held also tell where one lies inside another by a
/// path that does not show it: another letter case, or a second mount.
///
/// Probes, for each command: one open and one read of the open folder per
/// name in each client folder's path; where the folder can only be opened by
/// name, the same walk once more after the open.
fn pin_client_folders(preopens: &[PreopenSpec]) -> AppResult<Vec<Option<PinnedFolder>>> {
    let mut pinned = Vec::with_capacity(preopens.len());
    for preopen in preopens {
        let Some(origin) = &preopen.client_folder else {
            pinned.push(None);
            continue;
        };
        let found = Disk::process()
            .pin_folder_blocking(&preopen.host_path)
            .map_err(|error| unopened(origin, error))?;
        pinned.push(Some(match found {
            FolderPin::Pinned(folder) => folder,
            FolderPin::Link { at } => {
                return Err(client_folder_behind_link(origin, &preopen.host_path, &at));
            }
            FolderPin::NotAFolder { .. } => {
                return Err(client_folder_unreachable(
                    &origin.setting,
                    &origin.folder,
                    Some(std::io::ErrorKind::NotADirectory),
                ));
            }
        }));
    }
    for (preopen, inner) in preopens.iter().zip(&pinned) {
        let (Some(origin), Some(inner)) = (&preopen.client_folder, inner) else {
            continue;
        };
        if preopens.iter().zip(&pinned).any(|(outer_spec, outer)| {
            outer_spec.writable && outer.as_ref().is_some_and(|outer| inner.lies_below(outer))
        }) {
            return Err(client_folder_inside_writable(
                &origin.setting,
                &origin.folder,
                preopen.writable,
            ));
        }
    }
    Ok(pinned)
}

fn unopened(origin: &ClientFolderOrigin, error: scryer_application::disk::DiskError) -> AppError {
    client_folder_unreachable(
        &origin.setting,
        &origin.folder,
        Some(std::io::Error::from(error).kind()),
    )
}

/// `folder` with every link resolved, spelled the way an operator enters it.
/// `None` when it leads nowhere, cannot be read, or has a name that is not
/// text and so could not be entered.
///
/// Probes: one resolve.
fn real_folder_path(folder: &std::path::Path) -> Option<String> {
    let real = Disk::process().canonicalize_blocking(folder).ok()?;
    real.to_str().map(without_verbatim_prefix)
}

/// Windows resolves `C:\x` to `\\?\C:\x` and `\\server\share` to
/// `\\?\UNC\server\share`; this gives the plain spelling back.
fn without_verbatim_prefix(path: &str) -> String {
    if let Some(share) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}");
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).to_string()
}

/// The refusal for a client folder that is a link, or lies behind one. It
/// names the folder's real path when there is one.
fn client_folder_behind_link(
    origin: &ClientFolderOrigin,
    folder: &std::path::Path,
    link: &std::path::Path,
) -> AppError {
    use scryer_application::RefusalFact;
    use scryer_application::error_reasons::integration;

    let setting = &origin.setting;
    let mut facts = vec![
        RefusalFact::new(
            integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
            setting.as_str(),
        ),
        RefusalFact::new(
            integration::DOWNLOAD_CLIENT_FOLDER_FACT,
            origin.folder.as_str(),
        ),
        RefusalFact::new(
            integration::DOWNLOAD_CLIENT_FOLDER_LINK_FACT,
            link.to_string_lossy().into_owned(),
        ),
    ];
    let advice = match real_folder_path(folder) {
        Some(real) => {
            let advice = format!("Enter this path instead: {real}");
            facts.push(RefusalFact::new(
                integration::DOWNLOAD_CLIENT_FOLDER_REAL_PATH_FACT,
                real,
            ));
            advice
        }
        None => "Enter the real path the link leads to.".to_string(),
    };
    AppError::validation_refused_with_facts(
        scryer_application::IntegrationReason::DownloadClientFolderBehindLink,
        format!(
            "The folder in the download client's {setting} setting is a link, or is reached through one. {advice}"
        ),
        facts,
    )
}

/// The refusal for a client folder that lies inside another folder of the
/// same client its plugin may write.
pub(crate) fn client_folder_inside_writable(
    setting: &str,
    folder: &str,
    writable: bool,
) -> AppError {
    use scryer_application::error_reasons::integration;
    use scryer_application::{IntegrationReason, RefusalFact};

    let (reason, sentence) = if writable {
        (
            IntegrationReason::DownloadClientWritableFolderInsideWritable,
            format!(
                "The folder in the download client's {setting} setting lies inside another folder the client may change. Choose folders that do not overlap."
            ),
        )
    } else {
        (
            IntegrationReason::DownloadClientReadOnlyFolderInsideWritable,
            format!(
                "The folder in the download client's {setting} setting is read-only but lies inside a folder the client may change."
            ),
        )
    };
    AppError::validation_refused_with_facts(
        reason,
        sentence,
        vec![
            RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT, setting),
            RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_FACT, folder),
        ],
    )
}

/// The refusal for a folder a download client's settings name that its plugin
/// cannot be given: not an absolute folder path, or one Scryer cannot open.
pub(crate) fn client_folder_unreachable(
    setting: &str,
    folder: &str,
    kind: Option<std::io::ErrorKind>,
) -> AppError {
    use scryer_application::RefusalFact;
    use scryer_application::error_reasons::integration;

    let why = match kind {
        Some(std::io::ErrorKind::NotFound) => "it does not exist",
        Some(std::io::ErrorKind::PermissionDenied) => "Scryer is not allowed to open it",
        Some(std::io::ErrorKind::NotADirectory) => "it is not a folder",
        Some(_) => "it could not be opened",
        None => "it is not the full path of a folder",
    };
    AppError::validation_refused_with_facts(
        scryer_application::IntegrationReason::DownloadClientFolderUnreachable,
        format!("The folder in the download client's {setting} setting cannot be used: {why}."),
        vec![
            RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT, setting),
            RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_FACT, folder),
        ],
    )
}

/// A minimal WASI context for a describe invocation: no filesystem,
/// no network, captured stdio. A describe call is a pure function of the
/// artifact.
pub(crate) fn build_component_describe_sandbox(
    generations: WasiGenerations,
) -> (WasiCtx, CapturedOutput) {
    let stdout = CapturedOutput::new(STDOUT_CAPACITY_BYTES);
    let stderr = CapturedOutput::new(STDERR_CAPACITY_BYTES);
    let mut builder = wasi::context_builder(generations, &stdout, &stderr);
    builder.args(&[GUEST_ARGV0, DESCRIBE_ARG]);
    (builder.build(), stderr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_cap_applies_when_unset() {
        let limits = HostLimits::new(None);
        assert_eq!(limits.max_memory_bytes, DEFAULT_ARCHIVE_MEMORY_CAP_BYTES);
        assert!(!limits.memory_denied);
    }

    #[test]
    fn indexer_cap_is_separate_from_and_smaller_than_the_archive_cap() {
        let policy = IndexerMemoryPolicy::default();
        assert_eq!(policy.cap_bytes, DEFAULT_INDEXER_MEMORY_CAP_BYTES);
        assert_eq!(policy.cap_bytes, 128 * 1024 * 1024);
        assert_eq!(policy.retain_watermark_bytes, 32 * 1024 * 1024);
        assert_ne!(policy.cap_bytes, DEFAULT_ARCHIVE_MEMORY_CAP_BYTES);
        assert!(policy.cap_bytes < DEFAULT_ARCHIVE_MEMORY_CAP_BYTES);
        assert!(policy.retain_watermark_bytes < policy.cap_bytes);
        assert_eq!(
            HostLimits::with_cap(policy.cap_bytes).max_memory_bytes(),
            DEFAULT_INDEXER_MEMORY_CAP_BYTES
        );
        // The archive default is untouched.
        assert_eq!(
            HostLimits::new(None).max_memory_bytes(),
            DEFAULT_ARCHIVE_MEMORY_CAP_BYTES
        );
    }

    #[test]
    fn indexer_memory_policy_parses_mib_overrides() {
        assert_eq!(
            IndexerMemoryPolicy::from_values(None, None),
            IndexerMemoryPolicy::default()
        );
        assert_eq!(
            IndexerMemoryPolicy::from_values(Some(" 256 "), Some("64")),
            IndexerMemoryPolicy {
                cap_bytes: 256 * 1024 * 1024,
                retain_watermark_bytes: 64 * 1024 * 1024,
            }
        );
        // Zero and garbage keep the defaults.
        assert_eq!(
            IndexerMemoryPolicy::from_values(Some("0"), Some("lots")),
            IndexerMemoryPolicy::default()
        );
        // The watermark is clamped to the cap.
        assert_eq!(
            IndexerMemoryPolicy::from_values(Some("16"), None),
            IndexerMemoryPolicy {
                cap_bytes: 16 * 1024 * 1024,
                retain_watermark_bytes: 16 * 1024 * 1024,
            }
        );
    }

    #[test]
    fn limiter_tracks_peak_and_resident_memory() {
        use wasmtime::ResourceLimiter;
        let mut limits = HostLimits::with_cap(1 << 20);
        assert_eq!(limits.resident_memory_bytes(), 0);
        // Creation of two memories, then growth of the first.
        assert!(limits.memory_growing(0, 65536, None).unwrap());
        assert!(limits.memory_growing(0, 4096, None).unwrap());
        assert!(limits.memory_growing(65536, 262_144, None).unwrap());
        assert_eq!(limits.largest_memory_bytes(), 262_144);
        assert_eq!(limits.resident_memory_bytes(), 262_144 + 4096);
        // A denied growth changes neither figure but is recorded.
        assert!(!limits.memory_growing(262_144, 2 << 20, None).unwrap());
        assert!(limits.memory_denied);
        assert_eq!(limits.largest_memory_bytes(), 262_144);
        assert_eq!(limits.resident_memory_bytes(), 262_144 + 4096);
    }

    #[test]
    fn limiter_denies_growth_past_cap_and_records_it() {
        use wasmtime::ResourceLimiter;
        let mut limits = HostLimits::new(Some(4096));
        assert!(limits.memory_growing(0, 4096, None).unwrap());
        assert!(!limits.memory_denied);
        assert!(!limits.memory_growing(4096, 8192, None).unwrap());
        assert!(limits.memory_denied);
    }

    #[test]
    fn limiter_caps_the_sum_of_every_memory_in_the_store() {
        use wasmtime::ResourceLimiter;
        const CAP: usize = 1 << 20;
        let mut limits = HostLimits::with_cap(CAP);
        // Two memories, each within the per-memory cap on its own.
        assert!(limits.memory_growing(0, 3 * CAP / 4, None).unwrap());
        assert!(limits.memory_growing(0, CAP / 8, None).unwrap());
        assert!(!limits.memory_denied);
        // A third memory whose creation would take the total past the cap is
        // denied although it alone is far below it.
        assert!(!limits.memory_growing(0, CAP / 4, None).unwrap());
        assert!(limits.memory_denied);
        // So is growing the second memory past the remaining headroom.
        assert!(!limits.memory_growing(CAP / 8, CAP / 4 + 1, None).unwrap());
        // Denials leave the accounting exactly at what was granted.
        assert_eq!(limits.resident_memory_bytes(), 3 * CAP / 4 + CAP / 8);
        assert_eq!(limits.largest_memory_bytes(), 3 * CAP / 4);
        // Growth up to exactly the cap is still granted.
        assert!(limits.memory_growing(CAP / 8, CAP / 4, None).unwrap());
        assert_eq!(limits.resident_memory_bytes(), CAP);
    }

    #[test]
    fn limiter_lets_a_single_memory_grow_to_exactly_the_cap() {
        use wasmtime::ResourceLimiter;
        const CAP: usize = 1 << 20;
        let mut limits = HostLimits::with_cap(CAP);
        assert!(limits.memory_growing(0, CAP / 2, None).unwrap());
        assert!(limits.memory_growing(CAP / 2, CAP, None).unwrap());
        assert!(!limits.memory_denied);
        assert_eq!(limits.resident_memory_bytes(), CAP);
        assert_eq!(limits.largest_memory_bytes(), CAP);
        assert!(!limits.memory_growing(CAP, CAP + 65536, None).unwrap());
        assert!(limits.memory_denied);
        assert_eq!(limits.resident_memory_bytes(), CAP);
    }

    /// The component sandbox grants exactly the spec's preopens plus a private
    /// scratch dir. A rejected preopen is a hard error rather than a silently
    /// unreachable directory.
    #[test]
    fn build_component_sandbox_accepts_the_archive_preopens() {
        let source = tempfile::tempdir().expect("source dir");
        let output = tempfile::tempdir().expect("output dir");
        let preopens = vec![
            PreopenSpec::read_only(source.path(), "/scryer/source"),
            PreopenSpec::writable(output.path(), "/scryer/output"),
        ];

        let sandbox = build_component_sandbox(WasiGenerations::default(), &preopens)
            .expect("build component sandbox");

        assert!(sandbox.stdout.contents().is_empty());
        assert!(sandbox.stderr.contents().is_empty());
        assert!(sandbox._scratch.path().is_dir());
    }

    #[test]
    fn build_component_sandbox_rejects_a_missing_preopen() {
        let missing = std::env::temp_dir().join("scryer-archive-component-missing-preopen");
        let _ = std::fs::remove_dir_all(&missing);

        let Err(error) = build_component_sandbox(
            WasiGenerations::default(),
            &[PreopenSpec::read_only(&missing, "/scryer/source")],
        ) else {
            panic!("a missing preopen must fail the invocation, not be skipped");
        };

        assert!(error.to_string().contains("failed to preopen"), "{error}");
    }

    fn origin(setting: &str, folder: &str) -> crate::runtime_backing::ClientFolderOrigin {
        crate::runtime_backing::ClientFolderOrigin {
            setting: setting.to_string(),
            folder: folder.to_string(),
        }
    }

    struct DirectoryView {
        table: wasmtime::component::ResourceTable,
        wasi: WasiCtx,
    }

    impl wasmtime_wasi::WasiView for DirectoryView {
        fn ctx(&mut self) -> wasmtime_wasi::WasiCtxView<'_> {
            wasmtime_wasi::WasiCtxView {
                ctx: &mut self.wasi,
                table: &mut self.table,
            }
        }
    }

    /// What a guest finds in this sandbox: each directory it can name, and
    /// whether it may change entries there.
    async fn reachable_directories(sandbox: PreparedComponentSandbox) -> Vec<(String, bool)> {
        use wasmtime_wasi::filesystem::WasiFilesystemView;
        use wasmtime_wasi::p2::bindings::filesystem::{preopens, types};

        let mut view = DirectoryView {
            table: wasmtime::component::ResourceTable::new(),
            wasi: sandbox.wasi,
        };
        let directories = preopens::Host::get_directories(&mut view.filesystem()).unwrap();
        let mut reachable = Vec::new();
        for (descriptor, name) in directories {
            let flags = types::HostDescriptor::get_flags(
                &mut view.filesystem(),
                wasmtime::component::Resource::new_borrow(descriptor.rep()),
            )
            .await
            .unwrap();
            reachable.push((
                name,
                flags.contains(types::DescriptorFlags::MUTATE_DIRECTORY),
            ));
        }
        reachable
    }

    /// A download client's folders are the only directories its plugin can
    /// name besides its private scratch folder, each with the access its
    /// setting asked for.
    #[tokio::test]
    async fn a_client_folder_sandbox_reaches_only_those_folders() {
        let root = tempfile::tempdir().expect("fixture root");
        let drop = root.path().join("drop");
        let watch = root.path().join("watch");
        std::fs::create_dir_all(&drop).unwrap();
        std::fs::create_dir_all(&watch).unwrap();
        std::fs::write(root.path().join("beside.txt"), b"x").unwrap();
        let drop = drop.to_string_lossy().into_owned();
        let watch = watch.to_string_lossy().into_owned();

        let sandbox = build_component_sandbox(
            WasiGenerations::default(),
            &[
                PreopenSpec::client_folder(&drop, true, origin("torrent_folder", &drop)),
                PreopenSpec::client_folder(&watch, false, origin("watch_folder", &watch)),
            ],
        )
        .expect("both folders open");

        assert_eq!(
            reachable_directories(sandbox).await,
            vec![
                (drop, true),
                (watch, false),
                (SCRATCH_GUEST_PATH.to_string(), true),
            ]
        );
    }

    /// The refusal of a folder behind a link carries the path to enter
    /// instead. A link that leads nowhere has none, and is refused the same.
    #[cfg(unix)]
    #[test]
    fn a_folder_behind_a_link_is_refused_with_its_real_path() {
        use scryer_application::RefusalFact;
        use scryer_application::error_reasons::integration;

        let temp = tempfile::tempdir().expect("fixture root");
        let root = temp.path().canonicalize().expect("fixture root resolves");
        std::fs::create_dir_all(root.join("real/deep")).unwrap();
        std::os::unix::fs::symlink("real", root.join("linked")).unwrap();
        std::os::unix::fs::symlink("missing", root.join("dangling")).unwrap();

        for (folder, link, real) in [
            ("linked", "linked", Some("real")),
            ("linked/deep", "linked", Some("real/deep")),
            ("dangling", "dangling", None),
        ] {
            let text = |name: &str| root.join(name).to_string_lossy().into_owned();
            let saved = text(folder);
            let Err(error) = build_component_sandbox(
                WasiGenerations::default(),
                &[PreopenSpec::client_folder(
                    &saved,
                    true,
                    origin("watch_folder", &saved),
                )],
            ) else {
                panic!("{folder} must be refused");
            };

            let mut facts = vec![
                RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
                    "watch_folder",
                ),
                RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_FACT, saved.as_str()),
                RefusalFact::new(integration::DOWNLOAD_CLIENT_FOLDER_LINK_FACT, text(link)),
            ];
            facts.extend(real.map(|real| {
                RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_REAL_PATH_FACT,
                    text(real),
                )
            }));
            assert_eq!(
                error.validation_reason(),
                Some("INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK")
            );
            assert_eq!(error.refusal_facts(), facts, "{folder}");
            if let Some(real) = real {
                assert!(error.to_string().contains(&text(real)), "{folder}");
            }
        }
    }

    #[test]
    fn a_resolved_windows_path_is_spelled_the_way_it_is_entered() {
        for (resolved, entered) in [
            (r"\\?\C:\Watch", r"C:\Watch"),
            (r"\\?\UNC\nas\share\Watch", r"\\nas\share\Watch"),
            (r"C:\Watch", r"C:\Watch"),
            ("/data/watch", "/data/watch"),
        ] {
            assert_eq!(without_verbatim_prefix(resolved), entered);
        }
    }

    /// A granted folder replaced by a link is refused, whether the link takes
    /// the folder's own name or one on the way to it, and what the link leads
    /// to is not opened. A folder beside it is still granted.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_client_folder_replaced_by_a_link_is_refused() {
        use scryer_application::error_reasons::integration;

        let temp = tempfile::tempdir().expect("fixture root");
        let root = temp.path().canonicalize().expect("fixture root resolves");
        let outer = root.join("drop");
        let inner = outer.join("inner");
        let beside = root.join("beside");
        std::fs::create_dir_all(inner.join("deep")).unwrap();
        std::fs::create_dir(&beside).unwrap();
        let build = |folder: &std::path::Path| {
            let folder = folder.to_string_lossy().into_owned();
            build_component_sandbox(
                WasiGenerations::default(),
                &[PreopenSpec::client_folder(
                    &folder,
                    true,
                    origin("watch_folder", &folder),
                )],
            )
        };
        build(&inner).expect("a real folder opens");

        // What a plugin that could write the outer folder leaves behind.
        std::fs::rename(&inner, root.join("moved")).unwrap();
        std::fs::create_dir_all(root.join("elsewhere/deep")).unwrap();
        std::os::unix::fs::symlink("../elsewhere", &inner).unwrap();

        for folder in [inner.clone(), inner.join("deep")] {
            let Err(error) = build(&folder) else {
                panic!("{} must be refused", folder.display());
            };
            assert_eq!(
                error.validation_reason(),
                Some("INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK")
            );
            assert_eq!(
                error.refusal_facts()[2],
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_LINK_FACT,
                    inner.to_string_lossy().into_owned(),
                )
            );
        }

        let sandbox = build(&beside).expect("an unrelated folder opens");
        assert_eq!(
            reachable_directories(sandbox).await,
            vec![
                (beside.to_string_lossy().into_owned(), true),
                (SCRATCH_GUEST_PATH.to_string(), true),
            ]
        );
    }

    /// With no folders, a download client's plugin reaches its scratch folder
    /// and nothing else, as before.
    #[tokio::test]
    async fn a_sandbox_without_client_folders_reaches_only_scratch() {
        let sandbox = build_component_sandbox(WasiGenerations::default(), &[]).expect("sandbox");

        assert_eq!(
            reachable_directories(sandbox).await,
            vec![(SCRATCH_GUEST_PATH.to_string(), true)]
        );
    }

    /// A client folder that cannot be opened is a coded refusal naming the
    /// setting and the folder, never a host failure the client has to read.
    #[test]
    fn a_missing_client_folder_is_refused_with_its_setting() {
        let root = tempfile::tempdir().expect("fixture root");
        let missing = root.path().join("not-there");
        let missing = missing.to_string_lossy().into_owned();

        let saved = format!("  {missing}/  ");
        let Err(error) = build_component_sandbox(
            WasiGenerations::default(),
            &[PreopenSpec::client_folder(
                &missing,
                true,
                origin("watch_folder", saved.trim()),
            )],
        ) else {
            panic!("a missing client folder must refuse the invocation");
        };

        use scryer_application::error_reasons::integration;
        assert_eq!(
            error
                .validation_reason()
                .and_then(scryer_application::IntegrationReason::parse),
            Some(scryer_application::IntegrationReason::DownloadClientFolderUnreachable)
        );
        assert_eq!(
            error.refusal_facts(),
            &[
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
                    "watch_folder"
                ),
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FACT,
                    saved.trim()
                ),
            ]
        );
    }
}
