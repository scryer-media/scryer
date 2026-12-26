//! The media file page over seeded rows: order, paging, filters, scope and
//! totals, and the indexes the page of a large library is read through.

use super::*;

use scryer_application::{
    LibraryMediaFileFilter, LibraryMediaFileProjection, MediaFileAnalysis, MediaFileRepository,
};
use scryer_infrastructure_datastore::SqliteServices;

use super::super::media_file_store::MediaFileStore;

const MAIN: &str = "series_default_library";
const SECOND: &str = "series-second-library";
const MOVIES: &str = "movie_default_library";

/// `(id, library, facet, name, sort key, year)`.
type SeededTitle = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<i32>,
);

/// `(id, width, height, quality label, resolution)`.
type QualityFile<'a> = (
    String,
    Option<i32>,
    Option<i32>,
    Option<&'a str>,
    Option<&'a str>,
);

const TITLES: &[SeededTitle] = &[
    (
        "t-ember",
        MAIN,
        "series",
        "The Emberfall",
        "emberfall",
        Some(2020),
    ),
    ("t-cinder", MAIN, "series", "Cinderwake", "cinderwake", None),
    (
        "t-ash",
        SECOND,
        "series",
        "Ashgrove",
        "ashgrove",
        Some(2011),
    ),
    (
        "t-kestrel",
        MOVIES,
        "movie",
        "Kestrel Point",
        "kestrel point",
        Some(1999),
    ),
];

/// `(id, title, season, number)`, all of `t-ember` but the last.
const EPISODES: &[(&str, &str, &str, &str)] = &[
    ("e-1-1", "t-ember", "1", "1"),
    ("e-1-2", "t-ember", "1", "2"),
    ("e-1-10", "t-ember", "1", "10"),
    ("e-2-1", "t-ember", "2", "1"),
    ("e-c-1", "t-cinder", "1", "1"),
];

struct File {
    id: &'static str,
    title: &'static str,
    path: &'static str,
    size: i64,
    quality: Option<&'static str>,
    group: Option<&'static str>,
    role: &'static str,
    created: &'static str,
    episodes: &'static [&'static str],
}

const FILES: &[File] = &[
    File {
        id: "f-ten",
        title: "t-ember",
        path: "/media/series/Emberfall/S01E10.mkv",
        size: 100,
        quality: Some("1080p"),
        group: Some("beta"),
        role: "primary",
        created: "2026-01-05T00:00:00Z",
        episodes: &["e-1-10"],
    },
    File {
        // Linked highest episode first: the row still names the lowest.
        id: "f-double",
        title: "t-ember",
        path: "/media/series/Emberfall/S01E01-E02.mkv",
        size: 200,
        quality: Some("720p"),
        group: Some("Alpha"),
        role: "primary",
        created: "2026-01-04T00:00:00Z",
        episodes: &["e-1-2", "e-1-1"],
    },
    File {
        id: "f-extra",
        title: "t-ember",
        path: "/media/series/Emberfall/S01E02 100%_cut.mkv",
        size: 50,
        quality: Some("1080p"),
        group: None,
        role: "additional",
        created: "2026-01-03T00:00:00Z",
        episodes: &["e-1-2"],
    },
    File {
        id: "f-two",
        title: "t-ember",
        path: "/media/series/Emberfall/S02E01.mkv",
        size: 100,
        quality: Some("2160p"),
        group: Some("beta"),
        role: "primary",
        created: "2026-01-02T00:00:00Z",
        episodes: &["e-2-1"],
    },
    File {
        id: "f-loose",
        title: "t-ember",
        path: "/media/series/Emberfall/loose.mkv",
        size: 10,
        quality: None,
        group: None,
        role: "primary",
        created: "2026-01-01T00:00:00Z",
        episodes: &[],
    },
    File {
        // In the recycle bin: not a library file.
        id: "f-recycled",
        title: "t-ember",
        path: "/media/series/.scryer-recycle/x/S01E01.mkv",
        size: 999,
        quality: Some("480p"),
        group: Some("binned"),
        role: "primary",
        created: "2026-01-01T00:00:00Z",
        episodes: &[],
    },
    File {
        id: "f-cinder",
        title: "t-cinder",
        path: "/media/series/Cinderwake/S01E01.mkv",
        size: 300,
        quality: Some("1080p"),
        group: Some("gamma"),
        role: "primary",
        created: "2026-01-06T00:00:00Z",
        episodes: &["e-c-1"],
    },
    File {
        id: "f-ash",
        title: "t-ash",
        path: "/media/second/Ashgrove/a.mkv",
        size: 400,
        quality: Some("SDTV"),
        group: Some("delta"),
        role: "primary",
        created: "2026-01-07T00:00:00Z",
        episodes: &[],
    },
    File {
        id: "f-movie",
        title: "t-kestrel",
        path: "/media/movies/Kestrel Point/k.mkv",
        size: 500,
        quality: Some("2160p"),
        group: Some("alpha"),
        role: "primary",
        created: "2026-01-08T00:00:00Z",
        episodes: &[],
    },
];

/// Runs one statement of literals, which both engines read alike.
async fn execute(datastore: &StoreDatastore, sql: String) {
    SqlRuntime::execute_write(datastore, "seed_media_file_page", &sql, Vec::new())
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"));
}

fn literal(value: Option<&str>) -> String {
    value.map_or("NULL".to_string(), |value| {
        format!("'{}'", value.replace('\'', "''"))
    })
}

async fn seed(datastore: &StoreDatastore) {
    execute(
        datastore,
        format!(
            "INSERT INTO libraries (id, facet, name, slug, created_at, updated_at)
             VALUES ('{SECOND}', 'series', 'Second Series', 'second-series',
                     '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
        ),
    )
    .await;
    for (id, library, facet, name, sort_key, year) in TITLES {
        let year = year.map_or("NULL".to_string(), |year| year.to_string());
        let root = scryer_domain::root_folder_id_for_path(&format!("/data/{library}"));
        execute(
            datastore,
            format!(
                "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                     quality_profile_id,
                                     external_ids, created_at, library_id, root_folder_id,
                                     catalog_sort_key, catalog_name_tie_key, year)
                 VALUES ('{id}', '{name}', '{sort_key}', '{facet}', TRUE, 'active',
                         '[]', 'kept-profile', '[]', '2026-01-01T00:00:00Z', '{library}', '{root}',
                         '{sort_key}', '{sort_key}', {year})"
            ),
        )
        .await;
    }
    for (id, title, season, number) in EPISODES {
        execute(
            datastore,
            format!(
                "INSERT INTO episodes (id, title_id, episode_type, season_number, episode_number,
                                       title, created_at)
                 VALUES ('{id}', '{title}', 'standard', '{season}', '{number}', 'Named {id}',
                         '2026-01-01T00:00:00Z')"
            ),
        )
        .await;
    }
    for file in FILES {
        execute(
            datastore,
            format!(
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, quality_id,
                                          release_group, role, created_at)
                 VALUES ('{}', '{}', '{}', {}, {}, {}, '{}', '{}')",
                file.id,
                file.title,
                file.path,
                file.size,
                literal(file.quality),
                literal(file.group),
                file.role,
                file.created,
            ),
        )
        .await;
        for episode in file.episodes {
            execute(
                datastore,
                format!(
                    "INSERT INTO file_episode_map (file_id, episode_id, role)
                     VALUES ('{}', '{episode}', '{}')",
                    file.id, file.role
                ),
            )
            .await;
        }
    }
}

async fn seeded() -> (SqliteServices, MediaFileStore) {
    let services = SqliteServices::new(":memory:")
        .await
        .expect("db should initialize");
    seed(&services.datastore()).await;
    let store = MediaFileStore::new(services.datastore());
    (services, store)
}

fn scope(facet: MediaFacet, library_ids: &[&str]) -> LibraryMediaFileScope {
    let library_ids = library_ids
        .iter()
        .map(|id| (*id).to_string())
        .collect::<Vec<_>>();
    LibraryMediaFileScope {
        facet,
        release_group_library_ids: library_ids.clone(),
        library_ids,
        title_id: None,
    }
}

fn series() -> LibraryMediaFilePageRequest {
    LibraryMediaFilePageRequest {
        scope: scope(MediaFacet::Series, &[MAIN, SECOND]),
        filter: LibraryMediaFileFilter::default(),
        sort: LibraryMediaFileSortKey::Title,
        direction: SortDirection::Asc,
        limit: 100,
        offset: 0,
        projection: LibraryMediaFileProjection {
            items: true,
            totals: true,
            quality_profile_names: false,
        },
    }
}

async fn ids(store: &MediaFileStore, request: &LibraryMediaFilePageRequest) -> Vec<String> {
    let page = store
        .library_media_files_page(request)
        .await
        .expect("page should load");
    if request.offset == 0 && page.items.len() < request.limit {
        assert_eq!(page.totals.count, page.items.len() as i64);
        assert_eq!(
            page.totals.size_bytes,
            page.items.iter().map(|row| row.size_bytes).sum::<i64>()
        );
    }
    page.items.into_iter().map(|row| row.id).collect()
}

const SORTS: [LibraryMediaFileSortKey; 5] = [
    LibraryMediaFileSortKey::Title,
    LibraryMediaFileSortKey::Size,
    LibraryMediaFileSortKey::Quality,
    LibraryMediaFileSortKey::ReleaseGroup,
    LibraryMediaFileSortKey::Added,
];

#[tokio::test]
async fn every_sort_orders_the_files_and_reads_back_reversed() {
    let (_services, store) = seeded().await;
    check_every_sort_orders_the_files_and_reads_back_reversed(&store).await;
}

async fn check_every_sort_orders_the_files_and_reads_back_reversed(store: &MediaFileStore) {
    for (sort, expected) in [
        (
            // Sort name, then season, episode as a number, and path; a file
            // with no episode comes after its title's numbered ones.
            LibraryMediaFileSortKey::Title,
            [
                "f-ash", "f-cinder", "f-double", "f-extra", "f-ten", "f-two", "f-loose",
            ],
        ),
        (
            LibraryMediaFileSortKey::Size,
            [
                "f-loose", "f-extra", "f-ten", "f-two", "f-double", "f-cinder", "f-ash",
            ],
        ),
        (
            LibraryMediaFileSortKey::Quality,
            [
                "f-loose", "f-ash", "f-double", "f-cinder", "f-extra", "f-ten", "f-two",
            ],
        ),
        (
            LibraryMediaFileSortKey::ReleaseGroup,
            [
                "f-extra", "f-loose", "f-double", "f-ten", "f-two", "f-ash", "f-cinder",
            ],
        ),
        (
            LibraryMediaFileSortKey::Added,
            [
                "f-loose", "f-two", "f-extra", "f-double", "f-ten", "f-cinder", "f-ash",
            ],
        ),
    ] {
        let mut request = LibraryMediaFilePageRequest { sort, ..series() };
        assert_eq!(ids(store, &request).await, expected, "{sort:?} ascending");
        request.direction = SortDirection::Desc;
        let mut reversed = expected.to_vec();
        reversed.reverse();
        assert_eq!(ids(store, &request).await, reversed, "{sort:?} descending");
    }
}

#[tokio::test]
async fn pages_of_every_sort_add_up_to_the_whole_list() {
    let (_services, store) = seeded().await;
    check_pages_of_every_sort_add_up_to_the_whole_list(&store).await;
}

async fn check_pages_of_every_sort_add_up_to_the_whole_list(store: &MediaFileStore) {
    for sort in SORTS {
        for direction in [SortDirection::Asc, SortDirection::Desc] {
            let whole = LibraryMediaFilePageRequest {
                sort,
                direction,
                ..series()
            };
            let mut paged = Vec::new();
            for offset in (0..10).step_by(2) {
                paged.extend(
                    ids(
                        store,
                        &LibraryMediaFilePageRequest {
                            limit: 2,
                            offset,
                            ..whole.clone()
                        },
                    )
                    .await,
                );
            }
            assert_eq!(paged, ids(store, &whole).await, "{sort:?} {direction:?}");
        }
    }
}

#[tokio::test]
async fn each_filter_keeps_its_files_and_totals_follow() {
    let (_services, store) = seeded().await;
    check_each_filter_keeps_its_files_and_totals_follow(&store).await;
}

async fn check_each_filter_keeps_its_files_and_totals_follow(store: &MediaFileStore) {
    let text = |values: &[&str]| values.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();
    let search = |search: &str| LibraryMediaFileFilter {
        search: Some(search.to_string()),
        ..Default::default()
    };
    for (filter, expected) in [
        (search("CINDER"), vec!["f-cinder"]),
        (
            search("s01e"),
            vec!["f-cinder", "f-double", "f-extra", "f-ten"],
        ),
        // The folder is not the file's name, and `%` and `_` are plain text.
        (search("media/series"), vec![]),
        (search("100%_c"), vec!["f-extra"]),
        (search("0%S"), vec![]),
        (
            LibraryMediaFileFilter {
                quality_labels: text(&["2160p", "720p"]),
                ..Default::default()
            },
            vec!["f-double", "f-two"],
        ),
        (
            LibraryMediaFileFilter {
                release_groups: text(&["beta", "delta"]),
                ..Default::default()
            },
            vec!["f-ash", "f-ten", "f-two"],
        ),
        (
            LibraryMediaFileFilter {
                roles: vec![MediaFileRole::Additional],
                ..Default::default()
            },
            vec!["f-extra"],
        ),
        (
            LibraryMediaFileFilter {
                unassigned_only: true,
                ..Default::default()
            },
            vec!["f-ash", "f-loose"],
        ),
        (
            LibraryMediaFileFilter {
                quality_labels: text(&["1080p"]),
                release_groups: text(&["beta"]),
                roles: vec![MediaFileRole::Primary],
                ..Default::default()
            },
            vec!["f-ten"],
        ),
    ] {
        let request = LibraryMediaFilePageRequest {
            filter: filter.clone(),
            ..series()
        };
        assert_eq!(ids(store, &request).await, expected, "{filter:?}");
    }
    // A movie's file has no episode to be missing.
    let movies = LibraryMediaFilePageRequest {
        scope: scope(MediaFacet::Movie, &[MOVIES]),
        filter: LibraryMediaFileFilter {
            unassigned_only: true,
            ..Default::default()
        },
        ..series()
    };
    assert!(ids(store, &movies).await.is_empty());
}

#[tokio::test]
async fn a_scope_reads_only_its_libraries_facet_title_and_season() {
    let (_services, store) = seeded().await;
    check_a_scope_reads_only_its_libraries_facet_title_and_season(&store).await;
}

async fn check_a_scope_reads_only_its_libraries_facet_title_and_season(store: &MediaFileStore) {
    let read = |scope: LibraryMediaFileScope, season_number: Option<i32>| async move {
        ids(
            store,
            &LibraryMediaFilePageRequest {
                scope,
                filter: LibraryMediaFileFilter {
                    season_number,
                    ..Default::default()
                },
                ..series()
            },
        )
        .await
    };
    assert_eq!(
        read(scope(MediaFacet::Series, &[SECOND]), None).await,
        ["f-ash"]
    );
    assert_eq!(
        read(scope(MediaFacet::Movie, &[MOVIES]), None).await,
        ["f-movie"]
    );
    // A library named with a facet it does not hold lists nothing.
    assert!(
        read(scope(MediaFacet::Movie, &[MAIN]), None)
            .await
            .is_empty()
    );
    assert!(read(scope(MediaFacet::Series, &[]), None).await.is_empty());

    let ember = |library| LibraryMediaFileScope {
        title_id: Some("t-ember".to_string()),
        ..scope(MediaFacet::Series, &[library])
    };
    assert_eq!(
        read(ember(MAIN), None).await,
        ["f-double", "f-extra", "f-ten", "f-two", "f-loose"]
    );
    assert_eq!(
        read(ember(MAIN), Some(1)).await,
        ["f-double", "f-extra", "f-ten"]
    );
    assert_eq!(read(ember(MAIN), Some(2)).await, ["f-two"]);
    // The title is in a library outside the scope.
    assert!(read(ember(SECOND), None).await.is_empty());
}

#[tokio::test]
async fn a_file_of_several_episodes_is_one_row_naming_the_lowest() {
    let (_services, store) = seeded().await;
    check_a_file_of_several_episodes_is_one_row_naming_the_lowest(&store).await;
}

async fn check_a_file_of_several_episodes_is_one_row_naming_the_lowest(store: &MediaFileStore) {
    let mut request = series();
    request.projection.quality_profile_names = true;
    let page = store
        .library_media_files_page(&request)
        .await
        .expect("page should load");
    let row = |id: &str| page.items.iter().find(|row| row.id == id).expect("listed");
    let double = row("f-double");
    assert_eq!(double.episode_count, 2);
    assert_eq!(double.episode_id.as_deref(), Some("e-1-1"));
    assert_eq!(double.season_number.as_deref(), Some("1"));
    assert_eq!(double.episode_number.as_deref(), Some("1"));
    assert_eq!(double.episode_title.as_deref(), Some("Named e-1-1"));
    assert_eq!(double.title_name, "The Emberfall");
    assert_eq!(double.title_year, Some(2020));
    assert_eq!(double.library_id, MAIN);
    assert_eq!(
        double.title_quality_profile_id.as_deref(),
        Some("kept-profile")
    );
    let loose = row("f-loose");
    assert_eq!(loose.episode_count, 0);
    assert_eq!(loose.episode_id, None);
    assert_eq!(row("f-extra").role, MediaFileRole::Additional);
}

#[tokio::test]
async fn parts_not_asked_for_are_not_read() {
    let (_services, store) = seeded().await;
    let mut request = series();
    request.projection.totals = false;
    request.limit = 1;
    let page = store.library_media_files_page(&request).await.unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.totals, LibraryMediaFileTotals::default());
    assert_eq!(page.items[0].title_quality_profile_id, None);

    request.projection = LibraryMediaFileProjection {
        totals: true,
        ..Default::default()
    };
    let page = store.library_media_files_page(&request).await.unwrap();
    assert!(page.items.is_empty());
    assert_eq!(page.totals.count, 7);
    assert_eq!(page.totals.size_bytes, 1160);
}

#[tokio::test]
async fn a_library_that_hides_its_release_groups_shows_filters_and_offers_none() {
    let (_services, store) = seeded().await;
    check_a_library_that_hides_its_release_groups_shows_filters_and_offers_none(&store).await;
}

async fn check_a_library_that_hides_its_release_groups_shows_filters_and_offers_none(
    store: &MediaFileStore,
) {
    let mut request = series();
    request.scope.release_group_library_ids = vec![SECOND.to_string()];
    let page = store.library_media_files_page(&request).await.unwrap();
    for row in &page.items {
        assert_eq!(
            row.release_group.as_deref(),
            (row.id == "f-ash").then_some("delta")
        );
    }
    request.sort = LibraryMediaFileSortKey::ReleaseGroup;
    let ordered = ids(store, &request).await;
    assert_eq!(ordered.last().map(String::as_str), Some("f-ash"));
    let mut hidden = ordered[..ordered.len() - 1].to_vec();
    hidden.sort();
    assert_eq!(hidden, ordered[..ordered.len() - 1], "ordered by id alone");
    request.filter.release_groups = vec!["beta".to_string(), "delta".to_string()];
    assert_eq!(ids(store, &request).await, ["f-ash"]);

    let options = store
        .library_media_file_filter_options(&request.scope, 500)
        .await
        .unwrap();
    assert_eq!(options.release_groups, ["delta"]);
    request.scope.release_group_library_ids.clear();
    let options = store
        .library_media_file_filter_options(&request.scope, 500)
        .await
        .unwrap();
    assert!(options.release_groups.is_empty());
    assert_eq!(options.quality_labels, ["2160p", "1080p", "720p", "SDTV"]);
}

#[tokio::test]
async fn filter_options_are_distinct_ordered_scoped_and_capped() {
    let (_services, store) = seeded().await;
    check_filter_options_are_distinct_ordered_scoped_and_capped(&store).await;
}

async fn check_filter_options_are_distinct_ordered_scoped_and_capped(store: &MediaFileStore) {
    let options = |scope: LibraryMediaFileScope, limit| async move {
        store
            .library_media_file_filter_options(&scope, limit)
            .await
            .expect("options should load")
    };
    let all = options(series().scope, 500).await;
    assert_eq!(all.quality_labels, ["2160p", "1080p", "720p", "SDTV"]);
    assert_eq!(all.release_groups, ["Alpha", "beta", "delta", "gamma"]);
    let capped = options(series().scope, 2).await;
    assert_eq!(capped.quality_labels, ["2160p", "1080p"]);
    assert_eq!(capped.release_groups, ["Alpha", "beta"]);
    let title = options(
        LibraryMediaFileScope {
            title_id: Some("t-cinder".to_string()),
            ..series().scope
        },
        500,
    )
    .await;
    assert_eq!(title.quality_labels, ["1080p"]);
    assert_eq!(title.release_groups, ["gamma"]);
}

/// One movie with `files`, each `(id, width, height, quality label, resolution)`.
async fn seed_quality_files(
    datastore: &StoreDatastore,
    title: &str,
    files: &[QualityFile<'_>],
) -> LibraryMediaFilePageRequest {
    let root = scryer_domain::root_folder_id_for_path(&format!("/data/{MOVIES}"));
    execute(
        datastore,
        format!(
            "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                 external_ids, created_at, library_id, root_folder_id,
                                 catalog_sort_key, catalog_name_tie_key)
             VALUES ('{title}', '{title}', '{title}', 'movie', TRUE, 'active', '[]', '[]',
                     '2026-01-01T00:00:00Z', '{MOVIES}', '{root}', '{title}', '{title}')"
        ),
    )
    .await;
    let number = |value: Option<i32>| value.map_or("NULL".to_string(), |value| value.to_string());
    let rows = files
        .iter()
        .map(|(id, width, height, label, resolution)| {
            format!(
                "('{id}', '{title}', '/media/movies/{title}/{id}.mkv', 1, {}, {}, {}, {},
                  'primary', '2026-01-01T00:00:00Z')",
                number(*width),
                number(*height),
                literal(*label),
                literal(*resolution),
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    execute(
        datastore,
        format!(
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, video_width,
                                      video_height, quality_id, resolution, role, created_at)
             VALUES {rows}"
        ),
    )
    .await;
    LibraryMediaFilePageRequest {
        scope: LibraryMediaFileScope {
            title_id: Some(title.to_string()),
            ..scope(MediaFacet::Movie, &[MOVIES])
        },
        sort: LibraryMediaFileSortKey::Quality,
        limit: 10_000,
        ..series()
    }
}

#[tokio::test]
async fn the_sql_quality_label_is_the_rule_the_rows_show() {
    let (services, store) = seeded().await;
    check_the_sql_quality_label_is_the_rule_the_rows_show(&services.datastore(), &store).await;
}

async fn check_the_sql_quality_label_is_the_rule_the_rows_show(
    datastore: &StoreDatastore,
    store: &MediaFileStore,
) {
    // Either side of every tier's width and height, in every combination, over
    // each kind of stored text.
    const WIDTHS: [Option<i32>; 16] = [
        None,
        Some(-1),
        Some(0),
        Some(1),
        Some(999),
        Some(1000),
        Some(1199),
        Some(1200),
        Some(1799),
        Some(1800),
        Some(2399),
        Some(2400),
        Some(3199),
        Some(3200),
        Some(7679),
        Some(7680),
    ];
    const HEIGHTS: [Option<i32>; 16] = [
        None,
        Some(-1),
        Some(0),
        Some(1),
        Some(559),
        Some(560),
        Some(699),
        Some(700),
        Some(999),
        Some(1000),
        Some(1299),
        Some(1300),
        Some(2099),
        Some(2100),
        Some(4199),
        Some(4200),
    ];
    const STORED: [(Option<&str>, Option<&str>); 8] = [
        (None, None),
        (Some(" "), Some("")),
        (Some(" 720p "), Some("1080p")),
        (Some("2160p"), None),
        (Some("1080i"), None),
        (Some("SDTV"), None),
        (Some(" "), Some(" 360p ")),
        (None, Some("480p")),
    ];
    let mut files = Vec::new();
    for width in WIDTHS {
        for height in HEIGHTS {
            for (label, resolution) in STORED {
                files.push((
                    format!("q-{:04}", files.len()),
                    width,
                    height,
                    label,
                    resolution,
                ));
            }
        }
    }
    let mut request = seed_quality_files(datastore, "t-quality", &files).await;

    let labels = SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!(
            "SELECT mf.id AS id, {} AS label FROM media_files mf \
              WHERE mf.title_id = 't-quality' ORDER BY mf.id",
            quality_label_expression("mf")
        ),
        &[],
    )
    .await
    .expect("labels should load");
    assert_eq!(labels.len(), files.len());
    for (row, (id, width, height, label, resolution)) in labels.iter().zip(&files) {
        assert_eq!(&row.text("id").unwrap(), id);
        assert_eq!(
            row.text("label").unwrap(),
            derive_primary_quality_label(*width, *height, *label, *resolution).unwrap_or_default(),
            "{width:?}x{height:?} {label:?} {resolution:?}"
        );
    }

    // What the rows show is what orders them, is offered, and filters them.
    let tier = |label: Option<&str>| match label {
        Some("4320p") => 9,
        Some("4K" | "2160p") => 8,
        Some("1440p") => 7,
        Some("1080p") => 6,
        Some("1080i") => 5,
        Some("720p") => 4,
        Some("576p") => 3,
        Some("480p") => 2,
        Some("360p") => 1,
        _ => 0,
    };
    let whole = store.library_media_files_page(&request).await.unwrap();
    assert_eq!(whole.items.len(), files.len());
    let shown = whole
        .items
        .iter()
        .map(|row| {
            (
                tier(row.quality_label.as_deref()),
                row.quality_label.clone().unwrap_or_default(),
                row.id.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert!(shown.is_sorted(), "by the tier shown, its label, then id");

    let options = store
        .library_media_file_filter_options(&request.scope, 500)
        .await
        .unwrap();
    assert_eq!(
        options.quality_labels,
        [
            "4320p", "2160p", "4K", "1440p", "1080p", "1080i", "720p", "576p", "480p", "360p",
            "SDTV"
        ]
    );
    let mut labelled = 0;
    for label in options.quality_labels {
        request.filter.quality_labels = vec![label.clone()];
        let expected = shown
            .iter()
            .filter(|(_, shown, _)| *shown == label)
            .map(|(_, _, id)| id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids(store, &request).await, expected, "{label}");
        labelled += expected.len();
    }
    let unlabelled = shown
        .iter()
        .filter(|(_, shown, _)| shown.is_empty())
        .count();
    assert!(unlabelled > 0);
    assert_eq!(labelled + unlabelled, files.len());
}

#[tokio::test]
async fn scanned_files_without_a_stored_label_order_filter_and_are_offered_by_picture_size() {
    let (services, store) = seeded().await;
    check_scanned_files_order_filter_and_are_offered_by_picture_size(&services.datastore(), &store)
        .await;
}

async fn check_scanned_files_order_filter_and_are_offered_by_picture_size(
    datastore: &StoreDatastore,
    store: &MediaFileStore,
) {
    let mut request = seed_quality_files(
        datastore,
        "t-scanned",
        &[
            ("s-wide".into(), Some(3840), Some(1600), None, None),
            ("s-full".into(), Some(1920), Some(1080), None, None),
            ("s-crop".into(), Some(1920), Some(800), None, None),
            ("s-small".into(), Some(720), Some(480), None, None),
            ("s-new".into(), None, None, None, None),
        ],
    )
    .await;
    request.direction = SortDirection::Desc;
    let page = store.library_media_files_page(&request).await.unwrap();
    assert_eq!(
        page.items
            .iter()
            .map(|row| (row.id.as_str(), row.quality_label.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("s-wide", Some("4K")),
            ("s-full", Some("1080p")),
            ("s-crop", Some("1080p")),
            ("s-small", Some("480p")),
            ("s-new", None),
        ]
    );
    let options = store
        .library_media_file_filter_options(&request.scope, 500)
        .await
        .unwrap();
    assert_eq!(options.quality_labels, ["4K", "1080p", "480p"]);
    request.filter.quality_labels = vec!["4K".into(), "1080p".into()];
    assert_eq!(ids(store, &request).await, ["s-wide", "s-full", "s-crop"]);
}

#[tokio::test]
async fn a_stored_analysis_gives_the_row_its_audio_languages() {
    let (_services, store) = seeded().await;
    check_a_stored_analysis_gives_the_row_its_audio_languages(&store).await;
}

async fn check_a_stored_analysis_gives_the_row_its_audio_languages(store: &MediaFileStore) {
    let languages = |page: LibraryMediaFilePage, id: &str| {
        page.items
            .into_iter()
            .find(|row| row.id == id)
            .expect("listed")
            .audio_languages
    };
    let before = store.library_media_files_page(&series()).await.unwrap();
    assert!(languages(before, "f-ten").is_empty());
    store
        .update_media_file_analysis(
            "f-ten",
            MediaFileAnalysis {
                video_width: Some(1920),
                video_height: Some(1080),
                audio_languages: vec!["eng".into(), "jpn".into(), "eng".into()],
                ..Default::default()
            },
        )
        .await
        .expect("analysis should store");
    let after = store.library_media_files_page(&series()).await.unwrap();
    assert_eq!(
        after
            .items
            .iter()
            .find(|row| row.id == "f-ten")
            .and_then(|row| row.video_width),
        Some(1920)
    );
    assert_eq!(languages(after, "f-ten"), ["eng", "jpn"]);
}

/// `sql` with its arguments written in, for reading its plan.
fn inlined(sql: &str, args: &[SqlArg]) -> String {
    let mut parts = sql.split("{}");
    let mut text = parts.next().unwrap_or_default().to_string();
    for (part, arg) in parts.zip(args) {
        match arg {
            SqlArg::Text(value) => {
                text.push('\'');
                text.push_str(&value.replace('\'', "''"));
                text.push('\'');
            }
            SqlArg::I64(value) => text.push_str(&value.to_string()),
            other => panic!("unexpected argument {other:?}"),
        }
        text.push_str(part);
    }
    text
}

fn plan_requests() -> Vec<(LibraryMediaFilePageRequest, PageRead, &'static str)> {
    let mut requests = Vec::new();
    for direction in [SortDirection::Asc, SortDirection::Desc] {
        for (sort, read, index) in [
            (
                LibraryMediaFileSortKey::Size,
                PageRead::Files,
                "idx_media_files_size_order",
            ),
            (
                LibraryMediaFileSortKey::Quality,
                PageRead::Files,
                "idx_media_files_quality_order",
            ),
            (
                LibraryMediaFileSortKey::ReleaseGroup,
                PageRead::Files,
                "idx_media_files_release_group_order",
            ),
            (
                LibraryMediaFileSortKey::Added,
                PageRead::Files,
                "idx_media_files_created_order",
            ),
            (
                LibraryMediaFileSortKey::Title,
                PageRead::Titles,
                match direction {
                    SortDirection::Asc => "idx_titles_catalog_order_asc",
                    SortDirection::Desc => "idx_titles_catalog_order_desc",
                },
            ),
        ] {
            requests.push((
                LibraryMediaFilePageRequest {
                    sort,
                    direction,
                    ..series()
                },
                read,
                index,
            ));
        }
    }
    requests
}

/// The steps of a statement's plan, each with whether it is an outer one.
async fn sqlite_plan(services: &SqliteServices, sql: &str, args: &[SqlArg]) -> Vec<(bool, String)> {
    sqlx::query_as::<_, (i64, i64, i64, String)>(sqlx::AssertSqlSafe(format!(
        "EXPLAIN QUERY PLAN {}",
        inlined(sql, args)
    )))
    .fetch_all(services.pool())
    .await
    .expect("plan should load")
    .into_iter()
    .map(|(_, parent, _, step)| (parent == 0, step))
    .collect()
}

#[tokio::test]
async fn every_sort_of_a_library_walks_an_index_in_its_order() {
    let (services, _store) = seeded().await;
    for state in ["without statistics", "after ANALYZE"] {
        for (mut request, read, index) in plan_requests() {
            let by_title = request.sort == LibraryMediaFileSortKey::Title;
            for listed in [false, true] {
                if listed && by_title {
                    continue;
                }
                request.offset = if listed { 2_000 } else { 0 };
                let read = if listed {
                    PageRead::FilesOfListedTitles
                } else {
                    read.clone()
                };
                let (sql, args) = page_ids_statement(&services.datastore(), &request, &read);
                let plan = sqlite_plan(&services, &sql, &args).await;
                // Inner reads pick a file's lowest episode with a small sort.
                let outer = plan
                    .iter()
                    .filter_map(|(outer, step)| outer.then_some(step.as_str()))
                    .collect::<Vec<_>>();
                assert!(
                    outer.iter().any(|step| step.contains(index)),
                    "{state}: {index} in {outer:?}"
                );
                // The title order still sorts one title's files at a time.
                assert!(
                    !outer
                        .iter()
                        .any(|step| step.contains("USE TEMP B-TREE FOR ORDER BY")),
                    "{state}: {index} is already in order: {outer:?}"
                );
                if !by_title {
                    let covering = format!("USING COVERING INDEX {index}");
                    assert!(
                        outer.iter().any(|step| step.contains(&covering)),
                        "{state}: no file's row is read: {outer:?}"
                    );
                }
                // Its size is known once a start has gathered statistics.
                assert!(
                    state == "without statistics"
                        || plan
                            .iter()
                            .any(|(_, step)| step.contains("idx_media_files_not_live")),
                    "{state}: the files left out have their index: {plan:?}"
                );
            }
        }
        sqlx::raw_sql("ANALYZE")
            .execute(services.pool())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_filter_on_the_sorted_column_is_sought_in_its_order() {
    let (services, _store) = seeded().await;
    let text = |values: &[&str]| values.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();
    for state in ["without statistics", "after ANALYZE"] {
        for direction in [SortDirection::Asc, SortDirection::Desc] {
            for (sort, filter, index) in [
                (
                    LibraryMediaFileSortKey::Quality,
                    LibraryMediaFileFilter {
                        quality_labels: text(&["4K"]),
                        ..Default::default()
                    },
                    "idx_media_files_quality_order",
                ),
                (
                    LibraryMediaFileSortKey::Quality,
                    LibraryMediaFileFilter {
                        quality_labels: text(&["4K", "720p"]),
                        ..Default::default()
                    },
                    "idx_media_files_quality_order",
                ),
                (
                    LibraryMediaFileSortKey::ReleaseGroup,
                    LibraryMediaFileFilter {
                        release_groups: text(&["beta"]),
                        ..Default::default()
                    },
                    "idx_media_files_release_group_order",
                ),
                (
                    LibraryMediaFileSortKey::ReleaseGroup,
                    LibraryMediaFileFilter {
                        release_groups: text(&["beta", "Alpha"]),
                        ..Default::default()
                    },
                    "idx_media_files_release_group_order",
                ),
            ] {
                let request = LibraryMediaFilePageRequest {
                    sort,
                    direction,
                    filter,
                    ..series()
                };
                let (sql, args) =
                    page_ids_statement(&services.datastore(), &request, &PageRead::Files);
                let plan = sqlite_plan(&services, &sql, &args).await;
                assert!(
                    plan.iter()
                        .any(|(_, step)| step.starts_with("SEARCH mf") && step.contains(index)),
                    "{state}: {index} is sought: {plan:?}"
                );
                assert!(
                    !plan
                        .iter()
                        .any(|(outer, step)| *outer && step.contains("ORDER BY")),
                    "{state}: {index} is already in order: {plan:?}"
                );
            }
        }
        sqlx::raw_sql("ANALYZE")
            .execute(services.pool())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn the_filter_options_step_through_their_index() {
    let (services, _store) = seeded().await;
    for ((sql, args), index) in [
        (
            quality_label_walk_statement(&services.datastore(), &series().scope, 500),
            "idx_media_files_quality_order",
        ),
        (
            release_group_walk_statement(&services.datastore(), &series().scope, 500),
            "idx_media_files_release_group",
        ),
    ] {
        let plan = sqlite_plan(&services, &sql, &args).await;
        let sought = |alias: &str| {
            plan.iter()
                .filter(|(_, step)| {
                    step.contains(&format!("SEARCH {alias}"))
                        && step
                            .split_whitespace()
                            .any(|word| word == index && step.contains("COVERING"))
                })
                .count()
        };
        assert_eq!(sought("nf"), 2, "both steps are sought: {plan:?}");
        assert_eq!(sought("mf"), 1, "a value's files are sought: {plan:?}");
    }
}

#[tokio::test]
async fn a_part_of_an_order_is_read_from_its_index() {
    let (services, _store) = seeded().await;
    for (mut request, _, index) in plan_requests() {
        if request.sort == LibraryMediaFileSortKey::Title {
            continue;
        }
        request.filter.search = Some("ember".to_string());
        for part in [
            OrderPart::First(5),
            OrderPart::After(5),
            OrderPart::After(0),
        ] {
            for first_row in [FirstRow::Title, FirstRow::File] {
                let datastore = services.datastore();
                let (sql, args) = order_part_statement(&datastore, &request, part, first_row, 0, 5);
                let plan = sqlite_plan(&services, &sql, &args).await;
                assert!(
                    plan.iter()
                        .any(|(_, step)| step.contains(&format!("COVERING INDEX {index}"))),
                    "{index} in {plan:?}"
                );
                assert!(
                    !plan.iter().any(|(_, step)| step.contains("ORDER BY")),
                    "{index} is already in order: {plan:?}"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_statements_and_the_migrations_say_the_same() {
    let words = |text: &str| {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        text.replace("mf.", "")
    };
    let sqlite = words(include_str!(
        "../../../../scryer/src/db/migrations/0401_media_file_page_covering.sql"
    ));
    let postgres = words(include_str!(
        "../../../../scryer/src/db/postgres/migrations/0401_media_file_page_covering.sql"
    ));
    let (services, _store) = seeded().await;
    let live = live_media_file_predicate_for(&services.datastore(), "mf");
    assert!(sqlite.contains(&words(&format!("WHERE NOT {live}"))));
    for (migration, collation) in [(&sqlite, "BINARY"), (&postgres, "\"C\"")] {
        let group = release_group_order_term("mf.release_group", collation);
        let (group, _) = group.split_once(" COLLATE ").unwrap();
        for expression in [
            format!("({})", quality_rank_expression("mf")),
            format!("({}) COLLATE {collation}", quality_label_expression("mf")),
            format!("({group}) COLLATE {collation}"),
        ] {
            assert!(migration.contains(&words(&expression)), "{expression}");
        }
    }
    // Every order index of PostgreSQL holds the files its reads ask for. The
    // pool is never connected.
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/none")
        .unwrap();
    let live = words(&live_file_clause(&StoreDatastore::Postgres { pool }));
    let indexes = postgres.matches("CREATE INDEX").count();
    assert_eq!(postgres.matches(&format!("WHERE {live};")).count(), indexes);
}

const FAR: &str = "t-far-";

/// Files enough to page far into, `(files, titles)` to a library: names a
/// search must read as text, groups and labels that differ by case alone,
/// files no library lists, titles left with none, and ties in every order.
async fn seed_far(datastore: &StoreDatastore) {
    const GROUPS: [Option<&str>; 12] = [
        Some("GRP"),
        Some("grp"),
        Some("Grp"),
        Some("Ärger"),
        Some("ärger"),
        Some("ÄRGER"),
        Some(""),
        Some("  "),
        None,
        Some("Quill"),
        Some("Quill"),
        Some("beta"),
    ];
    const LABELS: [(Option<i32>, Option<&str>); 9] = [
        (Some(3840), None),
        (None, Some("2160p")),
        (None, Some("4k")),
        (Some(1920), None),
        (None, Some("1080P")),
        (None, Some("SDTV")),
        (None, Some("Ünknown")),
        (None, None),
        (Some(1280), Some("SDTV")),
    ];
    const NAMES: [&str; 8] = [
        "Harbor 100%_cut",
        "HARBOR 100x_cut",
        "harbor",
        "back\\Harbor lamp",
        "Harbor\\back lamp",
        "lamp",
        "Lämp",
        "50% off",
    ];
    // Files to a title in turn; the title of 70 spans several pages.
    const COUNTS: [usize; 10] = [1, 0, 37, 70, 2, 30, 0, 5, 26, 11];
    let mut titles = Vec::new();
    let mut episodes = Vec::new();
    let mut files = Vec::new();
    let mut links = Vec::new();
    for (library, facet, rounds) in [
        (MAIN, "series", 2),
        (SECOND, "series", 1),
        (MOVIES, "movie", 1),
    ] {
        let root = scryer_domain::root_folder_id_for_path(&format!("/data/{library}"));
        for number in 0..COUNTS.len() * rounds {
            let count = COUNTS[number % COUNTS.len()];
            let title = format!("{FAR}{library}-{number}");
            // Sort keys tie in pairs, and then years do or are missing.
            let (key, year) = (number * 7 % 10 / 2, ["NULL", "1999", "2004"][number % 3]);
            titles.push(format!(
                "('{title}', 'Far {number} lantern', 'far', '{facet}', TRUE, 'active', '[]', '[]',
                  '2026-01-01T00:00:00Z', '{library}', '{root}', 'far {key}', 'far', {year})"
            ));
            for episode in 0..count.min(40) {
                episodes.push(format!(
                    "('{title}-e{episode}', '{title}', 'standard', '{}', '{}', 'E',
                      '2026-01-01T00:00:00Z')",
                    1 + episode / 15,
                    1 + episode % 15,
                ));
            }
            for file in 0..count {
                let seed = files.len() * 31 + 7;
                let id = format!("far-{:05}", seed % 99_991);
                // Every file of one title is recycled, so it is left with none.
                let folder = match seed % 29 {
                    _ if number == 7 => "/media/.scryer-recycle/Harbor/".to_string(),
                    0 => "/media/.scryer-recycle/x/".to_string(),
                    1 => "/media/far/.scry-ur-".to_string(),
                    2 => "/media/far/.scryer-upgrade-replacement-".to_string(),
                    3 => "/media/Harbor/".to_string(),
                    _ => "/media/far/".to_string(),
                };
                let live = number != 7 && seed % 29 > 2;
                let (width, label) = LABELS[seed % LABELS.len()];
                let group = match (live, library, seed % 40) {
                    (false, _, 0..20) => Some("only-recycled"),
                    (true, MOVIES, 0..9) => Some("only-movies"),
                    (true, SECOND, 0..9) => Some("only-second"),
                    _ => GROUPS[seed / 3 % GROUPS.len()],
                };
                let role = ["primary", "primary", "additional"][seed % 3];
                files.push(format!(
                    "('{id}', '{title}', '{folder}{} {}.mkv', {}, {}, {}, {}, '{role}',
                      '2026-01-{:02}T00:00:00Z')",
                    files.len(),
                    NAMES[seed % NAMES.len()],
                    seed % 97,
                    width.map_or("NULL".to_string(), |width| width.to_string()),
                    literal(label),
                    literal(group),
                    1 + seed % 28,
                ));
                // Some files cover no episode, some cover two.
                if seed % 5 != 0 {
                    for episode in [file % 40, (file + 1) % 40]
                        .into_iter()
                        .filter(|episode| *episode < count)
                        .take(1 + usize::from(seed.is_multiple_of(7) && count > 1))
                    {
                        links.push(format!("('{id}', '{title}-e{episode}', 'additional')"));
                    }
                }
            }
        }
    }
    for (into, rows) in [
        (
            "titles (id, name, name_normalized, facet, monitored, status, tags, external_ids,
                     created_at, library_id, root_folder_id, catalog_sort_key,
                     catalog_name_tie_key, year)",
            titles,
        ),
        (
            "episodes (id, title_id, episode_type, season_number, episode_number, title,
                       created_at)",
            episodes,
        ),
        (
            "media_files (id, title_id, file_path, size_bytes, video_width, quality_id,
                          release_group, role, created_at)",
            files,
        ),
        ("file_episode_map (file_id, episode_id, role)", links),
    ] {
        execute(
            datastore,
            format!("INSERT INTO {into} VALUES {}", rows.join(", ")),
        )
        .await;
    }
}

async fn seeded_far() -> (SqliteServices, MediaFileStore) {
    let (services, store) = seeded().await;
    seed_far(&services.datastore()).await;
    (services, store)
}

fn far_filters() -> Vec<LibraryMediaFileFilter> {
    let text = |values: &[&str]| values.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();
    let quality = |labels: &[&str]| LibraryMediaFileFilter {
        quality_labels: text(labels),
        ..Default::default()
    };
    let groups = |groups: &[&str]| LibraryMediaFileFilter {
        release_groups: text(groups),
        ..Default::default()
    };
    vec![
        LibraryMediaFileFilter::default(),
        quality(&["4K"]),
        quality(&["4K", "2160p"]),
        quality(&["4k", "nothing of the kind"]),
        quality(&["SDTV", "1080p", "SDTV"]),
        quality(&["nothing of the kind"]),
        groups(&["GRP"]),
        groups(&["GRP", "grp"]),
        groups(&["Ärger"]),
        groups(&["ärger", "beta", "ÄRGER"]),
        groups(&["", "Quill"]),
        groups(&["only-recycled"]),
        groups(&["only-second", "only-movies"]),
        LibraryMediaFileFilter {
            search: Some("harbor".to_string()),
            ..Default::default()
        },
        LibraryMediaFileFilter {
            season_number: Some(2),
            ..Default::default()
        },
        LibraryMediaFileFilter {
            roles: vec![MediaFileRole::Additional],
            ..Default::default()
        },
        LibraryMediaFileFilter {
            unassigned_only: true,
            ..Default::default()
        },
        LibraryMediaFileFilter {
            quality_labels: text(&["4K"]),
            release_groups: text(&["GRP", "Quill"]),
            roles: vec![MediaFileRole::Primary],
            ..Default::default()
        },
    ]
}

/// Limits the seeded files lie on both sides of.
const NARROW: ReadLimits = ReadLimits {
    sorted_files: 60,
    walked_files: 80,
    sampled_files: 10,
    listed_titles_offset: 9,
    title_window_offset: 10,
};

/// Both series libraries, one alone, and both with one hiding its groups.
fn far_scopes() -> [LibraryMediaFileScope; 3] {
    let both = series().scope;
    [
        scope(MediaFacet::Series, &[MAIN]),
        LibraryMediaFileScope {
            release_group_library_ids: vec![MAIN.to_string()],
            ..both.clone()
        },
        both,
    ]
}

async fn read_ids(
    datastore: &StoreDatastore,
    request: &LibraryMediaFilePageRequest,
    read: &PageRead,
) -> Vec<String> {
    let (sql, args) = page_ids_statement(datastore, request, read);
    super::ids(datastore, &sql, &args)
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

fn window(whole: &[String], offset: usize, limit: usize) -> &[String] {
    let from = offset.min(whole.len());
    &whole[from..(from + limit).min(whole.len())]
}

#[tokio::test]
async fn a_page_read_through_an_index_is_the_page_sorted_from_its_scope() {
    let (services, _store) = seeded_far().await;
    check_a_page_read_through_an_index_is_the_page_sorted_from_its_scope(&services.datastore(), 1)
        .await;
}

/// Reads every `thin`th of the requests.
async fn check_a_page_read_through_an_index_is_the_page_sorted_from_its_scope(
    datastore: &StoreDatastore,
    thin: usize,
) {
    let mut turn = 0_usize;
    let mut taken = Vec::new();
    for scope in far_scopes() {
        for filter in far_filters() {
            for sort in SORTS {
                if sort == LibraryMediaFileSortKey::Title {
                    continue;
                }
                for direction in [SortDirection::Asc, SortDirection::Desc] {
                    turn += 1;
                    if !turn.is_multiple_of(thin) {
                        continue;
                    }
                    let mut request = LibraryMediaFilePageRequest {
                        scope: scope.clone(),
                        filter: filter.clone(),
                        sort,
                        direction,
                        limit: 10_000,
                        ..series()
                    };
                    let whole = read_ids(datastore, &request, &PageRead::Titles).await;
                    request.limit = 25;
                    for offset in [
                        0,
                        NARROW.listed_titles_offset - 1,
                        // As many files as one library has titles, and both.
                        20,
                        30,
                        NARROW.sorted_files - 1,
                        NARROW.sorted_files,
                        whole.len().saturating_sub(10),
                    ] {
                        request.offset = offset;
                        let expected = window(&whole, offset, request.limit);
                        assert_eq!(
                            read_ids(datastore, &request, &PageRead::Files).await,
                            expected,
                            "{sort:?} {direction:?} at {offset}: {:?} {filter:?}",
                            scope.release_group_library_ids,
                        );
                        let read = page_read(datastore, &request, NARROW).await.unwrap();
                        assert_eq!(
                            page_ids(datastore, &request, NARROW).await.unwrap(),
                            expected,
                            "{read:?}: {sort:?} {direction:?} at {offset}: {:?} {filter:?}",
                            scope.release_group_library_ids,
                        );
                        if !taken.contains(&read) {
                            taken.push(read);
                        }
                    }
                }
            }
        }
    }
    for read in [
        PageRead::Files,
        PageRead::FilesOfListedTitles,
        PageRead::Walk,
    ] {
        assert!(taken.contains(&Some(read)), "{taken:?}");
    }
}

#[tokio::test]
async fn a_walk_that_does_not_fill_its_page_is_never_the_page() {
    let (services, _store) = seeded_far().await;
    check_a_walk_that_does_not_fill_its_page_is_never_the_page(&services.datastore()).await;
}

async fn check_a_walk_that_does_not_fill_its_page_is_never_the_page(datastore: &StoreDatastore) {
    let role = |role| LibraryMediaFileFilter {
        roles: vec![role],
        ..Default::default()
    };
    let search = |text: &str| LibraryMediaFileFilter {
        search: Some(text.to_string()),
        ..Default::default()
    };
    // Whether the walked part fills the page, whether it fills half of it, and
    // whether the filter keeps few.
    let mut seen = Vec::new();
    for filter in [
        role(MediaFileRole::Primary),
        search("lantern"),
        search("lämp"),
    ] {
        for sort in SORTS {
            for direction in [SortDirection::Asc, SortDirection::Desc] {
                for walked_files in [1, 40, 10_000] {
                    for sorted_files in [30, 5_000] {
                        for offset in [0, 7, 29] {
                            if sort == LibraryMediaFileSortKey::Title {
                                continue;
                            }
                            let limits = ReadLimits {
                                sorted_files,
                                walked_files,
                                ..NARROW
                            };
                            let mut request = LibraryMediaFilePageRequest {
                                filter: filter.clone(),
                                sort,
                                direction,
                                limit: 10_000,
                                ..series()
                            };
                            let whole = read_ids(datastore, &request, &PageRead::Titles).await;
                            request.limit = 12;
                            request.offset = offset;
                            let part = OrderPart::First(walked_files);
                            let read = async |first_row| {
                                order_part(datastore, &request, part, first_row, 0, offset + 12)
                                    .await
                                    .unwrap()
                            };
                            let found = read(FirstRow::Title).await;
                            assert_eq!(found, whole[..found.len()]);
                            assert_eq!(read(FirstRow::File).await, found);
                            let end = offset + request.limit;
                            let case = (
                                found.len() == end,
                                found.len() >= end / 2,
                                whole.len() <= sorted_files,
                            );
                            assert_eq!(
                                walked_page_ids(datastore, &request, limits).await.unwrap(),
                                window(&whole, offset, request.limit),
                                "{case:?} {sort:?} {direction:?} at {offset}: {filter:?}"
                            );
                            if !seen.contains(&case) {
                                seen.push(case);
                            }
                        }
                    }
                }
            }
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            (false, false, false),
            (false, false, true),
            (false, true, false),
            (false, true, true),
            (true, true, false),
            (true, true, true),
        ]
    );
}

#[tokio::test]
async fn a_page_far_into_the_title_order_is_found_by_its_titles() {
    let (services, _store) = seeded_far().await;
    check_a_page_far_into_the_title_order_is_found_by_its_titles(&services.datastore(), 1).await;
}

/// Reads every `thin`th of the requests.
async fn check_a_page_far_into_the_title_order_is_found_by_its_titles(
    datastore: &StoreDatastore,
    thin: usize,
) {
    let mut turn = 0_usize;
    for scope in far_scopes() {
        for filter in far_filters() {
            for direction in [SortDirection::Asc, SortDirection::Desc] {
                turn += 1;
                if !turn.is_multiple_of(thin) {
                    continue;
                }
                let mut request = LibraryMediaFilePageRequest {
                    scope: scope.clone(),
                    filter: filter.clone(),
                    direction,
                    limit: 10_000,
                    ..series()
                };
                let page = page(datastore, &request).await.unwrap();
                let whole = page
                    .items
                    .iter()
                    .map(|row| row.id.clone())
                    .collect::<Vec<_>>();
                // Where one title gives way to the next, and either side of it:
                // everywhere without a filter, here and there with one.
                let every = if filter == LibraryMediaFileFilter::default() {
                    1
                } else {
                    8
                };
                let mut offsets = page
                    .items
                    .windows(2)
                    .enumerate()
                    .filter(|(_, pair)| pair[0].title_id != pair[1].title_id)
                    .step_by(every)
                    .flat_map(|(at, _)| [at, at + 1, at + 2])
                    .chain([
                        0,
                        1,
                        NARROW.title_window_offset - 1,
                        NARROW.title_window_offset,
                    ])
                    .chain([whole.len().saturating_sub(10), whole.len(), whole.len() + 9])
                    .collect::<Vec<_>>();
                offsets.sort_unstable();
                offsets.dedup();
                request.limit = 25;
                for offset in offsets {
                    request.offset = offset;
                    let expected = window(&whole, offset, request.limit);
                    let read = title_window(datastore, &request).await.unwrap();
                    let found = match &read {
                        Some(read) => read_ids(datastore, &request, read).await,
                        None => Vec::new(),
                    };
                    assert_eq!(found, expected, "{direction:?} at {offset}: {filter:?}");
                    assert_eq!(read.is_none(), expected.is_empty());
                    let taken = page_read(datastore, &request, NARROW).await.unwrap();
                    if offset < NARROW.title_window_offset {
                        assert_eq!(taken, Some(PageRead::Titles));
                    } else {
                        assert_eq!(taken, read);
                    }
                }
            }
        }
    }
}

#[tokio::test]
async fn a_search_reads_the_name_of_the_file_and_not_its_folder() {
    let (services, _store) = seeded_far().await;
    let datastore = services.datastore();
    let stored = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT mf.id AS id, mf.file_path AS path, t.name AS name \
           FROM media_files mf JOIN titles t ON t.id = mf.title_id \
          WHERE t.facet = 'series' ORDER BY mf.id",
        &[],
    )
    .await
    .unwrap()
    .iter()
    .map(|row| {
        (
            row.text("id").unwrap(),
            row.text("path").unwrap(),
            row.text("name").unwrap().to_ascii_lowercase(),
        )
    })
    .collect::<Vec<_>>();
    for (search, some) in [
        ("harbor", true),
        ("HARBOR 100%_CUT", true),
        ("100%", true),
        ("0%_c", true),
        ("0__c", false),
        ("k\\h", false),
        ("back", true),
        ("/", false),
        ("far/", false),
        ("Lämp", true),
        ("LÄMP", false),
        ("lantern", true),
        ("recycle", false),
    ] {
        let wanted = search.to_ascii_lowercase();
        let mut expected = stored
            .iter()
            .filter(|(_, path, title)| {
                let live = !path.contains("/.scryer-recycle/")
                    && !path.contains("/.scry-ur-")
                    && !path.contains("/.scryer-upgrade-replacement-");
                let file = path.rsplit(['/', '\\']).next().unwrap_or_default();
                live && (title.contains(&wanted) || file.to_ascii_lowercase().contains(&wanted))
            })
            .map(|(id, _, _)| id.clone())
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(!expected.is_empty(), some, "{search}");
        let request = LibraryMediaFilePageRequest {
            filter: LibraryMediaFileFilter {
                search: Some(search.to_string()),
                ..Default::default()
            },
            limit: 10_000,
            ..series()
        };
        let mut found = read_ids(&datastore, &request, &PageRead::Titles).await;
        found.sort();
        assert_eq!(found, expected, "{search}");
    }
}

#[tokio::test]
async fn walked_filter_options_are_the_ones_scanned() {
    let (services, _store) = seeded_far().await;
    check_walked_filter_options_are_the_ones_scanned(&services.datastore()).await;
}

async fn check_walked_filter_options_are_the_ones_scanned(datastore: &StoreDatastore) {
    let read = async |(sql, args): (String, Vec<SqlArg>)| {
        values(datastore, &sql, &args)
            .await
            .unwrap_or_else(|error| panic!("{sql}: {error}"))
    };
    let mut scopes = far_scopes().to_vec();
    scopes.push(scope(MediaFacet::Series, &[SECOND]));
    scopes.push(scope(MediaFacet::Movie, &[MOVIES]));
    // A library with no file of the facet.
    scopes.push(scope(MediaFacet::Movie, &[SECOND]));
    for scope in scopes {
        for limit in [500, 3, 0] {
            assert_eq!(
                read(quality_label_walk_statement(datastore, &scope, limit)).await,
                read(quality_label_scan_statement(datastore, &scope, limit)).await,
            );
            assert_eq!(
                read(release_group_walk_statement(datastore, &scope, limit)).await,
                read(release_group_scan_statement(datastore, &scope, limit)).await,
            );
        }
        // Either side of the size that changes how they are read.
        let wide = ReadLimits {
            sorted_files: 10_000,
            ..NARROW
        };
        assert_eq!(
            filter_options_within(datastore, &scope, 500, NARROW)
                .await
                .unwrap(),
            filter_options_within(datastore, &scope, 500, wide)
                .await
                .unwrap(),
        );
    }
    // A label and a group kept only by a file no library lists are not offered.
    execute(
        datastore,
        format!(
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, quality_id,
                                      release_group, role, created_at)
             VALUES ('f-gone', '{FAR}{MAIN}-0', '/media/.scryer-recycle/gone.mkv', 1, 'GONE',
                     'GONE', 'primary', '2026-01-01T00:00:00Z')"
        ),
    )
    .await;
    assert_eq!(
        read(quality_label_walk_statement(
            datastore,
            &series().scope,
            500
        ))
        .await,
        [
            "2160p", "4K", "4k", "1080P", "1080p", "720p", "SDTV", "Ünknown"
        ]
    );
    let groups = read(release_group_walk_statement(
        datastore,
        &series().scope,
        500,
    ))
    .await;
    assert!(groups.contains(&"GRP".to_string()) && !groups.contains(&"GONE".to_string()));
}

#[tokio::test]
async fn each_page_is_read_the_way_its_size_and_depth_call_for() {
    let (services, _store) = seeded().await;
    check_each_page_is_read_the_way_its_size_and_depth_call_for(&services.datastore()).await;
}

async fn check_each_page_is_read_the_way_its_size_and_depth_call_for(datastore: &StoreDatastore) {
    let request = |sort, filter: &LibraryMediaFileFilter, offset| LibraryMediaFilePageRequest {
        scope: scope(MediaFacet::Series, &[SECOND]),
        sort,
        filter: filter.clone(),
        offset,
        ..series()
    };
    let all = LibraryMediaFileFilter::default();
    let search = LibraryMediaFileFilter {
        search: Some("n-".to_string()),
        ..Default::default()
    };
    let unassigned = LibraryMediaFileFilter {
        unassigned_only: true,
        ..Default::default()
    };
    let role = LibraryMediaFileFilter {
        roles: vec![MediaFileRole::Primary],
        ..Default::default()
    };
    let quality = LibraryMediaFileFilter {
        quality_labels: vec!["4K".to_string()],
        ..Default::default()
    };
    let group = LibraryMediaFileFilter {
        release_groups: vec!["GRP".to_string()],
        ..Default::default()
    };
    // The library has one title and one file, and is given three more titles.
    let insert_files = |from: usize, to: usize| {
        let rows = (from..=to)
            .map(|n| {
                format!(
                    "('n-{n}', 't-ash', '/media/second/n-{n}.mkv', {n}, '4K', 'GRP', 'primary',
                      '2026-01-01T00:00:00Z')"
                )
            })
            .collect::<Vec<_>>();
        execute(
            datastore,
            format!(
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, quality_id,
                                          release_group, role, created_at) VALUES {}",
                rows.join(", ")
            ),
        )
    };
    let root = scryer_domain::root_folder_id_for_path("/data/series-second-library");
    for number in 0..14 {
        execute(
            datastore,
            format!(
                "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                     external_ids, created_at, library_id, root_folder_id,
                                     catalog_sort_key)
                 VALUES ('t-empty-{number}', 'Zephyr', 'zephyr', 'series', TRUE, 'active', '[]',
                         '[]', '2026-01-01T00:00:00Z', '{SECOND}', '{root}', 'zephyr')"
            ),
        )
        .await;
    }
    use LibraryMediaFileSortKey::{Added, Quality, ReleaseGroup, Size, Title};
    let cap = NARROW.sorted_files;
    let read = async |request| page_read(datastore, &request, NARROW).await.unwrap();

    insert_files(2, cap).await;
    for filter in [&all, &search, &unassigned, &role, &quality, &group] {
        assert_eq!(
            read(request(Size, filter, NARROW.listed_titles_offset)).await,
            Some(PageRead::Titles),
            "{filter:?}"
        );
    }
    insert_files(cap + 1, cap + 1).await;
    let window = |offset| PageRead::TitleWindow {
        title_ids: vec!["t-ash".to_string()],
        offset,
    };
    for (sort, filter, offset, expected) in [
        (Size, &all, 0, PageRead::Files),
        // It has fifteen titles.
        (Size, &all, NARROW.listed_titles_offset, PageRead::Files),
        (Size, &all, 14, PageRead::Files),
        (Size, &all, 15, PageRead::FilesOfListedTitles),
        // Sought in the order's own index.
        (Quality, &quality, 0, PageRead::Files),
        (ReleaseGroup, &group, 0, PageRead::Files),
        (ReleaseGroup, &group, 14, PageRead::Files),
        (ReleaseGroup, &group, 15, PageRead::FilesOfListedTitles),
        // Not sought in it.
        (Added, &quality, 0, PageRead::Walk),
        (Quality, &group, 0, PageRead::Walk),
        (ReleaseGroup, &quality, 0, PageRead::Walk),
        (Size, &search, 0, PageRead::Walk),
        (Added, &unassigned, 0, PageRead::Walk),
        (Quality, &role, cap - 1, PageRead::Walk),
        // A page there has more files before it than are sorted.
        (Quality, &role, cap, PageRead::FilesOfListedTitles),
        (Size, &search, cap, PageRead::Files),
        (
            Title,
            &all,
            NARROW.title_window_offset - 1,
            PageRead::Titles,
        ),
        (
            Title,
            &all,
            NARROW.title_window_offset,
            window(NARROW.title_window_offset),
        ),
        (
            Title,
            &search,
            NARROW.title_window_offset,
            window(NARROW.title_window_offset),
        ),
    ] {
        assert_eq!(
            read(request(sort, filter, offset)).await,
            Some(expected),
            "{sort:?} at {offset}: {filter:?}"
        );
    }
    // An order by groups some of which are hidden is held by no index.
    let mut hidden = request(ReleaseGroup, &role, 0);
    hidden.scope.release_group_library_ids.clear();
    assert_eq!(read(hidden).await, Some(PageRead::Files));
    assert_eq!(read(request(Title, &all, 10_000)).await, None);
    let mut movies = request(Size, &unassigned, 0);
    movies.scope = scope(MediaFacet::Movie, &[MOVIES]);
    assert_eq!(read(movies).await, None);
    let mut one_title = request(Size, &search, 0);
    one_title.scope.title_id = Some("t-ash".to_string());
    assert_eq!(read(one_title).await, Some(PageRead::Titles));
}

/// The same reads and plans on PostgreSQL. Skipped unless
/// `SCRYER_TEST_POSTGRES_URL` names a test database.
#[tokio::test]
async fn the_page_reads_the_same_from_postgres() {
    let Some(url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
    else {
        eprintln!("skipped: SCRYER_TEST_POSTGRES_URL is not set");
        return;
    };
    let admin = sqlx::PgPool::connect(&url).await.expect("connect");
    let schema = format!(
        "scryer_test_{}_{}",
        std::process::id(),
        scryer_domain::Id::new().0.replace('-', "_")
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("create the test schema");
    let separator = if url.contains('?') { '&' } else { '?' };
    let services = scryer_infrastructure_datastore::postgres::PostgresServices::new_with_mode(
        format!("{url}{separator}options=-csearch_path%3D{schema}"),
        scryer_infrastructure_datastore::MigrationMode::Apply,
    )
    .await
    .expect("migrate the test schema");
    let datastore = services.datastore();
    seed(&datastore).await;
    let store = MediaFileStore::new(services.datastore());

    check_every_sort_orders_the_files_and_reads_back_reversed(&store).await;
    check_pages_of_every_sort_add_up_to_the_whole_list(&store).await;
    check_each_filter_keeps_its_files_and_totals_follow(&store).await;
    check_a_scope_reads_only_its_libraries_facet_title_and_season(&store).await;
    check_a_file_of_several_episodes_is_one_row_naming_the_lowest(&store).await;
    check_a_library_that_hides_its_release_groups_shows_filters_and_offers_none(&store).await;
    check_filter_options_are_distinct_ordered_scoped_and_capped(&store).await;
    check_a_stored_analysis_gives_the_row_its_audio_languages(&store).await;
    check_the_sql_quality_label_is_the_rule_the_rows_show(&datastore, &store).await;
    check_scanned_files_order_filter_and_are_offered_by_picture_size(&datastore, &store).await;
    check_each_page_is_read_the_way_its_size_and_depth_call_for(&datastore).await;
    seed_far(&datastore).await;
    check_a_page_read_through_an_index_is_the_page_sorted_from_its_scope(&datastore, 7).await;
    check_a_walk_that_does_not_fill_its_page_is_never_the_page(&datastore).await;
    check_a_page_far_into_the_title_order_is_found_by_its_titles(&datastore, 7).await;

    // With scans and sorts priced out, each order shows the index it can use.
    let mut tx = services.pool().begin().await.expect("begin");
    sqlx::raw_sql(
        "SET LOCAL enable_seqscan = off; SET LOCAL enable_sort = off;
         SET LOCAL enable_bitmapscan = off;",
    )
    .execute(&mut *tx)
    .await
    .expect("planner settings");
    for (request, read, index) in plan_requests() {
        let (sql, args) = page_ids_statement(&datastore, &request, &read);
        let plan: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "EXPLAIN {}",
            inlined(&sql, &args)
        )))
        .fetch_all(&mut *tx)
        .await
        .expect("plan should load");
        assert!(
            plan.iter().any(|line| line.contains(index)),
            "{index} in {plan:?}"
        );
    }
    tx.rollback().await.expect("rollback");
    check_walked_filter_options_are_the_ones_scanned(&datastore).await;
    services.pool().close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .expect("drop the test schema");
}
