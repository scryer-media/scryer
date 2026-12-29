use super::*;
use scryer_application::identity::refusal;
use scryer_application::{
    AccessChange, AccessGuard, AccessRepository, AdminCensus, GroupDraft, GroupListEntry,
    GroupListParts, MemberListParts,
};
use scryer_domain::{
    AppPermissionMask, GroupMembershipSource, LibraryPermissionMask, PermissionSet, User,
    UserAuthorization,
};

async fn group_store() -> (tempfile::TempDir, SqliteServices, crate::UserStore) {
    let temp = tempfile::tempdir().unwrap();
    let services = SqliteServices::new(
        temp.path()
            .join("permission-groups.db")
            .to_string_lossy()
            .into_owned(),
    )
    .await
    .expect("db should initialize");
    super::lifecycle_rule_sets::seed_rule_libraries(&services.datastore()).await;
    let store = crate::UserStore::new(services.datastore());
    (temp, services, store)
}

fn all_group_parts() -> GroupListParts {
    GroupListParts {
        total: true,
        member_counts: true,
        library_rows: true,
    }
}

fn all_member_parts() -> MemberListParts {
    MemberListParts {
        total: true,
        sources: true,
    }
}

fn allow_all() -> AccessGuard {
    AccessGuard::new(|_: &AdminCensus, _: &AdminCensus| Ok(()))
}

/// Someone must still hold every app permission if anyone did before.
fn keep_an_administrator() -> AccessGuard {
    AccessGuard::new(|before: &AdminCensus, after: &AdminCensus| {
        if before.has_full_admin() && !after.has_full_admin() {
            return Err(AppError::validation_refused(
                refusal::GroupRefusal::LastAdministrator,
                "no administrator left",
            ));
        }
        Ok(())
    })
}

async fn seed_user(store: &crate::UserStore, username: &str) -> User {
    let mut user = User::new_admin(username);
    user.authorization = UserAuthorization::default();
    store
        .create(user, PermissionSet::default())
        .await
        .expect("seed user")
}

async fn set_app(store: &crate::UserStore, user_id: &str, permissions: AppPermissionMask) {
    store
        .apply_access_change(
            AccessChange::SetUserAppPermissions {
                user_id: user_id.to_string(),
                permissions,
            },
            allow_all(),
        )
        .await
        .expect("set app permissions");
}

fn group(
    name: &str,
    app: AppPermissionMask,
    all_libraries: LibraryPermissionMask,
    libraries: &[(&str, LibraryPermissionMask)],
) -> GroupDraft {
    GroupDraft {
        name: name.to_string(),
        description: String::new(),
        permissions: PermissionSet {
            app,
            all_libraries,
            libraries: libraries
                .iter()
                .map(|(id, mask)| ((*id).to_string(), *mask))
                .collect(),
        },
    }
}

async fn create_group(store: &crate::UserStore, group: GroupDraft) -> String {
    let group_id = scryer_domain::Id::new().0;
    store
        .apply_access_change(
            AccessChange::CreateGroup {
                group_id: group_id.clone(),
                group,
            },
            allow_all(),
        )
        .await
        .expect("create group");
    group_id
}

async fn add_members(store: &crate::UserStore, group_id: &str, user_ids: &[&str]) {
    store
        .apply_access_change(
            AccessChange::AddGroupMembers {
                group_id: group_id.to_string(),
                user_ids: user_ids.iter().map(|id| (*id).to_string()).collect(),
            },
            allow_all(),
        )
        .await
        .expect("add members");
}

async fn add_oidc_membership(services: &SqliteServices, group_id: &str, user_id: &str) {
    use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime};
    SqlRuntime::execute_write(
        &services.datastore(),
        "seed_oidc_membership",
        "INSERT INTO permission_group_members (group_id, user_id, source_kind, source_id, created_at)
         VALUES ({}, {}, 'oidc', 'provider-1', {})",
        vec![
            SqlArg::Text(group_id.into()),
            SqlArg::Text(user_id.into()),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await
    .unwrap();
}

fn reason(error: AppError) -> Option<&'static str> {
    error.reason()
}

#[tokio::test]
async fn group_grants_add_up_every_group_of_each_user() {
    let (_temp, _services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let bob = seed_user(&store, "bob").await;
    let carol = seed_user(&store, "carol").await;
    let lists = create_group(
        &store,
        group(
            "Lists",
            AppPermissionMask::MANAGE_LISTS,
            LibraryPermissionMask::VIEW,
            &[("library-1", LibraryPermissionMask::MANAGE_TITLES)],
        ),
    )
    .await;
    let requesters = create_group(
        &store,
        group(
            "Requesters",
            AppPermissionMask::NONE,
            LibraryPermissionMask::NONE,
            &[("library-2", LibraryPermissionMask::REQUEST)],
        ),
    )
    .await;
    add_members(&store, &lists, &[&alice.id, &bob.id]).await;
    add_members(&store, &requesters, &[&alice.id]).await;

    let sets = store
        .permission_sets_for_users(&[alice.id.clone(), bob.id.clone(), carol.id.clone()])
        .await
        .unwrap();
    assert!(!sets.contains_key(&carol.id), "carol holds nothing");
    let alice_grants = &sets[&alice.id].groups;
    assert_eq!(alice_grants.app, AppPermissionMask::MANAGE_LISTS);
    assert_eq!(alice_grants.all_libraries, LibraryPermissionMask::VIEW);
    assert_eq!(
        alice_grants.libraries["library-1"],
        LibraryPermissionMask::MANAGE_TITLES
    );
    assert_eq!(
        alice_grants.libraries["library-2"],
        LibraryPermissionMask::REQUEST
    );
    assert!(!sets[&bob.id].groups.libraries.contains_key("library-2"));
}

#[tokio::test]
async fn memberships_keep_every_source_and_count_each_user_once() {
    let (_temp, services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let family = create_group(
        &store,
        group(
            "Family",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;
    add_members(&store, &family, &[&alice.id]).await;
    add_oidc_membership(&services, &family, &alice.id).await;

    let page = store.list_groups(10, 0, all_group_parts()).await.unwrap();
    assert_eq!(page.total, Some(1));
    let GroupListEntry { member_count, .. } = &page.groups[0];
    assert_eq!(*member_count, Some(1));

    // Parts nobody asked for are not read.
    let bare = store
        .list_groups(10, 0, GroupListParts::default())
        .await
        .unwrap();
    assert_eq!(bare.total, None);
    assert_eq!(bare.groups[0].member_count, None);
    assert_eq!(bare.groups[0].group.name, page.groups[0].group.name);
    let bare = store
        .list_group_members(&family, 10, 0, MemberListParts::default())
        .await
        .unwrap();
    assert_eq!(bare.total, None);
    assert_eq!(bare.members[0].user_id, alice.id);
    assert!(bare.members[0].sources.is_empty());

    let members = store
        .list_group_members(&family, 10, 0, all_member_parts())
        .await
        .unwrap();
    assert_eq!(members.total, Some(1));
    assert_eq!(
        members.members[0].sources,
        vec![
            GroupMembershipSource::Manual,
            GroupMembershipSource::Oidc {
                provider_id: "provider-1".into()
            }
        ]
    );

    // Replacing the user's hand-picked groups leaves the sign-in one.
    store
        .apply_access_change(
            AccessChange::SetUserManualGroups {
                user_id: alice.id.clone(),
                group_ids: Vec::new(),
            },
            allow_all(),
        )
        .await
        .unwrap();
    let memberships = store
        .group_memberships_for_users(std::slice::from_ref(&alice.id))
        .await
        .unwrap();
    assert_eq!(memberships[&alice.id].len(), 1);
    assert_eq!(
        memberships[&alice.id][0].source,
        GroupMembershipSource::Oidc {
            provider_id: "provider-1".into()
        }
    );

    let error = store
        .apply_access_change(
            AccessChange::RemoveGroupMembers {
                group_id: family.clone(),
                user_ids: vec![alice.id.clone()],
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(error),
        Some(refusal::GroupRefusal::MembershipOwnedBySso.code())
    );
}

#[tokio::test]
async fn group_writes_refuse_taken_names_and_unknown_ids() {
    let (_temp, _services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    create_group(
        &store,
        group(
            "Staff",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;

    let taken = store
        .apply_access_change(
            AccessChange::CreateGroup {
                group_id: "group-2".into(),
                group: group(
                    "STAFF",
                    AppPermissionMask::NONE,
                    LibraryPermissionMask::NONE,
                    &[],
                ),
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(taken), Some(refusal::GroupRefusal::NameTaken.code()));

    let unknown_library = store
        .apply_access_change(
            AccessChange::CreateGroup {
                group_id: "group-3".into(),
                group: group(
                    "Other",
                    AppPermissionMask::NONE,
                    LibraryPermissionMask::NONE,
                    &[("library-missing", LibraryPermissionMask::VIEW)],
                ),
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(unknown_library),
        Some(refusal::GroupRefusal::LibraryNotFound.code())
    );

    let unknown_group = store
        .apply_access_change(
            AccessChange::AddGroupMembers {
                group_id: "group-missing".into(),
                user_ids: vec![alice.id.clone()],
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(unknown_group),
        Some(refusal::GroupRefusal::NotFound.code())
    );

    let staff = store
        .list_groups(10, 0, GroupListParts::default())
        .await
        .unwrap()
        .groups[0]
        .group
        .id
        .clone();
    let unknown_user = store
        .apply_access_change(
            AccessChange::AddGroupMembers {
                group_id: staff,
                user_ids: vec!["user-missing".into()],
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(unknown_user),
        Some(refusal::GroupRefusal::MemberNotFound.code())
    );
    assert_eq!(
        store
            .list_groups(10, 0, all_group_parts())
            .await
            .unwrap()
            .total,
        Some(1)
    );
}

#[tokio::test]
async fn the_guard_counts_administrators_whose_permissions_come_from_a_group() {
    let (_temp, _services, store) = group_store().await;
    let owner = seed_user(&store, "owner").await;
    let deputy = seed_user(&store, "deputy").await;
    let full = UserAuthorization::full_admin().app;
    set_app(&store, &owner.id, full).await;
    let admins = create_group(
        &store,
        group("Admins", full, LibraryPermissionMask::NONE, &[]),
    )
    .await;
    add_members(&store, &admins, &[&deputy.id]).await;

    // The deputy is an administrator only through the group, so the owner
    // may step down.
    store
        .apply_access_change(
            AccessChange::SetUserAppPermissions {
                user_id: owner.id.clone(),
                permissions: AppPermissionMask::NONE,
            },
            keep_an_administrator(),
        )
        .await
        .expect("owner steps down while the group keeps an administrator");

    // Now the group holds the last administrator: removing the member,
    // emptying the group's permissions or deleting it is refused, and
    // nothing changes.
    let removal = store
        .apply_access_change(
            AccessChange::RemoveGroupMembers {
                group_id: admins.clone(),
                user_ids: vec![deputy.id.clone()],
            },
            keep_an_administrator(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(removal),
        Some(refusal::GroupRefusal::LastAdministrator.code())
    );

    let emptied = group(
        "Admins",
        AppPermissionMask::NONE,
        LibraryPermissionMask::NONE,
        &[],
    );
    let update = store
        .apply_access_change(
            AccessChange::UpdateGroup {
                group_id: admins.clone(),
                group: emptied,
            },
            keep_an_administrator(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(update),
        Some(refusal::GroupRefusal::LastAdministrator.code())
    );

    let deletion = store
        .apply_access_change(
            AccessChange::DeleteGroup {
                group_id: admins.clone(),
            },
            keep_an_administrator(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        reason(deletion),
        Some(refusal::GroupRefusal::LastAdministrator.code())
    );

    let sets = store
        .permission_sets_for_users(std::slice::from_ref(&deputy.id))
        .await
        .unwrap();
    assert_eq!(sets[&deputy.id].groups.app, full);
    assert!(store.admin_census().await.unwrap().has_full_admin());
}

#[tokio::test]
async fn updating_or_deleting_a_group_reports_its_members() {
    let (_temp, _services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let bob = seed_user(&store, "bob").await;
    let viewers = create_group(
        &store,
        group(
            "Viewers",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;
    add_members(&store, &viewers, &[&alice.id, &bob.id]).await;
    let write = group(
        "Viewers",
        AppPermissionMask::NONE,
        LibraryPermissionMask::NONE,
        &[("library-1", LibraryPermissionMask::VIEW)],
    );
    let mut expected = vec![alice.id.clone(), bob.id.clone()];
    expected.sort();
    let outcome = store
        .apply_access_change(
            AccessChange::UpdateGroup {
                group_id: viewers.clone(),
                group: write,
            },
            allow_all(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.affected_user_ids, expected);
    let stored = store
        .groups_by_ids(std::slice::from_ref(&viewers))
        .await
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(
        stored.permissions.all_libraries,
        LibraryPermissionMask::NONE
    );
    assert_eq!(
        stored.permissions.libraries.get("library-1"),
        Some(&LibraryPermissionMask::VIEW)
    );

    let outcome = store
        .apply_access_change(
            AccessChange::DeleteGroup {
                group_id: viewers.clone(),
            },
            allow_all(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.affected_user_ids, expected);
    assert!(
        store
            .groups_by_ids(std::slice::from_ref(&viewers))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .group_memberships_for_users(&expected)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn two_concurrent_demotions_cannot_both_pass_the_guard() {
    let (_temp, _services, store) = group_store().await;
    let store = Arc::new(store);
    let first = seed_user(&store, "first").await;
    let second = seed_user(&store, "second").await;
    let full = UserAuthorization::full_admin().app;
    set_app(&store, &first.id, full).await;
    set_app(&store, &second.id, full).await;

    let demote = |user_id: String| {
        let store = store.clone();
        tokio::spawn(async move {
            store
                .apply_access_change(
                    AccessChange::SetUserAppPermissions {
                        user_id,
                        permissions: AppPermissionMask::NONE,
                    },
                    keep_an_administrator(),
                )
                .await
        })
    };
    let (left, right) = tokio::join!(demote(first.id.clone()), demote(second.id.clone()));
    let results = [left.unwrap(), right.unwrap()];
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    let refused = results.into_iter().find_map(Result::err).unwrap();
    assert_eq!(
        reason(refused),
        Some(refusal::GroupRefusal::LastAdministrator.code())
    );
    assert!(store.admin_census().await.unwrap().has_full_admin());
}

/// One batched read returns, for each user, exactly what reading that user
/// alone returns: their own set and the sum of their groups' sets, with no
/// other user's rows.
#[tokio::test]
async fn batched_permission_reads_match_the_single_user_reads() {
    let (_temp, _services, store) = group_store().await;
    let emberfall = seed_user(&store, "emberfall").await;
    let cinderwake = seed_user(&store, "cinderwake").await;
    let ashgrove = seed_user(&store, "ashgrove").await;
    let unrequested = seed_user(&store, "unrequested").await;
    set_app(&store, &emberfall.id, AppPermissionMask::MANAGE_LISTS).await;
    set_app(&store, &unrequested.id, AppPermissionMask::MANAGE_USERS).await;
    store
        .apply_access_change(
            AccessChange::SetUserLibraryPermissions {
                user_id: emberfall.id.clone(),
                libraries: [
                    ("library-9".to_string(), LibraryPermissionMask::VIEW),
                    (
                        "library-1".to_string(),
                        LibraryPermissionMask::MANAGE_TITLES,
                    ),
                ]
                .into(),
            },
            allow_all(),
        )
        .await
        .unwrap();
    let viewers = create_group(
        &store,
        group(
            "Viewers",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[("library-2", LibraryPermissionMask::REQUEST)],
        ),
    )
    .await;
    add_members(&store, &viewers, &[&cinderwake.id, &unrequested.id]).await;

    let requested = vec![
        ashgrove.id.clone(),
        cinderwake.id.clone(),
        emberfall.id.clone(),
        emberfall.id.clone(),
        "user-missing".to_string(),
    ];
    let batched = store.permission_sets_for_users(&requested).await.unwrap();
    assert!(!batched.contains_key(&unrequested.id));
    for user_id in &requested {
        let single = store
            .permission_sets_for_users(std::slice::from_ref(user_id))
            .await
            .unwrap();
        assert_eq!(
            batched.get(user_id),
            single.get(user_id),
            "permissions for {user_id}"
        );
    }
    let emberfall_sets = &batched[&emberfall.id];
    assert_eq!(emberfall_sets.own.app, AppPermissionMask::MANAGE_LISTS);
    assert_eq!(emberfall_sets.own.libraries.len(), 2);
    assert!(emberfall_sets.groups.is_empty());
    let cinderwake_sets = &batched[&cinderwake.id];
    assert!(cinderwake_sets.own.is_empty());
    assert_eq!(
        cinderwake_sets.groups.all_libraries,
        LibraryPermissionMask::VIEW
    );
    assert!(
        store
            .permission_sets_for_users(&[])
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn creating_a_user_fails_as_a_whole_when_its_permissions_cannot_be_written() {
    use scryer_infrastructure_sql::runtime::SqlRuntime;
    let (_temp, services, store) = group_store().await;
    SqlRuntime::execute_write(
        &services.datastore(),
        "reject_permission_rows",
        "CREATE TRIGGER reject_permission_rows BEFORE INSERT ON permission_set_libraries
         BEGIN SELECT RAISE(ABORT, 'fixture permission failure'); END",
        vec![],
    )
    .await
    .unwrap();
    let mut user = User::new_admin("half-created");
    user.authorization = UserAuthorization::default();
    let permissions = PermissionSet {
        libraries: [("library-1".to_string(), LibraryPermissionMask::VIEW)].into(),
        ..PermissionSet::default()
    };
    assert!(store.create(user, permissions).await.is_err());
    assert!(
        store
            .get_by_username("half-created")
            .await
            .unwrap()
            .is_none()
    );
}

/// A change that would leave everything as it is writes nothing and
/// reports nobody as affected; one that changes something reports exactly
/// who it changed.
#[tokio::test]
async fn unchanged_access_changes_affect_nobody() {
    let (_temp, _services, store) = group_store().await;
    let ada = seed_user(&store, "unchanged-ada").await;
    let bo = seed_user(&store, "unchanged-bo").await;
    let apply = |change: AccessChange| {
        let store = &store;
        async move {
            store
                .apply_access_change(change, allow_all())
                .await
                .expect("apply change")
                .affected_user_ids
        }
    };
    let lists = PermissionSet {
        app: AppPermissionMask::MANAGE_LISTS,
        ..PermissionSet::default()
    };
    let set_lists = || AccessChange::SetUserPermissions {
        user_id: ada.id.clone(),
        permissions: lists.clone(),
    };
    assert_eq!(apply(set_lists()).await, vec![ada.id.clone()]);
    assert!(apply(set_lists()).await.is_empty());
    assert!(
        apply(AccessChange::SetUserAppPermissions {
            user_id: ada.id.clone(),
            permissions: AppPermissionMask::MANAGE_LISTS,
        })
        .await
        .is_empty()
    );
    assert!(
        apply(AccessChange::SetUserPermissions {
            user_id: bo.id.clone(),
            permissions: PermissionSet::default(),
        })
        .await
        .is_empty(),
        "an empty set for a user holding nothing changes nothing"
    );

    let viewers = group(
        "Unchanged viewers",
        AppPermissionMask::NONE,
        LibraryPermissionMask::from_permissions([scryer_domain::LibraryPermission::View]),
        &[],
    );
    let group_id = create_group(&store, viewers.clone()).await;
    assert_eq!(
        apply(AccessChange::AddGroupMembers {
            group_id: group_id.clone(),
            user_ids: vec![ada.id.clone()],
        })
        .await,
        vec![ada.id.clone()]
    );
    assert_eq!(
        apply(AccessChange::AddGroupMembers {
            group_id: group_id.clone(),
            user_ids: vec![ada.id.clone(), bo.id.clone()],
        })
        .await,
        vec![bo.id.clone()],
        "only the member who was not in the group yet is affected"
    );
    let renamed = GroupDraft {
        name: "Renamed viewers".to_string(),
        description: "same permissions".to_string(),
        ..viewers
    };
    assert!(
        apply(AccessChange::UpdateGroup {
            group_id: group_id.clone(),
            group: renamed,
        })
        .await
        .is_empty(),
        "a new name changes nobody's access"
    );
    assert!(
        apply(AccessChange::SetUserManualGroups {
            user_id: ada.id.clone(),
            group_ids: vec![group_id.clone()],
        })
        .await
        .is_empty()
    );
    assert_eq!(
        apply(AccessChange::SetUserManualGroups {
            user_id: ada.id.clone(),
            group_ids: Vec::new(),
        })
        .await,
        vec![ada.id.clone()]
    );
}
