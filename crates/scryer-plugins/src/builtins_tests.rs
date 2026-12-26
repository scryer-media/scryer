//! The tracked descriptors against the engine that runs them. A descriptor
//! field the engine does not honour, or an engine default the descriptor
//! misstates, fails here.

use std::collections::BTreeMap;

use scryer_nab::providers::{ENGINE_VERSION, NabProvider};
use scryer_nab::{NEWZNAB_MAX_PAGE_SIZE, NewznabHttpBehavior};
use scryer_plugin_sdk::{
    IndexerDescriptor, IndexerProtocol, IndexerSourceKind, PluginDescriptor, PluginProviderProfile,
    ProviderDescriptor,
};

use super::*;
use crate::loader::parse_builtin_descriptor;

fn descriptor(builtin: BuiltinIndexer) -> PluginDescriptor {
    parse_builtin_descriptor(builtin).expect("tracked descriptor parses")
}

fn indexer(descriptor: &PluginDescriptor) -> &IndexerDescriptor {
    let ProviderDescriptor::Indexer(indexer) = &descriptor.provider else {
        panic!("a built-in describes an indexer");
    };
    indexer
}

#[test]
fn every_engine_provider_is_registered_once() {
    let engines = INDEXER_BUILTINS
        .iter()
        .map(|builtin| builtin.engine)
        .collect::<Vec<_>>();
    assert_eq!(engines, NabProvider::ALL);
}

#[test]
fn descriptors_name_their_engine_provider_and_carry_its_version() {
    for builtin in INDEXER_BUILTINS {
        let descriptor = descriptor(*builtin);
        let indexer = indexer(&descriptor);
        let (id, source_kind, protocol) = match builtin.engine {
            NabProvider::Newznab => (
                "newznab",
                IndexerSourceKind::Usenet,
                IndexerProtocol::Usenet,
            ),
            NabProvider::Torznab => (
                "torznab",
                IndexerSourceKind::Torrent,
                IndexerProtocol::Torrent,
            ),
        };
        assert_eq!(descriptor.id, id);
        assert_eq!(indexer.provider_type, id);
        assert_eq!(descriptor.version, ENGINE_VERSION, "{id}");
        assert_eq!(indexer.source_kind, source_kind, "{id}");
        assert_eq!(indexer.capabilities.protocols, [protocol], "{id}");
        assert_eq!(
            indexer.capabilities.torrent.is_some(),
            builtin.engine == NabProvider::Torznab,
            "{id}: only the torrent provider reports torrent facts"
        );
        assert_eq!(
            builtin_description_for_provider(id),
            Some(builtin.description())
        );
        assert!(!builtin.description().is_empty(), "{id}");
        assert!(!builtin.description().contains('\n'), "{id}");
    }
}

#[test]
fn descriptor_limits_are_the_engine_limits() {
    let engine = NewznabHttpBehavior::default();
    for builtin in INDEXER_BUILTINS {
        let descriptor = descriptor(*builtin);
        let limits = indexer(&descriptor)
            .capabilities
            .limits
            .as_ref()
            .expect("limits declared");
        assert!(limits.paged_search);
        assert_eq!(
            limits.page_size.map(|size| size as usize),
            Some(NEWZNAB_MAX_PAGE_SIZE)
        );
        assert_eq!(
            limits.max_page_size.map(|size| size as usize),
            Some(NEWZNAB_MAX_PAGE_SIZE)
        );
        assert_eq!(
            limits.max_pages.map(|pages| pages as usize),
            Some(engine.max_search_pages)
        );
    }
}

/// Every settings field is one the engine or the profile resolver reads, and
/// a default shown to the operator is the one the engine applies.
#[test]
fn descriptor_settings_are_the_ones_the_engine_reads() {
    let interval = NewznabHttpBehavior::default()
        .pre_request_delay
        .as_millis()
        .to_string();
    for builtin in INDEXER_BUILTINS {
        let descriptor = descriptor(*builtin);
        let defaults = indexer(&descriptor)
            .config_fields
            .iter()
            .map(|field| (field.key.as_str(), field.default_value.as_deref()))
            .collect::<BTreeMap<_, _>>();
        let mut expected = BTreeMap::from([
            ("base_url", None),
            ("api_key", None),
            ("api_path", Some("/api")),
            ("additional_params", None),
            ("request_interval_ms", Some(interval.as_str())),
        ]);
        if builtin.engine == NabProvider::Newznab {
            expected.insert("profile_id", None);
        }
        assert_eq!(defaults, expected, "{}", descriptor.id);
    }
}

/// Choosing a known provider fills the form with exactly what the engine runs
/// that provider with.
#[test]
fn provider_presets_agree_with_the_profiles_the_engine_runs() {
    let descriptor = descriptor(NEWZNAB);
    let indexer = indexer(&descriptor);
    crate::newznab_profiles::validate_newznab_profiles(indexer).expect("profiles validate");
    let selector = indexer
        .config_fields
        .iter()
        .find(|field| field.key == "profile_id")
        .expect("profile selector");
    assert_eq!(indexer.provider_profiles.len(), 20);
    for definition in &indexer.provider_profiles {
        let PluginProviderProfile::Newznab(profile) = &definition.runtime_profile;
        let preset = &selector
            .options
            .iter()
            .find(|option| option.value == profile.profile_id)
            .expect("a preset for every profile")
            .config_overrides;
        let mut expected = BTreeMap::from([
            ("profile_id".to_string(), profile.profile_id.clone()),
            ("base_url".to_string(), profile.canonical_base_url.clone()),
            ("api_path".to_string(), profile.api_path.clone()),
            (
                "api_key_parameter".to_string(),
                profile.api_key_parameter.clone(),
            ),
            (
                "request_interval_ms".to_string(),
                profile.request_interval_ms.to_string(),
            ),
            (
                "retry_default_delay_ms".to_string(),
                profile.retry_default_ms.to_string(),
            ),
            (
                "retry_max_delay_ms".to_string(),
                profile.retry_max_ms.to_string(),
            ),
            (
                "retry_max_attempts".to_string(),
                profile.retry_max_attempts.to_string(),
            ),
            (
                "retry_total_budget_ms".to_string(),
                profile.retry_total_budget_ms.to_string(),
            ),
            ("page_size".to_string(), profile.page_size.to_string()),
        ]);
        if let Some(pages) = profile.page_ceiling {
            expected.insert("max_pages".to_string(), pages.to_string());
        }
        if !profile.default_request_parameters.is_empty() {
            expected.insert(
                "additional_params".to_string(),
                scryer_nab::encode_request_parameters(&profile.default_request_parameters),
            );
        }
        assert_eq!(
            preset
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<BTreeMap<_, _>>(),
            expected,
            "{}",
            profile.profile_id
        );
        assert!(profile.page_size as usize <= NEWZNAB_MAX_PAGE_SIZE);
    }
}
