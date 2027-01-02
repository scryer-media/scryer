use super::*;
use crate::identity::{CallerCredential, CallerRequestFacts, WorkOwner};
use scryer_domain::{AppPermission, AppPermissionMask, UserLoginStatus};

const LOGIN_REQUIRED: CallerRequestFacts = CallerRequestFacts {
    login_required: true,
    host_allows_access_without_login: false,
    trusted_local_address: false,
    device_session: false,
    from_plugin: false,
};

/// How many times the account and its permissions were read from the stores.
fn identity_reads(users: &MockUserRepo, user_id: &str) -> (usize, usize) {
    let permission_reads = users.permission_reads.lock().expect("read counter");
    (
        users.get_by_id_call_count(),
        permission_reads.get(user_id).copied().unwrap_or_default(),
    )
}

/// A person holding list management, and the token of their session.
async fn signed_in(app: &AppUseCase) -> (User, String) {
    let mut user = User::new_admin("synthetic-member");
    user.password_hash = Some(TEST_PASSWORD_HASH.to_string());
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");
    set_test_app_permissions(app, &user.id, AppPermissionMask::MANAGE_LISTS)
        .await
        .expect("store permissions");
    let token = app.issue_access_token(&user).await.expect("issue token");
    (user, token)
}

async fn request(app: &AppUseCase, token: &str) -> AppResult<Option<User>> {
    app.identify_caller(CallerCredential::Bearer(token), LOGIN_REQUIRED)
        .await
        .map(|caller| caller.map(|caller| caller.user))
}

#[tokio::test]
async fn a_second_request_reads_neither_the_account_nor_its_permissions() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users.clone());
    let (user, token) = signed_in(&app).await;

    let first = request(&app, &token).await.unwrap().expect("a caller");
    let after_first = identity_reads(&users, &user.id);
    let second = request(&app, &token).await.unwrap().expect("a caller");

    assert_eq!(identity_reads(&users, &user.id), after_first);
    assert_eq!(second.id, first.id);
    assert!(crate::identity::same_permissions(&first, &second));
    assert!(
        second
            .authorization
            .has_app_permission(AppPermission::ManageLists)
    );
    assert_eq!(second.password_hash, None);
}

#[tokio::test]
async fn the_next_request_sees_a_permission_change() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users);
    let (user, token) = signed_in(&app).await;
    request(&app, &token).await.unwrap().expect("a caller");

    set_test_app_permissions(&app, &user.id, AppPermissionMask::NONE)
        .await
        .expect("store permissions");

    let next = request(&app, &token).await.unwrap().expect("a caller");
    assert!(
        !next
            .authorization
            .has_app_permission(AppPermission::ManageLists)
    );
}

#[tokio::test]
async fn stored_work_of_a_deleted_or_disabled_user_sees_it_at_once() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users);
    let (user, _) = signed_in(&app).await;
    let owner = WorkOwner::User {
        user_id: user.id.clone(),
        limit: None,
    };
    let caller = app.caller_for_work(&owner).await.unwrap().expect("owner");
    assert!(caller.login_status().is_enabled());

    app.services
        .identity
        .users
        .update_login_status_and_rotate_session(&user.id, UserLoginStatus::Disabled, "next")
        .await
        .expect("disable");
    let caller = app.caller_for_work(&owner).await.unwrap().expect("owner");
    assert!(!caller.login_status().is_enabled());

    app.services
        .identity
        .users
        .delete(&user.id)
        .await
        .expect("delete");
    assert!(app.caller_for_work(&owner).await.unwrap().is_none());
}

#[tokio::test]
async fn a_restored_store_is_read_from_the_start() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users);
    let (user, token) = signed_in(&app).await;
    request(&app, &token).await.unwrap().expect("a caller");

    // The restored data holds no permission for the user.
    let restored = Arc::new(MockUserRepo::default());
    let app = app.with_test_overrides(|services| {
        services.with_access_store(Arc::new(InMemoryAccessRepo::new(restored.clone())))
    });

    let next = request(&app, &token).await.unwrap().expect("a caller");
    assert!(
        !next
            .authorization
            .has_app_permission(AppPermission::ManageLists)
    );
    assert_eq!(identity_reads(&restored, &user.id).1, 1);
}
