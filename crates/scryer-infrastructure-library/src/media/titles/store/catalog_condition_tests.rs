//! Store tests for the catalog filter's finer conditions: each family runs
//! against a real database with the full migration set, so the SQL is judged by
//! the titles it returns rather than by its text.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use scryer_application::{
    SortDirection, TitleCatalogAggregates, TitleCatalogConditions, TitleCatalogContentStatus,
    TitleCatalogDateCondition, TitleCatalogDateKind, TitleCatalogDateRange, TitleCatalogFilter,
    TitleCatalogMonitoredShare, TitleCatalogNumberComparison, TitleCatalogNumberCondition,
    TitleCatalogNumberField, TitleCatalogProfileNames, TitleCatalogRatingCondition,
    TitleCatalogSort, TitleCatalogSortKey, TitleCatalogTextCondition, TitleCatalogTextField,
    TitleCatalogTextOperator, TitleCatalogValueCondition, TitleCatalogValueField,
    TitleListProjection, TitleRepository,
};

use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

use super::{TitleCatalogSqlDialect, TitleStore, catalog_conditions};

const LIBRARY_ID: &str = "library-conditions";
const ROOT_ID: &str = "root-library-conditions";

const ALPHA: &str = "alpha-movie";
const BRAVO: &str = "bravo-movie";
const CHARLIE: &str = "charlie-movie";
const DELTA: &str = "delta-series";
const ECHO: &str = "echo-series";
const FOXTROT: &str = "foxtrot-series";
const ALL: &[&str] = &[ALPHA, BRAVO, CHARLIE, DELTA, ECHO, FOXTROT];

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
}

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

async fn sqlite_datastore() -> StoreDatastore {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    StoreDatastore::Sqlite {
        pool,
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    }
}

async fn run(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "catalog_condition_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

fn text(value: &str) -> SqlArg {
    SqlArg::Text(value.to_string())
}

struct TitleRow<'a> {
    id: &'a str,
    facet: &'a str,
    created_at: &'a str,
    folder_path: &'a str,
    columns: &'a [(&'a str, &'a str)],
    runtime: Option<i64>,
}

async fn insert_title(datastore: &StoreDatastore, row: TitleRow<'_>) {
    // Timestamps are literals so each engine reads them as its own column type.
    run(
        datastore,
        &format!(
            "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                 external_ids, created_at, library_id, root_folder_id,
                                 folder_path)
             VALUES ({{}}, {{}}, {{}}, {{}}, TRUE, 'active', '[]', '[]', '{}', {{}}, {{}}, {{}})",
            row.created_at
        ),
        vec![
            text(row.id),
            text(row.id),
            text(row.id),
            text(row.facet),
            text(LIBRARY_ID),
            text(ROOT_ID),
            text(row.folder_path),
        ],
    )
    .await;
    for (column, value) in row.columns {
        run(
            datastore,
            &format!("UPDATE titles SET {column} = {{}} WHERE id = {{}}"),
            vec![text(value), text(row.id)],
        )
        .await;
    }
    if let Some(runtime) = row.runtime {
        run(
            datastore,
            "UPDATE titles SET runtime_minutes = {} WHERE id = {}",
            vec![SqlArg::I64(runtime), text(row.id)],
        )
        .await;
    }
}

async fn insert_rating(
    datastore: &StoreDatastore,
    title_id: &str,
    source: &str,
    normalized: f64,
    votes: i64,
) {
    run(
        datastore,
        "INSERT INTO title_metadata_external_ratings
             (title_id, source, sort_index, value, normalized, votes)
         VALUES ({}, {}, 0, {}, {}, {})",
        vec![
            text(title_id),
            text(source),
            SqlArg::F64(normalized),
            SqlArg::F64(normalized),
            SqlArg::I64(votes),
        ],
    )
    .await;
}

/// One country's rating and its certifications, in order.
async fn insert_content_rating(
    datastore: &StoreDatastore,
    title_id: &str,
    sort_index: i32,
    country: &str,
    certifications: &[&str],
    age_rating: Option<i32>,
) {
    run(
        datastore,
        "INSERT INTO title_content_ratings (title_id, sort_index, country, age_rating)
         VALUES ({}, {}, {}, {})",
        vec![
            text(title_id),
            SqlArg::I32(sort_index),
            text(country),
            SqlArg::OptI32(age_rating),
        ],
    )
    .await;
    for (position, value) in certifications.iter().enumerate() {
        run(
            datastore,
            "INSERT INTO title_content_certifications
                 (title_id, sort_index, position, country, value, source)
             VALUES ({}, {}, {}, {}, {}, 'tmdb')",
            vec![
                text(title_id),
                SqlArg::I32(sort_index),
                SqlArg::I32(position as i32),
                text(country),
                text(value),
            ],
        )
        .await;
    }
}

async fn insert_genre(datastore: &StoreDatastore, title_id: &str, key: &str) {
    run(
        datastore,
        "INSERT INTO title_metadata_tags (title_id, tag_key, category, name)
         VALUES ({}, {}, 'genre', {})",
        vec![text(title_id), text(key), text(key)],
    )
    .await;
}

struct FileRow<'a> {
    id: &'a str,
    title_id: &'a str,
    path: &'a str,
    size: i64,
    dims: (i64, i64),
    hdr: Option<&'a str>,
    audio: Option<&'a str>,
    release_group: Option<&'a str>,
}

fn file<'a>(id: &'a str, title_id: &'a str, path: &'a str, size: i64) -> FileRow<'a> {
    FileRow {
        id,
        title_id,
        path,
        size,
        dims: (0, 0),
        hdr: None,
        audio: None,
        release_group: None,
    }
}

async fn insert_file(datastore: &StoreDatastore, row: FileRow<'_>) {
    run(
        datastore,
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, role,
                                  video_width, video_height, video_hdr_format,
                                  audio_codec_parsed, release_group, created_at)
         VALUES ({}, {}, {}, {}, 'complete', 'primary', {}, {}, {}, {}, {},
                 '2026-01-01T00:00:00Z')",
        vec![
            text(row.id),
            text(row.title_id),
            text(row.path),
            SqlArg::I64(row.size),
            SqlArg::I64(row.dims.0),
            SqlArg::I64(row.dims.1),
            SqlArg::OptText(row.hdr.map(str::to_string)),
            SqlArg::OptText(row.audio.map(str::to_string)),
            SqlArg::OptText(row.release_group.map(str::to_string)),
        ],
    )
    .await;
}

async fn insert_collection(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    collection_type: &str,
    index: &str,
    monitored: bool,
    ordered_path: Option<&str>,
) {
    run(
        datastore,
        "INSERT INTO collections (id, title_id, collection_type, collection_index, monitored,
                                  ordered_path, created_at)
         VALUES ({}, {}, {}, {}, {}, {}, '2026-01-01T00:00:00Z')",
        vec![
            text(id),
            text(title_id),
            text(collection_type),
            text(index),
            SqlArg::Bool(monitored),
            SqlArg::OptText(ordered_path.map(str::to_string)),
        ],
    )
    .await;
}

async fn insert_episode(
    datastore: &StoreDatastore,
    id: &str,
    title_id: &str,
    collection_id: &str,
    air_date: &str,
    monitored: bool,
) {
    run(
        datastore,
        "INSERT INTO episodes (id, title_id, collection_id, episode_type, episode_number,
                               season_number, title, air_date, monitored, created_at)
         VALUES ({}, {}, {}, 'standard', '1', '1', {}, {}, {}, '2026-01-01T00:00:00Z')",
        vec![
            text(id),
            text(title_id),
            text(collection_id),
            text(id),
            text(air_date),
            SqlArg::Bool(monitored),
        ],
    )
    .await;
}

async fn link_file(datastore: &StoreDatastore, file_id: &str, episode_id: &str) {
    run(
        datastore,
        "INSERT INTO file_episode_map (file_id, episode_id, role, is_filler)
         VALUES ({}, {}, 'primary', FALSE)",
        vec![text(file_id), text(episode_id)],
    )
    .await;
}

/// Six titles that split every condition family at least once.
async fn seed(datastore: &StoreDatastore) {
    run(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ({}, 'series', 'Conditions', 'conditions', FALSE, '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
        vec![text(LIBRARY_ID)],
    )
    .await;

    insert_title(
        datastore,
        TitleRow {
            id: ALPHA,
            facet: "movie",
            created_at: "2026-01-01T00:00:00Z",
            folder_path: "/media/Movies/Alpha Movie (2020)",
            columns: &[
                ("language", "en"),
                ("country", "US"),
                ("studio", "Northwind Pictures"),
                ("min_availability", "released"),
                ("digital_release_date", "2026-03-10"),
            ],
            runtime: Some(120),
        },
    )
    .await;
    insert_title(
        datastore,
        TitleRow {
            id: BRAVO,
            facet: "movie",
            created_at: "2026-02-15T00:00:00Z",
            folder_path: "/media/Movies/Bravo Movie",
            columns: &[
                ("language", "fr"),
                ("country", "FR"),
                ("studio", "Eastgate"),
                ("min_availability", "announced"),
                ("digital_release_date", "2025-06-01"),
            ],
            runtime: Some(90),
        },
    )
    .await;
    insert_title(
        datastore,
        TitleRow {
            id: CHARLIE,
            facet: "movie",
            created_at: "2026-01-01T00:00:00Z",
            folder_path: "/media/Movies/Charlie_100%",
            columns: &[("language", "EN"), ("studio", "Éclair Studio")],
            runtime: None,
        },
    )
    .await;
    insert_title(
        datastore,
        TitleRow {
            id: DELTA,
            facet: "series",
            created_at: "2026-01-01T00:00:00Z",
            folder_path: "/media/Series/Delta",
            columns: &[
                ("network", "Harbor TV"),
                ("first_aired", "2024-09-01"),
                ("content_status", "continuing"),
            ],
            runtime: None,
        },
    )
    .await;
    insert_title(
        datastore,
        TitleRow {
            id: ECHO,
            facet: "series",
            created_at: "2026-01-01T00:00:00Z",
            folder_path: "/media/Series/Echo",
            columns: &[
                ("network", "harbor tv"),
                ("first_aired", "2010-01-01"),
                ("content_status", "ended"),
            ],
            runtime: None,
        },
    )
    .await;
    insert_title(
        datastore,
        TitleRow {
            id: FOXTROT,
            facet: "series",
            created_at: "2026-01-01T00:00:00Z",
            folder_path: "/media/Series/Foxtrot",
            columns: &[("network", "Lighthouse")],
            runtime: None,
        },
    )
    .await;

    insert_genre(datastore, ALPHA, "drama").await;
    insert_genre(datastore, DELTA, "comedy").await;

    insert_rating(datastore, ALPHA, "imdb", 8.0, 5_000).await;
    insert_rating(datastore, ALPHA, "Rotten Tomatoes", 9.0, 0).await;
    insert_rating(datastore, BRAVO, "IMDb", 6.0, 50).await;
    insert_rating(datastore, DELTA, "tvdb", 0.75, 20).await;

    // Minimum ages: Alpha's US row gives one; Bravo's US row has none, so its
    // German row's counts; Delta's first row is British and its US row has
    // no age, so the British age counts and its US label skips a blank entry;
    // Echo's US label is off the certification ladder. Charlie's US row holds
    // no certification.
    insert_content_rating(datastore, ALPHA, 0, "US", &["PG-13"], Some(13)).await;
    insert_content_rating(datastore, BRAVO, 0, "US", &["R"], None).await;
    insert_content_rating(datastore, BRAVO, 1, "DE", &[], Some(16)).await;
    insert_content_rating(datastore, CHARLIE, 0, "US", &[], None).await;
    insert_content_rating(datastore, DELTA, 0, "GB", &["15"], Some(15)).await;
    insert_content_rating(datastore, DELTA, 1, "US", &[" ", "tv-14"], None).await;
    insert_content_rating(datastore, ECHO, 0, "US", &["NR"], Some(18)).await;

    // Bravo chooses its own quality profile; the others take a default.
    run(
        datastore,
        "UPDATE titles SET quality_profile_id = 'SD-Profile' WHERE id = {}",
        vec![text(BRAVO)],
    )
    .await;

    let alpha_path = "/media/Movies/Alpha Movie (2020)/Alpha.Movie.2160p-GRPONE.mkv";
    insert_file(
        datastore,
        FileRow {
            dims: (3840, 2160),
            hdr: Some("HDR10"),
            audio: Some("TRUEHD"),
            release_group: Some("GRPONE"),
            ..file("file-alpha", ALPHA, alpha_path, 4_000)
        },
    )
    .await;
    insert_collection(
        datastore,
        "col-alpha",
        ALPHA,
        "movie",
        "1",
        true,
        Some(alpha_path),
    )
    .await;
    let bravo_path = "/media/Movies/Bravo Movie/Bravo.Movie.1080p-grptwo.mkv";
    insert_file(
        datastore,
        FileRow {
            dims: (1920, 1080),
            audio: Some("AAC"),
            release_group: Some("grptwo"),
            ..file("file-bravo", BRAVO, bravo_path, 1_000)
        },
    )
    .await;
    insert_collection(
        datastore,
        "col-bravo",
        BRAVO,
        "movie",
        "1",
        true,
        Some(bravo_path),
    )
    .await;

    // Delta: season 1 fully on disk, season 2 aired with nothing on disk, and
    // a special. Every season and episode is monitored.
    insert_collection(datastore, "delta-s0", DELTA, "specials", "0", true, None).await;
    insert_collection(datastore, "delta-s1", DELTA, "season", "1", true, None).await;
    insert_collection(datastore, "delta-s2", DELTA, "season", "2", true, None).await;
    for number in 1..=2 {
        let episode = format!("delta-s1e{number}");
        let file_id = format!("file-delta-{number}");
        let path = format!("/media/Series/Delta/S01E0{number}.mkv");
        insert_episode(datastore, &episode, DELTA, "delta-s1", "2024-09-01", true).await;
        insert_file(datastore, file(&file_id, DELTA, &path, 500)).await;
        link_file(datastore, &file_id, &episode).await;
    }
    insert_episode(
        datastore,
        "delta-s2e1",
        DELTA,
        "delta-s2",
        "2026-11-25",
        true,
    )
    .await;
    insert_episode(
        datastore,
        "delta-s0e1",
        DELTA,
        "delta-s0",
        "2024-01-01",
        true,
    )
    .await;

    // Echo: nothing monitored, nothing on disk.
    insert_collection(datastore, "echo-s1", ECHO, "season", "1", false, None).await;
    insert_episode(datastore, "echo-s1e1", ECHO, "echo-s1", "2010-01-01", false).await;

    // Foxtrot: one season monitored and one not.
    insert_collection(datastore, "foxtrot-s1", FOXTROT, "season", "1", true, None).await;
    insert_collection(datastore, "foxtrot-s2", FOXTROT, "season", "2", false, None).await;
    insert_episode(
        datastore,
        "foxtrot-s1e1",
        FOXTROT,
        "foxtrot-s1",
        "2099-01-01",
        true,
    )
    .await;
    insert_episode(
        datastore,
        "foxtrot-s2e1",
        FOXTROT,
        "foxtrot-s2",
        "2099-01-01",
        false,
    )
    .await;
}

fn with(conditions: TitleCatalogConditions) -> TitleCatalogFilter {
    TitleCatalogFilter {
        conditions: TitleCatalogConditions {
            today: Some(today()),
            ..conditions
        },
        ..TitleCatalogFilter::default()
    }
}

async fn ids(store: &TitleStore, filter: TitleCatalogFilter) -> Vec<String> {
    let result = store
        .list_for_libraries_catalog(
            None,
            &[LIBRARY_ID.to_string()],
            None,
            filter,
            TitleCatalogSort::new(TitleCatalogSortKey::Title, SortDirection::Asc),
            50,
            0,
            TitleListProjection::default(),
            TitleCatalogAggregates {
                total_count: true,
                filter_counts: true,
                file_state_counts: true,
                managed_bytes: true,
            },
        )
        .await
        .expect("the catalog query should run");
    let ids = result
        .items
        .into_iter()
        .map(|title| title.id)
        .collect::<Vec<_>>();
    assert_eq!(
        result.total_count,
        ids.len(),
        "the total should count the page's titles: {ids:?}"
    );
    ids
}

fn only(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

fn all_but(names: &[&str]) -> Vec<String> {
    ALL.iter()
        .filter(|name| !names.contains(name))
        .map(|name| (*name).to_string())
        .collect()
}

fn rating(
    source: &str,
    aliases: &[&str],
    scale: f64,
    comparison: TitleCatalogNumberComparison,
    minimum_votes: Option<i64>,
) -> TitleCatalogRatingCondition {
    TitleCatalogRatingCondition {
        source: source.to_string(),
        source_aliases: aliases.iter().map(|alias| (*alias).to_string()).collect(),
        scale,
        comparison,
        minimum_votes,
    }
}

fn imdb(comparison: TitleCatalogNumberComparison) -> TitleCatalogRatingCondition {
    rating("imdb", &["imdb"], 10.0, comparison, None)
}

fn tomatoes(comparison: TitleCatalogNumberComparison) -> TitleCatalogRatingCondition {
    rating(
        "tomatoes",
        &["rottentomatoes", "tomatoes"],
        100.0,
        comparison,
        None,
    )
}

fn value(
    field: TitleCatalogValueField,
    include: &[&str],
    exclude: &[&str],
) -> TitleCatalogConditions {
    TitleCatalogConditions {
        values: vec![TitleCatalogValueCondition {
            field,
            include: include.iter().map(|value| (*value).to_string()).collect(),
            exclude: exclude.iter().map(|value| (*value).to_string()).collect(),
        }],
        ..TitleCatalogConditions::default()
    }
}

fn date(
    kind: TitleCatalogDateKind,
    range: TitleCatalogDateRange,
    negate: bool,
) -> TitleCatalogConditions {
    TitleCatalogConditions {
        dates: vec![TitleCatalogDateCondition {
            kind,
            range,
            negate,
        }],
        ..TitleCatalogConditions::default()
    }
}

fn text_condition(
    field: TitleCatalogTextField,
    operator: TitleCatalogTextOperator,
    value: &str,
    negate: bool,
) -> TitleCatalogConditions {
    TitleCatalogConditions {
        texts: vec![TitleCatalogTextCondition {
            field,
            operator,
            value: value.to_string(),
            negate,
        }],
        ..TitleCatalogConditions::default()
    }
}

fn number(
    field: TitleCatalogNumberField,
    comparison: TitleCatalogNumberComparison,
) -> TitleCatalogConditions {
    TitleCatalogConditions {
        numbers: vec![TitleCatalogNumberCondition { field, comparison }],
        ..TitleCatalogConditions::default()
    }
}

async fn assert_conditions(datastore: StoreDatastore) {
    use TitleCatalogNumberComparison::{AtLeast, AtMost, Between, Exactly};

    seed(&datastore).await;
    let store = TitleStore::new(datastore);
    let check = async |conditions: TitleCatalogConditions, expected: Vec<String>, case: &str| {
        assert_eq!(ids(&store, with(conditions)).await, expected, "{case}");
    };

    // Exclusions next to the existing include lists.
    check(
        TitleCatalogConditions {
            exclude_genre_tag_keys: vec!["drama".into()],
            ..Default::default()
        },
        all_but(&[ALPHA]),
        "excluded genre",
    )
    .await;
    check(
        TitleCatalogConditions {
            exclude_content_statuses: vec![TitleCatalogContentStatus::Continuing],
            ..Default::default()
        },
        all_but(&[DELTA]),
        "excluded status keeps titles without one",
    )
    .await;

    // Ratings, on each source's own scale.
    let ratings =
        |list: Vec<TitleCatalogRatingCondition>, any: bool, keep: bool| TitleCatalogConditions {
            ratings: list,
            ratings_match_any: any,
            ratings_keep_unrated: keep,
            ..Default::default()
        };
    check(
        ratings(vec![imdb(AtLeast(7.0))], false, false),
        only(&[ALPHA]),
        "imdb at least",
    )
    .await;
    check(
        ratings(vec![imdb(AtMost(7.0))], false, false),
        only(&[BRAVO]),
        "imdb at most, matched across source spellings",
    )
    .await;
    check(
        ratings(vec![imdb(Between(6.0, 8.0))], false, false),
        only(&[ALPHA, BRAVO]),
        "imdb between, bounds inclusive",
    )
    .await;
    check(
        ratings(
            vec![rating("imdb", &["imdb"], 10.0, AtLeast(1.0), Some(100))],
            false,
            false,
        ),
        only(&[ALPHA]),
        "minimum votes",
    )
    .await;
    check(
        ratings(vec![tomatoes(AtLeast(90.0))], false, false),
        only(&[ALPHA]),
        "hundred-point source",
    )
    .await;
    check(
        ratings(
            vec![rating(
                "tvdb",
                &["tvdb", "thetvdb"],
                10.0,
                Exactly(7.5),
                None,
            )],
            false,
            false,
        ),
        only(&[DELTA]),
        "a rating stored on the unit scale",
    )
    .await;
    check(
        ratings(
            vec![imdb(AtLeast(5.0)), tomatoes(AtLeast(85.0))],
            false,
            false,
        ),
        only(&[ALPHA]),
        "all ratings",
    )
    .await;
    check(
        ratings(vec![imdb(AtLeast(7.0)), imdb(AtMost(6.0))], true, false),
        only(&[ALPHA, BRAVO]),
        "any rating",
    )
    .await;
    check(
        ratings(vec![tomatoes(AtLeast(95.0))], false, true),
        all_but(&[ALPHA]),
        "unrated titles kept, a rated title below the bound dropped",
    )
    .await;
    check(
        ratings(
            vec![imdb(AtLeast(7.0)), tomatoes(AtLeast(95.0))],
            true,
            true,
        ),
        all_but(&[BRAVO]),
        "any-of keeps a title no listed source rates, not one a source rated below the bound",
    )
    .await;
    check(
        ratings(
            vec![imdb(AtLeast(7.0)), tomatoes(AtLeast(95.0))],
            false,
            true,
        ),
        all_but(&[ALPHA, BRAVO]),
        "all-of keeps unrated per condition",
    )
    .await;

    // Include and exclude lists.
    check(
        value(TitleCatalogValueField::OriginalLanguage, &["en"], &[]),
        only(&[ALPHA, CHARLIE]),
        "language, any case",
    )
    .await;
    check(
        value(TitleCatalogValueField::OriginalLanguage, &[], &["en"]),
        all_but(&[ALPHA, CHARLIE]),
        "excluded language keeps titles without one",
    )
    .await;
    check(
        value(TitleCatalogValueField::Country, &["us", "fr"], &["fr"]),
        only(&[ALPHA]),
        "country included and excluded",
    )
    .await;
    check(
        value(TitleCatalogValueField::Studio, &["northwind pictures"], &[]),
        only(&[ALPHA]),
        "studio",
    )
    .await;
    check(
        value(TitleCatalogValueField::Studio, &["Éclair Studio"], &[]),
        only(&[CHARLIE]),
        "a value with a non-ASCII capital matches its own spelling",
    )
    .await;
    check(
        value(TitleCatalogValueField::Studio, &["ÉCLAIR STUDIO"], &[]),
        only(&[CHARLIE]),
        "ASCII letters fold around a non-ASCII capital",
    )
    .await;
    check(
        value(TitleCatalogValueField::Network, &["Harbor TV"], &[]),
        only(&[DELTA, ECHO]),
        "network",
    )
    .await;
    check(
        value(
            TitleCatalogValueField::MinimumAvailability,
            &["announced"],
            &[],
        ),
        only(&[BRAVO]),
        "minimum availability",
    )
    .await;
    check(
        value(TitleCatalogValueField::AgeRating, &["pg-13"], &[]),
        only(&[ALPHA]),
        "age rating",
    )
    .await;
    check(
        value(TitleCatalogValueField::AgeRating, &[], &["R"]),
        all_but(&[BRAVO]),
        "excluded age rating",
    )
    .await;
    check(
        value(TitleCatalogValueField::Resolution, &["2160p"], &[]),
        only(&[ALPHA]),
        "resolution",
    )
    .await;
    check(
        value(TitleCatalogValueField::HdrFormat, &["SDR"], &[]),
        only(&[BRAVO, DELTA]),
        "SDR is a file without an HDR format",
    )
    .await;
    check(
        value(TitleCatalogValueField::HdrFormat, &["hdr10"], &[]),
        only(&[ALPHA]),
        "HDR format",
    )
    .await;
    check(
        value(TitleCatalogValueField::AudioCodec, &["truehd"], &[]),
        only(&[ALPHA]),
        "audio codec",
    )
    .await;
    check(
        value(TitleCatalogValueField::ReleaseGroup, &["GRPTWO"], &[]),
        only(&[BRAVO]),
        "release group",
    )
    .await;
    let profiles = || {
        let mut by_facet = BTreeMap::new();
        by_facet.insert("movie".to_string(), "uhd-profile".to_string());
        let mut by_profile_id = BTreeMap::new();
        by_profile_id.insert("sd-profile".to_string(), "sd-profile".to_string());
        Some(TitleCatalogProfileNames {
            by_profile_id,
            by_facet,
            global: Some("hd-profile".to_string()),
            ..Default::default()
        })
    };
    let profile = |include: &[&str], exclude: &[&str]| TitleCatalogConditions {
        quality_profile_ids: profiles(),
        ..value(TitleCatalogValueField::QualityProfile, include, exclude)
    };
    check(
        profile(&["UHD-PROFILE"], &[]),
        only(&[ALPHA, CHARLIE]),
        "quality profile id resolved through the facet default",
    )
    .await;
    check(
        profile(&["sd-profile"], &[]),
        only(&[BRAVO]),
        "quality profile id a title chose for itself",
    )
    .await;
    check(
        profile(&[], &["uhd-profile"]),
        all_but(&[ALPHA, CHARLIE]),
        "excluded quality profile id",
    )
    .await;
    check(
        profile(&["hd-profile", "sd-profile"], &["sd-profile"]),
        only(&[DELTA, ECHO, FOXTROT]),
        "quality profile ids included and excluded",
    )
    .await;

    // Dates, against a fixed today.
    check(
        date(
            TitleCatalogDateKind::Release,
            TitleCatalogDateRange::Between(day("2026-03-01"), day("2026-03-31")),
            false,
        ),
        only(&[ALPHA]),
        "any release date between",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::DigitalRelease,
            TitleCatalogDateRange::Before(day("2026-01-01")),
            false,
        ),
        only(&[BRAVO]),
        "digital release before",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::DigitalRelease,
            TitleCatalogDateRange::Last(365),
            true,
        ),
        all_but(&[ALPHA]),
        "not in the last year keeps titles without a date",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::EpisodeAired,
            TitleCatalogDateRange::Last(30),
            false,
        ),
        only(&[DELTA]),
        "an episode aired in the last month",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::FirstAired,
            TitleCatalogDateRange::Before(day("2015-01-01")),
            false,
        ),
        only(&[ECHO]),
        "first aired before",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::Added,
            TitleCatalogDateRange::After(day("2026-02-01")),
            false,
        ),
        only(&[BRAVO]),
        "added after",
    )
    .await;
    check(
        date(
            TitleCatalogDateKind::Added,
            TitleCatalogDateRange::Between(day("2026-02-15"), day("2026-02-15")),
            false,
        ),
        only(&[BRAVO]),
        "a one-day range includes that day",
    )
    .await;
    // Bravo was added at midnight UTC on 15 February, which is the evening of
    // the 14th seven hours west of UTC.
    let viewer =
        |conditions: TitleCatalogConditions, utc_offset_minutes: i32| TitleCatalogConditions {
            utc_offset_minutes,
            ..conditions
        };
    let added_on = |day_text: &str| {
        date(
            TitleCatalogDateKind::Added,
            TitleCatalogDateRange::Between(day(day_text), day(day_text)),
            false,
        )
    };
    check(
        viewer(added_on("2026-02-14"), 0),
        only(&[]),
        "added on the 14th in UTC",
    )
    .await;
    check(
        viewer(added_on("2026-02-14"), -420),
        only(&[BRAVO]),
        "added on the 14th west of UTC",
    )
    .await;
    check(
        viewer(added_on("2026-02-15"), -420),
        only(&[]),
        "not added on the 15th west of UTC",
    )
    .await;

    // Text, case-blind, with wildcards taken literally.
    check(
        text_condition(
            TitleCatalogTextField::Title,
            TitleCatalogTextOperator::EndsWith,
            "-SERIES",
            false,
        ),
        only(&[DELTA, ECHO, FOXTROT]),
        "title ends with",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::Title,
            TitleCatalogTextOperator::Contains,
            "movie",
            true,
        ),
        only(&[DELTA, ECHO, FOXTROT]),
        "title does not contain",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::Path,
            TitleCatalogTextOperator::Contains,
            "%",
            false,
        ),
        only(&[CHARLIE]),
        "a percent sign is literal",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::Path,
            TitleCatalogTextOperator::Contains,
            "e_1",
            false,
        ),
        only(&[CHARLIE]),
        "an underscore is literal",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::FileName,
            TitleCatalogTextOperator::StartsWith,
            "alpha.movie",
            false,
        ),
        only(&[ALPHA]),
        "file name starts with",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::FileName,
            TitleCatalogTextOperator::Contains,
            "Movies",
            false,
        ),
        Vec::new(),
        "file name leaves out the folders",
    )
    .await;
    check(
        text_condition(
            TitleCatalogTextField::ReleaseGroup,
            TitleCatalogTextOperator::Equals,
            "grpone",
            false,
        ),
        only(&[ALPHA]),
        "release group is",
    )
    .await;

    // Numbers.
    check(
        number(TitleCatalogNumberField::SizeOnDisk, AtLeast(2_000.0)),
        only(&[ALPHA]),
        "size on disk",
    )
    .await;
    check(
        number(TitleCatalogNumberField::SizeOnDisk, Exactly(1_000.0)),
        only(&[BRAVO, DELTA]),
        "size on disk counts linked episode files",
    )
    .await;
    check(
        number(TitleCatalogNumberField::RuntimeMinutes, AtMost(100.0)),
        only(&[BRAVO]),
        "runtime leaves out titles without one",
    )
    .await;
    check(
        number(TitleCatalogNumberField::SeasonCount, Exactly(2.0)),
        only(&[DELTA, FOXTROT]),
        "season count leaves out specials",
    )
    .await;
    check(
        number(
            TitleCatalogNumberField::EpisodeProgress,
            Between(45.0, 55.0),
        ),
        only(&[DELTA]),
        "episode progress counts the aired special, as the card does",
    )
    .await;
    check(
        number(TitleCatalogNumberField::AverageEpisodeSize, AtLeast(400.0)),
        only(&[DELTA]),
        "average episode size",
    )
    .await;
    check(
        number(TitleCatalogNumberField::MinimumAge, AtLeast(16.0)),
        only(&[BRAVO, ECHO]),
        "minimum age",
    )
    .await;
    check(
        number(TitleCatalogNumberField::MinimumAge, Exactly(15.0)),
        only(&[DELTA]),
        "minimum age falls back past a US row without one",
    )
    .await;
    check(
        number(TitleCatalogNumberField::CertificationLevel, AtMost(2.0)),
        only(&[ALPHA, DELTA]),
        "certification level reads the first non-blank US label",
    )
    .await;
    check(
        number(TitleCatalogNumberField::CertificationLevel, AtLeast(3.0)),
        only(&[BRAVO]),
        "a label off the ladder has no level",
    )
    .await;

    // Library fields.
    let seasons = |shares: Vec<TitleCatalogMonitoredShare>| TitleCatalogConditions {
        seasons_monitored: shares,
        ..Default::default()
    };
    let episodes = |shares: Vec<TitleCatalogMonitoredShare>| TitleCatalogConditions {
        episodes_monitored: shares,
        ..Default::default()
    };
    check(
        seasons(vec![TitleCatalogMonitoredShare::All]),
        only(&[DELTA]),
        "all seasons monitored",
    )
    .await;
    check(
        seasons(vec![TitleCatalogMonitoredShare::Some]),
        only(&[FOXTROT]),
        "some seasons monitored",
    )
    .await;
    check(
        seasons(vec![
            TitleCatalogMonitoredShare::None,
            TitleCatalogMonitoredShare::Some,
        ]),
        only(&[ECHO, FOXTROT]),
        "season shares combine as any-of",
    )
    .await;
    check(
        episodes(vec![TitleCatalogMonitoredShare::All]),
        only(&[DELTA]),
        "all episodes monitored",
    )
    .await;
    check(
        episodes(vec![TitleCatalogMonitoredShare::None]),
        only(&[ECHO]),
        "no episodes monitored",
    )
    .await;
    check(
        TitleCatalogConditions {
            has_missing_season: Some(true),
            ..Default::default()
        },
        only(&[DELTA]),
        "has a missing season",
    )
    .await;
    check(
        TitleCatalogConditions {
            has_missing_season: Some(false),
            ..Default::default()
        },
        all_but(&[DELTA]),
        "has no missing season",
    )
    .await;

    // Families combine with AND.
    check(
        TitleCatalogConditions {
            ratings: vec![imdb(AtLeast(1.0))],
            numbers: vec![TitleCatalogNumberCondition {
                field: TitleCatalogNumberField::RuntimeMinutes,
                comparison: AtMost(100.0),
            }],
            ..value(TitleCatalogValueField::OriginalLanguage, &[], &["en"])
        },
        only(&[BRAVO]),
        "conditions combine with AND",
    )
    .await;

    // Value options list what titles in scope hold.
    let options = async |field| {
        store
            .title_catalog_value_options(None, &[LIBRARY_ID.to_string()], &[], field)
            .await
            .expect("value options should load")
    };
    let languages = options(TitleCatalogValueField::OriginalLanguage).await;
    assert_eq!(
        languages.len(),
        2,
        "case variants are one option: {languages:?}"
    );
    assert!(languages[0].eq_ignore_ascii_case("en"), "{languages:?}");
    assert_eq!(languages[1], "fr");
    assert_eq!(
        options(TitleCatalogValueField::AgeRating).await,
        only(&["NR", "PG-13", "R", "TV-14"])
    );
    assert_eq!(
        options(TitleCatalogValueField::HdrFormat).await,
        only(&["HDR10", "SDR"])
    );
    assert_eq!(
        options(TitleCatalogValueField::Resolution).await,
        only(&["1080P", "2160P"])
    );
    assert_eq!(
        options(TitleCatalogValueField::ReleaseGroup).await,
        only(&["GRPONE", "grptwo"])
    );
    assert_eq!(
        options(TitleCatalogValueField::Network).await,
        only(&["Harbor TV", "Lighthouse"])
    );
    assert_eq!(
        options(TitleCatalogValueField::QualityProfile).await,
        only(&["sd-profile"]),
        "quality profile options are the ids titles chose for themselves"
    );
    assert!(
        options(TitleCatalogValueField::Studio)
            .await
            .contains(&"Éclair Studio".to_string())
    );
}

#[tokio::test]
async fn sqlite_catalog_conditions_select_the_expected_titles() {
    assert_conditions(sqlite_datastore().await).await;
}

/// The id reader narrows by the candidate ids and the conditions together:
/// a title outside the candidates never comes back, and neither does a
/// candidate the conditions reject.
async fn matching_ids(store: &TitleStore, candidates: &[&str]) -> Vec<String> {
    let mut ids = store
        .list_title_ids_matching_catalog_filter(
            None,
            &[LIBRARY_ID.to_string()],
            TitleCatalogFilter {
                title_ids: candidates.iter().map(|id| (*id).to_string()).collect(),
                ..with(text_condition(
                    TitleCatalogTextField::Title,
                    TitleCatalogTextOperator::Contains,
                    "movie",
                    false,
                ))
            },
        )
        .await
        .expect("the id read should run");
    ids.sort();
    ids
}

#[tokio::test]
async fn sqlite_matching_ids_keep_candidates_that_pass_the_conditions() {
    let datastore = sqlite_datastore().await;
    seed(&datastore).await;
    let store = TitleStore::new(datastore);

    assert_eq!(
        matching_ids(&store, &[ALPHA, CHARLIE, DELTA, ECHO]).await,
        only(&[ALPHA, CHARLIE]),
    );
    assert_eq!(matching_ids(&store, &[DELTA]).await, only(&[]));
}

#[tokio::test]
async fn sqlite_matching_ids_split_a_long_candidate_list_across_statements() {
    let datastore = sqlite_datastore().await;
    seed(&datastore).await;
    let store = TitleStore::new(datastore);
    let candidates = [
        FOXTROT,
        ALPHA,
        "unknown-one",
        DELTA,
        BRAVO,
        "unknown-two",
        CHARLIE,
        ECHO,
        ALPHA,
    ];
    let one = matching_ids(&store, &candidates).await;
    assert_eq!(one, only(&[ALPHA, BRAVO, CHARLIE]));

    // The filter binds a few values of its own; leave room for two ids per
    // statement so the nine candidates take several statements.
    let filter = TitleCatalogFilter {
        title_ids: Vec::new(),
        ..with(text_condition(
            TitleCatalogTextField::Title,
            TitleCatalogTextOperator::Contains,
            "movie",
            false,
        ))
    };
    let (_, other_args) = super::build_title_catalog_where_sql(
        None,
        &[LIBRARY_ID.to_string()],
        None,
        &filter,
        TitleCatalogSqlDialect::Sqlite,
    );
    let _lowered =
        crate::media::id_list_statements::lower_max_binds_for_tests(other_args.len() + 2);
    assert_eq!(matching_ids(&store, &candidates).await, one);
}

#[tokio::test]
async fn postgres_catalog_conditions_select_the_expected_titles() {
    let Ok(url) = std::env::var("SCRYER_TEST_POSTGRES_URL") else {
        eprintln!("skipped: SCRYER_TEST_POSTGRES_URL must name an isolated test database");
        return;
    };
    let admin = sqlx::PgPool::connect(&url).await.unwrap();
    let schema = format!("catalog_conditions_{}", uuid::Uuid::new_v4().simple());
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .unwrap();
    let options: sqlx::postgres::PgConnectOptions = url.parse().unwrap();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_with(options.options([("search_path", schema.as_str())]))
        .await
        .unwrap();
    scryer_infrastructure_datastore::postgres::replay_source_catalog_for_fresh_install(&pool, None)
        .await
        .unwrap();
    assert_conditions(StoreDatastore::Postgres { pool: pool.clone() }).await;
    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .unwrap();
}

/// Without conditions the WHERE clause is the one the catalog built before
/// conditions existed: nothing is added and nothing is bound, on either engine.
#[test]
fn empty_conditions_leave_the_existing_filter_untouched() {
    for dialect in [
        TitleCatalogSqlDialect::Sqlite,
        TitleCatalogSqlDialect::Postgres,
    ] {
        let mut clauses = Vec::new();
        let mut args = Vec::new();
        catalog_conditions::push_condition_clauses(
            &TitleCatalogConditions {
                today: Some(today()),
                ratings_match_any: true,
                ratings_keep_unrated: true,
                ..Default::default()
            },
            dialect,
            &mut clauses,
            &mut args,
        );
        assert!(clauses.is_empty(), "{clauses:?}");
        assert!(args.is_empty());
    }
}

/// Every placeholder has exactly one bind, in both dialects, for a filter that
/// uses every family at once.
#[test]
fn every_family_binds_one_value_per_placeholder() {
    use TitleCatalogNumberComparison::{AtLeast, Between};
    let conditions = TitleCatalogConditions {
        exclude_genre_tag_keys: vec!["drama".into()],
        exclude_theme_tag_keys: vec!["heist".into()],
        exclude_user_tags: vec!["Later".into()],
        exclude_content_statuses: vec![TitleCatalogContentStatus::Ended],
        ratings: vec![
            rating("imdb", &["imdb"], 10.0, Between(5.0, 9.0), Some(10)),
            tomatoes(AtLeast(60.0)),
        ],
        ratings_match_any: true,
        ratings_keep_unrated: true,
        values: TitleCatalogValueField::ALL
            .iter()
            .map(|field| TitleCatalogValueCondition {
                field: *field,
                include: vec!["one".into(), "SDR".into()],
                exclude: vec!["two".into()],
            })
            .collect(),
        dates: [
            TitleCatalogDateKind::Release,
            TitleCatalogDateKind::DigitalRelease,
            TitleCatalogDateKind::FirstAired,
            TitleCatalogDateKind::EpisodeAired,
            TitleCatalogDateKind::Added,
        ]
        .into_iter()
        .map(|kind| TitleCatalogDateCondition {
            kind,
            range: TitleCatalogDateRange::Next(7),
            negate: true,
        })
        .collect(),
        texts: vec![TitleCatalogTextCondition {
            field: TitleCatalogTextField::FileName,
            operator: TitleCatalogTextOperator::Contains,
            value: "x".into(),
            negate: false,
        }],
        numbers: [
            TitleCatalogNumberField::SizeOnDisk,
            TitleCatalogNumberField::RuntimeMinutes,
            TitleCatalogNumberField::SeasonCount,
            TitleCatalogNumberField::EpisodeProgress,
            TitleCatalogNumberField::AverageEpisodeSize,
            TitleCatalogNumberField::MinimumAge,
            TitleCatalogNumberField::CertificationLevel,
        ]
        .into_iter()
        .map(|field| TitleCatalogNumberCondition {
            field,
            comparison: Between(1.0, 2.0),
        })
        .collect(),
        seasons_monitored: vec![TitleCatalogMonitoredShare::Some],
        episodes_monitored: vec![TitleCatalogMonitoredShare::All],
        has_missing_season: Some(true),
        today: Some(today()),
        utc_offset_minutes: -420,
        quality_profile_ids: Some(TitleCatalogProfileNames {
            global: Some("hd".into()),
            ..Default::default()
        }),
    };
    for dialect in [
        TitleCatalogSqlDialect::Sqlite,
        TitleCatalogSqlDialect::Postgres,
    ] {
        let mut clauses = Vec::new();
        let mut args = Vec::new();
        catalog_conditions::push_condition_clauses(&conditions, dialect, &mut clauses, &mut args);
        let sql = clauses.join(" AND ");
        assert_eq!(sql.matches("{}").count(), args.len(), "{sql}");
    }
}

/// The SQLite plans read ratings, files, episodes and release days through
/// indexes keyed on the title or the date, never by scanning those tables.
#[tokio::test]
async fn sqlite_condition_plans_use_indexes() {
    use TitleCatalogNumberComparison::AtLeast;
    let datastore = sqlite_datastore().await;
    seed(&datastore).await;
    let cases: Vec<(&str, TitleCatalogConditions)> = vec![
        (
            "rating",
            TitleCatalogConditions {
                ratings: vec![imdb(AtLeast(7.0))],
                ratings_keep_unrated: true,
                ..Default::default()
            },
        ),
        (
            "release",
            date(
                TitleCatalogDateKind::Release,
                TitleCatalogDateRange::Last(30),
                false,
            ),
        ),
        (
            "episode aired",
            date(
                TitleCatalogDateKind::EpisodeAired,
                TitleCatalogDateRange::Last(30),
                false,
            ),
        ),
        (
            "file",
            value(TitleCatalogValueField::AudioCodec, &["AAC"], &[]),
        ),
        (
            "age rating",
            value(TitleCatalogValueField::AgeRating, &["R"], &[]),
        ),
        (
            "size",
            number(TitleCatalogNumberField::SizeOnDisk, AtLeast(1.0)),
        ),
        (
            "progress",
            number(TitleCatalogNumberField::EpisodeProgress, AtLeast(1.0)),
        ),
        (
            "minimum age",
            number(TitleCatalogNumberField::MinimumAge, AtLeast(1.0)),
        ),
        (
            "certification level",
            number(TitleCatalogNumberField::CertificationLevel, AtLeast(1.0)),
        ),
        (
            "seasons",
            TitleCatalogConditions {
                seasons_monitored: vec![TitleCatalogMonitoredShare::Some],
                has_missing_season: Some(true),
                ..Default::default()
            },
        ),
    ];
    for (case, conditions) in cases {
        let (where_sql, args) = super::build_title_catalog_where_sql(
            None,
            &[LIBRARY_ID.to_string()],
            None,
            &with(conditions),
            TitleCatalogSqlDialect::Sqlite,
        );
        let sql = format!("SELECT titles.id FROM titles WHERE {where_sql}");
        let plan = SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await
        .unwrap_or_else(|error| panic!("{case}: plan should load: {error}\n{sql}"))
        .iter()
        .map(|row| row.text("detail").unwrap())
        .collect::<Vec<_>>();
        eprintln!("{case}: {plan:#?}");
        if case == "age rating" {
            assert!(
                plan.iter().any(|detail| detail
                    .contains("USING INDEX idx_title_content_certifications_value")
                    || detail
                        .contains("USING COVERING INDEX idx_title_content_certifications_value")),
                "{case}: the filter reads the certification index: {plan:#?}"
            );
        }
        for table in [
            "title_metadata_external_ratings",
            "media_files",
            "episodes",
            "title_release_days",
            "collections",
            "title_content_ratings",
            "title_content_certifications",
            "file_episode_map",
        ] {
            assert!(
                !plan.iter().any(|detail| {
                    detail.starts_with("SCAN")
                        && (detail.contains(&format!(" {table}"))
                            || detail.contains("catalog_rating")
                            || detail.contains("catalog_file")
                            || detail.contains("catalog_air")
                            || detail.contains("catalog_size")
                            || detail.contains("catalog_progress")
                            || detail.contains("catalog_season")
                            || detail.contains("catalog_missing")
                            || detail.contains("catalog_certification")
                            || detail.contains("catalog_age")
                            || detail.contains("catalog_level_rating")
                            || detail.contains("catalog_level_us"))
                }),
                "{case}: should not scan {table}: {plan:#?}"
            );
        }
    }
}

/// The added date compares the bare column with the instants the viewer's
/// days start at, so the created-at index serves it on both engines. At UTC
/// SQLite binds the same day text as before offsets existed.
#[test]
fn added_dates_bind_the_viewers_day_starts() {
    let instant = |text: &str| {
        chrono::DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&chrono::Utc)
    };
    let cases = [
        (0, "2026-02-15", "2026-02-16"),
        (-420, "2026-02-15T07:00:00", "2026-02-16T07:00:00"),
        (540, "2026-02-14T15:00:00", "2026-02-15T15:00:00"),
        (330, "2026-02-14T18:30:00", "2026-02-15T18:30:00"),
    ];
    for (utc_offset_minutes, first, after_last) in cases {
        let conditions = TitleCatalogConditions {
            today: Some(today()),
            utc_offset_minutes,
            ..date(
                TitleCatalogDateKind::Added,
                TitleCatalogDateRange::Between(day("2026-02-15"), day("2026-02-15")),
                false,
            )
        };
        for dialect in [
            TitleCatalogSqlDialect::Sqlite,
            TitleCatalogSqlDialect::Postgres,
        ] {
            let mut clauses = Vec::new();
            let mut args = Vec::new();
            catalog_conditions::push_condition_clauses(
                &conditions,
                dialect,
                &mut clauses,
                &mut args,
            );
            assert_eq!(
                clauses,
                vec!["(titles.created_at >= {} AND titles.created_at < {})".to_string()],
                "{utc_offset_minutes} {dialect:?}"
            );
            let bound = |text: &str| match dialect {
                TitleCatalogSqlDialect::Sqlite => text.to_string(),
                TitleCatalogSqlDialect::Postgres => {
                    let text = if text.len() == 10 {
                        format!("{text}T00:00:00Z")
                    } else {
                        format!("{text}Z")
                    };
                    instant(&text).to_rfc3339()
                }
            };
            let bound_args = args
                .iter()
                .map(|arg| match (dialect, arg) {
                    (TitleCatalogSqlDialect::Sqlite, SqlArg::Text(text)) => text.clone(),
                    (TitleCatalogSqlDialect::Postgres, SqlArg::Timestamp(at)) => at.to_rfc3339(),
                    _ => panic!("{utc_offset_minutes} {dialect:?}: unexpected bind"),
                })
                .collect::<Vec<_>>();
            assert_eq!(
                bound_args,
                vec![bound(first), bound(after_last)],
                "{utc_offset_minutes} {dialect:?}"
            );
        }
    }
}

/// A title added late in the UTC day is the next day east of UTC, and one
/// added early is the previous day west of it. Stored text in either RFC 3339
/// form, with or without fractions, lands on the right side of the bounds.
#[tokio::test]
async fn sqlite_added_dates_follow_the_viewers_days() {
    let datastore = sqlite_datastore().await;
    run(
        &datastore,
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ({}, 'movie', 'Conditions', 'conditions', FALSE, '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z')",
        vec![text(LIBRARY_ID)],
    )
    .await;
    const EARLY: &str = "early-movie";
    const LATE: &str = "late-movie";
    for (id, created_at) in [
        (EARLY, "2026-02-15T03:00:00.250+00:00"),
        (LATE, "2026-02-15T20:30:00Z"),
    ] {
        insert_title(
            &datastore,
            TitleRow {
                id,
                facet: "movie",
                created_at,
                folder_path: "/media/Movies/Synthetic",
                columns: &[],
                runtime: None,
            },
        )
        .await;
    }
    let store = TitleStore::new(datastore);
    let added_on = |day_text: &str, utc_offset_minutes: i32| {
        with(TitleCatalogConditions {
            utc_offset_minutes,
            ..date(
                TitleCatalogDateKind::Added,
                TitleCatalogDateRange::Between(day(day_text), day(day_text)),
                false,
            )
        })
    };
    for (day_text, utc_offset_minutes, expected) in [
        ("2026-02-15", 0, vec![EARLY, LATE]),
        ("2026-02-14", -420, vec![EARLY]),
        ("2026-02-15", -420, vec![LATE]),
        ("2026-02-15", 540, vec![EARLY]),
        ("2026-02-16", 540, vec![LATE]),
    ] {
        assert_eq!(
            ids(&store, added_on(day_text, utc_offset_minutes)).await,
            only(&expected),
            "added on {day_text} at {utc_offset_minutes}"
        );
    }
}
