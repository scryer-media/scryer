//! What a file was made from is written with the file's row, in the same
//! transaction, and a row that already has a source keeps it.

use super::*;

use scryer_infrastructure_datastore::SqliteServices;

const MOVIE: &str = "title-source-movie";
/// Where the claimed file was placed from: a claim again from the same
/// place is the same import.
const STAGED: &str = "/synthetic-scratch/synthetic.encode.mkv";

async fn services() -> (SqliteServices, MediaFileStore) {
    let services = SqliteServices::new(":memory:")
        .await
        .expect("db should initialize");
    sqlx::query(
        "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                             external_ids, created_at, library_id, root_folder_id)
         VALUES (?, 'Synthetic Source Film', ?, 'movie', 1, 'active', '[]', '[]',
                 '2026-01-01T00:00:00Z', 'movie_default_library', ?)",
    )
    .bind(MOVIE)
    .bind(MOVIE)
    .bind(scryer_domain::root_folder_id_for_path("/data/movies"))
    .execute(services.pool())
    .await
    .expect("title should insert");
    let store = MediaFileStore::new(services.datastore());
    (services, store)
}

fn input(name: &str) -> InsertMediaFileInput {
    InsertMediaFileInput {
        title_id: MOVIE.to_string(),
        file_path: format!("/synthetic/Source Film/{name}.mkv"),
        size_bytes: 1_000,
        quality_label: Some("1080p".to_string()),
        ..Default::default()
    }
}

#[tokio::test]
async fn file_identities_match_full_reads() {
    let (_services, store) = services().await;
    for name in ["first", "second"] {
        store.insert_media_file(&input(name)).await.expect("insert");
    }
    let ids = vec![MOVIE.to_string(), "missing-title".to_string()];
    let full = store
        .list_media_files_for_titles(&ids)
        .await
        .expect("full read");
    let identities = store
        .list_media_file_identities_for_titles(&ids)
        .await
        .expect("identity read");
    let fields = |file: scryer_application::MediaFileIdentity| {
        (
            file.id,
            file.title_id,
            file.episode_id,
            file.file_path,
            file.created_at,
        )
    };
    let mut identities = identities.into_iter().map(fields).collect::<Vec<_>>();
    let mut full = full
        .into_iter()
        .map(|file| fields(file.into()))
        .collect::<Vec<_>>();
    // Rows with the same creation time have no specified relative order.
    identities.sort_by(|a, b| a.0.cmp(&b.0));
    full.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(identities, full);
    assert!(
        store
            .list_media_file_identities_for_titles(&[])
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn a_claimed_row_is_written_with_its_source() {
    let (_services, store) = services().await;
    let original_id = store
        .insert_media_file(&input("synthetic.original"))
        .await
        .expect("original");
    let original = store
        .get_media_file_by_id(&original_id)
        .await
        .expect("read")
        .expect("original row");
    let mut source =
        scryer_application::MediaFileSource::external_encode_of(&original, chrono::Utc::now());
    source.media_file_id = String::new();
    source.facts.kind = scryer_application::MediaFileSourceKind::Transcode;
    let claimed = store
        .claim_import_destination(
            &InsertMediaFileInput {
                produced_from: Some(source.clone()),
                original_file_path: Some(STAGED.to_string()),
                ..input("synthetic.encode")
            },
            &MediaFileAssociations::default(),
            None,
        )
        .await
        .expect("claimed");
    let row = store
        .get_media_file_by_id(&claimed.media_file_id)
        .await
        .expect("read")
        .expect("claimed row");
    let facts = row.source.as_deref().expect("the row has its source");
    assert_eq!(
        facts.kind,
        scryer_application::MediaFileSourceKind::Transcode
    );
    assert_eq!(facts.file_path, original.file_path);

    // Claimed again with another source: the row keeps the one it has.
    source.facts.kind = scryer_application::MediaFileSourceKind::KeptTranscode;
    let again = store
        .claim_import_destination(
            &InsertMediaFileInput {
                produced_from: Some(source),
                original_file_path: Some(STAGED.to_string()),
                ..input("synthetic.encode")
            },
            &MediaFileAssociations::default(),
            None,
        )
        .await
        .expect("reclaimed");
    assert_eq!(again.media_file_id, claimed.media_file_id);
    let row = store
        .get_media_file_by_id(&claimed.media_file_id)
        .await
        .expect("read")
        .expect("claimed row");
    assert_eq!(
        row.source.as_deref().map(|facts| facts.kind),
        Some(scryer_application::MediaFileSourceKind::Transcode)
    );
}

/// A transcode kept beside its original reads whether that original is
/// still one of the title's files, with the row itself.
#[tokio::test]
async fn a_kept_transcode_reads_whether_its_original_was_replaced() {
    let (_services, store) = services().await;
    let original_id = store
        .insert_media_file(&input("synthetic.original"))
        .await
        .expect("original");
    let original = store
        .get_media_file_by_id(&original_id)
        .await
        .expect("read")
        .expect("original row");
    let mut source =
        scryer_application::MediaFileSource::external_encode_of(&original, chrono::Utc::now());
    source.media_file_id = String::new();
    source.facts.kind = scryer_application::MediaFileSourceKind::KeptTranscode;
    let kept = store
        .claim_import_destination(
            &InsertMediaFileInput {
                produced_from: Some(source),
                size_bytes: 400,
                ..input("synthetic.original.enc")
            },
            &MediaFileAssociations::default(),
            None,
        )
        .await
        .expect("claimed")
        .media_file_id;
    let replaced = |files: Vec<scryer_application::TitleMediaFile>| {
        files
            .into_iter()
            .find(|file| file.id == kept)
            .and_then(|file| file.source)
            .map(|facts| facts.original_replaced)
    };
    let listed = store.list_media_files_for_title(MOVIE).await.expect("list");
    assert_eq!(replaced(listed), Some(false), "the original is still there");

    // The original is upgraded: its row goes and a larger file comes.
    store
        .delete_media_file(&original_id)
        .await
        .expect("original removed");
    store
        .insert_media_file(&InsertMediaFileInput {
            size_bytes: 2_000,
            ..input("synthetic.upgrade")
        })
        .await
        .expect("upgrade");
    let listed = store.list_media_files_for_title(MOVIE).await.expect("list");
    assert_eq!(replaced(listed), Some(true));
    let read = store
        .get_media_file_by_id(&kept)
        .await
        .expect("read")
        .expect("kept row");
    assert!(read.source.expect("source").original_replaced);
}
