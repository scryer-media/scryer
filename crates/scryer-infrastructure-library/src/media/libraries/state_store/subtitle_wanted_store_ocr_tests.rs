//! The OCR state of stored missing rows on SQLite: written with a row, read
//! by state in pages through its index, and changed by itself.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use scryer_application::SubtitleWantedRepository;
use scryer_application::subtitles::missing::{SubtitleMissingRow, SubtitleOcrState};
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
