const REMATCH_REPLACED_EXTERNAL_ID_SOURCES: &[&str] = &[
    "smg", "tvdb", "imdb", "tmdb", "mal", "anilist", "anidb", "kitsu",
];
const REMATCH_DERIVED_TAG_PREFIXES: &[&str] = &[
    "scryer:mal-score:",
    "scryer:anime-media-type:",
    "scryer:anime-status:",
];

impl AppUseCase {
    /// Movie metadata with release dates for the Movie facet's market, for
    /// reads not tied to a library: search previews, request enrichment and
    /// artwork.
    pub(crate) async fn get_movie_titles_for_current_release_market(
        &self,
        refs: &[crate::MovieTitleRef],
        language: &str,
    ) -> AppResult<crate::MovieTitleBulkResult> {
        let market = self
            .movie_availability_facet_settings()
            .await?
            .release_market;
        self.services
            .library
            .metadata_gateway
            .get_movie_titles_for_release_market(refs, language, &market)
            .await
    }

    /// Movie metadata with each title's release dates for the market its
    /// library uses. `library_ids[i]` is the library of `refs[i]`; one request
    /// is made per distinct market and the answers keep the input indexes.
    pub(crate) async fn get_movie_titles_for_library_release_markets(
        &self,
        refs: &[crate::MovieTitleRef],
        library_ids: &[&str],
        language: &str,
    ) -> AppResult<crate::MovieTitleBulkResult> {
        debug_assert_eq!(refs.len(), library_ids.len());
        let policies = self.movie_availability_policies().await?;
        let mut indexes_by_market = std::collections::BTreeMap::<String, Vec<usize>>::new();
        for (index, library_id) in library_ids.iter().enumerate() {
            indexes_by_market
                .entry(policies.for_library(library_id).release_market.clone())
                .or_default()
                .push(index);
        }
        if indexes_by_market.len() <= 1 {
            let market = indexes_by_market
                .into_keys()
                .next()
                .unwrap_or_else(|| policies.facet().release_market.clone());
            return self
                .services
                .library
                .metadata_gateway
                .get_movie_titles_for_release_market(refs, language, &market)
                .await;
        }
        let mut result = crate::MovieTitleBulkResult::default();
        for (market, indexes) in indexes_by_market {
            let market_refs = indexes
                .iter()
                .map(|&index| refs[index].clone())
                .collect::<Vec<_>>();
            let market_result = self
                .services
                .library
                .metadata_gateway
                .get_movie_titles_for_release_market(&market_refs, language, &market)
                .await?;
            for (market_index, movie) in market_result.by_ref_index {
                if let Some(&index) = indexes.get(market_index) {
                    result.by_ref_index.insert(index, movie);
                }
            }
            result.missing_ref_indexes.extend(
                market_result
                    .missing_ref_indexes
                    .into_iter()
                    .filter_map(|market_index| indexes.get(market_index).copied()),
            );
            result.redirects.extend(market_result.redirects);
        }
        result.missing_ref_indexes.sort_unstable();
        result.redirects.sort_unstable();
        result.redirects.dedup();
        Ok(result)
    }
}

impl AppUseCase {
    pub async fn get_movie_availability_for_title(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Option<crate::types::MovieAvailabilityProjection>> {
        let Some(title) = self.get_title(actor, title_id).await? else {
            return Ok(None);
        };
        if title.facet != MediaFacet::Movie {
            return Ok(None);
        }
        // The resolved threshold already includes the title's own, so the
        // policy carries no separate per-title threshold.
        let settings = self
            .effective_movie_availability_policy_for_title(&title)
            .await?;
        let decision = crate::acquisition::targets::movie_availability_decision(
            title.movie_release_dates.as_ref(),
            title.metadata_fetched_at.is_some(),
            title.first_aired.as_deref(),
            title.digital_release_date.as_deref(),
            settings.policy(None),
            &Utc::now(),
        );
        Ok(Some(crate::types::MovieAvailabilityProjection {
            status: decision.status.as_str().to_string(),
            effective_date: decision.effective_date,
            estimated: decision.estimated,
            reason: decision.reason,
            release_market: settings.release_market.clone(),
            minimum_availability: settings.default_availability.clone(),
        }))
    }
}

impl AppUseCase {
    /// Marks every movie in these libraries for rehydration, so their release
    /// dates are fetched again for the market each library now uses.
    pub(crate) async fn queue_movie_release_market_refresh_for_libraries(
        &self,
        library_ids: &[String],
    ) -> AppResult<()> {
        if library_ids.is_empty() {
            return Ok(());
        }
        let titles = self
            .services
            .catalog
            .titles
            .list_with_projection(
                Some(MediaFacet::Movie),
                Some(library_ids),
                None,
                crate::TitleListProjection::without_canonical_tags(),
            )
            .await?;
        let title_ids = titles
            .into_iter()
            .filter(|title| title.facet == MediaFacet::Movie)
            .map(|title| title.id)
            .collect::<Vec<_>>();
        if !title_ids.is_empty() {
            self.services
                .catalog
                .titles
                .mark_titles_metadata_hydration_due_now(&title_ids)
                .await?;
            self.runtime.catalog.title_hydration_wake.notify_one();
        }
        Ok(())
    }
}

fn title_external_id_value(title: &Title, source: &str) -> Option<String> {
    if source == "imdb"
        && let Some(imdb_id) = title.imdb_id.as_deref()
        && !imdb_id.trim().is_empty()
    {
        return Some(imdb_id.trim().to_string());
    }

    title
        .external_ids
        .iter()
        .find(|external_id| external_id.source == source && !external_id.value.trim().is_empty())
        .map(|external_id| external_id.value.trim().to_string())
}
fn push_title_external_id_index(
    map: &mut HashMap<String, Vec<Title>>,
    key: Option<String>,
    title: &Title,
) {
    let Some(key) = key else { return };
    map.entry(key).or_default().push(title.clone());
}
fn unique_title_match(map: &HashMap<String, Vec<Title>>, key: Option<&str>) -> Option<Title> {
    let key = key?.trim();
    if key.is_empty() {
        return None;
    }

    let matches = map.get(key)?;
    (matches.len() == 1).then(|| matches[0].clone())
}
fn anime_mapping_external_ids(mapping: &AnimeMapping) -> Vec<(&'static str, String)> {
    let mut ids = Vec::new();
    push_optional_mapping_id(&mut ids, "mal", mapping.mal_id);
    push_optional_mapping_id(&mut ids, "mal_dub", mapping.mal_dub_id);
    push_optional_mapping_id(&mut ids, "anilist", mapping.anilist_id);
    push_optional_mapping_id(&mut ids, "anidb", mapping.anidb_id);
    push_optional_mapping_id(&mut ids, "kitsu", mapping.kitsu_id);
    push_optional_mapping_id(&mut ids, "simkl", mapping.simkl_id);
    push_optional_mapping_id(&mut ids, "tvdb", mapping.thetvdb_id);
    push_optional_mapping_id(&mut ids, "tmdb", mapping.themoviedb_id);
    push_optional_mapping_id(&mut ids, "imdb", mapping.imdb_id);
    push_optional_mapping_id(&mut ids, "trakt", mapping.trakt_id);
    push_optional_mapping_id(&mut ids, "alt_tvdb", mapping.alt_tvdb_id);
    ids
}
fn push_scoped_external_ids(
    out: &mut Vec<ScopedExternalId>,
    seen: &mut HashSet<(String, String, String, String)>,
    scope_id: &str,
    external_ids: &[(&'static str, String)],
    source_scope: Option<&str>,
) {
    let scope_id = scope_id.trim();
    if scope_id.is_empty() {
        return;
    }
    let source_scope = source_scope.unwrap_or_default().trim();
    for (source, external_id) in external_ids {
        let external_id = external_id.trim();
        if external_id.is_empty() {
            continue;
        }
        let key = (
            scope_id.to_string(),
            (*source).to_string(),
            external_id.to_string(),
            source_scope.to_string(),
        );
        if seen.insert(key) {
            out.push(ScopedExternalId {
                scope_id: scope_id.to_string(),
                source: (*source).to_string(),
                external_id: external_id.to_string(),
                provenance: "anibridge".to_string(),
                source_scope: if source_scope.is_empty() {
                    None
                } else {
                    Some(source_scope.to_string())
                },
            });
        }
    }
}
impl AppUseCase {
    pub(crate) async fn metadata_language(&self) -> String {
        self.read_setting_string_value_for_scope(SETTINGS_SCOPE_SYSTEM, METADATA_LANGUAGE_KEY, None)
            .await
            .ok()
            .flatten()
            .and_then(|language| crate::normalize_metadata_language_code(&language))
            .unwrap_or_else(|| "eng".to_string())
    }

    pub async fn global_metadata_language(&self) -> String {
        self.metadata_language().await
    }

    pub(crate) async fn resolve_metadata_language_for_title(&self, title: &Title) -> String {
        let (title_override, library_override, global_language) = tokio::join!(
            self.read_setting_string_value_explicit(
                TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
                Some(&title.id),
            ),
            self.read_setting_string_value_explicit(METADATA_LANGUAGE_KEY, Some(&title.library_id)),
            self.metadata_language(),
        );
        resolve_metadata_language_overrides(
            title_override.ok().flatten().as_deref(),
            library_override.ok().flatten().as_deref(),
            &global_language,
        )
    }

    /// Resolve a collection of titles with one read per override tier.
    ///
    /// Individual resolver failures intentionally inherit from the next tier;
    /// retain that behavior for bulk hydration rather than failing an entire
    /// refresh because one settings read is unavailable.
    pub(crate) async fn resolve_metadata_languages_for_titles(
        &self,
        titles: &[Title],
    ) -> HashMap<String, String> {
        if titles.is_empty() {
            return HashMap::new();
        }

        let title_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let library_ids = titles
            .iter()
            .map(|title| title.library_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let (title_overrides, library_overrides, global_language) = tokio::join!(
            self.load_title_metadata_language_overrides(&title_ids),
            self.load_library_metadata_language_overrides(&library_ids),
            self.metadata_language(),
        );
        let title_overrides = title_overrides.unwrap_or_default();
        let library_overrides = library_overrides.unwrap_or_default();

        titles
            .iter()
            .map(|title| {
                let language = resolve_metadata_language_overrides(
                    title_overrides.get(&title.id).map(String::as_str),
                    library_overrides.get(&title.library_id).map(String::as_str),
                    &global_language,
                );
                (title.id.clone(), language)
            })
            .collect()
    }

    pub async fn title_metadata_language_override(
        &self,
        title_id: &str,
    ) -> AppResult<Option<String>> {
        self.read_setting_string_value_explicit(
            TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
            Some(title_id),
        )
        .await
        .map(|value| value.and_then(|language| crate::normalize_metadata_language_code(&language)))
    }
}

fn resolve_metadata_language_overrides(
    title_override: Option<&str>,
    library_override: Option<&str>,
    global_language: &str,
) -> String {
    title_override
        .and_then(crate::normalize_metadata_language_code)
        .or_else(|| library_override.and_then(crate::normalize_metadata_language_code))
        .or_else(|| crate::normalize_metadata_language_code(global_language))
        .unwrap_or_else(|| "eng".to_string())
}

impl AppUseCase {
    pub async fn effective_metadata_language_for_title(&self, title_id: &str) -> AppResult<String> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        Ok(self.resolve_metadata_language_for_title(&title).await)
    }

    pub async fn effective_use_season_folders_for_title(&self, title_id: &str) -> AppResult<bool> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.resolve_use_season_folders(&title).await
    }

    pub async fn effective_filler_policy_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Option<String>> {
        let title = self.policy_title(title_id).await?;
        self.effective_filler_policy(&title).await
    }

    pub async fn effective_recap_policy_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Option<String>> {
        let title = self.policy_title(title_id).await?;
        self.effective_recap_policy(&title).await
    }

    async fn policy_title(&self, title_id: &str) -> AppResult<Title> {
        self.services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })
    }

    /// `title`'s filler policy: its own tag, else the library setting.
    /// `None` for a title that is not anime, which reads no setting.
    pub(crate) async fn effective_filler_policy(&self, title: &Title) -> AppResult<Option<String>> {
        self.effective_anime_episode_policy(
            title,
            "scryer:filler-policy:",
            "skip_filler",
            "anime.filler_policy",
        )
        .await
    }

    /// `title`'s recap policy, resolved as [`Self::effective_filler_policy`].
    pub(crate) async fn effective_recap_policy(&self, title: &Title) -> AppResult<Option<String>> {
        self.effective_anime_episode_policy(
            title,
            "scryer:recap-policy:",
            "skip_recap",
            "anime.recap_policy",
        )
        .await
    }

    /// Which episodes `title`'s filler and recap policies leave
    /// unmonitored. Skips nothing, and reads no setting, for a title that is
    /// not anime.
    pub(crate) async fn episode_skip_policy(
        &self,
        title: &Title,
    ) -> AppResult<scryer_domain::EpisodeSkipPolicy> {
        if title.facet != MediaFacet::Anime {
            return Ok(scryer_domain::EpisodeSkipPolicy::NONE);
        }
        Ok(scryer_domain::EpisodeSkipPolicy {
            filler: self.effective_filler_policy(title).await?.as_deref() == Some("skip_filler"),
            recap: self.effective_recap_policy(title).await?.as_deref() == Some("skip_recap"),
        })
    }

    async fn effective_anime_episode_policy(
        &self,
        title: &Title,
        tag_prefix: &str,
        skip_value: &str,
        setting_key: &str,
    ) -> AppResult<Option<String>> {
        if title.facet != MediaFacet::Anime {
            return Ok(None);
        }
        let policy = extract_tag_string(&title.tags, tag_prefix)
            .filter(|value| *value == "download_all" || *value == skip_value)
            .map(str::to_owned);
        Ok(Some(match policy {
            Some(policy) => policy,
            None => {
                self.resolve_library_string_setting(
                    setting_key,
                    Some(&title.library_id),
                    Some(title.facet.as_str()),
                    "download_all",
                )
                .await?
            }
        }))
    }

    pub async fn set_title_metadata_language_override(
        &self,
        actor: &User,
        title_id: &str,
        language: Option<String>,
    ) -> AppResult<()> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_LANGUAGE_EDIT_ENTRY,
                title_id,
            )
            .await?;
        let language = language
            .filter(|language| !language.trim().is_empty())
            .map(|language| {
                crate::normalize_metadata_language_code(&language).ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::catalog::METADATA_LANGUAGE_INVALID,
                        format!(
                            "metadata language must be one of {}",
                            crate::metadata_language_choices()
                        ),
                    )
                })
            })
            .transpose()?;
        if let Some(language) = language {
            self.services
                .config
                .settings
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
                    Some(title.id.clone()),
                    scryer_codec::json::to_string(&language)
                        .map_err(|error| AppError::Repository(error.to_string()))?,
                    SETTINGS_SOURCE_TYPED_GRAPHQL,
                    Some(actor.id.clone()),
                )
                .await?;
        } else {
            self.delete_scoped_system_setting(TITLE_METADATA_LANGUAGE_OVERRIDE_KEY, &title.id)
                .await?;
        }

        self.services
            .catalog
            .titles
            .mark_title_metadata_hydration_due_now(&title.id)
            .await?;
        self.runtime.catalog.title_hydration_wake.notify_one();
        Ok(())
    }

    pub(crate) async fn queue_library_metadata_rehydration(
        &self,
        library_id: &str,
    ) -> AppResult<()> {
        let titles = self
            .services
            .catalog
            .titles
            .list_with_projection(
                None,
                Some(&[library_id.to_string()]),
                None,
                crate::TitleListProjection::without_canonical_tags(),
            )
            .await?;
        let title_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let title_overrides = self
            .load_title_metadata_language_overrides(&title_ids)
            .await?;
        let rehydration_ids = titles
            .into_iter()
            .filter(|title| !title_overrides.contains_key(&title.id))
            .map(|title| title.id)
            .collect::<Vec<_>>();
        if !rehydration_ids.is_empty() {
            self.services
                .catalog
                .titles
                .mark_titles_metadata_hydration_due_now(&rehydration_ids)
                .await?;
        }
        self.runtime.catalog.title_hydration_wake.notify_one();
        Ok(())
    }

    pub(crate) async fn library_use_season_folders_override(
        &self,
        library_id: &str,
    ) -> AppResult<Option<bool>> {
        self.read_setting_bool_value_explicit(USE_SEASON_FOLDERS_KEY, Some(library_id))
            .await
    }

    pub(crate) async fn resolve_use_season_folders(&self, title: &Title) -> AppResult<bool> {
        if !matches!(title.facet, MediaFacet::Series | MediaFacet::Anime) {
            return Ok(true);
        }

        if let Some(value) = crate::import_workflow::season_folder_tag_override(title) {
            return Ok(value);
        }

        if let Some(value) = self
            .library_use_season_folders_override(&title.library_id)
            .await?
        {
            return Ok(value);
        }

        self.resolve_library_bool_setting(
            USE_SEASON_FOLDERS_KEY,
            None,
            Some(title.facet.as_str()),
            true,
        )
        .await
    }

    /// Discovery region seam. Mirrors `metadata_language` so a
    /// future preferences UI only has to write `DISCOVERY_REGION_KEY`. Defaults
    /// to "US" (the previous hardcoded value) so behavior is unchanged until set.
    pub(crate) async fn discovery_region(&self) -> String {
        self.read_setting_string_value_for_scope(SETTINGS_SCOPE_SYSTEM, DISCOVERY_REGION_KEY, None)
            .await
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "US".to_string())
    }

    pub async fn title_ratings(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<TitleRatingSummary> {
        self.get_title(actor, title_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::catalog::TITLE_NOT_FOUND,
                format!("title {title_id}"),
            )
        })?;
        self.services
            .catalog
            .titles
            .get_title_ratings(title_id)
            .await
    }

    /// Cached SMG credits for one title, optionally narrowed to a set of credit
    /// kinds (`actor`, `voice_actor`, `director`, ...) and capped at `limit`.
    ///
    /// Pure local read: the cache is refilled by metadata hydration, so this
    /// never calls SMG and never queues a refresh.
    pub async fn title_credits(
        &self,
        actor: &User,
        title_id: &str,
        kinds: Option<&[String]>,
        limit: i64,
    ) -> AppResult<Vec<TitleCredit>> {
        self.get_title(actor, title_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::catalog::TITLE_NOT_FOUND,
                format!("title {title_id}"),
            )
        })?;
        let limit = limit.clamp(0, TITLE_CREDITS_MAX_LIMIT) as usize;
        if limit == 0 {
            return Ok(Vec::new());
        }
        let credits = self
            .services
            .catalog
            .titles
            .get_title_credits(title_id)
            .await?;
        Ok(select_title_credits(credits, kinds, limit))
    }

    /// Each viewable title's stored content ratings, in SMG's order; empty for
    /// a title whose ratings are not stored yet. Titles the actor cannot view
    /// are left out.
    pub async fn list_title_content_ratings(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Vec<crate::types::ContentRating>)>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .catalog
            .titles
            .list_title_content_ratings(&title_ids)
            .await
            .map(|ratings| {
                ratings
                    .into_iter()
                    .map(|(title_id, ratings)| (title_id, ratings.unwrap_or_default()))
                    .collect()
            })
    }

    pub async fn list_title_ratings(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, TitleRatingSummary)>> {
        let title_ids = self
            .filter_title_ids_for_permission(
                actor,
                title_ids,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        self.services
            .catalog
            .titles
            .list_title_ratings(&title_ids)
            .await
    }
}
impl AppUseCase {
    pub(crate) async fn apply_title_metadata_update(
        &self,
        actor: impl Into<DomainEventActor>,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        tags: Option<Vec<String>>,
    ) -> AppResult<Title> {
        let title = self
            .services
            .catalog
            .titles
            .update_metadata(id, name, facet, tags, None)
            .await?;
        // Name/facet/tag edits change the matcher's keys. Invalidated here and
        // not only through the `TitleUpdated` event below, because that append
        // is best-effort while the matcher's freshness is not.
        self.invalidate_monitored_title_matcher().await;
        self.emit_title_updated_activity(actor, &title).await;
        Ok(title)
    }
}
impl AppUseCase {
    pub async fn update_title_metadata(
        &self,
        actor: &User,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        tags: Option<Vec<String>>,
    ) -> AppResult<Title> {
        self.update_title_metadata_with_root_folder_id(actor, id, name, facet, tags, None)
            .await
    }

    /// Refuse a direct `rootFolderId` write on a title that already has tracked
    /// files (FR-077, SC-009).
    ///
    /// Only a real change is refused: re-submitting the root the title already
    /// sits on is not a move, and clients that echo the whole options object
    /// back on every save must keep working. A title with no tracked files stays
    /// on the direct path, because its root is a catalog pointer and changing it
    /// is the FR-076 catalog-only reassignment, not filesystem work.
    async fn refuse_direct_root_write_for_tracked_title(
        &self,
        title: &Title,
        resolved_root_folder_id: &str,
    ) -> AppResult<()> {
        if resolved_root_folder_id == title.root_folder_id {
            return Ok(());
        }
        let tracked_files = self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(&title.id)
            .await?;
        if tracked_files.is_empty() {
            return Ok(());
        }
        Err(AppError::direct_root_write_retired(&title.name, &title.id))
    }

    /// A save that changes Library numbering on a title with files is refused
    /// with `LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME`: the numbering of such a
    /// title changes only through [`Self::apply_library_numbering_switch`],
    /// which moves its files with it.
    pub async fn update_title_metadata_with_root_folder_id(
        &self,
        actor: &User,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        tags: Option<Vec<String>>,
        root_folder_id: Option<Option<String>>,
    ) -> AppResult<Title> {
        self.update_title_metadata_checked(
            actor,
            id,
            name,
            facet,
            tags,
            root_folder_id,
            false,
            false,
        )
        .await
    }

    /// The metadata save behind both the plain update and the numbering
    /// switch. Only the switch passes `numbering_switch`, which lets a title
    /// with files change its Library numbering. A caller passing
    /// `caller_writes_layout` writes the new numbering's layout itself, through
    /// `require_library_layout_written`, so this save does not write it too.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn update_title_metadata_checked(
        &self,
        actor: &User,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        tags: Option<Vec<String>>,
        root_folder_id: Option<Option<String>>,
        numbering_switch: bool,
        caller_writes_layout: bool,
    ) -> AppResult<Title> {
        if name.is_none() && facet.is_none() && tags.is_none() && root_folder_id.is_none() {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::TITLE_FIELD_REQUIRED,
                "at least one title field must be provided",
            ));
        }
        // Match registry writers' lock order: registry, then title ownership.
        let _registry_guard = if tags.is_some() {
            Some(TITLE_TAG_REGISTRY_MUTATION.lock().await)
        } else {
            None
        };
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_METADATA_EDIT_ENTRY,
                id,
            )
            .await?;
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;
        if let Some(facet) = facet.as_ref()
            && facet != &title.facet
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::CHANGING_TITLE_FACET_UNSUPPORTED,
                "changing a title facet is not supported because titles cannot move between libraries",
            ));
        }
        let resolved_root_folder_id = match root_folder_id {
            Some(Some(root_folder_id)) => Some(
                self.resolve_title_root_folder_id_for_library(
                    &title.library_id,
                    Some(root_folder_id.as_str()),
                )
                .await?,
            ),
            Some(None) => Some(
                self.resolve_title_root_folder_id_for_library(&title.library_id, None)
                    .await?,
            ),
            None => None,
        };
        if let Some(resolved_root_folder_id) = resolved_root_folder_id.as_deref() {
            self.refuse_direct_root_write_for_tracked_title(&title, resolved_root_folder_id)
                .await?;
        }
        let previous_release_numbering =
            scryer_domain::ReleaseNumbering::from_title_tags(&title.tags);
        let previous_library_numbering =
            scryer_domain::LibraryNumbering::from_title_tags(&title.tags);
        let mut tags = tags.map(|tags| crate::helpers::normalize_tags(&tags));
        if let Some(tags) = tags.as_mut() {
            self.canonicalize_title_quality_profile_tags(tags).await?;
            // The whole-bag write is the other door into `titles.tags`, and it
            // has to be gated exactly like the tag patch is. Reserved `scryer:`
            // entries pass through untouched — this path is how per-title
            // options are stored — but an unprefixed label the registry does not
            // define is refused by name.
            self.require_registered_title_tags(tags).await?;
        }

        let numbering_changes = tags.as_deref().is_some_and(|tags| {
            title.facet != MediaFacet::Movie
                && scryer_domain::LibraryNumbering::from_title_tags(tags)
                    != previous_library_numbering
        });
        // Changing the numbering of a title with files would leave every file
        // named for the old one, so that goes through the switch, which
        // renames them. The store decides this again inside the write; this
        // read only refuses early, before any lock is taken.
        if numbering_changes
            && !numbering_switch
            && self
                .services
                .library
                .media_files
                .title_has_media_files(&title.id)
                .await?
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::NUMBERING_CHANGE_REQUIRES_RENAME,
                "this title has files; change its library numbering from the rename preview",
            ));
        }
        // A save that changes Library numbering waits for any layout write in
        // flight, so no layout planned under the old setting lands after it.
        let layout_writes = if numbering_changes {
            Some(library_layout_write_lock().lock().await)
        } else {
            None
        };
        let titles = &self.services.catalog.titles;
        let title = if numbering_switch {
            titles
                .update_metadata_for_numbering_switch(
                    id,
                    name,
                    facet,
                    tags,
                    resolved_root_folder_id,
                )
                .await?
        } else {
            titles
                .update_metadata(id, name, facet, tags, resolved_root_folder_id)
                .await?
        };
        drop(layout_writes);
        // See `apply_title_metadata_update`.
        self.invalidate_monitored_title_matcher().await;

        self.reconcile_series_movie_link_monitoring_for_title(&title)
            .await?;
        // The stored numbering bridge was built for the old setting; bring it
        // in line now rather than at some later hydration.
        let release_numbering = scryer_domain::ReleaseNumbering::from_title_tags(&title.tags);
        let release_numbering_changed =
            title.facet != MediaFacet::Movie && release_numbering != previous_release_numbering;
        if release_numbering_changed {
            self.reconcile_numbering_bridge_after_setting_change(&title)
                .await;
        }
        // The layout columns follow Library numbering the same way. A
        // release numbering change above already queued a hydration unless
        // it pinned `official`, and that hydration writes the layout too.
        if !caller_writes_layout
            && title.facet != MediaFacet::Movie
            && scryer_domain::LibraryNumbering::from_title_tags(&title.tags)
                != previous_library_numbering
            && let Err(error) = self
                .reconcile_library_layout_after_setting_change(
                    &title,
                    release_numbering_changed
                        && release_numbering != scryer_domain::ReleaseNumbering::Official,
                )
                .await
        {
            // Left to the next hydration; a caller that records the files as
            // following the layout writes it again and stops on failure.
            warn!(
                title_id = %title.id,
                error = %error,
                "failed to write the community library layout after a library numbering change"
            );
        }

        self.emit_title_updated_activity(actor, &title).await;
        Ok(title)
    }

    pub async fn update_title_min_availability(
        &self,
        actor: &User,
        title_id: &str,
        min_availability: Option<String>,
    ) -> AppResult<Title> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        if title.facet != MediaFacet::Movie {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES,
                "minimum availability is only valid for movie titles",
            ));
        }
        if min_availability
            .as_deref()
            .is_some_and(|value| !matches!(value, "announced" | "in_cinemas" | "released"))
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::MINIMUM_AVAILABILITY_INVALID,
                "minimum availability must be announced, in_cinemas, or released",
            ));
        }
        if title.min_availability == min_availability {
            return Ok(title);
        }

        let updated = self
            .services
            .catalog
            .titles
            .update_title_hydrated_metadata(
                title_id,
                TitleMetadataUpdate {
                    min_availability: Some(min_availability),
                    ..Default::default()
                },
            )
            .await?;
        self.emit_title_updated_activity(actor, &updated).await;
        self.runtime.acquisition.target_cache.mark_title(title_id);
        self.runtime.acquisition.acquisition_wake.notify_one();
        Ok(updated)
    }

    pub async fn set_primary_movie_file(
        &self,
        actor: &User,
        title_id: &str,
        file_id: &str,
        episode_id: Option<&str>,
    ) -> AppResult<Title> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        // Which file a title serves is part of the state an operation
        // reconciles at its title checkpoint (FR-084).
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::MEDIA_FILE_PRIMARY_ENTRY,
                &title.id,
            )
            .await?;

        let media_files = self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(&title.id)
            .await?;
        // One row per episode a file holds: a file that holds several
        // episodes takes its role for the episode the operator chose.
        if !media_files.iter().any(|file| file.id == file_id) {
            return Err(AppError::not_found_reason(
                crate::error_reasons::catalog::MEDIA_FILE_NOT_FOUND,
                format!("media file {file_id}"),
            ));
        }
        let selected_file = media_files
            .iter()
            .find(|file| {
                file.id == file_id
                    && episode_id
                        .is_none_or(|episode_id| file.episode_id.as_deref() == Some(episode_id))
            })
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::catalog::MEDIA_FILE_NOT_LINKED_TO_EPISODE,
                    "This file does not hold that episode.",
                )
            })?;
        if title.facet != MediaFacet::Movie {
            if let Some(episode_id) = selected_file.episode_id.as_deref() {
                let additional_file_ids = media_files
                    .iter()
                    .filter(|file| file.id != selected_file.id)
                    .filter(|file| file.profile_slot == selected_file.profile_slot)
                    .filter(|file| file.episode_id.as_deref() == Some(episode_id))
                    .map(|file| file.id.clone())
                    .collect::<Vec<_>>();

                self.services
                    .library
                    .media_files
                    .set_media_file_roles_for_episode(
                        &title.id,
                        episode_id,
                        &selected_file.id,
                        &additional_file_ids,
                    )
                    .await?;
                self.emit_title_updated_activity(actor, &title).await;
                return Ok(title);
            }

            let series_movie_link_id =
                selected_file.series_movie_link_ids.first().ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::catalog::PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES, "primary movie file can only be set for movie titles, series movie files, or episode files"
                            .to_string())
                })?;
            let additional_file_ids = media_files
                .iter()
                .filter(|file| file.id != selected_file.id)
                .filter(|file| file.profile_slot == selected_file.profile_slot)
                .filter(|file| {
                    file.series_movie_link_ids
                        .iter()
                        .any(|link_id| link_id == series_movie_link_id)
                })
                .map(|file| file.id.clone())
                .collect::<Vec<_>>();

            self.services
                .library
                .media_files
                .set_media_file_roles_for_title(&title.id, &selected_file.id, &additional_file_ids)
                .await?;
            self.emit_title_updated_activity(actor, &title).await;
            return Ok(title);
        }
        let movie_scope =
            crate::library::movie_scan_scope::MovieScanScope::from_title_folder_or_file(
                title.folder_path.as_deref(),
                &selected_file.file_path,
            )
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::catalog::MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH,
                    "movie title does not have a canonical folder path".to_string(),
                )
            })?;
        if !movie_scope.file_is_inside_canonical_folder(&selected_file.file_path) {
            return Err(AppError::validation_refused(
                crate::error_reasons::catalog::SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER,
                "selected file is outside the title's canonical movie folder".to_string(),
            ));
        }

        let additional_file_ids = media_files
            .iter()
            .filter(|file| file.id != selected_file.id)
            // Each quality profile keeps its own primary.
            .filter(|file| file.profile_slot == selected_file.profile_slot)
            .filter(|file| movie_scope.file_is_inside_canonical_folder(&file.file_path))
            .map(|file| file.id.clone())
            .collect::<Vec<_>>();

        self.services
            .library
            .media_files
            .set_media_file_roles_for_title(&title.id, &selected_file.id, &additional_file_ids)
            .await?;
        self.emit_title_updated_activity(actor, &title).await;
        Ok(title)
    }
}
impl AppUseCase {
    pub async fn fix_title_match(
        &self,
        actor: &User,
        title_id: &str,
        target_tvdb_id: Option<&str>,
        target_smg_id: Option<i64>,
    ) -> AppResult<FixTitleMatchResult> {
        let target_tvdb_id = target_tvdb_id
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let target_tvdb_numeric = target_tvdb_id
            .map(|value| {
                value.parse::<i64>().map_err(|_| {
                    AppError::validation_refused(
                        crate::error_reasons::catalog::TVDB_ID_INVALID,
                        "tvdb id must be numeric",
                    )
                })
            })
            .transpose()?;

        let existing_title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &existing_title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_REMATCH_ENTRY,
                title_id,
            )
            .await?;
        let (replacement_identity_ids, requested_movie_ref) = match existing_title.facet {
            MediaFacet::Movie => {
                if target_smg_id.is_some_and(|id| id <= 0) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::SMG_ID_OUT_OF_RANGE,
                        "smg id must be positive",
                    ));
                }
                let requested_ref = MovieTitleRef {
                    smg_id: target_smg_id,
                    tvdb_id: target_tvdb_numeric,
                    tmdb_id: None,
                    imdb_id: None,
                };
                if requested_ref.smg_id.is_none() && requested_ref.tvdb_id.is_none() {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::TITLE_IDENTITY_REQUIRED,
                        "a title identity is required",
                    ));
                }

                if requested_ref.smg_id.is_none() {
                    (
                        vec![ExternalId::with_kind(
                            "tvdb",
                            "movie",
                            requested_ref
                                .tvdb_id
                                .expect("movie rematch reference requires an identity")
                                .to_string(),
                        )],
                        Some(requested_ref),
                    )
                } else {
                    let language = self
                        .resolve_metadata_language_for_title(&existing_title)
                        .await;
                    let movie = self
                        .get_movie_titles_for_library_release_markets(
                            std::slice::from_ref(&requested_ref),
                            &[existing_title.library_id.as_str()],
                            &language,
                        )
                        .await?
                        .by_ref_index
                        .get(&0)
                        .cloned()
                        .ok_or_else(|| {
                            AppError::not_found_reason(crate::error_reasons::catalog::MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND, "movie metadata response missing title")
                        })?;
                    let resolved_ref = MovieTitleRef {
                        smg_id: movie.smg_id.or(requested_ref.smg_id),
                        tvdb_id: movie.tvdb_id.or(requested_ref.tvdb_id),
                        tmdb_id: movie.tmdb_id,
                        imdb_id: crate::normalize::normalize_imdb_id(&movie.imdb_id),
                    };
                    let mut identity_ids = Vec::new();
                    // A movie rematch: SMG's id names a title, the provider
                    // ids name a movie.
                    if let Some(smg_id) = resolved_ref.smg_id {
                        identity_ids.push(ExternalId::with_kind(
                            "smg",
                            "title",
                            smg_id.to_string(),
                        ));
                    }
                    if let Some(tvdb_id) = resolved_ref.tvdb_id {
                        identity_ids.push(ExternalId::with_kind(
                            "tvdb",
                            "movie",
                            tvdb_id.to_string(),
                        ));
                    }
                    if let Some(tmdb_id) = resolved_ref.tmdb_id {
                        identity_ids.push(ExternalId::with_kind(
                            "tmdb",
                            "movie",
                            tmdb_id.to_string(),
                        ));
                    }
                    if let Some(imdb_id) = resolved_ref.imdb_id.as_deref() {
                        identity_ids.push(ExternalId::with_kind(
                            "imdb",
                            "movie",
                            imdb_id.to_string(),
                        ));
                    }
                    (identity_ids, Some(resolved_ref))
                }
            }
            MediaFacet::Series | MediaFacet::Anime => match (target_tvdb_id, target_smg_id) {
                // A TVDB id keeps the rematch exactly as it always was.
                (Some(tvdb_id), _) => (
                    vec![ExternalId::with_kind("tvdb", "series", tvdb_id.to_string())],
                    None,
                ),
                // A series with no TVDB id (TMDB-primary) is named by SMG's
                // title id; hydration fetches it by that id and fills in the
                // provider ids SMG holds for it.
                (None, Some(smg_id)) if smg_id > 0 => (
                    vec![ExternalId::with_kind("smg", "title", smg_id.to_string())],
                    None,
                ),
                (None, Some(_)) => {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::SMG_ID_OUT_OF_RANGE,
                        "smg id must be positive",
                    ));
                }
                (None, None) => {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::catalog::TITLE_IDENTITY_REQUIRED,
                        "a title identity is required",
                    ));
                }
            },
        };

        for identity_id in &replacement_identity_ids {
            let duplicate = self
                .services
                .catalog
                .titles
                .find_by_external_id_in_library_and_facet(
                    &existing_title.library_id,
                    existing_title.facet.clone(),
                    &identity_id.source,
                    &identity_id.value,
                )
                .await?
                .filter(|title| title.id != existing_title.id);
            if let Some(duplicate) = duplicate {
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::ID_ALREADY_ASSIGNED_TITLE,
                    format!(
                        "{} id {} is already assigned to title {}",
                        identity_id.source, identity_id.value, duplicate.name
                    ),
                ));
            }
        }

        let handler = self
            .facet_registry
            .get(&existing_title.facet)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::catalog::TITLE_FACET_UNSUPPORTED,
                    "unsupported title facet",
                )
            })?;
        let has_episodes = handler.has_episodes();

        if has_episodes {
            self.services
                .workflow
                .pending_releases
                .delete_pending_releases_for_title(&existing_title.id)
                .await?;
            self.services
                .workflow
                .acquisition_scope_states
                .delete_acquisition_scope_states_for_title(&existing_title.id)
                .await?;

            self.services
                .catalog
                .shows
                .delete_episodes_for_title(&existing_title.id)
                .await?;
            self.services
                .catalog
                .shows
                .delete_collections_for_title(&existing_title.id)
                .await?;
        }

        let replacement_external_ids = build_rematched_external_ids(
            &existing_title,
            &replacement_identity_ids,
            REMATCH_REPLACED_EXTERNAL_ID_SOURCES,
        );
        let replacement_tags =
            strip_derived_match_tags(&existing_title.tags, REMATCH_DERIVED_TAG_PREFIXES);

        let mut reset_title = {
            let _title_image_maintenance_guard = self
                .runtime
                .catalog
                .title_image_maintenance_lock
                .write()
                .await;
            self.services
                .catalog
                .titles
                .replace_match_state(
                    &existing_title.id,
                    replacement_external_ids,
                    replacement_tags,
                )
                .await?
        };
        // A rematch replaces the external ids and tags the matcher indexes.
        self.invalidate_monitored_title_matcher().await;

        reset_title.folder_path = existing_title.folder_path.clone();

        let mut hydration_outcome = self
            .hydrate_titles_bulk(vec![HydrationTarget {
                title: reset_title.clone(),
                requested_tvdb_id: (reset_title.facet != MediaFacet::Movie)
                    .then_some(target_tvdb_numeric)
                    .flatten(),
                requested_movie_ref,
                sync_wanted_after_completion: false,
                source: HydrationSource::Interactive,
            }])
            .await?;
        let hydrated_title = hydration_outcome
            .hydrated_titles
            .remove(&reset_title.id)
            .unwrap_or(reset_title);
        let mut warnings = Vec::new();
        if hydrated_title.metadata_fetched_at.is_none() {
            warnings.push(
                hydration_outcome
                    .failed_titles
                    .remove(&existing_title.id)
                    .map(|failure| failure.message)
                    .unwrap_or_else(|| {
                        "Matched title metadata could not be fully refreshed.".to_string()
                    }),
            );
        }

        let mut library_scan = None;
        if has_episodes {
            match self.scan_title_library(actor, &existing_title.id).await {
                Ok(summary) => library_scan = Some(summary),
                Err(err) => warnings.push(format!("Library relink failed: {err}")),
            }
        }

        if hydrated_title.monitored {
            self.sync_title_for_immediate_acquisition(&hydrated_title)
                .await;
        }

        let refreshed_title = self
            .services
            .catalog
            .titles
            .get_by_id(&existing_title.id)
            .await?
            .unwrap_or(hydrated_title);

        let old_tvdb_id = extract_tvdb_id(&existing_title).map(|id| id.to_string());
        let new_identity_id = |source: &str| {
            refreshed_title
                .external_ids
                .iter()
                .find(|external_id| external_id.source.eq_ignore_ascii_case(source))
                .map(|external_id| external_id.value.trim())
                .filter(|value| !value.is_empty())
        };
        self.append_domain_event(new_title_domain_event(
            actor,
            &refreshed_title,
            DomainEventPayload::TitleRematched(TitleRematchedEventData {
                title: title_context_snapshot(&refreshed_title),
                old_tvdb_id,
                new_tvdb_id: new_identity_id("tvdb").unwrap_or_default().to_string(),
                smg_id: new_identity_id("smg").and_then(|value| value.parse().ok()),
                tmdb_id: new_identity_id("tmdb").and_then(|value| value.parse().ok()),
                source: "manual".to_string(),
            }),
        ))
        .await?;
        self.emit_title_updated_activity(actor, &refreshed_title)
            .await;

        Ok(FixTitleMatchResult {
            hydrated: refreshed_title.metadata_fetched_at.is_some(),
            title: refreshed_title,
            library_scan,
            warnings,
        })
    }
}
/// Extract a boolean from a `scryer:{prefix}:true/false` tag.
/// Returns `None` when no matching tag exists (caller falls back to global setting).
fn extract_tag_bool(tags: &[String], prefix: &str) -> Option<bool> {
    for tag in tags {
        if let Some(value) = tag.strip_prefix(prefix) {
            return Some(!value.trim().eq_ignore_ascii_case("false"));
        }
    }
    None
}
/// Extract a string value from a `scryer:{prefix}:{value}` tag.
/// Returns `None` when no matching tag exists (caller falls back to global setting).
fn extract_tag_string<'a>(tags: &'a [String], prefix: &str) -> Option<&'a str> {
    for tag in tags {
        if let Some(value) = tag.strip_prefix(prefix) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}
/// Upper bound on one `title_credits` response. Keeps a hostile `limit` from
/// turning a rail query into a full-cast dump.
pub(crate) const TITLE_CREDITS_MAX_LIMIT: i64 = 50;

/// Narrow a title's cached credits to `kinds` (all kinds when `None`/empty),
/// order them by SMG billing order and then by the response position the cache
/// preserved, and cap the result at `limit`.
///
/// `credits` arrives in cache order (position ascending), so the stable sort by
/// billing order alone yields "billing_order asc, position asc".
pub(crate) fn select_title_credits(
    credits: Vec<TitleCredit>,
    kinds: Option<&[String]>,
    limit: usize,
) -> Vec<TitleCredit> {
    let allowed = kinds.filter(|kinds| !kinds.is_empty());
    let mut selected = credits
        .into_iter()
        .filter(|credit| allowed.is_none_or(|kinds| kinds.iter().any(|kind| kind == &credit.kind)))
        .collect::<Vec<_>>();
    selected.sort_by_key(|credit| credit.billing_order);
    selected.truncate(limit);
    selected
}

pub(crate) fn extract_tvdb_id(title: &scryer_domain::Title) -> Option<i64> {
    title
        .external_ids
        .iter()
        .find(|external_id| external_id.source.trim().eq_ignore_ascii_case("tvdb"))
        .and_then(|external_id| external_id.value.trim().parse::<i64>().ok())
}

#[cfg(test)]
mod metadata_language_tests {
    use super::resolve_metadata_language_overrides;

    #[test]
    fn metadata_language_overrides_prefer_title_then_library_then_global() {
        assert_eq!(
            resolve_metadata_language_overrides(Some("jpn"), Some("deu"), "eng"),
            "jpn"
        );
        assert_eq!(
            resolve_metadata_language_overrides(None, Some("deu"), "eng"),
            "deu"
        );
        assert_eq!(
            resolve_metadata_language_overrides(None, None, "spa"),
            "spa"
        );
    }

    #[test]
    fn czech_metadata_is_preserved_at_every_override_level() {
        for (title, library, global) in [
            (Some(" CES "), Some("deu"), "eng"),
            (None, Some("ces"), "eng"),
            (None, None, "ces"),
        ] {
            assert_eq!(
                resolve_metadata_language_overrides(title, library, global),
                "ces"
            );
        }
    }

    #[test]
    fn russian_metadata_is_preserved_at_every_override_level() {
        for (title, library, global) in [
            (Some(" RUS "), Some("deu"), "eng"),
            (None, Some("rus"), "eng"),
            (None, None, "rus"),
        ] {
            assert_eq!(
                resolve_metadata_language_overrides(title, library, global),
                "rus"
            );
        }
    }

    #[test]
    fn metadata_language_overrides_ignore_invalid_values() {
        assert_eq!(
            resolve_metadata_language_overrides(Some("not-a-language"), Some("jpn"), "eng"),
            "jpn"
        );
        assert_eq!(
            resolve_metadata_language_overrides(Some("not-a-language"), None, "also-invalid"),
            "eng"
        );
    }
}

pub(crate) fn extract_smg_id(title: &scryer_domain::Title) -> Option<i64> {
    title
        .external_ids
        .iter()
        .find(|external_id| external_id.source.trim().eq_ignore_ascii_case("smg"))
        .and_then(|external_id| external_id.value.trim().parse::<i64>().ok())
}

pub(crate) fn movie_title_ref(title: &scryer_domain::Title) -> Option<crate::MovieTitleRef> {
    let mut reference = crate::MovieTitleRef::from_title(title)?;
    reference.smg_id = extract_smg_id(title);
    Some(reference)
}

/// The ids SMG's title surface can hydrate a series (or anime) title by.
/// `None` for movies and for a series with no usable id at all.
pub(crate) fn series_title_ref(title: &scryer_domain::Title) -> Option<crate::SeriesTitleRef> {
    crate::SeriesTitleRef::from_title(title)
}
