fn push_optional_mapping_id(
    ids: &mut Vec<(&'static str, String)>,
    source: &'static str,
    value: Option<i64>,
) {
    if let Some(value) = value
        && value > 0
    {
        ids.push((source, value.to_string()));
    }
}
fn non_empty_scope(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn record_download_client_feedback_categories(
    client_id: &str,
    categories: impl IntoIterator<Item = String>,
    admission_by_client: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
    feedback_by_client: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
) {
    for category in categories {
        let category = category.trim().to_string();
        if category.is_empty() {
            continue;
        }
        let normalized = crate::services::normalize_download_client_category(&category);
        if normalized.is_empty() {
            continue;
        }
        admission_by_client
            .entry(client_id.to_string())
            .or_default()
            .insert(normalized);
        feedback_by_client
            .entry(client_id.to_string())
            .or_default()
            .insert(category);
    }
}

fn record_configured_download_client_category(
    client_id: &str,
    enabled: bool,
    category: Option<String>,
    admission_by_client: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
    feedback_by_client: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
) {
    let Some(category) = category
        .map(|category| category.trim().to_string())
        .filter(|category| !category.is_empty())
    else {
        return;
    };
    let normalized = crate::services::normalize_download_client_category(&category);
    if normalized.is_empty() {
        return;
    }
    admission_by_client
        .entry(client_id.to_string())
        .or_default()
        .insert(normalized);
    if enabled {
        feedback_by_client
            .entry(client_id.to_string())
            .or_default()
            .insert(category);
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod download_client_feedback_category_tests {
    use super::*;

    #[test]
    fn inventory_combines_default_facet_and_library_routes_without_losing_spelling() {
        let mut admission = std::collections::HashMap::new();
        let mut feedback = std::collections::HashMap::new();

        record_download_client_feedback_categories(
            "qbit",
            [" Movies ".to_string()],
            &mut admission,
            &mut feedback,
        );
        record_download_client_feedback_categories(
            "qbit",
            ["TV / Anime".to_string()],
            &mut admission,
            &mut feedback,
        );
        record_download_client_feedback_categories(
            "qbit",
            ["Series-HD".to_string(), "movies".to_string()],
            &mut admission,
            &mut feedback,
        );
        record_download_client_feedback_categories(
            "other",
            ["Other Client".to_string()],
            &mut admission,
            &mut feedback,
        );

        assert_eq!(
            admission["qbit"],
            std::collections::HashSet::from([
                "movies".to_string(),
                "tv / anime".to_string(),
                "series-hd".to_string(),
            ])
        );
        assert_eq!(
            feedback["qbit"],
            std::collections::HashSet::from([
                "Movies".to_string(),
                "movies".to_string(),
                "TV / Anime".to_string(),
                "Series-HD".to_string(),
            ])
        );
        assert_eq!(
            feedback["other"],
            std::collections::HashSet::from(["Other Client".to_string()])
        );
    }

    #[test]
    fn disabled_configured_routes_remain_admissible_but_are_not_polled() {
        let mut admission = std::collections::HashMap::new();
        let mut feedback = std::collections::HashMap::new();

        record_configured_download_client_category(
            "qbit",
            false,
            Some(" Disabled Route ".to_string()),
            &mut admission,
            &mut feedback,
        );
        record_configured_download_client_category(
            "qbit",
            true,
            Some("Enabled Route".to_string()),
            &mut admission,
            &mut feedback,
        );

        assert_eq!(
            admission["qbit"],
            std::collections::HashSet::from([
                "disabled route".to_string(),
                "enabled route".to_string(),
            ])
        );
        assert_eq!(
            feedback["qbit"],
            std::collections::HashSet::from(["Enabled Route".to_string()])
        );
    }
}

impl AppUseCase {
    async fn read_download_client_routing_value(
        &self,
        scope_id: &str,
    ) -> AppResult<Option<String>> {
        if let Some(value) = self
            .read_setting_string_value(DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY, Some(scope_id))
            .await?
        {
            return Ok(Some(value));
        }

        self.read_setting_string_value(LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY, Some(scope_id))
            .await
    }
}
impl AppUseCase {
    async fn read_explicit_download_client_routing_value(
        &self,
        scope_id: &str,
    ) -> AppResult<Option<String>> {
        if let Some(value) = self
            .read_setting_string_value_explicit(
                DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                Some(scope_id),
            )
            .await?
        {
            return Ok(Some(value));
        }

        self.read_setting_string_value_explicit(
            LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
            Some(scope_id),
        )
        .await
    }
}
impl AppUseCase {
    /// Returns `Some(entry)` when the persisted JSON has an entry for this
    /// client in this scope, else `None`. Callers are responsible for applying
    /// the canonical default — the explicit fallback site — so the read path
    /// stays a thin lookup over normalized data. Legacy installs converge via
    /// the startup `normalize_routing_settings` pass.
    pub(crate) async fn read_download_client_routing_entry(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
        client_id: &str,
    ) -> AppResult<Option<DownloadClientRoutingEntry>> {
        let client_id = client_id.trim();
        if client_id.is_empty() {
            return Ok(None);
        }

        if let Some(library_id) = library_id.map(str::trim).filter(|value| !value.is_empty())
            && let Some(raw_json) = self
                .read_explicit_download_client_routing_value(library_id)
                .await?
            && let Some(routing_map) = parse_download_client_routing_map(&raw_json)
        {
            if let Some(config) = routing_map.get(client_id) {
                return Ok(Some(parse_download_client_routing_entry(config)));
            }

            let mut disabled_entry = default_download_client_routing_entry();
            disabled_entry.enabled = false;
            return Ok(Some(disabled_entry));
        }

        let scope_id = facet.as_str();

        let Some(raw_json) = self.read_download_client_routing_value(scope_id).await? else {
            return Ok(None);
        };

        let Some(routing_map) = parse_download_client_routing_map(&raw_json) else {
            return Ok(None);
        };

        Ok(routing_map
            .get(client_id)
            .map(parse_download_client_routing_entry))
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "title catalog listing mirrors the user-visible filter, sort, pagination, and projection surface"
    )]
    pub async fn list_titles(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        query: Option<String>,
        mut filter: crate::TitleCatalogFilter,
        mut sort: crate::TitleCatalogSort,
        limit: usize,
        offset: usize,
        projection: crate::TitleListProjection,
        aggregates: crate::TitleCatalogAggregates,
    ) -> AppResult<crate::TitleCatalogResult> {
        let mut library_ids = self
            .authorized_library_ids(actor, facet.clone(), scryer_domain::LibraryPermission::View)
            .await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id));
        }
        if sort.key == crate::TitleCatalogSortKey::Profile && sort.profile_names.is_none() {
            sort.profile_names = Some(self.title_catalog_profile_names(&library_ids).await?);
        }
        if sort.key == crate::TitleCatalogSortKey::Episodes && sort.episodes_aired_through.is_none()
        {
            sort.episodes_aired_through = Some(self.runtime.environment.now().date_naive());
        }
        self.prepare_title_catalog_filter(&mut filter, &library_ids)
            .await?;
        self.services
            .catalog
            .titles
            .list_for_libraries_catalog(
                facet,
                &library_ids,
                query,
                filter,
                sort,
                limit,
                offset,
                projection,
                aggregates,
            )
            .await
    }

    /// Fills in what a catalog filter's conditions need from the application
    /// before a store reads them: the clock's date for relative conditions,
    /// and each scope's effective quality profile for a profile condition.
    pub(crate) async fn prepare_title_catalog_filter(
        &self,
        filter: &mut crate::TitleCatalogFilter,
        library_ids: &[String],
    ) -> AppResult<()> {
        filter
            .conditions
            .stamp_today(self.runtime.environment.now());
        if filter.conditions.quality_profile_ids.is_none()
            && filter
                .conditions
                .values
                .iter()
                .any(|condition| condition.field == crate::TitleCatalogValueField::QualityProfile)
        {
            filter.conditions.quality_profile_ids =
                Some(self.title_catalog_profile_ids(library_ids).await?);
        }
        Ok(())
    }

    pub async fn title_catalog_filter_options(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        root_folder_ids: Vec<String>,
    ) -> AppResult<crate::TitleCatalogFilterOptions> {
        let mut library_ids = self
            .authorized_library_ids(actor, facet.clone(), scryer_domain::LibraryPermission::View)
            .await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id));
        }

        self.services
            .catalog
            .titles
            .title_catalog_filter_options(facet, &library_ids, &root_folder_ids)
            .await
    }

    /// The libraries whose titles a filter's option lists read: those the
    /// actor may view in scope, narrowed to `requested_library_ids` when any
    /// are named, each with its facet. A facet the instance has turned off
    /// offers no options; the setting is read once per request.
    async fn title_catalog_option_libraries(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
    ) -> AppResult<Vec<(String, Option<MediaFacet>)>> {
        let permissions = self.library_permission_context(actor, facet.clone()).await?;
        let disabled_facets = self.disabled_facets().await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        let facet_by_library_id = permissions
            .libraries
            .iter()
            .map(|library| (library.id.as_str(), library.facet.clone()))
            .collect::<HashMap<_, _>>();
        let library_facet = |library_id: &str| {
            facet_by_library_id.get(library_id).cloned().or_else(|| {
                crate::facet_definitions()
                    .iter()
                    .map(|definition| definition.facet.clone())
                    .find(|facet| {
                        scryer_domain::default_library_id_for_facet(facet) == library_id
                    })
            })
        };
        Ok(permissions
            .library_ids(scryer_domain::LibraryPermission::View)
            .into_iter()
            .filter(|library_id| {
                requested_library_ids.is_empty() || requested_library_ids.contains(library_id)
            })
            .map(|library_id| {
                let facet = library_facet(&library_id);
                (library_id, facet)
            })
            .filter(|(_, facet)| {
                facet
                    .as_ref()
                    .is_none_or(|facet| !disabled_facets.contains(facet))
            })
            .collect())
    }

    /// The distinct stored values of `field` across the titles the actor may
    /// view in scope, for a filter picker.
    pub async fn title_catalog_value_options(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        root_folder_ids: Vec<String>,
        field: crate::TitleCatalogValueField,
    ) -> AppResult<Vec<String>> {
        if field == crate::TitleCatalogValueField::QualityProfile {
            // Profiles are listed with their names by
            // `title_catalog_quality_profile_options`.
            return Ok(Vec::new());
        }
        let library_ids = self
            .title_catalog_option_libraries(actor, facet.clone(), requested_library_ids)
            .await?
            .into_iter()
            .map(|(library_id, _)| library_id)
            .collect::<Vec<_>>();
        self.services
            .catalog
            .titles
            .title_catalog_value_options(facet, &library_ids, &root_folder_ids, field)
            .await
    }

    /// The quality profiles the titles the actor may view in scope can
    /// resolve to, as `(id, name)` sorted by name: the choices of the
    /// catalog's quality profile filter. Needs only view access to a library,
    /// unlike the quality profile settings. A facet's default profile is a
    /// choice only when a library of that facet is in scope.
    pub async fn title_catalog_quality_profile_options(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
    ) -> AppResult<Vec<(String, String)>> {
        let libraries = self
            .title_catalog_option_libraries(actor, facet.clone(), requested_library_ids)
            .await?;
        if libraries.is_empty() {
            return Ok(Vec::new());
        }
        let mut facets = Vec::new();
        for library_facet in libraries.iter().filter_map(|(_, facet)| facet.clone()) {
            if !facets.contains(&library_facet) {
                facets.push(library_facet);
            }
        }
        let library_ids = libraries
            .into_iter()
            .map(|(library_id, _)| library_id)
            .collect::<Vec<_>>();
        let override_ids = self
            .services
            .catalog
            .titles
            .title_catalog_value_options(
                facet,
                &library_ids,
                &[],
                crate::TitleCatalogValueField::QualityProfile,
            )
            .await?;
        self.title_catalog_profile_choices(&library_ids, &facets, &override_ids)
            .await
    }

    pub async fn list_titles_unpaged(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        let mut library_ids = self
            .authorized_library_ids(actor, facet.clone(), scryer_domain::LibraryPermission::View)
            .await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id));
        }
        self.services
            .catalog
            .titles
            .list_for_libraries(facet, &library_ids, query)
            .await
    }
}
impl AppUseCase {
    pub async fn list_titles_without_external_ids(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        let mut library_ids = self
            .authorized_library_ids(actor, facet.clone(), scryer_domain::LibraryPermission::View)
            .await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id));
        }
        self.services
            .catalog
            .titles
            .list_for_libraries_without_external_ids(facet, &library_ids, query)
            .await
    }
}
impl AppUseCase {
    pub async fn list_titles_by_external_ids(
        &self,
        actor: &User,
        source: &str,
        values: &[String],
    ) -> AppResult<Vec<Title>> {
        let normalized_source = source.trim();
        if normalized_source.is_empty() {
            return Ok(Vec::new());
        }

        let mut seen = HashSet::new();
        let mut normalized_values = Vec::new();
        for value in values {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                continue;
            }
            if seen.insert(trimmed.to_string()) {
                normalized_values.push(trimmed.to_string());
            }
        }

        if normalized_values.is_empty() {
            return Ok(Vec::new());
        }

        let titles = self
            .services
            .catalog
            .titles
            .list_by_external_ids(normalized_source, &normalized_values)
            .await?;
        let library_ids = self
            .authorized_library_ids(actor, None, scryer_domain::LibraryPermission::View)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        Ok(titles
            .into_iter()
            .filter(|title| library_ids.contains(&title.library_id))
            .collect())
    }
}
impl AppUseCase {
    pub async fn list_cutoff_unmet_titles(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
    ) -> AppResult<Vec<CutoffUnmetItem>> {
        // Upgrade targets are acquisition state, reserved for actors with
        // privileged library access.
        let mut library_ids = self
            .require_privileged_library_ids(actor, facet.clone())
            .await?;
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .map(str::to_owned)
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id));
        }
        self.compute_cutoff_unmet_items(facet, Some(library_ids))
            .await
    }

    /// Actor-less core of the cutoff-unmet derivation: scopes
    /// whose primary file sits strictly below the effective profile cutoff.
    /// The convergence cursor derives upgrade targets from every library
    /// (`library_filter: None`); the API path passes the actor's authorized
    /// subset.
    /// Every monitored title in scope, paired with the quality profile that
    /// governs it.
    ///
    /// Profile resolution is a four-level fallback (title tag, category
    /// override, global setting, built-in default) plus a name-equality retry;
    /// the two cutoff sweeps both need it and must not answer differently.
    pub(crate) async fn titles_with_profiles_for_search(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<(scryer_domain::Title, std::sync::Arc<QualityProfile>)>> {
        let titles = if let Some(title_id) = title_id {
            self.services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .filter(|title| {
                    library_ids.contains(&title.library_id)
                        && facet.as_ref().is_none_or(|facet| facet == &title.facet)
                })
                .into_iter()
                .collect()
        } else {
            if library_ids.is_empty() {
                return Ok(Vec::new());
            }
            // The library-wide load reads only what the two cutoff sweeps and
            // profile resolution use.
            self.services
                .catalog
                .titles
                .list_with_projection(
                    facet,
                    Some(library_ids),
                    None,
                    crate::TitleListProjection {
                        include_external_ids: false,
                        include_canonical_tags: true,
                        row: CUTOFF_SWEEP_TITLE_ROW,
                    },
                )
                .await?
        };
        self.attach_search_profiles(titles, !respect_title_monitoring && title_id.is_some())
            .await
    }

    /// The monitored titles among `ids` in `library_ids`, each with its
    /// resolved quality profile: [`Self::titles_with_profiles_for_search`] for
    /// a known set of titles. One bind-safe batched read; an id that names no
    /// title is simply absent.
    pub(crate) async fn titles_with_profiles_for_ids(
        &self,
        ids: &[String],
        library_ids: &[String],
    ) -> AppResult<Vec<(scryer_domain::Title, std::sync::Arc<QualityProfile>)>> {
        if ids.is_empty() || library_ids.is_empty() {
            return Ok(Vec::new());
        }
        let library_ids: HashSet<&str> = library_ids.iter().map(String::as_str).collect();
        // The same narrow row the library-wide load reads.
        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(
                ids,
                crate::TitleListProjection {
                    include_external_ids: false,
                    include_canonical_tags: true,
                    row: CUTOFF_SWEEP_TITLE_ROW,
                },
            )
            .await?
            .into_iter()
            .filter(|title| library_ids.contains(title.library_id.as_str()))
            .collect();
        self.attach_search_profiles(titles, false).await
    }

    async fn attach_search_profiles(
        &self,
        titles: Vec<scryer_domain::Title>,
        include_unmonitored: bool,
    ) -> AppResult<Vec<(scryer_domain::Title, std::sync::Arc<QualityProfile>)>> {
        let monitored: Vec<scryer_domain::Title> = titles
            .into_iter()
            .filter(|title| title.monitored || include_unmonitored)
            .collect();
        if monitored.is_empty() {
            return Ok(Vec::new());
        }

        let profile_settings = self.load_quality_profile_settings().await?;
        let global_profile_id = Some(profile_settings.global_profile_id.as_str());
        let profile_map: HashMap<&str, &QualityProfile> = profile_settings
            .profiles
            .iter()
            .map(|profile| (profile.id.as_str(), profile))
            .collect();
        let default_profile = crate::builtin_default_quality_profile();
        // Thousands of titles share a handful of profiles: each distinct
        // resolution is cloned once and shared.
        let mut resolved: HashMap<Option<String>, std::sync::Arc<QualityProfile>> = HashMap::new();

        Ok(monitored
            .into_iter()
            .map(|title| {
                let title_profile_id = title.options.quality_profile_id.as_deref();
                let category_profile_id = profile_settings
                    .category_selections
                    .iter()
                    .find(|selection| selection.facet == title.facet)
                    .and_then(|selection| selection.override_profile_id.as_deref());
                let resolved_profile_id = crate::resolve_profile_id_for_title(
                    title_profile_id,
                    None,
                    category_profile_id,
                    global_profile_id,
                );
                let profile = resolved
                    .entry(resolved_profile_id.clone())
                    .or_insert_with(|| {
                        std::sync::Arc::new(
                            resolved_profile_id
                                .as_deref()
                                .and_then(|profile_id| {
                                    profile_map.get(profile_id).copied().or_else(|| {
                                        profile_settings.profiles.iter().find(|profile| {
                                            crate::settings::runtime::quality_profile_ids_equal(
                                                &profile.id,
                                                profile_id,
                                            )
                                        })
                                    })
                                })
                                .unwrap_or(&default_profile)
                                .clone(),
                        )
                    })
                    .clone();
                (title, profile)
            })
            .collect())
    }

    pub(crate) async fn compute_cutoff_unmet_items(
        &self,
        facet: Option<MediaFacet>,
        library_filter: Option<Vec<String>>,
    ) -> AppResult<Vec<CutoffUnmetItem>> {
        self.compute_cutoff_unmet_items_for_title(facet, library_filter, None)
            .await
    }

    pub(crate) async fn compute_cutoff_unmet_items_for_title(
        &self,
        facet: Option<MediaFacet>,
        library_filter: Option<Vec<String>>,
        title_id: Option<&str>,
    ) -> AppResult<Vec<CutoffUnmetItem>> {
        self.compute_cutoff_unmet_items_for_search(facet, library_filter, title_id, true, true)
            .await
    }

    /// Scopes whose primary file sits below its quality profile's cutoff.
    /// With `include_added_profiles`, each added quality profile's files are
    /// measured against that profile's cutoff too; without it only the main
    /// profile's are, and nothing more is read.
    pub(crate) async fn compute_cutoff_unmet_items_for_search(
        &self,
        facet: Option<MediaFacet>,
        library_filter: Option<Vec<String>>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        include_added_profiles: bool,
    ) -> AppResult<Vec<CutoffUnmetItem>> {
        let mut libraries = self.services.catalog.libraries.list(facet.clone()).await?;
        if let Some(filter) = library_filter {
            let allowed: HashSet<String> = filter.into_iter().collect();
            libraries.retain(|library| allowed.contains(&library.id));
        }
        let library_name_by_id = libraries
            .iter()
            .map(|library| (library.id.clone(), library.name.clone()))
            .collect::<HashMap<_, _>>();
        let library_slug_by_id = libraries
            .iter()
            .map(|library| (library.id.clone(), library.slug.clone()))
            .collect::<HashMap<_, _>>();
        let library_ids = libraries
            .iter()
            .map(|library| library.id.clone())
            .collect::<Vec<_>>();
        let monitored_titles = self
            .titles_with_profiles_for_search(
                facet,
                &library_ids,
                title_id,
                respect_title_monitoring,
            )
            .await?;
        if monitored_titles.is_empty() {
            return Ok(Vec::new());
        }

        let title_ids = monitored_titles
            .iter()
            .map(|(title, _)| title.id.clone())
            .collect::<Vec<_>>();
        let quality_summaries = self
            .services
            .library
            .media_files
            .list_cutoff_unmet_quality_summaries(&title_ids)
            .await?;

        // A profile without a quality-tier gate ignores the tier cutoff; its
        // titles are nominated by the format-score cutoff sweep instead.
        fn tier_cutoff(profile: &QualityProfile) -> Option<(Vec<String>, String)> {
            if !profile.criteria.allow_upgrades || !profile.criteria.tier_cutoff_applies() {
                return None;
            }
            let normalized_cutoff_tier = profile.criteria.search_cutoff_tier()?;
            Some((profile.criteria.quality_tiers.clone(), normalized_cutoff_tier))
        }

        let mut title_map = HashMap::new();
        let mut cutoff_profile_map = HashMap::new();
        let main = scryer_domain::ProfileSlot::main();
        for (title, profile) in monitored_titles {
            if let Some(cutoff) = tier_cutoff(&profile) {
                cutoff_profile_map.insert((title.id.clone(), main.clone()), cutoff);
            }
            title_map.insert(title.id.clone(), title);
        }
        // Each added quality profile's files are measured against that
        // profile's own cutoff. One batched read of the titles' profiles, and
        // one of the profile catalog, only when an added profile holds files.
        let mut added_title_ids = quality_summaries
            .iter()
            .filter(|summary| {
                include_added_profiles
                    && !summary.profile_slot.is_main()
                    && title_map.contains_key(summary.title_id.as_str())
            })
            .map(|summary| summary.title_id.clone())
            .collect::<Vec<_>>();
        added_title_ids.sort();
        added_title_ids.dedup();
        // A failed read of the titles' profiles leaves the added profiles
        // out of this pass; main's items stand.
        let slots_by_title = if added_title_ids.is_empty() {
            HashMap::new()
        } else {
            match self
                .services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(&added_title_ids)
                .await
            {
                Ok(slots_by_title) => slots_by_title,
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "added quality profiles could not be read; their files are left out of this cutoff pass"
                    );
                    HashMap::new()
                }
            }
        };
        if !slots_by_title.is_empty() {
            let catalog = self.load_quality_profiles().await?;
            for (title_id, slots) in slots_by_title {
                for slot in slots {
                    let scryer_domain::EffectiveProfileSlot::Added {
                        profile_slot,
                        quality_profile_id,
                        ..
                    } = slot
                    else {
                        continue;
                    };
                    if let Some(cutoff) =
                        crate::settings::runtime::quality_profile_by_id(&catalog, &quality_profile_id)?
                            .and_then(tier_cutoff)
                    {
                        cutoff_profile_map.insert((title_id.clone(), profile_slot), cutoff);
                    }
                }
            }
        }

        let mut items = Vec::new();
        for summary in quality_summaries {
            let Some(title) = title_map.get(summary.title_id.as_str()) else {
                continue;
            };
            let Some((quality_tiers, normalized_cutoff_tier)) =
                cutoff_profile_map.get(&(summary.title_id.clone(), summary.profile_slot.clone()))
            else {
                continue;
            };

            if summary.episode_id.is_none() && crate::facet_definition(&title.facet).has_episodes {
                continue;
            }

            let Some(normalized_current_tier) =
                crate::quality_profile::normalize_quality_tier(Some(summary.quality_tier.as_str()))
            else {
                continue;
            };

            if !quality_tiers
                .iter()
                .any(|tier| tier == &normalized_current_tier)
            {
                continue;
            }

            if crate::quality_profile::quality_meets_or_exceeds_cutoff(
                normalized_current_tier.as_str(),
                normalized_cutoff_tier.as_str(),
                quality_tiers,
            ) {
                continue;
            }

            items.push(CutoffUnmetItem {
                title_id: title.id.clone(),
                title_name: title.name.clone(),
                title_slug: title.slug.clone(),
                title_facet: title.facet.clone(),
                library_id: title.library_id.clone(),
                library_name: library_name_by_id.get(&title.library_id).cloned(),
                library_slug: library_slug_by_id.get(&title.library_id).cloned(),
                episode_id: summary.episode_id,
                season_number: summary.season_number,
                episode_number: summary.episode_number,
                current_tier: normalized_current_tier,
                target_tier: normalized_cutoff_tier.clone(),
                min_availability: title.min_availability.clone(),
                first_aired: title.first_aired.clone(),
                digital_release_date: title.digital_release_date.clone(),
                metadata_fetched: title.metadata_fetched_at.is_some(),
                movie_release_dates: title.movie_release_dates.clone(),
                profile_slot: summary.profile_slot,
            });
        }

        fn parse_episode_sort_number(value: Option<&str>) -> i64 {
            value
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .and_then(|value| {
                    let digits = value
                        .chars()
                        .filter(|ch| ch.is_ascii_digit())
                        .collect::<String>();
                    if digits.is_empty() {
                        None
                    } else {
                        digits.parse::<i64>().ok()
                    }
                })
                .unwrap_or(i64::MAX)
        }

        items.sort_by(|left, right| {
            left.title_name
                .to_ascii_lowercase()
                .cmp(&right.title_name.to_ascii_lowercase())
                .then_with(|| {
                    parse_episode_sort_number(left.season_number.as_deref())
                        .cmp(&parse_episode_sort_number(right.season_number.as_deref()))
                })
                .then_with(|| {
                    parse_episode_sort_number(left.episode_number.as_deref())
                        .cmp(&parse_episode_sort_number(right.episode_number.as_deref()))
                })
        });

        Ok(items)
    }
}
impl AppUseCase {
    /// Bounded view: one page of cutoff-unmet targets plus the full count.
    /// `limit == 0` returns just the total with no items.
    ///
    /// Answers what [`Self::list_cutoff_unmet_titles`] sliced would, from the
    /// instance-wide item set kept per projection generation: the actor's
    /// library scope, the facet and the requested libraries are applied to
    /// those rows, which are already in listing order. Library names are read
    /// per request, as before, so a renamed library never waits on the cache.
    pub async fn list_cutoff_unmet_titles_page(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        limit: usize,
        offset: usize,
    ) -> AppResult<CutoffUnmetPage> {
        let mut library_ids = self
            .require_privileged_library_ids(actor, facet.clone())
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let requested_library_ids = requested_library_ids
            .as_ref()
            .map_or_default(|requested| {
                requested
                    .iter()
                    .map(|library_id| library_id.trim())
                    .filter(|library_id| !library_id.is_empty())
                    .collect::<HashSet<_>>()
            });
        if !requested_library_ids.is_empty() {
            library_ids.retain(|library_id| requested_library_ids.contains(library_id.as_str()));
        }
        let libraries = self
            .services
            .catalog
            .libraries
            .list(facet.clone())
            .await?
            .into_iter()
            .filter(|library| library_ids.contains(&library.id))
            .map(|library| (library.id, (library.name, library.slug)))
            .collect::<HashMap<_, _>>();
        if libraries.is_empty() {
            return Ok(CutoffUnmetPage {
                items: Vec::new(),
                total: 0,
            });
        }

        let all = self.current_cutoff_unmet_items().await?;
        let in_scope = |item: &&CutoffUnmetItem| {
            libraries.contains_key(&item.library_id)
                && facet
                    .as_ref()
                    .is_none_or(|facet| facet == &item.title_facet)
        };
        let total = all.iter().filter(in_scope).count();
        let items = all
            .iter()
            .filter(in_scope)
            .skip(offset)
            .take(limit)
            .map(|item| {
                let mut item = item.clone();
                if let Some((name, slug)) = libraries.get(&item.library_id) {
                    item.library_name = Some(name.clone());
                    item.library_slug = Some(slug.clone());
                }
                item
            })
            .collect();
        Ok(CutoffUnmetPage { items, total })
    }

    /// One page of cutoff-unmet targets plus per-item convergence progress. The page's convergence is derived in one batched coverage round-trip,
    /// so the Upgrades table shows the same convergence state as the derived
    /// Missing/Upgrades views.
    pub async fn list_cutoff_unmet_titles_page_with_convergence(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        requested_library_ids: Option<Vec<String>>,
        limit: usize,
        offset: usize,
    ) -> AppResult<(Vec<(CutoffUnmetItem, crate::WantedViewConvergence)>, usize)> {
        let page = self
            .list_cutoff_unmet_titles_page(actor, facet, requested_library_ids, limit, offset)
            .await?;
        let total = page.total;

        let scopes: Vec<crate::PageConvergenceScope> = page
            .items
            .iter()
            .filter_map(|item| {
                let scope = crate::contracts::SubmissionScope::from_persisted(
                    &item.title_id,
                    item.episode_id.clone(),
                    None,
                    None,
                    None,
                );
                crate::acquisition::convergence::convergence_scope_key(&scope, &item.title_id)
                    .map(|key| crate::PageConvergenceScope {
                        title_id: item.title_id.clone(),
                        scope_key: item.profile_slot.scope_key(&key),
                        profile_slot: item.profile_slot.clone(),
                        episode_id: item.episode_id.clone(),
                    })
            })
            .collect();
        let convergence = self.page_convergence_by_scope_key(&scopes).await;

        let items = page
            .items
            .into_iter()
            .map(|item| {
                let scope = crate::contracts::SubmissionScope::from_persisted(
                    &item.title_id,
                    item.episode_id.clone(),
                    None,
                    None,
                    None,
                );
                let convergence =
                    crate::acquisition::convergence::convergence_scope_key(&scope, &item.title_id)
                        .and_then(|key| {
                            convergence.get(&item.profile_slot.scope_key(&key)).copied()
                        })
                        .unwrap_or(crate::WantedViewConvergence {
                            state: crate::WantedConvergenceState::Converged,
                            indexers_covered: 0,
                            indexers_routed: 0,
                        });
                (item, convergence)
            })
            .collect();
        Ok((items, total))
    }
}
impl AppUseCase {
    pub(crate) async fn default_media_root_for_title(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<String> {
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await?;

        root_folders
            .iter()
            .find(|entry| entry.is_default)
            .or_else(|| root_folders.first())
            .map(|entry| entry.path.clone())
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::CatalogReason::RootRequired,
                    "title library must have at least one root folder",
                )
            })
    }
}
impl AppUseCase {
    pub async fn add_title_with_outcome(
        &self,
        actor: &User,
        request: NewTitle,
    ) -> AppResult<AddTitleOutcome> {
        let library_id = scryer_domain::default_library_id_for_facet(&request.facet);
        self.add_title_with_outcome_in_library(actor, request, library_id)
            .await
    }
}
impl AppUseCase {
    pub async fn add_title_with_outcome_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
    ) -> AppResult<AddTitleOutcome> {
        self.add_title_with_options_patch_outcome_in_library(
            actor,
            request,
            library_id,
            TitleOptionsPatch::default(),
        )
        .await
    }

    pub async fn add_title_with_options_patch_outcome_in_library(
        &self,
        actor: &User,
        mut request: NewTitle,
        library_id: String,
        options_patch: TitleOptionsPatch,
    ) -> AppResult<AddTitleOutcome> {
        // A facet turned off for the instance is frozen: its existing titles
        // stay, but no new ones are added to it.
        self.ensure_facet_enabled(&request.facet, "Adding a title")
            .await?;
        self.apply_library_default_monitor_type(&mut request, &library_id)
            .await?;
        self.apply_library_default_title_tags(&mut request, &library_id)
            .await?;
        // Creation is the third door into a title's labels, alongside the
        // label patch and the whole `updateTitle` write, and it is gated
        // exactly like them: a title may not be born carrying a label the
        // registry does not define.
        //
        // The gate sits here rather than at the shared `new_title_for_library`
        // chokepoint on purpose. This is the operator-facing creation path
        // (`addTitle` and `addTitleAndQueueDownload`); library scans, pending
        // imports, and media-request approvals reach titles by other routes and
        // carry only labels already narrowed to the registry, so gating them would add a registry
        // read to every scan for no reachable case.
        let registry_guard = TITLE_TAG_REGISTRY_MUTATION.lock().await;
        self.require_registered_title_tags(&crate::helpers::normalize_tags(&request.tags))
            .await?;
        let created = self
            .create_title_without_hydration_with_options_patch_in_library(
                actor,
                request,
                library_id,
                options_patch,
            )
            .await?;
        drop(registry_guard);
        self.finish_add_title_with_outcome(created).await
    }

    /// Gives a new title that names no monitor type the library's default
    /// monitoring. A title the add reuses keeps its own tags, since the store
    /// returns the existing row rather than this one.
    pub(crate) async fn apply_library_default_monitor_type(
        &self,
        request: &mut NewTitle,
        library_id: &str,
    ) -> AppResult<()> {
        if request.options.monitor_type.is_none()
            && let Some(monitor_type) = self
                .new_title_default_monitor_type_code(library_id, &request.facet)
                .await?
        {
            request.options.monitor_type = MonitorType::from_requested_code(&monitor_type);
        }
        Ok(())
    }

    /// Gives a new title the library's default tags. A label the registry no
    /// longer defines is left out, so a default that went stale never blocks
    /// an add. A title the add reuses keeps its own tags, as above.
    pub(crate) async fn apply_library_default_title_tags(
        &self,
        request: &mut NewTitle,
        library_id: &str,
    ) -> AppResult<()> {
        let labels = self.library_default_title_tags(library_id).await?;
        if labels.is_empty() {
            return Ok(());
        }
        let undefined = self.undefined_title_tag_labels(&labels).await?;
        for label in labels {
            if crate::is_reserved_title_tag(&label) || undefined.contains(&label) {
                continue;
            }
            if !request
                .tags
                .iter()
                .any(|tag| tag.trim().eq_ignore_ascii_case(&label))
            {
                request.tags.push(label);
            }
        }
        Ok(())
    }

    pub(crate) async fn add_title_and_bind_pending_import_with_outcome_in_library(
        &self,
        actor: &User,
        mut request: NewTitle,
        library_id: String,
        pending_import_id: &str,
    ) -> AppResult<AddTitleOutcome> {
        // Adding through a pending import is still adding a title, so a
        // facet turned off for the instance refuses it like any other add.
        self.ensure_facet_enabled(&request.facet, "Adding a title")
            .await?;
        self.apply_library_default_monitor_type(&mut request, &library_id)
            .await?;
        self.apply_library_default_title_tags(&mut request, &library_id)
            .await?;
        let created = self
            .create_title_without_hydration_and_bind_pending_import_in_library(
                actor,
                request,
                library_id,
                pending_import_id,
            )
            .await?;
        if created.reused_existing {
            return Ok(AddTitleOutcome {
                title: created.title,
                metadata_hydration_state: AddTitleHydrationState::NotRequired,
                reused_existing_title: true,
            });
        }
        self.finish_add_title_with_outcome(created).await
    }

    pub(crate) async fn finish_add_title_with_outcome(
        &self,
        created: CreateTitleOutcome,
    ) -> AppResult<AddTitleOutcome> {
        self.notify_title_image_wakes(&created.title);

        let metadata_hydration_state = if created.title.metadata_fetched_at.is_some() {
            AddTitleHydrationState::Complete
        } else if if crate::facet_definition(&created.title.facet).metadata_entity
            == crate::MetadataEntity::Movie
        {
            movie_title_ref(&created.title).is_some()
        } else {
            series_title_ref(&created.title).is_some()
        } {
            if created.reused_existing {
                self.services
                    .catalog
                    .titles
                    .mark_title_metadata_hydration_due_now(&created.title.id)
                    .await?;
            }
            self.runtime.catalog.title_hydration_wake.notify_one();
            AddTitleHydrationState::Pending
        } else {
            self.services
                .catalog
                .titles
                .clear_title_metadata_hydration_retry_state(&created.title.id)
                .await?;
            AddTitleHydrationState::NotRequired
        };

        Ok(AddTitleOutcome {
            title: created.title,
            metadata_hydration_state,
            reused_existing_title: created.reused_existing,
        })
    }
}
impl AppUseCase {
    pub async fn add_title(&self, actor: &User, request: NewTitle) -> AppResult<Title> {
        Ok(self.add_title_with_outcome(actor, request).await?.title)
    }
}
impl AppUseCase {
    fn notify_title_image_wakes(&self, title: &Title) {
        if title
            .poster_url
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            self.runtime.catalog.poster_wake.notify_one();
        }
        if title
            .background_url
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            self.runtime.catalog.fanart_wake.notify_one();
        }
    }
}
impl AppUseCase {
    pub(crate) async fn find_blocking_download_submissions(
        &self,
        title: &Title,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<Vec<SubmissionScopeConflict>> {
        let submissions = self
            .services
            .workflow
            .download_submissions
            .list_for_title(&title.id)
            .await?;
        if submissions.is_empty() {
            return Ok(Vec::new());
        }

        let snapshot = self
            .services
            .integrations
            .download_client
            .list_snapshot_outcome_excluding_client_types(100, &[])
            .await?;

        self.find_blocking_download_submissions_from_snapshot(
            title,
            scope,
            profile_slot,
            &submissions,
            &snapshot,
        )
        .await
    }

    pub(crate) async fn find_blocking_download_submissions_from_snapshot(
        &self,
        title: &Title,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
        submissions: &[DownloadSubmission],
        snapshot: &DownloadClientSnapshotOutcome,
    ) -> AppResult<Vec<SubmissionScopeConflict>> {
        if submissions.is_empty() {
            return Ok(Vec::new());
        }

        let episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await?;

        Self::find_blocking_download_submissions_in_state(
            title,
            scope,
            profile_slot,
            submissions,
            snapshot,
            &episodes,
            &HashSet::new(),
            &HashMap::new(),
        )
    }

    /// `blocked_clients` are the download clients currently in failure backoff,
    /// mapped to the moment each comes back. A client that is answering is the
    /// authority on what it is running, so a submission with no queue row is
    /// simply gone (Sonarr's `QueueSpecification` reads only the live queue).
    /// Only while a client is blocked is its silence uninformative, and only
    /// then does an overlapping row hold the scope.
    ///
    /// Only downloads for `profile_slot`, the quality profile the new grab is
    /// for, block or are replaced by it: each profile of a title keeps its own
    /// copy, and a second copy of the same release is stopped by the
    /// other-profile hold, not here.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn find_blocking_download_submissions_in_state(
        title: &Title,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
        submissions: &[DownloadSubmission],
        snapshot: &DownloadClientSnapshotOutcome,
        episodes: &[scryer_domain::Episode],
        accepted_download_ids: &HashSet<scryer_domain::download_identity::DownloadId>,
        blocked_clients: &HashMap<String, chrono::DateTime<chrono::Utc>>,
    ) -> AppResult<Vec<SubmissionScopeConflict>> {
        if submissions.is_empty() {
            return Ok(Vec::new());
        }

        let mut conflicts = Vec::new();
        for submission in submissions {
            if submission.profile_slot != *profile_slot
                || !submission_scopes_overlap(&title.id, &submission.scope, scope, episodes)
            {
                continue;
            }

            if accepted_download_ids.contains(&submission.download_id) {
                conflicts.push(SubmissionScopeConflict {
                    title_id: title.id.clone(),
                    title_name: title.name.clone(),
                    download_client_id: submission.download_client_id.clone(),
                    download_client_type: submission.download_client_type.clone(),
                    download_client_item_id: submission.download_client_item_id.clone(),
                    source_title: submission.source_title.clone(),
                    source_kind: submission.source_kind,
                    scope: submission.scope.clone(),
                    state: Some(DownloadQueueState::Queued),
                    replaceable: false,
                    profile_slot: submission.profile_slot.clone(),
                });
                continue;
            }

            let queue_item = snapshot
                .items
                .iter()
                .find(|item| queue_item_matches_submission(item, submission));
            let blocked_client = submission
                .download_client_id
                .as_deref()
                .map(str::trim)
                .filter(|client_id| !client_id.is_empty())
                .and_then(|client_id| {
                    blocked_clients
                        .get(client_id)
                        .map(|until| (client_id, *until))
                });
            let Some(queue_item) = queue_item else {
                if let Some((client_id, until)) = blocked_client {
                    return Err(AppError::DownloadSubmitUnavailable(format!(
                        "download client {client_id} is in failure backoff until {until}; submission {} on title {} cannot be resolved yet",
                        submission.download_id, title.id
                    )));
                }
                continue;
            };
            if !queue_state_blocks_submission(queue_item.state) {
                continue;
            }

            conflicts.push(SubmissionScopeConflict {
                title_id: title.id.clone(),
                title_name: title.name.clone(),
                download_client_id: submission.download_client_id.clone(),
                download_client_type: submission.download_client_type.clone(),
                download_client_item_id: submission.download_client_item_id.clone(),
                source_title: submission.source_title.clone(),
                source_kind: submission.source_kind,
                scope: submission.scope.clone(),
                state: Some(queue_item.state),
                replaceable: queue_state_is_replaceable(queue_item.state),
                profile_slot: submission.profile_slot.clone(),
            });
        }

        Ok(conflicts)
    }
}
impl AppUseCase {
    pub(crate) async fn replace_blocking_download_submission(
        &self,
        conflict: &SubmissionScopeConflict,
    ) -> AppResult<()> {
        if !conflict.replaceable {
            return Err(AppError::validation_refused(crate::CatalogReason::ExistingDownloadNoLongerSafeReplace, "the existing download is no longer safe to replace"));
        }

        self.cancel_conflict_in_client(conflict).await?;
        self.settle_cancelled_conflict(conflict, None).await
    }

    /// Ask the conflict's client to cancel its live queue item. Downloaded data
    /// is never deleted on this path.
    pub(crate) async fn cancel_conflict_in_client(
        &self,
        conflict: &SubmissionScopeConflict,
    ) -> AppResult<()> {
        let client = &self.services.integrations.download_client;
        match conflict.download_client_id.as_deref() {
            Some(client_id) => {
                client
                    .delete_queue_item_for_client_id(
                        client_id,
                        &conflict.download_client_item_id,
                        false,
                        false,
                    )
                    .await
            }
            None => {
                client
                    .delete_queue_item_for_client(
                        &conflict.download_client_type,
                        &conflict.download_client_item_id,
                        false,
                        false,
                    )
                    .await
            }
        }
    }

    /// Drop the local submission of a conflict the client no longer runs and
    /// reopen the wanted rows it held, except those the `queued_in_place`
    /// submission already covers.
    pub(crate) async fn settle_cancelled_conflict(
        &self,
        conflict: &SubmissionScopeConflict,
        queued_in_place: Option<&SubmissionScope>,
    ) -> AppResult<()> {
        self.services
            .workflow
            .download_submissions
            .delete_by_client_item_id(&ClientJobLocator::new(
                conflict.download_client_id.as_deref(),
                &conflict.download_client_type,
                &conflict.download_client_item_id,
            ))
            .await?;
        // The delete ends the conflicting submission's binding in the store.
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        // Without this the accepted-download cache keeps reporting the
        // cancelled job as in flight for its whole window.
        self.runtime
            .acquisition
            .download_submission_guards
            .forget_settled_download(&conflict.title_id);
        self.reset_wanted_items_for_submission_scope(
            &conflict.title_id,
            &conflict.scope,
            &conflict.profile_slot,
            queued_in_place,
        )
        .await
    }
}
impl AppUseCase {
    pub(crate) async fn replace_blocking_download_submissions(
        &self,
        conflicts: &[SubmissionScopeConflict],
    ) -> AppResult<()> {
        for conflict in conflicts {
            self.replace_blocking_download_submission(conflict).await?;
        }

        Ok(())
    }
}
impl AppUseCase {
    /// Resolve the category Scryer would submit with for this title/client.
    pub(crate) async fn effective_download_client_category_for_title(
        &self,
        title: &Title,
        client_id: &str,
    ) -> AppResult<Option<String>> {
        self.effective_download_client_category_for_scope(
            Some(&title.library_id),
            &title.facet,
            client_id,
        )
        .await
    }

    async fn effective_download_client_category_for_scope(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
        client_id: &str,
    ) -> AppResult<Option<String>> {
        if let Some(entry) = self
            .read_download_client_routing_entry(library_id, facet, client_id)
            .await?
        {
            if !entry.enabled {
                return Ok(None);
            }
            if let Some(category) = entry
                .category
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                return Ok(Some(category.to_string()));
            }
        }
        Ok(Some(self.derive_download_category(facet).await))
    }

    async fn effective_download_client_category_for_admission_scope(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
        client_id: &str,
    ) -> AppResult<Option<String>> {
        if let Some(entry) = self
            .read_download_client_routing_entry(library_id, facet, client_id)
            .await?
        {
            if !entry.enabled {
                return Ok(None);
            }
            if let Some(category) = entry
                .category
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                return Ok(Some(category.to_string()));
            }
        }
        Ok(Some(
            self.derive_download_category_for_admission(facet).await?,
        ))
    }

    pub(crate) async fn download_client_category_admission_snapshot(
        &self,
    ) -> Option<std::sync::Arc<crate::services::DownloadClientCategoryAdmissionSnapshot>> {
        if let Some(snapshot) = self
            .runtime
            .acquisition
            .download_client_category_admission
            .snapshot()
            .await
        {
            return Some(snapshot);
        }
        if let Err(error) = self.refresh_download_client_category_admission().await {
            tracing::warn!(
                error = %error,
                "download-client category admission is not ready; deferring untracked observations"
            );
        }
        self.runtime
            .acquisition
            .download_client_category_admission
            .snapshot()
            .await
    }

    pub async fn refresh_download_client_category_admission(&self) -> AppResult<()> {
        let snapshot = self
            .load_download_client_category_admission_snapshot()
            .await?;
        self.runtime
            .acquisition
            .download_client_category_admission
            .replace(snapshot)
            .await;
        Ok(())
    }

    pub(crate) async fn refresh_download_client_category_admission_best_effort(&self) {
        if let Err(error) = self.refresh_download_client_category_admission().await {
            tracing::warn!(
                error = %error,
                "failed to refresh download-client category admission; retaining last known-good snapshot"
            );
        }
    }

    async fn load_download_client_category_admission_snapshot(
        &self,
    ) -> AppResult<crate::services::DownloadClientCategoryAdmissionSnapshot> {
        let mut default_categories = std::collections::HashSet::new();
        for definition in crate::facet_definitions() {
            let category = self
                .derive_download_category_for_admission(&definition.facet)
                .await?;
            let category = crate::services::normalize_download_client_category(&category);
            if !category.is_empty() {
                default_categories.insert(category);
            }
        }

        let clients = self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await?;
        let mut categories_by_client = std::collections::HashMap::new();
        let mut feedback_category_sets_by_client = std::collections::HashMap::new();
        for client in clients {
            let feedback_categories = self
                .load_download_client_feedback_categories(&client.id)
                .await?;
            record_download_client_feedback_categories(
                &client.id,
                feedback_categories,
                &mut categories_by_client,
                &mut feedback_category_sets_by_client,
            );
        }

        let mut routing_scopes = crate::facet_definitions()
            .iter()
            .map(|definition| definition.id.to_string())
            .collect::<std::collections::HashSet<_>>();
        for definition in crate::facet_definitions() {
            let facet = Some(definition.facet.clone());
            for library in self.services.catalog.libraries.list(facet).await? {
                routing_scopes.insert(library.id);
            }
        }
        for scope_id in routing_scopes {
            self.collect_configured_download_client_categories(
                &scope_id,
                &mut categories_by_client,
                &mut feedback_category_sets_by_client,
            )
            .await?;
        }

        // A client that still holds a live download is read unfiltered. The
        // grab-time category is not persisted, so a download started before a
        // routing change cannot be proved to sit inside the current category
        // set; filtering the client's queue and history server-side would hide
        // it from the poller, and an absent job is pruned. The empty entry is
        // the "category in play that this instance cannot name" marker the
        // feedback scope defines, and it disables the filter for that client.
        for client_id in self
            .services
            .workflow
            .download_submissions
            .list_client_ids_with_live_downloads()
            .await?
        {
            let client_id = client_id.trim();
            if client_id.is_empty() {
                continue;
            }
            feedback_category_sets_by_client
                .entry(client_id.to_string())
                .or_default()
                .insert(String::new());
        }

        let feedback_categories_by_client = feedback_category_sets_by_client
            .into_iter()
            .map(|(client_id, categories)| {
                let mut categories = categories.into_iter().collect::<Vec<_>>();
                categories.sort();
                (client_id, categories)
            })
            .collect();

        Ok(crate::services::DownloadClientCategoryAdmissionSnapshot {
            default_categories,
            categories_by_client,
            feedback_categories_by_client,
        })
    }

    async fn collect_configured_download_client_categories(
        &self,
        scope_id: &str,
        categories_by_client: &mut std::collections::HashMap<
            String,
            std::collections::HashSet<String>,
        >,
        feedback_categories_by_client: &mut std::collections::HashMap<
            String,
            std::collections::HashSet<String>,
        >,
    ) -> AppResult<()> {
        for key in [
            DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
            LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
        ] {
            let Some(raw_json) = self
                .read_setting_string_value_explicit(key, Some(scope_id))
                .await?
            else {
                continue;
            };
            let Some(routing_map) = parse_download_client_routing_map(&raw_json) else {
                continue;
            };
            for (client_id, config) in routing_map {
                let entry = parse_download_client_routing_entry(&config);
                record_configured_download_client_category(
                    &client_id,
                    entry.enabled,
                    entry.category,
                    categories_by_client,
                    feedback_categories_by_client,
                );
            }
        }
        Ok(())
    }

    async fn load_download_client_feedback_categories(
        &self,
        client_id: &str,
    ) -> AppResult<std::collections::HashSet<String>> {
        let mut categories = std::collections::HashSet::new();
        for definition in crate::facet_definitions() {
            let facet = &definition.facet;
            let libraries = self
                .services
                .catalog
                .libraries
                .list(Some(facet.clone()))
                .await?;
            if let Some(category) = self
                .effective_download_client_category_for_admission_scope(None, facet, client_id)
                .await?
            {
                categories.insert(category.trim().to_string());
            }
            for library in libraries {
                if let Some(category) = self
                    .effective_download_client_category_for_admission_scope(
                        Some(&library.id),
                        facet,
                        client_id,
                    )
                    .await?
                {
                    categories.insert(category.trim().to_string());
                }
            }
        }
        categories.retain(|category| !category.trim().is_empty());
        Ok(categories)
    }

    /// Resolve the per-facet fallback category used when the selected client
    /// does not declare an explicit routing category.
    pub(crate) async fn derive_download_category(&self, facet: &MediaFacet) -> String {
        let scope_id = facet.as_str();

        if let Ok(Some(configured)) = self
            .read_setting_string_value(DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY, Some(scope_id))
            .await
        {
            let trimmed = configured.trim().to_string();
            if !trimmed.is_empty() {
                return trimmed;
            }
        }

        if let Ok(Some(configured)) = self
            .read_setting_string_value(LEGACY_NZBGET_CATEGORY_SETTING_KEY, Some(scope_id))
            .await
        {
            let trimmed = configured.trim().to_string();
            if !trimmed.is_empty() {
                return trimmed;
            }
        }

        self.facet_registry
            .get(facet)
            .map(|h| h.download_category().to_string())
            .unwrap_or_else(|| "other".to_string())
    }

    async fn derive_download_category_for_admission(
        &self,
        facet: &MediaFacet,
    ) -> AppResult<String> {
        let scope_id = facet.as_str();
        if let Some(configured) = self
            .read_setting_string_value(DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY, Some(scope_id))
            .await?
        {
            let trimmed = configured.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
        if let Some(configured) = self
            .read_setting_string_value(LEGACY_NZBGET_CATEGORY_SETTING_KEY, Some(scope_id))
            .await?
        {
            let trimmed = configured.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
        Ok(self
            .facet_registry
            .get(facet)
            .map(|handler| handler.download_category().to_string())
            .unwrap_or_else(|| "other".to_string()))
    }
}
impl AppUseCase {
    /// Canonical owner for the "this title should be actionable right now"
    /// orchestration. The title's missing scopes are already in the derived
    /// target set (and hot — it was just added), so acting immediately only
    /// requires waking the convergence cycle.
    async fn sync_title_for_immediate_acquisition(&self, title: &Title) {
        if !title.monitored {
            return;
        }
        self.runtime.acquisition.target_cache.mark_title(&title.id);
        self.runtime.acquisition.acquisition_wake.notify_one();
    }
}
impl AppUseCase {
    pub(crate) async fn purge_title_logical_dependents(
        &self,
        title: &scryer_domain::Title,
        purge_recycle_bin_entries: bool,
        actor: impl Into<DomainEventActor>,
        recycle_index: &mut crate::recycle_bin::TitleRecycleEntryIndex,
    ) -> AppResult<()> {
        let actor = actor.into();
        let title_id = title.id.as_str();

        if purge_recycle_bin_entries {
            let media_roots = match self.all_library_root_folders_for_facet(&title.facet).await {
                Ok(roots) => roots
                    .into_iter()
                    .filter(|root| root.library_id == title.library_id)
                    .map(|root| root.path)
                    .collect::<Vec<_>>(),
                Err(error) => {
                    warn!(
                        error = %error,
                        title_id = %title_id,
                        "failed to resolve recycle roots for deleted title"
                    );
                    Vec::new()
                }
            };
            // A custom bin inside any library root is refused, and a refused
            // bin lists no entries, so they are left in place.
            let configs = self.recycle_bin_configs_for_recycling(media_roots).await;
            let mut purged = 0u32;
            for (media_root, config) in configs {
                match crate::recycle_bin::list_committed_entries_for_title_with_upgrade_links(
                    &config,
                    title_id,
                    recycle_index,
                )
                .await
                {
                    Ok((entries, upgrade_links)) => {
                        let mut upgrades =
                            crate::jobs::housekeeping::UpgradePurgeContext::listed(upgrade_links);
                        let mut warnings =
                            crate::jobs::housekeeping::RecyclePurgeWarnings::default();
                        for entry in entries {
                            match self
                                .purge_recycle_entry_after_validation(
                                    &media_root,
                                    &config,
                                    &entry,
                                    actor.clone(),
                                    &mut upgrades,
                                    &mut warnings,
                                )
                                .await
                            {
                                Ok(true) => {
                                    purged += 1;
                                }
                                Ok(false) => {}
                                Err(error) => {
                                    if warnings.admit() {
                                        warn!(
                                            error = %error,
                                            title_id = %title_id,
                                            "failed to purge recycle entry for deleted title"
                                        );
                                    }
                                }
                            }
                        }
                        warnings.finish(&media_root);
                    }
                    Err(e) => warn!(
                        error = %e,
                        title_id = %title_id,
                        "failed to list recycle entries for deleted title"
                    ),
                }
            }
            if purged > 0 {
                info!(
                    purged,
                    title_id = %title_id,
                    "purged recycle bin entries for deleted title"
                );
            }
        }

        self.purge_title_dependent_records(title_id, actor).await
    }

    /// The half of [`Self::purge_title_logical_dependents`] that needs nothing
    /// but the title's id: the rows no foreign key reaches, and the download
    /// state that must be detached from a title that is gone.
    ///
    /// A merged source title — whose `titles` row the merge transaction
    /// already removed, and whose files were repointed rather than deleted —
    /// retires through [`Self::purge_merged_source_dependent_records`], which
    /// shares everything here except the downloads.
    pub(crate) async fn purge_title_dependent_records(
        &self,
        title_id: &str,
        actor: DomainEventActor,
    ) -> AppResult<()> {
        self.purge_title_dependent_records_with_retirement(title_id, actor, false)
            .await
    }

    pub(crate) async fn purge_explicit_title_dependent_records(
        &self,
        title_id: &str,
        actor: DomainEventActor,
    ) -> AppResult<()> {
        self.purge_title_dependent_records_with_retirement(title_id, actor, true)
            .await
    }

    async fn explicit_title_submissions_to_retire(
        &self,
        title_id: &str,
    ) -> AppResult<(
        Vec<crate::DownloadSubmission>,
        Vec<scryer_domain::download_identity::DownloadId>,
        Vec<scryer_domain::download_identity::DownloadId>,
    )> {
        let submissions = &self.services.workflow.download_submissions;
        let download_submissions = submissions.list_for_title(title_id).await?;
        let unbound = submissions.list_active_unbound_for_title(title_id).await?;
        let mut submitted_download_ids = Vec::new();
        for submission in download_submissions.iter().chain(&unbound) {
            if !submitted_download_ids.contains(&submission.download_id) {
                submitted_download_ids.push(submission.download_id);
            }
        }
        let unbound_download_ids = unbound
            .into_iter()
            .map(|submission| submission.download_id)
            .collect();

        Ok((
            download_submissions,
            submitted_download_ids,
            unbound_download_ids,
        ))
    }

    /// The state recorded for a submitted download. An ordinary running
    /// download has none: only a later step of its import writes one.
    ///
    /// An outcome is written against the canonical download first and the
    /// submission second, so the canonical row answers where the submission
    /// does not.
    async fn recorded_submission_state(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
        locator: &ClientJobLocator,
    ) -> Option<TrackedDownloadState> {
        let submissions = &self.services.workflow.download_submissions;
        let parse = |state: String| TrackedDownloadState::from_str_opt(state.trim());
        if let Some(state) = submissions
            .get_tracked_state(locator)
            .await
            .ok()
            .flatten()
            .and_then(parse)
        {
            return Some(state);
        }
        submissions
            .get_identity_tracked_state_for_download(
                Some(download_id),
                &crate::DownloadSubmissionIdentity::default(),
                Some(locator),
            )
            .await
            .ok()
            .flatten()
            .and_then(parse)
    }

    async fn purge_title_dependent_records_with_retirement(
        &self,
        title_id: &str,
        actor: DomainEventActor,
        explicit: bool,
    ) -> AppResult<()> {
        let (download_submissions, submitted_download_ids, unbound_download_ids) = if explicit {
            self.explicit_title_submissions_to_retire(title_id).await?
        } else {
            self.title_submissions_to_retire(title_id).await
        };
        let download_sources = download_submissions
            .iter()
            .map(ClientJobLocator::from_submission)
            .collect::<HashSet<_>>();

        let mut seen_downloads = HashSet::new();
        let mut live_download_ids = HashSet::new();
        for submission in download_submissions {
            let identity = ClientJobLocator::from_submission(&submission);
            if !seen_downloads.insert(identity.clone()) {
                continue;
            }

            let tracked_state = self
                .recorded_submission_state(&submission.download_id, &identity)
                .await;
            match deleted_title_download_standing(tracked_state) {
                DeletedTitleDownloadStanding::Active => {}
                DeletedTitleDownloadStanding::Unsettled => {
                    // Still the client's to finish. Ending its binding here
                    // would leave the job in the client with nothing able to
                    // see it again, so it stays available for unmatched import.
                    let awaits_password_retry = match self
                        .services
                        .workflow
                        .download_registry
                        .bindings_have_password_retry(std::slice::from_ref(&submission.download_id))
                        .await
                    {
                        Ok(awaits) => awaits,
                        Err(err) if explicit => return Err(err),
                        Err(err) => {
                            warn!(
                                title_id = %title_id,
                                error = %err,
                                "failed to read a password retry while deleting title"
                            );
                            true
                        }
                    };
                    if !awaits_password_retry {
                        live_download_ids.insert(submission.download_id);
                        debug!(
                            title_id = %title_id,
                            client_type = %identity.client_type,
                            download_item_id = %identity.item_id,
                            "leaving unfinished download available for unmatched import after title deletion"
                        );
                    }
                    continue;
                }
                DeletedTitleDownloadStanding::Settled => {
                    debug!(
                        title_id = %title_id,
                        client_type = %identity.client_type,
                        download_item_id = %identity.item_id,
                        tracked_state = tracked_state.map_or("none", TrackedDownloadState::as_str),
                        "retiring recorded download during title deletion because it is settled"
                    );
                    continue;
                }
            }

            if explicit
                && !self
                    .services
                    .workflow
                    .download_registry
                    .bindings_have_password_retry(std::slice::from_ref(&submission.download_id))
                    .await?
            {
                live_download_ids.insert(submission.download_id);
                debug!(
                    title_id = %title_id,
                    client_type = %identity.client_type,
                    download_item_id = %identity.item_id,
                    "leaving active download available for unmatched import after title deletion"
                );
                continue;
            }

            // A torrent stays in its client when its title is removed, so it
            // keeps seeding; it stays available for unmatched import as the
            // explicit path above leaves it. An unknown client counts as a
            // torrent client here.
            if !explicit && crate::seeding_gate::client_type_is_torrent(self, &identity.client_type)
            {
                live_download_ids.insert(submission.download_id);
                debug!(
                    title_id = %title_id,
                    client_type = %identity.client_type,
                    download_item_id = %identity.item_id,
                    "leaving active torrent in its client after title deletion"
                );
                continue;
            }

            match self
                .services
                .workflow
                .download_queue_commands
                .queue_delete_command_for_download(
                    Some(&submission.download_id),
                    identity.client_id.as_deref(),
                    &identity.client_type,
                    &identity.item_id,
                    false,
                    // Cancelling a deleted title's download keeps its files.
                    false,
                    actor.user_id.as_deref(),
                )
                .await
            {
                Ok(_) => {
                    self.runtime.acquisition.download_delete_wake.notify_one();
                    debug!(
                        title_id = %title_id,
                        client_type = %identity.client_type,
                        download_item_id = %identity.item_id,
                        "queued targeted download cancellation for deleted title"
                    )
                }
                Err(err) => warn!(
                    title_id = %title_id,
                    client_type = %identity.client_type,
                    download_item_id = %identity.item_id,
                    error = %err,
                    "failed to queue targeted download cancellation while deleting title"
                ),
            }
        }
        for download_id in unbound_download_ids {
            if explicit
                && !self
                    .services
                    .workflow
                    .download_registry
                    .bindings_have_password_retry(std::slice::from_ref(&download_id))
                    .await?
            {
                live_download_ids.insert(download_id);
            }
        }

        let retired_download_ids = submitted_download_ids
            .iter()
            .filter(|download_id| !live_download_ids.contains(download_id))
            .copied()
            .collect::<Vec<_>>();
        if explicit {
            self.retire_deleted_title_downloads(
                title_id,
                retired_download_ids.clone(),
                submitted_download_ids.clone(),
            )
                .await?;
        } else {
            self.retire_title_downloads(
                title_id,
                retired_download_ids.clone(),
                submitted_download_ids.clone(),
            )
                .await;
        }

        let pending_imports = self
            .delete_title_pending_imports(title_id, &submitted_download_ids, &download_sources)
            .await;
        if explicit {
            pending_imports?;
        } else if let Err(err) = pending_imports {
            warn!(
                title_id = %title_id,
                error = %err,
                "failed to delete pending imports while deleting title"
            );
        }

        self.purge_title_records_after_downloads(title_id).await
    }

    /// Delete a deleted title's pending imports with its downloads: every
    /// unfinished import (queued, pending, running or processing, which covers
    /// a claimed automatic import retry and a queued manual import) that names
    /// this title, or that names no title and came from one of the title's
    /// downloads, and every manual-import selection made for the title. The
    /// download password retries were retired with the bindings, and the
    /// automatic retry markers with the tracked states. Finished imports are
    /// history and stay. Only rows change: no file is touched here.
    async fn delete_title_pending_imports(
        &self,
        title_id: &str,
        download_ids: &[scryer_domain::download_identity::DownloadId],
        download_sources: &HashSet<ClientJobLocator>,
    ) -> AppResult<()> {
        let imports = &self.services.workflow.imports;
        let mut from_title_downloads = HashSet::new();
        for download_id in download_ids {
            from_title_downloads.extend(
                imports
                    .list_imports_for_canonical_download(download_id)
                    .await?
                    .into_iter()
                    .map(|record| record.id),
            );
        }
        let doomed = imports
            .list_pending_imports()
            .await?
            .into_iter()
            .filter(|record| {
                match crate::lifecycle_rules::safety::queued_import_title_id(record) {
                    Some(owner) => owner == title_id,
                    None => {
                        from_title_downloads.contains(&record.id)
                            || download_sources.contains(&ClientJobLocator::new(
                                record.source_client_id.as_deref(),
                                &record.source_system,
                                &record.source_ref,
                            ))
                    }
                }
            })
            .map(|record| record.id)
            .collect::<Vec<_>>();
        let deleted = imports.delete_unfinished_imports(&doomed).await?;
        imports
            .delete_manual_import_selections_for_title(title_id)
            .await?;
        if deleted > 0 {
            info!(
                title_id = %title_id,
                deleted,
                "deleted pending imports of deleted title"
            );
        }
        Ok(())
    }

    /// The merge counterpart of [`Self::purge_title_dependent_records`] for a
    /// source title the merge transaction has already retired.
    ///
    /// The source title's downloads are handed to the destination instead of
    /// being forgotten: their submissions, client bindings, tracked state and
    /// pending cleanup now belong to the title that owns the merged files, so
    /// the seeding cleanup still removes them from the client once their goal
    /// is met. Nothing is cancelled in the client. A download that cannot be
    /// handed over retires exactly as a deleted title's does, and never fails
    /// the merge. Everything else is the delete path's cleanup.
    pub(crate) async fn purge_merged_source_dependent_records(
        &self,
        map: &crate::location::merge::map::MergeIdentityMap,
    ) -> AppResult<()> {
        self.hand_merged_source_downloads_to_destination(map).await;
        self.purge_title_records_after_downloads(&map.source_title_id)
            .await
    }

    /// The rows no foreign key reaches, once the title's downloads have been
    /// dealt with. Shared by title delete and title merge.
    async fn purge_title_records_after_downloads(&self, title_id: &str) -> AppResult<()> {
        self.services
            .workflow
            .pending_releases
            .delete_pending_releases_for_title(title_id)
            .await?;
        self.services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_title(title_id)
            .await?;
        self.services
            .workflow
            .download_submissions
            .delete_for_title(title_id)
            .await?;
        // The retired downloads' bindings were ended before this; drop the
        // resolutions cached for the deleted submissions too.
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        self.services
            .workflow
            .blocklist_repo
            .delete_for_title(title_id)
            .await?;
        self.services
            .library
            .library_probe_signatures
            .delete_probe_signatures_for_title_ids(&[title_id.to_string()])
            .await?;
        // Pending imports bound to the title: their files are rediscovered by
        // the next scan if they are still there.
        self.services
            .library
            .library_scan_unmatched_items
            .delete_for_title(title_id)
            .await?;

        Ok(())
    }

    /// Return client-bound submissions, all submitted IDs, and active unbound
    /// IDs separately so deletion can preserve live grab intents.
    async fn title_submissions_to_retire(
        &self,
        title_id: &str,
    ) -> (
        Vec<DownloadSubmission>,
        Vec<scryer_domain::download_identity::DownloadId>,
        Vec<scryer_domain::download_identity::DownloadId>,
    ) {
        let download_submissions = match self
            .services
            .workflow
            .download_submissions
            .list_for_title(title_id)
            .await
        {
            Ok(submissions) => submissions,
            Err(err) => {
                warn!(
                    title_id = %title_id,
                    error = %err,
                    "failed to list download submissions while deleting title; skipping bound-download handling"
                );
                Vec::new()
            }
        };

        // A grab the client has not reported yet has no locator to cancel,
        // but its active binding must stay live so a later client observation
        // can be adopted as an unmatched download.
        let unbound_submissions = match self
            .services
            .workflow
            .download_submissions
            .list_active_unbound_for_title(title_id)
            .await
        {
            Ok(submissions) => submissions,
            Err(err) => {
                warn!(
                    title_id = %title_id,
                    error = %err,
                    "failed to list unbound download submissions while deleting title"
                );
                Vec::new()
            }
        };

        let mut submitted_download_ids = Vec::new();
        for submission in download_submissions.iter().chain(&unbound_submissions) {
            if !submitted_download_ids.contains(&submission.download_id) {
                submitted_download_ids.push(submission.download_id);
            }
        }
        let unbound_download_ids = unbound_submissions
            .into_iter()
            .map(|submission| submission.download_id)
            .collect();
        (
            download_submissions,
            submitted_download_ids,
            unbound_download_ids,
        )
    }

    /// Move a merged source title's downloads to the destination title.
    ///
    /// Each submission's episode, collection and series-movie references are
    /// rewritten through the merge's identity map, and the submission, its
    /// episode links and its cleanup row move together. Its client binding and
    /// tracked state are keyed by the download, not the title, so they are
    /// kept as they are; the cached tracked row is re-attributed. A download
    /// whose references the map cannot carry, or whose move fails, retires as
    /// a deleted title's does: its binding ends and its pending cleanup is
    /// settled, with nothing sent to the client. A submission that no longer
    /// belongs to the source title is someone else's and is left alone.
    async fn hand_merged_source_downloads_to_destination(
        &self,
        map: &crate::location::merge::map::MergeIdentityMap,
    ) {
        let source_title_id = map.source_title_id.as_str();
        let destination_title_id = map.destination_title_id.as_str();
        let submissions = &self.services.workflow.download_submissions;

        let references = match submissions
            .list_title_download_references(source_title_id)
            .await
        {
            Ok(references) => references,
            Err(err) => {
                warn!(
                    title_id = %source_title_id,
                    destination_title_id = %destination_title_id,
                    error = %err,
                    "failed to list the merged title's downloads; they retire with the title"
                );
                let (_, download_ids, _) =
                    self.title_submissions_to_retire(source_title_id).await;
                self.retire_title_downloads(
                    source_title_id,
                    download_ids.clone(),
                    download_ids,
                )
                    .await;
                return;
            }
        };

        let destination_facet = match self
            .services
            .catalog
            .titles
            .get_by_id(destination_title_id)
            .await
        {
            Ok(Some(title)) => Some(title.facet.as_str().to_string()),
            Ok(None) => None,
            Err(err) => {
                warn!(
                    title_id = %source_title_id,
                    destination_title_id = %destination_title_id,
                    error = %err,
                    "failed to read the merge destination title"
                );
                None
            }
        };

        let mut moved = Vec::new();
        let mut unmoved = Vec::new();
        for source_references in references {
            let download_id = source_references.download_id;
            let Some(destination_facet) = destination_facet.clone() else {
                unmoved.push(download_id);
                continue;
            };
            let Some(destination_references) = merged_download_references(&source_references, map)
            else {
                warn!(
                    title_id = %source_title_id,
                    destination_title_id = %destination_title_id,
                    download_id = %download_id,
                    "the merged title's download references a record the merge did not carry; it retires with the title"
                );
                unmoved.push(download_id);
                continue;
            };
            let reassignment = crate::DownloadTitleReassignment {
                source_title_id: source_title_id.to_string(),
                destination_title_id: destination_title_id.to_string(),
                destination_facet,
                references: destination_references,
            };
            match submissions.reassign_download_to_title(&reassignment).await {
                Ok(true) => {
                    self.runtime
                        .acquisition
                        .invalidate_download_registry_observations();
                    moved.push(download_id);
                }
                Ok(false) => debug!(
                    title_id = %source_title_id,
                    download_id = %download_id,
                    "download no longer belongs to the merged title; left as it is"
                ),
                Err(err) => {
                    warn!(
                        title_id = %source_title_id,
                        destination_title_id = %destination_title_id,
                        download_id = %download_id,
                        error = %err,
                        "failed to move the merged title's download; it retires with the title"
                    );
                    unmoved.push(download_id);
                }
            }
        }

        if !moved.is_empty() {
            if let Some(handle) = self.runtime.acquisition.tracked_download_handle.as_ref() {
                match handle
                    .reassign_title(
                        source_title_id.to_string(),
                        destination_title_id.to_string(),
                        destination_facet.clone(),
                        moved.clone(),
                    )
                    .await
                {
                    Ok(reassigned) => debug!(
                        title_id = %source_title_id,
                        destination_title_id = %destination_title_id,
                        reassigned = reassigned.len(),
                        "tracked downloads of merged title now belong to the destination"
                    ),
                    Err(err) => warn!(
                        title_id = %source_title_id,
                        destination_title_id = %destination_title_id,
                        error = %err,
                        "failed to re-attribute tracked downloads of merged title"
                    ),
                }
            }
            info!(
                title_id = %source_title_id,
                destination_title_id = %destination_title_id,
                moved = moved.len(),
                retired = unmoved.len(),
                "handed the merged title's downloads to the destination title"
            );
        }

        // Always run, like the delete path: it also drops the source title's
        // remaining cached rows, which the moved ones no longer are.
        self.retire_title_downloads(source_title_id, unmoved.clone(), unmoved)
            .await;
    }

    /// Local retirement must succeed before removing the catalog row. Client
    /// commands and tracker notifications remain independent of this boundary.
    async fn retire_deleted_title_downloads(
        &self,
        title_id: &str,
        download_ids: Vec<scryer_domain::download_identity::DownloadId>,
        forgotten_download_ids: Vec<scryer_domain::download_identity::DownloadId>,
    ) -> AppResult<()> {
        // A pending password retry goes with the title instead of fencing it.
        self.services
            .workflow
            .download_registry
            .end_bindings_for_deleted_title(&download_ids)
            .await?;
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        self.services
            .workflow
            .download_submissions
            .abandon_title_download_cleanup(&forgotten_download_ids)
            .await?;
        self.services
            .workflow
            .download_submissions
            .delete_identity_tracked_states_for_downloads(&forgotten_download_ids)
            .await?;
        if let Some(handle) = self.runtime.acquisition.tracked_download_handle.as_ref() {
            handle.forget_many(vec![title_id.to_owned()], forgotten_download_ids);
        }
        Ok(())
    }

    /// Forget a deleted title's downloads, the way Sonarr drops a series'
    /// history when the series is deleted.
    ///
    /// Deletion clears title-bound state and forgets cached rows for all
    /// submissions. Ordinary active downloads remain bound and are adopted as
    /// unmatched. Password-retry-fenced downloads retire with their retry
    /// state, preventing a later grab of the same client item from reading
    /// back a stale terminal outcome.
    ///
    /// The deleted title's seeding downloads (and completed ones held for
    /// removal) are no longer cleaned up by Scryer: they stay in the client,
    /// torrent and payload alike. Their pending cleanup rows are settled here
    /// rather than left to fail the identity check against an ended binding
    /// until they are abandoned. Nothing is sent to the client.
    ///
    /// Each step logs and continues, matching the rest of title cleanup.
    async fn retire_title_downloads(
        &self,
        title_id: &str,
        download_ids: Vec<scryer_domain::download_identity::DownloadId>,
        forgotten_download_ids: Vec<scryer_domain::download_identity::DownloadId>,
    ) {
        for download_id in &download_ids {
            if let Err(err) = self
                .services
                .workflow
                .download_registry
                .end_bindings_for_deleted_title(std::slice::from_ref(download_id))
                .await
            {
                warn!(title_id, %download_id, error = %err, "failed to end download binding while retiring merged title");
            }
        }
        for download_id in &download_ids {
            self.settle_pending_cleanup_of_deleted_title(title_id, download_id)
                .await;
        }
        // Resolutions memoized against the bindings just ended must not
        // outlive them, or the poller keeps resolving the client item onto
        // the dead download until the next unrelated registry write.
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();

        if let Err(err) = self
            .services
            .workflow
            .download_submissions
            .delete_identity_tracked_states_for_downloads(&forgotten_download_ids)
            .await
        {
            warn!(
                title_id = %title_id,
                error = %err,
                "failed to remove tracked-state markers while deleting title"
            );
        }

        if let Some(handle) = self.runtime.acquisition.tracked_download_handle.as_ref() {
            match handle
                .forget_for_title(title_id.to_string(), forgotten_download_ids)
                .await
            {
                Ok(removed) => debug!(
                    title_id,
                    removed = removed.len(),
                    "stopped tracking downloads of merged title"
                ),
                Err(err) => {
                    warn!(title_id, error = %err, "failed to stop tracking downloads while retiring merged title")
                }
            }
        }
    }

    /// Settle a deleted title's pending cleanup row for `download_id` in the
    /// database only. `cleanup_abandoned` is the existing settled outcome for
    /// "no longer Scryer's to clean up; the client entry is left for the
    /// operator", which the cleanup tick replays without touching the client.
    async fn settle_pending_cleanup_of_deleted_title(
        &self,
        title_id: &str,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) {
        let submissions = &self.services.workflow.download_submissions;
        match submissions.has_pending_download_cleanup(download_id).await {
            Ok(true) => {}
            Ok(false) => return,
            Err(err) => {
                warn!(
                    title_id = %title_id,
                    download_id = %download_id,
                    error = %err,
                    "failed to read download cleanup while deleting title"
                );
                return;
            }
        }
        if let Err(err) = submissions
            .finish_download_cleanup(
                download_id,
                crate::import::import::CleanupSettlement::CleanupAbandoned.as_str(),
                true,
                0,
                0,
                Some("title deleted; the client entry is left for the operator"),
            )
            .await
        {
            warn!(
                title_id = %title_id,
                download_id = %download_id,
                error = %err,
                "failed to settle download cleanup while deleting title"
            );
        }
    }
}

/// A merged source download's references rewritten into destination ids, or
/// `None` when any of them names a record the merge's identity map does not
/// carry. A blank reference stays unset.
fn merged_download_references(
    source: &crate::DownloadTitleReferences,
    map: &crate::location::merge::map::MergeIdentityMap,
) -> Option<crate::DownloadTitleReferences> {
    fn carried<'m>(
        value: Option<&String>,
        lookup: impl Fn(&str) -> Option<&'m str>,
    ) -> Option<Option<String>> {
        match value
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
        {
            None => Some(None),
            Some(value) => lookup(value).map(|mapped| Some(mapped.to_string())),
        }
    }

    let episode_id = carried(source.episode_id.as_ref(), |id| map.episode(id))?;
    let collection_id = carried(source.collection_id.as_ref(), |id| map.collection(id))?;
    let series_movie_link_id = carried(source.series_movie_link_id.as_ref(), |id| {
        map.series_movie_link(id)
    })?;
    let mut episode_set_ids = Vec::with_capacity(source.episode_set_ids.len());
    for episode_id in &source.episode_set_ids {
        if let Some(mapped) = carried(Some(episode_id), |id| map.episode(id))? {
            episode_set_ids.push(mapped);
        }
    }
    episode_set_ids.sort();
    episode_set_ids.dedup();
    Some(crate::DownloadTitleReferences {
        download_id: source.download_id,
        episode_id,
        collection_id,
        series_movie_link_id,
        episode_set_ids,
    })
}

impl AppUseCase {
    pub async fn get_title(&self, actor: &User, id: &str) -> AppResult<Option<Title>> {
        let title = self.services.catalog.titles.get_by_id(id).await?;
        if let Some(title) = title.as_ref() {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        }
        Ok(title)
    }
}

impl AppUseCase {
    /// Batch variant of [`Self::get_title`]. Loads titles by id in one query and
    /// silently drops ids the actor cannot `View` (missing/forbidden ids are
    /// simply absent from the result), matching dataloader lookup semantics.
    pub async fn get_titles_by_ids(&self, actor: &User, ids: &[String]) -> AppResult<Vec<Title>> {
        self.get_titles_by_ids_with_permission(actor, ids, scryer_domain::LibraryPermission::View)
            .await
    }

    /// Batch variant of [`Self::get_title_for_management`]. Silently drops ids the
    /// actor cannot manage rather than erroring.
    pub async fn get_titles_by_ids_for_management(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<Title>> {
        self.get_titles_by_ids_with_permission(
            actor,
            ids,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
    }

    async fn get_titles_by_ids_with_permission(
        &self,
        actor: &User,
        ids: &[String],
        permission: scryer_domain::LibraryPermission,
    ) -> AppResult<Vec<Title>> {
        let allowed_library_ids = self
            .authorized_library_ids(actor, None, permission)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        if allowed_library_ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self
            .services
            .catalog
            .titles
            .get_by_ids(ids)
            .await?
            .into_iter()
            .filter(|title| allowed_library_ids.contains(&title.library_id))
            .collect())
    }
}

/// What deleting a title does with one of its recorded downloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeletedTitleDownloadStanding {
    /// Recorded as being worked on.
    Active,
    /// No outcome recorded: the client may still be downloading it.
    Unsettled,
    /// Its outcome is recorded; nothing is left to finish.
    Settled,
}

fn deleted_title_download_standing(
    state: Option<TrackedDownloadState>,
) -> DeletedTitleDownloadStanding {
    match state {
        Some(
            TrackedDownloadState::Downloading
            | TrackedDownloadState::ImportPending
            | TrackedDownloadState::Importing,
        ) => DeletedTitleDownloadStanding::Active,
        None | Some(TrackedDownloadState::Missing) => DeletedTitleDownloadStanding::Unsettled,
        Some(
            TrackedDownloadState::Imported
            | TrackedDownloadState::ImportedSeeding
            | TrackedDownloadState::ImportBlocked
            | TrackedDownloadState::FailedPending
            | TrackedDownloadState::Failed
            | TrackedDownloadState::ImportDismissed
            | TrackedDownloadState::Ignored,
        ) => DeletedTitleDownloadStanding::Settled,
    }
}

impl AppUseCase {
    pub async fn get_title_without_external_ids(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Option<Title>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id_without_external_ids(id)
            .await?;
        if let Some(title) = title.as_ref() {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        }
        Ok(title)
    }
}
impl AppUseCase {
    pub async fn get_title_by_slug(
        &self,
        actor: &User,
        facet: MediaFacet,
        library_id: Option<String>,
        library_slug: Option<String>,
        slug: &str,
    ) -> AppResult<Option<Title>> {
        let mut authorized_libraries = self
            .list_libraries_for_permission(
                actor,
                Some(facet.clone()),
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        let unscoped = library_id.is_none() && library_slug.is_none();
        if let Some(requested_library_id) = library_id {
            authorized_libraries.retain(|library| library.id == requested_library_id);
        }
        if let Some(requested_library_slug) = library_slug {
            let normalized_slug = requested_library_slug.trim();
            if normalized_slug
                .eq_ignore_ascii_case(scryer_domain::default_library_slug_for_facet(&facet))
            {
                authorized_libraries.retain(|library| library.is_default);
            } else {
                authorized_libraries
                    .retain(|library| library.slug.eq_ignore_ascii_case(normalized_slug));
            }
        }
        // A route without a library segment (`/movies/<slug>`) is the default
        // library's deep link: the path builder omits the segment only for the
        // default library. The same slug can legitimately exist in another
        // library (a vault copy of a film), so an unscoped lookup resolves the
        // default library first and only widens to every authorized library
        // when the default one has no such title. Widening past a unique
        // default-library match would turn a valid deep link into an
        // ambiguity error.
        if unscoped {
            let default_library_ids = authorized_libraries
                .iter()
                .filter(|library| library.is_default)
                .map(|library| library.id.clone())
                .collect::<Vec<_>>();
            if let Some(title) = self
                .services
                .catalog
                .titles
                .get_by_facet_libraries_and_slug(facet.clone(), &default_library_ids, slug)
                .await?
            {
                self.require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::View,
                )
                .await?;
                return Ok(Some(title));
            }
        }
        let library_ids = authorized_libraries
            .into_iter()
            .map(|library| library.id)
            .collect::<Vec<_>>();
        let title = self
            .services
            .catalog
            .titles
            .get_by_facet_libraries_and_slug(facet, &library_ids, slug)
            .await?;
        if let Some(title) = title.as_ref() {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        }
        Ok(title)
    }
}

/// The title columns the cutoff sweeps read: identity and display for the
/// cutoff listing, monitoring and tags for profile resolution, and the dates
/// movie availability is decided from.
const CUTOFF_SWEEP_TITLE_ROW: crate::TitleRowProjection = crate::TitleRowProjection {
    name: true,
    monitored: true,
    tags: true,
    slug: true,
    min_availability: true,
    first_aired: true,
    digital_release_date: true,
    metadata_fetched_at: true,
    movie_release_dates: true,
    root_folder_id: false,
    created_by: false,
    created_at: false,
    year: false,
    overview: false,
    poster: false,
    background: false,
    sort_title: false,
    catalog_sort_key: false,
    imdb_id: false,
    runtime_minutes: false,
    popularity: false,
    content_status: false,
    language: false,
    network: false,
    studio: false,
    country: false,
    aliases: false,
    tagged_aliases: false,
    metadata_language: false,
    folder_path: false,
};
