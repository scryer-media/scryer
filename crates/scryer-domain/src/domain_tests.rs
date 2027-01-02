use super::*;
use std::{collections::HashMap, path::Path};

#[test]
fn media_server_connection_redacts_api_key_from_debug_and_serialization() {
    let now = chrono::Utc::now();
    let connection = MediaServerConnection {
        id: "emby-main".into(),
        provider: MediaServerProvider::Emby,
        display_name: "Emby".into(),
        base_url: "http://emby.test/emby".into(),
        external_url: None,
        enabled: true,
        login_enabled: true,
        linking_enabled: true,
        auto_add_enabled: false,
        default_app_permissions: AppPermissionMask::NONE,
        default_library_grants: vec![],
        machine_id: None,
        api_key: Some("super-secret-api-key".into()),
        emby_server_id: Some("server-id".into()),
        emby_connect_enabled: false,
        silo_api_url: None,
        silo_server_id: None,
        path_mappings: vec![],
        created_at: now,
        updated_at: now,
    };

    let debug = format!("{connection:?}");
    assert!(!debug.contains("super-secret-api-key"));
    assert!(debug.contains("[REDACTED]"));

    let mut serialized = serde_json::to_value(&connection).expect("serialize connection");
    assert!(serialized.get("api_key").is_none());
    serialized["api_key"] = serde_json::json!("restored-secret");
    let restored: MediaServerConnection =
        serde_json::from_value(serialized).expect("deserialize legacy/backup connection");
    assert_eq!(restored.api_key.as_deref(), Some("restored-secret"));
}

#[test]
fn library_root_trimming_preserves_filesystem_roots() {
    assert_eq!(trim_library_root_path(" / "), "/");
    assert_eq!(trim_library_root_path("C:\\"), "C:\\");
    assert_eq!(
        trim_library_root_path("\\\\server\\share\\"),
        "\\\\server\\share\\"
    );
    assert_eq!(trim_library_root_path("/media/movies/"), "/media/movies");
}

#[test]
fn library_root_comparison_canonicalizes_unc_trailing_separators() {
    assert_eq!(
        normalize_library_root_path("\\\\server\\share\\"),
        normalize_library_root_path("\\\\server\\share")
    );
}

// ── is_video_file ─────────────────────────────────────────────────────────

#[test]
fn video_file_mkv() {
    assert!(is_video_file(Path::new("/data/movie.mkv")));
}

#[test]
fn video_file_mp4() {
    assert!(is_video_file(Path::new("/downloads/episode.mp4")));
}

#[test]
fn video_file_avi() {
    assert!(is_video_file(Path::new("old_movie.avi")));
}

#[test]
fn video_file_m2ts() {
    assert!(is_video_file(Path::new("/bluray/BDMV/STREAM/00001.m2ts")));
}

#[test]
fn video_file_webm() {
    assert!(is_video_file(Path::new("clip.webm")));
}

#[test]
fn video_file_strm() {
    assert!(is_video_file(Path::new("/mounts/nzbdav/Show.S01E01.strm")));
}

#[test]
fn video_file_case_insensitive() {
    assert!(is_video_file(Path::new("movie.MKV")));
    assert!(is_video_file(Path::new("movie.Mp4")));
}

#[test]
fn video_file_trailing_quote_extension() {
    let path = Path::new("Fixture.Payload.mkv\"");
    assert!(is_video_file(path));
    assert_eq!(canonical_video_extension(path), Some("mkv"));
}

#[test]
fn video_file_trailing_sanitized_underscore_extension() {
    let path = Path::new("Fixture.Payload.mkv_");
    assert!(is_video_file(path));
    assert_eq!(canonical_video_extension(path), Some("mkv"));
}

#[test]
fn video_file_trailing_dot_extension() {
    let path = Path::new("Fixture.Payload.mkv.");
    assert!(is_video_file(path));
    assert_eq!(canonical_video_extension(path), Some("mkv"));
}

#[test]
fn video_file_double_extension_is_not_video() {
    assert!(!is_video_file(Path::new("Fixture.Payload.mkv.exe")));
}

#[test]
fn video_file_sanitized_artifact_before_executable_extension_is_not_video() {
    assert!(!is_video_file(Path::new("Fixture.Payload.mkv_.exe")));
}

#[test]
fn not_video_file_subtitle() {
    assert!(!is_video_file(Path::new("movie.srt")));
}

#[test]
fn not_video_file_nfo() {
    assert!(!is_video_file(Path::new("movie.nfo")));
}

#[test]
fn not_video_file_image() {
    assert!(!is_video_file(Path::new("poster.jpg")));
}

#[test]
fn not_video_file_no_extension() {
    assert!(!is_video_file(Path::new("README")));
}

#[test]
fn not_video_file_directory() {
    assert!(!is_video_file(Path::new("/data/movies/")));
}

#[test]
fn not_video_file_nzb() {
    assert!(!is_video_file(Path::new("download.nzb")));
}

// ── subtitle/image classification ──────────────────────────────────────────

#[test]
fn subtitle_file_srt() {
    assert!(is_subtitle_file(Path::new("movie.eng.srt")));
    assert!(is_subtitle_file(Path::new("movie.FORCED.ASS")));
}

#[test]
fn not_subtitle_file_video() {
    assert!(!is_subtitle_file(Path::new("movie.mkv")));
}

#[test]
fn image_file_jpeg() {
    assert!(is_image_file(Path::new("poster.jpg")));
    assert!(is_image_file(Path::new("fanart.WEBP")));
}

#[test]
fn not_image_file_subtitle() {
    assert!(!is_image_file(Path::new("movie.eng.srt")));
}

#[test]
fn domain_event_type_all_includes_title_rematched() {
    assert!(DomainEventType::variants().any(|value| value == DomainEventType::TitleRematched));
}

#[test]
fn catalog_settings_permission_does_not_include_system_settings() {
    let mut user = User {
        id: Id::new().0,
        username: "catalog-settings".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization::default(),
    };
    user.authorization.loaded = true;
    user.authorization
        .app
        .insert(AppPermissionMask::MANAGE_CATALOG_SETTINGS);

    assert!(
        !user
            .authorization
            .app
            .contains(AppPermissionMask::MANAGE_SYSTEM_SETTINGS)
    );
}

#[test]
fn explicit_query_facets_gate_text_search() {
    let caps = IndexerProviderCapabilities {
        query_param: Some("q".to_string()),
        supported_query_facets: vec!["movie".to_string(), "anime".to_string()],
        ..IndexerProviderCapabilities::default()
    };

    assert!(caps.supports_query_for_facet("movie"));
    assert!(caps.supports_query_for_facet("ANIME"));
    assert!(!caps.supports_query_for_facet("series"));
}

#[test]
fn legacy_supported_id_facets_imply_text_search() {
    let caps = IndexerProviderCapabilities {
        query_param: Some("q".to_string()),
        supported_ids: HashMap::from([("anime".to_string(), vec!["anidb_id".to_string()])]),
        ..IndexerProviderCapabilities::default()
    };

    assert!(caps.supports_query_for_facet("anime"));
    assert!(!caps.supports_query_for_facet("movie"));
}

#[test]
fn legacy_query_only_caps_accept_current_facets() {
    let caps = IndexerProviderCapabilities {
        query_param: Some("q".to_string()),
        ..IndexerProviderCapabilities::default()
    };

    assert!(caps.supports_query_for_facet("movie"));
    assert!(caps.supports_query_for_facet("series"));
    assert!(caps.supports_query_for_facet("anime"));
    assert!(!caps.supports_query_for_facet("music"));
}

#[test]
fn missing_query_param_disables_query_facets() {
    let caps = IndexerProviderCapabilities {
        supported_query_facets: vec!["movie".to_string()],
        ..IndexerProviderCapabilities::default()
    };

    assert!(!caps.supports_query_for_facet("movie"));
}

// ── normalize_tags ────────────────────────────────────────────────────────

#[test]
fn tags_lowercased() {
    let result = normalize_tags(&["Anime".into(), "ACTION".into()]);
    assert_eq!(result, vec!["action", "anime"]);
}

#[test]
fn tags_deduplication() {
    let result = normalize_tags(&["anime".into(), "Anime".into(), "ANIME".into()]);
    assert_eq!(result, vec!["anime"]);
}

#[test]
fn tags_sorted() {
    let result = normalize_tags(&["zebra".into(), "alpha".into(), "middle".into()]);
    assert_eq!(result, vec!["alpha", "middle", "zebra"]);
}

#[test]
fn tags_whitespace_trimmed() {
    let result = normalize_tags(&[" anime ".into(), "  series  ".into()]);
    assert_eq!(result, vec!["anime", "series"]);
}

#[test]
fn tags_empty_strings_ignored() {
    let result = normalize_tags(&["anime".into(), "".into(), "  ".into()]);
    assert_eq!(result, vec!["anime"]);
}

#[test]
fn tags_scryer_prefix_preserves_case() {
    let result = normalize_tags(&["scryer:season-folder:disabled".into(), "anime".into()]);
    assert!(result.contains(&"scryer:season-folder:disabled".to_string()));
    assert!(result.contains(&"anime".to_string()));
}

#[test]
fn tags_empty_input() {
    let result = normalize_tags(&[]);
    assert!(result.is_empty());
}

// ── config / notification helpers ────────────────────────────────────────

#[test]
fn config_field_type_supports_multiline() {
    assert_eq!(
        ConfigFieldType::parse("multiline"),
        Some(ConfigFieldType::Multiline)
    );
    assert_eq!(ConfigFieldType::Multiline.as_str(), "multiline");
    assert_eq!(ConfigFieldType::parse("path"), Some(ConfigFieldType::Path));
    assert_eq!(ConfigFieldType::Path.as_str(), "path");
    assert_eq!(ConfigFieldType::parse("tag"), Some(ConfigFieldType::Tag));
    assert_eq!(ConfigFieldType::Tag.as_str(), "tag");
    assert_eq!(ConfigFieldType::parse("info"), Some(ConfigFieldType::Info));
    assert_eq!(ConfigFieldType::Info.as_str(), "info");
}

#[test]
fn proxy_provider_types_round_trip() {
    for provider in [
        ProxyProviderType::Byparr,
        ProxyProviderType::Trawl,
        ProxyProviderType::Http,
        ProxyProviderType::Socks4,
        ProxyProviderType::Socks5,
        ProxyProviderType::SshTunnel,
        ProxyProviderType::WireGuard,
    ] {
        assert_eq!(ProxyProviderType::parse(provider.as_str()), Some(provider));
    }
    assert_eq!(
        ProxyProviderType::parse(" SSH-Tunnel "),
        Some(ProxyProviderType::SshTunnel)
    );
    // Both spellings of the product's own name reach the same provider, and
    // the stored form is the one word `wg` itself uses.
    assert_eq!(ProxyProviderType::WireGuard.as_str(), "wireguard");
    assert_eq!(
        ProxyProviderType::parse(" WireGuard "),
        Some(ProxyProviderType::WireGuard)
    );
    assert_eq!(
        ProxyProviderType::parse("wire-guard"),
        Some(ProxyProviderType::WireGuard)
    );
    assert_eq!(
        ProxyProviderType::parse("TRAWL"),
        Some(ProxyProviderType::Trawl)
    );
    assert_eq!(
        ProxyProviderType::parse(" SOCKS5 "),
        Some(ProxyProviderType::Socks5)
    );
    assert_eq!(
        ProxyProviderType::parse(" Socks4 "),
        Some(ProxyProviderType::Socks4)
    );
    assert_eq!(ProxyProviderType::parse("unknown"), None);
    // `socks5h` is not its own provider: it is Socks5 plus remote DNS.
    assert_eq!(ProxyProviderType::parse("socks5h"), None);
    // `socks4a` is likewise Socks4 plus remote DNS, not a fifth provider.
    assert_eq!(ProxyProviderType::parse("socks4a"), None);
}

#[test]
fn proxy_provider_types_split_solver_from_transport() {
    assert_eq!(ProxyProviderType::Byparr.kind(), ProxyKind::ChallengeSolver);
    assert_eq!(ProxyProviderType::Trawl.kind(), ProxyKind::ChallengeSolver);
    assert_eq!(ProxyProviderType::Http.kind(), ProxyKind::Transport);
    assert_eq!(ProxyProviderType::Socks4.kind(), ProxyKind::Transport);
    assert_eq!(ProxyProviderType::Socks5.kind(), ProxyKind::Transport);
    assert_eq!(ProxyProviderType::SshTunnel.kind(), ProxyKind::Tunnel);
    assert!(ProxyProviderType::Trawl.is_challenge_solver());
    assert!(!ProxyProviderType::Trawl.is_transport());
    assert!(ProxyProviderType::Socks5.is_transport());
    assert!(!ProxyProviderType::Socks5.is_challenge_solver());
    // A tunnel is neither: it is not a solver, and it is not a hop that
    // already exists for the HTTP client to dial.
    assert!(ProxyProviderType::SshTunnel.is_tunnel());
    assert!(!ProxyProviderType::SshTunnel.is_transport());
    assert!(!ProxyProviderType::SshTunnel.is_challenge_solver());
    // WireGuard is the second member of that family, so every consumer that
    // branches on `is_tunnel()` inherits it without a second branch.
    assert_eq!(ProxyProviderType::WireGuard.kind(), ProxyKind::Tunnel);
    assert!(ProxyProviderType::WireGuard.is_tunnel());
    assert!(!ProxyProviderType::WireGuard.is_transport());
    assert!(!ProxyProviderType::WireGuard.is_challenge_solver());
}

#[test]
fn notification_channel_type_normalizes_provider_string() {
    let provider = ChannelType::parse("  Jellyfin  ").expect("provider");
    assert_eq!(provider.as_str(), "jellyfin");
}

// ── User permission masks ─────────────────────────────────────────────────

#[test]
fn admin_has_full_permission_masks() {
    let admin = User::new_admin("root");
    assert!(admin.authorization.loaded);
    assert!(
        admin
            .authorization
            .default_library
            .contains(LibraryPermissionMask::VIEW)
    );
    assert!(
        admin
            .authorization
            .default_library
            .contains(LibraryPermissionMask::MANAGE_TITLES)
    );
    assert!(
        admin
            .authorization
            .app
            .contains(AppPermissionMask::MANAGE_USERS)
    );
    assert!(
        admin
            .authorization
            .app
            .contains(AppPermissionMask::MANAGE_SYSTEM_SETTINGS)
    );
}

#[test]
fn user_with_limited_permission_masks() {
    let user = User {
        id: Id::new().0,
        username: "viewer".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            default_library: LibraryPermissionMask::from_permissions([
                LibraryPermission::View,
                LibraryPermission::ManageTitles,
            ]),
            actor_capabilities: ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            loaded: true,
            ..Default::default()
        },
    };
    assert!(
        user.authorization
            .default_library
            .contains(LibraryPermissionMask::VIEW)
    );
    assert!(
        user.authorization
            .default_library
            .contains(LibraryPermissionMask::MANAGE_TITLES)
    );
    assert!(
        !user
            .authorization
            .app
            .contains(AppPermissionMask::MANAGE_SYSTEM_SETTINGS)
    );
    assert!(
        !user
            .authorization
            .app
            .contains(AppPermissionMask::MANAGE_USERS)
    );
}

#[test]
fn user_with_no_permission_masks() {
    let user = User {
        id: Id::new().0,
        username: "empty".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    assert!(
        !user
            .authorization
            .default_library
            .contains(LibraryPermissionMask::VIEW)
    );
    assert!(user.authorization.app.is_empty());
}

#[test]
fn user_with_password_hash_has_full_permission_masks() {
    let user = User::with_password_hash("admin", "hashed_pw");
    assert!(user.authorization.loaded);
    assert!(
        user.authorization
            .app
            .contains(AppPermissionMask::MANAGE_USERS)
    );
    assert_eq!(user.password_hash.as_deref(), Some("hashed_pw"));
}

#[test]
fn manage_subtitles_permission_round_trips_through_mask_and_string() {
    assert_eq!(
        LibraryPermission::ManageSubtitles.as_str(),
        "manage_subtitles"
    );
    assert_eq!(
        LibraryPermission::parse("manage_subtitles"),
        Some(LibraryPermission::ManageSubtitles)
    );
    assert_eq!(
        LibraryPermission::parse("Manage-Subtitle"),
        Some(LibraryPermission::ManageSubtitles)
    );

    let mask = LibraryPermissionMask::from_permissions([
        LibraryPermission::View,
        LibraryPermission::ManageSubtitles,
    ]);
    assert_eq!(mask.bits(), 1 | (1 << 6));
    assert!(mask.contains(LibraryPermissionMask::MANAGE_SUBTITLES));
    assert_eq!(
        mask.to_permissions(),
        vec![LibraryPermission::View, LibraryPermission::ManageSubtitles]
    );
}

#[test]
fn manage_subtitles_bit_does_not_collide_with_existing_bits() {
    for (mask, bit) in [
        (LibraryPermissionMask::VIEW, 1u64 << 0),
        (LibraryPermissionMask::MANAGE_TITLES, 1 << 1),
        (LibraryPermissionMask::RESOLVE_IMPORTS, 1 << 2),
        (LibraryPermissionMask::MANAGE_LIBRARY, 1 << 3),
        (LibraryPermissionMask::REQUEST, 1 << 4),
        (LibraryPermissionMask::AUTO_APPROVE_REQUESTS, 1 << 5),
        (LibraryPermissionMask::MANAGE_SUBTITLES, 1 << 6),
    ] {
        assert_eq!(mask.bits(), bit);
    }
}

#[test]
fn manage_titles_shadows_manage_subtitles() {
    let manage_titles = LibraryPermissionMask::from_permissions([
        LibraryPermission::View,
        LibraryPermission::ManageTitles,
    ]);
    assert!(
        manage_titles
            .with_request_shadowing()
            .contains(LibraryPermissionMask::MANAGE_SUBTITLES)
    );
    // The broader grant owns the bit; storage never duplicates it.
    assert!(
        !manage_titles
            .normalized_for_storage()
            .contains(LibraryPermissionMask::MANAGE_SUBTITLES)
    );
    let stored = LibraryPermissionMask::from_permissions([
        LibraryPermission::View,
        LibraryPermission::ManageTitles,
        LibraryPermission::ManageSubtitles,
    ])
    .normalized_for_storage();
    assert!(!stored.contains(LibraryPermissionMask::MANAGE_SUBTITLES));
    assert!(stored.contains(LibraryPermissionMask::MANAGE_TITLES));

    // An explicit grant without Manage Titles survives normalization.
    let explicit = LibraryPermissionMask::from_permissions([
        LibraryPermission::View,
        LibraryPermission::ManageSubtitles,
    ]);
    assert_eq!(explicit.normalized_for_storage(), explicit);
    assert!(
        explicit
            .with_request_shadowing()
            .contains(LibraryPermissionMask::MANAGE_SUBTITLES)
    );

    // A bare viewer never gains it.
    let viewer = LibraryPermissionMask::from_permissions([LibraryPermission::View]);
    assert!(
        !viewer
            .with_request_shadowing()
            .contains(LibraryPermissionMask::MANAGE_SUBTITLES)
    );
}

#[test]
fn has_library_permission_honours_manage_subtitles_shadowing() {
    let authorization = UserAuthorization {
        libraries: std::collections::HashMap::from([
            (
                "library-a".to_string(),
                LibraryPermissionMask::from_permissions([
                    LibraryPermission::View,
                    LibraryPermission::ManageSubtitles,
                ]),
            ),
            (
                "library-b".to_string(),
                LibraryPermissionMask::from_permissions([LibraryPermission::View]),
            ),
            (
                "library-c".to_string(),
                LibraryPermissionMask::from_permissions([
                    LibraryPermission::View,
                    LibraryPermission::ManageTitles,
                ]),
            ),
        ]),
        loaded: true,
        ..Default::default()
    };

    assert!(authorization.has_library_permission("library-a", LibraryPermission::ManageSubtitles));
    assert!(!authorization.has_library_permission("library-b", LibraryPermission::ManageSubtitles));
    assert!(authorization.has_library_permission("library-c", LibraryPermission::ManageSubtitles));
    assert!(authorization.has_any_library_permission(LibraryPermission::ManageSubtitles));

    let viewer_only = UserAuthorization {
        libraries: std::collections::HashMap::from([(
            "library-b".to_string(),
            LibraryPermissionMask::from_permissions([LibraryPermission::View]),
        )]),
        loaded: true,
        ..Default::default()
    };
    assert!(!viewer_only.has_any_library_permission(LibraryPermission::ManageSubtitles));
}

#[test]
fn manage_titles_implies_view_and_a_shadowed_grant_stores_unchanged() {
    let title_manager = LibraryPermissionMask::from_permissions([LibraryPermission::ManageTitles]);
    assert!(
        title_manager
            .with_request_shadowing()
            .contains(LibraryPermissionMask::VIEW)
    );
    // The API hands out shadowed masks; saving one back stores what was read.
    assert_eq!(
        title_manager
            .with_request_shadowing()
            .normalized_for_storage(),
        title_manager
    );
    let both = LibraryPermissionMask::from_permissions([
        LibraryPermission::View,
        LibraryPermission::ManageTitles,
    ]);
    assert_eq!(both.normalized_for_storage(), title_manager);
    // Without Manage Titles, View is the grant itself and stays.
    let viewer = LibraryPermissionMask::from_permissions([LibraryPermission::View]);
    assert_eq!(viewer.normalized_for_storage(), viewer);

    let authorization = UserAuthorization {
        libraries: std::collections::HashMap::from([
            ("library-managed".to_string(), title_manager),
            (
                "library-resolver".to_string(),
                LibraryPermissionMask::from_permissions([LibraryPermission::ResolveImports]),
            ),
        ]),
        loaded: true,
        ..Default::default()
    };
    assert!(authorization.has_library_permission("library-managed", LibraryPermission::View));
    assert!(!authorization.has_library_permission("library-resolver", LibraryPermission::View));
    assert!(!authorization.has_library_permission("library-unknown", LibraryPermission::View));
    assert!(authorization.has_any_library_permission(LibraryPermission::View));
    // The implied View widens nothing else the mask does not hold.
    assert!(
        !authorization.has_library_permission("library-managed", LibraryPermission::ManageLibrary)
    );
    assert!(
        !authorization.has_library_permission("library-managed", LibraryPermission::ResolveImports)
    );

    let resolver_only = UserAuthorization {
        libraries: std::collections::HashMap::from([(
            "library-resolver".to_string(),
            LibraryPermissionMask::from_permissions([LibraryPermission::ResolveImports]),
        )]),
        loaded: true,
        ..Default::default()
    };
    assert!(!resolver_only.has_any_library_permission(LibraryPermission::View));
}

#[test]
fn full_admin_holds_manage_subtitles() {
    assert!(
        UserAuthorization::full_admin()
            .has_library_permission("any-library", LibraryPermission::ManageSubtitles)
    );
    assert!(
        User::new_admin("root")
            .authorization
            .has_library_permission("any-library", LibraryPermission::ManageSubtitles)
    );
}

// ── ImportStatus / ImportDecision as_str ───────────────────────────────────

#[test]
fn import_status_as_str() {
    assert_eq!(ImportStatus::Pending.as_str(), "pending");
    assert_eq!(ImportStatus::Running.as_str(), "running");
    assert_eq!(ImportStatus::Processing.as_str(), "processing");
    assert_eq!(ImportStatus::Completed.as_str(), "completed");
    assert_eq!(ImportStatus::Failed.as_str(), "failed");
    assert_eq!(ImportStatus::Skipped.as_str(), "skipped");
    assert!(ImportStatus::Pending.is_active());
    assert!(ImportStatus::Running.is_active());
    assert!(ImportStatus::Processing.is_active());
    assert!(!ImportStatus::Completed.is_active());
}

#[test]
fn import_decision_as_str() {
    assert_eq!(ImportDecision::Imported.as_str(), "imported");
    assert_eq!(ImportDecision::Rejected.as_str(), "rejected");
    assert_eq!(ImportDecision::Skipped.as_str(), "skipped");
    assert_eq!(ImportDecision::Conflict.as_str(), "conflict");
    assert_eq!(ImportDecision::Unmatched.as_str(), "unmatched");
    assert_eq!(ImportDecision::Failed.as_str(), "failed");
}

#[test]
fn import_type_parse_includes_manual_import() {
    assert_eq!(ImportType::ManualImport.as_str(), "manual_import");
    assert_eq!(
        ImportType::parse("manual_import"),
        Some(ImportType::ManualImport)
    );
}

#[test]
fn import_error_code_round_trips() {
    assert_eq!(ImportErrorCode::FileNotFound.as_str(), "file_not_found");
    assert_eq!(
        ImportErrorCode::parse("episode_lookup_failed"),
        Some(ImportErrorCode::EpisodeLookupFailed)
    );
    assert_eq!(
        ImportErrorCode::SourceJobFailed.as_str(),
        "source_job_failed"
    );
    assert_eq!(
        ImportErrorCode::parse("source_job_failed"),
        Some(ImportErrorCode::SourceJobFailed)
    );
    assert_eq!(
        ImportErrorCode::parse("policy_mismatch"),
        Some(ImportErrorCode::PolicyMismatch)
    );
    assert_eq!(
        ImportErrorCode::parse("unknown"),
        Some(ImportErrorCode::Unknown)
    );
}

#[test]
fn import_mode_as_str_and_setting_parse() {
    assert_eq!(ImportMode::HardlinkOrCopy.as_str(), "hardlink_or_copy");
    assert_eq!(ImportMode::Move.as_str(), "move");
    assert_eq!(
        ImportMode::from_setting("hardlink_or_copy"),
        Ok(ImportMode::HardlinkOrCopy)
    );
    assert_eq!(ImportMode::from_setting("move"), Ok(ImportMode::Move));
    assert!(ImportMode::from_setting("auto").is_err());
}

#[test]
fn after_file_delete_round_trips_and_stops_by_default() {
    for choice in [
        AfterFileDelete::StopMonitoring,
        AfterFileDelete::KeepMonitoring,
    ] {
        assert_eq!(
            AfterFileDelete::from_stored(choice.as_stored()),
            Some(choice)
        );
    }
    assert_eq!(AfterFileDelete::from_stored("forget_it"), None);
    assert_eq!(AfterFileDelete::default(), AfterFileDelete::StopMonitoring);
}

#[test]
fn seeding_profile_enums_round_trip() {
    assert_eq!(SeasonPackSeedMode::Inherit.as_str(), "inherit");
    assert_eq!(SeasonPackSeedMode::Override.as_str(), "override");
    assert_eq!(
        SeasonPackSeedMode::parse("override"),
        Some(SeasonPackSeedMode::Override)
    );
    assert_eq!(SeasonPackSeedMode::parse("season"), None);
    assert_eq!(SeasonPackSeedMode::default(), SeasonPackSeedMode::Inherit);

    assert_eq!(SeedGoalMetAction::RemoveEntry.as_str(), "remove_entry");
    assert_eq!(SeedGoalMetAction::StopSeeding.as_str(), "stop_seeding");
    assert_eq!(SeedGoalMetAction::Keep.as_str(), "keep");
    assert_eq!(
        SeedGoalMetAction::parse("stop_seeding"),
        Some(SeedGoalMetAction::StopSeeding)
    );
    assert_eq!(SeedGoalMetAction::parse("pause"), None);
    assert_eq!(SeedGoalMetAction::default(), SeedGoalMetAction::RemoveEntry);

    assert_eq!(PostImportTracking::Park.as_str(), "park");
    assert_eq!(PostImportTracking::HandOff.as_str(), "hand_off");
    for mode in [PostImportTracking::Park, PostImportTracking::HandOff] {
        assert_eq!(PostImportTracking::parse(mode.as_str()), Some(mode));
    }
    assert_eq!(PostImportTracking::parse("handoff"), None);
    // Park is the fail-closed default: Scryer keeps managing the torrent.
    assert_eq!(PostImportTracking::default(), PostImportTracking::Park);
    assert!(PostImportTracking::HandOff.is_hand_off());
    assert!(!PostImportTracking::Park.is_hand_off());
}

#[test]
fn seeding_profile_normalizes_and_validates_goals() {
    let now = chrono::Utc::now();
    let base = SeedingProfile {
        id: "profile-1".into(),
        name: "  Private tracker  ".into(),
        ratio: Some(1.5),
        seed_time_minutes: Some(4320),
        season_pack_mode: SeasonPackSeedMode::Inherit,
        season_pack_ratio: Some(3.0),
        season_pack_seed_time_minutes: Some(120),
        honor_tracker_minimums: true,
        goal_met_action: SeedGoalMetAction::RemoveEntry,
        never_remove: false,
        minimum_seeders: None,
        post_import_tracking: PostImportTracking::Park,
        created_at: now,
        updated_at: now,
    };

    let inherited = base.clone().normalized();
    assert_eq!(inherited.name, "Private tracker");
    assert_eq!(inherited.season_pack_ratio, None);
    assert_eq!(inherited.season_pack_seed_time_minutes, None);
    assert_eq!(inherited.effective_ratio(true), Some(1.5));
    assert_eq!(inherited.effective_seed_time_minutes(true), Some(4320));

    let mut overridden = base.clone();
    overridden.season_pack_mode = SeasonPackSeedMode::Override;
    let overridden = overridden.normalized();
    assert_eq!(overridden.effective_ratio(true), Some(3.0));
    assert_eq!(overridden.effective_ratio(false), Some(1.5));
    assert_eq!(overridden.effective_seed_time_minutes(true), Some(120));

    assert!(inherited.validate().is_ok());

    let mut unnamed = base.clone();
    unnamed.name = "   ".into();
    assert!(unnamed.validate().is_err());

    let mut zero_ratio = base.clone();
    zero_ratio.ratio = Some(0.0);
    zero_ratio.season_pack_mode = SeasonPackSeedMode::Override;
    zero_ratio.season_pack_ratio = Some(0.0);
    assert!(zero_ratio.validate().is_ok());
    assert_eq!(zero_ratio.effective_ratio(false), Some(0.0));
    assert_eq!(zero_ratio.effective_ratio(true), Some(0.0));

    for invalid in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut invalid_ratio = base.clone();
        invalid_ratio.ratio = Some(invalid);
        assert!(invalid_ratio.validate().is_err());
        invalid_ratio.ratio = None;
        invalid_ratio.season_pack_ratio = Some(invalid);
        assert!(invalid_ratio.validate().is_err());
    }

    let mut negative_time = base;
    negative_time.seed_time_minutes = Some(-1);
    assert!(negative_time.validate().is_err());
}

#[test]
fn import_strategy_as_str() {
    assert_eq!(ImportStrategy::HardLink.as_str(), "hardlink");
    assert_eq!(ImportStrategy::Copy.as_str(), "copy");
    assert_eq!(ImportStrategy::Symlink.as_str(), "symlink");
    assert_eq!(ImportStrategy::Move.as_str(), "move");
}

// ── NewTitle ──────────────────────────────────────────────────────────────

#[test]
fn new_title_with_defaults() {
    let title = NewTitle::with_defaults("Test Movie", MediaFacet::Movie);
    assert_eq!(title.name, "Test Movie");
    assert_eq!(title.facet, MediaFacet::Movie);
    assert!(title.monitored);
    assert!(title.tags.is_empty());
    assert!(title.external_ids.is_empty());
}

// ── parse_query ───────────────────────────────────────────────────────────

#[test]
fn parse_query_trims_and_lowercases() {
    assert_eq!(parse_query("  Velvet Comet  "), "velvet comet");
    assert_eq!(parse_query("UPPERCASE"), "uppercase");
}

#[test]
fn config_field_type_accepts_secret_alias() {
    assert_eq!(
        ConfigFieldType::parse("secret"),
        Some(ConfigFieldType::Password)
    );
}

// ── TrackedDownloadState::ImportedSeeding ─────────────────────────────────

#[test]
fn tracked_download_states_round_trip_through_their_wire_names() {
    for state in [
        TrackedDownloadState::Downloading,
        TrackedDownloadState::ImportPending,
        TrackedDownloadState::Importing,
        TrackedDownloadState::Imported,
        TrackedDownloadState::ImportedSeeding,
        TrackedDownloadState::ImportBlocked,
        TrackedDownloadState::FailedPending,
        TrackedDownloadState::Failed,
        TrackedDownloadState::Ignored,
    ] {
        assert_eq!(
            TrackedDownloadState::from_str_opt(state.as_str()),
            Some(state),
            "{} did not round-trip",
            state.as_str()
        );
    }
    assert_eq!(
        TrackedDownloadState::ImportedSeeding.as_str(),
        "imported_seeding"
    );
}

#[test]
fn imported_seeding_is_settled_but_not_terminal() {
    // Not terminal: the torrent is still live in the client and has to be
    // re-evaluated against its seeding goal on every poll.
    assert!(!TrackedDownloadState::ImportedSeeding.is_terminal());
    // Settled: the payload is already in the library, so no further import
    // work may be dispatched for it.
    assert!(TrackedDownloadState::ImportedSeeding.is_import_settled());
    assert!(TrackedDownloadState::ImportedSeeding.counts_as_imported());
    assert!(TrackedDownloadState::Imported.counts_as_imported());
    assert!(!TrackedDownloadState::Failed.counts_as_imported());
    assert!(!TrackedDownloadState::Downloading.is_import_settled());
}

// ── seeding history events ────────────────────────────────────────────────

#[test]
fn seeding_history_event_types_round_trip_through_their_wire_names() {
    for event_type in TitleHistoryEventType::ALL {
        assert_eq!(
            TitleHistoryEventType::parse(event_type.as_str()),
            Some(*event_type),
            "{} did not round-trip",
            event_type.as_str()
        );
    }
    assert_eq!(
        TitleHistoryEventType::SeedingStarted.as_str(),
        "seeding_started"
    );
    assert_eq!(
        TitleHistoryEventType::SeedingCompleted.as_str(),
        "seeding_completed"
    );
}

#[test]
fn seeding_domain_event_types_round_trip_and_match_their_payloads() {
    for event_type in DomainEventType::variants() {
        assert_eq!(
            DomainEventType::parse(event_type.as_str()),
            Some(event_type),
            "{} did not round-trip",
            event_type.as_str()
        );
    }

    let started = DomainEventPayload::SeedingStarted(SeedingStartedEventData {
        title: None,
        download_client_item_id: "hash-1".to_string(),
        client_id: None,
        client_type: Some("qbittorrent".to_string()),
        source_provider: None,
        source_title: None,
        reason: "profile_goal_unmet".to_string(),
        seed_ratio: Some(0.4),
        seed_time_seconds: Some(120),
    });
    assert_eq!(started.event_type(), DomainEventType::SeedingStarted);

    let completed = DomainEventPayload::SeedingCompleted(SeedingCompletedEventData {
        title: None,
        download_client_item_id: "hash-1".to_string(),
        client_id: None,
        client_type: Some("qbittorrent".to_string()),
        source_provider: None,
        source_title: None,
        action: "removed".to_string(),
        reason: "profile_goal_met".to_string(),
        seed_ratio: Some(2.1),
        seed_time_seconds: Some(90_000),
    });
    assert_eq!(completed.event_type(), DomainEventType::SeedingCompleted);

    // Payloads are persisted as JSON and read back by the history projection.
    let encoded = serde_json::to_string(&completed).expect("serialize seeding payload");
    assert_eq!(
        serde_json::from_str::<DomainEventPayload>(&encoded).expect("deserialize"),
        completed
    );
}

/// These mirror `provider-config-fields.test.ts` in the web client. The two
/// evaluators have to agree: the form decides what to show and the host decides
/// what to accept, and a disagreement leaves an operator staring at an error
/// about a field they cannot see.
mod config_field_conditions {
    use crate::{
        ConditionOp, ConfigFieldDef, FieldCondition, config_field_is_required,
        config_field_is_visible,
    };
    use std::collections::HashMap;

    fn values() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("definition", "custom"),
            ("cookie", "  "),
            ("profile_id", "nzbgeek"),
        ])
    }

    fn condition(key: &str, op: ConditionOp, values: &[&str]) -> FieldCondition {
        FieldCondition {
            key: key.to_string(),
            op,
            values: values.iter().map(|value| value.to_string()).collect(),
        }
    }

    #[test]
    fn each_operator_matches_the_client() {
        let values = values();
        let holds = |key: &str, op: ConditionOp, expected: &[&str]| {
            condition(key, op, expected).holds(values.get(key).copied())
        };

        assert!(holds("definition", ConditionOp::Eq, &["custom"]));
        assert!(!holds("definition", ConditionOp::Eq, &["byo"]));
        assert!(holds("definition", ConditionOp::Ne, &["byo"]));
        assert!(holds(
            "profile_id",
            ConditionOp::In,
            &["nzbgeek", "drunkenslug"]
        ));
        assert!(!holds("profile_id", ConditionOp::In, &["drunkenslug"]));
        assert!(holds("profile_id", ConditionOp::NotIn, &["drunkenslug"]));
        // whitespace-only reads as empty, matching the client's trim
        assert!(!holds("cookie", ConditionOp::NonEmpty, &[]));
        assert!(holds("definition", ConditionOp::NonEmpty, &[]));
        // a field that was never filled in reads the same as one cleared by hand
        assert!(!holds("never_set", ConditionOp::NonEmpty, &[]));
        assert!(holds("never_set", ConditionOp::Eq, &[""]));
    }

    #[test]
    fn a_hidden_field_is_never_required() {
        let field = ConfigFieldDef {
            key: "definition_yaml".to_string(),
            required: true,
            visible_when: Some(condition("definition", ConditionOp::Eq, &["custom"])),
            ..Default::default()
        };

        let custom = |key: &str| {
            if key == "definition" {
                Some("custom")
            } else {
                None
            }
        };
        assert!(config_field_is_visible(&field, custom));
        assert!(config_field_is_required(&field, custom));

        let bundled = |key: &str| {
            if key == "definition" {
                Some("aether")
            } else {
                None
            }
        };
        assert!(!config_field_is_visible(&field, bundled));
        assert!(!config_field_is_required(&field, bundled));
    }

    #[test]
    fn required_when_raises_a_field_that_declared_it_optional() {
        let field = ConfigFieldDef {
            key: "api_key".to_string(),
            required: false,
            required_when: Some(condition("profile_id", ConditionOp::In, &["nzbgeek"])),
            ..Default::default()
        };

        let keyed = |key: &str| {
            if key == "profile_id" {
                Some("nzbgeek")
            } else {
                None
            }
        };
        assert!(config_field_is_required(&field, keyed));

        let unkeyed = |key: &str| {
            if key == "profile_id" {
                Some("custom")
            } else {
                None
            }
        };
        assert!(!config_field_is_required(&field, unkeyed));
    }

    #[test]
    fn a_field_declaring_nothing_is_shown_and_keeps_its_own_requiredness() {
        let field = ConfigFieldDef {
            key: "base_url".to_string(),
            required: true,
            ..Default::default()
        };
        let none = |_: &str| None;
        assert!(config_field_is_visible(&field, none));
        assert!(config_field_is_required(&field, none));
    }
}

// ── numbering bridge from TVDB episode orders ─────────────────────────────

fn order_entry(tvdb_id: i64, season: i32, episode: i32, name: &str) -> EpisodeOrderEntry {
    EpisodeOrderEntry {
        tvdb_id,
        season_number: Some(season),
        episode_number: Some(episode),
        absolute_number: None,
        contiguous_absolute_number: None,
        name: name.to_string(),
        ..Default::default()
    }
}

/// Synthetic series: official season 1 runs E24..E27 as four separate
/// episodes; the alternate order splits the same run differently, so the
/// offset between the two changes partway through the season.
fn non_constant_offset_orders() -> (Vec<EpisodeOrderEntry>, Vec<EpisodeOrderEntry>) {
    let official = vec![
        order_entry(9001, 1, 24, "Lantern Pass"),
        order_entry(9002, 1, 25, "Salt Marsh Relay"),
        order_entry(9003, 1, 26, "Quarry Signal"),
        order_entry(9004, 1, 27, "Tin Roof Choir"),
    ];
    let alternate = vec![
        order_entry(9001, 1, 24, "Lantern Pass"),
        order_entry(9002, 1, 25, "Salt Marsh Relay"),
        order_entry(9003, 1, 27, "Quarry Signal"),
        order_entry(9004, 1, 28, "Tin Roof Choir"),
    ];
    (official, alternate)
}

#[test]
fn episode_orders_compress_into_runs_across_a_non_constant_offset() {
    let (official, alternate) = non_constant_offset_orders();
    let bridge = numbering_bridge_from_episode_orders(
        &official,
        &alternate,
        NumberingBridgeSource::TvdbAlternate,
    )
    .expect("bridge");

    assert_eq!(bridge.source, NumberingBridgeSource::TvdbAlternate);
    assert_eq!(bridge.corroborating_order.as_deref(), Some("alternate"));
    assert_eq!(bridge.seasons.len(), 1);
    let season = &bridge.seasons[0];
    assert_eq!(season.index, 1);
    assert!(season.titles.is_empty());
    // The offset changes at alternate E27, so the run has to break there.
    assert_eq!(
        season.ranges,
        vec![
            AnimeCommunitySeasonRange {
                community_episode_start: 24,
                community_episode_end: Some(25),
                tvdb_season: 1,
                tvdb_episode_start: 24,
                tvdb_episode_end: Some(25),
            },
            AnimeCommunitySeasonRange {
                community_episode_start: 27,
                community_episode_end: Some(28),
                tvdb_season: 1,
                tvdb_episode_start: 26,
                tvdb_episode_end: Some(27),
            },
        ]
    );
    // Not a closed 1..=N run, so no episode count is claimed.
    assert_eq!(season.episode_count, None);
    assert_eq!(season.tvdb_for_community_episode(27), Some((1, 26)));
    assert_eq!(season.tvdb_for_community_episode(28), Some((1, 27)));
    assert_eq!(season.community_for_tvdb_episode(1, 26), Some(27));
}

#[test]
fn episode_orders_split_a_season_boundary_into_its_own_bridge_season() {
    let official = vec![
        order_entry(7001, 1, 11, "Pier Lights"),
        order_entry(7002, 1, 12, "Cold Kiln"),
        order_entry(7003, 2, 1, "Verge Season"),
        order_entry(7004, 2, 2, "Paper Ferry"),
    ];
    // The alternate order keeps all four in one season of its own.
    let alternate = vec![
        order_entry(7001, 1, 1, "Pier Lights"),
        order_entry(7002, 1, 2, "Cold Kiln"),
        order_entry(7003, 1, 3, "Verge Season"),
        order_entry(7004, 1, 4, "Paper Ferry"),
    ];
    let bridge =
        numbering_bridge_from_episode_orders(&official, &alternate, NumberingBridgeSource::TvdbDvd)
            .expect("bridge");

    assert_eq!(bridge.source, NumberingBridgeSource::TvdbDvd);
    assert_eq!(bridge.corroborating_order.as_deref(), Some("dvd"));
    let season = &bridge.seasons[0];
    // A run cannot span two official seasons, so the boundary breaks it.
    assert_eq!(season.ranges.len(), 2);
    assert_eq!(season.ranges[0].tvdb_season, 1);
    assert_eq!(season.ranges[1].tvdb_season, 2);
    assert_eq!(season.episode_count, Some(4));
    assert_eq!(season.tvdb_for_community_episode(3), Some((2, 1)));
}

#[test]
fn an_alternate_order_identical_to_the_official_one_builds_no_bridge() {
    let (official, _) = non_constant_offset_orders();
    assert!(
        numbering_bridge_from_episode_orders(
            &official,
            &official,
            NumberingBridgeSource::TvdbAlternate,
        )
        .is_none()
    );
}

#[test]
fn an_empty_or_disjoint_alternate_order_builds_no_bridge() {
    let (official, alternate) = non_constant_offset_orders();
    assert!(
        numbering_bridge_from_episode_orders(&official, &[], NumberingBridgeSource::TvdbAlternate,)
            .is_none()
    );
    assert!(
        numbering_bridge_from_episode_orders(&[], &alternate, NumberingBridgeSource::TvdbDvd)
            .is_none()
    );
    // No shared tvdb ids: nothing to translate through.
    let disjoint = vec![order_entry(5001, 1, 1, "Unrelated")];
    assert!(
        numbering_bridge_from_episode_orders(
            &official,
            &disjoint,
            NumberingBridgeSource::TvdbAlternate,
        )
        .is_none()
    );
}

#[test]
fn a_bridge_stored_before_the_source_column_reads_back_as_anime_community() {
    let stored = r#"{"generated_on":"2026-01-01","corroborating_order":null,"seasons":[]}"#;
    let bridge: AnimeNumberingBridge = serde_json::from_str(stored).expect("deserialize");
    assert_eq!(bridge.source, NumberingBridgeSource::AnimeCommunity);
    assert!(!bridge.source.is_tvdb_alternate_order());
}

#[test]
fn release_numbering_parses_stored_tag_values() {
    assert_eq!(
        ReleaseNumbering::from_str_or_default("dvd"),
        ReleaseNumbering::Dvd
    );
    assert_eq!(
        ReleaseNumbering::from_str_or_default(" Alternate "),
        ReleaseNumbering::Alternate
    );
    assert_eq!(
        ReleaseNumbering::from_str_or_default("nonsense"),
        ReleaseNumbering::Auto
    );
    assert_eq!(ReleaseNumbering::Official.forced_season_type(), None);
    assert_eq!(ReleaseNumbering::Dvd.forced_season_type(), Some("dvd"));
    assert_eq!(ReleaseNumbering::Alternate.as_str(), "alternate");
}

#[test]
fn release_numbering_admits_only_the_bridge_its_setting_names() {
    use NumberingBridgeSource::{AnimeCommunity, TvdbAlternate, TvdbDvd};
    for source in [AnimeCommunity, TvdbAlternate, TvdbDvd] {
        assert!(ReleaseNumbering::Auto.admits_bridge_source(source));
        assert!(!ReleaseNumbering::Official.admits_bridge_source(source));
    }
    assert!(ReleaseNumbering::Alternate.admits_bridge_source(TvdbAlternate));
    assert!(!ReleaseNumbering::Alternate.admits_bridge_source(TvdbDvd));
    assert!(!ReleaseNumbering::Alternate.admits_bridge_source(AnimeCommunity));
    assert!(ReleaseNumbering::Dvd.admits_bridge_source(TvdbDvd));
    assert!(!ReleaseNumbering::Dvd.admits_bridge_source(TvdbAlternate));
    assert!(!ReleaseNumbering::Dvd.admits_bridge_source(AnimeCommunity));
}

fn scale_episode(id: &str, raw: Option<&str>, contiguous: Option<i32>) -> Episode {
    Episode {
        layout: None,
        id: id.to_string(),
        title_id: "title-1".to_string(),
        collection_id: None,
        episode_type: EpisodeType::Standard,
        episode_number: None,
        season_number: None,
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: raw.map(str::to_string),
        contiguous_absolute_number: contiguous,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

#[test]
fn absolute_scale_is_contiguous_when_the_catalog_carries_any_contiguous_number() {
    // Story episode 12, the special interleaved at raw 13, story episode 13
    // (raw 14), and a trailing episode SMG could not number yet.
    let catalog = vec![
        scale_episode("s01e12", Some("12"), Some(12)),
        scale_episode("s00e01", Some("13"), None),
        scale_episode("s01e13", Some("14"), Some(13)),
        scale_episode("s01e14", None, None),
    ];
    let scale = AbsoluteScale::for_catalog(&catalog);
    assert_eq!(scale, AbsoluteScale::Contiguous);
    assert_eq!(scale.episode_absolute(&catalog[2]), Some(13));
    // Never mixed: the special's raw 13 is not read on the contiguous scale.
    assert_eq!(scale.episode_absolute(&catalog[1]), None);
    assert_eq!(scale.episode_absolute(&catalog[3]), None);
}

#[test]
fn absolute_scale_is_raw_when_the_catalog_carries_no_contiguous_number() {
    let catalog = vec![
        scale_episode("s01e12", Some("12"), None),
        scale_episode("s00e01", Some("13"), None),
        scale_episode("s01e13", Some("14"), None),
    ];
    let scale = AbsoluteScale::for_catalog(&catalog);
    assert_eq!(scale, AbsoluteScale::Raw);
    assert_eq!(scale.episode_absolute(&catalog[1]), Some(13));
    assert_eq!(scale.episode_absolute(&catalog[2]), Some(14));
    assert_eq!(AbsoluteScale::for_catalog(&[]), AbsoluteScale::Raw);
}

#[test]
fn absolute_scale_reads_the_bridge_start_of_its_own_scale_only() {
    let season = AnimeCommunitySeason {
        index: 2,
        absolute_start: Some(27),
        contiguous_absolute_start: Some(25),
        ..AnimeCommunitySeason::default()
    };
    assert_eq!(AbsoluteScale::Raw.season_absolute_start(&season), Some(27));
    assert_eq!(
        AbsoluteScale::Contiguous.season_absolute_start(&season),
        Some(25)
    );
    let raw_only = AnimeCommunitySeason {
        index: 2,
        absolute_start: Some(27),
        ..AnimeCommunitySeason::default()
    };
    assert_eq!(
        AbsoluteScale::Contiguous.season_absolute_start(&raw_only),
        None
    );
}

#[test]
fn community_season_rows_stored_before_the_contiguous_start_still_deserialize() {
    let season: AnimeCommunitySeason = serde_json::from_value(serde_json::json!({
        "index": 1,
        "anidb_id": null,
        "anilist_id": null,
        "mal_id": null,
        "titles": [],
        "ranges": [],
        "absolute_start": 1,
        "episode_count": 12
    }))
    .expect("legacy community season row");
    assert_eq!(season.absolute_start, Some(1));
    assert_eq!(season.contiguous_absolute_start, None);
}

fn classify_names<'a>(names: &[&'a str]) -> NoVideoDownloadContents<'a> {
    classify_no_video_download(names.iter().map(|name| Path::new(*name)))
}

#[test]
fn no_video_download_of_only_an_executable_is_unwanted() {
    let exe = "Fixture.Release.2020.1080p-GROUP/Fixture.Release.2020.1080p-GROUP.EXE";
    assert_eq!(
        classify_names(&[exe]),
        NoVideoDownloadContents::UnwantedExecutables(vec![Path::new(exe)])
    );
}

#[test]
fn no_video_download_of_executable_with_helpers_is_unwanted() {
    assert_eq!(
        classify_names(&[
            "job/Fixture.Release.2020.1080p-GROUP.nfo",
            "job/Fixture.Release.2020.1080p-GROUP.exe",
            "job/Fixture.Release.2020.1080p-GROUP.srt",
            "job/Fixture.Release.2020.1080p-GROUP.vol00+01.PAR2",
            "job/Setup.Lnk",
        ]),
        NoVideoDownloadContents::UnwantedExecutables(vec![
            Path::new("job/Fixture.Release.2020.1080p-GROUP.exe"),
            Path::new("job/Setup.Lnk"),
        ])
    );
}

#[test]
fn no_video_download_with_an_ambiguous_file_needs_review() {
    for ambiguous in [
        "job/abcdef0123456789",
        "job/abcdef0123456789.x7q",
        "job/Fixture.Release.2020.1080p-GROUP.rar",
        "job/Fixture.Release.2020.1080p-GROUP.r00",
    ] {
        assert_eq!(
            classify_names(&["job/Fixture.Release.2020.1080p-GROUP.exe", ambiguous]),
            NoVideoDownloadContents::Other,
            "{ambiguous}"
        );
    }
}

#[test]
fn no_video_download_with_a_video_is_not_unwanted() {
    assert_eq!(
        classify_names(&[
            "job/Fixture.Release.2020.1080p-GROUP.exe",
            "job/Sample/fixture-sample.mkv",
        ]),
        NoVideoDownloadContents::Other
    );
}

#[test]
fn no_video_download_without_files_or_with_helpers_alone_is_unchanged() {
    assert_eq!(classify_names(&[]), NoVideoDownloadContents::Empty);
    assert_eq!(
        classify_names(&["job/Fixture.Release.2020.1080p-GROUP.nfo"]),
        NoVideoDownloadContents::Other
    );
}

#[test]
fn executable_extensions_match_case_insensitively() {
    for extension in EXECUTABLE_EXTENSIONS {
        let upper = format!("file.{}", extension.to_ascii_uppercase());
        assert!(is_executable_file(Path::new(&upper)), "{upper}");
    }
    assert!(!is_executable_file(Path::new("file.mkv")));
    assert!(!is_executable_file(Path::new("exe")));
}

#[test]
fn archive_password_reason_is_independent_of_the_sentence() {
    use crate::DownloadPasswordFailure as Failure;
    assert_eq!(
        Failure::from_stored_reason(Some("ARCHIVE_PASSWORD_REQUIRED"), Some("translated text")),
        Some(Failure::Required)
    );
    assert_eq!(
        Failure::from_stored_reason(Some("ARCHIVE_PASSWORD_OR_CORRUPTION"), None),
        Some(Failure::PasswordOrCorruption)
    );
    assert_eq!(
        Failure::from_stored_reason(
            Some("NEW_UNKNOWN_REASON"),
            Some("ARCHIVE_PASSWORD_REQUIRED: old prose")
        ),
        None
    );
}

#[test]
fn legacy_archive_password_rows_remain_readable_without_a_separate_code() {
    use crate::DownloadPasswordFailure as Failure;
    for text in [
        "archive_password_required",
        "ARCHIVE_PASSWORD_REQUIRED: old explanation",
    ] {
        assert_eq!(
            Failure::from_stored_reason(None, Some(text)),
            Some(Failure::Required)
        );
    }
    for text in [
        "archive_password_or_corruption",
        "ARCHIVE_PASSWORD_OR_CORRUPTION: old explanation",
    ] {
        assert_eq!(
            Failure::from_stored_reason(None, Some(text)),
            Some(Failure::PasswordOrCorruption)
        );
    }
    assert_eq!(
        Failure::from_stored_reason(None, Some("an unrelated provider failure")),
        None
    );
}

#[test]
fn legacy_download_failure_event_defaults_the_separate_reason_code() {
    let event: crate::DownloadFailedEventData =
        serde_json::from_str(r#"{"reason":"ARCHIVE_PASSWORD_REQUIRED: old text"}"#).unwrap();
    assert!(event.reason_code.is_none());
    let legacy_json = serde_json::to_value(&event).unwrap();
    assert!(legacy_json.get("reason_code").is_none());
    assert_eq!(
        serde_json::from_value::<crate::DownloadFailedEventData>(legacy_json).unwrap(),
        event
    );
    let event: crate::DownloadFailedEventData = serde_json::from_str(
        r#"{"reason_code":"ARCHIVE_PASSWORD_REQUIRED","reason":"translated text"}"#,
    )
    .unwrap();
    let json = serde_json::to_value(&event).unwrap();
    assert_eq!(json["reason_code"], "ARCHIVE_PASSWORD_REQUIRED");
    assert_eq!(json["reason"], "translated text");
    assert_eq!(
        serde_json::from_value::<crate::DownloadFailedEventData>(json).unwrap(),
        event
    );
}

fn layout_entry(
    anidb_id: Option<i64>,
    season_number: Option<i32>,
    display_title: Option<&str>,
    tvdb_season: i32,
    tvdb_start: i32,
    tvdb_end: i32,
) -> AnimeCommunitySeason {
    AnimeCommunitySeason {
        index: 1,
        anidb_id,
        ranges: vec![AnimeCommunitySeasonRange {
            community_episode_start: 1,
            community_episode_end: Some(tvdb_end - tvdb_start + 1),
            tvdb_season,
            tvdb_episode_start: tvdb_start,
            tvdb_episode_end: Some(tvdb_end),
        }],
        season_number,
        display_title: display_title.map(str::to_string),
        ..AnimeCommunitySeason::default()
    }
}

fn layout_bridge(seasons: Vec<AnimeCommunitySeason>) -> AnimeNumberingBridge {
    AnimeNumberingBridge {
        generated_on: "2026-01-01".into(),
        seasons,
        ..AnimeNumberingBridge::default()
    }
}

fn layout_episodes(
    rows: &[(&'static str, &'static str, &'static str)],
) -> Vec<CommunityLayoutEpisode<'static>> {
    rows.iter()
        .map(|(id, season, episode)| CommunityLayoutEpisode {
            id,
            season_number: Some(season),
            episode_number: Some(episode),
        })
        .collect()
}

fn planned(plan: &CommunityLayoutPlan, id: &str) -> Option<(i32, i32, Option<String>)> {
    plan.layouts[id].as_ref().map(|layout| {
        (
            layout.season_number,
            layout.episode_number,
            layout.season_name.clone(),
        )
    })
}

#[test]
fn library_numbering_reads_its_value_and_defaults_to_official() {
    assert_eq!(
        TitleOptions::default().effective_library_numbering(),
        LibraryNumbering::Official
    );
    assert_eq!(
        LibraryNumbering::from_str_or_default("community"),
        LibraryNumbering::Community
    );
    // A value a later release adds reads as Official rather than failing.
    assert_eq!(
        LibraryNumbering::from_str_or_default("dvd"),
        LibraryNumbering::Official
    );
}

#[test]
fn community_layout_splits_a_long_season_into_numbered_cours() {
    let bridge = layout_bridge(vec![
        layout_entry(Some(9001), None, None, 1, 1, 12),
        layout_entry(
            Some(9002),
            Some(2),
            Some(" Fixture Saga Part 2 "),
            1,
            13,
            24,
        ),
    ]);
    let episodes = layout_episodes(&[
        ("e1", "1", "1"),
        ("e13", "1", "13"),
        ("e24", "1", "24"),
        ("e25", "1", "25"),
        ("sp1", "0", "1"),
    ]);
    assert!(bridge.has_community_layout());

    let plan = plan_community_layout(Some(&bridge), &episodes, &[]);

    assert_eq!(
        plan.new_assignments,
        vec![LayoutSeasonAssignment {
            entry_key: "anidb:9002".into(),
            season_number: 2,
            anidb_id: Some(9002),
            ..LayoutSeasonAssignment::default()
        }]
    );
    // The un-numbered entry stays on official numbers.
    assert_eq!(planned(&plan, "e1"), None);
    assert_eq!(
        planned(&plan, "e13"),
        Some((2, 1, Some("Fixture Saga Part 2".into())))
    );
    assert_eq!(
        planned(&plan, "e24"),
        Some((2, 12, Some("Fixture Saga Part 2".into())))
    );
    // Episodes no range covers, and specials, stay null.
    assert_eq!(planned(&plan, "e25"), None);
    assert_eq!(planned(&plan, "sp1"), None);
}

#[test]
fn a_frozen_season_number_wins_over_what_smg_serves_now() {
    let frozen = vec![LayoutSeasonAssignment {
        entry_key: "anidb:9002".into(),
        season_number: 3,
        anidb_id: Some(9002),
        ..LayoutSeasonAssignment::default()
    }];
    let episodes = layout_episodes(&[("e13", "1", "13")]);

    let renumbered = layout_bridge(vec![layout_entry(Some(9002), Some(2), None, 1, 13, 24)]);
    let plan = plan_community_layout(Some(&renumbered), &episodes, &frozen);
    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), Some((3, 1, None)));
    // The difference is reported, never applied.
    assert_eq!(
        plan.drift,
        vec![LayoutSeasonDrift {
            entry_key: "anidb:9002".into(),
            frozen_season_number: 3,
            served_season_number: 2,
        }]
    );

    let withdrawn = layout_bridge(vec![layout_entry(Some(9002), None, None, 1, 13, 24)]);
    let plan = plan_community_layout(Some(&withdrawn), &episodes, &frozen);
    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), Some((3, 1, None)));
    // SMG serving no number is not a different number.
    assert!(plan.drift.is_empty());

    let agreeing = layout_bridge(vec![layout_entry(Some(9002), Some(3), None, 1, 13, 24)]);
    let plan = plan_community_layout(Some(&agreeing), &episodes, &frozen);
    assert!(plan.drift.is_empty());
}

fn laid_out_episode(id: &str, layout: Option<(i32, i32, Option<&str>)>) -> Episode {
    Episode {
        layout: layout.map(
            |(season_number, episode_number, season_name)| EpisodeLayout {
                season_number,
                episode_number,
                season_name: season_name.map(str::to_string),
            },
        ),
        season_number: Some("1".into()),
        episode_number: Some("13".into()),
        ..scale_episode(id, None, None)
    }
}

#[test]
fn layout_placement_needs_community_and_one_laid_out_season() {
    let first = laid_out_episode("e13", Some((2, 1, Some("Second Cour"))));
    let second = laid_out_episode("e14", Some((2, 2, Some("Second Cour"))));
    let other_season = laid_out_episode("e25", Some((3, 1, None)));
    let official = laid_out_episode("e26", None);

    assert_eq!(
        layout_placement(LibraryNumbering::Community, &[&first, &second]),
        Some(LayoutPlacement {
            season_number: 2,
            episode_numbers: vec![1, 2],
            season_name: Some("Second Cour"),
        })
    );
    // Official numbering never places by the layout, even with one stored.
    assert_eq!(
        layout_placement(LibraryNumbering::Official, &[&first]),
        None
    );
    // A file mixing seasons, or laid-out and official episodes, keeps the
    // official numbers so its name never mixes the two.
    assert_eq!(
        layout_placement(LibraryNumbering::Community, &[&first, &other_season]),
        None
    );
    assert_eq!(
        layout_placement(LibraryNumbering::Community, &[&first, &official]),
        None
    );
    assert_eq!(layout_placement(LibraryNumbering::Community, &[]), None);
}

#[test]
fn an_entry_whose_number_is_already_frozen_stays_official() {
    let frozen = vec![LayoutSeasonAssignment {
        entry_key: "anidb:9002".into(),
        season_number: 2,
        anidb_id: Some(9002),
        ..LayoutSeasonAssignment::default()
    }];
    let bridge = layout_bridge(vec![
        layout_entry(Some(9002), Some(2), None, 1, 13, 24),
        layout_entry(Some(9003), Some(2), None, 2, 1, 12),
    ]);
    let episodes = layout_episodes(&[("e13", "1", "13"), ("s2e1", "2", "1")]);

    let plan = plan_community_layout(Some(&bridge), &episodes, &frozen);

    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), Some((2, 1, None)));
    assert_eq!(planned(&plan, "s2e1"), None);
}

#[test]
fn entries_without_an_id_and_tvdb_order_bridges_lay_nothing_out() {
    let episodes = layout_episodes(&[("e13", "1", "13")]);

    let keyless = layout_bridge(vec![layout_entry(None, Some(2), None, 1, 13, 24)]);
    let plan = plan_community_layout(Some(&keyless), &episodes, &[]);
    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), None);

    let mut alternate = layout_bridge(vec![layout_entry(Some(9002), Some(2), None, 1, 13, 24)]);
    alternate.source = NumberingBridgeSource::TvdbAlternate;
    let plan = plan_community_layout(Some(&alternate), &episodes, &[]);
    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), None);

    let plan = plan_community_layout(None, &episodes, &[]);
    assert_eq!(planned(&plan, "e13"), None);
}

#[test]
fn a_frozen_entry_that_gains_an_anidb_id_keeps_its_season_under_the_new_key() {
    let frozen = vec![LayoutSeasonAssignment {
        entry_key: "anilist:7002".into(),
        season_number: 3,
        anilist_id: Some(7002),
        ..LayoutSeasonAssignment::default()
    }];
    let mut entry = layout_entry(Some(9002), Some(2), None, 1, 13, 24);
    entry.anilist_id = Some(7002);
    let bridge = layout_bridge(vec![entry]);
    let episodes = layout_episodes(&[("e13", "1", "13")]);

    let plan = plan_community_layout(Some(&bridge), &episodes, &frozen);

    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), Some((3, 1, None)));
    assert_eq!(
        plan.rekeyed,
        vec![LayoutSeasonRekey {
            previous_entry_key: "anilist:7002".into(),
            assignment: LayoutSeasonAssignment {
                entry_key: "anidb:9002".into(),
                season_number: 3,
                anidb_id: Some(9002),
                anilist_id: Some(7002),
                mal_id: None,
            },
        }]
    );
    assert_eq!(plan.episode_entry_keys["e13"], "anidb:9002");

    // Once re-keyed, the same bridge plans nothing more.
    let stored = vec![plan.rekeyed[0].assignment.clone()];
    let again = plan_community_layout(Some(&bridge), &episodes, &stored);
    assert!(again.rekeyed.is_empty() && again.new_assignments.is_empty());
    assert_eq!(planned(&again, "e13"), Some((3, 1, None)));
}

#[test]
fn a_frozen_entry_that_loses_its_anidb_id_keeps_its_season() {
    let frozen = vec![LayoutSeasonAssignment {
        entry_key: "anidb:9002".into(),
        season_number: 3,
        anidb_id: Some(9002),
        anilist_id: Some(7002),
        mal_id: None,
    }];
    let mut entry = layout_entry(None, Some(2), None, 1, 13, 24);
    entry.anilist_id = Some(7002);
    let bridge = layout_bridge(vec![entry]);
    let episodes = layout_episodes(&[("e13", "1", "13")]);

    let plan = plan_community_layout(Some(&bridge), &episodes, &frozen);

    assert!(plan.new_assignments.is_empty());
    assert_eq!(planned(&plan, "e13"), Some((3, 1, None)));
    // The row follows the entry's preferred key and remembers the AniDB id,
    // so the entry still matches if SMG serves that id again.
    assert_eq!(
        plan.rekeyed,
        vec![LayoutSeasonRekey {
            previous_entry_key: "anidb:9002".into(),
            assignment: LayoutSeasonAssignment {
                entry_key: "anilist:7002".into(),
                season_number: 3,
                anidb_id: Some(9002),
                anilist_id: Some(7002),
                mal_id: None,
            },
        }]
    );
}

#[test]
fn an_exact_key_match_is_never_taken_by_a_looser_id_match() {
    // Two frozen entries; the first bridge entry shares an AniList id with
    // the second row, but the second bridge entry owns that row by key.
    let frozen = vec![
        LayoutSeasonAssignment {
            entry_key: "anidb:9002".into(),
            season_number: 2,
            anidb_id: Some(9002),
            ..LayoutSeasonAssignment::default()
        },
        LayoutSeasonAssignment {
            entry_key: "anidb:9003".into(),
            season_number: 3,
            anidb_id: Some(9003),
            anilist_id: Some(7003),
            mal_id: None,
        },
    ];
    let mut first = layout_entry(Some(9002), Some(2), None, 1, 1, 12);
    first.anilist_id = Some(7003);
    let second = layout_entry(Some(9003), Some(3), None, 1, 13, 24);
    let bridge = layout_bridge(vec![first, second]);
    let episodes = layout_episodes(&[("e1", "1", "1"), ("e13", "1", "13")]);

    let plan = plan_community_layout(Some(&bridge), &episodes, &frozen);

    assert_eq!(planned(&plan, "e1"), Some((2, 1, None)));
    assert_eq!(planned(&plan, "e13"), Some((3, 1, None)));
}

/// The stored text of a scan's status and mode, byte for byte, and what text
/// this version does not know reads back as.
#[test]
fn stored_scan_statuses_and_modes_keep_their_text() {
    for (status, text) in [
        (LibraryScanStatus::Discovering, "discovering"),
        (LibraryScanStatus::Running, "running"),
        (LibraryScanStatus::Completed, "completed"),
        (LibraryScanStatus::Canceled, "canceled"),
        (LibraryScanStatus::Warning, "warning"),
        (LibraryScanStatus::Failed, "failed"),
    ] {
        let json = serde_json::to_string(&status).expect("serialize status");
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(
            serde_json::from_str::<LibraryScanStatus>(&json).expect("read status"),
            status
        );
    }
    for (mode, text) in [
        (LibraryScanMode::Full, "full"),
        (LibraryScanMode::Additive, "additive"),
    ] {
        let json = serde_json::to_string(&mode).expect("serialize mode");
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(
            serde_json::from_str::<LibraryScanMode>(&json).expect("read mode"),
            mode
        );
    }
    for text in ["", "Completed", "partial", "unknown"] {
        assert_eq!(
            LibraryScanStatus::from_stored(text),
            LibraryScanStatus::Unknown
        );
        assert_eq!(LibraryScanMode::from_stored(text), LibraryScanMode::Unknown);
    }
}

#[test]
fn stored_scan_events_read_and_write_the_same_json() {
    let ended = r#""found_titles":3,"title_match_completed":3,"title_match_total_known":true,"titles_completed":3,"titles_total":3,"files_completed":4,"files_total":null"#;
    for json in [
        r#"{"session_id":"scan-lantern","library_id":null,"mode":"full"}"#.to_string(),
        r#"{"session_id":"scan-lantern","library_id":null,"mode":"additive"}"#.to_string(),
    ] {
        let data: LibraryScanStartedEventData = serde_json::from_str(&json).expect("read event");
        assert_eq!(serde_json::to_string(&data).expect("write event"), json);
    }
    for status in [
        "discovering",
        "running",
        "completed",
        "canceled",
        "warning",
        "failed",
    ] {
        let head = format!(r#"{{"session_id":"scan-lantern","status":"{status}",{ended}"#);
        let json = format!(r#"{head},"warning_message":null}}"#);
        let data: LibraryScanProgressedEventData =
            serde_json::from_str(&json).expect("read progress");
        assert_eq!(serde_json::to_string(&data).expect("write progress"), json);
        let json = format!(r#"{head},"summary":null,"warning_message":null}}"#);
        let data: LibraryScanCompletedEventData =
            serde_json::from_str(&json).expect("read completion");
        assert_eq!(
            serde_json::to_string(&data).expect("write completion"),
            json
        );
        let json = format!(r#"{head},"summary":null}}"#);
        let data: LibraryScanCanceledEventData =
            serde_json::from_str(&json).expect("read cancellation");
        assert_eq!(
            serde_json::to_string(&data).expect("write cancellation"),
            json
        );
    }

    let started: LibraryScanStartedEventData =
        serde_json::from_str(r#"{"session_id":"scan-lantern","mode":"partial"}"#)
            .expect("an unknown mode does not fail the event");
    assert_eq!(started.mode, LibraryScanMode::Unknown);
    let completed: LibraryScanCompletedEventData = serde_json::from_str(&format!(
        r#"{{"session_id":"scan-lantern","status":"partial",{ended}}}"#
    ))
    .expect("an unknown status does not fail the event");
    assert_eq!(completed.status, LibraryScanStatus::Unknown);
    // A field that is absent is still an error, as it was as text.
    assert!(
        serde_json::from_str::<LibraryScanStartedEventData>(r#"{"session_id":"scan-lantern"}"#)
            .is_err()
    );
}

#[test]
fn a_disc_copy_end_keeps_its_stored_state() {
    for (state, code) in [
        (DiscCopyEndState::Failed, "failed"),
        (DiscCopyEndState::Refused, "refused"),
        (DiscCopyEndState::Cancelled, "cancelled"),
    ] {
        let end = DiscCopyEnd {
            job_id: "job".into(),
            state: state.clone(),
            reason_code: None,
        };
        let json = serde_json::to_string(&end).expect("serializes");
        assert_eq!(json, format!(r#"{{"job_id":"job","state":"{code}"}}"#));
        let read: DiscCopyEnd = serde_json::from_str(&json).expect("reads");
        assert_eq!(read.state, state);
        assert_eq!(state.code(), code);
    }
    let stored = r#"{"job_id":"job","state":"placed","reason_code":"X"}"#;
    let read: DiscCopyEnd = serde_json::from_str(stored).expect("an unnamed state reads");
    assert_eq!(read.state, DiscCopyEndState::Other("placed".into()));
    assert_eq!(serde_json::to_string(&read).expect("serializes"), stored);
}
