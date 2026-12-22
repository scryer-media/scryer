//! Byte pins for the JSON that crosses the plugin boundary.
//!
//! Released plugins decode what the host sends and encode what it accepts, so
//! a changed key, spelling, order, null or number form here is a break for a
//! plugin already installed. Every expected document is written out.

use std::collections::{BTreeMap, HashMap};

use crate::types::*;
use scryer_codec::json;
use scryer_plugin_sdk::command::*;

fn sent<T: serde::Serialize>(value: &T) -> String {
    json::to_string(value).expect("host request encodes")
}

fn command(command: PluginCommand) -> String {
    sent(&PluginCommandRequest::new(command))
}

fn reply(text: &str) -> PluginCommandResult {
    let response: PluginCommandResponse =
        json::legacy::from_slice(text.as_bytes()).expect("plugin reply decodes");
    assert_eq!(response.abi_version, 1);
    response.response
}

#[test]
fn a_minimal_search_request_keeps_its_bytes() {
    assert_eq!(
        sent(&PluginSearchRequest {
            query: "Fixture \"Title\" é".to_string(),
            limit: 100,
            ..PluginSearchRequest::default()
        }),
        r#"{"query":"Fixture \"Title\" é","limit":100}"#
    );
}

#[test]
fn resolved_caps_reach_a_plugin_with_the_same_bytes() {
    let node = |engine: Option<&str>| scryer_domain::IndexerCapsSearchNode {
        available: true,
        supported_params: vec!["q".to_string(), "tvdbid".to_string()],
        search_engine: engine.map(str::to_string),
    };
    let snapshot = scryer_domain::IndexerCapsSnapshot {
        parser_version: 1,
        searching_present: true,
        server_title: Some("Fixture server".to_string()),
        limits_default: Some(50),
        limits_max: Some(100),
        search: Some(node(Some("raw"))),
        tv_search: Some(node(None)),
        movie_search: Some(scryer_domain::IndexerCapsSearchNode::default()),
        music_search: None,
        audio_search: None,
        book_search: None,
        categories: scryer_domain::IndexerCategoryModel {
            value_kinds: vec![
                scryer_domain::IndexerCategoryValueKind::Numeric,
                scryer_domain::IndexerCategoryValueKind::String,
            ],
            separate_anime_categories: true,
            provider_category_metadata: false,
            categories: vec![
                scryer_domain::IndexerCategoryDescriptor {
                    value: "5070".to_string(),
                    label: Some("TV/Anime".to_string()),
                    value_kind: scryer_domain::IndexerCategoryValueKind::Numeric,
                    facets: vec!["anime".to_string()],
                },
                scryer_domain::IndexerCategoryDescriptor {
                    value: "other".to_string(),
                    ..Default::default()
                },
            ],
        },
    };
    assert_eq!(
        sent(&indexer_caps_to_sdk(snapshot)),
        concat!(
            r#"{"searching_present":true,"limits_default":50,"limits_max":100,"#,
            r#""search":{"available":true,"supported_params":["q","tvdbid"],"search_engine":"raw"},"#,
            r#""tv_search":{"available":true,"supported_params":["q","tvdbid"]},"#,
            r#""movie_search":{"available":false,"supported_params":[]},"#,
            r#""categories":{"value_kinds":["numeric","string"],"#,
            r#""separate_anime_categories":true,"provider_category_metadata":false,"#,
            r#""categories":[{"value":"5070","label":"TV/Anime","value_kind":"numeric","facets":["anime"]},"#,
            r#"{"value":"other","value_kind":"string"}]}}"#,
        )
    );
}

#[test]
fn permissive_caps_keep_every_absent_mode_absent() {
    assert_eq!(
        sent(&indexer_caps_to_sdk(
            scryer_domain::IndexerCapsSnapshot::default()
        )),
        concat!(
            r#"{"searching_present":false,"#,
            r#""categories":{"separate_anime_categories":false,"provider_category_metadata":false}}"#,
        )
    );
}

#[test]
fn a_provider_profile_keeps_its_bytes() {
    let profile = PluginProviderProfile::Newznab(PluginNewznabProfile {
        profile_id: "fixture".to_string(),
        canonical_base_url: "https://indexer.fixture.invalid".to_string(),
        api_path: "/api".to_string(),
        api_key_parameter: "apikey".to_string(),
        request_interval_ms: 500,
        hourly_limit: None,
        daily_limit: Some(1000),
        retry_default_ms: 1000,
        retry_max_ms: 30000,
        retry_max_attempts: 3,
        retry_total_budget_ms: 60000,
        page_size: 100,
        page_ceiling: None,
        default_request_parameters: BTreeMap::from([("extended".to_string(), "1".to_string())]),
        allowed_response_formats: vec!["xml".to_string()],
        response_attribute_mappings: vec![PluginNewznabResponseAttributeMapping {
            provider_names: vec!["thumbsup".to_string()],
            canonical_field: PluginNewznabCanonicalAttribute::ThumbsUp,
            value_kind: PluginNewznabAttributeValueKind::Integer,
        }],
        quirks: Vec::new(),
        scoring_policy_ids: Vec::new(),
    });
    assert_eq!(
        sent(&profile),
        concat!(
            r#"{"kind":"newznab","profile":{"profile_id":"fixture","#,
            r#""canonical_base_url":"https://indexer.fixture.invalid","api_path":"/api","#,
            r#""api_key_parameter":"apikey","request_interval_ms":500,"daily_limit":1000,"#,
            r#""retry_default_ms":1000,"retry_max_ms":30000,"retry_max_attempts":3,"#,
            r#""retry_total_budget_ms":60000,"page_size":100,"#,
            r#""default_request_parameters":{"extended":"1"},"allowed_response_formats":["xml"],"#,
            r#""response_attribute_mappings":[{"provider_names":["thumbsup"],"#,
            r#""canonical_field":"thumbs_up","value_kind":"integer"}]}}"#,
        )
    );
}

#[test]
fn command_requests_keep_their_bytes_for_every_family() {
    assert_eq!(
        command(PluginCommand::DownloadClient(
            PluginDownloadClientCommand::Control(PluginDownloadClientControlRequest {
                action: DownloadControlAction::ForceStart,
                client_item_id: "item-1".to_string(),
                remove_data: false,
                is_history: true,
            }),
        )),
        concat!(
            r#"{"abi_version":1,"command":{"family":"download_client","command":{"#,
            r#""operation":"control","request":{"action":"force_start","client_item_id":"item-1","#,
            r#""remove_data":false,"is_history":true}}}}"#,
        )
    );
    assert_eq!(
        command(PluginCommand::Notification(
            PluginNotificationCommand::Action(PluginActionRequest {
                action: "test".to_string(),
                payload: serde_json::json!({ "channel": "fixture" }),
            }),
        )),
        concat!(
            r#"{"abi_version":1,"command":{"family":"notification","command":{"#,
            r#""operation":"action","request":{"action":"test","payload":{"channel":"fixture"}}}}}"#,
        )
    );
    assert_eq!(
        command(PluginCommand::Subtitle(PluginSubtitleCommand::Download(
            SubtitlePluginDownloadRequest {
                provider_file_id: "42".to_string(),
            },
        ))),
        concat!(
            r#"{"abi_version":1,"command":{"family":"subtitle","command":{"#,
            r#""operation":"download","request":{"provider_file_id":"42"}}}}"#,
        )
    );
    // List requests carry explicit nulls: their optional fields are not skipped.
    assert_eq!(
        command(PluginCommand::List(PluginListCommand::Fetch(
            ListPluginFetchRequest {
                source_type: "watchlist".to_string(),
                params: BTreeMap::from([("user".to_string(), "fixture".to_string())]),
                credential: None,
                page_cursor: None,
                since_fingerprint: Some("f1".to_string()),
            },
        ))),
        concat!(
            r#"{"abi_version":1,"command":{"family":"list","command":{"#,
            r#""operation":"fetch","request":{"source_type":"watchlist","params":{"user":"fixture"},"#,
            r#""credential":null,"page_cursor":null,"since_fingerprint":"f1"}}}}"#,
        )
    );
}

#[test]
fn an_archive_request_keeps_its_bytes() {
    assert_eq!(
        sent(&ArchivePluginProcessRequest {
            operation: ArchivePluginOperation::ExtractArchive {
                archive_path: "/source/fixture.7z".to_string(),
                output_dir: "/output".to_string(),
                format: ArchivePluginFormat::SevenZip,
                password: None,
            },
        }),
        concat!(
            r#"{"operation":{"kind":"extract_archive","archive_path":"/source/fixture.7z","#,
            r#""output_dir":"/output","format":"7z"}}"#,
        )
    );
}

#[test]
fn a_search_reply_with_unknown_and_missing_fields_is_accepted() {
    let result: PluginResult<PluginSearchResponse> = json::legacy::from_slice(
        concat!(
            r#"{"ok":{"results":[{"title":"Fixture.Release.1080p","link":null,"#,
            r#""size_bytes":1234,"source_kind":"usenet","external_ids":{"tvdb":"7"},"#,
            r#""download_volume_factor":0.5,"future_field":{"nested":[1,2]}}],"#,
            r#""api_max":100,"future_total":9}}"#,
        )
        .as_bytes(),
    )
    .expect("reply decodes");
    let PluginResult::Ok(response) = result else {
        panic!("an ok reply");
    };
    assert_eq!(response.api_max, Some(100));
    assert_eq!(response.api_current, None);
    assert_eq!(response.next_cursor, None);
    let [release] = response.results.as_slice() else {
        panic!("one release");
    };
    assert_eq!(release.title, "Fixture.Release.1080p");
    assert_eq!(release.link, None);
    assert_eq!(release.size_bytes, Some(1234));
    assert_eq!(release.source_kind, Some(IndexerSourceKind::Usenet));
    assert_eq!(
        release.external_ids,
        HashMap::from([("tvdb".to_string(), "7".to_string())])
    );
    assert_eq!(release.download_volume_factor, Some(0.5));
    assert_eq!(release.guid, None);
}

#[test]
fn an_error_reply_is_accepted_with_and_without_its_optional_fields() {
    let result: PluginResult<PluginActionResponse> = json::legacy::from_slice(
        br#"{"err":{"code":"auth_failed","public_message":"Sign in again"}}"#,
    )
    .expect("a reply from before the optional fields decodes");
    let PluginResult::Err(error) = result else {
        panic!("an error reply");
    };
    assert_eq!(error.code, PluginErrorCode::AuthFailed);
    assert_eq!(error.public_message, "Sign in again");
    assert_eq!(error.debug_message, None);
    assert_eq!(error.retry_after_seconds, None);
    assert!(error.details.is_none());

    let result: PluginResult<PluginSearchResponse> = json::legacy::from_slice(
        concat!(
            r#"{"err":{"code":"fixture_custom","public_message":"Partial","debug_message":null,"#,
            r#""retry_after_seconds":30,"details":{"kind":"indexer_search","value":{"#,
            r#""code":"partial_results","response":{"results":[]},"#,
            r#""reason":"page_ceiling_reached"}}}}"#,
        )
        .as_bytes(),
    )
    .expect("a full error reply decodes");
    let PluginResult::Err(error) = result else {
        panic!("an error reply");
    };
    assert_eq!(error.code.as_str(), "fixture_custom");
    assert_eq!(error.retry_after_seconds, Some(30));
    let Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::PartialResults {
        response,
        reason,
        retry_after_seconds,
    })) = error.details
    else {
        panic!("partial results");
    };
    assert!(response.results.is_empty());
    assert_eq!(reason, IndexerSearchIncompleteReason::PageCeilingReached);
    assert_eq!(retry_after_seconds, None);
}

#[test]
fn plan_events_and_summaries_are_accepted() {
    let event: PluginSearchStrategyEvent =
        json::legacy::from_slice(br#"{"strategy_id":"s1","result":{"ok":{}}}"#)
            .expect("event decodes");
    assert_eq!(event.strategy_id, "s1");
    assert!(matches!(event.result, PluginResult::Ok(response) if response.results.is_empty()));

    let summary: PluginSearchPlanSummary =
        json::legacy::from_slice(br#"{"plan_id":"p1"}"#).expect("summary decodes");
    assert_eq!(summary.plan_id, "p1");
    assert!(summary.emitted_strategy_ids.is_empty());
}

#[test]
fn command_replies_are_accepted_for_every_family() {
    let PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::ListCompleted(
        PluginResult::Ok(completed),
    )) = reply(concat!(
        r#"{"abi_version":1,"response":{"family":"download_client","result":{"#,
        r#""operation":"list_completed","result":{"ok":[{"client_item_id":"1","#,
        r#""name":"Fixture","dest_dir":"/downloads/Fixture","parameters":[["a","b"]]}]}}}}"#,
    ))
    else {
        panic!("completed downloads");
    };
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].dest_dir, "/downloads/Fixture");
    assert_eq!(completed[0].download_id, None);
    assert_eq!(
        completed[0].parameters,
        vec![("a".to_string(), "b".to_string())]
    );

    let PluginCommandResult::DownloadClient(PluginDownloadClientCommandResult::Control(
        PluginResult::Ok(()),
    )) = reply(
        r#"{"abi_version":1,"response":{"family":"download_client","result":{"operation":"control","result":{"ok":null}}}}"#,
    )
    else {
        panic!("a control acknowledgement");
    };

    let PluginCommandResult::Notification(PluginNotificationCommandResult::Send(PluginResult::Ok(
        delivered,
    ))) = reply(
        r#"{"abi_version":1,"response":{"family":"notification","result":{"operation":"send","result":{"ok":{"success":true}}}}}"#,
    )
    else {
        panic!("a delivery");
    };
    assert!(delivered.success);
    assert_eq!(delivered.error, None);

    let PluginCommandResult::Subtitle(PluginSubtitleCommandResult::Search(PluginResult::Ok(found))) =
        reply(concat!(
            r#"{"abi_version":1,"response":{"family":"subtitle","result":{"operation":"search","#,
            r#""result":{"ok":{"results":[{"provider_file_id":"42","language":"en"}]}}}}}"#,
        ))
    else {
        panic!("subtitle candidates");
    };
    assert_eq!(found.results[0].provider_file_id, "42");
    assert!(!found.results[0].forced);

    let PluginCommandResult::List(PluginListCommandResult::Health(PluginResult::Ok(health))) =
        reply(
            r#"{"abi_version":1,"response":{"family":"list","result":{"operation":"health","result":{"ok":{"healthy":true}}}}}"#,
        )
    else {
        panic!("a health reply");
    };
    assert!(health.healthy);
    assert_eq!(health.message, None);
}

/// `serde_json` checks UTF-8 only in strings it decodes. Plugins built against
/// that host may put raw bytes in a field the host does not know.
#[test]
fn invalid_utf8_in_an_ignored_reply_field_is_still_accepted() {
    let mut bytes = br#"{"abi_version":1,"ignored":""#.to_vec();
    bytes.extend_from_slice(&[0xff, 0xfe]);
    bytes.extend_from_slice(
        br#"","response":{"family":"list","result":{"operation":"health","result":{"ok":{"healthy":true}}}}}"#,
    );
    let response: PluginCommandResponse =
        json::legacy::from_slice(&bytes).expect("the ignored field is not checked");
    assert!(matches!(
        response.response,
        PluginCommandResult::List(PluginListCommandResult::Health(PluginResult::Ok(health)))
            if health.healthy
    ));
}

#[test]
fn invalid_utf8_in_an_ignored_indexer_reply_field_is_still_accepted() {
    let with_raw_bytes = |before: &[u8], after: &[u8]| [before, &[0xff, 0xfe], after].concat();

    let bytes = with_raw_bytes(
        br#"{"ok":{"results":[{"title":"Fixture.Release.1080p","future_field":""#,
        br#"","size_bytes":1234}],"api_max":100}}"#,
    );
    let result: PluginResult<PluginSearchResponse> =
        json::legacy::from_slice(&bytes).expect("the ignored field is not checked");
    let PluginResult::Ok(response) = result else {
        panic!("an ok reply");
    };
    assert_eq!(response.api_max, Some(100));
    assert_eq!(response.results.len(), 1);
    assert_eq!(response.results[0].title, "Fixture.Release.1080p");
    assert_eq!(response.results[0].size_bytes, Some(1234));

    let bytes = with_raw_bytes(
        br#"{"future_field":""#,
        br#"","strategy_id":"s1","result":{"ok":{"results":[{"title":"Fixture.Release"}]}}}"#,
    );
    let event: PluginSearchStrategyEvent =
        json::legacy::from_slice(&bytes).expect("the ignored field is not checked");
    assert_eq!(event.strategy_id, "s1");
    let PluginResult::Ok(response) = event.result else {
        panic!("an ok event");
    };
    assert_eq!(response.results[0].title, "Fixture.Release");
}

#[test]
fn an_archive_reply_is_accepted() {
    let response: ArchivePluginProcessResponse = json::legacy::from_slice(
        br#"{"status":"password_required","files":[{"relative_path":"a.mkv"}]}"#,
    )
    .expect("archive reply decodes");
    assert_eq!(response.status, ArchivePluginStatus::PasswordRequired);
    assert_eq!(response.files[0].relative_path, "a.mkv");
    assert_eq!(response.files[0].size, None);
    assert!(response.replaced_source_paths.is_empty());
}
