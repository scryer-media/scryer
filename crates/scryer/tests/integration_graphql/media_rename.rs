use super::*;
use std::assert_matches;

#[tokio::test]
async fn flatten_rename_records_the_planned_title_folder() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let sandbox = tempfile::tempdir().expect("synthetic sandbox");
    let media_root = sandbox.path().join("Videos/Anime");
    std::fs::create_dir_all(&media_root).unwrap();
    let destination = tempfile::tempdir().expect("synthetic destination");
    let root_ids =
        configure_library_roots(&ctx, MediaFacet::Anime, &[&media_root, destination.path()]).await;
    let outside_title = sandbox.path().join("unrelated-library-video.mkv");
    std::fs::write(&outside_title, b"unrelated library video").unwrap();
    let title = create_catalog_title(
        &ctx,
        "Flatten Fixture",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb", "93001")],
        vec!["scryer:season-folder:disabled".into()],
        true,
    )
    .await;
    let old_folder = media_root.join("Flatten Fixture");
    let season = old_folder.join("Season 01");
    std::fs::create_dir_all(&season).unwrap();
    set_title_folder_path(&ctx, &title.id, &old_folder).await;
    let untracked = old_folder.join("untracked-video.mkv");
    std::fs::write(&untracked, b"unrelated synthetic video").unwrap();
    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".into(),
            label: Some("Season 1".into()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    let mut originals = Vec::new();
    for number in 1..=3 {
        let episode = create_series_scan_episode(
            &ctx,
            &title,
            &collection,
            "1",
            &number.to_string(),
            &format!("S01E{number:02}"),
        )
        .await;
        let source = season.join(format!("Fixture.S01E{number:02}.mkv"));
        let bytes = format!("synthetic episode {number}").into_bytes();
        std::fs::write(&source, &bytes).unwrap();
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: source.to_string_lossy().into_owned(),
                size_bytes: bytes.len() as i64,
                quality_label: Some("1080p".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
            .await
            .unwrap();
        originals.push((source, bytes));
    }
    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Anime)
        .await
        .unwrap();
    assert_eq!(preview.renamable, 3);
    let expected_folder = media_root.join("Flatten Fixture (2024)");
    for item in &preview.items {
        assert_eq!(
            std::path::Path::new(item.proposed_path.as_deref().unwrap()).parent(),
            Some(expected_folder.as_path())
        );
    }
    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Anime, &preview.fingerprint)
        .await
        .unwrap();
    assert_eq!((result.applied, result.failed), (3, 0));

    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(
        stored.folder_path.as_deref(),
        expected_folder.to_str(),
        "the recorded folder is the planned title folder, not an ancestor"
    );
    let mut final_paths = Vec::new();
    for item in &result.items {
        let (source, bytes) = originals
            .iter()
            .find(|(path, _)| path.to_str() == Some(item.current_path.as_str()))
            .unwrap();
        let final_path = item.final_path.clone().unwrap();
        assert!(!source.exists());
        assert_eq!(std::fs::read(&final_path).unwrap(), *bytes);
        final_paths.push(final_path);
    }
    assert_eq!(
        std::fs::read(&untracked).unwrap(),
        b"unrelated synthetic video"
    );
    assert_eq!(
        std::fs::read(&outside_title).unwrap(),
        b"unrelated library video"
    );

    let repair = ctx
        .app
        .change_title_folder_preview(&actor, &title.id, expected_folder.to_str().unwrap())
        .await
        .unwrap();
    assert_eq!(repair.current_root_path.as_deref(), media_root.to_str());

    let move_preview = ctx
        .app
        .preview_root_move(
            &actor,
            scryer_application::location::operations::RootMovePreviewRequest {
                title_ids: vec![title.id.clone()],
                destination:
                    scryer_application::location::classify::DestinationRequest::to_library_root(
                        title.library_id.clone(),
                        root_ids[1].clone(),
                    ),
            },
        )
        .await
        .unwrap();
    let mut planned = move_preview.execution.titles[0]
        .files
        .iter()
        .map(|file| file.source_path.clone())
        .collect::<Vec<_>>();
    planned.sort();
    final_paths.sort();
    assert_eq!(
        planned, final_paths,
        "a move selects exactly the title's files inside its folder"
    );
}

/// A rename that moves only some of a title's files still records the folder
/// they moved into. Left on the old folder, the record would make the next
/// scan treat the moved files as a second copy and detach them.
#[tokio::test]
async fn partly_applied_rename_records_the_folder_the_files_moved_into() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let sandbox = tempfile::tempdir().expect("synthetic sandbox");
    let media_root = sandbox.path().join("Videos/Anime");
    std::fs::create_dir_all(&media_root).unwrap();
    configure_library_roots(&ctx, MediaFacet::Anime, &[&media_root]).await;
    let title = create_catalog_title(
        &ctx,
        "Partial Fixture",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb", "93002")],
        vec!["scryer:season-folder:disabled".into()],
        true,
    )
    .await;
    let old_folder = media_root.join("Partial Fixture");
    let season = old_folder.join("Season 01");
    std::fs::create_dir_all(&season).unwrap();
    set_title_folder_path(&ctx, &title.id, &old_folder).await;
    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".into(),
            label: Some("Season 1".into()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    for number in 1..=3 {
        let episode = create_series_scan_episode(
            &ctx,
            &title,
            &collection,
            "1",
            &number.to_string(),
            &format!("S01E{number:02}"),
        )
        .await;
        let source = season.join(format!("Fixture.S01E{number:02}.mkv"));
        let bytes = format!("synthetic episode {number}").into_bytes();
        std::fs::write(&source, &bytes).unwrap();
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: source.to_string_lossy().into_owned(),
                size_bytes: bytes.len() as i64,
                quality_label: Some("1080p".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
            .await
            .unwrap();
    }
    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    let first_preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Anime)
        .await
        .unwrap();
    assert_eq!(first_preview.renamable, 3);
    // An untracked file already sits where one episode would go, so that
    // episode cannot move.
    let occupied = first_preview.items[0].proposed_path.clone().unwrap();
    let expected_folder = media_root.join("Partial Fixture (2024)");
    std::fs::create_dir_all(&expected_folder).unwrap();
    std::fs::write(&occupied, b"untracked synthetic video").unwrap();

    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Anime)
        .await
        .unwrap();
    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Anime, &preview.fingerprint)
        .await
        .unwrap();
    assert_eq!(result.applied, 2, "two episodes move, one stays behind");
    assert_eq!(
        std::fs::read(&occupied).unwrap(),
        b"untracked synthetic video"
    );

    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(
        stored.folder_path.as_deref(),
        expected_folder.to_str(),
        "the record follows the files that moved"
    );
}

/// A file linked to two episodes is one file on disk. Counted once per
/// episode, the one file left behind would outweigh the one that moved and
/// keep the record on the folder the moved file no longer lives in.
#[tokio::test]
async fn partly_applied_rename_counts_a_multi_episode_file_once() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let sandbox = tempfile::tempdir().expect("synthetic sandbox");
    let media_root = sandbox.path().join("Videos/Anime");
    std::fs::create_dir_all(&media_root).unwrap();
    configure_library_roots(&ctx, MediaFacet::Anime, &[&media_root]).await;
    let title = create_catalog_title(
        &ctx,
        "Paired Fixture",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb", "93003")],
        vec!["scryer:season-folder:disabled".into()],
        true,
    )
    .await;
    let old_folder = media_root.join("Paired Fixture");
    let season = old_folder.join("Season 01");
    std::fs::create_dir_all(&season).unwrap();
    set_title_folder_path(&ctx, &title.id, &old_folder).await;
    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".into(),
            label: Some("Season 1".into()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
    let mut episodes = Vec::new();
    for number in 1..=3 {
        episodes.push(
            create_series_scan_episode(
                &ctx,
                &title,
                &collection,
                "1",
                &number.to_string(),
                &format!("S01E{number:02}"),
            )
            .await,
        );
    }
    let seed_file = async |file_name: &str, linked: &[&Episode]| {
        let source = season.join(file_name);
        std::fs::write(&source, file_name.as_bytes()).unwrap();
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: source.to_string_lossy().into_owned(),
                size_bytes: file_name.len() as i64,
                quality_label: Some("1080p".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        for episode in linked {
            ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
                .await
                .unwrap();
        }
        source
    };
    let paired = seed_file("Fixture.S01E01-E02.mkv", &[&episodes[0], &episodes[1]]).await;
    let single = seed_file("Fixture.S01E03.mkv", &[&episodes[2]]).await;
    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    let first_preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Anime)
        .await
        .unwrap();
    assert_eq!(first_preview.renamable, 2);
    // An untracked file already sits where the two-episode file would go, so
    // only the single-episode file moves.
    let occupied = first_preview
        .items
        .iter()
        .find(|item| item.current_path == paired.to_string_lossy())
        .and_then(|item| item.proposed_path.clone())
        .unwrap();
    let expected_folder = media_root.join("Paired Fixture (2024)");
    std::fs::create_dir_all(&expected_folder).unwrap();
    std::fs::write(&occupied, b"untracked synthetic video").unwrap();

    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Anime)
        .await
        .unwrap();
    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Anime, &preview.fingerprint)
        .await
        .unwrap();
    assert_eq!(result.applied, 1, "only the single-episode file moves");
    assert!(paired.exists(), "the two-episode file stays where it was");
    assert!(!single.exists());

    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(
        stored.folder_path.as_deref(),
        expected_folder.to_str(),
        "one file moved and one stayed, so the record follows the moved file"
    );
}

#[tokio::test]
async fn graphql_media_rename_preview_for_anime_uses_media_file_rows() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Rename Preview Show",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "91001".to_string())],
        vec![],
        true,
    )
    .await;

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("3".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let episode = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("3".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E03".to_string()),
            title: Some("Arrival".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some("12".to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("9100103".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create episode");

    let season_dir = media_root
        .path()
        .join("Rename Preview Show")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let file_path = season_dir.join("[SubsPlease] Rename Preview Show - 03 (1080p).mkv");
    std::fs::write(&file_path, b"anime-preview").expect("write preview file");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 2048,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
        .await
        .expect("link file to episode");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            noop
            conflicts
            errors
            items {
              collectionId
              currentPath
              proposedPath
              writeAction
              reasonCode
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(1));
    assert_eq!(plan["noop"].as_i64(), Some(0));
    assert_eq!(plan["conflicts"].as_i64(), Some(0));
    assert_eq!(plan["errors"].as_i64(), Some(0));

    let item = &plan["items"][0];
    assert_eq!(item["collectionId"], Value::Null);
    assert_eq!(
        item["currentPath"],
        json!(file_path.to_string_lossy().to_string())
    );
    assert_eq!(
        item["proposedPath"],
        json!(
            media_root
                .path()
                .join("Rename Preview Show (2024)")
                .join("Season 1")
                .join("Rename Preview Show - S01E03 (012) - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        )
    );
    assert_eq!(item["writeAction"], "move");
    assert_eq!(item["reasonCode"], "rename_move");
}

#[tokio::test]
async fn graphql_media_rename_preview_for_anime_uses_saved_anime_template() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Template Scope Show",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "91567".to_string())],
        vec![],
        true,
    )
    .await;

    let season_collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let season_dir = media_root
        .path()
        .join("Template Scope Show")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let file_path = season_dir.join("Template.Scope.Show.S01E01.1080p.WEB-DL.mkv");
    std::fs::write(&file_path, b"anime-template-preview").expect("write preview file");

    let episode = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Binary Bloom".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some("7".to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("9156701".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create episode");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 2048,
            quality_label: Some("1080p".to_string()),
            release_group: Some("SkyGroup".to_string()),
            source_type: Some("WEB-DL".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
        .await
        .expect("link file to episode");

    let update = gql(
        &ctx,
        r#"
        mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
          updateMediaSettings(input: $input) {
            scope
            renameTemplate
            renameCollisionPolicy
            renameMissingMetadataPolicy
          }
        }
        "#,
        json!({
            "input": {
                "scope": "ANIME",
                "renameTemplate": "{title} - {episode_title} - {source} - {group} - {quality}.{ext}",
                "renameCollisionPolicy": "REPLACE_IF_BETTER",
                "renameMissingMetadataPolicy": "SKIP"
            }
        }),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(update["data"]["updateMediaSettings"]["scope"], "ANIME");
    assert_eq!(
        update["data"]["updateMediaSettings"]["renameTemplate"],
        "{title} - {episode_title} - {source} - {group} - {quality}.{ext}"
    );

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            items {
              currentPath
              proposedPath
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(1));
    assert_eq!(
        plan["items"][0]["currentPath"],
        json!(file_path.to_string_lossy().to_string())
    );
    assert_eq!(
        plan["items"][0]["proposedPath"],
        json!(
            media_root
                .path()
                .join("Template Scope Show (2024)")
                .join("Season 1")
                .join("Template Scope Show - Binary Bloom - WEB-DL - SkyGroup - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        )
    );
}

#[tokio::test]
async fn graphql_media_rename_preview_for_anime_series_movie_uses_season_zero_numbering() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Festival Saga",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "92001".to_string())],
        vec![],
        true,
    )
    .await;

    let season_zero_dir = media_root.path().join("Festival Saga").join("Season 00");
    std::fs::create_dir_all(&season_zero_dir).expect("create season zero dir");
    set_title_folder_path(
        &ctx,
        &title.id,
        season_zero_dir.parent().expect("title folder"),
    )
    .await;
    let file_path = season_zero_dir.join("Festival.Saga.Movie.Special.1080p.mkv");
    std::fs::write(&file_path, b"anime-series-movie").expect("write series movie file");

    let specials = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Specials,
            collection_index: "0".to_string(),
            label: Some("Specials".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create specials collection");
    let special_episode = create_series_movie_special_episode(
        &ctx,
        &title,
        &specials,
        "3",
        "Festival Film",
        "9200103",
    )
    .await;
    let series_movie_link = create_test_series_movie_link(
        &ctx,
        &title,
        "Festival Film",
        "9200103",
        Some(special_episode.id.clone()),
        None,
    )
    .await;

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert series movie file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &special_episode.id)
        .await
        .expect("link series movie special episode");
    ctx.media_files
        .link_file_to_series_movie(&file_id, &series_movie_link.id)
        .await
        .expect("link series movie file");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            items {
              collectionId
              seriesMovieLinkIds
              currentPath
              proposedPath
              writeAction
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(1));

    let item = &plan["items"][0];
    assert_eq!(item["collectionId"], serde_json::Value::Null);
    assert_eq!(item["seriesMovieLinkIds"], json!([series_movie_link.id]));
    assert_eq!(
        item["currentPath"],
        json!(file_path.to_string_lossy().to_string())
    );
    assert_eq!(
        item["proposedPath"],
        json!(
            media_root
                .path()
                .join("Festival Saga (2024)")
                .join("Specials")
                .join("Festival Saga - S00E03 (003) - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        )
    );
    assert_eq!(item["writeAction"], "move");
}

#[tokio::test]
async fn apply_media_rename_for_anime_updates_media_files_and_series_movie_specials() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Anime Apply Show",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93001".to_string())],
        vec![],
        true,
    )
    .await;

    let season_collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let episode = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(season_collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some("1".to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("9300101".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create episode");

    let season_dir = media_root.path().join("Anime Apply Show").join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let regular_file_path = season_dir.join("Anime.Apply.Show.Episode.One.1080p.mkv");
    std::fs::write(&regular_file_path, b"anime-apply-episode").expect("write regular file");

    let regular_file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: regular_file_path.to_string_lossy().to_string(),
            size_bytes: 1024,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert regular file");
    ctx.link_primary_file_to_episode(&title.id, &regular_file_id, &episode.id)
        .await
        .expect("link regular file");

    let season_zero_dir = media_root.path().join("Anime Apply Show").join("Season 00");
    std::fs::create_dir_all(&season_zero_dir).expect("create season zero dir");
    let series_movie_file_path = season_zero_dir.join("Anime.Apply.Show.Movie.Special.1080p.mkv");
    std::fs::write(&series_movie_file_path, b"anime-apply-series-movie")
        .expect("write series movie file");

    let specials_collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Specials,
            collection_index: "0".to_string(),
            label: Some("Specials".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create specials collection");
    let series_movie_episode = create_series_movie_special_episode(
        &ctx,
        &title,
        &specials_collection,
        "3",
        "Pilot Movie",
        "9300103",
    )
    .await;
    let series_movie_link = create_test_series_movie_link(
        &ctx,
        &title,
        "Pilot Movie",
        "9300103",
        Some(series_movie_episode.id.clone()),
        None,
    )
    .await;

    let series_movie_file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: series_movie_file_path.to_string_lossy().to_string(),
            size_bytes: 2048,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert series movie media file");
    ctx.link_primary_file_to_episode(&title.id, &series_movie_file_id, &series_movie_episode.id)
        .await
        .expect("link series movie special");
    ctx.media_files
        .link_file_to_series_movie(&series_movie_file_id, &series_movie_link.id)
        .await
        .expect("link series movie file");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 2);

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Anime, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 2);
    assert_eq!(result.failed, 0);

    let expected_regular_path = media_root
        .path()
        .join("Anime Apply Show (2024)")
        .join("Season 1")
        .join("Anime Apply Show - S01E01 (001) - 1080p.mkv")
        .to_string_lossy()
        .to_string();
    let expected_series_movie_path = media_root
        .path()
        .join("Anime Apply Show (2024)")
        .join("Specials")
        .join("Anime Apply Show - S00E03 (003) - 1080p.mkv")
        .to_string_lossy()
        .to_string();

    let updated_regular_file = ctx
        .media_files
        .get_media_file_by_id(&regular_file_id)
        .await
        .expect("load updated regular media file")
        .expect("regular media file");
    let updated_series_movie_file = ctx
        .media_files
        .get_media_file_by_id(&series_movie_file_id)
        .await
        .expect("load updated series movie media file")
        .expect("series movie media file");
    let refreshed_season_collection = ctx
        .shows
        .get_collection_by_id(&season_collection.id)
        .await
        .expect("load season collection")
        .expect("season collection");
    let refreshed_specials_collection = ctx
        .shows
        .get_collection_by_id(&specials_collection.id)
        .await
        .expect("load specials collection")
        .expect("specials collection");

    assert_eq!(updated_regular_file.file_path, expected_regular_path);
    assert_eq!(
        updated_series_movie_file.file_path,
        expected_series_movie_path
    );
    assert_eq!(refreshed_season_collection.ordered_path, None);
    assert_eq!(refreshed_specials_collection.ordered_path, None);
    assert!(std::path::Path::new(&expected_regular_path).exists());
    assert!(std::path::Path::new(&expected_series_movie_path).exists());
    assert!(!regular_file_path.exists());
    assert!(!series_movie_file_path.exists());
}

#[tokio::test]
async fn graphql_media_rename_preview_for_movies_stays_collection_based() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Regression Movie (2024)",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94001".to_string())],
        vec![],
        true,
    )
    .await;

    let movie_dir = media_root.path().join("Regression Movie (2024)");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let file_path = movie_dir.join("Regression.Movie.2024.1080p.WEB-DL.mkv");
    std::fs::write(&file_path, b"movie-rename-preview").expect("write movie file");

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(file_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");
    let _file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert movie media file");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            items {
              collectionId
              currentPath
              proposedPath
              writeAction
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "MOVIE",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(1));

    let item = &plan["items"][0];
    assert_eq!(item["collectionId"], json!(collection.id));
    assert_eq!(
        item["currentPath"],
        json!(file_path.to_string_lossy().to_string())
    );
    assert_eq!(
        item["proposedPath"],
        json!(
            movie_dir
                .join("Regression Movie (2024) - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        )
    );
    assert_eq!(item["writeAction"], "move");
}

#[tokio::test]
async fn apply_media_rename_for_movies_updates_collection_and_media_file_paths() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Movie Apply Sync (2024)",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94002".to_string())],
        vec![],
        true,
    )
    .await;

    let movie_dir = media_root.path().join("Movie Apply Sync (2024)");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let source_path = movie_dir.join("Movie.Apply.Sync.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"movie-apply-sync").expect("write movie file");

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(source_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: source_path.to_string_lossy().to_string(),
            size_bytes: 8192,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert movie media file");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 1);
    assert_eq!(
        preview.items[0].media_file_id.as_deref(),
        Some(file_id.as_str())
    );

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 1);
    assert_eq!(result.failed, 0);

    let expected_path = movie_dir
        .join("Movie Apply Sync (2024) - 1080p.mkv")
        .to_string_lossy()
        .to_string();
    let updated_collection = ctx
        .shows
        .get_collection_by_id(&collection.id)
        .await
        .expect("load movie collection")
        .expect("movie collection");
    let updated_file = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("load movie media file")
        .expect("movie media file");

    assert_eq!(
        updated_collection.ordered_path.as_deref(),
        Some(expected_path.as_str())
    );
    assert_eq!(updated_file.file_path, expected_path);
}

#[tokio::test]
async fn apply_media_rename_for_movies_uses_folder_template_and_updates_title_folder_path() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Movie Apply Folder",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94003".to_string())],
        vec![],
        true,
    )
    .await;

    let old_movie_dir = media_root.path().join("Movie Apply Folder");
    std::fs::create_dir_all(&old_movie_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_movie_dir).await;
    let source_path = old_movie_dir.join("Movie.Apply.Folder.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"movie-apply-folder").expect("write movie file");

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(source_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: source_path.to_string_lossy().to_string(),
            size_bytes: 8192,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert movie media file");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 1);

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 1);
    assert_eq!(result.failed, 0);

    let new_movie_dir = media_root.path().join("Movie Apply Folder (2024)");
    let expected_path = new_movie_dir
        .join("Movie Apply Folder (2024) - 1080p.mkv")
        .to_string_lossy()
        .to_string();
    let updated_title = ctx
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title");
    let updated_collection = ctx
        .shows
        .get_collection_by_id(&collection.id)
        .await
        .expect("load movie collection")
        .expect("movie collection");
    let updated_file = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("load movie media file")
        .expect("movie media file");

    assert_eq!(
        updated_title.folder_path.as_deref(),
        Some(new_movie_dir.to_string_lossy().as_ref())
    );
    assert_eq!(
        updated_collection.ordered_path.as_deref(),
        Some(expected_path.as_str())
    );
    assert_eq!(updated_file.file_path, expected_path);
}

#[tokio::test]
async fn graphql_media_rename_preview_for_anime_tracked_destination_returns_error_not_replace() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_rename_collision_policy(&ctx, "ANIME", "REPLACE_IF_BETTER").await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Tracked Collision Anime",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "95001".to_string())],
        vec![],
        true,
    )
    .await;

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("3".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let episode = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("3".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E03".to_string()),
            title: Some("Arrival".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some("12".to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("9500103".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create episode");

    let season_dir = media_root
        .path()
        .join("Tracked Collision Anime")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let source_path = season_dir.join("[SubsPlease] Tracked Collision Anime - 03 (1080p).mkv");
    std::fs::write(&source_path, b"tracked-collision-source").expect("write source file");
    let destination_path = media_root
        .path()
        .join("Tracked Collision Anime (2024)")
        .join("Season 1")
        .join("Tracked Collision Anime - S01E03 (012) - 1080p.mkv");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: source_path.to_string_lossy().to_string(),
            size_bytes: 2048,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert source media file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
        .await
        .expect("link file to episode");

    let owning_title = create_catalog_title(
        &ctx,
        "Tracked Collision Owner",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "95002".to_string())],
        vec![],
        true,
    )
    .await;
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: owning_title.id,
            file_path: destination_path.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert tracked destination");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            conflicts
            errors
            items {
              writeAction
              reasonCode
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(0));
    assert_eq!(plan["conflicts"].as_i64(), Some(1));
    assert_eq!(plan["errors"].as_i64(), Some(1));
    assert_eq!(plan["items"][0]["writeAction"], "error");
    assert_eq!(plan["items"][0]["reasonCode"], "collision_existing_tracked");
    assert!(
        plan["items"]
            .as_array()
            .expect("items array")
            .iter()
            .all(|item| item["writeAction"] != "replace")
    );
}

#[tokio::test]
async fn graphql_media_rename_preview_for_movies_tracked_destination_returns_error_not_replace() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_rename_collision_policy(&ctx, "MOVIE", "REPLACE_IF_BETTER").await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Tracked Collision Movie (2024)",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "96001".to_string())],
        vec![],
        true,
    )
    .await;

    let movie_dir = media_root.path().join("Tracked Collision Movie (2024)");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let source_path = movie_dir.join("Tracked.Collision.Movie.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"tracked-movie-source").expect("write movie source");
    let destination_path = movie_dir.join("Tracked Collision Movie (2024) - 1080p.mkv");

    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(source_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");

    let owning_title = create_catalog_title(
        &ctx,
        "Tracked Collision Owner Movie (2024)",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "96002".to_string())],
        vec![],
        true,
    )
    .await;
    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: owning_title.id,
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(destination_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create tracked destination collection");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            conflicts
            errors
            items {
              writeAction
              reasonCode
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "MOVIE",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(0));
    assert_eq!(plan["conflicts"].as_i64(), Some(1));
    assert_eq!(plan["errors"].as_i64(), Some(1));
    assert_eq!(plan["items"][0]["writeAction"], "error");
    assert_eq!(plan["items"][0]["reasonCode"], "collision_existing_tracked");
    assert!(
        plan["items"]
            .as_array()
            .expect("items array")
            .iter()
            .all(|item| item["writeAction"] != "replace")
    );
}

#[tokio::test]
async fn graphql_media_rename_preview_for_anime_multi_episode_file_uses_episode_range() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Range Preview Show",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "97002".to_string())],
        vec![],
        true,
    )
    .await;

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");
    let episode_one =
        create_series_scan_episode(&ctx, &title, &collection, "1", "1", "S01E01").await;
    let episode_two =
        create_series_scan_episode(&ctx, &title, &collection, "1", "2", "S01E02").await;

    let season_dir = media_root
        .path()
        .join("Range Preview Show")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let file_path = season_dir.join("Range.Preview.Show.S01E01-E02.1080p.mkv");
    std::fs::write(&file_path, b"anime-range-preview").expect("write preview file");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode_one.id)
        .await
        .expect("link first episode");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode_two.id)
        .await
        .expect("link second episode");

    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            total
            renamable
            items {
              proposedPath
              writeAction
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    assert_eq!(plan["renamable"].as_i64(), Some(1));
    assert_eq!(plan["items"][0]["writeAction"], "move");
    assert_eq!(
        plan["items"][0]["proposedPath"],
        json!(
            media_root
                .path()
                .join("Range Preview Show (2024)")
                .join("Season 1")
                .join("Range Preview Show - S01E01-02 (01-02) - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        )
    );
}

#[tokio::test]
async fn apply_media_rename_refuses_an_untracked_existing_target() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_rename_collision_policy(&ctx, "MOVIE", "REPLACE_IF_BETTER").await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Untracked Collision Movie (2024)",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "97001".to_string())],
        vec![],
        true,
    )
    .await;

    let movie_dir = media_root.path().join("Untracked Collision Movie (2024)");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let source_path = movie_dir.join("Untracked.Collision.Movie.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"untracked-movie-source").expect("write movie source");
    let destination_path = movie_dir.join("Untracked Collision Movie (2024) - 1080p.mkv");
    std::fs::write(&destination_path, b"untracked-movie-destination")
        .expect("write untracked destination");

    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(source_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");

    // Planning is database-only, so an untracked file squatting on the target
    // is not visible until apply, which is where the filesystem is read.
    let body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewInput!) {
          mediaRenamePreview(input: $input) {
            fingerprint
            total
            renamable
            items {
              writeAction
            }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "MOVIE",
                "titleId": title.id,
                "dryRun": true
            }
        }),
    )
    .await;
    assert_no_errors(&body);

    let plan = &body["data"]["mediaRenamePreview"];
    assert_eq!(plan["total"].as_i64(), Some(1));
    // Never `replace`: overwriting a file the catalog does not know about is
    // exactly what this guards, whichever collision policy is configured.
    assert!(
        plan["items"]
            .as_array()
            .expect("items array")
            .iter()
            .all(|item| item["writeAction"] != "replace")
    );
    let fingerprint = plan["fingerprint"]
        .as_str()
        .expect("fingerprint")
        .to_string();

    // Apply reads the filesystem and must refuse rather than clobber it.
    let apply = gql(
        &ctx,
        r#"
        mutation($input: MediaRenameApplyInput!) {
          applyMediaRename(input: $input) {
            applied
            failed
          }
        }
        "#,
        json!({
            "input": {
                "facet": "MOVIE",
                "titleId": title.id,
                "fingerprint": fingerprint
            }
        }),
    )
    .await;
    let refused = apply["errors"].is_array()
        || apply["data"]["applyMediaRename"]["applied"].as_i64() == Some(0);
    assert!(refused, "apply should refuse an occupied target: {apply}");

    assert_eq!(
        std::fs::read(&destination_path).expect("destination still present"),
        b"untracked-movie-destination",
        "the untracked destination must not be overwritten"
    );
    assert!(source_path.exists(), "the source must stay put");
}

#[tokio::test]
async fn apply_media_rename_for_anime_rolls_back_when_media_file_update_fails() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Anime Media Rollback",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "98001".to_string())],
        vec![],
        true,
    )
    .await;

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let episode = ctx
        .shows
        .create_episode(Episode {
            layout: None,
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Pilot".to_string()),
            air_date: None,
            duration_seconds: Some(1440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some("1".to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: Some("9800101".to_string()),
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create episode");

    let season_dir = media_root
        .path()
        .join("Anime Media Rollback")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
    let source_path = season_dir.join("Anime.Media.Rollback.Episode.One.1080p.mkv");
    std::fs::write(&source_path, b"anime-media-rollback").expect("write source file");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: source_path.to_string_lossy().to_string(),
            size_bytes: 1024,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
        .await
        .expect("link file to episode");

    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_media_files(std::sync::Arc::new(FailingMediaFileRepo {
            inner: ctx.media_files.clone(),
            fail_file_id: file_id.clone(),
        }))
    });

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 1);
    assert!(
        preview
            .items
            .iter()
            .all(|item| item.write_action != scryer_application::RenameWriteAction::Replace)
    );

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Anime, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 0);
    assert_eq!(result.failed, 1);
    assert!(
        result
            .items
            .iter()
            .all(|item| item.write_action != scryer_application::RenameWriteAction::Replace)
    );

    let expected_path = media_root
        .path()
        .join("Anime Media Rollback (2024)")
        .join("Season 1")
        .join("Anime Media Rollback - S01E01 (001) - 1080p.mkv")
        .to_string_lossy()
        .to_string();
    let item = &result.items[0];
    assert_eq!(item.status.as_str(), "failed");
    assert_eq!(item.reason_code.code(), "db_update_failed");
    assert_eq!(
        item.final_path.as_deref(),
        Some(source_path.to_string_lossy().as_ref())
    );
    assert!(
        item.error_message
            .as_deref()
            .is_some_and(|message| message.contains("rollback succeeded"))
    );

    let stored = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("load media file")
        .expect("media file present");
    assert_eq!(stored.file_path, source_path.to_string_lossy().to_string());
    assert!(source_path.exists());
    assert!(!std::path::Path::new(&expected_path).exists());
}

#[tokio::test]
async fn graphql_media_rename_preview_scopes_returned_items_without_changing_counts() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Rename Preview Show",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "91001".to_string())],
        vec![],
        true,
    )
    .await;

    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("3".to_string()),
            last_episode_number: Some("4".to_string()),
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create season collection");

    let make_episode = |episode_number: &str, absolute_number: &str| {
        let ctx = &ctx;
        let title_id = title.id.clone();
        let collection_id = collection.id.clone();
        let episode_number = episode_number.to_string();
        let absolute_number = absolute_number.to_string();
        async move {
            ctx.shows
                .create_episode(Episode {
                    layout: None,
                    id: Id::new().0,
                    title_id,
                    collection_id: Some(collection_id),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(episode_number.clone()),
                    season_number: Some("1".to_string()),
                    episode_label: Some(format!("S01E0{episode_number}")),
                    title: Some("Arrival".to_string()),
                    air_date: None,
                    duration_seconds: Some(1440),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: Some(absolute_number),
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: chrono::Utc::now(),
                })
                .await
                .expect("create episode")
        }
    };

    let misnamed_episode = make_episode("3", "12").await;
    let named_episode = make_episode("4", "13").await;

    let season_dir = media_root
        .path()
        .join("Rename Preview Show")
        .join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;

    let misnamed_path = season_dir.join("[SubsPlease] Rename Preview Show - 03 (1080p).mkv");
    std::fs::write(&misnamed_path, b"anime-preview").expect("write misnamed file");

    // Already sitting at the path the template renders, so it plans as a noop.
    let named_dir = media_root
        .path()
        .join("Rename Preview Show (2024)")
        .join("Season 1");
    std::fs::create_dir_all(&named_dir).expect("create renamed season dir");
    let named_path = named_dir.join("Rename Preview Show - S01E04 (013) - 1080p.mkv");
    std::fs::write(&named_path, b"anime-preview-named").expect("write named file");

    for (path, episode) in [
        (&misnamed_path, &misnamed_episode),
        (&named_path, &named_episode),
    ] {
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 2048,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("insert media file");
        ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
            .await
            .expect("link file to episode");
    }

    let preview = |scope: Value| {
        let ctx = &ctx;
        let title_id = title.id.clone();
        async move {
            let mut input = json!({
                "facet": "ANIME",
                "titleId": title_id,
                "dryRun": true
            });
            if let (Some(input), Some(scope)) = (input.as_object_mut(), scope.as_object()) {
                for (key, value) in scope {
                    input.insert(key.clone(), value.clone());
                }
            }
            let body = gql(
                ctx,
                r#"
                query($input: MediaRenamePreviewInput!) {
                  mediaRenamePreview(input: $input) {
                    fingerprint
                    total
                    renamable
                    noop
                    items {
                      currentPath
                      writeAction
                    }
                  }
                }
                "#,
                json!({ "input": input }),
            )
            .await;
            assert_no_errors(&body);
            body["data"]["mediaRenamePreview"].clone()
        }
    };

    let full = preview(json!({})).await;
    assert_eq!(full["total"].as_i64(), Some(2));
    assert_eq!(full["renamable"].as_i64(), Some(1));
    assert_eq!(full["noop"].as_i64(), Some(1));
    assert_eq!(full["items"].as_array().map(Vec::len), Some(2));
    let fingerprint = full["fingerprint"]
        .as_str()
        .expect("fingerprint")
        .to_string();

    let renamable_only = preview(json!({ "renamableOnly": true })).await;
    assert_eq!(renamable_only["fingerprint"].as_str(), Some(&*fingerprint));
    assert_eq!(renamable_only["total"].as_i64(), Some(2));
    assert_eq!(renamable_only["renamable"].as_i64(), Some(1));
    assert_eq!(renamable_only["noop"].as_i64(), Some(1));
    let items = renamable_only["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["writeAction"], "move");
    assert_eq!(
        items[0]["currentPath"],
        json!(misnamed_path.to_string_lossy().to_string())
    );

    let capped = preview(json!({ "renamableOnly": true, "maxItems": 0 })).await;
    assert_eq!(capped["fingerprint"].as_str(), Some(&*fingerprint));
    assert_eq!(capped["total"].as_i64(), Some(2));
    assert_eq!(capped["renamable"].as_i64(), Some(1));
    assert_eq!(capped["items"].as_array().map(Vec::len), Some(0));
}

#[tokio::test]
async fn graphql_media_rename_preview_does_not_refresh_stale_title_metadata_language() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    // No gateway route is mounted: the mock server records every request it
    // receives, so any hydration the preview triggered shows up below.
    let title = create_catalog_title(
        &ctx,
        "Saved English Title",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94123".to_string())],
        vec![],
        true,
    )
    .await;
    let movie_dir = media_root.path().join("Saved English Title");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let file_path = movie_dir.join("Saved.English.Title.2024.mkv");
    std::fs::write(&file_path, b"movie-rename-preview").expect("write movie file");
    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(file_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert movie media file");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    ctx.app
        .set_title_metadata_language_override(&actor, &title.id, Some("jpn".to_string()))
        .await
        .expect("set title metadata language override");

    let preview = || async {
        gql(
            &ctx,
            r#"
            query($input: MediaRenamePreviewInput!) {
              mediaRenamePreview(input: $input) {
                fingerprint
                items { proposedPath }
              }
            }
            "#,
            json!({ "input": { "facet": "MOVIE", "titleId": title.id, "dryRun": true } }),
        )
        .await
    };

    let first = preview().await;
    assert_no_errors(&first);
    let metadata_requests = ctx
        .smg_server
        .received_requests()
        .await
        .expect("read metadata requests");
    assert!(
        metadata_requests.is_empty(),
        "preview must not hydrate: {metadata_requests:?}"
    );
    assert!(
        first["data"]["mediaRenamePreview"]["items"][0]["proposedPath"]
            .as_str()
            .is_some_and(|path| path.contains("Saved English Title")),
        "expected persisted metadata path, got {first}"
    );
    let persisted = ctx
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("persisted title");
    assert_eq!(persisted.name, "Saved English Title");
    assert_eq!(persisted.metadata_language.as_deref(), Some("eng"));

    let request_count = metadata_requests.len();
    let second = preview().await;
    assert_no_errors(&second);
    assert_eq!(
        ctx.smg_server
            .received_requests()
            .await
            .expect("read metadata requests")
            .len(),
        request_count,
        "preview must not issue a metadata request"
    );
}

#[tokio::test]
async fn graphql_media_rename_preview_bulk_matches_per_title_previews() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;

    let mut expected = Vec::new();
    for (index, name) in ["Bulk Preview One", "Bulk Preview Two"].iter().enumerate() {
        let title = create_catalog_title(
            &ctx,
            name,
            MediaFacet::Anime,
            vec![ExternalId::new("tvdb".to_string(), format!("9200{index}"))],
            vec![],
            true,
        )
        .await;

        let collection = ctx
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: scryer_domain::CollectionType::Season,
                collection_index: "1".to_string(),
                label: Some("Season 1".to_string()),
                ordered_path: None,
                narrative_order: None,
                first_episode_number: Some("3".to_string()),
                last_episode_number: Some("3".to_string()),
                monitored: true,
                created_at: chrono::Utc::now(),
            })
            .await
            .expect("create season collection");

        let episode = ctx
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: Some(collection.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some("3".to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some("S01E03".to_string()),
                title: Some("Arrival".to_string()),
                air_date: None,
                duration_seconds: Some(1440),
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: Some("12".to_string()),
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: None,
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: chrono::Utc::now(),
            })
            .await
            .expect("create episode");

        let season_dir = media_root.path().join(name).join("Season 01");
        std::fs::create_dir_all(&season_dir).expect("create season dir");
        set_title_folder_path(&ctx, &title.id, season_dir.parent().expect("title folder")).await;
        let file_path = season_dir.join(format!("[SubsPlease] {name} - 03 (1080p).mkv"));
        std::fs::write(&file_path, b"anime-preview").expect("write preview file");

        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string_lossy().to_string(),
                size_bytes: 2048,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("insert media file");
        ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
            .await
            .expect("link file to episode");

        expected.push(title.id.clone());
    }

    // Per-title previews are the oracle: batching may not change a single plan.
    let mut per_title = Vec::new();
    for title_id in &expected {
        let body = gql(
            &ctx,
            r#"
            query($input: MediaRenamePreviewInput!) {
              mediaRenamePreview(input: $input) {
                titleId
                fingerprint
                total
                renamable
                items { currentPath proposedPath }
              }
            }
            "#,
            json!({ "input": { "facet": "ANIME", "titleId": title_id, "dryRun": true } }),
        )
        .await;
        assert_no_errors(&body);
        per_title.push(body["data"]["mediaRenamePreview"].clone());
    }

    let bulk_body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewBulkInput!) {
          mediaRenamePreviewBulk(input: $input) {
            titleId
            fingerprint
            total
            renamable
            items { currentPath proposedPath }
          }
        }
        "#,
        json!({ "input": { "facet": "ANIME", "titleIds": expected } }),
    )
    .await;
    assert_no_errors(&bulk_body);
    let bulk = bulk_body["data"]["mediaRenamePreviewBulk"]
        .as_array()
        .expect("bulk plans");
    assert_eq!(bulk.len(), per_title.len());
    for (index, plan) in bulk.iter().enumerate() {
        assert_eq!(plan, &per_title[index], "plan {index} should match");
    }

    // The sampling budget spans the batch instead of applying per title.
    let sampled_body = gql(
        &ctx,
        r#"
        query($input: MediaRenamePreviewBulkInput!) {
          mediaRenamePreviewBulk(input: $input) {
            titleId
            fingerprint
            renamable
            items { currentPath }
          }
        }
        "#,
        json!({
            "input": {
                "facet": "ANIME",
                "titleIds": expected,
                "renamableOnly": true,
                "maxItems": 1
            }
        }),
    )
    .await;
    assert_no_errors(&sampled_body);
    let sampled = sampled_body["data"]["mediaRenamePreviewBulk"]
        .as_array()
        .expect("sampled plans");
    assert_eq!(sampled.len(), 2);
    assert_eq!(sampled[0]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(sampled[1]["items"].as_array().map(Vec::len), Some(0));
    for (index, plan) in sampled.iter().enumerate() {
        assert_eq!(plan["renamable"].as_i64(), Some(1));
        assert_eq!(plan["fingerprint"], per_title[index]["fingerprint"]);
    }
}

// ── #224: rename stays inside the root the files are actually under ───────

/// Configure `paths` as the facet library's roots (first one default) and hand
/// back their allocated ids in the same order.
async fn configure_library_roots(
    ctx: &TestContext,
    facet: MediaFacet,
    paths: &[&std::path::Path],
) -> Vec<String> {
    let library_id = scryer_domain::default_library_id_for_facet(&facet);
    let library = ctx
        .libraries
        .get_by_id(&library_id)
        .await
        .expect("lookup default library")
        .expect("default library exists");
    let drafts = paths
        .iter()
        .enumerate()
        .map(|(index, path)| LibraryRootDraft {
            id: None,
            path: path.to_string_lossy().to_string(),
            is_default: index == 0,
        })
        .collect::<Vec<_>>();
    let updated = ctx
        .libraries
        .update(&library_id, library.name, library.slug, drafts)
        .await
        .expect("configure library roots");
    paths
        .iter()
        .map(|path| {
            let wanted = path.to_string_lossy().to_string();
            updated
                .roots
                .iter()
                .find(|root| root.path == wanted)
                .map(|root| root.id.clone())
                .expect("configured root should be readable back")
        })
        .collect()
}

async fn seed_movie_file(
    ctx: &TestContext,
    title: &Title,
    source_path: &std::path::Path,
) -> String {
    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(source_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create movie collection");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: source_path.to_string_lossy().to_string(),
            size_bytes: 8192,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert movie media file")
}

/// A title the scan left on the library default root while its folder lives
/// under the second root must be renamed *inside* that second root. Before
/// #224 the plan proposed a path under the default root, i.e. a silent
/// cross-root move performed by a rename.
#[tokio::test]
async fn rename_preview_plans_inside_the_root_holding_the_files_not_the_recorded_root() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });

    let roots = tempfile::tempdir().expect("roots tempdir");
    let default_root = roots.path().join("movies-default");
    let second_root = roots.path().join("movies-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    std::fs::create_dir_all(&second_root).expect("create second root");
    let root_ids =
        configure_library_roots(&ctx, MediaFacet::Movie, &[&default_root, &second_root]).await;

    let title = create_catalog_title(
        &ctx,
        "Harbor Kestrels",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94101".to_string())],
        vec![],
        true,
    )
    .await;
    assert_eq!(title.root_folder_id, root_ids[0]);

    let movie_dir = second_root.join("Harbor Kestrels");
    std::fs::create_dir_all(&movie_dir).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &movie_dir).await;
    let source_path = movie_dir.join("Harbor.Kestrels.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"harbor-kestrels").expect("write movie file");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 1);
    let proposed = preview.items[0]
        .proposed_path
        .as_deref()
        .expect("proposed path");
    assert!(
        proposed.starts_with(second_root.to_string_lossy().as_ref() as &str),
        "a rename must stay inside the root holding the files, got {proposed}"
    );
    assert!(
        !proposed.starts_with(default_root.to_string_lossy().as_ref() as &str),
        "a rename must never propose a cross-root move"
    );

    // Applying brings the recorded root id in line with where the files are.
    ctx.app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    let updated = ctx
        .titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title");
    assert_eq!(updated.root_folder_id, root_ids[1]);
}

/// Two titles whose names render to the same folder must not both be renamed
/// into it: each would then read the other's file as its own.
#[tokio::test]
async fn apply_media_rename_refuses_two_titles_planned_into_one_folder() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });

    let roots = tempfile::tempdir().expect("roots tempdir");
    let movie_root = roots.path().join("movies");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    configure_library_roots(&ctx, MediaFacet::Movie, &[&movie_root]).await;

    let mut seeded = Vec::new();
    for (folder_name, tvdb_id) in [("Twin Harbor A", "94111"), ("Twin Harbor B", "94112")] {
        let title = create_catalog_title(
            &ctx,
            "Twin Harbor",
            MediaFacet::Movie,
            vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
            vec![],
            true,
        )
        .await;
        let folder = movie_root.join(folder_name);
        std::fs::create_dir_all(&folder).expect("create movie dir");
        set_title_folder_path(&ctx, &title.id, &folder).await;
        let source = folder.join(format!("Twin.Harbor.{tvdb_id}.1080p.WEB-DL.mkv"));
        std::fs::write(&source, tvdb_id.as_bytes()).expect("write movie file");
        seed_movie_file(&ctx, &title, &source).await;
        seeded.push((title, folder, source));
    }

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let error = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect_err("a plan sharing one folder between titles is refused");
    assert_matches!(
        error,
        scryer_application::AppError::Validation(_)
            | scryer_application::AppError::ValidationRefused { .. },
        "unexpected error: {error}"
    );

    for (title, folder, source) in &seeded {
        assert!(source.exists(), "{} was not moved", source.display());
        let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
        assert_eq!(stored.folder_path.as_deref(), folder.to_str());
    }
    assert!(!movie_root.join("Twin Harbor (2024)").exists());
}

/// A movie seeded in a folder of its own under `movie_root`, then renamed into
/// its planned folder so a later plan has nothing to move for it. Returns the
/// title, its planned folder and its file there.
async fn seed_movie_renamed_into_place(
    ctx: &TestContext,
    actor: &scryer_domain::User,
    movie_root: &std::path::Path,
    name: &str,
    tvdb_id: &str,
) -> (Title, std::path::PathBuf, std::path::PathBuf) {
    let (title, source) = seed_movie_in_folder(ctx, movie_root, name, tvdb_id).await;
    let preview = ctx
        .app
        .preview_rename_for_title(actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview first rename");
    let result = ctx
        .app
        .apply_rename_for_title(actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply first rename");
    assert_eq!((result.applied, result.failed), (1, 0));
    let planned = movie_root.join(format!("{name} (2024)"));
    let mut files = std::fs::read_dir(&planned)
        .expect("read planned folder")
        .map(|entry| entry.expect("dir entry").path())
        .collect::<Vec<_>>();
    assert_eq!(files.len(), 1, "{source:?} moved into {planned:?}");
    let title = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(title.folder_path.as_deref(), planned.to_str());
    (title, planned, files.remove(0))
}

/// A movie with one file in `movie_root/<name> source`, which a rename moves.
async fn seed_movie_in_folder(
    ctx: &TestContext,
    movie_root: &std::path::Path,
    name: &str,
    tvdb_id: &str,
) -> (Title, std::path::PathBuf) {
    let title = create_catalog_title(
        ctx,
        name,
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
        vec![],
        true,
    )
    .await;
    let folder = movie_root.join(format!("{name} source"));
    std::fs::create_dir_all(&folder).expect("create movie dir");
    set_title_folder_path(ctx, &title.id, &folder).await;
    let source = folder.join(format!(
        "{}.{tvdb_id}.1080p.WEB-DL.mkv",
        name.replace(' ', ".")
    ));
    std::fs::write(&source, tvdb_id.as_bytes()).expect("write movie file");
    seed_movie_file(ctx, &title, &source).await;
    (title, source)
}

/// A rename may not put a title's files in the folder another title is
/// recorded at, even when that other title has nothing to move.
#[tokio::test]
async fn apply_media_rename_refuses_a_move_into_another_titles_recorded_folder() {
    assert_move_beside_an_untouched_titles_record_is_refused("", RenameScope::Facet).await;
}

/// Nor may it make a folder around the one another title is recorded at.
#[tokio::test]
async fn apply_media_rename_refuses_a_move_around_another_titles_recorded_folder() {
    assert_move_beside_an_untouched_titles_record_is_refused("Inner Cut", RenameScope::Facet).await;
}

/// A rename of the moving title alone is held to the same rule: the other
/// title's folder is judged even though it is not part of the plan.
#[tokio::test]
async fn a_single_title_rename_refuses_a_move_around_another_titles_recorded_folder() {
    assert_move_beside_an_untouched_titles_record_is_refused("Inner Cut", RenameScope::Title).await;
}

/// Whether a test renames the whole facet or only the moving title.
#[derive(Clone, Copy)]
enum RenameScope {
    Facet,
    Title,
}

/// An untouched title recorded at `Birch Quay (2024)/<inside>` (that folder
/// itself when `inside` is empty), and a second title planned into
/// `Birch Quay (2024)`: the rename is refused and nothing moves.
async fn assert_move_beside_an_untouched_titles_record_is_refused(
    inside: &str,
    scope: RenameScope,
) {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let roots = tempfile::tempdir().expect("roots tempdir");
    let movie_root = roots.path().join("movies");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    configure_library_roots(&ctx, MediaFacet::Movie, &[&movie_root]).await;
    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");

    let (idle, idle_folder, idle_file) =
        seed_movie_renamed_into_place(&ctx, &actor, &movie_root, "Amber Quay", "94113").await;
    // The untouched title is recorded at the folder the other one is planned
    // into, while its own file already sits where its plan wants it.
    let planned = movie_root.join("Birch Quay (2024)");
    let taken = if inside.is_empty() {
        planned.clone()
    } else {
        planned.join(inside)
    };
    set_title_folder_path(&ctx, &idle.id, &taken).await;
    let (moving, source) = seed_movie_in_folder(&ctx, &movie_root, "Birch Quay", "94114").await;

    let preview = match scope {
        RenameScope::Facet => {
            ctx.app
                .preview_rename_for_facet(&actor, MediaFacet::Movie)
                .await
        }
        RenameScope::Title => {
            ctx.app
                .preview_rename_for_title(&actor, &moving.id, MediaFacet::Movie)
                .await
        }
    }
    .expect("preview rename plan");
    assert_eq!(
        preview.renamable, 1,
        "only one title moves: {:?}",
        preview.items
    );
    let applied = match scope {
        RenameScope::Facet => {
            ctx.app
                .apply_rename_for_facet(&actor, MediaFacet::Movie, &preview.fingerprint)
                .await
        }
        RenameScope::Title => {
            ctx.app
                .apply_rename_for_title(&actor, &moving.id, MediaFacet::Movie, &preview.fingerprint)
                .await
        }
    };
    let error = applied.expect_err("a move into another title's folder is refused");
    assert_matches!(
        error,
        scryer_application::AppError::Validation(_)
            | scryer_application::AppError::ValidationRefused { .. },
        "unexpected error: {error}"
    );

    assert!(source.exists(), "the moving title's file stays put");
    let stored = ctx.titles.get_by_id(&moving.id).await.unwrap().unwrap();
    assert_eq!(
        stored.folder_path.as_deref(),
        source.parent().unwrap().to_str()
    );
    let stored_idle = ctx.titles.get_by_id(&idle.id).await.unwrap().unwrap();
    assert_eq!(stored_idle.folder_path.as_deref(), taken.to_str());
    assert!(idle_file.starts_with(&idle_folder) && idle_file.exists());
    assert!(!planned.exists());
}

/// An untouched title recorded at the library root has no title folder to
/// collide with; every title folder sits under the root, so counting it would
/// refuse every rename in the library.
#[tokio::test]
async fn an_untouched_title_recorded_at_the_library_root_does_not_block_a_rename() {
    assert_root_level_record_does_not_block_a_rename(false).await;
}

#[tokio::test]
async fn an_untouched_title_recorded_above_the_library_root_does_not_block_a_rename() {
    assert_root_level_record_does_not_block_a_rename(true).await;
}

async fn assert_root_level_record_does_not_block_a_rename(record_at_parent: bool) {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let roots = tempfile::tempdir().expect("roots tempdir");
    let movie_root = roots.path().join("movies");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    configure_library_roots(&ctx, MediaFacet::Movie, &[&movie_root]).await;
    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");

    let (idle, _, idle_file) =
        seed_movie_renamed_into_place(&ctx, &actor, &movie_root, "Amber Quay", "94118").await;
    let invalid_folder = if record_at_parent {
        roots.path()
    } else {
        movie_root.as_path()
    };
    seed_unchecked_title_folder_path(&ctx, &idle.id, invalid_folder).await;
    let (moving, source) = seed_movie_in_folder(&ctx, &movie_root, "Birch Quay", "94119").await;

    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(
        preview.renamable, 1,
        "only one title moves: {:?}",
        preview.items
    );
    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("the rename is not held back");
    assert_eq!((result.applied, result.failed), (1, 0));
    let stored = ctx.titles.get_by_id(&moving.id).await.unwrap().unwrap();
    assert_eq!(
        stored.folder_path.as_deref(),
        movie_root.join("Birch Quay (2024)").to_str()
    );
    assert!(!source.exists());
    assert!(idle_file.exists());
}

/// Files under no configured root are a Change Folder / root move, not a
/// rename into the library default root.
#[tokio::test]
async fn rename_preview_skips_a_title_whose_files_are_under_no_configured_root() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });

    let roots = tempfile::tempdir().expect("roots tempdir");
    let default_root = roots.path().join("movies-default");
    std::fs::create_dir_all(&default_root).expect("create default root");
    configure_library_roots(&ctx, MediaFacet::Movie, &[&default_root]).await;

    let title = create_catalog_title(
        &ctx,
        "Cobalt Meridian",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94102".to_string())],
        vec![],
        true,
    )
    .await;

    let stray_dir = roots.path().join("unconfigured").join("Cobalt Meridian");
    std::fs::create_dir_all(&stray_dir).expect("create stray dir");
    set_title_folder_path(&ctx, &title.id, &stray_dir).await;
    let source_path = stray_dir.join("Cobalt.Meridian.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"cobalt-meridian").expect("write movie file");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 0);
    assert_eq!(preview.items.len(), 1);
    assert_eq!(
        preview.items[0].reason_code.code(),
        "title_outside_library_roots"
    );
    assert!(preview.items[0].proposed_path.is_none());
    assert!(std::fs::metadata(&source_path).is_ok(), "nothing moved");
}

/// The defensive backstop: a title whose recorded folder and whose file sit
/// under *different* roots would otherwise produce a destination outside the
/// source's root. Such an item is refused, never executed.
#[tokio::test]
async fn rename_preview_refuses_an_item_whose_destination_leaves_its_source_root() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });

    let roots = tempfile::tempdir().expect("roots tempdir");
    let default_root = roots.path().join("movies-default");
    let second_root = roots.path().join("movies-second");
    std::fs::create_dir_all(&default_root).expect("create default root");
    std::fs::create_dir_all(&second_root).expect("create second root");
    configure_library_roots(&ctx, MediaFacet::Movie, &[&default_root, &second_root]).await;

    let title = create_catalog_title(
        &ctx,
        "Lantern Drift",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94103".to_string())],
        vec![],
        true,
    )
    .await;

    // The folder says root two; the file is still sitting in root one.
    let folder_dir = second_root.join("Lantern Drift");
    std::fs::create_dir_all(&folder_dir).expect("create folder dir");
    set_title_folder_path(&ctx, &title.id, &folder_dir).await;
    let stranded_dir = default_root.join("Lantern Drift");
    std::fs::create_dir_all(&stranded_dir).expect("create stranded dir");
    let source_path = stranded_dir.join("Lantern.Drift.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"lantern-drift").expect("write movie file");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 0);
    assert_eq!(
        preview.items[0].reason_code.code(),
        "cross_root_rename_refused"
    );

    ctx.app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert!(
        std::fs::metadata(&source_path).is_ok(),
        "a refused cross-root item is never executed"
    );
}

/// A folder-renaming plan takes the file's sidecars with it and leaves no husk
/// behind: the `.hi.srt` keeps its language/hearing-impaired suffix on the new
/// stem, `movie.nfo` follows the folder, and the emptied folder is removed.
#[tokio::test]
async fn apply_media_rename_moves_companions_and_removes_the_emptied_folder() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Tidewater Signals",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94104".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Tidewater Signals");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Tidewater.Signals.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    std::fs::write(&source_path, b"tidewater-signals").expect("write movie file");
    std::fs::write(old_dir.join(format!("{source_stem}.hi.srt")), b"subs").expect("write srt");
    std::fs::write(old_dir.join(format!("{source_stem}.nfo")), b"nfo").expect("write file nfo");
    std::fs::write(old_dir.join("movie.nfo"), b"folder-nfo").expect("write folder nfo");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(
        preview
            .items
            .iter()
            .filter(|item| item.companion_of.is_some())
            .count(),
        3,
        "the stem-matched srt and nfo plus the folder nfo follow the media file"
    );
    assert_eq!(preview.renamable, 4);

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 4);
    assert_eq!(result.failed, 0);

    let new_dir = media_root.path().join("Tidewater Signals (2024)");
    let new_stem = "Tidewater Signals (2024) - 1080p";
    assert!(new_dir.join(format!("{new_stem}.mkv")).is_file());
    assert!(
        new_dir.join(format!("{new_stem}.hi.srt")).is_file(),
        "the external subtitle keeps its suffix on the new stem"
    );
    assert!(new_dir.join(format!("{new_stem}.nfo")).is_file());
    assert!(new_dir.join("movie.nfo").is_file());

    // Everything the title owned moved, so no husk is left behind.
    assert!(
        !old_dir.exists(),
        "the emptied source folder must be removed"
    );
    let mut moved = std::fs::read_dir(&new_dir)
        .expect("read new dir")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .to_string()
        })
        .collect::<Vec<_>>();
    moved.sort();
    assert_eq!(
        moved,
        vec![
            format!("{new_stem}.hi.srt"),
            format!("{new_stem}.mkv"),
            format!("{new_stem}.nfo"),
            "movie.nfo".to_string(),
        ]
    );
}

/// Make every write of `title_id`'s recorded folder fail.
async fn fail_title_folder_record(ctx: &TestContext, title_id: &str) {
    // DDL takes no bind parameters; the id is one this test generated.
    assert!(
        title_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-'),
        "unexpected title id {title_id}"
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE TRIGGER reject_folder_record_{} BEFORE UPDATE OF folder_path ON titles WHEN OLD.id = '{title_id}' BEGIN SELECT RAISE(ABORT, 'fixture folder record failure'); END",
        title_id.replace('-', "_")
    )))
    .execute(ctx.db.pool())
    .await
    .unwrap();
}

/// A movie title in its own folder under `media_root`, with a media file, an
/// external subtitle and a folder `.nfo`. Returns the title, its folder and
/// each file's bytes keyed by name.
async fn seed_movie_with_companions(
    ctx: &TestContext,
    media_root: &std::path::Path,
    name: &str,
    tvdb_id: &str,
) -> (Title, std::path::PathBuf, Vec<(String, Vec<u8>)>) {
    let title = create_catalog_title(
        ctx,
        name,
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())],
        vec![],
        true,
    )
    .await;
    let folder = media_root.join(name);
    std::fs::create_dir_all(&folder).expect("create movie dir");
    set_title_folder_path(ctx, &title.id, &folder).await;
    let stem = format!("{}.2024.1080p.WEB-DL", name.replace(' ', "."));
    let files = vec![
        (format!("{stem}.mkv"), format!("{name} video").into_bytes()),
        (
            format!("{stem}.en.srt"),
            format!("{name} subs").into_bytes(),
        ),
        ("movie.nfo".to_string(), format!("{name} nfo").into_bytes()),
    ];
    for (file_name, bytes) in &files {
        std::fs::write(folder.join(file_name), bytes).expect("write movie fixture file");
    }
    seed_movie_file(ctx, &title, &folder.join(&files[0].0)).await;
    (title, folder, files)
}

fn sorted_file_bytes(folder: &std::path::Path) -> Vec<Vec<u8>> {
    let mut bytes = std::fs::read_dir(folder)
        .expect("read folder")
        .map(|entry| std::fs::read(entry.expect("dir entry").path()).expect("read file"))
        .collect::<Vec<_>>();
    bytes.sort();
    bytes
}

/// When the new folder cannot be recorded, the title still records its old
/// folder. Reporting the move as applied, or removing that folder because the
/// files left it, would leave the record pointing at nothing.
#[tokio::test]
async fn a_rename_whose_folder_cannot_be_recorded_fails_and_keeps_both_folders() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let (title, old_dir, files) =
        seed_movie_with_companions(&ctx, media_root.path(), "Ledger Finch", "94121").await;
    fail_title_folder_record(&ctx, &title.id).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 3);
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!((result.applied, result.failed), (0, 3));
    assert!(
        result
            .items
            .iter()
            .all(|item| item.reason_code.code() == "folder_record_failed"),
        "every item of the title is reported failed: {:?}",
        result.items
    );
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path.as_deref(), old_dir.to_str());
    assert!(old_dir.is_dir(), "the recorded folder is kept");
    let new_dir = media_root.path().join("Ledger Finch (2024)");
    let mut expected = files
        .into_iter()
        .map(|(_, bytes)| bytes)
        .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(
        sorted_file_bytes(&new_dir),
        expected,
        "every file is intact in the new folder"
    );
}

/// One title's failed folder record keeps only that title's folders; another
/// title in the same rename is recorded and cleaned up as usual.
#[tokio::test]
async fn a_failed_folder_record_does_not_hold_back_another_titles_cleanup() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let (failing, failing_old, failing_files) =
        seed_movie_with_companions(&ctx, media_root.path(), "Ledger Finch", "94122").await;
    let (sibling, sibling_old, sibling_files) =
        seed_movie_with_companions(&ctx, media_root.path(), "Copper Wren", "94123").await;
    fail_title_folder_record(&ctx, &failing.id).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 6);
    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed), (3, 3));

    let failing_new = media_root.path().join("Ledger Finch (2024)");
    let sibling_new = media_root.path().join("Copper Wren (2024)");
    let stored_failing = ctx.titles.get_by_id(&failing.id).await.unwrap().unwrap();
    assert_eq!(stored_failing.folder_path.as_deref(), failing_old.to_str());
    assert!(
        failing_old.is_dir(),
        "the failing title's recorded folder is kept"
    );
    let stored_sibling = ctx.titles.get_by_id(&sibling.id).await.unwrap().unwrap();
    assert_eq!(stored_sibling.folder_path.as_deref(), sibling_new.to_str());
    assert!(
        !sibling_old.exists(),
        "the sibling's emptied folder is removed as usual"
    );
    for (folder, files) in [(failing_new, failing_files), (sibling_new, sibling_files)] {
        let mut expected = files
            .into_iter()
            .map(|(_, bytes)| bytes)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(sorted_file_bytes(&folder), expected);
    }
}

/// A movie whose files already sit at their planned names inside its planned
/// folder, renamed there by a first apply. Returns the actor, the title, the
/// planned folder and each file's bytes.
async fn seed_movie_already_in_its_planned_folder(
    ctx: &mut TestContext,
    media_root: &std::path::Path,
    name: &str,
    tvdb_id: &str,
) -> (scryer_domain::User, Title, std::path::PathBuf, Vec<Vec<u8>>) {
    seed_typed_settings_definitions(ctx).await;
    set_folder_template(ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    configure_default_library_root(ctx, MediaFacet::Movie, media_root).await;
    let (title, _, files) = seed_movie_with_companions(ctx, media_root, name, tvdb_id).await;
    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview first rename");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply first rename");
    assert_eq!((result.applied, result.failed), (3, 0));
    let planned = media_root.join(format!("{name} (2024)"));
    let mut bytes = files
        .into_iter()
        .map(|(_, bytes)| bytes)
        .collect::<Vec<_>>();
    bytes.sort();
    assert_eq!(sorted_file_bytes(&planned), bytes);
    let title = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    (actor, title, planned, bytes)
}

/// A rename with nothing to move still repairs a record that names the library
/// root when every one of the title's media files is inside the planned folder.
#[tokio::test]
async fn an_all_noop_rename_repairs_a_title_recorded_at_the_library_root() {
    let mut ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let (actor, title, planned, bytes) = seed_movie_already_in_its_planned_folder(
        &mut ctx,
        media_root.path(),
        "Slate Heron",
        "94131",
    )
    .await;
    seed_unchecked_title_folder_path(&ctx, &title.id, media_root.path()).await;

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 0, "nothing moves: {:?}", preview.items);
    assert_eq!(preview.folder_repairs.len(), 1);
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!((result.applied, result.failed), (0, 0));
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path.as_deref(), planned.to_str());
    assert_eq!(sorted_file_bytes(&planned), bytes, "no file moved");
}

/// Half the title's media outside the planned folder means the planned folder
/// is not where the title lives, so the record is left for a scan to settle.
#[tokio::test]
async fn an_all_noop_rename_leaves_a_root_record_when_the_media_is_split() {
    let mut ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let (actor, title, planned, bytes) = seed_movie_already_in_its_planned_folder(
        &mut ctx,
        media_root.path(),
        "Slate Heron",
        "94132",
    )
    .await;
    let stray_dir = media_root.path().join("Stray Cut");
    std::fs::create_dir_all(&stray_dir).expect("create stray dir");
    let stray = stray_dir.join("Stray.Cut.2024.720p.mkv");
    std::fs::write(&stray, b"stray video").expect("write stray file");
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: stray.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("720p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert stray media file");
    seed_unchecked_title_folder_path(&ctx, &title.id, media_root.path()).await;

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 0, "nothing moves: {:?}", preview.items);
    assert!(preview.folder_repairs.is_empty());
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!((result.applied, result.failed), (0, 0));
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path.as_deref(), media_root.path().to_str());
    assert_eq!(sorted_file_bytes(&planned), bytes);
    assert_eq!(std::fs::read(&stray).unwrap(), b"stray video");
}

/// A record that already is the planned folder plans no repair and stays as
/// it is.
#[tokio::test]
async fn an_all_noop_rename_leaves_a_healthy_record_alone() {
    let mut ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let (actor, title, planned, bytes) = seed_movie_already_in_its_planned_folder(
        &mut ctx,
        media_root.path(),
        "Slate Heron",
        "94133",
    )
    .await;
    assert_eq!(title.folder_path.as_deref(), planned.to_str());

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 0, "nothing moves: {:?}", preview.items);
    assert!(preview.folder_repairs.is_empty());
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!((result.applied, result.failed), (0, 0));
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path, title.folder_path);
    assert_eq!(sorted_file_bytes(&planned), bytes);
}

/// A scan detaches every row outside the recorded folder, whatever its role.
/// An extra copy in a sibling folder therefore rules the repair out: recording
/// the planned folder would cost that copy its row on the next scan.
#[tokio::test]
async fn an_all_noop_rename_leaves_a_root_record_when_an_extra_copy_is_elsewhere() {
    let mut ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let (actor, title, planned, bytes) = seed_movie_already_in_its_planned_folder(
        &mut ctx,
        media_root.path(),
        "Slate Heron",
        "94134",
    )
    .await;
    let extra_dir = media_root.path().join("Slate Heron extra");
    std::fs::create_dir_all(&extra_dir).expect("create extra dir");
    let extra = extra_dir.join("Slate.Heron.2024.2160p.mkv");
    std::fs::write(&extra, b"extra copy").expect("write extra copy");
    let extra_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: extra.to_string_lossy().to_string(),
            size_bytes: 4096,
            quality_label: Some("2160p".to_string()),
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .expect("insert extra copy");
    seed_unchecked_title_folder_path(&ctx, &title.id, media_root.path()).await;
    let rows_before = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(rows_before.len(), 2);

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert!(preview.folder_repairs.is_empty());
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed), (0, 0));
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path.as_deref(), media_root.path().to_str());

    // A scan of a title still recorded at the root is refused; either way it
    // must leave both rows in place.
    let _ = ctx.app.scan_title_library(&actor, &title.id).await;
    let mut rows_after = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .into_iter()
        .map(|file| file.id)
        .collect::<Vec<_>>();
    rows_after.sort();
    rows_after.dedup();
    let mut expected = rows_before
        .into_iter()
        .map(|file| file.id)
        .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(rows_after, expected);
    assert!(rows_after.contains(&extra_id));
    assert_eq!(sorted_file_bytes(&planned), bytes);
    assert_eq!(std::fs::read(&extra).unwrap(), b"extra copy");
}

/// A collection whose path is outside the planned folder would be deleted by
/// the next scan just the same, so it rules the repair out too.
#[tokio::test]
async fn an_all_noop_rename_leaves_a_root_record_when_a_collection_is_elsewhere() {
    let mut ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let (actor, title, _, _) = seed_movie_already_in_its_planned_folder(
        &mut ctx,
        media_root.path(),
        "Slate Heron",
        "94135",
    )
    .await;
    let elsewhere = media_root
        .path()
        .join("Slate Heron extra")
        .join("Slate.Heron.2024.2160p.mkv");
    ctx.shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: scryer_domain::CollectionType::Movie,
            collection_index: "2".to_string(),
            label: Some("2160p".to_string()),
            ordered_path: Some(elsewhere.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        })
        .await
        .expect("create collection elsewhere");
    seed_unchecked_title_folder_path(&ctx, &title.id, media_root.path()).await;

    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert!(preview.folder_repairs.is_empty());
    ctx.app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    let stored = ctx.titles.get_by_id(&title.id).await.unwrap().unwrap();
    assert_eq!(stored.folder_path.as_deref(), media_root.path().to_str());
}

/// A rename that moves a sidecar has to move its row with it. The companion
/// item carries no database identity, so before #226 the file landed under
/// its new name while `subtitle_downloads` kept the old path: the title listed
/// a subtitle that no longer existed, and no refresh could correct it.
///
/// The row is a *downloaded* subtitle on purpose. It must be re-pointed in
/// place — same id, provider, score and sync state — not deleted and
/// rediscovered as an anonymous sidecar.
#[tokio::test]
async fn apply_media_rename_repoints_external_subtitle_rows_at_the_moved_sidecar() {
    use scryer_application::SubtitleDownloadRepository;
    use scryer_domain::{ExternalSubtitleSourceKind, SubtitleDownload};

    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Lanternfall Harbor",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94117".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Lanternfall Harbor");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Lanternfall.Harbor.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    let old_subtitle = old_dir.join(format!("{source_stem}.hi.srt"));
    std::fs::write(&source_path, b"lanternfall-harbor").expect("write movie file");
    std::fs::write(&old_subtitle, b"subs").expect("write srt");
    let media_file_id = seed_movie_file(&ctx, &title, &source_path).await;

    ctx.library_state
        .subtitle_downloads
        .insert(&SubtitleDownload {
            id: "subtitle-lanternfall".to_string(),
            media_file_id: media_file_id.clone(),
            title_id: title.id.clone(),
            episode_id: None,
            source_kind: ExternalSubtitleSourceKind::Downloaded,
            language: "eng".to_string(),
            provider: Some("synthetic-provider".to_string()),
            provider_file_id: Some("synthetic-file-1".to_string()),
            file_path: old_subtitle.to_string_lossy().to_string(),
            score: Some(97),
            hearing_impaired: true,
            forced: false,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: Some(format!("{source_stem}.hi")),
            synced: true,
            downloaded_at: "2026-09-01T00:00:00Z".to_string(),
        })
        .await
        .expect("seed downloaded subtitle");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.failed, 0);

    let new_subtitle = media_root
        .path()
        .join("Lanternfall Harbor (2024)")
        .join("Lanternfall Harbor (2024) - 1080p.hi.srt");
    assert!(new_subtitle.is_file(), "the sidecar moved on disk");
    assert!(!old_subtitle.exists());

    let rows = ctx
        .library_state
        .subtitle_downloads
        .list_for_title(&title.id)
        .await
        .expect("list subtitles");
    assert_eq!(rows.len(), 1, "re-pointed, never duplicated: {rows:?}");
    let row = &rows[0];
    assert_eq!(row.id, "subtitle-lanternfall", "rewritten in place");
    assert_eq!(
        std::path::PathBuf::from(&row.file_path),
        new_subtitle,
        "the row follows the file"
    );
    assert_eq!(row.source_kind, ExternalSubtitleSourceKind::Downloaded);
    assert_eq!(row.provider.as_deref(), Some("synthetic-provider"));
    assert_eq!(row.score, Some(97));
    assert!(row.synced, "sync state survives the rename");
    assert!(row.hearing_impaired);
}

/// Extras that are not stem-matched companions are a folder move, not a
/// rename: they stay put, and the folder that still holds them survives.
#[tokio::test]
async fn apply_media_rename_leaves_unrelated_extras_and_their_folder_alone() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Wrenfield Passage",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94106".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Wrenfield Passage");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_path = old_dir.join("Wrenfield.Passage.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"wrenfield-passage").expect("write movie file");
    std::fs::write(old_dir.join("unrelated-extra.mkv"), b"extra").expect("write extra");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 1, "the extra is never planned");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 1);

    assert!(old_dir.join("unrelated-extra.mkv").is_file());
    assert!(
        old_dir.is_dir(),
        "a folder that still holds files is never removed"
    );
}

/// A companion whose destination is already taken fails on its own; the media
/// file still moves.
#[tokio::test]
async fn apply_media_rename_skips_an_occupied_companion_target_without_blocking_the_media_move() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Seagrass Ledger",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94105".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Seagrass Ledger");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Seagrass.Ledger.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    std::fs::write(&source_path, b"seagrass-ledger").expect("write movie file");
    std::fs::write(old_dir.join(format!("{source_stem}.hi.srt")), b"subs").expect("write srt");
    seed_movie_file(&ctx, &title, &source_path).await;

    // Squat the companion's destination with a different file.
    let new_dir = media_root.path().join("Seagrass Ledger (2024)");
    std::fs::create_dir_all(&new_dir).expect("create new movie dir");
    let occupied = new_dir.join("Seagrass Ledger (2024) - 1080p.hi.srt");
    std::fs::write(&occupied, b"someone-elses-subs").expect("write occupied companion");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!(result.applied, 1, "the media file still moves");
    assert_eq!(result.failed, 1);
    let companion = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".hi.srt"))
        .expect("companion item");
    assert_eq!(companion.reason_code.code(), "target_exists");
    assert_eq!(
        std::fs::read(&occupied).expect("occupied companion intact"),
        b"someone-elses-subs"
    );
    assert!(new_dir.join("Seagrass Ledger (2024) - 1080p.mkv").is_file());
    let updated_file_path = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files")
        .into_iter()
        .map(|file| file.file_path)
        .collect::<Vec<_>>();
    assert_eq!(
        updated_file_path,
        vec![
            new_dir
                .join("Seagrass Ledger (2024) - 1080p.mkv")
                .to_string_lossy()
                .to_string()
        ]
    );
}

/// A companion must never outlive its media file's failure. When the primary's
/// destination is occupied the media file stays put, so the sidecars must stay
/// with it rather than moving to a folder with no video in it.
#[tokio::test]
async fn apply_media_rename_leaves_companions_behind_when_the_primary_cannot_move() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Marrowgate Hollow",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94107".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Marrowgate Hollow");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Marrowgate.Hollow.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    let source_srt = old_dir.join(format!("{source_stem}.hi.srt"));
    let source_nfo = old_dir.join(format!("{source_stem}.nfo"));
    std::fs::write(&source_path, b"marrowgate-hollow").expect("write movie file");
    std::fs::write(&source_srt, b"subs").expect("write srt");
    std::fs::write(&source_nfo, b"nfo").expect("write nfo");
    seed_movie_file(&ctx, &title, &source_path).await;

    // Squat the *media file's* destination so its move fails.
    let new_dir = media_root.path().join("Marrowgate Hollow (2024)");
    std::fs::create_dir_all(&new_dir).expect("create new movie dir");
    let occupied = new_dir.join("Marrowgate Hollow (2024) - 1080p.mkv");
    std::fs::write(&occupied, b"someone-elses-movie").expect("write occupied media target");

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!(result.applied, 0, "the media file could not move");
    assert_eq!(result.failed, 1);
    assert_eq!(result.skipped, 2, "both companions stood down");
    let primary = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".mkv"))
        .expect("primary item");
    assert_eq!(primary.reason_code.code(), "target_exists");
    for companion in result
        .items
        .iter()
        .filter(|item| !item.current_path.ends_with(".mkv"))
    {
        assert_eq!(companion.status.as_str(), "skipped");
        assert_eq!(
            companion.reason_code.code(),
            "companion_primary_not_applied"
        );
    }

    assert!(source_path.is_file(), "the media file stayed put");
    assert!(source_srt.is_file(), "the subtitle stayed with its video");
    assert!(source_nfo.is_file(), "the sidecar stayed with its video");
    assert!(old_dir.is_dir(), "nothing emptied the source folder");
    assert_eq!(
        std::fs::read(&occupied).expect("occupied target intact"),
        b"someone-elses-movie"
    );
}

/// When the media file's move is rolled back because its database update
/// failed, the companions that already moved come back with it.
#[tokio::test]
async fn apply_media_rename_rolls_companions_back_with_their_primary_on_a_db_failure() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Pellucid Quarry",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94108".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Pellucid Quarry");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Pellucid.Quarry.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    let source_srt = old_dir.join(format!("{source_stem}.hi.srt"));
    let source_nfo = old_dir.join(format!("{source_stem}.nfo"));
    std::fs::write(&source_path, b"pellucid-quarry").expect("write movie file");
    std::fs::write(&source_srt, b"subs").expect("write srt");
    std::fs::write(&source_nfo, b"nfo").expect("write nfo");
    let file_id = seed_movie_file(&ctx, &title, &source_path).await;

    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
            .with_media_files(std::sync::Arc::new(FailingMediaFileRepo {
                inner: ctx.media_files.clone(),
                fail_file_id: file_id.clone(),
            }))
    });

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 3);
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!(result.applied, 0);
    assert_eq!(result.failed, 3, "the primary and both companions failed");
    let primary = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".mkv"))
        .expect("primary item");
    assert_eq!(primary.reason_code.code(), "db_update_failed");
    assert!(
        primary
            .error_message
            .as_deref()
            .is_some_and(|message| message.contains("2 companion(s) restored")),
        "the primary reports how many companions came back: {:?}",
        primary.error_message
    );
    for companion in result
        .items
        .iter()
        .filter(|item| !item.current_path.ends_with(".mkv"))
    {
        assert_eq!(companion.status.as_str(), "failed");
        assert_eq!(
            companion.reason_code.code(),
            "companion_rolled_back_with_primary"
        );
    }

    assert!(source_path.is_file(), "the media file is back");
    assert!(source_srt.is_file(), "the subtitle is back");
    assert!(source_nfo.is_file(), "the sidecar is back");
    let new_dir = media_root.path().join("Pellucid Quarry (2024)");
    let leftovers = std::fs::read_dir(&new_dir).map_or_default(|entries| entries.count());
    assert_eq!(leftovers, 0, "nothing was left at the new location");
    let stored = ctx
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("load media file")
        .expect("media file present");
    assert_eq!(stored.file_path, source_path.to_string_lossy().to_string());
}

/// A renamer whose rollback refuses one companion, so that companion stays at
/// the rename's destination while everything else is put back.
struct CompanionRollbackRefusingRenamer {
    inner: FileSystemLibraryRenamer,
    refuse_suffix: &'static str,
}

#[async_trait]
impl scryer_application::LibraryRenamer for CompanionRollbackRefusingRenamer {
    async fn validate_targets(&self, plan: &scryer_application::RenamePlan) -> AppResult<()> {
        self.inner.validate_targets(plan).await
    }

    async fn apply_plan(
        &self,
        plan: &scryer_application::RenamePlan,
        permissions: &scryer_application::ImportFilePermissions,
    ) -> AppResult<Vec<scryer_application::RenameApplyItemResult>> {
        self.inner.apply_plan(plan, permissions).await
    }

    async fn rollback(
        &self,
        applied_items: &[scryer_application::RenameApplyItemResult],
    ) -> AppResult<Vec<scryer_application::RenameApplyItemResult>> {
        if applied_items
            .iter()
            .any(|item| item.current_path.ends_with(self.refuse_suffix))
        {
            return Err(AppError::Repository("synthetic rollback refusal".into()));
        }
        self.inner.rollback(applied_items).await
    }
}

/// A companion whose rollback fails is reported where it actually is: the
/// rename's destination, with the rollback error, not as restored.
#[tokio::test]
async fn apply_media_rename_reports_a_companion_that_could_not_be_rolled_back_at_its_destination() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Tessellate Ferry",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94109".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Tessellate Ferry");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_stem = "Tessellate.Ferry.2024.1080p.WEB-DL";
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    let source_srt = old_dir.join(format!("{source_stem}.hi.srt"));
    let source_nfo = old_dir.join(format!("{source_stem}.nfo"));
    std::fs::write(&source_path, b"tessellate-ferry").expect("write movie file");
    std::fs::write(&source_srt, b"subs").expect("write srt");
    std::fs::write(&source_nfo, b"nfo").expect("write nfo");
    let file_id = seed_movie_file(&ctx, &title, &source_path).await;

    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_library_renamer(std::sync::Arc::new(CompanionRollbackRefusingRenamer {
                inner: FileSystemLibraryRenamer::new(),
                refuse_suffix: ".srt",
            }))
            .with_media_files(std::sync::Arc::new(FailingMediaFileRepo {
                inner: ctx.media_files.clone(),
                fail_file_id: file_id.clone(),
            }))
    });

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 3);
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");

    assert_eq!(result.applied, 0);
    assert_eq!(result.failed, 3);
    let primary = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".mkv"))
        .expect("primary item");
    assert!(
        primary.error_message.as_deref().is_some_and(|message| {
            message.contains("1 companion(s) restored, 1 could not be restored")
        }),
        "the primary reports the split: {:?}",
        primary.error_message
    );

    let srt = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".srt"))
        .expect("subtitle item");
    assert_eq!(srt.status.as_str(), "failed");
    assert_eq!(srt.reason_code.code(), "companion_rollback_failed");
    let stranded_at = srt.final_path.clone().expect("destination kept");
    assert_ne!(stranded_at, srt.current_path);
    assert!(
        std::path::Path::new(&stranded_at).is_file(),
        "the reported path is where the subtitle really is"
    );
    assert!(
        srt.error_message
            .as_deref()
            .is_some_and(|message| message.contains("synthetic rollback refusal")),
        "the rollback error is carried: {:?}",
        srt.error_message
    );

    let nfo = result
        .items
        .iter()
        .find(|item| item.current_path.ends_with(".nfo"))
        .expect("sidecar item");
    assert_eq!(nfo.reason_code.code(), "companion_rolled_back_with_primary");
    assert_eq!(nfo.final_path.as_deref(), Some(nfo.current_path.as_str()));
    assert!(source_nfo.is_file(), "the sidecar is back");
    assert!(source_path.is_file(), "the media file is back");
}

/// The emptied-folder cleanup stops at the title folder. An operator's
/// organising directory above it is not the rename's to remove, even when the
/// rename happens to leave it empty.
#[tokio::test]
async fn apply_media_rename_removes_the_title_folder_but_not_the_directory_above_it() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Kestrel Hollow",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94109".to_string())],
        vec![],
        true,
    )
    .await;

    let organising_dir = media_root.path().join("Unsorted Imports");
    let old_dir = organising_dir.join("Kestrel Hollow");
    std::fs::create_dir_all(&old_dir).expect("create old movie dir");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_path = old_dir.join("Kestrel.Hollow.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"kestrel-hollow").expect("write movie file");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 1);

    assert!(
        media_root
            .path()
            .join("Kestrel Hollow (2024)")
            .join("Kestrel Hollow (2024) - 1080p.mkv")
            .is_file()
    );
    assert!(!old_dir.exists(), "the emptied title folder is removed");
    assert!(
        organising_dir.is_dir(),
        "the operator's organising directory is left alone even though it is now empty"
    );
    assert_eq!(
        std::fs::read_dir(&organising_dir)
            .expect("read organising dir")
            .count(),
        0
    );
}

/// A library root is never cleaned up, even one that sits inside the renamed
/// title's folder and belongs to a library whose facet cannot be read.
#[tokio::test]
async fn apply_media_rename_keeps_an_emptied_folder_that_is_a_library_root() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;

    let title = create_catalog_title(
        &ctx,
        "Kestrel Hollow",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94109".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Kestrel Hollow");
    let nested_root = old_dir.join("Annex");
    std::fs::create_dir_all(&nested_root).expect("create nested root");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at) \
         VALUES ('annex-library', 'synthetic-facet', 'Annex', 'annex', 0, ?, ?)",
    )
    .bind(&now)
    .bind(&now)
    .execute(ctx.db.pool())
    .await
    .expect("insert library");
    let nested_path = nested_root.to_string_lossy().to_string();
    sqlx::query(
        "INSERT INTO library_roots (id, library_id, path, normalized_path, is_default, created_at, updated_at) \
         VALUES ('annex-root', 'annex-library', ?, ?, 1, ?, ?)",
    )
    .bind(&nested_path)
    .bind(&nested_path)
    .bind(&now)
    .bind(&now)
    .execute(ctx.db.pool())
    .await
    .expect("insert root");
    let source_path = nested_root.join("Kestrel.Hollow.2024.1080p.WEB-DL.mkv");
    std::fs::write(&source_path, b"kestrel-hollow").expect("write movie file");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.applied, 1);

    let final_path = std::path::PathBuf::from(
        result.items[0]
            .final_path
            .as_deref()
            .expect("the item records its new path"),
    );
    assert!(final_path.is_file());
    assert!(
        !final_path.starts_with(&old_dir),
        "the file left the old folder: {final_path:?}"
    );
    assert!(nested_root.is_dir(), "the emptied root is kept");
    assert_eq!(
        std::fs::read_dir(&nested_root).expect("read root").count(),
        0
    );
}

/// The one-time cleanup removes only a folder of empty season folders named
/// `Name (Year)` after a title recorded in a sibling folder, and a second run
/// finds nothing.
#[tokio::test]
async fn empty_duplicate_title_folders_are_removed_and_everything_else_is_kept() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    let root = media_root.path();
    let title = |name: &'static str, tvdb: &'static str| {
        create_catalog_title(
            &ctx,
            name,
            MediaFacet::Anime,
            vec![ExternalId::new("tvdb".to_string(), tvdb.to_string())],
            vec![],
            true,
        )
    };
    let empty_seasons = |name: &str| {
        let folder = root.join(name);
        std::fs::create_dir_all(folder.join("Season 1")).expect("season");
        std::fs::create_dir_all(folder.join("Specials")).expect("specials");
        folder
    };
    let stored = |path: &std::path::Path| path.to_string_lossy().to_string();

    let recorded = title("Lantern Orchard", "93077").await;
    let recorded_dir = root.join("Lantern Orchard (2024) 93077");
    std::fs::create_dir_all(recorded_dir.join("Season 1")).expect("recorded dir");
    std::fs::write(recorded_dir.join("Season 1").join("episode.mkv"), b"x").expect("episode");
    set_title_folder_path(&ctx, &recorded.id, &recorded_dir).await;

    // The one folder that goes.
    let leftover = empty_seasons("Lantern Orchard (2024) - [tvdbid-93077]");

    // Same title, but each fails one condition.
    let holds_a_file = empty_seasons("Lantern Orchard (2024)");
    let stray = holds_a_file.join("Season 1").join("poster.jpg");
    std::fs::write(&stray, b"x").expect("stray file");
    let holds_another_folder = empty_seasons("Lantern Orchard (2024) [93077]");
    std::fs::create_dir_all(holds_another_folder.join("Extras")).expect("extras");

    // Named like the title, but not its `Name (Year)` and ids.
    let another_year = empty_seasons("Lantern Orchard (2019)");
    let another_id = empty_seasons("Lantern Orchard (2024) 11111");
    let no_year = empty_seasons("Lantern Orchard");
    let longer_name = empty_seasons("Lantern Orchards Collection (2024)");
    let unrelated = empty_seasons("Unsorted Imports");

    // A recorded folder that is itself empty is never removed.
    let empty_recorded = title("Quiet Harbor", "93078").await;
    let empty_recorded_dir = empty_seasons("Quiet Harbor (2024)");
    set_title_folder_path(&ctx, &empty_recorded.id, &empty_recorded_dir).await;

    // A short title must not claim a longer title's folder.
    let short = title("Dusk", "93079").await;
    let short_dir = empty_seasons("Dusk (2024) 93079");
    set_title_folder_path(&ctx, &short.id, &short_dir).await;
    let short_prefix = empty_seasons("Dusk Patrol (2024)");

    // A recorded folder spelled in another case than the directory on disk.
    let other_case = title("Copper Tide", "93082").await;
    let other_case_dir = empty_seasons("copper tide (2024) 93082");
    set_title_folder_path(&ctx, &other_case.id, &root.join("Copper Tide (2024) 93082")).await;

    // A title with no folder record owns nothing, so its folder is not judged.
    title("Still Water", "93083").await;
    let unrecorded_title_dir = empty_seasons("Still Water (2024)");

    // The title's recorded folder was never created, so this is its only folder.
    let never_moved = title("Hollow Reed", "93084").await;
    set_title_folder_path(
        &ctx,
        &never_moved.id,
        &root.join("Hollow Reed (2024) 93084"),
    )
    .await;
    let only_folder = empty_seasons("Hollow Reed (2024)");

    // Two titles share a name and year; one has no folder record, so the bare
    // folder could be its own.
    let twin = title("Twin Lanterns", "93085").await;
    let twin_dir = empty_seasons("Twin Lanterns (2024) 93085");
    set_title_folder_path(&ctx, &twin.id, &twin_dir).await;
    title("Twin Lanterns", "93086").await;
    let twin_bare = empty_seasons("Twin Lanterns (2024)");
    let twin_other_id = empty_seasons("Twin Lanterns (2024) 93086");

    // Another title tracks a file inside what looks like a leftover.
    let named = title("Amber Signal", "93080").await;
    let named_dir = root.join("Amber Signal (2024) 93080");
    std::fs::create_dir_all(&named_dir).expect("named dir");
    set_title_folder_path(&ctx, &named.id, &named_dir).await;
    let tracked_by_another = empty_seasons("Amber Signal (2024)");
    let tracker = title("Pale Meridian", "93081").await;
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: tracker.id.clone(),
            file_path: stored(
                &root
                    .join("AMBER SIGNAL (2024)")
                    .join("Season 1")
                    .join("missing.mkv"),
            ),
            size_bytes: 1,
            ..Default::default()
        })
        .await
        .expect("tracked file row");

    let report = ctx
        .app
        .remove_empty_duplicate_title_folders()
        .await
        .expect("cleanup");

    assert_eq!(report.removed, vec![stored(&leftover)]);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    let mut kept = report.kept.clone();
    kept.sort();
    let mut expected_kept = vec![
        stored(&holds_a_file),
        stored(&holds_another_folder),
        stored(&tracked_by_another),
        stored(&only_folder),
        stored(&twin_bare),
    ];
    expected_kept.sort();
    assert_eq!(kept, expected_kept);

    assert!(!leftover.exists(), "the empty duplicate is removed");
    assert!(stray.is_file(), "a duplicate holding a file is kept whole");
    assert!(recorded_dir.join("Season 1").join("episode.mkv").is_file());
    for folder in [
        &holds_a_file,
        &holds_another_folder,
        &another_year,
        &another_id,
        &no_year,
        &longer_name,
        &unrelated,
        &empty_recorded_dir,
        &short_dir,
        &short_prefix,
        &other_case_dir,
        &unrecorded_title_dir,
        &tracked_by_another,
        &only_folder,
        &twin_dir,
        &twin_bare,
        &twin_other_id,
    ] {
        assert!(
            folder.join("Season 1").is_dir() && folder.join("Specials").is_dir(),
            "{} is left whole",
            folder.display()
        );
    }
    assert!(holds_another_folder.join("Extras").is_dir());
    assert!(root.is_dir());

    let second = ctx
        .app
        .remove_empty_duplicate_title_folders()
        .await
        .expect("second cleanup");
    assert!(second.removed.is_empty());
}

/// While a location operation holds a claim the cleanup removes nothing.
#[tokio::test]
async fn empty_duplicate_title_folders_are_kept_while_a_location_operation_is_unfinished() {
    use scryer_application::LocationOperationRepository;
    use scryer_application::location::ownership_guard::OwnedEntity;
    use scryer_infrastructure_library::media::libraries::location_operation_store::LocationOperationStore;

    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    let root = media_root.path();

    let recorded = create_catalog_title(
        &ctx,
        "Lantern Orchard",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93077".to_string())],
        vec![],
        true,
    )
    .await;
    let recorded_dir = root.join("Lantern Orchard (2024) 93077");
    std::fs::create_dir_all(&recorded_dir).expect("recorded dir");
    set_title_folder_path(&ctx, &recorded.id, &recorded_dir).await;
    let leftover = root.join("Lantern Orchard (2024)");
    std::fs::create_dir_all(leftover.join("Season 1")).expect("leftover");

    // An unrelated title is mid-move.
    let moving = create_catalog_title(
        &ctx,
        "Pale Meridian",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93081".to_string())],
        vec![],
        true,
    )
    .await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    let root_id = default_library_root_id(&ctx, &MediaFacet::Anime).await;
    let operation_id =
        super::location_operations::seed_queued_operation(&ctx, &library_id, &root_id).await;
    let store = LocationOperationStore::new(ctx.db.datastore());
    store
        .claim_location_operation_ownership(&operation_id, &[OwnedEntity::Title(moving.id.clone())])
        .await
        .expect("claim");

    let report = ctx
        .app
        .remove_empty_duplicate_title_folders()
        .await
        .expect("cleanup");
    assert!(report.removed.is_empty());
    assert!(leftover.join("Season 1").is_dir(), "nothing is removed");

    store
        .release_location_operation_ownership(&operation_id)
        .await
        .expect("release");
    let report = ctx
        .app
        .remove_empty_duplicate_title_folders()
        .await
        .expect("cleanup after release");
    assert_eq!(report.removed, vec![leftover.to_string_lossy().to_string()]);
}

/// The first rename after adopt-all has one collection-backed Primary and an
/// Additional in the same survivor folder. Their media and companions must
/// remain distinct even though the template has only one movie filename.
#[tokio::test]
async fn first_movie_rename_after_adoption_preserves_additional_media_and_companions() {
    for (relocate_folder, collection_backed_additional) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let mut ctx = TestContext::new().await;
        seed_typed_settings_definitions(&ctx).await;
        set_folder_template(
            &ctx,
            "MOVIE",
            if relocate_folder {
                "{title} ({year})"
            } else {
                "{title}"
            },
        )
        .await;
        ctx.app = ctx.app.with_test_overrides(|builder| {
            builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
        });
        let media_root = tempfile::tempdir().expect("synthetic movie root");
        configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
        let (title, survivor, _) =
            seed_movie_with_companions(&ctx, media_root.path(), "Adopted Variant", "94170").await;
        let expected_folder = if relocate_folder {
            media_root.path().join("Adopted Variant (2024)")
        } else {
            survivor.clone()
        };
        let additional_path = survivor.join("inferior.720p.mkv");
        let additional_subtitle = survivor.join("inferior.720p.en.srt");
        std::fs::write(&additional_path, b"synthetic additional movie").unwrap();
        std::fs::write(&additional_subtitle, b"synthetic additional subtitle").unwrap();
        let additional_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: additional_path.to_string_lossy().into_owned(),
                size_bytes: b"synthetic additional movie".len() as i64,
                quality_label: Some("720p".into()),
                role: MediaFileRole::Additional,
                ..Default::default()
            })
            .await
            .expect("associate adopted Additional");
        let additional_collection = if collection_backed_additional {
            Some(
                ctx.shows
                    .create_collection(Collection {
                        id: Id::new().0,
                        title_id: title.id.clone(),
                        collection_type: CollectionType::Movie,
                        collection_index: "2".into(),
                        // A stale scan collection may share the Primary's quality
                        // label. Role, rather than its prospective name, excludes it.
                        label: Some("1080p".into()),
                        ordered_path: Some(additional_path.to_string_lossy().into_owned()),
                        narrative_order: None,
                        first_episode_number: None,
                        last_episode_number: None,
                        monitored: true,
                        created_at: Utc::now(),
                    })
                    .await
                    .expect("seed scan-style Additional movie collection"),
            )
        } else {
            None
        };
        let before = sorted_file_bytes(&survivor);
        let catalog_before = ctx
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap()
            .into_iter()
            .map(|file| (file.id, file.file_path))
            .collect::<std::collections::BTreeMap<_, _>>();
        let actor = ctx.app.find_or_create_default_user().await.unwrap();
        let preview = ctx
            .app
            .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
            .await
            .expect("preview first rename after adoption");
        let targets = preview
            .items
            .iter()
            .filter_map(|item| item.proposed_path.as_ref())
            .collect::<Vec<_>>();
        let unique = targets
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            targets.len(),
            unique.len(),
            "every media/companion target must be distinct"
        );
        assert!(
            preview
                .items
                .iter()
                .all(|item| item.media_file_id.as_deref() != Some(&additional_id)),
            "Additional must never be renamed onto the Primary"
        );
        if let Some(collection) = &additional_collection {
            assert!(
                preview
                    .items
                    .iter()
                    .all(|item| item.collection_id.as_deref() != Some(&collection.id)),
                "Additional-backed movie collections must not generate rename actions"
            );
        }
        let blocked = scryer_application::LibraryReason::RenameAdditionalFolderMoveBlocked.code();
        if relocate_folder {
            assert_eq!(
                preview.renamable, 0,
                "the preview blocks a folder move that would strand the Additional"
            );
            assert!(
                preview.items.iter().any(|item| {
                    item.write_action == scryer_application::RenameWriteAction::Error
                        && item.reason_code.code() == blocked
                }),
                "the preview names the blocked title's items"
            );
        } else {
            assert!(
                preview.renamable > 0,
                "exercise an actual first filename rename"
            );
        }
        let applied = ctx
            .app
            .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
            .await;
        if relocate_folder {
            let result = applied.expect("a blocked title applies as failed items, not a refusal");
            assert_eq!(result.applied, 0);
            assert!(
                result.items.iter().any(|item| item.status
                    == scryer_application::RenameApplyStatus::Failed
                    && item.reason_code.code() == blocked),
                "the blocked Primary is reported failed with the blocking reason"
            );
            assert_eq!(
                sorted_file_bytes(&survivor),
                before,
                "refusal preserves every movie and companion"
            );
            assert_eq!(
                ctx.media_files
                    .list_media_files_for_title(&title.id)
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|file| (file.id, file.file_path))
                    .collect::<std::collections::BTreeMap<_, _>>(),
                catalog_before
            );
            assert_eq!(
                ctx.titles
                    .get_by_id(&title.id)
                    .await
                    .unwrap()
                    .unwrap()
                    .folder_path
                    .as_deref(),
                survivor.to_str()
            );
            if let Some(collection) = &additional_collection {
                assert_eq!(
                    ctx.shows
                        .get_collection_by_id(&collection.id)
                        .await
                        .unwrap()
                        .unwrap()
                        .ordered_path,
                    collection.ordered_path,
                    "refusal keeps the Additional collection unchanged"
                );
            }
            assert!(
                !expected_folder.exists(),
                "refusal must not create the destination"
            );
            continue;
        }
        let result = applied.expect("apply first filename rename after adoption");
        if let Some(collection) = additional_collection {
            assert_eq!(
                ctx.shows
                    .get_collection_by_id(&collection.id)
                    .await
                    .unwrap()
                    .unwrap()
                    .ordered_path,
                collection.ordered_path,
                "Additional-backed collection keeps its original file"
            );
        }
        assert_eq!(result.failed, 0);
        assert!(result.applied > 0);
        assert_eq!(
            sorted_file_bytes(&expected_folder),
            before,
            "all movie and companion bytes survive"
        );
        assert_eq!(
            std::fs::read(expected_folder.join("inferior.720p.mkv")).unwrap(),
            b"synthetic additional movie"
        );
        assert_eq!(
            std::fs::read(expected_folder.join("inferior.720p.en.srt")).unwrap(),
            b"synthetic additional subtitle"
        );
        let files = ctx
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap();
        assert_eq!(
            files.len(),
            2,
            "the union of Primary and Additional remains associated"
        );
        let additional = files
            .iter()
            .find(|file| file.id == additional_id)
            .expect("Additional remains associated");
        assert_eq!(additional.role, MediaFileRole::Additional);
        assert_eq!(
            additional.file_path,
            expected_folder.join("inferior.720p.mkv").to_string_lossy()
        );
        let primary = files
            .iter()
            .find(|file| file.role == MediaFileRole::Primary)
            .expect("Primary remains associated");
        assert_ne!(primary.file_path, additional.file_path);
        assert!(std::path::Path::new(&primary.file_path).is_file());
        assert_eq!(
            ctx.titles
                .get_by_id(&title.id)
                .await
                .unwrap()
                .unwrap()
                .folder_path
                .as_deref(),
            expected_folder.to_str()
        );
    }
}

#[tokio::test]
async fn an_additional_movie_folder_target_collision_preserves_the_whole_title() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("synthetic movie root");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let (title, survivor, _) =
        seed_movie_with_companions(&ctx, media_root.path(), "Blocked Variant", "94171").await;
    let additional = survivor.join("inferior.720p.mkv");
    std::fs::write(&additional, b"synthetic additional movie").unwrap();
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: additional.to_string_lossy().into_owned(),
            size_bytes: b"synthetic additional movie".len() as i64,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .unwrap();
    let destination = media_root.path().join("Blocked Variant (2024)");
    std::fs::create_dir(&destination).unwrap();
    let unrelated = destination.join("inferior.720p.mkv");
    std::fs::write(&unrelated, b"unrelated destination movie").unwrap();
    let before = sorted_file_bytes(&survivor);
    let files_before = ctx
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .unwrap()
        .into_iter()
        .map(|file| (file.id, file.file_path))
        .collect::<std::collections::BTreeMap<_, _>>();
    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .unwrap();
    let blocked = scryer_application::LibraryReason::RenameAdditionalFolderMoveBlocked.code();
    assert_eq!(preview.renamable, 0);
    assert!(
        preview.items.iter().any(|item| item.write_action
            == scryer_application::RenameWriteAction::Error
            && item.reason_code.code() == blocked),
        "the preview names the blocked title"
    );
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("a colliding Additional blocks its title, not the request");
    assert_eq!(
        result.applied, 0,
        "a colliding Additional cannot be abandoned by moving the Primary"
    );
    assert_eq!(
        sorted_file_bytes(&survivor),
        before,
        "every original and companion stays put"
    );
    assert_eq!(
        std::fs::read(&unrelated).unwrap(),
        b"unrelated destination movie"
    );
    assert_eq!(
        ctx.media_files
            .list_media_files_for_title(&title.id)
            .await
            .unwrap()
            .into_iter()
            .map(|file| (file.id, file.file_path))
            .collect::<std::collections::BTreeMap<_, _>>(),
        files_before
    );
    assert_eq!(
        ctx.titles
            .get_by_id(&title.id)
            .await
            .unwrap()
            .unwrap()
            .folder_path
            .as_deref(),
        survivor.to_str()
    );
}

/// A facet-wide rename previews each title whose folder move would strand an
/// Additional as blocked, and applying moves the rest of the batch while that
/// title's files and folder record stay exactly where they were.
#[tokio::test]
async fn a_facet_rename_blocks_only_the_title_whose_additional_would_be_stranded() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("synthetic movie root");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let (blocked_title, blocked_folder, _) =
        seed_movie_with_companions(&ctx, media_root.path(), "Emberfall", "94172").await;
    let additional = blocked_folder.join("inferior.720p.mkv");
    std::fs::write(&additional, b"synthetic additional movie").unwrap();
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: blocked_title.id.clone(),
            file_path: additional.to_string_lossy().into_owned(),
            size_bytes: b"synthetic additional movie".len() as i64,
            role: MediaFileRole::Additional,
            ..Default::default()
        })
        .await
        .unwrap();
    let (free_title, free_folder, free_files) =
        seed_movie_with_companions(&ctx, media_root.path(), "Quiet Harbor", "94173").await;
    let blocked_before = sorted_file_bytes(&blocked_folder);

    let actor = ctx.app.find_or_create_default_user().await.unwrap();
    let preview = ctx
        .app
        .preview_rename_for_facet(&actor, MediaFacet::Movie)
        .await
        .expect("preview the facet");
    let blocked = scryer_application::LibraryReason::RenameAdditionalFolderMoveBlocked.code();
    let blocked_primary = blocked_folder.join("Emberfall.2024.1080p.WEB-DL.mkv");
    let blocked_item = preview
        .items
        .iter()
        .find(|item| item.current_path == blocked_primary.to_string_lossy())
        .expect("the blocked title's Primary is in the plan");
    assert_eq!(
        blocked_item.write_action,
        scryer_application::RenameWriteAction::Error
    );
    assert_eq!(blocked_item.reason_code.code(), blocked);
    assert!(preview.errors > 0, "the blocked title counts as an error");
    assert!(
        preview.renamable > 0,
        "the unblocked title still has work in the same plan"
    );

    let result = ctx
        .app
        .apply_rename_for_facet(&actor, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("a blocked title does not refuse the whole batch");
    assert!(result.applied > 0);
    assert!(result.items.iter().any(|item| {
        item.reason_code.code() == blocked
            && item.status == scryer_application::RenameApplyStatus::Failed
    }));

    assert_eq!(
        sorted_file_bytes(&blocked_folder),
        blocked_before,
        "the blocked title keeps every file in place"
    );
    assert_eq!(
        ctx.titles
            .get_by_id(&blocked_title.id)
            .await
            .unwrap()
            .unwrap()
            .folder_path
            .as_deref(),
        blocked_folder.to_str()
    );

    let free_destination = media_root.path().join("Quiet Harbor (2024)");
    assert!(!free_folder.join(&free_files[0].0).exists());
    assert_eq!(
        ctx.titles
            .get_by_id(&free_title.id)
            .await
            .unwrap()
            .unwrap()
            .folder_path
            .as_deref(),
        free_destination.to_str(),
        "the rest of the batch applies"
    );
    let free_media = ctx
        .media_files
        .list_media_files_for_title(&free_title.id)
        .await
        .unwrap();
    assert_eq!(free_media.len(), 1);
    assert!(std::path::Path::new(&free_media[0].file_path).starts_with(&free_destination));
    assert!(std::path::Path::new(&free_media[0].file_path).is_file());
}

/// A Community anime title whose official S01E13 and S01E14 are laid out as
/// S02E01 and S02E02, with both files still named by official numbers.
/// Returns the title id.
async fn seed_laid_out_cour(ctx: &TestContext, media_root: &std::path::Path) -> String {
    let title = create_catalog_title(
        ctx,
        "Lantern Harbor",
        MediaFacet::Anime,
        vec![ExternalId::new("tvdb".to_string(), "93031".to_string())],
        vec!["scryer:library-numbering:community".to_string()],
        true,
    )
    .await;
    let season_dir = media_root.join("Lantern Harbor").join("Season 01");
    std::fs::create_dir_all(&season_dir).expect("create season dir");
    set_title_folder_path(ctx, &title.id, season_dir.parent().expect("title folder")).await;

    let frozen = scryer_domain::LayoutSeasonAssignment {
        entry_key: "anidb:83031".to_string(),
        season_number: 2,
        anidb_id: Some(83_031),
        ..Default::default()
    };
    let mut layouts = Vec::new();
    for (number, layout_number) in [(13, 1), (14, 2)] {
        let episode = ctx
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: None,
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: None,
                title: Some(format!("Tide {number}")),
                air_date: None,
                duration_seconds: Some(1440),
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: Some(number.to_string()),
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: Some(format!("93031{number}")),
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: chrono::Utc::now(),
            })
            .await
            .expect("create episode");
        let file_path = season_dir.join(format!("Lantern.Harbor.S01E{number}.1080p.mkv"));
        std::fs::write(&file_path, format!("tide {number}")).expect("write episode file");
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string_lossy().to_string(),
                size_bytes: 7,
                quality_label: Some("1080p".to_string()),
                ..Default::default()
            })
            .await
            .expect("insert episode file");
        ctx.link_primary_file_to_episode(&title.id, &file_id, &episode.id)
            .await
            .expect("link episode file");
        layouts.push(scryer_application::EpisodeLayoutWrite {
            episode_id: episode.id.clone(),
            layout: Some(scryer_domain::EpisodeLayout {
                season_number: 2,
                episode_number: layout_number,
                season_name: None,
            }),
            entry_key: Some(frozen.entry_key.clone()),
        });
    }
    ShowRepository::apply_episode_layouts(
        &ctx.shows,
        &title.id,
        "community",
        &[],
        std::slice::from_ref(&frozen),
        &layouts,
    )
    .await
    .expect("lay the cour out");
    title.id
}

async fn layout_applied(ctx: &TestContext, title_id: &str) -> bool {
    let title = ctx
        .titles
        .get_by_id(title_id)
        .await
        .expect("load title")
        .expect("title exists");
    title.options.library_layout_applied
}

#[tokio::test]
async fn a_clean_rename_apply_marks_the_files_as_following_the_layout() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    let title_id = seed_laid_out_cour(&ctx, media_root.path()).await;
    assert!(!layout_applied(&ctx, &title_id).await);

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title_id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    assert_eq!(preview.renamable, 2);
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title_id, MediaFacet::Anime, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed), (2, 0));
    assert!(layout_applied(&ctx, &title_id).await);
}

#[tokio::test]
async fn a_rename_apply_that_leaves_a_laid_out_file_behind_keeps_the_rename_pending() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Anime, media_root.path()).await;
    let title_id = seed_laid_out_cour(&ctx, media_root.path()).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title_id, MediaFacet::Anime)
        .await
        .expect("preview rename plan");
    // Planning reads only the catalog, so a file that appears at one
    // destination afterwards is found at apply and that item does not move.
    let blocked = preview
        .items
        .iter()
        .find(|item| item.current_path.contains("S01E14"))
        .and_then(|item| item.proposed_path.clone())
        .expect("the second episode is planned to move");
    let blocked = std::path::PathBuf::from(blocked);
    std::fs::create_dir_all(blocked.parent().expect("layout season")).expect("create season");
    std::fs::write(&blocked, b"untracked").expect("write untracked file");

    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title_id, MediaFacet::Anime, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!((result.applied, result.failed), (1, 1));
    assert_eq!(
        std::fs::read(&blocked).expect("read untracked file"),
        b"untracked"
    );
    assert!(!layout_applied(&ctx, &title_id).await);
}

/// A rename takes the subtitles discovery finds in the `Subs` folder: those
/// named after the file, those named by language alone (the file is the only
/// one in its folder and the folder changes), and those in the folder named
/// after the file. Anything else in `Subs` stays where it is.
#[tokio::test]
async fn apply_media_rename_moves_subtitles_in_the_subs_folder() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let title = create_catalog_title(
        &ctx,
        "Copper Estuary",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94131".to_string())],
        vec![],
        true,
    )
    .await;

    let old_dir = media_root.path().join("Copper Estuary");
    let source_stem = "Copper.Estuary.2024.1080p.WEB-DL";
    let subs = old_dir.join("Subs");
    std::fs::create_dir_all(subs.join(source_stem)).expect("create subs folders");
    set_title_folder_path(&ctx, &title.id, &old_dir).await;
    let source_path = old_dir.join(format!("{source_stem}.mkv"));
    std::fs::write(&source_path, b"copper-estuary").expect("write movie file");
    std::fs::write(subs.join(format!("{source_stem}.eng.srt")), b"named").expect("write");
    std::fs::write(subs.join("2_English.srt"), b"language").expect("write");
    std::fs::write(subs.join(source_stem).join("3_French.srt"), b"own folder").expect("write");
    std::fs::write(
        subs.join(source_stem)
            .join(format!("{source_stem}.ger.srt")),
        b"own folder, named",
    )
    .expect("write");
    std::fs::write(subs.join("readme.txt"), b"unrelated").expect("write");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    assert_eq!(
        preview
            .items
            .iter()
            .filter(|item| item.companion_of.is_some())
            .count(),
        4,
        "{:?}",
        preview.items
    );
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.failed, 0);
    assert_eq!(result.applied, 5);

    let new_subs = media_root.path().join("Copper Estuary (2024)").join("Subs");
    let new_stem = "Copper Estuary (2024) - 1080p";
    assert_eq!(
        std::fs::read(new_subs.join(format!("{new_stem}.eng.srt"))).unwrap(),
        b"named"
    );
    assert_eq!(
        std::fs::read(new_subs.join("2_English.srt")).unwrap(),
        b"language"
    );
    assert_eq!(
        std::fs::read(new_subs.join(new_stem).join("3_French.srt")).unwrap(),
        b"own folder"
    );
    assert_eq!(
        std::fs::read(new_subs.join(new_stem).join(format!("{new_stem}.ger.srt"))).unwrap(),
        b"own folder, named",
        "one named after the file follows its new name"
    );
    assert_eq!(
        std::fs::read(subs.join("readme.txt")).unwrap(),
        b"unrelated"
    );
    assert!(
        !subs.join(source_stem).exists(),
        "the emptied folder named after the file is removed"
    );
}

/// Beside a linked file, a linked subtitle is renamed as a link with it, and
/// neither link's target is touched.
#[cfg(unix)]
#[tokio::test]
async fn apply_media_rename_moves_a_linked_subtitle_beside_a_linked_file() {
    let mut ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
    ctx.app = ctx.app.with_test_overrides(|builder| {
        builder.with_library_renamer(std::sync::Arc::new(FileSystemLibraryRenamer::new()))
    });
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let store = tempfile::tempdir().expect("store tempdir");
    configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let title = create_catalog_title(
        &ctx,
        "Slate Harbour",
        MediaFacet::Movie,
        vec![ExternalId::new("tvdb".to_string(), "94132".to_string())],
        vec![],
        true,
    )
    .await;

    let folder = media_root.path().join("Slate Harbour (2024)");
    std::fs::create_dir_all(&folder).expect("create movie dir");
    set_title_folder_path(&ctx, &title.id, &folder).await;
    let source_stem = "Slate.Harbour.2024.1080p.WEB-DL";
    let video_target = store.path().join(format!("{source_stem}.mkv"));
    let subtitle_target = store.path().join(format!("{source_stem}.en.srt"));
    std::fs::write(&video_target, b"slate-harbour").expect("write store video");
    std::fs::write(&subtitle_target, b"linked subs").expect("write store subtitle");
    let source_path = folder.join(format!("{source_stem}.mkv"));
    std::os::unix::fs::symlink(&video_target, &source_path).expect("link video");
    std::os::unix::fs::symlink(
        &subtitle_target,
        folder.join(format!("{source_stem}.en.srt")),
    )
    .expect("link subtitle");
    seed_movie_file(&ctx, &title, &source_path).await;

    let actor = ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    let preview = ctx
        .app
        .preview_rename_for_title(&actor, &title.id, MediaFacet::Movie)
        .await
        .expect("preview rename plan");
    let result = ctx
        .app
        .apply_rename_for_title(&actor, &title.id, MediaFacet::Movie, &preview.fingerprint)
        .await
        .expect("apply rename");
    assert_eq!(result.failed, 0);
    assert_eq!(result.applied, 2, "{:?}", preview.items);

    let new_stem = "Slate Harbour (2024) - 1080p";
    assert_eq!(
        std::fs::read_link(folder.join(format!("{new_stem}.mkv"))).unwrap(),
        video_target
    );
    assert_eq!(
        std::fs::read_link(folder.join(format!("{new_stem}.en.srt"))).unwrap(),
        subtitle_target
    );
    assert_eq!(std::fs::read(&video_target).unwrap(), b"slate-harbour");
    assert_eq!(std::fs::read(&subtitle_target).unwrap(), b"linked subs");
}
