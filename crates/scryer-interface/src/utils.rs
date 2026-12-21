use async_graphql::Result as GqlResult;
use scryer_domain::{ExternalId, NewTitle};

use crate::context::to_gql_error;
use crate::types::{AddTitleInput, DownloadSourceKindValue, IntoApplication};

pub(crate) struct ResolvedTitleOptionsInput {
    pub search_languages: Option<Option<Vec<String>>>,
    pub search_aliases: Option<Option<Vec<String>>>,
    /// `None` preserves the stored value; `Some(None)` clears it; `Some(Some(_))` sets it.
    pub min_availability: Option<Option<String>>,
    pub quality_profile_id: Option<Option<String>>,
    pub root_folder_id: Option<Option<String>>,
    pub monitor_type: Option<Option<scryer_domain::MonitorType>>,
    pub use_season_folders: Option<Option<bool>>,
    pub metadata_language: Option<Option<String>>,
    pub monitor_specials: Option<Option<bool>>,
    pub inter_season_movies: Option<Option<bool>>,
    pub filler_policy: Option<Option<scryer_domain::FillerPolicy>>,
    pub recap_policy: Option<Option<scryer_domain::RecapPolicy>>,
    pub release_numbering: Option<Option<scryer_domain::ReleaseNumbering>>,
    pub library_numbering: Option<Option<scryer_domain::LibraryNumbering>>,
    pub monitor_selection: Option<Option<scryer_domain::MonitorSelection>>,
    /// Stored in the title's settings rather than on its row; validated.
    pub required_audio_languages: Option<Option<Vec<String>>>,
    pub preferred_audio_languages: Option<Option<Vec<String>>>,
}

impl ResolvedTitleOptionsInput {
    pub(crate) fn to_application_patch(&self) -> scryer_application::TitleOptionsPatch {
        scryer_application::TitleOptionsPatch {
            min_availability: self.min_availability.clone(),
            search_languages: self.search_languages.clone(),
            search_aliases: self.search_aliases.clone(),
            quality_profile_id: self.quality_profile_id.clone(),
            root_folder_id: self.root_folder_id.clone(),
            monitor_type: self.monitor_type,
            use_season_folders: self.use_season_folders,
            monitor_specials: self.monitor_specials,
            inter_season_movies: self.inter_season_movies,
            filler_policy: self.filler_policy,
            recap_policy: self.recap_policy,
            release_numbering: self.release_numbering,
            library_numbering: self.library_numbering,
            monitor_selection: self.monitor_selection.clone(),
            required_audio_languages: self.required_audio_languages.clone(),
            preferred_audio_languages: self.preferred_audio_languages.clone(),
            // Chosen apart from the title options, once the add's library is known.
            switched_off_profiles: None,
        }
    }
}

/// Reads a bag sent through the deprecated `tags` inputs into the title's
/// labels and settings. The bag replaces the title's labels and every setting
/// it can carry, as a whole-bag write did; settings the server records
/// (layout state) and anime facts are not taken from it.
///
/// Refused with `INTERFACE_RESERVED_TAG`: search languages and aliases (set
/// through the title options, which bound them) and the layout mark the server
/// records. Any other `scryer:` entry no setting reads is accepted and left
/// out: it is not stored and `tags` does not report it back. More labels than
/// `updateTitleTags` lets a title carry are refused with its reason.
pub(crate) fn parse_submitted_title_tags(
    tags: &[String],
) -> GqlResult<scryer_domain::TitleSettings> {
    let reserved = |reason: String| {
        to_gql_error(scryer_application::AppError::validation_refused(
            scryer_interface_core::refusal::INTERFACE_RESERVED_TAG,
            reason,
        ))
    };
    for raw in tags {
        let tag = raw.trim().to_lowercase();
        if let Some(prefix) = [
            scryer_domain::SEARCH_LANGUAGES_TAG_PREFIX,
            scryer_domain::SEARCH_ALIASES_TAG_PREFIX,
        ]
        .into_iter()
        .find(|prefix| tag.starts_with(prefix))
        {
            return Err(reserved(format!(
                "tags cannot set {prefix}*; use the title options instead"
            )));
        }
        // Only the server records whether a title's files follow its layout.
        if tag == scryer_domain::LIBRARY_LAYOUT_APPLIED_TAG {
            return Err(reserved(format!(
                "tags cannot set {}; it is recorded by the server",
                scryer_domain::LIBRARY_LAYOUT_APPLIED_TAG
            )));
        }
    }
    let parsed =
        scryer_domain::parse_title_tag_bag(tags, scryer_domain::TitleTagBagSource::Submitted);
    let label_count = parsed.labels.len();
    if label_count > scryer_application::MAX_USER_TAGS_PER_TITLE {
        return Err(to_gql_error(
            scryer_application::AppError::validation_refused(
                scryer_application::error_reasons::catalog::TITLE_CARRY_MOST_TAGS,
                format!(
                    "a title can carry at most {} tags; this change would leave it with {label_count}",
                    scryer_application::MAX_USER_TAGS_PER_TITLE
                ),
            ),
        ));
    }
    let mut options = parsed.options;
    options.library_layout_applied = false;
    options.community_layout_available = false;
    Ok(scryer_domain::TitleSettings {
        labels: parsed.labels,
        options,
    })
}

pub(crate) fn map_add_input(
    input: AddTitleInput,
    resolved_options: Option<ResolvedTitleOptionsInput>,
) -> GqlResult<NewTitle> {
    let AddTitleInput {
        name,
        facet,
        library_id: _,
        monitored,
        tags,
        options: _,
        external_ids,
        smg_id,
        tvdb_id,
        tmdb_id,
        imdb_id,
        source_hint: _,
        source_kind: _,
        source_title: _,
        min_availability,
        year,
        overview,
        sort_title,
        slug,
        runtime_minutes,
        language,
        content_status,
        link_same_film: _,
        disabled_quality_profile_keys: _,
    } = input;

    let parsed_facet = facet.into_domain();
    let settings = parse_submitted_title_tags(&tags)?;
    let tags = settings.labels;
    let mut options = settings.options;
    let root_folder_id = resolved_options
        .as_ref()
        .and_then(|options| options.root_folder_id.clone().flatten());
    let min_availability = resolved_options
        .as_ref()
        .and_then(|options| options.min_availability.clone())
        .unwrap_or(min_availability);
    if let Some(resolved) = resolved_options {
        resolved.to_application_patch().apply_to(&mut options);
    }

    let mut external_ids = external_ids
        .unwrap_or_default()
        .into_iter()
        .map(|item| item.into_domain())
        .collect::<Vec<_>>();
    // Every facet retains every external id it was added with. Series and anime
    // titles hold their imdb/tmdb/smg ids alongside tvdb: those ids flow on into
    // indexer search subjects, RSS candidate indexes, notification payloads and
    // the `externalIds` readback, none of which are facet-aware, and dropping
    // them here left a series unable to be matched by id at all.
    for (source, value) in [
        ("smg", smg_id.map(|id| id.to_string())),
        ("tvdb", tvdb_id),
        ("tmdb", tmdb_id.map(|id| id.to_string())),
        ("imdb", imdb_id),
    ] {
        let Some(value) = value
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            continue;
        };
        if !external_ids.iter().any(|external_id| {
            external_id.source.eq_ignore_ascii_case(source) && external_id.value == value
        }) {
            external_ids.push(ExternalId::new(source.to_string(), value));
        }
    }
    Ok(NewTitle {
        options,
        name,
        facet: parsed_facet,
        monitored,
        tags,
        external_ids,
        root_folder_id,
        min_availability,
        poster_url: None,
        year,
        overview,
        sort_title,
        slug,
        runtime_minutes,
        language,
        content_status,
    })
}

pub(crate) fn parse_download_source_kind(
    raw: Option<DownloadSourceKindValue>,
) -> Option<scryer_application::DownloadSourceKind> {
    raw.map(DownloadSourceKindValue::into_application)
}

#[cfg(test)]
mod tests {
    use super::map_add_input;
    use crate::types::{AddTitleInput, ExternalIdInput, MediaFacetValue};
    use scryer_domain::MediaFacet;

    fn add_input(facet: MediaFacetValue, external_ids: Vec<ExternalIdInput>) -> AddTitleInput {
        AddTitleInput {
            name: "Test".to_string(),
            facet,
            library_id: None,
            monitored: true,
            tags: Vec::new(),
            options: None,
            external_ids: Some(external_ids),
            smg_id: None,
            tvdb_id: None,
            tmdb_id: None,
            imdb_id: None,
            source_hint: None,
            source_kind: None,
            source_title: None,
            min_availability: None,
            year: None,
            overview: None,
            sort_title: None,
            slug: None,
            runtime_minutes: None,
            language: None,
            content_status: None,
            link_same_film: None,
            disabled_quality_profile_keys: None,
        }
    }

    /// The kind names the entity an id points at. A kindless domain id is a
    /// wildcard in the title store, so dropping the caller's kind here lets a
    /// movie id resolve onto a series that happens to share the source/value.
    #[test]
    fn map_add_input_carries_the_external_id_kind_into_the_domain_id() {
        let title = map_add_input(
            add_input(
                MediaFacetValue::Movie,
                vec![ExternalIdInput {
                    source: "tmdb".to_string(),
                    kind: Some("Movie".to_string()),
                    value: "880101".to_string(),
                }],
            ),
            None,
        )
        .expect("mapped title");

        assert_eq!(title.external_ids.len(), 1);
        assert_eq!(title.external_ids[0].source, "tmdb");
        assert_eq!(title.external_ids[0].kind.as_deref(), Some("movie"));
        assert_eq!(title.external_ids[0].value, "880101");
    }

    /// An omitted kind still means "unknown", which the store treats as a
    /// wildcard on purpose.
    #[test]
    fn map_add_input_leaves_an_omitted_external_id_kind_unset() {
        let title = map_add_input(
            add_input(
                MediaFacetValue::Movie,
                vec![ExternalIdInput {
                    source: "tmdb".to_string(),
                    kind: None,
                    value: "880101".to_string(),
                }],
            ),
            None,
        )
        .expect("mapped title");

        assert_eq!(title.external_ids[0].kind, None);
    }

    #[test]
    fn map_add_input_rejects_search_option_tags_in_raw_tags() {
        for tag in [
            "scryer:search-aliases:Fixture Alias",
            " scryer:search-languages:deu ",
        ] {
            let mut input = add_input(MediaFacetValue::Movie, Vec::new());
            input.tags = vec!["keep".to_string(), tag.to_string()];
            assert!(map_add_input(input, None).is_err(), "{tag}");
        }

        let mut input = add_input(MediaFacetValue::Movie, Vec::new());
        input.tags = vec!["Keep".to_string(), "scryer:monitor-type:all".to_string()];
        let title = map_add_input(input, None).expect("ordinary tags map");
        assert_eq!(title.tags, ["keep"]);
        // An unknown monitor value acted as every episode and no series movie.
        assert_eq!(
            title.options.monitor_type,
            Some(scryer_domain::MonitorType::AllEpisodesWithoutMovies)
        );
    }

    /// An empty monitor type entry kept a library's default monitoring off a
    /// new title, so it is a value of its own: every episode, no series movie.
    /// The API names none of the types only a bag produces.
    #[test]
    fn map_add_input_keeps_an_empty_monitor_type_entry_as_a_choice() {
        use crate::types::MonitorTypeValue;
        use scryer_domain::MonitorType;

        let mut input = add_input(MediaFacetValue::Anime, Vec::new());
        input.tags = vec!["scryer:monitor-type:".to_string()];
        let title = map_add_input(input, None).expect("an empty entry maps");
        assert_eq!(
            title.options.monitor_type,
            Some(MonitorType::AllEpisodesWithoutMovies)
        );

        for bag_only in [
            MonitorType::AllEpisodesWithoutMovies,
            MonitorType::MissingAndFutureEpisodesWithoutMovies,
            MonitorType::AdvancedWithoutMovies,
        ] {
            assert!(MonitorTypeValue::from_domain(bag_only).is_none());
        }
        assert!(
            MonitorTypeValue::from_domain(MonitorType::AllEpisodes)
                == Some(MonitorTypeValue::AllEpisodes)
        );
    }

    #[test]
    fn map_add_input_reads_settings_entries_into_typed_options() {
        let mut input = add_input(MediaFacetValue::Series, Vec::new());
        input.tags = vec![
            "Keep".to_string(),
            " SCRYER:Monitor-Type:futureEpisodes ".to_string(),
            "scryer:quality-profile:profile-fixture".to_string(),
            "scryer:season-folder:disabled".to_string(),
            "scryer:release-numbering:dvd".to_string(),
            "scryer:mal-score:8.5".to_string(),
            "keep".to_string(),
        ];
        let title = map_add_input(input, None).expect("settings entries map");
        assert_eq!(title.tags, ["keep"]);
        assert_eq!(
            title.options.monitor_type,
            Some(scryer_domain::MonitorType::FutureEpisodes)
        );
        assert_eq!(
            title.options.quality_profile_id.as_deref(),
            Some("profile-fixture")
        );
        assert_eq!(title.options.use_season_folders, Some(false));
        assert_eq!(
            title.options.release_numbering,
            Some(scryer_domain::ReleaseNumbering::Dvd)
        );
    }

    #[test]
    fn map_add_input_leaves_out_reserved_entries_no_setting_reads() {
        let mut input = add_input(MediaFacetValue::Series, Vec::new());
        input.tags = vec![
            "ember".to_string(),
            "scryer:unknown-setting:value".to_string(),
            "scryer:root-folder:/library/north".to_string(),
            "scryer:".to_string(),
            "root-folder:north".to_string(),
        ];
        let title = map_add_input(input, None).expect("unread entries are accepted");
        assert_eq!(title.tags, ["ember", "root-folder:north"]);
        assert_eq!(title.options, scryer_domain::TitleOptions::default());
    }

    #[test]
    fn map_add_input_refuses_the_entries_with_an_owner_of_their_own() {
        for tag in [
            "scryer:search-languages:deu",
            "scryer:search-aliases:Fixture Alias",
            "scryer:library-layout:applied",
        ] {
            let mut input = add_input(MediaFacetValue::Series, Vec::new());
            input.tags = vec![tag.to_string()];
            let error = map_add_input(input, None).err().expect(tag);
            let code = error
                .extensions
                .as_ref()
                .and_then(|extensions| extensions.get("reason"))
                .cloned();
            assert_eq!(
                code,
                Some(async_graphql::Value::from(
                    scryer_interface_core::refusal::INTERFACE_RESERVED_TAG
                )),
                "{tag}"
            );
        }
    }

    #[test]
    fn map_add_input_takes_fifty_labels_and_refuses_fifty_one() {
        let bag = |count: usize| {
            let mut tags = (0..count)
                .map(|index| format!("label-{index}"))
                .collect::<Vec<_>>();
            // Neither a repeat nor a setting counts as a label.
            tags.push("label-0".to_string());
            tags.push("scryer:quality-profile:fixture".to_string());
            tags
        };
        let mut input = add_input(MediaFacetValue::Series, Vec::new());
        input.tags = bag(50);
        let mapped = map_add_input(input, None).expect("fifty labels should map");
        assert_eq!(mapped.tags.len(), 50);

        let mut input = add_input(MediaFacetValue::Series, Vec::new());
        input.tags = bag(51);
        let error = map_add_input(input, None)
            .err()
            .expect("fifty-one labels should be refused");
        assert_eq!(
            error
                .extensions
                .as_ref()
                .and_then(|extensions| extensions.get("reason"))
                .cloned(),
            Some(async_graphql::Value::from("CATALOG_TITLE_CARRY_MOST_TAGS"))
        );
    }

    #[test]
    fn media_facet_value_maps_series_to_series_domain() {
        assert_eq!(MediaFacetValue::Series.into_domain(), MediaFacet::Series);
    }
}
