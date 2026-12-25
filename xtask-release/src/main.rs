use anyhow::{Context, Result, anyhow, bail};
use chrono::{NaiveDate, Utc};
use clap::{Args, Parser, Subcommand, ValueEnum};
use flate2::read::GzDecoder;
use scryer_application::application_upgrade::manifest::{
    UPGRADE_MANIFEST_SCHEMA_VERSION, UPGRADE_MANIFEST_V2_SCHEMA_VERSION, UpgradeArchitecture,
    UpgradeArchive, UpgradeArtifact, UpgradeArtifactMember, UpgradeChannel, UpgradeManifest,
    UpgradePlatform,
};
#[cfg(test)]
use scryer_application::application_upgrade::manifest::{
    parse_and_validate_upgrade_manifest, parse_and_validate_upgrade_manifest_v2,
};
use semver::Version;
use serde::{Deserialize, Serialize};
// Release artifact digests are published as SHA-256 (winget manifests).
#[allow(clippy::disallowed_types)]
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use toml::Value as TomlValue;
use toml_edit::{DocumentMut, value};
use xtask_support::{
    BOLD, GREEN, RESET, TaskContext, YELLOW, command_available, ok, prefixed_ok, prefixed_step,
    require_command, run_capture, run_checked, run_streaming, step, trust_root, warn,
};

const PLUGIN_SDK_PACKAGE: &str = "scryer-plugin-sdk";
const PLUGIN_SDK_TAG_PREFIX: &str = "plugin-sdk-v";
const PLUGIN_SDK_MANIFEST: &str = "crates/scryer-plugin-sdk/Cargo.toml";
const PLUGIN_SDK_LIB: &str = "crates/scryer-plugin-sdk/src/lib.rs";
const SCRYER_PROD_PACKAGES: &[&str] = &[
    "scryer",
    "scryer-application",
    "scryer-domain",
    "scryer-infrastructure-acquisition",
    "scryer-infrastructure-configuration",
    "scryer-infrastructure-crypto",
    "scryer-infrastructure-datastore",
    "scryer-infrastructure-identity",
    "scryer-infrastructure-library",
    "scryer-infrastructure-library-search",
    "scryer-infrastructure-metadata",
    "scryer-infrastructure-notifications",
    "scryer-infrastructure-runtime",
    "scryer-infrastructure-sql",
    "scryer-infrastructure-workflow",
    "scryer-interface",
    "scryer-outbound-http",
    "scryer-plugins",
    "scryer-release-parser",
    "scryer-rules",
];
const RELEASE_DRY_RUN_CACHE_FILE: &str = "tmp/xtask-release-dry-run.json";
const RELEASE_NOTES_DIR: &str = "release-notes";
const RELEASE_LOCAL_PATH_TOKENS: &[&str] = &["~/", "/Users/", "/home/", "C:\\Users\\", "C:/Users/"];
const RELEASE_MACOS_HOME_PATH_COMPONENTS: &[&str] = &[
    "Applications",
    "Desktop",
    "Documents",
    "Downloads",
    "Library",
    "Movies",
    "Music",
    "Pictures",
    "Public",
    "bin",
    "code",
    "dev",
    "src",
    "work",
    "workspace",
];
const RELEASE_SIBLING_E2E_TOKENS: &[&str] = &["../e2e/", "..\\e2e\\"];
const RELEASE_LOCAL_PATH_ALLOWLIST_PREFIXES: &[&str] = &[".github/workflows/"];
const RELEASE_LOCAL_PATH_ALLOWLIST_FILES: &[&str] = &[
    "docker/scryer-e2e-entrypoint.sh",
    "docker/scryer-e2e.Dockerfile",
    "xtask-release/src/main.rs",
];
const RELEASE_SIBLING_E2E_ALLOWLIST_FILES: &[&str] = &["xtask-release/src/main.rs"];
const GRAPHQL_API_COMPAT_STEP: &str = "graphql_api_compat";
const GRAPHQL_API_BASELINE_VERSION: &str = "0.16.3";
const GRAPHQL_SCHEMA_ARTIFACT: &str = "api/graphql/schema.graphql";
const GRAPHQL_SCHEMA_EXPORT_DIR: &str = "target/xtask-release/graphql";
const WINGET_PACKAGE_IDENTIFIER: &str = "ScryerMedia.Scryer";
const WINGET_PACKAGE_NAME: &str = "Scryer";
const WINGET_MONIKER: &str = "scryer";
const WINGET_MANIFEST_VERSION: &str = "1.10.0";
const WINGET_WINDOWS_X64_ASSET: &str = "scryer-windows-x86_64-winget.msi";
const WINGET_WINDOWS_ARM64_ASSET: &str = "scryer-windows-arm64-winget.msi";
const WINGET_WINDOWS_X64_METADATA: &str = "scryer-windows-x86_64-winget.msi.json";
const WINGET_WINDOWS_ARM64_METADATA: &str = "scryer-windows-arm64-winget.msi.json";
const REQUIRED_SCRYER_DRY_RUN_STEPS: &[&str] = &[
    "application_version_bump",
    "release_container_contract",
    "web_validation",
    "web_format",
    "rust_validation",
    GRAPHQL_API_COMPAT_STEP,
    "release_hygiene",
];

#[derive(Parser)]
#[command(name = "cargo xtask-release")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Release(ReleaseArgs),
    Sdk(SdkArgs),
    Ci(CiArgs),
}

#[derive(Args)]
struct ReleaseArgs {
    #[arg(long, conflicts_with_all = ["minor", "patch", "version"])]
    major: bool,
    #[arg(long, conflicts_with_all = ["major", "patch", "version"])]
    minor: bool,
    #[arg(long, conflicts_with_all = ["major", "minor", "version"])]
    patch: bool,
    #[arg(long)]
    dry_run: bool,
    /// Accept breaking GraphQL API changes on a patch release. The operator
    /// takes responsibility for the break; every change the checker lists
    /// must still be enumerated in the release notes.
    #[arg(long)]
    allow_breaking_api: bool,
    version: Option<String>,
}

#[derive(Args)]
struct SdkArgs {
    #[command(subcommand)]
    command: SdkCommand,
}

#[derive(Subcommand)]
enum SdkCommand {
    Release(SdkReleaseArgs),
}

#[derive(Args)]
struct SdkReleaseArgs {
    version: String,
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
struct CiArgs {
    #[command(subcommand)]
    command: CiCommand,
}

#[derive(Subcommand)]
enum CiCommand {
    Clippy,
    UpgradeManifest(UpgradeManifestArgs),
    Winget(WingetArgs),
}

#[derive(Args)]
struct WingetArgs {
    #[arg(long, help = "Scryer version without the scryer-v prefix")]
    version: String,
    #[arg(long, help = "Release tag that owns the Windows assets")]
    tag: Option<String>,
    #[arg(long, default_value = "scryer-media/scryer")]
    repository: String,
    #[arg(long, default_value = "release-artifacts")]
    artifacts_dir: PathBuf,
    #[arg(long, default_value = "target/winget")]
    output_dir: PathBuf,
    #[arg(long, help = "Release date in YYYY-MM-DD format; defaults to today")]
    release_date: Option<String>,
}

#[derive(Args)]
struct UpgradeManifestArgs {
    #[arg(long, help = "Scryer version in major.minor.patch form")]
    version: String,
    #[arg(long, help = "Release tag that owns the upgrade assets")]
    tag: String,
    #[arg(long, default_value = "scryer-media/scryer")]
    repository: String,
    #[arg(long, default_value = "release-artifacts")]
    artifacts_dir: PathBuf,
    #[arg(long, help = "Destination JSON file")]
    output: PathBuf,
    #[arg(
        long,
        value_enum,
        default_value_t = UpgradeManifestGeneration::V1,
        help = "Which manifest generation to write"
    )]
    schema: UpgradeManifestGeneration,
}

/// The two manifest generations published side by side for each release.
///
/// v1 is frozen and must stay byte-for-byte what every shipped client already
/// parses; v2 carries the same artifacts plus everything added since.
#[derive(Copy, Clone, Eq, PartialEq, ValueEnum)]
enum UpgradeManifestGeneration {
    V1,
    V2,
}

#[derive(Copy, Clone, Eq, PartialEq, ValueEnum)]
enum VersionBump {
    Patch,
    Minor,
    Major,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReleaseValidationScope {
    Full,
    WebOnly,
    MetaOnly,
}

impl ReleaseValidationScope {
    fn label(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::WebOnly => "web-only",
            Self::MetaOnly => "CI/docs-only",
        }
    }

    fn required_steps(self) -> &'static [&'static str] {
        match self {
            Self::Full => REQUIRED_SCRYER_DRY_RUN_STEPS,
            Self::WebOnly => &[
                "application_version_bump",
                "release_container_contract",
                "web_validation",
                "web_format",
                "release_hygiene",
            ],
            Self::MetaOnly => &[
                "application_version_bump",
                "release_container_contract",
                "release_hygiene",
            ],
        }
    }
}

fn release_meta_path(path: &Path) -> bool {
    path.starts_with(".github")
        || path.starts_with("docs")
        || path.starts_with("release-notes")
        || path.extension().is_some_and(|extension| extension == "md")
        || matches!(
            path.to_str(),
            Some(
                "LICENSE"
                    | "NOTICE"
                    | "CODEOWNERS"
                    | ".editorconfig"
                    | ".gitignore"
                    | ".gitattributes"
                    | ".markdownlint.json"
                    | "renovate.json"
                    | "dependabot.yml"
            )
        )
}

fn release_web_path(path: &Path) -> bool {
    path.starts_with("apps/scryer-web")
}

fn classify_release_validation_paths<'a>(
    paths: impl IntoIterator<Item = &'a Path>,
) -> ReleaseValidationScope {
    let paths = paths.into_iter().collect::<Vec<_>>();
    if paths.is_empty() {
        return ReleaseValidationScope::MetaOnly;
    }
    if paths.iter().all(|path| release_meta_path(path)) {
        return ReleaseValidationScope::MetaOnly;
    }
    if paths
        .iter()
        .all(|path| release_meta_path(path) || release_web_path(path))
        && paths.iter().any(|path| release_web_path(path))
    {
        return ReleaseValidationScope::WebOnly;
    }
    ReleaseValidationScope::Full
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ReleaseDryRunCache {
    success: bool,
    created_at: String,
    git_commit: String,
    branch: String,
    worktree_clean_at_start: bool,
    release_args: String,
    latest_tag_seen: Option<String>,
    next_version: String,
    tag_name: String,
    validated_steps: Vec<String>,
    #[serde(default)]
    release_notes_path: Option<String>,
    #[serde(default)]
    release_notes_sha256: Option<String>,
    #[serde(default)]
    trust_root_sha256: Option<String>,
    failure_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReleaseDryRunExpectations<'a> {
    git_commit: &'a str,
    validation_scope: ReleaseValidationScope,
    release_args: &'a str,
    latest_tag_seen: Option<&'a str>,
    next_version: &'a str,
    tag_name: &'a str,
    release_notes_path: &'a str,
    release_notes_sha256: &'a str,
    trust_root_sha256: Option<&'a str>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ctx = TaskContext::new();

    match cli.command {
        Commands::Release(args) => run_release(&ctx, args),
        Commands::Sdk(args) => match args.command {
            SdkCommand::Release(args) => run_sdk_release(&ctx, args),
        },
        Commands::Ci(args) => match args.command {
            CiCommand::Clippy => run_clippy_ci(&ctx),
            CiCommand::UpgradeManifest(args) => run_ci_upgrade_manifest(&ctx, args),
            CiCommand::Winget(args) => run_ci_winget(&ctx, args),
        },
    }
}

fn git_capture(ctx: &TaskContext, args: &[&str]) -> Result<String> {
    let mut command = ctx.command_in("git", &ctx.repo_root);
    command.args(args);
    run_capture(&mut command)
}

fn git_status_porcelain(ctx: &TaskContext) -> Result<String> {
    git_capture(ctx, &["status", "--porcelain"])
}

fn porcelain_status_paths(status: &str) -> Vec<String> {
    status
        .lines()
        .filter(|line| line.len() > 3)
        .map(|line| {
            let entry = line[3..].trim();
            entry
                .rsplit_once(" -> ")
                .map_or(entry, |(_, renamed)| renamed)
                .trim_matches('"')
                .to_string()
        })
        .collect()
}

/// True when the only uncommitted path is this release's notes file.
///
/// Release notes are a required input written before the dry run, so a tree that
/// carries nothing else is treated as ready instead of prompting the operator.
fn dirty_paths_are_release_notes_only(status: &str, release_notes_relative: &str) -> bool {
    let paths = porcelain_status_paths(status);
    !paths.is_empty() && paths.iter().all(|path| path == release_notes_relative)
}

fn git_tracked_dirty_paths(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    let mut command = ctx.command_in("git", &ctx.repo_root);
    command.args(["diff", "--name-only", "HEAD", "--"]);
    let output = run_capture(&mut command)?;
    Ok(output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| ctx.path(line))
        .collect())
}

fn git_tracked_files(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    let mut command = ctx.command_in("git", &ctx.repo_root);
    command.args(["ls-files", "-z"]);
    let debug = format!("{command:?}");
    let output = command.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("command failed: {debug}\n{stderr}");
    }

    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| ctx.path(String::from_utf8_lossy(entry).as_ref()))
        .collect())
}

fn git_path_output(ctx: &TaskContext, args: &[&str]) -> Result<Vec<PathBuf>> {
    let mut command = ctx.command_in("git", &ctx.repo_root);
    command.args(args);
    let debug = format!("{command:?}");
    let output = command.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("command failed: {debug}\n{stderr}");
    }

    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| ctx.path(String::from_utf8_lossy(entry).as_ref()))
        .collect())
}

fn release_changed_paths(ctx: &TaskContext, latest_tag: Option<&str>) -> Result<Vec<PathBuf>> {
    let Some(latest_tag) = latest_tag else {
        return git_tracked_files(ctx);
    };
    let range = format!("{latest_tag}..HEAD");
    let mut paths = BTreeSet::new();
    for changed in [
        git_path_output(ctx, &["diff", "--name-only", "-z", &range])?,
        git_path_output(ctx, &["diff", "--name-only", "-z"])?,
        git_path_output(ctx, &["diff", "--cached", "--name-only", "-z"])?,
        git_path_output(ctx, &["ls-files", "--others", "--exclude-standard", "-z"])?,
    ] {
        paths.extend(changed);
    }
    Ok(paths.into_iter().collect())
}

fn release_validation_scope(
    ctx: &TaskContext,
    latest_tag: Option<&str>,
) -> Result<ReleaseValidationScope> {
    let paths = release_changed_paths(ctx, latest_tag)?;
    Ok(classify_release_validation_paths(
        paths.iter().map(PathBuf::as_path),
    ))
}

fn git_tracked_cargo_lockfiles(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    let mut lockfiles = git_tracked_files(ctx)?
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "Cargo.lock"))
        .collect::<Vec<_>>();
    lockfiles.sort();
    Ok(lockfiles)
}

fn scan_release_hygiene_content(path: &Path, content: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let path_text = path.to_string_lossy();

    for (line_number, line) in content.lines().enumerate() {
        let line_number = line_number + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // These diagnostics fixtures exercise redaction of synthetic paths. Strip
        // only the known fixture paths, leaving any other path on the line visible.
        let hygiene_line = match path_text.as_ref() {
            "crates/scryer-application/src/diagnostics/tests.rs" => line
                .replace(
                    r"C:\Users\someone\Downloads\Synthetic.Release.mkv",
                    "<fixture>",
                )
                .replace(
                    r"C:\Users\CanaryWinUser\Downloads\Synthetic.Feature.2020.1080p.mkv",
                    "<fixture>",
                ),
            "crates/scryer/src/diagnostics_routes.rs" => {
                line.replace("\"info /home/x\"", "\"<fixture>\"")
            }
            _ => line.to_owned(),
        };
        if release_hygiene_line_has_local_path_token(&hygiene_line)
            && !release_hygiene_path_is_allowlisted(
                &path_text,
                RELEASE_LOCAL_PATH_ALLOWLIST_PREFIXES,
                RELEASE_LOCAL_PATH_ALLOWLIST_FILES,
            )
        {
            violations.push(format!(
                "{}:{line_number}: local absolute path reference: {trimmed}",
                path.display()
            ));
        }

        if RELEASE_SIBLING_E2E_TOKENS
            .iter()
            .any(|token| line.contains(token))
            && !release_hygiene_path_is_allowlisted(
                &path_text,
                &[],
                RELEASE_SIBLING_E2E_ALLOWLIST_FILES,
            )
        {
            violations.push(format!(
                "{}:{line_number}: sibling e2e repo reference: {trimmed}",
                path.display()
            ));
        }
    }

    violations
}

fn release_hygiene_line_has_local_path_token(line: &str) -> bool {
    RELEASE_LOCAL_PATH_TOKENS.iter().any(|token| {
        if *token == "/Users/" {
            line.split(token).skip(1).any(|tail| {
                tail.split_once('/').is_some_and(|(_, after_user)| {
                    let Some((component, _)) = after_user.split_once('/') else {
                        return false;
                    };
                    RELEASE_MACOS_HOME_PATH_COMPONENTS.contains(&component)
                })
            })
        } else if *token == "/home/" {
            line.split(token).skip(1).any(|tail| {
                tail.split(|character: char| {
                    !character.is_ascii_alphanumeric() && character != '-' && character != '_'
                })
                .next()
                .is_none_or(|component| component != "linuxbrew")
            })
        } else {
            line.contains(token)
        }
    })
}

fn release_hygiene_path_is_allowlisted(
    path_text: &str,
    prefix_allowlist: &[&str],
    file_allowlist: &[&str],
) -> bool {
    prefix_allowlist
        .iter()
        .any(|prefix| path_text.starts_with(prefix))
        || file_allowlist.contains(&path_text)
}

fn release_hygiene_violations(ctx: &TaskContext) -> Result<Vec<String>> {
    let mut violations = Vec::new();

    for path in git_tracked_files(ctx)? {
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        if bytes.contains(&0) {
            continue;
        }

        let relative = path.trim_prefix(&ctx.repo_root).to_path_buf();
        let content = String::from_utf8_lossy(&bytes);
        violations.extend(scan_release_hygiene_content(&relative, &content));
    }

    violations.sort();
    Ok(violations)
}

fn latest_prefixed_tag(ctx: &TaskContext, prefix: &str) -> Result<Option<String>> {
    let tags = git_capture(ctx, &["tag", "--sort=-version:refname"])?;
    Ok(tags
        .lines()
        .find(|line| line.starts_with(prefix))
        .map(ToOwned::to_owned))
}

fn current_branch(ctx: &TaskContext) -> Result<String> {
    git_capture(ctx, &["rev-parse", "--abbrev-ref", "HEAD"]).map(|value| value.trim().to_string())
}

fn require_app_release_branch(branch: &str, version: &Version) -> Result<()> {
    let expected = format!("release-{version}");
    if branch != expected {
        bail!(
            "Scryer application releases must run from {expected}; current branch is {branch}. \
             Create {expected} from the current main branch, run the release there, then merge it into main."
        );
    }
    Ok(())
}

/// The tag workflow's `verify-release-trust` job rejects any tag that does not contain the
/// current `origin/main` tip, so check against a freshly fetched `origin/main`, never the
/// local `main` ref, which can lag behind merged pull requests.
fn require_main_merged(ctx: &TaskContext) -> Result<()> {
    let mut fetch = ctx.command_in("git", &ctx.repo_root);
    fetch.args(["fetch", "--quiet", "origin", "main"]);
    run_checked(&mut fetch).context("fetching origin/main for the release ancestry check")?;
    require_ref_merged(ctx, "origin/main")
}

fn require_ref_merged(ctx: &TaskContext, base: &str) -> Result<()> {
    let mut command = ctx.command_in("git", &ctx.repo_root);
    command.args(["merge-base", "--is-ancestor", base, "HEAD"]);
    let status = command.status()?;
    if status.success() {
        return Ok(());
    }
    bail!(
        "the release branch does not contain {base}. The tag's verify-release-trust job rejects \
         a tag that is missing the {base} tip, and nothing would be published. Merge {base} \
         into the release branch, then run the release again."
    );
}

fn current_head_commit(ctx: &TaskContext) -> Result<String> {
    git_capture(ctx, &["rev-parse", "HEAD"]).map(|value| value.trim().to_string())
}

fn prompt_continue_if_dirty(ctx: &TaskContext) -> Result<()> {
    let status = git_status_porcelain(ctx)?;
    if status.trim().is_empty() {
        return Ok(());
    }

    warn("Working tree has uncommitted changes:");
    for line in status.lines() {
        eprintln!("     {line}");
    }
    eprint!("\n   Continue anyway? [y/N] ");
    io::stderr().flush()?;

    let mut response = String::new();
    io::stdin().read_line(&mut response)?;
    let response = response.trim();
    if !matches!(response, "y" | "Y") {
        bail!("aborted");
    }
    Ok(())
}

fn release_args_signature(
    explicit: Option<&Version>,
    bump: VersionBump,
    allow_breaking_api: bool,
) -> String {
    let base = explicit.map_or_else(
        || format!("bump:{}", version_bump_label(bump)),
        |version| format!("version:{version}"),
    );
    // The override changes what validation accepts, so a dry run made with
    // it never stands in for a release made without it, and vice versa.
    if allow_breaking_api {
        format!("{base}+allow-breaking-api")
    } else {
        base
    }
}

fn version_bump_label(bump: VersionBump) -> &'static str {
    match bump {
        VersionBump::Patch => "patch",
        VersionBump::Minor => "minor",
        VersionBump::Major => "major",
    }
}

fn parse_bump(args: &ReleaseArgs) -> Result<(VersionBump, Option<Version>)> {
    let explicit = match &args.version {
        Some(version) => Some(Version::parse(version.trim_start_matches('v'))?),
        None => None,
    };
    let bump = if args.major {
        VersionBump::Major
    } else if args.minor {
        VersionBump::Minor
    } else {
        VersionBump::Patch
    };
    Ok((bump, explicit))
}

fn release_dry_run_cache_path(ctx: &TaskContext) -> PathBuf {
    ctx.path(RELEASE_DRY_RUN_CACHE_FILE)
}

fn relative_to_repo_root(ctx: &TaskContext, path: &Path) -> Result<String> {
    path.strip_prefix(&ctx.repo_root)
        .with_context(|| format!("{} is not under repo root", path.display()))
        .map(|relative| relative.to_string_lossy().into_owned())
}

fn clear_release_dry_run_cache(ctx: &TaskContext) -> Result<()> {
    let cache_path = release_dry_run_cache_path(ctx);
    if cache_path.exists() {
        fs::remove_file(&cache_path)
            .with_context(|| format!("failed to remove {}", cache_path.display()))?;
    }

    Ok(())
}

fn write_release_dry_run_cache(ctx: &TaskContext, cache: &ReleaseDryRunCache) -> Result<()> {
    let path = release_dry_run_cache_path(ctx);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&path, serde_json::to_string_pretty(cache)? + "\n")
        .with_context(|| format!("failed to write {}", path.display()))
}

fn load_release_dry_run_cache(ctx: &TaskContext) -> Result<ReleaseDryRunCache> {
    let path = release_dry_run_cache_path(ctx);
    let raw =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))
}

// Release artifact digests are published as SHA-256 (winget manifests).
#[allow(clippy::disallowed_types)]
fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn release_notes_path(ctx: &TaskContext, tag_name: &str) -> PathBuf {
    ctx.path(RELEASE_NOTES_DIR).join(format!("{tag_name}.md"))
}

fn release_notes_path_relative(tag_name: &str) -> String {
    format!("{RELEASE_NOTES_DIR}/{tag_name}.md")
}

fn release_notes_context_path(ctx: &TaskContext, tag_name: &str) -> PathBuf {
    ctx.path("tmp")
        .join("xtask-release-notes")
        .join(format!("{tag_name}-context.md"))
}

fn release_notes_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| {
        format!(
            "failed to read release notes for checksum at {}",
            path.display()
        )
    })?;
    Ok(sha256_hex(&bytes))
}

fn release_notes_headings(tag_name: &str, next_version: &Version) -> (String, String) {
    (
        format!("# Scryer {next_version} release notes"),
        format!("# {tag_name}"),
    )
}

fn release_notes_context(
    ctx: &TaskContext,
    latest_tag: Option<&str>,
    tag_name: &str,
    next_version: &Version,
) -> Result<String> {
    let range = latest_tag
        .map(|tag| format!("{tag}..HEAD"))
        .unwrap_or_else(|| "HEAD".to_string());
    let commit_log = git_capture(
        ctx,
        &[
            "log",
            "--no-merges",
            "--no-show-signature",
            "--date=short",
            "--pretty=format:%h %ad %s",
            &range,
        ],
    )
    .unwrap_or_else(|_| String::new());
    let changed_files = if let Some(tag) = latest_tag {
        git_capture(ctx, &["diff", "--name-status", &format!("{tag}..HEAD")])
            .unwrap_or_else(|_| String::new())
    } else {
        git_capture(ctx, &["ls-files"]).unwrap_or_else(|_| String::new())
    };
    let diffstat = if latest_tag.is_some() {
        git_capture(ctx, &["diff", "--stat", &range]).unwrap_or_else(|_| String::new())
    } else {
        String::new()
    };
    let (preferred_heading, tag_heading) = release_notes_headings(tag_name, next_version);

    Ok(format!(
        r#"# Release Notes Authoring Context

Proposed tag: {tag_name}
Proposed version: {next_version}
Previous tag: {previous_tag}
Commit range: {range}
Write the notes to: {notes_path}

## Required output contract

- Write Markdown only.
- The first line must be exactly `{preferred_heading}` or `{tag_heading}`.
- Summarize user-facing changes first, under `## Highlights`.
- Describe what changed for someone running Scryer, not which files or commits changed.
- Keep wording suitable for a GitHub Release.
- Do not mention local filesystem paths.
- Do not include AI, agent, or release-process markers.
- Do not include placeholder text.
- Do not use the word `placeholder`; describe missing data directly.

## Commit log

```text
{commit_log}
```

## Changed files

```text
{changed_files}
```

## Diffstat

```text
{diffstat}
```
"#,
        previous_tag = latest_tag.unwrap_or("none"),
        notes_path = release_notes_path_relative(tag_name),
    ))
}

fn write_release_notes_context(
    ctx: &TaskContext,
    latest_tag: Option<&str>,
    tag_name: &str,
    next_version: &Version,
) -> Result<PathBuf> {
    let context_path = release_notes_context_path(ctx, tag_name);
    if let Some(parent) = context_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let context = release_notes_context(ctx, latest_tag, tag_name, next_version)?;
    fs::write(&context_path, context)
        .with_context(|| format!("failed to write {}", context_path.display()))?;
    Ok(context_path)
}

fn validate_release_notes_document(
    path: &Path,
    tag_name: &str,
    next_version: &Version,
) -> Result<()> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read release notes at {}", path.display()))?;
    let trimmed = content.trim();
    if trimmed.is_empty() {
        bail!("release notes are empty");
    }
    let (preferred_heading, tag_heading) = release_notes_headings(tag_name, next_version);
    let heading = trimmed.lines().next();
    if heading != Some(preferred_heading.as_str()) && heading != Some(tag_heading.as_str()) {
        bail!("release notes must start with `{preferred_heading}` or `{tag_heading}`");
    }
    let lower = trimmed.to_ascii_lowercase();
    for placeholder in ["todo:", "tbd", "placeholder", "<insert", "lorem ipsum"] {
        if lower.contains(placeholder) {
            bail!("release notes contain placeholder text: {placeholder}");
        }
    }
    let violations = scan_release_hygiene_content(path, &content);
    if !violations.is_empty() {
        bail!(
            "release notes contain release hygiene violations:\n{}",
            violations.join("\n")
        );
    }
    Ok(())
}

fn release_notes_authoring_instructions(
    latest_tag: Option<&str>,
    tag_name: &str,
    next_version: &Version,
    context_path: Option<&str>,
    dry_run: bool,
) -> String {
    let (preferred_heading, tag_heading) = release_notes_headings(tag_name, next_version);
    let notes_path = release_notes_path_relative(tag_name);
    let context_step = context_path.map_or_else(
        || {
            let range = latest_tag.map_or_else(|| "HEAD".to_string(), |tag| format!("{tag}..HEAD"));
            format!(
                "  1. Read `git log --no-merges {range}` to learn what changed in this release."
            )
        },
        |path| {
            format!("  1. Read {path} for this release's commit log, changed files, and diffstat.")
        },
    );
    let retry = if dry_run {
        "  5. Re-run the same `cargo xtask release --dry-run` command."
    } else {
        "  5. Re-run the same `cargo xtask release` command."
    };

    format!(
        "The release workflow does not write release notes. Author them, then run the release \
         again.\n\n\
         If you are an agent running this command, do this now instead of stopping:\n\
         {context_step}\n\
         \x20 2. Read the two or three most recent files in {RELEASE_NOTES_DIR}/ for tone, \
         structure, and level of detail.\n\
         \x20 3. Write {notes_path} yourself, in your own words.\n\
         \x20 4. Requirements:\n\
         \x20    - First line exactly `{preferred_heading}` (or `{tag_heading}`).\n\
         \x20    - Lead with user-facing changes under `## Highlights`.\n\
         \x20    - Say what changed for someone running Scryer, not which files or commits \
         changed.\n\
         \x20    - No placeholder text (`TODO:`, `TBD`, `placeholder`, `<insert`).\n\
         \x20    - No AI, agent, or release-process markers.\n\
         \x20    - No local filesystem paths.\n\
         {retry}"
    )
}

fn require_release_notes(
    ctx: &TaskContext,
    latest_tag: Option<&str>,
    tag_name: &str,
    next_version: &Version,
    dry_run: bool,
) -> Result<PathBuf> {
    let notes_path = release_notes_path(ctx, tag_name);
    let notes_relative = release_notes_path_relative(tag_name);
    let problem = if notes_path.is_file() {
        validate_release_notes_document(&notes_path, tag_name, next_version)
            .err()
            .map(|error| format!("release notes at {notes_relative} are not usable: {error:#}"))
    } else {
        Some(format!(
            "release notes are missing: {notes_relative} does not exist"
        ))
    };

    let Some(problem) = problem else {
        return Ok(notes_path);
    };

    let context_relative = write_release_notes_context(ctx, latest_tag, tag_name, next_version)
        .ok()
        .and_then(|path| relative_to_repo_root(ctx, &path).ok());
    let instructions = release_notes_authoring_instructions(
        latest_tag,
        tag_name,
        next_version,
        context_relative.as_deref(),
        dry_run,
    );
    bail!("{problem}\n\n{instructions}")
}

#[derive(Clone, Copy)]
struct UpgradeManifestAssetSpec {
    platform: UpgradePlatform,
    arch: UpgradeArchitecture,
    channel: UpgradeChannel,
    archive: UpgradeArchive,
    asset_name: &'static str,
}

const UPGRADE_MANIFEST_ASSETS: [UpgradeManifestAssetSpec; 8] = [
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Linux,
        arch: UpgradeArchitecture::X86_64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-linux-x86_64-portable.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Linux,
        arch: UpgradeArchitecture::Arm64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-linux-arm64-portable.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Darwin,
        arch: UpgradeArchitecture::X86_64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-darwin-x86_64-portable.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Darwin,
        arch: UpgradeArchitecture::Arm64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-darwin-arm64-portable.tar.gz",
    },
    // The human-facing `scryer-windows-<arch>.zip` download is deliberately not
    // listed here: the upgrade channel ships the same `.tar.gz` container on
    // every platform so the engine needs exactly one archive reader.
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Windows,
        arch: UpgradeArchitecture::X86_64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-windows-x86_64-portable.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Windows,
        arch: UpgradeArchitecture::Arm64,
        channel: UpgradeChannel::Portable,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-windows-arm64-portable.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Windows,
        arch: UpgradeArchitecture::X86_64,
        channel: UpgradeChannel::Msi,
        archive: UpgradeArchive::Msi,
        asset_name: "scryer-windows-x86_64.msi",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Windows,
        arch: UpgradeArchitecture::Arm64,
        channel: UpgradeChannel::Msi,
        archive: UpgradeArchive::Msi,
        asset_name: "scryer-windows-arm64.msi",
    },
];

/// Artifacts that exist only in the v2 manifest.
///
/// The v1 schema is frozen and its parser rejects any value it has never seen,
/// so a v1 manifest carrying one of these would be rejected in full by every
/// shipped client. They are therefore appended to the v2 manifest only.
///
/// Each of these is the notarized `Scryer.app` bundle, archived with the bundle
/// directory at its root.
const UPGRADE_MANIFEST_V2_ONLY_ASSETS: [UpgradeManifestAssetSpec; 2] = [
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Darwin,
        arch: UpgradeArchitecture::X86_64,
        channel: UpgradeChannel::App,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-darwin-x86_64.app.tar.gz",
    },
    UpgradeManifestAssetSpec {
        platform: UpgradePlatform::Darwin,
        arch: UpgradeArchitecture::Arm64,
        channel: UpgradeChannel::App,
        archive: UpgradeArchive::TarGz,
        asset_name: "scryer-darwin-arm64.app.tar.gz",
    },
];

fn run_ci_upgrade_manifest(ctx: &TaskContext, args: UpgradeManifestArgs) -> Result<()> {
    step("Generating signed upgrade manifest");
    let version = normalize_upgrade_manifest_version(&args.version)?;
    let tag = args.tag.trim();
    if tag.is_empty() {
        bail!("upgrade manifest tag must not be empty");
    }
    let repository = normalize_github_repository(&args.repository)?;
    let artifacts_dir = resolve_ci_path(ctx, args.artifacts_dir);
    let output = resolve_ci_path(ctx, args.output);
    let raw = match args.schema {
        UpgradeManifestGeneration::V1 => {
            generate_upgrade_manifest(&version, tag, &repository, &artifacts_dir)?
        }
        UpgradeManifestGeneration::V2 => {
            generate_upgrade_manifest_v2(&version, tag, &repository, &artifacts_dir)?
        }
    };

    if let Some(parent) = output.parent().filter(|path| !path.is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&output, raw).with_context(|| format!("failed to write {}", output.display()))?;
    ok(format!(
        "Generated upgrade manifest at {}",
        output.display()
    ));
    Ok(())
}

fn resolve_ci_path(ctx: &TaskContext, path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        ctx.repo_root.join(path)
    }
}

fn normalize_upgrade_manifest_version(raw: &str) -> Result<String> {
    let version = Version::parse(raw.trim()).with_context(|| {
        format!("upgrade manifest version must be major.minor.patch, got {raw}")
    })?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        bail!("upgrade manifest version must not include prerelease or build metadata");
    }
    Ok(version.to_string())
}

fn generate_upgrade_manifest(
    version: &str,
    tag: &str,
    repository: &str,
    artifacts_dir: &Path,
) -> Result<Vec<u8>> {
    let mut artifacts = UPGRADE_MANIFEST_ASSETS
        .iter()
        .copied()
        .map(|spec| collect_upgrade_manifest_artifact(spec, repository, tag, artifacts_dir))
        .collect::<Result<Vec<_>>>()?;
    artifacts.sort_by_key(upgrade_manifest_artifact_sort_key);

    let manifest = UpgradeManifest {
        schema: UPGRADE_MANIFEST_SCHEMA_VERSION.to_string(),
        tag: tag.to_string(),
        version: version.to_string(),
        artifacts,
    };
    let mut raw = serde_json::to_vec_pretty(&manifest)?;
    raw.push(b'\n');
    Ok(raw)
}

/// Build the v2 manifest: every v1 artifact, plus the v2-only ones.
///
/// Deliberately the same collection, sorting and serialization as v1 — the only
/// differences are the schema string and the extra artifacts, so the two
/// manifests describe exactly the same release and cannot drift.
fn generate_upgrade_manifest_v2(
    version: &str,
    tag: &str,
    repository: &str,
    artifacts_dir: &Path,
) -> Result<Vec<u8>> {
    let mut artifacts = UPGRADE_MANIFEST_ASSETS
        .iter()
        .chain(UPGRADE_MANIFEST_V2_ONLY_ASSETS.iter())
        .copied()
        .map(|spec| collect_upgrade_manifest_artifact(spec, repository, tag, artifacts_dir))
        .collect::<Result<Vec<_>>>()?;
    artifacts.sort_by_key(upgrade_manifest_artifact_sort_key);

    let manifest = UpgradeManifest {
        schema: UPGRADE_MANIFEST_V2_SCHEMA_VERSION.to_string(),
        tag: tag.to_string(),
        version: version.to_string(),
        artifacts,
    };
    let mut raw = serde_json::to_vec_pretty(&manifest)?;
    raw.push(b'\n');
    Ok(raw)
}

fn collect_upgrade_manifest_artifact(
    spec: UpgradeManifestAssetSpec,
    repository: &str,
    tag: &str,
    artifacts_dir: &Path,
) -> Result<UpgradeArtifact> {
    let path = artifacts_dir.join(spec.asset_name);
    let bytes = fs::read(&path).with_context(|| {
        format!(
            "required upgrade manifest asset is missing or unreadable: {}",
            path.display()
        )
    })?;
    let members = match spec.archive {
        UpgradeArchive::TarGz => collect_tar_gz_members(&path, spec.asset_name)?,
        UpgradeArchive::Msi => Vec::new(),
    };

    Ok(UpgradeArtifact {
        platform: spec.platform,
        arch: spec.arch,
        channel: spec.channel,
        asset_name: spec.asset_name.to_string(),
        url: format!(
            "https://github.com/{repository}/releases/download/{tag}/{}",
            spec.asset_name
        ),
        size: bytes.len() as u64,
        blake3: blake3::hash(&bytes).to_hex().to_string(),
        archive: spec.archive,
        members,
    })
}

fn collect_tar_gz_members(path: &Path, asset_name: &str) -> Result<Vec<UpgradeArtifactMember>> {
    let file =
        fs::File::open(path).with_context(|| format!("failed to open {}", path.display()))?;
    let decoder = GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .with_context(|| format!("failed to read tar archive {}", path.display()))?;
    let mut members = Vec::new();
    for entry in entries {
        let entry =
            entry.with_context(|| format!("failed to read tar entry in {}", path.display()))?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_dir() {
            continue;
        }
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            bail!("upgrade archive {asset_name} contains a link entry");
        }
        if !entry_type.is_file() {
            bail!("upgrade archive {asset_name} contains a non-regular entry");
        }
        let member_path = archive_member_path(entry.path()?.as_ref(), asset_name)?;
        members.push(UpgradeArtifactMember {
            path: member_path,
            size: entry
                .header()
                .size()
                .with_context(|| format!("failed to read tar member size in {asset_name}"))?,
            executable: entry
                .header()
                .mode()
                .with_context(|| format!("failed to read tar member mode in {asset_name}"))?
                & 0o111
                != 0,
        });
    }
    sort_and_validate_archive_members(&mut members, asset_name)?;
    Ok(members)
}

fn archive_member_path(path: &Path, asset_name: &str) -> Result<String> {
    let value = path
        .to_str()
        .ok_or_else(|| anyhow!("upgrade archive {asset_name} contains a non-UTF-8 member path"))?;
    if value.is_empty()
        || value.starts_with('/')
        || path.is_absolute()
        || has_windows_drive_prefix(value)
    {
        bail!("upgrade archive {asset_name} contains an absolute member path: {value}");
    }
    if value.contains('\\') {
        bail!("upgrade archive {asset_name} contains a backslash member path: {value}");
    }
    if path
        .components()
        .any(|component| component == std::path::Component::ParentDir)
    {
        bail!("upgrade archive {asset_name} contains a parent member path: {value}");
    }
    Ok(value.to_string())
}

fn has_windows_drive_prefix(path: &str) -> bool {
    path.as_bytes().get(1) == Some(&b':')
        && path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
}

fn sort_and_validate_archive_members(
    members: &mut [UpgradeArtifactMember],
    asset_name: &str,
) -> Result<()> {
    members.sort_by(|left, right| left.path.cmp(&right.path));
    if let Some(duplicate) = members
        .array_windows::<2>()
        .find(|pair| pair[0].path == pair[1].path)
        .map(|pair| &pair[0].path)
    {
        bail!("upgrade archive {asset_name} contains duplicate member path: {duplicate}");
    }
    Ok(())
}

fn upgrade_manifest_artifact_sort_key(
    artifact: &UpgradeArtifact,
) -> (&'static str, &'static str, &'static str) {
    (
        upgrade_platform_name(artifact.platform),
        upgrade_architecture_name(artifact.arch),
        upgrade_channel_name(artifact.channel),
    )
}

fn upgrade_platform_name(platform: UpgradePlatform) -> &'static str {
    match platform {
        UpgradePlatform::Darwin => "darwin",
        UpgradePlatform::Linux => "linux",
        UpgradePlatform::Windows => "windows",
    }
}

fn upgrade_architecture_name(architecture: UpgradeArchitecture) -> &'static str {
    match architecture {
        UpgradeArchitecture::Arm64 => "arm64",
        UpgradeArchitecture::Armv7 => "armv7",
        UpgradeArchitecture::I686 => "i686",
        UpgradeArchitecture::X86_64 => "x86_64",
    }
}

fn upgrade_channel_name(channel: UpgradeChannel) -> &'static str {
    match channel {
        UpgradeChannel::App => "app",
        UpgradeChannel::Msi => "msi",
        UpgradeChannel::Portable => "portable",
    }
}

fn run_ci_winget(ctx: &TaskContext, args: WingetArgs) -> Result<()> {
    step("Preparing WinGet MSI manifests");
    let version = normalize_winget_version(&args.version)?;
    let tag_name = args
        .tag
        .unwrap_or_else(|| format!("scryer-v{version}"))
        .trim()
        .to_string();
    let expected_tag = format!("scryer-v{version}");
    if tag_name != expected_tag {
        bail!("WinGet tag/version mismatch: expected {expected_tag}, got {tag_name}");
    }
    let repository = normalize_github_repository(&args.repository)?;
    let release_date = args
        .release_date
        .unwrap_or_else(|| Utc::now().date_naive().to_string());
    validate_winget_release_date(&release_date)?;

    let artifacts_dir = if args.artifacts_dir.is_absolute() {
        args.artifacts_dir
    } else {
        ctx.repo_root.join(args.artifacts_dir)
    };
    let output_dir = if args.output_dir.is_absolute() {
        args.output_dir
    } else {
        ctx.repo_root.join(args.output_dir)
    };
    let artifacts = collect_winget_artifacts(&repository, &tag_name, &version, &artifacts_dir)?;
    let manifest_dir = write_winget_manifests(&output_dir, &version, &release_date, &artifacts)?;

    ok(format!(
        "Generated WinGet manifests in {}",
        manifest_dir.display()
    ));
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WingetArtifact {
    architecture: &'static str,
    asset_name: &'static str,
    installer_url: String,
    installer_sha256: String,
    product_code: String,
}

#[derive(Debug, Deserialize)]
struct WingetMsiMetadata {
    architecture: String,
    product_code: String,
    version: String,
}

fn normalize_winget_version(raw: &str) -> Result<Version> {
    let trimmed = raw.trim();
    let version = trimmed
        .strip_prefix("scryer-v")
        .or_else(|| trimmed.strip_prefix('v'))
        .unwrap_or(trimmed);
    Version::parse(version).with_context(|| format!("invalid Scryer version: {raw}"))
}

fn normalize_github_repository(raw: &str) -> Result<String> {
    let repository = raw.trim().trim_matches('/').to_string();
    let mut parts = repository.split('/');
    let owner = parts.next().filter(|part| !part.is_empty());
    let name = parts.next().filter(|part| !part.is_empty());
    if owner.is_none() || name.is_none() || parts.next().is_some() || repository.contains("://") {
        bail!("GitHub repository must be owner/name, got {raw}");
    }
    Ok(repository)
}

fn validate_winget_release_date(release_date: &str) -> Result<()> {
    NaiveDate::parse_from_str(release_date, "%Y-%m-%d")
        .with_context(|| format!("release date must be YYYY-MM-DD, got {release_date}"))?;
    Ok(())
}

fn collect_winget_artifacts(
    repository: &str,
    tag_name: &str,
    version: &Version,
    artifacts_dir: &Path,
) -> Result<Vec<WingetArtifact>> {
    let artifacts = [
        ("x64", WINGET_WINDOWS_X64_ASSET, WINGET_WINDOWS_X64_METADATA),
        (
            "arm64",
            WINGET_WINDOWS_ARM64_ASSET,
            WINGET_WINDOWS_ARM64_METADATA,
        ),
    ];

    artifacts
        .into_iter()
        .map(|(architecture, asset_name, metadata_name)| {
            let path = artifacts_dir.join(asset_name);
            validate_winget_msi(&path)?;
            let metadata_path = artifacts_dir.join(metadata_name);
            let metadata: WingetMsiMetadata = serde_json::from_slice(
                &fs::read(&metadata_path)
                    .with_context(|| format!("failed to read {}", metadata_path.display()))?,
            )
            .with_context(|| format!("failed to parse {}", metadata_path.display()))?;
            if metadata.architecture != architecture {
                bail!(
                    "{} architecture must be {architecture}, got {}",
                    metadata_path.display(),
                    metadata.architecture
                );
            }
            if metadata.version != version.to_string() {
                bail!(
                    "{} version must be {version}, got {}",
                    metadata_path.display(),
                    metadata.version
                );
            }
            if !is_msi_product_code(&metadata.product_code) {
                bail!(
                    "{} does not contain a valid MSI ProductCode: {}",
                    metadata_path.display(),
                    metadata.product_code
                );
            }
            let bytes =
                fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
            let installer_sha256 = sha256_hex(&bytes).to_ascii_uppercase();
            let installer_url = format!(
                "https://github.com/{repository}/releases/download/{tag_name}/{asset_name}"
            );
            Ok(WingetArtifact {
                architecture,
                asset_name,
                installer_url,
                installer_sha256,
                product_code: metadata.product_code,
            })
        })
        .collect()
}

fn validate_winget_msi(path: &Path) -> Result<()> {
    let bytes = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return Ok(());
    }
    bail!("{} is not an MSI compound document", path.display())
}

fn is_msi_product_code(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 38
        && bytes.first() == Some(&b'{')
        && bytes.last() == Some(&b'}')
        && bytes[1..37].iter().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                *byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn write_winget_manifests(
    output_dir: &Path,
    version: &Version,
    release_date: &str,
    artifacts: &[WingetArtifact],
) -> Result<PathBuf> {
    let manifest_dir = output_dir
        .join(WINGET_PACKAGE_IDENTIFIER)
        .join(version.to_string());
    if manifest_dir.exists() {
        fs::remove_dir_all(&manifest_dir)
            .with_context(|| format!("failed to clear {}", manifest_dir.display()))?;
    }
    fs::create_dir_all(&manifest_dir)
        .with_context(|| format!("failed to create {}", manifest_dir.display()))?;

    write_text_file(
        &manifest_dir.join(format!("{WINGET_PACKAGE_IDENTIFIER}.yaml")),
        &winget_version_manifest(version),
    )?;
    write_text_file(
        &manifest_dir.join(format!("{WINGET_PACKAGE_IDENTIFIER}.locale.en-US.yaml")),
        &winget_locale_manifest(version),
    )?;
    write_text_file(
        &manifest_dir.join(format!("{WINGET_PACKAGE_IDENTIFIER}.installer.yaml")),
        &winget_installer_manifest(version, release_date, artifacts),
    )?;
    Ok(manifest_dir)
}

fn write_text_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("failed to write {}", path.display()))
}

fn winget_version_manifest(version: &Version) -> String {
    format!(
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.{WINGET_MANIFEST_VERSION}.schema.json\n\n\
PackageIdentifier: {WINGET_PACKAGE_IDENTIFIER}\n\
PackageVersion: {version}\n\
DefaultLocale: en-US\n\
ManifestType: version\n\
ManifestVersion: {WINGET_MANIFEST_VERSION}\n"
    )
}

fn winget_locale_manifest(version: &Version) -> String {
    format!(
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.{WINGET_MANIFEST_VERSION}.schema.json\n\n\
PackageIdentifier: {WINGET_PACKAGE_IDENTIFIER}\n\
PackageVersion: {version}\n\
PackageLocale: en-US\n\
Publisher: Scryer Media\n\
PublisherUrl: https://www.scryer.media/\n\
PublisherSupportUrl: https://github.com/scryer-media/scryer/issues\n\
Author: Scryer Media\n\
PackageName: {WINGET_PACKAGE_NAME}\n\
PackageUrl: https://github.com/scryer-media/scryer\n\
License: GPL-3.0\n\
LicenseUrl: https://github.com/scryer-media/scryer/blob/main/LICENSE\n\
Copyright: Copyright (c) Scryer Media\n\
ShortDescription: Self-hosted media acquisition and management platform.\n\
Description: Scryer is a self-hosted media acquisition and management platform.\n\
Moniker: {WINGET_MONIKER}\n\
Tags:\n\
- media\n\
- movies\n\
- self-hosted\n\
- series\n\
ReleaseNotesUrl: https://github.com/scryer-media/scryer/releases/tag/scryer-v{version}\n\
ManifestType: defaultLocale\n\
ManifestVersion: {WINGET_MANIFEST_VERSION}\n"
    )
}

/// `UpgradeBehavior: install` is load-bearing. A Scryer uninstall now removes
/// the user's desktop profile — database included — so `uninstallPrevious`
/// would make every `winget upgrade` wipe the user's library data. The MSI
/// declares a major upgrade, so installing over the previous version is both
/// supported and what keeps settings and history.
fn winget_installer_manifest(
    version: &Version,
    release_date: &str,
    artifacts: &[WingetArtifact],
) -> String {
    let installers = artifacts
        .iter()
        .map(|artifact| {
            format!(
                "- Architecture: {}\n  InstallerUrl: {}\n  InstallerSha256: {}\n  ProductCode: '{}'",
                artifact.architecture,
                artifact.installer_url,
                artifact.installer_sha256,
                artifact.product_code,
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.{WINGET_MANIFEST_VERSION}.schema.json\n\n\
PackageIdentifier: {WINGET_PACKAGE_IDENTIFIER}\n\
PackageVersion: {version}\n\
InstallerType: msi\n\
UpgradeBehavior: install\n\
ReleaseDate: {release_date}\n\
Installers:\n\
{installers}\n\
ManifestType: installer\n\
ManifestVersion: {WINGET_MANIFEST_VERSION}\n"
    )
}

/// Whether every changed path is one the cached validation never read.
///
/// The release tool's own sources are deliberately excluded: they hold the
/// validation the cache stands in for, so a change there can add or tighten a
/// release-blocking check that the cached run never executed.
fn release_dry_run_tooling_paths_only<'a>(paths: impl IntoIterator<Item = &'a Path>) -> bool {
    paths
        .into_iter()
        .all(|path| path.starts_with(".github/workflows"))
}

fn release_dry_run_product_inputs_match(
    ctx: &TaskContext,
    validated_commit: &str,
    current_commit: &str,
) -> Result<bool> {
    let ancestor = ctx
        .command_in("git", &ctx.repo_root)
        .args([
            "merge-base",
            "--is-ancestor",
            validated_commit,
            current_commit,
        ])
        .output()?;
    match ancestor.status.code() {
        Some(0) => {}
        Some(1) => return Ok(false),
        _ => bail!("could not verify dry-run commit ancestry"),
    }
    // Include both sides of renames so moving an application input into a
    // tooling directory cannot hide its removal from the validated tree.
    let paths = git_path_output(
        ctx,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            validated_commit,
            current_commit,
            "--",
        ],
    )?;
    let relative_paths = paths
        .iter()
        .map(|path| path.strip_prefix(&ctx.repo_root))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(release_dry_run_tooling_paths_only(relative_paths))
}

fn release_dry_run_cache_rejection_reason(
    cache: &ReleaseDryRunCache,
    expected: &ReleaseDryRunExpectations<'_>,
) -> Option<String> {
    if !cache.success {
        return Some("previous dry run did not complete successfully".to_string());
    }
    if cache.git_commit != expected.git_commit {
        return Some("HEAD commit changed since dry run".to_string());
    }
    if cache.release_args != expected.release_args {
        return Some("release arguments changed since dry run".to_string());
    }
    if cache.latest_tag_seen.as_deref() != expected.latest_tag_seen {
        return Some("latest release tag changed since dry run".to_string());
    }
    if cache.next_version != expected.next_version {
        return Some("computed next version changed since dry run".to_string());
    }
    if cache.tag_name != expected.tag_name {
        return Some("computed release tag changed since dry run".to_string());
    }
    if cache.release_notes_path.as_deref() != Some(expected.release_notes_path) {
        return Some("release notes path changed since dry run".to_string());
    }
    if cache.release_notes_sha256.as_deref() != Some(expected.release_notes_sha256) {
        return Some("release notes changed since dry run".to_string());
    }
    if expected.trust_root_sha256.is_none()
        || cache.trust_root_sha256.as_deref() != expected.trust_root_sha256
    {
        return Some("Sigstore trust root is missing or changed since dry run".to_string());
    }
    let validated_steps = cache
        .validated_steps
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let missing_steps = expected
        .validation_scope
        .required_steps()
        .iter()
        .copied()
        .filter(|step| !validated_steps.contains(step))
        .collect::<Vec<_>>();
    if !missing_steps.is_empty() {
        return Some(format!(
            "dry run did not record required release-blocking validations: {}",
            missing_steps.join(", ")
        ));
    }
    None
}

fn graphql_api_baseline_version() -> Version {
    Version::parse(GRAPHQL_API_BASELINE_VERSION)
        .expect("GraphQL API baseline version should be valid semver")
}

fn allow_missing_previous_graphql_schema(next_version: &Version) -> bool {
    *next_version == graphql_api_baseline_version()
}

fn next_version(current: &Version, bump: VersionBump) -> Version {
    let mut next = current.clone();
    match bump {
        VersionBump::Patch => {
            next.patch += 1;
        }
        VersionBump::Minor => {
            next.minor += 1;
            next.patch = 0;
        }
        VersionBump::Major => {
            next.major += 1;
            next.minor = 0;
            next.patch = 0;
        }
    }
    next.pre = Default::default();
    next.build = Default::default();
    next
}

fn workspace_member_tomls(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    let manifest = fs::read_to_string(ctx.path("Cargo.toml"))?;
    let workspace: TomlValue =
        toml::from_str(&manifest).context("failed to parse workspace Cargo.toml")?;
    let members = workspace
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(TomlValue::as_array)
        .ok_or_else(|| anyhow!("workspace.members missing from Cargo.toml"))?;

    let mut files = Vec::new();
    for member in members {
        let member = member
            .as_str()
            .ok_or_else(|| anyhow!("workspace member is not a string"))?;
        files.push(ctx.repo_root.join(member).join("Cargo.toml"));
    }
    Ok(files)
}

fn package_name(path: &Path) -> Result<String> {
    let manifest = fs::read_to_string(path)
        .with_context(|| format!("failed to read package manifest {}", path.display()))?;
    let document: TomlValue = toml::from_str(&manifest)
        .with_context(|| format!("failed to parse package manifest {}", path.display()))?;
    document
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(TomlValue::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| anyhow!("package.name missing from {}", path.display()))
}

fn scryer_release_member_tomls(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    workspace_member_tomls(ctx)?
        .into_iter()
        .filter_map(|path| match package_name(&path) {
            Ok(name) if !is_scryer_app_release_package(&name) => {
                println!("   excluded non-app release package: {name}");
                None
            }
            Ok(_) => Some(Ok(path)),
            Err(error) => Some(Err(error)),
        })
        .collect()
}

fn is_scryer_app_release_package(name: &str) -> bool {
    !matches!(
        name,
        PLUGIN_SDK_PACKAGE
            | "xtask"
            | "xtask-release"
            | "xtask-migrations"
            | "xtask-support"
            | "xtask-trust-root"
    )
}

fn bump_scryer_release_versions(ctx: &TaskContext, version: &Version) -> Result<()> {
    let manifests = scryer_release_member_tomls(ctx)?;
    if manifests.is_empty() {
        bail!("No workspace member Cargo.toml files found");
    }
    step(format!(
        "Updating Scryer application crate versions to {version}"
    ));
    for path in &manifests {
        if package_version(path)? != *version {
            write_package_version(path, version)?;
        }
        let name = path
            .parent()
            .and_then(Path::file_name)
            .and_then(OsStr::to_str)
            .unwrap_or("unknown");
        println!("   version: {name} → {version}");
    }
    ok(format!("{} crates set to {version}", manifests.len()));
    Ok(())
}

fn require_scryer_release_versions(ctx: &TaskContext, version: &Version) -> Result<()> {
    let manifests = scryer_release_member_tomls(ctx)?;
    if manifests.is_empty() {
        bail!("No workspace member Cargo.toml files found");
    }
    for path in manifests {
        if package_version(&path)? != *version {
            bail!(
                "{} is not at target version {version}; run a new release dry run",
                path.display()
            );
        }
    }
    Ok(())
}

fn write_package_version(path: &Path, version: &Version) -> Result<()> {
    let mut document = fs::read_to_string(path)?
        .parse::<DocumentMut>()
        .with_context(|| format!("failed to parse {}", path.display()))?;
    document["package"]["version"] = value(version.to_string());
    fs::write(path, document.to_string())?;
    Ok(())
}

/// Re-locks the workspace packages whose version the release just bumped, in
/// every tracked lockfile. A release never moves a registry or git
/// dependency: those change only through a deliberate dependency update.
fn refresh_release_cargo_lockfile(ctx: &TaskContext) -> Result<()> {
    // The workspace lockfile first, then the independently rooted projects:
    // they pin the bumped crates by path, so their lockfiles go stale with the
    // manifests and `--locked` then fails there.
    let mut cargo_lockfiles = vec![ctx.path("Cargo.lock")];
    cargo_lockfiles.extend(independent_cargo_lockfiles(ctx)?);
    for cargo_lock in cargo_lockfiles {
        let cargo_dir = cargo_lock
            .parent()
            .context("tracked Cargo.lock did not have a parent directory")?;
        let display_path = cargo_lock.trim_prefix(&ctx.repo_root).display();
        step(format!(
            "Re-locking bumped workspace packages in {display_path}"
        ));
        let mut update = ctx.release_command_in("cargo", cargo_dir);
        update.args(RELEASE_LOCKFILE_REFRESH_ARGS);
        run_checked(&mut update)?;

        let mut metadata = ctx.release_command_in("cargo", cargo_dir);
        metadata.args(["metadata", "--locked", "--format-version", "1"]);
        metadata.stdout(Stdio::null());
        run_checked(&mut metadata)?;
        ok(format!(
            "{display_path} re-locked and locked metadata passed"
        ));
    }
    Ok(())
}

/// The `cargo` arguments that refresh a lockfile after a version bump.
/// `--workspace` re-locks only the path packages whose version moved and
/// leaves every registry and git dependency where it was.
const RELEASE_LOCKFILE_REFRESH_ARGS: [&str; 2] = ["update", "--workspace"];

/// Tracked lockfiles other than the release workspace's own.
fn independent_cargo_lockfiles(ctx: &TaskContext) -> Result<Vec<PathBuf>> {
    let workspace_lock = ctx.path("Cargo.lock");
    Ok(git_tracked_cargo_lockfiles(ctx)?
        .into_iter()
        .filter(|path| *path != workspace_lock)
        .collect())
}

fn package_version(path: &Path) -> Result<Version> {
    let manifest = fs::read_to_string(path)
        .with_context(|| format!("failed to read package manifest {}", path.display()))?;
    let document: TomlValue = toml::from_str(&manifest)
        .with_context(|| format!("failed to parse package manifest {}", path.display()))?;
    let version = document
        .get("package")
        .and_then(|package| package.get("version"))
        .and_then(TomlValue::as_str)
        .ok_or_else(|| anyhow!("package.version missing from {}", path.display()))?;
    Version::parse(version).with_context(|| format!("invalid package.version {version}"))
}

fn parse_sdk_release_version(raw: &str) -> Result<Version> {
    let version = raw.trim();
    if version.is_empty() {
        bail!("SDK release version is required");
    }
    if version.starts_with('v') {
        bail!("pass SDK versions as plain semver, for example 1.0.0, not v1.0.0");
    }
    Version::parse(version).with_context(|| format!("invalid SDK release version {version}"))
}

fn sdk_release_tag_name(version: &Version) -> String {
    format!("{PLUGIN_SDK_TAG_PREFIX}{version}")
}

fn sdk_runtime_version_from_source(source: &str) -> Result<Version> {
    const PREFIX: &str = "pub const SDK_VERSION: &str = \"";
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(PREFIX) {
            let version = rest
                .strip_suffix("\";")
                .ok_or_else(|| anyhow!("SDK_VERSION declaration is malformed"))?;
            return Version::parse(version)
                .with_context(|| format!("invalid SDK_VERSION constant {version}"));
        }
    }
    bail!("SDK_VERSION declaration missing");
}

fn sdk_runtime_version(path: &Path) -> Result<Version> {
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    sdk_runtime_version_from_source(&source)
}

fn replace_sdk_runtime_version(source: &str, version: &Version) -> Result<String> {
    const PREFIX: &str = "pub const SDK_VERSION: &str = \"";
    let mut replaced = 0usize;
    let mut output = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with(PREFIX) {
            let indent_len = line.len() - trimmed.len();
            output.push(format!(
                "{}pub const SDK_VERSION: &str = \"{version}\";",
                &line[..indent_len]
            ));
            replaced += 1;
        } else {
            output.push(line.to_string());
        }
    }
    if replaced != 1 {
        bail!("expected exactly one SDK_VERSION declaration, found {replaced}");
    }
    let mut next = output.join("\n");
    if source.ends_with('\n') {
        next.push('\n');
    }
    Ok(next)
}

fn write_sdk_runtime_version(path: &Path, version: &Version) -> Result<()> {
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    fs::write(path, replace_sdk_runtime_version(&source, version)?)
        .with_context(|| format!("failed to write {}", path.display()))
}

fn validate_sdk_version_sync(ctx: &TaskContext, expected: &Version) -> Result<()> {
    let manifest_version = package_version(&ctx.path(PLUGIN_SDK_MANIFEST))?;
    let runtime_version = sdk_runtime_version(&ctx.path(PLUGIN_SDK_LIB))?;
    if manifest_version != *expected {
        bail!("SDK package version is {manifest_version}, expected {expected}");
    }
    if runtime_version != *expected {
        bail!("SDK_VERSION is {runtime_version}, expected {expected}");
    }
    Ok(())
}

fn status_path(line: &str) -> Option<String> {
    let path = line.get(3..)?.trim();
    let path = path.rsplit_once(" -> ").map_or(path, |(_, next)| next);
    Some(path.trim_matches('"').to_string())
}

fn sdk_release_scoped_path(path: &str) -> bool {
    path == "Cargo.lock"
        || path == ".github/workflows/plugin-sdk.yml"
        || path == "xtask/Cargo.toml"
        || path == "xtask/src/main.rs"
        || path.starts_with("crates/scryer-plugin-sdk/")
}

fn ensure_sdk_release_worktree_scope(ctx: &TaskContext) -> Result<()> {
    let status = git_capture(ctx, &["status", "--porcelain", "--untracked-files=no"])?;
    let unrelated = status
        .lines()
        .filter_map(status_path)
        .filter(|path| !sdk_release_scoped_path(path))
        .collect::<Vec<_>>();
    if !unrelated.is_empty() {
        bail!(
            "SDK release has unrelated tracked changes:\n{}",
            unrelated
                .iter()
                .map(|path| format!("  - {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    Ok(())
}

struct FileSnapshot {
    path: PathBuf,
    bytes: Option<Vec<u8>>,
}

fn snapshot_files(paths: &[PathBuf]) -> Result<Vec<FileSnapshot>> {
    paths
        .iter()
        .map(|path| {
            let bytes = if path.exists() {
                Some(fs::read(path).with_context(|| format!("failed to read {}", path.display()))?)
            } else {
                None
            };
            Ok(FileSnapshot {
                path: path.clone(),
                bytes,
            })
        })
        .collect()
}

fn restore_snapshots(snapshots: Vec<FileSnapshot>) -> Result<()> {
    for snapshot in snapshots {
        match snapshot.bytes {
            Some(bytes) => fs::write(&snapshot.path, bytes)
                .with_context(|| format!("failed to restore {}", snapshot.path.display()))?,
            None if snapshot.path.exists() => fs::remove_file(&snapshot.path)
                .with_context(|| format!("failed to remove {}", snapshot.path.display()))?,
            None => {}
        }
    }
    Ok(())
}

fn changed_file(ctx: &TaskContext, path: &Path) -> Result<bool> {
    let output = git_capture(ctx, &["status", "--short", "--", &path.to_string_lossy()])?;
    Ok(!output.trim().is_empty())
}

fn commit_tracked_changes(
    ctx: &TaskContext,
    paths: &[PathBuf],
    message: &str,
) -> Result<Option<String>> {
    if paths.is_empty() {
        return Ok(None);
    }

    let mut add = ctx.release_command_in("git", &ctx.repo_root);
    add.arg("add");
    add.args(paths);
    run_checked(&mut add)?;

    let mut commit = ctx.release_command_in("git", &ctx.repo_root);
    commit.args(["commit", "-m", message]);
    run_checked(&mut commit)?;

    Ok(Some(current_head_commit(ctx)?))
}

fn add_prod_package_args(command: &mut Command) {
    for package in SCRYER_PROD_PACKAGES {
        command.args(["-p", package]);
    }
}

const WINDOWS_CLIPPY_TARGET: &str = "x86_64-pc-windows-msvc";

/// The Unix launcher never builds for Windows, as in `.github/scripts/windows_ci.py`.
const WINDOWS_CLIPPY_EXCLUDED_PACKAGE: &str = "scryer-launcher";

/// Matches CI's clippy scope: the whole workspace except the xtask crates, every target
/// (tests and benches included) and every feature, so test and feature-gated code is linted
/// here instead of only in the native Windows lane.
fn ci_clippy_selection_args() -> Vec<&'static str> {
    let mut args = vec!["--locked", "--workspace"];
    for package in RELEASE_TEST_EXCLUDED_PACKAGES {
        args.extend(["--exclude", package]);
    }
    args.extend(["--all-targets", "--all-features"]);
    args
}

fn add_ci_clippy_package_args(command: &mut Command) {
    command.args(ci_clippy_selection_args());
}

fn run_clippy_ci(ctx: &TaskContext) -> Result<()> {
    run_clippy_host(ctx)?;
    run_clippy_windows(ctx)
}

fn run_clippy_host(ctx: &TaskContext) -> Result<()> {
    let manifest =
        fs::read_to_string(ctx.repo_root.join("Cargo.toml")).context("read root Cargo.toml")?;
    let unoptimized = clippy_unoptimized_config_args(&manifest)?;

    println!("Running cargo clippy for host target");
    let mut command = ctx.command_in("cargo", &ctx.repo_root);
    command.arg("clippy");
    add_ci_clippy_package_args(&mut command);
    command.args(&unoptimized);
    command.args(["--", "-D", "warnings"]);
    run_checked(&mut command)
}

fn run_clippy_windows(ctx: &TaskContext) -> Result<()> {
    let manifest =
        fs::read_to_string(ctx.repo_root.join("Cargo.toml")).context("read root Cargo.toml")?;
    let unoptimized = clippy_unoptimized_config_args(&manifest)?;
    if !command_available("cargo-xwin")? {
        warn("cargo-xwin not installed — installing");
        let mut install = ctx.command_in("cargo", &ctx.repo_root);
        install.args(["install", "--locked", "cargo-xwin"]);
        run_checked(&mut install)?;
    }
    let mut target = ctx.command_in("rustup", &ctx.repo_root);
    target.args(["target", "add", WINDOWS_CLIPPY_TARGET]);
    run_checked(&mut target)?;

    println!("Running cargo clippy for {WINDOWS_CLIPPY_TARGET}");
    let mut command = ctx.command_in("cargo", &ctx.repo_root);
    command.args(["xwin", "clippy", "--target", WINDOWS_CLIPPY_TARGET]);
    add_ci_clippy_package_args(&mut command);
    command.args(["--exclude", WINDOWS_CLIPPY_EXCLUDED_PACKAGE]);
    command.args(&unoptimized);
    // re_rav1d's build script picks nasm's debug format by the host, not the
    // target, so a debug build cross-compiled for Windows asks nasm for DWARF
    // in win64 objects, which it refuses. Without debug assertions it adds no
    // debug format.
    command.args([
        "--config",
        "profile.dev.package.re_rav1d.debug-assertions=false",
    ]);
    command.args(["--", "-D", "warnings"]);
    // Clippy never links, so regorus's Spectre library lookup only needs a real directory.
    command.env(
        "MSVC_SPECTRE_LIB_DIR_x86_64_pc_windows_msvc",
        &ctx.repo_root,
    );
    command.env("SCRYER_SKIP_WINDOWS_RESOURCES", "1");
    run_checked(&mut command)
}

/// Clippy never runs what it lints, so the packages the dev profile optimizes for
/// tests and local serving are reset here instead of slowing its build scripts.
fn clippy_unoptimized_config_args(manifest: &str) -> Result<Vec<String>> {
    let manifest: TomlValue = toml::from_str(manifest).context("parse root Cargo.toml")?;
    let packages = manifest
        .get("profile")
        .and_then(|profile| profile.get("dev"))
        .and_then(|dev| dev.get("package"))
        .and_then(TomlValue::as_table);
    Ok(packages
        .into_iter()
        .flat_map(|packages| packages.keys())
        .flat_map(|package| {
            [
                "--config".to_string(),
                format!("profile.dev.package.{package}.opt-level=0"),
            ]
        })
        .collect())
}

fn run_release(ctx: &TaskContext, args: ReleaseArgs) -> Result<()> {
    step("Determining next version");
    let latest_tag = latest_prefixed_tag(ctx, "scryer-v")?;
    let validation_scope = release_validation_scope(ctx, latest_tag.as_deref())?;
    let current_version = latest_tag
        .as_deref()
        .map(|tag| Version::parse(tag.trim_start_matches("scryer-v")))
        .transpose()?
        .unwrap_or_else(|| Version::new(0, 0, 0));
    let (bump, explicit) = parse_bump(&args)?;
    let release_args = release_args_signature(explicit.as_ref(), bump, args.allow_breaking_api);
    let next_version = explicit.unwrap_or_else(|| next_version(&current_version, bump));
    let tag_name = format!("scryer-v{next_version}");

    println!(
        "   Latest tag : {}",
        latest_tag.as_deref().unwrap_or("none")
    );
    println!("   Next tag   : {tag_name}");
    println!("   Validation : {}", validation_scope.label());
    if args.allow_breaking_api {
        println!(
            "   {YELLOW}Override   : breaking GraphQL API changes accepted (--allow-breaking-api){RESET}"
        );
    }
    if args.dry_run {
        println!("   {YELLOW}(dry run — local version bump, no tag or push){RESET}");
    }

    step("Pre-flight checks");
    let tags = git_capture(ctx, &["tag"])?;
    if tags.lines().any(|line| line == tag_name) {
        bail!("Tag {tag_name} already exists");
    }
    let branch = current_branch(ctx)?;
    let git_commit = current_head_commit(ctx)?;
    println!("   Branch : {branch}");
    require_app_release_branch(&branch, &next_version)?;
    require_main_merged(ctx)?;
    require_release_notes(
        ctx,
        latest_tag.as_deref(),
        &tag_name,
        &next_version,
        args.dry_run,
    )?;
    let release_notes_relative = release_notes_path_relative(&tag_name);
    println!("   Notes  : {release_notes_relative}");
    let status_at_start = git_status_porcelain(ctx)?;
    let worktree_clean_at_start = status_at_start.trim().is_empty();
    if !worktree_clean_at_start {
        if dirty_paths_are_release_notes_only(&status_at_start, &release_notes_relative) {
            println!(
                "   {YELLOW}Release notes are uncommitted; they join the release-prep commit{RESET}"
            );
        } else {
            prompt_continue_if_dirty(ctx)?;
        }
    }
    require_command("gh")?;
    run_scryer_release_container_contract_validation(ctx, "[release] ")?;
    ok("Pre-flight OK");

    let expected_release_notes_path = release_notes_path_relative(&tag_name);
    let expected_release_notes_file = ctx.path(&expected_release_notes_path);
    let expected_release_notes_sha256 = if args.dry_run {
        None
    } else if expected_release_notes_file.is_file() {
        Some(release_notes_sha256(&expected_release_notes_file)?)
    } else {
        None
    };

    let mut reused_dry_run_cache = false;
    if args.dry_run {
        clear_release_dry_run_cache(ctx)?;
        write_release_dry_run_cache(
            ctx,
            &ReleaseDryRunCache {
                success: false,
                created_at: Utc::now().to_rfc3339(),
                git_commit: git_commit.clone(),
                branch: branch.clone(),
                worktree_clean_at_start,
                release_args: release_args.clone(),
                latest_tag_seen: latest_tag.clone(),
                next_version: next_version.to_string(),
                tag_name: tag_name.clone(),
                validated_steps: Vec::new(),
                release_notes_path: None,
                release_notes_sha256: None,
                trust_root_sha256: None,
                failure_message: Some("dry run did not complete".to_string()),
            },
        )?;
    } else if expected_release_notes_sha256.is_none() {
        bail!(
            "release notes are missing for {tag_name}; write them, then run `cargo xtask release` again"
        );
    } else if worktree_clean_at_start && release_dry_run_cache_path(ctx).is_file() {
        match load_release_dry_run_cache(ctx) {
            Ok(cache) => {
                let next_version_text = next_version.to_string();
                let expected_release_notes_sha256 =
                    expected_release_notes_sha256.as_deref().unwrap_or_default();
                let trust_root_sha256 =
                    trust_root::verified_digest(&ctx.path(trust_root::DIRECTORY)).ok();
                let tooling_only_changes = cache.git_commit != git_commit
                    && release_dry_run_product_inputs_match(ctx, &cache.git_commit, &git_commit)?;
                let expected = ReleaseDryRunExpectations {
                    git_commit: if tooling_only_changes {
                        &cache.git_commit
                    } else {
                        &git_commit
                    },
                    validation_scope,
                    release_args: &release_args,
                    latest_tag_seen: latest_tag.as_deref(),
                    next_version: &next_version_text,
                    tag_name: &tag_name,
                    release_notes_path: &expected_release_notes_path,
                    release_notes_sha256: expected_release_notes_sha256,
                    trust_root_sha256: trust_root_sha256.as_deref(),
                };
                if let Some(reason) = release_dry_run_cache_rejection_reason(&cache, &expected) {
                    println!("   {YELLOW}Skipping dry-run cache reuse: {reason}{RESET}");
                } else {
                    require_scryer_release_versions(ctx, &next_version)?;
                    if tooling_only_changes {
                        step("Validating CI workflow changes since dry run");
                        let mut tests = ctx.command("cargo");
                        tests.args([
                            "nextest",
                            "run",
                            "-p",
                            "xtask-release",
                            "--locked",
                            "--no-fail-fast",
                        ]);
                        run_checked(&mut tests)?;
                        run_scryer_release_hygiene_validation(ctx, "[hygiene] ")?;
                        ok("Application inputs unchanged since dry run");
                    }
                    ok("Reused dry-run cache; skipping validations");
                    reused_dry_run_cache = true;
                }
            }
            Err(error) => {
                println!("   {YELLOW}Skipping dry-run cache reuse: {error:#}{RESET}");
            }
        }
    }

    if !args.dry_run && !reused_dry_run_cache {
        println!(
            "   {YELLOW}No matching dry run; applying the target version and running full \
             release validation before tag and push{RESET}"
        );
    }

    if !reused_dry_run_cache {
        let trust_root_sha256 = trust_root::materialize(ctx)?;
        let validation_result = match validation_scope {
            ReleaseValidationScope::Full => {
                run_scryer_validation(
                    ctx,
                    validation_scope,
                    latest_tag.as_deref(),
                    &next_version,
                    args.allow_breaking_api,
                )?;
                ok("Full release validation passed");
                Ok::<Vec<String>, anyhow::Error>(
                    validation_scope
                        .required_steps()
                        .iter()
                        .map(|step| (*step).to_string())
                        .collect(),
                )
            }
            ReleaseValidationScope::WebOnly => {
                step("Running web-only release validation");
                run_scryer_validation(
                    ctx,
                    validation_scope,
                    latest_tag.as_deref(),
                    &next_version,
                    args.allow_breaking_api,
                )?;
                ok("Web-only release validation passed");
                Ok(validation_scope
                    .required_steps()
                    .iter()
                    .map(|step| (*step).to_string())
                    .collect())
            }
            ReleaseValidationScope::MetaOnly => {
                step("Skipping application validation for CI/docs-only release");
                run_scryer_validation(
                    ctx,
                    validation_scope,
                    latest_tag.as_deref(),
                    &next_version,
                    args.allow_breaking_api,
                )?;
                ok("CI/docs-only release validation passed");
                Ok(validation_scope
                    .required_steps()
                    .iter()
                    .map(|step| (*step).to_string())
                    .collect())
            }
        };

        let validated_steps = validation_result?;
        step("Validating release notes");
        let release_notes_path = require_release_notes(
            ctx,
            latest_tag.as_deref(),
            &tag_name,
            &next_version,
            args.dry_run,
        )?;
        let release_notes_sha256 = release_notes_sha256(&release_notes_path)?;
        let release_notes_path_relative = relative_to_repo_root(ctx, &release_notes_path)?;
        ok(format!("Using {release_notes_path_relative}"));

        let mut prep_changed_paths = git_tracked_dirty_paths(ctx)?;
        maybe_add_changed_graphql_schema_artifact(ctx, &mut prep_changed_paths)?;
        if changed_file(ctx, &release_notes_path)?
            && !prep_changed_paths
                .iter()
                .any(|path| path == &release_notes_path)
        {
            prep_changed_paths.push(release_notes_path);
        }
        let final_git_commit = if !prep_changed_paths.is_empty() {
            step("Committing release-prep changes");
            let committed = commit_tracked_changes(
                ctx,
                &prep_changed_paths,
                &format!("release: prep scryer {next_version}"),
            )?
            .expect("non-empty tracked changes should produce a commit");
            ok(format!("Committed release-prep changes in {committed}"));
            committed
        } else {
            ok("No release-prep changes to commit");
            git_commit.clone()
        };

        if args.dry_run {
            write_release_dry_run_cache(
                ctx,
                &ReleaseDryRunCache {
                    success: true,
                    created_at: Utc::now().to_rfc3339(),
                    git_commit: final_git_commit,
                    branch: branch.clone(),
                    worktree_clean_at_start,
                    release_args: release_args.clone(),
                    latest_tag_seen: latest_tag.clone(),
                    next_version: next_version.to_string(),
                    tag_name: tag_name.clone(),
                    validated_steps,
                    release_notes_path: Some(release_notes_path_relative),
                    release_notes_sha256: Some(release_notes_sha256),
                    trust_root_sha256: Some(trust_root_sha256),
                    failure_message: None,
                },
            )?;
            println!(
                "\n{YELLOW}{BOLD}Dry run complete — target version validated; stopping before tag/push.{RESET}"
            );
            println!("  Version {next_version} validated OK.");
            println!(
                "  Dry-run cache: {}",
                release_dry_run_cache_path(ctx).display()
            );
            return Ok(());
        }
        ok("Release validation passed at the target version");
    }

    // origin/main can move while validation runs; re-check before tagging.
    step("Re-checking the release branch contains origin/main");
    require_main_merged(ctx)?;
    ok("Release branch contains origin/main");

    let workspace_tomls = scryer_release_member_tomls(ctx)?;
    require_scryer_release_versions(ctx, &next_version)?;

    if reused_dry_run_cache {
        ok("Reused dry-run cache for target-version validations");
    }

    if validation_scope == ReleaseValidationScope::Full {
        step("Running final cargo check at the target version");
        let mut cargo_check = ctx.release_command_in("cargo", &ctx.repo_root);
        cargo_check.arg("check");
        add_prod_package_args(&mut cargo_check);
        run_checked(&mut cargo_check)?;
        ok("cargo check passed");
    }

    step("Committing version bump");
    let mut changed = Vec::new();
    for path in &workspace_tomls {
        if changed_file(ctx, path)? {
            changed.push(path.clone());
        }
    }
    let cargo_lock = ctx.path("Cargo.lock");
    let npm_lock = ctx.path("apps/scryer-web/package-lock.json");
    if cargo_lock.exists() && changed_file(ctx, &cargo_lock)? {
        changed.push(cargo_lock.clone());
    }
    for independent_lock in independent_cargo_lockfiles(ctx)? {
        if changed_file(ctx, &independent_lock)? {
            changed.push(independent_lock);
        }
    }
    if npm_lock.exists() && changed_file(ctx, &npm_lock)? {
        changed.push(npm_lock.clone());
    }
    maybe_add_changed_graphql_schema_artifact(ctx, &mut changed)?;
    if !changed.is_empty() {
        let mut add = ctx.release_command_in("git", &ctx.repo_root);
        add.arg("add");
        add.args(&changed);
        run_checked(&mut add)?;
        let mut commit = ctx.release_command_in("git", &ctx.repo_root);
        commit.args([
            "commit",
            "-m",
            &format!("release: bump scryer to {next_version}"),
        ]);
        run_checked(&mut commit)?;
        ok("Committed version bump");
    } else {
        ok("Nothing to commit");
    }

    // Stable release artifacts and GHCR tags are intentionally retained.
    step(format!("Creating signed tag {tag_name}"));
    let mut tag = ctx.release_command_in("git", &ctx.repo_root);
    tag.args(["tag", "-s", &tag_name, "-m", &format!("Release {tag_name}")]);
    run_checked(&mut tag)?;
    ok(format!("Tag {tag_name} created"));

    step("Pushing to origin");
    let mut push_branch = ctx.release_command_in("git", &ctx.repo_root);
    push_branch.args(["push", "origin", &branch]);
    run_checked(&mut push_branch)?;
    let mut push_tag = ctx.release_command_in("git", &ctx.repo_root);
    push_tag.args(["push", "origin", &tag_name]);
    run_checked(&mut push_tag)?;
    ok(format!("Pushed {branch} and tag {tag_name}"));

    println!("\n{GREEN}{BOLD}Released {tag_name}{RESET}");
    Ok(())
}

fn run_sdk_release(ctx: &TaskContext, args: SdkReleaseArgs) -> Result<()> {
    step("Preparing plugin SDK release");
    let version = parse_sdk_release_version(&args.version)?;
    let tag_name = sdk_release_tag_name(&version);
    println!("   SDK version : {version}");
    println!("   Next tag    : {tag_name}");
    if args.dry_run {
        println!("   {YELLOW}(dry run — no commits, tags, or pushes){RESET}");
    }

    step("Pre-flight checks");
    let tags = git_capture(ctx, &["tag"])?;
    if tags.lines().any(|line| line == tag_name) {
        bail!("Tag {tag_name} already exists");
    }
    let branch = current_branch(ctx)?;
    println!("   Branch : {branch}");
    ensure_sdk_release_worktree_scope(ctx)?;
    ok("SDK release scope is clean");

    let sdk_manifest = ctx.path(PLUGIN_SDK_MANIFEST);
    let sdk_lib = ctx.path(PLUGIN_SDK_LIB);
    let cargo_lock = ctx.path("Cargo.lock");
    let snapshots = snapshot_files(&[sdk_manifest.clone(), sdk_lib.clone(), cargo_lock.clone()])?;

    step("Updating SDK version metadata");
    write_package_version(&sdk_manifest, &version)?;
    write_sdk_runtime_version(&sdk_lib, &version)?;
    validate_sdk_version_sync(ctx, &version)?;
    ok("SDK package version and SDK_VERSION match");

    step("Updating Cargo.lock metadata");
    let mut cargo_check = ctx.release_command_in("cargo", &ctx.repo_root);
    cargo_check.args(["check", "-p", PLUGIN_SDK_PACKAGE]);
    run_checked(&mut cargo_check)?;
    ok("Cargo.lock metadata refreshed");

    step("Running SDK validation");
    let mut cargo_test = ctx.release_command_in("cargo", &ctx.repo_root);
    cargo_test.args([
        "nextest",
        "run",
        "--locked",
        "--no-fail-fast",
        "-p",
        PLUGIN_SDK_PACKAGE,
    ]);
    run_checked(&mut cargo_test)?;
    let mut cargo_package = ctx.release_command_in("cargo", &ctx.repo_root);
    cargo_package.args([
        "package",
        "--locked",
        "-p",
        PLUGIN_SDK_PACKAGE,
        "--allow-dirty",
    ]);
    run_checked(&mut cargo_package)?;
    ok("SDK validation passed");

    if args.dry_run {
        restore_snapshots(snapshots)?;
        println!("\n{YELLOW}{BOLD}Dry run complete — stopping before commit/tag/push.{RESET}");
        println!("  SDK version {version} validated OK.");
        return Ok(());
    }

    step("Collecting SDK release changes");
    let status = git_capture(ctx, &["status", "--porcelain"])?;
    let mut changed = Vec::new();
    let mut unrelated = Vec::new();
    for path in status.lines().filter_map(status_path) {
        if sdk_release_scoped_path(&path) {
            changed.push(ctx.path(&path));
        } else {
            unrelated.push(path);
        }
    }
    if !unrelated.is_empty() {
        bail!(
            "SDK release produced unrelated changes:\n{}",
            unrelated
                .iter()
                .map(|path| format!("  - {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    if changed.is_empty() {
        ok("No SDK release file changes to commit; tagging current HEAD");
    } else {
        let mut add = ctx.release_command_in("git", &ctx.repo_root);
        add.arg("add");
        add.args(&changed);
        run_checked(&mut add)?;
        let mut commit = ctx.release_command_in("git", &ctx.repo_root);
        commit.args([
            "commit",
            "-m",
            &format!("release: publish scryer-plugin-sdk {version}"),
        ]);
        run_checked(&mut commit)?;
        ok("Committed SDK release");
    }

    step(format!("Creating signed tag {tag_name}"));
    let mut tag = ctx.release_command_in("git", &ctx.repo_root);
    tag.args(["tag", "-s", &tag_name, "-m", &format!("Release {tag_name}")]);
    run_checked(&mut tag)?;
    ok(format!("Tag {tag_name} created"));

    step("Pushing to origin");
    let mut push_branch = ctx.release_command_in("git", &ctx.repo_root);
    push_branch.args(["push", "origin", &branch]);
    run_checked(&mut push_branch)?;
    let mut push_tag = ctx.release_command_in("git", &ctx.repo_root);
    push_tag.args(["push", "origin", &tag_name]);
    run_checked(&mut push_tag)?;
    ok(format!("Pushed {branch} and tag {tag_name}"));
    println!("\n{GREEN}{BOLD}Released {tag_name}{RESET}");
    println!("  crates.io publish will run from the plugin-sdk GitHub Actions workflow.");
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReleaseValidationStage {
    VersionBump,
    WebAudit,
    RustAudit,
    RustFmt,
    WebLint,
    GraphqlCompare,
    /// After the schema refresh: the web tests validate documents against it.
    WebTest,
    Hygiene,
    WebBuild,
    ClippyWindows,
    ClippyHost,
    Nextest,
}

fn run_validation_stages(
    scope: ReleaseValidationScope,
    mut run: impl FnMut(ReleaseValidationStage) -> Result<()>,
) -> Result<()> {
    use ReleaseValidationStage::*;
    let stages: &[ReleaseValidationStage] = match scope {
        ReleaseValidationScope::Full => &[
            VersionBump,
            WebAudit,
            RustAudit,
            RustFmt,
            WebLint,
            GraphqlCompare,
            WebTest,
            Hygiene,
            WebBuild,
            ClippyWindows,
            ClippyHost,
            Nextest,
        ],
        ReleaseValidationScope::WebOnly => {
            &[VersionBump, WebAudit, WebLint, WebTest, Hygiene, WebBuild]
        }
        ReleaseValidationScope::MetaOnly => &[VersionBump, Hygiene],
    };
    for &stage in stages {
        run(stage)?;
    }
    Ok(())
}

fn run_scryer_validation(
    ctx: &TaskContext,
    scope: ReleaseValidationScope,
    latest_tag: Option<&str>,
    next_version: &Version,
    allow_breaking_api: bool,
) -> Result<()> {
    run_validation_stages(scope, |stage| match stage {
        ReleaseValidationStage::VersionBump => {
            bump_scryer_release_versions(ctx, next_version)?;
            refresh_release_cargo_lockfile(ctx)
        }
        ReleaseValidationStage::WebAudit => run_scryer_web_audit(ctx, "[web] "),
        ReleaseValidationStage::RustAudit => run_scryer_rust_audit(ctx, "[rust] "),
        ReleaseValidationStage::RustFmt => run_scryer_rust_fmt(ctx, "[rust] "),
        ReleaseValidationStage::WebLint => run_scryer_web_validation(ctx, "[web] "),
        ReleaseValidationStage::GraphqlCompare => run_scryer_graphql_api_compat_validation(
            ctx,
            "[graphql] ",
            latest_tag,
            next_version,
            allow_breaking_api,
        ),
        ReleaseValidationStage::WebTest => run_scryer_web_tests(ctx, "[web] "),
        ReleaseValidationStage::Hygiene => run_scryer_release_hygiene_validation(ctx, "[hygiene] "),
        ReleaseValidationStage::WebBuild => run_scryer_web_build(ctx, "[web] "),
        ReleaseValidationStage::ClippyWindows => run_clippy_windows(ctx),
        ReleaseValidationStage::ClippyHost => run_clippy_host(ctx),
        ReleaseValidationStage::Nextest => run_scryer_nextest_validation(ctx, "[rust-test] "),
    })
}

fn run_scryer_web_audit(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    let web_dir = ctx.path("apps/scryer-web");
    prefixed_step(prefix, "Running npm audit fix");
    let mut audit = ctx.release_command_in("npm", &web_dir);
    audit.args(["audit", "fix"]);
    run_streaming(&mut audit, prefix)?;
    prefixed_ok(prefix, "npm audit fix complete");
    Ok(())
}

fn run_scryer_web_validation(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    let web_dir = ctx.path("apps/scryer-web");
    prefixed_step(prefix, "Running web lint (TypeScript, i18n, ESLint)");
    let mut lint = ctx.release_command_in("npm", &web_dir);
    lint.args(["run", "lint"]);
    run_streaming(&mut lint, prefix)?;
    prefixed_ok(prefix, "Web lint passed");

    prefixed_step(prefix, "Checking web formatting");
    let mut fmt = ctx.release_command_in("npm", &web_dir);
    fmt.args(["run", "format:check"]);
    run_streaming(&mut fmt, prefix)?;
    prefixed_ok(prefix, "Web formatting passed");

    prefixed_step(prefix, "Running GraphQL compatibility checker tests");
    let mut graphql_compat_tests = ctx.release_command_in("npm", &web_dir);
    graphql_compat_tests.args(["run", "test:graphql-compat"]);
    run_streaming(&mut graphql_compat_tests, prefix)?;
    prefixed_ok(prefix, "GraphQL compatibility checker tests passed");
    Ok(())
}

/// The web unit suite CI runs, so a failing web test stops the release here
/// rather than in the tag workflow.
fn run_scryer_web_tests(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    let web_dir = ctx.path("apps/scryer-web");
    prefixed_step(prefix, "Running web unit tests");
    let mut tests = ctx.release_command_in("npm", &web_dir);
    tests.args(["run", "test"]);
    run_streaming(&mut tests, prefix)?;
    prefixed_ok(prefix, "Web unit tests passed");
    Ok(())
}

fn run_scryer_web_build(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    let web_dir = ctx.path("apps/scryer-web");
    prefixed_step(prefix, "Running web build");
    let mut build = ctx.release_command_in("npm", &web_dir);
    build
        .env("SCRYER_GRAPHQL_URL", "/graphql")
        .env(
            "SCRYER_METADATA_GATEWAY_GRAPHQL_URL",
            "https://smg.scryer.media/graphql",
        )
        .args(["run", "build"]);
    run_streaming(&mut build, prefix)?;
    prefixed_ok(prefix, "Web build passed");
    Ok(())
}

/// RUSTSEC-2026-0381 also flags the 0.26.11 compatibility crate, whose entire
/// certificate implementation re-exports its v1 dependency. Only exempt that
/// exact crates.io artifact when every resolved roots package is patched.
fn webpki_roots_compat_audit_exception(lockfile: &str) -> Result<bool> {
    let lock: TomlValue = toml::from_str(lockfile).context("parse audit lockfile")?;
    let Some(packages) = lock.get("package").and_then(TomlValue::as_array) else {
        return Ok(false);
    };
    let roots: Vec<_> = packages
        .iter()
        .filter(|package| package.get("name").and_then(TomlValue::as_str) == Some("webpki-roots"))
        .collect();
    let crates_io = |package: &TomlValue| {
        package.get("source").and_then(TomlValue::as_str)
            == Some("registry+https://github.com/rust-lang/crates.io-index")
    };
    let known_shim = |package: &TomlValue| {
        crates_io(package)
            && package.get("version").and_then(TomlValue::as_str) == Some("0.26.11")
            && package.get("checksum").and_then(TomlValue::as_str)
                == Some("521bc38abb08001b01866da9f51eb7c5d647a19260e00054a8c7fd5f9e57f7a9")
    };
    let patched_versions =
        semver::VersionReq::parse(">=1.0.10").expect("valid patched roots range");
    let patched = |package: &TomlValue| {
        crates_io(package)
            && package
                .get("version")
                .and_then(TomlValue::as_str)
                .and_then(|version| Version::parse(version).ok())
                .is_some_and(|version| patched_versions.matches(&version))
    };
    Ok(roots.iter().any(|package| known_shim(package))
        && roots.iter().all(|package| {
            if patched(package) {
                return true;
            }
            if !known_shim(package) {
                return false;
            }
            let Some(dependencies) = package.get("dependencies").and_then(TomlValue::as_array)
            else {
                return false;
            };
            dependencies.len() == 1
                && roots.iter().any(|parent| {
                    patched(parent)
                        && dependencies[0].as_str()
                            == parent
                                .get("version")
                                .and_then(TomlValue::as_str)
                                .map(|version| format!("webpki-roots {version}"))
                                .as_deref()
                })
        }))
}

/// RUSTSEC-2026-0620 excludes the x-only multiplication used by x25519-dalek.
/// Keep auditing any other vulnerable version or consumer of curve25519-dalek.
fn curve25519_x25519_audit_exception(lockfile: &str) -> Result<bool> {
    const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
    let lock: TomlValue = toml::from_str(lockfile).context("parse audit lockfile")?;
    let Some(packages) = lock.get("package").and_then(TomlValue::as_array) else {
        return Ok(false);
    };

    let patched_versions = semver::VersionReq::parse(">=5.1.0").expect("valid patched dalek range");
    let mut has_known_version = false;
    for package in packages.iter().filter(|package| {
        package.get("name").and_then(TomlValue::as_str) == Some("curve25519-dalek")
    }) {
        if package.get("source").and_then(TomlValue::as_str) != Some(CRATES_IO) {
            return Ok(false);
        }
        let version = package.get("version").and_then(TomlValue::as_str);
        if version == Some("4.1.3") && !has_known_version {
            has_known_version = true;
        } else if !version
            .and_then(|version| Version::parse(version).ok())
            .is_some_and(|version| patched_versions.matches(&version))
        {
            return Ok(false);
        }
    }

    let mut has_x25519_consumer = false;
    for package in packages {
        let consumes_v4 = package
            .get("dependencies")
            .and_then(TomlValue::as_array)
            .into_iter()
            .flatten()
            .filter_map(TomlValue::as_str)
            .any(|dependency| {
                let mut parts = dependency.split_ascii_whitespace();
                parts.next() == Some("curve25519-dalek")
                    && matches!(parts.next(), None | Some("4.1.3"))
            });
        if consumes_v4 {
            if package.get("name").and_then(TomlValue::as_str) != Some("x25519-dalek")
                || package.get("version").and_then(TomlValue::as_str) != Some("2.0.1")
                || package.get("source").and_then(TomlValue::as_str) != Some(CRATES_IO)
            {
                return Ok(false);
            }
            has_x25519_consumer = true;
        }
    }
    Ok(has_known_version && has_x25519_consumer)
}

fn run_scryer_rust_fmt(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    prefixed_step(prefix, "Running cargo fmt --all");
    let mut fmt_fix = ctx.release_command_in("cargo", &ctx.repo_root);
    fmt_fix.args(["fmt", "--all"]);
    run_streaming(&mut fmt_fix, prefix)?;
    prefixed_ok(prefix, "cargo fmt complete");

    prefixed_step(prefix, "Running cargo fmt --all --check");
    let mut fmt = ctx.release_command_in("cargo", &ctx.repo_root);
    fmt.args(["fmt", "--all", "--check"]);
    run_streaming(&mut fmt, prefix)?;
    prefixed_ok(prefix, "cargo fmt passed");
    Ok(())
}

/// Audits every tracked lockfile exactly as committed; nothing is updated
/// first, so the audit covers the versions the release ships.
fn run_scryer_rust_audit(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    let cargo_lockfiles = git_tracked_cargo_lockfiles(ctx)?;
    for cargo_lock in &cargo_lockfiles {
        let cargo_dir = cargo_lock
            .parent()
            .context("tracked Cargo.lock did not have a parent directory")?;
        if !cargo_dir.join("Cargo.toml").is_file() {
            bail!(
                "tracked Cargo.lock has no sibling Cargo.toml: {}",
                cargo_lock.display()
            );
        }
    }

    if !command_available("cargo-audit")? {
        warn("cargo-audit not installed — installing");
        let mut install = ctx.release_command_in("cargo", &ctx.repo_root);
        install.args(["install", "--locked", "cargo-audit"]);
        run_streaming(&mut install, prefix)?;
    }
    let ignores = [
        // Sigstore reaches rsa for public-key verification only. Scryer does not
        // perform the private-key RSA decryption affected by this timing advisory.
        "RUSTSEC-2023-0071",
        "RUSTSEC-2026-0006",
        "RUSTSEC-2026-0020",
        "RUSTSEC-2026-0021",
    ];
    warn(format!(
        "Ignoring advisories pending upstream fixes: {}",
        ignores.join(" ")
    ));
    for cargo_lock in &cargo_lockfiles {
        let display_path = cargo_lock.trim_prefix(&ctx.repo_root).display();
        prefixed_step(prefix, format!("Running cargo audit ({display_path})"));
        let mut audit = ctx.release_command_in("cargo", &ctx.repo_root);
        audit.args(["audit", "--file"]);
        audit.arg(cargo_lock);
        for advisory in ignores {
            audit.args(["--ignore", advisory]);
        }
        let lockfile = fs::read_to_string(cargo_lock)?;
        if webpki_roots_compat_audit_exception(&lockfile)? {
            warn(format!(
                "{display_path}: RUSTSEC-2026-0381 compatibility-wrapper false positive; verified crates.io 0.26.11 delegates to patched roots"
            ));
            audit.args(["--ignore", "RUSTSEC-2026-0381"]);
        }
        if curve25519_x25519_audit_exception(&lockfile)? {
            warn(format!(
                "{display_path}: RUSTSEC-2026-0620 does not affect the verified X25519-only use of curve25519-dalek 4.1.3"
            ));
            audit.args(["--ignore", "RUSTSEC-2026-0620"]);
        }
        run_streaming(&mut audit, prefix)?;
        prefixed_ok(prefix, format!("cargo audit passed ({display_path})"));
    }

    Ok(())
}

fn run_scryer_graphql_api_compat_validation(
    ctx: &TaskContext,
    prefix: &'static str,
    latest_tag: Option<&str>,
    next_version: &Version,
    allow_breaking_api: bool,
) -> Result<()> {
    prefixed_step(prefix, "Exporting current GraphQL schema");
    let export_dir = ctx.path(GRAPHQL_SCHEMA_EXPORT_DIR);
    fs::create_dir_all(&export_dir)
        .with_context(|| format!("failed to create {}", export_dir.display()))?;
    let current_schema_path = export_dir.join("schema.graphql");
    let previous_schema_path = export_dir.join("previous-schema.graphql");
    let current_sdl = export_graphql_schema_sdl(ctx).context("failed to export GraphQL schema")?;
    fs::write(&current_schema_path, current_sdl).with_context(|| {
        format!(
            "failed to write current GraphQL schema to {}",
            current_schema_path.display()
        )
    })?;
    prefixed_ok(prefix, "Current GraphQL schema exported");

    let previous_sdl = read_previous_release_graphql_schema(ctx, latest_tag);
    match previous_sdl {
        Ok(previous_sdl) => {
            fs::write(&previous_schema_path, previous_sdl).with_context(|| {
                format!(
                    "failed to write previous GraphQL schema to {}",
                    previous_schema_path.display()
                )
            })?;
            prefixed_step(prefix, "Checking GraphQL API compatibility");
            let web_dir = ctx.path("apps/scryer-web");
            let mut check = ctx.release_command_in("node", &web_dir);
            check.arg("scripts/check-graphql-schema-compat.mjs");
            check.arg(&previous_schema_path);
            check.arg(&current_schema_path);
            // Dangerous changes are additive — a new optional input field, a new
            // enum value — and never break a client that does not ask for them.
            // They are listed in the streamed output for the release notes, but
            // they do not hold a patch release. Breaking changes still do.
            check.arg("--allow-dangerous");
            match run_streaming(&mut check, prefix) {
                Ok(()) => prefixed_ok(prefix, "GraphQL API compatibility passed"),
                Err(error) => {
                    match schema_break_permission(latest_tag, next_version, allow_breaking_api) {
                        Some(SchemaBreakPermission::VersionBump) => {
                            warn(format!(
                                "GraphQL API breaking/dangerous changes detected and PERMITTED: this \
                             release raises the minor or major version (next: {next_version}). \
                             The full change list is streamed above — every break must be \
                             enumerated in the release notes. Checker result: {error:#}"
                            ));
                        }
                        Some(SchemaBreakPermission::OperatorOverride) => {
                            warn(format!(
                                "GraphQL API breaking/dangerous changes detected and PERMITTED by \
                             --allow-breaking-api on a patch release (next: {next_version}). \
                             The full change list is streamed above — every break must be \
                             enumerated in the release notes. Checker result: {error:#}"
                            ));
                        }
                        None => {
                            return Err(error).with_context(|| {
                                "GraphQL API compatibility failed for a patch release — breaking \
                             schema changes are only permitted when the minor or major version \
                             increases, or when the release is run with --allow-breaking-api"
                                    .to_string()
                            });
                        }
                    }
                }
            }
        }
        Err(error) if allow_missing_previous_graphql_schema(next_version) => {
            warn(format!(
                "Bootstrapping GraphQL API baseline for {next_version}; previous schema was unavailable: {error:#}"
            ));
        }
        Err(error) => {
            bail!(
                "previous release GraphQL schema is required after {GRAPHQL_API_BASELINE_VERSION}: {error:#}"
            );
        }
    }

    update_graphql_schema_artifact(ctx, &current_schema_path)?;
    prefixed_ok(prefix, "GraphQL schema artifact updated");
    Ok(())
}

fn read_previous_release_graphql_schema(
    ctx: &TaskContext,
    latest_tag: Option<&str>,
) -> Result<String> {
    let latest_tag =
        latest_tag.ok_or_else(|| anyhow!("no previous scryer release tag was found"))?;
    let spec = format!("{latest_tag}:{GRAPHQL_SCHEMA_ARTIFACT}");
    let mut show = ctx.command_in("git", &ctx.repo_root);
    show.args(["show", &spec]);
    run_capture(&mut show)
        .with_context(|| format!("failed to read {GRAPHQL_SCHEMA_ARTIFACT} from {latest_tag}"))
}

/// Why a release may ship breaking GraphQL schema changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SchemaBreakPermission {
    /// The release raises the minor or major version.
    VersionBump,
    /// The operator passed `--allow-breaking-api` to a patch release.
    OperatorOverride,
}

/// Breaking/dangerous GraphQL schema changes are permitted when the release
/// raises the minor or major version, or when the operator explicitly accepts
/// them with `--allow-breaking-api`; otherwise a patch release keeps the hard
/// compatibility failure. The version bump wins when both apply, so the
/// override is only reported when it is what let the release through.
fn schema_break_permission(
    latest_tag: Option<&str>,
    next_version: &Version,
    allow_breaking_api: bool,
) -> Option<SchemaBreakPermission> {
    if schema_breaks_allowed_for_bump(latest_tag, next_version) {
        Some(SchemaBreakPermission::VersionBump)
    } else if allow_breaking_api {
        Some(SchemaBreakPermission::OperatorOverride)
    } else {
        None
    }
}

/// Breaking/dangerous GraphQL schema changes are permitted only when the
/// release raises the minor or major version (e.g. 0.16.x → 0.17.0 — a major
/// Scryer release under 0.x versioning); patch releases keep the hard
/// compatibility failure.
fn schema_breaks_allowed_for_bump(latest_tag: Option<&str>, next_version: &Version) -> bool {
    let Some(tag) = latest_tag else {
        return false;
    };
    let Ok(previous) = Version::parse(tag.trim_start_matches("scryer-v")) else {
        return false;
    };
    next_version.major > previous.major
        || (next_version.major == previous.major && next_version.minor > previous.minor)
}

fn update_graphql_schema_artifact(ctx: &TaskContext, current_schema_path: &Path) -> Result<()> {
    let artifact = ctx.path(GRAPHQL_SCHEMA_ARTIFACT);
    if let Some(parent) = artifact.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::copy(current_schema_path, &artifact).with_context(|| {
        format!(
            "failed to copy {} to {}",
            current_schema_path.display(),
            artifact.display()
        )
    })?;
    Ok(())
}

fn maybe_add_changed_graphql_schema_artifact(
    ctx: &TaskContext,
    changed: &mut Vec<PathBuf>,
) -> Result<()> {
    let artifact = ctx.path(GRAPHQL_SCHEMA_ARTIFACT);
    if changed_file(ctx, &artifact)? && !changed.iter().any(|path| path == &artifact) {
        changed.push(artifact);
    }
    Ok(())
}

fn run_scryer_release_container_contract_validation(
    ctx: &TaskContext,
    prefix: &'static str,
) -> Result<()> {
    prefixed_step(prefix, "Checking Docker release publish contract");
    let mut command = ctx.command("sh");
    command.arg("docker/validate-release-build-config.sh");
    run_checked(&mut command)?;
    prefixed_ok(prefix, "Docker release publish contract passed");
    Ok(())
}

fn run_scryer_release_hygiene_validation(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    prefixed_step(prefix, "Checking release hygiene");
    let violations = release_hygiene_violations(ctx)?;
    if !violations.is_empty() {
        bail!(
            "release hygiene check failed:\n{}",
            violations
                .into_iter()
                .map(|violation| format!("  - {violation}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    prefixed_ok(prefix, "Release hygiene check passed");
    Ok(())
}

/// Workspace packages CI's nextest matrix skips (`EXCLUDED` in
/// `.github/scripts/nextest_matrix.py`). Every other workspace package is tested.
const RELEASE_TEST_EXCLUDED_PACKAGES: &[&str] = &[
    "xtask",
    "xtask-migrations",
    "xtask-release",
    "xtask-support",
    "xtask-trust-root",
];

/// The packages and features of the Rust test sweep.
fn release_test_selection_args() -> Vec<&'static str> {
    let mut args = vec!["--workspace"];
    for package in RELEASE_TEST_EXCLUDED_PACKAGES {
        args.extend(["--exclude", package]);
    }
    args.extend(["--all-features", "--locked"]);
    args
}

/// Matches CI's nextest coverage: every workspace test target with all features enabled.
fn nextest_release_args() -> Vec<&'static str> {
    let mut args = vec!["nextest", "run"];
    args.extend(release_test_selection_args());
    args.push("--no-fail-fast");
    args
}

/// Fails a build on any warning, as CI does.
fn deny_build_warnings(command: &mut Command) {
    command.env("CARGO_BUILD_WARNINGS", "deny");
}

/// The environment the Rust test sweep compiles with.
fn apply_release_test_build_env(command: &mut Command) {
    // CI's nextest lanes deny warnings, including ones only test code triggers.
    deny_build_warnings(command);
    if cfg!(target_os = "macos") {
        // ld64 reports "__eh_frame section too large" for the largest test binaries as a
        // linker message; CI links with mold on Linux and never sees it.
        let mut rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
        if !rustflags.is_empty() {
            rustflags.push(' ');
        }
        rustflags.push_str("-A linker-messages");
        command.env("RUSTFLAGS", rustflags);
    }
}

const GRAPHQL_SCHEMA_EXPORT_BIN: &str = "export-graphql-schema";

/// One line of `cargo build --message-format=json`.
#[derive(Deserialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
enum CargoBuildMessage {
    CompilerArtifact {
        target: CargoBuildTarget,
        executable: Option<PathBuf>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct CargoBuildTarget {
    name: String,
}

/// The path of the built schema export program, from Cargo's build messages.
fn graphql_schema_export_executable(build_messages: &str) -> Option<PathBuf> {
    build_messages
        .lines()
        .filter_map(|line| serde_json::from_str::<CargoBuildMessage>(line).ok())
        .find_map(|message| match message {
            CargoBuildMessage::CompilerArtifact { target, executable }
                if target.name == GRAPHQL_SCHEMA_EXPORT_BIN =>
            {
                executable
            }
            CargoBuildMessage::CompilerArtifact { .. } | CargoBuildMessage::Other => None,
        })
}

/// The Cargo arguments that build the schema export program.
///
/// Without the default features the interface crates hold only what describes
/// the schema: no resolver bodies, and none of the application behind them. A
/// binary, unlike an example, leaves the test dependencies out as well.
fn graphql_schema_export_args() -> [&'static str; 8] {
    [
        "build",
        "-p",
        "scryer-interface",
        "--bin",
        GRAPHQL_SCHEMA_EXPORT_BIN,
        "--no-default-features",
        "--locked",
        "--message-format=json",
    ]
}

/// Builds the schema export program and returns the SDL it prints.
///
/// The build shares no crate with the Rust test sweep, whose features differ,
/// so it needs none of the sweep's compiler flags. It denies warnings too:
/// nothing else in the release compiles the interface without its resolvers.
fn export_graphql_schema_sdl(ctx: &TaskContext) -> Result<String> {
    let mut build = ctx.command_in("cargo", &ctx.repo_root);
    build.args(graphql_schema_export_args());
    deny_build_warnings(&mut build);
    build.stderr(Stdio::inherit());
    let build_messages = run_capture(&mut build)?;
    let executable = graphql_schema_export_executable(&build_messages)
        .ok_or_else(|| anyhow!("cargo did not report the {GRAPHQL_SCHEMA_EXPORT_BIN} program"))?;
    run_capture(&mut ctx.command_in(&executable, &ctx.repo_root))
}

fn run_scryer_nextest_validation(ctx: &TaskContext, prefix: &'static str) -> Result<()> {
    if !command_available("cargo-nextest")? {
        warn("cargo-nextest not installed — installing");
        let mut install = ctx.release_command_in("cargo", &ctx.repo_root);
        install.args(["install", "--locked", "cargo-nextest"]);
        run_streaming(&mut install, prefix)?;
    }
    prefixed_step(
        prefix,
        "Running Rust tests for scryer production binary packages",
    );
    let mut nextest = ctx.release_command_in("cargo", &ctx.repo_root);
    nextest.args(nextest_release_args());
    apply_release_test_build_env(&mut nextest);
    run_streaming(&mut nextest, prefix)?;
    prefixed_ok(prefix, "Rust tests passed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_validation_runs_cheap_checks_before_clippy_and_nextest() {
        use ReleaseValidationStage::*;
        let mut calls = Vec::new();
        run_validation_stages(ReleaseValidationScope::Full, |stage| {
            calls.push(stage);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            calls,
            [
                VersionBump,
                WebAudit,
                RustAudit,
                RustFmt,
                WebLint,
                GraphqlCompare,
                WebTest,
                Hygiene,
                WebBuild,
                ClippyWindows,
                ClippyHost,
                Nextest,
            ]
        );
    }

    #[test]
    fn release_validation_preserves_narrow_scopes() {
        use ReleaseValidationStage::*;
        for (scope, expected) in [
            (
                ReleaseValidationScope::WebOnly,
                vec![VersionBump, WebAudit, WebLint, WebTest, Hygiene, WebBuild],
            ),
            (ReleaseValidationScope::MetaOnly, vec![VersionBump, Hygiene]),
        ] {
            let mut calls = Vec::new();
            run_validation_stages(scope, |stage| {
                calls.push(stage);
                Ok(())
            })
            .unwrap();
            assert_eq!(calls, expected);
        }
    }

    #[test]
    fn release_validation_stops_immediately_at_every_failed_stage() {
        for scope in [
            ReleaseValidationScope::Full,
            ReleaseValidationScope::WebOnly,
            ReleaseValidationScope::MetaOnly,
        ] {
            let mut stages = Vec::new();
            run_validation_stages(scope, |stage| {
                stages.push(stage);
                Ok(())
            })
            .unwrap();
            for (index, &failed) in stages.iter().enumerate() {
                let mut calls = Vec::new();
                let result = run_validation_stages(scope, |stage| {
                    calls.push(stage);
                    if stage == failed {
                        bail!("synthetic validation failure");
                    }
                    Ok(())
                });
                assert!(result.is_err());
                assert_eq!(calls, stages[..=index]);
            }
        }
    }

    fn webpki_roots_compat_lock(parent_version: &str) -> String {
        format!(
            r#"version = 4
[[package]]
name = "webpki-roots"
version = "0.26.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "521bc38abb08001b01866da9f51eb7c5d647a19260e00054a8c7fd5f9e57f7a9"
dependencies = ["webpki-roots {parent_version}"]
[[package]]
name = "webpki-roots"
version = "{parent_version}"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#
        )
    }

    #[test]
    fn audit_webpki_compat_accepts_only_patched_parent_versions() {
        for version in ["1.0.10", "1.0.11", "1.1.0"] {
            assert!(
                webpki_roots_compat_audit_exception(&webpki_roots_compat_lock(version)).unwrap()
            );
        }
        for version in ["1.0.9", "0.26.10", "1.0.10-rc.1", "invalid"] {
            assert!(
                !webpki_roots_compat_audit_exception(&webpki_roots_compat_lock(version)).unwrap()
            );
        }
    }

    #[test]
    fn audit_webpki_compat_rejects_unrecognized_wrapper_artifacts() {
        let lock = webpki_roots_compat_lock("1.0.10");
        for changed in [
            lock.replace("0.26.11", "0.26.10"),
            lock.replace("521bc38a", "00000000"),
            lock.replace(
                "registry+https://github.com/rust-lang/crates.io-index",
                "registry+https://example.invalid/index",
            ),
        ] {
            assert!(!webpki_roots_compat_audit_exception(&changed).unwrap());
        }
    }

    #[test]
    fn audit_webpki_compat_requires_the_resolved_parent_edge() {
        let lock = webpki_roots_compat_lock("1.0.10");
        for changed in [
            lock.replace(
                "dependencies = [\"webpki-roots 1.0.10\"]",
                "dependencies = []",
            ),
            lock.replace(
                "dependencies = [\"webpki-roots 1.0.10\"]",
                "dependencies = [\"webpki-roots 1.0.9\"]",
            ),
            lock.replace("version = \"1.0.10\"", "version = \"1.0.11\""),
        ] {
            assert!(!webpki_roots_compat_audit_exception(&changed).unwrap());
        }
    }

    #[test]
    fn audit_webpki_compat_never_exempts_another_vulnerable_roots_copy() {
        let mut lock = webpki_roots_compat_lock("1.0.10");
        lock.push_str("\n[[package]]\nname = \"webpki-roots\"\nversion = \"0.25.4\"\n");
        assert!(!webpki_roots_compat_audit_exception(&lock).unwrap());
    }

    #[test]
    fn audit_webpki_compat_does_not_exempt_lockfiles_without_the_wrapper() {
        assert!(!webpki_roots_compat_audit_exception("version = 4").unwrap());
        let lock = webpki_roots_compat_lock("1.0.10");
        let (_, parent) = lock.rsplit_once("[[package]]").unwrap();
        assert!(!webpki_roots_compat_audit_exception(&format!("[[package]]{parent}")).unwrap());
    }

    #[test]
    fn audit_webpki_compat_rejects_malformed_lockfiles() {
        assert!(webpki_roots_compat_audit_exception("[[package]").is_err());
    }

    #[test]
    fn audit_curve25519_exception_requires_x25519_only() {
        let lockfile = r#"
[[package]]
name = "curve25519-dalek"
version = "4.1.3"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "curve25519-dalek"
version = "5.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "x25519-dalek"
version = "2.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = ["curve25519-dalek 4.1.3"]

[[package]]
name = "ed25519-dalek"
version = "3.0.0"
dependencies = ["curve25519-dalek 5.1.0"]
"#;
        assert!(curve25519_x25519_audit_exception(lockfile).unwrap());

        for changed in [
            lockfile.replace(
                "dependencies = [\"curve25519-dalek 5.1.0\"]",
                "dependencies = [\"curve25519-dalek 4.1.3\"]",
            ),
            lockfile.replace("version = \"5.1.0\"", "version = \"5.0.0\""),
            lockfile.replace("version = \"5.1.0\"", "version = \"5.2.0-alpha.1\""),
            lockfile.replace("version = \"2.0.1\"", "version = \"2.0.2\""),
            lockfile.replace("dependencies = [\"curve25519-dalek 4.1.3\"]", ""),
        ] {
            assert!(!curve25519_x25519_audit_exception(&changed).unwrap());
        }
    }

    fn write_upgrade_manifest_fixture(artifacts_dir: &Path) {
        write_upgrade_manifest_fixture_for(artifacts_dir, &UPGRADE_MANIFEST_ASSETS);
    }

    /// Both generations' assets, for the v2 fixture.
    fn write_upgrade_manifest_v2_fixture(artifacts_dir: &Path) {
        write_upgrade_manifest_fixture_for(artifacts_dir, &UPGRADE_MANIFEST_ASSETS);
        write_upgrade_manifest_fixture_for(artifacts_dir, &UPGRADE_MANIFEST_V2_ONLY_ASSETS);
    }

    fn write_upgrade_manifest_fixture_for(
        artifacts_dir: &Path,
        specs: &[UpgradeManifestAssetSpec],
    ) {
        fs::create_dir_all(artifacts_dir).expect("create fixture artifact directory");
        for spec in specs {
            let path = artifacts_dir.join(spec.asset_name);
            match spec.archive {
                UpgradeArchive::TarGz => write_fixture_tar_gz(
                    &path,
                    spec.asset_name,
                    fixture_members(spec.platform, spec.channel),
                    fixture_directories(spec.channel),
                ),
                UpgradeArchive::Msi => {
                    fs::write(&path, format!("fixture MSI {}\n", spec.asset_name))
                        .expect("write fixture MSI");
                }
            }
        }
    }

    /// The member layout each artifact actually ships.
    fn fixture_members(
        platform: UpgradePlatform,
        channel: UpgradeChannel,
    ) -> &'static [(&'static str, u32)] {
        // A bundle archive is rooted at `Scryer.app/`, and its executables and
        // code signature are listed the same way a portable archive's are.
        if channel == UpgradeChannel::App {
            return &[
                ("Scryer.app/Contents/Info.plist", 0o644),
                ("Scryer.app/Contents/MacOS/scryer", 0o755),
                ("Scryer.app/Contents/MacOS/scryer-tray", 0o755),
                ("Scryer.app/Contents/Resources/scryer.icns", 0o644),
                ("Scryer.app/Contents/_CodeSignature/CodeResources", 0o644),
            ];
        }
        match platform {
            UpgradePlatform::Windows => &[
                ("scryer.exe", 0o755),
                ("scryer-tray.exe", 0o755),
                ("LICENSE", 0o644),
                ("README.txt", 0o644),
            ],
            UpgradePlatform::Darwin | UpgradePlatform::Linux => &[("bin/scryer", 0o755)],
        }
    }

    /// `tar` records a directory entry for every directory in a bundle tree,
    /// and the generator has to skip them rather than list them as members.
    fn fixture_directories(channel: UpgradeChannel) -> &'static [&'static str] {
        if channel == UpgradeChannel::App {
            &[
                "Scryer.app/",
                "Scryer.app/Contents/",
                "Scryer.app/Contents/MacOS/",
                "Scryer.app/Contents/Resources/",
                "Scryer.app/Contents/_CodeSignature/",
            ]
        } else {
            &[]
        }
    }

    fn write_fixture_tar_gz(
        path: &Path,
        asset_name: &str,
        members: &[(&str, u32)],
        directories: &[&str],
    ) {
        let file = fs::File::create(path).expect("create fixture tarball");
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(encoder);
        for directory in directories {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Directory);
            header.set_size(0);
            header.set_mode(0o755);
            header.set_mtime(0);
            header.set_uid(0);
            header.set_gid(0);
            header.set_cksum();
            builder
                .append_data(&mut header, directory, std::io::empty())
                .expect("append fixture tar directory");
        }
        for (member, mode) in members {
            let content = format!("fixture tar member {member} for {asset_name}\n");
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(*mode);
            header.set_mtime(0);
            header.set_uid(0);
            header.set_gid(0);
            header.set_cksum();
            builder
                .append_data(&mut header, member, content.as_bytes())
                .expect("append fixture tar member");
        }
        let encoder = builder.into_inner().expect("finish fixture tar archive");
        encoder.finish().expect("finish fixture gzip stream");
    }

    #[test]
    fn upgrade_manifest_generation_is_deterministic_and_matches_the_golden_fixture() {
        let tempdir = tempfile::tempdir().expect("create tempdir");
        let artifacts_dir = tempdir.path().join("artifacts");
        write_upgrade_manifest_fixture(&artifacts_dir);

        let first = generate_upgrade_manifest(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate first upgrade manifest");
        let second = generate_upgrade_manifest(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate second upgrade manifest");

        assert_eq!(first, second);
        parse_and_validate_upgrade_manifest(&first).expect("generated manifest is valid");
        assert_eq!(
            String::from_utf8(first).expect("manifest is UTF-8"),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../api/upgrade/manifest.v1.example.json"
            ))
        );
    }

    #[test]
    fn upgrade_manifest_v2_generation_is_deterministic_and_matches_the_golden_fixture() {
        let tempdir = tempfile::tempdir().expect("create tempdir");
        let artifacts_dir = tempdir.path().join("artifacts");
        write_upgrade_manifest_v2_fixture(&artifacts_dir);

        let first = generate_upgrade_manifest_v2(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate first v2 upgrade manifest");
        let second = generate_upgrade_manifest_v2(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate second v2 upgrade manifest");

        assert_eq!(first, second);
        parse_and_validate_upgrade_manifest_v2(&first).expect("generated v2 manifest is valid");
        assert_eq!(
            String::from_utf8(first).expect("manifest is UTF-8"),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../api/upgrade/manifest.v2.example.json"
            ))
        );
    }

    /// v1 is frozen. Its parser rejects any value it has never seen, so a v1
    /// manifest that carried a v2-only artifact would be rejected in full by
    /// every shipped client — the exact failure v2 exists to prevent.
    #[test]
    fn the_v1_manifest_never_carries_v2_only_artifacts() {
        let tempdir = tempfile::tempdir().expect("create tempdir");
        let artifacts_dir = tempdir.path().join("artifacts");
        write_upgrade_manifest_v2_fixture(&artifacts_dir);

        let v1 = generate_upgrade_manifest(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate v1 upgrade manifest");
        let parsed = parse_and_validate_upgrade_manifest(&v1).expect("v1 manifest is valid");
        assert!(
            parsed
                .artifacts
                .iter()
                .all(|artifact| artifact.channel != UpgradeChannel::App),
            "the v1 manifest must never list an app-bundle artifact"
        );
        assert_eq!(parsed.schema, UPGRADE_MANIFEST_SCHEMA_VERSION);

        let v2 = generate_upgrade_manifest_v2(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect("generate v2 upgrade manifest");
        let parsed_v2 = parse_and_validate_upgrade_manifest_v2(&v2).expect("v2 manifest is valid");
        assert_eq!(
            parsed_v2.understood.schema,
            UPGRADE_MANIFEST_V2_SCHEMA_VERSION
        );
        // Every v1 artifact, plus one app-bundle artifact per macOS arch.
        assert_eq!(
            parsed_v2.understood.artifacts.len(),
            parsed.artifacts.len() + UPGRADE_MANIFEST_V2_ONLY_ASSETS.len()
        );
    }

    #[test]
    fn upgrade_manifest_generation_requires_all_expected_assets() {
        let tempdir = tempfile::tempdir().expect("create tempdir");
        let artifacts_dir = tempdir.path().join("artifacts");
        write_upgrade_manifest_fixture(&artifacts_dir);
        let missing = artifacts_dir.join("scryer-windows-arm64.msi");
        fs::remove_file(&missing).expect("remove required fixture asset");

        let error = generate_upgrade_manifest(
            "9.8.7",
            "scryer-v9.8.7",
            "scryer-media/scryer",
            &artifacts_dir,
        )
        .expect_err("missing asset must fail manifest generation");
        assert!(error.to_string().contains("scryer-windows-arm64.msi"));
    }

    #[test]
    fn tracked_cargo_lockfiles_include_independent_projects() {
        let ctx = TaskContext::new();
        let lockfiles = git_tracked_cargo_lockfiles(&ctx)
            .expect("list tracked Cargo lockfiles")
            .into_iter()
            .map(|path| {
                path.strip_prefix(&ctx.repo_root)
                    .expect("lockfile is inside repository")
                    .to_path_buf()
            })
            .collect::<BTreeSet<_>>();

        for expected in [
            PathBuf::from("Cargo.lock"),
            PathBuf::from("crates/scryer-release-parser/fuzz/Cargo.lock"),
            PathBuf::from("test-plugins/test-indexer/Cargo.lock"),
        ] {
            assert!(
                lockfiles.contains(&expected),
                "missing {}",
                expected.display()
            );
        }
    }

    #[test]
    fn release_version_bump_targets_include_split_interface_crates() {
        let ctx = TaskContext::new();
        let members = scryer_release_member_tomls(&ctx)
            .expect("resolve release workspace members")
            .into_iter()
            .map(|path| package_name(&path).expect("read release package name"))
            .collect::<BTreeSet<_>>();

        for expected in [
            "scryer-interface-acquisition",
            "scryer-interface-import",
            "scryer-interface-query",
            "scryer-interface-security",
            "scryer-interface-subscription",
            "scryer-interface-system",
        ] {
            assert!(
                members.contains(expected),
                "release workspace members must include {expected}"
            );
        }
    }

    #[test]
    fn release_validation_targets_include_split_infrastructure_crates() {
        for expected in [
            "scryer-infrastructure-acquisition",
            "scryer-infrastructure-configuration",
            "scryer-infrastructure-crypto",
            "scryer-infrastructure-datastore",
            "scryer-infrastructure-identity",
            "scryer-infrastructure-library",
            "scryer-infrastructure-library-search",
            "scryer-infrastructure-metadata",
            "scryer-infrastructure-notifications",
            "scryer-infrastructure-runtime",
            "scryer-infrastructure-sql",
            "scryer-infrastructure-workflow",
        ] {
            assert!(
                SCRYER_PROD_PACKAGES.contains(&expected),
                "release Nextest packages must include {expected}"
            );
        }
    }

    #[test]
    fn ci_clippy_selection_matches_workflow() {
        let workflow = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/scryer.yml"),
        )
        .unwrap();
        let step = workflow
            .split("cargo clippy --target x86_64-unknown-linux-musl")
            .nth(1)
            .expect("workflow runs the Linux clippy lane");
        let step = &step[..step
            .find("-- -D warnings")
            .expect("clippy lane denies warnings")];
        for arg in ci_clippy_selection_args() {
            if arg == "--locked" {
                continue;
            }
            assert!(
                step.contains(arg),
                "Linux clippy lane is missing {arg}; it must match the release dry run"
            );
        }
    }

    #[test]
    fn clippy_resets_every_package_the_dev_profile_optimizes() {
        let args = clippy_unoptimized_config_args(
            r#"
[profile.dev]
debug = 0

[profile.dev.package.scryer-interface]
opt-level = 1

[profile.dev.package.argon2]
opt-level = 3

[profile.test.package.scryer]
opt-level = 1
"#,
        )
        .unwrap();

        assert_eq!(
            args,
            [
                "--config",
                "profile.dev.package.argon2.opt-level=0",
                "--config",
                "profile.dev.package.scryer-interface.opt-level=0",
            ]
        );
    }

    #[test]
    fn release_nextest_excludes_match_ci_matrix() {
        let script = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/scripts/nextest_matrix.py"),
        )
        .unwrap();
        let line = script
            .lines()
            .find(|line| line.starts_with("EXCLUDED = {"))
            .expect("nextest_matrix.py defines EXCLUDED");
        let mut ci: Vec<&str> = line
            .trim_start_matches("EXCLUDED = {")
            .trim_end_matches('}')
            .split(',')
            .map(|name| name.trim().trim_matches('"'))
            .collect();
        ci.sort_unstable();
        assert_eq!(ci, RELEASE_TEST_EXCLUDED_PACKAGES);

        let args = nextest_release_args();
        assert!(args.contains(&"--workspace"));
        assert!(args.contains(&"--all-features"));
    }

    #[test]
    fn schema_export_builds_the_interface_without_its_default_features() {
        assert_eq!(
            graphql_schema_export_args().join(" "),
            "build -p scryer-interface --bin export-graphql-schema \
             --no-default-features --locked --message-format=json"
        );
    }

    #[test]
    fn schema_export_never_builds_the_resolvers() {
        for arg in graphql_schema_export_args() {
            assert_ne!(arg, "--all-features");
            assert_ne!(arg, "--workspace");
            assert_ne!(arg, "--example", "an example builds the test dependencies");
            assert!(!arg.contains("resolvers"), "{arg} turns the resolvers on");
        }
    }

    /// Builds the export program, so it runs only when asked for:
    /// `cargo nextest run -p xtask-release --run-ignored only schema_export_prints`.
    /// The SDL is left where the release step writes it.
    #[test]
    #[ignore = "runs a Cargo build of the interface crates"]
    fn schema_export_prints_the_schema() {
        let ctx = TaskContext::new();
        let sdl = export_graphql_schema_sdl(&ctx).unwrap();
        assert!(sdl.contains("type QueryRoot"));
        let export_dir = ctx.path(GRAPHQL_SCHEMA_EXPORT_DIR);
        fs::create_dir_all(&export_dir).unwrap();
        fs::write(export_dir.join("schema.graphql"), sdl).unwrap();
    }

    #[test]
    fn schema_export_program_is_read_from_cargo_messages() {
        let messages = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"scryer-interface"},"executable":null}"#,
            "\n",
            r#"{"reason":"build-script-executed","package_id":"x"}"#,
            "\n",
            "not json\n",
            r#"{"reason":"compiler-artifact","target":{"name":"export-graphql-schema"},"executable":"/t/debug/export-graphql-schema"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
            "\n",
        );
        assert_eq!(
            graphql_schema_export_executable(messages),
            Some(PathBuf::from("/t/debug/export-graphql-schema"))
        );
        assert_eq!(
            graphql_schema_export_executable(r#"{"reason":"build-finished","success":true}"#),
            None
        );
    }

    #[test]
    fn app_release_branch_must_match_target_version() {
        let version = Version::parse("0.17.4").unwrap();
        assert!(require_app_release_branch("release-0.17.4", &version).is_ok());

        let error = require_app_release_branch("main", &version).unwrap_err();
        assert!(error.to_string().contains("release-0.17.4"));
    }

    fn fast_import_repo(stream: &str) -> tempfile::TempDir {
        let temp = tempfile::tempdir().unwrap();
        let git = |args: &[&str], stdin: Option<&str>| {
            let mut child = Command::new("git")
                .args(args)
                .current_dir(temp.path())
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            if let Some(input) = stdin {
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(input.as_bytes())
                    .unwrap();
            }
            assert!(child.wait().unwrap().success(), "git {args:?} failed");
        };
        git(&["init", "--quiet"], None);
        git(&["fast-import", "--quiet"], Some(stream));
        git(&["checkout", "--quiet", "release"], None);
        temp
    }

    const MAIN_MERGED_STREAM: &str = "commit refs/heads/release
mark :1
committer Test <test@example.invalid> 0 +0000
data 4
base
commit refs/remotes/origin/main
mark :2
committer Test <test@example.invalid> 1 +0000
data 4
main
from :1
";

    #[test]
    fn release_branch_missing_main_tip_is_rejected() {
        let repo = fast_import_repo(MAIN_MERGED_STREAM);
        let ctx = TaskContext::with_repo_root(repo.path().to_path_buf());

        let error = require_ref_merged(&ctx, "origin/main").unwrap_err();
        assert!(error.to_string().contains("verify-release-trust"));
    }

    #[test]
    fn release_branch_containing_main_tip_passes() {
        let stream = format!(
            "{MAIN_MERGED_STREAM}commit refs/heads/release
mark :3
committer Test <test@example.invalid> 2 +0000
data 5
merge
from :1
merge :2
"
        );
        let repo = fast_import_repo(&stream);
        let ctx = TaskContext::with_repo_root(repo.path().to_path_buf());

        require_ref_merged(&ctx, "origin/main").unwrap();
    }

    #[test]
    fn file_snapshots_restore_existing_and_remove_new_outputs() {
        let temp = tempfile::tempdir().unwrap();
        let existing = temp.path().join("existing.txt");
        let created = temp.path().join("created.txt");
        fs::write(&existing, b"before").unwrap();
        let snapshots = snapshot_files(&[existing.clone(), created.clone()]).unwrap();

        fs::write(&existing, b"after").unwrap();
        fs::write(&created, b"partial").unwrap();
        restore_snapshots(snapshots).unwrap();

        assert_eq!(fs::read(existing).unwrap(), b"before");
        assert!(!created.exists());
    }

    #[test]
    fn schema_breaks_allowed_only_for_minor_or_major_bump() {
        assert!(schema_breaks_allowed_for_bump(
            Some("scryer-v0.16.8"),
            &Version::new(0, 17, 0)
        ));
        assert!(schema_breaks_allowed_for_bump(
            Some("scryer-v0.17.3"),
            &Version::new(1, 0, 0)
        ));
        assert!(!schema_breaks_allowed_for_bump(
            Some("scryer-v0.17.0"),
            &Version::new(0, 17, 1)
        ));
        assert!(!schema_breaks_allowed_for_bump(
            None,
            &Version::new(0, 17, 0)
        ));
        assert!(!schema_breaks_allowed_for_bump(
            Some("not-a-version"),
            &Version::new(0, 17, 0)
        ));
    }

    fn sample_release_dry_run_cache() -> ReleaseDryRunCache {
        ReleaseDryRunCache {
            success: true,
            created_at: "2026-05-02T00:00:00Z".to_string(),
            git_commit: "abc123".to_string(),
            branch: "main".to_string(),
            worktree_clean_at_start: true,
            release_args: "bump:patch".to_string(),
            latest_tag_seen: Some("scryer-v0.13.1".to_string()),
            next_version: "0.13.2".to_string(),
            tag_name: "scryer-v0.13.2".to_string(),
            validated_steps: REQUIRED_SCRYER_DRY_RUN_STEPS
                .iter()
                .map(|step| (*step).to_string())
                .collect(),
            release_notes_path: Some("release-notes/scryer-v0.13.2.md".to_string()),
            release_notes_sha256: Some("sha256:release-notes".to_string()),
            trust_root_sha256: Some("trust-root".to_string()),
            failure_message: None,
        }
    }

    fn sample_release_dry_run_expectations<'a>() -> ReleaseDryRunExpectations<'a> {
        ReleaseDryRunExpectations {
            git_commit: "abc123",
            validation_scope: ReleaseValidationScope::Full,
            release_args: "bump:patch",
            latest_tag_seen: Some("scryer-v0.13.1"),
            next_version: "0.13.2",
            tag_name: "scryer-v0.13.2",
            release_notes_path: "release-notes/scryer-v0.13.2.md",
            release_notes_sha256: "sha256:release-notes",
            trust_root_sha256: Some("trust-root"),
        }
    }

    #[test]
    fn release_validation_scope_is_meta_only_for_ci_and_docs() {
        let paths = [
            Path::new(".github/workflows/scryer.yml"),
            Path::new("README.md"),
            Path::new("docs/releasing.md"),
        ];
        assert_eq!(
            classify_release_validation_paths(paths),
            ReleaseValidationScope::MetaOnly
        );
    }

    #[test]
    fn release_validation_scope_is_meta_only_without_product_changes() {
        assert_eq!(
            classify_release_validation_paths([]),
            ReleaseValidationScope::MetaOnly
        );
    }

    #[test]
    fn release_validation_scope_is_web_only_for_web_and_ci_paths() {
        let paths = [
            Path::new("apps/scryer-web/src/app.tsx"),
            Path::new("apps/scryer-web/package-lock.json"),
            Path::new(".github/workflows/scryer.yml"),
        ];
        assert_eq!(
            classify_release_validation_paths(paths),
            ReleaseValidationScope::WebOnly
        );
    }

    #[test]
    fn release_validation_scope_fails_closed_for_non_web_product_paths() {
        let paths = [
            Path::new("apps/scryer-web/src/app.tsx"),
            Path::new("crates/scryer/src/main.rs"),
        ];
        assert_eq!(
            classify_release_validation_paths(paths),
            ReleaseValidationScope::Full
        );
    }

    #[test]
    fn release_notes_only_dirty_tree_skips_the_operator_prompt() {
        let notes = "release-notes/scryer-v1.2.3.md";

        assert!(dirty_paths_are_release_notes_only(
            "?? release-notes/scryer-v1.2.3.md\n",
            notes
        ));
        assert!(dirty_paths_are_release_notes_only(
            " M release-notes/scryer-v1.2.3.md\n",
            notes
        ));
        assert!(!dirty_paths_are_release_notes_only(
            "?? release-notes/scryer-v1.2.3.md\n M crates/scryer/src/main.rs\n",
            notes
        ));
        assert!(!dirty_paths_are_release_notes_only(
            " M crates/scryer/src/main.rs\n",
            notes
        ));
        assert!(!dirty_paths_are_release_notes_only("", notes));
        assert!(!dirty_paths_are_release_notes_only(
            "?? release-notes/scryer-v1.2.2.md\n",
            notes
        ));
    }

    #[test]
    fn porcelain_status_paths_read_renames_and_quoted_paths() {
        assert_eq!(
            porcelain_status_paths("R  release-notes/old.md -> release-notes/new.md\n"),
            vec!["release-notes/new.md".to_string()]
        );
        assert_eq!(
            porcelain_status_paths("?? \"release-notes/scryer-v1.2.3.md\"\n"),
            vec!["release-notes/scryer-v1.2.3.md".to_string()]
        );
    }

    #[test]
    fn release_notes_path_uses_tag_name() {
        let ctx = TaskContext::new();
        let path = release_notes_path(&ctx, "scryer-v1.2.3");
        assert_eq!(path, ctx.path("release-notes/scryer-v1.2.3.md"));
        assert_eq!(
            release_notes_path_relative("scryer-v1.2.3"),
            "release-notes/scryer-v1.2.3.md"
        );
    }

    #[test]
    fn release_notes_validation_accepts_either_heading() {
        let temp = tempfile::tempdir().unwrap();
        let version = Version::parse("1.2.3").unwrap();

        let human = temp.path().join("human.md");
        fs::write(
            &human,
            "# Scryer 1.2.3 release notes\n\n- Improved imports.\n",
        )
        .unwrap();
        validate_release_notes_document(&human, "scryer-v1.2.3", &version).unwrap();

        let tagged = temp.path().join("tagged.md");
        fs::write(&tagged, "# scryer-v1.2.3\n\n- Improved imports.\n").unwrap();
        validate_release_notes_document(&tagged, "scryer-v1.2.3", &version).unwrap();
    }

    #[test]
    fn release_notes_validation_rejects_wrong_heading() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("notes.md");
        fs::write(&path, "# Release notes\n\n- Improved imports.\n").unwrap();

        let error = validate_release_notes_document(
            &path,
            "scryer-v1.2.3",
            &Version::parse("1.2.3").unwrap(),
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains(
            "release notes must start with `# Scryer 1.2.3 release notes` or `# scryer-v1.2.3`"
        ));
    }

    #[test]
    fn release_notes_validation_rejects_placeholder_text() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("notes.md");
        fs::write(&path, "# scryer-v1.2.3\n\n- TBD\n").unwrap();

        let error = validate_release_notes_document(
            &path,
            "scryer-v1.2.3",
            &Version::parse("1.2.3").unwrap(),
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains("placeholder text"));
    }

    #[test]
    fn release_notes_validation_no_longer_requires_an_ai_marker() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("notes.md");
        fs::write(
            &path,
            "# Scryer 1.2.3 release notes\n\n- Written by hand, no marker line.\n",
        )
        .unwrap();

        validate_release_notes_document(&path, "scryer-v1.2.3", &Version::parse("1.2.3").unwrap())
            .unwrap();
    }

    #[test]
    fn missing_release_notes_fail_with_agent_authoring_instructions() {
        let temp = tempfile::tempdir().unwrap();
        let ctx = TaskContext::with_repo_root(temp.path().to_path_buf());
        let version = Version::parse("1.2.3").unwrap();

        let error =
            require_release_notes(&ctx, Some("scryer-v1.2.2"), "scryer-v1.2.3", &version, true)
                .unwrap_err();
        let message = format!("{error:#}");

        assert!(message.contains("release notes are missing"));
        assert!(message.contains("release-notes/scryer-v1.2.3.md"));
        assert!(message.contains("If you are an agent running this command"));
        assert!(message.contains("Write release-notes/scryer-v1.2.3.md yourself"));
        assert!(message.contains("# Scryer 1.2.3 release notes"));
        assert!(message.contains("cargo xtask release --dry-run"));

        let context_path = release_notes_context_path(&ctx, "scryer-v1.2.3");
        assert!(message.contains(&relative_to_repo_root(&ctx, &context_path).unwrap()));
        let context = fs::read_to_string(&context_path).unwrap();
        assert!(context.contains("# Release Notes Authoring Context"));
        assert!(context.contains("Write the notes to: release-notes/scryer-v1.2.3.md"));
    }

    #[test]
    fn invalid_release_notes_fail_with_agent_authoring_instructions() {
        let temp = tempfile::tempdir().unwrap();
        let ctx = TaskContext::with_repo_root(temp.path().to_path_buf());
        let version = Version::parse("1.2.3").unwrap();
        let notes_path = ctx.path("release-notes/scryer-v1.2.3.md");
        fs::create_dir_all(notes_path.parent().unwrap()).unwrap();
        fs::write(&notes_path, "# Wrong heading\n\n- Something changed.\n").unwrap();

        let error =
            require_release_notes(&ctx, Some("scryer-v1.2.2"), "scryer-v1.2.3", &version, true)
                .unwrap_err();
        let message = format!("{error:#}");

        assert!(message.contains("are not usable"));
        assert!(message.contains("release notes must start with"));
        assert!(message.contains("If you are an agent running this command"));
    }

    #[test]
    fn present_release_notes_pass_preflight_without_writing_authoring_context() {
        let temp = tempfile::tempdir().unwrap();
        let ctx = TaskContext::with_repo_root(temp.path().to_path_buf());
        let version = Version::parse("1.2.3").unwrap();
        let notes_path = ctx.path("release-notes/scryer-v1.2.3.md");
        fs::create_dir_all(notes_path.parent().unwrap()).unwrap();
        fs::write(
            &notes_path,
            "# Scryer 1.2.3 release notes\n\n## Highlights\n\n- Imports are faster.\n",
        )
        .unwrap();

        let resolved =
            require_release_notes(&ctx, Some("scryer-v1.2.2"), "scryer-v1.2.3", &version, true)
                .unwrap();

        assert_eq!(resolved, notes_path);
        assert!(!release_notes_context_path(&ctx, "scryer-v1.2.3").exists());
    }

    #[test]
    fn sdk_release_tag_uses_independent_prefix() {
        let version = Version::parse("1.0.0").unwrap();
        assert_eq!(sdk_release_tag_name(&version), "plugin-sdk-v1.0.0");
    }

    #[test]
    fn sdk_release_version_rejects_leading_v() {
        assert!(parse_sdk_release_version("v1.0.0").is_err());
    }

    #[test]
    fn sdk_release_scope_excludes_unrelated_paths() {
        assert!(sdk_release_scoped_path(
            "crates/scryer-plugin-sdk/src/lib.rs"
        ));
        assert!(sdk_release_scoped_path("Cargo.lock"));
        assert!(sdk_release_scoped_path(".github/workflows/plugin-sdk.yml"));
        assert!(sdk_release_scoped_path("xtask/Cargo.toml"));
        assert!(sdk_release_scoped_path("xtask/src/main.rs"));
        assert!(!sdk_release_scoped_path(
            "crates/scryer-application/Cargo.toml"
        ));
    }

    #[test]
    fn sdk_runtime_version_round_trips_constant() {
        let source = "pub const SDK_VERSION: &str = \"1.4.0\";\n";
        let updated =
            replace_sdk_runtime_version(source, &Version::parse("1.0.0").unwrap()).unwrap();
        assert_eq!(
            sdk_runtime_version_from_source(&updated).unwrap(),
            Version::parse("1.0.0").unwrap()
        );
    }

    #[test]
    fn app_release_package_filter_excludes_non_app_release_crates() {
        assert!(!is_scryer_app_release_package("scryer-plugin-sdk"));
        assert!(!is_scryer_app_release_package("xtask"));
        assert!(!is_scryer_app_release_package("xtask-release"));
        assert!(!is_scryer_app_release_package("xtask-migrations"));
        assert!(!is_scryer_app_release_package("xtask-support"));
        assert!(!is_scryer_app_release_package("xtask-trust-root"));
        assert!(is_scryer_app_release_package("scryer"));
    }

    fn sample_winget_artifacts() -> Vec<WingetArtifact> {
        vec![
            WingetArtifact {
                architecture: "x64",
                asset_name: WINGET_WINDOWS_X64_ASSET,
                installer_url: format!(
                    "https://github.com/scryer-media/scryer/releases/download/scryer-v0.16.5/{WINGET_WINDOWS_X64_ASSET}"
                ),
                installer_sha256: "A".repeat(64),
                product_code: "{12345678-1234-1234-1234-1234567890AB}".to_string(),
            },
            WingetArtifact {
                architecture: "arm64",
                asset_name: WINGET_WINDOWS_ARM64_ASSET,
                installer_url: format!(
                    "https://github.com/scryer-media/scryer/releases/download/scryer-v0.16.5/{WINGET_WINDOWS_ARM64_ASSET}"
                ),
                installer_sha256: "B".repeat(64),
                product_code: "{87654321-4321-4321-4321-BA0987654321}".to_string(),
            },
        ]
    }

    #[test]
    fn winget_installer_manifest_uses_msi_contract() {
        let version = Version::parse("0.16.5").unwrap();
        let manifest =
            winget_installer_manifest(&version, "2026-06-24", &sample_winget_artifacts());

        assert!(manifest.contains("PackageIdentifier: ScryerMedia.Scryer"));
        assert!(manifest.contains("PackageVersion: 0.16.5"));
        assert!(manifest.contains("winget-manifest.installer.1.10.0.schema.json"));
        assert!(manifest.contains("ManifestVersion: 1.10.0"));
        assert!(manifest.contains("InstallerType: msi"));
        assert!(manifest.contains("UpgradeBehavior: install"));
        assert!(manifest.contains("ProductCode: '{12345678-1234-1234-1234-1234567890AB}'"));
        assert!(manifest.contains("Architecture: x64"));
        assert!(manifest.contains("Architecture: arm64"));
        assert!(manifest.contains(WINGET_WINDOWS_X64_ASSET));
        assert!(manifest.contains(WINGET_WINDOWS_ARM64_ASSET));
        assert!(manifest.contains("ReleaseDate: 2026-06-24"));
    }

    #[test]
    fn msi_product_code_validation_rejects_malformed_values() {
        assert!(is_msi_product_code(
            "{12345678-1234-1234-1234-1234567890AB}"
        ));
        assert!(!is_msi_product_code("12345678-1234-1234-1234-1234567890AB"));
        assert!(!is_msi_product_code(
            "{12345678-1234-1234-1234-1234567890AG}"
        ));
        assert!(!is_msi_product_code(
            "{12345678_1234_1234_1234_1234567890AB}"
        ));
    }

    #[test]
    fn winget_locale_manifest_matches_scryer_identity() {
        let version = Version::parse("0.16.5").unwrap();
        let manifest = winget_locale_manifest(&version);

        assert!(manifest.contains("PackageIdentifier: ScryerMedia.Scryer"));
        assert!(manifest.contains("winget-manifest.defaultLocale.1.10.0.schema.json"));
        assert!(manifest.contains("ManifestVersion: 1.10.0"));
        assert!(manifest.contains("Publisher: Scryer Media"));
        assert!(manifest.contains("PackageName: Scryer"));
        assert!(manifest.contains("License: GPL-3.0"));
        assert!(manifest.contains("Moniker: scryer"));
        assert!(manifest.contains(
            "ReleaseNotesUrl: https://github.com/scryer-media/scryer/releases/tag/scryer-v0.16.5"
        ));
    }

    #[test]
    fn winget_manifest_writer_uses_package_version_directory() {
        let output_dir = tempfile::tempdir().unwrap();
        let version = Version::parse("0.16.5").unwrap();

        let manifest_dir = write_winget_manifests(
            output_dir.path(),
            &version,
            "2026-06-24",
            &sample_winget_artifacts(),
        )
        .unwrap();

        assert_eq!(
            manifest_dir.strip_prefix(output_dir.path()).unwrap(),
            Path::new("ScryerMedia.Scryer").join("0.16.5")
        );
        assert!(
            manifest_dir
                .join("ScryerMedia.Scryer.installer.yaml")
                .is_file()
        );
        assert!(manifest_dir.join("ScryerMedia.Scryer.yaml").is_file());
        assert!(
            fs::read_to_string(manifest_dir.join("ScryerMedia.Scryer.yaml"))
                .unwrap()
                .contains("winget-manifest.version.1.10.0.schema.json")
        );
        assert!(
            manifest_dir
                .join("ScryerMedia.Scryer.locale.en-US.yaml")
                .is_file()
        );
    }

    #[test]
    fn winget_version_and_repository_validation_are_strict() {
        assert_eq!(
            normalize_winget_version("scryer-v0.16.5").unwrap(),
            Version::parse("0.16.5").unwrap()
        );
        assert_eq!(
            normalize_github_repository("/scryer-media/scryer/").unwrap(),
            "scryer-media/scryer"
        );
        assert!(normalize_github_repository("https://github.com/scryer-media/scryer").is_err());
        assert!(validate_winget_release_date("2026/06/24").is_err());
    }

    #[test]
    fn release_args_signature_uses_bump_mode_when_version_not_explicit() {
        assert_eq!(
            release_args_signature(None, VersionBump::Minor, false),
            "bump:minor"
        );
    }

    #[test]
    fn release_args_signature_uses_explicit_version_when_present() {
        let version = Version::parse("1.2.3").unwrap();
        assert_eq!(
            release_args_signature(Some(&version), VersionBump::Patch, false),
            "version:1.2.3"
        );
    }

    #[test]
    fn release_args_signature_records_the_breaking_api_override() {
        assert_eq!(
            release_args_signature(None, VersionBump::Patch, true),
            "bump:patch+allow-breaking-api"
        );
        let version = Version::parse("1.2.3").unwrap();
        assert_eq!(
            release_args_signature(Some(&version), VersionBump::Patch, true),
            "version:1.2.3+allow-breaking-api"
        );
    }

    #[test]
    fn schema_break_permission_prefers_the_version_bump_over_the_override() {
        assert_eq!(
            schema_break_permission(Some("scryer-v0.21.14"), &Version::new(0, 22, 0), true),
            Some(SchemaBreakPermission::VersionBump)
        );
        assert_eq!(
            schema_break_permission(Some("scryer-v0.21.14"), &Version::new(0, 22, 0), false),
            Some(SchemaBreakPermission::VersionBump)
        );
    }

    #[test]
    fn schema_break_permission_lets_the_override_through_on_a_patch_release() {
        assert_eq!(
            schema_break_permission(Some("scryer-v0.21.14"), &Version::new(0, 21, 15), true),
            Some(SchemaBreakPermission::OperatorOverride)
        );
        assert_eq!(
            schema_break_permission(Some("scryer-v0.21.14"), &Version::new(0, 21, 15), false),
            None
        );
        // Without a parsable previous tag the bump rule cannot apply; the
        // override still can.
        assert_eq!(
            schema_break_permission(None, &Version::new(0, 21, 15), true),
            Some(SchemaBreakPermission::OperatorOverride)
        );
    }

    #[test]
    fn release_dry_run_cache_round_trips_through_json() {
        let cache = sample_release_dry_run_cache();
        let json = serde_json::to_string(&cache).unwrap();
        let decoded: ReleaseDryRunCache = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, cache);
    }

    #[test]
    fn release_dry_run_cache_requires_target_version_validation() {
        for scope in [
            ReleaseValidationScope::Full,
            ReleaseValidationScope::WebOnly,
            ReleaseValidationScope::MetaOnly,
        ] {
            let mut cache = sample_release_dry_run_cache();
            cache
                .validated_steps
                .retain(|step| step != "application_version_bump");
            let mut expected = sample_release_dry_run_expectations();
            expected.validation_scope = scope;
            assert_eq!(
                release_dry_run_cache_rejection_reason(&cache, &expected).as_deref(),
                Some(
                    "dry run did not record required release-blocking validations: application_version_bump"
                ),
            );
        }
    }

    #[test]
    fn release_version_bump_updates_only_app_manifests_and_is_idempotent() {
        let repo = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"app\", \"sdk\", \"tool\"]\n",
        )
        .unwrap();
        for (dir, name) in [
            ("app", "scryer"),
            ("sdk", "scryer-plugin-sdk"),
            ("tool", "xtask-release"),
        ] {
            fs::create_dir(repo.path().join(dir)).unwrap();
            fs::write(
                repo.path().join(dir).join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\ndescription = \"fixture\"\n"
                ),
            )
            .unwrap();
        }
        let ctx = TaskContext::with_repo_root(repo.path().to_path_buf());
        let target = Version::new(0, 99, 1);
        assert!(require_scryer_release_versions(&ctx, &target).is_err());
        bump_scryer_release_versions(&ctx, &target).unwrap();
        require_scryer_release_versions(&ctx, &target).unwrap();
        let app = repo.path().join("app/Cargo.toml");
        let bumped = fs::read_to_string(&app).unwrap();
        assert_eq!(package_version(&app).unwrap(), target);
        assert!(bumped.contains("description = \"fixture\""));
        for dir in ["sdk", "tool"] {
            assert_eq!(
                package_version(&repo.path().join(dir).join("Cargo.toml")).unwrap(),
                Version::new(0, 1, 0)
            );
        }
        bump_scryer_release_versions(&ctx, &target).unwrap();
        assert_eq!(fs::read_to_string(&app).unwrap(), bumped);
    }

    #[test]
    fn release_dry_run_cache_requires_web_format_check() {
        for scope in [
            ReleaseValidationScope::Full,
            ReleaseValidationScope::WebOnly,
        ] {
            let mut cache = sample_release_dry_run_cache();
            cache.validated_steps.retain(|step| step != "web_format");
            let mut expected = sample_release_dry_run_expectations();
            expected.validation_scope = scope;
            assert_eq!(
                release_dry_run_cache_rejection_reason(&cache, &expected).as_deref(),
                Some("dry run did not record required release-blocking validations: web_format"),
            );
        }
    }

    #[test]
    fn release_dry_run_cache_rejects_unsuccessful_prior_run() {
        let mut cache = sample_release_dry_run_cache();
        cache.success = false;
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("previous dry run did not complete successfully")
        );
    }

    #[test]
    fn release_dry_run_cache_allows_dirty_start_when_other_inputs_match() {
        let mut cache = sample_release_dry_run_cache();
        cache.worktree_clean_at_start = false;
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert!(reason.is_none());
    }

    #[test]
    fn release_dry_run_cache_rejects_commit_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.git_commit = "def456".to_string();
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(reason.as_deref(), Some("HEAD commit changed since dry run"));
    }

    #[test]
    fn release_dry_run_cache_accepts_only_ci_workflow_changes() {
        assert!(release_dry_run_tooling_paths_only([Path::new(
            ".github/workflows/scryer.yml"
        )]));
        assert!(release_dry_run_tooling_paths_only([]));
        for path in [
            "xtask-release/src/main.rs",
            "Cargo.lock",
            "xtask-release/Cargo.toml",
            "crates/scryer/src/main.rs",
            "apps/scryer-web/package-lock.json",
            "docker/Dockerfile",
            "release-notes/scryer-v0.21.13.md",
            ".github/scripts/check_graphql_schema.py",
            ".cargo/config.toml",
            "xtask/src/main.rs",
        ] {
            assert!(
                !release_dry_run_tooling_paths_only([
                    Path::new(".github/workflows/scryer.yml"),
                    Path::new(path),
                ]),
                "application validation must be invalidated by {path}"
            );
        }
        assert!(!release_dry_run_tooling_paths_only([
            Path::new("crates/scryer/src/main.rs"),
            Path::new("xtask-release/src/moved.rs"),
        ]));
    }

    #[test]
    fn release_dry_run_cache_rejects_args_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.release_args = "bump:minor".to_string();
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("release arguments changed since dry run")
        );
    }

    #[test]
    fn release_dry_run_cache_rejects_latest_tag_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.latest_tag_seen = Some("scryer-v0.13.0".to_string());
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("latest release tag changed since dry run")
        );
    }

    #[test]
    fn release_dry_run_cache_rejects_next_tag_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.tag_name = "scryer-v0.13.3".to_string();
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("computed release tag changed since dry run")
        );
    }

    #[test]
    fn release_dry_run_cache_rejects_release_notes_path_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.release_notes_path = Some("release-notes/scryer-v0.13.3.md".to_string());
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("release notes path changed since dry run")
        );
    }

    #[test]
    fn release_dry_run_cache_rejects_release_notes_hash_mismatch() {
        let mut cache = sample_release_dry_run_cache();
        cache.release_notes_sha256 = Some("sha256:changed".to_string());
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some("release notes changed since dry run")
        );
    }

    #[test]
    fn release_dry_run_cache_rejects_missing_graphql_api_compat_step() {
        let mut cache = sample_release_dry_run_cache();
        cache
            .validated_steps
            .retain(|step| step != GRAPHQL_API_COMPAT_STEP);
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert_eq!(
            reason.as_deref(),
            Some(
                "dry run did not record required release-blocking validations: graphql_api_compat"
            )
        );
    }

    #[test]
    fn release_dry_run_cache_accepts_ci_docs_only_required_steps() {
        let mut cache = sample_release_dry_run_cache();
        cache.validated_steps = ReleaseValidationScope::MetaOnly
            .required_steps()
            .iter()
            .map(|step| (*step).to_string())
            .collect();
        let mut expectations = sample_release_dry_run_expectations();
        expectations.validation_scope = ReleaseValidationScope::MetaOnly;
        assert!(release_dry_run_cache_rejection_reason(&cache, &expectations).is_none());
    }

    #[test]
    fn graphql_api_compat_allows_missing_previous_schema_for_baseline_bootstrap() {
        let version = Version::parse(GRAPHQL_API_BASELINE_VERSION).unwrap();

        assert!(allow_missing_previous_graphql_schema(&version));
    }

    #[test]
    fn graphql_api_compat_rejects_missing_previous_schema_after_baseline() {
        let version = Version::parse("0.16.4").unwrap();

        assert!(!allow_missing_previous_graphql_schema(&version));
    }

    #[test]
    fn release_dry_run_cache_requires_the_validated_trust_root() {
        let cache = sample_release_dry_run_cache();
        for trust_root_sha256 in [None, Some("another-root")] {
            let expected = ReleaseDryRunExpectations {
                trust_root_sha256,
                ..sample_release_dry_run_expectations()
            };
            assert_eq!(
                release_dry_run_cache_rejection_reason(&cache, &expected).as_deref(),
                Some("Sigstore trust root is missing or changed since dry run")
            );
        }
    }

    #[test]
    fn release_dry_run_cache_accepts_matching_inputs() {
        let cache = sample_release_dry_run_cache();
        let reason =
            release_dry_run_cache_rejection_reason(&cache, &sample_release_dry_run_expectations());
        assert!(reason.is_none());
    }

    #[test]
    fn release_hygiene_flags_local_absolute_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-plugin-sdk/src/lib.rs"),
            "const SDK_ROOT: &str = \"/Users/example/dev/scryer-media/scryer\";",
        );

        assert_eq!(
            violations,
            vec![
                "crates/scryer-plugin-sdk/src/lib.rs:1: local absolute path reference: const SDK_ROOT: &str = \"/Users/example/dev/scryer-media/scryer\";"
                    .to_string()
            ]
        );
    }

    #[test]
    fn release_hygiene_flags_home_relative_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-application/src/lib.rs"),
            "const DESIGN: &str = \"~/private/design.md\";",
        );

        assert_eq!(
            violations,
            vec![
                "crates/scryer-application/src/lib.rs:1: local absolute path reference: const DESIGN: &str = \"~/private/design.md\";"
                    .to_string()
            ]
        );
    }

    #[test]
    fn release_hygiene_allows_linuxbrew_installation_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-application/src/application_upgrade/installation.rs"),
            "const BINARY: &str = \"/home/linuxbrew/.linuxbrew/bin/scryer\";",
        );

        assert!(violations.is_empty());
    }

    #[test]
    fn release_hygiene_flags_linux_user_home_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-application/src/lib.rs"),
            "const DESIGN: &str = \"/home/developer/private/design.md\";",
        );

        assert_eq!(
            violations,
            vec![
                "crates/scryer-application/src/lib.rs:1: local absolute path reference: const DESIGN: &str = \"/home/developer/private/design.md\";"
                    .to_string()
            ]
        );
    }

    #[test]
    fn release_hygiene_allows_users_api_routes() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-infrastructure-identity/src/external_identity.rs"),
            r#"
                .and(path("/Users/AuthenticateByName"))
                let avatar = format!("{}/Users/jf-user/Images/Primary?tag=tag", server.uri());
            "#,
        );

        assert!(violations.is_empty());
    }

    #[test]
    fn release_hygiene_flags_sibling_e2e_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-application/src/lib.rs"),
            "let fixture = manifest_dir.join(\"../e2e/testdata\").join(name);",
        );

        assert_eq!(
            violations,
            vec![
                "crates/scryer-application/src/lib.rs:1: sibling e2e repo reference: let fixture = manifest_dir.join(\"../e2e/testdata\").join(name);"
                    .to_string()
            ]
        );
    }

    #[test]
    fn release_hygiene_allows_known_diagnostics_paths_only() {
        let path = Path::new("crates/scryer-application/src/diagnostics/tests.rs");
        let fixture = r"C:\Users\someone\Downloads\Synthetic.Release.mkv";
        assert!(scan_release_hygiene_content(path, fixture).is_empty());
        assert_eq!(
            scan_release_hygiene_content(path, &format!("{fixture} /home/private/file")).len(),
            1
        );
        assert_eq!(
            scan_release_hygiene_content(Path::new("other.rs"), fixture).len(),
            1
        );
    }

    #[test]
    fn release_hygiene_allows_repo_local_paths() {
        let violations = scan_release_hygiene_content(
            Path::new("crates/scryer-application/src/lib.rs"),
            "let fixture = manifest_dir.join(\"tests/fixtures\").join(name);",
        );

        assert!(violations.is_empty());
    }

    #[test]
    fn release_hygiene_allows_workflow_runner_paths() {
        let violations = scan_release_hygiene_content(
            Path::new(".github/workflows/scryer.yml"),
            "      SCCACHE_DIR: /home/runner/.cache/sccache",
        );

        assert!(violations.is_empty());
    }

    #[test]
    fn release_hygiene_allows_release_tooling_fixture_strings() {
        let violations = scan_release_hygiene_content(
            Path::new("xtask-release/src/main.rs"),
            "const SDK_ROOT: &str = \"/Users/example/dev/scryer-media/scryer\";\nlet fixture = manifest_dir.join(\"../e2e/testdata\").join(name);",
        );

        assert!(violations.is_empty());
    }
}
