const SMG_VERSION_COMPATIBILITY_NOTICE_KEY: &str = "smg.version_compatibility_notice";
const SMG_SCRYER_UPDATE_NOTICE_KEY: &str = "smg.scryer_update_notice";
const AUTO_BACKUP_KEY_MIN_LENGTH: usize = 8;
const BYTES_PER_MIB: u64 = 1024 * 1024;

fn configured_image_cache_max_bytes(image_cache_max_size_mb: i32) -> u64 {
    u64::try_from(image_cache_max_size_mb)
        .unwrap_or_default()
        .saturating_mul(BYTES_PER_MIB)
}

fn effective_image_cache_limit(image_cache_max_size_mb: i32) -> (u64, f64, bool) {
    let env_override = std::env::var(IMAGE_CACHE_MAX_BYTES_ENV)
        .ok()
        .and_then(|value| value.parse::<u64>().ok());
    let effective_bytes =
        env_override.unwrap_or_else(|| configured_image_cache_max_bytes(image_cache_max_size_mb));
    (
        effective_bytes,
        effective_bytes as f64 / BYTES_PER_MIB as f64,
        env_override.is_some(),
    )
}

fn normalize_auto_backup_daily_time_local(value: &str) -> AppResult<String> {
    let (hour, minute) = crate::scripts::schedule::parse_local_time_of_day(value)
        .map_err(crate::scripts::schedule::ScheduleError::into_app_error)?;
    Ok(format!("{hour:02}:{minute:02}"))
}

fn auto_backup_key_non_whitespace_len(value: &str) -> usize {
    value
        .trim()
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .count()
}

fn validate_auto_backup_key_update(
    enabled: bool,
    existing_auto_backup_key_present: bool,
    set_auto_backup_key: Option<&str>,
    clear_auto_backup_key: bool,
) -> AppResult<()> {
    let replacement_key = set_auto_backup_key
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let replacement_key_present = replacement_key.is_some();
    if let Some(replacement_key) = replacement_key
        && auto_backup_key_non_whitespace_len(replacement_key) < AUTO_BACKUP_KEY_MIN_LENGTH
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::settings::AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE,
            format!(
                "automatic backup key must be at least {AUTO_BACKUP_KEY_MIN_LENGTH} non-whitespace characters"
            ),
        ));
    }
    if clear_auto_backup_key && replacement_key_present {
        return Err(AppError::validation_refused(crate::error_reasons::settings::AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST, "automatic backup key cannot be replaced and cleared in the same request".to_string()));
    }
    if enabled && clear_auto_backup_key {
        return Err(AppError::validation_refused(crate::error_reasons::settings::AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED, "automatic backup key cannot be cleared while automatic backups are enabled"
                .to_string()));
    }
    if enabled && !existing_auto_backup_key_present && !replacement_key_present {
        return Err(AppError::validation_refused(
            crate::error_reasons::settings::AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY,
            "automatic backups require a backup key".to_string(),
        ));
    }

    Ok(())
}
fn split_pem_certificate_blocks(bundle_pem: &str) -> AppResult<Vec<String>> {
    let trimmed = bundle_pem.trim();
    if trimmed.is_empty() {
        return Ok(vec![]);
    }

    let blocks = PEM_CERT_BLOCK_RE
        .find_iter(trimmed)
        .map(|matched| {
            let block = matched.as_str().trim();
            if block.ends_with('\n') {
                block.to_string()
            } else {
                format!("{block}\n")
            }
        })
        .collect::<Vec<_>>();

    if blocks.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::settings::TRUSTED_CERTIFICATE_BUNDLE_INVALID,
            "trusted certificate bundle must contain PEM-encoded X.509 certificates".to_string(),
        ));
    }

    let remaining = PEM_CERT_BLOCK_RE.replace_all(trimmed, "");
    if !remaining.trim().is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::settings::TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS, "trusted certificate bundle may only contain X.509 certificate PEM blocks".to_string()));
    }

    Ok(blocks)
}
fn parse_pem_certificate_der(block_pem: &str) -> AppResult<Vec<u8>> {
    let mut certificates = CertificateDer::pem_slice_iter(block_pem.as_bytes());
    let certificate = certificates
        .next()
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::settings::CERTIFICATE_BUNDLE_EMPTY,
                "trusted certificate bundle did not contain a readable X.509 certificate"
                    .to_string(),
            )
        })?
        .map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::settings::FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK,
                format!("failed to parse trusted certificate PEM block: {error}"),
            )
        })?;

    if certificates
        .next()
        .transpose()
        .map_err(|error| {
            AppError::validation_refused(crate::error_reasons::settings::FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE, format!(
                "failed to parse trailing PEM content for trusted certificate: {error}"
            ))
        })?
        .is_some()
    {
        return Err(AppError::validation_refused(crate::error_reasons::settings::EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID, "each trusted certificate entry must contain exactly one X.509 certificate".to_string()));
    }

    Ok(certificate.as_ref().to_vec())
}
fn normalize_plugin_http_ca_bundle_pem(bundle_pem: &str) -> AppResult<String> {
    let blocks = split_pem_certificate_blocks(bundle_pem)?;
    if blocks.is_empty() {
        return Ok(String::new());
    }

    let mut normalized = Vec::with_capacity(blocks.len());
    for block in blocks {
        let _ = parse_pem_certificate_der(&block)?;
        normalized.push(block);
    }
    Ok(normalized.join("\n"))
}
// Certificate fingerprint a human compares with what a browser or openssl prints, which is SHA-256 by convention.
#[allow(clippy::disallowed_methods)]
fn summarize_plugin_http_trusted_certificates(
    bundle_pem: &str,
) -> AppResult<Vec<GeneralSettingsTrustedCertificate>> {
    let blocks = split_pem_certificate_blocks(bundle_pem)?;
    let mut certificates = Vec::with_capacity(blocks.len());
    for block in blocks {
        let der = parse_pem_certificate_der(&block)?;
        // Compatibility only: this fingerprint exists to be compared by a
        // human against what a browser, `openssl x509 -fingerprint`, or a CA
        // portal prints, and every one of those emits SHA-256. A BLAKE3 digest
        // here would be correct and useless. First-party hashing uses
        // `crate::helpers::blake3_identity_hex`.
        let digest = aws_lc_digest::digest(&aws_lc_digest::SHA256, &der);
        certificates.push(GeneralSettingsTrustedCertificate {
            fingerprint_sha256: crate::helpers::to_hex(digest.as_ref()),
            pem: block,
        });
    }
    Ok(certificates)
}
#[derive(Debug, Clone, PartialEq)]
pub struct GeneralSettings {
    pub api_explorer_enabled: bool,
    pub experimental_features_enabled: bool,
    /// Facets turned off for the whole instance, in facet order.
    pub disabled_facets: Vec<MediaFacet>,
    /// Subsystems hidden in the web app for the whole instance, in
    /// [`Subsystem::ALL`] order.
    pub hidden_subsystems: Vec<Subsystem>,
    pub personalized_discovery_enabled: bool,
    pub discovery_country: DiscoveryCountry,
    pub srrdb_filename_recovery_enabled: bool,
    pub thediscdb_lookup_enabled: bool,
    /// Whether adult content is allowed on this instance. Each user still
    /// opts in for themselves.
    pub adult_content_allowed: bool,
    /// Whether Scryer announces itself on the local network, which it does
    /// only while transcoding is on.
    pub local_network_announce_enabled: bool,
    pub keep_history_forever: bool,
    pub history_retention_days: i32,
    pub image_cache_max_size_mb: i32,
    pub effective_image_cache_max_size_bytes: u64,
    pub effective_image_cache_max_size_mb: f64,
    pub image_cache_max_size_env_override_active: bool,
    pub plugin_http_ca_bundle_pem: String,
    pub plugin_http_trusted_certificates: Vec<GeneralSettingsTrustedCertificate>,
    /// Instance-wide metadata language (ISO 639-3) that discovery and
    /// hydration fetch in. Changed only through metadata rehydration.
    pub metadata_language: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneralSettingsTrustedCertificate {
    pub fingerprint_sha256: String,
    pub pem: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoBackupSettings {
    pub enabled: bool,
    pub daily_time_local: String,
    pub auto_backup_key_present: bool,
    pub auto_backup_disabled_missing_key_notice: bool,
    pub next_run_at: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSettings {
    pub custom_backup_path: Option<String>,
    pub default_backup_path: String,
    pub effective_backup_path: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateGeneralSettings {
    pub api_explorer_enabled: Option<bool>,
    pub experimental_features_enabled: Option<bool>,
    /// Replaces the disabled facets; `None` keeps the saved list.
    pub disabled_facets: Option<Vec<MediaFacet>>,
    /// Replaces the hidden subsystems; `None` keeps the saved list.
    pub hidden_subsystems: Option<Vec<Subsystem>>,
    pub personalized_discovery_enabled: Option<bool>,
    /// Country discovery is read for; `None` keeps the saved one.
    pub discovery_country: Option<DiscoveryCountry>,
    pub srrdb_filename_recovery_enabled: Option<bool>,
    pub thediscdb_lookup_enabled: Option<bool>,
    pub adult_content_allowed: Option<bool>,
    pub local_network_announce_enabled: Option<bool>,
    pub keep_history_forever: Option<bool>,
    pub history_retention_days: Option<i32>,
    pub image_cache_max_size_mb: Option<i32>,
    pub plugin_http_ca_bundle_pem: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAutoBackupSettings {
    pub enabled: bool,
    pub daily_time_local: String,
    pub set_auto_backup_key: Option<String>,
    pub clear_auto_backup_key: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateBackupSettings {
    pub custom_backup_path: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginAutoUpdateSettings {
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePluginAutoUpdateSettings {
    pub enabled: bool,
}

fn normalize_backup_path_setting(value: Option<String>) -> AppResult<Option<PathBuf>> {
    let Some(value) = normalize_optional_string(value) else {
        return Ok(None);
    };
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(AppError::validation_refused(
            crate::error_reasons::settings::BACKUP_PATH_INVALID,
            "backup path must be an absolute server path".to_string(),
        ));
    }
    Ok(Some(path))
}

fn backup_path_to_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

async fn validate_backup_storage_dir(path: &Path) -> AppResult<()> {
    use crate::disk::{Access, Disk, Parents, Remove, Replace};
    let disk = Disk::process();
    // Creating the directory and its parents succeeds only when the path
    // ends up a directory, so no separate check follows.
    disk.create_dir(path, Parents::Create)
        .await
        .map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::settings::FAILED_CREATE_BACKUP_DIRECTORY,
                format!("failed to create backup directory: {error}"),
            )
        })?;

    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    let probe_path = path.join(format!(".scry-bw-{}-{timestamp}.tmp", std::process::id()));
    disk.write(
        &probe_path,
        b"scryer backup path probe".to_vec(),
        Replace::Allowed,
        Access::Default,
    )
    .await
    .map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::settings::BACKUP_PATH_NOT_WRITABLE,
            format!("backup path is not writable: {error}"),
        )
    })?;
    disk.remove(&probe_path, Remove::File)
        .await
        .map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::settings::FAILED_REMOVE_BACKUP_PATH_PROBE,
                format!("failed to remove backup path probe: {error}"),
            )
        })?;
    Ok(())
}

/// Instance-wide feature switches that any signed-in user may read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceFeatures {
    pub api_explorer_enabled: bool,
    pub experimental_features_enabled: bool,
    pub personalized_discovery_enabled: bool,
    pub disabled_facets: Vec<MediaFacet>,
    pub hidden_subsystems: Vec<Subsystem>,
    /// An administrator allows adult content, so a user may opt in to it.
    pub adult_content_allowed: bool,
    /// The host turned transcoding off with `SCRYER_DISABLE_TRANSCODING`.
    pub transcoding_disabled_by_environment: bool,
}

/// A part of Scryer an administrator can hide in the web app for the whole
/// instance because nobody there uses it. The API, the background work and
/// everything saved stay exactly as they are, so a hidden subsystem that is
/// set up keeps running. One thing on the server follows the choice: while
/// transcoding is hidden, no new worker can pair with Scryer and Scryer does
/// not announce itself on the local network
/// ([`AppUseCase::transcoding_turned_on`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subsystem {
    /// External subtitle search, download and sync.
    Subtitles,
    /// Poster overlays and their collections and media-server sync.
    PosterOverlays,
    /// Transcoding and its workers.
    Transcoding,
    /// Scripts that run after an import.
    PostProcessing,
    /// List subscriptions.
    Lists,
    /// Outbound proxies.
    Proxies,
}

impl Subsystem {
    pub const ALL: [Self; 6] = [
        Self::Subtitles,
        Self::PosterOverlays,
        Self::Transcoding,
        Self::PostProcessing,
        Self::Lists,
        Self::Proxies,
    ];

    /// Hidden on a new install until an administrator shows them, in
    /// [`Subsystem::ALL`] order. Installs in use before this default existed
    /// keep everything shown through a startup migration that stores an
    /// empty list for them.
    pub const HIDDEN_BY_DEFAULT: [Self; 3] =
        [Self::Transcoding, Self::PostProcessing, Self::Proxies];

    /// The stored code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Subtitles => "subtitles",
            Self::PosterOverlays => "poster_overlays",
            Self::Transcoding => "transcoding",
            Self::PostProcessing => "post_processing",
            Self::Lists => "lists",
            Self::Proxies => "proxies",
        }
    }

    /// The subsystem a stored code names, if any.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|subsystem| subsystem.as_str() == value)
    }
}

/// Subsystems in [`Subsystem::ALL`] order without duplicates.
fn normalize_hidden_subsystems(subsystems: &[Subsystem]) -> Vec<Subsystem> {
    Subsystem::ALL
        .into_iter()
        .filter(|subsystem| subsystems.contains(subsystem))
        .collect()
}

/// The stored hidden subsystems; unknown codes are dropped.
fn hidden_subsystems_from_stored(stored: &[String]) -> Vec<Subsystem> {
    normalize_hidden_subsystems(
        &stored
            .iter()
            .filter_map(|value| Subsystem::parse(value))
            .collect::<Vec<_>>(),
    )
}

/// Facets in facet order without duplicates.
fn normalize_disabled_facets(facets: &[MediaFacet]) -> Vec<MediaFacet> {
    crate::facet_definitions()
        .iter()
        .map(|definition| &definition.facet)
        .filter(|facet| facets.contains(facet))
        .cloned()
        .collect()
}

/// The stored disabled facets. Unknown names are dropped, and a list that
/// would turn off every facet reads as none, so a bad row never stops the
/// whole instance.
/// Whether a facet whose libraries can keep episode masters (series or
/// anime) goes from turned off to on.
fn episode_facet_turned_on(before: &[MediaFacet], after: &[MediaFacet]) -> bool {
    before
        .iter()
        .any(|facet| crate::facet_definition(facet).has_episodes && !after.contains(facet))
}

fn disabled_facets_from_stored(stored: &[String]) -> Vec<MediaFacet> {
    let facets = normalize_disabled_facets(
        &stored
            .iter()
            .filter_map(|value| MediaFacet::parse(value))
            .collect::<Vec<_>>(),
    );
    if facets.len() >= crate::facet_definitions().len() {
        Vec::new()
    } else {
        facets
    }
}

impl AppUseCase {
    /// Instance-wide opt in for surfaces that are still being finished.
    /// This is the single place the default lives.
    pub async fn experimental_features_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(EXPERIMENTAL_FEATURES_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Facets an administrator turned off for the whole instance. A turned
    /// off facet is hidden for every user and its background work does not
    /// run; its titles and files stay as they are. This is the single place
    /// the default (every facet on) lives.
    ///
    /// A background pass that acts on titles (the wanted walk, RSS, title
    /// hydration, subtitle search, pending releases, and any new per-facet
    /// job) reads this once per pass and leaves the facet out. It is never
    /// read once per title.
    pub async fn disabled_facets(&self) -> AppResult<Vec<MediaFacet>> {
        let stored = self
            .read_setting_json_value::<Vec<String>>(DISABLED_FACETS_KEY, None)
            .await?
            .unwrap_or_default();
        Ok(disabled_facets_from_stored(&stored))
    }

    /// Subsystems an administrator hid in the web app for the whole
    /// instance. The web app reads this to decide what to offer; the only
    /// server work that does is behind [`Self::transcoding_turned_on`].
    /// Until a list is saved this is the default,
    /// [`Subsystem::HIDDEN_BY_DEFAULT`]; a saved empty list hides nothing.
    pub async fn hidden_subsystems(&self) -> AppResult<Vec<Subsystem>> {
        let stored = self
            .read_setting_json_value::<Vec<String>>(HIDDEN_SUBSYSTEMS_KEY, None)
            .await?;
        Ok(stored.map_or_else(
            || Subsystem::HIDDEN_BY_DEFAULT.to_vec(),
            |stored| hidden_subsystems_from_stored(&stored),
        ))
    }

    /// Whether `facet` is turned off for the whole instance.
    pub async fn facet_disabled(&self, facet: &MediaFacet) -> AppResult<bool> {
        Ok(self.disabled_facets().await?.contains(facet))
    }

    /// Refuses work that belongs to a facet turned off for the instance.
    pub async fn ensure_facet_enabled(&self, facet: &MediaFacet, what: &str) -> AppResult<()> {
        if self.facet_disabled(facet).await? {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::FACET_DISABLED,
                format!(
                    "{what} is off because the {} facet is turned off",
                    facet.as_str()
                ),
            ));
        }
        Ok(())
    }

    /// Whether administrators may use the API explorer. Defaults to disabled.
    pub async fn api_explorer_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(API_EXPLORER_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Instance-wide switch for sending the library context to the metadata
    /// gateway and serving personalized discovery rows. This is the single
    /// place the default lives.
    pub async fn personalized_discovery_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(DISCOVERY_PERSONALIZED_ENABLED_KEY, None)
            .await?
            .unwrap_or(true))
    }

    /// Instance-wide opt in for asking srrdb.com to recover obfuscated
    /// filenames during automatic SABnzbd/NZBGet imports. This is the single
    /// place the default lives.
    pub async fn srrdb_filename_recovery_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(SRRDB_FILENAME_RECOVERY_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Instance-wide opt in for asking TheDiscDB which title of a Blu-ray is
    /// the film. This is the single place the default lives.
    pub async fn thediscdb_lookup_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(THEDISCDB_LOOKUP_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Whether Scryer may announce itself on the local network, so that a
    /// worker's desktop app can offer its address. It does so only while
    /// transcoding is on. This is the single place the default lives.
    pub async fn local_network_announce_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY, None)
            .await?
            .unwrap_or(true))
    }

    /// Read effective feature visibility for an authenticated actor. Public
    /// switches are shared; administrator-only surfaces also require permission.
    pub async fn instance_features(&self, actor: &User) -> AppResult<InstanceFeatures> {
        Ok(InstanceFeatures {
            api_explorer_enabled: actor
                .authorization
                .has_app_permission(scryer_domain::AppPermission::ManageSystemSettings)
                && self.api_explorer_enabled().await?,
            experimental_features_enabled: self.experimental_features_enabled().await?,
            personalized_discovery_enabled: self.personalized_discovery_enabled().await?,
            disabled_facets: self.disabled_facets().await?,
            hidden_subsystems: self.hidden_subsystems().await?,
            adult_content_allowed: self.adult_content_allowed().await?,
            transcoding_disabled_by_environment: self.transcoding_disabled_by_environment(),
        })
    }
}

impl AppUseCase {
    async fn load_general_settings(&self) -> AppResult<GeneralSettings> {
        let api_explorer_enabled = self.api_explorer_enabled().await?;
        let experimental_features_enabled = self.experimental_features_enabled().await?;
        let disabled_facets = self.disabled_facets().await?;
        let hidden_subsystems = self.hidden_subsystems().await?;
        let personalized_discovery_enabled = self.personalized_discovery_enabled().await?;
        let discovery_country = self.discovery_country().await?;
        let srrdb_filename_recovery_enabled = self.srrdb_filename_recovery_enabled().await?;
        let thediscdb_lookup_enabled = self.thediscdb_lookup_enabled().await?;
        let adult_content_allowed = self.adult_content_allowed().await?;
        let local_network_announce_enabled = self.local_network_announce_enabled().await?;
        let keep_history_forever = self
            .read_setting_bool_value(HISTORY_KEEP_FOREVER_KEY, None)
            .await?
            .unwrap_or(false);
        let history_retention_days = self
            .read_setting_i64_value(HISTORY_RETENTION_DAYS_KEY, None)
            .await?
            .map(|value| value.max(1) as i32)
            .unwrap_or(180);
        let image_cache_max_size_mb = self
            .read_setting_i64_value(IMAGE_CACHE_MAX_SIZE_MB_KEY, None)
            .await?
            .map(|value| value.clamp(1, i64::from(i32::MAX)) as i32)
            .unwrap_or(DEFAULT_IMAGE_CACHE_MAX_SIZE_MB);
        let (
            effective_image_cache_max_size_bytes,
            effective_image_cache_max_size_mb,
            image_cache_max_size_env_override_active,
        ) = effective_image_cache_limit(image_cache_max_size_mb);
        let stored_bundle = self
            .read_setting_string_value(PLUGIN_HTTP_CA_BUNDLE_PEM_KEY, None)
            .await?
            .unwrap_or_default();
        let (plugin_http_ca_bundle_pem, plugin_http_trusted_certificates) =
            match normalize_plugin_http_ca_bundle_pem(&stored_bundle).and_then(|bundle| {
                let certificates = summarize_plugin_http_trusted_certificates(&bundle)?;
                Ok((bundle, certificates))
            }) {
                Ok(result) => result,
                Err(error) => {
                    if !stored_bundle.trim().is_empty() {
                        warn!(
                            error = %error,
                            "stored plugin HTTP trusted certificate bundle could not be normalized"
                        );
                    }
                    (stored_bundle, Vec::new())
                }
            };

        Ok(GeneralSettings {
            api_explorer_enabled,
            experimental_features_enabled,
            disabled_facets,
            hidden_subsystems,
            personalized_discovery_enabled,
            discovery_country,
            srrdb_filename_recovery_enabled,
            thediscdb_lookup_enabled,
            adult_content_allowed,
            local_network_announce_enabled,
            keep_history_forever,
            history_retention_days,
            image_cache_max_size_mb,
            effective_image_cache_max_size_bytes,
            effective_image_cache_max_size_mb,
            image_cache_max_size_env_override_active,
            plugin_http_ca_bundle_pem,
            plugin_http_trusted_certificates,
            metadata_language: self.metadata_language().await,
        })
    }
}
impl AppUseCase {
    pub fn default_backup_dir(&self) -> PathBuf {
        self.services.config.backup_dir.clone()
    }

    pub async fn effective_backup_dir(&self) -> AppResult<PathBuf> {
        Ok(normalize_backup_path_setting(
            self.read_setting_string_value(BACKUP_PATH_KEY, None)
                .await?,
        )?
        .unwrap_or_else(|| self.default_backup_dir()))
    }

    async fn load_backup_settings(&self) -> AppResult<BackupSettings> {
        let custom_backup_path = normalize_backup_path_setting(
            self.read_setting_string_value(BACKUP_PATH_KEY, None)
                .await?,
        )?
        .map(|path| backup_path_to_string(&path));
        let default_backup_path = backup_path_to_string(&self.default_backup_dir());
        let effective_backup_path = custom_backup_path
            .clone()
            .unwrap_or_else(|| default_backup_path.clone());

        Ok(BackupSettings {
            custom_backup_path,
            default_backup_path,
            effective_backup_path,
        })
    }

    async fn auto_backup_key_present(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_string_value(AUTO_BACKUP_KEY_KEY, None)
            .await?
            .is_some_and(|value| !value.trim().is_empty()))
    }

    pub(crate) async fn load_auto_backup_settings(&self) -> AppResult<AutoBackupSettings> {
        let enabled = self
            .read_setting_bool_value(AUTO_BACKUP_ENABLED_KEY, None)
            .await?
            .unwrap_or(false);
        let daily_time_local = normalize_auto_backup_daily_time_local(
            &self
                .read_setting_string_value(AUTO_BACKUP_DAILY_TIME_LOCAL_KEY, None)
                .await?
                .unwrap_or_else(|| DEFAULT_AUTO_BACKUP_DAILY_TIME_LOCAL.to_string()),
        )?;
        let auto_backup_key_present = self.auto_backup_key_present().await?;
        let auto_backup_disabled_missing_key_notice = self
            .read_setting_bool_value(AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY, None)
            .await?
            .unwrap_or(false);
        let next_run_at = if enabled {
            Some(
                crate::security::backup::compute_next_auto_backup_run_at(
                    &daily_time_local,
                    chrono::Utc::now(),
                )?
                .to_rfc3339(),
            )
        } else {
            None
        };

        Ok(AutoBackupSettings {
            enabled,
            daily_time_local,
            auto_backup_key_present,
            auto_backup_disabled_missing_key_notice,
            next_run_at,
        })
    }
}
impl AppUseCase {
    pub(crate) async fn general_settings(&self) -> AppResult<GeneralSettings> {
        self.load_general_settings().await
    }

    pub async fn sync_image_cache_runtime_limit(&self) -> AppResult<()> {
        let settings = self.load_general_settings().await?;
        self.services
            .library
            .image_proxy_cache_control
            .set_configured_max_bytes(configured_image_cache_max_bytes(
                settings.image_cache_max_size_mb,
            ))
            .await
    }
}
impl AppUseCase {
    pub async fn get_general_settings(&self, actor: &User) -> AppResult<GeneralSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.load_general_settings().await
    }
}
impl AppUseCase {
    pub async fn get_auto_backup_settings(&self, actor: &User) -> AppResult<AutoBackupSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.load_auto_backup_settings().await
    }

    pub async fn get_backup_settings(&self, actor: &User) -> AppResult<BackupSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.load_backup_settings().await
    }
}
impl AppUseCase {
    pub async fn update_general_settings(
        &self,
        actor: &User,
        input: UpdateGeneralSettings,
    ) -> AppResult<GeneralSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let current = self.load_general_settings().await?;
        let api_explorer_enabled = input
            .api_explorer_enabled
            .unwrap_or(current.api_explorer_enabled);
        let experimental_features_enabled = input
            .experimental_features_enabled
            .unwrap_or(current.experimental_features_enabled);
        let disabled_facets_update = input
            .disabled_facets
            .as_deref()
            .map(normalize_disabled_facets);
        if disabled_facets_update
            .as_ref()
            .is_some_and(|facets| facets.len() >= crate::facet_definitions().len())
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::ALL_FACETS_DISABLED,
                "at least one facet must stay turned on".to_string(),
            ));
        }
        let disabled_facets = disabled_facets_update
            .clone()
            .unwrap_or_else(|| current.disabled_facets.clone());
        let hidden_subsystems_update = input
            .hidden_subsystems
            .as_deref()
            .map(normalize_hidden_subsystems);
        let hidden_subsystems = hidden_subsystems_update
            .clone()
            .unwrap_or_else(|| current.hidden_subsystems.clone());
        let personalized_discovery_enabled = input
            .personalized_discovery_enabled
            .unwrap_or(current.personalized_discovery_enabled);
        let discovery_country = input.discovery_country.unwrap_or(current.discovery_country);
        let srrdb_filename_recovery_enabled = input
            .srrdb_filename_recovery_enabled
            .unwrap_or(current.srrdb_filename_recovery_enabled);
        let thediscdb_lookup_enabled = input
            .thediscdb_lookup_enabled
            .unwrap_or(current.thediscdb_lookup_enabled);
        let adult_content_allowed = input
            .adult_content_allowed
            .unwrap_or(current.adult_content_allowed);
        let local_network_announce_enabled = input
            .local_network_announce_enabled
            .unwrap_or(current.local_network_announce_enabled);
        let keep_history_forever = input
            .keep_history_forever
            .unwrap_or(current.keep_history_forever);
        let requested_history_retention_days = input
            .history_retention_days
            .unwrap_or(current.history_retention_days);
        let history_retention_days = if keep_history_forever && requested_history_retention_days < 1
        {
            current.history_retention_days
        } else {
            requested_history_retention_days
        };
        let image_cache_max_size_mb = input
            .image_cache_max_size_mb
            .unwrap_or(current.image_cache_max_size_mb);

        if history_retention_days < 1 {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::HISTORY_RETENTION_DAYS_OUT_OF_RANGE,
                "history retention days must be at least 1".to_string(),
            ));
        }
        if image_cache_max_size_mb < 1 {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE,
                "image cache maximum size must be at least 1 MiB".to_string(),
            ));
        }
        let plugin_http_ca_bundle_pem_update = input
            .plugin_http_ca_bundle_pem
            .as_deref()
            .map(normalize_plugin_http_ca_bundle_pem)
            .transpose()?;
        let plugin_http_ca_bundle_pem = plugin_http_ca_bundle_pem_update
            .clone()
            .unwrap_or(current.plugin_http_ca_bundle_pem);
        let plugin_http_trusted_certificates =
            summarize_plugin_http_trusted_certificates(&plugin_http_ca_bundle_pem)?;

        let mut changed_keys = Vec::new();
        if input.api_explorer_enabled.is_some() {
            self.upsert_system_setting_json(
                API_EXPLORER_ENABLED_KEY,
                &api_explorer_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(API_EXPLORER_ENABLED_KEY.to_string());
        }
        if input.experimental_features_enabled.is_some() {
            self.upsert_system_setting_json(
                EXPERIMENTAL_FEATURES_ENABLED_KEY,
                &experimental_features_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(EXPERIMENTAL_FEATURES_ENABLED_KEY.to_string());
        }
        if let Some(facets) = disabled_facets_update
            .as_ref()
            .filter(|facets| **facets != current.disabled_facets)
        {
            let stored = facets
                .iter()
                .map(|facet| facet.as_str().to_string())
                .collect::<Vec<_>>();
            self.upsert_system_setting_json(DISABLED_FACETS_KEY, &stored, Some(actor.id.clone()))
                .await?;
            changed_keys.push(DISABLED_FACETS_KEY.to_string());
            // A facet turned back on has work waiting; the walk and title
            // hydration pick it up on their next pass.
            self.runtime.catalog.title_hydration_wake.notify_one();
            if episode_facet_turned_on(&current.disabled_facets, facets) {
                // Its episodes were left out of every master request while
                // it was off.
                if let Some(overlays) = self.poster_overlays() {
                    overlays.request_episode_masters(crate::overlays::EpisodeMasterScope::All);
                }
            }
            if facets
                .iter()
                .any(|facet| !current.disabled_facets.contains(facet))
            {
                // A facet turned off has its queued transcodes cancelled at
                // the dispatcher's next pass.
                self.transcode_queue().ring();
                // Its titles get their originals back on media servers and
                // lose any countdown Scryer drew, in a library-wide pass.
                if let Some(overlays) = self.poster_overlays() {
                    overlays.request_pass();
                }
            }
        }
        if let Some(subsystems) = hidden_subsystems_update
            .as_ref()
            .filter(|subsystems| **subsystems != current.hidden_subsystems)
        {
            let stored = subsystems
                .iter()
                .map(|subsystem| subsystem.as_str().to_string())
                .collect::<Vec<_>>();
            self.upsert_system_setting_json(HIDDEN_SUBSYSTEMS_KEY, &stored, Some(actor.id.clone()))
                .await?;
            changed_keys.push(HIDDEN_SUBSYSTEMS_KEY.to_string());
        }
        if input.personalized_discovery_enabled.is_some() {
            self.upsert_system_setting_json(
                DISCOVERY_PERSONALIZED_ENABLED_KEY,
                &personalized_discovery_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(DISCOVERY_PERSONALIZED_ENABLED_KEY.to_string());
        }
        if discovery_country != current.discovery_country {
            self.upsert_system_setting_json(
                DISCOVERY_REGION_KEY,
                &discovery_country.as_str(),
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(DISCOVERY_REGION_KEY.to_string());
            self.refresh_discovery_for_country(discovery_country);
        }
        if input.srrdb_filename_recovery_enabled.is_some() {
            self.upsert_system_setting_json(
                SRRDB_FILENAME_RECOVERY_ENABLED_KEY,
                &srrdb_filename_recovery_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(SRRDB_FILENAME_RECOVERY_ENABLED_KEY.to_string());
        }
        if input.thediscdb_lookup_enabled.is_some() {
            self.upsert_system_setting_json(
                THEDISCDB_LOOKUP_ENABLED_KEY,
                &thediscdb_lookup_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(THEDISCDB_LOOKUP_ENABLED_KEY.to_string());
        }
        if input.adult_content_allowed.is_some() {
            self.upsert_system_setting_json(
                ADULT_CONTENT_ALLOWED_KEY,
                &adult_content_allowed,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(ADULT_CONTENT_ALLOWED_KEY.to_string());
        }
        if input.local_network_announce_enabled.is_some() {
            self.upsert_system_setting_json(
                LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY,
                &local_network_announce_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY.to_string());
        }
        if input.keep_history_forever.is_some() {
            self.upsert_system_setting_json(
                HISTORY_KEEP_FOREVER_KEY,
                &keep_history_forever,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(HISTORY_KEEP_FOREVER_KEY.to_string());
        }
        if input.history_retention_days.is_some() {
            self.upsert_system_setting_json(
                HISTORY_RETENTION_DAYS_KEY,
                &history_retention_days,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(HISTORY_RETENTION_DAYS_KEY.to_string());
        }
        if input.image_cache_max_size_mb.is_some() {
            self.upsert_system_setting_json(
                IMAGE_CACHE_MAX_SIZE_MB_KEY,
                &image_cache_max_size_mb,
                Some(actor.id.clone()),
            )
            .await?;
            self.services
                .library
                .image_proxy_cache_control
                .set_configured_max_bytes(configured_image_cache_max_bytes(image_cache_max_size_mb))
                .await?;
            changed_keys.push(IMAGE_CACHE_MAX_SIZE_MB_KEY.to_string());
        }
        if let Some(plugin_http_ca_bundle_pem) = plugin_http_ca_bundle_pem_update {
            self.upsert_system_setting_json(
                PLUGIN_HTTP_CA_BUNDLE_PEM_KEY,
                &plugin_http_ca_bundle_pem,
                Some(actor.id.clone()),
            )
            .await?;
            if let Some(runtime) = self.services.config.plugin_http_trust_runtime.available() {
                runtime.set_plugin_http_ca_bundle_pem(plugin_http_ca_bundle_pem)?;
            }
            changed_keys.push(PLUGIN_HTTP_CA_BUNDLE_PEM_KEY.to_string());
        }

        if !changed_keys.is_empty() {
            self.emit_settings_saved(actor, "general_settings", None, changed_keys)
                .await;
        }

        let (
            effective_image_cache_max_size_bytes,
            effective_image_cache_max_size_mb,
            image_cache_max_size_env_override_active,
        ) = effective_image_cache_limit(image_cache_max_size_mb);
        Ok(GeneralSettings {
            api_explorer_enabled,
            experimental_features_enabled,
            disabled_facets,
            hidden_subsystems,
            personalized_discovery_enabled,
            discovery_country,
            srrdb_filename_recovery_enabled,
            thediscdb_lookup_enabled,
            adult_content_allowed,
            local_network_announce_enabled,
            keep_history_forever,
            history_retention_days,
            image_cache_max_size_mb,
            effective_image_cache_max_size_bytes,
            effective_image_cache_max_size_mb,
            image_cache_max_size_env_override_active,
            plugin_http_ca_bundle_pem,
            plugin_http_trusted_certificates,
            metadata_language: self.metadata_language().await,
        })
    }
}
impl AppUseCase {
    pub async fn update_auto_backup_settings(
        &self,
        actor: &User,
        input: UpdateAutoBackupSettings,
    ) -> AppResult<AutoBackupSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let current_auto_backup_key_present = self.auto_backup_key_present().await?;
        validate_auto_backup_key_update(
            input.enabled,
            current_auto_backup_key_present,
            input.set_auto_backup_key.as_deref(),
            input.clear_auto_backup_key,
        )?;
        let daily_time_local = normalize_auto_backup_daily_time_local(&input.daily_time_local)?;

        self.upsert_system_setting_json(
            AUTO_BACKUP_ENABLED_KEY,
            &input.enabled,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            AUTO_BACKUP_DAILY_TIME_LOCAL_KEY,
            &daily_time_local,
            Some(actor.id.clone()),
        )
        .await?;

        let mut changed_keys = vec![
            AUTO_BACKUP_ENABLED_KEY.to_string(),
            AUTO_BACKUP_DAILY_TIME_LOCAL_KEY.to_string(),
        ];

        if input.clear_auto_backup_key {
            self.delete_system_setting(AUTO_BACKUP_KEY_KEY).await?;
            changed_keys.push(AUTO_BACKUP_KEY_KEY.to_string());
        } else if let Some(set_auto_backup_key) = input.set_auto_backup_key
            && !set_auto_backup_key.trim().is_empty()
        {
            self.upsert_system_setting_json(
                AUTO_BACKUP_KEY_KEY,
                &set_auto_backup_key,
                Some(actor.id.clone()),
            )
            .await?;
            changed_keys.push(AUTO_BACKUP_KEY_KEY.to_string());
        }

        self.emit_settings_saved(actor, "auto_backup_settings", None, changed_keys)
            .await;

        self.load_auto_backup_settings().await
    }

    pub async fn update_backup_settings(
        &self,
        actor: &User,
        input: UpdateBackupSettings,
    ) -> AppResult<BackupSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let custom_path = normalize_backup_path_setting(input.custom_backup_path)?;
        if let Some(path) = &custom_path {
            validate_backup_storage_dir(path).await?;
            self.upsert_system_setting_json(
                BACKUP_PATH_KEY,
                &backup_path_to_string(path),
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_system_setting(BACKUP_PATH_KEY).await?;
        }

        self.emit_settings_saved(
            actor,
            "backup_settings",
            None,
            vec![BACKUP_PATH_KEY.to_string()],
        )
        .await;
        self.load_backup_settings().await
    }

    pub async fn acknowledge_auto_backup_disabled_missing_key_notice(
        &self,
        actor: &User,
    ) -> AppResult<AutoBackupSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.upsert_system_setting_json(
            AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY,
            &false,
            Some(actor.id.clone()),
        )
        .await?;
        self.emit_settings_saved(
            actor,
            "auto_backup_settings",
            None,
            vec![AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY.to_string()],
        )
        .await;
        self.load_auto_backup_settings().await
    }
}
impl AppUseCase {
    pub(crate) async fn load_plugin_auto_update_settings(
        &self,
    ) -> AppResult<PluginAutoUpdateSettings> {
        let enabled = self
            .read_setting_bool_value(PLUGIN_AUTO_UPDATE_ENABLED_KEY, None)
            .await?
            .unwrap_or(false);

        Ok(PluginAutoUpdateSettings { enabled })
    }

    pub async fn get_plugin_auto_update_settings(
        &self,
        actor: &User,
    ) -> AppResult<PluginAutoUpdateSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.load_plugin_auto_update_settings().await
    }

    pub async fn update_plugin_auto_update_settings(
        &self,
        actor: &User,
        input: UpdatePluginAutoUpdateSettings,
    ) -> AppResult<PluginAutoUpdateSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        self.upsert_system_setting_json(
            PLUGIN_AUTO_UPDATE_ENABLED_KEY,
            &input.enabled,
            Some(actor.id.clone()),
        )
        .await?;

        self.emit_settings_saved(
            actor,
            "plugin_auto_update_settings",
            None,
            vec![PLUGIN_AUTO_UPDATE_ENABLED_KEY.to_string()],
        )
        .await;

        self.load_plugin_auto_update_settings().await
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PLUGIN_HTTP_CA_CERT_PEM: &str = concat!(
        "-----BEGIN CERTIFICATE-----\n",
        "MIIDITCCAgmgAwIBAgIUY40m7DS0vG3xUR0EXxPLYFVq/WkwDQYJKoZIhvcNAQEL\n",
        "BQAwGDEWMBQGA1UEAwwNZTJlLWppbWFrdS1jYTAeFw0yNjA1MjExNzE4NTNaFw0z\n",
        "NjA1MTgxNzE4NTNaMBgxFjAUBgNVBAMMDWUyZS1qaW1ha3UtY2EwggEiMA0GCSqG\n",
        "SIb3DQEBAQUAA4IBDwAwggEKAoIBAQCygxcuiabmKSdpOdnE2Vg9x8AxDtsv3apm\n",
        "qaAeDTaG2uPeSjQsxKJfYDkRmOS9eqEV+yYQeiRwAdq3vadUd/eVlfvvrCtCswkx\n",
        "vHhDvKpgc8KW239IdygK8JFHJz1FTfZRfgWgiKGnlqef6R1w8BjewD6/byv+VJxR\n",
        "cQaVmrBfc7ZzXL41C/WCpdZLMyzRn1EeoEvTYqn1+Yqhhx8WlIQlT2Ha3gOIvAAX\n",
        "Xh1CyfosZbFGfuVk4njM01K00N8GaMk0CWwMvgKADPKNh29S1Pv4PnL5k03Qb4gS\n",
        "bAMRWJi+xMYmtAdINPnJscPKj++vOMdJxGQunpgkXKoHELZWLOANAgMBAAGjYzBh\n",
        "MB8GA1UdIwQYMBaAFMJFcy1sAajZvY0Amv6QuPe4iqPUMA8GA1UdEwEB/wQFMAMB\n",
        "Af8wDgYDVR0PAQH/BAQDAgEGMB0GA1UdDgQWBBTCRXMtbAGo2b2NAJr+kLj3uIqj\n",
        "1DANBgkqhkiG9w0BAQsFAAOCAQEAIZkWiXfdJSLtHUlqUfT5R9ko8acIt1uQt2kI\n",
        "3SiDqyFrHWTT+cyfFyqBIEASPLX9fgPHkz42K4P1Kc9W4JR8o/QWRK7A0hvbCzuB\n",
        "Z/5+agQ15hA1priLKk/oqoILFhT3LHR3/6mzk6vJ3EmIyDITUZ6tQiQS0zyXCxpR\n",
        "8aCN5dsNaBwN42hxBrm/7TjiNCdX54zjLg6cPbtrsHnAI7NBi3O/WNEYISiUcC5O\n",
        "FnEYx13QF8BQo/cY55EZDrEnF4+R6Q3DPQJHhd6tIoEYvxp8wVnUjQb3nWib1wvW\n",
        "dlYNMnHca3kyT/MHY4oX5MmPsHY8ANxBBz0XSKw5ysN4cNpK/Q==\n",
        "-----END CERTIFICATE-----\n",
    );

    #[test]
    fn hidden_subsystems_from_stored_drops_unknown_codes_and_keeps_order() {
        assert_eq!(
            hidden_subsystems_from_stored(&[
                "proxies".into(),
                "bogus".into(),
                "subtitles".into(),
                "proxies".into(),
            ]),
            vec![Subsystem::Subtitles, Subsystem::Proxies]
        );
        for subsystem in Subsystem::ALL {
            assert_eq!(Subsystem::parse(subsystem.as_str()), Some(subsystem));
        }
    }

    #[test]
    fn the_hidden_subsystems_seed_is_the_default_in_stored_codes() {
        let codes = Subsystem::HIDDEN_BY_DEFAULT.map(Subsystem::as_str);
        assert_eq!(
            crate::HIDDEN_SUBSYSTEMS_DEFAULT_JSON,
            serde_json::to_string(&codes).expect("encode codes")
        );
        assert_eq!(
            normalize_hidden_subsystems(&Subsystem::HIDDEN_BY_DEFAULT),
            Subsystem::HIDDEN_BY_DEFAULT
        );
    }

    #[test]
    fn disabled_facets_from_stored_drops_unknown_values_and_never_disables_all() {
        assert_eq!(
            disabled_facets_from_stored(&["anime".into(), "bogus".into(), "anime".into()]),
            vec![MediaFacet::Anime]
        );
        assert_eq!(
            disabled_facets_from_stored(&["anime".into(), "movie".into()]),
            vec![MediaFacet::Movie, MediaFacet::Anime]
        );
        assert!(
            disabled_facets_from_stored(&["movie".into(), "series".into(), "anime".into()])
                .is_empty()
        );
    }

    #[test]
    fn only_a_series_or_anime_facet_turning_on_asks_for_masters() {
        use MediaFacet::{Anime, Movie, Series};
        assert!(episode_facet_turned_on(&[Anime], &[]));
        assert!(episode_facet_turned_on(&[Series, Movie], &[Movie]));
        // Turning one off, or a movie facet on, asks for nothing.
        assert!(!episode_facet_turned_on(&[], &[Anime]));
        assert!(!episode_facet_turned_on(&[Movie], &[]));
        assert!(!episode_facet_turned_on(&[Anime], &[Anime]));
    }

    #[test]
    fn normalize_auto_backup_daily_time_local_trims_and_zero_pads_values() {
        let normalized = normalize_auto_backup_daily_time_local(" 3:5 ").expect("normalized time");

        assert_eq!(normalized, "03:05");
    }

    #[test]
    fn normalize_auto_backup_daily_time_local_rejects_invalid_values() {
        assert!(normalize_auto_backup_daily_time_local("24:00").is_err());
        assert!(normalize_auto_backup_daily_time_local("10:60").is_err());
        assert!(normalize_auto_backup_daily_time_local("nope").is_err());
    }

    #[test]
    fn normalize_backup_path_setting_resets_empty_and_rejects_relative_paths() {
        assert_eq!(
            normalize_backup_path_setting(Some("   ".to_string())).expect("empty resets"),
            None
        );
        assert!(normalize_backup_path_setting(Some("relative/backups".to_string())).is_err());
    }

    #[test]
    fn normalize_backup_path_setting_accepts_absolute_paths() {
        let path = normalize_backup_path_setting(Some("/tmp/scryer-backups".to_string()))
            .expect("absolute path")
            .expect("custom path");

        assert_eq!(path, PathBuf::from("/tmp/scryer-backups"));
    }

    #[test]
    fn validate_auto_backup_key_update_rejects_replace_and_clear_together() {
        let error = validate_auto_backup_key_update(false, true, Some("secret12"), true)
            .expect_err("set and clear should be rejected");

        assert!(
            error
                .to_string()
                .contains("automatic backup key cannot be replaced and cleared"),
        );
    }

    #[test]
    fn validate_auto_backup_key_update_rejects_enabled_without_effective_key() {
        let error = validate_auto_backup_key_update(true, false, None, false)
            .expect_err("enabled without key should be rejected");

        assert!(
            error
                .to_string()
                .contains("automatic backups require a backup key"),
        );
    }

    #[test]
    fn validate_auto_backup_key_update_rejects_short_replacement_key() {
        let error = validate_auto_backup_key_update(true, false, Some("  1234567  "), false)
            .expect_err("short replacement key should be rejected");

        assert!(
            error
                .to_string()
                .contains("at least 8 non-whitespace characters"),
        );
    }

    #[test]
    fn validate_auto_backup_key_update_rejects_clearing_key_while_enabled() {
        let error = validate_auto_backup_key_update(true, true, None, true)
            .expect_err("enabled clear should be rejected");

        assert!(
            error
                .to_string()
                .contains("cannot be cleared while automatic backups are enabled"),
        );
    }

    #[test]
    fn validate_auto_backup_key_update_accepts_enabled_with_replacement_key() {
        validate_auto_backup_key_update(true, false, Some("  secret12  "), false)
            .expect("replacement key should allow enabling");
    }

    #[test]
    fn validate_auto_backup_key_update_accepts_existing_key_without_replacement() {
        validate_auto_backup_key_update(true, true, None, false)
            .expect("existing saved key should allow enabling");
    }

    #[test]
    fn parse_pem_certificate_der_accepts_one_certificate() {
        let certificate = parse_pem_certificate_der(TEST_PLUGIN_HTTP_CA_CERT_PEM)
            .expect("valid certificate PEM should parse");

        assert!(!certificate.is_empty());
    }

    #[test]
    fn parse_pem_certificate_der_rejects_malformed_base64() {
        let error = parse_pem_certificate_der(
            "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n",
        )
        .expect_err("malformed certificate PEM should be rejected");

        assert!(
            error
                .to_string()
                .contains("failed to parse trusted certificate PEM block"),
        );
    }

    #[test]
    fn parse_pem_certificate_der_rejects_multiple_certificates() {
        let error = parse_pem_certificate_der(&format!(
            "{TEST_PLUGIN_HTTP_CA_CERT_PEM}\n{TEST_PLUGIN_HTTP_CA_CERT_PEM}"
        ))
        .expect_err("multiple certificate PEM blocks should be rejected");

        assert!(
            error
                .to_string()
                .contains("must contain exactly one X.509 certificate"),
        );
    }

    #[test]
    fn normalize_plugin_http_ca_bundle_pem_rejects_trailing_non_certificate_text() {
        let error = normalize_plugin_http_ca_bundle_pem(&format!(
            "{TEST_PLUGIN_HTTP_CA_CERT_PEM}\nnot-a-certificate"
        ))
        .expect_err("trailing text should be rejected");

        assert!(
            error
                .to_string()
                .contains("may only contain X.509 certificate PEM blocks"),
        );
    }

    #[test]
    fn summarize_plugin_http_trusted_certificates_preserves_normalized_blocks() {
        let normalized = normalize_plugin_http_ca_bundle_pem(&format!(
            "{TEST_PLUGIN_HTTP_CA_CERT_PEM}\n\n{TEST_PLUGIN_HTTP_CA_CERT_PEM}"
        ))
        .expect("normalized certificate bundle");
        let certificates = summarize_plugin_http_trusted_certificates(&normalized)
            .expect("summarized certificate bundle");

        assert_eq!(certificates.len(), 2);
        assert_eq!(
            certificates[0].fingerprint_sha256,
            certificates[1].fingerprint_sha256
        );
        assert!(!certificates[0].fingerprint_sha256.is_empty());
        assert_eq!(certificates[0].pem, TEST_PLUGIN_HTTP_CA_CERT_PEM);
        assert_eq!(certificates[1].pem, TEST_PLUGIN_HTTP_CA_CERT_PEM);
    }
}
