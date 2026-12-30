use super::*;
use chrono::TimeZone;
use scryer_application::subtitles::SubtitleSearchBackoff;
use scryer_application::subtitles::profiles::{
    SubtitleAudioCondition, SubtitleLanguageProfile, SubtitleProfileCutoff, SubtitleProfileItem,
};
use scryer_application::subtitles::search_backoff::wanted_languages_key;
use scryer_application::subtitles::wanted::{SubtitleHearingImpaired, SubtitleLanguagePref};
use scryer_application::{
    MediaFileRepository, SubtitleDownloadRepository, SubtitleWantedRepository,
};
use scryer_infrastructure_library::media::libraries::state_store::{
    SubtitleDownloadStore, SubtitleWantedStore,
};

/// A movie with one file and a default profile that wants English, over the
/// real SQLite schema. Returns the title and the media file id.
async fn seed_missing_movie(ctx: &TestContext) -> (Title, String) {
    seed_typed_settings_definitions(ctx).await;
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    wanted
        .save_subtitle_profile(&SubtitleLanguageProfile {
            id: "default".to_string(),
            name: "Default".to_string(),
            items: vec![SubtitleProfileItem {
                language: SubtitleLanguagePref {
                    code: "eng".to_string(),
                    hearing_impaired: SubtitleHearingImpaired::Exclude,
                    forced: false,
                },
                audio: SubtitleAudioCondition::Any,
            }],
            cutoff: SubtitleProfileCutoff::None,
        })
        .await
        .unwrap();
    let title = create_catalog_title(
        ctx,
        "Missing Fixture",
        MediaFacet::Movie,
        vec![ExternalId::new("tmdb", "77001")],
        vec![],
        true,
    )
    .await;
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/synthetic/movies/Missing Fixture (2024)/Missing Fixture.mkv".to_string(),
            size_bytes: 1_024,
            quality_label: Some("1080p".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    (title, file_id)
}

/// Every row the list keeps for a title, with the time it was last written.
async fn stored_rows(ctx: &TestContext, title_id: &str) -> Vec<(String, String, String)> {
    sqlx::query(
        "SELECT media_file_id, due_at, updated_at FROM subtitle_missing
          WHERE title_id = ? ORDER BY media_file_id",
    )
    .bind(title_id)
    .fetch_all(ctx.db.pool())
    .await
    .unwrap()
    .into_iter()
    .map(|row| (row.get(0), row.get(1), row.get(2)))
    .collect()
}

/// What the worker keeps besides the rows: its marks, its rebuilds and its
/// event offset.
async fn worker_state(ctx: &TestContext) -> (i64, i64, Option<(i64, String)>) {
    let marks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM subtitle_missing_marks")
        .fetch_one(ctx.db.pool())
        .await
        .unwrap();
    let rebuilds: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM subtitle_missing_rebuilds")
        .fetch_one(ctx.db.pool())
        .await
        .unwrap();
    let offset = sqlx::query(
        "SELECT sequence, updated_at FROM event_subscriber_offsets
          WHERE subscriber_name = 'subtitle_missing'",
    )
    .fetch_optional(ctx.db.pool())
    .await
    .unwrap()
    .map(|row| (row.get(0), row.get(1)));
    (marks, rebuilds, offset)
}

// sqlite3.h, as bundled through sqlx.
const SQLITE_TRACE_STMT: std::ffi::c_uint = 0x01;

type TraceCallback = unsafe extern "C" fn(
    std::ffi::c_uint,
    *mut std::ffi::c_void,
    *mut std::ffi::c_void,
    *mut std::ffi::c_void,
) -> std::ffi::c_int;

unsafe extern "C" {
    fn sqlite3_trace_v2(
        db: *mut std::ffi::c_void,
        mask: std::ffi::c_uint,
        callback: Option<TraceCallback>,
        context: *mut std::ffi::c_void,
    ) -> std::ffi::c_int;
    fn sqlite3_stmt_readonly(stmt: *mut std::ffi::c_void) -> std::ffi::c_int;
}

/// Counts each statement that may write, a zero-row one included.
unsafe extern "C" fn count_write_statement(
    _event: std::ffi::c_uint,
    context: *mut std::ffi::c_void,
    stmt: *mut std::ffi::c_void,
    _sql: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    // SAFETY: SQLite passes the statement it is about to run and the context
    // given to sqlite3_trace_v2, a leaked counter that outlives the connection.
    unsafe {
        if sqlite3_stmt_readonly(stmt) == 0 {
            (*context.cast::<std::sync::atomic::AtomicU64>())
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
    0
}

/// A count of the statements that may write, run from now on over the
/// in-memory database's one connection: an UPDATE or DELETE that matches no
/// row counts as well. Read-only statements and BEGIN/COMMIT do not count.
async fn count_writes(ctx: &TestContext) -> &'static std::sync::atomic::AtomicU64 {
    let counter: &'static std::sync::atomic::AtomicU64 =
        Box::leak(Box::new(std::sync::atomic::AtomicU64::new(0)));
    let mut conn = ctx.db.pool().acquire().await.unwrap();
    let mut handle = conn.lock_handle().await.unwrap();
    let raw = handle.as_raw_handle().as_ptr().cast::<std::ffi::c_void>();
    // SAFETY: the handle is locked and open for the call; the counter is
    // never freed.
    let rc = unsafe {
        sqlite3_trace_v2(
            raw,
            SQLITE_TRACE_STMT,
            Some(count_write_statement),
            std::ptr::from_ref(counter).cast_mut().cast(),
        )
    };
    assert_eq!(rc, 0, "sqlite3_trace_v2");
    counter
}

/// A backoff written with nanoseconds moves its row once; later recomputes
/// and the repair pass find the stored row right and write nothing.
#[tokio::test]
async fn a_backoff_with_nanoseconds_is_stored_once() {
    let ctx = TestContext::new().await;
    let (title, file_id) = seed_missing_movie(&ctx).await;
    let ids = vec![title.id.clone()];
    assert_eq!(ctx.app.recompute_subtitle_missing(&ids).await.unwrap(), 1);

    let file = ctx
        .media_files
        .list_media_files_for_titles(&ids)
        .await
        .unwrap()
        .into_iter()
        .find(|file| file.id == file_id)
        .unwrap();
    let pref = SubtitleLanguagePref {
        code: "eng".to_string(),
        hearing_impaired: SubtitleHearingImpaired::Exclude,
        forced: false,
    };
    let backoff = SubtitleSearchBackoff::after_empty_search(
        None,
        &file,
        &pref,
        &wanted_languages_key(std::slice::from_ref(&pref)),
        "",
        Utc.timestamp_opt(1_900_000_000, 123_456_789).unwrap(),
    );
    assert!(backoff.retry_after.contains(".123456789"));
    ctx.library_state
        .subtitle_downloads
        .apply_search_backoffs(&file_id, std::slice::from_ref(&backoff), &[])
        .await
        .unwrap();

    assert_eq!(ctx.app.recompute_subtitle_missing(&ids).await.unwrap(), 1);
    let written = stored_rows(&ctx, &title.id).await;
    assert_eq!(ctx.app.recompute_subtitle_missing(&ids).await.unwrap(), 0);
    assert_eq!(
        ctx.app
            .repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        stored_rows(&ctx, &title.id).await,
        written,
        "nothing rewritten"
    );

    let row = SubtitleWantedStore::new(ctx.db.datastore())
        .list_subtitle_missing_for_titles(&ids)
        .await
        .unwrap()
        .remove(0);
    let retry_after = chrono::DateTime::parse_from_rfc3339(&backoff.retry_after)
        .unwrap()
        .with_timezone(&Utc);
    assert!(
        row.due_at >= retry_after,
        "never due before the backoff ends"
    );
    assert_eq!(row.due_at.timestamp_subsec_nanos(), 0);
}

/// A worker pass with no events, marks or rebuilds to work through, and a
/// repair over a list that is right, write nothing.
#[tokio::test]
async fn an_idle_worker_pass_and_a_repair_of_a_right_list_write_nothing() {
    let ctx = TestContext::new().await;
    let (title, _) = seed_missing_movie(&ctx).await;
    // Work through everything the setup left: the events, any marks and the
    // first rebuild.
    let mut offset = 0;
    loop {
        let (read_to, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
        offset = read_to;
        if !more {
            break;
        }
    }
    let rows = stored_rows(&ctx, &title.id).await;
    assert_eq!(rows.len(), 1, "the file misses English");
    let state = worker_state(&ctx).await;
    assert_eq!((state.0, state.1), (0, 0), "no marks or rebuilds are left");

    let writes = count_writes(&ctx).await;
    let (again, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
    assert_eq!((again, more), (offset, false));
    assert_eq!(
        ctx.app
            .repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        writes.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no statement that writes ran, not even one that matched no row"
    );
    assert_eq!(stored_rows(&ctx, &title.id).await, rows);
    assert_eq!(worker_state(&ctx).await, state);

    // The count sees a write that matches no row.
    sqlx::query("UPDATE subtitle_missing SET due_at = due_at WHERE media_file_id = 'none'")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    assert_eq!(writes.load(std::sync::atomic::Ordering::SeqCst), 1);
}

/// A title marked for the list is worked out by the next pass, and the mark
/// is cleared, over the real SQLite schema.
#[tokio::test]
async fn a_marked_title_is_worked_out_and_its_mark_cleared() {
    let ctx = TestContext::new().await;
    let (title, _) = seed_missing_movie(&ctx).await;
    let mut offset = 0;
    loop {
        let (read_to, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
        offset = read_to;
        if !more {
            break;
        }
    }
    sqlx::query("DELETE FROM subtitle_missing WHERE title_id = ?")
        .bind(&title.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    SubtitleWantedStore::new(ctx.db.datastore())
        .mark_subtitle_missing_titles(std::slice::from_ref(&title.id), 1)
        .await
        .unwrap();
    assert_eq!(worker_state(&ctx).await.0, 1);

    ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
    assert_eq!(stored_rows(&ctx, &title.id).await.len(), 1);
    assert_eq!(worker_state(&ctx).await.0, 0, "the mark is cleared");
}

/// The library and sort name the list keeps for a title.
async fn stored_placement(ctx: &TestContext, title_id: &str) -> Vec<(String, String)> {
    sqlx::query("SELECT library_id, sort_title FROM subtitle_missing WHERE title_id = ?")
        .bind(title_id)
        .fetch_all(ctx.db.pool())
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect()
}

/// A rename and a library move reach the list through the events the worker
/// follows, without waiting for the daily repair.
#[tokio::test]
async fn a_rename_and_a_library_move_reach_the_list_through_followed_events() {
    let ctx = TestContext::new().await;
    let (title, _) = seed_missing_movie(&ctx).await;
    let mut offset = 0;
    loop {
        let (read_to, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
        offset = read_to;
        if !more {
            break;
        }
    }
    let before = stored_placement(&ctx, &title.id).await;
    assert_eq!(before.len(), 1);

    let user = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .update_title_metadata(
            &user,
            &title.id,
            Some("Renamed Fixture".to_string()),
            None,
            None,
        )
        .await
        .unwrap();
    let (offset, _) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
    assert_eq!(
        stored_placement(&ctx, &title.id).await,
        vec![(before[0].0.clone(), "renamed fixture".to_string())],
        "the rename's TitleUpdated event re-sorts the row"
    );

    let root = tempfile::tempdir().unwrap();
    let library = ctx
        .libraries
        .create(
            scryer_domain::Library {
                id: Id::new().0,
                name: "Synthetic Archive".to_string(),
                slug: "synthetic-archive".to_string(),
                facet: MediaFacet::Movie,
                is_default: false,
                roots: Vec::new(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            vec![LibraryRootDraft {
                id: None,
                path: root.path().to_string_lossy().to_string(),
                is_default: true,
            }],
        )
        .await
        .unwrap();
    ctx.titles
        .transfer_to_library(&title.id, &library.id, &library.roots[0].id, None, &[])
        .await
        .unwrap();
    let snapshot = scryer_domain::TitleContextSnapshot {
        title_name: "Renamed Fixture".to_string(),
        facet: MediaFacet::Movie,
        external_ids: Default::default(),
        poster_url: None,
        year: None,
    };
    ctx.app
        .append_domain_event(NewDomainEvent {
            event_id: "synthetic-title-moved".into(),
            occurred_at: Utc::now(),
            actor_kind: DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "Fixture system".into(),
            title_id: Some(title.id.clone()),
            facet: Some(MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: DomainEventStream::Title {
                title_id: title.id.clone(),
            },
            payload: DomainEventPayload::TitleMoved(scryer_domain::TitleMovedEventData {
                title: snapshot,
                operation_id: "synthetic-operation".into(),
                operation_type: "move".into(),
                mode: "move".into(),
                source_title_id: title.id.clone(),
                source_title_name: "Renamed Fixture".into(),
                source_library_id: before[0].0.clone(),
                source_library_name: "Movies".into(),
                destination_library_id: library.id.clone(),
                destination_library_name: "Synthetic Archive".into(),
                source_root_id: "synthetic-source-root".into(),
                destination_root_id: library.roots[0].id.clone(),
                source_path: None,
                destination_path: None,
                completed_with_warnings: false,
                detail: None,
                media_updates: Vec::new(),
            }),
        })
        .await
        .unwrap();
    ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
    assert_eq!(
        stored_placement(&ctx, &title.id).await,
        vec![(library.id.clone(), "renamed fixture".to_string())],
        "the move's TitleMoved event carries the row to the new library"
    );
}

fn synthetic_download(
    id: &str,
    title_id: &str,
    file_id: &str,
    path: &str,
) -> scryer_domain::SubtitleDownload {
    scryer_domain::SubtitleDownload {
        id: id.to_string(),
        media_file_id: file_id.to_string(),
        title_id: title_id.to_string(),
        episode_id: None,
        source_kind: scryer_domain::ExternalSubtitleSourceKind::Downloaded,
        language: "eng".to_string(),
        provider: Some("synthetic".to_string()),
        provider_file_id: Some(format!("{id}-file")),
        file_path: path.to_string(),
        score: Some(90),
        hearing_impaired: false,
        forced: false,
        ai_translated: false,
        machine_translated: false,
        uploader: None,
        release_info: None,
        synced: false,
        downloaded_at: Utc::now().to_rfc3339(),
    }
}

async fn upgrade_rows(ctx: &TestContext) -> Vec<String> {
    sqlx::query_scalar("SELECT subtitle_download_id FROM subtitle_upgrades ORDER BY 1")
        .fetch_all(ctx.db.pool())
        .await
        .unwrap()
}

/// An upgrade records the new subtitle and drops the replaced one and its
/// upgrade row together; turning upgrades off clears every row at once.
#[tokio::test]
async fn an_upgrade_record_replaces_the_old_row_and_its_watch_in_one_write() {
    let ctx = TestContext::new().await;
    let (title, file_id) = seed_missing_movie(&ctx).await;
    let downloads = SubtitleDownloadStore::new(ctx.db.datastore());
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    let old = synthetic_download("old-sub", &title.id, &file_id, "/synthetic/old.eng.srt");
    let other = synthetic_download("other-sub", &title.id, &file_id, "/synthetic/other.fre.srt");
    downloads.insert(&old).await.unwrap();
    downloads.insert(&other).await.unwrap();
    let now = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0).unwrap();
    for id in ["old-sub", "other-sub"] {
        wanted
            .save_subtitle_upgrade(
                &scryer_application::subtitles::upgrade::SubtitleUpgradeRow {
                    subtitle_download_id: id.to_string(),
                    media_file_id: file_id.clone(),
                    title_id: title.id.clone(),
                    score: 90,
                    content_hash: "synthetic".to_string(),
                    attempts: 0,
                    due_at: now,
                    expires_at: now + Duration::days(7),
                },
            )
            .await
            .unwrap();
    }

    let new = synthetic_download("new-sub", &title.id, &file_id, "/synthetic/old.eng.srt");
    downloads.replace_upgraded(&new, "old-sub").await.unwrap();
    let mut ids = downloads
        .list_for_media_file(&file_id)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    ids.sort();
    assert_eq!(ids, vec!["new-sub".to_string(), "other-sub".to_string()]);
    assert_eq!(upgrade_rows(&ctx).await, vec!["other-sub".to_string()]);

    wanted.clear_subtitle_upgrades().await.unwrap();
    assert!(upgrade_rows(&ctx).await.is_empty());
}

/// A facet turned off for the instance is left out of the due rows, so its
/// rows neither fill the page nor go away.
#[tokio::test]
async fn due_upgrades_leave_out_a_skipped_facet_and_keep_its_rows() {
    let ctx = TestContext::new().await;
    let (movie, movie_file) = seed_missing_movie(&ctx).await;
    let series = create_catalog_title(
        &ctx,
        "Watched Series Fixture",
        MediaFacet::Series,
        vec![ExternalId::new("tvdb", "77002")],
        vec![],
        true,
    )
    .await;
    let series_file = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: series.id.clone(),
            file_path: "/synthetic/series/Watched Series Fixture/S01E01.mkv".to_string(),
            size_bytes: 1_024,
            quality_label: Some("1080p".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    let downloads = SubtitleDownloadStore::new(ctx.db.datastore());
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    let now = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0).unwrap();
    for (id, title, file, minutes_due) in [
        ("movie-sub", &movie, &movie_file, 10),
        ("series-sub", &series, &series_file, 5),
    ] {
        let path = format!("/synthetic/{id}.eng.srt");
        downloads
            .insert(&synthetic_download(id, &title.id, file, &path))
            .await
            .unwrap();
        wanted
            .save_subtitle_upgrade(
                &scryer_application::subtitles::upgrade::SubtitleUpgradeRow {
                    subtitle_download_id: id.to_string(),
                    media_file_id: file.clone(),
                    title_id: title.id.clone(),
                    score: 90,
                    content_hash: "synthetic".to_string(),
                    attempts: 0,
                    due_at: now - Duration::minutes(minutes_due),
                    expires_at: now + Duration::days(7),
                },
            )
            .await
            .unwrap();
    }

    for (skip, first) in [
        (vec![], "movie-sub"),
        (vec![MediaFacet::Movie], "series-sub"),
    ] {
        let due = wanted
            .list_due_subtitle_upgrades(now, &skip, 1)
            .await
            .unwrap();
        assert_eq!(
            due.iter()
                .map(|row| row.subtitle_download_id.as_str())
                .collect::<Vec<_>>(),
            vec![first]
        );
    }
    assert_eq!(upgrade_rows(&ctx).await, vec!["movie-sub", "series-sub"]);
}

/// A subtitle the operator adjusted keeps its row, id and provider details,
/// takes the synced flag, is marked adjusted, and is never upgraded again;
/// other subtitles keep their watch. A discovered subtitle stays discovered.
#[tokio::test]
async fn an_adjusted_subtitle_keeps_its_row_and_stops_upgrading() {
    let ctx = TestContext::new().await;
    let (title, file_id) = seed_missing_movie(&ctx).await;
    let downloads = SubtitleDownloadStore::new(ctx.db.datastore());
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    let adjusted = synthetic_download("adjusted-sub", &title.id, &file_id, "/synthetic/a.eng.srt");
    let other = synthetic_download("kept-sub", &title.id, &file_id, "/synthetic/a.fre.srt");
    downloads.insert(&adjusted).await.unwrap();
    downloads.insert(&other).await.unwrap();
    let now = chrono::DateTime::from_timestamp(Utc::now().timestamp(), 0).unwrap();
    for id in ["adjusted-sub", "kept-sub"] {
        wanted
            .save_subtitle_upgrade(
                &scryer_application::subtitles::upgrade::SubtitleUpgradeRow {
                    subtitle_download_id: id.to_string(),
                    media_file_id: file_id.clone(),
                    title_id: title.id.clone(),
                    score: 90,
                    content_hash: "synthetic".to_string(),
                    attempts: 0,
                    due_at: now,
                    expires_at: now + Duration::days(7),
                },
            )
            .await
            .unwrap();
    }

    downloads
        .record_adjusted("adjusted-sub", Some(true))
        .await
        .unwrap();
    let rows = downloads.list_for_media_file(&file_id).await.unwrap();
    let row = rows.iter().find(|row| row.id == "adjusted-sub").unwrap();
    assert!(row.synced);
    assert_eq!(row.file_path, "/synthetic/a.eng.srt");
    assert_eq!(
        row.source_kind,
        scryer_domain::ExternalSubtitleSourceKind::Adjusted
    );
    assert_eq!(row.provider, adjusted.provider);
    assert_eq!(row.provider_file_id, adjusted.provider_file_id);
    assert_eq!(row.score, adjusted.score);
    assert_eq!(rows.len(), 2);
    assert_eq!(upgrade_rows(&ctx).await, vec!["kept-sub".to_string()]);

    downloads.record_adjusted("kept-sub", None).await.unwrap();
    assert!(upgrade_rows(&ctx).await.is_empty());

    let mut found = synthetic_download("found-sub", &title.id, &file_id, "/synthetic/a.ger.srt");
    found.source_kind = scryer_domain::ExternalSubtitleSourceKind::Discovered;
    found.provider = None;
    found.provider_file_id = None;
    downloads.insert(&found).await.unwrap();
    downloads
        .record_adjusted("found-sub", Some(true))
        .await
        .unwrap();
    let rows = downloads.list_for_media_file(&file_id).await.unwrap();
    let row = rows.iter().find(|row| row.id == "found-sub").unwrap();
    assert_eq!(
        row.source_kind,
        scryer_domain::ExternalSubtitleSourceKind::Discovered
    );
}

/// Adds a title with one file to the list's fixtures.
async fn add_missing_title(
    ctx: &TestContext,
    name: &str,
    facet: MediaFacet,
    monitored: bool,
) -> String {
    let title = create_catalog_title(ctx, name, facet, vec![], vec![], monitored).await;
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/synthetic/{name}/{name}.mkv"),
            size_bytes: 1_024,
            quality_label: Some("1080p".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    title.id
}

/// The Wanted page pages monitored files in SQL, one library after another,
/// by title, season and episode; counts only them; keeps to the facets asked for; and
/// holds nothing for a viewer who manages no library's subtitles.
#[tokio::test]
async fn the_wanted_page_pages_monitored_files_by_library_and_title() {
    let ctx = TestContext::new().await;
    let (movie, _) = seed_missing_movie(&ctx).await;
    let mut ids = vec![movie.id.clone()];
    ids.push(add_missing_title(&ctx, "Zulu", MediaFacet::Movie, true).await);
    ids.push(add_missing_title(&ctx, "alpha", MediaFacet::Movie, true).await);
    ids.push(add_missing_title(&ctx, "Unwatched", MediaFacet::Movie, false).await);
    ids.push(add_missing_title(&ctx, "Series Fixture", MediaFacet::Series, true).await);
    ctx.app.recompute_subtitle_missing(&ids).await.unwrap();

    let admin = User::new_admin("subtitle-wanted-admin");
    let mut names = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = ctx
            .app
            .list_subtitle_missing_page(
                &admin,
                &[],
                &[],
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
                cursor.as_deref(),
                2,
            )
            .await
            .unwrap();
        assert!(page.rows.len() <= 2);
        names.extend(page.rows.iter().map(|row| row.title_name.clone()));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    let movie_library = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let series_library = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let movies = vec!["alpha", "Missing Fixture", "Zulu"];
    let expected: Vec<&str> = if movie_library < series_library {
        movies.into_iter().chain(["Series Fixture"]).collect()
    } else {
        std::iter::once("Series Fixture").chain(movies).collect()
    };
    assert_eq!(names, expected, "unmonitored files stay off the page");
    assert_eq!(
        ctx.app
            .count_subtitle_missing(
                &admin,
                &[],
                &[],
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any
            )
            .await
            .unwrap(),
        4
    );
    // A library list past the bind limit is counted in parts that add up,
    // a library named twice counted once.
    let mut many = (0..40_000)
        .map(|index| format!("synthetic-library-{index}"))
        .collect::<Vec<_>>();
    many.extend([
        movie_library.to_string(),
        series_library.to_string(),
        movie_library.to_string(),
    ]);
    assert_eq!(
        SubtitleWantedStore::new(ctx.db.datastore())
            .count_subtitle_missing(
                &many,
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any
            )
            .await
            .unwrap(),
        4
    );

    let series = ctx
        .app
        .list_subtitle_missing_page(
            &admin,
            &[MediaFacet::Series],
            &[],
            scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
            None,
            50,
        )
        .await
        .unwrap();
    assert_eq!(series.rows.len(), 1);
    assert_eq!(series.rows[0].title_name, "Series Fixture");
    assert!(series.rows[0].file_path.ends_with("Series Fixture.mkv"));
    assert_eq!(
        ctx.app
            .count_subtitle_missing(
                &admin,
                &[MediaFacet::Movie],
                &[],
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any
            )
            .await
            .unwrap(),
        3
    );

    let error = ctx
        .app
        .list_subtitle_missing_page(
            &admin,
            &[],
            &[],
            scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
            Some("not-a-cursor"),
            2,
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some("SUBTITLES_MISSING_CURSOR_INVALID")
    );

    let mut viewer = User::new_admin("subtitle-wanted-viewer");
    viewer.authorization = scryer_domain::UserAuthorization {
        loaded: true,
        ..Default::default()
    };
    let none = ctx
        .app
        .list_subtitle_missing_page(
            &viewer,
            &[],
            &[],
            scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
            None,
            50,
        )
        .await
        .unwrap();
    assert!(none.rows.is_empty());
    assert_eq!(
        ctx.app
            .count_subtitle_missing(
                &viewer,
                &[],
                &[],
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any
            )
            .await
            .unwrap(),
        0
    );
}

/// A series' files are listed by season and episode number, whatever order
/// they were added in, and the order holds from one page to the next.
#[tokio::test]
async fn the_wanted_page_lists_a_series_by_season_and_episode() {
    let ctx = TestContext::new().await;
    seed_missing_movie(&ctx).await;
    let title = create_catalog_title(
        &ctx,
        "Series Fixture",
        MediaFacet::Series,
        vec![],
        vec![],
        true,
    )
    .await;
    for (season, episode) in [(2, 1), (1, 10), (1, 2)] {
        let file_id = ctx
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/synthetic/Series Fixture/S{season}E{episode}.mkv"),
                size_bytes: 1_024,
                quality_label: Some("1080p".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        let created = ctx
            .shows
            .create_episode(Episode {
                layout: None,
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_id: None,
                episode_type: EpisodeType::Standard,
                episode_number: Some(episode.to_string()),
                season_number: Some(season.to_string()),
                episode_label: None,
                title: None,
                air_date: None,
                duration_seconds: None,
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: None,
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: None,
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .unwrap();
        ctx.media_files
            .link_file_to_episode(&file_id, &created.id)
            .await
            .unwrap();
    }
    ctx.app
        .recompute_subtitle_missing(std::slice::from_ref(&title.id))
        .await
        .unwrap();

    let admin = User::new_admin("subtitle-order-admin");
    let mut paths = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = ctx
            .app
            .list_subtitle_missing_page(
                &admin,
                &[MediaFacet::Series],
                &[],
                scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
                cursor.as_deref(),
                1,
            )
            .await
            .unwrap();
        paths.extend(page.rows.iter().map(|row| row.file_path.clone()));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert_eq!(
        paths,
        [
            "/synthetic/Series Fixture/S1E2.mkv",
            "/synthetic/Series Fixture/S1E10.mkv",
            "/synthetic/Series Fixture/S2E1.mkv",
        ]
    );
}

/// Selected files of a facet turned off for the instance are refused, as
/// the search of the whole list leaves them out; nothing is queued.
#[tokio::test]
async fn a_selected_file_of_a_facet_turned_off_is_refused() {
    let ctx = TestContext::new().await;
    let (movie, file_id) = seed_missing_movie(&ctx).await;
    ctx.app
        .recompute_subtitle_missing(std::slice::from_ref(&movie.id))
        .await
        .unwrap();
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "ui.disabled_facets",
            None,
            r#"["movie"]"#.to_string(),
            "integration_test",
            None,
        )
        .await
        .expect("turn the movie facet off");
    let admin = User::new_admin("subtitle-facet-admin");
    let error = ctx
        .app
        .start_subtitle_missing_search(
            &admin,
            vec![file_id],
            vec![],
            vec![],
            scryer_application::subtitles::missing::SubtitleMissingOcrFilter::Any,
        )
        .await
        .unwrap_err();
    assert_eq!(error.validation_reason(), Some("SETTINGS_FACET_DISABLED"));
    assert!(ctx.app.active_job_runs(&admin).await.unwrap().is_empty());
}

/// Runs one operation as `user`, with `file` as the `$file` upload when given.
async fn subtitle_tool_exec(
    ctx: &TestContext,
    user: &User,
    query: &str,
    mut variables: Value,
    file: Option<(&str, &[u8])>,
) -> Value {
    if file.is_some() {
        // As in a multipart request, the upload fills a variable sent as null.
        variables["file"] = Value::Null;
    }
    let mut request = graphql_turbo::Request::new(query)
        .variables(graphql_turbo::Variables::from_json(variables))
        .data(user.clone());
    if let Some((filename, content)) = file {
        let mut stored = tempfile::tempfile().expect("create the upload");
        std::io::Write::write_all(&mut stored, content).expect("write the upload");
        let placed = request.set_upload(
            "variables.file",
            graphql_turbo::UploadValue {
                filename: filename.to_string(),
                content_type: None,
                content: graphql_turbo::UploadFile::new(stored).expect("open the upload"),
            },
        );
        assert!(placed, "the variable takes the upload");
    }
    serde_json::to_value(ctx.schema.execute(request).await).expect("serialize gql response")
}

#[tokio::test]
async fn subtitle_tools_upload_and_preview_through_the_schema() {
    let ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let folder = media_root.path().join("Tool Fixture (2024)");
    std::fs::create_dir_all(&folder).unwrap();
    let video = folder.join("Tool Fixture.mkv");
    std::fs::write(&video, b"synthetic video").unwrap();
    let title = create_catalog_title(
        &ctx,
        "Tool Fixture",
        MediaFacet::Movie,
        vec![ExternalId::new("tmdb", "77002")],
        vec![],
        true,
    )
    .await;
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: video.to_string_lossy().into_owned(),
            size_bytes: 15,
            ..Default::default()
        })
        .await
        .unwrap();
    let admin = User::new_admin("subtitle-tools-admin");
    let upload = "mutation($input: UploadSubtitleInput!, $file: Upload!) {
        uploadSubtitle(input: $input, file: $file) { externalSubtitleId language filePath } }";
    let srt = b"1\n00:00:01,000 --> 00:00:02,000\nSynthetic line\n";

    let body = subtitle_tool_exec(
        &ctx,
        &admin,
        upload,
        json!({"input": {"mediaFileId": file_id, "language": "en"}}),
        Some(("Tool Fixture.srt", srt)),
    )
    .await;
    assert!(body["errors"].is_null(), "{body}");
    let saved = &body["data"]["uploadSubtitle"];
    let subtitle_id = saved["externalSubtitleId"].as_str().unwrap().to_string();
    let saved_path = std::path::PathBuf::from(saved["filePath"].as_str().unwrap());
    assert_eq!(saved_path.parent(), Some(folder.as_path()));
    assert_eq!(std::fs::read(&saved_path).unwrap(), srt);

    let again = subtitle_tool_exec(
        &ctx,
        &admin,
        upload,
        json!({"input": {"mediaFileId": file_id, "language": "en"}}),
        Some(("Other.srt", b"1\n00:00:05,000 --> 00:00:06,000\nOther\n")),
    )
    .await;
    assert_eq!(
        again["errors"][0]["extensions"]["reason"], "SUBTITLES_UPLOAD_DESTINATION_TAKEN",
        "{again}"
    );
    assert_eq!(
        std::fs::read(&saved_path).unwrap(),
        srt,
        "the first upload stays"
    );

    let preview = subtitle_tool_exec(
        &ctx,
        &admin,
        "query($id: ID!) { subtitlePreview(externalSubtitleId: $id) { format text truncated shiftedCues } }",
        json!({"id": subtitle_id}),
        None,
    )
    .await;
    assert!(preview["errors"].is_null(), "{preview}");
    assert_eq!(preview["data"]["subtitlePreview"]["format"], "srt");
    assert_eq!(
        preview["data"]["subtitlePreview"]["text"],
        String::from_utf8_lossy(srt).as_ref()
    );
    assert!(preview["data"]["subtitlePreview"]["shiftedCues"].is_null());

    let shift = "query($id: ID!, $offset: Int!) {
        subtitleShiftPreview(externalSubtitleId: $id, offsetMs: $offset) { text shiftedCues } }";
    let shifted = subtitle_tool_exec(
        &ctx,
        &admin,
        shift,
        json!({"id": subtitle_id, "offset": 1500}),
        None,
    )
    .await;
    assert!(shifted["errors"].is_null(), "{shifted}");
    assert_eq!(shifted["data"]["subtitleShiftPreview"]["shiftedCues"], 1);
    assert_eq!(
        shifted["data"]["subtitleShiftPreview"]["text"],
        "1\n00:00:02,500 --> 00:00:03,500\nSynthetic line\n"
    );
    assert_eq!(
        std::fs::read(&saved_path).unwrap(),
        srt,
        "a preview writes nothing"
    );

    let too_far = subtitle_tool_exec(
        &ctx,
        &admin,
        shift,
        json!({"id": subtitle_id, "offset": 36_000_001}),
        None,
    )
    .await;
    assert_eq!(
        too_far["errors"][0]["extensions"]["reason"], "SUBTITLES_SHIFT_OUT_OF_RANGE",
        "{too_far}"
    );

    let resync = subtitle_tool_exec(
        &ctx,
        &admin,
        "query($input: SubtitleResyncInput!) { subtitleResyncPreview(input: $input) { aligned } }",
        json!({"input": {"externalSubtitleId": subtitle_id, "referenceSubtitleId": subtitle_id}}),
        None,
    )
    .await;
    assert_eq!(
        resync["errors"][0]["extensions"]["reason"], "SUBTITLES_RESYNC_REFERENCE_INVALID",
        "{resync}"
    );

    // A file outside the library roots has no recycle bin, so nothing moves.
    let apply = subtitle_tool_exec(
        &ctx,
        &admin,
        "mutation($input: ApplySubtitleShiftInput!) {
            applySubtitleShift(input: $input) { externalSubtitleId filePath synced } }",
        json!({"input": {"externalSubtitleId": subtitle_id, "offsetMs": 1500, "previewedContentHash": "not-reached"}}),
        None,
    )
    .await;
    assert_eq!(
        apply["errors"][0]["extensions"]["reason"], "DELETE_PATH_OUTSIDE_ROOTS",
        "{apply}"
    );
    assert_eq!(
        std::fs::read(&saved_path).unwrap(),
        srt,
        "a refused apply writes nothing"
    );

    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 2, "only the video and the upload: {names:?}");
}

/// A title whose facet cannot be read is left out of the title read, but it is
/// not gone: a pass over it keeps its rows. A deleted title's rows still go.
#[tokio::test]
async fn an_unreadable_title_keeps_its_rows() {
    let ctx = TestContext::new().await;
    let (title, _) = seed_missing_movie(&ctx).await;
    let mut offset = 0;
    loop {
        let (read_to, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
        offset = read_to;
        if !more {
            break;
        }
    }
    let rows = stored_rows(&ctx, &title.id).await;
    assert_eq!(rows.len(), 1, "the file misses English");
    sqlx::query("UPDATE titles SET facet = 'synthetic-facet' WHERE id = ?")
        .bind(&title.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    // A row whose title is not there at all.
    let mut connection = ctx.db.pool().acquire().await.unwrap();
    for statement in [
        "PRAGMA foreign_keys = OFF",
        "CREATE TEMP TABLE gone AS SELECT * FROM subtitle_missing",
        "UPDATE gone SET title_id = 'gone-title', media_file_id = 'gone-file'",
        "INSERT INTO subtitle_missing SELECT * FROM gone",
        "DROP TABLE gone",
        "PRAGMA foreign_keys = ON",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .unwrap();
    }
    drop(connection);
    assert_eq!(stored_rows(&ctx, "gone-title").await.len(), 1);
    SubtitleWantedStore::new(ctx.db.datastore())
        .mark_subtitle_missing_titles(&[title.id.clone(), "gone-title".to_string()], 1)
        .await
        .unwrap();

    ctx.app.run_subtitle_missing_pass(offset).await.unwrap();

    assert_eq!(stored_rows(&ctx, &title.id).await, rows);
    assert!(stored_rows(&ctx, "gone-title").await.is_empty());
    assert_eq!(worker_state(&ctx).await.0, 0, "the marks are cleared");
}

#[tokio::test]
async fn subtitle_language_profiles_are_read_a_page_at_a_time() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    for (id, name) in [("p3", "Cedar"), ("p1", "Alder"), ("p2", "Birch")] {
        wanted
            .save_subtitle_profile(&SubtitleLanguageProfile {
                id: id.to_string(),
                name: name.to_string(),
                items: Vec::new(),
                cutoff: SubtitleProfileCutoff::None,
            })
            .await
            .unwrap();
    }
    for (library_id, profile_id) in [
        ("movie_default_library", "p3"),
        ("series_default_library", "p1"),
    ] {
        wanted
            .set_library_subtitle_profile(library_id, Some(profile_id))
            .await
            .unwrap();
    }
    let page = async |limit: i32, offset: i32| {
        let body = gql(
            &ctx,
            "query($limit: Int!, $offset: Int!) {
               subtitleLanguageProfiles(limit: $limit, offset: $offset) {
                 items { id name libraryIds }
                 totalCount
                 hasMore
                 libraryProfiles { libraryId profileId profileName }
               }
             }",
            json!({ "limit": limit, "offset": offset }),
        )
        .await;
        assert_no_errors(&body);
        body["data"]["subtitleLanguageProfiles"].clone()
    };
    // Whichever page is read, every library's profile comes with it.
    let libraries = json!([
        { "libraryId": "movie_default_library", "profileId": "p3", "profileName": "Cedar" },
        { "libraryId": "series_default_library", "profileId": "p1", "profileName": "Alder" },
    ]);
    assert_eq!(
        page(2, 0).await,
        json!({
            "items": [
                { "id": "default", "name": "Default", "libraryIds": [] },
                { "id": "p1", "name": "Alder", "libraryIds": ["series_default_library"] },
            ],
            "totalCount": 4,
            "hasMore": true,
            "libraryProfiles": libraries,
        })
    );
    assert_eq!(
        page(2, 2).await,
        json!({
            "items": [
                { "id": "p2", "name": "Birch", "libraryIds": [] },
                { "id": "p3", "name": "Cedar", "libraryIds": ["movie_default_library"] },
            ],
            "totalCount": 4,
            "hasMore": false,
            "libraryProfiles": libraries,
        })
    );
    // A page size below one reads one row, a negative offset the first page.
    let first = page(0, -5).await;
    assert_eq!(
        first["items"],
        json!([{ "id": "default", "name": "Default", "libraryIds": [] }])
    );
    assert_eq!(first["hasMore"], json!(true));
    let past = page(2, 4).await;
    assert_eq!(past["items"], json!([]));
    assert_eq!(past["hasMore"], json!(false));

    // Naming a library's profile answers with the profile it now uses.
    let body = gql(
        &ctx,
        "mutation {
           setLibrarySubtitleLanguageProfile(
             libraryId: \"movie_default_library\", profileId: \"p1\"
           ) { id libraryIds }
         }",
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(
        body["data"]["setLibrarySubtitleLanguageProfile"],
        json!({
            "id": "p1",
            "libraryIds": ["movie_default_library", "series_default_library"],
        })
    );
}

#[tokio::test]
async fn a_page_of_subtitle_language_profiles_holds_at_most_two_hundred() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let wanted = SubtitleWantedStore::new(ctx.db.datastore());
    for index in 0..201 {
        wanted
            .save_subtitle_profile(&SubtitleLanguageProfile {
                id: format!("p{index:03}"),
                name: format!("Profile {index:03}"),
                items: Vec::new(),
                cutoff: SubtitleProfileCutoff::None,
            })
            .await
            .unwrap();
    }
    for (query, expected) in [
        (
            "{ subtitleLanguageProfiles { items { id } totalCount } }",
            50,
        ),
        (
            "{ subtitleLanguageProfiles(limit: 100000) { items { id } totalCount } }",
            200,
        ),
    ] {
        let body = gql(&ctx, query, json!({})).await;
        assert_no_errors(&body);
        let page = &body["data"]["subtitleLanguageProfiles"];
        assert_eq!(page["items"].as_array().unwrap().len(), expected);
        assert_eq!(page["totalCount"], json!(202));
    }
}
