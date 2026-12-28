//! Role writes keep to the quality profile of the files they name: a file
//! kept for another quality profile of the same title neither loses nor
//! takes a role.

use super::*;

use scryer_application::{EpisodeFileReassignOutcome, EpisodeFileReassignRequest};
use scryer_infrastructure_datastore::SqliteServices;

const SERIES: &str = "title-dual-series";
const MOVIE: &str = "title-dual-movie";

/// A file in `file_episode_map` or `media_files`: id, role, quality profile.
type RoleRow = (String, String, String);

async fn services() -> (SqliteServices, MediaFileStore) {
    let services = SqliteServices::new(":memory:")
        .await
        .expect("db should initialize");
    for (id, facet, root) in [
        (SERIES, "series", "/data/series"),
        (MOVIE, "movie", "/data/movies"),
    ] {
        sqlx::query(
            "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                 external_ids, created_at, library_id, root_folder_id)
             VALUES (?, ?, ?, ?, 1, 'active', '[]', '[]', '2026-01-01T00:00:00Z', ?, ?)",
        )
        .bind(id)
        .bind(format!("Dual Profile {facet}"))
        .bind(id)
        .bind(facet)
        .bind(format!("{facet}_default_library"))
        .bind(scryer_domain::root_folder_id_for_path(root))
        .execute(services.pool())
        .await
        .expect("title should insert");
    }
    for number in 1..=2 {
        sqlx::query(
            "INSERT INTO episodes (id, title_id, episode_type, episode_number, season_number,
                                   created_at)
             VALUES (?, ?, 'standard', ?, '1', '2026-01-01T00:00:00Z')",
        )
        .bind(episode(number))
        .bind(SERIES)
        .bind(number.to_string())
        .execute(services.pool())
        .await
        .expect("episode should insert");
    }
    let store = MediaFileStore::new(services.datastore());
    (services, store)
}

fn episode(number: u32) -> String {
    format!("episode-dual-{number}")
}

fn uhd() -> ProfileSlot {
    ProfileSlot::parse_added("q00000000000000a1").expect("generated form")
}

fn path_of(name: &str) -> String {
    format!("/synthetic/Dual Profile/{name}.mkv")
}

async fn add_file(
    store: &MediaFileStore,
    title_id: &str,
    name: &str,
    profile_slot: &ProfileSlot,
) -> String {
    store
        .insert_media_file(&InsertMediaFileInput {
            title_id: title_id.to_string(),
            file_path: path_of(name),
            size_bytes: 1_000,
            profile_slot: profile_slot.clone(),
            ..Default::default()
        })
        .await
        .expect("media file should insert")
}

async fn add_episode_file(
    store: &MediaFileStore,
    name: &str,
    profile_slot: &ProfileSlot,
    episodes: &[u32],
) -> String {
    let file_id = add_file(store, SERIES, name, profile_slot).await;
    for number in episodes {
        store
            .link_file_to_episode(&file_id, &episode(*number))
            .await
            .expect("file should link");
    }
    file_id
}

async fn episode_roles(services: &SqliteServices, number: u32) -> Vec<RoleRow> {
    sqlx::query_as::<_, RoleRow>(
        "SELECT file_id, role, profile_slot FROM file_episode_map
          WHERE episode_id = ? ORDER BY file_id",
    )
    .bind(episode(number))
    .fetch_all(services.pool())
    .await
    .expect("episode links should load")
}

async fn title_roles(services: &SqliteServices, title_id: &str) -> Vec<RoleRow> {
    sqlx::query_as::<_, RoleRow>(
        "SELECT id, role, profile_slot FROM media_files WHERE title_id = ? ORDER BY id",
    )
    .bind(title_id)
    .fetch_all(services.pool())
    .await
    .expect("media files should load")
}

fn row(file_id: &str, role: &str, profile_slot: &ProfileSlot) -> RoleRow {
    (
        file_id.to_string(),
        role.to_string(),
        profile_slot.as_str().to_string(),
    )
}

fn sorted(mut rows: Vec<RoleRow>) -> Vec<RoleRow> {
    rows.sort();
    rows
}

#[tokio::test]
async fn an_episode_has_one_primary_per_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let uhd_a = add_episode_file(&store, "uhd-a", &uhd(), &[1]).await;
    // Links take their file's quality profile.
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&main_a, "additional", &main),
            row(&uhd_a, "additional", &uhd()),
        ])
    );

    for primary in [&main_a, &uhd_a] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(1), primary, &[])
            .await
            .expect("each quality profile takes its own primary");
    }
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&main_a, "primary", &main),
            row(&uhd_a, "primary", &uhd())
        ])
    );

    // A new main file takes over the main role only.
    let main_b = add_episode_file(&store, "main-b", &main, &[1]).await;
    store
        .set_media_file_roles_for_episode(
            SERIES,
            &episode(1),
            &main_b,
            std::slice::from_ref(&main_a),
        )
        .await
        .expect("main roles change");
    let settled = sorted(vec![
        row(&main_a, "additional", &main),
        row(&main_b, "primary", &main),
        row(&uhd_a, "primary", &uhd()),
    ]);
    assert_eq!(episode_roles(&services, 1).await, settled);

    // An id from another quality profile is refused and nothing changes.
    store
        .set_media_file_roles_for_episode(
            SERIES,
            &episode(1),
            &main_a,
            std::slice::from_ref(&uhd_a),
        )
        .await
        .expect_err("a file of another quality profile is refused");
    assert_eq!(episode_roles(&services, 1).await, settled);

    // A second primary in the same quality profile is still refused.
    sqlx::query("UPDATE file_episode_map SET role = 'primary' WHERE file_id = ?")
        .bind(&main_a)
        .execute(services.pool())
        .await
        .expect_err("one primary per episode and quality profile");
    assert_eq!(episode_roles(&services, 1).await, settled);
}

#[tokio::test]
async fn a_primary_for_several_episodes_keeps_to_its_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1, 2]).await;
    let uhd_a = add_episode_file(&store, "uhd-a", &uhd(), &[1, 2]).await;
    let episodes = [episode(1), episode(2)];
    for primary in [&main_a, &uhd_a] {
        store
            .set_primary_media_file_for_episodes(SERIES, &episodes, primary)
            .await
            .expect("each quality profile takes its own primary");
    }
    let main_b = add_episode_file(&store, "main-b", &main, &[1, 2]).await;
    store
        .set_primary_media_file_for_episodes(SERIES, &episodes, &main_b)
        .await
        .expect("main roles change");
    for number in 1..=2 {
        assert_eq!(
            episode_roles(&services, number).await,
            sorted(vec![
                row(&main_a, "additional", &main),
                row(&main_b, "primary", &main),
                row(&uhd_a, "primary", &uhd()),
            ])
        );
    }
}

#[tokio::test]
async fn a_movie_has_one_primary_per_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_file(&store, MOVIE, "movie-main-a", &main).await;
    let main_b = add_file(&store, MOVIE, "movie-main-b", &main).await;
    let uhd_a = add_file(&store, MOVIE, "movie-uhd-a", &uhd()).await;

    store
        .set_media_file_roles_for_title(MOVIE, &uhd_a, &[])
        .await
        .expect("the added quality profile takes its primary");
    store
        .set_media_file_roles_for_title(MOVIE, &main_a, std::slice::from_ref(&main_b))
        .await
        .expect("the main quality profile takes its primary");
    let settled = sorted(vec![
        row(&main_a, "primary", &main),
        row(&main_b, "additional", &main),
        row(&uhd_a, "primary", &uhd()),
    ]);
    assert_eq!(title_roles(&services, MOVIE).await, settled);

    store
        .set_media_file_roles_for_title(MOVIE, &main_b, &[main_a.clone(), uhd_a.clone()])
        .await
        .expect_err("a file of another quality profile is refused");
    assert_eq!(title_roles(&services, MOVIE).await, settled);
}

#[tokio::test]
async fn an_upgrade_hands_its_role_on_within_its_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let uhd_a = add_episode_file(&store, "uhd-a", &uhd(), &[1]).await;
    for primary in [&main_a, &uhd_a] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(1), primary, &[])
            .await
            .expect("each quality profile takes its own primary");
    }

    let uhd_b = add_episode_file(&store, "uhd-b-staged", &uhd(), &[1]).await;
    store
        .replace_media_file_for_upgrade(&uhd_a, &uhd_b, &path_of("uhd-a"), &[])
        .await
        .expect("the replacement takes over");
    let settled = sorted(vec![
        row(&main_a, "primary", &main),
        row(&uhd_b, "primary", &uhd()),
    ]);
    assert_eq!(episode_roles(&services, 1).await, settled);
    assert_eq!(
        store
            .get_media_file_by_id(&uhd_b)
            .await
            .expect("read the replacement")
            .map(|file| (file.file_path, file.profile_slot)),
        Some((path_of("uhd-a"), uhd()))
    );

    // A replacement from another quality profile is refused and the old row
    // stays.
    let main_c = add_episode_file(&store, "main-c-staged", &main, &[1]).await;
    store
        .replace_media_file_for_upgrade(&uhd_b, &main_c, &path_of("uhd-a"), &[])
        .await
        .expect_err("a replacement of another quality profile is refused");
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&main_a, "primary", &main),
            row(&main_c, "additional", &main),
            row(&uhd_b, "primary", &uhd()),
        ])
    );
}

/// A two-episode replacement for two single-episode primaries takes the
/// primary role of both episodes in the swap. The other replaced file steps
/// down; another quality profile's primary for the same episode keeps its
/// role even when it is named.
#[tokio::test]
async fn a_multi_episode_upgrade_inherits_the_role_of_every_file_it_replaces() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let main_b = add_episode_file(&store, "main-b", &main, &[2]).await;
    let uhd_b = add_episode_file(&store, "uhd-b", &uhd(), &[2]).await;
    for (number, primary) in [(1, &main_a), (2, &main_b), (2, &uhd_b)] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(number), primary, &[])
            .await
            .expect("each file is its episode's primary");
    }

    let replacement = add_episode_file(&store, "main-r-staged", &main, &[1, 2]).await;
    store
        .replace_media_file_for_upgrade(
            &main_a,
            &replacement,
            &path_of("main-r"),
            &[main_b.clone(), uhd_b.clone()],
        )
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 1).await,
        vec![row(&replacement, "primary", &main)]
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        sorted(vec![
            row(&main_b, "additional", &main),
            row(&replacement, "primary", &main),
            row(&uhd_b, "primary", &uhd()),
        ])
    );
}

/// A two-episode replacement for a single-episode primary is also primary
/// for its other episode when that episode has no primary in its quality
/// profile. Another quality profile's primary there keeps its role.
#[tokio::test]
async fn a_multi_episode_upgrade_is_primary_for_an_episode_it_fills() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    // A season, so the episodes are scopes acquisition can find missing.
    sqlx::query(
        "INSERT INTO collections (id, title_id, collection_type, collection_index, created_at)
         VALUES ('collection-dual-1', ?, 'season', '1', '2026-01-01T00:00:00Z')",
    )
    .bind(SERIES)
    .execute(services.pool())
    .await
    .expect("season should insert");
    sqlx::query(
        "UPDATE episodes SET collection_id = 'collection-dual-1', monitored = 1
          WHERE title_id = ?",
    )
    .bind(SERIES)
    .execute(services.pool())
    .await
    .expect("episodes should join the season");
    // The reads acquisition derives its wanted episodes from: the main
    // profile's search candidates (respecting title monitoring, as the
    // background walk does) and the plain missing-scope sweep.
    let missing_episodes = || async {
        let mut by_read = Vec::new();
        for candidates in [
            store
                .list_missing_scope_candidates_for_search(Some(SERIES), true, true)
                .await
                .expect("search candidates should load"),
            store
                .list_missing_scope_candidates_for_title(Some(SERIES))
                .await
                .expect("missing scopes should load"),
        ] {
            let mut ids = candidates
                .episodes
                .into_iter()
                .map(|candidate| candidate.episode_id)
                .collect::<Vec<_>>();
            ids.sort();
            by_read.push(ids);
        }
        assert_eq!(by_read[0], by_read[1], "both reads agree");
        by_read.remove(0)
    };
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let uhd_b = add_episode_file(&store, "uhd-b", &uhd(), &[2]).await;
    for (number, primary) in [(1, &main_a), (2, &uhd_b)] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(number), primary, &[])
            .await
            .expect("each file is its episode's primary");
    }

    let replacement = add_episode_file(&store, "main-r-staged", &main, &[1, 2]).await;
    // Only another quality profile holds episode 2: the main one misses it.
    assert_eq!(missing_episodes().await, vec![episode(2)]);
    store
        .replace_media_file_for_upgrade(&main_a, &replacement, &path_of("main-r"), &[])
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 1).await,
        vec![row(&replacement, "primary", &main)]
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        sorted(vec![
            row(&replacement, "primary", &main),
            row(&uhd_b, "primary", &uhd()),
        ])
    );
    assert!(
        missing_episodes().await.is_empty(),
        "an episode the upgrade filled is not missing"
    );
    // The replacement holds a primary link, so its title role is primary.
    let title_role: String = sqlx::query_scalar("SELECT role FROM media_files WHERE id = ?")
        .bind(&replacement)
        .fetch_one(services.pool())
        .await
        .expect("replacement role");
    assert_eq!(title_role, "primary");
}

/// With no primary for an episode, a file that replaces an additional one is
/// additional there and for the title. A file that replaces a primary is
/// primary for that file's episode only: an episode where it replaces an
/// additional file, or where an unreplaced additional file is alone, gets no
/// primary.
#[tokio::test]
async fn an_upgrade_of_an_additional_file_stays_additional() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let old = add_episode_file(&store, "main-old", &main, &[1]).await;
    let bystander = add_episode_file(&store, "main-bystander", &main, &[1]).await;
    let staged = add_episode_file(&store, "main-new-staged", &main, &[1]).await;
    // An import records each of these as additional for the title.
    sqlx::query("UPDATE media_files SET role = 'additional' WHERE title_id = ?")
        .bind(SERIES)
        .execute(services.pool())
        .await
        .expect("title roles should update");
    store
        .replace_media_file_for_upgrade(&old, &staged, &path_of("main-old"), &[])
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&bystander, "additional", &main),
            row(&staged, "additional", &main),
        ])
    );
    assert_eq!(
        title_roles(&services, SERIES).await,
        sorted(vec![
            row(&bystander, "additional", &main),
            row(&staged, "additional", &main),
        ])
    );

    let primary = add_episode_file(&store, "main-primary", &main, &[2]).await;
    store
        .set_media_file_roles_for_episode(SERIES, &episode(2), &primary, &[])
        .await
        .expect("the operator picks a primary for episode 2");
    let both = add_episode_file(&store, "main-both-staged", &main, &[1, 2]).await;
    store
        .replace_media_file_for_upgrade(
            &primary,
            &both,
            &path_of("main-primary"),
            std::slice::from_ref(&staged),
        )
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&both, "additional", &main),
            row(&bystander, "additional", &main),
            row(&staged, "additional", &main),
        ])
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        vec![row(&both, "primary", &main)]
    );
}

/// An episode that already has a primary in the replacement's quality
/// profile, from a file the upgrade does not replace, keeps it.
#[tokio::test]
async fn a_multi_episode_upgrade_leaves_a_primary_it_does_not_replace() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let main_b = add_episode_file(&store, "main-b", &main, &[2]).await;
    for (number, primary) in [(1, &main_a), (2, &main_b)] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(number), primary, &[])
            .await
            .expect("each file is its episode's primary");
    }

    let replacement = add_episode_file(&store, "main-r-staged", &main, &[1, 2]).await;
    store
        .replace_media_file_for_upgrade(&main_a, &replacement, &path_of("main-r"), &[])
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 2).await,
        sorted(vec![
            row(&main_b, "primary", &main),
            row(&replacement, "additional", &main),
        ])
    );
}

/// A replaced file keeps its role for an episode the replacement does not
/// hold.
#[tokio::test]
async fn a_replaced_file_keeps_its_role_where_the_replacement_has_no_link() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let main_b = add_episode_file(&store, "main-b", &main, &[2]).await;
    for (number, primary) in [(1, &main_a), (2, &main_b)] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(number), primary, &[])
            .await
            .expect("each file is its episode's primary");
    }

    let replacement = add_episode_file(&store, "main-r-staged", &main, &[1]).await;
    store
        .replace_media_file_for_upgrade(
            &main_a,
            &replacement,
            &path_of("main-r"),
            std::slice::from_ref(&main_b),
        )
        .await
        .expect("the replacement takes over");
    assert_eq!(
        episode_roles(&services, 1).await,
        vec![row(&replacement, "primary", &main)]
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        vec![row(&main_b, "primary", &main)]
    );
}

#[tokio::test]
async fn reassigning_a_file_settles_roles_within_its_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let moving = add_episode_file(&store, "moving", &main, &[1]).await;
    let uhd_left = add_episode_file(&store, "uhd-left", &uhd(), &[1]).await;
    let uhd_holder = add_episode_file(&store, "uhd-holder", &uhd(), &[2]).await;
    store
        .set_media_file_roles_for_episode(SERIES, &episode(1), &moving, &[])
        .await
        .expect("moving is the main primary");
    store
        .set_media_file_roles_for_episode(SERIES, &episode(2), &uhd_holder, &[])
        .await
        .expect("the holder is the added primary");

    let outcome = store
        .reassign_file_episode_links(&EpisodeFileReassignRequest {
            file_id: moving.clone(),
            title_id: SERIES.to_string(),
            episode_ids: vec![episode(2)],
            replace: false,
        })
        .await
        .expect("reassignment should commit");
    let EpisodeFileReassignOutcome::Reassigned(reassignment) = outcome else {
        panic!("another quality profile's primary is no conflict: {outcome:?}");
    };
    assert!(reassignment.demoted_links.is_empty());
    assert_eq!(
        episode_roles(&services, 1).await,
        vec![row(&uhd_left, "additional", &uhd())]
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        sorted(vec![
            row(&moving, "primary", &main),
            row(&uhd_holder, "primary", &uhd())
        ])
    );

    store
        .restore_file_episode_links(&reassignment)
        .await
        .expect("restore should commit");
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&moving, "primary", &main),
            row(&uhd_left, "additional", &uhd())
        ])
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        vec![row(&uhd_holder, "primary", &uhd())]
    );
}

#[tokio::test]
async fn scanned_and_claimed_files_keep_their_quality_profile() {
    let (services, store) = services().await;
    let scanned = InsertMediaFileInput {
        title_id: SERIES.to_string(),
        file_path: path_of("scanned-uhd"),
        size_bytes: 1_000,
        profile_slot: uhd(),
        ..Default::default()
    };
    let scanned_id = store
        .insert_scanned_media_file_if_missing(&scanned, &[episode(1)])
        .await
        .expect("scan insert")
        .expect("the file was new");
    assert_eq!(
        episode_roles(&services, 1).await,
        vec![row(&scanned_id, "additional", &uhd())]
    );

    let associations = MediaFileAssociations {
        episode_ids: vec![episode(1)],
        series_movie_link_ids: Vec::new(),
    };
    store
        .claim_import_destination(
            &InsertMediaFileInput {
                profile_slot: ProfileSlot::main(),
                ..scanned.clone()
            },
            &associations,
            None,
        )
        .await
        .expect_err("a row of another quality profile is not reclaimed");
    let claimed = store
        .claim_import_destination(&scanned, &associations, None)
        .await
        .expect("a row of the same quality profile is reused");
    assert_eq!(claimed.media_file_id, scanned_id);
    assert_eq!(claimed.disposition, MediaFileCatalogDisposition::Reused);
    assert_eq!(
        title_roles(&services, SERIES)
            .await
            .into_iter()
            .map(|(id, _, profile_slot)| (id, profile_slot))
            .collect::<Vec<_>>(),
        vec![(scanned_id, uhd().as_str().to_string())]
    );
}

#[tokio::test]
async fn links_written_for_a_new_import_or_a_link_replacement_take_the_file_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let associations = MediaFileAssociations {
        episode_ids: vec![episode(1)],
        series_movie_link_ids: Vec::new(),
    };
    let mut claimed = Vec::new();
    for (name, profile_slot) in [("quiet-harbor-main", &main), ("quiet-harbor-uhd", &uhd())] {
        let file = store
            .claim_import_destination(
                &InsertMediaFileInput {
                    title_id: SERIES.to_string(),
                    file_path: path_of(name),
                    size_bytes: 1_000,
                    profile_slot: profile_slot.clone(),
                    ..Default::default()
                },
                &associations,
                None,
            )
            .await
            .expect("a new import destination is claimed");
        assert_eq!(file.disposition, MediaFileCatalogDisposition::Created);
        claimed.push(file.media_file_id);
    }
    let (main_file, uhd_file) = (&claimed[0], &claimed[1]);
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(main_file, "additional", &main),
            row(uhd_file, "additional", &uhd()),
        ])
    );

    for file_id in [main_file, uhd_file] {
        let replaced = store
            .replace_file_episode_links(file_id, &[episode(1)], &[episode(1), episode(2)])
            .await
            .expect("links are replaced");
        assert_eq!(replaced, EpisodeLinkReplacement::Replaced);
    }
    assert_eq!(
        episode_roles(&services, 2).await,
        sorted(vec![
            row(main_file, "additional", &main),
            row(uhd_file, "additional", &uhd()),
        ])
    );
}

#[tokio::test]
async fn an_upgrade_never_replaces_a_file_of_another_quality_profile() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_episode_file(&store, "main-a", &main, &[1]).await;
    let uhd_a = add_episode_file(&store, "uhd-a", &uhd(), &[1]).await;
    for primary in [&main_a, &uhd_a] {
        store
            .set_media_file_roles_for_episode(SERIES, &episode(1), primary, &[])
            .await
            .expect("each quality profile takes its own primary");
    }
    let paths = || async {
        sqlx::query_as::<_, (String, String)>(
            "SELECT id, file_path FROM media_files WHERE title_id = ? ORDER BY id",
        )
        .bind(SERIES)
        .fetch_all(services.pool())
        .await
        .expect("paths should load")
    };
    let links_before = episode_roles(&services, 1).await;
    let files_before = title_roles(&services, SERIES).await;
    let paths_before = paths().await;

    let error = store
        .replace_media_file_for_upgrade(&main_a, &uhd_a, &path_of("renamed"), &[])
        .await
        .expect_err("a file of another quality profile never replaces the main one");
    assert_eq!(
        error.validation_reason(),
        Some(scryer_application::error_reasons::profile_slots::ProfileSlotsReason::ReplacementOtherProfile.code())
    );
    assert_eq!(episode_roles(&services, 1).await, links_before);
    assert_eq!(title_roles(&services, SERIES).await, files_before);
    assert_eq!(paths().await, paths_before);
}

async fn move_to(
    store: &MediaFileStore,
    title_id: &str,
    file_id: &str,
    from: &ProfileSlot,
    to: &ProfileSlot,
) -> scryer_application::MediaFileProfileMove {
    match store
        .move_media_file_profile_slot(&scryer_application::MediaFileProfileMoveRequest {
            file_id: file_id.to_string(),
            title_id: title_id.to_string(),
            from_profile_slot: from.clone(),
            to_profile_slot: to.clone(),
        })
        .await
        .expect("move")
    {
        scryer_application::MediaFileProfileMoveOutcome::Moved(moved) => moved,
        stale => panic!("the move went stale: {stale:?}"),
    }
}

#[tokio::test]
async fn a_restored_movie_file_comes_back_additional_beside_a_new_primary() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let main_a = add_file(&store, MOVIE, "movie-main-a", &main).await;
    store
        .set_media_file_roles_for_title(MOVIE, &main_a, &[])
        .await
        .expect("main takes its primary");

    // Nothing changed while the file was away: it comes back as it was.
    let moved = move_to(&store, MOVIE, &main_a, &main, &uhd()).await;
    let restore = store
        .restore_media_file_profile_slot(&moved)
        .await
        .expect("restore");
    assert!(!restore.returned_as_additional);
    assert_eq!(
        title_roles(&services, MOVIE).await,
        vec![row(&main_a, "primary", &main)]
    );

    // Main gains a primary while the file is away; the file comes back
    // additional and the newcomer keeps its role.
    let moved = move_to(&store, MOVIE, &main_a, &main, &uhd()).await;
    let main_b = add_file(&store, MOVIE, "movie-main-b", &main).await;
    store
        .set_media_file_roles_for_title(MOVIE, &main_b, &[])
        .await
        .expect("main takes a new primary");
    let restore = store
        .restore_media_file_profile_slot(&moved)
        .await
        .expect("restore");
    assert!(restore.returned_as_additional);
    assert_eq!(
        title_roles(&services, MOVIE).await,
        sorted(vec![
            row(&main_a, "additional", &main),
            row(&main_b, "primary", &main),
        ])
    );
}

#[tokio::test]
async fn a_restored_episode_file_comes_back_additional_only_where_main_gained_a_primary() {
    let (services, store) = services().await;
    let main = ProfileSlot::main();
    let episodes = [episode(1), episode(2)];
    let main_a = add_episode_file(&store, "main-a", &main, &[1, 2]).await;
    store
        .set_primary_media_file_for_episodes(SERIES, &episodes, &main_a)
        .await
        .expect("main takes its primary");

    let moved = move_to(&store, SERIES, &main_a, &main, &uhd()).await;
    let main_b = add_episode_file(&store, "main-b", &main, &[1]).await;
    store
        .set_media_file_roles_for_episode(SERIES, &episode(1), &main_b, &[])
        .await
        .expect("main takes a new primary for episode 1");
    let restore = store
        .restore_media_file_profile_slot(&moved)
        .await
        .expect("restore");
    assert!(restore.returned_as_additional);
    assert_eq!(
        episode_roles(&services, 1).await,
        sorted(vec![
            row(&main_a, "additional", &main),
            row(&main_b, "primary", &main),
        ])
    );
    assert_eq!(
        episode_roles(&services, 2).await,
        vec![row(&main_a, "primary", &main)]
    );
}
