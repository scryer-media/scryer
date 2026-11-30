//! The added quality profile tables and the resolver, against a real sqlite
//! database with the full migration set replayed.

use super::*;

use sqlx::sqlite::SqlitePoolOptions;

use scryer_application::error_reasons::profile_slots as reasons;

use crate::media::id_list_statements::lower_max_binds_for_tests;

async fn test_store() -> (QualityProfileSlotStore, StoreDatastore) {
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
    let datastore = StoreDatastore::Sqlite {
        pool,
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    };
    (QualityProfileSlotStore::new(datastore.clone()), datastore)
}

async fn run(datastore: &StoreDatastore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(datastore, "profile_slot_test_fixture", sql, args)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

async fn insert_library(datastore: &StoreDatastore, id: &str) {
    run(
        datastore,
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ({}, 'movie', {}, {}, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(format!("Library {id}")),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await;
}

async fn insert_title(datastore: &StoreDatastore, id: &str, library_id: &str) {
    run(
        datastore,
        "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                             external_ids, created_at, library_id, root_folder_id)
         VALUES ({}, {}, {}, 'movie', 1, 'active', '[]', '[]', '2026-01-01T00:00:00Z', {}, {})",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(format!("Title {id}")),
            SqlArg::Text(id.to_string()),
            SqlArg::Text(library_id.to_string()),
            SqlArg::Text(format!("root-{library_id}")),
        ],
    )
    .await;
}

/// A fixed key in the generated form, one per test name, in name order.
fn key(name: &str) -> ProfileSlot {
    // Hex of the name keeps the names' order among the keys.
    let hex = name
        .bytes()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    ProfileSlot::parse_added(&format!("q{hex:0<16}")).expect("generated form")
}

fn library_slot(library_id: &str, slot: &str, profile: &str, position: i64) -> LibraryProfileSlot {
    LibraryProfileSlot {
        library_id: library_id.to_string(),
        profile_slot: key(slot),
        quality_profile_id: profile.to_string(),
        position,
        placement: ProfileSlotPlacement::SameFolder,
    }
}

fn title_choice(
    title_id: &str,
    slot: &str,
    enabled: bool,
    profile: Option<&str>,
) -> TitleProfileSlotOverride {
    TitleProfileSlotOverride {
        title_id: title_id.to_string(),
        profile_slot: key(slot),
        enabled,
        quality_profile_id: profile.map(str::to_string),
    }
}

fn added(slot: &str, profile: &str, placement: ProfileSlotPlacement) -> EffectiveProfileSlot {
    EffectiveProfileSlot::Added {
        profile_slot: key(slot),
        quality_profile_id: profile.to_string(),
        placement,
    }
}

async fn resolve(
    store: &QualityProfileSlotStore,
    title_ids: &[&str],
) -> HashMap<String, Vec<EffectiveProfileSlot>> {
    store
        .effective_profile_slots_for_titles(
            &title_ids
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>(),
        )
        .await
        .expect("resolve effective quality profiles")
}

#[tokio::test]
async fn titles_of_a_library_without_added_profiles_resolve_to_the_main_one() {
    let (store, datastore) = test_store().await;
    insert_library(&datastore, "library-plain").await;
    insert_title(&datastore, "title-plain", "library-plain").await;

    let resolved = resolve(&store, &["title-plain", "title-missing"]).await;
    assert_eq!(resolved.len(), 2);
    assert_eq!(resolved["title-plain"], vec![EffectiveProfileSlot::Main]);
    assert_eq!(resolved["title-missing"], vec![EffectiveProfileSlot::Main]);
    assert!(resolve(&store, &[]).await.is_empty());
}

#[tokio::test]
async fn titles_resolve_their_library_profiles_with_their_own_choices() {
    let (store, datastore) = test_store().await;
    insert_library(&datastore, "library-dual").await;
    insert_library(&datastore, "library-plain").await;
    for title in ["title-default", "title-off", "title-swapped"] {
        insert_title(&datastore, title, "library-dual").await;
    }
    insert_title(&datastore, "title-plain", "library-plain").await;

    store
        .upsert_library_profile_slot(&LibraryProfileSlot {
            placement: ProfileSlotPlacement::SecondRoot,
            ..library_slot("library-dual", "uhd", "profile-uhd", 2)
        })
        .await
        .expect("add uhd");
    store
        .upsert_library_profile_slot(&library_slot("library-dual", "small", "profile-small", 1))
        .await
        .expect("add small");
    store
        .upsert_title_profile_slot_override(&title_choice("title-off", "small", false, None))
        .await
        .expect("switch small off");
    store
        .upsert_title_profile_slot_override(&title_choice(
            "title-swapped",
            "uhd",
            true,
            Some("profile-remux"),
        ))
        .await
        .expect("swap uhd");

    let resolved = resolve(
        &store,
        &["title-default", "title-off", "title-swapped", "title-plain"],
    )
    .await;
    assert_eq!(
        resolved["title-default"],
        vec![
            EffectiveProfileSlot::Main,
            added("small", "profile-small", ProfileSlotPlacement::SameFolder),
            added("uhd", "profile-uhd", ProfileSlotPlacement::SecondRoot),
        ]
    );
    assert_eq!(
        resolved["title-off"],
        vec![
            EffectiveProfileSlot::Main,
            added("uhd", "profile-uhd", ProfileSlotPlacement::SecondRoot),
        ]
    );
    assert_eq!(
        resolved["title-swapped"],
        vec![
            EffectiveProfileSlot::Main,
            added("small", "profile-small", ProfileSlotPlacement::SameFolder),
            added("uhd", "profile-remux", ProfileSlotPlacement::SecondRoot),
        ]
    );
    assert_eq!(resolved["title-plain"], vec![EffectiveProfileSlot::Main]);

    // A list too long for one statement resolves the same.
    let _limit = lower_max_binds_for_tests(2);
    let split = resolve(
        &store,
        &["title-default", "title-off", "title-swapped", "title-plain"],
    )
    .await;
    assert_eq!(split, resolved);
}

#[tokio::test]
async fn added_profiles_are_kept_listed_and_removed_with_their_title_choices() {
    let (store, datastore) = test_store().await;
    insert_library(&datastore, "library-dual").await;
    insert_title(&datastore, "title-a", "library-dual").await;

    store
        .upsert_library_profile_slot(&library_slot("library-dual", "small", "profile-small", 1))
        .await
        .expect("add small");
    store
        .upsert_library_profile_slot(&library_slot("library-dual", "small", "profile-tiny", 3))
        .await
        .expect("change small");
    store
        .upsert_library_profile_slot(&library_slot("library-dual", "uhd", "profile-uhd", 2))
        .await
        .expect("add uhd");
    assert_eq!(
        store
            .list_library_profile_slots("library-dual")
            .await
            .expect("list library profiles"),
        vec![
            library_slot("library-dual", "uhd", "profile-uhd", 2),
            library_slot("library-dual", "small", "profile-tiny", 3),
        ]
    );
    // A library adds each quality profile once.
    let duplicate = store
        .upsert_library_profile_slot(&library_slot("library-dual", "again", "profile-uhd", 4))
        .await
        .expect_err("the same quality profile under a second key is refused");
    assert_eq!(
        duplicate.validation_reason(),
        Some(reasons::DUPLICATE_PROFILE)
    );
    // The main quality profile is never stored.
    let main_key = store
        .upsert_library_profile_slot(&LibraryProfileSlot {
            profile_slot: ProfileSlot::main(),
            ..library_slot("library-dual", "unused", "profile-main", 0)
        })
        .await
        .expect_err("the main key is refused");
    assert_eq!(
        main_key.validation_reason(),
        Some(reasons::MAIN_KEY_NOT_ADDED)
    );
    let main_choice = store
        .upsert_title_profile_slot_override(&TitleProfileSlotOverride {
            profile_slot: ProfileSlot::main(),
            ..title_choice("title-a", "unused", true, None)
        })
        .await
        .expect_err("the main key is refused for a title");
    assert_eq!(
        main_choice.validation_reason(),
        Some(reasons::MAIN_KEY_NOT_ADDED)
    );

    store
        .upsert_title_profile_slot_override(&title_choice(
            "title-a",
            "small",
            true,
            Some("profile-x"),
        ))
        .await
        .expect("choose for small");
    store
        .upsert_title_profile_slot_override(&title_choice("title-a", "small", false, None))
        .await
        .expect("change the choice for small");
    store
        .upsert_title_profile_slot_override(&title_choice("title-a", "uhd", true, None))
        .await
        .expect("choose for uhd");
    assert_eq!(
        store
            .list_title_profile_slot_overrides("title-a")
            .await
            .expect("list title choices"),
        vec![
            title_choice("title-a", "small", false, None),
            title_choice("title-a", "uhd", true, None),
        ]
    );

    assert!(
        store
            .delete_title_profile_slot_override("title-a", &key("uhd"))
            .await
            .expect("drop the uhd choice")
    );
    assert!(
        !store
            .delete_title_profile_slot_override("title-a", &key("uhd"))
            .await
            .expect("drop it again")
    );
    assert!(
        store
            .delete_library_profile_slot("library-dual", &key("small"))
            .await
            .expect("remove small")
    );
    assert!(
        !store
            .delete_library_profile_slot("library-dual", &key("small"))
            .await
            .expect("remove it again")
    );
    assert!(
        store
            .list_title_profile_slot_overrides("title-a")
            .await
            .expect("list title choices")
            .is_empty(),
        "the title's choice for a removed key goes with it"
    );
    assert_eq!(
        resolve(&store, &["title-a"]).await["title-a"],
        vec![
            EffectiveProfileSlot::Main,
            added("uhd", "profile-uhd", ProfileSlotPlacement::SameFolder),
        ]
    );
}
