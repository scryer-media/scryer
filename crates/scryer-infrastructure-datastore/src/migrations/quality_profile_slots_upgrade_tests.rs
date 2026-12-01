use sqlx::sqlite::SqlitePoolOptions;

/// A library's worth of scope, file and decision rows as the migrations
/// before quality profile keys leave them, plus one wanted row and one
/// decision whose parents are gone.
const SEED: &str = "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                         external_ids, created_at, library_id, root_folder_id)
     SELECT CASE l.facet WHEN 'series' THEN 'title-series' ELSE 'title-movie' END,
            'Profile Fixture', 'profile fixture', l.facet, 1, 'active', '[]', '[]',
            '2026-01-01T00:00:00Z', l.id, r.id
       FROM libraries l JOIN library_roots r ON r.library_id = l.id
      WHERE l.facet IN ('series', 'movie') AND l.is_default = 1 AND r.is_default = 1;
     INSERT INTO episodes (id, title_id, episode_type, episode_number, season_number, created_at)
     VALUES ('episode-1', 'title-series', 'standard', '1', '1', '2026-01-01T00:00:00Z');
     INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at, role)
     VALUES ('file-episode', 'title-series', '/library/Profile Fixture/e1.mkv', 10,
             '2026-01-01T00:00:00Z', 'primary'),
            ('file-movie', 'title-movie', '/library/Profile Fixture.mkv', 10,
             '2026-01-01T00:00:00Z', 'primary');
     INSERT INTO file_episode_map (file_id, episode_id, role)
     VALUES ('file-episode', 'episode-1', 'primary');
     INSERT INTO wanted_items (id, title_id, episode_id, media_type, created_at, updated_at, status)
     VALUES ('wanted-episode', 'title-series', 'episode-1', 'episode', '2026-01-01T00:00:00Z',
             '2026-01-02T00:00:00Z', 'wanted'),
            ('wanted-movie', 'title-movie', NULL, 'movie', '2026-01-01T00:00:00Z',
             '2026-01-02T00:00:00Z', 'grabbed');
     INSERT INTO release_decisions (id, wanted_item_id, title_id, release_title, decision_code,
                                    candidate_score, created_at)
     VALUES ('decision-episode', 'wanted-episode', 'title-series', 'Profile.Fixture.S01E01',
             'accepted', 5, '2026-01-03T00:00:00Z'),
            ('decision-movie', 'wanted-movie', 'title-movie', 'Profile.Fixture',
             'rejected', 1, '2026-01-03T00:00:00Z');
     INSERT INTO pending_releases (id, wanted_item_id, title_id, release_title, release_score,
                                   added_at, delay_until, status, release_identity)
     VALUES ('pending-movie', 'wanted-movie', 'title-movie', 'Profile.Fixture', 1,
             '2026-01-01T00:00:00Z', '2026-12-31T00:00:00Z', 'waiting', 'identity-movie');
     PRAGMA foreign_keys = OFF;
     INSERT INTO wanted_items (id, title_id, media_type, created_at, updated_at, status)
     VALUES ('wanted-orphan', 'title-gone', 'movie', '2026-01-01T00:00:00Z',
             '2026-01-01T00:00:00Z', 'wanted');
     INSERT INTO release_decisions (id, wanted_item_id, title_id, release_title, decision_code,
                                    candidate_score, created_at)
     VALUES ('decision-orphan', 'wanted-gone', 'title-movie', 'Profile.Fixture.Gone',
             'accepted', 1, '2026-01-03T00:00:00Z');
     PRAGMA foreign_keys = ON;";

async fn strings(pool: &sqlx::SqlitePool, sql: &'static str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

async fn inserted(pool: &sqlx::SqlitePool, sql: &'static str) -> bool {
    sqlx::raw_sql(sql).execute(pool).await.is_ok()
}

#[tokio::test]
async fn quality_profile_keys_upgrade_keeps_rows_under_the_main_profile() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(381), true)
        .await
        .expect("pre-upgrade catalog should apply");
    sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade must apply");

    // Every surviving row is filed under the main profile; only rows whose
    // parents were already gone are left behind.
    assert_eq!(
        strings(
            &pool,
            "SELECT id || ':' || profile_slot || ':' || status || ':' || updated_at
               FROM wanted_items ORDER BY id"
        )
        .await,
        [
            "wanted-episode::wanted:2026-01-02T00:00:00Z",
            "wanted-movie::grabbed:2026-01-02T00:00:00Z",
        ]
    );
    assert_eq!(
        strings(
            &pool,
            "SELECT id || ':' || wanted_item_id || ':' || profile_slot || ':' || decision_code
               FROM release_decisions ORDER BY id"
        )
        .await,
        [
            "decision-episode:wanted-episode::accepted",
            "decision-movie:wanted-movie::rejected",
        ]
    );
    for sql in [
        "SELECT profile_slot FROM media_files",
        "SELECT profile_slot FROM file_episode_map",
        "SELECT profile_slot FROM pending_releases",
    ] {
        let slots: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_all(&pool)
            .await
            .unwrap();
        assert!(
            !slots.is_empty() && slots.iter().all(String::is_empty),
            "{sql}: {slots:?}"
        );
    }
    let violations: Vec<(String, i64, String, i64)> = sqlx::query_as("PRAGMA foreign_key_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(violations.is_empty(), "{violations:?}");

    // One primary and one scope row per episode or title and profile.
    assert!(
        !inserted(
            &pool,
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at, role)
             VALUES ('file-episode-b', 'title-series', '/library/Profile Fixture/e1b.mkv', 10,
                     '2026-01-01T00:00:00Z', 'primary');
             INSERT INTO file_episode_map (file_id, episode_id, role)
             VALUES ('file-episode-b', 'episode-1', 'primary');"
        )
        .await
    );
    assert!(
        inserted(
            &pool,
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at, role,
                                      profile_slot)
             VALUES ('file-episode-c', 'title-series', '/library/Profile Fixture/e1c.mkv', 10,
                     '2026-01-01T00:00:00Z', 'primary', 'q1');
             INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot)
             VALUES ('file-episode-c', 'episode-1', 'primary', 'q1');"
        )
        .await
    );
    for (same, other) in [
        (
            "INSERT INTO wanted_items (id, title_id, episode_id, media_type, created_at,
                                       updated_at)
             VALUES ('wanted-episode-b', 'title-series', 'episode-1', 'episode',
                     '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            "INSERT INTO wanted_items (id, title_id, episode_id, media_type, created_at,
                                       updated_at, profile_slot)
             VALUES ('wanted-episode-c', 'title-series', 'episode-1', 'episode',
                     '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', 'q1')",
        ),
        (
            "INSERT INTO wanted_items (id, title_id, media_type, created_at, updated_at)
             VALUES ('wanted-movie-b', 'title-movie', 'movie', '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z')",
            "INSERT INTO wanted_items (id, title_id, media_type, created_at, updated_at,
                                       profile_slot)
             VALUES ('wanted-movie-c', 'title-movie', 'movie', '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z', 'q1')",
        ),
        (
            "INSERT INTO pending_releases (id, wanted_item_id, title_id, release_title,
                                           release_score, added_at, delay_until, status,
                                           release_identity)
             VALUES ('pending-movie-b', 'wanted-movie', 'title-movie', 'Profile.Fixture', 1,
                     '2026-01-01T00:00:00Z', '2026-12-31T00:00:00Z', 'standby',
                     'identity-movie')",
            "INSERT INTO pending_releases (id, wanted_item_id, title_id, release_title,
                                           release_score, added_at, delay_until, status,
                                           release_identity, profile_slot)
             VALUES ('pending-movie-c', 'wanted-movie-c', 'title-movie', 'Profile.Fixture', 1,
                     '2026-01-01T00:00:00Z', '2026-12-31T00:00:00Z', 'waiting',
                     'identity-movie', 'q1')",
        ),
    ] {
        assert!(!inserted(&pool, same).await, "{same}");
        assert!(inserted(&pool, other).await, "{other}");
    }

    // A library's added profiles and a title's own choices go with them.
    assert!(
        inserted(
            &pool,
            "INSERT INTO library_quality_profile_slots
                 (library_id, profile_slot, quality_profile_id, position, created_at, updated_at)
             SELECT library_id, 'q1', 'profile-b', 1, '2026-01-01T00:00:00Z',
                    '2026-01-01T00:00:00Z'
               FROM titles WHERE id = 'title-movie';
             INSERT INTO title_quality_profile_slots
                 (title_id, profile_slot, enabled, created_at, updated_at)
             VALUES ('title-movie', 'q1', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');"
        )
        .await
    );
    assert!(
        !inserted(
            &pool,
            "INSERT INTO library_quality_profile_slots
                 (library_id, profile_slot, quality_profile_id, position, created_at, updated_at)
             SELECT library_id, '', 'profile-c', 2, '2026-01-01T00:00:00Z',
                    '2026-01-01T00:00:00Z'
               FROM titles WHERE id = 'title-movie'"
        )
        .await,
        "the main profile is never an added one"
    );

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("later startup must be idempotent");
}
