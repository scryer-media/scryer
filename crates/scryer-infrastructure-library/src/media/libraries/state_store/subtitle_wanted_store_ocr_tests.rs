//! The OCR state of stored missing rows on SQLite: written with a row, read
//! by state in pages through its index, and changed by itself.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use scryer_application::SubtitleWantedRepository;
use scryer_application::subtitles::missing::{
    SubtitleMissingOcrFilter, SubtitleMissingPageCursor, SubtitleMissingRow, SubtitleOcrState,
};
use scryer_application::subtitles::wanted::{SubtitleHearingImpaired, SubtitleLanguagePref};
use sqlx::sqlite::SqlitePoolOptions;

use super::SubtitleWantedStore;
use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

async fn store() -> SubtitleWantedStore {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    SubtitleWantedStore::new(StoreDatastore::Sqlite {
        pool,
        writer_gate: Arc::new(tokio::sync::Mutex::new(())),
    })
}

fn row(id: &str, facet: &str, state: Option<SubtitleOcrState>) -> SubtitleMissingRow {
    SubtitleMissingRow {
        media_file_id: id.to_string(),
        title_id: format!("title-{id}"),
        library_id: "library-1".to_string(),
        facet: facet.to_string(),
        monitored: true,
        sort_title: format!("synthetic {id}"),
        position: Default::default(),
        missing: vec![SubtitleLanguagePref {
            code: "swe".to_string(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }],
        due_at: DateTime::<Utc>::UNIX_EPOCH,
        ocr_state: state,
        ocr_failure_reason: None,
    }
}

fn ids(rows: &[SubtitleMissingRow]) -> Vec<&str> {
    rows.iter().map(|row| row.media_file_id.as_str()).collect()
}

#[tokio::test]
async fn ocr_states_are_stored_read_by_state_in_pages_and_changed() {
    let store = store().await;
    store
        .apply_subtitle_missing_changes(
            &[
                row("file-a", "movie", Some(SubtitleOcrState::Backlog)),
                row("file-b", "series", Some(SubtitleOcrState::Backlog)),
                row("file-c", "movie", Some(SubtitleOcrState::Backlog)),
                row("file-d", "movie", Some(SubtitleOcrState::Immediate)),
                row("file-e", "movie", None),
            ],
            &[],
        )
        .await
        .unwrap();

    let backlog = SubtitleOcrState::Backlog;
    let first = store
        .list_subtitle_missing_by_ocr_state(backlog, &[], None, 2)
        .await
        .unwrap();
    assert_eq!(ids(&first), ["file-a", "file-b"]);
    let next = store
        .list_subtitle_missing_by_ocr_state(backlog, &[], Some("file-b"), 2)
        .await
        .unwrap();
    assert_eq!(ids(&next), ["file-c"]);
    let movies = store
        .list_subtitle_missing_by_ocr_state(backlog, &["series".to_string()], None, 10)
        .await
        .unwrap();
    assert_eq!(ids(&movies), ["file-a", "file-c"]);
    assert_eq!(
        store
            .count_subtitle_missing_by_ocr_state(backlog)
            .await
            .unwrap(),
        3
    );

    store
        .set_subtitle_missing_ocr_state(
            "file-a",
            Some(SubtitleOcrState::Failed),
            Some("SUBTITLES_GENERATE_NO_TEXT"),
        )
        .await
        .unwrap();
    let failed = store
        .list_subtitle_missing_by_ocr_state(SubtitleOcrState::Failed, &[], None, 10)
        .await
        .unwrap();
    assert_eq!(ids(&failed), ["file-a"]);
    assert_eq!(
        failed[0].ocr_failure_reason.as_deref(),
        Some("SUBTITLES_GENERATE_NO_TEXT")
    );
    let untouched = store
        .list_subtitle_missing_for_files(&["file-e".to_string()])
        .await
        .unwrap();
    assert_eq!(untouched[0].ocr_state, None);
}

#[tokio::test]
async fn the_reads_by_state_are_served_by_the_ocr_index() {
    let store = store().await;
    for (sql, args) in [
        (
            "EXPLAIN QUERY PLAN SELECT media_file_id FROM subtitle_missing
              WHERE ocr_state = 'backlog' AND monitored = {} AND media_file_id > {}
              ORDER BY ocr_state, media_file_id LIMIT {}",
            vec![
                SqlArg::Bool(true),
                SqlArg::Text(String::new()),
                SqlArg::I64(50),
            ],
        ),
        (
            "EXPLAIN QUERY PLAN SELECT COUNT(*) AS total FROM subtitle_missing
              WHERE ocr_state = 'immediate' AND monitored = {}",
            vec![SqlArg::Bool(true)],
        ),
    ] {
        let plan = SqlRuntime::fetch_all(store.datastore.read_exec(), sql, &args)
            .await
            .expect("query plan")
            .iter()
            .map(|row| row.text("detail").expect("plan detail"))
            .collect::<Vec<_>>();
        assert!(
            plan.iter()
                .any(|detail| detail.contains("idx_subtitle_missing_ocr")),
            "{plan:?}"
        );
        assert!(
            !plan.iter().any(|detail| detail.contains("TEMP B-TREE")),
            "{plan:?}"
        );
    }
}

/// Rows over two libraries, in an order unlike their ids, with every OCR
/// state, and one unmonitored row that no filter keeps.
fn page_fixture() -> Vec<SubtitleMissingRow> {
    let mut rows = Vec::new();
    let states = [
        None,
        Some(SubtitleOcrState::Immediate),
        Some(SubtitleOcrState::Backlog),
        Some(SubtitleOcrState::Failed),
    ];
    for library in ["library-a", "library-b"] {
        for index in 0..12_usize {
            let id = format!("{library}-file-{index:02}");
            let mut row = row(&id, "movie", states[index % states.len()]);
            row.library_id = library.to_string();
            // Titles sort apart from the file ids, and two files share one.
            row.sort_title = format!("synthetic title {:02}", (11 - index) / 2);
            rows.push(row);
        }
    }
    let mut hidden = row("library-a-file-unmonitored", "movie", None);
    hidden.library_id = "library-a".to_string();
    hidden.monitored = false;
    rows.push(hidden);
    rows
}

async fn read_whole_page(
    store: &SubtitleWantedStore,
    libraries: &[String],
    filter: SubtitleMissingOcrFilter,
    page_size: usize,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut after = None;
    loop {
        let page = store
            .list_subtitle_missing_page(libraries, filter, after.as_ref(), page_size)
            .await
            .unwrap();
        let Some(last) = page.last() else {
            break;
        };
        after = Some(SubtitleMissingPageCursor::from(&last.row));
        let full = page.len() == page_size;
        out.extend(page.into_iter().map(|entry| entry.row.media_file_id));
        if !full {
            break;
        }
    }
    out
}

#[tokio::test]
async fn the_wanted_page_keeps_the_rows_of_one_ocr_state_in_page_order() {
    let store = store().await;
    let fixture = page_fixture();
    store
        .apply_subtitle_missing_changes(&fixture, &[])
        .await
        .unwrap();
    let libraries = vec!["library-a".to_string(), "library-b".to_string()];
    let state_of = fixture
        .iter()
        .map(|row| (row.media_file_id.clone(), row.ocr_state))
        .collect::<std::collections::HashMap<_, _>>();

    let everything = read_whole_page(&store, &libraries, SubtitleMissingOcrFilter::Any, 5).await;
    assert_eq!(everything.len(), 24);
    assert!(!everything.contains(&"library-a-file-unmonitored".to_string()));
    assert_eq!(
        store
            .count_subtitle_missing(&libraries, SubtitleMissingOcrFilter::Any)
            .await
            .unwrap(),
        24
    );

    for filter in [
        SubtitleMissingOcrFilter::None,
        SubtitleMissingOcrFilter::State(SubtitleOcrState::Immediate),
        SubtitleMissingOcrFilter::State(SubtitleOcrState::Backlog),
        SubtitleMissingOcrFilter::State(SubtitleOcrState::Failed),
    ] {
        let expected = everything
            .iter()
            .filter(|id| filter.keeps(state_of[*id]))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 6, "{filter:?}");
        // Pages smaller than one library's share cross the library edge.
        for page_size in [2, 4, 50] {
            assert_eq!(
                read_whole_page(&store, &libraries, filter, page_size).await,
                expected,
                "{filter:?} in pages of {page_size}"
            );
        }
        assert_eq!(
            store
                .count_subtitle_missing(&libraries, filter)
                .await
                .unwrap(),
            6,
            "{filter:?}"
        );
        assert_eq!(
            store
                .count_subtitle_missing(&libraries[..1], filter)
                .await
                .unwrap(),
            3,
            "{filter:?}"
        );
    }
}

async fn plan_of(store: &SubtitleWantedStore, sql: &str, args: Vec<SqlArg>) -> Vec<String> {
    SqlRuntime::fetch_all(store.datastore.read_exec(), sql, &args)
        .await
        .expect("query plan")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect()
}

#[tokio::test]
async fn the_wanted_page_by_ocr_state_is_served_by_its_index() {
    let store = store().await;
    let page = |condition: &str, keyset: &str| {
        format!(
            "EXPLAIN QUERY PLAN SELECT m.media_file_id,
                    COALESCE(t.name, '') AS title_name,
                    COALESCE(f.file_path, '') AS file_path
               FROM subtitle_missing m
               LEFT JOIN titles t ON t.id = m.title_id
               LEFT JOIN media_files f ON f.id = m.media_file_id
              WHERE m.library_id = {{}} AND m.monitored = {{}} {condition} {keyset}
              ORDER BY m.sort_title, m.title_id, m.season_number, m.episode_number,
                       m.media_file_id
              LIMIT {{}}"
        )
    };
    let keyset = "AND (m.sort_title, m.title_id, m.season_number, m.episode_number, m.media_file_id) > ({}, {}, {}, {}, {})";
    let first_args = || {
        vec![
            SqlArg::Text("library-a".to_string()),
            SqlArg::Bool(true),
            SqlArg::I64(50),
        ]
    };
    let after_args = || {
        vec![
            SqlArg::Text("library-a".to_string()),
            SqlArg::Bool(true),
            SqlArg::Text("synthetic title".to_string()),
            SqlArg::Text("title".to_string()),
            SqlArg::I64(1),
            SqlArg::I64(2),
            SqlArg::Text("file".to_string()),
            SqlArg::I64(50),
        ]
    };
    for condition in [
        "AND m.ocr_state = 'immediate'",
        "AND m.ocr_state = 'backlog'",
        "AND m.ocr_state = 'failed'",
        "AND m.ocr_state IS NULL",
    ] {
        for (sql, args) in [
            (page(condition, ""), first_args()),
            (page(condition, keyset), after_args()),
        ] {
            let plan = plan_of(&store, &sql, args).await;
            println!("{condition}: {plan:?}");
            assert!(
                plan.iter()
                    .any(|detail| detail.contains("idx_subtitle_missing_page_ocr")),
                "{condition}: {plan:?}"
            );
            assert!(
                !plan.iter().any(|detail| detail.contains("TEMP B-TREE")),
                "{condition}: {plan:?}"
            );
        }
        let count = plan_of(
            &store,
            &format!(
                "EXPLAIN QUERY PLAN SELECT COUNT(*) AS total FROM subtitle_missing
                  WHERE library_id IN ({{}}, {{}}) AND monitored = {{}} {}",
                condition.replace("m.", "")
            ),
            vec![
                SqlArg::Text("library-a".to_string()),
                SqlArg::Text("library-b".to_string()),
                SqlArg::Bool(true),
            ],
        )
        .await;
        println!("count {condition}: {count:?}");
        assert!(
            count
                .iter()
                .any(|detail| detail.contains("idx_subtitle_missing_page_ocr")),
            "{condition}: {count:?}"
        );
    }
    // The unfiltered page keeps its own index.
    for (sql, args) in [
        (page("", ""), first_args()),
        (page("", keyset), after_args()),
    ] {
        let plan = plan_of(&store, &sql, args).await;
        println!("unfiltered: {plan:?}");
        assert!(
            plan.iter()
                .any(|detail| detail.contains("idx_subtitle_missing_page ")),
            "{plan:?}"
        );
        assert!(
            !plan.iter().any(|detail| detail.contains("TEMP B-TREE")),
            "{plan:?}"
        );
    }
}

/// A row whose facet this build cannot read is in no page, count or OCR pass,
/// and the page after it goes on.
#[tokio::test]
async fn rows_with_an_unreadable_facet_are_in_no_read_that_pages_or_counts() {
    let store = store().await;
    let backlog = Some(SubtitleOcrState::Backlog);
    store
        .apply_subtitle_missing_changes(
            &[
                row("file-a", "movie", backlog),
                row("file-b", "synthetic-facet", backlog),
                row("file-c", "series", backlog),
                row("file-d", "zz-facet", backlog),
                row("file-e", "Anime", backlog),
            ],
            &[],
        )
        .await
        .unwrap();
    let libraries = ["library-1".to_string()];
    let mut after = None;
    let mut seen = Vec::new();
    loop {
        let page = store
            .list_subtitle_missing_page(
                &libraries,
                SubtitleMissingOcrFilter::Any,
                after.as_ref(),
                2,
            )
            .await
            .unwrap();
        let Some(last) = page.last() else { break };
        after = Some(SubtitleMissingPageCursor::from(&last.row));
        seen.extend(page.into_iter().map(|entry| entry.row.media_file_id));
    }
    assert_eq!(seen, ["file-a", "file-c", "file-e"]);
    assert_eq!(
        store
            .count_subtitle_missing(&libraries, SubtitleMissingOcrFilter::Any)
            .await
            .unwrap(),
        3
    );
    let state = SubtitleOcrState::Backlog;
    let listed = store
        .list_subtitle_missing_by_ocr_state(state, &["movie".to_string()], None, 10)
        .await
        .unwrap();
    assert_eq!(ids(&listed), ["file-c", "file-e"]);
    assert_eq!(
        store
            .count_subtitle_missing_by_ocr_state(state)
            .await
            .unwrap(),
        3
    );
}

/// The unreadable rows are looked up once through an index, and the count of
/// a library still reads only its own index.
#[tokio::test]
async fn the_unreadable_rows_are_read_once_from_an_index() {
    let store = store().await;
    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT COUNT(*) AS total FROM subtitle_missing
          WHERE library_id IN ('library-1') AND monitored = {{}} AND {}",
        super::READABLE_FACET_SQL
    );
    let plan = SqlRuntime::fetch_all(store.datastore.read_exec(), &sql, &[SqlArg::Bool(true)])
        .await
        .unwrap()
        .iter()
        .map(|row| row.text("detail").unwrap())
        .collect::<Vec<_>>();
    let has = |parts: &[&str]| {
        plan.iter()
            .any(|step| parts.iter().all(|part| step.contains(part)))
    };
    assert!(!has(&["CORRELATED"]), "{plan:?}");
    assert!(!has(&["SCAN"]), "{plan:?}");
    assert!(
        has(&["SEARCH subtitle_missing", "COVERING INDEX"]),
        "{plan:?}"
    );
    assert!(has(&["SEARCH unreadable", "INDEX"]), "{plan:?}");
}
