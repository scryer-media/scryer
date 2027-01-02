use super::*;

/// Migration 0163 gave `pending_releases` the four tracker-minimum columns a
/// delayed grab needs, and 0169 added the seeder count promotion re-judges
/// against. Proves both directions through the real migrated schema: a parked
/// row keeps its minimums and its seeders, and a row written without them (the
/// shape every pre-0165 row has) reads back as `None` rather than failing the
/// map.
#[tokio::test]
async fn pending_release_tracker_minimums_round_trip_and_legacy_rows_read_back_as_none() {
    let (services, db) = temp_services("scryer_pending_release_seed_minimums").await;
    let pending_store =
        PendingReleaseStore::new(services.datastore(), services.encryption_key_state());
    let now = Utc::now().to_rfc3339();

    let mut parked = scryer_application::PendingRelease {
        id: "pending-with-minimums".to_string(),
        wanted_item_id: "wanted-minimums".to_string(),
        title_id: "title-minimums".to_string(),
        release_title: "Tracker.Minimums.2024.1080p-GRP".to_string(),
        release_url: Some("https://example.invalid/minimums.torrent".to_string()),
        source_kind: None,
        release_size_bytes: Some(2_048),
        release_score: 1200,
        scoring_log_json: None,
        indexer_source: Some("private-tracker".to_string()),
        indexer_id: None,
        release_guid: Some("guid-minimums".to_string()),
        added_at: now.clone(),
        last_observed_at: now.clone(),
        delay_until: now.clone(),
        status: scryer_application::PendingReleaseStatus::Waiting,
        grabbed_at: None,
        source_password: None,
        published_at: None,
        info_hash: None,
        seed_minimums: Default::default(),
        seeders: Some(37),
        release_identity: "guid:private-tracker:guid-minimums".to_string(),
        coverage_identity: "scope:wanted-minimums".to_string(),
        role: scryer_application::PendingReleaseRole::Primary,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: None,
        http_release: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    parked.seed_minimums = scryer_application::ReleaseSeedMinimums {
        min_seed_ratio: Some(1.5),
        min_seed_time_minutes: Some(4_320),
        season_pack_seed_ratio: Some(2.5),
        season_pack_seed_time_minutes: Some(10_080),
    };
    PendingReleaseRepository::insert_pending_release(&pending_store, &parked)
        .await
        .expect("pending release with minimums should insert");

    let loaded =
        PendingReleaseRepository::get_pending_release(&pending_store, "pending-with-minimums")
            .await
            .expect("pending release should load")
            .expect("pending release should exist");
    assert_eq!(loaded.seed_minimums, parked.seed_minimums);
    assert_eq!(
        loaded.seeders,
        Some(37),
        "promotion re-judges the swarm against the count captured at park time"
    );

    // Written the way every row parked before 0165 was: the four columns absent
    // from the INSERT, so the migration's defaults (NULL) apply.
    sqlx::query(
        "INSERT INTO pending_releases
         (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
          source_kind, release_score, scoring_log_json, indexer_source, indexer_id, release_guid,
          added_at, delay_until, status, grabbed_at, source_password, published_at, info_hash)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("pending-legacy")
    .bind("wanted-legacy")
    .bind("title-legacy")
    .bind("Legacy.Pending.2024.1080p-GRP")
    .bind(None::<String>)
    .bind(None::<i64>)
    .bind(None::<String>)
    .bind(900_i32)
    .bind(None::<String>)
    .bind(None::<String>)
    .bind(None::<String>)
    .bind("guid-legacy")
    .bind(&now)
    .bind(&now)
    .bind("waiting")
    .bind(None::<String>)
    .bind(None::<String>)
    .bind(None::<String>)
    .bind(None::<String>)
    .execute(services.pool())
    .await
    .expect("legacy pending release should insert");

    let legacy = PendingReleaseRepository::get_pending_release(&pending_store, "pending-legacy")
        .await
        .expect("legacy pending release should load")
        .expect("legacy pending release should exist");
    assert_eq!(
        legacy.seed_minimums,
        scryer_application::ReleaseSeedMinimums::default()
    );
    assert_eq!(
        legacy.seeders, None,
        "a row parked before 0169 reads as unknown, which stays eligible"
    );
    assert_eq!(
        legacy.release_listing_json, None,
        "a row parked before the listing snapshot column reads back without one"
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn sqlite_database_maintenance_runs_without_command_bus() {
    let (services, db) = temp_services("scryer_sqlite_database_maintenance").await;
    let housekeeping = housekeeping_store(&services);
    let wal_path = std::path::PathBuf::from(format!("{}-wal", db.display()));

    let mut connection = services.pool().acquire().await.expect("acquire sqlite");
    sqlx::query("PRAGMA wal_autocheckpoint = 0")
        .execute(&mut *connection)
        .await
        .expect("disable automatic checkpoint");
    sqlx::query("CREATE TABLE maintenance_wal_probe (value TEXT NOT NULL)")
        .execute(&mut *connection)
        .await
        .expect("create WAL probe table");
    sqlx::query("INSERT INTO maintenance_wal_probe (value) VALUES ('probe')")
        .execute(&mut *connection)
        .await
        .expect("write WAL probe row");
    drop(connection);

    let freelist_pages: i64 = sqlx::query_scalar("PRAGMA freelist_count")
        .fetch_one(services.pool())
        .await
        .expect("load freelist count");
    assert!(freelist_pages < 2_000, "test should not trigger VACUUM");
    assert!(
        std::fs::metadata(&wal_path).is_ok_and(|metadata| metadata.len() > 0),
        "probe write should populate the WAL"
    );

    housekeeping
        .run_database_maintenance()
        .await
        .expect("database maintenance should complete");

    assert!(
        std::fs::metadata(&wal_path).is_ok_and(|metadata| metadata.len() == 0),
        "maintenance should truncate the WAL"
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn sqlite_database_maintenance_truncates_wal_after_threshold_vacuum() {
    let (services, db) = temp_services("scryer_sqlite_database_vacuum").await;
    let housekeeping = housekeeping_store(&services);
    let wal_path = std::path::PathBuf::from(format!("{}-wal", db.display()));

    let mut connection = services.pool().acquire().await.expect("acquire sqlite");
    sqlx::query("PRAGMA wal_autocheckpoint = 0")
        .execute(&mut *connection)
        .await
        .expect("disable automatic checkpoint");
    sqlx::query("CREATE TABLE maintenance_vacuum_probe (payload BLOB NOT NULL)")
        .execute(&mut *connection)
        .await
        .expect("create VACUUM probe table");
    sqlx::query("INSERT INTO maintenance_vacuum_probe (payload) VALUES (zeroblob(12582912))")
        .execute(&mut *connection)
        .await
        .expect("allocate VACUUM probe pages");
    sqlx::query("DELETE FROM maintenance_vacuum_probe")
        .execute(&mut *connection)
        .await
        .expect("free VACUUM probe pages");
    drop(connection);

    let freelist_before: i64 = sqlx::query_scalar("PRAGMA freelist_count")
        .fetch_one(services.pool())
        .await
        .expect("load freelist count before maintenance");
    let pages_before: i64 = sqlx::query_scalar("PRAGMA page_count")
        .fetch_one(services.pool())
        .await
        .expect("load page count before maintenance");
    assert!(freelist_before >= 2_000);
    assert!(freelist_before as f64 / pages_before as f64 >= 0.10);

    housekeeping
        .run_database_maintenance()
        .await
        .expect("database maintenance should vacuum and checkpoint");

    let pages_after: i64 = sqlx::query_scalar("PRAGMA page_count")
        .fetch_one(services.pool())
        .await
        .expect("load page count after maintenance");
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(services.pool())
        .await
        .expect("run integrity check");
    assert!(
        pages_after < pages_before,
        "VACUUM should reclaim free pages"
    );
    assert_eq!(integrity, "ok");
    assert!(
        std::fs::metadata(&wal_path).is_ok_and(|metadata| metadata.len() == 0),
        "maintenance should truncate the post-VACUUM WAL"
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn external_subtitle_probe_cache_round_trips_replace_and_delete() {
    let (services, db) = temp_services("scryer_external_subtitle_probe_cache").await;
    let catalog = title_store(&services);
    let media_files = media_file_store(&services);
    let subtitles = subtitle_download_store(&services);

    let title = make_test_title("title-probe-cache", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");
    let media_file_id = media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/library/Example.Movie.mkv".to_string(),
            size_bytes: 4_096,
            ..Default::default()
        })
        .await
        .expect("media file should insert");

    let initial = ExternalSubtitleProbeCacheEntry {
        media_file_id: media_file_id.clone(),
        file_path: "/tmp/Example.Movie.srt".to_string(),
        size_bytes: 512,
        modified_at: Some("2026-04-29T00:00:00Z".to_string()),
        language: None,
        hearing_impaired: None,
        detection_source_language: ExternalSubtitleDetectionSource::Unknown,
        detection_source_hi: ExternalSubtitleDetectionSource::Unknown,
        probe_version: 2,
        updated_at: "2026-04-29T00:00:01Z".to_string(),
    };

    subtitles
        .upsert_probe_cache_entry(&initial)
        .await
        .expect("initial probe cache row should insert");

    let listed = subtitles
        .list_probe_cache_for_media_file(&media_file_id)
        .await
        .expect("probe cache rows should list");
    assert_eq!(listed, vec![initial.clone()]);

    let replaced = ExternalSubtitleProbeCacheEntry {
        language: Some("eng".to_string()),
        hearing_impaired: Some(true),
        detection_source_language: ExternalSubtitleDetectionSource::Content,
        detection_source_hi: ExternalSubtitleDetectionSource::Content,
        updated_at: "2026-04-29T00:00:02Z".to_string(),
        ..initial
    };

    subtitles
        .upsert_probe_cache_entry(&replaced)
        .await
        .expect("probe cache row should replace");

    let listed = subtitles
        .list_probe_cache_for_media_file(&media_file_id)
        .await
        .expect("replaced probe cache row should list");
    assert_eq!(listed, vec![replaced.clone()]);

    subtitles
        .delete_probe_cache_entry(&media_file_id, "/tmp/Example.Movie.srt")
        .await
        .expect("probe cache row should delete");

    let listed = subtitles
        .list_probe_cache_for_media_file(&media_file_id)
        .await
        .expect("probe cache rows should list after delete");
    assert!(listed.is_empty());

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn scoped_anibridge_external_ids_round_trip_for_collections_and_episodes() {
    let (services, db) = temp_services("scryer_scoped_anibridge_ids").await;
    let catalog = title_store(&services);
    let shows = show_store(&services);

    let mut title = make_test_title("title-anime", None);
    title.facet = MediaFacet::Anime;
    title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    title.external_ids = vec![ExternalId::new("tvdb_id".to_string(), "431162".to_string())];
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let collection = Collection {
        id: "season-2".to_string(),
        title_id: title.id.clone(),
        collection_type: CollectionType::Season,
        collection_index: "2".to_string(),
        label: Some("Season 2".to_string()),
        ordered_path: None,
        narrative_order: Some("2".to_string()),
        first_episode_number: Some("1".to_string()),
        last_episode_number: Some("24".to_string()),
        monitored: true,
        created_at: Utc::now(),
    };
    ShowRepository::create_collection(&shows, collection.clone())
        .await
        .expect("collection should insert");

    let episode = Episode {
        layout: None,
        id: "episode-s02e23".to_string(),
        title_id: title.id.clone(),
        collection_id: Some(collection.id.clone()),
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some("23".to_string()),
        season_number: Some("2".to_string()),
        episode_label: Some("S02E23".to_string()),
        title: Some("Episode 23".to_string()),
        air_date: Some("2025-06-13".to_string()),
        duration_seconds: Some(1_440),
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: Some("47".to_string()),
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: Some("1234567".to_string()),
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    };
    ShowRepository::create_episode(&shows, episode.clone())
        .await
        .expect("episode should insert");

    ShowRepository::replace_anibridge_scoped_external_ids_for_title(
        &shows,
        &title.id,
        vec![ScopedExternalId {
            scope_id: collection.id.clone(),
            source: "anilist".to_string(),
            external_id: "176301".to_string(),
            provenance: "anibridge".to_string(),
            source_scope: Some("R".to_string()),
        }],
        vec![ScopedExternalId {
            scope_id: episode.id.clone(),
            source: "anidb".to_string(),
            external_id: "18562".to_string(),
            provenance: "anibridge".to_string(),
            source_scope: Some("R".to_string()),
        }],
    )
    .await
    .expect("replace scoped ids should succeed");

    let collection_ids = ShowRepository::list_collection_external_ids(&shows, &collection.id)
        .await
        .expect("collection ids should load");
    assert_eq!(collection_ids.len(), 1);
    assert_eq!(collection_ids[0].scope_id, collection.id);
    assert_eq!(collection_ids[0].source, "anilist");
    assert_eq!(collection_ids[0].external_id, "176301");
    assert_eq!(collection_ids[0].source_scope.as_deref(), Some("R"));

    let episode_ids = ShowRepository::list_episode_external_ids(&shows, &episode.id)
        .await
        .expect("episode ids should load");
    assert_eq!(episode_ids.len(), 1);
    assert_eq!(episode_ids[0].scope_id, episode.id);
    assert_eq!(episode_ids[0].source, "anidb");
    assert_eq!(episode_ids[0].external_id, "18562");
    assert_eq!(episode_ids[0].source_scope.as_deref(), Some("R"));

    TitleRepository::update_title_hydrated_metadata(
        &catalog,
        &title.id,
        TitleMetadataUpdate {
            metadata_language: Some("eng".to_string()),
            metadata_fetched_at: Some(Utc::now().to_rfc3339()),
            extra_external_ids: vec![ExternalId::new("anidb".to_string(), "18562".to_string())],
            ..TitleMetadataUpdate::default()
        },
    )
    .await
    .expect("hydrated title metadata should persist title-level AniDB");

    let hydrated_title = TitleRepository::get_by_id(&catalog, &title.id)
        .await
        .expect("hydrated title should load")
        .expect("hydrated title should exist");
    assert!(
        hydrated_title
            .external_ids
            .iter()
            .any(|external_id| { external_id.source == "anidb" && external_id.value == "18562" })
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn release_metadata_enum_canonicalization_migration_normalizes_legacy_values() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE media_files (
            id TEXT PRIMARY KEY,
            source_type TEXT,
            video_codec TEXT,
            video_codec_parsed TEXT,
            audio_codec_parsed TEXT
        )",
    )
    .execute(&pool)
    .await
    .expect("media_files fixture table should be created");

    for statement in [
        "CREATE TABLE quality_profile_source_allowlist (
            profile_id TEXT NOT NULL,
            source TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (profile_id, source)
        )",
        "CREATE TABLE quality_profile_source_blocklist (
            profile_id TEXT NOT NULL,
            source TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (profile_id, source)
        )",
        "CREATE TABLE quality_profile_audio_codec_allowlist (
            profile_id TEXT NOT NULL,
            codec TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (profile_id, codec)
        )",
        "CREATE TABLE quality_profile_audio_codec_blocklist (
            profile_id TEXT NOT NULL,
            codec TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (profile_id, codec)
        )",
    ] {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("quality profile fixture table should be created");
    }

    sqlx::query(
        "INSERT INTO media_files
            (id, source_type, video_codec, video_codec_parsed, audio_codec_parsed)
         VALUES
            ('known', 'webdl', 'x264', 'HEVC', 'DTS-HD MA'),
            ('unknown', 'mystery-source', 'mystery-video', 'mystery-parsed', 'mystery-audio')",
    )
    .execute(&pool)
    .await
    .expect("media file fixture rows should be inserted");

    sqlx::query(
        "INSERT INTO quality_profile_source_allowlist(profile_id, source, created_at)
         VALUES
            ('p1', 'webdl', '2026-01-01T00:00:00Z'),
            ('p1', 'WEB-DL', '2026-01-02T00:00:00Z'),
            ('p1', 'not-a-source', '2026-01-03T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("source allowlist fixture rows should be inserted");

    sqlx::query(
        "INSERT INTO quality_profile_source_blocklist(profile_id, source, created_at)
         VALUES
            ('p1', 'bdmv', '2026-01-01T00:00:00Z'),
            ('p1', 'BRDISK', '2026-01-02T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("source blocklist fixture rows should be inserted");

    sqlx::query(
        "INSERT INTO quality_profile_audio_codec_allowlist(profile_id, codec, created_at)
         VALUES
            ('p1', 'DTS-HD MA', '2026-01-01T00:00:00Z'),
            ('p1', 'DTSMA', '2026-01-02T00:00:00Z'),
            ('p1', 'not-a-codec', '2026-01-03T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("audio allowlist fixture rows should be inserted");

    sqlx::query(
        "INSERT INTO quality_profile_audio_codec_blocklist(profile_id, codec, created_at)
         VALUES
            ('p1', 'DD+', '2026-01-01T00:00:00Z'),
            ('p1', 'DDP', '2026-01-02T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("audio blocklist fixture rows should be inserted");

    run_embedded_migration(
        &pool,
        rolled_up_migration_section(
            include_str!(
                "../../../scryer/src/db/migrations/0125_0_16_release_rollup_pre_notification_target_hook.sql"
            ),
            "migrations/0125_release_metadata_enum_canonicalization.sql",
        ),
    )
    .await;

    let known_media: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT source_type, video_codec, video_codec_parsed, audio_codec_parsed
               FROM media_files
              WHERE id = 'known'",
    )
    .fetch_one(&pool)
    .await
    .expect("known media row should remain");
    assert_eq!(
        known_media,
        (
            Some("WEB-DL".to_string()),
            Some("H.264".to_string()),
            Some("H.265".to_string()),
            Some("DTSMA".to_string())
        )
    );

    let unknown_media: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT source_type, video_codec, video_codec_parsed, audio_codec_parsed
               FROM media_files
              WHERE id = 'unknown'",
    )
    .fetch_one(&pool)
    .await
    .expect("unknown media row should remain");
    assert_eq!(
        unknown_media,
        (
            Some("mystery-source".to_string()),
            Some("mystery-video".to_string()),
            Some("mystery-parsed".to_string()),
            Some("mystery-audio".to_string())
        )
    );

    let source_allowlist: Vec<String> =
        sqlx::query_scalar("SELECT source FROM quality_profile_source_allowlist ORDER BY source")
            .fetch_all(&pool)
            .await
            .expect("source allowlist should query");
    assert_eq!(source_allowlist, vec!["WEB-DL".to_string()]);

    let source_blocklist: Vec<String> =
        sqlx::query_scalar("SELECT source FROM quality_profile_source_blocklist ORDER BY source")
            .fetch_all(&pool)
            .await
            .expect("source blocklist should query");
    assert_eq!(source_blocklist, vec!["BRDISK".to_string()]);

    let audio_allowlist: Vec<String> = sqlx::query_scalar(
        "SELECT codec FROM quality_profile_audio_codec_allowlist ORDER BY codec",
    )
    .fetch_all(&pool)
    .await
    .expect("audio allowlist should query");
    assert_eq!(audio_allowlist, vec!["DTSMA".to_string()]);

    let audio_blocklist: Vec<String> = sqlx::query_scalar(
        "SELECT codec FROM quality_profile_audio_codec_blocklist ORDER BY codec",
    )
    .fetch_all(&pool)
    .await
    .expect("audio blocklist should query");
    assert_eq!(audio_blocklist, vec!["DDP".to_string()]);
}

#[test]
fn embedded_migration_bundle_includes_external_import_monitor_snapshot_chunk_table() {
    let keys = crate::migrations::list_embedded_migration_keys();
    assert!(
        keys.iter()
            .any(|key| key == "0117_external_import_monitor_snapshot_chunks"),
        "embedded migration bundle is missing 0117_external_import_monitor_snapshot_chunks: {keys:?}"
    );
    assert!(
        keys.iter().any(|key| key == "0140_0.17_release_rollup"),
        "embedded migration bundle is missing 0140_0.17_release_rollup: {keys:?}"
    );
}

#[tokio::test]
async fn additional_managed_file_role_migration_defaults_existing_rows() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE media_files (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            file_path TEXT NOT NULL,
            size_bytes INTEGER NOT NULL,
            quality_label TEXT,
            scan_status TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("legacy media_files should be created");
    sqlx::query(
        "CREATE TABLE download_submissions (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            facet TEXT NOT NULL,
            download_client_type TEXT NOT NULL,
            download_client_item_id TEXT NOT NULL,
            submitted_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("legacy download_submissions should be created");
    sqlx::query(
        "INSERT INTO media_files
         (id, title_id, file_path, size_bytes, scan_status, created_at)
         VALUES ('file-1', 'title-1', '/library/Movie.mkv', 1024, 'scanned', '2026-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("legacy media file should insert");
    sqlx::query(
        "INSERT INTO download_submissions
         (id, title_id, facet, download_client_type, download_client_item_id, submitted_at)
         VALUES ('submission-1', 'title-1', 'movie', 'nzbget', 'job-1', '2026-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("legacy submission should insert");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0129_additional_managed_file_roles.sql"),
    )
    .await;

    let role: String = sqlx::query_scalar("SELECT role FROM media_files WHERE id = 'file-1'")
        .fetch_one(&pool)
        .await
        .expect("media file role should load");
    assert_eq!(role, "primary");

    let purpose: String =
        sqlx::query_scalar("SELECT purpose FROM download_submissions WHERE id = 'submission-1'")
            .fetch_one(&pool)
            .await
            .expect("download submission purpose should load");
    assert_eq!(purpose, "standard");
}

#[tokio::test]
async fn review_regression_download_client_identity_migration_deduplicates_legacy_submissions() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE download_submissions (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            facet TEXT NOT NULL,
            download_client_type TEXT NOT NULL,
            download_client_item_id TEXT NOT NULL,
            source_title TEXT,
            submitted_at TEXT NOT NULL,
            collection_id TEXT,
            tracked_state TEXT,
            tracked_state_at TEXT,
            source_hint TEXT,
            source_kind TEXT,
            request_signature TEXT,
            episode_id TEXT
        )",
    )
    .execute(&pool)
    .await
    .expect("legacy download_submissions should be created");
    sqlx::query(
        "CREATE TABLE download_queue_commands (
            id TEXT PRIMARY KEY,
            action TEXT NOT NULL,
            client_type TEXT NOT NULL,
            download_client_item_id TEXT NOT NULL,
            is_history INTEGER NOT NULL,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("legacy download_queue_commands should be created");

    for (id, submitted_at) in [
        ("old-submission", "2025-01-01T00:00:00Z"),
        ("new-submission", "2025-01-02T00:00:00Z"),
    ] {
        sqlx::query(
            "INSERT INTO download_submissions
             (id, title_id, facet, download_client_type, download_client_item_id, submitted_at)
             VALUES (?, 'title-1', 'series', 'sabnzbd', 'native-id-1', ?)",
        )
        .bind(id)
        .bind(submitted_at)
        .execute(&pool)
        .await
        .expect("legacy submission should insert");
    }

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0087_download_queue_client_identity.sql"),
    )
    .await;

    let kept_id: String = sqlx::query_scalar("SELECT id FROM download_submissions")
        .fetch_one(&pool)
        .await
        .expect("migrated submission should exist");
    assert_eq!(kept_id, "new-submission");

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM download_submissions")
        .fetch_one(&pool)
        .await
        .expect("migrated submission count should load");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn review_regression_release_name_blocklist_watershed_resets_legacy_failed_state() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE blocklist (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            source_title TEXT,
            source_hint TEXT,
            quality TEXT,
            download_id TEXT,
            reason TEXT,
            data_json TEXT,
            created_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("blocklist table should be created");
    sqlx::query(
        "CREATE TABLE release_download_attempts (
            id TEXT PRIMARY KEY,
            title_id TEXT,
            source_hint TEXT,
            source_title TEXT,
            outcome TEXT NOT NULL,
            error_message TEXT,
            source_password TEXT,
            attempted_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("release attempts table should be created");
    sqlx::query(
        "CREATE TABLE download_submissions (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            facet TEXT NOT NULL,
            download_client_id TEXT NOT NULL DEFAULT '',
            download_client_type TEXT NOT NULL,
            download_client_item_id TEXT NOT NULL,
            source_title TEXT,
            submitted_at TEXT NOT NULL,
            collection_id TEXT,
            tracked_state TEXT,
            tracked_state_at TEXT,
            source_hint TEXT,
            source_kind TEXT,
            request_signature TEXT,
            episode_id TEXT
        )",
    )
    .execute(&pool)
    .await
    .expect("download submissions table should be created");

    sqlx::query(
        "INSERT INTO blocklist
         (id, title_id, source_title, created_at)
         VALUES ('block-1', 'title-1', 'pals.s05.720p.bluray.dd5.1.x264-ntb', '2025-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("blocklist row should insert");
    sqlx::query(
        "INSERT INTO release_download_attempts
         (id, title_id, source_hint, source_title, outcome, attempted_at)
         VALUES
         ('failed-1', 'title-1', 'weaver-1', 'pals.s05.720p.bluray.dd5.1.x264-ntb', 'failed', '2025-01-01T00:00:00Z'),
         ('success-1', 'title-1', 'weaver-1', 'pals.s05.720p.bluray.dd5.1.x264-ntb', 'success', '2025-01-01T01:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("release attempts should insert");
    sqlx::query(
        "INSERT INTO download_submissions
         (id, title_id, facet, download_client_id, download_client_type, download_client_item_id, source_title, submitted_at, tracked_state, tracked_state_at, source_hint, request_signature)
         VALUES
         ('stub-failed', '', '', 'primary', 'weaver', 'job-1', NULL, '2025-01-01T00:00:00Z', 'failed', '2025-01-01T00:05:00Z', NULL, NULL),
         ('rich-failed', 'title-1', 'series', 'primary', 'weaver', 'job-2', 'Pals.S05.720p.BluRay.DD5.1.x264-NTb', '2025-01-01T00:00:00Z', 'failed', '2025-01-01T00:05:00Z', 'weaver://job-2', 'sig-2')",
    )
    .execute(&pool)
    .await
    .expect("download submissions should insert");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0102_release_name_blocklist_watershed.sql"),
    )
    .await;

    let blocklist_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM blocklist")
        .fetch_one(&pool)
        .await
        .expect("blocklist count should load");
    assert_eq!(blocklist_count, 0);

    let failed_attempt_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM release_download_attempts WHERE outcome = 'failed'",
    )
    .fetch_one(&pool)
    .await
    .expect("failed attempt count should load");
    assert_eq!(failed_attempt_count, 0);

    let successful_attempt_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM release_download_attempts WHERE outcome = 'success'",
    )
    .fetch_one(&pool)
    .await
    .expect("successful attempt count should load");
    assert_eq!(successful_attempt_count, 1);

    let blank_stub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM download_submissions WHERE id = 'stub-failed'")
            .fetch_one(&pool)
            .await
            .expect("blank stub count should load");
    assert_eq!(blank_stub_count, 0);

    let rich_failed_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM download_submissions WHERE id = 'rich-failed'")
            .fetch_one(&pool)
            .await
            .expect("rich failed submission count should load");
    assert_eq!(rich_failed_count, 1);
}

#[tokio::test]
async fn review_regression_download_submission_episode_links_cascade_with_parent_records() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .expect("foreign keys should enable");
    sqlx::query(
        "CREATE TABLE download_submissions (
            id TEXT PRIMARY KEY,
            download_client_id TEXT NOT NULL DEFAULT '',
            download_client_type TEXT NOT NULL,
            download_client_item_id TEXT NOT NULL,
            UNIQUE(download_client_id, download_client_type, download_client_item_id)
        )",
    )
    .execute(&pool)
    .await
    .expect("download_submissions should be created");
    sqlx::query("CREATE TABLE episodes (id TEXT PRIMARY KEY)")
        .execute(&pool)
        .await
        .expect("episodes should be created");

    run_embedded_migration(
        &pool,
        include_str!(
            "../../../scryer/src/db/migrations/0089_download_submission_episode_links.sql"
        ),
    )
    .await;

    sqlx::query(
        "INSERT INTO download_submissions
         (id, download_client_id, download_client_type, download_client_item_id)
         VALUES ('submission-1', 'client-1', 'sabnzbd', 'native-id-1')",
    )
    .execute(&pool)
    .await
    .expect("submission should insert");
    sqlx::query("INSERT INTO episodes (id) VALUES ('episode-1')")
        .execute(&pool)
        .await
        .expect("episode should insert");
    sqlx::query(
        "INSERT INTO download_submission_episode_links
         (download_client_id, download_client_type, download_client_item_id, episode_id)
         VALUES ('client-1', 'sabnzbd', 'native-id-1', 'episode-1')",
    )
    .execute(&pool)
    .await
    .expect("episode link should insert");

    sqlx::query("DELETE FROM download_submissions WHERE id = 'submission-1'")
        .execute(&pool)
        .await
        .expect("submission should delete");
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM download_submission_episode_links")
        .fetch_one(&pool)
        .await
        .expect("link count should load");
    assert_eq!(count, 0);

    sqlx::query(
        "INSERT INTO download_submissions
         (id, download_client_id, download_client_type, download_client_item_id)
         VALUES ('submission-2', 'client-1', 'sabnzbd', 'native-id-1')",
    )
    .execute(&pool)
    .await
    .expect("submission should reinsert");
    sqlx::query(
        "INSERT INTO download_submission_episode_links
         (download_client_id, download_client_type, download_client_item_id, episode_id)
         VALUES ('client-1', 'sabnzbd', 'native-id-1', 'episode-1')",
    )
    .execute(&pool)
    .await
    .expect("episode link should reinsert");
    sqlx::query("DELETE FROM episodes WHERE id = 'episode-1'")
        .execute(&pool)
        .await
        .expect("episode should delete");
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM download_submission_episode_links")
        .fetch_one(&pool)
        .await
        .expect("link count should load");
    // Episode deletion does not cascade — the link table is a submission-time
    // audit record and outlives episode catalog churn. Cascade applies only
    // to the download_submissions parent.
    assert_eq!(
        count, 1,
        "link survives episode deletion: episode_id has no FK cascade"
    );
}

#[tokio::test]
async fn subtitle_provider_facets_this_build_does_not_know_are_kept_and_match_nothing() {
    let (services, _db) = single_connection_services("scryer_subtitle_unknown_facets").await;
    let store =
        SubtitleProviderConfigStore::new(services.datastore(), services.encryption_key_state());
    let now = Utc::now();
    let stored = ["unknown", "movie"];
    let config = SubtitleProviderConfig {
        id: "subtitle-provider-1".to_string(),
        name: "Subtitles".to_string(),
        provider_type: "mock".to_string(),
        config_json: "{}".to_string(),
        enabled_facets: scryer_domain::StoredFacets::read(stored),
        is_enabled: true,
        last_health_status: None,
        last_error: None,
        last_error_at: None,
        disabled_until: None,
        created_at: now,
        updated_at: now,
    };
    SubtitleProviderConfigRepository::create(&store, config)
        .await
        .expect("subtitle provider should be created");
    let renamed = SubtitleProviderConfigRepository::update(
        &store,
        SubtitleProviderConfigUpdate {
            id: "subtitle-provider-1".to_string(),
            name: Some("Renamed".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("subtitle provider should update");
    assert_eq!(renamed.enabled_facets.to_strings(), stored);
    assert_eq!(
        renamed.enabled_facets.known().collect::<Vec<_>>(),
        [&MediaFacet::Movie]
    );
}

#[tokio::test]
async fn review_regression_subtitle_provider_update_sets_and_clears_disabled_until() {
    let (services, db) = single_connection_services("scryer_subtitle_disabled_until").await;
    let store =
        SubtitleProviderConfigStore::new(services.datastore(), services.encryption_key_state());
    let now = Utc::now();
    let config = SubtitleProviderConfig {
        id: "subtitle-provider-1".to_string(),
        name: "Subtitles".to_string(),
        provider_type: "mock".to_string(),
        config_json: "{}".to_string(),
        enabled_facets: scryer_domain::StoredFacets::read(["movie"]),
        is_enabled: true,
        last_health_status: None,
        last_error: None,
        last_error_at: None,
        disabled_until: None,
        created_at: now,
        updated_at: now,
    };
    SubtitleProviderConfigRepository::create(&store, config)
        .await
        .expect("subtitle provider should be created");

    let disabled_until = chrono::DateTime::parse_from_rfc3339("2030-01-02T03:04:05Z")
        .expect("fixed timestamp should parse")
        .with_timezone(&Utc);
    let updated = SubtitleProviderConfigRepository::update(
        &store,
        SubtitleProviderConfigUpdate {
            id: "subtitle-provider-1".to_string(),
            disabled_until: Some(Some(disabled_until)),
            ..Default::default()
        },
    )
    .await
    .expect("subtitle provider disabled_until should update");
    assert_eq!(updated.disabled_until, Some(disabled_until));

    let updated = SubtitleProviderConfigRepository::update(
        &store,
        SubtitleProviderConfigUpdate {
            id: "subtitle-provider-1".to_string(),
            disabled_until: Some(None),
            ..Default::default()
        },
    )
    .await
    .expect("subtitle provider disabled_until should clear");
    assert_eq!(updated.disabled_until, None);

    let _ = std::fs::remove_file(db);
}

const SAMPLE_LISTING_JSON: &str = r#"{"published_at":"2026-01-02T03:04:05Z","votes":{"up":7,"down":1},"password_protected":false,"languages":["en"],"extra":{"sample":"value"}}"#;

/// The listing snapshot a grab froze must come back byte-for-byte from the
/// submission row that import-time scoring later reads.
#[tokio::test]
async fn download_submission_release_listing_snapshot_round_trips() {
    let (services, db) = temp_services("scryer_submission_release_listing").await;
    let submissions = DownloadSubmissionStore::new(services.datastore());

    submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-listing".to_string(),
            facet: "movie".to_string(),
            download_client_id: Some("client-listing".to_string()),
            download_client_type: "sabnzbd".to_string(),
            download_client_item_id: "job-listing".to_string(),
            source_hint: None,
            source_provider_id: Some("indexer-listing".to_string()),
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Sample.Listing.2026.1080p-GRP".to_string()),
            info_hash: None,
            release_size_bytes: Some(4_096),
            release_listing_json: Some(SAMPLE_LISTING_JSON.to_string()),
            request_signature: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            scope: SubmissionScope::Title,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("submission with a listing snapshot should persist");
    submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-listing".to_string(),
            facet: "movie".to_string(),
            download_client_id: Some("client-listing".to_string()),
            download_client_type: "sabnzbd".to_string(),
            download_client_item_id: "job-without-listing".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Sample.Unlisted.2026.1080p-GRP".to_string()),
            info_hash: None,
            release_size_bytes: None,
            release_listing_json: None,
            request_signature: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            scope: SubmissionScope::Title,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("submission without a listing snapshot should persist");

    let with_listing = submissions
        .find_by_client_item_id(&ClientJobLocator::new(
            Some("client-listing"),
            "sabnzbd",
            "job-listing",
        ))
        .await
        .expect("lookup should succeed")
        .expect("submission should exist");
    assert_eq!(
        with_listing.release_listing_json.as_deref(),
        Some(SAMPLE_LISTING_JSON)
    );
    let without_listing = submissions
        .find_by_client_item_id(&ClientJobLocator::new(
            Some("client-listing"),
            "sabnzbd",
            "job-without-listing",
        ))
        .await
        .expect("lookup should succeed")
        .expect("submission should exist");
    assert_eq!(without_listing.release_listing_json, None);

    let _ = std::fs::remove_file(db);
}

/// A parked release keeps its listing snapshot through standby, a
/// re-observation of the same release, promotion, and the grab.
#[tokio::test]
async fn pending_release_listing_snapshot_survives_park_standby_and_promotion() {
    let (services, db) = temp_services("scryer_pending_release_listing").await;
    let pending_store =
        PendingReleaseStore::new(services.datastore(), services.encryption_key_state());
    let now = Utc::now().to_rfc3339();
    let parked = scryer_application::PendingRelease {
        id: "pending-listing".to_string(),
        wanted_item_id: "wanted-listing".to_string(),
        title_id: "title-listing".to_string(),
        release_title: "Sample.Listing.2026.1080p-GRP".to_string(),
        release_url: Some("https://indexer.invalid/listing.nzb".to_string()),
        source_kind: None,
        release_size_bytes: Some(4_096),
        release_score: 800,
        scoring_log_json: None,
        indexer_source: Some("indexer-listing".to_string()),
        indexer_id: None,
        release_guid: Some("guid-listing".to_string()),
        added_at: now.clone(),
        last_observed_at: now.clone(),
        delay_until: now.clone(),
        status: scryer_application::PendingReleaseStatus::Waiting,
        grabbed_at: None,
        source_password: None,
        published_at: Some("2026-01-02T03:04:05Z".to_string()),
        info_hash: None,
        seed_minimums: Default::default(),
        seeders: None,
        release_identity: "guid:indexer-listing:guid-listing".to_string(),
        coverage_identity: "scope:wanted-listing".to_string(),
        role: scryer_application::PendingReleaseRole::Primary,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: Some(SAMPLE_LISTING_JSON.to_string()),
        http_release: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    let id = PendingReleaseRepository::insert_pending_release(&pending_store, &parked)
        .await
        .expect("parked release should insert");

    let read_listing = |id: String| {
        let pending_store = &pending_store;
        async move {
            PendingReleaseRepository::get_pending_release(pending_store, &id)
                .await
                .expect("pending release should load")
                .expect("pending release should exist")
                .release_listing_json
        }
    };
    assert_eq!(
        read_listing(id.clone()).await.as_deref(),
        Some(SAMPLE_LISTING_JSON)
    );

    use scryer_application::PendingReleaseStatus;
    assert!(
        PendingReleaseRepository::compare_and_set_pending_release_status(
            &pending_store,
            &id,
            PendingReleaseStatus::Waiting,
            PendingReleaseStatus::Standby,
            None,
        )
        .await
        .expect("standby transition should succeed")
    );
    PendingReleaseRepository::update_pending_release_delay_until(&pending_store, &id, &now)
        .await
        .expect("delay should update");
    // A later sighting of the same release rewrites the row in place.
    let reobserved_id = PendingReleaseRepository::insert_pending_release(
        &pending_store,
        &scryer_application::PendingRelease {
            id: "pending-listing-reobserved".to_string(),
            release_score: 810,
            ..parked.clone()
        },
    )
    .await
    .expect("re-observation should upsert");
    assert_eq!(
        reobserved_id, id,
        "the re-observation reuses the parked row"
    );
    assert_eq!(
        read_listing(id.clone()).await.as_deref(),
        Some(SAMPLE_LISTING_JSON)
    );

    assert!(
        PendingReleaseRepository::compare_and_set_pending_release_status(
            &pending_store,
            &id,
            PendingReleaseStatus::Standby,
            PendingReleaseStatus::Processing,
            None,
        )
        .await
        .expect("promotion claim should succeed")
    );
    PendingReleaseRepository::update_pending_release_status(
        &pending_store,
        &id,
        PendingReleaseStatus::Grabbed,
        Some(&now),
    )
    .await
    .expect("grab should record");
    assert_eq!(
        read_listing(id.clone()).await.as_deref(),
        Some(SAMPLE_LISTING_JSON),
        "status transitions never clear the frozen listing"
    );

    let _ = std::fs::remove_file(db);
}

/// The imported file carries the listing snapshot through the updates that
/// rewrite its other columns; a row written before the column reads `None`.
#[tokio::test]
async fn media_file_release_listing_snapshot_survives_analysis_and_signature_updates() {
    let (services, db) = temp_services("scryer_media_file_release_listing").await;
    let catalog = title_store(&services);
    let media_files = media_file_store(&services);

    let title = make_test_title("title-media-listing", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let file_id = media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/library/Sample.Listing.2026.mkv".to_string(),
            size_bytes: 4_096,
            scoring_log: Some("[]".to_string()),
            release_listing_json: Some(SAMPLE_LISTING_JSON.to_string()),
            ..Default::default()
        })
        .await
        .expect("media file should insert");

    media_files
        .update_media_file_analysis(
            &file_id,
            scryer_application::MediaFileAnalysis {
                video_width: Some(1920),
                video_height: Some(1080),
                audio_codec: Some("aac".to_string()),
                duration_seconds: Some(60),
                ..Default::default()
            },
        )
        .await
        .expect("analysis should write");
    media_files
        .update_media_file_source_signature(
            &file_id,
            8_192,
            Some("unix_mtime_nsec_v1".to_string()),
            Some("3:4".to_string()),
        )
        .await
        .expect("source signature should refresh");

    let media_file = media_files
        .get_media_file_by_id(&file_id)
        .await
        .expect("lookup should succeed")
        .expect("media file should exist");
    assert_eq!(media_file.video_width, Some(1920));
    assert_eq!(media_file.size_bytes, 8_192);
    assert_eq!(
        media_file.release_listing_json.as_deref(),
        Some(SAMPLE_LISTING_JSON)
    );
    let listed = media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("listing should succeed");
    assert_eq!(
        listed
            .iter()
            .find(|file| file.id == file_id)
            .and_then(|file| file.release_listing_json.as_deref()),
        Some(SAMPLE_LISTING_JSON)
    );

    // Written the way every row imported before the column was.
    sqlx::query(
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, role, created_at)
         VALUES (?, ?, ?, ?, 'primary', ?)",
    )
    .bind("media-file-before-listing")
    .bind(&title.id)
    .bind("/library/Sample.Earlier.2025.mkv")
    .bind(1_024_i64)
    .bind(Utc::now().to_rfc3339())
    .execute(services.pool())
    .await
    .expect("pre-column media file should insert");
    let earlier = media_files
        .get_media_file_by_id("media-file-before-listing")
        .await
        .expect("lookup should succeed")
        .expect("pre-column media file should exist");
    assert_eq!(earlier.release_listing_json, None);

    let _ = std::fs::remove_file(db);
}

/// Migration 0263 gave `episodes` a `tmdb_id` column: the provider identity of
/// a TMDB-primary series' episodes, which have no TVDB id. Proves it round
/// trips through insert, lookup and a targeted update, that an update naming
/// only other fields leaves it alone, and that a row written without it (the
/// shape of every pre-0263 row) reads back as `None`.
#[tokio::test]
async fn episode_tmdb_id_round_trips_and_legacy_rows_read_back_as_none() {
    let (services, db) = temp_services("scryer_episode_tmdb_id").await;
    let catalog = title_store(&services);
    let shows = show_store(&services);

    let mut title = make_test_title("title-tmdb-series", None);
    title.facet = MediaFacet::Series;
    title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    title.external_ids = vec![ExternalId::with_kind("tmdb", "series", "1399")];
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let episode = Episode {
        layout: None,
        id: "episode-tmdb-s01e01".to_string(),
        title_id: title.id.clone(),
        collection_id: None,
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some("1".to_string()),
        season_number: Some("1".to_string()),
        episode_label: Some("S01E01".to_string()),
        title: Some("Pilot".to_string()),
        air_date: Some("2026-01-01".to_string()),
        duration_seconds: Some(3_600),
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: Some("63056".to_string()),
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    };
    ShowRepository::create_episode(&shows, episode.clone())
        .await
        .expect("episode should insert");

    let loaded = ShowRepository::get_episode_by_id(&shows, &episode.id)
        .await
        .expect("episode should load")
        .expect("episode should exist");
    assert_eq!(loaded.tvdb_id, None);
    assert_eq!(loaded.tmdb_id.as_deref(), Some("63056"));

    let renamed = ShowRepository::update_episode(
        &shows,
        &episode.id,
        EpisodeUpdate {
            title: Some(Some("Winter Is Coming".to_string())),
            ..EpisodeUpdate::default()
        },
    )
    .await
    .expect("an update naming other fields should succeed");
    assert_eq!(renamed.tmdb_id.as_deref(), Some("63056"));

    let refreshed = ShowRepository::update_episode(
        &shows,
        &episode.id,
        EpisodeUpdate {
            tmdb_id: Some(Some("63057".to_string())),
            ..EpisodeUpdate::default()
        },
    )
    .await
    .expect("a tmdb id update should succeed");
    assert_eq!(refreshed.tmdb_id.as_deref(), Some("63057"));
    let listed = ShowRepository::list_episodes_for_title(&shows, &title.id)
        .await
        .expect("episodes should list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].tmdb_id.as_deref(), Some("63057"));

    // Written the way every row inserted before 0263 was: no tmdb_id column.
    sqlx::query(
        "INSERT INTO episodes
         (id, title_id, episode_type, episode_number, season_number, tvdb_id,
          has_multi_audio, has_subtitle, monitored, created_at)
         VALUES (?, ?, 'standard', '2', '1', '1234568', 0, 0, 1, ?)",
    )
    .bind("episode-legacy-s01e02")
    .bind(&title.id)
    .bind(Utc::now().to_rfc3339())
    .execute(services.pool())
    .await
    .expect("legacy episode should insert");
    let legacy = ShowRepository::get_episode_by_id(&shows, "episode-legacy-s01e02")
        .await
        .expect("legacy episode should load")
        .expect("legacy episode should exist");
    assert_eq!(legacy.tvdb_id.as_deref(), Some("1234568"));
    assert_eq!(legacy.tmdb_id, None);

    let _ = std::fs::remove_file(db);
}

async fn seed_history_events(pool: &sqlx::SqlitePool, old: usize, recent: usize) {
    let now = Utc::now();
    let mut tx = pool.begin().await.expect("begin seed");
    for index in 0..old + recent {
        let occurred_at = if index < old {
            now - chrono::Duration::days(60)
        } else {
            now - chrono::Duration::days(1)
        };
        sqlx::query(
            "INSERT INTO history_events (id, event_type, message, occurred_at, created_at)
             VALUES (?, 'synthetic', 'synthetic', ?, ?)",
        )
        .bind(format!("event-{index:06}"))
        .bind(occurred_at.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(&mut *tx)
        .await
        .expect("seed history event");
    }
    tx.commit().await.expect("commit seed");
}

async fn history_event_ids(pool: &sqlx::SqlitePool) -> Vec<String> {
    sqlx::query_scalar::<_, String>("SELECT id FROM history_events ORDER BY id")
        .fetch_all(pool)
        .await
        .expect("list history events")
}

/// The bounded prune removes exactly the rows one unbounded `DELETE` did,
/// across several batches, and reports the same count.
#[tokio::test]
async fn housekeeping_batched_retention_deletes_the_same_rows_as_one_statement() {
    let (old_path, old_db) = temp_services("scryer_housekeeping_unbounded_prune").await;
    let (new_path, new_db) = temp_services("scryer_housekeeping_batched_prune").await;
    // More than two batches of old rows, plus rows that must survive.
    let (old, recent) = (11_003, 517);
    seed_history_events(old_path.pool(), old, recent).await;
    seed_history_events(new_path.pool(), old, recent).await;

    let cutoff = (Utc::now() - chrono::Duration::days(30)).to_rfc3339();
    let unbounded = sqlx::query("DELETE FROM history_events WHERE occurred_at < ?")
        .bind(&cutoff)
        .execute(old_path.pool())
        .await
        .expect("unbounded prune")
        .rows_affected();
    let batched = housekeeping_store(&new_path)
        .delete_history_events_older_than(30)
        .await
        .expect("batched prune");

    assert_eq!(u64::from(batched), unbounded);
    assert_eq!(batched as usize, old);
    assert_eq!(
        history_event_ids(new_path.pool()).await,
        history_event_ids(old_path.pool()).await
    );
    assert_eq!(history_event_ids(new_path.pool()).await.len(), recent);

    // Nothing left to prune: still the same answer.
    assert_eq!(
        housekeeping_store(&new_path)
            .delete_history_events_older_than(30)
            .await
            .expect("idle prune"),
        0
    );

    let _ = std::fs::remove_file(old_db);
    let _ = std::fs::remove_file(new_db);
}

/// Attempts of every outcome, `pending` included, age out on the attempt
/// retention; newer attempts of every outcome stay. The prune seeks the
/// outcome index rather than scanning the table.
#[tokio::test]
async fn housekeeping_prunes_release_attempts_of_every_outcome_past_retention() {
    let (services, db) = temp_services("scryer_housekeeping_release_attempts").await;
    let now = Utc::now();
    let mut seeded = 0;
    for outcome in ["success", "failed", "pending"] {
        for (age_days, label) in [(120, "old"), (5, "recent")] {
            seeded += 1;
            let attempted_at = (now - chrono::Duration::days(age_days)).to_rfc3339();
            sqlx::query(
                "INSERT INTO release_download_attempts
                     (id, title_id, source_hint, source_title, outcome,
                      attempted_at, created_at, updated_at)
                 VALUES (?, NULL, NULL, 'Lantern.Cove.S01E01.1080p.WEB-DL', ?, ?, ?, ?)",
            )
            .bind(format!("attempt-{outcome}-{label}"))
            .bind(outcome)
            .bind(&attempted_at)
            .bind(&attempted_at)
            .bind(&attempted_at)
            .execute(services.pool())
            .await
            .expect("seed release attempt");
        }
    }
    assert_eq!(seeded, 6);

    let deleted = housekeeping_store(&services)
        .delete_release_attempts_older_than(90)
        .await
        .expect("prune release attempts");
    assert_eq!(deleted, 3);
    let remaining: Vec<String> =
        sqlx::query_scalar("SELECT id FROM release_download_attempts ORDER BY id")
            .fetch_all(services.pool())
            .await
            .expect("list attempts");
    assert_eq!(
        remaining,
        vec![
            "attempt-failed-recent".to_string(),
            "attempt-pending-recent".to_string(),
            "attempt-success-recent".to_string(),
        ]
    );

    let plan: Vec<String> = sqlx::query(
        "EXPLAIN QUERY PLAN SELECT id FROM release_download_attempts
          WHERE outcome IN ('success', 'failed', 'pending') AND attempted_at < ?",
    )
    .bind(now.to_rfc3339())
    .fetch_all(services.pool())
    .await
    .expect("query plan")
    .iter()
    .map(|row| sqlx::Row::get::<String, _>(row, "detail"))
    .collect();
    assert!(
        plan.iter()
            .any(|line| line.contains("idx_release_download_attempts_outcome_attempted")),
        "the prune must seek the outcome index: {plan:#?}"
    );

    let _ = std::fs::remove_file(db);
}

/// A title id list longer than one SQLite statement accepts is deleted, in
/// one transaction, instead of failing on the bind limit.
#[tokio::test]
async fn housekeeping_title_id_deletes_accept_lists_past_the_bind_limit() {
    let (services, db) = temp_services("scryer_housekeeping_title_id_chunks").await;
    let catalog = title_store(&services);
    let kept = make_test_title("title-kept", None);
    TitleRepository::create(&catalog, kept)
        .await
        .expect("kept title");
    let mut title_ids = Vec::new();
    for index in 0..3 {
        let title = make_test_title(&format!("title-gone-{index}"), None);
        title_ids.push(title.id.clone());
        TitleRepository::create(&catalog, title)
            .await
            .expect("deleted title");
    }
    let now = Utc::now().to_rfc3339();
    for (id, title_id) in [
        ("attempt-kept", "title-kept"),
        ("attempt-gone-0", "title-gone-0"),
        ("attempt-gone-1", "title-gone-1"),
        ("attempt-gone-2", "title-gone-2"),
    ] {
        sqlx::query(
            "INSERT INTO release_download_attempts
             (id, title_id, outcome, attempted_at, created_at, updated_at)
             VALUES (?, ?, 'failed', ?, ?, ?)",
        )
        .bind(id)
        .bind(title_id)
        .bind(&now)
        .bind(&now)
        .bind(&now)
        .execute(services.pool())
        .await
        .expect("seed attempt");
    }
    // Pad the list past SQLite's 32,766 binds with ids nothing matches.
    title_ids.extend((0..40_000).map(|index| format!("title-absent-{index:05}")));

    let deleted = housekeeping_store(&services)
        .delete_release_attempts_for_title_ids(&title_ids)
        .await
        .expect("delete past the bind limit");
    assert_eq!(deleted, 3);
    let remaining =
        sqlx::query_scalar::<_, String>("SELECT id FROM release_download_attempts ORDER BY id")
            .fetch_all(services.pool())
            .await
            .expect("list attempts");
    assert_eq!(remaining, vec!["attempt-kept".to_string()]);

    let _ = std::fs::remove_file(db);
}

/// The narrow pending-release reads answer exactly what the full lists they
/// replace would: the existence checks match the lists' emptiness, and the
/// indexerless page walk returns the same rows as filtering the full list.
#[tokio::test]
async fn pending_release_narrow_reads_match_the_full_lists() {
    use scryer_application::PendingReleaseStatus;

    let (services, db) = temp_services("scryer_pending_release_narrow_reads").await;
    let pending_store =
        PendingReleaseStore::new(services.datastore(), services.encryption_key_state());
    let now = Utc::now();
    let past = (now - chrono::Duration::hours(2)).to_rfc3339();
    let future = (now + chrono::Duration::hours(2)).to_rfc3339();
    let now_text = now.to_rfc3339();

    let row = |key: &str, delay_until: &str, indexer_id: Option<&str>| {
        scryer_application::PendingRelease {
            id: format!("pending-{key}"),
            wanted_item_id: format!("wanted-{key}"),
            title_id: "title-lantern-cove".to_string(),
            release_title: format!("Lantern.Cove.S01E0{}.1080p-GRP", key.len()),
            release_url: Some(format!("https://indexer.invalid/{key}.nzb")),
            source_kind: None,
            release_size_bytes: Some(1_024),
            release_score: 100,
            scoring_log_json: None,
            indexer_source: Some("indexer-a".to_string()),
            indexer_id: indexer_id.map(str::to_string),
            release_guid: Some(format!("guid-{key}")),
            added_at: past.clone(),
            last_observed_at: past.clone(),
            delay_until: delay_until.to_string(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: format!("guid:indexer-a:guid-{key}"),
            coverage_identity: format!("scope:wanted-{key}"),
            role: scryer_application::PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            http_release: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    };

    let check = |label: &'static str| {
        let pending_store = &pending_store;
        let now_text = now_text.clone();
        async move {
            let waiting = PendingReleaseRepository::list_waiting_pending_releases(pending_store)
                .await
                .expect("waiting list");
            let expired =
                PendingReleaseRepository::list_expired_pending_releases(pending_store, &now_text)
                    .await
                    .expect("expired list");
            assert_eq!(
                PendingReleaseRepository::has_expired_pending_releases(pending_store, &now_text)
                    .await
                    .expect("has expired"),
                !expired.is_empty(),
                "{label}: has_expired"
            );
            let mut expected: Vec<String> = waiting
                .iter()
                .filter(|row| row.indexer_id.is_none())
                .map(|row| row.id.clone())
                .collect();
            expected.sort();
            // Page size 2 forces the keyset walk across several pages.
            let mut walked = Vec::new();
            let mut after: Option<String> = None;
            loop {
                let page = PendingReleaseRepository::list_waiting_indexerless_pending_releases(
                    pending_store,
                    after.as_deref(),
                    2,
                )
                .await
                .expect("indexerless page");
                if page.is_empty() {
                    break;
                }
                after = page.last().map(|row| row.id.clone());
                walked.extend(page.into_iter().map(|row| row.id));
            }
            assert_eq!(walked, expected, "{label}: indexerless walk");
        }
    };

    check("empty").await;

    let mut ids = Vec::new();
    for (key, delay, indexer) in [
        ("a", future.as_str(), None),
        ("bb", future.as_str(), Some("indexer-1")),
        ("ccc", future.as_str(), None),
        ("dddd", future.as_str(), None),
        ("eeeee", future.as_str(), None),
    ] {
        ids.push(
            PendingReleaseRepository::insert_pending_release(
                &pending_store,
                &row(key, delay, indexer),
            )
            .await
            .expect("insert pending release"),
        );
    }
    check("only future waiting rows").await;

    // Standby and terminal rows: standby still counts as waiting, terminal
    // rows count for nothing.
    for (id, status) in [
        (&ids[2], PendingReleaseStatus::Standby),
        (&ids[3], PendingReleaseStatus::Grabbed),
    ] {
        assert!(
            PendingReleaseRepository::compare_and_set_pending_release_status(
                &pending_store,
                id,
                PendingReleaseStatus::Waiting,
                status,
                None,
            )
            .await
            .expect("status transition")
        );
    }
    check("standby and grabbed rows").await;

    // A standby row whose delay has passed is not expired; a waiting one is.
    PendingReleaseRepository::update_pending_release_delay_until(&pending_store, &ids[2], &past)
        .await
        .expect("standby delay");
    check("past-due standby only").await;
    PendingReleaseRepository::update_pending_release_delay_until(&pending_store, &ids[0], &past)
        .await
        .expect("waiting delay");
    check("past-due waiting row").await;

    let _ = std::fs::remove_file(db);
}

/// A begun attempt is one `pending` row; settling writes the outcome onto that
/// row, so nothing is left `pending` and the failure lookups still see it.
#[tokio::test]
async fn a_begun_release_attempt_is_settled_in_place() {
    let (services, db) = temp_services("scryer_release_attempt_settle").await;
    services
        .set_encryption_key(crate::encryption::EncryptionKey::from_bytes([23; 32]))
        .await
        .expect("encryption key should configure");
    let release_store = ReleaseStore::new(services.datastore(), services.encryption_key_state());
    title_store(&services)
        .create_or_get_existing(make_test_title("title-harbor-lights", None))
        .await
        .expect("title should insert");
    let live_url = "https://indexer.invalid/api?t=get&id=harbor-lights&apikey=live-indexer-key";

    let id = ReleaseAttemptRepository::begin_release_attempt(
        &release_store,
        Some("title-harbor-lights".to_string()),
        Some(live_url.to_string()),
        Some("Harbor.Lights.2031.1080p.WEB-DL".to_string()),
        Some("nzb-password".to_string()),
    )
    .await
    .expect("attempt should begin")
    .expect("the store keeps a row to settle");
    ReleaseAttemptRepository::settle_release_attempt(
        &release_store,
        &id,
        ReleaseDownloadAttemptOutcome::Failed,
        Some("client refused".to_string()),
    )
    .await
    .expect("attempt should settle");

    let rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, outcome, error_message, source_hint FROM release_download_attempts",
    )
    .fetch_all(services.pool())
    .await
    .expect("attempts readable");
    assert_eq!(
        rows,
        vec![(
            id,
            "failed".to_string(),
            Some("client refused".to_string()),
            Some(
                "https://indexer.invalid/api?t=get&id=harbor-lights&apikey=[redacted]".to_string()
            ),
        )]
    );
    let failures = ReleaseAttemptRepository::list_failed_release_signatures_for_title(
        &release_store,
        "title-harbor-lights",
        10,
    )
    .await
    .expect("failures list");
    assert_eq!(failures.len(), 1);
    let password = ReleaseAttemptRepository::get_latest_source_password(
        &release_store,
        Some("title-harbor-lights"),
        Some(live_url),
        None,
    )
    .await
    .expect("password lookup");
    assert_eq!(password.as_deref(), Some("nzb-password"));

    let _ = std::fs::remove_file(db);
}

/// Blocks are kept forever. A retention run with every history window long
/// past leaves release blocks and bad-file blocks alone, while it still prunes
/// ordinary history of the same age.
#[tokio::test]
async fn housekeeping_retention_keeps_blocklist_rows_and_still_prunes_history() {
    let (services, db) = temp_services("scryer_housekeeping_blocklist_kept").await;
    title_store(&services)
        .create(make_test_title("title-kept-blocks", None))
        .await
        .expect("seed title");

    let ancient = (Utc::now() - chrono::Duration::days(3_650)).to_rfc3339();
    for (id, info_hash, content_hash) in [
        ("block-release", None, None),
        (
            "block-torrent",
            Some("0123456789abcdef0123456789abcdef01234567"),
            None,
        ),
        ("block-bad-file", None, Some("synthetic-sample-hash")),
    ] {
        sqlx::query(
            "INSERT INTO blocklist
                 (id, title_id, release_name, normalized_release_name, indexer_id,
                  info_hash, reason, created_at, content_scheme, content_size_bytes,
                  content_sample_bytes, content_sample_blake3, content_blocks_imports)
             VALUES (?, 'title-kept-blocks', ?, ?, 'indexer-1', ?, 'synthetic', ?,
                     ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(format!("Lantern.Cove.S01E01.{id}"))
        .bind(format!("lantern.cove.s01e01.{id}"))
        .bind(info_hash)
        .bind(&ancient)
        .bind(content_hash.map(|_| "blake3-sample-v1"))
        .bind(content_hash.map(|_| 4_096_i64))
        .bind(content_hash.map(|_| 1_024_i64))
        .bind(content_hash)
        .bind(content_hash.is_some())
        .execute(services.pool())
        .await
        .expect("seed blocklist row");
    }
    seed_history_events(services.pool(), 4, 2).await;

    let store = housekeeping_store(&services);
    store
        .delete_stale_workflow_operations(1, 1)
        .await
        .expect("workflow prune");
    store
        .delete_release_decisions_older_than(1)
        .await
        .expect("decision prune");
    store
        .delete_release_attempts_older_than(1)
        .await
        .expect("attempt prune");
    let history_deleted = store
        .delete_history_events_older_than(30)
        .await
        .expect("history prune");
    store
        .delete_title_history_older_than(1)
        .await
        .expect("title history prune");
    store
        .delete_download_import_artifacts_older_than(1)
        .await
        .expect("artifact prune");
    store
        .delete_terminal_imports_older_than(1)
        .await
        .expect("import prune");
    store
        .delete_terminal_download_queue_commands_older_than(1)
        .await
        .expect("queue command prune");
    store
        .delete_rule_set_history_older_than(1)
        .await
        .expect("rule history prune");
    store
        .delete_lifecycle_evaluation_runs_older_than(1)
        .await
        .expect("evaluation run prune");
    store
        .delete_held_lifecycle_action_runs_older_than(1)
        .await
        .expect("held run prune");

    assert_eq!(history_deleted, 4);
    assert_eq!(history_event_ids(services.pool()).await.len(), 2);
    let blocks: Vec<String> = sqlx::query_scalar("SELECT id FROM blocklist ORDER BY id")
        .fetch_all(services.pool())
        .await
        .expect("list blocklist");
    assert_eq!(
        blocks,
        vec![
            "block-bad-file".to_string(),
            "block-release".to_string(),
            "block-torrent".to_string(),
        ]
    );

    let _ = std::fs::remove_file(db);
}

/// A disc import's titles go with their import when it passes retention,
/// and an import still kept keeps its titles.
#[tokio::test]
async fn housekeeping_prunes_disc_titles_with_their_import() {
    let (services, db) = temp_services("scryer_housekeeping_disc_titles").await;
    let ancient = (Utc::now() - chrono::Duration::days(3_650)).to_rfc3339();
    let recent = Utc::now().to_rfc3339();
    for (id, status, at) in [
        ("import-old-done", "completed", &ancient),
        ("import-old-open", "running", &ancient),
        ("import-new-done", "completed", &recent),
    ] {
        sqlx::query(
            "INSERT INTO imports (
                id, source_system, source_ref, import_type, status, payload_json,
                created_at, updated_at
             ) VALUES (?, 'optical', ?, 'optical_disc', ?, '{}', ?, ?)",
        )
        .bind(id)
        .bind(format!("ref-{id}"))
        .bind(status)
        .bind(at)
        .bind(at)
        .execute(services.pool())
        .await
        .expect("seed import");
        for title in ["00800.mpls", "00801.mpls"] {
            sqlx::query(
                "INSERT INTO disc_import_titles
                     (import_id, disc_title_id, state, created_at, updated_at)
                 VALUES (?, ?, 'placed', ?, ?)",
            )
            .bind(id)
            .bind(title)
            .bind(at)
            .bind(at)
            .execute(services.pool())
            .await
            .expect("seed disc title");
        }
    }
    housekeeping_store(&services)
        .delete_terminal_imports_older_than(1)
        .await
        .expect("import prune");
    let kept: Vec<String> =
        sqlx::query_scalar("SELECT DISTINCT import_id FROM disc_import_titles ORDER BY import_id")
            .fetch_all(services.pool())
            .await
            .expect("list disc titles");
    assert_eq!(kept, ["import-new-done", "import-old-open"]);
    let imports: Vec<String> = sqlx::query_scalar("SELECT id FROM imports ORDER BY id")
        .fetch_all(services.pool())
        .await
        .expect("list imports");
    assert_eq!(imports, ["import-new-done", "import-old-open"]);
    let _ = std::fs::remove_file(db);
}

/// A report on a series movie's file waits for a new file of that series
/// movie. A file added for anything else in the series does not read as its
/// replacement.
#[tokio::test]
async fn a_series_movie_report_reads_replaced_only_by_a_file_of_that_series_movie() {
    use crate::BlocklistStore;
    use scryer_application::BlocklistRepository;
    use scryer_domain::{MediaIssueExecutionStatus, MediaIssueStatus};

    let (services, db) = temp_services("scryer_series_movie_report_replacement").await;
    let title = make_test_title("title-harbor-series", None);
    title_store(&services)
        .create(title.clone())
        .await
        .expect("seed title");
    let media_files = media_file_store(&services);
    let insert_file = |name: &'static str| {
        let media_files = &media_files;
        async move {
            media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: "title-harbor-series".to_string(),
                    file_path: format!("/library/Harbor Series/{name}"),
                    size_bytes: 4_096,
                    ..Default::default()
                })
                .await
                .expect("media file should insert")
        }
    };
    let reported_file = insert_file("Harbor.Film.mkv").await;

    let long_ago = (Utc::now() - chrono::Duration::days(1)).to_rfc3339();
    sqlx::query(
        "INSERT INTO movie_entities (id, title, created_at, updated_at)
         VALUES ('movie-entity-harbor', 'Harbor Film', ?, ?)",
    )
    .bind(&long_ago)
    .bind(&long_ago)
    .execute(services.pool())
    .await
    .expect("seed movie entity");
    sqlx::query(
        "INSERT INTO series_movie_links
             (id, series_title_id, movie_entity_id, created_at, updated_at)
         VALUES ('link-harbor-film', 'title-harbor-series', 'movie-entity-harbor', ?, ?)",
    )
    .bind(&long_ago)
    .bind(&long_ago)
    .execute(services.pool())
    .await
    .expect("seed series movie link");
    sqlx::query(
        "INSERT INTO media_issues
             (id, library_id, title_id, media_file_id, file_path_snapshot, file_version,
              content_scheme, size_bytes, sample_bytes, sample_blake3, reporter_user_id,
              reason, remediation, authorized_remediation, status,
              affected_series_movie_link_ids_json, execution_status, created_at, updated_at)
         VALUES ('issue-harbor-film', ?, 'title-harbor-series', ?, '/library/Harbor.Film.mkv',
                 'v1', 'blake3-sample-v1', 4096, 1024, 'synthetic-sample-hash', 'user-1',
                 'corrupted', 'recycle_and_search', 'recycle_and_search', 'approved',
                 '[\"link-harbor-film\"]', 'searching', ?, ?)",
    )
    .bind(&title.library_id)
    .bind(&reported_file)
    .bind(&long_ago)
    .bind(&long_ago)
    .execute(services.pool())
    .await
    .expect("seed report");

    let store = BlocklistStore::new(services.datastore());
    let execution_status = || async {
        let issues = store
            .list_media_issues(&title.library_id, Some(MediaIssueStatus::Approved), 10, 0)
            .await
            .expect("list reports");
        assert_eq!(issues.len(), 1);
        issues[0].execution_status
    };

    insert_file("Harbor.Series.S01E01.mkv").await;
    assert_eq!(
        execution_status().await,
        MediaIssueExecutionStatus::Searching,
        "a file for something else in the series is not the replacement"
    );

    let replacement = insert_file("Harbor.Film.Replacement.mkv").await;
    sqlx::query(
        "INSERT INTO file_series_movie_link_map (file_id, series_movie_link_id)
         VALUES (?, 'link-harbor-film')",
    )
    .bind(&replacement)
    .execute(services.pool())
    .await
    .expect("map the replacement to the series movie");
    assert_eq!(
        execution_status().await,
        MediaIssueExecutionStatus::ReplacementImported,
        "a new file of the reported series movie is the replacement"
    );

    let _ = std::fs::remove_file(db);
}
