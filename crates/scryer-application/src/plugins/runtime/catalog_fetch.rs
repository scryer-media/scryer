#[derive(Clone, Debug)]
struct CatalogPluginResolution {
    catalog_entry: CatalogV3PluginEntry,
    release: CatalogV3PluginRelease,
    artifact: CatalogV3PluginArtifact,
    source_kind: PluginSourceKind,
    effective_support_tier: PluginSupportTier,
    github_repo: GitHubRepo,
}
#[derive(Clone, Debug, Default)]
struct CatalogPluginSourceResolution {
    central: Option<CatalogV3>,
    resolved: Vec<CatalogPluginResolution>,
}
struct PreparedCatalogPluginInstall {
    plugin_id: String,
    expected_plugin_type: String,
    expected_provider_type: String,
    release: DownloadedPluginReleaseContract,
    scryer_constraint: Option<String>,
    source_kind: PluginSourceKind,
    support_tier: PluginSupportTier,
    persisted_wasm_bytes: Vec<u8>,
    runtime_wasm_bytes: Vec<u8>,
    runtime_first_party: bool,
    wasm_encoding: PluginWasmEncoding,
    wasm_digest_algo: String,
    source_url: String,
    publisher: String,
    docs_url: String,
    source_repo: String,
    manifest_url: String,
    wasm_digest: String,
    artifact_digest: String,
    description: String,
}
struct ValidatedCatalogPluginInstall {
    descriptor: PluginDescriptor,
    sdk_constraint: String,
    scryer_constraint: Option<String>,
    source_kind: PluginSourceKind,
    support_tier: PluginSupportTier,
    persisted_wasm_bytes: Vec<u8>,
    runtime_wasm_bytes: Vec<u8>,
    runtime_first_party: bool,
    wasm_encoding: PluginWasmEncoding,
    wasm_digest_algo: String,
    source_url: String,
    publisher: String,
    docs_url: String,
    source_repo: String,
    manifest_url: String,
    wasm_digest: String,
    artifact_digest: String,
    description: String,
}
/// Community rule pack entry from the official catalog.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RulePackRegistryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub digest: String,
    pub source_url: String,
    pub customizable: bool,
    #[serde(default)]
    pub min_scryer_version: Option<String>,
}
impl RulePackRegistryEntry {
    fn from_release(
        value: &CatalogV3RulePackEntry,
        release: &CatalogV3RulePackRelease,
        artifact: &CatalogV3DistributionArtifact,
    ) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            description: value.description.clone(),
            author: value.author.clone(),
            version: release.version.clone(),
            digest: release
                .rule_pack_digests
                .first()
                .cloned()
                .unwrap_or_default(),
            source_url: artifact.url.clone(),
            customizable: release.customizable,
            min_scryer_version: release.min_scryer_version.clone(),
        }
    }
}
/// Full rule pack JSON fetched from a URL.
#[derive(Clone, Debug, Deserialize)]
struct RulePackManifest {
    schema_version: u32,
    id: String,
    name: String,
    description: String,
    author: String,
    version: String,
    #[serde(default = "default_rule_pack_customizable")]
    customizable: bool,
    rules: Vec<RulePackRule>,
}
/// A signed, decoded, and schema-validated rule pack ready for installation.
#[derive(Clone, Debug)]
pub struct VerifiedRulePack {
    pub registry: RulePackRegistryEntry,
    pub revision: String,
    pub templates: Vec<RulePackTemplate>,
}

const fn default_rule_pack_customizable() -> bool {
    true
}
struct FetchedCatalogArtifact {
    persisted_wasm_bytes: Vec<u8>,
    wasm_bytes: Vec<u8>,
    artifact_url: String,
    artifact_digest: String,
    wasm_encoding: PluginWasmEncoding,
}
struct FetchedSignedBlob {
    raw: Vec<u8>,
    actual_url: String,
    signature_bundle: Vec<u8>,
}
fn parse_catalog_release_version(
    plugin_id: &str,
    release: &CatalogV3PluginRelease,
) -> Option<semver::Version> {
    semver::Version::parse(release.version.trim_start_matches('v')).map_or_else(
        |error| {
            warn!(
                plugin_id,
                version = release.version.as_str(),
                error = %error,
                "skipping plugin release with invalid version"
            );
            None
        },
        Some,
    )
}
fn parse_catalog_release_sdk_req(
    plugin_id: &str,
    release: &CatalogV3PluginRelease,
) -> Option<semver::VersionReq> {
    let constraint = effective_host_sdk_constraint(None, &release.sdk_constraint);
    semver::VersionReq::parse(constraint.trim()).map_or_else(
        |error| {
            warn!(
                plugin_id,
                version = release.version.as_str(),
                sdk_constraint = constraint.as_str(),
                error = %error,
                "skipping plugin release with invalid sdk_constraint"
            );
            None
        },
        Some,
    )
}
fn catalog_release_is_sdk_compatible(plugin_id: &str, release: &CatalogV3PluginRelease) -> bool {
    let Some(sdk_req) = parse_catalog_release_sdk_req(plugin_id, release) else {
        return false;
    };
    sdk_req.matches(current_sdk_version())
}
fn catalog_release_is_scryer_compatible(plugin_id: &str, release: &CatalogV3PluginRelease) -> bool {
    let parse_bound = |field: &'static str, raw: Option<&str>| {
        let Some(raw) = raw.map(str::trim).filter(|version| !version.is_empty()) else {
            return Some(None);
        };
        match semver::Version::parse(raw) {
            Ok(version) => Some(Some(version)),
            Err(_) => {
                warn!(
                    plugin_id,
                    version = release.version.as_str(),
                    bound = raw,
                    field,
                    "skipping plugin release with invalid Scryer version bound"
                );
                None
            }
        }
    };
    let Some(min_scryer_version) =
        parse_bound("min_scryer_version", release.min_scryer_version.as_deref())
    else {
        return false;
    };
    let Some(max_scryer_version) =
        parse_bound("max_scryer_version", release.max_scryer_version.as_deref())
    else {
        return false;
    };
    min_scryer_version
        .as_ref()
        .is_none_or(|min| current_scryer_version() >= min)
        && max_scryer_version
            .as_ref()
            .is_none_or(|max| current_scryer_version() <= max)
}
fn catalog_release_is_host_compatible(plugin_id: &str, release: &CatalogV3PluginRelease) -> bool {
    catalog_release_is_sdk_compatible(plugin_id, release)
        && catalog_release_is_scryer_compatible(plugin_id, release)
}
fn catalog_release_scryer_constraint(release: &CatalogV3PluginRelease) -> Option<String> {
    let mut bounds = Vec::new();
    if let Some(min) = release
        .min_scryer_version
        .as_deref()
        .map(str::trim)
        .filter(|version| !version.is_empty())
    {
        bounds.push(format!(">={min}"));
    }
    if let Some(max) = release
        .max_scryer_version
        .as_deref()
        .map(str::trim)
        .filter(|version| !version.is_empty())
    {
        bounds.push(format!("<={max}"));
    }
    (!bounds.is_empty()).then(|| bounds.join(", "))
}
#[cfg(test)]
fn latest_compatible_child_release(child: &ChildCatalog) -> Option<ChildCatalogRelease> {
    child
        .releases
        .iter()
        .filter_map(|release| {
            let constraint = effective_host_sdk_constraint(None, &release.sdk_constraint);
            let sdk_req = semver::VersionReq::parse(constraint.trim()).ok()?;
            sdk_req.matches(current_sdk_version()).then_some(release)
        })
        .filter_map(|release| {
            semver::Version::parse(release.version.trim_start_matches('v'))
                .ok()
                .map(|version| (version, release))
        })
        .max_by(|(left, _), (right, _)| left.cmp(right))
        .map(|(_, release)| release.clone())
}
fn installed_catalog_release(
    plugin: &CatalogV3PluginEntry,
    installation: &PluginInstallation,
) -> Option<CatalogV3PluginRelease> {
    plugin
        .releases
        .iter()
        .find(|release| {
            release.version == installation.version
                && release.sdk_constraint == installation.sdk_constraint
        })
        .cloned()
}
fn catalog_artifact_requires_simd(artifact: &CatalogV3PluginArtifact) -> bool {
    artifact.required_features.iter().any(|feature| {
        matches!(
            feature.trim().to_ascii_lowercase().as_str(),
            "simd128" | "relaxed-simd"
        )
    })
}
fn parsed_digest_matches(candidate: &str, algorithm: &str, digest: &str) -> bool {
    parse_digest_string(candidate).is_ok_and(|(candidate_algorithm, candidate_digest)| {
        candidate_algorithm.eq_ignore_ascii_case(algorithm)
            && candidate_digest.eq_ignore_ascii_case(digest)
    })
}
fn installed_wasm_matches_catalog_artifact(
    installation: &PluginInstallation,
    artifact: &CatalogV3PluginArtifact,
) -> bool {
    let (Some(algorithm), Some(digest)) = (
        installation.wasm_digest_algo.as_deref(),
        installation.wasm_digest.as_deref(),
    ) else {
        return false;
    };
    artifact
        .wasm_digests
        .iter()
        .any(|candidate| parsed_digest_matches(candidate, algorithm, digest))
}
fn installed_artifact_matches_catalog_artifact(
    installation: &PluginInstallation,
    artifact: &CatalogV3PluginArtifact,
) -> bool {
    if installation.wasm_digest_algo.is_some() && installation.wasm_digest.is_some() {
        return installed_wasm_matches_catalog_artifact(installation, artifact);
    }
    if let Some(artifact_digest) = installation.artifact_digest.as_deref()
        && let Ok((algorithm, digest)) = parse_digest_string(artifact_digest)
    {
        return artifact
            .digests
            .iter()
            .any(|candidate| parsed_digest_matches(candidate, &algorithm, &digest));
    }
    installation
        .source_url
        .as_deref()
        .is_some_and(|source_url| source_url.trim() == artifact.url.trim())
}
fn same_version_simd_artifact_update_available(
    installation: &PluginInstallation,
    release: &CatalogV3PluginRelease,
    artifact: &CatalogV3PluginArtifact,
) -> bool {
    release.sdk_constraint == installation.sdk_constraint
        && catalog_artifact_requires_simd(artifact)
        && !installed_artifact_matches_catalog_artifact(installation, artifact)
}
impl AppUseCase {
    /// Why no catalog release may replace this installation, or `None` when
    /// one may. Both the update offer and the upgrade itself ask this.
    ///
    /// A provider that runs on the host's own built-in is updated with the
    /// host, so no catalog release is an update to it. An operator's own
    /// override of a built-in is updated like any other downloaded plugin.
    fn catalog_plugin_update_refusal(
        &self,
        installation: &PluginInstallation,
    ) -> Option<PluginUpdateRefusalReason> {
        self.runs_on_host_builtin(installation)
            .then_some(PluginUpdateRefusalReason::BuiltIntoHost)
    }

    fn ensure_catalog_plugin_update_allowed(
        &self,
        installation: &PluginInstallation,
    ) -> AppResult<()> {
        match self.catalog_plugin_update_refusal(installation) {
            Some(reason) => Err(reason.into_error(&installation.plugin_id)),
            None => Ok(()),
        }
    }

    /// Whether to offer the operator this catalog release as an update.
    fn catalog_plugin_update_offered(
        &self,
        installation: &PluginInstallation,
        resolved: &CatalogPluginResolution,
    ) -> bool {
        self.catalog_plugin_update_refusal(installation).is_none()
            && catalog_plugin_update_available(installation, resolved)
    }
}
/// Whether the selected release supersedes what an installation stores, by
/// version or by a better artifact of the same version. Says nothing about
/// whether the installation runs a stored artifact at all; see
/// [`AppUseCase::catalog_plugin_update_offered`].
fn catalog_plugin_update_available(
    installation: &PluginInstallation,
    resolved: &CatalogPluginResolution,
) -> bool {
    let Some(selected_version) =
        parse_catalog_release_version(&resolved.catalog_entry.id, &resolved.release)
    else {
        return false;
    };
    let Ok(installed_version) = semver::Version::parse(installation.version.as_str()) else {
        return false;
    };
    match selected_version.cmp(&installed_version) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Equal => same_version_simd_artifact_update_available(
            installation,
            &resolved.release,
            &resolved.artifact,
        ),
        std::cmp::Ordering::Less => false,
    }
}
/// Select the best artifact of one release for this host.
///
/// `runtime_capabilities` is the host's capability-token set — WASI targets and
/// wasm features in one namespace, as declared by
/// `scryer_plugins::runtime_features`. An artifact the host cannot run is
/// skipped rather than rejected, so a release that only ships for a newer WASI
/// target simply yields nothing here and the caller falls back to an older
/// release.
fn select_catalog_release_artifact(
    release: &CatalogV3PluginRelease,
    runtime_capabilities: &HashSet<String>,
    cpu_class: crate::services::RuntimePerformanceClass,
) -> Option<CatalogV3PluginArtifact> {
    let preferred_encoding = preferred_plugin_artifact_encoding(cpu_class);
    let mut matching = release
        .artifacts
        .iter()
        .filter(|artifact| catalog_v3_artifact_is_runnable(artifact, runtime_capabilities))
        .cloned()
        .collect::<Vec<_>>();
    matching.sort_by(|left, right| {
        catalog_v3_artifact_preference(right)
            .cmp(&catalog_v3_artifact_preference(left))
            .then_with(|| {
                let left_preferred =
                    artifact_encoding_from_url(&left.url) == Some(preferred_encoding);
                let right_preferred =
                    artifact_encoding_from_url(&right.url) == Some(preferred_encoding);
                right_preferred.cmp(&left_preferred)
            })
    });
    matching.into_iter().next()
}
/// Newest release this host can actually run.
///
/// A release is a candidate only when the host satisfies its SDK and Scryer
/// version bounds *and* one of its artifacts is runnable here. That last clause
/// is the WASI-version fallback: offered `2.1.0` built only for a target this
/// build does not have and `2.0.4` built for one it does, this returns 2.0.4.
fn select_catalog_release_and_artifact(
    plugin: &CatalogV3PluginEntry,
    runtime_capabilities: &HashSet<String>,
    cpu_class: crate::services::RuntimePerformanceClass,
) -> Option<(CatalogV3PluginRelease, CatalogV3PluginArtifact)> {
    plugin
        .releases
        .iter()
        .filter(|release| catalog_release_is_host_compatible(&plugin.id, release))
        .filter_map(|release| {
            select_catalog_release_artifact(release, runtime_capabilities, cpu_class)
                .map(|artifact| (release, artifact))
        })
        .filter_map(|(release, artifact)| {
            parse_catalog_release_version(&plugin.id, release)
                .map(|version| (version, release, artifact))
        })
        .max_by(|(left, _, _), (right, _, _)| left.cmp(right))
        .map(|(_, release, artifact)| (release.clone(), artifact))
}
fn parse_rule_pack_release_version(
    pack_id: &str,
    release: &CatalogV3RulePackRelease,
) -> Option<semver::Version> {
    semver::Version::parse(release.version.trim_start_matches('v')).map_or_else(
        |error| {
            warn!(
                pack_id,
                version = release.version.as_str(),
                error = %error,
                "skipping rule pack release with invalid version"
            );
            None
        },
        Some,
    )
}
fn preferred_distribution_artifact_encoding(
    cpu_class: crate::services::RuntimePerformanceClass,
) -> &'static str {
    preferred_plugin_artifact_encoding(cpu_class)
}
fn select_distribution_artifact(
    artifacts: &[CatalogV3DistributionArtifact],
    cpu_class: crate::services::RuntimePerformanceClass,
) -> Option<CatalogV3DistributionArtifact> {
    let preferred_encoding = preferred_distribution_artifact_encoding(cpu_class);
    let mut matching = artifacts.to_vec();
    matching.sort_by(|left, right| {
        let left_preferred = artifact_encoding_from_url(&left.url) == Some(preferred_encoding);
        let right_preferred = artifact_encoding_from_url(&right.url) == Some(preferred_encoding);
        right_preferred.cmp(&left_preferred)
    });
    matching.into_iter().next()
}
fn select_rule_pack_release_and_artifact(
    pack: &CatalogV3RulePackEntry,
    cpu_class: crate::services::RuntimePerformanceClass,
) -> Option<(CatalogV3RulePackRelease, CatalogV3DistributionArtifact)> {
    select_rule_pack_candidate(pack, cpu_class, None, None)
}

fn select_rule_pack_candidate(
    pack: &CatalogV3RulePackEntry,
    cpu_class: crate::services::RuntimePerformanceClass,
    exact_version: Option<&str>,
    patch_from: Option<&semver::Version>,
) -> Option<(CatalogV3RulePackRelease, CatalogV3DistributionArtifact)> {
    pack.releases
        .iter()
        .filter(|release| {
            exact_version.is_none_or(|version| release.version == version)
                && release.min_scryer_version.as_ref().is_none_or(|version| {
                    semver::Version::parse(version)
                        .is_ok_and(|min| current_scryer_version() >= &min)
                })
        })
        .filter_map(|release| {
            select_distribution_artifact(&release.artifacts, cpu_class)
                .map(|artifact| (release, artifact))
        })
        .filter_map(|(release, artifact)| {
            parse_rule_pack_release_version(&pack.id, release)
                .map(|version| (version, release, artifact))
        })
        .filter(|(version, _, _)| {
            patch_from.is_none_or(|installed| {
                installed.pre.is_empty()
                    && version.pre.is_empty()
                    && version.major == installed.major
                    && version.minor == installed.minor
                    && version.cmp_precedence(installed).is_gt()
            })
        })
        .max_by(|(left, _, _), (right, _, _)| left.cmp(right))
        .map(|(_, release, artifact)| (release.clone(), artifact))
}
fn installation_is_catalog_official(installation: &PluginInstallation) -> bool {
    installation.source_kind == PluginSourceKind::Downloaded
        && installation.support_tier == PluginSupportTier::Official
        && installation.wasm_digest_algo.is_some()
        && installation.wasm_digest.is_some()
}
fn installation_is_first_party(installation: &PluginInstallation) -> bool {
    installation_is_catalog_official(installation)
}
fn catalog_resolution_is_first_party(resolved: &CatalogPluginResolution) -> bool {
    resolved.source_kind == PluginSourceKind::Downloaded
        && resolved.effective_support_tier == PluginSupportTier::Official
}
// Capability-aware clients read the modern redirect, published alongside the
// legacy `catalog-v3.redirect.json` ladder. The legacy ladder's rungs are
// per-stratum projections bounded by shipped tolerances (positional slots, see
// `fetch_verified_catalog_v3`); the modern redirect points at the unfiltered
// master catalog and may grow rungs for future runtimes. The legacy URLs stay
// below as last-resort candidates so a binary that boots before the first
// publish of the modern redirect still gets a catalog — a degraded projection
// instead of an outage.
const DEFAULT_CATALOG_URL: &str =
    "https://cdn.scryer.media/scryer/catalog/v3/catalog-v3.modern.redirect.json";
const FALLBACK_CATALOG_URL: &str = "https://github.com/scryer-media/scryer-plugins/releases/download/catalog%2Fv3/catalog-v3.modern.redirect.json";
const LEGACY_DEFAULT_CATALOG_URL: &str =
    "https://cdn.scryer.media/scryer/catalog/v3/catalog-v3.redirect.json";
const LEGACY_FALLBACK_CATALOG_URL: &str = "https://github.com/scryer-media/scryer-plugins/releases/download/catalog%2Fv3/catalog-v3.redirect.json";
const CATALOG_URL_ENV: &str = "SCRYER_PLUGIN_CATALOG_URL";
const CENTRAL_CATALOG_SOURCE_KEY: &str = "__central_catalog";
const LEGACY_CENTRAL_CATALOG_SOURCE_KEY: &str = "__central_catalog_v2";
const CENTRAL_CATALOG_REPO: &str = "scryer-media/scryer-plugins";
const CENTRAL_CATALOG_WORKFLOW: &str = ".github/workflows/release-plugin-v3.yml";
fn community_catalog_source_key(plugin_id: &str) -> String {
    format!("community:{plugin_id}")
}
fn plugin_catalog_url() -> String {
    std::env::var(CATALOG_URL_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_CATALOG_URL.to_string())
}
fn fallback_plugin_catalog_url() -> &'static str {
    FALLBACK_CATALOG_URL
}
fn signed_catalog_json_bundle_url(url: &str) -> String {
    format!("{url}.bundle.zst")
}
fn provider_catalog_families_for_plugin_type(plugin_type: &str) -> Vec<ProviderCatalogFamily> {
    if is_indexer_plugin_type(plugin_type) {
        return vec![ProviderCatalogFamily::Indexer];
    }

    match plugin_type {
        "download_client" => vec![ProviderCatalogFamily::DownloadClient],
        "notification" => vec![ProviderCatalogFamily::Notification],
        "subtitle_provider" => vec![ProviderCatalogFamily::Subtitle],
        "archive_extractor" => vec![ProviderCatalogFamily::ArchiveExtractor],
        _ => ProviderCatalogFamily::all().into_iter().collect(),
    }
}
async fn fetch_plugin_bytes_from_locations_with_redirect_policy(
    locations: &[String],
    label: &str,
    scope_prefix: &str,
    redirect_policy: PluginRedirectPolicy,
    max_bytes: u64,
) -> AppResult<(Vec<u8>, String)> {
    let mut last_error = None;
    for (index, url) in locations.iter().enumerate() {
        match fetch_plugin_bytes_with_redirect_policy(
            url,
            label,
            format!("{scope_prefix}:{index}"),
            redirect_policy,
            max_bytes,
        )
        .await
        {
            Ok(fetched) => return Ok((fetched.bytes, fetched.actual_url)),
            Err(error) => {
                debug!(%url, error = %error, "plugin fetch location failed");
                last_error = Some(error);
            }
        }
    }
    Err(last_error.unwrap_or_else(|| {
        AppError::Repository(format!(
            "failed to download {label}: no candidate URLs were available"
        ))
    }))
}

async fn decode_signature_bundle(bundle: Vec<u8>, actual_url: &str) -> AppResult<Vec<u8>> {
    match artifact_encoding_from_url(actual_url) {
        Some("zst") => {
            decompress_zstd(
                bundle,
                PLUGIN_SIGNATURE_BUNDLE_OUTPUT_LIMIT,
                "plugin signature bundle",
            )
            .await
        }
        Some("br") => {
            decompress_brotli(
                bundle,
                PLUGIN_SIGNATURE_BUNDLE_OUTPUT_LIMIT,
                "plugin signature bundle",
            )
            .await
        }
        _ => bound_uncompressed_bytes(
            bundle,
            PLUGIN_SIGNATURE_BUNDLE_OUTPUT_LIMIT,
            "plugin signature bundle",
        ),
    }
}
async fn decode_catalog_json(raw: Vec<u8>, actual_url: &str, label: &str) -> AppResult<Vec<u8>> {
    match artifact_encoding_from_url(actual_url) {
        Some("zst") => decompress_zstd(raw, PLUGIN_CATALOG_JSON_OUTPUT_LIMIT, label).await,
        Some("br") => decompress_brotli(raw, PLUGIN_CATALOG_JSON_OUTPUT_LIMIT, label).await,
        _ => bound_uncompressed_bytes(raw, PLUGIN_CATALOG_JSON_OUTPUT_LIMIT, label),
    }
}
async fn decode_rule_pack_manifest_bytes(
    compressed_manifest: Vec<u8>,
    actual_url: &str,
    pack_id: &str,
    release: &CatalogV3RulePackRelease,
) -> AppResult<Vec<u8>> {
    let rule_pack_manifest_limit = release
        .rule_pack_bytes
        .unwrap_or(RULE_PACK_MANIFEST_FALLBACK_OUTPUT_LIMIT);
    let manifest_label = format!("rule pack '{pack_id}' manifest");
    match artifact_encoding_from_url(actual_url) {
        Some("br") => {
            decompress_brotli(
                compressed_manifest,
                rule_pack_manifest_limit,
                manifest_label,
            )
            .await
        }
        Some("zst") => {
            decompress_zstd(
                compressed_manifest,
                rule_pack_manifest_limit,
                manifest_label,
            )
            .await
        }
        _ => Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING, format!(
            "rule pack '{pack_id}' selected artifact '{actual_url}' has unsupported encoding"
        ))),
    }
}
async fn fetch_signed_blob_from_locations(
    data_urls: &[String],
    signature_urls: &[String],
    label: &str,
    data_max_bytes: u64,
) -> AppResult<FetchedSignedBlob> {
    fetch_signed_blob_from_locations_with_redirect_policy(
        data_urls,
        signature_urls,
        label,
        PluginRedirectPolicy::Reject,
        data_max_bytes,
    )
    .await
}

/// `data_max_bytes` bounds the blob's transfer; the signature bundle is
/// bounded by the transfer allowance of its own decoded limit.
async fn fetch_signed_blob_from_locations_with_redirect_policy(
    data_urls: &[String],
    signature_urls: &[String],
    label: &str,
    redirect_policy: PluginRedirectPolicy,
    data_max_bytes: u64,
) -> AppResult<FetchedSignedBlob> {
    let scope = format!("verified_blob:{}", blake3_digest(label.as_bytes()));
    let (raw, actual_url) = fetch_plugin_bytes_from_locations_with_redirect_policy(
        data_urls,
        label,
        &format!("{scope}:blob"),
        redirect_policy,
        data_max_bytes,
    )
    .await?;
    let (bundle, bundle_url) = fetch_plugin_bytes_from_locations_with_redirect_policy(
        signature_urls,
        &format!("{label} signature"),
        &format!("{scope}:signature"),
        redirect_policy,
        plugin_transfer_limit(PLUGIN_SIGNATURE_BUNDLE_OUTPUT_LIMIT),
    )
    .await?;
    let signature_bundle = decode_signature_bundle(bundle, &bundle_url).await?;
    Ok(FetchedSignedBlob {
        raw,
        actual_url,
        signature_bundle,
    })
}

fn central_catalog_required_signer() -> RequiredSigner {
    RequiredSigner {
        github_repository: CENTRAL_CATALOG_REPO.to_string(),
        github_workflow: Some(CENTRAL_CATALOG_WORKFLOW.to_string()),
        github_ref: None,
    }
}

fn central_catalog_redirect_policy() -> PluginRedirectPolicy {
    PluginRedirectPolicy::FollowValidated
}

async fn fetch_verified_central_catalog_blob(
    data_urls: &[String],
    signature_urls: &[String],
    label: &str,
    data_max_bytes: u64,
) -> AppResult<(Vec<u8>, String)> {
    let fetched = fetch_signed_blob_from_locations_with_redirect_policy(
        data_urls,
        signature_urls,
        label,
        central_catalog_redirect_policy(),
        data_max_bytes,
    )
    .await?;
    verify_signed_blob(
        fetched.raw.clone(),
        fetched.signature_bundle,
        central_catalog_required_signer(),
    )
    .await?;
    Ok((fetched.raw, fetched.actual_url))
}

async fn fetch_verified_catalog_redirect_candidate(
    url: &str,
    label: &str,
) -> AppResult<(CatalogV3Redirect, String)> {
    let data_urls = vec![url.to_string()];
    let signature_urls = vec![redirect_bundle_url_for(url)];
    // The redirect is never compressed, so its decoded limit bounds the
    // transfer exactly.
    let (raw, actual_url) = fetch_verified_central_catalog_blob(
        &data_urls,
        &signature_urls,
        label,
        PLUGIN_CATALOG_REDIRECT_OUTPUT_LIMIT,
    )
    .await?;
    let redirect_raw = bound_uncompressed_bytes(
        raw,
        PLUGIN_CATALOG_REDIRECT_OUTPUT_LIMIT,
        "plugin catalog redirect",
    )?;
    let redirect = parse_and_validate_catalog_v3_redirect(&redirect_raw)?;
    Ok((redirect, actual_url))
}
fn validate_community_catalog_v3_delegate(
    source: &CatalogV3CommunitySource,
    repo: &GitHubRepo,
    catalog: &CatalogV3,
) -> AppResult<()> {
    if source.support_tier != PluginSupportTier::VerifiedCommunity {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID, format!(
            "community catalog source '{}' approved tier must be verified_community",
            source.id
        )));
    }
    if catalog.plugins.len() != 1 {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN, format!(
            "community catalog source '{}' must publish exactly one plugin",
            source.id
        )));
    }
    if !catalog.rule_packs.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN, format!(
            "community catalog source '{}' must not publish rule packs",
            source.id
        )));
    }
    if !catalog.community_sources.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_SOURCE_NESTING_FORBIDDEN, format!(
            "community catalog source '{}' must not publish nested community sources",
            source.id
        )));
    }
    let plugin = &catalog.plugins[0];
    if plugin.id != source.id {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN, format!(
            "community catalog source '{}' published plugin '{}'",
            source.id, plugin.id
        )));
    }
    if plugin.support_tier != source.support_tier {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER, format!(
            "community catalog source '{}' support tier does not match approved tier",
            source.id
        )));
    }
    if plugin.required_signer.github_repository != repo.slug() {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO, format!(
            "community catalog source '{}' signer repo '{}' does not match approved repo '{}'",
            source.id,
            plugin.required_signer.github_repository,
            repo.slug()
        )));
    }
    let source_repo = GitHubRepo::parse(&plugin.source_repo)?;
    if source_repo != *repo {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO, format!(
            "community catalog source '{}' source repo '{}' does not match approved repo '{}'",
            source.id,
            source_repo.slug(),
            repo.slug()
        )));
    }
    Ok(())
}
impl AppUseCase {
    async fn cached_central_catalog(&self) -> AppResult<Option<CatalogV3>> {
        let Some(source) = self
            .services
            .customization
            .plugin_installations
            .get_plugin_catalog_source(CENTRAL_CATALOG_SOURCE_KEY)
            .await?
        else {
            return Ok(None);
        };
        let Some(json) = source.catalog_json else {
            return Ok(None);
        };
        match parse_and_validate_catalog_v3_memoized(json.as_bytes()) {
            Ok(catalog) => Ok(Some(catalog)),
            Err(error) => {
                warn!(error = %error, "cached central plugin catalog is invalid");
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_pack_manifest_memo_keys_on_the_checked_digest_and_stays_bounded() {
        // The key is the digest verify_digest_set checks: the first usable
        // blake3 entry, skipping other algorithms and malformed entries.
        assert_eq!(
            verified_rule_pack_memo_key(&[
                "sha256:aa".to_string(),
                "not-a-digest".to_string(),
                "blake3:zz".to_string(),
                "blake3:00aa".to_string(),
                "blake3:11bb".to_string(),
            ])
            .as_deref(),
            Some("blake3:00aa")
        );
        assert_eq!(verified_rule_pack_memo_key(&["sha256:aa".to_string()]), None);
        assert_eq!(verified_rule_pack_memo_key(&[]), None);

        assert_eq!(memoized_rule_pack_manifest("blake3:ashgrove"), None);
        remember_rule_pack_manifest("blake3:ashgrove".to_string(), b"{}".to_vec());
        remember_rule_pack_manifest("blake3:ashgrove".to_string(), b"ignored".to_vec());
        assert_eq!(
            memoized_rule_pack_manifest("blake3:ashgrove").as_deref(),
            Some(&b"{}"[..])
        );
        for number in 0..RULE_PACK_MANIFEST_MEMO_CAPACITY {
            remember_rule_pack_manifest(format!("blake3:emberfall-{number}"), Vec::new());
        }
        assert_eq!(
            RULE_PACK_MANIFESTS.lock().unwrap().len(),
            RULE_PACK_MANIFEST_MEMO_CAPACITY
        );
        assert_eq!(memoized_rule_pack_manifest("blake3:ashgrove"), None);
    }

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct EnvGuard {
        original: Option<std::ffi::OsString>,
    }

    impl EnvGuard {
        fn new() -> Self {
            Self {
                original: std::env::var_os(CATALOG_URL_ENV),
            }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.original {
                // SAFETY: this test serializes access to the process environment with ENV_LOCK.
                Some(value) => unsafe { std::env::set_var(CATALOG_URL_ENV, value) },
                // SAFETY: this test serializes access to the process environment with ENV_LOCK.
                None => unsafe { std::env::remove_var(CATALOG_URL_ENV) },
            }
        }
    }

    #[test]
    fn plugin_catalog_url_uses_canonical_default_and_env_override() {
        let _lock = ENV_LOCK.lock().expect("lock catalog url env");
        let _guard = EnvGuard::new();

        // SAFETY: this test serializes access to the process environment with ENV_LOCK.
        unsafe { std::env::remove_var(CATALOG_URL_ENV) };
        assert_eq!(
            plugin_catalog_url(),
            "https://cdn.scryer.media/scryer/catalog/v3/catalog-v3.modern.redirect.json"
        );

        // SAFETY: this test serializes access to the process environment with ENV_LOCK.
        unsafe { std::env::set_var(CATALOG_URL_ENV, "   ") };
        assert_eq!(
            plugin_catalog_url(),
            "https://cdn.scryer.media/scryer/catalog/v3/catalog-v3.modern.redirect.json"
        );

        // SAFETY: this test serializes access to the process environment with ENV_LOCK.
        unsafe {
            std::env::set_var(
                CATALOG_URL_ENV,
                " https://example.test/catalog-v3.redirect.json ",
            )
        };
        assert_eq!(
            plugin_catalog_url(),
            "https://example.test/catalog-v3.redirect.json"
        );
    }

    #[test]
    fn central_catalog_signed_blobs_follow_validated_redirects() {
        assert!(matches!(
            central_catalog_redirect_policy(),
            PluginRedirectPolicy::FollowValidated
        ));
    }
}
impl AppUseCase {
    async fn load_rule_pack_catalog(&self) -> AppResult<CatalogV3> {
        if let Some(catalog) = self.cached_central_catalog().await? {
            return Ok(catalog);
        }

        self.refresh_plugin_catalog_internal().await?;
        self.cached_central_catalog().await?.ok_or_else(|| {
            AppError::Repository("central plugin catalog is unavailable".to_string())
        })
    }
}
impl AppUseCase {
    pub async fn refresh_plugin_catalog(&self, actor: &User) -> AppResult<Vec<RegistryPlugin>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.refresh_plugin_catalog_internal().await?;
        self.list_available_plugins(actor).await
    }
}
impl AppUseCase {
    /// Stores the degraded status for a refresh that could not fetch the
    /// catalog. Restore warnings are carried forward; a refresh never writes
    /// or clears them.
    async fn record_plugin_catalog_refresh_failure(&self, error: &AppError) {
        let stored_status = self
            .load_stored_plugin_catalog_status_payload()
            .await
            .unwrap_or_default();
        let last_error = error.to_string();
        if let Err(persist_error) = self
            .persist_plugin_catalog_status_payload(
                StoredPluginCatalogStatusPayload {
                    github_available: false,
                    blocked_actions: plugin_catalog_blocked_actions(),
                    message: Some(format!("Plugin catalog refresh failed: {last_error}")),
                    restore_warnings: stored_status.restore_warnings,
                    last_error: Some(last_error),
                },
                Utc::now(),
            )
            .await
        {
            warn!(
                error = %persist_error,
                "failed to persist degraded plugin catalog status"
            );
        }
    }

    /// Stores the healthy status for a refresh that fetched the catalog,
    /// carrying the stored restore warnings forward.
    async fn record_plugin_catalog_refresh_success(
        &self,
        checked_at: chrono::DateTime<Utc>,
    ) -> AppResult<()> {
        let stored_status = self.load_stored_plugin_catalog_status_payload().await?;
        self.persist_plugin_catalog_status_payload(
            StoredPluginCatalogStatusPayload {
                github_available: true,
                blocked_actions: Vec::new(),
                message: None,
                restore_warnings: stored_status.restore_warnings,
                last_error: None,
            },
            checked_at,
        )
        .await
    }

    pub async fn refresh_plugin_catalog_internal(&self) -> AppResult<()> {
        let (central, redirect_url, _) = match self.fetch_verified_catalog_v3().await {
            Ok(fetched) => fetched,
            Err(error) => {
                self.record_plugin_catalog_refresh_failure(&error).await;
                return Err(error);
            }
        };
        let community_sources = central.community_sources.clone();
        let approved_community_source_keys = community_sources
            .iter()
            .map(|source| community_catalog_source_key(&source.id))
            .collect::<std::collections::HashSet<_>>();
        let central_json = scryer_codec::json::to_string(&central).map_err(|error| {
            AppError::Repository(format!("failed to serialize plugin catalog cache: {error}"))
        })?;
        let now = Utc::now();
        self.services
            .customization
            .plugin_installations
            .upsert_plugin_catalog_source(&PluginCatalogSource {
                source_key: CENTRAL_CATALOG_SOURCE_KEY.to_string(),
                source_kind: "central".to_string(),
                source_url: redirect_url,
                github_repo: Some(CENTRAL_CATALOG_REPO.to_string()),
                support_tier: PluginSupportTier::Official,
                catalog_json: Some(central_json),
                last_success_at: Some(now),
                last_error: None,
                updated_at: now,
            })
            .await?;
        self.record_plugin_catalog_refresh_success(now).await?;

        let sources = self
            .services
            .customization
            .plugin_installations
            .list_plugin_catalog_sources()
            .await?;

        for stale_source in sources.iter().filter(|source| {
            source.source_key == LEGACY_CENTRAL_CATALOG_SOURCE_KEY
                || source.source_kind == "child"
                || (source.source_kind == "community"
                    && !approved_community_source_keys.contains(&source.source_key))
        }) {
            self.services
                .customization
                .plugin_installations
                .delete_plugin_catalog_source(&stale_source.source_key)
                .await?;
        }

        let mut community_tasks = tokio::task::JoinSet::new();
        for community_source in community_sources {
            let app = self.clone();
            community_tasks.spawn(async move {
                let repo = GitHubRepo::parse(&community_source.github_repository)?;
                let catalog_url = repo.delegated_catalog_v3_url();
                let source_key = community_catalog_source_key(&community_source.id);
                let result = app
                    .fetch_verified_community_catalog_v3(&community_source)
                    .await;
                Ok::<_, AppError>((community_source, repo, catalog_url, source_key, result))
            });
        }
        while let Some(joined) = community_tasks.join_next().await {
            let (community_source, repo, catalog_url, source_key, result) =
                joined.map_err(|error| {
                    AppError::Repository(format!(
                        "community plugin catalog refresh task failed to complete: {error}"
                    ))
                })??;
            match result {
                Ok((catalog, actual_url)) => {
                    let catalog_json = scryer_codec::json::to_string(&catalog).map_err(|error| {
                        AppError::Repository(format!(
                            "failed to serialize community plugin catalog cache: {error}"
                        ))
                    })?;
                    let now = Utc::now();
                    self.services
                        .customization
                        .plugin_installations
                        .upsert_plugin_catalog_source(&PluginCatalogSource {
                            source_key: source_key.clone(),
                            source_kind: "community".to_string(),
                            source_url: actual_url,
                            github_repo: Some(repo.slug()),
                            support_tier: community_source.support_tier,
                            catalog_json: Some(catalog_json),
                            last_success_at: Some(now),
                            last_error: None,
                            updated_at: now,
                        })
                        .await?;
                }
                Err(error) => {
                    warn!(
                        source_key = source_key.as_str(),
                        error = %error,
                        "verified community plugin catalog is unavailable"
                    );
                    let now = Utc::now();
                    self.services
                        .customization
                        .plugin_installations
                        .upsert_plugin_catalog_source(&PluginCatalogSource {
                            source_key,
                            source_kind: "community".to_string(),
                            source_url: catalog_url,
                            github_repo: Some(repo.slug()),
                            support_tier: community_source.support_tier,
                            catalog_json: None,
                            last_success_at: None,
                            last_error: Some(error.to_string()),
                            updated_at: now,
                        })
                        .await?;
                }
            }
        }

        for source in sources
            .into_iter()
            .filter(|source| source.source_kind == "manual")
        {
            let source_url = source.source_url.clone();
            let result = async {
                let repo_slug = source.github_repo.as_deref().ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::plugins::MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO, format!(
                        "manual plugin catalog source '{}' is missing github repo",
                        source.source_key
                    ))
                })?;
                let repo = GitHubRepo::parse(repo_slug)?;
                let catalog_url = if source_url.trim().is_empty() {
                    repo.catalog_v3_url()
                } else {
                    source_url.clone()
                };
                let (_, catalog_json) = self
                    .resolve_manual_plugin_repo_at_url(repo.clone(), &catalog_url)
                    .await?;
                self.upsert_manual_plugin_catalog_source(
                    &repo,
                    &catalog_url,
                    Some(catalog_json),
                    None,
                )
                .await
            }
            .await;

            if let Err(error) = result {
                warn!(
                    source_key = source.source_key.as_str(),
                    error = %error,
                    "verified manual plugin catalog is unavailable"
                );
                if let Some(repo) = source
                    .github_repo
                    .as_deref()
                    .and_then(|repo| GitHubRepo::parse(repo).ok())
                {
                    let catalog_url = if source_url.trim().is_empty() {
                        repo.catalog_v3_url()
                    } else {
                        source_url.clone()
                    };
                    self.upsert_manual_plugin_catalog_source(
                        &repo,
                        &catalog_url,
                        None,
                        Some(error.to_string()),
                    )
                    .await?;
                }
            }
        }

        self.publish_provider_catalog_changed(ProviderCatalogFamily::all().into_iter().collect());
        Ok(())
    }
}
impl AppUseCase {
    async fn fetch_verified_blob_from_locations(
        &self,
        data_urls: &[String],
        signature_urls: &[String],
        signer: &RequiredSigner,
        label: &str,
        data_max_bytes: u64,
    ) -> AppResult<(Vec<u8>, String)> {
        let fetched =
            fetch_signed_blob_from_locations(data_urls, signature_urls, label, data_max_bytes)
                .await?;
        verify_signed_blob(
            fetched.raw.clone(),
            fetched.signature_bundle,
            signer.clone(),
        )
        .await?;
        Ok((fetched.raw, fetched.actual_url))
    }
}
impl AppUseCase {
    async fn fetch_verified_catalog_redirect(&self) -> AppResult<(CatalogV3Redirect, String)> {
        let primary_url = plugin_catalog_url();
        let fallback_url = fallback_plugin_catalog_url().to_string();
        // The legacy ladder is a working catalog for this client too — its
        // last rung is a projection this binary parses and partially runs — so
        // it backstops the modern redirect the same way the GitHub mirror
        // backstops the CDN. This matters exactly once per deployment order:
        // if this binary ships before the first plugin publish that creates
        // the modern redirect, the modern URLs 404 and the legacy ladder keeps
        // the catalog alive instead of blanking it.
        let candidate_urls = vec![
            primary_url,
            fallback_url,
            LEGACY_DEFAULT_CATALOG_URL.to_string(),
            LEGACY_FALLBACK_CATALOG_URL.to_string(),
        ];
        let mut last_error = None;
        for url in candidate_urls {
            match fetch_verified_catalog_redirect_candidate(&url, "plugin catalog redirect").await {
                Ok((redirect, actual_url)) => return Ok((redirect, actual_url)),
                Err(error) => {
                    debug!(redirect_url = %url, error = %error, "plugin catalog redirect candidate failed");
                    last_error = Some(error);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| {
            AppError::Repository("plugin catalog redirect is unavailable".to_string())
        }))
    }
}
impl AppUseCase {
    async fn fetch_verified_catalog_v3(&self) -> AppResult<(CatalogV3, String, u64)> {
        let (redirect, redirect_url) = self.fetch_verified_catalog_redirect().await?;
        if redirect.artifacts.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::plugins::CATALOG_ARTIFACTS_MISSING, "plugin catalog redirect did not contain any artifacts".to_string()));
        }
        // A catalog-v3 redirect is an ordered ladder of projections of one
        // catalog, oldest-tolerating first, newest last. Shipped clients pick a
        // fixed rung by position — pre-0.18.12 took the first, 0.18.12 through
        // 0.19.6 took the last — which is why those two bands could never be
        // served different content once their tolerances diverged: the ladder
        // has exactly two addressable positions.
        //
        // This walks back instead. Newest rung first, falling back to the rung
        // below whenever one cannot be fetched, verified, or parsed. A rung
        // added for a future Scryer is therefore never a trap for this one, and
        // the ladder can grow without bound.
        let mut last_error = None;
        for (index, artifact) in redirect.artifacts.iter().enumerate().rev() {
            let data_urls = primary_and_mirrors(&artifact.url, &artifact.mirror_urls);
            let signature_urls =
                primary_and_mirrors(&artifact.signature_url, &artifact.signature_mirror_urls);
            let candidate = async {
                let (raw, actual_url) = fetch_verified_central_catalog_blob(
                    &data_urls,
                    &signature_urls,
                    "plugin catalog",
                    plugin_transfer_limit(PLUGIN_CATALOG_JSON_OUTPUT_LIMIT),
                )
                .await?;
                let decoded = decode_catalog_json(raw, &actual_url, "plugin catalog").await?;
                parse_and_validate_catalog_v3(&decoded)
            }
            .await;
            match candidate {
                Ok(catalog) => return Ok((catalog, redirect_url, redirect.catalog_version)),
                Err(error) => {
                    warn!(
                        projection_index = index,
                        url = artifact.url.as_str(),
                        error = %error,
                        "plugin catalog projection unusable; falling back to the previous one"
                    );
                    last_error = Some(error);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| {
            AppError::validation_refused(crate::error_reasons::plugins::CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG, "plugin catalog redirect did not yield a usable catalog".to_string())
        }))
    }

    async fn fetch_verified_community_catalog_v3(
        &self,
        source: &CatalogV3CommunitySource,
    ) -> AppResult<(CatalogV3, String)> {
        let repo = GitHubRepo::parse(&source.github_repository)?;
        let catalog_url = repo.delegated_catalog_v3_url();
        let signer = RequiredSigner {
            github_repository: repo.slug(),
            github_workflow: None,
            github_ref: None,
        };
        let data_urls = vec![catalog_url.clone()];
        let signature_urls = vec![signed_catalog_json_bundle_url(&catalog_url)];
        let (raw, actual_url) = self
            .fetch_verified_blob_from_locations(
                &data_urls,
                &signature_urls,
                &signer,
                "community plugin catalog",
                plugin_transfer_limit(PLUGIN_CATALOG_JSON_OUTPUT_LIMIT),
            )
            .await?;
        let decoded = decode_catalog_json(raw, &actual_url, "community plugin catalog").await?;
        let catalog = parse_and_validate_catalog_v3(&decoded)?;
        validate_community_catalog_v3_delegate(source, &repo, &catalog)?;
        Ok((catalog, actual_url))
    }
}
impl AppUseCase {
    async fn resolved_catalog_plugins(&self) -> AppResult<Vec<CatalogPluginResolution>> {
        let sources = self
            .services
            .customization
            .plugin_installations
            .list_plugin_catalog_sources()
            .await?;
        Ok(self
            .resolve_catalog_plugins_from_sources(&sources)
            .await?
            .resolved)
    }

    async fn resolve_catalog_plugins_from_sources(
        &self,
        sources: &[scryer_domain::PluginCatalogSource],
    ) -> AppResult<CatalogPluginSourceResolution> {
        let supported_plugin_features = self.runtime_supported_plugin_required_features();
        let cpu_class = self.runtime_performance().await.cpu_class;
        let central = sources
            .iter()
            .find(|source| source.source_key == CENTRAL_CATALOG_SOURCE_KEY)
            .and_then(|source| source.catalog_json.as_deref())
            .and_then(|json| parse_and_validate_catalog_v3_memoized(json.as_bytes()).ok());

        let mut result = Vec::new();
        if let Some(central) = central.as_ref() {
            for entry in &central.plugins {
                let Some((release, artifact)) = select_catalog_release_and_artifact(
                    entry,
                    &supported_plugin_features,
                    cpu_class,
                ) else {
                    continue;
                };
                let github_repo = GitHubRepo::parse(&entry.source_repo)?;
                result.push(CatalogPluginResolution {
                    catalog_entry: entry.clone(),
                    release,
                    artifact,
                    effective_support_tier: entry.support_tier,
                    source_kind: PluginSourceKind::Downloaded,
                    github_repo,
                });
            }
        }

        let mut seen_plugin_ids = result
            .iter()
            .map(|resolved| resolved.catalog_entry.id.clone())
            .collect::<std::collections::HashSet<_>>();
        for source in sources
            .iter()
            .filter(|source| source.source_kind == "community")
        {
            let Some(catalog_json) = source.catalog_json.as_deref() else {
                continue;
            };
            let Some(repo_slug) = source.github_repo.as_deref() else {
                warn!(
                    source_key = source.source_key.as_str(),
                    "cached community plugin catalog source is missing github repo"
                );
                continue;
            };
            let Some(approved_id) = source.source_key.strip_prefix("community:") else {
                warn!(
                    source_key = source.source_key.as_str(),
                    "cached community plugin catalog source has invalid source key"
                );
                continue;
            };
            let community_repo = match GitHubRepo::parse(repo_slug) {
                Ok(repo) => repo,
                Err(error) => {
                    warn!(
                        source_key = source.source_key.as_str(),
                        error = %error,
                        "cached community plugin catalog source has invalid github repo"
                    );
                    continue;
                }
            };
            let catalog = match parse_and_validate_catalog_v3_memoized(catalog_json.as_bytes()) {
                Ok(catalog) => catalog,
                Err(error) => {
                    warn!(
                        source_key = source.source_key.as_str(),
                        error = %error,
                        "ignoring invalid cached community plugin catalog"
                    );
                    continue;
                }
            };
            let approved_source = CatalogV3CommunitySource {
                id: approved_id.to_string(),
                github_repository: community_repo.slug(),
                support_tier: source.support_tier,
            };
            if let Err(error) =
                validate_community_catalog_v3_delegate(&approved_source, &community_repo, &catalog)
            {
                warn!(
                    source_key = source.source_key.as_str(),
                    error = %error,
                    "ignoring invalid cached community plugin catalog"
                );
                continue;
            }
            let plugin = catalog.plugins[0].clone();
            if !seen_plugin_ids.insert(plugin.id.clone()) {
                warn!(
                    plugin_id = plugin.id.as_str(),
                    source_key = source.source_key.as_str(),
                    "ignoring duplicate community plugin catalog entry"
                );
                continue;
            }
            let Some((release, artifact)) =
                select_catalog_release_and_artifact(&plugin, &supported_plugin_features, cpu_class)
            else {
                continue;
            };
            result.push(CatalogPluginResolution {
                catalog_entry: plugin,
                release,
                artifact,
                source_kind: PluginSourceKind::Community,
                effective_support_tier: source.support_tier,
                github_repo: community_repo,
            });
        }

        for source in sources
            .iter()
            .filter(|source| source.source_kind == "manual")
            .filter_map(|source| {
                source
                    .catalog_json
                    .as_deref()
                    .zip(source.github_repo.as_deref())
            })
        {
            let (catalog_json, repo_slug) = source;
            let manual_repo = GitHubRepo::parse(repo_slug)?;
            let catalog = parse_and_validate_catalog_v3_memoized(catalog_json.as_bytes())?;
            let plugin = single_manual_catalog_plugin(&catalog, &manual_repo)?;
            let Some((release, artifact)) =
                select_catalog_release_and_artifact(&plugin, &supported_plugin_features, cpu_class)
            else {
                continue;
            };
            result.push(CatalogPluginResolution {
                catalog_entry: plugin,
                release,
                artifact,
                source_kind: PluginSourceKind::Manual,
                effective_support_tier: PluginSupportTier::Unverified,
                github_repo: manual_repo,
            });
        }

        Ok(CatalogPluginSourceResolution {
            central,
            resolved: result,
        })
    }
}
impl AppUseCase {
    async fn validate_catalog_install_request(&self, plugin_id: &str) -> AppResult<()> {
        if self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .is_some()
        {
            return Err(// Released startup migration 0002 still reads this sentence; preserve its wording.
            AppError::validation_refused(crate::error_reasons::plugins::ALREADY_INSTALLED, format!(
                "plugin '{plugin_id}' is already installed"
            )));
        }

        let available = self
            .resolved_catalog_plugins()
            .await?
            .into_iter()
            .any(|plugin| plugin.catalog_entry.id == plugin_id);
        if available {
            Ok(())
        } else {
            Err(AppError::not_found_reason(crate::error_reasons::plugins::NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND, format!(
                "plugin '{plugin_id}' is not available from the plugin catalog"
            )))
        }
    }
}
impl AppUseCase {
    async fn validate_catalog_upgrade_request(&self, plugin_id: &str) -> AppResult<()> {
        let installation = self
            .services
            .customization
            .plugin_installations
            .get_plugin_installation(plugin_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::plugins::RESOURCE_NOT_FOUND, format!("plugin '{plugin_id}' not installed")))?;
        self.ensure_catalog_plugin_update_allowed(&installation)
    }
}
impl AppUseCase {
    /// List available community rule packs from the cached central catalog.
    pub async fn list_rule_pack_registry(
        &self,
        actor: &User,
    ) -> AppResult<Vec<RulePackRegistryEntry>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let catalog = self.load_rule_pack_catalog().await?;
        let cpu_class = self.runtime_performance().await.cpu_class;
        Ok(catalog
            .rule_packs
            .into_iter()
            .filter_map(|pack| {
                select_rule_pack_release_and_artifact(&pack, cpu_class).map(
                    |(release, artifact)| {
                        RulePackRegistryEntry::from_release(&pack, &release, &artifact)
                    },
                )
            })
            .collect())
    }
}
impl AppUseCase {
    /// Fetch a community rule pack by its registry ID and validate every
    /// manifest and rule field before it can reach installation code.
    pub async fn fetch_verified_rule_pack(
        &self,
        actor: &User,
        pack_id: &str,
    ) -> AppResult<VerifiedRulePack> {
        self.fetch_verified_rule_pack_selected(actor, pack_id, None)
            .await
    }

    pub async fn fetch_verified_rule_pack_version(
        &self,
        actor: &User,
        pack_id: &str,
        version: &str,
    ) -> AppResult<VerifiedRulePack> {
        self.fetch_verified_rule_pack_selected(actor, pack_id, Some(version))
            .await
    }

    pub async fn rule_pack_update_candidate(
        &self,
        actor: &User,
        pack_id: &str,
        installed_version: &str,
        patch_only: bool,
    ) -> AppResult<Option<RulePackRegistryEntry>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let installed =
            semver::Version::parse(installed_version.trim_start_matches('v')).map_err(|error| {
                AppError::validation_refused(crate::error_reasons::plugins::INSTALLED_PACK_VERSION_INVALID, format!("invalid installed pack version: {error}"))
            })?;
        let catalog = self.load_rule_pack_catalog().await?;
        let Some(pack) = catalog.rule_packs.iter().find(|pack| pack.id == pack_id) else {
            return Ok(None);
        };
        let cpu = self.runtime_performance().await.cpu_class;
        Ok(
            select_rule_pack_candidate(pack, cpu, None, patch_only.then_some(&installed))
                .filter(|(release, _)| {
                    semver::Version::parse(release.version.trim_start_matches('v'))
                        .is_ok_and(|candidate| candidate.cmp_precedence(&installed).is_gt())
                })
                .map(|(release, artifact)| {
                    RulePackRegistryEntry::from_release(pack, &release, &artifact)
                }),
        )
    }

    async fn fetch_verified_rule_pack_selected(
        &self,
        actor: &User,
        pack_id: &str,
        exact_version: Option<&str>,
    ) -> AppResult<VerifiedRulePack> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;

        let catalog = self.load_rule_pack_catalog().await?;
        let cpu_class = self.runtime_performance().await.cpu_class;
        let pack_entry = catalog
            .rule_packs
            .iter()
            .find(|candidate| candidate.id == pack_id)
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::plugins::RULE_PACK_NOT_FOUND, format!("rule pack {pack_id}")))?;
        let (release, artifact) =
            select_rule_pack_candidate(pack_entry, cpu_class, exact_version, None).ok_or_else(
                || {
                    AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_NO_COMPATIBLE_ARTIFACT, format!(
                        "rule pack '{pack_id}' has no compatible artifact"
                    ))
                },
            )?;
        let mut pack = RulePackRegistryEntry::from_release(pack_entry, &release, &artifact);
        let signer = RequiredSigner {
            github_repository: CENTRAL_CATALOG_REPO.to_string(),
            github_workflow: Some(CENTRAL_CATALOG_WORKFLOW.to_string()),
            github_ref: None,
        };
        let memo_key = verified_rule_pack_memo_key(&release.rule_pack_digests);
        let manifest_bytes = match memo_key.as_deref().and_then(memoized_rule_pack_manifest) {
            Some(manifest_bytes) => manifest_bytes,
            None => {
                let (compressed_manifest, actual_url) = self
                    .fetch_verified_blob_from_locations(
                        &primary_and_mirrors(&artifact.url, &artifact.mirror_urls),
                        &primary_and_mirrors(
                            &artifact.signature_url,
                            &artifact.signature_mirror_urls,
                        ),
                        &signer,
                        "rule pack artifact",
                        plugin_transfer_limit(
                            release
                                .rule_pack_bytes
                                .unwrap_or(RULE_PACK_MANIFEST_FALLBACK_OUTPUT_LIMIT),
                        ),
                    )
                    .await?;
                verify_digest_set(
                    "compressed rule pack artifact",
                    &artifact.digests,
                    &compressed_manifest,
                )?;
                decode_rule_pack_manifest_bytes(compressed_manifest, &actual_url, pack_id, &release)
                    .await?
            }
        };
        verify_digest_set(
            "rule pack manifest",
            &release.rule_pack_digests,
            &manifest_bytes,
        )?;
        let manifest: RulePackManifest = scryer_codec::json::from_slice(&manifest_bytes)
            .map_err(|e| AppError::Repository(format!("invalid rule pack JSON: {e}")))?;

        validate_rule_pack_manifest(&manifest, &pack)?;
        if let Some(memo_key) = memo_key {
            remember_rule_pack_manifest(memo_key, manifest_bytes);
        }
        // The verified signed manifest is authoritative. The catalog flag is
        // only a discovery mirror for clients that have not downloaded it.
        pack.customizable = manifest.customizable;
        let templates = manifest
            .rules
            .into_iter()
            .map(|r| RulePackTemplate {
                id: r.id,
                title: r.title,
                description: r.description,
                category: r.category,
                rego_source: r.rego_source,
                applied_facets: r.applied_facets,
                evaluation_phase: r.evaluation_phase,
                default_enabled: r.default_enabled,
                exclusive_group: r.exclusive_group,
            })
            .collect();
        Ok(VerifiedRulePack {
            revision: format!("{}:{}", release.version, pack.digest),
            registry: pack,
            templates,
        })
    }

    /// Fetch templates for callers that do not need installation provenance.
    pub async fn fetch_rule_pack_templates(
        &self,
        actor: &User,
        pack_id: &str,
    ) -> AppResult<Vec<RulePackTemplate>> {
        Ok(self
            .fetch_verified_rule_pack(actor, pack_id)
            .await?
            .templates)
    }
}

/// Rule-pack manifests that verified and validated, kept by the blake3 digest
/// the signed catalog names for them, so a repeat read of the same release
/// skips the download. Only successes are kept.
const RULE_PACK_MANIFEST_MEMO_CAPACITY: usize = 16;

type RulePackManifestMemo = std::sync::Mutex<std::collections::VecDeque<(String, Vec<u8>)>>;

static RULE_PACK_MANIFESTS: std::sync::LazyLock<RulePackManifestMemo> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::VecDeque::new()));

/// The digest [`verify_digest_set`] checks a manifest against: the first
/// usable blake3 entry.
fn verified_rule_pack_memo_key(expected_digests: &[String]) -> Option<String> {
    expected_digests.iter().find_map(|digest| {
        let (algorithm, digest_hex) = parse_digest_string(digest).ok()?;
        (algorithm == "blake3").then(|| format!("blake3:{digest_hex}"))
    })
}

fn memoized_rule_pack_manifest(key: &str) -> Option<Vec<u8>> {
    let memo = RULE_PACK_MANIFESTS.lock().ok()?;
    memo.iter()
        .find(|(held, _)| held == key)
        .map(|(_, bytes)| bytes.clone())
}

fn remember_rule_pack_manifest(key: String, bytes: Vec<u8>) {
    let Ok(mut memo) = RULE_PACK_MANIFESTS.lock() else {
        return;
    };
    if memo.iter().any(|(held, _)| *held == key) {
        return;
    }
    if memo.len() >= RULE_PACK_MANIFEST_MEMO_CAPACITY {
        memo.pop_front();
    }
    memo.push_back((key, bytes));
}

fn validate_rule_pack_manifest(
    manifest: &RulePackManifest,
    registry: &RulePackRegistryEntry,
) -> AppResult<()> {
    if manifest.schema_version != 1 {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION, format!(
            "rule pack '{}' uses unsupported schema version {}",
            registry.id, manifest.schema_version
        )));
    }
    if manifest.id != registry.id || manifest.version != registry.version {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION, format!(
            "rule pack '{}' does not match the catalog id/version",
            registry.id
        )));
    }
    for (field, value) in [
        ("name", manifest.name.as_str()),
        ("description", manifest.description.as_str()),
        ("author", manifest.author.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_EMPTY, format!(
                "rule pack '{}' has an empty {field}",
                registry.id
            )));
        }
    }
    if manifest.rules.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_CONTAINS_NO_RULES, format!(
            "rule pack '{}' contains no rules",
            registry.id
        )));
    }
    let mut ids = std::collections::HashSet::new();
    for rule in &manifest.rules {
        if rule.id.trim().is_empty()
            || rule.title.trim().is_empty()
            || rule.description.trim().is_empty()
            || rule.category.trim().is_empty()
            || rule.rego_source.trim().is_empty()
        {
            return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING, format!(
                "rule pack '{}' contains a rule with required fields missing",
                registry.id
            )));
        }
        if !ids.insert(rule.id.as_str()) {
            return Err(AppError::validation_refused(crate::error_reasons::plugins::RULE_PACK_CONTAINS_DUPLICATE_RULE_ID, format!(
                "rule pack '{}' contains duplicate rule id '{}'",
                registry.id, rule.id
            )));
        }
    }
    Ok(())
}
