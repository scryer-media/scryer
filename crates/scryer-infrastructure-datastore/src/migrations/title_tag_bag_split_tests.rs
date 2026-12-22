use scryer_domain::{TitleTagBagSource, parse_title_tag_bag};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::super::title_tag_definitions::title_tag_definition_id_for_label;
use super::{
    AffectedOwners, LabelOwner, MigrationProgress, SplitTx, TitleBagPart, TitleBagSplitCounts,
    convert_title_bag_part_sqlite, decode_bag,
};

/// The last migration before the split.
const BEFORE_SPLIT: i64 = 401;

async fn pool_before_split() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite should open");
    super::super::replay_source_catalog_for_fresh_install(&pool, Some(BEFORE_SPLIT), true)
        .await
        .expect("pre-split catalog should apply");
    sqlx::raw_sql("PRAGMA foreign_keys = OFF")
        .execute(&pool)
        .await
        .expect("fixtures stand alone");
    pool
}

async fn insert_title(pool: &SqlitePool, id: &str, bag: &str) {
    sqlx::query(
        "INSERT INTO titles (id, name, facet, monitored, root_folder_id, library_id, created_at, tags)
         VALUES (?1, ?1, 'series', 1, 'root-fixture', 'library-fixture',
                 '2026-01-01T00:00:00Z', ?2)",
    )
    .bind(id)
    .bind(bag)
    .execute(pool)
    .await
    .expect("fixture title should insert");
}

async fn insert_link(pool: &SqlitePool, id: &str, bag: &str) {
    sqlx::query(
        "INSERT INTO series_movie_links (id, series_title_id, movie_entity_id, created_at, updated_at, tags)
         VALUES (?1, 'title-x', 'movie-' || ?1, '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z', ?2)",
    )
    .bind(id)
    .bind(bag)
    .execute(pool)
    .await
    .expect("fixture link should insert");
}

async fn labels_of(pool: &SqlitePool, title_id: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT title_tag_definitions.label
           FROM title_tags
           JOIN title_tag_definitions ON title_tag_definitions.id = title_tags.tag_id
          WHERE title_tags.title_id = ?1 ORDER BY title_tags.position",
    )
    .bind(title_id)
    .fetch_all(pool)
    .await
    .expect("labels should read")
}

#[tokio::test]
async fn upgrade_splits_every_part_of_the_bag() {
    let pool = pool_before_split().await;
    sqlx::query(
        "INSERT INTO title_tag_definitions (id, label, created_at, updated_at)
         VALUES ('tag-random-ember', 'ember', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                (?1, 'saffron', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    // Adopted as `cinder` by an older upgrade, then renamed.
    .bind(title_tag_definition_id_for_label("cinder"))
    .execute(&pool)
    .await
    .unwrap();
    insert_title(
        &pool,
        "title-full",
        r#"["scryer:quality-profile: Profile-Larkspur ","ember","scryer:monitor-type:futureEpisodes",
            "scryer:monitor-type:pilot","cinder","scryer:quality-profile:profile-second","ember",
            "scryer:season-folder:Disabled","scryer:monitor-specials:","scryer:inter-season-movies:false",
            "scryer:filler-policy:bogus","scryer:filler-policy:skip_filler","scryer:recap-policy:skip_recap",
            "scryer:release-numbering:dvd","scryer:library-numbering:community",
            "scryer:library-layout:applied","scryer:community-layout:available",
            "scryer:search-languages:","scryer:search-aliases:The Ashgrove Saga","scryer:search-aliases:ashgrove",
            "scryer:mal-score:8.25","scryer:anime-media-type:TV Special","scryer:anime-status:Finished Airing",
            "scryer:retired-setting:x","root-folder:north","scryer:root-folder:/legacy","line\u0007break"]"#,
    )
    .await;
    insert_title(
        &pool,
        "title-inherit",
        r#"["scryer:quality-profile:__inherit__","scryer:search-languages:eng","scryer:search-languages:jpn"]"#,
    )
    .await;
    insert_title(&pool, "title-malformed", r#"{"not":"a list"}"#).await;
    insert_title(&pool, "title-empty", "[]").await;

    super::super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("split migrations should apply");

    assert_eq!(
        labels_of(&pool, "title-full").await,
        vec!["ember", "cinder", "root-folder:north", "line\u{7}break"],
        "labels keep bag order, first occurrence, and unregistered labels register"
    );
    let registered: Vec<(String, String)> =
        sqlx::query_as("SELECT label, id FROM title_tag_definitions ORDER BY label")
            .fetch_all(&pool)
            .await
            .unwrap();
    let labels: Vec<&str> = registered.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(
        labels,
        vec![
            "cinder",
            "ember",
            "line\u{7}break",
            "root-folder:north",
            "saffron"
        ]
    );
    assert_eq!(
        registered[1].1, "tag-random-ember",
        "a defined label keeps its id"
    );
    assert_eq!(
        registered[4].1,
        title_tag_definition_id_for_label("cinder"),
        "a renamed definition keeps the id derived from its old label"
    );

    let acquisition: (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT quality_profile_id, release_numbering FROM titles WHERE id = 'title-full'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        acquisition,
        (
            Some("Profile-Larkspur".to_string()),
            Some("dvd".to_string())
        )
    );
    type MonitoringRow = (
        Option<String>,
        Option<bool>,
        Option<bool>,
        Option<String>,
        Option<String>,
    );
    let monitoring: MonitoringRow = sqlx::query_as(
        "SELECT monitor_type, monitor_specials, inter_season_movies, filler_policy, recap_policy
           FROM titles WHERE id = 'title-full'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        monitoring,
        (
            Some("allepisodes_without_movies".to_string()),
            Some(true),
            Some(false),
            None,
            Some("skip_recap".to_string()),
        ),
        "each setting keeps the entry and reading the acting code used"
    );
    let layout: (bool, Option<bool>, Option<String>, bool, bool) = sqlx::query_as(
        "SELECT search_languages_override, use_season_folders, library_numbering,
                library_layout_applied, community_layout_available
           FROM titles WHERE id = 'title-full'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        layout,
        (true, Some(false), Some("community".to_string()), true, true)
    );
    let anime: (Option<f64>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT anime_mal_score, anime_media_type, anime_status FROM titles WHERE id = 'title-full'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        anime,
        (
            Some(8.25),
            Some("tv_special".to_string()),
            Some("finished_airing".to_string())
        )
    );
    let aliases: Vec<String> = sqlx::query_scalar(
        "SELECT alias FROM title_search_aliases WHERE title_id = 'title-full' ORDER BY position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(aliases, vec!["The Ashgrove Saga", "ashgrove"]);
    let full_languages: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM title_search_languages WHERE title_id = 'title-full'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        full_languages, 0,
        "a bare languages entry is an empty override"
    );

    let inherit: (Option<String>, bool) = sqlx::query_as(
        "SELECT quality_profile_id, search_languages_override FROM titles WHERE id = 'title-inherit'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(inherit, (None, true), "__inherit__ is no override");
    let languages: Vec<String> = sqlx::query_scalar(
        "SELECT language FROM title_search_languages WHERE title_id = 'title-inherit' ORDER BY position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(languages, vec!["eng", "jpn"]);

    for untouched in ["title-malformed", "title-empty"] {
        assert!(labels_of(&pool, untouched).await.is_empty(), "{untouched}");
        let settings: (Option<String>, Option<String>, bool) = sqlx::query_as(
            "SELECT quality_profile_id, monitor_type, search_languages_override
               FROM titles WHERE id = ?1",
        )
        .bind(untouched)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(settings, (None, None, false), "{untouched}");
    }
    let old_bag: String =
        sqlx::query_scalar("SELECT tags FROM titles WHERE id = 'title-malformed'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        old_bag, r#"{"not":"a list"}"#,
        "the old column is left as it was"
    );

    super::super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("a later start is idempotent");
}

#[tokio::test]
async fn labels_step_counts_what_it_cannot_carry() {
    let pool = pool_before_split().await;
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0402_title_labels.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    insert_title(
        &pool,
        "title-counted",
        r#"["scryer:retired-setting:x","scryer:root-folder:/a","scryer:root-folder:/b","root-folder:c",
            "fresh","line\u0007break"]"#,
    )
    .await;
    insert_title(&pool, "title-garbage", "not json").await;
    insert_title(&pool, "title-numbers", "[1, 2]").await;
    insert_title(&pool, "title-plain", r#"["fresh","scryer:mal-score:7"]"#).await;
    insert_link(
        &pool,
        "link-ember",
        r#"["scryer:retired-setting:y","fresh"]"#,
    )
    .await;
    insert_link(&pool, "link-plain", "[]").await;

    let progress = MigrationProgress::default();
    progress.begin(crate::migrations::MigrationStage::Schema, 1);
    progress.begin_step("title labels");
    let mut tx = pool.begin().await.unwrap();
    let counts = convert_title_bag_part_sqlite(&mut tx, TitleBagPart::Labels, &progress)
        .await
        .expect("labels step should run");
    tx.commit().await.unwrap();

    assert_eq!(counts.titles, 4);
    assert_eq!(counts.series_movie_links, 2);
    assert_eq!(counts.malformed_bags, 2);
    assert_eq!(counts.unknown_reserved_entries, 2);
    assert_eq!(
        counts.titles_not_fully_carried,
        AffectedOwners {
            count: 3,
            first_ids: vec![
                "title-counted".to_string(),
                "title-garbage".to_string(),
                "title-numbers".to_string(),
            ],
        }
    );
    assert_eq!(
        counts.links_not_fully_carried,
        AffectedOwners {
            count: 1,
            first_ids: vec!["link-ember".to_string()],
        }
    );
    assert_eq!(counts.legacy_root_folder_entries, 2);
    assert_eq!(counts.registered_labels, 3);
    assert_eq!(counts.registered_outside_label_rules, 1);
    assert_eq!(
        progress.snapshot().and_then(|snapshot| snapshot.rows),
        Some(crate::migrations::RowProgress {
            completed: 6,
            total: 6,
        }),
        "every title and link is reported"
    );
}

/// Every affected owner is counted; only the first fifty are named.
#[test]
fn affected_owners_are_counted_in_full_and_named_up_to_fifty() {
    let mut counts = TitleBagSplitCounts::default();
    for index in 0..120 {
        counts.read_labels_bag(
            &format!("title-{index:03}"),
            r#"["scryer:retired-setting:x"]"#,
            LabelOwner::Title,
        );
    }
    assert_eq!(counts.titles_not_fully_carried.count, 120);
    assert_eq!(counts.titles_not_fully_carried.first_ids.len(), 50);
    assert_eq!(counts.titles_not_fully_carried.first_ids[0], "title-000");
    assert_eq!(counts.titles_not_fully_carried.first_ids[49], "title-049");
    assert_eq!(counts.links_not_fully_carried.count, 0);
}

#[tokio::test]
async fn series_movie_link_labels_move_to_their_own_rows() {
    let pool = pool_before_split().await;
    insert_link(
        &pool,
        "link-larkspur",
        r#"["cinder","root-folder:north","ember","cinder"]"#,
    )
    .await;

    super::super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("split migrations should apply");

    let labels: Vec<String> = sqlx::query_scalar(
        "SELECT title_tag_definitions.label
           FROM series_movie_link_tags AS member
           JOIN title_tag_definitions ON title_tag_definitions.id = member.tag_id
          WHERE member.series_movie_link_id = 'link-larkspur' ORDER BY member.position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(labels, vec!["cinder", "root-folder:north", "ember"]);
}

/// A title or link read takes its lists by its own id. A grouped view would be
/// built whole for every read, which only shows once a catalog is large.
#[tokio::test]
async fn list_views_are_read_by_owner_id_and_never_scanned() {
    let pool = pool_before_split().await;
    super::super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("migrations should apply");
    for read in [
        "SELECT (SELECT labels FROM title_label_lists WHERE title_id = id),
                (SELECT languages FROM title_search_language_lists WHERE title_id = id),
                (SELECT aliases FROM title_search_alias_lists WHERE title_id = id)
           FROM titles WHERE id = 'title-larkspur'",
        "SELECT (SELECT labels FROM series_movie_link_label_lists
                  WHERE series_movie_link_id = sml.id)
           FROM series_movie_links AS sml WHERE sml.id = 'link-larkspur'",
    ] {
        let plan: Vec<(i64, i64, i64, String)> =
            sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {read}")))
                .fetch_all(&pool)
                .await
                .expect("plan should read");
        let steps: Vec<&str> = plan.iter().map(|step| step.3.as_str()).collect();
        assert!(
            steps.iter().any(|step| step.starts_with("SEARCH")),
            "{steps:?}"
        );
        assert!(
            !steps.iter().any(|step| step.starts_with("SCAN")),
            "every table is searched by id: {steps:?}"
        );
    }
}

#[test]
fn a_part_skips_only_bags_that_cannot_hold_its_entries() {
    let parts = [
        TitleBagPart::Labels,
        TitleBagPart::Acquisition,
        TitleBagPart::Monitoring,
        TitleBagPart::SearchOverrides,
        TitleBagPart::Layout,
        TitleBagPart::AnimeFacts,
    ];
    let reading = |raw: &str| {
        parts
            .into_iter()
            .filter(|part| part.may_read(raw))
            .collect::<Vec<_>>()
    };

    for (entry, part) in [
        ("scryer:quality-profile:p", TitleBagPart::Acquisition),
        ("scryer:release-numbering:dvd", TitleBagPart::Acquisition),
        ("scryer:monitor-type:pilot", TitleBagPart::Monitoring),
        ("scryer:monitor-specials:true", TitleBagPart::Monitoring),
        ("scryer:inter-season-movies:true", TitleBagPart::Monitoring),
        ("scryer:filler-policy:skip_filler", TitleBagPart::Monitoring),
        ("scryer:recap-policy:skip_recap", TitleBagPart::Monitoring),
        ("scryer:search-languages:", TitleBagPart::SearchOverrides),
        (
            "scryer:search-aliases:Ashgrove",
            TitleBagPart::SearchOverrides,
        ),
        ("scryer:season-folder:enabled", TitleBagPart::Layout),
        ("scryer:library-numbering:community", TitleBagPart::Layout),
        ("scryer:library-layout:applied", TitleBagPart::Layout),
        ("scryer:community-layout:available", TitleBagPart::Layout),
        ("scryer:mal-score:8.25", TitleBagPart::AnimeFacts),
        ("scryer:anime-media-type:tv", TitleBagPart::AnimeFacts),
        ("scryer:anime-status:finished", TitleBagPart::AnimeFacts),
    ] {
        assert_eq!(
            reading(&format!(r#"["ember","{entry}"]"#)),
            vec![TitleBagPart::Labels, part],
            "{entry}"
        );
    }
    assert_eq!(reading(r#"["ember"]"#), vec![TitleBagPart::Labels]);
    // The same entry with its colons escaped.
    assert_eq!(
        reading(r#"["scryer\u003aquality-profile\u003ap"]"#),
        parts.to_vec()
    );
}

#[tokio::test]
async fn an_escaped_entry_is_converted_like_a_plain_one() {
    let pool = pool_before_split().await;
    insert_title(
        &pool,
        "title-escaped",
        r#"["scryer\u003aquality-profile\u003aprofile-harbor","scryer\u003amal-score:7.5"]"#,
    )
    .await;

    super::super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("split migrations should apply");

    let converted: (Option<String>, Option<f64>, Option<String>) = sqlx::query_as(
        "SELECT quality_profile_id, anime_mal_score, monitor_type
           FROM titles WHERE id = 'title-escaped'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        converted,
        (Some("profile-harbor".to_string()), Some(7.5), None)
    );
}

/// Seeds a full-size catalog and times each step of the split, which is how
/// long each migration holds the write lock. Run on demand:
/// `cargo nextest run -p scryer-infrastructure-datastore --run-ignored only title_bag_split_scale`.
#[tokio::test]
#[ignore = "scale measurement; run on demand"]
async fn title_bag_split_scale() {
    const TITLES: usize = 100_000;
    const FILES: usize = 250_000;
    let dir = tempfile::tempdir().unwrap();
    let url = format!(
        "sqlite://{}?mode=rwc",
        dir.path().join("split.db").display()
    );
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    sqlx::raw_sql("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")
        .execute(&pool)
        .await
        .unwrap();
    super::super::replay_source_catalog_for_fresh_install(&pool, Some(BEFORE_SPLIT), true)
        .await
        .unwrap();

    let seed_started = std::time::Instant::now();
    let mut tx = pool.begin().await.unwrap();
    sqlx::raw_sql("PRAGMA foreign_keys = OFF")
        .execute(&mut *tx)
        .await
        .unwrap();
    for start in (0..TITLES).step_by(500) {
        let end = (start + 500).min(TITLES);
        let mut sql = String::from(
            "INSERT INTO titles (id, name, facet, monitored, root_folder_id, library_id, created_at, tags) VALUES ",
        );
        let mut rows = Vec::with_capacity(end - start);
        for i in start..end {
            if i > start {
                sql.push_str(", ");
            }
            sql.push_str(
                "(?, ?, 'series', 1, 'root-fixture', 'library-fixture', '2026-01-01T00:00:00Z', ?)",
            );
            rows.push((format!("title-{i:06}"), synthetic_bag(i)));
        }
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
        for (id, bag) in &rows {
            query = query.bind(id).bind(id).bind(bag);
        }
        query.execute(&mut *tx).await.unwrap();
    }
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < {last_file})
         INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
         SELECT 'file-' || i, printf('title-%06d', i % {TITLES}), '/fixture/' || i || '.mkv',
                1, '2026-01-01T00:00:00Z'
           FROM n;",
        last_file = FILES - 1
    )))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    eprintln!(
        "seeded {TITLES} titles and {FILES} files in {:?}",
        seed_started.elapsed()
    );

    // What one pass over every bag costs before anything is written.
    for decode in [false, true] {
        let started = std::time::Instant::now();
        let mut tx = pool.begin().await.unwrap();
        let mut split = SplitTx::Sqlite(&mut tx);
        let mut after = String::new();
        let mut entries = 0;
        loop {
            let batch = split.bag_batch("titles", &after).await.unwrap();
            let Some((last_id, _)) = batch.last() else {
                break;
            };
            after = last_id.clone();
            if decode {
                for (_, raw) in &batch {
                    let bag = decode_bag(raw).unwrap_or_default();
                    entries += parse_title_tag_bag(&bag, TitleTagBagSource::Stored)
                        .labels
                        .len();
                }
            }
        }
        eprintln!(
            "one read pass, decode {decode}: {:?} ({entries} labels)",
            started.elapsed()
        );
    }

    let steps: [(&str, TitleBagPart, Option<&str>); 6] = [
        (
            include_str!("../../../scryer/src/db/migrations/0402_title_labels.sql"),
            TitleBagPart::Labels,
            None,
        ),
        (
            include_str!("../../../scryer/src/db/migrations/0403_title_acquisition_options.sql"),
            TitleBagPart::Acquisition,
            Some(include_str!(
                "../../../scryer/src/db/migrations/0403_title_acquisition_options_index.sql"
            )),
        ),
        (
            include_str!("../../../scryer/src/db/migrations/0404_title_monitoring_options.sql"),
            TitleBagPart::Monitoring,
            None,
        ),
        (
            include_str!("../../../scryer/src/db/migrations/0405_title_search_overrides.sql"),
            TitleBagPart::SearchOverrides,
            None,
        ),
        (
            include_str!("../../../scryer/src/db/migrations/0406_title_layout_options.sql"),
            TitleBagPart::Layout,
            None,
        ),
        (
            include_str!("../../../scryer/src/db/migrations/0407_title_anime_facts.sql"),
            TitleBagPart::AnimeFacts,
            None,
        ),
    ];
    for (schema, part, after) in steps {
        let started = std::time::Instant::now();
        let mut tx = pool.begin().await.unwrap();
        sqlx::raw_sql(schema).execute(&mut *tx).await.unwrap();
        let counts = convert_title_bag_part_sqlite(&mut tx, part, &MigrationProgress::default())
            .await
            .unwrap();
        if let Some(after) = after {
            sqlx::raw_sql(after).execute(&mut *tx).await.unwrap();
        }
        tx.commit().await.unwrap();
        eprintln!(
            "{part:?}: write lock held {:?} ({counts:?})",
            started.elapsed()
        );
    }

    let memberships: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_tags")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(memberships > 0);
    let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(
        "EXPLAIN QUERY PLAN
         SELECT (SELECT labels FROM title_label_lists WHERE title_id = id) AS tags
           FROM titles WHERE id = 'title-000042'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    eprintln!("label list plan: {plan:?}");
    let started = std::time::Instant::now();
    let read: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT (SELECT labels FROM title_label_lists WHERE title_id = id) AS tags
           FROM titles ORDER BY id LIMIT 500",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    eprintln!("500 label lists read in {:?}", started.elapsed());
    assert_eq!(read.len(), 500);
}

/// A bag shaped like a real library's: most titles carry a quality profile
/// and monitor type, some carry labels, a few carry search overrides, and
/// anime titles carry MyAnimeList facts.
fn synthetic_bag(i: usize) -> String {
    let mut entries = Vec::new();
    if !i.is_multiple_of(4) {
        entries.push(format!("scryer:quality-profile:profile-{}", i % 5));
    } else if i.is_multiple_of(8) {
        entries.push("scryer:quality-profile:__inherit__".to_string());
    }
    entries.push(
        match i % 6 {
            0 => "scryer:monitor-type:allepisodes",
            1 => "scryer:monitor-type:futureepisodes",
            2 => "scryer:monitor-type:missing",
            3 => "scryer:monitor-type:firstseason",
            4 => "scryer:monitor-type:advanced",
            _ => "scryer:monitor-type:pilot",
        }
        .to_string(),
    );
    if i.is_multiple_of(3) {
        entries.push("scryer:season-folder:enabled".to_string());
        entries.push("scryer:monitor-specials:false".to_string());
    }
    for label in 0..(i % 4) {
        entries.push(format!("label-{}", (i + label * 7) % 40));
    }
    if i.is_multiple_of(25) {
        entries.push("scryer:search-languages:eng".to_string());
        entries.push(format!("scryer:search-aliases:Ashgrove Saga {i}"));
    }
    if i.is_multiple_of(10) {
        entries.push(format!("scryer:mal-score:{}.{}", 6 + i % 4, i % 100));
        entries.push("scryer:anime-media-type:tv".to_string());
        entries.push("scryer:anime-status:finished_airing".to_string());
        entries.push("scryer:filler-policy:skip_filler".to_string());
    }
    if i.is_multiple_of(50) {
        entries.push("scryer:library-layout:applied".to_string());
        entries.push("scryer:library-numbering:community".to_string());
    }
    scryer_codec::json::to_string(&entries).unwrap_or_else(|_| "[]".to_string())
}
