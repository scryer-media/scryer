use super::*;

async fn exec(ctx: &TestContext, admin: &scryer_domain::User, query: String) -> Value {
    let body = schema_exec(ctx, &query, Some(admin.clone())).await;
    assert_no_errors(&body);
    body["data"].clone()
}

async fn create_group(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    name: &str,
    app: &str,
) -> String {
    let data = exec(
        ctx,
        admin,
        format!(
            r#"mutation {{
                createPermissionGroup(input: {{
                    name: "{name}",
                    appPermissions: [{app}],
                    allLibrariesPermissions: [VIEW],
                    libraryPermissions: []
                }}) {{ id }}
            }}"#
        ),
    )
    .await;
    data["createPermissionGroup"]["id"]
        .as_str()
        .expect("group id")
        .to_string()
}

/// Groups and members page past one page, and a user's memberships carry
/// their groups' permissions without the groups list.
#[tokio::test]
async fn groups_and_members_page_and_memberships_carry_group_permissions() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    let alpha = create_group(&ctx, &admin, "Alpha", "MANAGE_LISTS").await;
    create_group(&ctx, &admin, "Beta", "").await;
    let gamma = create_group(&ctx, &admin, "Gamma", "").await;

    let mut member_ids = Vec::new();
    for username in ["member-a", "member-b", "member-c"] {
        let data = exec(
            &ctx,
            &admin,
            format!(
                r#"mutation {{
                    createUser(input: {{
                        username: "{username}",
                        password: "s3cr3t!!s3cr3t",
                        appPermissions: [],
                        libraryPermissions: []
                    }}) {{ id }}
                }}"#
            ),
        )
        .await;
        member_ids.push(data["createUser"]["id"].as_str().unwrap().to_string());
    }
    exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{
                addPermissionGroupMembers(input: {{ groupId: "{gamma}", userIds: {ids:?} }}) {{ groupId }}
            }}"#,
            ids = member_ids,
        ),
    )
    .await;

    // The second page of groups starts where the first ended.
    let first = exec(
        &ctx,
        &admin,
        r#"{ permissionGroups(limit: 2, offset: 0) { total groups { memberCount group { name } } } }"#
            .to_string(),
    )
    .await;
    assert_eq!(first["permissionGroups"]["total"], 3);
    let names = |page: &Value| -> Vec<String> {
        page["permissionGroups"]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["group"]["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(names(&first), ["Alpha", "Beta"]);
    let second = exec(
        &ctx,
        &admin,
        r#"{ permissionGroups(limit: 2, offset: 2) { groups { memberCount group { name } } } }"#
            .to_string(),
    )
    .await;
    assert_eq!(names(&second), ["Gamma"]);
    assert_eq!(second["permissionGroups"]["groups"][0]["memberCount"], 3);

    // Members page the same way.
    let members = |offset: i32| {
        format!(
            r#"{{ permissionGroupMembers(groupId: "{gamma}", limit: 2, offset: {offset}) {{
                total members {{ username sources {{ kind }} }}
            }} }}"#
        )
    };
    let page = exec(&ctx, &admin, members(0)).await;
    assert_eq!(page["permissionGroupMembers"]["total"], 3);
    assert_eq!(
        page["permissionGroupMembers"]["members"][0]["sources"][0]["kind"],
        "MANUAL"
    );
    let page = exec(&ctx, &admin, members(2)).await;
    let rest = page["permissionGroupMembers"]["members"]
        .as_array()
        .unwrap();
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0]["username"], "member-c");

    // A member of Alpha sees Alpha's permissions on their membership.
    exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{
                setUserPermissionGroups(input: {{ userId: "{user}", groupIds: ["{alpha}", "{gamma}"] }}) {{ id }}
            }}"#,
            user = member_ids[0],
        ),
    )
    .await;
    let users = exec(
        &ctx,
        &admin,
        r#"{ users { username groups { groupName group { appPermissions allLibrariesPermissions } } } }"#
            .to_string(),
    )
    .await;
    let member = users["users"]
        .as_array()
        .unwrap()
        .iter()
        .find(|user| user["username"] == "member-a")
        .expect("member-a listed");
    let alpha_membership = member["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|membership| membership["groupName"] == "Alpha")
        .expect("member-a is in Alpha");
    assert_eq!(
        alpha_membership["group"]["appPermissions"],
        json!(["MANAGE_LISTS"])
    );
    assert_eq!(
        alpha_membership["group"]["allLibrariesPermissions"],
        json!(["VIEW"])
    );
}

#[derive(Default)]
struct CountingRevoker(std::sync::Mutex<Vec<String>>);

impl scryer_application::ConnectionRevoker for CountingRevoker {
    fn revoke_user_connections(&self, user_id: &str) {
        self.0.lock().unwrap().push(user_id.to_string());
    }
}

/// Finding the default administrator again, as every OAuth authorization
/// with sign-in off does, leaves an already-correct account untouched.
#[tokio::test]
async fn ensuring_a_correct_default_administrator_writes_and_revokes_nothing() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let stamp = || async {
        sqlx::query_scalar::<_, String>(
            "SELECT CAST(updated_at AS TEXT) FROM permission_sets WHERE user_id = ?",
        )
        .bind(&admin.id)
        .fetch_one(ctx.db.pool())
        .await
        .expect("administrator's set")
    };
    let before = stamp().await;
    let revoker = std::sync::Arc::new(CountingRevoker::default());
    ctx.app.set_connection_revoker(revoker.clone());

    let again = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .ensure_default_admin(&admin.username, "unchanged-admin-password")
        .await
        .unwrap();

    assert_eq!(again.id, admin.id);
    assert_eq!(stamp().await, before, "the set is not rewritten");
    assert!(revoker.0.lock().unwrap().is_empty(), "nobody is revoked");
}
