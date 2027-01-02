//! GraphQL surface for root-move location operations (US2):
//! `locationOperationPreview`, `startLocationOperation`,
//! `cancelLocationOperation`, `resumeLocationOperation`, and `locationOperation`.

use super::*;
// The operation store is reached through its port here so a test can seed a
// queued operation without racing the runner that a real start spawns.
use scryer_application::LocationOperationRepository;
use scryer_application::location::classify::TitleLocationClass;
use scryer_application::location::model::{
    LocationExecutionMode, LocationOperation, LocationOperationCounters, LocationOperationState,
    LocationOperationType, TitleCheckpoint, TitleCheckpointPlacement, TitleCheckpointState,
    VerificationDepth,
};
use scryer_application::location::root_move::{
    RootMoveExecutionPlan, RootMoveFileExecution, RootMoveTitleExecution,
};
use scryer_infrastructure_library::media::libraries::location_operation_store::LocationOperationStore;

const PREVIEW_QUERY: &str = r#"
    query Preview($input: LocationOperationPreviewInput!) {
      locationOperationPreview(input: $input) {
        planFingerprint
        operationType
        mode
        sourceLibraryId
        destinationLibraryId
        sourceRootId
        destinationRootId
        selection
        blocksStart
        warnings
        counts {
          itemsTotal
          titlesTotal
          filesTotal
          bytesTotal
          byKind { kind count }
        }
        sections {
          kind
          itemsTotal
          bytesTotal
          complete
          items { kind titleId sourcePath destinationPath sizeBytes sameVolume reasonCode detail }
        }
        classification {
          titlesTotal
          blocksStart
          groups {
            class
            count
            titles {
              titleId
              class
              sourceLibraryId
              sourceRootId
              sourceFolderPath
              destinationLibraryId
              destinationRootId
              reasonCode
              reason
              blocksStart
              destinationIdentityMatch
              mergeTargetTitleId
              mergeTargetTitleName
              sameNamedDestinationTitleId
              sameNamedDestinationTitleName
              ambiguousDestinationTitleIds
              ambiguousDestinationCandidates { titleId titleName sharedIdentities }
            }
          }
        }
        freeSpace {
          destinationRequiredBytes
          destinationTotalRequiredBytes
          sameVolumeMove
          recyclingAvailable
          probed
          sufficient
        }
        verification { depth files bytes applies }
        confirmation { requirement typedPhrase typedPrompt }
        merges {
          sourceTitleId
          destinationTitleId
          destinationTitleName
          sourceLibraryId
          destinationLibraryId
          blocked
          blockedRecords { table reason sourceId detail }
          mediaFilesRepointed
          roleChanges {
            fileId
            sourceEpisodeId
            destinationEpisodeId
            previousRole
            newRole
            reason
            detail
            episodeLabel
            fileName
          }
          roleDemotions
          historyRowsCarried
          sourceRecordsDropped
        }
      }
    }
"#;

const START_MUTATION: &str = r#"
    mutation Start($input: StartLocationOperationInput!) {
      startLocationOperation(input: $input) {
        planFingerprint
        operation {
          id
          operationType
          mode
          state
          sourceLibraryId
          destinationRootId
          planFingerprint
          verificationDepth
          verificationFallbackCount
          counters { titlesTotal filesTotal bytesTotal }
          titleCheckpoints { titleId state }
        }
      }
    }
"#;

const OPERATION_QUERY: &str = r#"
    query Operation($id: ID!) {
      locationOperation(id: $id) {
        id
        operationType
        mode
        state
        sourceLibraryId
        destinationLibraryId
        sourceRootId
        destinationRootId
        planFingerprint
        reasonCode
        verificationDepth
        verificationFallbackCount
        cancelRequested
        detail
        counters { titlesTotal filesTotal bytesTotal titlesProcessed }
        titleCheckpoints {
          titleId
          sequence
          state
          classification
          sourceFolderPath
          destinationFolderPath
          mergedIntoTitleId
          mergedIntoTitleName
        }
      }
    }
"#;

const ASSETS_QUERY: &str = r#"
    query OperationAssets($id: ID!) {
      locationOperationAssets(id: $id) {
        operationId
        renamesTotal
        renamesDone
        dedupsTotal
        dedupsDone
        titles {
          titleId
          titleName
          sequence
          settled
          checkpointState
          renames {
            sourcePath
            sourceName
            destinationPath
            destinationName
            provenanceLabel
            mediaFileId
            sizeBytes
            done
          }
          dedups {
            sourcePath
            sourceName
            survivingPath
            survivingName
            done
          }
        }
      }
    }
"#;

const CANCEL_MUTATION: &str = r#"
    mutation Cancel($id: ID!) {
      cancelLocationOperation(id: $id) { id cancelRequested }
    }
"#;

const RESUME_MUTATION: &str = r#"
    mutation Resume($id: ID!) {
      resumeLocationOperation(id: $id) { id resumed detail }
    }
"#;

/// Two roots on the movie library, the first of them the default, so a
/// same-library root move has somewhere to move from and to.
async fn configure_two_movie_roots(
    ctx: &TestContext,
    first: &std::path::Path,
    second: &std::path::Path,
) -> (String, String) {
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let library = ctx
        .libraries
        .get_by_id(&library_id)
        .await
        .expect("lookup default movie library")
        .expect("default movie library exists");
    let updated = ctx
        .libraries
        .update(
            &library_id,
            library.name,
            library.slug,
            vec![
                LibraryRootDraft {
                    id: None,
                    path: first.to_string_lossy().to_string(),
                    is_default: true,
                },
                LibraryRootDraft {
                    id: None,
                    path: second.to_string_lossy().to_string(),
                    is_default: false,
                },
            ],
        )
        .await
        .expect("configure two movie roots");
    let root_id_for = |path: &std::path::Path| {
        updated
            .roots
            .iter()
            .find(|root| root.path == path.to_string_lossy())
            .map(|root| root.id.clone())
            .expect("configured root should expose its id")
    };
    (root_id_for(first), root_id_for(second))
}

fn make_folder(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    let folder = root.join(name);
    std::fs::create_dir_all(&folder).expect("create folder");
    folder
}

fn write_media(folder: &std::path::Path, file_name: &str) -> std::path::PathBuf {
    let path = folder.join(file_name);
    std::fs::write(&path, vec![7_u8; 512]).expect("write media file");
    path
}

async fn seed_media_row(ctx: &TestContext, title_id: &str, path: &std::path::Path) {
    ctx.media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title_id.to_string(),
            file_path: path.to_string_lossy().to_string(),
            size_bytes: 512,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("seed media file");
}

/// A movie title that owns a folder on the current default root and has one
/// tracked file inside it: the shape a root move actually moves.
async fn movable_title(
    ctx: &TestContext,
    name: &str,
    folder: &std::path::Path,
    file_name: &str,
) -> Title {
    let title = create_catalog_title(ctx, name, MediaFacet::Movie, vec![], vec![], true).await;
    set_title_folder_path(ctx, &title.id, folder).await;
    let file = write_media(folder, file_name);
    seed_media_row(ctx, &title.id, &file).await;
    ctx.titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists")
}

async fn move_title_to_root(ctx: &TestContext, title_id: &str, root_id: &str) {
    ctx.titles
        .update_metadata(title_id, None, None, None, Some(root_id.to_string()))
        .await
        .expect("place title on root");
}

fn group<'a>(preview: &'a Value, class: &str) -> &'a Value {
    preview["classification"]["groups"]
        .as_array()
        .expect("classification groups")
        .iter()
        .find(|group| group["class"] == class)
        .unwrap_or_else(|| panic!("class {class} should have a group: {preview}"))
}

/// Seeds one queued operation directly, so cancel and resume can be asserted
/// without racing the background runner a real start spawns.
pub(super) async fn seed_queued_operation(
    ctx: &TestContext,
    library_id: &str,
    root_id: &str,
) -> String {
    let store = LocationOperationStore::new(ctx.db.datastore());
    let now = chrono::Utc::now();
    let operation = LocationOperation {
        id: Id::new().0,
        operation_type: LocationOperationType::RootMove,
        mode: LocationExecutionMode::MoveWithScryer,
        state: LocationOperationState::Queued,
        initiated_by_user_id: None,
        source_library_id: Some(library_id.to_string()),
        destination_library_id: Some(library_id.to_string()),
        source_root_id: Some(root_id.to_string()),
        destination_root_id: Some(root_id.to_string()),
        plan_fingerprint: "seeded-fingerprint".to_string(),
        verification_depth: VerificationDepth::Full,
        verification_fallback_count: 0,
        counters: LocationOperationCounters {
            titles_total: 1,
            files_total: 1,
            bytes_total: 512,
            ..LocationOperationCounters::default()
        },
        detail: None,
        reason_code: None,
        job_run_id: None,
        workflow_operation_id: None,
        cancel_requested: false,
        cancel_requested_at: None,
        confirmed_at: Some(now),
        started_at: None,
        created_at: now,
        updated_at: now,
        completed_at: None,
    };
    store
        .create_location_operation(&operation, None)
        .await
        .expect("seed location operation");
    operation.id
}

/// One planned title carrying a collision rename and a proven duplicate, in the
/// serialized shape a confirmed operation stores.
fn planned_collision_title(
    title_id: &str,
    title_name: &str,
    sequence: i64,
    library_id: &str,
    root_id: &str,
) -> RootMoveTitleExecution {
    RootMoveTitleExecution {
        title_id: title_id.to_string(),
        title_name: title_name.to_string(),
        sequence,
        class: TitleLocationClass::RootMove,
        source_library_id: library_id.to_string(),
        source_root_id: root_id.to_string(),
        source_folder_path: Some(format!("/source/{title_name}")),
        destination_library_id: library_id.to_string(),
        destination_root_id: root_id.to_string(),
        destination_folder_path: Some(format!("/destination/{title_name}")),
        destination_root_path: Some("/destination".to_string()),
        source_root_path: Some("/source".to_string()),
        same_volume: Some(false),
        files: vec![RootMoveFileExecution {
            media_file_id: Some(format!("media-{title_id}")),
            source_path: format!("/source/{title_name}/{title_name}.mkv"),
            destination_path: format!(
                "/destination/{title_name}/{title_name} (from Movies 4K).mkv"
            ),
            size_bytes: 4_096,
            source_content: None,
        }],
        deduplicated_sources: vec![format!("/source/{title_name}/{title_name}.nfo")],
        renamed_destinations: vec![format!(
            "/destination/{title_name}/{title_name} (from Movies 4K).mkv"
        )],
        prune_directories: Vec::new(),
        warnings: Vec::new(),
        converted_facet: None,
        dropped_tag_prefixes: Vec::new(),
        merge_target_title_id: None,
    }
}

/// Seeds an operation whose stored plan carries collisions, plus the checkpoint
/// states that decide which of them already happened.
async fn seed_operation_with_collision_plan(
    ctx: &TestContext,
    library_id: &str,
    root_id: &str,
    checkpoint_states: &[(&str, i64, TitleCheckpointState)],
) -> String {
    let store = LocationOperationStore::new(ctx.db.datastore());
    let operation_id = seed_queued_operation(ctx, library_id, root_id).await;
    let plan = RootMoveExecutionPlan {
        titles: vec![
            planned_collision_title("title-settled", "Settled", 1, library_id, root_id),
            planned_collision_title("title-canceled", "Canceled", 2, library_id, root_id),
        ],
        ..RootMoveExecutionPlan::default()
    };
    // `create_location_operation` is the only writer of the plan column, so the
    // seeded row is replaced with one carrying the plan JSON a confirmed start
    // would have stored.
    let mut operation = store
        .get_location_operation(&operation_id)
        .await
        .expect("read seeded operation")
        .expect("seeded operation exists");
    operation.id = Id::new().0;
    let plan_json = serde_json::to_string(&plan).expect("serialize plan");
    store
        .create_location_operation(&operation, Some(&plan_json))
        .await
        .expect("seed operation with plan");

    let now = chrono::Utc::now();
    for (title_id, sequence, state) in checkpoint_states {
        store
            .upsert_location_title_checkpoint(&TitleCheckpoint {
                operation_id: operation.id.clone(),
                title_id: (*title_id).to_string(),
                sequence: *sequence,
                state: *state,
                classification: None,
                placement: TitleCheckpointPlacement::default(),
                files_total: 1,
                files_verified: 1,
                bytes_total: 4_096,
                bytes_verified: 4_096,
                detail: None,
                reason_code: None,
                started_at: Some(now),
                updated_at: now,
                completed_at: None,
            })
            .await
            .expect("seed title checkpoint");
    }
    operation.id
}

#[tokio::test]
async fn graphql_location_operation_preview_classifies_a_mixed_selection() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (_source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    // One title that actually moves.
    let moving_folder = make_folder(first_root.path(), "Moving Movie (2024)");
    let moving = movable_title(&ctx, "Moving Movie", &moving_folder, "Moving.2024.mkv").await;

    // One title already sitting on the destination root: a no-op.
    let settled_folder = make_folder(second_root.path(), "Settled Movie (2023)");
    let settled = movable_title(&ctx, "Settled Movie", &settled_folder, "Settled.2023.mkv").await;
    move_title_to_root(&ctx, &settled.id, &destination_root_id).await;

    // One monitored title with no tracked files: the catalog-only fast path.
    let fileless = create_catalog_title(
        &ctx,
        "Fileless Movie",
        MediaFacet::Movie,
        vec![],
        vec![],
        true,
    )
    .await;

    let body = gql(
        &ctx,
        PREVIEW_QUERY,
        json!({ "input": {
            "titleIds": [moving.id, settled.id, fileless.id],
            "destination": { "rootId": destination_root_id }
        }}),
    )
    .await;
    assert_no_errors(&body);

    let preview = &body["data"]["locationOperationPreview"];
    assert_eq!(preview["operationType"], "ROOT_MOVE");
    assert_eq!(preview["sourceLibraryId"], library_id);
    assert_eq!(preview["destinationLibraryId"], library_id);
    assert_eq!(preview["destinationRootId"], destination_root_id);
    assert!(
        preview["planFingerprint"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "a preview always carries the fingerprint its confirmation is checked against: {preview}"
    );
    // The selection spans two roots, so the plan claims neither as its source.
    assert!(preview["sourceRootId"].is_null());

    // FR-015: every selected title is classified exactly once, and all six
    // groups are present whether or not the selection populated them.
    assert_eq!(preview["classification"]["titlesTotal"], 3);
    assert_eq!(preview["classification"]["blocksStart"], false);
    assert_eq!(preview["blocksStart"], false);
    assert_eq!(
        preview["classification"]["groups"]
            .as_array()
            .expect("groups")
            .len(),
        6
    );
    let root_move = group(preview, "ROOT_MOVE");
    assert_eq!(root_move["count"], 1);
    assert_eq!(root_move["titles"][0]["titleId"], moving.id);
    assert_eq!(
        root_move["titles"][0]["destinationRootId"],
        destination_root_id
    );
    assert_eq!(root_move["titles"][0]["blocksStart"], false);

    let no_op = group(preview, "NO_OP");
    assert_eq!(no_op["count"], 1);
    assert_eq!(no_op["titles"][0]["titleId"], settled.id);
    assert_eq!(no_op["titles"][0]["reasonCode"], "already_at_destination");

    let catalog_only = group(preview, "CATALOG_ONLY");
    assert_eq!(catalog_only["count"], 1);
    assert_eq!(catalog_only["titles"][0]["titleId"], fileless.id);
    assert_eq!(catalog_only["titles"][0]["reasonCode"], "no_tracked_files");

    // FR-012 / US2.1: every classified title states where it lives now, not
    // only where it would go — including the no-op and the fileless
    // catalog-only title, neither of which contributes a plan item to read a
    // source path off.
    assert_eq!(root_move["titles"][0]["sourceLibraryId"], library_id);
    assert_eq!(
        root_move["titles"][0]["sourceFolderPath"],
        moving_folder.to_string_lossy().to_string()
    );
    assert_eq!(no_op["titles"][0]["sourceRootId"], destination_root_id);
    assert_eq!(
        no_op["titles"][0]["sourceFolderPath"],
        settled_folder.to_string_lossy().to_string()
    );
    // A title with no files owns no folder, so the current folder is null
    // rather than invented.
    assert!(
        catalog_only["titles"][0]["sourceFolderPath"].is_null(),
        "a fileless title has no current folder: {catalog_only}"
    );

    for empty in ["CROSS_LIBRARY_TRANSFER", "INCOMPATIBLE", "NEEDS_RESOLUTION"] {
        let group = group(preview, empty);
        assert_eq!(group["count"], 0, "{empty} should be empty: {preview}");
        assert_eq!(group["titles"], json!([]));
    }

    // FR-080: the plan states its sections with complete counts, the space it
    // needs, and the verification depth that will apply.
    let destination_prefix = second_root.path().to_string_lossy().to_string();
    let move_section = preview["sections"]
        .as_array()
        .expect("plan sections")
        .iter()
        .find(|section| section["kind"] == "MOVE")
        .expect("the moving title contributes a move section");
    assert_eq!(move_section["complete"], true);
    assert!(
        move_section["items"]
            .as_array()
            .expect("move items")
            .iter()
            .any(|item| item["titleId"] == moving.id.as_str()
                && item["destinationPath"]
                    .as_str()
                    .is_some_and(|path| path.starts_with(destination_prefix.as_str()))),
        "the moving title's destination is calculated under the destination root: {move_section}"
    );
    assert!(preview["counts"]["filesTotal"].as_i64().unwrap_or(0) >= 1);
    assert!(
        preview["counts"]["byKind"]
            .as_array()
            .expect("per-kind counts")
            .len()
            == 10
    );
    // FR-043: the depth is stated before anything moves, and the statement says
    // how much it covers. A same-volume rename copies nothing, so the depth
    // applies to no files (FR-032); the statement stays consistent either way.
    assert_eq!(preview["verification"]["depth"], "QUICK");
    let verified_files = preview["verification"]["files"]
        .as_i64()
        .expect("verification file count");
    assert_eq!(preview["verification"]["applies"], verified_files > 0);
    // A title-scoped root move is not root-wide, so a simple confirmation is enough.
    assert_eq!(preview["confirmation"]["requirement"], "SIMPLE");
    assert!(preview["confirmation"]["typedPhrase"].is_null());
    assert_eq!(preview["freeSpace"]["probed"], true);
}

#[tokio::test]
async fn graphql_start_location_operation_refuses_a_stale_fingerprint() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (_source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;

    let folder = make_folder(first_root.path(), "Stale Confirm (2024)");
    let title = movable_title(&ctx, "Stale Confirm", &folder, "Stale.2024.mkv").await;

    let before = std::fs::read_dir(second_root.path())
        .expect("read destination root")
        .count();

    let body = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "titleIds": [title.id],
            "destination": { "rootId": destination_root_id },
            "planFingerprint": "a-fingerprint-from-some-other-plan"
        }}),
    )
    .await;
    let (message, code) = first_graphql_error_message_and_code(&body);
    assert!(
        message.contains("no longer matches"),
        "a stale confirmation should send the user back to a fresh preview, got {message}"
    );
    // FR-081: the refusal is machine-readable, so the client re-previews on
    // `stale_plan` without parsing the sentence it also shows.
    assert_eq!(code, "LOCATION_PLAN_REFUSED", "{body}");
    assert_eq!(
        body["errors"][0]["extensions"]["refusalCode"], "stale_plan",
        "{body}"
    );

    // FR-081: nothing was started, so nothing landed on the destination root.
    assert_eq!(
        std::fs::read_dir(second_root.path())
            .expect("read destination root")
            .count(),
        before
    );
}

/// FR-080 now gates the start: a destination the preview measured as too small
/// refuses the confirmation. The half that has to keep working is this one — a
/// same-volume move is a rename, needs no destination space at all, and must
/// not be refused however large the content is.
///
/// The refusing half is not reachable from here: making
/// `FreeSpaceEstimate::sufficient()` answer `false` needs a source and a
/// destination on genuinely different volumes, which a temp-directory fixture
/// cannot stage. That decision is covered where it is made, in
/// `location::preview`'s confirmation tests.
#[tokio::test]
async fn graphql_a_same_volume_move_is_never_refused_for_space() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (_source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;

    let folder = make_folder(first_root.path(), "Enormous Movie (2024)");
    let title = movable_title(&ctx, "Enormous Movie", &folder, "Enormous.2024.mkv").await;

    // A sparse file: the plan reads its logical length, so this is 8 TiB of
    // planned content without a byte written. 8 TiB stays inside ext4's
    // per-file ceiling, so the fixture behaves the same on every filesystem CI
    // runs on.
    std::fs::OpenOptions::new()
        .write(true)
        .open(folder.join("Enormous.2024.mkv"))
        .expect("open the fixture file")
        .set_len(8 * 1024 * 1024 * 1024 * 1024)
        .expect("grow the fixture file sparsely");

    let preview = gql(
        &ctx,
        PREVIEW_QUERY,
        json!({ "input": {
            "titleIds": [title.id],
            "destination": { "rootId": destination_root_id }
        }}),
    )
    .await;
    assert_no_errors(&preview);
    let previewed = &preview["data"]["locationOperationPreview"];
    assert_eq!(previewed["counts"]["bytesTotal"], 8_796_093_022_208_i64);
    assert_eq!(previewed["freeSpace"]["probed"], true);
    assert_eq!(previewed["freeSpace"]["sameVolumeMove"], true);
    assert_eq!(previewed["freeSpace"]["destinationTotalRequiredBytes"], 0);
    assert_eq!(
        previewed["freeSpace"]["sufficient"], true,
        "a rename needs no destination space, whatever it is renaming: {previewed}"
    );

    let fingerprint = previewed["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();
    let body = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "titleIds": [title.id],
            "destination": { "rootId": destination_root_id },
            "planFingerprint": fingerprint
        }}),
    )
    .await;
    assert_no_errors(&body);
}

#[tokio::test]
async fn graphql_start_location_operation_accepts_the_previewed_plan() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let folder = make_folder(first_root.path(), "Accepted Move (2024)");
    let title = movable_title(&ctx, "Accepted Move", &folder, "Accepted.2024.mkv").await;

    let preview = gql(
        &ctx,
        PREVIEW_QUERY,
        json!({ "input": {
            "titleIds": [title.id],
            "destination": { "rootId": destination_root_id }
        }}),
    )
    .await;
    assert_no_errors(&preview);
    let fingerprint = preview["data"]["locationOperationPreview"]["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();

    let body = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "titleIds": [title.id],
            "destination": { "rootId": destination_root_id },
            "planFingerprint": fingerprint
        }}),
    )
    .await;
    assert_no_errors(&body);

    let payload = &body["data"]["startLocationOperation"];
    assert_eq!(payload["planFingerprint"], fingerprint);
    let operation = &payload["operation"];
    let operation_id = operation["id"].as_str().expect("operation id").to_string();
    assert!(!operation_id.is_empty());
    assert_eq!(operation["operationType"], "ROOT_MOVE");
    assert_eq!(operation["mode"], "MOVE_WITH_SCRYER");
    assert_eq!(operation["sourceLibraryId"], library_id);
    assert_eq!(operation["destinationRootId"], destination_root_id);
    assert_eq!(operation["planFingerprint"], fingerprint);
    // No saved preference: the operation records the configured default depth.
    assert_eq!(operation["verificationDepth"], "QUICK");
    assert_eq!(operation["verificationFallbackCount"], 0);
    assert_eq!(operation["counters"]["titlesTotal"], 1);
    assert_eq!(operation["counters"]["filesTotal"], 1);

    // FR-030: the caller gets an identifier and watches the operation; the same
    // row reads back through the query the client polls.
    let read_back = gql(&ctx, OPERATION_QUERY, json!({ "id": operation_id })).await;
    assert_no_errors(&read_back);
    let row = &read_back["data"]["locationOperation"];
    assert_eq!(row["id"], operation_id);
    assert_eq!(row["operationType"], "ROOT_MOVE");
    assert_eq!(row["planFingerprint"], fingerprint);
    assert_eq!(row["sourceRootId"], source_root_id);
    assert_eq!(row["destinationRootId"], destination_root_id);
    assert_eq!(row["cancelRequested"], false);
    assert!(row["titleCheckpoints"].is_array());
}

/// FR-091 (US8.1/US8.4): the operation detail can name every file the plan
/// renamed and deduplicated, and says which of them actually happened. A title
/// that never settled keeps its entries listed as intent, so a canceled run
/// neither hides its planned collisions nor claims it performed them.
#[tokio::test]
async fn graphql_location_operation_assets_split_settled_work_from_planned_work() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (root_id, _destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let operation_id = seed_operation_with_collision_plan(
        &ctx,
        &library_id,
        &root_id,
        &[
            (
                "title-settled",
                1,
                TitleCheckpointState::CompletedWithWarnings,
            ),
            ("title-canceled", 2, TitleCheckpointState::Pending),
        ],
    )
    .await;

    let body = gql(&ctx, ASSETS_QUERY, json!({ "id": operation_id })).await;
    assert_no_errors(&body);
    let listing = &body["data"]["locationOperationAssets"];
    assert_eq!(listing["operationId"], operation_id);
    assert_eq!(listing["renamesTotal"], 2);
    assert_eq!(listing["renamesDone"], 1);
    assert_eq!(listing["dedupsTotal"], 2);
    assert_eq!(listing["dedupsDone"], 1);

    let titles = listing["titles"].as_array().expect("titles");
    assert_eq!(titles.len(), 2, "both titles carry collisions: {listing}");

    // The settled title states what happened, with the file names on both sides
    // and the source library the collision suffix names.
    let settled = &titles[0];
    assert_eq!(settled["titleId"], "title-settled");
    assert_eq!(settled["titleName"], "Settled");
    assert_eq!(settled["settled"], true);
    assert_eq!(settled["checkpointState"], "COMPLETED_WITH_WARNINGS");
    let rename = &settled["renames"][0];
    assert_eq!(rename["sourceName"], "Settled.mkv");
    assert_eq!(rename["destinationName"], "Settled (from Movies 4K).mkv");
    assert_eq!(rename["provenanceLabel"], "Movies 4K");
    assert_eq!(rename["mediaFileId"], "media-title-settled");
    assert_eq!(rename["sizeBytes"], 4_096);
    assert_eq!(rename["done"], true);
    let dedup = &settled["dedups"][0];
    assert_eq!(dedup["sourcePath"], "/source/Settled/Settled.nfo");
    assert_eq!(dedup["survivingPath"], "/destination/Settled/Settled.nfo");
    assert_eq!(dedup["survivingName"], "Settled.nfo");
    assert_eq!(dedup["done"], true);

    // The title that never settled carries the same plan facts as intent.
    let pending = &titles[1];
    assert_eq!(pending["titleId"], "title-canceled");
    assert_eq!(pending["settled"], false);
    assert_eq!(pending["checkpointState"], "PENDING");
    assert_eq!(pending["renames"][0]["done"], false);
    assert_eq!(pending["dedups"][0]["done"], false);

    // FR-083 governs this read the same way it governs the operation row.
    let assets_query =
        format!(r#"query {{ locationOperationAssets(id: "{operation_id}") {{ operationId }} }}"#);
    let denied = schema_exec(&ctx, &assets_query, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "locationOperationAssets");

    // An unknown operation is absent, not an error.
    let missing = gql(&ctx, ASSETS_QUERY, json!({ "id": "no-such-operation" })).await;
    assert_no_errors(&missing);
    assert!(missing["data"]["locationOperationAssets"].is_null());

    // An operation stored without a plan lists nothing rather than failing.
    let planless = seed_queued_operation(&ctx, &library_id, &root_id).await;
    let empty = gql(&ctx, ASSETS_QUERY, json!({ "id": planless })).await;
    assert_no_errors(&empty);
    let empty_listing = &empty["data"]["locationOperationAssets"];
    assert_eq!(empty_listing["renamesTotal"], 0);
    assert_eq!(empty_listing["dedupsTotal"], 0);
    assert!(
        empty_listing["titles"]
            .as_array()
            .expect("titles")
            .is_empty()
    );
}

#[tokio::test]
async fn graphql_transfer_snapshots_are_bounded_versioned_and_permission_scoped() {
    use scryer_application::location::live::TransferTitle;
    let ctx = TestContext::new().await;
    let root = tempfile::tempdir().unwrap();
    let root_id = configure_default_library_root(&ctx, MediaFacet::Movie, root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let operation_id = seed_queued_operation(&ctx, &library_id, &root_id).await;
    let store = LocationOperationStore::new(ctx.db.datastore());
    for sequence in 0..51 {
        store
            .upsert_transfer_title(
                &operation_id,
                &TransferTitle {
                    title_id: format!("title-{sequence}"),
                    name: format!("Title {sequence}"),
                    sequence,
                    state: if sequence == 50 {
                        TitleCheckpointState::Blocked
                    } else {
                        TitleCheckpointState::Pending
                    },
                    files_total: 1,
                    files_done: 0,
                    bytes_total: 100,
                    copy_bytes: 0,
                    verification_bytes: 0,
                    current_file: None,
                    copying: 0,
                    verifying: 0,
                    recording: 0,
                    detail: (sequence == 50).then(|| "destination conflict".into()),
                    refusal: None,
                },
            )
            .await
            .unwrap();
    }
    store
        .mark_transfer_titles_initialized(&operation_id)
        .await
        .unwrap();
    let query = r#"query($id: ID!) {
        locationTransferSummary(id: $id) { generation revision progressBasisPoints etaSeconds totalCount titles { titleId } }
        locationTransferPage(id: $id, offset: 0) { generation revision totalCount hasMore titles { titleId state hasException } }
        locationTransferTitleDetail(id: $id, titleId: "title-50")
        locationTransferTitleOutcome(id: $id, titleId: "title-50") { detail refusalReason refusalFacts }
    }"#;
    let body = gql(&ctx, query, json!({"id": operation_id})).await;
    assert_no_errors(&body);
    let summary = &body["data"]["locationTransferSummary"];
    let page = &body["data"]["locationTransferPage"];
    assert_eq!(summary["totalCount"], 51);
    assert!(summary["titles"].as_array().unwrap().is_empty());
    assert_eq!(page["titles"].as_array().unwrap().len(), 50);
    // Queued titles sort ahead of finished ones, so the blocked title waits
    // on the next page behind the fifty pending ones.
    assert_eq!(page["titles"][0]["titleId"], "title-0");
    assert_eq!(page["titles"][0]["hasException"], false);
    assert!(
        page["titles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|title| title["titleId"] != "title-50")
    );
    assert_eq!(page["hasMore"], true);
    let next = gql(
        &ctx,
        r#"query($id: ID!) { locationTransferPage(id: $id, offset: 50) { titles { titleId hasException } } }"#,
        json!({"id": operation_id}),
    )
    .await;
    assert_no_errors(&next);
    let next_titles = &next["data"]["locationTransferPage"]["titles"];
    assert_eq!(next_titles.as_array().unwrap().len(), 1);
    assert_eq!(next_titles[0]["titleId"], "title-50");
    assert_eq!(next_titles[0]["hasException"], true);
    assert_eq!(page["generation"], summary["generation"]);
    assert!(summary["etaSeconds"].is_null());
    assert_eq!(
        body["data"]["locationTransferTitleDetail"],
        "destination conflict"
    );
    // A row without a coded failure has its detail and no refusal.
    let outcome = &body["data"]["locationTransferTitleOutcome"];
    assert_eq!(outcome["detail"], "destination conflict");
    assert!(outcome["refusalReason"].is_null());
    assert!(outcome["refusalFacts"].is_null());
    let denied = schema_exec(
        &ctx,
        &format!(
            r#"query {{ locationTransferTitleOutcome(id: "{operation_id}", titleId: "title-50") {{ detail }} }}"#
        ),
        Some(location_outsider()),
    )
    .await;
    assert_graphql_field_denied(&denied, "locationTransferTitleOutcome");
    let denied = schema_exec(
        &ctx,
        &format!(r#"query {{ locationTransferSummary(id: "{operation_id}") {{ revision }} }}"#),
        Some(location_outsider()),
    )
    .await;
    assert_graphql_field_denied(&denied, "locationTransferSummary");
    // A read never advances the revision: two identical reads version the same.
    let again = gql(&ctx, query, json!({"id": operation_id})).await;
    assert_no_errors(&again);
    assert_eq!(
        again["data"]["locationTransferSummary"]["revision"],
        summary["revision"]
    );
    // A change to the operation does, and the next read carries it.
    let canceled = gql(&ctx, CANCEL_MUTATION, json!({ "id": operation_id })).await;
    assert_no_errors(&canceled);
    let next = gql(&ctx, query, json!({"id": operation_id})).await;
    assert_no_errors(&next);
    assert!(
        next["data"]["locationTransferSummary"]["revision"]
            .as_i64()
            .unwrap()
            > summary["revision"].as_i64().unwrap()
    );
}

#[tokio::test]
async fn graphql_transfer_title_outcome_carries_the_failure_code_and_facts() {
    use scryer_application::location::live::{TitleRefusal, TitleRefusalFact, TransferTitle};
    let ctx = TestContext::new().await;
    let root = tempfile::tempdir().unwrap();
    let root_id = configure_default_library_root(&ctx, MediaFacet::Movie, root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let operation_id = seed_queued_operation(&ctx, &library_id, &root_id).await;
    let store = LocationOperationStore::new(ctx.db.datastore());
    let left_behind = "/synthetic/library/Synthetic Title/Synthetic.mkv";
    store
        .upsert_transfer_title(
            &operation_id,
            &TransferTitle {
                title_id: "title-failed".into(),
                name: "Synthetic Title".into(),
                sequence: 0,
                state: TitleCheckpointState::Failed,
                files_total: 1,
                files_done: 0,
                bytes_total: 100,
                copy_bytes: 0,
                verification_bytes: 0,
                current_file: None,
                copying: 0,
                verifying: 0,
                recording: 0,
                detail: Some("synthetic link could not be proven".into()),
                refusal: Some(TitleRefusal {
                    reason: "LOCATION_UNPROVEN_LINK_NOT_REMOVED".into(),
                    facts: [
                        (
                            "leftBehindPath".to_owned(),
                            TitleRefusalFact::Text(left_behind.into()),
                        ),
                        (
                            "syntheticList".to_owned(),
                            TitleRefusalFact::List(vec!["a".into(), "b".into()]),
                        ),
                    ]
                    .into_iter()
                    .collect(),
                }),
            },
        )
        .await
        .unwrap();
    store
        .mark_transfer_titles_initialized(&operation_id)
        .await
        .unwrap();
    let query = r#"query($id: ID!, $titleId: ID!) {
        locationTransferTitleOutcome(id: $id, titleId: $titleId) { detail refusalReason refusalFacts }
    }"#;
    let body = gql(
        &ctx,
        query,
        json!({ "id": operation_id, "titleId": "title-failed" }),
    )
    .await;
    assert_no_errors(&body);
    let outcome = &body["data"]["locationTransferTitleOutcome"];
    assert_eq!(outcome["detail"], "synthetic link could not be proven");
    assert_eq!(
        outcome["refusalReason"],
        "LOCATION_UNPROVEN_LINK_NOT_REMOVED"
    );
    assert_eq!(
        outcome["refusalFacts"],
        json!({ "leftBehindPath": left_behind, "syntheticList": ["a", "b"] }),
        "facts are served verbatim, in the error-extension shape"
    );
    // A title the operation has no row for is absent, not an error.
    let missing = gql(
        &ctx,
        query,
        json!({ "id": operation_id, "titleId": "no-such-title" }),
    )
    .await;
    assert_no_errors(&missing);
    assert!(missing["data"]["locationTransferTitleOutcome"].is_null());
}

#[tokio::test]
async fn graphql_location_operation_cancel_and_resume_report_what_they_did() {
    let ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let root_id = configure_default_library_root(&ctx, MediaFacet::Movie, media_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let operation_id = seed_queued_operation(&ctx, &library_id, &root_id).await;

    // Queued work cancels immediately, before a filesystem task starts.
    let canceled = gql(&ctx, CANCEL_MUTATION, json!({ "id": operation_id })).await;
    assert_no_errors(&canceled);
    assert_eq!(
        canceled["data"]["cancelLocationOperation"]["id"],
        operation_id
    );
    assert_eq!(
        canceled["data"]["cancelLocationOperation"]["cancelRequested"],
        true
    );

    let row = gql(&ctx, OPERATION_QUERY, json!({ "id": operation_id })).await;
    assert_no_errors(&row);
    assert_eq!(row["data"]["locationOperation"]["cancelRequested"], true);
    assert_eq!(row["data"]["locationOperation"]["state"], "CANCELED");
    assert_eq!(
        row["data"]["locationOperation"]["reasonCode"], "canceled",
        "a cancel before the runner started names its reason like one during a run"
    );

    // A canceled operation is retryable through the same mutation, so being
    // canceled is not what refuses it. FR-033: one stored without its plan
    // cannot be picked back up, and says so rather than restarting from the
    // beginning — and the refusal leaves the row exactly as it was.
    let resumed = gql(&ctx, RESUME_MUTATION, json!({ "id": operation_id })).await;
    assert_no_errors(&resumed);
    assert_eq!(resumed["data"]["resumeLocationOperation"]["resumed"], false);
    assert!(
        resumed["data"]["resumeLocationOperation"]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("without its plan")),
        "an unresumable operation should explain itself: {resumed}"
    );
    let still_canceled = gql(&ctx, OPERATION_QUERY, json!({ "id": operation_id })).await;
    assert_no_errors(&still_canceled);
    assert_eq!(
        still_canceled["data"]["locationOperation"]["state"],
        "CANCELED"
    );

    // An unknown operation is simply absent, not an error.
    let missing = gql(&ctx, OPERATION_QUERY, json!({ "id": "no-such-operation" })).await;
    assert_no_errors(&missing);
    assert!(missing["data"]["locationOperation"].is_null());
}

#[tokio::test]
async fn graphql_location_operation_surface_requires_library_management_permission() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let folder = make_folder(first_root.path(), "Guarded Move (2024)");
    let title = movable_title(&ctx, "Guarded Move", &folder, "Guarded.2024.mkv").await;
    let operation_id = seed_queued_operation(&ctx, &library_id, &source_root_id).await;

    let preview_query = format!(
        r#"query {{
            locationOperationPreview(input: {{
              titleIds: ["{}"],
              destination: {{ rootId: "{}" }}
            }}) {{ planFingerprint }}
        }}"#,
        title.id, destination_root_id
    );
    let denied = schema_exec(&ctx, &preview_query, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "locationOperationPreview");

    let start_mutation = format!(
        r#"mutation {{
            startLocationOperation(input: {{
              titleIds: ["{}"],
              destination: {{ rootId: "{}" }},
              planFingerprint: "irrelevant"
            }}) {{ planFingerprint }}
        }}"#,
        title.id, destination_root_id
    );
    let denied = schema_exec(&ctx, &start_mutation, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "startLocationOperation");

    // The root-scoped preview is one surface for both of FR-020's destinations,
    // and each of them plans against a library the outsider does not manage.
    for destination in [
        r#"destinationPath: "/somewhere/else""#.to_string(),
        format!(r#"destinationRootId: "{destination_root_id}""#),
    ] {
        let query = format!(
            r#"query {{
            locationRootScopePreview(input: {{
              libraryId: "{library_id}",
              rootId: "{source_root_id}",
              {destination}
            }}) {{ plan {{ planFingerprint }} }}
        }}"#
        );
        let denied = schema_exec(&ctx, &query, Some(location_outsider())).await;
        assert_graphql_field_denied(&denied, "locationRootScopePreview");
    }

    // FR-083 governs reading an operation too: it names both libraries.
    let operation_query =
        format!(r#"query {{ locationOperation(id: "{operation_id}") {{ id }} }}"#);
    let denied = schema_exec(&ctx, &operation_query, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "locationOperation");

    let cancel_mutation =
        format!(r#"mutation {{ cancelLocationOperation(id: "{operation_id}") {{ id }} }}"#);
    let denied = schema_exec(&ctx, &cancel_mutation, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "cancelLocationOperation");

    let resume_mutation =
        format!(r#"mutation {{ resumeLocationOperation(id: "{operation_id}") {{ id }} }}"#);
    let denied = schema_exec(&ctx, &resume_mutation, Some(location_outsider())).await;
    assert_graphql_field_denied(&denied, "resumeLocationOperation");

    // The refusals started nothing.
    assert_eq!(
        std::fs::read_dir(second_root.path())
            .expect("read destination root")
            .count(),
        0
    );
}

#[tokio::test]
async fn graphql_location_operation_preview_requires_permission_on_every_source_library() {
    let ctx = TestContext::new().await;
    let movie_root = tempfile::tempdir().expect("movie root tempdir");
    let series_root = tempfile::tempdir().expect("series root tempdir");
    let destination_root = tempfile::tempdir().expect("destination root tempdir");
    let (_movie_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, movie_root.path(), destination_root.path()).await;
    configure_default_library_root(&ctx, MediaFacet::Series, series_root.path()).await;
    let movie_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let folder = make_folder(movie_root.path(), "Permitted Movie (2024)");
    let permitted = movable_title(&ctx, "Permitted Movie", &folder, "Permitted.2024.mkv").await;
    let foreign = create_catalog_title(
        &ctx,
        "Foreign Series",
        MediaFacet::Series,
        vec![],
        vec![],
        true,
    )
    .await;

    // The destination library is granted; the second source library is not.
    let actor = manage_one_library_actor(&movie_library_id);
    let query = format!(
        r#"query {{
            locationOperationPreview(input: {{
              titleIds: ["{}", "{}"],
              destination: {{ libraryId: "{}", rootId: "{}" }}
            }}) {{ planFingerprint }}
        }}"#,
        permitted.id, foreign.id, movie_library_id, destination_root_id
    );
    let denied = schema_exec(&ctx, &query, Some(actor)).await;
    assert_graphql_field_denied(&denied, "locationOperationPreview");

    // The same actor may preview a selection confined to the library it manages.
    let permitted_query = format!(
        r#"query {{
            locationOperationPreview(input: {{
              titleIds: ["{}"],
              destination: {{ libraryId: "{}", rootId: "{}" }}
            }}) {{ planFingerprint }}
        }}"#,
        permitted.id, movie_library_id, destination_root_id
    );
    let allowed = schema_exec(
        &ctx,
        &permitted_query,
        Some(manage_one_library_actor(&movie_library_id)),
    )
    .await;
    assert!(
        allowed.get("errors").is_none(),
        "the granted library should preview normally: {allowed}"
    );
}

fn location_outsider() -> User {
    User {
        id: Id::new().0,
        username: "location-outsider".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: AppPermissionMask::NONE,
            libraries: HashMap::new(),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    }
}

fn manage_one_library_actor(library_id: &str) -> User {
    User {
        id: Id::new().0,
        username: "location-single-library-manager".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: AppPermissionMask::NONE,
            libraries: HashMap::from([(
                library_id.to_string(),
                LibraryPermissionMask::from_permissions([LibraryPermission::ManageTitles]),
            )]),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    }
}

// ── US7 ──────────────────────────────────────────────────────────────────────

/// A second movie library on its own root, so a selection has somewhere to
/// cross into.
async fn create_second_movie_library(
    ctx: &TestContext,
    root: &std::path::Path,
) -> (String, String) {
    let library = ctx
        .libraries
        .create(
            scryer_domain::Library {
                id: Id::new().0,
                name: "Archive Movies".to_string(),
                slug: "archive-movies".to_string(),
                facet: MediaFacet::Movie,
                is_default: false,
                roots: Vec::new(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            vec![LibraryRootDraft {
                id: None,
                path: root.to_string_lossy().to_string(),
                is_default: true,
            }],
        )
        .await
        .expect("create the destination movie library");
    let root_id = library.roots[0].id.clone();
    (library.id, root_id)
}

/// A movie title placed in `library_id` on `root_id`, carrying `external_ids`.
async fn title_in_library(
    ctx: &TestContext,
    name: &str,
    library_id: &str,
    root_id: &str,
    external_ids: Vec<ExternalId>,
) -> Title {
    let title =
        create_catalog_title(ctx, name, MediaFacet::Movie, external_ids, vec![], true).await;
    ctx.titles
        .transfer_to_library(&title.id, library_id, root_id, None, &[])
        .await
        .expect("place the title in the destination library");
    ctx.titles
        .get_by_id(&title.id)
        .await
        .expect("load title")
        .expect("title exists")
}

/// FR-071 / US7: a unique canonical identity match in the destination library is
/// previewed as a merge, and the preview carries the whole decision — what the
/// surviving title takes over, which roles change, and how much retires with
/// the merging title.
#[tokio::test]
async fn graphql_location_operation_preview_surfaces_the_merge_summary() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let destination_root = tempfile::tempdir().expect("destination root tempdir");
    let (source_root_id, _second) =
        configure_two_movie_roots(&ctx, source_root.path(), destination_root.path()).await;
    let archive_root = tempfile::tempdir().expect("archive root tempdir");
    let (destination_library_id, destination_root_id) =
        create_second_movie_library(&ctx, archive_root.path()).await;

    // Deliberately *not* the source's name: the merge target is found by
    // canonical identity, and a name that only rides through correctly can be
    // told apart from one copied off the merging title.
    let destination = title_in_library(
        &ctx,
        "Twin Film (Restored)",
        &destination_library_id,
        &destination_root_id,
        vec![ExternalId::new("tmdb".to_string(), "424242".to_string())],
    )
    .await;

    let folder = make_folder(source_root.path(), "Twin Film (2024)");
    let source = create_catalog_title(
        &ctx,
        "Twin Film",
        MediaFacet::Movie,
        vec![ExternalId::new("tmdb".to_string(), "424242".to_string())],
        vec![],
        true,
    )
    .await;
    move_title_to_root(&ctx, &source.id, &source_root_id).await;
    set_title_folder_path(&ctx, &source.id, &folder).await;
    let file = write_media(&folder, "Twin.Film.2024.mkv");
    seed_media_row(&ctx, &source.id, &file).await;

    let body = gql(
        &ctx,
        PREVIEW_QUERY,
        json!({ "input": {
            "titleIds": [source.id],
            "destination": {
                "libraryId": destination_library_id,
                "rootId": destination_root_id
            }
        }}),
    )
    .await;
    assert_no_errors(&body);
    let preview = &body["data"]["locationOperationPreview"];

    // FR-055 + US7: a merge is a startable cross-library transfer carrying its
    // target, not a blocked title.
    assert_eq!(preview["blocksStart"], false);
    let transfers = group(preview, "CROSS_LIBRARY_TRANSFER");
    assert_eq!(transfers["count"], 1);
    assert_eq!(transfers["titles"][0]["mergeTargetTitleId"], destination.id);
    // US7: the id is not what the sentence says — the surviving title's name is.
    assert_eq!(
        transfers["titles"][0]["mergeTargetTitleName"], "Twin Film (Restored)",
        "the merge target rides the payload by name, not only by id: {transfers}"
    );
    assert_eq!(transfers["titles"][0]["destinationIdentityMatch"], "UNIQUE");
    assert_eq!(
        transfers["titles"][0]["ambiguousDestinationCandidates"],
        json!([]),
        "a unique match is not a choice: {transfers}"
    );

    // FR-071: the summary the user confirms.
    let merges = preview["merges"].as_array().expect("merge summaries");
    assert_eq!(merges.len(), 1, "{preview}");
    let merge = &merges[0];
    assert_eq!(merge["sourceTitleId"], source.id);
    assert_eq!(merge["destinationTitleId"], destination.id);
    // FR-071: the summary names the surviving title, read with its catalog row
    // in Group 0 rather than looked up again by the client.
    assert_eq!(merge["destinationTitleName"], "Twin Film (Restored)");
    assert_eq!(merge["destinationLibraryId"], destination_library_id);
    assert_eq!(merge["blocked"], false);
    assert_eq!(merge["blockedRecords"], json!([]));

    // FR-064: the two things the merge carries, as counts rather than as a
    // per-table inventory.
    assert_eq!(merge["mediaFilesRepointed"], 1, "{merge}");
    assert_eq!(merge["historyRowsCarried"], 0, "{merge}");
    // The destination title holds no file of its own, so the incoming one keeps
    // primary and nothing is demoted (FR-068).
    assert_eq!(merge["roleChanges"], json!([]), "{merge}");
    assert_eq!(merge["roleDemotions"], 0, "{merge}");
    // FR-064: everything else on the merging title retires with it, reported as
    // one count rather than a table list.
    assert!(
        merge["sourceRecordsDropped"].as_i64().is_some(),
        "the retiring record count is always reported: {merge}"
    );
}

/// FR-055 / FR-016: an ambiguous identity blocks, and the payload names the
/// candidates rather than handing the client ids it cannot render.
#[tokio::test]
async fn graphql_an_ambiguous_destination_identity_names_its_candidates() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let spare_root = tempfile::tempdir().expect("spare root tempdir");
    let (source_root_id, _second) =
        configure_two_movie_roots(&ctx, source_root.path(), spare_root.path()).await;
    let archive_root = tempfile::tempdir().expect("archive root tempdir");
    let (destination_library_id, destination_root_id) =
        create_second_movie_library(&ctx, archive_root.path()).await;

    let first = title_in_library(
        &ctx,
        "Split A",
        &destination_library_id,
        &destination_root_id,
        vec![ExternalId::new("tmdb".to_string(), "111".to_string())],
    )
    .await;
    let second = title_in_library(
        &ctx,
        "Split B",
        &destination_library_id,
        &destination_root_id,
        vec![ExternalId::new("imdb".to_string(), "tt222".to_string())],
    )
    .await;

    let folder = make_folder(source_root.path(), "Split Source (2024)");
    let source = create_catalog_title(
        &ctx,
        "Split Source",
        MediaFacet::Movie,
        vec![
            ExternalId::new("tmdb".to_string(), "111".to_string()),
            ExternalId::new("imdb".to_string(), "tt222".to_string()),
        ],
        vec![],
        true,
    )
    .await;
    move_title_to_root(&ctx, &source.id, &source_root_id).await;
    set_title_folder_path(&ctx, &source.id, &folder).await;
    let file = write_media(&folder, "Split.Source.2024.mkv");
    seed_media_row(&ctx, &source.id, &file).await;

    let body = gql(
        &ctx,
        PREVIEW_QUERY,
        json!({ "input": {
            "titleIds": [source.id],
            "destination": {
                "libraryId": destination_library_id,
                "rootId": destination_root_id
            }
        }}),
    )
    .await;
    assert_no_errors(&body);
    let preview = &body["data"]["locationOperationPreview"];

    assert_eq!(preview["blocksStart"], true);
    let blocked = group(preview, "NEEDS_RESOLUTION");
    assert_eq!(blocked["count"], 1);
    let title = &blocked["titles"][0];
    assert_eq!(title["reasonCode"], "ambiguous_destination_identity");
    assert_eq!(title["destinationIdentityMatch"], "AMBIGUOUS");
    assert_eq!(title["mergeTargetTitleId"], Value::Null);

    let candidates = title["ambiguousDestinationCandidates"]
        .as_array()
        .expect("candidates");
    assert_eq!(candidates.len(), 2, "{title}");
    let named: Vec<&str> = candidates
        .iter()
        .filter_map(|candidate| candidate["titleName"].as_str())
        .collect();
    assert!(named.contains(&"Split A"), "{candidates:?}");
    assert!(named.contains(&"Split B"), "{candidates:?}");
    let ids: Vec<&str> = candidates
        .iter()
        .filter_map(|candidate| candidate["titleId"].as_str())
        .collect();
    assert!(ids.contains(&first.id.as_str()));
    assert!(ids.contains(&second.id.as_str()));
    // The identities are why each candidate is on the list.
    let identities: Vec<&str> = candidates
        .iter()
        .flat_map(|candidate| {
            candidate["sharedIdentities"]
                .as_array()
                .expect("shared identities")
                .iter()
                .filter_map(|value| value.as_str())
        })
        .collect();
    assert!(identities.contains(&"tmdb:111"), "{identities:?}");
    assert!(identities.contains(&"imdb:tt222"), "{identities:?}");

    // The ids-only list the web already reads stays in agreement with it.
    let id_only = title["ambiguousDestinationTitleIds"]
        .as_array()
        .expect("ids");
    assert_eq!(id_only.len(), candidates.len());

    // Nothing merges: the preview has no merge summary to confirm.
    assert_eq!(preview["merges"], json!([]));
}

// ── US3 ──────────────────────────────────────────────────────────────────────

/// Collects one plan section's items, whichever section carries the kind.
fn section_items<'a>(preview: &'a Value, kind: &str) -> Vec<&'a Value> {
    preview["sections"]
        .as_array()
        .expect("plan sections")
        .iter()
        .filter(|section| section["kind"] == kind)
        .flat_map(|section| section["items"].as_array().expect("section items").iter())
        .collect()
}

fn items_with_reason<'a>(preview: &'a Value, kind: &str, reason_code: &str) -> Vec<&'a Value> {
    section_items(preview, kind)
        .into_iter()
        .filter(|item| item["reasonCode"] == reason_code)
        .collect()
}

/// The retired **Files are already there** mode is gone from the API boundary.
///
/// `USER_MOVED_FILES` is the re-point path, so a client naming the retired mode
/// is refused where every other unknown enum value is: at the parser, before a
/// plan is built. The introspected enums say the same thing, which is what a
/// client reads to know the mode is not on offer.
#[tokio::test]
async fn graphql_refuses_the_retired_files_already_there_mode() {
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (_source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;

    let folder = make_folder(first_root.path(), "Retired Mode (2024)");
    let title = movable_title(&ctx, "Retired Mode", &folder, "Retired.2024.mkv").await;

    for document in [PREVIEW_QUERY, START_MUTATION] {
        let body = gql(
            &ctx,
            document,
            json!({ "input": {
                "titleIds": [title.id],
                "destination": { "rootId": destination_root_id },
                "mode": "FILES_ALREADY_THERE",
                "planFingerprint": "whatever"
            }}),
        )
        .await;
        assert!(
            body["errors"].is_array(),
            "the retired mode is not a value the schema carries: {body}"
        );
    }

    for (type_name, expected) in [
        (
            "LocationExecutionModeInput",
            vec!["MOVE_WITH_SCRYER", "USER_MOVED_FILES"],
        ),
        (
            "LocationExecutionModeValue",
            vec![
                "MOVE_WITH_SCRYER",
                "COPY_PRESERVE_SOURCES",
                "USER_MOVED_FILES",
                "CATALOG_ONLY",
            ],
        ),
    ] {
        let body = gql(
            &ctx,
            r#"query ModeEnum($name: String!) { __type(name: $name) { enumValues { name } } }"#,
            json!({ "name": type_name }),
        )
        .await;
        assert_no_errors(&body);
        let values: Vec<&str> = body["data"]["__type"]["enumValues"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_name} enum values: {body}"))
            .iter()
            .map(|value| value["name"].as_str().expect("enum value name"))
            .collect();
        assert_eq!(values, expected, "{type_name}: {body}");
    }
}

// ── US4 and US5: the two root-scoped workflows ───────────────────────────────

/// The one preview document for both of FR-020's destinations.
///
/// One query, one payload, so one selection set: the shared sections plus both
/// variant-only ones, which the server nulls for the branch they do not belong
/// to. That nulling is itself asserted below — it is how a client tells which
/// destination it got.
const ROOT_SCOPE_PREVIEW_QUERY: &str = r#"
    query RootScopePreview($input: LocationRootScopePreviewInput!) {
      locationRootScopePreview(input: $input) {
        plan {
          planFingerprint
          operationType
          mode
          sourceRootId
          destinationRootId
          blocksStart
          warnings
          counts { titlesTotal filesTotal bytesTotal byKind { kind count } }
          sections {
            kind
            itemsTotal
            complete
            items { kind titleId sourcePath destinationPath reasonCode detail }
          }
          classification { titlesTotal blocksStart groups { class count titles { titleId } } }
          confirmation { requirement typedPhrase typedPrompt }
          verification { depth applies }
          merges { sourceTitleId destinationTitleId blocked }
        }
        accounting {
          assignedTotal
          relocating
          catalogOnly
          blocked
          accountsForEveryTitle
          blocksStart
          blockedTitles { titleId titleName reason reasonCode }
        }
        retention {
          rootId
          keepsRootId
          wasLibraryDefault
          remainsLibraryDefault
          retainedRole
          retainedTitleAssignments
        }
        classification {
          movingIntoUnusedFolders
          mergingWithDestinationTitles
          folderNameCollisions
          mediaCollisions
          dedupEligibleFiles
          companionCollisions
          untrackedSourceEntries
          catalogOnly
          blocked
        }
        defaultTransfer {
          sourceWasDefault
          destinationWasDefault
          destinationBecomesDefault
          transfersTheDefault
        }
        content {
          managed { class total bytesTotal complete entries { path sizeBytes class canonicalSidecar } }
          companions { class total complete entries { path class } }
          unknown { class total bytesTotal complete entries { path class } }
          unknownBytes
          blocksSourceRemoval
          entryCount
          prunableDirectories { total complete paths }
          retainedDirectories { total complete paths }
        }
        retirement {
          sourceRootPath
          destinationRootPath
          retireConfigurationAfterRecycling
          recycleAllowlistPaths { total complete paths }
          requiresVerificationBeforeSourceRemoval
          emptyDirectoriesOnly
          removableDirectories { total complete paths }
          retainedDirectories { total complete paths }
          permitsSourceRemoval
          blockers { code detail }
        }
      }
    }
"#;

/// The refusal code the server attached, when it attached one.
fn refusal_code(body: &Value) -> Option<&str> {
    body["errors"]
        .as_array()?
        .iter()
        .find_map(|error| error["extensions"]["refusalCode"].as_str())
}

/// US4.1 through US4.5 in one request: the identity statement, the closed
/// every-title ledger, the three content buckets with the unknown one listed
/// apart, the empty-directories-only retirement contract, and the typed
/// confirmation. Then the start that confirms it.
#[tokio::test]
async fn graphql_a_root_change_preview_states_what_the_root_keeps_and_accounts_for_every_title() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let other_root = tempfile::tempdir().expect("other root tempdir");
    let destination = tempfile::tempdir().expect("destination tempdir");
    let (source_root_id, _other_root_id) =
        configure_two_movie_roots(&ctx, source_root.path(), other_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let folder = make_folder(source_root.path(), "Changed Movie (2024)");
    let moving = movable_title(&ctx, "Changed Movie", &folder, "Changed.2024.mkv").await;
    // A monitored title with no tracked files: FR-076's catalog-only half of
    // the ledger, which still has to be accounted for.
    let fileless = create_catalog_title(
        &ctx,
        "Fileless Movie",
        MediaFacet::Movie,
        vec![],
        vec![],
        true,
    )
    .await;
    // Content at the root that no title explains (FR-027).
    std::fs::write(source_root.path().join("stranger.txt"), b"not mine")
        .expect("write unexplained content");

    // The destination has to be an empty directory that is not yet configured;
    // `tempdir` hands one over exactly.
    let destination_path = destination.path().join("new-disk");
    let body = gql(
        &ctx,
        ROOT_SCOPE_PREVIEW_QUERY,
        json!({ "input": {
            "libraryId": library_id,
            "rootId": source_root_id,
            "destinationPath": destination_path.to_string_lossy(),
        }}),
    )
    .await;
    assert_no_errors(&body);
    let preview = &body["data"]["locationRootScopePreview"];

    let plan = &preview["plan"];
    assert_eq!(plan["operationType"], "ROOT_CHANGE");
    assert_eq!(plan["mode"], "MOVE_WITH_SCRYER");
    // FR-021: one root id on both sides. The root does not become another root.
    assert_eq!(plan["sourceRootId"], source_root_id);
    assert_eq!(plan["destinationRootId"], source_root_id);
    assert_eq!(plan["blocksStart"], false, "{preview}");
    // With no saved preference the plan carries the configured default depth.
    assert_eq!(plan["verification"]["depth"], "QUICK");

    // FR-029: the stronger confirmation, and the phrase is the shared MOVE.
    assert_eq!(plan["confirmation"]["requirement"], "TYPED");
    assert_eq!(plan["confirmation"]["typedPhrase"], "MOVE");

    // Root-scoped plans have no selection, so the six groups are counts with no
    // per-title entries; the titles that need naming live in the accounting.
    assert_eq!(
        plan["classification"]["groups"]
            .as_array()
            .expect("groups")
            .len(),
        6
    );
    for group in plan["classification"]["groups"].as_array().expect("groups") {
        assert_eq!(group["titles"], json!([]), "{preview}");
    }

    // FR-021, said first: the root keeps its id and its default status.
    let retention = &preview["retention"];
    assert_eq!(retention["rootId"], source_root_id);
    assert_eq!(retention["keepsRootId"], true);
    assert_eq!(retention["wasLibraryDefault"], true);
    assert_eq!(retention["remainsLibraryDefault"], true);
    assert!(retention["retainedRole"].is_null());
    assert_eq!(retention["retainedTitleAssignments"], 2);

    // FR-023: every assigned title, with no way to exclude one, and the counts
    // close against the total.
    let accounting = &preview["accounting"];
    assert_eq!(accounting["assignedTotal"], 2, "{preview}");
    assert_eq!(accounting["relocating"], 1);
    assert_eq!(accounting["catalogOnly"], 1);
    assert_eq!(accounting["blocked"], 0);
    assert_eq!(accounting["accountsForEveryTitle"], true);
    assert_eq!(accounting["blocksStart"], false);
    assert_eq!(accounting["blockedTitles"], json!([]));
    // Both titles are in the ledger, and one of them owns no files at all.
    assert_eq!(plan["counts"]["titlesTotal"], 2, "{preview}");
    assert!(
        moving.id != fileless.id,
        "the two titles are distinct rows: {preview}"
    );

    // FR-027: three buckets, and the unexplained file is in its own.
    let content = &preview["content"];
    assert_eq!(content["managed"]["class"], "MANAGED");
    assert_eq!(content["managed"]["total"], 1, "{preview}");
    assert_eq!(content["managed"]["complete"], true);
    assert_eq!(
        content["managed"]["entries"][0]["path"],
        folder
            .join("Changed.2024.mkv")
            .to_string_lossy()
            .to_string()
    );
    assert_eq!(content["unknown"]["class"], "UNKNOWN");
    assert_eq!(content["unknown"]["total"], 1, "{preview}");
    assert_eq!(
        content["unknown"]["entries"][0]["path"],
        source_root
            .path()
            .join("stranger.txt")
            .to_string_lossy()
            .to_string()
    );
    assert_eq!(content["blocksSourceRemoval"], true);
    assert_eq!(content["entryCount"], 2, "{preview}");

    // FR-028 / FR-087: the old location does not go away while something at it
    // is unexplained, and only empty directories are ever removed.
    let retirement = &preview["retirement"];
    assert_eq!(
        retirement["sourceRootPath"],
        source_root.path().to_string_lossy().to_string()
    );
    assert_eq!(
        retirement["destinationRootPath"],
        destination_path.to_string_lossy().to_string()
    );
    assert_eq!(retirement["emptyDirectoriesOnly"], true);
    assert_eq!(retirement["requiresVerificationBeforeSourceRemoval"], true);
    assert_eq!(retirement["retireConfigurationAfterRecycling"], true);
    assert_eq!(retirement["permitsSourceRemoval"], false, "{preview}");
    let blockers = retirement["blockers"].as_array().expect("blockers");
    assert!(
        blockers
            .iter()
            .any(|blocker| blocker["code"] == "unexplained_source_content"),
        "unexplained content is a named retirement blocker: {preview}"
    );

    // The confirmation goes back through the shared start mutation, with the
    // root-scoped target instead of a selection.
    let fingerprint = plan["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();
    let started = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "rootScope": {
                "libraryId": library_id,
                "rootId": source_root_id,
                "destinationPath": destination_path.to_string_lossy(),
            },
            "planFingerprint": fingerprint,
            "typedConfirmation": "MOVE",
        }}),
    )
    .await;
    assert_no_errors(&started);
    let operation = &started["data"]["startLocationOperation"]["operation"];
    assert_eq!(operation["operationType"], "ROOT_CHANGE");
    assert_eq!(operation["sourceLibraryId"], library_id);
    assert_eq!(operation["destinationRootId"], source_root_id);
    assert_eq!(operation["planFingerprint"], fingerprint);
}

/// FR-029: the typed phrase is not optional for a root-wide operation, and a
/// missing one is refused rather than assumed.
#[tokio::test]
async fn graphql_a_root_change_without_the_typed_phrase_is_refused() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let other_root = tempfile::tempdir().expect("other root tempdir");
    let destination = tempfile::tempdir().expect("destination tempdir");
    let (source_root_id, _other) =
        configure_two_movie_roots(&ctx, source_root.path(), other_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let folder = make_folder(source_root.path(), "Typed Movie (2024)");
    movable_title(&ctx, "Typed Movie", &folder, "Typed.2024.mkv").await;
    let destination_path = destination.path().join("new-disk");

    let body = gql(
        &ctx,
        ROOT_SCOPE_PREVIEW_QUERY,
        json!({ "input": {
            "libraryId": library_id,
            "rootId": source_root_id,
            "destinationPath": destination_path.to_string_lossy(),
        }}),
    )
    .await;
    assert_no_errors(&body);
    let fingerprint = body["data"]["locationRootScopePreview"]["plan"]["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();

    let refused = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "rootScope": {
                "libraryId": library_id,
                "rootId": source_root_id,
                "destinationPath": destination_path.to_string_lossy(),
            },
            "planFingerprint": fingerprint,
        }}),
    )
    .await;
    assert!(
        refused["errors"].is_array(),
        "a root change without its phrase is refused: {refused}"
    );
    assert_eq!(
        refusal_code(&refused),
        Some("typed_confirmation_required"),
        "{refused}"
    );
}

/// FR-020 is one settings action with two destinations, and the server decides
/// which one a request named. A path that is already a root of this library is
/// the same request as naming that root, so it previews as a fold; any other
/// path previews as a path change. The client tells them apart by which
/// variant-only section came back non-null — there is nothing to route.
#[tokio::test]
async fn graphql_the_destination_path_decides_the_branch_the_server_previews() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let destination_root = tempfile::tempdir().expect("destination root tempdir");
    let unconfigured = tempfile::tempdir().expect("unconfigured destination tempdir");
    let (source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, source_root.path(), destination_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let preview_for = async |destination_path: String| {
        let body = gql(
            &ctx,
            ROOT_SCOPE_PREVIEW_QUERY,
            json!({ "input": {
                "libraryId": library_id,
                "rootId": source_root_id,
                "destinationPath": destination_path,
            }}),
        )
        .await;
        assert_no_errors(&body);
        body
    };

    // A configured root of this library, named by its path: the fold.
    let folded = preview_for(destination_root.path().to_string_lossy().to_string()).await;
    let folded = &folded["data"]["locationRootScopePreview"];
    assert_eq!(
        folded["plan"]["operationType"], "ROOT_CONSOLIDATION",
        "{folded}"
    );
    assert_eq!(
        folded["plan"]["destinationRootId"], destination_root_id,
        "the path resolved to the root that already holds it: {folded}"
    );
    assert!(
        !folded["classification"].is_null(),
        "FR-024's groups are the fold's section: {folded}"
    );
    assert!(
        !folded["defaultTransfer"].is_null(),
        "and so is FR-022's default statement: {folded}"
    );
    assert!(
        folded["retention"].is_null(),
        "a fold retires the source root rather than retaining it: {folded}"
    );

    // Anything else: the path change, with the same root on both sides.
    let changed = preview_for(
        unconfigured
            .path()
            .join("new-disk")
            .to_string_lossy()
            .to_string(),
    )
    .await;
    let changed = &changed["data"]["locationRootScopePreview"];
    assert_eq!(changed["plan"]["operationType"], "ROOT_CHANGE", "{changed}");
    assert_eq!(
        changed["plan"]["destinationRootId"], source_root_id,
        "FR-021: the root keeps its identity: {changed}"
    );
    assert!(!changed["retention"].is_null(), "{changed}");
    assert!(
        changed["classification"].is_null() && changed["defaultTransfer"].is_null(),
        "a new path holds nothing to classify against and moves no default: {changed}"
    );
}

/// US5.1 through US5.4: FR-024's seven groups are the preview, the FR-022
/// default transfer is stated, every changed folder name is a previewed rename,
/// and the source root's configuration is what retires. Then the start.
#[tokio::test]
async fn graphql_a_root_consolidation_preview_carries_the_seven_groups_and_the_default_transfer() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let destination_root = tempfile::tempdir().expect("destination root tempdir");
    // The first root is the library default, so consolidating it into the
    // second is the FR-022 case where the default has to move.
    let (source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, source_root.path(), destination_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let moving_folder = make_folder(source_root.path(), "Folded Movie (2024)");
    let moving = movable_title(&ctx, "Folded Movie", &moving_folder, "Folded.2024.mkv").await;

    // An unrelated title at the destination owning the same folder name: the
    // incoming folder is uniqued rather than merged into (FR-025).
    let collided_folder = make_folder(destination_root.path(), "Collided Movie (2024)");
    let collided = movable_title(
        &ctx,
        "Collided Movie",
        &collided_folder,
        "Collided.2024.mkv",
    )
    .await;
    move_title_to_root(&ctx, &collided.id, &destination_root_id).await;
    let colliding_folder = make_folder(source_root.path(), "Collided Movie (2024)");
    let colliding = movable_title(
        &ctx,
        "Colliding Movie",
        &colliding_folder,
        "Colliding.2024.mkv",
    )
    .await;

    let body = gql(
        &ctx,
        ROOT_SCOPE_PREVIEW_QUERY,
        json!({ "input": {
            "libraryId": library_id,
            "rootId": source_root_id,
            "destinationRootId": destination_root_id,
        }}),
    )
    .await;
    assert_no_errors(&body);
    let preview = &body["data"]["locationRootScopePreview"];
    let plan = &preview["plan"];

    assert_eq!(plan["operationType"], "ROOT_CONSOLIDATION");
    assert_eq!(plan["mode"], "MOVE_WITH_SCRYER");
    // Two different root ids in one library: that is what makes it a
    // consolidation rather than a root change.
    assert_eq!(plan["sourceRootId"], source_root_id);
    assert_eq!(plan["destinationRootId"], destination_root_id);
    assert_ne!(source_root_id, destination_root_id);
    assert_eq!(plan["blocksStart"], false, "{preview}");
    assert_eq!(plan["confirmation"]["requirement"], "TYPED");
    assert_eq!(plan["confirmation"]["typedPhrase"], "MOVE");

    // FR-023: both source titles are accounted for; the destination title is
    // not in the ledger, because it is not assigned to the root being folded.
    let accounting = &preview["accounting"];
    assert_eq!(accounting["assignedTotal"], 2, "{preview}");
    assert_eq!(accounting["accountsForEveryTitle"], true);
    assert_eq!(accounting["blocked"], 0);
    assert_eq!(accounting["blockedTitles"], json!([]));

    // FR-024: the seven groups, counted off the same decisions that built the
    // items, and mutually exclusive per title. One title lands in a free
    // folder; the other collided and is counted as a folder-name collision
    // rather than twice.
    let classification = &preview["classification"];
    assert_eq!(classification["movingIntoUnusedFolders"], 1, "{preview}");
    assert_eq!(classification["mergingWithDestinationTitles"], 0);
    assert_eq!(classification["folderNameCollisions"], 1, "{preview}");
    assert_eq!(classification["catalogOnly"], 0);
    assert_eq!(classification["blocked"], 0);

    // The count the typed confirmation confirms is a count of *files*. Two
    // titles move one file each; the folder uniquing beside them is a `RENAME`
    // item that moves no file of its own.
    assert_eq!(plan["counts"]["titlesTotal"], 2, "{preview}");
    assert_eq!(
        plan["counts"]["filesTotal"], 2,
        "two files move; the folder rename is not a third: {preview}"
    );

    // US5.4: the changed folder name is previewed, by name, as a rename item.
    let uniqued = items_with_reason(plan, "RENAME", "folder_name_uniqued");
    assert_eq!(uniqued.len(), 1, "{preview}");
    let renamed_to = uniqued[0]["destinationPath"]
        .as_str()
        .expect("the uniqued folder names its destination");
    let destination_root_path = destination_root.path().to_string_lossy().to_string();
    assert!(
        renamed_to.starts_with(&destination_root_path),
        "the uniqued folder lands on the destination root: {renamed_to}"
    );
    let taken_name = destination_root
        .path()
        .join("Collided Movie (2024)")
        .to_string_lossy()
        .to_string();
    assert_ne!(
        renamed_to, taken_name,
        "the incoming folder does not take the name the destination title owns"
    );

    // FR-022: the default follows the content, and the preview says so.
    let transfer = &preview["defaultTransfer"];
    assert_eq!(transfer["sourceWasDefault"], true);
    assert_eq!(transfer["destinationWasDefault"], false);
    assert_eq!(transfer["destinationBecomesDefault"], true);
    assert_eq!(transfer["transfersTheDefault"], true);

    // FR-028: nothing unexplained is at the source, so its configuration may
    // retire, and the contract names the destination root's own path.
    let retirement = &preview["retirement"];
    assert_eq!(
        retirement["sourceRootPath"],
        source_root.path().to_string_lossy().to_string()
    );
    assert_eq!(
        retirement["destinationRootPath"],
        destination_root.path().to_string_lossy().to_string()
    );
    assert_eq!(retirement["permitsSourceRemoval"], true, "{preview}");
    assert_eq!(retirement["blockers"], json!([]));
    assert_eq!(preview["content"]["blocksSourceRemoval"], false);

    let fingerprint = plan["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();
    let started = gql(
        &ctx,
        START_MUTATION,
        json!({ "input": {
            "rootScope": {
                "libraryId": library_id,
                "rootId": source_root_id,
                "destinationRootId": destination_root_id,
            },
            "planFingerprint": fingerprint,
            "typedConfirmation": "MOVE",
        }}),
    )
    .await;
    assert_no_errors(&started);
    let operation = &started["data"]["startLocationOperation"]["operation"];
    assert_eq!(operation["operationType"], "ROOT_CONSOLIDATION");
    assert_eq!(operation["sourceLibraryId"], library_id);
    assert_eq!(operation["destinationRootId"], destination_root_id);
    assert_eq!(operation["planFingerprint"], fingerprint);
    assert!(
        moving.id != colliding.id,
        "the two source titles are distinct rows: {started}"
    );
}

/// The start mutation carries two destination forms and exactly one of them
/// describes a plan; so does the root-scoped target inside one of them. Naming
/// two, or none, is refused before anything is rebuilt.
#[tokio::test]
async fn graphql_a_start_naming_two_destination_forms_is_refused() {
    let ctx = TestContext::new().await;
    let source_root = tempfile::tempdir().expect("source root tempdir");
    let destination_root = tempfile::tempdir().expect("destination root tempdir");
    let (source_root_id, destination_root_id) =
        configure_two_movie_roots(&ctx, source_root.path(), destination_root.path()).await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let refused_for = async |input: Value| {
        let body = gql(&ctx, START_MUTATION, json!({ "input": input })).await;
        assert!(body["errors"].is_array(), "{body}");
        assert!(
            body["errors"][0]["message"]
                .as_str()
                .is_some_and(|message| message.contains("exactly one")),
            "{body}"
        );
    };

    // A selection and a root-scoped target at once.
    refused_for(json!({
        "titleIds": [],
        "destination": { "rootId": destination_root_id },
        "rootScope": {
            "libraryId": library_id,
            "rootId": source_root_id,
            "destinationPath": "/somewhere/else",
        },
        "planFingerprint": "whatever",
        "typedConfirmation": "MOVE",
    }))
    .await;

    // Both of the root-scoped target's own destination forms at once is the
    // same mistake, one level down.
    refused_for(json!({
        "rootScope": {
            "libraryId": library_id,
            "rootId": source_root_id,
            "destinationPath": "/somewhere/else",
            "destinationRootId": destination_root_id,
        },
        "planFingerprint": "whatever",
        "typedConfirmation": "MOVE",
    }))
    .await;

    // Naming neither of them is the same mistake again.
    refused_for(json!({
        "rootScope": {
            "libraryId": library_id,
            "rootId": source_root_id,
        },
        "planFingerprint": "whatever",
        "typedConfirmation": "MOVE",
    }))
    .await;

    // And so is naming no destination form at all: with the selection fields
    // nullable, a confirmation carrying only a fingerprint describes no plan.
    refused_for(json!({
        "planFingerprint": "whatever",
        "typedConfirmation": "MOVE",
    }))
    .await;
}

#[tokio::test]
async fn graphql_conflict_resolution_rejects_invalid_selection_with_a_reason() {
    let ctx = TestContext::new().await;
    for ids in [json!([]), json!(["same-conflict", "same-conflict"])] {
        let body = gql(
            &ctx,
            r#"mutation PreviewConflicts($input: PendingImportConflictInput!) {
              previewPendingImportConflicts(input: $input) { planFingerprint }
            }"#,
            json!({"input": {"pendingImportIds": ids, "policy": "ADOPT_ALL", "leftovers": "PRESERVE_ALL"}}),
        ).await;
        assert_graphql_field_denied(&body, "previewPendingImportConflicts");
        assert_eq!(
            body["errors"][0]["extensions"]["reason"],
            scryer_application::location::conflicts::refusal::LocationConflictRefusal::SelectionInvalid.code(),
            "selection refusal must remain machine-readable: {body}"
        );
    }
}

#[tokio::test]
async fn graphql_conflict_resolution_requires_both_import_and_title_permissions() {
    let ctx = TestContext::new().await;
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let title = create_catalog_title(
        &ctx,
        "Guarded Conflict",
        MediaFacet::Movie,
        vec![],
        vec![],
        true,
    )
    .await;
    let now = Utc::now().to_rfc3339();
    let pending = scryer_application::LibraryScanUnmatchedItem {
        id: "guarded-folder-conflict".to_string(),
        library_id: library_id.clone(),
        facet: MediaFacet::Movie,
        status: scryer_application::PendingImportStatus::Pending,
        title_id: Some(title.id),
        scan_session_id: "guarded-conflict-session".to_string(),
        scan_root: "/synthetic-library".to_string(),
        item_path: "/synthetic-library/duplicate".to_string(),
        display_name: "Guarded Conflict".to_string(),
        query: "Guarded Conflict".to_string(),
        year_hint: None,
        reason_code: scryer_application::location::conflicts::PENDING_REASON.into(),
        error_message: None,
        search_attempts: Vec::new(),
        size_bytes: None,
        linked_target: None,
        created_at: now.clone(),
        updated_at: now,
    };
    scryer_application::LibraryScanUnmatchedItemRepository::upsert_library_scan_unmatched_item(
        &ctx.library_scan_unmatched,
        &pending,
    )
    .await
    .expect("seed guarded folder conflict");

    // Each actor has exactly one required permission. Neither may inspect a
    // conflict's title/folders or start its operation with the other missing.
    for permission in [
        LibraryPermission::ManageTitles,
        LibraryPermission::ResolveImports,
    ] {
        let mut actor = location_outsider();
        actor.authorization.libraries.insert(
            library_id.clone(),
            LibraryPermissionMask::from_permissions([permission]),
        );
        for (field, extra, selection) in [
            ("previewPendingImportConflicts", "", "planFingerprint"),
            (
                "resolvePendingImportConflicts",
                ", planFingerprint: \"unconfirmed\"",
                "jobRunId",
            ),
        ] {
            let query = format!(
                r#"mutation {{ {field}(input: {{
                pendingImportIds: ["guarded-folder-conflict"],
                policy: KEEP_ONE, leftovers: MEDIA_ONLY{extra}
            }}) {{ {selection} }} }}"#
            );
            let denied = schema_exec(&ctx, &query, Some(actor.clone())).await;
            assert_graphql_field_denied(&denied, field);
            assert_eq!(
                denied["errors"][0]["extensions"]["reason"],
                scryer_application::AuthorizationReason::LibraryAccessDenied.code(),
                "authorization must precede folder inspection and confirmation: {denied}"
            );
        }
    }
}

#[tokio::test]
async fn graphql_conflict_schema_exposes_operation_types_and_explicit_disposal_consent() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, r#"{
      operation: __type(name: "LocationOperationTypeValue") { enumValues { name } }
      mode: __type(name: "LocationExecutionModeValue") { enumValues { name } }
      policy: __type(name: "PendingImportConflictPolicy") { enumValues { name } }
      leftovers: __type(name: "PendingImportConflictLeftovers") { enumValues { name } }
      confirm: __type(name: "ResolvePendingImportConflictsInput") { inputFields { name defaultValue } }
    }"#, json!({})).await;
    assert_no_errors(&body);
    let names = |key: &str| {
        body["data"][key]["enumValues"]
            .as_array()
            .expect("enum values")
            .iter()
            .map(|value| value["name"].as_str().expect("enum name"))
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert!(names("operation").contains(&"FOLDER_CONSOLIDATION"));
    assert!(names("operation").contains(&"FOLDER_KEEP_ONE"));
    assert!(names("mode").contains(&"USER_MOVED_FILES"));
    assert_eq!(
        names("policy"),
        std::collections::BTreeSet::from(["ADOPT_ALL", "KEEP_ONE"])
    );
    assert_eq!(
        names("leftovers"),
        std::collections::BTreeSet::from(["PRESERVE_ALL", "MEDIA_ONLY"])
    );
    let consent = body["data"]["confirm"]["inputFields"]
        .as_array()
        .expect("input fields")
        .iter()
        .find(|field| field["name"] == "confirmPermanentDelete")
        .expect("permanent consent field");
    assert_eq!(
        consent["defaultValue"], "false",
        "permanent deletion is never implicit"
    );
}

/// Counts the SQL statements sqlx runs, across every thread, so a measurement
/// can state how many round trips a request costs.
#[derive(Clone, Default)]
struct StatementCounter(std::sync::Arc<std::sync::atomic::AtomicU64>);

impl StatementCounter {
    fn get(&self) -> u64 {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for StatementCounter {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        if event.metadata().target() == "sqlx::query" {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// A measurement, not a regression check: previews and confirms a root move of
/// a large synthetic selection on SQLite and prints wall time and statement
/// counts. Run it on demand with
/// `cargo nextest run -p scryer --run-ignored only measure_a_bulk_root_move`;
/// `SCRYER_MEASURE_TITLES` sets the selection size (default 5000).
#[tokio::test]
#[ignore = "measurement; run on demand"]
async fn measure_a_bulk_root_move_preview_and_confirmation() {
    use tracing_subscriber::layer::SubscriberExt;

    let counter = StatementCounter::default();
    tracing::subscriber::set_global_default(tracing_subscriber::registry().with(counter.clone()))
        .expect("install the statement counter");

    let total: usize = std::env::var("SCRYER_MEASURE_TITLES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(5000);
    let ctx = TestContext::new().await;
    let first_root = tempfile::tempdir().expect("first root tempdir");
    let second_root = tempfile::tempdir().expect("second root tempdir");
    let (_, destination_root_id) =
        configure_two_movie_roots(&ctx, first_root.path(), second_root.path()).await;

    let mut title_ids = Vec::with_capacity(total);
    for index in 1..=total {
        let name = format!("Synthetic Fixture {index:04}");
        let folder = make_folder(first_root.path(), &format!("{name} (2001)"));
        let title = movable_title(
            &ctx,
            &name,
            &folder,
            &format!("Synthetic.Fixture.{index:04}.2001.mkv"),
        )
        .await;
        title_ids.push(title.id);
    }

    let input = json!({ "input": {
        "titleIds": title_ids,
        "destination": { "rootId": destination_root_id }
    }});
    let before = counter.get();
    let started = std::time::Instant::now();
    let preview = gql(&ctx, PREVIEW_QUERY, input.clone()).await;
    let preview_wall = started.elapsed();
    let preview_statements = counter.get() - before;
    assert_no_errors(&preview);
    let fingerprint = preview["data"]["locationOperationPreview"]["planFingerprint"]
        .as_str()
        .expect("preview fingerprint")
        .to_string();

    let mut start_input = input;
    start_input["input"]["planFingerprint"] = json!(fingerprint);
    let before = counter.get();
    let started = std::time::Instant::now();
    let start = gql(&ctx, START_MUTATION, start_input).await;
    let start_wall = started.elapsed();
    let start_statements = counter.get() - before;
    assert_no_errors(&start);

    let line = format!(
        "bulk root move of {total} titles: preview {preview_wall:?} / {preview_statements} statements; confirmation {start_wall:?} / {start_statements} statements"
    );
    println!("{line}");
    // `SCRYER_MEASURE_OUT` also appends the line to a file, for runners that
    // swallow test output.
    if let Ok(path) = std::env::var("SCRYER_MEASURE_OUT") {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("open the measurement output");
        writeln!(file, "{line}").expect("write the measurement");
    }
}
