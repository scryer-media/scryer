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

type TitleRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<i32>,
);

/// `(id, library, facet, name, sort key, year)`.
const TITLES: &[TitleRow] = &[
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

type FileRow<'a> = (
    String,
    Option<i32>,
    Option<i32>,
    Option<&'a str>,
    Option<&'a str>,
);

/// One movie with `files`, each `(id, width, height, quality label, resolution)`.
async fn seed_quality_files(
    datastore: &StoreDatastore,
    title: &str,
    files: &[FileRow<'_>],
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

fn plan_requests() -> Vec<(LibraryMediaFilePageRequest, &'static str)> {
    let mut requests = Vec::new();
    for direction in [SortDirection::Asc, SortDirection::Desc] {
        for (sort, index) in [
            (LibraryMediaFileSortKey::Size, "idx_media_files_size_order"),
            (
                LibraryMediaFileSortKey::Quality,
                "idx_media_files_quality_order",
            ),
            (
                LibraryMediaFileSortKey::ReleaseGroup,
                "idx_media_files_release_group_order",
            ),
            (
                LibraryMediaFileSortKey::Added,
                "idx_media_files_created_order",
            ),
            (
                LibraryMediaFileSortKey::Title,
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
                index,
            ));
        }
    }
    requests
}

#[tokio::test]
async fn every_sort_of_a_library_walks_an_index_in_its_order() {
    let (services, _store) = seeded().await;
    for state in ["without statistics", "after ANALYZE"] {
        for (request, index) in plan_requests() {
            let (sql, args) = page_ids_statement(&services.datastore(), &request);
            let plan = sqlx::query_as::<_, (i64, i64, i64, String)>(sqlx::AssertSqlSafe(format!(
                "EXPLAIN QUERY PLAN {}",
                inlined(&sql, &args)
            )))
            .fetch_all(services.pool())
            .await
            .expect("plan should load");
            // Inner reads pick a file's lowest episode with a small sort.
            let outer = plan
                .iter()
                .filter(|row| row.1 == 0)
                .map(|row| row.3.as_str())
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
        }
        sqlx::raw_sql("ANALYZE")
            .execute(services.pool())
            .await
            .unwrap();
    }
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

    // With scans and sorts priced out, each order shows the index it can use.
    let mut tx = services.pool().begin().await.expect("begin");
    sqlx::raw_sql(
        "SET LOCAL enable_seqscan = off; SET LOCAL enable_sort = off;
         SET LOCAL enable_bitmapscan = off;",
    )
    .execute(&mut *tx)
    .await
    .expect("planner settings");
    for (request, index) in plan_requests() {
        let (sql, args) = page_ids_statement(&datastore, &request);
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
    services.pool().close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .expect("drop the test schema");
}
