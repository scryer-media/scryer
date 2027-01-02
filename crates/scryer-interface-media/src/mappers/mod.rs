use crate::types::*;
use chrono::{DateTime, Utc};
use graphql_turbo::ID;
use scryer_application::stored_paths::stored_path_to_path_buf;
use scryer_application::{
    ActivityEvent, ActivityWindowCounts, AppUseCase, BackupInfo, CapacityCaveat,
    CatalogDiscoveryGroup, CatalogDiscoveryGroupKind, CatalogDiscoveryQuery,
    CatalogDiscoveryResult, CatalogDiscoverySurface, DashboardActivityStats, DeletePreview,
    DiscoveryBrowseLabel, DiscoveryBrowseLabelFamily, DiscoveryConditions, DiscoveryFacetRecord,
    DiscoveryHomeFilterOptions, DiscoveryHomeFilters, DiscoveryHomeQuery, DiscoveryHomeResult,
    DiscoveryItemDetailQuery, DiscoveryItemRecord, DiscoveryItemsQuery, DiscoveryItemsResult,
    DiscoveryNumberCondition, DiscoveryNumberField, DiscoverySectionItemsQuery,
    DiscoverySectionResult, DiscoverySectionSeed, DiscoverySectionSort, DiscoverySyncStateRecord,
    DiscoverySyncStatus, DiscoveryTextCondition, DiscoveryTextField, DiscoveryValueCondition,
    DiscoveryValueField, DownloadClientRoutingSettingsEntry, EpisodeMediaAvailability,
    EpisodeMediaAvailabilityState, FacetScoringPersonaSelection, IgnorePendingImportResult,
    ImageProxyKind, ImageProxyOwnerType, IndexerRoutingSettingsEntry, IndexerSearchResult,
    JobDefinition, JobRun, LibraryPathsSettings, LibraryScanSummary, LibrarySettings,
    ManualPluginPreview, MediaRequestCounts, MediaSettings, ParsedEpisodeMetadata,
    ParsedReleaseMetadata, PendingImportConnection, PendingImportCounts, PendingImportItem,
    PendingImportSearchAttempt, PendingRelease, PluginCatalogStatus, ProxyTestResult,
    QualityProfile, QualityProfileCriteria, QualityProfileDecision, QualityProfileSelection,
    QualityProfileSettings, RegistryPlugin, RenameApplyItemResult, RenameApplyResult, RenamePlan,
    RenamePlanItem, ResolvePendingImportResult, RssSyncReport, ScoringEntry, ScoringSource,
    ServiceSettings, SmgScryerUpdateNotice, SmgVersionCompatibilityNotice, StorageRootUsage,
    SubmissionScope, SystemHealth, TitleCredit, TitleHistoryPage, TitleRatingSummary,
    TitleReleaseBlocklistEntry,
};
use scryer_domain::{
    CalendarEpisode, Collection, ConfigFieldDef, ConfigFieldType, DomainEvent,
    DownloadClientConfig, DownloadQueueItem, Episode, IndexerConfig, Library, MediaFacet,
    MediaRequest, PluginInstallation, PluginSupportTier, PostImportTracking, ProxyConfig,
    RulePackInstallation, RuleSet, SeasonPackSeedMode, SeedGoalMetAction, SeedingProfile,
    SubtitleProviderConfig, Title, TitleHistoryRecord, User,
};
use scryer_rules;
use serde_json::Value;

mod acquisition;
pub mod condition_inputs;
mod configuration;
mod discovery;
mod identity;
mod library;
mod lifecycle_rules;
mod lists;
mod location;
mod request_rules;
mod runtime;
mod scalars;
pub mod title_catalog_filter;

pub use acquisition::*;
pub use configuration::*;
pub use discovery::*;
pub use identity::*;
pub use library::*;
pub use lifecycle_rules::*;
pub use lists::*;
pub use location::*;
pub use request_rules::*;
pub use runtime::*;
pub use scalars::parse_iso_date;

use scalars::{parse_date, parse_datetime, parse_optional_datetime, parse_required_datetime};

#[cfg(test)]
mod tests {
    use super::discovery::{
        discovery_surface_value, from_discovery_section_seed, preferred_discovery_poster_source,
    };
    use super::{
        discovery_home_query_from_input, from_download_queue_item, from_import_record,
        from_indexer_config_with_fields, from_proxy_config, from_title_history_record,
        from_wanted_item, provider_config_values_from_json_with_fields,
        provider_config_values_to_json, provider_config_values_to_string_map,
    };
    use crate::types::{
        BoolConfigValuePayload, DiscoveryHomeFiltersInput, DiscoveryHomeInput,
        DiscoverySurfaceValue, FloatConfigValuePayload, ImportSourceFaultValue,
        IntConfigValuePayload, MediaFacetValue, PluginConfigFieldTypeValue,
        ProviderConfigFieldValue, ProviderConfigValueInput, SecretConfigValuePayload,
    };
    use crate::types::{
        DiscoveryNumberConditionInput, DiscoveryNumberFieldValue, DiscoveryTextConditionInput,
        DiscoveryTextFieldValue, DiscoveryValueConditionInput, DiscoveryValueFieldValue,
        TitleCatalogMatchValue, TitleCatalogNumberOperatorValue, TitleCatalogRatingConditionInput,
        TitleCatalogTextOperatorValue,
    };
    use chrono::Utc;
    use scryer_application::{
        AcquisitionScopeState, AcquisitionScopeStatus, DiscoveryNumberCondition,
        DiscoveryNumberField, DiscoverySectionSeed, DiscoveryTextCondition, DiscoveryTextField,
        DiscoveryValueCondition, DiscoveryValueField,
    };
    use scryer_domain::{
        ChallengeSolverProtocol, CompletedDownload, ConfigFieldDef, ConfigFieldType,
        ConfigFieldValueSource, ImportRecord, ImportStatus, ImportType, IndexerConfig, MediaFacet,
        ProxyConfig, ProxyProviderType, TitleHistoryEventType, TitleHistoryRecord,
    };
    use serde_json::{Value, json};

    fn config_field(key: &str, label: &str, field_type: ConfigFieldType) -> ConfigFieldDef {
        ConfigFieldDef {
            key: key.to_string(),
            label: label.to_string(),
            field_type,
            required: field_type == ConfigFieldType::Password,
            default_value: None,
            value_source: ConfigFieldValueSource::User,
            role: None,
            host_binding: None,
            options: Vec::new(),
            help_text: None,
            ..Default::default()
        }
    }

    fn config_input(key: &str) -> ProviderConfigValueInput {
        ProviderConfigValueInput {
            key: key.to_string(),
            string_value: None,
            bool_value: None,
            int_value: None,
            float_value: None,
            secret_value: None,
            clear_secret: None,
        }
    }

    #[test]
    fn discovery_posters_prefer_tmdb_paths_over_tvdb_urls() {
        assert_eq!(
            preferred_discovery_poster_source(
                Some("/poster.jpg"),
                Some("https://artworks.thetvdb.com/banners/poster.jpg"),
            )
            .as_deref(),
            Some("https://image.tmdb.org/t/p/original/poster.jpg")
        );
    }

    #[test]
    fn discovery_posters_retain_the_supplied_url_without_a_tmdb_path() {
        assert_eq!(
            preferred_discovery_poster_source(
                Some("not-a-tmdb-path"),
                Some("https://artworks.thetvdb.com/banners/poster.jpg"),
            )
            .as_deref(),
            Some("https://artworks.thetvdb.com/banners/poster.jpg")
        );
    }

    fn wanted_item_fixture() -> AcquisitionScopeState {
        AcquisitionScopeState {
            id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            title_name: Some("Example".to_string()),
            title_slug: Some("example".to_string()),
            title_facet: Some("movie".to_string()),
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: "2026-06-19T00:00:00Z".to_string(),
            updated_at: "2026-06-19T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn title_history_carries_the_import_source_fault() {
        let mut record = title_history_record_fixture();
        assert_eq!(
            from_title_history_record(record.clone())
                .expect("mapped")
                .import_source_fault,
            None
        );
        record.import_source_fault = Some(scryer_domain::ImportSourceFault::TimedOut);
        assert_eq!(
            from_title_history_record(record)
                .expect("mapped")
                .import_source_fault,
            Some(ImportSourceFaultValue::TimedOut)
        );
    }

    fn title_history_record_fixture() -> TitleHistoryRecord {
        TitleHistoryRecord {
            id: "history-1".to_string(),
            title_id: Some("title-1".to_string()),
            title_name: Some("Example".to_string()),
            poster_url: None,
            library_id: None,
            facet: None,
            size_bytes: None,
            episode_id: None,
            episode_ids: Vec::new(),
            collection_id: None,
            event_type: TitleHistoryEventType::Grabbed,
            actor_kind: None,
            actor_user_id: None,
            actor_display_name: None,
            source_title: None,
            display_title: None,
            source_system: None,
            source_ref: None,
            source_hint: None,
            quality: None,
            download_id: None,
            client_id: None,
            client_name: None,
            import_id: None,
            skip_reason: None,
            retry_requires_password: false,
            failure_reason: None,
            failure_reason_code: None,
            import_source_fault: None,
            blocklist_reason: None,
            source_path: None,
            dest_path: None,
            file_placements: Vec::new(),
            data_json: None,
            occurred_at: "2026-06-19T00:00:00Z".to_string(),
            created_at: "2026-06-19T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn provider_config_projection_redacts_secret_values() {
        let fields = vec![
            config_field("api_key", "API key", ConfigFieldType::Password),
            config_field("base_url", "Base URL", ConfigFieldType::String),
        ];
        let values = provider_config_values_from_json_with_fields(
            Some(
                r#"{
                  "api_key": "super-secret",
                  "username": "operator",
                  "base_url": "https://example.test",
                  "enabled": true,
                  "retries": 3,
                  "ratio": 1.5,
                  "metadata": {"nested": true}
                }"#,
            ),
            &fields,
        );

        let field = |key: &str| {
            values
                .iter()
                .find(|value| value.key == key)
                .unwrap_or_else(|| panic!("{key} should be present"))
        };

        let api_key = field("api_key");
        assert_eq!(api_key.label.as_deref(), Some("API key"));
        assert!(matches!(
            api_key.field_type,
            Some(PluginConfigFieldTypeValue::Password)
        ));
        assert!(api_key.required);
        assert!(matches!(
            api_key.value,
            Some(ProviderConfigFieldValue::Secret(SecretConfigValuePayload {
                stored: true
            }))
        ));
        let username = field("username");
        assert!(matches!(
            username.value,
            Some(ProviderConfigFieldValue::Secret(SecretConfigValuePayload {
                stored: true
            }))
        ));

        let base_url = field("base_url");
        match &base_url.value {
            Some(ProviderConfigFieldValue::String(payload)) => {
                assert_eq!(payload.value, "https://example.test");
            }
            _ => panic!("base_url should be a string value"),
        }
        assert!(matches!(
            field("enabled").value,
            Some(ProviderConfigFieldValue::Bool(BoolConfigValuePayload {
                value: true
            }))
        ));
        assert!(matches!(
            field("retries").value,
            Some(ProviderConfigFieldValue::Int(IntConfigValuePayload {
                value: 3
            }))
        ));
        assert!(
            matches!(field("ratio").value, Some(ProviderConfigFieldValue::Float(FloatConfigValuePayload { value })) if value == 1.5)
        );
        let metadata = field("metadata");
        assert!(metadata.value.is_none());
    }

    #[test]
    fn download_client_without_field_definitions_shows_no_stored_string() {
        let client = |client_type: &str| scryer_domain::DownloadClientConfig {
            id: "client-1".into(),
            name: "Synthetic client".into(),
            client_type: client_type.into(),
            config_json: json!({
                "host": "h.invalid",
                "cookie": "c1",
                "passkey": "p1",
                "use_ssl": true,
            })
            .to_string(),
            client_priority: 0,
            is_enabled: true,
            status: Default::default(),
            last_error: None,
            last_seen_at: None,
            proxy_config_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let value_of = |payload: &crate::types::DownloadClientConfigPayload, key: &str| {
            payload
                .config
                .iter()
                .find(|value| value.key == key)
                .unwrap_or_else(|| panic!("{key} should be present"))
                .value
                .clone()
        };
        let stored_secret = |value: Option<ProviderConfigFieldValue>| {
            matches!(
                value,
                Some(ProviderConfigFieldValue::Secret(SecretConfigValuePayload {
                    stored: true
                }))
            )
        };

        let orphaned =
            super::from_download_client_config_with_fields(client("synthetic-orphan"), &[], None);
        for key in ["host", "cookie", "passkey"] {
            assert!(stored_secret(value_of(&orphaned, key)), "{key} is redacted");
        }
        assert!(matches!(
            value_of(&orphaned, "use_ssl"),
            Some(ProviderConfigFieldValue::Bool(BoolConfigValuePayload {
                value: true
            }))
        ));
        let mut stored_keys = orphaned.stored_secret_keys.clone();
        stored_keys.sort();
        assert_eq!(stored_keys, ["cookie", "host", "passkey"]);

        // A loaded plugin's definitions still decide, and built-in clients keep
        // their key-name rules.
        let loaded = super::from_download_client_config_with_fields(
            client("synthetic-orphan"),
            &[config_field("host", "Host", ConfigFieldType::String)],
            None,
        );
        assert!(
            matches!(value_of(&loaded, "host"), Some(ProviderConfigFieldValue::String(payload)) if payload.value == "h.invalid")
        );
        let native = super::from_download_client_config_with_fields(client("nzbget"), &[], None);
        assert!(
            matches!(value_of(&native, "host"), Some(ProviderConfigFieldValue::String(payload)) if payload.value == "h.invalid")
        );
    }

    #[test]
    fn provider_config_inputs_use_secret_value_and_clear_secret() {
        let mut secret = config_input("api_key");
        secret.secret_value = Some("replacement-secret".to_string());
        let mut cleared = config_input("optional_password");
        cleared.clear_secret = Some(true);
        let mut base_url = config_input("base_url");
        base_url.string_value = Some("https://example.test".to_string());

        let raw = provider_config_values_to_json(vec![secret, cleared, base_url])
            .expect("typed config values should serialize");
        let value: Value = serde_json::from_str(&raw).expect("config should be valid json");

        assert_eq!(value["api_key"], json!("replacement-secret"));
        assert_eq!(value["optional_password"], Value::Null);
        assert_eq!(value["base_url"], json!("https://example.test"));
    }

    #[test]
    fn provider_config_inputs_flatten_to_plugin_strings_without_cleared_secrets() {
        let mut definition = config_input("definition");
        definition.string_value = Some("alpha".to_string());
        let mut enabled = config_input("enabled");
        enabled.bool_value = Some(true);
        let mut limit = config_input("limit");
        limit.int_value = Some(50);
        let mut cleared = config_input("cookie");
        cleared.clear_secret = Some(true);

        let values =
            provider_config_values_to_string_map(vec![definition, enabled, limit, cleared])
                .expect("typed config values should flatten");

        assert_eq!(
            values.into_iter().collect::<Vec<_>>(),
            vec![
                ("definition".to_string(), "alpha".to_string()),
                ("enabled".to_string(), "true".to_string()),
                ("limit".to_string(), "50".to_string()),
            ]
        );
    }

    #[test]
    fn provider_config_inputs_reject_ambiguous_secret_values() {
        let mut value = config_input("api_key");
        value.secret_value = Some("replacement-secret".to_string());
        value.string_value = Some("projected-secret".to_string());

        let err = provider_config_values_to_json(vec![value])
            .expect_err("ambiguous config values should be rejected");
        assert!(
            err.to_string()
                .contains("config value 'api_key' must provide exactly one value"),
            "{err}"
        );
    }

    #[test]
    fn wanted_item_mapper_rejects_invalid_persisted_media_type() {
        let mut item = wanted_item_fixture();
        item.media_type = "mystery".to_string();

        let err = match from_wanted_item(item) {
            Ok(_) => panic!("invalid media type should be rejected"),
            Err(err) => err,
        };
        assert!(
            err.to_string()
                .contains("invalid wanted item media_type 'mystery'"),
            "{err}"
        );
    }

    #[test]
    fn title_history_mapper_rejects_invalid_persisted_timestamps() {
        let mut record = title_history_record_fixture();
        record.occurred_at = "not-a-date".to_string();

        let err = match from_title_history_record(record) {
            Ok(_) => panic!("invalid timestamp should be rejected"),
            Err(err) => err,
        };
        assert!(
            err.to_string()
                .contains("invalid title history occurred_at timestamp"),
            "{err}"
        );
    }

    #[test]
    fn title_history_mapper_reads_the_recorded_quality_profile_key() {
        let mut record = title_history_record_fixture();
        record.data_json = Some(
            r#"{"type":"release_grabbed","data":{"profile_slot":"q00000000000000c1"}}"#.to_string(),
        );
        let payload = from_title_history_record(record).expect("record should map");
        assert_eq!(payload.profile_slot.as_str(), "q00000000000000c1");
        assert!(payload.quality_profile.is_none());

        let mut record = title_history_record_fixture();
        record.data_json = Some(r#"{"type":"release_grabbed","data":{}}"#.to_string());
        let payload = from_title_history_record(record).expect("record should map");
        assert!(payload.profile_slot.is_main());
    }

    #[test]
    fn from_import_record_uses_release_folder_for_numeric_weaver_job_name() {
        let payload = CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "weaver".to_string(),
            client_id: String::new(),
            download_client_item_id: "10495".to_string(),
            download_id: None,
            name: "10495".to_string(),
            release_name: None,
            dest_dir: "/downloads/Example.Show.S01E01.1080p.WEB-DL".to_string(),
            category: Some("anime".to_string()),
            size_bytes: None,
            completed_at: None,
            parameters: vec![("*scryer_facet".to_string(), "anime".to_string())],
            posted_file_names: Vec::new(),
        };
        let record = ImportRecord {
            id: "import-1".to_string(),
            source_client_id: None,
            source_system: "weaver".to_string(),
            source_ref: "10495".to_string(),
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            import_type: ImportType::SeriesDownload,
            status: ImportStatus::Completed,
            payload_json: serde_json::to_string(&payload).expect("serialize completed download"),
            result_json: None,
            started_at: None,
            finished_at: None,
            created_at: "2026-04-27T20:17:00Z".to_string(),
            updated_at: "2026-04-27T20:17:00Z".to_string(),
        };

        let mapped = from_import_record(record);
        assert_eq!(
            mapped.source_title.as_deref(),
            Some("Example.Show.S01E01.1080p.WEB-DL")
        );
        assert!(matches!(mapped.facet, Some(MediaFacetValue::Anime)));
    }

    /// A failed import's record names why its source could not be read, and a
    /// result without that field, or with a code this build does not know,
    /// still reads.
    #[test]
    fn from_import_record_carries_the_source_fault() {
        let record = |extra: &str| ImportRecord {
            id: "import-1".to_string(),
            source_client_id: None,
            source_system: "weaver".to_string(),
            source_ref: "10495".to_string(),
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            import_type: ImportType::SeriesDownload,
            status: ImportStatus::Failed,
            payload_json: "{}".to_string(),
            result_json: Some(format!(
                r#"{{"import_id":"import-1","decision":"failed","source_path":"/downloads/synthetic","episode_ids":[],"error_message":"unreadable"{extra},"started_at":"2026-09-17T00:00:00Z","completed_at":"2026-09-17T00:00:00Z"}}"#
            )),
            started_at: None,
            finished_at: None,
            created_at: "2026-04-27T20:17:00Z".to_string(),
            updated_at: "2026-04-27T20:17:00Z".to_string(),
        };
        for fault in scryer_domain::ImportSourceFault::ALL {
            let mapped =
                from_import_record(record(&format!(r#","source_fault":"{}""#, fault.code())));
            assert_eq!(
                mapped.source_fault,
                Some(ImportSourceFaultValue::from_domain(fault))
            );
            // The GraphQL value is the stored code itself.
            assert_eq!(
                graphql_turbo::Name::new(fault.code()),
                match graphql_turbo::InputType::to_value(&ImportSourceFaultValue::from_domain(
                    fault
                ))
                .expect("an enum value")
                {
                    graphql_turbo::Value::Enum(name) => name,
                    other => panic!("not an enum value: {other:?}"),
                }
            );
        }
        for extra in ["", r#","source_fault":"IMPORT_SOURCE_FROM_LATER""#] {
            let mapped = from_import_record(record(extra));
            assert_eq!(mapped.source_fault, None, "{extra}");
            assert_eq!(mapped.error_message.as_deref(), Some("unreadable"));
        }
    }

    #[test]
    fn discovery_home_filters_require_valid_ranges() {
        let invalid_rating = discovery_home_query_from_input(Some(DiscoveryHomeInput {
            filters: Some(DiscoveryHomeFiltersInput {
                minimum_rating: Some(10.1),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .expect_err("ratings above ten must be rejected");
        assert!(invalid_rating.to_string().contains("minimumRating"));

        let invalid_years = discovery_home_query_from_input(Some(DiscoveryHomeInput {
            filters: Some(DiscoveryHomeFiltersInput {
                minimum_year: Some(2025),
                maximum_year: Some(2024),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .expect_err("inverted years must be rejected");
        assert!(invalid_years.to_string().contains("minimumYear"));

        let invalid_limit = discovery_home_query_from_input(Some(DiscoveryHomeInput {
            limit_per_section: Some(0),
            ..Default::default()
        }))
        .expect_err("zero card limits must be rejected");
        assert!(invalid_limit.to_string().contains("limitPerSection"));

        let blank_tag_key = discovery_home_query_from_input(Some(DiscoveryHomeInput {
            filters: Some(DiscoveryHomeFiltersInput {
                genre_tag_keys: Some(vec!["  ".to_string()]),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .expect_err("blank canonical tag keys must be rejected");
        assert!(blank_tag_key.to_string().contains("genreTagKeys"));
    }

    #[test]
    fn discovery_home_filters_map_media_enums_and_canonical_tag_keys() {
        let query = discovery_home_query_from_input(Some(DiscoveryHomeInput {
            filters: Some(DiscoveryHomeFiltersInput {
                content_types: Some(vec![MediaFacetValue::Anime, MediaFacetValue::Movie]),
                genre_tag_keys: Some(vec!["Canonical:Genre:Drama".to_string()]),
                theme_tag_keys: Some(vec!["canonical:theme:found-family".to_string()]),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .expect("semantic filters should map");

        assert_eq!(query.filters.content_types, ["anime", "movie"]);
        assert_eq!(query.filters.genre_tag_keys, ["Canonical:Genre:Drama"]);
        assert_eq!(
            query.filters.theme_tag_keys,
            ["canonical:theme:found-family"]
        );
    }

    #[test]
    fn discovery_home_filters_map_builder_conditions() {
        let filters = |filters: DiscoveryHomeFiltersInput| {
            discovery_home_query_from_input(Some(DiscoveryHomeInput {
                filters: Some(filters),
                ..Default::default()
            }))
        };
        let query = filters(DiscoveryHomeFiltersInput {
            exclude_genre_tag_keys: Some(vec![" canonical:genre:comedy ".to_string()]),
            ratings: Some(vec![TitleCatalogRatingConditionInput {
                source: "IMDb".to_string(),
                operator: TitleCatalogNumberOperatorValue::AtLeast,
                value: 7.5,
                maximum: None,
                minimum_votes: Some(0),
            }]),
            ratings_match: Some(TitleCatalogMatchValue::Any),
            ratings_include_unrated: Some(true),
            values: Some(vec![
                DiscoveryValueConditionInput {
                    field: DiscoveryValueFieldValue::AgeRating,
                    include: None,
                    exclude: Some(vec!["R".to_string(), " R ".to_string()]),
                },
                DiscoveryValueConditionInput {
                    field: DiscoveryValueFieldValue::Country,
                    include: Some(Vec::new()),
                    exclude: None,
                },
            ]),
            texts: Some(vec![DiscoveryTextConditionInput {
                field: DiscoveryTextFieldValue::OriginalTitle,
                operator: TitleCatalogTextOperatorValue::DoesNotStartWith,
                value: " The ".to_string(),
            }]),
            numbers: Some(vec![DiscoveryNumberConditionInput {
                field: DiscoveryNumberFieldValue::CertificationLevel,
                operator: TitleCatalogNumberOperatorValue::Between,
                value: 1.0,
                maximum: Some(2.0),
            }]),
            ..Default::default()
        })
        .expect("builder conditions should map");
        let conditions = query.filters.conditions;
        assert_eq!(
            conditions.exclude_genre_tag_keys,
            ["canonical:genre:comedy"]
        );
        assert_eq!(conditions.ratings.len(), 1);
        assert_eq!(conditions.ratings[0].source, "imdb");
        assert_eq!(conditions.ratings[0].minimum_votes, None);
        assert!(conditions.ratings_match_any && conditions.ratings_keep_unrated);
        assert_eq!(
            conditions.values,
            [DiscoveryValueCondition {
                field: DiscoveryValueField::AgeRating,
                include: Vec::new(),
                exclude: vec!["R".to_string()],
            }],
            "an empty condition is dropped and values are deduplicated"
        );
        assert_eq!(
            conditions.texts,
            [DiscoveryTextCondition {
                field: DiscoveryTextField::OriginalTitle,
                operator: scryer_application::TitleCatalogTextOperator::StartsWith,
                value: "The".to_string(),
                negate: true,
            }]
        );
        assert_eq!(
            conditions.numbers,
            [DiscoveryNumberCondition {
                field: DiscoveryNumberField::CertificationLevel,
                comparison: scryer_application::TitleCatalogNumberComparison::Between(1.0, 2.0),
            }]
        );

        let refused = |input: DiscoveryHomeFiltersInput| {
            filters(input)
                .expect_err("the input should be refused")
                .validation_reason()
        };
        assert_eq!(
            refused(DiscoveryHomeFiltersInput {
                ratings: Some(vec![TitleCatalogRatingConditionInput {
                    source: "example-source".to_string(),
                    operator: TitleCatalogNumberOperatorValue::AtLeast,
                    value: 1.0,
                    maximum: None,
                    minimum_votes: None,
                }]),
                ..Default::default()
            }),
            Some(scryer_interface_core::refusal::InterfaceReason::FilterRatingSourceUnknown.code())
        );
        assert_eq!(
            refused(DiscoveryHomeFiltersInput {
                texts: Some(vec![DiscoveryTextConditionInput {
                    field: DiscoveryTextFieldValue::Title,
                    operator: TitleCatalogTextOperatorValue::Contains,
                    value: "  ".to_string(),
                }]),
                ..Default::default()
            }),
            Some(scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank.code())
        );
        assert_eq!(
            refused(DiscoveryHomeFiltersInput {
                exclude_genre_tag_keys: Some(vec![" ".to_string()]),
                ..Default::default()
            }),
            Some(scryer_interface_core::refusal::InterfaceReason::DiscoveryFilterBlank.code())
        );
        assert_eq!(
            refused(DiscoveryHomeFiltersInput {
                exclude_theme_tag_keys: Some(
                    (0..=500)
                        .map(|index| format!("canonical:theme:{index}"))
                        .collect()
                ),
                ..Default::default()
            }),
            Some(scryer_interface_core::refusal::InterfaceReason::FilterConditionsTooMany.code())
        );
    }

    #[test]
    fn discovery_home_section_maps_mixed_surface() {
        let surface =
            discovery_surface_value("mixed").expect("mixed is a supported discovery home surface");

        assert!(matches!(surface, DiscoverySurfaceValue::Mixed));
    }

    #[test]
    fn a_discovery_section_seed_keeps_its_title_and_library_facet() {
        for (facet, expected) in [
            (MediaFacet::Movie, MediaFacetValue::Movie),
            (MediaFacet::Series, MediaFacetValue::Series),
            (MediaFacet::Anime, MediaFacetValue::Anime),
        ] {
            let payload = from_discovery_section_seed(DiscoverySectionSeed {
                title_id: "title-1".to_string(),
                title: "Example Title".to_string(),
                facet,
            });
            assert_eq!(payload.title_id.as_str(), "title-1");
            assert_eq!(payload.title, "Example Title");
            assert!(payload.facet == expected);
        }
    }

    #[test]
    fn discovery_home_section_rejects_unknown_surface_without_panicking() {
        let error = discovery_surface_value("unknown")
            .err()
            .expect("unknown surfaces must be returned as validation errors");

        assert!(error.to_string().contains("unsupported surface"));
    }

    #[test]
    fn discovery_home_rejects_unknown_media_facets_without_panicking() {
        let error = super::discovery::discovery_home_media_facet("documentary", "card targetKind")
            .err()
            .expect("unsupported media facets must be returned as validation errors");

        assert!(error.to_string().contains("card targetKind"));
    }

    fn torrent_queue_item() -> scryer_domain::DownloadQueueItem {
        scryer_domain::DownloadQueueItem {
            post_processing_stage: None,
            supports_pause: true,
            supports_resume: true,
            client_job_protocol: None,
            id: "qbittorrent:abc".to_string(),
            title_id: None,
            episode_id: None,
            title_name: "Example".to_string(),
            facet: None,
            category: None,
            client_id: "client-1".to_string(),
            client_name: "qBittorrent".to_string(),
            client_type: "qbittorrent".to_string(),
            state: scryer_domain::DownloadQueueState::Completed,
            progress_percent: 100,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: Some(1024),
            downloaded_bytes: None,
            remaining_seconds: Some(0),
            queued_at: None,
            last_updated_at: None,
            attention_required: false,
            attention_reason: None,
            attention_reason_code: None,
            download_client_item_id: "abc".to_string(),
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            source_provider: None,
            is_scryer_origin: true,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: Vec::new(),
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        }
    }

    #[test]
    fn the_queue_payload_carries_seeding_progress_and_its_goals() {
        let mut item = torrent_queue_item();
        item.seeding = Some(scryer_domain::DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(0.75),
            seed_time_seconds: Some(5_400),
            is_private: Some(true),
            uploaded_bytes: Some(768),
            completed_at: None,
            torrent_gone: false,
            seed_goal_ratio: Some(2.0),
            seed_goal_seconds: Some(86_400),
            never_remove: false,
        });

        let payload = from_download_queue_item(item);

        assert_eq!(payload.seed_ratio, Some(0.75));
        assert_eq!(payload.seed_ratio_goal, Some(2.0));
        assert_eq!(payload.seed_time_seconds.map(|value| value.0), Some(5_400));
        assert_eq!(
            payload.seed_time_goal_seconds.map(|value| value.0),
            Some(86_400)
        );
        assert_eq!(payload.is_private, Some(true));
        assert!(matches!(
            payload.seeding_state,
            Some(crate::types::DownloadSeedingStateValue::Seeding)
        ));
    }

    #[test]
    fn a_warned_row_reaches_the_api_as_warning_and_not_as_a_failure() {
        let mut item = torrent_queue_item();
        item.state = scryer_domain::DownloadQueueState::Warning;
        item.progress_percent = 42;
        item.attention_required = true;
        item.attention_reason = Some("files are missing from the save path".to_string());

        let payload = from_download_queue_item(item);

        assert!(matches!(
            payload.state,
            crate::types::DownloadQueueStateValue::Warning
        ));
        assert!(matches!(
            payload.display_state,
            crate::types::DownloadDisplayStateValue::Warning
        ));
        assert_eq!(
            payload.attention_reason.as_deref(),
            Some("files are missing from the save path")
        );
    }

    #[test]
    fn a_row_without_seeding_information_leaves_every_new_field_null() {
        let payload = from_download_queue_item(torrent_queue_item());

        assert_eq!(payload.seed_ratio, None);
        assert_eq!(payload.seed_ratio_goal, None);
        assert_eq!(payload.seed_time_seconds.map(|value| value.0), None);
        assert_eq!(payload.seed_time_goal_seconds.map(|value| value.0), None);
        assert_eq!(payload.is_private, None);
        assert!(payload.seeding_state.is_none());
    }

    fn prowlarr_child_indexer(managed_metadata: serde_json::Value) -> IndexerConfig {
        let now = Utc::now();
        IndexerConfig {
            id: "idx-managed".to_string(),
            name: "Managed child".to_string(),
            provider_type: "torznab".to_string(),
            base_url: "https://example.invalid".to_string(),
            api_key_encrypted: None,
            rate_limit_seconds: None,
            rate_limit_burst: None,
            max_queries_per_minute: None,
            max_requests_per_month: None,
            max_grabs_per_month: None,
            max_requests_per_day: None,
            max_grabs_per_day: None,
            disabled_until: None,
            is_enabled: true,
            enable_interactive_search: true,
            enable_auto_search: true,
            proxy_config_id: None,
            download_client_id: None,
            seeding_profile_id: None,
            managed_parent_config_id: Some("prowlarr-parent".to_string()),
            managed_child_key: Some("7".to_string()),
            managed_metadata_json: Some(managed_metadata.to_string()),
            caps_snapshot_json: None,
            last_health_status: None,
            last_error_message: None,
            last_error_code: None,
            last_error_at: None,
            config_json: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn managed_by_prowlarr_is_claimed_for_goals_only() {
        // The indexer dropdown reads this flag to say "Managed by Prowlarr" and
        // lock the seeding-profile picker. An imported `appMinimumSeeders` is an
        // admission threshold, not a seed goal, so on its own it must leave the
        // picker free.
        let goals = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7, "seed_ratio": 1.5 })),
            &[],
        );
        assert!(goals.has_prowlarr_seed_criteria);

        let minimum_only = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7, "minimum_seeders": 4 })),
            &[],
        );
        assert!(!minimum_only.has_prowlarr_seed_criteria);

        let nothing = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7 })),
            &[],
        );
        assert!(!nothing.has_prowlarr_seed_criteria);
    }

    #[test]
    fn the_imported_minimum_seeders_reads_back_on_the_indexer_payload() {
        // The flag above deliberately says nothing about admission, so the
        // imported threshold needs its own field or the operator cannot see
        // what governs the row.
        let imported = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7, "minimum_seeders": 4 })),
            &[],
        );
        assert_eq!(imported.prowlarr_minimum_seeders, Some(4));

        let absent = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7, "seed_ratio": 1.5 })),
            &[],
        );
        assert_eq!(absent.prowlarr_minimum_seeders, None);

        // Zero is Prowlarr's "do not enforce", not "inherit", so it must survive
        // the trip as `Some(0)` rather than collapsing into null.
        let disabled = from_indexer_config_with_fields(
            prowlarr_child_indexer(json!({ "indexer_id": 7, "minimum_seeders": 0 })),
            &[],
        );
        assert_eq!(disabled.prowlarr_minimum_seeders, Some(0));
    }

    fn proxy_config(
        provider_type: ProxyProviderType,
        username: Option<&str>,
        password: Option<&str>,
    ) -> ProxyConfig {
        ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "proxy-1".to_string(),
            name: "Gateway".to_string(),
            provider_type,
            protocol: provider_type
                .is_challenge_solver()
                .then_some(ChallengeSolverProtocol::RequestSolutionV1),
            base_url: "socks5://gateway:1080".to_string(),
            request_timeout_seconds: 60,
            is_enabled: true,
            username_encrypted: username.map(str::to_string),
            password_encrypted: password.map(str::to_string),
            remote_dns: true,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
        }
    }

    #[test]
    fn proxy_payload_reports_stored_credentials_without_exposing_them() {
        let payload = from_proxy_config(proxy_config(
            ProxyProviderType::Socks5,
            Some("operator"),
            Some("hunter2"),
        ));

        assert!(payload.has_credentials);
        assert!(payload.remote_dns);
        assert_eq!(payload.protocol, None);
        // The point of the flag: no field on the payload carries the secret, so
        // rendering every string-bearing field must not surface either value.
        let rendered = format!(
            "{}|{}|{}|{:?}|{:?}|{:?}",
            payload.name,
            payload.provider_type,
            payload.base_url,
            payload.protocol,
            payload.last_health_status,
            payload.last_error_message
        );
        assert!(!rendered.contains("operator"));
        assert!(!rendered.contains("hunter2"));

        // A username alone still counts as "credentials set".
        let username_only = from_proxy_config(proxy_config(
            ProxyProviderType::Http,
            Some("operator"),
            None,
        ));
        assert!(username_only.has_credentials);

        // An empty stored value is not a credential.
        let blank = from_proxy_config(proxy_config(ProxyProviderType::Http, Some(""), Some("")));
        assert!(!blank.has_credentials);
    }

    #[test]
    fn proxy_payload_keeps_solver_rows_unchanged() {
        let payload = from_proxy_config(proxy_config(ProxyProviderType::Trawl, None, None));

        assert_eq!(payload.provider_type, "trawl");
        assert_eq!(payload.protocol.as_deref(), Some("request_solution_v1"));
        assert!(!payload.has_credentials);
    }

    /// The WireGuard payload splits three ways: two public keys shown in full,
    /// one secret reduced to a flag, and the link settings passed through.
    #[test]
    fn proxy_payload_shows_the_wireguard_public_keys_and_masks_the_preshared_one() {
        let mut config = proxy_config(ProxyProviderType::WireGuard, None, None);
        config.base_url = "wireguard://vpn.test:51820".to_string();
        config.private_key_encrypted = Some("cHJpdmF0ZQ==".to_string());
        config.peer_public_key = Some("cGVlci1wdWJsaWM=".to_string());
        config.preshared_key_encrypted = Some("cHJlc2hhcmVk".to_string());
        config.tunnel_public_key = Some("b3VyLXB1YmxpYw==".to_string());
        config.tunnel_addresses = vec!["10.6.0.2/32".to_string()];
        config.tunnel_dns_servers = vec!["10.6.0.1".to_string()];
        config.tunnel_mtu = Some(1420);
        config.tunnel_keepalive_seconds = Some(0);

        let payload = from_proxy_config(config);

        assert_eq!(payload.provider_type, "wireguard");
        // Both public keys are readable: they are the only values an operator
        // can compare against their server.
        assert_eq!(payload.peer_public_key.as_deref(), Some("cGVlci1wdWJsaWM="));
        assert_eq!(
            payload.tunnel_public_key.as_deref(),
            Some("b3VyLXB1YmxpYw==")
        );
        assert_eq!(payload.tunnel_addresses, vec!["10.6.0.2/32".to_string()]);
        assert_eq!(payload.tunnel_dns_servers, vec!["10.6.0.1".to_string()]);
        assert_eq!(payload.tunnel_mtu, Some(1420));
        // Zero survives as zero: "keepalive off" must not read back as "use
        // the engine's default".
        assert_eq!(payload.tunnel_keepalive_seconds, Some(0));

        // The two secrets are flags, and neither value appears anywhere in the
        // payload's strings.
        assert!(payload.has_private_key);
        assert!(payload.has_preshared_key);
        let rendered = format!(
            "{}|{}|{:?}|{:?}|{:?}|{:?}",
            payload.provider_type,
            payload.base_url,
            payload.peer_public_key,
            payload.tunnel_public_key,
            payload.tunnel_addresses,
            payload.tunnel_dns_servers
        );
        assert!(!rendered.contains("cHJpdmF0ZQ=="));
        assert!(!rendered.contains("cHJlc2hhcmVk"));
    }

    /// The WireGuard fields are inert for every other provider.
    #[test]
    fn proxy_payload_leaves_the_wireguard_fields_empty_elsewhere() {
        let payload = from_proxy_config(proxy_config(
            ProxyProviderType::Socks5,
            Some("operator"),
            None,
        ));
        assert_eq!(payload.peer_public_key, None);
        assert!(!payload.has_preshared_key);
        assert_eq!(payload.tunnel_public_key, None);
        assert!(payload.tunnel_addresses.is_empty());
        assert!(payload.tunnel_dns_servers.is_empty());
        assert_eq!(payload.tunnel_mtu, None);
        assert_eq!(payload.tunnel_keepalive_seconds, None);
    }
}

#[cfg(test)]
mod media_file_source_tests {
    use super::{from_media_file_source, from_title_media_file};
    use crate::types::MediaFileSourceKindValue;
    use scryer_application::{
        MediaFileAnalysis, MediaFileSourceFacts, MediaFileSourceKind, TitleMediaFile, VideoCodec,
    };

    #[test]
    fn a_media_file_carries_the_facts_of_the_file_it_was_made_from() {
        let source_row = TitleMediaFile {
            id: "source-file".into(),
            file_path: "/data/movies/Sample.Film.2026.1080p.BluRay.REMUX-SYNTH.mkv".into(),
            size_bytes: 30_000,
            quality_label: Some("1080p".into()),
            release_group: Some("SYNTH".into()),
            video_codec_parsed: Some(VideoCodec::H264),
            acquisition_score: Some(1_234),
            created_at: "2026-01-02T03:04:05Z".into(),
            ..Default::default()
        };
        let mut facts = MediaFileSourceFacts::of(&source_row, MediaFileSourceKind::ExternalEncode);
        facts.analysis = Some(MediaFileAnalysis {
            video_codec: Some(VideoCodec::H264),
            video_height: Some(1080),
            duration_seconds: Some(5_400),
            ..Default::default()
        });

        let plain = from_title_media_file(source_row.clone());
        assert!(plain.source.is_none());

        let encode = from_title_media_file(TitleMediaFile {
            id: "encoded-file".into(),
            size_bytes: 9_000,
            source: Some(Box::new(facts)),
            ..source_row
        });
        let payload = from_media_file_source(encode.source.as_deref().expect("source carried"));
        assert!(payload.kind == MediaFileSourceKindValue::ExternalEncode);
        assert_eq!(i64::from(payload.size_bytes), 30_000);
        assert_eq!(payload.release_group.as_deref(), Some("SYNTH"));
        assert_eq!(payload.quality_label.as_deref(), Some("1080p"));
        assert_eq!(payload.acquisition_score, Some(1_234));
        assert_eq!(
            payload.video_codec.as_deref(),
            Some(VideoCodec::H264.to_string().as_str())
        );
        assert_eq!(payload.video_height, Some(1080));
        assert_eq!(payload.duration_seconds, Some(5_400));
    }
}
