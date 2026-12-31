use super::*;

use scryer_application::{
    ApiKeyAccess, ApiKeyExpiryPreset, CallerCredential, CallerRequestFacts, CreateApiKey,
    UpdateApiKeyAccess, WorkOwner,
};
use scryer_domain::{AppPermission, LibraryGrant, PermissionSet};

const LOGIN_REQUIRED: CallerRequestFacts = CallerRequestFacts {
    login_required: true,
    host_allows_access_without_login: false,
    trusted_local_address: false,
    device_session: false,
    from_plugin: false,
};

async fn library(ctx: &TestContext, admin: &User, name: &str, path: &str) -> Library {
    ctx.app
        .create_library(
            admin,
            MediaFacet::Movie,
            name.to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: path.to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create library")
}

/// A member who lists, views every library, and manages titles in one.
async fn member(ctx: &TestContext, admin: &User, managed: &Library) -> User {
    ctx.app
        .create_user(
            admin,
            "key-owner".into(),
            "s3cr3t!!s3cr3t".into(),
            AppPermissionMask::MANAGE_LISTS,
            vec![LibraryGrant {
                user_id: String::new(),
                library_id: managed.id.clone(),
                permissions: LibraryPermissionMask::MANAGE_TITLES,
            }],
        )
        .await
        .expect("create member")
}

fn key(permissions: PermissionSet) -> CreateApiKey {
    CreateApiKey {
        label: "limited fixture".into(),
        expiry: ApiKeyExpiryPreset::Never,
        permissions,
        mcp_access: false,
    }
}

async fn caller_for(ctx: &TestContext, raw_key: &str) -> User {
    ctx.app
        .identify_caller(CallerCredential::Bearer(raw_key), LOGIN_REQUIRED)
        .await
        .expect("identify caller")
        .expect("an API key caller")
        .user
}

fn refused_outside_key(result: scryer_application::AppResult<()>) {
    let error = result.expect_err("refused");
    assert_eq!(
        error
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::OutsideKeyPermissions)
    );
}

#[tokio::test]
async fn a_limited_key_does_only_what_it_was_given() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let chosen = library(&ctx, &admin, "Synthetic Key Movies", "/key-limits/movies").await;
    let other = library(&ctx, &admin, "Synthetic Other Movies", "/key-limits/other").await;
    let created = ctx
        .app
        .create_api_key(
            &admin,
            key(PermissionSet {
                libraries: [(chosen.id.clone(), LibraryPermissionMask::VIEW)].into(),
                ..PermissionSet::default()
            }),
        )
        .await
        .expect("create key");
    assert!(matches!(created.api_key.access, ApiKeyAccess::Limited(_)));
    let caller = caller_for(&ctx, &created.raw_key).await;

    ctx.app
        .require_library_permission(&caller, &chosen.id, LibraryPermission::View)
        .await
        .expect("the chosen library");
    refused_outside_key(
        ctx.app
            .require_library_permission(&caller, &chosen.id, LibraryPermission::ManageTitles)
            .await,
    );
    refused_outside_key(
        ctx.app
            .require_library_permission(&caller, &other.id, LibraryPermission::View)
            .await,
    );
    refused_outside_key(
        ctx.app
            .require_app_permission(&caller, AppPermission::ManageSystemSettings)
            .await,
    );
}

#[tokio::test]
async fn a_key_cannot_be_given_what_its_owner_lacks_or_what_no_key_holds() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let managed = library(&ctx, &admin, "Synthetic Owned Movies", "/key-create/movies").await;
    let owner = member(&ctx, &admin, &managed).await;

    let not_offered = ctx
        .app
        .create_api_key(
            &admin,
            key(PermissionSet {
                app: AppPermissionMask::MANAGE_USERS,
                ..PermissionSet::default()
            }),
        )
        .await
        .expect_err("never on a key");
    assert_eq!(
        not_offered
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::PermissionNotOffered)
    );

    let not_held = ctx
        .app
        .create_api_key(
            &owner,
            key(PermissionSet {
                app: AppPermissionMask::MANAGE_SYSTEM_SETTINGS,
                ..PermissionSet::default()
            }),
        )
        .await
        .expect_err("not held");
    assert_eq!(
        not_held
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::PermissionNotHeld)
    );

    let every_library = ctx
        .app
        .create_api_key(
            &owner,
            key(PermissionSet {
                all_libraries: LibraryPermissionMask::VIEW,
                ..PermissionSet::default()
            }),
        )
        .await
        .expect_err("the owner views one library, not every library");
    assert_eq!(
        every_library
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::PermissionNotHeld)
    );

    let unknown = ctx
        .app
        .create_api_key(
            &owner,
            key(PermissionSet {
                libraries: [("no-such-library".to_string(), LibraryPermissionMask::VIEW)].into(),
                ..PermissionSet::default()
            }),
        )
        .await
        .expect_err("unknown library");
    assert_eq!(
        unknown
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::LibraryNotFound)
    );

    // What the owner's title management implies can be given on its own.
    ctx.app
        .create_api_key(
            &owner,
            key(PermissionSet {
                app: AppPermissionMask::MANAGE_LISTS,
                libraries: [(managed.id.clone(), LibraryPermissionMask::REQUEST)].into(),
                ..PermissionSet::default()
            }),
        )
        .await
        .expect("held permissions");
}

#[tokio::test]
async fn a_key_follows_its_owner_down_but_never_up() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let managed = library(
        &ctx,
        &admin,
        "Synthetic Follow Movies",
        "/key-follow/movies",
    )
    .await;
    let owner = member(&ctx, &admin, &managed).await;
    let created = ctx
        .app
        .create_api_key(
            &owner,
            key(PermissionSet {
                app: AppPermissionMask::MANAGE_LISTS,
                libraries: [(managed.id.clone(), LibraryPermissionMask::VIEW)].into(),
                ..PermissionSet::default()
            }),
        )
        .await
        .expect("create key");

    // A group the owner joins later widens the owner, not the key.
    let body = schema_exec(
        &ctx,
        r#"mutation { createPermissionGroup(input: {
            name: "Later", appPermissions: [MANAGE_CATALOG_SETTINGS], allLibrariesPermissions: [VIEW], libraryPermissions: []
        }) { id } }"#,
        Some(admin.clone()),
    )
    .await;
    let group_id = body["data"]["createPermissionGroup"]["id"]
        .as_str()
        .expect("group id")
        .to_string();
    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ addPermissionGroupMembers(input: {{ groupId: "{group_id}", userIds: ["{}"] }}) {{ groupId }} }}"#,
            owner.id
        ),
        Some(admin.clone()),
    )
    .await;
    assert!(body.get("errors").is_none(), "{body}");

    let caller = caller_for(&ctx, &created.raw_key).await;
    refused_outside_key(
        ctx.app
            .require_app_permission(&caller, AppPermission::ManageCatalogSettings)
            .await,
    );
    ctx.app
        .require_app_permission(&caller, AppPermission::ManageLists)
        .await
        .expect("given and held");

    // The owner loses list management: the key keeps working but loses it.
    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ setUserAppPermissions(input: {{ userId: "{}", permissions: [] }}) {{ id }} }}"#,
            owner.id
        ),
        Some(admin.clone()),
    )
    .await;
    assert!(body.get("errors").is_none(), "{body}");
    let caller = caller_for(&ctx, &created.raw_key).await;
    let error = ctx
        .app
        .require_app_permission(&caller, AppPermission::ManageLists)
        .await
        .expect_err("the owner no longer holds it");
    assert_eq!(
        scryer_application::AuthorizationReason::of(&error),
        Some(scryer_application::AuthorizationReason::ActionPermissionDenied)
    );
    ctx.app
        .require_library_permission(&caller, &managed.id, LibraryPermission::View)
        .await
        .expect("still given and held");
}

#[tokio::test]
async fn a_key_made_before_key_permissions_keeps_its_owner_s_access() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let created = ctx
        .app
        .create_api_key(&admin, key(PermissionSet::default()))
        .await
        .expect("create key");
    // The state the migration leaves a key that existed before it.
    sqlx::query("UPDATE api_keys SET access_kind = 'full', mcp_access = 1 WHERE id = ?")
        .bind(&created.api_key.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    sqlx::query("DELETE FROM permission_sets WHERE api_key_id = ?")
        .bind(&created.api_key.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();

    let identified = ctx
        .app
        .identify_caller(CallerCredential::Bearer(&created.raw_key), LOGIN_REQUIRED)
        .await
        .unwrap()
        .expect("an API key caller");
    assert!(identified.mcp_access);
    assert_eq!(identified.user.permission_limit(), None);
    ctx.app
        .require_app_permission(&identified.user, AppPermission::ManageSystemSettings)
        .await
        .expect("the owner's full access");

    let keys = ctx.app.list_api_keys(&admin).await.unwrap();
    let listed = keys
        .iter()
        .find(|listed| listed.id == created.api_key.id)
        .expect("listed");
    assert_eq!(listed.access, ApiKeyAccess::Full);
}

#[tokio::test]
async fn limiting_a_key_is_one_way() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let created = ctx
        .app
        .create_api_key(&admin, key(PermissionSet::default()))
        .await
        .expect("create key");
    sqlx::query("UPDATE api_keys SET access_kind = 'full' WHERE id = ?")
        .bind(&created.api_key.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    sqlx::query("DELETE FROM permission_sets WHERE api_key_id = ?")
        .bind(&created.api_key.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();

    // Only the MCP choice changes; the key stays full.
    let kept = ctx
        .app
        .update_api_key_access(
            &admin,
            UpdateApiKeyAccess {
                id: created.api_key.id.clone(),
                permissions: None,
                mcp_access: true,
            },
        )
        .await
        .expect("keep access");
    assert_eq!(kept.access, ApiKeyAccess::Full);
    assert!(kept.mcp_access);

    let limited = ctx
        .app
        .update_api_key_access(
            &admin,
            UpdateApiKeyAccess {
                id: created.api_key.id.clone(),
                permissions: Some(PermissionSet {
                    app: AppPermissionMask::MANAGE_LISTS,
                    ..PermissionSet::default()
                }),
                mcp_access: false,
            },
        )
        .await
        .expect("limit");
    let ApiKeyAccess::Limited(set) = &limited.access else {
        panic!("limited");
    };
    assert_eq!(set.app, AppPermissionMask::MANAGE_LISTS);
    let caller = caller_for(&ctx, &created.raw_key).await;
    refused_outside_key(
        ctx.app
            .require_app_permission(&caller, AppPermission::ManageSystemSettings)
            .await,
    );

    let missing = ctx
        .app
        .update_api_key_access(
            &admin,
            UpdateApiKeyAccess {
                id: "no-such-key".into(),
                permissions: None,
                mcp_access: true,
            },
        )
        .await
        .expect_err("missing");
    assert_eq!(
        missing
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::NotFound)
    );

    // Someone else's key is not found either.
    let managed = library(
        &ctx,
        &admin,
        "Synthetic Oneway Movies",
        "/key-oneway/movies",
    )
    .await;
    let other = member(&ctx, &admin, &managed).await;
    let foreign = ctx
        .app
        .update_api_key_access(
            &other,
            UpdateApiKeyAccess {
                id: created.api_key.id.clone(),
                permissions: None,
                mcp_access: true,
            },
        )
        .await
        .expect_err("not the owner's key");
    assert_eq!(
        foreign
            .reason()
            .and_then(scryer_application::ApiKeyReason::parse),
        Some(scryer_application::ApiKeyReason::NotFound)
    );
}

#[tokio::test]
async fn work_a_limited_key_queues_resumes_with_the_key_s_limit() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let created = ctx
        .app
        .create_api_key(
            &admin,
            key(PermissionSet {
                app: AppPermissionMask::MANAGE_LISTS,
                ..PermissionSet::default()
            }),
        )
        .await
        .expect("create key");
    let caller = caller_for(&ctx, &created.raw_key).await;
    let owner = WorkOwner::of(&caller);
    let stored = owner.limit().cloned();
    assert!(stored.is_some());

    // What a queue stores: the owner's id and a copy of the limit.
    let resumed = ctx
        .app
        .caller_for_work(&WorkOwner::from_stored_user_id(owner.user_id()).with_limit(stored))
        .await
        .unwrap()
        .expect("owner exists");
    ctx.app
        .require_app_permission(&resumed, AppPermission::ManageLists)
        .await
        .expect("given and held");
    refused_outside_key(
        ctx.app
            .require_app_permission(&resumed, AppPermission::ManageSystemSettings)
            .await,
    );

    // A row stored without a limit runs as the owner, as before.
    let unlimited = ctx
        .app
        .caller_for_work(&WorkOwner::from_stored_user_id(owner.user_id()))
        .await
        .unwrap()
        .expect("owner exists");
    ctx.app
        .require_app_permission(&unlimited, AppPermission::ManageSystemSettings)
        .await
        .expect("the owner's access");

    // A reload of the same caller keeps the limit.
    let refreshed = ctx
        .app
        .refreshed_caller(&caller)
        .await
        .unwrap()
        .expect("owner exists");
    refused_outside_key(
        ctx.app
            .require_app_permission(&refreshed, AppPermission::ManageSystemSettings)
            .await,
    );
}

async fn key_management_exec(ctx: &TestContext, actor: &User, query: &str) -> Value {
    let response = ctx
        .schema
        .execute(
            graphql_turbo::Request::new(query)
                .data(actor.clone())
                .data(scryer_interface::context::ApiKeyManagementSession)
                .data(scryer_interface::context::MfaVerification {
                    step_up_verified_until: Some(i64::MAX),
                    ..Default::default()
                }),
        )
        .await;
    serde_json::to_value(response).expect("serialize GraphQL response")
}

#[tokio::test]
async fn keys_are_created_listed_and_limited_through_graphql() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let chosen = library(
        &ctx,
        &admin,
        "Synthetic Listed Movies",
        "/key-listed/movies",
    )
    .await;
    let body = key_management_exec(
        &ctx,
        &admin,
        &format!(
            r#"mutation {{ createMyApiKey(input: {{ label: "listed", mcpAccess: true, permissions: {{
                appPermissions: [MANAGE_LISTS], allLibrariesPermissions: [VIEW],
                libraryPermissions: [{{ libraryId: "{}", permissions: [MANAGE_TITLES] }}]
            }} }}) {{ key {{ id accessKind mcpAccess }} }} }}"#,
            chosen.id
        ),
    )
    .await;
    assert!(body.get("errors").is_none(), "{body}");
    let id = body["data"]["createMyApiKey"]["key"]["id"]
        .as_str()
        .expect("key id")
        .to_string();
    assert_eq!(
        body["data"]["createMyApiKey"]["key"]["accessKind"],
        "LIMITED"
    );

    let body = key_management_exec(
        &ctx,
        &admin,
        "{ myApiKeys { id accessKind mcpAccess appPermissions allLibrariesPermissions \
         libraryPermissions { libraryId } } }",
    )
    .await;
    assert!(body.get("errors").is_none(), "{body}");
    let listed = &body["data"]["myApiKeys"][0];
    assert_eq!(listed["accessKind"], "LIMITED");
    assert_eq!(listed["mcpAccess"], true);
    assert_eq!(listed["appPermissions"], json!(["MANAGE_LISTS"]));
    assert_eq!(listed["allLibrariesPermissions"], json!(["VIEW"]));
    assert_eq!(listed["libraryPermissions"][0]["libraryId"], chosen.id);

    let body = key_management_exec(
        &ctx,
        &admin,
        &format!(
            r#"mutation {{ updateMyApiKeyAccess(input: {{ id: "{id}", mcpAccess: false, permissions: {{
                appPermissions: [], allLibrariesPermissions: [VIEW], libraryPermissions: []
            }} }}) {{ accessKind mcpAccess appPermissions }} }}"#
        ),
    )
    .await;
    assert!(body.get("errors").is_none(), "{body}");
    let updated = &body["data"]["updateMyApiKeyAccess"];
    assert_eq!(updated["accessKind"], "LIMITED");
    assert_eq!(updated["mcpAccess"], false);
    assert_eq!(updated["appPermissions"], json!([]));

    let body = key_management_exec(
        &ctx,
        &admin,
        r#"mutation { createMyApiKey(input: { label: "refused", permissions: {
            appPermissions: [MANAGE_PERMISSIONS], allLibrariesPermissions: [], libraryPermissions: []
        } }) { apiKey } }"#,
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"],
        scryer_application::ApiKeyReason::PermissionNotOffered.code()
    );
}
