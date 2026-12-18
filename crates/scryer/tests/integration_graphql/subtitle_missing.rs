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
use scryer_infrastructure_library::media::libraries::state_store::SubtitleWantedStore;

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

    let (again, more) = ctx.app.run_subtitle_missing_pass(offset).await.unwrap();
    assert_eq!((again, more), (offset, false));
    assert_eq!(
        ctx.app
            .repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );
    assert_eq!(stored_rows(&ctx, &title.id).await, rows);
    assert_eq!(worker_state(&ctx).await, state);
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
/// by title and file; counts only them; keeps to the facets asked for; and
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
            .list_subtitle_missing_page(&admin, &[], &[], cursor.as_deref(), 2)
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
            .count_subtitle_missing(&admin, &[], &[])
            .await
            .unwrap(),
        4
    );

    let series = ctx
        .app
        .list_subtitle_missing_page(&admin, &[MediaFacet::Series], &[], None, 50)
        .await
        .unwrap();
    assert_eq!(series.rows.len(), 1);
    assert_eq!(series.rows[0].title_name, "Series Fixture");
    assert!(series.rows[0].file_path.ends_with("Series Fixture.mkv"));
    assert_eq!(
        ctx.app
            .count_subtitle_missing(&admin, &[MediaFacet::Movie], &[])
            .await
            .unwrap(),
        3
    );

    let error = ctx
        .app
        .list_subtitle_missing_page(&admin, &[], &[], Some("not-a-cursor"), 2)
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
        .list_subtitle_missing_page(&viewer, &[], &[], None, 50)
        .await
        .unwrap();
    assert!(none.rows.is_empty());
    assert_eq!(
        ctx.app
            .count_subtitle_missing(&viewer, &[], &[])
            .await
            .unwrap(),
        0
    );
}
