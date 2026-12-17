use super::*;
use scryer_application::groups::{GroupListEntry, group_name_key, refusal};
use scryer_application::{
    AccessChange, AccessGuard, AdminCensus, GroupWrite, PermissionGroupRepository,
};
use scryer_domain::{
    AppPermissionMask, GroupMembershipSource, LibraryPermissionMask, User, UserAuthorization,
};
use std::collections::BTreeMap;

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

fn allow_all() -> AccessGuard {
    Arc::new(|_: &AdminCensus, _: &AdminCensus| Ok(()))
}

/// Someone must still hold every app permission if anyone did before.
fn keep_an_administrator() -> AccessGuard {
    Arc::new(|before: &AdminCensus, after: &AdminCensus| {
        if before.has_full_admin() && !after.has_full_admin() {
            return Err(AppError::validation_refused(
                refusal::LAST_ADMINISTRATOR,
                "no administrator left",
            ));
        }
        Ok(())
    })
}

async fn seed_user(store: &crate::UserStore, username: &str) -> User {
    let mut user = User::new_admin(username);
    user.authorization = UserAuthorization::default();
    store.create(user).await.expect("seed user")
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

fn group_write(
    name: &str,
    app: AppPermissionMask,
    all_libraries: LibraryPermissionMask,
    libraries: &[(&str, LibraryPermissionMask)],
) -> GroupWrite {
    GroupWrite {
        id: scryer_domain::Id::new().0,
        name: name.to_string(),
        name_key: group_name_key(name),
        description: String::new(),
        app_permissions: app,
        all_libraries_permissions: all_libraries,
        library_permissions: libraries
            .iter()
            .map(|(id, mask)| ((*id).to_string(), *mask))
            .collect::<BTreeMap<_, _>>(),
    }
}

async fn create_group(store: &crate::UserStore, write: GroupWrite) -> String {
    let id = write.id.clone();
    store
        .apply_access_change(AccessChange::CreateGroup(write), allow_all())
        .await
        .expect("create group");
    id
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
    let (_temp, services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let bob = seed_user(&store, "bob").await;
    let carol = seed_user(&store, "carol").await;
    let lists = create_group(
        &store,
        group_write(
            "Lists",
            AppPermissionMask::MANAGE_LISTS,
            LibraryPermissionMask::VIEW,
            &[("library-1", LibraryPermissionMask::MANAGE_TITLES)],
        ),
    )
    .await;
    let requesters = create_group(
        &store,
        group_write(
            "Requesters",
            AppPermissionMask::NONE,
            LibraryPermissionMask::NONE,
            &[("library-2", LibraryPermissionMask::REQUEST)],
        ),
    )
    .await;
    add_members(&store, &lists, &[&alice.id, &bob.id]).await;
    add_members(&store, &requesters, &[&alice.id]).await;

    let grants = store
        .group_grants_for_users(&[alice.id.clone(), bob.id.clone(), carol.id.clone()])
        .await
        .unwrap();
    assert!(!grants.contains_key(&carol.id), "carol is in no group");
    let alice_grants = &grants[&alice.id];
    assert_eq!(alice_grants.app, AppPermissionMask::MANAGE_LISTS);
    assert_eq!(alice_grants.all_libraries, LibraryPermissionMask::VIEW);
    assert_eq!(
        alice_grants.libraries["library-1"],
        LibraryPermissionMask::MANAGE_TITLES.with_request_shadowing()
    );
    assert_eq!(
        alice_grants.libraries["library-2"],
        LibraryPermissionMask::REQUEST.with_request_shadowing()
    );
    assert!(!grants[&bob.id].libraries.contains_key("library-2"));
}

#[tokio::test]
async fn memberships_keep_every_source_and_count_each_user_once() {
    let (_temp, services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let group = create_group(
        &store,
        group_write(
            "Family",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;
    add_members(&store, &group, &[&alice.id]).await;
    add_oidc_membership(&services, &group, &alice.id).await;

    let page = store.list_groups(10, 0).await.unwrap();
    assert_eq!(page.total, 1);
    let GroupListEntry { member_count, .. } = &page.groups[0];
    assert_eq!(*member_count, 1);

    let members = store.list_group_members(&group, 10, 0).await.unwrap();
    assert_eq!(members.total, 1);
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
                group_id: group.clone(),
                user_ids: vec![alice.id.clone()],
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(error), Some(refusal::MEMBERSHIP_OWNED_BY_SSO));
}

#[tokio::test]
async fn group_writes_refuse_taken_names_and_unknown_ids() {
    let (_temp, _services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    create_group(
        &store,
        group_write(
            "Staff",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;

    let taken = store
        .apply_access_change(
            AccessChange::CreateGroup(group_write(
                "  STAFF ",
                AppPermissionMask::NONE,
                LibraryPermissionMask::NONE,
                &[],
            )),
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(taken), Some(refusal::NAME_TAKEN));

    let unknown_library = store
        .apply_access_change(
            AccessChange::CreateGroup(group_write(
                "Other",
                AppPermissionMask::NONE,
                LibraryPermissionMask::NONE,
                &[("library-missing", LibraryPermissionMask::VIEW)],
            )),
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(unknown_library), Some(refusal::LIBRARY_NOT_FOUND));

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
    assert_eq!(reason(unknown_group), Some(refusal::NOT_FOUND));

    let group = store.list_groups(10, 0).await.unwrap().groups[0]
        .group
        .id
        .clone();
    let unknown_user = store
        .apply_access_change(
            AccessChange::AddGroupMembers {
                group_id: group,
                user_ids: vec!["user-missing".into()],
            },
            allow_all(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(unknown_user), Some(refusal::MEMBER_NOT_FOUND));
    assert_eq!(store.list_groups(10, 0).await.unwrap().total, 1);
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
        group_write("Admins", full, LibraryPermissionMask::NONE, &[]),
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
    assert_eq!(reason(removal), Some(refusal::LAST_ADMINISTRATOR));

    let mut emptied = group_write(
        "Admins",
        AppPermissionMask::NONE,
        LibraryPermissionMask::NONE,
        &[],
    );
    emptied.id = admins.clone();
    let update = store
        .apply_access_change(AccessChange::UpdateGroup(emptied), keep_an_administrator())
        .await
        .unwrap_err();
    assert_eq!(reason(update), Some(refusal::LAST_ADMINISTRATOR));

    let deletion = store
        .apply_access_change(
            AccessChange::DeleteGroup {
                group_id: admins.clone(),
            },
            keep_an_administrator(),
        )
        .await
        .unwrap_err();
    assert_eq!(reason(deletion), Some(refusal::LAST_ADMINISTRATOR));

    let grants = store
        .group_grants_for_users(std::slice::from_ref(&deputy.id))
        .await
        .unwrap();
    assert_eq!(grants[&deputy.id].app, full);
    assert!(store.admin_census().await.unwrap().has_full_admin());
}

#[tokio::test]
async fn updating_or_deleting_a_group_reports_its_members() {
    let (_temp, _services, store) = group_store().await;
    let alice = seed_user(&store, "alice").await;
    let bob = seed_user(&store, "bob").await;
    let group = create_group(
        &store,
        group_write(
            "Viewers",
            AppPermissionMask::NONE,
            LibraryPermissionMask::VIEW,
            &[],
        ),
    )
    .await;
    add_members(&store, &group, &[&alice.id, &bob.id]).await;
    let mut write = group_write(
        "Viewers",
        AppPermissionMask::NONE,
        LibraryPermissionMask::NONE,
        &[("library-1", LibraryPermissionMask::VIEW)],
    );
    write.id = group.clone();
    let mut expected = vec![alice.id.clone(), bob.id.clone()];
    expected.sort();
    let outcome = store
        .apply_access_change(AccessChange::UpdateGroup(write), allow_all())
        .await
        .unwrap();
    assert_eq!(outcome.affected_user_ids, expected);
    let stored = store.get_group(&group).await.unwrap().unwrap();
    assert_eq!(
        stored.all_libraries_permissions,
        LibraryPermissionMask::NONE
    );
    assert_eq!(
        stored.library_permissions.get("library-1"),
        Some(&LibraryPermissionMask::VIEW)
    );

    let outcome = store
        .apply_access_change(
            AccessChange::DeleteGroup {
                group_id: group.clone(),
            },
            allow_all(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.affected_user_ids, expected);
    assert!(store.get_group(&group).await.unwrap().is_none());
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
    assert_eq!(reason(refused), Some(refusal::LAST_ADMINISTRATOR));
    assert!(store.admin_census().await.unwrap().has_full_admin());
}
