use super::*;

#[tokio::test]
async fn graphql_movie_availability_update_returns_persisted_setting() {
    let ctx = TestContext::new().await;
    let title = create_catalog_title(
        &ctx,
        "Availability Fixture",
        MediaFacet::Movie,
        vec![],
        vec![],
        true,
    )
    .await;
    let mutation = r#"mutation Update($input: UpdateTitleInput!) {
        updateTitle(input: $input) { id minAvailability }
    }"#;
    for value in [json!("released"), json!(null), json!("in_cinemas")] {
        let response = gql(
            &ctx,
            mutation,
            json!({"input": {
                "titleId": title.id, "options": {"minAvailability": value}
            }}),
        )
        .await;
        assert_no_errors(&response);
        assert_eq!(response["data"]["updateTitle"]["minAvailability"], value);
        let stored = TitleRepository::get_by_id(&ctx.titles, &title.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(stored.min_availability).unwrap(),
            value
        );
    }
}

#[tokio::test]
async fn graphql_trusted_proxies_requires_system_settings_permission() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let viewer = ctx
        .app
        .create_user(
            &admin,
            "proxy-viewer".into(),
            "fixture-password".into(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();
    let response = schema_exec(&ctx, r#"mutation { updateServiceSettings(input: {trustedProxyIps:["127.0.0.1"]}) { trustedProxyIps } }"#, Some(viewer)).await;
    assert_graphql_field_denied(&response, "updateServiceSettings");
    assert!(
        ctx.app
            .trusted_proxy_runtime()
            .snapshot()
            .addresses
            .is_empty()
    );
}

#[tokio::test]
async fn graphql_trusted_proxies_override_reset_and_reload() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app
        .initialize_trusted_proxy_policy("127.0.0.1")
        .await
        .unwrap();
    let runtime = ctx.app.trusted_proxy_runtime();
    let before = runtime.snapshot();
    let mutation = r#"mutation Update($input: UpdateServiceSettingsInput!) {
        updateServiceSettings(input: $input) { tlsCertPath trustedProxyIps trustedProxyOverride trustedProxySource }
    }"#;
    let saved = gql(&ctx, mutation, json!({"input":{"trustedProxyIps":["192.0.2.0/24", "::1"], "tlsCertPath":"/etc/scryer/current.crt"}})).await;
    assert_no_errors(&saved);
    assert_eq!(
        saved["data"]["updateServiceSettings"]["trustedProxySource"],
        "settings"
    );
    assert!(runtime.snapshot().matches("192.0.2.1".parse().unwrap()));
    assert!(!runtime.snapshot().matches("127.0.0.1".parse().unwrap()));
    assert!(before.matches("127.0.0.1".parse().unwrap()));

    let invalid = gql(
        &ctx,
        mutation,
        json!({"input":{"trustedProxyIps":["192.0.2.1/99"]}}),
    )
    .await;
    assert!(
        invalid["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty())
    );
    assert!(runtime.snapshot().matches("192.0.2.1".parse().unwrap()));
    // Older clients can still save TLS paths without replacing the proxy policy.
    let legacy = gql(
        &ctx,
        mutation,
        json!({"input":{"tlsCertPath":"/etc/scryer/new.crt", "tlsKeyPath":"/etc/scryer/new.key"}}),
    )
    .await;
    assert_no_errors(&legacy);
    assert!(runtime.snapshot().matches("192.0.2.1".parse().unwrap()));

    let empty = gql(&ctx, mutation, json!({"input":{"trustedProxyIps":[]}})).await;
    assert_no_errors(&empty);
    assert_eq!(
        empty["data"]["updateServiceSettings"]["tlsCertPath"],
        "/etc/scryer/new.crt"
    );
    assert_eq!(
        empty["data"]["updateServiceSettings"]["trustedProxyOverride"],
        json!([])
    );
    ctx.app
        .initialize_trusted_proxy_policy("127.0.0.1")
        .await
        .unwrap();
    assert!(!runtime.snapshot().matches("127.0.0.1".parse().unwrap()));

    let reset = gql(
        &ctx,
        mutation,
        json!({"input":{"resetTrustedProxyIps":true}}),
    )
    .await;
    assert_no_errors(&reset);
    assert_eq!(
        reset["data"]["updateServiceSettings"]["trustedProxyOverride"],
        json!(null)
    );
    assert!(runtime.snapshot().matches("127.0.0.1".parse().unwrap()));
    ctx.app
        .initialize_trusted_proxy_policy("::1")
        .await
        .unwrap();
    assert!(runtime.snapshot().matches("::1".parse().unwrap()));
}

#[tokio::test]
async fn graphql_media_settings_rejects_invalid_folder_template_tokens() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let body = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            scope
            folderTemplate
          }
        }
        "#,
        json!({
          "input": {
            "scope": "MOVIE",
            "folderTemplate": "{quality}"
          }
        }),
    )
    .await;

    let errors = body["errors"]
        .as_array()
        .expect("invalid folder template should return graphql errors");
    assert!(!errors.is_empty());
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("unsupported folder template token"));
}

#[tokio::test]
async fn graphql_media_settings_rejects_invalid_season_folder_templates() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let body = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            scope
            seasonFolderTemplate
          }
        }
        "#,
        json!({
          "input": {
            "scope": "SERIES",
            "seasonFolderTemplate": "Season"
          }
        }),
    )
    .await;

    let errors = body["errors"]
        .as_array()
        .expect("invalid season folder template should return graphql errors");
    assert!(!errors.is_empty());
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("must include {season}"));
}

#[tokio::test]
async fn graphql_media_settings_rejects_blank_episode_folder_templates() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    for input in [
        json!({
          "scope": "SERIES",
          "seasonFolderTemplate": "   "
        }),
        json!({
          "scope": "ANIME",
          "specialsFolderTemplate": "\n"
        }),
    ] {
        let body = gql(
            &ctx,
            r#"
            mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
              updateMediaSettings(input: $input) { scope }
            }
            "#,
            json!({ "input": input }),
        )
        .await;

        let errors = body["errors"]
            .as_array()
            .expect("blank episode folder template should return graphql errors");
        assert!(!errors.is_empty());
        assert!(
            errors[0]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("template is required")
        );
    }
}

#[tokio::test]
async fn graphql_media_settings_rejects_invalid_rename_template_tokens() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let body = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            scope
            renameTemplate
          }
        }
        "#,
        json!({
          "input": {
            "scope": "MOVIE",
            "renameTemplate": "{title|truncate:0}.{ext}"
          }
        }),
    )
    .await;

    let errors = body["errors"]
        .as_array()
        .expect("invalid rename template should return graphql errors");
    assert!(!errors.is_empty());
    let message = errors[0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("unsupported rename template token"));
}

#[tokio::test]
async fn graphql_typed_media_settings_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_default_library_roots(
        &ctx,
        "ANIME",
        &["/library/anime-main", "/library/anime-archive"],
    )
    .await;
    let update = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            scope
            libraryPath
            rootFolders { path isDefault }
            requiredAudioLanguages
            folderTemplate
            seasonFolderTemplate
            specialsFolderTemplate
            renameEnabled
            renameTemplate
            renameCollisionPolicy
            renameMissingMetadataPolicy
            fillerPolicy
            recapPolicy
            monitorSpecials
            interSeasonMovies
            monitorFillerMovies
            nfoWriteOnImport
            plexmatchWriteOnImport
            afterFileDelete
          }
        }
        "#,
        json!({
          "input": {
            "scope": "ANIME",
            "requiredAudioLanguages": ["eng", "jpn"],
            "folderTemplate": "{title|truncate:64|space:_} ({year})",
            "seasonFolderTemplate": "{title|space:.}.S{season:2}",
            "specialsFolderTemplate": "{title} Specials",
            "renameEnabled": false,
            "renameTemplate": "{title|truncate:64|space:_} [{quality}].{ext}",
            "renameCollisionPolicy": "REPLACE_IF_BETTER",
            "renameMissingMetadataPolicy": "SKIP",
            "fillerPolicy": "SKIP_FILLER",
            "recapPolicy": "SKIP_RECAP",
            "monitorSpecials": true,
            "interSeasonMovies": false,
            "monitorFillerMovies": true,
            "nfoWriteOnImport": true,
            "plexmatchWriteOnImport": true,
            "afterFileDelete": "KEEP_MONITORING"
          }
        }),
    )
    .await;
    assert_no_errors(&update);

    let updated = &update["data"]["updateMediaSettings"];
    assert_eq!(updated["scope"], "ANIME");
    assert_eq!(updated["libraryPath"], "/library/anime-main");
    assert_eq!(updated["rootFolders"][0]["path"], "/library/anime-main");
    assert_eq!(updated["rootFolders"][0]["isDefault"], true);
    assert_eq!(updated["requiredAudioLanguages"][0], "eng");
    assert_eq!(updated["requiredAudioLanguages"][1], "jpn");
    assert_eq!(
        updated["folderTemplate"],
        "{title|truncate:64|space:_} ({year})"
    );
    assert_eq!(
        updated["seasonFolderTemplate"],
        "{title|space:.}.S{season:2}"
    );
    assert_eq!(updated["specialsFolderTemplate"], "{title} Specials");
    assert_eq!(updated["renameEnabled"], false);
    assert_eq!(
        updated["renameTemplate"],
        "{title|truncate:64|space:_} [{quality}].{ext}"
    );
    assert_eq!(updated["renameCollisionPolicy"], "REPLACE_IF_BETTER");
    assert_eq!(updated["renameMissingMetadataPolicy"], "SKIP");
    assert_eq!(updated["fillerPolicy"], "SKIP_FILLER");
    assert_eq!(updated["recapPolicy"], "SKIP_RECAP");
    assert_eq!(updated["monitorSpecials"], true);
    assert_eq!(updated["interSeasonMovies"], false);
    assert_eq!(updated["monitorFillerMovies"], true);
    assert_eq!(updated["nfoWriteOnImport"], true);
    assert_eq!(updated["plexmatchWriteOnImport"], true);
    assert_eq!(updated["afterFileDelete"], "KEEP_MONITORING");

    let read = gql(
        &ctx,
        r#"
        query MediaSettings($scope: ContentScopeValue!) {
          mediaSettings(scope: $scope) {
            scope
            libraryPath
            rootFolders { path isDefault }
            requiredAudioLanguages
            folderTemplate
            seasonFolderTemplate
            specialsFolderTemplate
            renameEnabled
            renameTemplate
            renameCollisionPolicy
            renameMissingMetadataPolicy
            fillerPolicy
            recapPolicy
            monitorSpecials
            interSeasonMovies
            monitorFillerMovies
            nfoWriteOnImport
            plexmatchWriteOnImport
            afterFileDelete
          }
        }
        "#,
        json!({ "scope": "ANIME" }),
    )
    .await;
    assert_no_errors(&read);

    let settings = &read["data"]["mediaSettings"];
    assert_eq!(settings["scope"], "ANIME");
    assert_eq!(settings["libraryPath"], "/library/anime-main");
    assert_eq!(settings["rootFolders"][1]["path"], "/library/anime-archive");
    assert_eq!(settings["requiredAudioLanguages"][0], "eng");
    assert_eq!(settings["requiredAudioLanguages"][1], "jpn");
    assert_eq!(
        settings["folderTemplate"],
        "{title|truncate:64|space:_} ({year})"
    );
    assert_eq!(
        settings["seasonFolderTemplate"],
        "{title|space:.}.S{season:2}"
    );
    assert_eq!(settings["specialsFolderTemplate"], "{title} Specials");
    assert_eq!(settings["renameEnabled"], false);
    assert_eq!(
        settings["renameTemplate"],
        "{title|truncate:64|space:_} [{quality}].{ext}"
    );
    assert_eq!(settings["renameCollisionPolicy"], "REPLACE_IF_BETTER");
    assert_eq!(settings["renameMissingMetadataPolicy"], "SKIP");
    assert_eq!(settings["fillerPolicy"], "SKIP_FILLER");
    assert_eq!(settings["recapPolicy"], "SKIP_RECAP");
    assert_eq!(settings["monitorSpecials"], true);
    assert_eq!(settings["interSeasonMovies"], false);
    assert_eq!(settings["monitorFillerMovies"], true);
    assert_eq!(settings["nfoWriteOnImport"], true);
    assert_eq!(settings["plexmatchWriteOnImport"], true);
}

#[tokio::test]
async fn graphql_episode_folder_templates_remain_facet_scoped() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    for (scope, season_template, specials_template) in [
        ("SERIES", "Series S{season:2}", "Series Specials"),
        ("ANIME", "Anime S{season:3}", "Anime Specials"),
    ] {
        let update = gql(
            &ctx,
            r#"
            mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
              updateMediaSettings(input: $input) {
                scope
                seasonFolderTemplate
                specialsFolderTemplate
              }
            }
            "#,
            json!({
              "input": {
                "scope": scope,
                "seasonFolderTemplate": season_template,
                "specialsFolderTemplate": specials_template
              }
            }),
        )
        .await;
        assert_no_errors(&update);
    }

    for (scope, season_template, specials_template) in [
        ("SERIES", "Series S{season:2}", "Series Specials"),
        ("ANIME", "Anime S{season:3}", "Anime Specials"),
    ] {
        let read = gql(
            &ctx,
            r#"
            query MediaSettings($scope: ContentScopeValue!) {
              mediaSettings(scope: $scope) {
                seasonFolderTemplate
                specialsFolderTemplate
              }
            }
            "#,
            json!({ "scope": scope }),
        )
        .await;
        assert_no_errors(&read);
        assert_eq!(
            read["data"]["mediaSettings"]["seasonFolderTemplate"],
            season_template
        );
        assert_eq!(
            read["data"]["mediaSettings"]["specialsFolderTemplate"],
            specials_template
        );
    }
}

#[tokio::test]
async fn graphql_movie_settings_expose_null_and_reject_season_folder_templates() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let read = gql(
        &ctx,
        r#"
        query MediaSettings($scope: ContentScopeValue!) {
          mediaSettings(scope: $scope) {
            seasonFolderTemplate
            specialsFolderTemplate
          }
        }
        "#,
        json!({ "scope": "MOVIE" }),
    )
    .await;
    assert_no_errors(&read);
    assert!(read["data"]["mediaSettings"]["seasonFolderTemplate"].is_null());
    assert!(read["data"]["mediaSettings"]["specialsFolderTemplate"].is_null());

    let update = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) { scope }
        }
        "#,
        json!({
          "input": {
            "scope": "MOVIE",
            "seasonFolderTemplate": "Season {season}"
          }
        }),
    )
    .await;
    let errors = update["errors"]
        .as_array()
        .expect("movie season folder updates should return graphql errors");
    assert!(!errors.is_empty());
    assert!(
        errors[0]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("only supported for series and anime")
    );
}

#[tokio::test]
async fn graphql_typed_library_paths_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_default_library_root_paths(
        &ctx,
        "/mnt/storage/movies",
        "/mnt/storage/series",
        "/mnt/storage/anime",
    )
    .await;

    let read = gql(
        &ctx,
        r#"
        query LibraryPaths {
          libraryPaths {
            moviePath
            seriesPath
            animePath
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["libraryPaths"]["moviePath"],
        "/mnt/storage/movies"
    );
    assert_eq!(
        read["data"]["libraryPaths"]["seriesPath"],
        "/mnt/storage/series"
    );
    assert_eq!(
        read["data"]["libraryPaths"]["animePath"],
        "/mnt/storage/anime"
    );
}

#[tokio::test]
async fn graphql_typed_service_settings_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let update = gql(
        &ctx,
        r#"
        mutation UpdateServiceSettings($input: UpdateServiceSettingsInput!) {
          updateServiceSettings(input: $input) {
            tlsCertPath
            tlsKeyPath
          }
        }
        "#,
        json!({
          "input": {
            "tlsCertPath": "/etc/scryer/tls.crt",
            "tlsKeyPath": "/etc/scryer/tls.key"
          }
        }),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateServiceSettings"]["tlsCertPath"],
        "/etc/scryer/tls.crt"
    );

    let read = gql(
        &ctx,
        r#"
        query ServiceSettings {
          serviceSettings {
            tlsCertPath
            tlsKeyPath
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["serviceSettings"]["tlsCertPath"],
        "/etc/scryer/tls.crt"
    );
    assert_eq!(
        read["data"]["serviceSettings"]["tlsKeyPath"],
        "/etc/scryer/tls.key"
    );
}

#[tokio::test]
async fn graphql_typed_subtitle_settings_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "subtitles.opensubtitles_api_key",
            None,
            json!("smg-managed-key").to_string(),
            "test",
            None,
        )
        .await
        .expect("subtitle api key should seed");
    let update = gql(
        &ctx,
        r#"
        mutation UpdateSubtitleSettings($input: UpdateSubtitleSettingsInput!) {
          updateSubtitleSettings(input: $input) {
            enabled
            languages { code hearingImpaired forced }
            autoDownloadOnImport
            minimumScoreSeries
            minimumScoreMovie
            searchIntervalHours
            includeAiTranslated
            includeMachineTranslated
            syncEnabled
            syncThresholdSeries
            syncThresholdMovie
            syncMaxOffsetSeconds
          }
        }
        "#,
        json!({
          "input": {
            "enabled": true,
            "languages": [
              { "code": "eng", "hearingImpaired": true, "forced": false },
              { "code": "spa", "hearingImpaired": false, "forced": true }
            ],
            "autoDownloadOnImport": true,
            "minimumScoreSeries": 95,
            "minimumScoreMovie": 85,
            "searchIntervalHours": 12,
            "includeAiTranslated": true,
            "includeMachineTranslated": false,
            "syncEnabled": true,
            "syncThresholdSeries": 91,
            "syncThresholdMovie": 74,
            "syncMaxOffsetSeconds": 48
          }
        }),
    )
    .await;
    assert_no_errors(&update);

    let read = gql(
        &ctx,
        r#"
        query SubtitleSettings {
          subtitleSettings {
            enabled
            languages { code hearingImpaired forced }
            autoDownloadOnImport
            minimumScoreSeries
            minimumScoreMovie
            searchIntervalHours
            includeAiTranslated
            includeMachineTranslated
            syncEnabled
            syncThresholdSeries
            syncThresholdMovie
            syncMaxOffsetSeconds
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);

    let settings = &read["data"]["subtitleSettings"];
    assert_eq!(settings["enabled"], true);
    assert_eq!(settings["autoDownloadOnImport"], true);
    assert_eq!(settings["minimumScoreSeries"], 95);
    assert_eq!(settings["minimumScoreMovie"], 85);
    assert_eq!(settings["searchIntervalHours"], 12);
    assert_eq!(settings["includeAiTranslated"], true);
    assert_eq!(settings["includeMachineTranslated"], false);
    assert_eq!(settings["syncEnabled"], true);
    assert_eq!(settings["syncThresholdSeries"], 91);
    assert_eq!(settings["syncThresholdMovie"], 74);
    assert_eq!(settings["syncMaxOffsetSeconds"], 48);
    assert_eq!(settings["languages"][0]["code"], "eng");
    assert_eq!(settings["languages"][0]["hearingImpaired"], true);
    assert_eq!(settings["languages"][1]["code"], "spa");
    assert_eq!(settings["languages"][1]["forced"], true);
}

#[tokio::test]
async fn graphql_typed_subtitle_settings_invalid_scores_fall_back_to_defaults() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    for (key, value) in [
        ("subtitles.minimum_score_series", json!(101)),
        ("subtitles.minimum_score_movie", json!(-1)),
    ] {
        ctx.settings_store
            .upsert_setting_value("system", key, None, value.to_string(), "test", None)
            .await
            .expect("subtitle score should seed");
    }

    let read = gql(
        &ctx,
        r#"
        query SubtitleSettings {
          subtitleSettings {
            minimumScoreSeries
            minimumScoreMovie
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(read["data"]["subtitleSettings"]["minimumScoreSeries"], 90);
    assert_eq!(read["data"]["subtitleSettings"]["minimumScoreMovie"], 70);
}

#[tokio::test]
async fn graphql_typed_acquisition_settings_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let update = gql(
        &ctx,
        r#"
        mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
          updateAcquisitionSettings(input: $input) {
            enabled
            pollIntervalSeconds
            walkIntervalSeconds
            longTailBackfillMaxScopesPerCycle
            longTailReconvergeDays
          }
        }
        "#,
        json!({
          "input": {
            "enabled": true,
            "pollIntervalSeconds": 45,
            "walkIntervalSeconds": 240,
            "longTailBackfillMaxScopesPerCycle": 750,
            "longTailReconvergeDays": 30
          }
        }),
    )
    .await;
    assert_no_errors(&update);

    let read = gql(
        &ctx,
        r#"
        query AcquisitionSettings {
          acquisitionSettings {
            enabled
            pollIntervalSeconds
            walkIntervalSeconds
            longTailBackfillMaxScopesPerCycle
            longTailReconvergeDays
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);

    let settings = &read["data"]["acquisitionSettings"];
    assert_eq!(settings["enabled"], true);
    assert_eq!(settings["pollIntervalSeconds"], 45);
    assert_eq!(settings["walkIntervalSeconds"], 240);
    assert_eq!(settings["longTailBackfillMaxScopesPerCycle"], 750);
    assert_eq!(settings["longTailReconvergeDays"], 30);
}

/// The walk interval defaults to five minutes, and a client that predates it
/// (so never sends it) keeps whatever is stored instead of resetting it.
#[tokio::test]
async fn graphql_acquisition_walk_interval_defaults_and_survives_older_clients() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let read_query = r#"
        query AcquisitionSettings {
          acquisitionSettings {
            pollIntervalSeconds
            walkIntervalSeconds
          }
        }
        "#;
    let defaults = gql(&ctx, read_query, json!({})).await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["acquisitionSettings"]["pollIntervalSeconds"],
        60
    );
    assert_eq!(
        defaults["data"]["acquisitionSettings"]["walkIntervalSeconds"],
        300
    );

    let mutation = r#"
        mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
          updateAcquisitionSettings(input: $input) {
            walkIntervalSeconds
          }
        }
        "#;
    let set = gql(
        &ctx,
        mutation,
        json!({
          "input": {
            "enabled": true,
            "pollIntervalSeconds": 30,
            "walkIntervalSeconds": 90,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0
          }
        }),
    )
    .await;
    assert_no_errors(&set);
    assert_eq!(
        set["data"]["updateAcquisitionSettings"]["walkIntervalSeconds"],
        90
    );

    let older_client = gql(
        &ctx,
        mutation,
        json!({
          "input": {
            "enabled": true,
            "pollIntervalSeconds": 30,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0
          }
        }),
    )
    .await;
    assert_no_errors(&older_client);
    assert_eq!(
        older_client["data"]["updateAcquisitionSettings"]["walkIntervalSeconds"],
        90
    );

    let rejected = gql(
        &ctx,
        mutation,
        json!({
          "input": {
            "enabled": true,
            "pollIntervalSeconds": 30,
            "walkIntervalSeconds": 0,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0
          }
        }),
    )
    .await;
    assert!(
        rejected["errors"].is_array(),
        "a walk interval below one second is rejected: {rejected}"
    );
}

/// The walk intensity defaults to normal, round-trips each value, and a
/// client that predates it (so never sends it) keeps whatever is stored.
#[tokio::test]
async fn graphql_acquisition_walk_intensity_defaults_and_survives_older_clients() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let defaults = gql(
        &ctx,
        "query { acquisitionSettings { walkIntensity } }",
        json!({}),
    )
    .await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["acquisitionSettings"]["walkIntensity"],
        "NORMAL"
    );

    let mutation = r#"
        mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
          updateAcquisitionSettings(input: $input) {
            walkIntensity
          }
        }
        "#;
    let input = |intensity: Option<&str>| {
        let mut input = json!({
            "enabled": true,
            "pollIntervalSeconds": 60,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0
        });
        if let Some(intensity) = intensity {
            input["walkIntensity"] = json!(intensity);
        }
        json!({ "input": input })
    };
    for intensity in ["QUIET", "EAGER", "NORMAL", "QUIET"] {
        let set = gql(&ctx, mutation, input(Some(intensity))).await;
        assert_no_errors(&set);
        assert_eq!(
            set["data"]["updateAcquisitionSettings"]["walkIntensity"],
            intensity
        );
    }

    let older_client = gql(&ctx, mutation, input(None)).await;
    assert_no_errors(&older_client);
    assert_eq!(
        older_client["data"]["updateAcquisitionSettings"]["walkIntensity"],
        "QUIET"
    );

    let rejected = gql(&ctx, mutation, input(Some("LOUD"))).await;
    assert!(
        rejected["errors"].is_array(),
        "an unknown intensity is rejected: {rejected}"
    );
}

/// Stalled torrent recovery is off with a day's timeout until it is set, a
/// client that predates it keeps whatever is stored, and a timeout outside
/// the accepted range is refused with a reason.
#[tokio::test]
async fn graphql_stalled_torrent_recovery_defaults_bounds_and_older_clients() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let defaults = gql(
        &ctx,
        "query { acquisitionSettings { stalledTorrentRecoveryEnabled stalledTorrentTimeoutHours } }",
        json!({}),
    )
    .await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["acquisitionSettings"],
        json!({ "stalledTorrentRecoveryEnabled": false, "stalledTorrentTimeoutHours": 24 })
    );

    let mutation = r#"
        mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
          updateAcquisitionSettings(input: $input) {
            stalledTorrentRecoveryEnabled
            stalledTorrentTimeoutHours
          }
        }
        "#;
    let input = |recovery: Option<i32>| {
        let mut input = json!({
            "enabled": true,
            "pollIntervalSeconds": 60,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0
        });
        if let Some(hours) = recovery {
            input["stalledTorrentRecoveryEnabled"] = json!(true);
            input["stalledTorrentTimeoutHours"] = json!(hours);
        }
        json!({ "input": input })
    };
    for hours in [1, 720, 48] {
        let set = gql(&ctx, mutation, input(Some(hours))).await;
        assert_no_errors(&set);
        assert_eq!(
            set["data"]["updateAcquisitionSettings"],
            json!({ "stalledTorrentRecoveryEnabled": true, "stalledTorrentTimeoutHours": hours })
        );
    }
    for hours in [0, 721] {
        let refused = gql(&ctx, mutation, input(Some(hours))).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["reason"],
            "SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE",
            "{refused}"
        );
    }

    let older_client = gql(&ctx, mutation, input(None)).await;
    assert_no_errors(&older_client);
    assert_eq!(
        older_client["data"]["updateAcquisitionSettings"],
        json!({ "stalledTorrentRecoveryEnabled": true, "stalledTorrentTimeoutHours": 48 })
    );
}

/// The movie availability settings live on the Movie facet. The acquisition
/// fields they moved from stay in the schema for 0.21.18 clients: reads
/// report the Movie facet values and writes are ignored.
#[tokio::test]
async fn graphql_movie_availability_settings_live_on_the_movie_facet() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_read = r#"query {
        mediaSettings(scope: MOVIE) {
            defaultMovieAvailability movieReleaseMarket movieAvailabilityDelayDays
        }
    }"#;
    let defaults = gql(&ctx, media_read, json!({})).await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["mediaSettings"],
        json!({
            "defaultMovieAvailability": "released",
            "movieReleaseMarket": "US",
            "movieAvailabilityDelayDays": 0
        })
    );

    let media_update = r#"mutation($input: UpdateMediaSettingsInput!) {
        updateMediaSettings(input: $input) {
            defaultMovieAvailability movieReleaseMarket movieAvailabilityDelayDays
        }
    }"#;
    let saved = gql(
        &ctx,
        media_update,
        json!({"input": {
            "scope": "MOVIE",
            "defaultMovieAvailability": "in_cinemas",
            "movieReleaseMarket": " gb ",
            "movieAvailabilityDelayDays": -2
        }}),
    )
    .await;
    assert_no_errors(&saved);
    let expected = json!({
        "defaultMovieAvailability": "in_cinemas",
        "movieReleaseMarket": "GB",
        "movieAvailabilityDelayDays": -2
    });
    assert_eq!(saved["data"]["updateMediaSettings"], expected);
    let read = gql(&ctx, media_read, json!({})).await;
    assert_eq!(read["data"]["mediaSettings"], expected);

    for (scope, field, value) in [
        ("MOVIE", "movieReleaseMarket", json!("ZZ")),
        ("MOVIE", "defaultMovieAvailability", json!("someday")),
        ("SERIES", "movieReleaseMarket", json!("GB")),
    ] {
        let rejected = gql(
            &ctx,
            media_update,
            json!({"input": {"scope": scope, field: value}}),
        )
        .await;
        assert_eq!(
            rejected["errors"][0]["extensions"]["code"], "VALIDATION_ERROR",
            "{scope} {field}: {rejected}"
        );
    }
    let series = gql(
        &ctx,
        r#"query { mediaSettings(scope: SERIES) { movieReleaseMarket } }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&series);
    assert_eq!(
        series["data"]["mediaSettings"]["movieReleaseMarket"],
        serde_json::Value::Null
    );

    let legacy_update = gql(
        &ctx,
        r#"mutation($input: UpdateAcquisitionSettingsInput!) {
            updateAcquisitionSettings(input: $input) {
                defaultMovieAvailability movieReleaseMarket movieAvailabilityDelayDays
            }
        }"#,
        json!({"input": {
            "enabled": true,
            "pollIntervalSeconds": 60,
            "longTailBackfillMaxScopesPerCycle": 500,
            "longTailReconvergeDays": 0,
            "defaultMovieAvailability": "announced",
            "movieReleaseMarket": "DE",
            "movieAvailabilityDelayDays": 9
        }}),
    )
    .await;
    assert_no_errors(&legacy_update);
    assert_eq!(legacy_update["data"]["updateAcquisitionSettings"], expected);
    let legacy_read = gql(
        &ctx,
        r#"query {
            acquisitionSettings {
                defaultMovieAvailability movieReleaseMarket movieAvailabilityDelayDays
            }
        }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&legacy_read);
    assert_eq!(legacy_read["data"]["acquisitionSettings"], expected);
    let read = gql(&ctx, media_read, json!({})).await;
    assert_eq!(read["data"]["mediaSettings"], expected);
}

/// A Movie library overrides each movie availability setting on its own;
/// null inherits the Movie facet, and non-Movie libraries refuse them.
#[tokio::test]
async fn graphql_movie_library_overrides_movie_availability_settings() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    seed_library_settings_definitions(&ctx).await;
    let movie_library =
        scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let series_library =
        scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Series);
    let facet = gql(
        &ctx,
        r#"mutation {
            updateMediaSettings(input: { scope: MOVIE, movieReleaseMarket: "FR", movieAvailabilityDelayDays: 4 }) {
                movieReleaseMarket
            }
        }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&facet);

    let update = r#"mutation($input: UpdateLibraryInput!) {
        updateLibrary(input: $input) { id }
    }"#;
    let read = r#"query($libraryId: ID!) {
        librarySettings(libraryId: $libraryId) {
            defaultMovieAvailabilityOverride defaultMovieAvailability
            movieReleaseMarketOverride movieReleaseMarket
            movieAvailabilityDelayDaysOverride movieAvailabilityDelayDays
        }
    }"#;
    let saved = gql(
        &ctx,
        update,
        json!({"input": {
            "libraryId": movie_library,
            "settings": { "movieReleaseMarket": "gb", "defaultMovieAvailability": "announced" }
        }}),
    )
    .await;
    assert_no_errors(&saved);
    let overridden = gql(&ctx, read, json!({ "libraryId": movie_library })).await;
    assert_no_errors(&overridden);
    assert_eq!(
        overridden["data"]["librarySettings"],
        json!({
            "defaultMovieAvailabilityOverride": "announced",
            "defaultMovieAvailability": "announced",
            "movieReleaseMarketOverride": "GB",
            "movieReleaseMarket": "GB",
            "movieAvailabilityDelayDaysOverride": null,
            "movieAvailabilityDelayDays": 4
        })
    );

    let cleared = gql(
        &ctx,
        update,
        json!({"input": { "libraryId": movie_library, "settings": {} }}),
    )
    .await;
    assert_no_errors(&cleared);
    let inherited = gql(&ctx, read, json!({ "libraryId": movie_library })).await;
    assert_eq!(
        inherited["data"]["librarySettings"],
        json!({
            "defaultMovieAvailabilityOverride": null,
            "defaultMovieAvailability": "released",
            "movieReleaseMarketOverride": null,
            "movieReleaseMarket": "FR",
            "movieAvailabilityDelayDaysOverride": null,
            "movieAvailabilityDelayDays": 4
        })
    );

    for (library_id, settings) in [
        (
            movie_library.as_str(),
            json!({ "movieReleaseMarket": "USA" }),
        ),
        (
            series_library.as_str(),
            json!({ "movieAvailabilityDelayDays": 1 }),
        ),
    ] {
        let rejected = gql(
            &ctx,
            update,
            json!({"input": { "libraryId": library_id, "settings": settings }}),
        )
        .await;
        assert_eq!(
            rejected["errors"][0]["extensions"]["code"], "VALIDATION_ERROR",
            "{library_id}: {rejected}"
        );
    }
    let series = gql(&ctx, read, json!({ "libraryId": series_library })).await;
    assert_no_errors(&series);
    assert_eq!(
        series["data"]["librarySettings"]["movieReleaseMarket"],
        serde_json::Value::Null
    );
}

/// Clients built before the dead upgrade knobs were retired still send them.
/// The fields stay in the schema as deprecated no-ops: accepted, never stored,
/// and always reported as 0. `sameTierMinDelta` joined them when the same-tier
/// delta moved into the quality profile, so it must not reach any profile
/// either.
#[tokio::test]
async fn graphql_retired_acquisition_fields_are_accepted_and_ignored() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let update = gql(
        &ctx,
        r#"
        mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
          updateAcquisitionSettings(input: $input) {
            upgradeCooldownHours
            sameTierMinDelta
            crossTierMinDelta
            forcedUpgradeDeltaBypass
          }
        }
        "#,
        json!({
          "input": {
            "enabled": true,
            "upgradeCooldownHours": 18,
            "sameTierMinDelta": 140,
            "crossTierMinDelta": 35,
            "forcedUpgradeDeltaBypass": 420,
            "pollIntervalSeconds": 45,
            "longTailBackfillMaxScopesPerCycle": 750,
            "longTailReconvergeDays": 30
          }
        }),
    )
    .await;
    assert_no_errors(&update);

    let settings = &update["data"]["updateAcquisitionSettings"];
    assert_eq!(settings["sameTierMinDelta"], 0);
    assert_eq!(settings["upgradeCooldownHours"], 0);
    assert_eq!(settings["crossTierMinDelta"], 0);
    assert_eq!(settings["forcedUpgradeDeltaBypass"], 0);

    let profiles = gql(
        &ctx,
        "{ qualityProfileSettings { profiles { id criteria { minUpgradeScoreDelta } } } }",
        json!({}),
    )
    .await;
    assert_no_errors(&profiles);
    let profiles = profiles["data"]["qualityProfileSettings"]["profiles"]
        .as_array()
        .expect("profiles list");
    assert!(!profiles.is_empty());
    for profile in profiles {
        assert_eq!(
            profile["criteria"]["minUpgradeScoreDelta"], 120,
            "the retired acquisition field never reaches a profile: {profile}"
        );
    }
}

#[tokio::test]
async fn graphql_typed_general_settings_defaults() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
            srrdbFilenameRecoveryEnabled
            keepHistoryForever
            historyRetentionDays
            imageCacheMaxSizeMb
            effectiveImageCacheMaxSizeBytes
            effectiveImageCacheMaxSizeMb
            imageCacheMaxSizeEnvOverrideActive
            pluginHttpCaBundlePem
            pluginHttpTrustedCertificates {
              fingerprintSha256
              pem
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["generalSettings"]["experimentalFeaturesEnabled"],
        false
    );
    assert_eq!(
        read["data"]["generalSettings"]["personalizedDiscoveryEnabled"],
        true
    );
    assert_eq!(
        read["data"]["generalSettings"]["srrdbFilenameRecoveryEnabled"],
        false
    );
    assert_eq!(read["data"]["generalSettings"]["keepHistoryForever"], false);
    assert_eq!(read["data"]["generalSettings"]["historyRetentionDays"], 180);
    assert_eq!(read["data"]["generalSettings"]["imageCacheMaxSizeMb"], 256);
    if read["data"]["generalSettings"]["imageCacheMaxSizeEnvOverrideActive"] == false {
        assert_eq!(
            read["data"]["generalSettings"]["effectiveImageCacheMaxSizeBytes"],
            256 * 1024 * 1024
        );
        assert_eq!(
            read["data"]["generalSettings"]["effectiveImageCacheMaxSizeMb"],
            256.0
        );
    }
    assert_eq!(read["data"]["generalSettings"]["pluginHttpCaBundlePem"], "");
    assert_eq!(
        read["data"]["generalSettings"]["pluginHttpTrustedCertificates"],
        json!([])
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_reports_metadata_language() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let query = r#"
        query GeneralSettings {
          generalSettings {
            metadataLanguage
          }
        }
    "#;

    let defaults = gql(&ctx, query, json!({})).await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["generalSettings"]["metadataLanguage"],
        "eng"
    );

    let rehydrate = gql(
        &ctx,
        r#"
        mutation RehydrateAllMetadata($input: RehydrateAllMetadataInput!) {
          rehydrateAllMetadata(input: $input) {
            language
          }
        }
        "#,
        json!({ "input": { "language": "rus" } }),
    )
    .await;
    assert_no_errors(&rehydrate);

    let changed = gql(&ctx, query, json!({})).await;
    assert_no_errors(&changed);
    assert_eq!(
        changed["data"]["generalSettings"]["metadataLanguage"],
        "rus"
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_srrdb_filename_recovery_round_trips() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let defaults = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            srrdbFilenameRecoveryEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["generalSettings"]["srrdbFilenameRecoveryEnabled"],
        false
    );

    let update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            srrdbFilenameRecoveryEnabled
            historyRetentionDays
          }
        }
        "#,
        json!({
          "input": {
            "srrdbFilenameRecoveryEnabled": true
          }
        }),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateGeneralSettings"]["srrdbFilenameRecoveryEnabled"],
        true
    );
    // Untouched fields keep their stored values through a partial update.
    assert_eq!(
        update["data"]["updateGeneralSettings"]["historyRetentionDays"],
        180
    );

    let read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            srrdbFilenameRecoveryEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["generalSettings"]["srrdbFilenameRecoveryEnabled"],
        true
    );

    let restore = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            srrdbFilenameRecoveryEnabled
          }
        }
        "#,
        json!({
          "input": {
            "srrdbFilenameRecoveryEnabled": false
          }
        }),
    )
    .await;
    assert_no_errors(&restore);
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["srrdbFilenameRecoveryEnabled"],
        false
    );

    let final_read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            srrdbFilenameRecoveryEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&final_read);
    assert_eq!(
        final_read["data"]["generalSettings"]["srrdbFilenameRecoveryEnabled"],
        false
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_thediscdb_lookup_round_trips() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let defaults = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            thediscdbLookupEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["generalSettings"]["thediscdbLookupEnabled"],
        false
    );

    let update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            thediscdbLookupEnabled
            historyRetentionDays
          }
        }
        "#,
        json!({
          "input": {
            "thediscdbLookupEnabled": true
          }
        }),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateGeneralSettings"]["thediscdbLookupEnabled"],
        true
    );
    // Untouched fields keep their stored values through a partial update.
    assert_eq!(
        update["data"]["updateGeneralSettings"]["historyRetentionDays"],
        180
    );

    let read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            thediscdbLookupEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["generalSettings"]["thediscdbLookupEnabled"],
        true
    );

    let restore = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            thediscdbLookupEnabled
          }
        }
        "#,
        json!({
          "input": {
            "thediscdbLookupEnabled": false
          }
        }),
    )
    .await;
    assert_no_errors(&restore);
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["thediscdbLookupEnabled"],
        false
    );

    let final_read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            thediscdbLookupEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&final_read);
    assert_eq!(
        final_read["data"]["generalSettings"]["thediscdbLookupEnabled"],
        false
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_instance_feature_switches_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
            keepHistoryForever
            historyRetentionDays
          }
        }
        "#,
        json!({
          "input": {
            "experimentalFeaturesEnabled": true,
            "personalizedDiscoveryEnabled": false
          }
        }),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateGeneralSettings"]["experimentalFeaturesEnabled"],
        true
    );
    assert_eq!(
        update["data"]["updateGeneralSettings"]["personalizedDiscoveryEnabled"],
        false
    );
    // Untouched fields keep their stored values through a partial update.
    assert_eq!(
        update["data"]["updateGeneralSettings"]["historyRetentionDays"],
        180
    );

    let read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(
        read["data"]["generalSettings"]["experimentalFeaturesEnabled"],
        true
    );
    assert_eq!(
        read["data"]["generalSettings"]["personalizedDiscoveryEnabled"],
        false
    );

    let restore = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
          }
        }
        "#,
        json!({
          "input": {
            "experimentalFeaturesEnabled": false,
            "personalizedDiscoveryEnabled": true
          }
        }),
    )
    .await;
    assert_no_errors(&restore);
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["experimentalFeaturesEnabled"],
        false
    );
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["personalizedDiscoveryEnabled"],
        true
    );
}

#[tokio::test]
async fn graphql_instance_features_readable_without_manage_system_settings() {
    const INSTANCE_FEATURES_QUERY: &str = r#"
        query InstanceFeatures {
          instanceFeatures {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
          }
        }
        "#;

    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let viewer = ctx
        .app
        .create_user(
            &admin,
            "instance_features_viewer".to_string(),
            "viewer-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create user without manage system settings");
    let viewer_token = ctx
        .app
        .issue_access_token(&viewer)
        .await
        .expect("issue viewer token");

    let denied = gql_with_token(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            experimentalFeaturesEnabled
          }
        }
        "#,
        json!({}),
        &viewer_token,
    )
    .await;
    assert_graphql_field_denied(&denied, "generalSettings");

    let defaults = gql_with_token(&ctx, INSTANCE_FEATURES_QUERY, json!({}), &viewer_token).await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["instanceFeatures"]["experimentalFeaturesEnabled"],
        false
    );
    assert_eq!(
        defaults["data"]["instanceFeatures"]["personalizedDiscoveryEnabled"],
        true
    );

    let update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
          }
        }
        "#,
        json!({
          "input": {
            "experimentalFeaturesEnabled": true,
            "personalizedDiscoveryEnabled": false
          }
        }),
    )
    .await;
    assert_no_errors(&update);

    let after = gql_with_token(&ctx, INSTANCE_FEATURES_QUERY, json!({}), &viewer_token).await;
    assert_no_errors(&after);
    assert_eq!(
        after["data"]["instanceFeatures"]["experimentalFeaturesEnabled"],
        true
    );
    assert_eq!(
        after["data"]["instanceFeatures"]["personalizedDiscoveryEnabled"],
        false
    );
}

#[tokio::test]
async fn graphql_instance_features_report_transcoding_turned_off_by_the_environment() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let query = "query { instanceFeatures { transcodingDisabledByEnvironment } }";

    let enabled = gql(&ctx, query, json!({})).await;
    assert_no_errors(&enabled);
    assert_eq!(
        enabled["data"]["instanceFeatures"]["transcodingDisabledByEnvironment"],
        false
    );

    let app = ctx
        .app
        .with_test_overrides(|builder| builder.with_transcoding_disabled_by_environment(true));
    let schema = scryer_interface::build_schema(app.clone(), ctx.auth_runtime.clone())
        .expect("the schema is valid");
    let admin = app.find_or_create_default_user().await.expect("operator");
    let disabled = serde_json::to_value(
        schema
            .execute(graphql_turbo::Request::new(query).data(admin))
            .await,
    )
    .expect("response json");
    assert_no_errors(&disabled);
    assert_eq!(
        disabled["data"]["instanceFeatures"]["transcodingDisabledByEnvironment"],
        true
    );
}

#[tokio::test]
async fn graphql_transcode_worker_schedules_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let registered = gql(
        &ctx,
        r#"mutation { registerTranscodeWorker(name: "server") {
            worker { id schedule { workerId mode windows { days } allowedNow blockedBy changesAt } }
        } }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&registered);
    let worker = &registered["data"]["registerTranscodeWorker"]["worker"];
    let id = worker["id"].as_str().expect("worker id");
    // With no schedule of its own it follows the instance, which has no
    // windows.
    assert_eq!(
        worker["schedule"],
        json!({
            "workerId": id, "mode": "FOLLOW_INSTANCE", "windows": [],
            "allowedNow": true, "blockedBy": null, "changesAt": null
        })
    );

    let set = r#"mutation Set($workerId: ID!, $schedule: TranscodeWorkerScheduleInput!) {
        setTranscodeWorkerSchedule(workerId: $workerId, schedule: $schedule) {
            workerId mode windows { days startLocal endLocal }
        }
    }"#;
    let window = json!({"days": ["MONDAY"], "startLocal": "01:00", "endLocal": "07:00"});
    let own = json!({"workerId": id, "mode": "OWN_WINDOWS", "windows": [window]});
    let saved = gql(
        &ctx,
        set,
        json!({"workerId": id, "schedule": {"mode": "OWN_WINDOWS", "windows": [window]}}),
    )
    .await;
    assert_no_errors(&saved);
    assert_eq!(saved["data"]["setTranscodeWorkerSchedule"], own);

    let always = gql(
        &ctx,
        set,
        json!({"workerId": "local", "schedule": {"mode": "ALWAYS"}}),
    )
    .await;
    assert_no_errors(&always);

    let read = gql(
        &ctx,
        r#"query {
            transcodeWorkers { workers {
                id schedule { workerId mode windows { days startLocal endLocal } }
            } }
            transcodeLocalWorker { schedule { workerId mode } }
        }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    let workers = read["data"]["transcodeWorkers"]["workers"]
        .as_array()
        .expect("workers");
    let listed = workers
        .iter()
        .find(|worker| worker["id"] == id)
        .expect("the registered worker");
    assert_eq!(listed["schedule"], own);
    assert_eq!(
        read["data"]["transcodeLocalWorker"]["schedule"],
        json!({"workerId": "local", "mode": "ALWAYS"})
    );

    for (schedule, reason) in [
        (
            json!({"mode": "OWN_WINDOWS", "windows": []}),
            "TRANSCODE_WORKER_SCHEDULE_NO_WINDOWS",
        ),
        (
            json!({"mode": "ALWAYS", "windows": [window]}),
            "TRANSCODE_WORKER_SCHEDULE_WINDOWS_NOT_TAKEN",
        ),
    ] {
        let refused = gql(&ctx, set, json!({"workerId": id, "schedule": schedule})).await;
        assert_eq!(refused["errors"][0]["extensions"]["reason"], reason);
    }
}

#[tokio::test]
async fn graphql_hidden_subsystems_round_trip_and_reach_every_signed_in_user() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let update_mutation = r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            hiddenSubsystems
            disabledFacets
          }
        }
        "#;
    let read =
        r#"query { generalSettings { hiddenSubsystems } instanceFeatures { hiddenSubsystems } }"#;

    let defaults = gql(&ctx, read, json!({})).await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["generalSettings"]["hiddenSubsystems"],
        json!(["TRANSCODING", "POST_PROCESSING", "PROXIES"])
    );
    assert_eq!(
        defaults["data"]["instanceFeatures"]["hiddenSubsystems"],
        json!(["TRANSCODING", "POST_PROCESSING", "PROXIES"])
    );

    // Saved in registry order without duplicates, whatever order was sent.
    let update = gql(
        &ctx,
        update_mutation,
        json!({"input": {"hiddenSubsystems": ["PROXIES", "SUBTITLES", "PROXIES"]}}),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateGeneralSettings"]["hiddenSubsystems"],
        json!(["SUBTITLES", "PROXIES"])
    );

    let saved = gql(&ctx, read, json!({})).await;
    assert_no_errors(&saved);
    assert_eq!(
        saved["data"]["generalSettings"]["hiddenSubsystems"],
        json!(["SUBTITLES", "PROXIES"])
    );
    assert_eq!(
        saved["data"]["instanceFeatures"]["hiddenSubsystems"],
        json!(["SUBTITLES", "PROXIES"])
    );

    // Saving another general setting leaves the list alone.
    let other = gql(
        &ctx,
        update_mutation,
        json!({"input": {"keepHistoryForever": true}}),
    )
    .await;
    assert_no_errors(&other);
    assert_eq!(
        other["data"]["updateGeneralSettings"]["hiddenSubsystems"],
        json!(["SUBTITLES", "PROXIES"])
    );

    // Every subsystem may be hidden at once, and an empty list shows them all.
    let all = gql(
        &ctx,
        update_mutation,
        json!({"input": {"hiddenSubsystems": [
            "LISTS", "PROXIES", "POST_PROCESSING", "TRANSCODING", "POSTER_OVERLAYS", "SUBTITLES"
        ]}}),
    )
    .await;
    assert_no_errors(&all);
    assert_eq!(
        all["data"]["updateGeneralSettings"]["hiddenSubsystems"],
        json!([
            "SUBTITLES",
            "POSTER_OVERLAYS",
            "TRANSCODING",
            "POST_PROCESSING",
            "LISTS",
            "PROXIES"
        ])
    );
    // Hiding is display only: no facet is turned off by it.
    assert_eq!(
        all["data"]["updateGeneralSettings"]["disabledFacets"],
        json!([])
    );

    let restore = gql(
        &ctx,
        update_mutation,
        json!({"input": {"hiddenSubsystems": []}}),
    )
    .await;
    assert_no_errors(&restore);
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["hiddenSubsystems"],
        json!([])
    );
    // The saved empty list stands; the default does not come back.
    let shown = gql(&ctx, read, json!({})).await;
    assert_no_errors(&shown);
    assert_eq!(
        shown["data"]["instanceFeatures"]["hiddenSubsystems"],
        json!([])
    );
}

#[tokio::test]
async fn graphql_disabled_facets_round_trip_and_freeze_the_facet() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let update_mutation = r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            disabledFacets
          }
        }
        "#;

    let defaults = gql(
        &ctx,
        r#"query { generalSettings { disabledFacets } instanceFeatures { disabledFacets } }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&defaults);
    assert_eq!(
        defaults["data"]["generalSettings"]["disabledFacets"],
        json!([])
    );
    assert_eq!(
        defaults["data"]["instanceFeatures"]["disabledFacets"],
        json!([])
    );

    let update = gql(
        &ctx,
        update_mutation,
        json!({"input": {"disabledFacets": ["ANIME", "ANIME"]}}),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateGeneralSettings"]["disabledFacets"],
        json!(["ANIME"])
    );

    let features = gql(
        &ctx,
        r#"query { instanceFeatures { disabledFacets } }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&features);
    assert_eq!(
        features["data"]["instanceFeatures"]["disabledFacets"],
        json!(["ANIME"])
    );

    let all_off = gql(
        &ctx,
        update_mutation,
        json!({"input": {"disabledFacets": ["MOVIE", "SERIES", "ANIME"]}}),
    )
    .await;
    assert_eq!(
        all_off["errors"][0]["extensions"]["reason"], "SETTINGS_ALL_FACETS_DISABLED",
        "turning every facet off is refused by reason: {all_off}"
    );

    let add_anime = gql(
        &ctx,
        r#"mutation($input: AddTitleInput!) {
            addTitle(input: $input) { title { id } }
        }"#,
        json!({
            "input": {
                "name": "Synthetic Frozen Anime",
                "facet": "ANIME",
                "monitored": true,
                "tags": [],
                "externalIds": [{ "source": "tvdb", "value": "990001" }]
            }
        }),
    )
    .await;
    assert_eq!(
        add_anime["errors"][0]["extensions"]["reason"], "SETTINGS_FACET_DISABLED",
        "a turned-off facet takes no new titles: {add_anime}"
    );

    let restore = gql(
        &ctx,
        update_mutation,
        json!({"input": {"disabledFacets": []}}),
    )
    .await;
    assert_no_errors(&restore);
    assert_eq!(
        restore["data"]["updateGeneralSettings"]["disabledFacets"],
        json!([])
    );
}

#[tokio::test]
async fn graphql_instance_features_requires_a_session() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    // Form login refuses to turn on until a full administrator can actually
    // log in, so give the default admin a password first.
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");

    let enable_form_login = gql(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            totpRequireJellyfinLogin: false
            totpRequireEmbyLogin: false
          }) {
            effectiveFormLoginEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&enable_form_login);

    let anonymous = gql(
        &ctx,
        r#"
        query InstanceFeatures {
          instanceFeatures {
            experimentalFeaturesEnabled
            personalizedDiscoveryEnabled
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_graphql_field_denied(&anonymous, "instanceFeatures");
}

#[tokio::test]
async fn graphql_typed_general_settings_round_trip_and_forever_preserves_days() {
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
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let first_update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            keepHistoryForever
            historyRetentionDays
            imageCacheMaxSizeMb
            effectiveImageCacheMaxSizeBytes
            effectiveImageCacheMaxSizeMb
            imageCacheMaxSizeEnvOverrideActive
            pluginHttpCaBundlePem
            pluginHttpTrustedCertificates {
              fingerprintSha256
              pem
            }
          }
        }
        "#,
        json!({
          "input": {
            "keepHistoryForever": false,
            "historyRetentionDays": 45,
            "imageCacheMaxSizeMb": 384,
            "pluginHttpCaBundlePem": TEST_PLUGIN_HTTP_CA_CERT_PEM
          }
        }),
    )
    .await;
    assert_no_errors(&first_update);
    assert_eq!(
        first_update["data"]["updateGeneralSettings"]["historyRetentionDays"],
        45
    );
    assert_eq!(
        first_update["data"]["updateGeneralSettings"]["imageCacheMaxSizeMb"],
        384
    );
    assert_eq!(
        first_update["data"]["updateGeneralSettings"]["pluginHttpCaBundlePem"],
        TEST_PLUGIN_HTTP_CA_CERT_PEM
    );
    assert_eq!(
        first_update["data"]["updateGeneralSettings"]["pluginHttpTrustedCertificates"]
            .as_array()
            .map(std::vec::Vec::len),
        Some(1)
    );

    let forever_update = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            keepHistoryForever
            historyRetentionDays
            imageCacheMaxSizeMb
            effectiveImageCacheMaxSizeBytes
            effectiveImageCacheMaxSizeMb
            imageCacheMaxSizeEnvOverrideActive
            pluginHttpCaBundlePem
            pluginHttpTrustedCertificates {
              fingerprintSha256
              pem
            }
          }
        }
        "#,
        json!({
          "input": {
            "keepHistoryForever": true
          }
        }),
    )
    .await;
    assert_no_errors(&forever_update);
    assert_eq!(
        forever_update["data"]["updateGeneralSettings"]["keepHistoryForever"],
        true
    );
    assert_eq!(
        forever_update["data"]["updateGeneralSettings"]["historyRetentionDays"],
        45
    );
    assert_eq!(
        forever_update["data"]["updateGeneralSettings"]["imageCacheMaxSizeMb"],
        384
    );
    assert_eq!(
        forever_update["data"]["updateGeneralSettings"]["pluginHttpCaBundlePem"],
        TEST_PLUGIN_HTTP_CA_CERT_PEM
    );
    assert_eq!(
        forever_update["data"]["updateGeneralSettings"]["pluginHttpTrustedCertificates"]
            .as_array()
            .map(std::vec::Vec::len),
        Some(1)
    );

    let read = gql(
        &ctx,
        r#"
        query GeneralSettings {
          generalSettings {
            keepHistoryForever
            historyRetentionDays
            imageCacheMaxSizeMb
            effectiveImageCacheMaxSizeBytes
            effectiveImageCacheMaxSizeMb
            imageCacheMaxSizeEnvOverrideActive
            pluginHttpCaBundlePem
            pluginHttpTrustedCertificates {
              fingerprintSha256
              pem
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&read);
    assert_eq!(read["data"]["generalSettings"]["keepHistoryForever"], true);
    assert_eq!(read["data"]["generalSettings"]["historyRetentionDays"], 45);
    assert_eq!(read["data"]["generalSettings"]["imageCacheMaxSizeMb"], 384);
    assert_eq!(
        read["data"]["generalSettings"]["pluginHttpCaBundlePem"],
        TEST_PLUGIN_HTTP_CA_CERT_PEM
    );
    assert_eq!(
        read["data"]["generalSettings"]["pluginHttpTrustedCertificates"]
            .as_array()
            .map(std::vec::Vec::len),
        Some(1)
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_rejects_invalid_days() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let body = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            keepHistoryForever
            historyRetentionDays
          }
        }
        "#,
        json!({
          "input": {
            "historyRetentionDays": 0
          }
        }),
    )
    .await;

    assert!(
        body["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty()),
        "expected validation errors: {body}"
    );
}

#[tokio::test]
async fn graphql_typed_general_settings_rejects_invalid_image_cache_size() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;

    let body = gql(
        &ctx,
        r#"
        mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
          updateGeneralSettings(input: $input) {
            imageCacheMaxSizeMb
          }
        }
        "#,
        json!({
          "input": {
            "imageCacheMaxSizeMb": 0
          }
        }),
    )
    .await;

    assert!(
        body["errors"].as_array().is_some_and(|errors| {
            errors.iter().any(|error| {
                error["message"]
                    .as_str()
                    .is_some_and(|message| message.contains("at least 1 MiB"))
            })
        }),
        "expected image cache validation error: {body}"
    );
}

#[tokio::test]
async fn graphql_audio_language_preferences_round_trip() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let mutation = r#"
        mutation Update($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            preferredAudioLanguages
            optionalAudioLanguages
            optionalAudioLanguagesKeepSearching
          }
        }
    "#;
    let read = |scope: &'static str| {
        gql(
            &ctx,
            r#"query($scope: ContentScopeValue!) { mediaSettings(scope: $scope) {
                preferredAudioLanguages optionalAudioLanguages
                optionalAudioLanguagesKeepSearching } }"#,
            json!({ "scope": scope }),
        )
    };

    let defaults = read("MOVIE").await;
    assert_no_errors(&defaults);
    let settings = &defaults["data"]["mediaSettings"];
    assert_eq!(settings["preferredAudioLanguages"], json!([]));
    assert_eq!(settings["optionalAudioLanguagesKeepSearching"], false);

    let update = gql(
        &ctx,
        mutation,
        json!({"input": {
            "scope": "MOVIE",
            "preferredAudioLanguages": ["ger", "en"],
            "optionalAudioLanguages": ["original"],
            "optionalAudioLanguagesKeepSearching": true
        }}),
    )
    .await;
    assert_no_errors(&update);
    let settings = &update["data"]["updateMediaSettings"];
    assert_eq!(settings["preferredAudioLanguages"], json!(["deu", "eng"]));
    assert_eq!(settings["optionalAudioLanguages"], json!(["original"]));
    assert_eq!(settings["optionalAudioLanguagesKeepSearching"], true);

    // A partial update leaves the other values alone; an empty list clears.
    let partial = gql(
        &ctx,
        mutation,
        json!({"input": {"scope": "MOVIE", "optionalAudioLanguages": []}}),
    )
    .await;
    assert_no_errors(&partial);
    let settings = &partial["data"]["updateMediaSettings"];
    assert_eq!(settings["preferredAudioLanguages"], json!(["deu", "eng"]));
    assert_eq!(settings["optionalAudioLanguages"], json!([]));

    // Preferences are per scope.
    let series = read("SERIES").await;
    assert_no_errors(&series);
    assert_eq!(
        series["data"]["mediaSettings"]["preferredAudioLanguages"],
        json!([])
    );

    let unknown = gql(
        &ctx,
        mutation,
        json!({"input": {"scope": "MOVIE", "preferredAudioLanguages": ["@@"]}}),
    )
    .await;
    let extensions = &unknown["errors"][0]["extensions"];
    assert_eq!(
        extensions["reason"], "SETTINGS_AUDIO_LANGUAGE_UNKNOWN",
        "an unknown language code is refused by reason: {unknown}"
    );
    assert_eq!(
        extensions["audioLanguage"], "@@",
        "the refusal names the rejected code: {unknown}"
    );

    // A rejected update writes nothing, not even its valid half.
    let mixed = gql(
        &ctx,
        mutation,
        json!({"input": {
            "scope": "MOVIE",
            "preferredAudioLanguages": ["fra"],
            "optionalAudioLanguages": ["@@"]
        }}),
    )
    .await;
    assert!(
        mixed.get("errors").is_some(),
        "the invalid half is rejected: {mixed}"
    );
    let unchanged = read("MOVIE").await;
    assert_eq!(
        unchanged["data"]["mediaSettings"]["preferredAudioLanguages"],
        json!(["deu", "eng"])
    );
}

#[tokio::test]
async fn graphql_local_ffmpeg_switch_needs_system_settings_and_round_trips() {
    let ctx = TestContext::new().await;
    ctx.settings_store
        .batch_ensure_setting_definitions(
            [
                (
                    scryer_application::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY,
                    "false",
                ),
                (
                    scryer_application::transcoding::local_ffmpeg::install::MANAGED_AUTO_UPDATE_KEY,
                    "true",
                ),
            ]
            .map(|(key, default)| SettingDefinitionSeed {
                category: "transcoding".into(),
                scope: "system".into(),
                key_name: key.into(),
                data_type: "boolean".into(),
                default_value_json: default.into(),
                is_sensitive: false,
                validation_json: None,
            })
            .to_vec(),
        )
        .await
        .unwrap();
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let viewer = ctx
        .app
        .create_user(
            &admin,
            "local-ffmpeg-viewer".into(),
            "fixture-password".into(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();
    let denied = schema_exec(
        &ctx,
        "mutation { setTranscodeLocalFfmpegEnabled(enabled: true) { enabled } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "setTranscodeLocalFfmpegEnabled");
    let denied = schema_exec(
        &ctx,
        "{ transcodeManagedFfmpeg { enabled } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "transcodeManagedFfmpeg");
    let denied = schema_exec(&ctx, "{ transcodeLocal { enabled } }", Some(viewer.clone())).await;
    assert_graphql_field_denied(&denied, "transcodeLocal");
    let denied = schema_exec(
        &ctx,
        "mutation { restartTranscodeLocalWorker { restartingAt } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "restartTranscodeLocalWorker");
    let denied = schema_exec(
        &ctx,
        "mutation { setTranscodeLocalEnabled(enabled: true) { enabled } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "setTranscodeLocalEnabled");
    let denied = schema_exec(
        &ctx,
        "mutation { setTranscodeLocalAutoUpdate(enabled: false) { enabled } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "setTranscodeLocalAutoUpdate");
    let denied = schema_exec(
        &ctx,
        "mutation { checkTranscodeLocalUpdate { enabled } }",
        Some(viewer.clone()),
    )
    .await;
    assert_graphql_field_denied(&denied, "checkTranscodeLocalUpdate");
    let denied = schema_exec(
        &ctx,
        "mutation { updateTranscodeLocal { enabled } }",
        Some(viewer),
    )
    .await;
    assert_graphql_field_denied(&denied, "updateTranscodeLocal");

    let read = || async {
        let body = gql(
            &ctx,
            "{ transcodeManagedFfmpeg { enabled available } }",
            json!({}),
        )
        .await;
        assert_no_errors(&body);
        body["data"]["transcodeManagedFfmpeg"].clone()
    };
    let before = read().await;
    assert_eq!(before["enabled"], json!(false), "off by default");
    assert_eq!(before["available"], json!(true), "offered on every host");

    let set = r#"mutation Set($enabled: Boolean!) {
        setTranscodeLocalFfmpegEnabled(enabled: $enabled) { enabled available }
    }"#;
    let on = gql(&ctx, set, json!({"enabled": true})).await;
    assert_no_errors(&on);
    assert_eq!(
        on["data"]["setTranscodeLocalFfmpegEnabled"]["enabled"],
        json!(true)
    );
    assert_eq!(read().await["enabled"], json!(true));

    let off = gql(&ctx, set, json!({"enabled": false})).await;
    assert_no_errors(&off);
    assert_eq!(
        off["data"]["setTranscodeLocalFfmpegEnabled"]["enabled"],
        json!(false)
    );
    assert_eq!(read().await["enabled"], json!(false));

    // The same switch, with everything it installs.
    let local = "{ transcodeLocal {
        enabled autoUpdate available removing
        ffmpeg { enabled autoUpdate installedVersion }
        worker { autoUpdate installedVersion }
    } }";
    let read = || async {
        let body = gql(&ctx, local, json!({})).await;
        assert_no_errors(&body);
        body["data"]["transcodeLocal"].clone()
    };
    let before = read().await;
    assert_eq!(before["enabled"], json!(false));
    assert_eq!(before["autoUpdate"], json!(true), "on by default");
    assert_eq!(before["ffmpeg"]["installedVersion"], json!(null));
    assert_eq!(before["worker"]["installedVersion"], json!(null));

    let set = r#"mutation Set($enabled: Boolean!) {
        setTranscodeLocalAutoUpdate(enabled: $enabled) {
            autoUpdate ffmpeg { autoUpdate } worker { autoUpdate }
        }
    }"#;
    let off = gql(&ctx, set, json!({"enabled": false})).await;
    assert_no_errors(&off);
    let off = &off["data"]["setTranscodeLocalAutoUpdate"];
    assert_eq!(off["autoUpdate"], json!(false));
    assert_eq!(off["ffmpeg"]["autoUpdate"], json!(false));
    assert_eq!(off["worker"]["autoUpdate"], json!(false));

    let refused = gql(
        &ctx,
        "mutation { updateTranscodeLocal { enabled } }",
        json!({}),
    )
    .await;
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"],
        json!("TRANSCODE_LOCAL_WORKER_SWITCHED_OFF")
    );

    let set = r#"mutation Set($enabled: Boolean!) {
        setTranscodeLocalEnabled(enabled: $enabled) { enabled ffmpeg { enabled } }
    }"#;
    for enabled in [true, false] {
        let answer = gql(&ctx, set, json!({ "enabled": enabled })).await;
        assert_no_errors(&answer);
        let answer = &answer["data"]["setTranscodeLocalEnabled"];
        assert_eq!(answer["enabled"], json!(enabled));
        assert_eq!(answer["ffmpeg"]["enabled"], json!(enabled));
        assert_eq!(read().await["enabled"], json!(enabled));
    }
}

/// Start a pairing and show its nonce, as the waiting worker does over HTTP.
/// The key, nonce and commitment are one of the exchange's fixed vectors.
async fn waiting_pairing(ctx: &TestContext) -> String {
    use scryer_application::transcoding::workers::pairing::{
        PairingBytes, PairingPlatform, PairingRequest,
    };
    let bytes = |hex: &str| PairingBytes::parse(hex).expect("64 hex digits");
    let started = ctx
        .app
        .start_transcode_worker_pairing(PairingRequest {
            protocol: 1,
            name: String::new(),
            platform: PairingPlatform::Macos,
            version: "1.2.3".to_string(),
            worker_key: bytes("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"),
            commitment: bytes("917447d7c1467df720f77c582ca64046aa8eecec8f45c1dfd27c43958a932f6a"),
            address: Some("192.0.2.4".parse().expect("ip")),
            reached_by: None,
        })
        .await
        .expect("started");
    ctx.app
        .reveal_transcode_worker_pairing(
            &started.id,
            started.poll.expose(),
            bytes("404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f"),
        )
        .await
        .expect("revealed");
    started.id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn graphql_waiting_transcode_workers_are_decided_by_administrators_only() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address").to_string();
    let serving = ctx
        .transcode_link
        .start_on(
            ctx.app.clone(),
            listener,
            address,
            scryer_interface_transcode_link::link::accept::ServeLimits::default(),
        )
        .await
        .expect("the link listens");
    tokio::spawn(serving);
    let on = gql(
        &ctx,
        "mutation { updateGeneralSettings(input: { hiddenSubsystems: [] }) { hiddenSubsystems } }",
        json!({}),
    )
    .await;
    assert_no_errors(&on);

    let id = waiting_pairing(&ctx).await;
    let list = "query { transcodeWorkerPairings {
        id name platform version address code expiresAt
    } }";
    let approve = "mutation Approve($id: ID!, $name: String) {
        approveTranscodeWorkerPairing(id: $id, name: $name) { name status }
    }";
    let deny = "mutation Deny($id: ID!) { denyTranscodeWorkerPairing(id: $id) }";

    // Without the permission: neither seen nor decided.
    for (query, variables, field) in [
        (list, json!({}), "transcodeWorkerPairings"),
        (
            approve,
            json!({"id": id, "name": "Desk"}),
            "approveTranscodeWorkerPairing",
        ),
        (deny, json!({"id": id}), "denyTranscodeWorkerPairing"),
    ] {
        let request = graphql_turbo::Request::new(query)
            .variables(graphql_turbo::Variables::from_json(variables))
            .data(manage_users_actor("fixture-user-manager"));
        let refused =
            serde_json::to_value(ctx.schema.execute(request).await).expect("response json");
        assert_graphql_field_denied(&refused, field);
    }

    let listed = gql(&ctx, list, json!({})).await;
    assert_no_errors(&listed);
    let waiting = &listed["data"]["transcodeWorkerPairings"];
    assert_eq!(waiting.as_array().map(Vec::len), Some(1));
    assert_eq!(waiting[0]["id"], id);
    assert_eq!(waiting[0]["name"], Value::Null);
    assert_eq!(waiting[0]["platform"], "MACOS");
    assert_eq!(waiting[0]["address"], "192.0.2.4");
    assert_eq!(waiting[0]["code"].as_str().map(str::len), Some(6));

    // The wrong pairing.
    for (query, variables) in [
        (approve, json!({"id": "unknown", "name": "Desk"})),
        (deny, json!({"id": "unknown"})),
    ] {
        let refused = gql(&ctx, query, variables).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["reason"],
            "TRANSCODE_PAIRING_NOT_FOUND"
        );
    }

    let unnamed = gql(&ctx, approve, json!({"id": id})).await;
    assert_eq!(
        unnamed["errors"][0]["extensions"]["reason"],
        "TRANSCODE_WORKER_NAME_REQUIRED"
    );
    let approved = gql(&ctx, approve, json!({"id": id, "name": "Desk"})).await;
    assert_no_errors(&approved);
    assert_eq!(
        approved["data"]["approveTranscodeWorkerPairing"],
        json!({"name": "Desk", "status": "AWAITING_ENROLMENT"})
    );
    let after = gql(&ctx, list, json!({})).await;
    assert_eq!(after["data"]["transcodeWorkerPairings"], json!([]));

    let other = waiting_pairing(&ctx).await;
    let denied = gql(&ctx, deny, json!({"id": other})).await;
    assert_no_errors(&denied);
    assert_eq!(denied["data"]["denyTranscodeWorkerPairing"], true);
}

#[tokio::test]
async fn graphql_local_network_announcement_is_on_until_it_is_turned_off() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let read = "query { generalSettings { localNetworkAnnounceEnabled } }";
    let before = gql(&ctx, read, json!({})).await;
    assert_no_errors(&before);
    assert_eq!(
        before["data"]["generalSettings"]["localNetworkAnnounceEnabled"],
        true
    );
    let saved = gql(
        &ctx,
        "mutation { updateGeneralSettings(input: { localNetworkAnnounceEnabled: false }) {
            localNetworkAnnounceEnabled
        } }",
        json!({}),
    )
    .await;
    assert_no_errors(&saved);
    let after = gql(&ctx, read, json!({})).await;
    assert_eq!(
        after["data"]["generalSettings"]["localNetworkAnnounceEnabled"],
        false
    );
}
