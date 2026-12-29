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

/// Reads `document` into `T` and writes it back. A field that was renamed, moved
/// or dropped, or that is newly always written, does not come back the same.
fn keeps_its_bytes<T: serde::Serialize + serde::de::DeserializeOwned>(document: &str) {
    let value: T = json::legacy::from_slice(document.as_bytes()).expect("the document decodes");
    assert_eq!(sent(&value), document);
}

#[test]
fn a_download_add_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"download_client","command":{"operation":"add","#,
        r#""request":{"source":{"kind":"torrent_bytes","download_url":"https://indexer.invalid/1","#,
        r#""magnet_uri":"magnet:?xt=urn:btih:00","torrent_bytes_base64":"ZA==","#,
        r#""torrent_url":"https://tracker.invalid/1","torrent_file_name":"a.torrent","#,
        r#""torrent_content_type":"application/x-bittorrent","nzb_bytes_base64":"bg==","#,
        r#""nzb_file_name":"a.nzb","nzb_content_type":"application/x-nzb","#,
        r#""source_title":"Fixture.Source","source_password":"example","#,
        r#""password_candidates":["example"],"http":{"release":{"provider":"fixture","item_id":"1","#,
        r#""page_url":"https://video.invalid/1","availability":"available"},"#,
        r#""selected":{"transport_preference":["hls"],"resources":[0],"max_height":1080,"#,
        r#""video_codec_preference":["h264"],"container_preference":["mkv"],"#,
        r#""audio_languages":["en"],"audio_role":"original","subtitle_languages":["en"],"#,
        r#""subtitle_mode":"sidecar_preferred","playlist_policy":"single_item","#,
        r#""clip":{"start_seconds":1,"end_seconds":2}},"policy":{"output_basename":"fixture-1","#,
        r#""expected_duration_seconds":60,"expected_size_bytes":1234,"#,
        r#""verify":{"min_duration_ratio":0.5,"require_video":true}}}},"#,
        r#""release":{"download_id":"d1","release_title":"Fixture.Release.1080p","#,
        r#""import_purpose":"upgrade","is_recent":true,"season_pack":false,"#,
        r#""indexer_name":"Fixture","info_hash_hint":"00","info_hash_v1":"01","info_hash_v2":"02","#,
        r#""seed_goal_ratio":1.5,"seed_goal_seconds":3600},"title":{"title_id":"t1","#,
        r#""title_name":"Fixture","media_facet":"movie","title_slug":"fixture","year":2020,"#,
        r#""language":"en","network":"Example","tags":["a"]},"routing":{"isolation_value":"movies","#,
        r#""isolation":[{"mode":"category","value":"movies"},{"mode":"tag","value":"movies"},"#,
        r#"{"mode":"label","value":"movies"},{"mode":"view","value":"movies"},{"mode":"directory","#,
        r#""value":"movies"}],"post_import_isolation":[{"mode":"label","value":"done"}],"#,
        r#""queue_priority":"high","download_directory":"/downloads"},"#,
        r#""torrent":{"source_preference":["nzb","nzb_url","torrent_file","torrent_url","#,
        r#""torrent_bytes","magnet_uri","http_resource"],"seed_goal_ratio":2.5,"#,
        r#""seed_goal_seconds":7200,"initial_state":"paused","queue_placement":"first","#,
        r#""priority_hint":"high","sequential_download":true,"first_last_piece_priority":true,"#,
        r#""content_layout":"no_subfolder","skip_checking":false,"auto_management":false,"#,
        r#""force_start":true,"safe_seeding":true,"anonymity_hops":1,"selected_file_indices":[0,"#,
        r#"2]}}}}}"#,
    ));
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"download_client","command":{"operation":"add","#,
        r#""request":{"source":{"kind":"nzb_url"},"release":{},"title":{"title_name":"Fixture","#,
        r#""media_facet":"series"},"routing":{}}}}}"#,
    ));
}

#[test]
fn a_full_search_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginSearchRequest>(concat!(
        r#"{"query":"Fixture","ids":{"tvdb_id":"7"},"facet":"anime","category":"5070","#,
        r#""categories":["5070","5040"],"limit":100,"season":1,"episode":2,"absolute_episode":14,"#,
        r#""tagged_aliases":[{"name":"Alias","language":"ja","country":"JP"}],"#,
        r#""context":{"request_kind":"recent","search_origin":"automatic","#,
        r#""subject_kind":"anime_episode","query_kind":"aggregate_id","air_date":"2020-01-02","#,
        r#""year":2020,"episode_title":"Pilot","scene_titles":["Scene"],"clean_titles":["clean"],"#,
        r#""query_index":0,"query_count":2},"#,
        r#""rss_catch_up":{"last_seen_published_at":"2020-01-02T03:04:05Z","#,
        r#""last_seen_identity":"guid-1"},"page_cursor":"two","recent_paging":true,"#,
        r#""host_caps":{"searching_present":true,"limits_default":50,"limits_max":100,"#,
        r#""search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""tv_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""movie_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""music_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""audio_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""book_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""categories":{"separate_anime_categories":true,"provider_category_metadata":false}},"#,
        r#""nab":{"operation":"tv","parameters":{"q":"Fixture"}}}"#,
    ));
}

#[test]
fn a_search_plan_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginSearchPlanRequest>(concat!(
        r#"{"plan_id":"p1","strategies":[{"strategy_id":"s1","labels":["ids"],"#,
        r#""request":{"query":"Fixture","ids":{"tvdb_id":"7"},"facet":"anime","category":"5070","#,
        r#""categories":["5070","5040"],"limit":100,"season":1,"episode":2,"absolute_episode":14,"#,
        r#""tagged_aliases":[{"name":"Alias","language":"ja","country":"JP"}],"#,
        r#""context":{"request_kind":"recent","search_origin":"automatic","#,
        r#""subject_kind":"anime_episode","query_kind":"aggregate_id","air_date":"2020-01-02","#,
        r#""year":2020,"episode_title":"Pilot","scene_titles":["Scene"],"clean_titles":["clean"],"#,
        r#""query_index":0,"query_count":2},"#,
        r#""rss_catch_up":{"last_seen_published_at":"2020-01-02T03:04:05Z","#,
        r#""last_seen_identity":"guid-1"},"page_cursor":"two","recent_paging":true,"#,
        r#""host_caps":{"searching_present":true,"limits_default":50,"limits_max":100,"#,
        r#""search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""tv_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""movie_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""music_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""audio_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""book_search":{"available":true,"supported_params":["q"],"search_engine":"raw"},"#,
        r#""categories":{"separate_anime_categories":true,"provider_category_metadata":false}},"#,
        r#""nab":{"operation":"tv","parameters":{"q":"Fixture"}}}},{"strategy_id":"s2","#,
        r#""request":{"query":"Fixture","limit":0}}]}"#,
    ));
}

/// An indexer gets the bare request, every other family the command around it.
#[test]
fn an_action_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginActionRequest>(concat!(
        r#"{"action":"validate","payload":{"key":"value"}}"#,
    ));
    keeps_its_bytes::<PluginActionRequest>(concat!(r#"{"action":"caps","payload":null}"#,));
}

#[test]
fn a_notification_keeps_its_bytes() {
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"notification","command":{"operation":"send","#,
        r#""request":{"schema_version":2,"event_type":"import_complete","event_id":"n1","#,
        r#""occurred_at":"2020-01-02T03:04:05Z","correlation_id":"r1","actor":{"user_id":"u1"},"#,
        r#""severity":"warning","is_test":false,"summary_title":"Imported","#,
        r#""summary_message":"Fixture","app":{"name":"Scryer","version":"0.0.1"},"#,
        r#""title":{"id":"t1","name":"Fixture","facet":"series","year":2020,"slug":"fixture","#,
        r#""path":"/media/Fixture","overview":"About","sort_title":"fixture","#,
        r#""background_url":"https://images.invalid/b","poster_url":"https://images.invalid/p","#,
        r#""tags":["a"],"aliases":["b"],"original_language":"en","original_country":"US","#,
        r#""release_date":"2020-01-02","runtime_minutes":42,"studio":"Example","network":"Example","#,
        r#""content_status":"ended","external_ids":{"tmdb_id":"1","imdb_id":"tt1","tvdb_id":"2","#,
        r#""anidb_id":"3","tvmaze_id":"4","anilist_ids":["5"],"mal_ids":["6"],"kitsu_ids":["7"],"#,
        r#""by_source":{"tmdb":["1"]},"by_source_key":{"tmdb:movie":["1"]}}},"episode":{"id":"e1","#,
        r#""episode_ids":["e1"],"media_file_id":"f1","media_file_path":"/media/Fixture/a.mkv","#,
        r#""display":"S01E02","collection_id":"c1","season_number":"1","episode_number":"2","#,
        r#""absolute_number":"14","title":"Pilot","overview":"About","air_date":"2020-01-02","#,
        r#""air_date_utc":"2020-01-02T03:04:05Z","episode_type":"standard","finale_type":"season","#,
        r#""tvdb_id":"8"},"episodes":[{"id":"e1"}],"release":{"source_title":"Fixture.Release","#,
        r#""source_hint":"usenet","quality":"1080p","provider":"fixture","language":"en","#,
        r#""release_group":"GROUP","protocol":"usenet","indexer":"Fixture","languages":["en"],"#,
        r#""custom_scores":{"fixture":-5}},"download":{"download_id":"d1","client_id":"c1","#,
        r#""client_name":"Fixture","client_type":"fixture","title":"Fixture.Release","#,
        r#""status":"completed","status_message":"done","size_bytes":1234,"progress_percent":100,"#,
        r#""output_path":"/downloads/Fixture"},"import":{"import_id":"i1","#,
        r#""source_system":"fixture","source_ref":"d1","source_title":"Fixture.Release","#,
        r#""source_path":"/downloads/Fixture","dest_path":"/media/Fixture","imported_count":1,"#,
        r#""status":"completed","skipped_count":0,"rejected_count":0,"upgrade":true,"#,
        r#""deleted_paths":["/media/old.mkv"],"replaced_paths":["/media/old.mkv"]},"#,
        r#""health":{"status":"warning","message":"Low space","severity":"warning","#,
        r#""code":"fixture","details":"More"},"file":{"primary_path":"/media/a.mkv","#,
        r#""media_updates":[{"path":"/media/a.mkv","update_type":"created"},{"path":"/media/a.mkv","#,
        r#""update_type":"modified"},{"path":"/media/a.mkv","update_type":"deleted"}]},"#,
        r#""media_files":[{"id":"f1","path":"/media/a.mkv","previous_path":"/media/old.mkv","#,
        r#""recycle_bin_path":"/recycle/old.mkv","size_bytes":1234,"quality":"1080p","#,
        r#""release_group":"GROUP","scene_name":"Fixture.Release","audio_languages":["en"],"#,
        r#""subtitle_languages":["en"],"video_codec":"h264","audio_codec":"aac","#,
        r#""audio_channels":"5.1","video_width":1920,"video_height":1080,"video_bit_depth":8,"#,
        r#""video_hdr_format":"HDR10","video_frame_rate":"23.976","container_format":"mkv","#,
        r#""edition":"Extended"}],"application_update":{"current_version":"0.0.1","#,
        r#""target_version":"0.0.2","status":"available","summary":"Fixes"},"#,
        r#""manual_interaction":{"kind":"import","reason":"unmatched","link":"/activity"},"#,
        r#""media_request":{"request_id":"q1","library_id":"l1","status":"approved","#,
        r#""facet":"movie","requested_quality_profile_id":"1","#,
        r#""requested_quality_profile_name":"One","requested_monitor_type":"all","#,
        r#""approved_quality_profile_id":"2","approved_quality_profile_name":"Two","#,
        r#""created_title_id":"t1"},"title_move":{"operation_id":"o1","operation_type":"move","#,
        r#""mode":"copy","source_library_id":"l1","source_library_name":"One","#,
        r#""destination_library_id":"l2","destination_library_name":"Two","source_path":"/one","#,
        r#""destination_path":"/two","completed_with_warnings":true,"detail":"Kept"},"#,
        r#""quality_profile_name":"One"}}}}"#,
    ));
}

#[test]
fn notification_events_keep_their_names() {
    keeps_its_bytes::<Vec<NotificationEventType>>(concat!(
        r#"["grab","download","upgrade","import_complete","import_rejected","rename","title_added","#,
        r#""title_deleted","file_deleted","file_deleted_for_upgrade","file_restored","#,
        r#""post_processing_completed","subtitle_downloaded","subtitle_search_failed","#,
        r#""media_request_submitted","media_request_approved","media_request_rejected","#,
        r#""media_request_canceled","health_issue","health_restored","application_update","#,
        r#""manual_interaction_required","title_moved","list_title_added","list_request_submitted","#,
        r#""list_item_held","list_title_left","list_sync_failed","list_unfollowed","#,
        r#""lifecycle_rule_notified","test"]"#,
    ));
}

#[test]
fn a_subtitle_search_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"search","#,
        r#""request":{"media_kind":"episode","facet":"anime","file_hash":"00","imdb_id":"tt2","#,
        r#""series_imdb_id":"tt1","title":"Fixture","title_aliases":["Alias"],"#,
        r#""title_candidates":["Candidate"],"year":2020,"season":1,"episode":2,"#,
        r#""absolute_episode":14,"community_entry":{"season":1,"episode":2,"anilist_id":5,"#,
        r#""anidb_id":3,"mal_id":6,"titles":["Entry"]},"external_ids":{"tvdb":["2"]},"#,
        r#""languages":["en"],"release_group":"GROUP","source":"web","video_codec":"h264","#,
        r#""audio_codec":"aac","resolution":"1080p","hearing_impaired":false,"#,
        r#""include_ai_translated":true,"include_machine_translated":false}}}}"#,
    ));
}

#[test]
fn a_subtitle_generate_request_keeps_its_bytes() {
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"generate","#,
        r#""request":{"media_kind":"movie","facet":"movie","input":{"path":"/input/a.sup","#,
        r#""mime_type":"application/octet-stream","duration_seconds":60,"size_bytes":1234,"#,
        r#""checksum":"00","kind":"image_subtitle_stream","image_codec":"dvb_subtitle","#,
        r#""track":{"language":"en","title":"Signs","forced":true,"hearing_impaired":false},"#,
        r#""codec_header_path":"/input/a.idx","codec_header_size_bytes":12},"languages":["en"],"#,
        r#""resources":[{"id":"model","path":"/resources/model","size_bytes":5,"blake3":"00"}]}}}}"#,
    ));
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"generate","#,
        r#""request":{"media_kind":"episode","input":{"path":"/input/a.wav","#,
        r#""mime_type":"audio/wav","duration_seconds":60,"size_bytes":1234,"checksum":"00","#,
        r#""kind":"media_file"}}}}}"#,
    ));
}

#[test]
fn subtitle_sync_requests_keep_their_bytes() {
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"sync","#,
        r#""request":{"operation":{"kind":"align","request":{"input":{"path":"/input/a.mkv"},"#,
        r#""subtitle":{"path":"/subtitle/a.srt","format":"srt","file_name":"a.srt","#,
        r#""encoding_hint":"utf-8"},"reference_subtitle":{"path":"/subtitle/b.srt","format":"srt"},"#,
        r#""output":{"path":"/output/a.srt","format":"srt"},"scratch_dir":"/scratch","#,
        r#""media_metadata":{"analysis_source":"fixture","container_format":"mkv","#,
        r#""duration_seconds":60,"video_codec":"h264","video_width":1920,"video_height":1080,"#,
        r#""video_bitrate_kbps":5000,"video_bit_depth":8,"video_hdr_format":"HDR10","#,
        r#""video_frame_rate":"23.976","video_profile":"High","audio_codec":"ac3","#,
        r#""audio_profile":"LC","audio_channels":6,"audio_bitrate_kbps":640,"#,
        r#""audio_languages":["en"],"audio_streams":[{"index":1,"codec":"ac3","profile":"LC","#,
        r#""channels":6,"language":"en","name":"Main","bitrate_kbps":640}],"#,
        r#""subtitle_languages":["en"],"subtitle_codecs":["subrip"],"subtitle_streams":[{"index":2,"#,
        r#""codec":"subrip","language":"en","name":"Full","forced":false,"default":true}],"#,
        r#""has_multiaudio":false,"num_chapters":4},"subtitle_spans":[{"start_ms":0,"#,
        r#""end_ms":1000}],"max_offset_seconds":60,"sync_options":{"start_seconds":5,"#,
        r#""max_subtitle_duration_ms":10000,"precise_framerate_search":true,"#,
        r#""output_encoding":"utf-8"},"selector":{"kind":"stream_index","index":1},"#,
        r#""expected_codec":"dts_hd_ma_core"}}}}}}"#,
    ));
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"sync","#,
        r#""request":{"operation":{"kind":"probe","request":{"codec":"true_hd","#,
        r#""codec_label":"TrueHD","packet_base64":"ZA=="}}}}}}"#,
    ));
    keeps_its_bytes::<PluginCommandRequest>(concat!(
        r#"{"abi_version":1,"command":{"family":"subtitle","command":{"operation":"sync","#,
        r#""request":{"operation":{"kind":"decode_window","request":{"codec":"eac3","#,
        r#""packets":[{"pts_ms":0,"data_base64":"ZA=="}],"target_sample_rate_hz":16000,"#,
        r#""mixdown_mono":true}}}}}}"#,
    ));
}

#[test]
fn a_plugin_descriptor_keeps_its_bytes() {
    keeps_its_bytes::<PluginDescriptor>(concat!(
        r#"{"id":"fixture","name":"Fixture","version":"1.2.3","sdk_version":"3.1.0","#,
        r#""sdk_constraint":">=3.0.0, <4.0.0","provider":{"kind":"indexer","#,
        r#""provider_type":"fixture","provider_aliases":["old"],"search_semantics_version":1,"#,
        r#""strategy_plan":{"version":1,"max_parallel_strategies":4},"source_kind":"torrent","#,
        r#""capabilities":{"raw_nab_search":true,"resolve_network_endpoints":true,"rss":false,"#,
        r#""supported_ids":{"movie":["imdb_id"],"series":["tvdb_id"]},"deduplicates_aliases":true,"#,
        r#""season_param":"season","episode_param":"ep","query_param":"q","#,
        r#""supported_query_facets":["anime"],"search":true,"imdb_search":true,"tvdb_search":true,"#,
        r#""anidb_search":true,"protocols":["usenet","torrent","http","mixed","unknown"],"#,
        r#""feed_modes":["recent","rss","automatic_search","interactive_search"],"#,
        r#""search_inputs":["text_query","title_query","id_query","aggregate_id_query","season","#,
        r#""episode","absolute_episode","air_date","special_episode_title","category","offset","#,
        r#""limit"],"supported_external_ids":["tvdb_id"],"#,
        r#""category_model":{"value_kinds":["numeric"],"separate_anime_categories":true,"#,
        r#""provider_category_metadata":true},"limits":{"page_size":100,"max_page_size":100,"#,
        r#""max_pages":5,"rate_limit_hint_seconds":2,"api_quota_supported":true,"#,
        r#""grab_quota_supported":true,"paged_search":true},"torrent":{"reports_seeders":true,"#,
        r#""reports_peers":true,"reports_leechers":true,"reports_info_hash":true,"#,
        r#""reports_magnet_uri":true,"reports_volume_factors":true,"#,
        r#""supports_private_tracker_flags":true,"supports_seed_requirements":true},"#,
        r#""response_features":{"languages":true,"subtitles":true,"grabs":true,"votes":true,"#,
        r#""comments":true,"info_url":true,"guid":true,"raw_provider_metadata":true,"#,
        r#""password_hint":true,"protection_hint":true},"http":{"transports":["provider_page"],"#,
        r#""providers":["fixture"]},"dynamic_config_fields":{"trigger_keys":["base_url"]},"#,
        r#""host_held_payload":true},"scoring_policies":[{"name":"fixture","#,
        r#""rego_source":"package fixture","applied_facets":["movie"]}],"#,
        r#""config_fields":[{"key":"mode","label":"Mode","field_type":"select","required":true,"#,
        r#""default_value":"a","value_source":"host_binding","role":"connection_url","#,
        r#""host_binding":"smg.opensubtitles_api_key","options":[{"value":"a","label":"A","#,
        r#""config_overrides":{"port":"1"}}],"help_text":"Help","visible_when":{"key":"other","#,
        r#""op":"not_in","values":["x"]},"required_when":{"key":"other","op":"non_empty"},"#,
        r#""advanced":true,"folder_access":"read_write"}],"allowed_hosts":["indexer.invalid"],"#,
        r#""rate_limit_seconds":2}}"#,
    ));
    keeps_its_bytes::<PluginDescriptor>(concat!(
        r#"{"id":"fixture","name":"Fixture","version":"1.2.3","sdk_version":"3.1.0","#,
        r#""sdk_constraint":">=3.0.0, <4.0.0","#,
        r#""socket_permissions":[{"host_pattern":"*.fixture.invalid","ports":[25,587],"#,
        r#""tls_modes":["plain","starttls","tls"]}],"settings":[{"key":"mode","label":"Mode","#,
        r#""field_type":"select","required":true,"default_value":"a","value_source":"host_binding","#,
        r#""role":"connection_url","host_binding":"smg.opensubtitles_api_key","#,
        r#""options":[{"value":"a","label":"A","config_overrides":{"port":"1"}}],"#,
        r#""help_text":"Help","visible_when":{"key":"other","op":"not_in","values":["x"]},"#,
        r#""required_when":{"key":"other","op":"non_empty"},"advanced":true,"#,
        r#""folder_access":"read_write","sensitive":true}],"provider":{"kind":"download_client","#,
        r#""provider_type":"fixture","provider_aliases":["old"],"config_fields":[{"key":"mode","#,
        r#""label":"Mode","field_type":"select","required":true,"default_value":"a","#,
        r#""value_source":"host_binding","role":"connection_url","#,
        r#""host_binding":"smg.opensubtitles_api_key","options":[{"value":"a","label":"A","#,
        r#""config_overrides":{"port":"1"}}],"help_text":"Help","visible_when":{"key":"other","#,
        r#""op":"not_in","values":["x"]},"required_when":{"key":"other","op":"non_empty"},"#,
        r#""advanced":true,"folder_access":"read_write"}],"default_base_url":"http://localhost:1","#,
        r#""allowed_hosts":["client.invalid"],"accepted_inputs":["nzb","nzb_url","torrent_file","#,
        r#""torrent_url","torrent_bytes","magnet_uri","http_resource"],"#,
        r#""isolation_modes":["category","tag","label","view","directory"],"#,
        r#""capabilities":{"category_scoped_feedback":true,"pause":true,"resume":true,"#,
        r#""remove":true,"remove_with_data":true,"mark_imported":true,"#,
        r#""mark_imported_non_destructive":true,"prepare_for_import":true,"client_status":true,"#,
        r#""queue_priority":true,"seed_limits":true,"start_paused":true,"force_start":true,"#,
        r#""per_download_directory":true,"host_fs_required":true,"test_connection":true,"#,
        r#""torrent":{"supported_sources":["nzb","nzb_url","torrent_file","torrent_url","#,
        r#""torrent_bytes","magnet_uri","http_resource"],"preferred_sources":["magnet_uri"],"#,
        r#""isolation_modes":["category","tag","label","view","directory"],"#,
        r#""post_import_isolation_modes":["label"],"supports_seed_ratio_limit":true,"#,
        r#""supports_seed_time_limit":true,"removes_on_seed_limit":true,"#,
        r#""supports_start_paused":true,"supports_stopped":true,"supports_force_start":true,"#,
        r#""supports_queue_placement":true,"supports_priority_hint":true,"#,
        r#""supports_sequential_download":true,"supports_first_last_piece_priority":true,"#,
        r#""supports_content_layout":true,"supports_skip_checking":true,"#,
        r#""supports_auto_management":true,"supports_safe_seeding":true,"#,
        r#""supports_anonymity_hops":true,"supports_selected_files":true,"#,
        r#""supports_post_import_isolation":true,"reports_content_paths":true,"#,
        r#""reports_metadata_only":true,"host_fs_required":true,"#,
        r#""client_id_may_differ_from_info_hash":true},"http":{"transports":["direct_file","dash"],"#,
        r#""providers":["fixture"],"muxes_separate_tracks":true,"writes_subtitle_sidecars":true,"#,
        r#""reports_final_paths":true},"host_held_payload":true}}}"#,
    ));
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
