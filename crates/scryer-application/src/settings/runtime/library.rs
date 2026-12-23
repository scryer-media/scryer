/// Monitoring choices a library of this facet may save as its default. The
/// first entry is the built-in default used when nothing valid is saved.
pub(crate) fn default_monitor_type_choices(facet: &MediaFacet) -> &'static [&'static str] {
    if *facet == MediaFacet::Movie {
        &["MONITORED", "UNMONITORED"]
    } else {
        &[
            "FUTURE_EPISODES",
            "MISSING_AND_FUTURE_EPISODES",
            "ALL_EPISODES",
            "FIRST_SEASON",
            "PILOT",
            "ALL_SEASON_PILOTS",
            "NONE",
        ]
    }
}

fn validate_default_monitor_type(facet: &MediaFacet, value: &str) -> AppResult<()> {
    if !default_monitor_type_choices(facet).contains(&value) {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::DEFAULT_MONITOR_TYPE_INVALID,
            "Choose a monitoring default supported by this library",
        ));
    }
    Ok(())
}

/// The saved choice when it is valid for the facet, else the facet's built-in default.
/// A library's default tag labels as stored: trimmed, lowercased, without
/// blanks or repeats, in the order given.
fn normalized_default_title_tags(labels: Vec<String>) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::with_capacity(labels.len());
    for label in labels {
        let label = label.trim().to_lowercase();
        if !label.is_empty() && !normalized.contains(&label) {
            normalized.push(label);
        }
    }
    normalized
}

fn effective_default_monitor_type(facet: &MediaFacet, saved: Option<&str>) -> String {
    let choices = default_monitor_type_choices(facet);
    saved
        .filter(|value| choices.contains(value))
        .unwrap_or(choices[0])
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryPathsSettings {
    pub movie_path: String,
    pub series_path: String,
    pub anime_path: String,
}
fn library_path_key(facet: &MediaFacet) -> &'static str {
    match facet {
        MediaFacet::Movie => MOVIES_PATH_KEY,
        MediaFacet::Series => SERIES_PATH_KEY,
        MediaFacet::Anime => ANIME_PATH_KEY,
    }
}
fn root_folders_key(facet: &MediaFacet) -> &'static str {
    match facet {
        MediaFacet::Movie => MOVIES_ROOT_FOLDERS_KEY,
        MediaFacet::Series => SERIES_ROOT_FOLDERS_KEY,
        MediaFacet::Anime => ANIME_ROOT_FOLDERS_KEY,
    }
}
fn default_library_path(facet: &MediaFacet) -> &'static str {
    match facet {
        MediaFacet::Movie => DEFAULT_MOVIE_LIBRARY_PATH,
        MediaFacet::Series => DEFAULT_SERIES_LIBRARY_PATH,
        MediaFacet::Anime => DEFAULT_ANIME_LIBRARY_PATH,
    }
}
fn default_library_name(facet: &MediaFacet) -> &'static str {
    match facet {
        MediaFacet::Movie => "Movies",
        MediaFacet::Series => "Series",
        MediaFacet::Anime => "Anime",
    }
}
fn normalize_root_folders(entries: Vec<RootFolderEntry>) -> AppResult<Vec<RootFolderEntry>> {
    let mut normalized = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut default_index = None;

    for entry in entries {
        let path = entry.path.trim().to_string();
        if path.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::settings::ROOT_FOLDER_PATH_REQUIRED, "root folder path is required".to_string()));
        }
        if !seen_paths.insert(path.clone()) {
            continue;
        }
        if entry.is_default && default_index.is_none() {
            default_index = Some(normalized.len());
        }
        normalized.push(RootFolderEntry {
            path,
            is_default: false,
        });
    }

    if normalized.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::settings::ROOT_REQUIRED, "at least one root folder is required".to_string()));
    }

    let default_index = default_index.unwrap_or(0);
    for (index, entry) in normalized.iter_mut().enumerate() {
        entry.is_default = index == default_index;
    }

    Ok(normalized)
}
pub(crate) fn root_folder_entries_from_library_roots(
    roots: &[scryer_domain::LibraryRoot],
) -> Vec<RootFolderEntry> {
    let mut entries = roots
        .iter()
        .filter_map(|root| {
            let path = root.path.trim();
            if path.is_empty() {
                None
            } else {
                Some(RootFolderEntry {
                    path: path.to_string(),
                    is_default: root.is_default,
                })
            }
        })
        .collect::<Vec<_>>();

    if !entries.iter().any(|entry| entry.is_default)
        && let Some(first) = entries.first_mut()
    {
        first.is_default = true;
    }

    entries
}
fn root_folder_entries_to_library_root_drafts(
    entries: &[RootFolderEntry],
) -> AppResult<Vec<LibraryRootDraft>> {
    crate::library::workflow::normalize_library_root_drafts(
        entries
            .iter()
            .map(|entry| LibraryRootDraft {
                id: None,
                path: entry.path.clone(),
                is_default: entry.is_default,
            })
            .collect(),
    )
}
fn default_root_folder_entry(facet: &MediaFacet) -> RootFolderEntry {
    RootFolderEntry {
        path: default_library_path(facet).to_string(),
        is_default: true,
    }
}
/// Which roots a default library starts with when none is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DefaultLibraryRoots {
    /// The container image's own mount points.
    ContainerPaths,
    /// None: only the operator knows where their media is on this machine.
    OperatorChooses,
}

impl DefaultLibraryRoots {
    fn for_this_install() -> Self {
        if crate::application_upgrade::runs_from_container_image() {
            Self::ContainerPaths
        } else {
            Self::OperatorChooses
        }
    }

    fn drafts(self, facet: &MediaFacet) -> AppResult<Vec<LibraryRootDraft>> {
        match self {
            Self::ContainerPaths => {
                root_folder_entries_to_library_root_drafts(&[default_root_folder_entry(facet)])
            }
            Self::OperatorChooses => Ok(Vec::new()),
        }
    }
}

/// The default root's path, empty while no root is chosen.
fn default_path_from_root_folders(root_folders: &[RootFolderEntry]) -> String {
    root_folders
        .iter()
        .find(|entry| entry.is_default)
        .or_else(|| root_folders.first())
        .map(|entry| entry.path.clone())
        .unwrap_or_default()
}
fn is_bootstrap_default_root_set(facet: &MediaFacet, root_folders: &[RootFolderEntry]) -> bool {
    root_folders.len() == 1
        && normalize_root_path_for_compare(&root_folders[0].path)
            == normalize_root_path_for_compare(default_library_path(facet))
}

pub fn is_bootstrap_default_library_root_set(library: &scryer_domain::Library) -> bool {
    is_bootstrap_default_root_set(
        &library.facet,
        &root_folder_entries_from_library_roots(&library.roots),
    )
}

#[cfg(test)]
mod bootstrap_default_root_tests {
    use super::*;

    #[test]
    fn exact_default_path_is_bootstrap() {
        assert!(is_bootstrap_default_root_set(
            &MediaFacet::Movie,
            &[RootFolderEntry {
                path: DEFAULT_MOVIE_LIBRARY_PATH.to_string(),
                is_default: true,
            }],
        ));
    }

    #[cfg(not(windows))]
    #[test]
    fn unix_bootstrap_path_comparison_preserves_case() {
        assert!(!is_bootstrap_default_root_set(
            &MediaFacet::Movie,
            &[RootFolderEntry {
                path: "/data/Movies".to_string(),
                is_default: true,
            }],
        ));
    }
}
pub(crate) fn effective_scan_roots_from_root_folders(
    root_folders: &[RootFolderEntry],
) -> Vec<String> {
    let mut roots = Vec::with_capacity(root_folders.len());
    let mut seen = HashSet::new();

    for entry in root_folders {
        let Some(root) = normalize_effective_scan_root(&entry.path) else {
            continue;
        };
        if seen.insert(root.clone()) {
            roots.push(root);
        }
    }

    roots
}
impl AppUseCase {
    pub(crate) async fn mirror_default_library_roots_to_legacy_settings(
        &self,
        facet: &MediaFacet,
        root_folders: &[RootFolderEntry],
        source: &str,
        actor_id: Option<String>,
    ) -> AppResult<Vec<String>> {
        let normalized = normalize_root_folders(root_folders.to_vec())?;
        let default_path = default_path_from_root_folders(&normalized);

        self.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_MEDIA,
                root_folders_key(facet),
                None,
                encode_setting_json(&normalized)?,
                source,
                actor_id.clone(),
            )
            .await?;
        self.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_MEDIA,
                library_path_key(facet),
                None,
                encode_setting_json(&default_path)?,
                source,
                actor_id,
            )
            .await?;

        Ok(vec![
            root_folders_key(facet).to_string(),
            library_path_key(facet).to_string(),
        ])
    }
}
impl AppUseCase {
    async fn ensure_default_facet_library(
        &self,
        facet: &MediaFacet,
        defaults: DefaultLibraryRoots,
    ) -> AppResult<()> {
        let bootstrap_roots = defaults.drafts(facet)?;
        let library = match self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
        {
            Some(library) => library,
            None => {
                self.validate_library_root_conflicts(None, &bootstrap_roots)
                    .await?;
                let now = chrono::Utc::now();
                let library = scryer_domain::Library {
                    id: scryer_domain::default_library_id_for_facet(facet),
                    facet: facet.clone(),
                    name: default_library_name(facet).to_string(),
                    slug: scryer_domain::default_library_slug_for_facet(facet).to_string(),
                    is_default: true,
                    roots: Vec::new(),
                    created_at: now,
                    updated_at: now,
                };
                let created = self
                    .services
                    .catalog
                    .libraries
                    .create(library, bootstrap_roots.clone())
                    .await?;
                info!(
                    facet = facet.as_str(),
                    library_id = created.id.as_str(),
                    "recreated missing default library during settings repair"
                );
                created
            }
        };

        if !library.roots.is_empty() || bootstrap_roots.is_empty() {
            return Ok(());
        }

        self.validate_library_root_conflicts(Some(&library.id), &bootstrap_roots)
            .await?;
        self.services
            .catalog
            .libraries
            .update(
                &library.id,
                library.name.clone(),
                library.slug.clone(),
                bootstrap_roots,
            )
            .await?;
        info!(
            facet = facet.as_str(),
            library_id = library.id.as_str(),
            "restored bootstrap root for default library during settings repair"
        );
        Ok(())
    }
}
impl AppUseCase {
    /// Startup reconciliation's bridge from the path-keyed legacy facet root
    /// settings to the default library. It skips the recycle-bin conflict
    /// check so a stored configuration never stops the server from starting.
    async fn update_default_library_roots_from_entries(
        &self,
        facet: &MediaFacet,
        root_folders: &[RootFolderEntry],
        source: &str,
        actor_id: Option<String>,
    ) -> AppResult<Vec<String>> {
        let Some(library) = self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
        else {
            return Err(AppError::not_found_reason(crate::error_reasons::settings::DEFAULT_LIBRARY_NOT_FOUND, format!(
                "default {} library",
                facet.as_str()
            )));
        };

        let mut roots = root_folder_entries_to_library_root_drafts(root_folders)?;
        // The legacy facet root setting stores paths only. Carry each stored
        // root's id onto the entry at its path, since the store identifies a
        // stored root by id alone.
        let stored_ids_by_path = library
            .roots
            .iter()
            .map(|root| {
                (
                    scryer_domain::normalize_library_root_path(&root.path),
                    root.id.clone(),
                )
            })
            .collect::<std::collections::HashMap<_, _>>();
        for root in &mut roots {
            root.id = stored_ids_by_path
                .get(&scryer_domain::normalize_library_root_path(&root.path))
                .cloned();
        }
        self.validate_library_root_conflicts(Some(&library.id), &roots)
            .await?;

        let library = self
            .services
            .catalog
            .libraries
            .update(&library.id, library.name, library.slug, roots)
            .await?;
        let canonical_roots = root_folder_entries_from_library_roots(&library.roots);
        self.mirror_default_library_roots_to_legacy_settings(
            facet,
            &canonical_roots,
            source,
            actor_id,
        )
        .await
    }
}
impl AppUseCase {
    async fn read_legacy_root_folders_for_facet(
        &self,
        facet: &MediaFacet,
    ) -> AppResult<Option<Vec<RootFolderEntry>>> {
        if let Some(raw) = self
            .read_setting_string_value_for_scope_explicit(
                SETTINGS_SCOPE_MEDIA,
                root_folders_key(facet),
                None,
            )
            .await?
        {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && trimmed != "[]" {
                match scryer_codec::json::from_str::<Vec<RootFolderEntry>>(trimmed) {
                    Ok(entries) if !entries.is_empty() => {
                        return normalize_root_folders(entries).map(Some);
                    }
                    Ok(_) => {}
                    Err(error) => warn!(
                        facet = facet.as_str(),
                        error = %error,
                        "failed to parse legacy root_folders setting during root reconciliation"
                    ),
                }
            }
        }

        let Some(path) = self
            .read_setting_string_value_for_scope_explicit(
                SETTINGS_SCOPE_MEDIA,
                library_path_key(facet),
                None,
            )
            .await?
        else {
            return Ok(None);
        };
        let path = path.trim();
        if path.is_empty() {
            return Ok(None);
        }

        normalize_root_folders(vec![RootFolderEntry {
            path: path.to_string(),
            is_default: true,
        }])
        .map(Some)
    }
}
impl AppUseCase {
    pub async fn reconcile_default_library_roots(&self) -> AppResult<()> {
        self.reconcile_default_library_roots_with(DefaultLibraryRoots::for_this_install())
            .await
    }

    /// Whether `library` still holds only the container path a new database
    /// is created with, on an install where the operator chooses the folder:
    /// setup is not finished, the folder does not exist and no title uses it.
    /// Anything an operator may have stored or used is kept.
    async fn holds_unused_container_root(
        &self,
        library: &scryer_domain::Library,
    ) -> AppResult<bool> {
        if !is_bootstrap_default_library_root_set(library)
            || self.setup_complete().await?
            || self
                .sole_missing_library_root(&library.facet, Some(&library.id))
                .await?
                .is_none()
        {
            return Ok(false);
        }
        let titles = self.services.catalog.libraries.root_title_counts().await?;
        Ok(library
            .roots
            .iter()
            .all(|root| titles.get(&root.id).copied().unwrap_or(0) == 0))
    }

    pub(crate) async fn reconcile_default_library_roots_with(
        &self,
        defaults: DefaultLibraryRoots,
    ) -> AppResult<()> {
        self.ensure_default_facet_libraries(defaults).await?;

        for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
            let library = self
                .services
                .catalog
                .libraries
                .default_for_facet(facet.clone())
                .await?
                .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::settings::DEFAULT_LIBRARY_NOT_FOUND, format!("default {} library", facet.as_str())))?;

            let canonical_roots = root_folder_entries_from_library_roots(&library.roots);
            let legacy_roots = self.read_legacy_root_folders_for_facet(&facet).await?;
            let canonical_is_empty_or_bootstrap = canonical_roots.is_empty()
                || is_bootstrap_default_root_set(&facet, &canonical_roots);
            let legacy_roots_are_non_bootstrap = legacy_roots.as_ref().is_some_and(|roots| {
                !roots.is_empty() && !is_bootstrap_default_root_set(&facet, roots)
            });

            if canonical_is_empty_or_bootstrap && legacy_roots_are_non_bootstrap {
                let legacy_roots = legacy_roots.expect("checked legacy root presence");
                self.update_default_library_roots_from_entries(
                    &facet,
                    &legacy_roots,
                    "startup_reconciliation",
                    None,
                )
                .await?;
                info!(
                    facet = facet.as_str(),
                    root_count = legacy_roots.len(),
                    "backfilled default library roots from legacy facet root settings"
                );
                continue;
            }

            let roots_to_mirror = match defaults {
                DefaultLibraryRoots::ContainerPaths if canonical_roots.is_empty() => {
                    vec![default_root_folder_entry(&facet)]
                }
                DefaultLibraryRoots::OperatorChooses if canonical_roots.is_empty() => continue,
                DefaultLibraryRoots::OperatorChooses
                    if self.holds_unused_container_root(&library).await? =>
                {
                    self.services
                        .catalog
                        .libraries
                        .update(&library.id, library.name, library.slug, Vec::new())
                        .await?;
                    info!(
                        facet = facet.as_str(),
                        "left the default library without a root folder until one is chosen"
                    );
                    continue;
                }
                DefaultLibraryRoots::ContainerPaths | DefaultLibraryRoots::OperatorChooses => {
                    canonical_roots
                }
            };

            if roots_to_mirror != root_folder_entries_from_library_roots(&library.roots) {
                self.update_default_library_roots_from_entries(
                    &facet,
                    &roots_to_mirror,
                    "startup_reconciliation",
                    None,
                )
                .await?;
                info!(
                    facet = facet.as_str(),
                    "initialized empty default library roots from the bootstrap default"
                );
            } else {
                self.mirror_default_library_roots_to_legacy_settings(
                    &facet,
                    &roots_to_mirror,
                    "startup_reconciliation",
                    None,
                )
                .await?;
                info!(
                    facet = facet.as_str(),
                    root_count = roots_to_mirror.len(),
                    "mirrored canonical default library roots to legacy facet settings"
                );
            }
        }

        Ok(())
    }
}
impl AppUseCase {
    pub(crate) async fn resolve_scoring_persona(
        &self,
        library_id: Option<&str>,
        scope_id: Option<&str>,
    ) -> AppResult<ScoringPersona> {
        if let Some(library_id) = library_id
            && let Some(persona) = parse_scoring_persona_setting(
                self.read_setting_string_value_explicit(SCORING_PERSONA_KEY, Some(library_id))
                    .await?,
            )
        {
            return Ok(persona);
        }

        if let Some(scope_id) = scope_id
            && let Some(persona) = parse_scoring_persona_setting(
                self.read_setting_string_value_explicit(SCORING_PERSONA_KEY, Some(scope_id))
                    .await?,
            )
        {
            return Ok(persona);
        }

        if let Some(persona) = parse_scoring_persona_setting(
            self.read_setting_string_value(SCORING_PERSONA_KEY, None)
                .await?,
        ) {
            return Ok(persona);
        }

        Ok(ScoringPersona::default())
    }
}
impl AppUseCase {
    pub(crate) async fn resolve_library_string_setting(
        &self,
        key_name: &str,
        library_id: Option<&str>,
        scope_id: Option<&str>,
        default: &str,
    ) -> AppResult<String> {
        if let Some(library_id) = library_id
            && let Some(value) = self
                .read_setting_string_value_explicit(key_name, Some(library_id))
                .await?
                .and_then(|value| normalize_optional_string(Some(value)))
        {
            return Ok(value);
        }

        if let Some(scope_id) = scope_id
            && let Some(value) = self
                .read_setting_string_value_explicit(key_name, Some(scope_id))
                .await?
                .and_then(|value| normalize_optional_string(Some(value)))
        {
            return Ok(value);
        }

        Ok(default.to_string())
    }
}
impl AppUseCase {
    pub(crate) async fn resolve_library_bool_setting(
        &self,
        key_name: &str,
        library_id: Option<&str>,
        scope_id: Option<&str>,
        default: bool,
    ) -> AppResult<bool> {
        if let Some(library_id) = library_id
            && let Some(value) = self
                .read_setting_bool_value_explicit(key_name, Some(library_id))
                .await?
        {
            return Ok(value);
        }

        if let Some(scope_id) = scope_id
            && let Some(value) = self
                .read_setting_bool_value_explicit(key_name, Some(scope_id))
                .await?
        {
            return Ok(value);
        }

        Ok(default)
    }
}
impl AppUseCase {
    pub(crate) async fn resolve_plexmatch_write_on_import(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
    ) -> AppResult<Option<bool>> {
        let Some(key_name) = plexmatch_write_on_import_key(facet) else {
            return Ok(None);
        };

        if let Some(library_id) = library_id
            && let Some(value) = self
                .read_setting_bool_value_explicit(key_name, Some(library_id))
                .await?
        {
            return Ok(Some(value));
        }

        Ok(Some(
            self.read_setting_bool_value(key_name, None)
                .await?
                .unwrap_or(false),
        ))
    }
}
fn normalize_request_quality_profile_ids(profile_ids: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    profile_ids
        .into_iter()
        .filter_map(|profile_id| normalize_optional_string(Some(profile_id)))
        .filter(|profile_id| seen.insert(profile_id.clone()))
        .collect()
}

fn configured_request_quality_profile_ids(
    raw_profile_ids: Vec<String>,
    profiles: &[crate::QualityProfile],
) -> AppResult<Option<Vec<String>>> {
    let profile_ids = normalize_request_quality_profile_ids(raw_profile_ids)
        .into_iter()
        .filter_map(|profile_id| {
            quality_profile_by_id(profiles, &profile_id)
                .transpose()
                .map(|result| result.map(|profile| profile.id.clone()))
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok((!profile_ids.is_empty()).then_some(profile_ids))
}

fn library_not_found(library_id: &str) -> AppError {
    AppError::not_found_reason(
        crate::error_reasons::settings::LIBRARY_NOT_FOUND,
        format!("library {library_id}"),
    )
}

fn library_access_denied() -> AppError {
    AppError::unauthorized_reason(
        crate::error_reasons::settings::LIBRARY_ACCESS_DENIED,
        "You do not have access to this library".to_string(),
    )
}

/// Requesters, title managers, catalog-settings managers and permission
/// managers may read a library's request defaults.
fn can_read_request_defaults(
    authorization: &scryer_domain::UserAuthorization,
    library_id: &str,
) -> bool {
    crate::authorization::effective_library_permission(
        authorization,
        library_id,
        scryer_domain::LibraryPermission::Request,
    ) || crate::authorization::effective_library_permission(
        authorization,
        library_id,
        scryer_domain::LibraryPermission::ManageTitles,
    ) || authorization.has_app_permission(scryer_domain::AppPermission::ManageCatalogSettings)
        || authorization.has_app_permission(scryer_domain::AppPermission::ManagePermissions)
}

/// Title managers and catalog-settings managers may read a library's title
/// quality profile.
fn can_read_title_quality_profile(
    authorization: &scryer_domain::UserAuthorization,
    library_id: &str,
) -> bool {
    crate::authorization::effective_library_permission(
        authorization,
        library_id,
        scryer_domain::LibraryPermission::ManageTitles,
    ) || authorization.has_app_permission(scryer_domain::AppPermission::ManageCatalogSettings)
}

/// Splits requested ids into ready outcomes (not found, access denied) and the
/// libraries left to read, in the per-library readers' check order.
fn readable_libraries<'a, T>(
    library_ids: &[String],
    libraries: &'a HashMap<String, Library>,
    can_read: impl Fn(&str) -> bool,
) -> (HashMap<String, AppResult<T>>, Vec<&'a Library>) {
    let mut outcomes = HashMap::new();
    let mut readable = Vec::new();
    let mut seen = HashSet::new();
    for library_id in library_ids {
        if !seen.insert(library_id.as_str()) {
            continue;
        }
        match libraries.get(library_id) {
            None => {
                outcomes.insert(library_id.clone(), Err(library_not_found(library_id)));
            }
            Some(library) if !can_read(&library.id) => {
                outcomes.insert(library_id.clone(), Err(library_access_denied()));
            }
            Some(library) => readable.push(library),
        }
    }
    (outcomes, readable)
}

fn fallback_request_quality_profile_id(
    profile_settings: &QualityProfileSettings,
    library_quality_profile_id: &str,
) -> String {
    if let Ok(Some(profile)) =
        quality_profile_by_id(&profile_settings.profiles, library_quality_profile_id)
    {
        return profile.id.clone();
    }

    profile_settings.global_profile_id.clone()
}

impl AppUseCase {
    async fn load_library_request_quality_profile_ids_override(
        &self,
        library_id: &str,
        profiles: &[crate::QualityProfile],
    ) -> AppResult<Option<Vec<String>>> {
        self.read_setting_json_value::<Vec<String>>(
            REQUEST_QUALITY_PROFILE_IDS_KEY,
            Some(library_id),
        )
        .await?
        .map(|profile_ids| configured_request_quality_profile_ids(profile_ids, profiles))
        .transpose()
        .map(Option::flatten)
    }

    pub(crate) async fn effective_request_quality_profile_settings_for_library(
        &self,
        library: &Library,
    ) -> AppResult<RequestQualityProfileSettings> {
        let scope_id = library.facet.as_str();
        let quality_profile_id = self
            .resolve_quality_profile_id(Some(&library.id), Some(scope_id))
            .await?;
        let profile_settings = self.load_quality_profile_settings().await?;
        let fallback_id =
            fallback_request_quality_profile_id(&profile_settings, &quality_profile_id);
        let profile_ids = self
            .load_library_request_quality_profile_ids_override(
                &library.id,
                &profile_settings.profiles,
            )
            .await?
            .unwrap_or_else(|| vec![fallback_id.clone()]);
        let default_profile_id = profile_ids
            .first()
            .cloned()
            .unwrap_or_else(|| fallback_id.clone());

        Ok(RequestQualityProfileSettings {
            profile_ids,
            default_profile_id,
        })
    }

    pub async fn request_quality_profile_settings_for_library(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<RequestQualityProfileSettings> {
        let library = self
            .library_for_request_defaults(actor, library_id)
            .await?;
        self.effective_request_quality_profile_settings_for_library(&library)
            .await
    }

    /// Loads a library for reading its request defaults. Requesters, title
    /// managers, catalog-settings managers and permission managers may read them.
    async fn library_for_request_defaults(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<Library> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| library_not_found(library_id))?;
        let authorization = self.authorization_for_actor(actor).await?;
        if !can_read_request_defaults(&authorization, &library.id) {
            return Err(library_access_denied());
        }
        Ok(library)
    }

    pub async fn default_monitor_type_for_library(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<String> {
        let library = self
            .library_for_request_defaults(actor, library_id)
            .await?;
        let saved = self
            .read_setting_string_value_explicit(DEFAULT_MONITOR_TYPE_KEY, Some(&library.id))
            .await?;
        Ok(effective_default_monitor_type(&library.facet, saved.as_deref()))
    }

    /// The tag labels the library gives every new title, as saved.
    pub(crate) async fn library_default_title_tags(
        &self,
        library_id: &str,
    ) -> AppResult<Vec<String>> {
        Ok(self
            .read_setting_json_value::<Vec<String>>(DEFAULT_TITLE_TAGS_KEY, Some(library_id))
            .await?
            .unwrap_or_default())
    }

    /// Refuse a default tag the registry does not define. A reserved
    /// `scryer:` label is never a registry tag, so it is refused the same way.
    async fn require_defined_default_title_tags(&self, labels: &[String]) -> AppResult<()> {
        if let Some(label) = labels
            .iter()
            .find(|label| crate::is_reserved_title_tag(label))
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::NOT_DEFINED_TAG,
                format!("'{label}' is not a defined tag"),
            ));
        }
        self.require_registered_title_tags(labels).await
    }

    /// Rewrite `label` to `replacement` (or drop it) in every library's
    /// default tags, returning how many libraries changed. One read covers
    /// every library; only a library whose list changes is written.
    pub(crate) async fn rewrite_library_default_title_tag(
        &self,
        label: &str,
        replacement: Option<&str>,
    ) -> AppResult<u64> {
        let library_ids = self
            .services
            .catalog
            .libraries
            .list(None)
            .await?
            .into_iter()
            .map(|library| library.id)
            .collect::<Vec<_>>();
        if library_ids.is_empty() {
            return Ok(0);
        }
        let rows = self
            .services
            .config
            .settings
            .list_setting_json_explicit_for_scope_ids(
                SETTINGS_SCOPE_SYSTEM,
                DEFAULT_TITLE_TAGS_KEY,
                &library_ids,
            )
            .await?;
        let mut changed = 0_u64;
        let mut seen = std::collections::HashSet::new();
        for (library_id, raw_value) in rows {
            // The reader takes the first stored row for a scope id.
            if !seen.insert(library_id.clone()) {
                continue;
            }
            let Ok(labels) = scryer_codec::json::from_str::<Vec<String>>(&raw_value) else {
                continue;
            };
            if !labels.iter().any(|existing| existing == label) {
                continue;
            }
            let rewritten = normalized_default_title_tags(
                labels
                    .into_iter()
                    .filter_map(|existing| {
                        if existing == label {
                            replacement.map(str::to_string)
                        } else {
                            Some(existing)
                        }
                    })
                    .collect(),
            );
            if rewritten.is_empty() {
                self.delete_scoped_system_setting(DEFAULT_TITLE_TAGS_KEY, &library_id)
                    .await?;
            } else {
                self.upsert_scoped_system_setting_json(
                    DEFAULT_TITLE_TAGS_KEY,
                    &library_id,
                    &rewritten,
                    None,
                )
                .await?;
            }
            changed += 1;
        }
        Ok(changed)
    }

    /// The library's default monitoring as a monitor type code, for a new
    /// series or anime title whose add names no monitor type. Movies are monitored by the add's own `monitored` flag, so they
    /// have none.
    pub(crate) async fn new_title_default_monitor_type_code(
        &self,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<Option<String>> {
        if *facet == MediaFacet::Movie {
            return Ok(None);
        }
        let saved = self
            .read_setting_string_value_explicit(DEFAULT_MONITOR_TYPE_KEY, Some(library_id))
            .await?;
        crate::media_requests::normalize_requested_monitor_type(
            facet,
            Some(effective_default_monitor_type(facet, saved.as_deref())),
        )
    }

    pub async fn title_quality_profile_id_for_library(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<String> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| library_not_found(library_id))?;
        let authorization = self.authorization_for_actor(actor).await?;
        if !can_read_title_quality_profile(&authorization, &library.id) {
            return Err(library_access_denied());
        }

        self.resolve_quality_profile_id(Some(&library.id), Some(library.facet.as_str()))
            .await
    }

    /// Every library row in one read, for the batched request-default readers
    /// below. A requested id missing from it is reported as not found, as the
    /// per-library readers do.
    pub async fn libraries_for_request_defaults(&self) -> AppResult<HashMap<String, Library>> {
        Ok(self
            .services
            .catalog
            .libraries
            .list(None)
            .await?
            .into_iter()
            .map(|library| (library.id.clone(), library))
            .collect())
    }

    /// [`Self::default_monitor_type_for_library`] for several libraries, with
    /// one saved-value read for all of them. Each id keeps its own outcome.
    pub async fn default_monitor_types_for_libraries(
        &self,
        actor: &User,
        library_ids: &[String],
        libraries: &HashMap<String, Library>,
    ) -> AppResult<HashMap<String, AppResult<String>>> {
        let authorization = self.authorization_for_actor(actor).await?;
        let (mut outcomes, readable) =
            readable_libraries(library_ids, libraries, |library_id| {
                can_read_request_defaults(&authorization, library_id)
            });
        let saved = self
            .read_explicit_setting_strings_for_libraries(DEFAULT_MONITOR_TYPE_KEY, &readable)
            .await?;
        for library in readable {
            let saved = saved.get(&library.id).cloned().flatten();
            outcomes.insert(
                library.id.clone(),
                Ok(effective_default_monitor_type(&library.facet, saved.as_deref())),
            );
        }
        Ok(outcomes)
    }

    /// [`Self::title_quality_profile_id_for_library`] for several libraries,
    /// with one library-override read for all of them.
    pub async fn title_quality_profile_ids_for_libraries(
        &self,
        actor: &User,
        library_ids: &[String],
        libraries: &HashMap<String, Library>,
    ) -> AppResult<HashMap<String, AppResult<String>>> {
        let authorization = self.authorization_for_actor(actor).await?;
        let (mut outcomes, readable) =
            readable_libraries(library_ids, libraries, |library_id| {
                can_read_title_quality_profile(&authorization, library_id)
            });
        outcomes.extend(self.resolve_library_quality_profile_ids(&readable).await?);
        Ok(outcomes)
    }

    /// [`Self::request_quality_profile_settings_for_library`] for several
    /// libraries: one override read per setting and one profile load for all
    /// of them.
    pub async fn request_quality_profile_settings_for_libraries(
        &self,
        actor: &User,
        library_ids: &[String],
        libraries: &HashMap<String, Library>,
    ) -> AppResult<HashMap<String, AppResult<RequestQualityProfileSettings>>> {
        let authorization = self.authorization_for_actor(actor).await?;
        let (mut outcomes, readable) =
            readable_libraries(library_ids, libraries, |library_id| {
                can_read_request_defaults(&authorization, library_id)
            });
        if readable.is_empty() {
            return Ok(outcomes);
        }
        let quality_profile_ids = self.resolve_library_quality_profile_ids(&readable).await?;
        let profile_settings = self.load_quality_profile_settings().await;
        let request_profile_ids = self
            .read_setting_strings_with_defaults_for_libraries(
                REQUEST_QUALITY_PROFILE_IDS_KEY,
                &readable,
            )
            .await?;
        for library in readable {
            let outcome = (|| -> AppResult<RequestQualityProfileSettings> {
                let quality_profile_id = quality_profile_ids
                    .get(&library.id)
                    .cloned()
                    .unwrap_or_else(|| Err(library_not_found(&library.id)))?;
                let profile_settings = profile_settings.clone()?;
                let fallback_id =
                    fallback_request_quality_profile_id(&profile_settings, &quality_profile_id);
                let raw = request_profile_ids.get(&library.id).cloned().flatten();
                let profile_ids = parse_setting_json_value::<Vec<String>>(
                    REQUEST_QUALITY_PROFILE_IDS_KEY,
                    raw,
                )?
                .map(|ids| configured_request_quality_profile_ids(ids, &profile_settings.profiles))
                .transpose()?
                .flatten()
                .unwrap_or_else(|| vec![fallback_id.clone()]);
                let default_profile_id = profile_ids
                    .first()
                    .cloned()
                    .unwrap_or_else(|| fallback_id.clone());
                Ok(RequestQualityProfileSettings {
                    profile_ids,
                    default_profile_id,
                })
            })();
            outcomes.insert(library.id.clone(), outcome);
        }
        Ok(outcomes)
    }

    /// The effective title quality profile of each library, as
    /// [`Self::resolve_quality_profile_id`] gives it: the library override
    /// (one read for all libraries), else the facet override, else the global
    /// profile, else the built-in default.
    async fn resolve_library_quality_profile_ids(
        &self,
        libraries: &[&Library],
    ) -> AppResult<HashMap<String, AppResult<String>>> {
        let overrides = self
            .read_explicit_setting_strings_for_libraries(QUALITY_PROFILE_ID_KEY, libraries)
            .await?;
        let mut canonical: HashMap<String, AppResult<String>> = HashMap::new();
        let mut by_facet: HashMap<MediaFacet, AppResult<String>> = HashMap::new();
        let mut resolved = HashMap::with_capacity(libraries.len());
        for library in libraries {
            let library_override = overrides
                .get(&library.id)
                .cloned()
                .flatten()
                .and_then(|value| normalize_optional_string(Some(value)));
            let outcome = match library_override {
                Some(profile_id) => match canonical.get(&profile_id) {
                    Some(outcome) => outcome.clone(),
                    None => {
                        let outcome = self.canonical_quality_profile_id(&profile_id).await;
                        canonical.insert(profile_id, outcome.clone());
                        outcome
                    }
                },
                None => match by_facet.get(&library.facet) {
                    Some(outcome) => outcome.clone(),
                    None => {
                        let outcome = self
                            .resolve_quality_profile_id(None, Some(library.facet.as_str()))
                            .await;
                        by_facet.insert(library.facet.clone(), outcome.clone());
                        outcome
                    }
                },
            };
            resolved.insert(library.id.clone(), outcome);
        }
        Ok(resolved)
    }

    /// Each library's explicitly saved value for `key_name`, normalized as
    /// [`Self::read_setting_string_value_explicit`] does, in one read. A library
    /// with a saved row maps to its normalized value (`None` when that is empty
    /// or inherit); a library without one is absent.
    async fn read_explicit_setting_strings_for_libraries(
        &self,
        key_name: &str,
        libraries: &[&Library],
    ) -> AppResult<HashMap<String, Option<String>>> {
        if libraries.is_empty() {
            return Ok(HashMap::new());
        }
        let library_ids: Vec<String> = libraries.iter().map(|library| library.id.clone()).collect();
        let rows = self
            .services
            .config
            .settings
            .list_setting_json_explicit_for_scope_ids(SETTINGS_SCOPE_SYSTEM, key_name, &library_ids)
            .await?;
        let mut values = HashMap::with_capacity(rows.len());
        for (library_id, raw_value) in rows {
            // The single-value reader takes the first stored row for a scope id.
            values.entry(library_id).or_insert_with(|| {
                crate::catalog::release_search::normalize_setting_string_value(&raw_value)
            });
        }
        Ok(values)
    }

    /// Each library's value for `key_name` as [`Self::read_setting_string_value`]
    /// reads it: the saved value, else the setting's default. Saved values come
    /// from one read; the default, which is the same for every library without a
    /// saved value, from one more.
    async fn read_setting_strings_with_defaults_for_libraries(
        &self,
        key_name: &str,
        libraries: &[&Library],
    ) -> AppResult<HashMap<String, Option<String>>> {
        let mut values = self
            .read_explicit_setting_strings_for_libraries(key_name, libraries)
            .await?;
        let unsaved: Vec<&&Library> = libraries
            .iter()
            .filter(|library| !values.contains_key(&library.id))
            .collect();
        if let Some(first) = unsaved.first() {
            let default_value = self
                .read_setting_string_value(key_name, Some(&first.id))
                .await?;
            for library in unsaved {
                values.insert(library.id.clone(), default_value.clone());
            }
        }
        Ok(values)
    }

    pub async fn get_library_settings(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<LibrarySettings> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::settings::LIBRARY_NOT_FOUND, format!("library {library_id}")))?;
        self.require_library_management_permission(actor, &library.id)
            .await?;

        let scope_id = library.facet.as_str();
        let required_audio_languages_override = self
            .load_facet_required_audio_languages(&library.id)
            .await?;
        let required_audio_languages_override = (!required_audio_languages_override.is_empty())
            .then_some(required_audio_languages_override);
        let required_audio_languages = self
            .resolve_required_audio_languages(None, Some(&library.id), Some(scope_id))
            .await?;
        let audio_language_overrides = self
            .load_audio_language_preference_overrides(&library.id)
            .await?;
        let audio_language_preferences = audio_language_overrides
            .clone()
            .over(self.load_audio_language_preference_settings(scope_id).await?);
        let metadata_language_override = self
            .read_setting_string_value_explicit(METADATA_LANGUAGE_KEY, Some(&library.id))
            .await?
            .and_then(|value| normalize_optional_string(Some(value)))
            .and_then(|value| crate::normalize_metadata_language_code(&value));
        let metadata_language = match metadata_language_override.clone() {
            Some(language) => language,
            None => self.metadata_language().await,
        };
        let use_season_folders_override =
            if matches!(library.facet, MediaFacet::Series | MediaFacet::Anime) {
                self.read_setting_bool_value_explicit(USE_SEASON_FOLDERS_KEY, Some(&library.id))
                    .await?
            } else {
                None
            };
        let use_season_folders = if matches!(library.facet, MediaFacet::Series | MediaFacet::Anime)
        {
            self.resolve_library_bool_setting(
                USE_SEASON_FOLDERS_KEY,
                Some(&library.id),
                Some(scope_id),
                true,
            )
            .await?
        } else {
            true
        };
        let default_monitor_type_override = self
            .read_setting_string_value_explicit(DEFAULT_MONITOR_TYPE_KEY, Some(&library.id))
            .await?;
        let default_monitor_type = effective_default_monitor_type(
            &library.facet,
            default_monitor_type_override.as_deref(),
        );
        let quality_profile_id_override = self
            .read_setting_string_value_explicit(QUALITY_PROFILE_ID_KEY, Some(&library.id))
            .await?
            .and_then(|value| normalize_optional_string(Some(value)));
        let quality_profile_id = self
            .resolve_quality_profile_id(Some(&library.id), Some(scope_id))
            .await?;
        let profile_settings = self.load_quality_profile_settings().await?;
        let request_quality_profile_ids_override = self
            .load_library_request_quality_profile_ids_override(
                &library.id,
                &profile_settings.profiles,
            )
            .await?;
        let request_quality_profile_fallback_id =
            fallback_request_quality_profile_id(&profile_settings, &quality_profile_id);
        let request_quality_profile_ids = request_quality_profile_ids_override
            .clone()
            .unwrap_or_else(|| vec![request_quality_profile_fallback_id.clone()]);
        let request_quality_profile_default_id = request_quality_profile_ids
            .first()
            .cloned()
            .unwrap_or_else(|| request_quality_profile_fallback_id.clone());
        let scoring_persona_override = parse_scoring_persona_setting(
            self.read_setting_string_value_explicit(SCORING_PERSONA_KEY, Some(&library.id))
                .await?,
        );
        let scoring_persona = self
            .resolve_scoring_persona(Some(&library.id), Some(scope_id))
            .await?;
        let filler_policy_override = if library.facet == MediaFacet::Anime {
            self.read_setting_string_value_explicit(ANIME_FILLER_POLICY_KEY, Some(&library.id))
                .await?
                .and_then(|value| normalize_optional_string(Some(value)))
        } else {
            None
        };
        let filler_policy = if library.facet == MediaFacet::Anime {
            Some(
                self.resolve_library_string_setting(
                    ANIME_FILLER_POLICY_KEY,
                    Some(&library.id),
                    Some(scope_id),
                    DEFAULT_FILLER_POLICY,
                )
                .await?,
            )
        } else {
            None
        };
        let recap_policy_override = if library.facet == MediaFacet::Anime {
            self.read_setting_string_value_explicit(ANIME_RECAP_POLICY_KEY, Some(&library.id))
                .await?
                .and_then(|value| normalize_optional_string(Some(value)))
        } else {
            None
        };
        let recap_policy = if library.facet == MediaFacet::Anime {
            Some(
                self.resolve_library_string_setting(
                    ANIME_RECAP_POLICY_KEY,
                    Some(&library.id),
                    Some(scope_id),
                    DEFAULT_RECAP_POLICY,
                )
                .await?,
            )
        } else {
            None
        };
        let monitor_specials_key = crate::settings::keys::monitor_specials_key(&library.facet);
        let monitor_specials_override = match monitor_specials_key {
            Some(key_name) => {
                self.read_setting_bool_value_explicit(key_name, Some(&library.id))
                    .await?
            }
            None => None,
        };
        let monitor_specials = match monitor_specials_key {
            Some(key_name) => Some(
                self.resolve_library_bool_setting(
                    key_name,
                    Some(&library.id),
                    Some(scope_id),
                    false,
                )
                .await?,
            ),
            None => None,
        };
        let inter_season_movies_override = if library.facet == MediaFacet::Anime {
            self.read_setting_bool_value_explicit(ANIME_INTER_SEASON_MOVIES_KEY, Some(&library.id))
                .await?
        } else {
            None
        };
        let inter_season_movies = if library.facet == MediaFacet::Anime {
            Some(
                self.resolve_library_bool_setting(
                    ANIME_INTER_SEASON_MOVIES_KEY,
                    Some(&library.id),
                    Some(scope_id),
                    true,
                )
                .await?,
            )
        } else {
            None
        };
        let monitor_filler_movies_override = if library.facet == MediaFacet::Anime {
            self.read_setting_bool_value_explicit(
                ANIME_MONITOR_FILLER_MOVIES_KEY,
                Some(&library.id),
            )
            .await?
        } else {
            None
        };
        let monitor_filler_movies = if library.facet == MediaFacet::Anime {
            Some(
                self.resolve_library_bool_setting(
                    ANIME_MONITOR_FILLER_MOVIES_KEY,
                    Some(&library.id),
                    Some(scope_id),
                    false,
                )
                .await?,
            )
        } else {
            None
        };
        let nfo_write_on_import_override = self
            .read_setting_bool_value_explicit(
                nfo_write_on_import_key(&library.facet),
                Some(&library.id),
            )
            .await?;
        let nfo_write_on_import = self
            .resolve_nfo_write_on_import(Some(&library.id), &library.facet)
            .await?;
        let plexmatch_write_on_import_override = match plexmatch_write_on_import_key(&library.facet)
        {
            Some(key_name) => {
                self.read_setting_bool_value_explicit(key_name, Some(&library.id))
                    .await?
            }
            None => None,
        };
        let plexmatch_write_on_import = self
            .resolve_plexmatch_write_on_import(Some(&library.id), &library.facet)
            .await?;
        let import_mode_override = parse_import_mode_setting(
            self.read_setting_string_value_explicit(IMPORT_MODE_KEY, Some(&library.id))
                .await?,
        )?;
        let import_mode = self
            .resolve_import_mode(Some(&library.id), &library.facet)
            .await?;
        let (after_file_delete_override, after_file_delete) = self
            .library_after_file_delete(&library.id, &library.facet)
            .await?;
        let set_permissions_linux_override = self
            .read_setting_bool_value_explicit(SET_PERMISSIONS_LINUX_KEY, Some(&library.id))
            .await?;
        let import_permissions = self
            .resolve_import_file_permissions(Some(&library.id), &library.facet)
            .await?;
        let file_chmod_override = normalize_chmod_setting(
            self.read_setting_string_value_explicit(FILE_CHMOD_KEY, Some(&library.id))
                .await?,
            FILE_CHMOD_KEY,
        )?;
        let folder_chmod_override = normalize_chmod_setting(
            self.read_setting_string_value_explicit(FOLDER_CHMOD_KEY, Some(&library.id))
                .await?,
            FOLDER_CHMOD_KEY,
        )?;
        let chown_group_override = normalize_chown_group_setting(
            self.read_setting_string_value_explicit(CHOWN_GROUP_KEY, Some(&library.id))
                .await?,
        )?;
        let indexer_routing_override = self.load_indexer_routing_override(&library.id).await?;
        let download_client_routing_override = self
            .load_download_client_routing_override(&library.id)
            .await?;
        let (movie_availability_override, movie_availability) =
            if library.facet == MediaFacet::Movie {
                let overrides = self
                    .movie_availability_library_overrides(&library.id)
                    .await?;
                let facet = self.movie_availability_facet_settings().await?;
                let effective = facet.overridden_by(&overrides);
                (overrides, Some(effective))
            } else {
                (MovieAvailabilityOverrides::default(), None)
            };

        let default_title_tags = self.library_default_title_tags(&library.id).await?;

        Ok(LibrarySettings {
            search_languages: self
                .read_setting_json_value::<Vec<String>>(
                    crate::SEARCH_LANGUAGES_KEY,
                    Some(&library.id),
                )
                .await?
                .unwrap_or_default(),
            required_audio_languages_override,
            required_audio_languages,
            preferred_audio_languages_override: audio_language_overrides.preferred,
            preferred_audio_languages: audio_language_preferences.preferred,
            optional_audio_languages_override: audio_language_overrides.optional,
            optional_audio_languages: audio_language_preferences.optional,
            optional_audio_languages_keep_searching_override: audio_language_overrides
                .optional_keep_searching,
            optional_audio_languages_keep_searching: audio_language_preferences
                .optional_keep_searching,
            metadata_language_override,
            metadata_language,
            use_season_folders_override,
            use_season_folders,
            default_monitor_type,
            default_monitor_type_override,
            default_title_tags,
            quality_profile_id_override,
            quality_profile_id,
            request_quality_profile_ids_override,
            request_quality_profile_ids,
            request_quality_profile_default_id,
            scoring_persona_override,
            scoring_persona,
            filler_policy_override,
            filler_policy,
            recap_policy_override,
            recap_policy,
            monitor_specials_override,
            monitor_specials,
            inter_season_movies_override,
            inter_season_movies,
            monitor_filler_movies_override,
            monitor_filler_movies,
            nfo_write_on_import_override,
            nfo_write_on_import,
            plexmatch_write_on_import_override,
            plexmatch_write_on_import,
            import_mode_override,
            import_mode,
            after_file_delete_override,
            after_file_delete,
            set_permissions_linux_override,
            set_permissions_linux: import_permissions.set_permissions_linux,
            file_chmod_override,
            file_chmod: import_permissions.file_chmod,
            folder_chmod_override,
            folder_chmod: import_permissions.folder_chmod,
            chown_group_override,
            chown_group: import_permissions.chown_group,
            indexer_routing_override,
            download_client_routing_override,
            movie_availability_override,
            movie_availability,
        })
    }
}
impl AppUseCase {
    async fn external_import_has_effective_explicit_setting(
        &self,
        key_name: &str,
        library_id: &str,
        facet: &MediaFacet,
        include_facet: bool,
        include_global: bool,
    ) -> AppResult<bool> {
        if self
            .read_setting_string_value_explicit(key_name, Some(library_id))
            .await?
            .is_some()
        {
            return Ok(true);
        }

        if include_facet
            && self
                .read_setting_string_value_explicit(key_name, Some(facet.as_str()))
                .await?
                .is_some()
        {
            return Ok(true);
        }

        if include_global
            && self
                .read_setting_string_value_explicit(key_name, None)
                .await?
                .is_some()
        {
            return Ok(true);
        }

        Ok(false)
    }

    pub async fn apply_external_import_library_settings_auto_apply(
        &self,
        actor: &User,
        library_id: &str,
        settings: ExternalImportLibrarySettingsAutoApplyDraft,
    ) -> AppResult<ExternalImportLibrarySettingsAutoApplyResult> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::settings::LIBRARY_NOT_FOUND, format!("library {library_id}")))?;
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;

        let monitor_specials_key = crate::settings::keys::monitor_specials_key(&library.facet);
        if monitor_specials_key.is_none() && settings.monitor_specials.is_some() {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES,
                "monitor_specials is not valid for movie libraries".to_string(),
            ));
        }
        if library.facet == MediaFacet::Movie && settings.plexmatch_write_on_import.is_some() {
            return Err(AppError::validation_refused(crate::error_reasons::settings::PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES, "plexmatch_write_on_import is only valid for series and anime libraries"
                    .to_string()));
        }

        let mut changed_keys = Vec::new();
        let mut skipped_keys = Vec::new();
        let quality_profile_has_explicit_override = self
            .external_import_has_effective_explicit_setting(
                QUALITY_PROFILE_ID_KEY,
                &library.id,
                &library.facet,
                true,
                true,
            )
            .await?;

        if let Some(profile_id) = normalize_optional_string(settings.quality_profile_id) {
            if quality_profile_has_explicit_override {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    QUALITY_PROFILE_ID_KEY,
                    "target setting already has an explicit override",
                );
            } else {
                let profile_settings = self.load_quality_profile_settings().await?;
                if !profile_settings
                    .profiles
                    .iter()
                    .any(|profile| profile.id == profile_id)
                {
                    push_external_import_auto_apply_skip(
                        &mut skipped_keys,
                        QUALITY_PROFILE_ID_KEY,
                        format!("unknown quality profile {profile_id}"),
                    );
                } else {
                    self.upsert_scoped_system_setting_json(
                        QUALITY_PROFILE_ID_KEY,
                        &library.id,
                        &profile_id,
                        Some(actor.id.clone()),
                    )
                    .await?;
                    changed_keys.push(QUALITY_PROFILE_ID_KEY.to_string());
                }
            }
        }

        if let Some(profile_ids) = settings.request_quality_profile_ids {
            if quality_profile_has_explicit_override {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    REQUEST_QUALITY_PROFILE_IDS_KEY,
                    "quality profile setting already has an explicit override",
                );
            } else if self
                .external_import_has_effective_explicit_setting(
                    REQUEST_QUALITY_PROFILE_IDS_KEY,
                    &library.id,
                    &library.facet,
                    false,
                    false,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    REQUEST_QUALITY_PROFILE_IDS_KEY,
                    "target setting already has an explicit override",
                );
            } else {
                let normalized = normalize_request_quality_profile_ids(profile_ids);
                if !normalized.is_empty() {
                    let profile_settings = self.load_quality_profile_settings().await?;
                    let catalog_profile_ids = profile_settings
                        .profiles
                        .iter()
                        .map(|profile| profile.id.clone())
                        .collect::<HashSet<_>>();
                    if let Some(missing_profile_id) = normalized
                        .iter()
                        .find(|profile_id| !catalog_profile_ids.contains(*profile_id))
                    {
                        push_external_import_auto_apply_skip(
                            &mut skipped_keys,
                            REQUEST_QUALITY_PROFILE_IDS_KEY,
                            format!("unknown request quality profile {missing_profile_id}"),
                        );
                    } else {
                        self.upsert_scoped_system_setting_json(
                            REQUEST_QUALITY_PROFILE_IDS_KEY,
                            &library.id,
                            &normalized,
                            Some(actor.id.clone()),
                        )
                        .await?;
                        changed_keys.push(REQUEST_QUALITY_PROFILE_IDS_KEY.to_string());
                    }
                }
            }
        }

        if let Some(key_name) = monitor_specials_key
            && let Some(value) = settings.monitor_specials
        {
            if self
                .external_import_has_effective_explicit_setting(
                    key_name,
                    &library.id,
                    &library.facet,
                    true,
                    false,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    key_name,
                    "target setting already has an explicit override",
                );
            } else {
                self.upsert_scoped_system_setting_json(
                    key_name,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
                changed_keys.push(key_name.to_string());
            }
        }

        if let Some(value) = settings.nfo_write_on_import {
            let key_name = nfo_write_on_import_key(&library.facet);
            if self
                .external_import_has_effective_explicit_setting(
                    key_name,
                    &library.id,
                    &library.facet,
                    false,
                    true,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    key_name,
                    "target setting already has an explicit override",
                );
            } else {
                self.upsert_scoped_system_setting_json(
                    key_name,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
                changed_keys.push(key_name.to_string());
            }
        }

        if let Some(key_name) = plexmatch_write_on_import_key(&library.facet)
            && let Some(value) = settings.plexmatch_write_on_import
        {
            if self
                .external_import_has_effective_explicit_setting(
                    key_name,
                    &library.id,
                    &library.facet,
                    false,
                    true,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    key_name,
                    "target setting already has an explicit override",
                );
            } else {
                self.upsert_scoped_system_setting_json(
                    key_name,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
                changed_keys.push(key_name.to_string());
            }
        }

        if let Some(value) = settings.set_permissions_linux {
            if self
                .external_import_has_effective_explicit_setting(
                    SET_PERMISSIONS_LINUX_KEY,
                    &library.id,
                    &library.facet,
                    true,
                    true,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    SET_PERMISSIONS_LINUX_KEY,
                    "target setting already has an explicit override",
                );
            } else {
                self.upsert_scoped_system_setting_json(
                    SET_PERMISSIONS_LINUX_KEY,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
                changed_keys.push(SET_PERMISSIONS_LINUX_KEY.to_string());
            }
        }

        if settings.folder_chmod.is_some() {
            if self
                .external_import_has_effective_explicit_setting(
                    FOLDER_CHMOD_KEY,
                    &library.id,
                    &library.facet,
                    true,
                    true,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    FOLDER_CHMOD_KEY,
                    "target setting already has an explicit override",
                );
            } else {
                match normalize_chmod_setting(settings.folder_chmod, FOLDER_CHMOD_KEY) {
                    Ok(Some(value)) => {
                        self.upsert_scoped_system_setting_json(
                            FOLDER_CHMOD_KEY,
                            &library.id,
                            &value,
                            Some(actor.id.clone()),
                        )
                        .await?;
                        changed_keys.push(FOLDER_CHMOD_KEY.to_string());
                    }
                    Ok(None) => {}
                    Err(AppError::Validation(reason) | AppError::ValidationRefused { message: reason, .. } | AppError::ValidationRefusedWithCount { message: reason, .. }) => {
                        push_external_import_auto_apply_skip(
                            &mut skipped_keys,
                            FOLDER_CHMOD_KEY,
                            reason,
                        );
                    }
                    Err(error) => return Err(error),
                }
            }
        }

        if settings.chown_group.is_some() {
            if self
                .external_import_has_effective_explicit_setting(
                    CHOWN_GROUP_KEY,
                    &library.id,
                    &library.facet,
                    true,
                    true,
                )
                .await?
            {
                push_external_import_auto_apply_skip(
                    &mut skipped_keys,
                    CHOWN_GROUP_KEY,
                    "target setting already has an explicit override",
                );
            } else {
                match normalize_chown_group_setting(settings.chown_group) {
                    Ok(Some(value)) => {
                        self.upsert_scoped_system_setting_json(
                            CHOWN_GROUP_KEY,
                            &library.id,
                            &value,
                            Some(actor.id.clone()),
                        )
                        .await?;
                        changed_keys.push(CHOWN_GROUP_KEY.to_string());
                    }
                    Ok(None) => {}
                    Err(AppError::Validation(reason) | AppError::ValidationRefused { message: reason, .. } | AppError::ValidationRefusedWithCount { message: reason, .. }) => {
                        push_external_import_auto_apply_skip(
                            &mut skipped_keys,
                            CHOWN_GROUP_KEY,
                            reason,
                        );
                    }
                    Err(error) => return Err(error),
                }
            }
        }

        if !changed_keys.is_empty() {
            self.emit_settings_saved(
                actor,
                "external_import_library_settings",
                Some(library.id.clone()),
                changed_keys.clone(),
            )
            .await;
        }

        Ok(ExternalImportLibrarySettingsAutoApplyResult {
            changed_keys,
            skipped_keys,
        })
    }
}
fn push_external_import_auto_apply_skip(
    skipped_keys: &mut Vec<ExternalImportSettingsAutoApplySkip>,
    key_name: &str,
    reason: impl Into<String>,
) {
    skipped_keys.push(ExternalImportSettingsAutoApplySkip {
        key_name: key_name.to_string(),
        reason: reason.into(),
    });
}
impl AppUseCase {
    pub async fn update_library_settings(
        &self,
        actor: &User,
        library_id: &str,
        settings: LibrarySettingsOverrideDraft,
    ) -> AppResult<LibrarySettings> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::settings::LIBRARY_NOT_FOUND, format!("library {library_id}")))?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        let previous_indexer_routing = self
            .resolve_indexer_routing(Some(&library.id), Some(library.facet.as_str()))
            .await;
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;
        let is_anime_library = library.facet == MediaFacet::Anime;
        let search_languages = crate::normalize_search_languages(
            settings.search_languages.clone().unwrap_or_default(),
        )?;
        let metadata_language_override = normalize_optional_string(settings.metadata_language.clone())
            .map(|value| {
                crate::normalize_metadata_language_code(&value).ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::settings::METADATA_LANGUAGE_INVALID, format!("metadata language must be one of {}", crate::metadata_language_choices()))
                })
            })
            .transpose()?;
        let metadata_language_changed = self
            .read_setting_string_value_explicit(METADATA_LANGUAGE_KEY, Some(&library.id))
            .await?
            .and_then(|value| normalize_optional_string(Some(value)))
            .and_then(|value| crate::normalize_metadata_language_code(&value))
            != metadata_language_override;
        let preferred_audio_languages = settings
            .preferred_audio_languages
            .clone()
            .map(|languages| validated_preference_languages("preferred audio language", languages))
            .transpose()?;
        let optional_audio_languages = settings
            .optional_audio_languages
            .clone()
            .map(|languages| validated_preference_languages("optional audio language", languages))
            .transpose()?;
        let monitor_specials_key = crate::settings::keys::monitor_specials_key(&library.facet);
        if monitor_specials_key.is_none() && settings.monitor_specials.is_some() {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES,
                "monitor_specials is not valid for movie libraries".to_string(),
            ));
        }
        if !is_anime_library
            && (settings.filler_policy.is_some()
                || settings.recap_policy.is_some()
                || settings.inter_season_movies.is_some()
                || settings.monitor_filler_movies.is_some())
        {
            return Err(AppError::validation_refused(crate::error_reasons::settings::ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY, "anime-specific settings require an anime library".to_string()));
        }
        if library.facet == MediaFacet::Movie && settings.use_season_folders.is_some() {
            return Err(AppError::validation_refused(crate::error_reasons::settings::SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES, "season folders are only valid for series and anime libraries".to_string()));
        }
        if library.facet == MediaFacet::Movie && settings.plexmatch_write_on_import.is_some() {
            return Err(AppError::validation_refused(crate::error_reasons::settings::PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES, "plexmatch_write_on_import is only valid for series and anime libraries"
                    .to_string()));
        }
        if let Some(value) = &settings.default_monitor_type {
            validate_default_monitor_type(&library.facet, value)?;
        }
        let default_title_tags =
            normalized_default_title_tags(settings.default_title_tags.clone().unwrap_or_default());
        self.require_defined_default_title_tags(&default_title_tags)
            .await?;
        let movie_availability = settings.movie_availability.clone().normalized()?;
        if library.facet != MediaFacet::Movie && !movie_availability.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::settings::MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY, "movie availability settings require a movie library".to_string()));
        }
        let movie_availability_before = if library.facet == MediaFacet::Movie {
            Some(self.movie_availability_policies().await?)
        } else {
            None
        };

        if let Some(profile_id) = settings
            .quality_profile_id
            .clone()
            .and_then(|profile_id| normalize_optional_string(Some(profile_id)))
        {
            self.validate_quality_profile_id(&profile_id).await?;
        }

        if settings.search_languages.is_some() {
            self.upsert_scoped_system_setting_json(
                crate::SEARCH_LANGUAGES_KEY,
                &library.id,
                &search_languages,
                Some(actor.id.clone()),
            )
            .await?;
        }

        if let Some(languages) = settings.required_audio_languages {
            let languages = normalize_required_audio_requirements(languages);
            if languages.is_empty() {
                self.delete_scoped_system_setting(REQUIRED_AUDIO_LANGUAGES_KEY, &library.id)
                    .await?;
            } else {
                self.upsert_scoped_system_setting_json(
                    REQUIRED_AUDIO_LANGUAGES_KEY,
                    &library.id,
                    &languages,
                    Some(actor.id.clone()),
                )
                .await?;
            }
        } else {
            self.delete_scoped_system_setting(REQUIRED_AUDIO_LANGUAGES_KEY, &library.id)
                .await?;
        }

        if let Some(languages) = preferred_audio_languages.filter(|languages| !languages.is_empty()) {
            self.upsert_scoped_system_setting_json(
                crate::PREFERRED_AUDIO_LANGUAGES_KEY,
                &library.id,
                &languages,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(crate::PREFERRED_AUDIO_LANGUAGES_KEY, &library.id)
                .await?;
        }

        if let Some(languages) = optional_audio_languages.filter(|languages| !languages.is_empty()) {
            self.upsert_scoped_system_setting_json(
                crate::OPTIONAL_AUDIO_LANGUAGES_KEY,
                &library.id,
                &languages,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(crate::OPTIONAL_AUDIO_LANGUAGES_KEY, &library.id)
                .await?;
        }

        if let Some(keep_searching) = settings.optional_audio_languages_keep_searching {
            self.upsert_scoped_system_setting_json(
                crate::OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY,
                &library.id,
                &keep_searching,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(
                crate::OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY,
                &library.id,
            )
            .await?;
        }

        if let Some(language) = metadata_language_override {
            self.upsert_scoped_system_setting_json(
                METADATA_LANGUAGE_KEY,
                &library.id,
                &language,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(METADATA_LANGUAGE_KEY, &library.id)
                .await?;
        }

        if matches!(library.facet, MediaFacet::Series | MediaFacet::Anime) {
            if let Some(value) = settings.use_season_folders {
                self.upsert_scoped_system_setting_json(
                    USE_SEASON_FOLDERS_KEY,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(USE_SEASON_FOLDERS_KEY, &library.id)
                    .await?;
            }
        }

        if let Some(value) = &settings.default_monitor_type {
            self.upsert_scoped_system_setting_json(
                DEFAULT_MONITOR_TYPE_KEY,
                &library.id,
                value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(DEFAULT_MONITOR_TYPE_KEY, &library.id)
                .await?;
        }
        if default_title_tags.is_empty() {
            self.delete_scoped_system_setting(DEFAULT_TITLE_TAGS_KEY, &library.id)
                .await?;
        } else {
            self.upsert_scoped_system_setting_json(
                DEFAULT_TITLE_TAGS_KEY,
                &library.id,
                &default_title_tags,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(profile_id) = normalize_optional_string(settings.quality_profile_id) {
            self.upsert_scoped_system_setting_json(
                QUALITY_PROFILE_ID_KEY,
                &library.id,
                &profile_id,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(QUALITY_PROFILE_ID_KEY, &library.id)
                .await?;
        }

        if let Some(profile_ids) = settings.request_quality_profile_ids {
            let normalized = normalize_request_quality_profile_ids(profile_ids);
            if normalized.is_empty() {
                self.delete_scoped_system_setting(REQUEST_QUALITY_PROFILE_IDS_KEY, &library.id)
                    .await?;
            } else {
                let profile_settings = self.load_quality_profile_settings().await?;
                let catalog_profile_ids = profile_settings
                    .profiles
                    .iter()
                    .map(|profile| profile.id.clone())
                    .collect::<HashSet<_>>();
                if let Some(missing_profile_id) = normalized
                    .iter()
                    .find(|profile_id| !catalog_profile_ids.contains(*profile_id))
                {
                    return Err(AppError::validation_refused(crate::error_reasons::settings::REQUEST_QUALITY_PROFILE_UNKNOWN, format!(
                        "unknown request quality profile {missing_profile_id}"
                    )));
                }
                self.upsert_scoped_system_setting_json(
                    REQUEST_QUALITY_PROFILE_IDS_KEY,
                    &library.id,
                    &normalized,
                    Some(actor.id.clone()),
                )
                .await?;
            }
        } else {
            self.delete_scoped_system_setting(REQUEST_QUALITY_PROFILE_IDS_KEY, &library.id)
                .await?;
        }

        if let Some(persona) = settings.scoring_persona {
            let persona = global_persona_as_setting(&persona).to_string();
            self.upsert_scoped_system_setting_json(
                SCORING_PERSONA_KEY,
                &library.id,
                &persona,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(SCORING_PERSONA_KEY, &library.id)
                .await?;
        }

        if let Some(key_name) = monitor_specials_key {
            if let Some(value) = settings.monitor_specials {
                self.upsert_scoped_system_setting_json(
                    key_name,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(key_name, &library.id)
                    .await?;
            }
        }

        if is_anime_library {
            if let Some(policy) = normalize_optional_string(settings.filler_policy) {
                self.upsert_scoped_system_setting_json(
                    ANIME_FILLER_POLICY_KEY,
                    &library.id,
                    &policy,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(ANIME_FILLER_POLICY_KEY, &library.id)
                    .await?;
            }

            if let Some(policy) = normalize_optional_string(settings.recap_policy) {
                self.upsert_scoped_system_setting_json(
                    ANIME_RECAP_POLICY_KEY,
                    &library.id,
                    &policy,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(ANIME_RECAP_POLICY_KEY, &library.id)
                    .await?;
            }

            if let Some(value) = settings.inter_season_movies {
                self.upsert_scoped_system_setting_json(
                    ANIME_INTER_SEASON_MOVIES_KEY,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(ANIME_INTER_SEASON_MOVIES_KEY, &library.id)
                    .await?;
            }

            if let Some(value) = settings.monitor_filler_movies {
                self.upsert_scoped_system_setting_json(
                    ANIME_MONITOR_FILLER_MOVIES_KEY,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(ANIME_MONITOR_FILLER_MOVIES_KEY, &library.id)
                    .await?;
            }
        }

        if let Some(value) = settings.nfo_write_on_import {
            self.upsert_scoped_system_setting_json(
                nfo_write_on_import_key(&library.facet),
                &library.id,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(nfo_write_on_import_key(&library.facet), &library.id)
                .await?;
        }

        if let Some(key_name) = plexmatch_write_on_import_key(&library.facet) {
            if let Some(value) = settings.plexmatch_write_on_import {
                self.upsert_scoped_system_setting_json(
                    key_name,
                    &library.id,
                    &value,
                    Some(actor.id.clone()),
                )
                .await?;
            } else {
                self.delete_scoped_system_setting(key_name, &library.id)
                    .await?;
            }
        }

        if let Some(value) = settings.import_mode {
            self.upsert_scoped_system_setting_json(
                IMPORT_MODE_KEY,
                &library.id,
                &value.as_str(),
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(IMPORT_MODE_KEY, &library.id)
                .await?;
        }

        if let Some(value) = settings.after_file_delete {
            self.upsert_scoped_system_setting_json(
                AFTER_FILE_DELETE_KEY,
                &library.id,
                &value.as_stored(),
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(AFTER_FILE_DELETE_KEY, &library.id)
                .await?;
        }

        if let Some(value) = settings.set_permissions_linux {
            self.upsert_scoped_system_setting_json(
                SET_PERMISSIONS_LINUX_KEY,
                &library.id,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(SET_PERMISSIONS_LINUX_KEY, &library.id)
                .await?;
        }

        if let Some(value) = normalize_chmod_setting(settings.file_chmod, FILE_CHMOD_KEY)? {
            self.upsert_scoped_system_setting_json(
                FILE_CHMOD_KEY,
                &library.id,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(FILE_CHMOD_KEY, &library.id)
                .await?;
        }

        if let Some(value) = normalize_chmod_setting(settings.folder_chmod, FOLDER_CHMOD_KEY)? {
            self.upsert_scoped_system_setting_json(
                FOLDER_CHMOD_KEY,
                &library.id,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(FOLDER_CHMOD_KEY, &library.id)
                .await?;
        }

        if let Some(value) = normalize_chown_group_setting(settings.chown_group)? {
            self.upsert_scoped_system_setting_json(
                CHOWN_GROUP_KEY,
                &library.id,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        } else {
            self.delete_scoped_system_setting(CHOWN_GROUP_KEY, &library.id)
                .await?;
        }

        // An omitted routing field keeps the stored override; only an
        // explicit null (or, for indexers, an empty list) clears it.
        match settings.indexer_routing {
            None => {}
            Some(Some(entries)) if !entries.is_empty() => {
                let payload = indexer_routing_payload(entries)?;
            self.upsert_scoped_system_setting_json(
                INDEXER_ROUTING_SETTINGS_KEY,
                &library.id,
                &serde_json::Value::Object(payload),
                Some(actor.id.clone()),
            )
            .await?;
            }
            Some(_) => {
                self.delete_scoped_system_setting(INDEXER_ROUTING_SETTINGS_KEY, &library.id)
                    .await?;
            }
        }

        match settings.download_client_routing {
            None => {}
            Some(Some(entries)) => {
                let entries = self
                    .complete_library_download_client_routing_entries(entries)
                    .await?;
                let payload = download_client_routing_payload(entries)?;
                self.upsert_scoped_system_setting_json(
                    DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                    &library.id,
                    &serde_json::Value::Object(payload),
                    Some(actor.id.clone()),
                )
                .await?;
                self.delete_scoped_system_setting(
                    LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
                    &library.id,
                )
                .await?;
            }
            Some(None) => {
                self.delete_scoped_system_setting(
                    DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                    &library.id,
                )
                .await?;
                self.delete_scoped_system_setting(
                    LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
                    &library.id,
                )
                .await?;
            }
        }

        let movie_availability_keys = if library.facet == MediaFacet::Movie {
            self.write_movie_availability_values(&library.id, &movie_availability, true, &actor.id)
                .await?
        } else {
            Vec::new()
        };

        let mut changed_keys = vec![
            REQUIRED_AUDIO_LANGUAGES_KEY.to_string(),
            crate::PREFERRED_AUDIO_LANGUAGES_KEY.to_string(),
            crate::OPTIONAL_AUDIO_LANGUAGES_KEY.to_string(),
            crate::OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY.to_string(),
            METADATA_LANGUAGE_KEY.to_string(),
            USE_SEASON_FOLDERS_KEY.to_string(),
            DEFAULT_MONITOR_TYPE_KEY.to_string(),
            DEFAULT_TITLE_TAGS_KEY.to_string(),
            QUALITY_PROFILE_ID_KEY.to_string(),
            REQUEST_QUALITY_PROFILE_IDS_KEY.to_string(),
            SCORING_PERSONA_KEY.to_string(),
            ANIME_FILLER_POLICY_KEY.to_string(),
            ANIME_RECAP_POLICY_KEY.to_string(),
            ANIME_MONITOR_SPECIALS_KEY.to_string(),
            crate::SERIES_MONITOR_SPECIALS_KEY.to_string(),
            ANIME_INTER_SEASON_MOVIES_KEY.to_string(),
            ANIME_MONITOR_FILLER_MOVIES_KEY.to_string(),
            nfo_write_on_import_key(&library.facet).to_string(),
            IMPORT_MODE_KEY.to_string(),
            AFTER_FILE_DELETE_KEY.to_string(),
            INDEXER_ROUTING_SETTINGS_KEY.to_string(),
            DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY.to_string(),
        ];
        if let Some(key_name) = plexmatch_write_on_import_key(&library.facet) {
            changed_keys.push(key_name.to_string());
        }
        changed_keys.extend(movie_availability_keys);

        self.refresh_download_client_category_admission_best_effort()
            .await;
        let updated_indexer_routing = self
            .resolve_indexer_routing(Some(&library.id), Some(library.facet.as_str()))
            .await;
        let canonical_routing = |plan: Option<IndexerRoutingPlan>| {
            plan.map_or_default(|plan| {
                plan.entries
                    .into_iter()
                    .map(|(indexer_id, entry)| {
                        let mut categories = entry.categories;
                        categories.sort();
                        categories.dedup();
                        (indexer_id, (entry.enabled, categories, entry.priority))
                    })
                    .collect::<HashMap<_, _>>()
            })
        };
        let previous_indexer_routing = canonical_routing(previous_indexer_routing);
        let updated_indexer_routing = canonical_routing(updated_indexer_routing);
        let changed_indexers = previous_indexer_routing
            .keys()
            .chain(updated_indexer_routing.keys())
            .filter(|indexer_id| {
                previous_indexer_routing.get(*indexer_id)
                    != updated_indexer_routing.get(*indexer_id)
            })
            .cloned()
            .collect::<HashSet<_>>();
        for indexer_id in changed_indexers {
            self.prune_indexer_search_learning_best_effort(
                &indexer_id,
                "library_indexer_routing_change",
            )
            .await;
        }
        if metadata_language_changed {
            self.queue_library_metadata_rehydration(&library.id).await?;
        }
        if let Some(before) = movie_availability_before {
            let after = self.movie_availability_policies().await?;
            self.queue_movie_release_market_refresh_where_changed(&before, &after)
                .await?;
        }

        self.emit_settings_saved(
            actor,
            "library_settings",
            Some(library.id.clone()),
            changed_keys,
        )
        .await;

        self.get_library_settings(actor, &library.id).await
    }
}
impl AppUseCase {
    pub async fn get_library_paths(&self, actor: &User) -> AppResult<LibraryPathsSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let movie_roots = self.root_folders_for_facet(&MediaFacet::Movie).await?;
        let series_roots = self.root_folders_for_facet(&MediaFacet::Series).await?;
        let anime_roots = self.root_folders_for_facet(&MediaFacet::Anime).await?;

        Ok(LibraryPathsSettings {
            movie_path: default_path_from_root_folders(&movie_roots),
            series_path: default_path_from_root_folders(&series_roots),
            anime_path: default_path_from_root_folders(&anime_roots),
        })
    }
}
