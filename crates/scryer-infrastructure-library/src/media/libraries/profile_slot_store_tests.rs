//! The added quality profile tables and the resolver, against a real sqlite
//! database with the full migration set replayed.

use super::*;

use sqlx::sqlite::SqlitePoolOptions;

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
        Some(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::DuplicateProfile
                .code()
        )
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
        Some(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::MainKeyNotAdded
                .code()
        )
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
        Some(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::MainKeyNotAdded
                .code()
        )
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

#[tokio::test]
async fn a_long_title_list_resolves_across_statements() {
    let (store, datastore) = test_store().await;
    insert_library(&datastore, "library-dual").await;
    insert_library(&datastore, "library-plain").await;
    store
        .upsert_library_profile_slot(&library_slot("library-dual", "uhd", "profile-uhd", 1))
        .await
        .expect("add uhd");
    let titles = ["title-1", "title-2", "title-3", "title-4", "title-5"];
    for (index, title) in titles.iter().enumerate() {
        let library = if index % 2 == 0 {
            "library-dual"
        } else {
            "library-plain"
        };
        insert_title(&datastore, title, library).await;
    }
    store
        .upsert_title_profile_slot_override(&title_choice("title-3", "uhd", false, None))
        .await
        .expect("switch uhd off");
    store
        .upsert_title_profile_slot_override(&title_choice(
            "title-5",
            "uhd",
            true,
            Some("profile-remux"),
        ))
        .await
        .expect("swap uhd");

    // Two binds per statement: five ids and a repeat take three statements.
    let _limit = lower_max_binds_for_tests(2);
    let resolved = resolve(
        &store,
        &[
            "title-5",
            "title-1",
            "title-2",
            "title-3",
            "title-4",
            "title-1",
            "title-missing",
        ],
    )
    .await;
    let uhd = added("uhd", "profile-uhd", ProfileSlotPlacement::SameFolder);
    let main = || vec![EffectiveProfileSlot::Main];
    assert_eq!(resolved.len(), 6);
    assert_eq!(resolved["title-1"], vec![EffectiveProfileSlot::Main, uhd]);
    assert_eq!(resolved["title-2"], main());
    assert_eq!(resolved["title-3"], main());
    assert_eq!(resolved["title-4"], main());
    assert_eq!(
        resolved["title-5"],
        vec![
            EffectiveProfileSlot::Main,
            added("uhd", "profile-remux", ProfileSlotPlacement::SameFolder),
        ]
    );
    assert_eq!(resolved["title-missing"], main());
}

#[tokio::test]
async fn references_name_each_added_profile_and_each_title_choice_once() {
    let (store, datastore) = test_store().await;
    insert_library(&datastore, "library-dual").await;
    for title in ["title-a", "title-b", "title-c"] {
        insert_title(&datastore, title, "library-dual").await;
    }
    store
        .upsert_library_profile_slot(&library_slot("library-dual", "uhd", "profile-uhd", 1))
        .await
        .expect("add uhd");
    for title in ["title-a", "title-b"] {
        store
            .upsert_title_profile_slot_override(&title_choice(
                title,
                "uhd",
                true,
                Some("profile-remux"),
            ))
            .await
            .expect("swap uhd");
    }
    store
        .upsert_title_profile_slot_override(&title_choice("title-c", "uhd", false, None))
        .await
        .expect("switch uhd off");

    let mut references = store
        .quality_profile_slot_references()
        .await
        .expect("list references");
    references.sort_by(|left, right| left.quality_profile_id.cmp(&right.quality_profile_id));
    assert_eq!(
        references,
        vec![
            QualityProfileSlotReference {
                quality_profile_id: "profile-remux".into(),
                library_id: None,
            },
            QualityProfileSlotReference {
                quality_profile_id: "profile-uhd".into(),
                library_id: Some("library-dual".into()),
            },
        ]
    );
}

#[tokio::test]
async fn moving_a_title_drops_its_choices_for_keys_the_new_library_lacks() {
    use scryer_application::TitleRepository;

    let (store, datastore) = test_store().await;
    for library in ["library-from", "library-to"] {
        insert_library(&datastore, library).await;
    }
    insert_title(&datastore, "title-moving", "library-from").await;
    insert_title(&datastore, "title-staying", "library-from").await;
    for (library, slot) in [
        ("library-from", "shared"),
        ("library-from", "small"),
        ("library-to", "shared"),
    ] {
        store
            .upsert_library_profile_slot(&library_slot(
                library,
                slot,
                &format!("profile-{slot}"),
                1,
            ))
            .await
            .expect("add profile");
    }
    for title in ["title-moving", "title-staying"] {
        for slot in ["shared", "small"] {
            store
                .upsert_title_profile_slot_override(&title_choice(title, slot, false, None))
                .await
                .expect("switch off");
        }
    }

    crate::media::titles::store::TitleStore::new(datastore.clone())
        .transfer_to_library("title-moving", "library-to", "root-library-to", None, &[])
        .await
        .expect("move the title");

    assert_eq!(
        store
            .list_title_profile_slot_overrides("title-moving")
            .await
            .expect("list moved choices"),
        vec![title_choice("title-moving", "shared", false, None)]
    );
    assert_eq!(
        store
            .list_title_profile_slot_overrides("title-staying")
            .await
            .expect("list other choices")
            .len(),
        2
    );
}

async fn texts(datastore: &StoreDatastore, sql: &str) -> Vec<String> {
    SqlRuntime::fetch_all(datastore.read_exec(), sql, &[])
        .await
        .expect("fixture read")
        .iter()
        .map(|row| row.text("value").expect("value column"))
        .collect()
}

/// One wanted row, one waiting pending release and one coverage row for
/// `title-retire` under main, under `dropped` and under `kept`.
async fn seed_retire_fixture(datastore: &StoreDatastore) -> (ProfileSlot, ProfileSlot) {
    insert_library(datastore, "library-retire").await;
    insert_title(datastore, "title-retire", "library-retire").await;
    let dropped = key("dropped");
    let kept = key("kept");
    for (id, slot) in [
        ("wanted-main", ""),
        ("wanted-dropped", dropped.as_str()),
        ("wanted-kept", kept.as_str()),
    ] {
        run(
            datastore,
            "INSERT INTO wanted_items (id, title_id, media_type, status, created_at, updated_at,
                                       profile_slot)
             VALUES ({}, 'title-retire', 'movie', 'wanted', '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z', {})",
            vec![SqlArg::Text(id.to_string()), SqlArg::Text(slot.to_string())],
        )
        .await;
        run(
            datastore,
            "INSERT INTO pending_releases (id, wanted_item_id, title_id, release_title,
                                           release_score, added_at, delay_until, status,
                                           release_identity, profile_slot)
             VALUES ({}, {}, 'title-retire', 'Synthetic.Retire.Fixture', 1,
                     '2026-01-01T00:00:00Z', '2026-12-31T00:00:00Z', 'waiting', {}, {})",
            vec![
                SqlArg::Text(format!("pending-{id}")),
                SqlArg::Text(id.to_string()),
                SqlArg::Text(format!("identity-{id}")),
                SqlArg::Text(slot.to_string()),
            ],
        )
        .await;
        let scope_key = ProfileSlot::from_stored(slot.to_string()).scope_key("title:title-retire");
        run(
            datastore,
            "INSERT INTO scope_indexer_coverage (scope_key, facet, indexer_id, fingerprint,
                                                 searched_at)
             VALUES ({}, 'movie', 'indexer-a', 'fp', '2026-01-01T00:00:00Z')",
            vec![SqlArg::Text(scope_key)],
        )
        .await;
    }

    (dropped, kept)
}

/// What `seed_retire_fixture` leaves once `dropped` is retired.
async fn assert_only_dropped_retired(datastore: &StoreDatastore, kept: &ProfileSlot) {
    assert_eq!(
        texts(
            datastore,
            "SELECT id AS value FROM wanted_items ORDER BY id"
        )
        .await,
        vec!["wanted-kept".to_string(), "wanted-main".to_string()]
    );
    assert_eq!(
        texts(
            datastore,
            "SELECT id || ':' || status AS value FROM pending_releases ORDER BY id"
        )
        .await,
        vec![
            "pending-wanted-dropped:dismissed".to_string(),
            "pending-wanted-kept:waiting".to_string(),
            "pending-wanted-main:waiting".to_string(),
        ]
    );
    assert_eq!(
        texts(
            datastore,
            "SELECT scope_key AS value FROM scope_indexer_coverage ORDER BY scope_key"
        )
        .await,
        vec![
            "title:title-retire".to_string(),
            kept.scope_key("title:title-retire"),
        ]
    );
}

#[tokio::test]
async fn retiring_an_added_profile_leaves_the_main_one_and_other_keys_alone() {
    let (store, datastore) = test_store().await;
    let (dropped, kept) = seed_retire_fixture(&datastore).await;

    let retired = store
        .retire_profile_slot_state(
            &ProfileSlotRetireScope::Title("title-retire".to_string()),
            &dropped,
        )
        .await
        .expect("retire the dropped key");

    assert_eq!(
        (
            retired.wanted_items,
            retired.pending_releases,
            retired.coverage_rows
        ),
        (1, 1, 1)
    );
    assert_only_dropped_retired(&datastore, &kept).await;
}

#[tokio::test]
async fn removing_an_added_profile_retires_its_state_with_it() {
    let (store, datastore) = test_store().await;
    let (_, kept) = seed_retire_fixture(&datastore).await;
    for slot in ["dropped", "kept"] {
        store
            .upsert_library_profile_slot(&library_slot("library-retire", slot, slot, 0))
            .await
            .expect("add the key");
    }

    let removed = store
        .delete_library_profile_slot("library-retire", &key("dropped"))
        .await
        .expect("remove the key");

    assert!(removed);
    assert_only_dropped_retired(&datastore, &kept).await;
}

#[tokio::test]
async fn switching_a_title_key_off_retires_its_state_and_switching_it_on_keeps_it() {
    let (store, datastore) = test_store().await;
    let (_, kept) = seed_retire_fixture(&datastore).await;
    for slot in ["dropped", "kept"] {
        store
            .upsert_library_profile_slot(&library_slot("library-retire", slot, slot, 0))
            .await
            .expect("add the key");
    }

    store
        .upsert_title_profile_slot_override(&title_choice("title-retire", "kept", true, None))
        .await
        .expect("keep the key on");
    store
        .upsert_title_profile_slot_override(&title_choice("title-retire", "dropped", false, None))
        .await
        .expect("switch the key off");

    assert_only_dropped_retired(&datastore, &kept).await;
}

#[tokio::test]
async fn a_bulk_switch_retires_state_keeps_title_choices_and_skips_other_libraries() {
    let (store, datastore) = test_store().await;
    let (dropped, kept) = seed_retire_fixture(&datastore).await;
    insert_title(&datastore, "title-chooser", "library-retire").await;
    insert_library(&datastore, "library-plain").await;
    insert_title(&datastore, "title-plain", "library-plain").await;
    for slot in ["dropped", "kept"] {
        store
            .upsert_library_profile_slot(&library_slot("library-retire", slot, slot, 0))
            .await
            .expect("add the key");
    }
    store
        .upsert_title_profile_slot_override(&title_choice(
            "title-chooser",
            "dropped",
            true,
            Some("profile-remux"),
        ))
        .await
        .expect("fill the key with another profile");
    let ids = ["title-retire", "title-chooser", "title-plain"]
        .map(str::to_string)
        .to_vec();

    // Twelve binds hold one title per statement, so each title takes its own
    // chunk of the one transaction.
    let limit = lower_max_binds_for_tests(12);
    let changed = store
        .set_titles_profile_slot_enabled(&dropped, &ids, false)
        .await
        .expect("switch off");
    drop(limit);
    assert_eq!(
        changed, 2,
        "a title whose library lacks the key gets no choice"
    );
    assert_only_dropped_retired(&datastore, &kept).await;
    assert_eq!(
        store
            .list_title_profile_slot_overrides("title-chooser")
            .await
            .expect("list choices"),
        vec![title_choice(
            "title-chooser",
            "dropped",
            false,
            Some("profile-remux")
        )]
    );
    assert!(
        store
            .list_title_profile_slot_overrides("title-plain")
            .await
            .expect("list choices")
            .is_empty()
    );

    let changed = store
        .set_titles_profile_slot_enabled(&dropped, &ids, true)
        .await
        .expect("switch on");
    assert_eq!(changed, 2);
    let resolved = resolve(&store, &["title-retire", "title-chooser"]).await;
    assert_eq!(
        resolved["title-chooser"],
        vec![
            EffectiveProfileSlot::Main,
            added("dropped", "profile-remux", ProfileSlotPlacement::SameFolder),
            added("kept", "kept", ProfileSlotPlacement::SameFolder),
        ]
    );
    assert_eq!(
        store
            .set_titles_profile_slot_enabled(&dropped, &ids, true)
            .await
            .expect("switch on again"),
        0,
        "titles already on are not written"
    );
}

async fn insert_candidate(datastore: &StoreDatastore, id: &str, profile_slot: &str, state: &str) {
    run(
        datastore,
        "INSERT INTO lifecycle_candidates
            (id, rule_set_id, revision_number, title_id, subject_kind, subject_id, state,
             profile_slot)
         VALUES ({}, 'rule-counted', 1, 'title-one', 'title', {}, {}, {})",
        vec![
            SqlArg::Text(id.to_string()),
            SqlArg::Text(format!("subject-{id}")),
            SqlArg::Text(state.to_string()),
            SqlArg::Text(profile_slot.to_string()),
        ],
    )
    .await;
}

#[tokio::test]
async fn diagnostic_counts_group_libraries_titles_and_lifecycle_candidates() {
    let (store, datastore) = test_store().await;
    for library in [
        "library-two",
        "library-one",
        "library-other",
        "library-none",
    ] {
        insert_library(&datastore, library).await;
    }
    for slot in [
        library_slot("library-two", "first", "profile-first", 0),
        library_slot("library-two", "second", "profile-second", 1),
        library_slot("library-one", "first", "profile-first", 0),
        library_slot("library-other", "second", "profile-second", 0),
    ] {
        store
            .upsert_library_profile_slot(&slot)
            .await
            .expect("add quality profile");
    }
    for (title, library) in [
        ("title-one", "library-two"),
        ("title-two", "library-two"),
        ("title-three", "library-one"),
        ("title-plain", "library-none"),
    ] {
        insert_title(&datastore, title, library).await;
    }
    for choice in [
        title_choice("title-one", "first", false, None),
        title_choice("title-one", "second", false, None),
        title_choice("title-three", "first", true, Some("profile-remux")),
    ] {
        store
            .upsert_title_profile_slot_override(&choice)
            .await
            .expect("store choice");
    }
    run(
        &datastore,
        "INSERT INTO lifecycle_rule_sets (id, name, system_owned, current_revision_number)
         VALUES ('rule-counted', 'rule-counted', 0, 1)",
        vec![],
    )
    .await;
    run(
        &datastore,
        "INSERT INTO lifecycle_rule_revisions
            (id, rule_set_id, revision_number, rego_source, declared_actions_json, source_content_hash)
         VALUES ('rule-counted-revision-1', 'rule-counted', 1, 'package rules', {}, 'hash')",
        vec![SqlArg::Text("{}".to_string())],
    )
    .await;
    let added_key = key("first");
    for (id, slot, state) in [
        ("main", "", "pending"),
        (
            "whole",
            LifecycleEvaluationKey::WHOLE_TITLE_STORED,
            "pending",
        ),
        ("added", added_key.as_str(), "pending"),
        ("added-executing", added_key.as_str(), "executing"),
        ("added-finished", added_key.as_str(), "succeeded"),
        ("main-excluded", "", "excluded"),
    ] {
        insert_candidate(&datastore, id, slot, state).await;
    }

    assert_eq!(
        store
            .libraries_by_added_quality_profile_count()
            .await
            .expect("count libraries"),
        vec![(1, 2), (2, 1)],
        "a library that adds none is not listed"
    );
    assert_eq!(
        store
            .quality_profile_slot_counts()
            .await
            .expect("count titles"),
        QualityProfileSlotCounts {
            titles_in_libraries_with_added: 3,
            titles_with_added_switched_off: 1,
            active_lifecycle_candidates_main: 1,
            active_lifecycle_candidates_whole_title: 1,
            active_lifecycle_candidates_added: 2,
        }
    );
}
