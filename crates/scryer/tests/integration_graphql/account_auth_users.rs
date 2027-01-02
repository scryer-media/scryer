use super::*;
use scryer_application::{JobKey, JobRunStatus, UserRepository};
use std::sync::Arc;
use tokio::time::{Duration, timeout};

pub(super) async fn wait_for_interactive_job(
    ctx: &TestContext,
    actor: &User,
    job_key: JobKey,
    run_id: &str,
) -> scryer_application::JobRun {
    timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
        loop {
            let run = ctx
                .app
                .list_job_runs(actor, job_key, 10)
                .await
                .expect("list interactive job runs")
                .into_iter()
                .find(|run| run.id == run_id);
            if let Some(run) = run
                && run.status.is_terminal()
            {
                return run;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("interactive job should complete")
}

async fn api_key_management_schema_exec(
    ctx: &TestContext,
    actor: &User,
    mfa_step_up_verified_until: Option<i64>,
    query: &str,
) -> Value {
    let response = ctx
        .schema
        .execute(
            graphql_turbo::Request::new(query)
                .data(actor.clone())
                .data(scryer_interface::context::ApiKeyManagementSession)
                .data(scryer_interface::context::MfaVerification {
                    step_up_verified_until: mfa_step_up_verified_until,
                    ..Default::default()
                }),
        )
        .await;
    serde_json::to_value(response).expect("serialize GraphQL response")
}

struct PlexPersistenceVerifier;

#[async_trait::async_trait]
impl scryer_application::ExternalIdentityVerifier for PlexPersistenceVerifier {
    async fn verify_plex(
        &self,
        connection_id: &str,
        _: Option<&str>,
        _: &str,
    ) -> scryer_application::AppResult<scryer_application::VerifiedExternalIdentity> {
        Ok(scryer_application::VerifiedExternalIdentity {
            provider: scryer_domain::ExternalAccountProvider::Plex,
            connection_id: connection_id.to_string(),
            external_user_id: "plex-persistence-user".to_string(),
            username: "plex-persistence".to_string(),
            display_name: Some("Plex persistence".to_string()),
            avatar_url: None,
            remote_password_configured: None,
        })
    }

    async fn discover_plex_servers(
        &self,
        _: &str,
    ) -> scryer_application::AppResult<Vec<scryer_application::PlexServerDiscovery>> {
        Ok(Vec::new())
    }

    async fn verify_jellyfin(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> scryer_application::AppResult<scryer_application::VerifiedExternalIdentity> {
        Err(scryer_application::AppError::Repository(
            "not configured".into(),
        ))
    }

    async fn test_jellyfin_connection(&self, _: &str) -> scryer_application::AppResult<()> {
        Ok(())
    }

    async fn test_jellyfin_api_key(&self, _: &str, _: &str) -> scryer_application::AppResult<()> {
        Ok(())
    }

    async fn exchange_jellyfin_admin_api_key(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> scryer_application::AppResult<String> {
        Err(scryer_application::AppError::Repository(
            "not configured".into(),
        ))
    }

    async fn list_jellyfin_users(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
    ) -> scryer_application::AppResult<Vec<scryer_application::JellyfinServerUser>> {
        Ok(Vec::new())
    }

    async fn list_plex_users(
        &self,
        _: &str,
        _: Option<&str>,
    ) -> scryer_application::AppResult<Vec<scryer_application::PlexServerUser>> {
        Ok(Vec::new())
    }
}

#[tokio::test]
async fn graphql_me_query() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ me { id username } }", json!({})).await;
    assert_no_errors(&body);
    // auth-disabled mode creates an "admin" user
    assert_eq!(body["data"]["me"]["username"], "admin");
}

#[tokio::test]
async fn graphql_authless_mode_uses_disabled_default_admin() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    UserRepository::update_login_status_and_rotate_session(
        &ctx.users,
        &admin.id,
        scryer_domain::UserLoginStatus::Disabled,
        &Id::new().0,
    )
    .await
    .expect("disable default admin login");

    let body = gql(&ctx, "{ me { id username } }", json!({})).await;

    assert_no_errors(&body);
    assert_eq!(body["data"]["me"]["id"], admin.id);
    assert_eq!(body["data"]["me"]["username"], "admin");
}

#[tokio::test]
async fn recovery_admin_token_resolves_while_form_login_enabled_and_resets_other_user_password() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-recovery-old-pass1".to_string())
        .await
        .expect("set initial admin password");
    ctx.app.set_recovery_admin_login_enabled(true);
    let recovery_admin = ctx
        .app
        .recover_reserved_admin_access("recovery-admin-pass1")
        .await
        .expect("create recovery admin");
    let snapshot = ctx.auth_runtime.apply_saved_security_settings(true, false);
    assert!(snapshot.effective_form_login_enabled);
    assert!(!snapshot.skip_login_for_local_ips);

    let unauthenticated_me = gql(&ctx, "{ me { username } }", json!({})).await;
    assert_eq!(
        unauthenticated_me["data"]["me"],
        Value::Null,
        "recovery form-login mode should not resolve an unauthenticated actor: {unauthenticated_me}"
    );

    let login = gql(
        &ctx,
        r#"
        mutation RecoveryAdminLogin($username: String!, $password: String!) {
          login(input: { username: $username, password: $password }) {
            token
            user { username }
          }
        }
        "#,
        json!({
            "username": "recovery-admin",
            "password": "recovery-admin-pass1",
        }),
    )
    .await;
    assert_no_errors(&login);
    assert_eq!(login["data"]["login"]["user"]["username"], "recovery-admin");
    let recovery_token = login["data"]["login"]["token"]
        .as_str()
        .expect("recovery admin login token");

    let me = gql_with_token(
        &ctx,
        r#"query { me { id username appPermissions } }"#,
        json!({}),
        recovery_token,
    )
    .await;
    assert_no_errors(&me);
    assert_eq!(me["data"]["me"]["id"], recovery_admin.id);
    assert_eq!(me["data"]["me"]["username"], "recovery-admin");
    assert!(
        me["data"]["me"]["appPermissions"]
            .as_array()
            .is_some_and(|permissions| permissions.contains(&json!("MANAGE_USERS"))),
        "recovery admin should resolve with ManageUsers: {me}"
    );

    let self_without_current_password = gql_with_token(
        &ctx,
        r#"
        mutation($input: SetUserPasswordInput!) {
          setUserPassword(input: $input) { id username }
        }
        "#,
        json!({
            "input": {
                "userId": recovery_admin.id,
                "password": "recovery-admin-pass2",
            }
        }),
        recovery_token,
    )
    .await;
    assert!(
        self_without_current_password
            .get("errors")
            .and_then(Value::as_array)
            .is_some_and(|errors| !errors.is_empty()),
        "self password reset without current password should fail: {self_without_current_password}"
    );

    let previous_epoch = ctx.auth_runtime.snapshot().epoch;
    let reset_admin = gql_with_token(
        &ctx,
        r#"
        mutation($input: SetUserPasswordInput!) {
          setUserPassword(input: $input) { id username hasPassword }
        }
        "#,
        json!({
            "input": {
                "userId": admin.id,
                "password": "admin-recovery-new-pass1",
            }
        }),
        recovery_token,
    )
    .await;
    assert_no_errors(&reset_admin);
    assert_eq!(reset_admin["data"]["setUserPassword"]["username"], "admin");
    assert_eq!(ctx.auth_runtime.snapshot().epoch, previous_epoch + 1);
    ctx.app
        .authenticate_credentials("admin", "admin-recovery-new-pass1")
        .await
        .expect("admin password was reset by recovery admin");

    let ordinary = ctx
        .app
        .create_user(
            &admin,
            "recovery_reset_denied".to_string(),
            "ordinary-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create ordinary user");
    let ordinary_token = ctx
        .app
        .issue_access_token(&ordinary)
        .await
        .expect("issue ordinary user token");
    let denied = gql_with_token(
        &ctx,
        r#"
        mutation($input: SetUserPasswordInput!) {
          setUserPassword(input: $input) { id username }
        }
        "#,
        json!({
            "input": {
                "userId": admin.id,
                "password": "admin-recovery-denied-pass1",
            }
        }),
        &ordinary_token,
    )
    .await;
    assert!(
        denied
            .get("errors")
            .and_then(Value::as_array)
            .is_some_and(|errors| !errors.is_empty()),
        "ordinary user should not reset another user's password: {denied}"
    );
}

#[tokio::test]
async fn graphql_enrollment_scoped_token_cannot_access_normal_apis() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");
    let update = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            totpRequireJellyfinLogin: false
            totpRequireEmbyLogin: false
          }) {
            effectiveFormLoginEnabled
          }
        }
        "#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateSecuritySettings"]["effectiveFormLoginEnabled"],
        true
    );

    let token = ctx
        .app
        .issue_mfa_enrollment_token(&admin, false, false, None)
        .await
        .expect("issue enrollment token");

    let me = gql_with_token(&ctx, "{ me { id username } }", json!({}), &token).await;
    let errors = me["errors"].as_array().expect("expected GraphQL errors");
    assert!(
        !errors.is_empty(),
        "expected me query to reject enrollment scope: {me}"
    );
    assert_eq!(
        errors[0]["extensions"]["code"], "MFA_ENROLLMENT_REQUIRED",
        "unexpected enrollment-scope me rejection shape: {me}"
    );

    let enrollment_start = gql_with_token(
        &ctx,
        r#"mutation { totpEnrollmentStart { challengeId otpauthUrl } }"#,
        json!({}),
        &token,
    )
    .await;
    assert_no_errors(&enrollment_start);
    assert!(
        enrollment_start["data"]["totpEnrollmentStart"]["challengeId"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "enrollment-scoped token should be allowed to start TOTP enrollment: {enrollment_start}"
    );

    let create = gql_with_token(
        &ctx,
        r#"mutation($input: CreateUserInput!) {
            createUser(input: $input) { id username }
        }"#,
        json!({ "input": { "username": "enrollment_blocked", "password": "testpass123", "appPermissions": [], "libraryPermissions": [] } }),
        &token,
    )
    .await;
    let errors = create["errors"]
        .as_array()
        .expect("expected GraphQL errors");
    assert!(
        !errors.is_empty(),
        "expected normal API access to be rejected: {create}"
    );
    assert_eq!(
        errors[0]["extensions"]["code"], "MFA_ENROLLMENT_REQUIRED",
        "unexpected enrollment-scope rejection shape: {create}"
    );

    let step_up = gql_with_token(
        &ctx,
        r#"mutation { mfaVerifyStepUp(input: { code: "123456" }) { token } }"#,
        json!({}),
        &token,
    )
    .await;
    let errors = step_up["errors"]
        .as_array()
        .expect("expected GraphQL errors");
    assert!(
        !errors.is_empty(),
        "expected step-up to reject enrollment scope: {step_up}"
    );
    assert_eq!(
        errors[0]["extensions"]["code"], "MFA_ENROLLMENT_REQUIRED",
        "unexpected enrollment step-up rejection shape: {step_up}"
    );
}

#[tokio::test]
async fn graphql_oauth_admin_token_cannot_use_app_permission_surfaces() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let target = ctx
        .app
        .create_user(
            &admin,
            "oauth_permission_target".to_string(),
            "target-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create permission target");
    let oauth_admin = ctx
        .app
        .create_user(
            &admin,
            "oauth_app_admin".to_string(),
            "oauth-pass1".to_string(),
            AppPermissionMask::from_permissions([
                scryer_domain::AppPermission::ManageUsers,
                scryer_domain::AppPermission::ManagePermissions,
                scryer_domain::AppPermission::ManageSystemSettings,
                scryer_domain::AppPermission::ManageCatalogSettings,
            ]),
            vec![],
        )
        .await
        .expect("create OAuth admin");
    let token = ctx
        .app
        .issue_oauth_access_token(&oauth_admin, "generic-native", "graphql-oauth-admin-deny")
        .await
        .expect("issue OAuth token");

    let cases = vec![
        (
            "ManageSystemSettings",
            "createBackup",
            r#"mutation { createBackup(input: { password: "oauth-denied-backup-pass" }) { filename } }"#,
            json!({}),
        ),
        (
            "ManageCatalogSettings",
            "createRuleSet",
            r#"mutation($input: CreateRuleSetInput!) { createRuleSet(input: $input) { id } }"#,
            json!({
                "input": {
                    "name": "OAuth denied rule",
                    "description": "oauth should not manage catalog settings",
                    "regoSource": "package scryer\nallow := true",
                    "appliedFacets": ["movie"]
                }
            }),
        ),
        (
            "ManageUsers",
            "createUser",
            r#"mutation($input: CreateUserInput!) { createUser(input: $input) { id } }"#,
            json!({
                "input": {
                    "username": "oauth_blocked_new_user",
                    "password": "blocked-pass1",
                    "appPermissions": [],
                    "libraryPermissions": []
                }
            }),
        ),
        (
            "ManagePermissions",
            "setUserAppPermissions",
            r#"mutation($input: SetUserAppPermissionsInput!) { setUserAppPermissions(input: $input) { id } }"#,
            json!({
                "input": {
                    "userId": target.id,
                    "permissions": []
                }
            }),
        ),
    ];

    for (permission, field_key, query, variables) in cases {
        let body = gql_with_token(&ctx, query, variables, &token).await;
        assert_graphql_field_denied(&body, field_key);
        assert!(
            body["errors"][0]["message"]
                .as_str()
                .is_some_and(|message| message.contains("permission")),
            "OAuth admin token should fail {permission} through permission checks: {body}"
        );
    }
}

#[tokio::test]
async fn graphql_me_reports_effective_oauth_permissions() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let user = ctx
        .app
        .create_user(
            &admin,
            "oauth_me_permissions".to_string(),
            "oauth-pass1".to_string(),
            AppPermissionMask::from_permissions([scryer_domain::AppPermission::ManageUsers]),
            vec![],
        )
        .await
        .expect("create OAuth user with stored app permissions");
    let oauth_token = ctx
        .app
        .issue_oauth_access_token(&user, "generic-native", "graphql-oauth-me")
        .await
        .expect("issue OAuth token");
    let session_token = ctx
        .app
        .issue_access_token(&user)
        .await
        .expect("issue session token");

    let oauth_me = gql_with_token(
        &ctx,
        r#"query { me { username appPermissions } }"#,
        json!({}),
        &oauth_token,
    )
    .await;
    assert_no_errors(&oauth_me);
    assert_eq!(oauth_me["data"]["me"]["username"], "oauth_me_permissions");
    assert_eq!(oauth_me["data"]["me"]["appPermissions"], json!([]));

    let session_me = gql_with_token(
        &ctx,
        r#"query { me { username appPermissions } }"#,
        json!({}),
        &session_token,
    )
    .await;
    assert_no_errors(&session_me);
    assert_eq!(session_me["data"]["me"]["username"], "oauth_me_permissions");
    assert_eq!(
        session_me["data"]["me"]["appPermissions"],
        json!(["MANAGE_USERS"])
    );
}

#[tokio::test]
async fn graphql_authless_oauth_token_is_anonymous_while_auth_disabled() {
    let ctx = TestContext::new().await;
    ctx.auth_runtime.apply_saved_security_settings(false, false);
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let user = UserRepository::update_login_status_and_rotate_session(
        &ctx.users,
        &user.id,
        scryer_domain::UserLoginStatus::Disabled,
        &Id::new().0,
    )
    .await
    .expect("disable default admin login");
    let oauth_token = ctx
        .app
        .issue_oauth_access_token_with_source(
            &user,
            "generic-native",
            "graphql-authless-oauth-anonymous",
            scryer_application::OAuthAuthorizationSource::Authless,
        )
        .await
        .expect("issue authless OAuth token");
    let (_token_user, token_claims) = ctx
        .app
        .authenticate_token_with_claims(&oauth_token)
        .await
        .expect("authless OAuth token should authenticate");
    assert_eq!(
        token_claims.oauth_authorization_source,
        scryer_application::OAuthAuthorizationSource::Authless
    );

    let body = gql_with_token(
        &ctx,
        r#"query { me { username appPermissions } }"#,
        json!({}),
        &oauth_token,
    )
    .await;

    assert_no_errors(&body);
    assert_eq!(body["data"]["me"]["username"], "Anonymous");
    assert_eq!(body["data"]["me"]["appPermissions"], json!([]));
}

#[tokio::test]
async fn graphql_authless_oauth_token_is_rejected_when_auth_enabled() {
    let ctx = TestContext::new().await;
    let user = ctx.app.find_or_create_default_user().await.unwrap();
    let oauth_token = ctx
        .app
        .issue_oauth_access_token_with_source(
            &user,
            "generic-native",
            "graphql-authless-oauth-rejected",
            scryer_application::OAuthAuthorizationSource::Authless,
        )
        .await
        .expect("issue authless OAuth token");
    let (_token_user, token_claims) = ctx
        .app
        .authenticate_token_with_claims(&oauth_token)
        .await
        .expect("authless OAuth token should authenticate");
    assert_eq!(
        token_claims.oauth_authorization_source,
        scryer_application::OAuthAuthorizationSource::Authless
    );
    ctx.auth_runtime.apply_saved_security_settings(true, false);

    let response = ctx
        .http_client()
        .post(ctx.graphql_url())
        .bearer_auth(oauth_token)
        .json(&json!({ "query": "query { titles { items { id } } }", "variables": {} }))
        .send()
        .await
        .expect("request should complete");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let body: Value = response.json().await.expect("response body should be JSON");
    let (_message, code) = first_graphql_error_message_and_code(&body);
    assert_eq!(code, "AUTHENTICATION_REQUIRED");
}

#[tokio::test]
async fn graphql_authenticated_oauth_token_still_works_when_auth_enabled() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let user = ctx
        .app
        .create_user(
            &admin,
            "authenticated_oauth_enabled".to_string(),
            "oauth-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create OAuth user");
    let oauth_token = ctx
        .app
        .issue_oauth_access_token(
            &user,
            "generic-native",
            "graphql-authenticated-oauth-enabled",
        )
        .await
        .expect("issue authenticated OAuth token");
    ctx.auth_runtime.apply_saved_security_settings(true, false);

    let body = gql_with_token(
        &ctx,
        r#"query { me { username appPermissions } }"#,
        json!({}),
        &oauth_token,
    )
    .await;

    assert_no_errors(&body);
    assert_eq!(
        body["data"]["me"]["username"],
        "authenticated_oauth_enabled"
    );
    assert_eq!(body["data"]["me"]["appPermissions"], json!([]));
}

#[tokio::test]
async fn graphql_oauth_token_cannot_use_own_account_surfaces() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let user = ctx
        .app
        .create_user(
            &admin,
            "oauth_own_account_user".to_string(),
            "oauth-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create OAuth user");
    let oauth_token = ctx
        .app
        .issue_oauth_access_token(&user, "generic-native", "graphql-oauth-own-account-deny")
        .await
        .expect("issue OAuth token");
    let session_token = ctx
        .app
        .issue_access_token(&user)
        .await
        .expect("issue full session token");

    let denied_cases = vec![
        (
            "myOauthApps",
            r#"query { myOauthApps { grantId clientName lastUsedAt } }"#,
            json!({}),
        ),
        (
            "revokeMyOauthApp",
            r#"mutation { revokeMyOauthApp(grantId: "missing-grant") { revoked } }"#,
            json!({}),
        ),
        (
            "myPasskeys",
            r#"query { myPasskeys { id friendlyName } }"#,
            json!({}),
        ),
        (
            "webauthnRegisterStart",
            r#"mutation { webauthnRegisterStart { challengeId } }"#,
            json!({}),
        ),
        (
            "myTotp",
            r#"query { myTotp { enabled recoveryCodesRemaining } }"#,
            json!({}),
        ),
        (
            "totpEnrollmentStart",
            r#"mutation { totpEnrollmentStart { challengeId otpauthUrl } }"#,
            json!({}),
        ),
    ];

    for (field_key, query, variables) in denied_cases {
        let body = gql_with_token(&ctx, query, variables, &oauth_token).await;
        assert_graphql_field_denied(&body, field_key);
    }

    let full_session = gql_with_token(
        &ctx,
        r#"query {
          myOauthApps { grantId }
          myTotp { enabled }
        }"#,
        json!({}),
        &session_token,
    )
    .await;
    assert_no_errors(&full_session);
    assert!(full_session["data"]["myOauthApps"].is_array());
    assert!(full_session["data"]["myTotp"]["enabled"].is_boolean());
}

#[tokio::test]
async fn graphql_local_bypass_session_satisfies_config_step_up_without_totp() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app.find_or_create_default_user().await.unwrap();
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "auth.form_login_enabled",
            None,
            "true",
            "test",
            None,
        )
        .await
        .unwrap();
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "auth.skip_login_for_local_ips",
            None,
            "true",
            "test",
            None,
        )
        .await
        .unwrap();
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "auth.mfa.require_config_step_up",
            None,
            "true",
            "test",
            None,
        )
        .await
        .unwrap();
    ctx.auth_runtime.apply_saved_security_settings(true, true);

    set_folder_template(&ctx, "MOVIE", "{title} ({year})").await;
}

#[tokio::test]
async fn graphql_totp_enrollment_code_cannot_immediately_step_up() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let enrollment = ctx
        .app
        .totp_enrollment_start(&admin)
        .await
        .expect("start TOTP enrollment");
    let code = test_totp_code(&enrollment.secret_base32);
    ctx.app
        .totp_enrollment_complete(&admin, &enrollment.challenge_id, &code)
        .await
        .expect("complete TOTP enrollment");

    let error = ctx
        .app
        .mfa_verify_step_up(&admin, &code)
        .await
        .expect_err("enrollment code should not be accepted for immediate step-up");
    assert!(
        error.to_string().contains("invalid TOTP code"),
        "unexpected replay rejection: {error}"
    );

    let next_code = test_totp_code_for_step_offset(&enrollment.secret_base32, 1);
    ctx.app
        .mfa_verify_step_up(&admin, &next_code)
        .await
        .expect("later TOTP step should still verify");
}

#[tokio::test]
async fn graphql_settings_mutations_require_config_step_up() {
    let ctx = TestContext::new().await;
    let (admin, token, _totp_code) =
        enable_form_login_with_config_step_up(&ctx, "admin", "admin-pass1").await;
    let target = ctx
        .app
        .create_user(
            &admin,
            "step_up_target".to_string(),
            "target-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create target user");
    let library_root = ctx
        .app_data_dir
        .path()
        .join("step-up-library-root")
        .to_string_lossy()
        .to_string();

    let cases = vec![
        (
            "updateServiceSettings",
            "updateServiceSettings",
            r#"mutation($input: UpdateServiceSettingsInput!) { updateServiceSettings(input: $input) { trustedProxyIps } }"#,
            json!({ "input": { "trustedProxyIps": ["127.0.0.1"] } }),
        ),
        (
            "createRuleSet",
            "createRuleSet",
            r#"mutation($input: CreateRuleSetInput!) { createRuleSet(input: $input) { id } }"#,
            json!({
                "input": {
                    "name": "Step-up rule",
                    "description": "requires step-up",
                    "regoSource": "package scryer\nallow := true",
                    "appliedFacets": ["movie"]
                }
            }),
        ),
        (
            "validateRuleSet",
            "validateRuleSet",
            r#"mutation($input: ValidateRuleSetInput!) { validateRuleSet(input: $input) { valid } }"#,
            json!({ "input": { "regoSource": "package scryer\nallow := true" } }),
        ),
        (
            "translateArrCustomFormats",
            "translateArrCustomFormats",
            r#"mutation($input: TranslateArrCustomFormatsInput!) { translateArrCustomFormats(input: $input) { regoSource } }"#,
            json!({
                "input": {
                    "sourceApplication": "SONARR",
                    "customFormatJson": "[]",
                    "scores": []
                }
            }),
        ),
        (
            "createIndexerConfig",
            "createIndexerConfig",
            r#"mutation($input: CreateIndexerConfigInput!) { createIndexerConfig(input: $input) { id } }"#,
            json!({
                "input": {
                    "name": "Step-up indexer",
                    "providerType": "newznab",
                    "config": []
                }
            }),
        ),
        (
            "createUser",
            "createUser",
            r#"mutation($input: CreateUserInput!) { createUser(input: $input) { id } }"#,
            json!({
                "input": {
                    "username": "blocked_new_user",
                    "password": "blocked-pass1",
                    "appPermissions": [],
                    "libraryPermissions": []
                }
            }),
        ),
        (
            "setUserPassword for another user",
            "setUserPassword",
            r#"mutation($input: SetUserPasswordInput!) { setUserPassword(input: $input) { id } }"#,
            json!({
                "input": {
                    "userId": target.id,
                    "password": "target-pass2"
                }
            }),
        ),
        (
            "createBackup",
            "createBackup",
            r#"mutation { createBackup(input: { password: "step-up-backup-pass" }) { filename } }"#,
            json!({}),
        ),
        (
            "acknowledgeAutoBackupDisabledMissingKeyNotice",
            "acknowledgeAutoBackupDisabledMissingKeyNotice",
            r#"mutation { acknowledgeAutoBackupDisabledMissingKeyNotice { enabled autoBackupDisabledMissingKeyNotice } }"#,
            json!({}),
        ),
        (
            "completeSetup",
            "completeSetup",
            r#"mutation { completeSetup { completed } }"#,
            json!({}),
        ),
        (
            "beginInstallPlugin",
            "beginInstallPlugin",
            r#"mutation($pluginId: ID!) { beginInstallPlugin(pluginId: $pluginId) { pluginId } }"#,
            json!({ "pluginId": "missing-plugin" }),
        ),
        (
            "createNotificationChannel",
            "createNotificationChannel",
            r#"mutation($input: CreateNotificationChannelInput!) { createNotificationChannel(input: $input) { id } }"#,
            json!({
                "input": {
                    "name": "Step-up notification",
                    "channelType": "webhook",
                    "config": []
                }
            }),
        ),
        (
            "startExternalImportSources",
            "startExternalImportSources",
            r#"mutation($requestKey: String!, $input: ExecuteExternalImportInput!) { startExternalImportSources(requestKey: $requestKey, input: $input) { runId } }"#,
            json!({
                "requestKey": "step-up-source-import",
                "input": {
                    "prowlarr": null,
                    "sourceWarmupSessionIds": [],
                    "selectedDownloadClientDedupKeys": [],
                    "selectedIndexerDedupKeys": [],
                    "downloadClientApiKeyOverrides": [],
                    "downloadClientPasswordOverrides": [],
                    "indexerApiKeyOverrides": []
                }
            }),
        ),
        (
            "saveExternalImportSetupSecretDraft",
            "saveExternalImportSetupSecretDraft",
            r#"mutation($input: SaveExternalImportSetupSecretDraftInput!) { saveExternalImportSetupSecretDraft(input: $input) { updatedAt } }"#,
            json!({
                "input": {
                    "instanceApiKeys": [
                        {
                            "instanceId": "step-up-sonarr",
                            "kind": "SONARR",
                            "apiKey": "step-up-secret"
                        }
                    ],
                    "downloadClientApiKeyOverrides": [],
                    "downloadClientPasswordOverrides": [],
                    "indexerApiKeyOverrides": []
                }
            }),
        ),
        (
            "startExternalRuleImport",
            "startExternalRuleImport",
            r#"mutation($requestKey: String!, $input: ExternalRuleImportInput!) { startExternalRuleImport(requestKey: $requestKey, input: $input) { id } }"#,
            json!({
                "requestKey": "step-up-rule-import",
                "input": {
                    "source": "MAINTAINERR",
                    "baseUrl": "http://127.0.0.1:9"
                }
            }),
        ),
        (
            "clearExternalImportSetupSecretDraft",
            "clearExternalImportSetupSecretDraft",
            r#"mutation { clearExternalImportSetupSecretDraft { cleared } }"#,
            json!({}),
        ),
        (
            "createPostProcessingScript",
            "createPostProcessingScript",
            r#"mutation($input: CreatePostProcessingScriptInput!) { createPostProcessingScript(input: $input) { id } }"#,
            json!({
                "input": {
                    "name": "Step-up post-processing script",
                    "scriptType": "inline",
                    "scriptContent": "true",
                    "inlineShellAcknowledged": true,
                    "appliedFacets": ["movie"]
                }
            }),
        ),
        (
            "createLibrary",
            "createLibrary",
            r#"mutation($input: CreateLibraryInput!) { createLibrary(input: $input) { id } }"#,
            json!({
                "input": {
                    "facet": "MOVIE",
                    "name": "Step-up Library",
                    "roots": [{ "path": library_root, "isDefault": true }]
                }
            }),
        ),
    ];

    for (name, field_key, query, variables) in cases {
        let body = gql_with_token(&ctx, query, variables, &token).await;
        assert!(
            body.get("errors").is_some(),
            "expected {name} to require MFA step-up: {body}"
        );
        assert_mfa_step_up_required(&body);
        assert!(
            body["data"].is_null() || body["data"][field_key].is_null(),
            "blocked mutation should not return data for {name}: {body}"
        );
    }
}

#[tokio::test]
async fn graphql_post_processing_inline_shell_requires_acknowledgement() {
    let ctx = TestContext::new().await;
    let create = r#"mutation($input: CreatePostProcessingScriptInput!) {
        createPostProcessingScript(input: $input) { id scriptType enabled }
    }"#;

    let missing_type = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Missing type",
                "scriptContent": "true"
            }
        }),
    )
    .await;
    assert!(
        missing_type.get("errors").is_some(),
        "missing scriptType should fail: {missing_type}"
    );

    let invalid_type = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Invalid type",
                "scriptType": "bogus",
                "scriptContent": "true"
            }
        }),
    )
    .await;
    assert!(
        invalid_type.get("errors").is_some(),
        "invalid scriptType should fail: {invalid_type}"
    );

    let bare_file_path = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Bare file path",
                "scriptType": "file",
                "scriptContent": "true"
            }
        }),
    )
    .await;
    assert!(
        bare_file_path.get("errors").is_some(),
        "bare file script path should fail: {bare_file_path}"
    );

    let relative_file_path = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Relative file path",
                "scriptType": "file",
                "scriptContent": "./post-process.sh"
            }
        }),
    )
    .await;
    assert!(
        relative_file_path.get("errors").is_some(),
        "relative file script path should fail: {relative_file_path}"
    );

    let inline_without_ack = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Inline without acknowledgement",
                "scriptType": "inline",
                "scriptContent": "true"
            }
        }),
    )
    .await;
    assert!(
        inline_without_ack.get("errors").is_some(),
        "inline create should require acknowledgement: {inline_without_ack}"
    );

    let file_without_ack = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "File without acknowledgement",
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "appliedFacets": ["movie"]
            }
        }),
    )
    .await;
    assert_no_errors(&file_without_ack);
    assert_eq!(
        file_without_ack["data"]["createPostProcessingScript"]["scriptType"],
        "file"
    );
    let file_id = file_without_ack["data"]["createPostProcessingScript"]["id"]
        .as_str()
        .expect("file script id");

    let update_file_to_relative = gql(
        &ctx,
        r#"mutation($input: UpdatePostProcessingScriptInput!) {
            updatePostProcessingScript(input: $input) { id scriptContent }
        }"#,
        json!({
            "input": {
                "id": file_id,
                "scriptContent": "relative-post-process.sh"
            }
        }),
    )
    .await;
    assert!(
        update_file_to_relative.get("errors").is_some(),
        "file script update to a relative path should fail: {update_file_to_relative}"
    );

    let inline_with_ack = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Inline with acknowledgement",
                "scriptType": "inline",
                "scriptContent": "true",
                "inlineShellAcknowledged": true,
                "appliedFacets": ["movie"]
            }
        }),
    )
    .await;
    assert_no_errors(&inline_with_ack);
    let inline_id = inline_with_ack["data"]["createPostProcessingScript"]["id"]
        .as_str()
        .expect("inline script id");

    let update_inline_without_ack = gql(
        &ctx,
        r#"mutation($input: UpdatePostProcessingScriptInput!) {
            updatePostProcessingScript(input: $input) { id scriptContent }
        }"#,
        json!({
            "input": {
                "id": inline_id,
                "scriptContent": "echo changed"
            }
        }),
    )
    .await;
    assert!(
        update_inline_without_ack.get("errors").is_some(),
        "inline content update should require acknowledgement: {update_inline_without_ack}"
    );

    let update_inline_with_ack = gql(
        &ctx,
        r#"mutation($input: UpdatePostProcessingScriptInput!) {
            updatePostProcessingScript(input: $input) { id scriptContent }
        }"#,
        json!({
            "input": {
                "id": inline_id,
                "scriptContent": "echo changed",
                "inlineShellAcknowledged": true
            }
        }),
    )
    .await;
    assert_no_errors(&update_inline_with_ack);

    let update_language = r#"mutation($input: UpdatePostProcessingScriptInput!) {
        updatePostProcessingScript(input: $input) { id language }
    }"#;
    let language_without_ack = gql(
        &ctx,
        update_language,
        json!({ "input": { "id": inline_id, "language": "PYTHON" } }),
    )
    .await;
    assert!(
        language_without_ack.get("errors").is_some(),
        "inline language change should require acknowledgement: {language_without_ack}"
    );
    let language_with_ack = gql(
        &ctx,
        update_language,
        json!({
            "input": {
                "id": inline_id,
                "language": "PYTHON",
                "inlineShellAcknowledged": true
            }
        }),
    )
    .await;
    assert_no_errors(&language_with_ack);
    assert_eq!(
        language_with_ack["data"]["updatePostProcessingScript"]["language"],
        "PYTHON"
    );
    let unchanged_language = gql(
        &ctx,
        update_language,
        json!({ "input": { "id": inline_id, "language": "PYTHON" } }),
    )
    .await;
    assert_no_errors(&unchanged_language);

    let toggle = r#"mutation($id: ID!, $inlineShellAcknowledged: Boolean) {
        togglePostProcessingScript(id: $id, inlineShellAcknowledged: $inlineShellAcknowledged) {
            id
            enabled
        }
    }"#;

    let disable_inline = gql(&ctx, toggle, json!({ "id": inline_id })).await;
    assert_no_errors(&disable_inline);
    assert_eq!(
        disable_inline["data"]["togglePostProcessingScript"]["enabled"],
        false
    );

    let enable_inline_without_ack = gql(&ctx, toggle, json!({ "id": inline_id })).await;
    assert!(
        enable_inline_without_ack.get("errors").is_some(),
        "inline enable should require acknowledgement: {enable_inline_without_ack}"
    );

    let enable_inline_with_ack = gql(
        &ctx,
        toggle,
        json!({
            "id": inline_id,
            "inlineShellAcknowledged": true
        }),
    )
    .await;
    assert_no_errors(&enable_inline_with_ack);
    assert_eq!(
        enable_inline_with_ack["data"]["togglePostProcessingScript"]["enabled"],
        true
    );
}

#[tokio::test]
async fn graphql_scheduled_script_round_trips_and_schedules_validate() {
    let ctx = TestContext::new().await;
    let create = r#"mutation($input: CreatePostProcessingScriptInput!) {
        createPostProcessingScript(input: $input) {
            id language trigger runOnStartup scheduleDescription
            schedule { kind expression everySeconds timeLocal days }
        }
    }"#;

    let missing_schedule = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Scheduled without schedule",
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "trigger": "SCHEDULE"
            }
        }),
    )
    .await;
    assert!(
        missing_schedule.get("errors").is_some(),
        "scheduled script without a schedule should fail: {missing_schedule}"
    );

    let short_interval = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Scheduled too often",
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "trigger": "SCHEDULE",
                "schedule": { "kind": "INTERVAL", "everySeconds": 30 }
            }
        }),
    )
    .await;
    assert!(
        short_interval.get("errors").is_some(),
        "interval under the floor should fail: {short_interval}"
    );

    let created = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Scheduled fixture",
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "language": "PYTHON",
                "trigger": "SCHEDULE",
                "runOnStartup": true,
                "schedule": { "kind": "CRON", "expression": "*/15 * * * *" }
            }
        }),
    )
    .await;
    assert_no_errors(&created);
    let script = &created["data"]["createPostProcessingScript"];
    assert_eq!(script["language"], "PYTHON");
    assert_eq!(script["trigger"], "SCHEDULE");
    assert_eq!(script["runOnStartup"], true);
    assert_eq!(script["schedule"]["kind"], "CRON");
    assert_eq!(script["schedule"]["expression"], "*/15 * * * *");
    let script_id = script["id"].as_str().expect("scheduled script id");

    let import_script = gql(
        &ctx,
        create,
        json!({
            "input": {
                "name": "Import fixture",
                "scriptType": "file",
                "scriptContent": "/bin/true"
            }
        }),
    )
    .await;
    assert_no_errors(&import_script);
    let import = &import_script["data"]["createPostProcessingScript"];
    assert_eq!(import["language"], "SHELL");
    assert_eq!(import["trigger"], "POST_IMPORT");
    assert_eq!(import["runOnStartup"], false);
    assert!(import["schedule"].is_null(), "{import}");
    assert!(import["scheduleDescription"].is_null(), "{import}");

    let scheduled = gql(
        &ctx,
        r#"query {
            postProcessingScripts(trigger: SCHEDULE) {
                id trigger scheduleDescription schedule { kind expression }
            }
        }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&scheduled);
    let scheduled = scheduled["data"]["postProcessingScripts"]
        .as_array()
        .expect("script list");
    assert_eq!(scheduled.len(), 1, "{scheduled:?}");
    assert_eq!(scheduled[0]["id"], script_id);
    assert_eq!(scheduled[0]["scheduleDescription"], "*/15 * * * *");

    let all = gql(&ctx, r#"query { postProcessingScripts { id } }"#, json!({})).await;
    assert_no_errors(&all);
    assert_eq!(
        all["data"]["postProcessingScripts"]
            .as_array()
            .expect("script list")
            .len(),
        2
    );

    let updated = gql(
        &ctx,
        r#"mutation($input: UpdatePostProcessingScriptInput!) {
            updatePostProcessingScript(input: $input) { id scheduleDescription }
        }"#,
        json!({
            "input": {
                "id": script_id,
                "schedule": { "kind": "DAILY", "timeLocal": "03:30" }
            }
        }),
    )
    .await;
    assert_no_errors(&updated);
    assert_eq!(
        updated["data"]["updatePostProcessingScript"]["scheduleDescription"],
        "Daily at 03:30"
    );

    let change_trigger = gql(
        &ctx,
        r#"mutation($input: UpdatePostProcessingScriptInput!) {
            updatePostProcessingScript(input: $input) { id trigger }
        }"#,
        json!({ "input": { "id": script_id, "trigger": "POST_IMPORT" } }),
    )
    .await;
    assert!(
        change_trigger.get("errors").is_some(),
        "changing a script's trigger should fail: {change_trigger}"
    );

    let created_disabled = gql(
        &ctx,
        r#"mutation($input: CreatePostProcessingScriptInput!) {
            createPostProcessingScript(input: $input) { id enabled trigger }
        }"#,
        json!({
            "input": {
                "name": "Disabled scheduled fixture",
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "trigger": "SCHEDULE",
                "enabled": false,
                "schedule": { "kind": "MANUAL" }
            }
        }),
    )
    .await;
    assert_no_errors(&created_disabled);
    assert_eq!(
        created_disabled["data"]["createPostProcessingScript"]["enabled"],
        false
    );

    let validate = r#"query($schedule: ScriptScheduleInput!) {
        validateScriptSchedule(schedule: $schedule) { valid error description nextRuns }
    }"#;
    let valid = gql(
        &ctx,
        validate,
        json!({ "schedule": { "kind": "CRON", "expression": "30 3 * * 1" } }),
    )
    .await;
    assert_no_errors(&valid);
    let valid = &valid["data"]["validateScriptSchedule"];
    assert_eq!(valid["valid"], true);
    assert!(valid["error"].is_null(), "{valid}");
    assert_eq!(valid["description"], "30 3 * * 1");
    let next_runs = valid["nextRuns"].as_array().expect("next runs");
    assert_eq!(next_runs.len(), 3, "{valid}");
    let next_runs = next_runs
        .iter()
        .map(|run| {
            chrono::DateTime::parse_from_rfc3339(run.as_str().expect("next run text"))
                .expect("next run timestamp")
        })
        .collect::<Vec<_>>();
    assert!(
        next_runs.windows(2).all(|pair| pair[0] < pair[1]),
        "next runs should be increasing: {next_runs:?}"
    );

    let invalid = gql(
        &ctx,
        validate,
        json!({ "schedule": { "kind": "CRON", "expression": "not a cron" } }),
    )
    .await;
    assert_no_errors(&invalid);
    let invalid = &invalid["data"]["validateScriptSchedule"];
    assert_eq!(invalid["valid"], false);
    assert!(invalid["error"].is_string(), "{invalid}");
    assert_eq!(invalid["nextRuns"], json!([]));
}

#[tokio::test]
async fn graphql_jobs_report_a_stored_schedule_that_no_longer_parses() {
    let ctx = TestContext::new().await;
    let create = r#"mutation($input: CreatePostProcessingScriptInput!) {
        createPostProcessingScript(input: $input) { id }
    }"#;
    let create_scheduled = |name: &'static str| {
        json!({
            "input": {
                "name": name,
                "scriptType": "file",
                "scriptContent": "/bin/true",
                "trigger": "SCHEDULE",
                "schedule": { "kind": "CRON", "expression": "30 1 * * *" }
            }
        })
    };

    let stale = gql(&ctx, create, create_scheduled("Stale schedule fixture")).await;
    assert_no_errors(&stale);
    let stale_id = stale["data"]["createPostProcessingScript"]["id"]
        .as_str()
        .expect("script id")
        .to_string();

    // A form an earlier release accepted and the current parser refuses.
    sqlx::query("UPDATE post_processing_scripts SET schedule_json = ? WHERE id = ?")
        .bind(r#"{"kind":"cron","expression":"MON TUE * * *"}"#)
        .bind(&stale_id)
        .execute(ctx.db.pool())
        .await
        .expect("store an unparseable schedule");

    // Saving another scheduled script reloads the schedule set from the store.
    let healthy = gql(&ctx, create, create_scheduled("Healthy schedule fixture")).await;
    assert_no_errors(&healthy);
    let healthy_id = healthy["data"]["createPostProcessingScript"]["id"]
        .as_str()
        .expect("script id")
        .to_string();

    let jobs = gql(
        &ctx,
        r#"query { jobs { key customJobId schedule { nextRunAt errorReason } } }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&jobs);
    let jobs = jobs["data"]["jobs"].as_array().expect("job list");
    let custom = |id: &str| {
        jobs.iter()
            .find(|job| job["customJobId"] == id)
            .unwrap_or_else(|| panic!("custom job {id} listed: {jobs:?}"))
    };

    let stale = custom(&stale_id);
    assert_eq!(stale["schedule"]["errorReason"], "SCRIPTS_SCHEDULE_INVALID");
    assert!(stale["schedule"]["nextRunAt"].is_null(), "{stale}");

    let healthy = custom(&healthy_id);
    assert!(healthy["schedule"]["errorReason"].is_null(), "{healthy}");
    assert!(healthy["schedule"]["nextRunAt"].is_string(), "{healthy}");
    assert!(
        jobs.iter()
            .filter(|job| job["customJobId"].is_null())
            .all(|job| job["schedule"]["errorReason"].is_null()),
        "built-in jobs carry no schedule reason"
    );
}

#[tokio::test]
async fn graphql_config_step_up_token_satisfies_protected_settings_mutation() {
    let ctx = TestContext::new().await;
    let (_admin, token, totp_code) =
        enable_form_login_with_config_step_up(&ctx, "admin", "admin-pass1").await;
    let step_up = gql_with_token(
        &ctx,
        r#"mutation($code: String!) { mfaVerifyStepUp(input: { code: $code }) { token } }"#,
        json!({ "code": totp_code }),
        &token,
    )
    .await;
    assert_no_errors(&step_up);
    let step_up_token = step_up["data"]["mfaVerifyStepUp"]["token"]
        .as_str()
        .expect("step-up token");

    let body = gql_with_token(
        &ctx,
        r#"mutation($input: CreateUserInput!) { createUser(input: $input) { id username } }"#,
        json!({
            "input": {
                "username": "stepped_up_user",
                "password": "stepped-pass1",
                "appPermissions": [],
                "libraryPermissions": []
            }
        }),
        step_up_token,
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["createUser"]["username"], "stepped_up_user");

    let external_import = gql_with_token(
        &ctx,
        r#"mutation($requestKey: String!, $input: ExecuteExternalImportInput!) { startExternalImportSources(requestKey: $requestKey, input: $input) { runId items { key } } }"#,
        json!({
            "requestKey": "stepped-up-source-import",
            "input": {
                "prowlarr": null,
                "sourceWarmupSessionIds": [],
                "selectedDownloadClientDedupKeys": [],
                "selectedIndexerDedupKeys": [],
                "downloadClientApiKeyOverrides": [],
                "downloadClientPasswordOverrides": [],
                "indexerApiKeyOverrides": []
            }
        }),
        step_up_token,
    )
    .await;
    assert_no_errors(&external_import);
    let accepted = &external_import["data"]["startExternalImportSources"];
    assert!(
        accepted["runId"].as_str().is_some_and(|id| !id.is_empty())
            && accepted["items"].as_array().is_some_and(Vec::is_empty),
        "stepped-up external import should be accepted: {external_import}"
    );
}

#[tokio::test]
async fn graphql_api_key_creation_requires_step_up_only_for_enrolled_totp() {
    let ctx = TestContext::new().await;
    let (mut admin, _token, _totp_code) =
        enable_form_login_with_config_step_up(&ctx, "admin", "admin-pass1").await;
    admin.authorization.actor_capabilities = scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT;
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "auth.mfa.require_config_step_up",
            None,
            "false",
            "test",
            None,
        )
        .await
        .expect("disable configuration step-up");

    let create = r#"
        mutation { createMyApiKey(input: { label: "integration" }) { apiKey key { id label } } }
    "#;
    let blocked = api_key_management_schema_exec(&ctx, &admin, None, create).await;
    let (_, code) = first_graphql_error_message_and_code(&blocked);
    assert_eq!(code, "MFA_STEP_UP_REQUIRED");

    assert_no_errors(&api_key_management_schema_exec(&ctx, &admin, Some(i64::MAX), create).await);

    let no_factor_ctx = TestContext::new().await;
    let mut actor = no_factor_ctx
        .app
        .find_or_create_default_user()
        .await
        .expect("default user");
    actor.authorization.actor_capabilities = scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT;
    assert_no_errors(&api_key_management_schema_exec(&no_factor_ctx, &actor, None, create).await);
}

#[tokio::test]
async fn graphql_set_own_password_does_not_require_config_step_up() {
    let ctx = TestContext::new().await;
    let (admin, token, _totp_code) =
        enable_form_login_with_config_step_up(&ctx, "admin", "admin-pass1").await;

    let body = gql_with_token(
        &ctx,
        r#"mutation($input: SetUserPasswordInput!) { setUserPassword(input: $input) { id username } }"#,
        json!({
            "input": {
                "userId": admin.id,
                "password": "admin-pass2",
                "currentPassword": "admin-pass1"
            }
        }),
        &token,
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["setUserPassword"]["username"], "admin");
}

#[tokio::test]
async fn graphql_users_query() {
    let ctx = TestContext::new().await;
    // Trigger default admin user creation first
    gql(&ctx, "{ me { id } }", json!({})).await;

    let body = gql(&ctx, "{ users { id username } }", json!({})).await;
    assert_no_errors(&body);
    let users = body["data"]["users"].as_array().unwrap();
    assert!(!users.is_empty(), "should have at least one user");
}

#[tokio::test]
async fn graphql_create_user() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let body = gql(
        &ctx,
        r#"mutation($input: CreateUserInput!) {
            createUser(input: $input) { id username }
        }"#,
        json!({ "input": { "username": "testuser", "password": "testpass123", "appPermissions": [], "libraryPermissions": [] } }),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["createUser"]["username"], "testuser");
}

#[tokio::test]
async fn graphql_create_user_rejects_short_password() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let body = gql(
        &ctx,
        r#"mutation($input: CreateUserInput!) {
            createUser(input: $input) { id username }
        }"#,
        json!({ "input": { "username": "shortpass", "password": "1234567", "appPermissions": [], "libraryPermissions": [] } }),
    )
    .await;

    let errors = body["errors"].as_array().expect("graphql errors");
    let message = errors[0]["message"]
        .as_str()
        .expect("graphql error message");
    assert!(
        message.contains("password must be at least 8 characters"),
        "expected short-password validation error: {body}"
    );
}

#[tokio::test]
async fn graphql_users_query_exposes_auth_factor_status_with_manage_users() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let with_factors = ctx
        .app
        .create_user(
            &admin,
            "factor_status".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create factor status user");
    let without_factors = ctx
        .app
        .create_user(
            &admin,
            "factor_status_empty".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create user without factors");

    enroll_totp_for_test(&ctx, &with_factors).await;
    seed_test_passkey(&ctx, &with_factors.id, "factor-status-credential").await;

    let body = schema_exec(
        &ctx,
        "{ users { id username loginEnabled isDefaultAdmin hasMfa hasPasskey } }",
        Some(manage_users_actor("user-manager")),
    )
    .await;
    assert_no_errors(&body);
    let users = body["data"]["users"].as_array().expect("users");
    let row_with_factors = users
        .iter()
        .find(|row| row["id"].as_str() == Some(with_factors.id.as_str()))
        .expect("user with factors in users query");
    assert_eq!(row_with_factors["hasMfa"], true);
    assert_eq!(row_with_factors["hasPasskey"], true);
    assert_eq!(row_with_factors["loginEnabled"], true);
    assert_eq!(row_with_factors["isDefaultAdmin"], false);

    let row_without_factors = users
        .iter()
        .find(|row| row["id"].as_str() == Some(without_factors.id.as_str()))
        .expect("user without factors in users query");
    assert_eq!(row_without_factors["hasMfa"], false);
    assert_eq!(row_without_factors["hasPasskey"], false);
}

#[tokio::test]
async fn graphql_users_auth_factor_status_matches_the_single_user_read() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let mut created = Vec::new();
    for username in [
        "emberfall_totp",
        "cinderwake_passkeys",
        "ashgrove_both",
        "emberfall_none",
    ] {
        created.push(
            ctx.app
                .create_user(
                    &admin,
                    username.to_string(),
                    "s3cr3t!!".to_string(),
                    AppPermissionMask::NONE,
                    vec![],
                )
                .await
                .expect("create factor user"),
        );
    }
    enroll_totp_for_test(&ctx, &created[0]).await;
    seed_test_passkey(&ctx, &created[1].id, "cinderwake-passkey-1").await;
    seed_test_passkey(&ctx, &created[1].id, "cinderwake-passkey-2").await;
    enroll_totp_for_test(&ctx, &created[2]).await;
    seed_test_passkey(&ctx, &created[2].id, "ashgrove-passkey").await;

    let body = schema_exec(
        &ctx,
        "{ users { id hasMfa hasPasskey } }",
        Some(manage_users_actor("factor-batch-manager")),
    )
    .await;
    assert_no_errors(&body);
    let rows = body["data"]["users"].as_array().expect("users");
    let all_users = ctx.app.list_users(&admin).await.expect("list users");
    assert_eq!(rows.len(), all_users.len());
    for row in rows {
        let id = row["id"].as_str().expect("user id");
        let single = ctx
            .app
            .user_auth_factor_status(id)
            .await
            .expect("single-user factor status");
        assert_eq!(row["hasMfa"], single.has_mfa, "hasMfa for {id}");
        assert_eq!(row["hasPasskey"], single.has_passkey, "hasPasskey for {id}");
    }
    let expected = [(true, false), (false, true), (true, true), (false, false)];
    for (user, (has_mfa, has_passkey)) in created.iter().zip(expected) {
        let row = rows
            .iter()
            .find(|row| row["id"].as_str() == Some(user.id.as_str()))
            .expect("created user listed");
        assert_eq!(row["hasMfa"], has_mfa, "hasMfa for {}", user.username);
        assert_eq!(
            row["hasPasskey"], has_passkey,
            "hasPasskey for {}",
            user.username
        );
    }

    // More ids than one statement takes, with the factor owners spread
    // across the statements.
    let mut ids: Vec<String> = (0..1_200)
        .map(|index| format!("absent-{index:04}"))
        .collect();
    for (offset, user) in created.iter().enumerate() {
        ids.insert(offset * 400, user.id.clone());
    }
    let batched = ctx
        .app
        .users_auth_factor_status(&ids)
        .await
        .expect("batched factor status");
    assert_eq!(batched.len(), ids.len());
    for id in &ids {
        let single = ctx
            .app
            .user_auth_factor_status(id)
            .await
            .expect("single-user factor status");
        assert_eq!(batched[id], single, "factor status for {id}");
    }
}

#[tokio::test]
async fn graphql_users_list_only_active_verified_media_server_links() {
    let ctx = TestContext::new().await;
    let now = Utc::now();
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let mut created = Vec::new();
    for username in ["emberfall_linked", "cinderwake_pending", "ashgrove_local"] {
        created.push(
            ctx.app
                .create_user(
                    &admin,
                    username.to_string(),
                    "s3cr3t!!".to_string(),
                    AppPermissionMask::NONE,
                    vec![],
                )
                .await
                .expect("create user"),
        );
    }
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    for (id, provider) in [
        ("jellyfin-emberfall", MediaServerProvider::Jellyfin),
        ("plex-emberfall", MediaServerProvider::Plex),
        ("plex-cinderwake", MediaServerProvider::Plex),
    ] {
        MediaServerConnectionRepository::create(
            &media_servers,
            MediaServerConnection {
                id: id.to_string(),
                provider,
                display_name: id.to_string(),
                base_url: ctx.smg_server.uri(),
                external_url: None,
                enabled: true,
                login_enabled: true,
                linking_enabled: true,
                auto_add_enabled: false,
                default_app_permissions: AppPermissionMask::NONE,
                default_library_grants: Vec::new(),
                machine_id: None,
                api_key: Some(format!("{id}-api-key")),
                emby_server_id: None,
                emby_connect_enabled: false,
                silo_api_url: None,
                silo_server_id: None,
                path_mappings: Vec::new(),
                created_at: now,
                updated_at: now,
            },
        )
        .await
        .expect("seed media server connection");
    }
    // One user is linked to Plex first, then Jellyfin, then a second Plex
    // server, so creation order differs from alphabetical order; another has
    // only a pending and a disabled link.
    for (id, user, provider, connection, status, verified, minutes_ago) in [
        (
            "link-1",
            &created[0],
            "plex",
            "plex-emberfall",
            "active",
            true,
            30,
        ),
        (
            "link-2",
            &created[0],
            "jellyfin",
            "jellyfin-emberfall",
            "active",
            true,
            20,
        ),
        (
            "link-3",
            &created[0],
            "plex",
            "plex-cinderwake",
            "active",
            true,
            10,
        ),
        (
            "link-4",
            &created[1],
            "jellyfin",
            "jellyfin-emberfall",
            "pending_claim",
            false,
            5,
        ),
        (
            "link-5",
            &created[1],
            "plex",
            "plex-emberfall",
            "disabled",
            true,
            1,
        ),
    ] {
        sqlx::query(
            "INSERT INTO user_external_accounts
                (id, user_id, provider, connection_id, external_user_id, username,
                 status, verified_at, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&user.id)
        .bind(provider)
        .bind(connection)
        .bind(format!("{id}-external"))
        .bind(format!("{id}-name"))
        .bind(status)
        .bind(verified.then(|| now.to_rfc3339()))
        .bind((now - chrono::Duration::minutes(minutes_ago)).to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(ctx.db.pool())
        .await
        .expect("seed external account");
    }

    let body = schema_exec(
        &ctx,
        "{ users { id linkedMediaServers } }",
        Some(manage_users_actor("link-status-manager")),
    )
    .await;
    assert_no_errors(&body);
    let rows = body["data"]["users"].as_array().expect("users");
    let linked = |user: &User| {
        rows.iter()
            .find(|row| row["id"].as_str() == Some(user.id.as_str()))
            .map(|row| row["linkedMediaServers"].clone())
            .expect("created user listed")
    };
    assert_eq!(linked(&created[0]), json!(["PLEX", "JELLYFIN"]));
    assert_eq!(linked(&created[1]), json!([]));
    assert_eq!(linked(&created[2]), json!([]));
}

#[tokio::test]
async fn graphql_set_user_login_enabled_updates_status_and_auth_epoch() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let target = ctx
        .app
        .create_user(
            &admin,
            "graphql-suspended-user".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create target user");
    let previous_epoch = ctx.auth_runtime.snapshot().epoch;

    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ setUserLoginEnabled(input: {{ userId: "{}", enabled: false }}) {{ id loginEnabled isDefaultAdmin hasPassword }} }}"#,
            target.id
        ),
        Some(manage_users_actor("login-status-manager")),
    )
    .await;
    assert_no_errors(&body);
    let payload = &body["data"]["setUserLoginEnabled"];
    assert_eq!(payload["id"], target.id);
    assert_eq!(payload["loginEnabled"], false);
    assert_eq!(payload["isDefaultAdmin"], false);
    assert_eq!(payload["hasPassword"], true);
    assert_eq!(ctx.auth_runtime.snapshot().epoch, previous_epoch + 1);
}

/// Runs `query` the way an operation on an open WebSocket does: with the
/// user, epoch and revocation watch the connection captured when it opened.
async fn ws_connection_exec(
    ctx: &TestContext,
    query: &str,
    user: &User,
    revocation: &scryer_interface::context::UserRevocationWatch,
) -> Value {
    let request = graphql_turbo::Request::new(query)
        .data(user.clone())
        .data(scryer_interface::context::ConnectionAuthEpoch(
            ctx.auth_runtime.snapshot().epoch,
        ))
        .data(scryer_interface::context::ConnectionUserRevocation(
            revocation.clone(),
        ));
    serde_json::to_value(ctx.schema.execute(request).await).expect("serialize gql response")
}

#[tokio::test]
async fn permission_edits_and_deletion_revoke_only_the_edited_users_connections() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let mut users = Vec::new();
    for username in [
        "revoke-app-user",
        "revoke-library-user",
        "revoke-deleted-user",
    ] {
        let user = ctx
            .app
            .create_user(
                &admin,
                username.to_string(),
                "s3cr3t!!".to_string(),
                AppPermissionMask::NONE,
                vec![],
            )
            .await
            .expect("create user");
        users.push(ctx.app.attach_user_authorization(user).await.unwrap());
    }
    let epoch = ctx.auth_runtime.snapshot().epoch;
    let mark = ctx.auth_runtime.user_revocation_mark();
    let watches = users
        .iter()
        .map(|user| ctx.auth_runtime.watch_user_revocation(&user.id, mark))
        .collect::<Vec<_>>();
    let admin_watch = ctx.auth_runtime.watch_user_revocation(&admin.id, mark);
    for (user, watch) in users.iter().zip(&watches) {
        let body = ws_connection_exec(&ctx, "{ me { id } }", user, watch).await;
        assert_eq!(body["data"]["me"]["id"], user.id.as_str(), "{body}");
    }

    let edits = [
        format!(
            r#"mutation {{ setUserAppPermissions(input: {{ userId: "{}", permissions: [MANAGE_LISTS] }}) {{ id }} }}"#,
            users[0].id
        ),
        format!(
            r#"mutation {{ setUserLibraryPermissions(input: {{ userId: "{}", grants: [{{ libraryId: "{library_id}", permissions: [VIEW] }}] }}) {{ id }} }}"#,
            users[1].id
        ),
        format!(
            r#"mutation {{ deleteUser(id: "{}") {{ id }} }}"#,
            users[2].id
        ),
    ];
    for (index, edit) in edits.iter().enumerate() {
        assert!(!watches[index].is_revoked());
        let body = schema_exec(&ctx, edit, Some(admin.clone())).await;
        assert_no_errors(&body);
        assert!(watches[index].is_revoked(), "edit {index} revokes its user");
        for later in &watches[index + 1..] {
            assert!(!later.is_revoked(), "edit {index} leaves other users alone");
        }
        let stale = ws_connection_exec(&ctx, "{ me { id } }", &users[index], &watches[index]).await;
        assert!(
            stale["data"]["me"].is_null(),
            "the old connection cannot run an operation as the edited user: {stale}"
        );
    }
    assert!(!admin_watch.is_revoked());
    assert_eq!(
        ctx.auth_runtime.snapshot().epoch,
        epoch,
        "permission edits close no other user's connection"
    );
}

/// A session keeps working after its user loses a permission, and every
/// request made with the old token is judged by the new permissions.
#[tokio::test]
async fn demoted_users_old_token_is_refused_what_it_lost_over_http() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let manager = ctx
        .app
        .create_user(
            &admin,
            "demoted-manager".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::MANAGE_USERS,
            vec![],
        )
        .await
        .expect("create manager");
    let token = ctx
        .app
        .issue_access_token(&manager)
        .await
        .expect("issue manager token");
    ctx.auth_runtime.apply_saved_security_settings(true, false);

    let allowed = gql_with_token(&ctx, "{ users { id } }", json!({}), &token).await;
    assert_no_errors(&allowed);

    ctx.app
        .set_user_app_permissions(&admin, &manager.id, AppPermissionMask::NONE)
        .await
        .expect("demote manager");

    let refused = gql_with_token(&ctx, "{ users { id } }", json!({}), &token).await;
    assert!(refused["data"].is_null(), "{refused}");
    assert_eq!(
        refused["errors"][0]["extensions"]["reason"], "AUTHORIZATION_ACTION_PERMISSION_DENIED",
        "{refused}"
    );
    let me = gql_with_token(&ctx, "{ me { id appPermissions } }", json!({}), &token).await;
    assert_no_errors(&me);
    assert_eq!(me["data"]["me"]["id"], manager.id.as_str());
    assert_eq!(me["data"]["me"]["appPermissions"], json!([]));
}

#[tokio::test]
async fn graphql_reset_user_mfa_clears_all_authentication_factors() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let target = ctx
        .app
        .create_user(
            &admin,
            "reset_mfa_target".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create reset target");
    enroll_totp_for_test(&ctx, &target).await;
    seed_test_passkey(&ctx, &target.id, "reset-mfa-passkey").await;

    let old_token = ctx
        .app
        .issue_access_token(&target)
        .await
        .expect("issue token before reset");
    let now = Utc::now();
    let now_string = now.to_rfc3339();
    let pending_challenge = TotpEnrollmentChallengeRecord {
        id: Id::new().0,
        user_id: target.id.clone(),
        auth_session_version: None,
        secret_base32: "JBSWY3DPEHPK3PXP".to_string(),
        algorithm: "SHA1".to_string(),
        digits: 6,
        period_seconds: 30,
        created_at: now_string.clone(),
        expires_at: (now + chrono::Duration::minutes(10)).to_rfc3339(),
    };
    let totp_store = TotpStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    totp_store
        .create_enrollment_challenge(pending_challenge.clone())
        .await
        .expect("seed pending TOTP enrollment challenge");
    totp_store
        .record_failed_attempt(TotpFailedAttemptRecord {
            id: Id::new().0,
            user_id: target.id.clone(),
            attempted_at: now_string,
        })
        .await
        .expect("seed failed TOTP attempt");

    let reset = schema_exec(
        &ctx,
        &format!(
            r#"
            mutation {{
              resetUserMfa(id: "{}") {{
                id
                username
                hasMfa
                hasPasskey
              }}
            }}
            "#,
            target.id
        ),
        Some(manage_users_actor("mfa-reset-manager")),
    )
    .await;
    assert_no_errors(&reset);
    let reset_user = &reset["data"]["resetUserMfa"];
    assert_eq!(reset_user["id"], target.id);
    assert_eq!(reset_user["hasMfa"], false);
    assert_eq!(reset_user["hasPasskey"], false);

    assert!(
        totp_store
            .get_credential_for_user(&target.id)
            .await
            .expect("load TOTP credential")
            .is_none(),
        "TOTP credential should be removed"
    );
    assert!(
        totp_store
            .list_recovery_codes_for_user(&target.id)
            .await
            .expect("list recovery codes")
            .is_empty(),
        "recovery codes should be removed"
    );
    let failed_attempts = totp_store
        .count_failed_attempts_since(
            &target.id,
            &(Utc::now() - chrono::Duration::hours(1)).to_rfc3339(),
        )
        .await
        .expect("count failed attempts");
    assert_eq!(failed_attempts, 0);
    assert!(
        totp_store
            .get_enrollment_challenge(&pending_challenge.id, &target.id)
            .await
            .expect("load pending enrollment challenge")
            .is_none(),
        "pending enrollment challenges should be removed"
    );

    let passkeys = WebauthnStore::new(ctx.db.datastore())
        .list_credentials_for_user(&target.id)
        .await
        .expect("list passkeys");
    assert!(passkeys.is_empty(), "passkeys should be removed");
    assert!(
        ctx.app.authenticate_token(&old_token).await.is_err(),
        "tokens issued before MFA reset should be invalidated"
    );
    let new_token = ctx
        .app
        .issue_access_token(&target)
        .await
        .expect("issue token after reset");
    ctx.app
        .authenticate_token(&new_token)
        .await
        .expect("token issued after MFA reset should authenticate");
}

#[tokio::test]
async fn graphql_reset_user_mfa_requires_manage_users_and_rejects_self() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let target = ctx
        .app
        .create_user(
            &admin,
            "reset_mfa_authz".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create reset authz target");
    let mutation = format!(
        r#"
        mutation {{
          resetUserMfa(id: "{}") {{
            id
          }}
        }}
        "#,
        target.id
    );

    let denied = schema_exec(
        &ctx,
        &mutation,
        Some(User {
            id: Id::new().0,
            username: "not-a-manager".to_string(),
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
        }),
    )
    .await;
    assert!(
        denied
            .get("errors")
            .and_then(Value::as_array)
            .is_some_and(|errors| !errors.is_empty()),
        "reset should require Manage Users: {denied}"
    );

    let mut self_actor = target.clone();
    self_actor.authorization = UserAuthorization {
        app: AppPermissionMask::from_permissions([scryer_domain::AppPermission::ManageUsers]),
        libraries: HashMap::new(),
        default_library: LibraryPermissionMask::NONE,
        actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        login_status: Default::default(),
        loaded: true,
        caller: Default::default(),
    };
    let self_reset = schema_exec(&ctx, &mutation, Some(self_actor)).await;
    let errors = self_reset["errors"]
        .as_array()
        .expect("self reset should return errors");
    assert!(
        errors[0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("cannot reset your own authentication factors")),
        "expected self-reset rejection: {self_reset}"
    );
}

#[tokio::test]
async fn graphql_external_account_invites_expose_last_login() {
    let ctx = TestContext::new().await;
    let user = gql(
        &ctx,
        r#"mutation($input: CreateUserInput!) {
            createUser(input: $input) { id username }
        }"#,
        json!({ "input": { "username": "invitee", "password": "testpass123", "appPermissions": [], "libraryPermissions": [] } }),
    )
    .await;
    assert_no_errors(&user);
    let user_id = user["data"]["createUser"]["id"]
        .as_str()
        .expect("created user id");

    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: "jellyfin-main".to_string(),
            provider: MediaServerProvider::Jellyfin,
            display_name: "Main Jellyfin".to_string(),
            base_url: ctx.smg_server.uri(),
            external_url: None,
            enabled: true,
            login_enabled: true,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("jellyfin-api-key".to_string()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Jellyfin media server connection");

    Mock::given(method("GET"))
        .and(path("/Users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "Id": "jellyfin-user-id",
            "Name": "jellyfin-user"
        }])))
        .mount(&ctx.smg_server)
        .await;

    let invite = gql(
        &ctx,
        r#"mutation($input: CreateExternalAccountInviteInput!) {
            createExternalAccountInvite(input: $input) {
                id
                userId
                provider
                connectionId
                username
                status
                lastLoginAt
            }
        }"#,
        json!({
            "input": {
                "userId": user_id,
                "provider": "JELLYFIN",
                "connectionId": "jellyfin-main",
                "providerUserIdentifier": "jellyfin-user",
                "providerUserId": "jellyfin-user-id"
            }
        }),
    )
    .await;
    assert_no_errors(&invite);
    assert_eq!(
        invite["data"]["createExternalAccountInvite"]["lastLoginAt"],
        Value::Null
    );

    let invites = gql(
        &ctx,
        r#"query {
            externalAccountInvites {
                userId
                provider
                connectionId
                username
                status
                lastLoginAt
            }
        }"#,
        json!({}),
    )
    .await;
    assert_no_errors(&invites);
    let rows = invites["data"]["externalAccountInvites"]
        .as_array()
        .expect("invite rows");
    let row = rows
        .iter()
        .find(|row| row["userId"].as_str() == Some(user_id))
        .expect("created invite row");
    assert_eq!(row["provider"], "JELLYFIN");
    assert_eq!(row["status"], "PENDING_CLAIM");
    assert_eq!(row["lastLoginAt"], Value::Null);

    let viewer = User {
        id: "viewer".to_string(),
        username: "viewer".to_string(),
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
    };
    let denied = schema_exec(
        &ctx,
        "query { externalAccountInvites { id } }",
        Some(viewer),
    )
    .await;
    assert!(
        denied
            .get("errors")
            .and_then(Value::as_array)
            .is_some_and(|errors| !errors.is_empty()),
        "expected authorization error: {denied}"
    );
}

/// The login mutation is available without a pre-existing session.
/// After providing valid credentials, the server returns a non-empty JWT.
///
/// Note: the migration-seeded "admin" user has a NULL password_hash (it is
/// intended for dev-mode auto-login, not credential-based login). We
/// therefore create a fresh user with an explicit password to exercise the
/// full login path.
#[tokio::test]
async fn login_with_valid_credentials_returns_token() {
    let ctx = TestContext::new().await;

    // Need an actor to create the test user; admin carries the required masks.
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .create_user(
            &admin,
            "logintest".to_string(),
            "s3cr3t!!".to_string(),
            scryer_domain::AppPermissionMask::from_permissions([
                scryer_domain::AppPermission::ManageUsers,
            ]),
            vec![],
        )
        .await
        .unwrap();

    let body = schema_exec(
        &ctx,
        r#"
        mutation {
          omitted: login(input: { username: "logintest", password: "s3cr3t!!" }) {
            token persistSession expiresAt user { username appPermissions }
          }
          explicitPersistent: login(input: {
            username: "logintest"
            password: "s3cr3t!!"
            persistSession: true
          }) { token persistSession }
          explicitTab: login(input: {
            username: "logintest"
            password: "s3cr3t!!"
            persistSession: false
          }) { token persistSession }
        }
        "#,
        None,
    )
    .await;

    assert!(
        body["errors"].is_null(),
        "login should not return errors: {body}"
    );
    let token = body["data"]["omitted"]["token"].as_str().unwrap();
    assert!(!token.is_empty(), "JWT token should not be empty");
    assert_eq!(body["data"]["omitted"]["persistSession"], false);
    assert_eq!(body["data"]["explicitPersistent"]["persistSession"], true);
    assert_eq!(body["data"]["explicitTab"]["persistSession"], false);
    assert_eq!(body["data"]["omitted"]["user"]["username"], "logintest");
    assert_eq!(
        body["data"]["omitted"]["user"]["appPermissions"],
        json!(["MANAGE_USERS"])
    );

    for (field, expected) in [
        ("omitted", false),
        ("explicitPersistent", true),
        ("explicitTab", false),
    ] {
        let token = body["data"][field]["token"].as_str().expect("login token");
        let (_user, claims) = ctx
            .app
            .authenticate_token_with_claims(token)
            .await
            .expect("authenticate login token");
        assert_eq!(claims.persist_session, expected, "{field} token claim");
    }
}

#[tokio::test]
async fn me_reports_password_status_for_token_authenticated_user() {
    let ctx = TestContext::new().await;

    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .create_user(
            &admin,
            "metest".to_string(),
            "s3cr3t!!".to_string(),
            scryer_domain::AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();

    let login_body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "metest", password: "s3cr3t!!" }) { token } }"#,
        None,
    )
    .await;
    assert!(
        login_body["errors"].is_null(),
        "login should succeed: {login_body}"
    );
    let token = login_body["data"]["login"]["token"]
        .as_str()
        .expect("login token should be a string");
    let (token_user, _) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("token should authenticate");
    assert!(
        token_user.password_hash.is_none(),
        "request context user should not carry password hashes"
    );

    let me_body = schema_exec(
        &ctx,
        r#"{ me { username hasPassword accountKind } }"#,
        Some(token_user.clone()),
    )
    .await;
    assert!(me_body["errors"].is_null(), "me should succeed: {me_body}");
    assert_eq!(me_body["data"]["me"]["username"], "metest");
    assert_eq!(me_body["data"]["me"]["hasPassword"], true);
    assert_eq!(me_body["data"]["me"]["accountKind"], "LOCAL");

    let refreshed_token = ctx
        .app
        .issue_access_token(&token_user)
        .await
        .expect("redacted context user should be able to refresh a token");
    ctx.app
        .authenticate_token(&refreshed_token)
        .await
        .expect("refreshed token should authenticate");
}

/// Providing the wrong password must produce a GraphQL error — never a token.
#[tokio::test]
async fn login_with_wrong_password_returns_error() {
    let ctx = TestContext::new().await;

    // Create a user with a known password so we can test wrong-password rejection.
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .create_user(
            &admin,
            "wrongpasstest".to_string(),
            "correct_horse".to_string(),
            scryer_domain::AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();

    let body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "wrongpasstest", password: "wrong_password" }) { token } }"#,
        None,
    )
    .await;

    assert!(
        !body["errors"].is_null()
            && body["errors"]
                .as_array()
                .map(|a| !a.is_empty())
                .unwrap_or(false),
        "wrong password should return a GraphQL error: {body}"
    );
    // Verify the error is the masked bad-credentials response, not a server error.
    let error_msg = body["errors"][0]["message"].as_str().unwrap_or("");
    assert_eq!(
        error_msg,
        "Sign-in failed. Check your sign-in details and try again."
    );
}

async fn last_sign_in(ctx: &TestContext, user_id: &str) -> Option<chrono::DateTime<Utc>> {
    scryer_application::UserRepository::account_timestamps(&ctx.users, user_id)
        .await
        .expect("read account timestamps")
        .expect("account exists")
        .last_login_at
}

/// A password sign-in stamps the account's last sign-in time once the full
/// session is established; the restricted token for a required password
/// change, the requests that follow and a re-issued session do not.
#[tokio::test]
async fn a_password_sign_in_records_the_last_sign_in_time() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let user = ctx
        .app
        .create_user(
            &admin,
            "stamptest".to_string(),
            "s3cr3t!!".to_string(),
            scryer_domain::AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();
    assert_eq!(last_sign_in(&ctx, &user.id).await, None);

    let before = Utc::now();
    let login_body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "stamptest", password: "s3cr3t!!" }) { token passwordChangeRequired } }"#,
        None,
    )
    .await;
    assert!(login_body["errors"].is_null(), "login: {login_body}");
    assert_eq!(login_body["data"]["login"]["passwordChangeRequired"], true);
    assert_eq!(
        last_sign_in(&ctx, &user.id).await,
        None,
        "the restricted password-change token does not finish the sign-in"
    );
    let restricted = login_body["data"]["login"]["token"]
        .as_str()
        .expect("login token");

    let changed = gql_with_token(
        &ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "stamp-owned-password1" }) { token passwordChangeRequired } }"#,
        json!({}),
        restricted,
    )
    .await;
    assert_no_errors(&changed);
    let stamped = last_sign_in(&ctx, &user.id)
        .await
        .expect("finishing the sign-in records its time");
    assert!(
        stamped >= before - chrono::Duration::seconds(1),
        "{stamped} is older than the sign-in at {before}"
    );

    let token = changed["data"]["completeRequiredPasswordChange"]["token"]
        .as_str()
        .expect("full token");
    let me_body = gql_with_token(&ctx, "{ me { username } }", json!({}), token).await;
    assert_no_errors(&me_body);
    let (token_user, _) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("token authenticates");
    ctx.app
        .issue_access_token(&token_user)
        .await
        .expect("re-issue a session");
    assert_eq!(
        last_sign_in(&ctx, &user.id).await,
        Some(stamped),
        "an authenticated request or re-issued session is not a sign-in"
    );

    let second = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "stamptest", password: "stamp-owned-password1" }) { token passwordChangeRequired } }"#,
        None,
    )
    .await;
    assert!(second["errors"].is_null(), "second login: {second}");
    assert_eq!(second["data"]["login"]["passwordChangeRequired"], false);
    let restamped = last_sign_in(&ctx, &user.id)
        .await
        .expect("the second sign-in keeps a time");
    assert!(
        restamped >= stamped,
        "{restamped} went backwards from {stamped}"
    );
}

#[tokio::test]
async fn a_failed_sign_in_records_no_sign_in_time() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let user = ctx
        .app
        .create_user(
            &admin,
            "nostamptest".to_string(),
            "correct_horse".to_string(),
            scryer_domain::AppPermissionMask::NONE,
            vec![],
        )
        .await
        .unwrap();

    let body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "nostamptest", password: "wrong_password" }) { token } }"#,
        None,
    )
    .await;
    assert!(
        !body["errors"].is_null(),
        "wrong password must fail: {body}"
    );
    assert_eq!(last_sign_in(&ctx, &user.id).await, None);
}

#[tokio::test]
async fn delete_media_file_honors_custom_library_permissions_after_library_refactor() {
    let ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let now = Utc::now();
    let custom_library_id = Id::new().0;

    let custom_library = scryer_application::LibraryRepository::create(
        &ctx.libraries,
        Library {
            id: custom_library_id.clone(),
            facet: MediaFacet::Movie,
            name: "Scoped Movies".to_string(),
            slug: "scoped-movies".to_string(),
            is_default: false,
            roots: Vec::new(),
            created_at: now,
            updated_at: now,
        },
        vec![LibraryRootDraft {
            id: None,
            path: media_root.path().to_string_lossy().to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("create custom library");
    // Root ids are allocated, not derived from the path, so read the stored id back.
    let custom_root_id = custom_library
        .roots
        .first()
        .map(|root| root.id.clone())
        .expect("custom library should expose its root");

    let title = Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: Id::new().0,
        name: "Scoped Delete Movie".to_string(),
        library_id: custom_library_id.clone(),
        facet: MediaFacet::Movie,
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![ExternalId::new("tvdb".to_string(), "998877".to_string())],
        root_folder_id: custom_root_id,
        created_by: None,
        created_at: now,
        year: Some(2024),
        overview: Some("delete path coverage".to_string()),
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: Some("Scoped Delete Movie".to_string()),
        catalog_sort_key: String::new(),
        slug: Some("scoped-delete-movie".to_string()),
        imdb_id: Some("tt9988776".to_string()),
        runtime_minutes: Some(90),
        popularity: None,
        content_status: Some("released".to_string()),
        language: Some("eng".to_string()),
        first_aired: Some("2024-01-01".to_string()),
        network: None,
        studio: Some("Scoped Studio".to_string()),
        country: Some("usa".to_string()),
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: Some("eng".to_string()),
        metadata_fetched_at: Some(now),
        min_availability: None,
        digital_release_date: Some("2024-01-01".to_string()),
        movie_release_dates: None,
        folder_path: None,
    };
    let title = ctx.titles.create(title).await.expect("create scoped title");

    let title_folder = media_root.path().join("Scoped Delete Movie (2024)");
    std::fs::create_dir(&title_folder).expect("create title folder");
    ctx.titles
        .set_folder_path(&title.id, title_folder.to_str().unwrap())
        .await
        .expect("record title folder ownership");
    let file_path = title_folder.join("Scoped.Delete.Movie.2024.1080p.mkv");
    std::fs::write(&file_path, b"scoped-delete").expect("write media file");

    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4_096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");
    let collection = ctx
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Movie,
            collection_index: "1".to_string(),
            label: Some("1080p".to_string()),
            ordered_path: Some(file_path.to_string_lossy().to_string()),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: now,
        })
        .await
        .expect("create matching movie collection");

    let actor = User {
        id: Id::new().0,
        username: "scoped-delete-user".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: scryer_domain::AppPermissionMask::NONE,
            libraries: HashMap::from([(
                custom_library_id.clone(),
                LibraryPermissionMask::from_permission(LibraryPermission::ManageTitles),
            )]),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    };
    UserRepository::create(&ctx.users, actor.clone(), Default::default())
        .await
        .expect("create scoped-delete actor");

    let preview_body = schema_exec(
        &ctx,
        &format!(
            r#"
            query {{
              deleteMediaFilePreview(fileId: "{file_id}") {{
                fingerprint
                requiresTypedConfirmation
                stopMonitoringDefault
              }}
            }}
            "#
        ),
        Some(actor.clone()),
    )
    .await;
    assert_no_errors(&preview_body);
    let preview = &preview_body["data"]["deleteMediaFilePreview"];
    assert_eq!(preview["requiresTypedConfirmation"], json!(false));
    assert_eq!(preview["stopMonitoringDefault"], "STOP");
    let fingerprint = preview["fingerprint"]
        .as_str()
        .expect("preview fingerprint should be present");

    let stale_delete_body = schema_exec(
        &ctx,
        &format!(
            r#"
            mutation {{
              deleteMediaFile(input: {{
                fileId: "{file_id}",
                deleteFromDisk: true,
                previewFingerprint: "stale"
              }}) {{
                id
              }}
            }}
            "#
        ),
        Some(actor.clone()),
    )
    .await;
    assert!(
        stale_delete_body.get("errors").is_some(),
        "stale previews must be rejected before a deletion job is queued: {stale_delete_body}"
    );
    assert!(
        file_path.exists(),
        "stale previews must not delete the file"
    );

    let delete_body = schema_exec(
        &ctx,
        &format!(
            r#"
            mutation {{
              deleteMediaFile(input: {{
                fileId: "{file_id}",
                deleteFromDisk: true,
                previewFingerprint: "{fingerprint}"
              }}) {{
                id
                jobRun {{ id jobKey status }}
              }}
            }}
            "#
        ),
        Some(actor.clone()),
    )
    .await;
    assert_no_errors(&delete_body);
    assert_eq!(delete_body["data"]["deleteMediaFile"]["id"], file_id);
    assert_eq!(
        delete_body["data"]["deleteMediaFile"]["jobRun"]["jobKey"],
        "MEDIA_FILE_DELETION"
    );
    let delete_run_id = delete_body["data"]["deleteMediaFile"]["jobRun"]["id"]
        .as_str()
        .expect("delete job id");
    assert_eq!(
        wait_for_interactive_job(&ctx, &actor, JobKey::MediaFileDeletion, delete_run_id)
            .await
            .status,
        JobRunStatus::Completed
    );

    assert!(
        !file_path.exists(),
        "delete should remove the on-disk media file"
    );
    assert!(
        ctx.media_files
            .get_media_file_by_id(&file_id)
            .await
            .expect("lookup deleted media file")
            .is_none(),
        "delete should remove the media file row"
    );
    assert!(
        !ctx.titles
            .get_by_id(&title.id)
            .await
            .expect("read the title")
            .expect("the title stays")
            .monitored,
        "deleting a film's only file stops monitoring it by default"
    );
    assert!(
        ctx.shows
            .list_collections_for_title(&title.id)
            .await
            .expect("list remaining collections")
            .into_iter()
            .all(|entry| entry.id != collection.id),
        "delete should remove the matching movie collection row"
    );

    std::fs::create_dir_all(&title_folder).expect("recreate title folder after file deletion");
    let catalog_only_path = title_folder.join("Scoped.Delete.Movie.2024.Catalog.Only.mkv");
    std::fs::write(&catalog_only_path, b"catalog-only").expect("write catalog-only media file");
    let catalog_only_file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: catalog_only_path.to_string_lossy().to_string(),
            size_bytes: 4_096,
            quality_label: Some("720p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert catalog-only media file");

    let catalog_only_preview_body = schema_exec(
        &ctx,
        &format!(
            r#"
            query {{
              deleteMediaFilePreview(fileId: "{catalog_only_file_id}") {{
                fingerprint
              }}
            }}
            "#
        ),
        Some(actor.clone()),
    )
    .await;
    assert_no_errors(&catalog_only_preview_body);
    let catalog_only_fingerprint =
        catalog_only_preview_body["data"]["deleteMediaFilePreview"]["fingerprint"]
            .as_str()
            .expect("catalog-only preview fingerprint should be present");

    let catalog_only_delete_body = schema_exec(
        &ctx,
        &format!(
            r#"
            mutation {{
              deleteMediaFile(input: {{
                fileId: "{catalog_only_file_id}",
                previewFingerprint: "{catalog_only_fingerprint}"
              }}) {{
                id
                jobRun {{ id jobKey status }}
              }}
            }}
            "#
        ),
        Some(actor.clone()),
    )
    .await;
    assert_no_errors(&catalog_only_delete_body);
    assert_eq!(
        catalog_only_delete_body["data"]["deleteMediaFile"]["id"],
        catalog_only_file_id
    );
    let catalog_only_delete_run_id = catalog_only_delete_body["data"]["deleteMediaFile"]["jobRun"]
        ["id"]
        .as_str()
        .expect("catalog-only delete job id");
    assert_eq!(
        wait_for_interactive_job(
            &ctx,
            &actor,
            JobKey::MediaFileDeletion,
            catalog_only_delete_run_id,
        )
        .await
        .status,
        JobRunStatus::Completed
    );
    assert!(
        catalog_only_path.exists(),
        "omitting deleteFromDisk should remove only the catalog row"
    );
    assert!(
        ctx.media_files
            .get_media_file_by_id(&catalog_only_file_id)
            .await
            .expect("lookup catalog-only deleted media file")
            .is_none(),
        "catalog-only delete should remove the media file row"
    );
}

/// An explicit Manage Subtitles grant survives the write path: it is stored as
/// its own bit (nothing shadows it) and comes back on the user payload.
#[tokio::test]
async fn manage_subtitles_grant_round_trips_through_create_user() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);

    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{
            createUser(input: {{
                username: "subtitlegrant",
                password: "s3cr3t!!",
                appPermissions: [],
                libraryPermissions: [{{ libraryId: "{library_id}", permissions: [VIEW, MANAGE_SUBTITLES] }}]
            }}) {{
                id
                libraryPermissions {{ libraryId permissions }}
            }}
        }}"#
        ),
        Some(admin),
    )
    .await;
    assert_no_errors(&body);

    let grant = &body["data"]["createUser"]["libraryPermissions"][0];
    assert_eq!(grant["libraryId"], json!(library_id));
    let permissions = grant["permissions"]
        .as_array()
        .expect("permissions should be an array")
        .iter()
        .map(|value| value.as_str().expect("permission string"))
        .collect::<Vec<_>>();
    assert!(permissions.contains(&"VIEW"), "{body}");
    assert!(permissions.contains(&"MANAGE_SUBTITLES"), "{body}");
    assert!(
        !permissions.contains(&"MANAGE_TITLES"),
        "Manage Subtitles must not widen into title management: {body}"
    );
}

/// Subtitle search and download are gated on Manage Subtitles for the library
/// the media file belongs to. A viewer may still see subtitles that exist; it
/// may not ask providers for new ones or pull one down.
#[tokio::test]
async fn subtitle_search_and_download_require_manage_subtitles() {
    let ctx = TestContext::new().await;
    let media_root = tempfile::tempdir().expect("media root tempdir");
    let now = Utc::now();
    let library_id = Id::new().0;

    let library = scryer_application::LibraryRepository::create(
        &ctx.libraries,
        Library {
            id: library_id.clone(),
            facet: MediaFacet::Movie,
            name: "Lantern Vault".to_string(),
            slug: "lantern-vault".to_string(),
            is_default: false,
            roots: Vec::new(),
            created_at: now,
            updated_at: now,
        },
        vec![LibraryRootDraft {
            id: None,
            path: media_root.path().to_string_lossy().to_string(),
            is_default: true,
        }],
    )
    .await
    .expect("create subtitle library");
    let root_id = library
        .roots
        .first()
        .map(|root| root.id.clone())
        .expect("subtitle library should expose its root");

    let title = Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: Id::new().0,
        name: "Harbor Lantern".to_string(),
        library_id: library_id.clone(),
        facet: MediaFacet::Movie,
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![ExternalId::new("tvdb".to_string(), "551166".to_string())],
        root_folder_id: root_id,
        created_by: None,
        created_at: now,
        year: Some(2024),
        overview: Some("subtitle permission coverage".to_string()),
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: Some("Harbor Lantern".to_string()),
        catalog_sort_key: String::new(),
        slug: Some("harbor-lantern".to_string()),
        imdb_id: Some("tt5511663".to_string()),
        runtime_minutes: Some(96),
        popularity: None,
        content_status: Some("released".to_string()),
        language: Some("eng".to_string()),
        first_aired: Some("2024-01-01".to_string()),
        network: None,
        studio: Some("Lantern Studio".to_string()),
        country: Some("usa".to_string()),
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: Some("eng".to_string()),
        metadata_fetched_at: Some(now),
        min_availability: None,
        digital_release_date: Some("2024-01-01".to_string()),
        movie_release_dates: None,
        folder_path: None,
    };
    let title = ctx
        .titles
        .create(title)
        .await
        .expect("create subtitle title");

    let file_path = media_root.path().join("Harbor.Lantern.2024.1080p.mkv");
    std::fs::write(&file_path, b"harbor-lantern").expect("write media file");
    let file_id = ctx
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes: 4_096,
            quality_label: Some("1080p".to_string()),
            ..Default::default()
        })
        .await
        .expect("insert media file");

    let actor_with = |username: &str, permission: LibraryPermissionMask| User {
        id: Id::new().0,
        username: username.to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: scryer_domain::AppPermissionMask::NONE,
            libraries: HashMap::from([(library_id.clone(), permission)]),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    };
    let viewer = actor_with("lantern-viewer", LibraryPermissionMask::VIEW);
    let subtitle_manager = actor_with("lantern-subtitle-manager", {
        let mut mask = LibraryPermissionMask::VIEW;
        mask.insert(LibraryPermissionMask::MANAGE_SUBTITLES);
        mask
    });
    for actor in [&viewer, &subtitle_manager] {
        UserRepository::create(&ctx.users, actor.clone(), Default::default())
            .await
            .expect("create subtitle actor");
    }

    let search = format!(
        r#"
        mutation {{
          searchSubtitles(input: {{ mediaFileId: "{file_id}" }}) {{
            status
            language
            availableLanguages
            results {{ providerFileId }}
          }}
        }}
        "#
    );
    let download = format!(
        r#"
        mutation {{
          downloadSubtitle(input: {{
            mediaFileId: "{file_id}",
            providerFileId: "lantern-1",
            language: "eng"
          }}) {{
            downloaded
          }}
        }}
        "#
    );

    for (operation, label) in [
        (&search, "searchSubtitles"),
        (&download, "downloadSubtitle"),
    ] {
        let body = schema_exec(&ctx, operation, Some(viewer.clone())).await;
        let (message, code) = first_graphql_error_message_and_code(&body);
        assert_eq!(code, "UNAUTHORIZED", "{label} as a viewer: {body}");
        // The library guard reports the same message for every permission it
        // refuses, so assert the shape rather than a permission name.
        assert!(
            message.starts_with("unauthorized:"),
            "{label} should be refused by the library guard: {message}"
        );
        assert!(
            body["data"].is_null() || body["data"][label].is_null(),
            "{label} must not return data to a viewer: {body}"
        );
    }

    // A permitted search always answers with a payload; the status says why the
    // list looks the way it does. Subtitles are off in a fresh instance.
    let disabled_body = schema_exec(&ctx, &search, Some(subtitle_manager.clone())).await;
    assert_no_errors(&disabled_body);
    assert_eq!(
        disabled_body["data"]["searchSubtitles"]["status"], "DISABLED",
        "{disabled_body}"
    );

    // Turn subtitles on with two configured languages, but configure no
    // provider: the search now reports NO_PROVIDERS, resolves the preferred
    // language on the caller's behalf, and hands back the language picker.
    seed_typed_settings_definitions(&ctx).await;
    let settings_body = gql(
        &ctx,
        r#"
        mutation UpdateSubtitleSettings($input: UpdateSubtitleSettingsInput!) {
          updateSubtitleSettings(input: $input) { enabled }
        }
        "#,
        json!({
          "input": {
            "enabled": true,
            "languages": [
              { "code": "eng", "hearingImpaired": false, "forced": false },
              { "code": "spa", "hearingImpaired": false, "forced": false }
            ],
            "autoDownloadOnImport": false,
            "minimumScoreSeries": 90,
            "minimumScoreMovie": 80,
            "searchIntervalHours": 24,
            "includeAiTranslated": false,
            "includeMachineTranslated": false,
            "syncEnabled": false,
            "syncThresholdSeries": 90,
            "syncThresholdMovie": 80,
            "syncMaxOffsetSeconds": 60
          }
        }),
    )
    .await;
    assert_no_errors(&settings_body);
    assert_eq!(
        settings_body["data"]["updateSubtitleSettings"]["enabled"],
        true
    );

    let search_body = schema_exec(&ctx, &search, Some(subtitle_manager)).await;
    assert_no_errors(&search_body);
    let payload = &search_body["data"]["searchSubtitles"];
    assert_eq!(payload["status"], "NO_PROVIDERS", "{search_body}");
    assert_eq!(
        payload["language"], "eng",
        "an omitted language should resolve to the first configured one: {search_body}"
    );
    assert_eq!(
        payload["availableLanguages"],
        json!(["eng", "spa"]),
        "the payload carries the picker's options: {search_body}"
    );
    assert_eq!(
        payload["results"].as_array().map(Vec::len),
        Some(0),
        "no provider can return matches: {search_body}"
    );
}

/// Most queries require a user in the request context.  Executing one via the
/// schema directly (without injecting a User) must return an authentication
/// error rather than leaking data.
#[tokio::test]
async fn unauthenticated_request_returns_error() {
    let ctx = TestContext::new().await;

    // `titles` calls actor_from_ctx — must fail without a user in context.
    let body = schema_exec(&ctx, "{ titles { items { id } } }", None).await;

    let errors = body["errors"].as_array().expect("should have errors");
    assert!(
        !errors.is_empty(),
        "unauthenticated request should return errors"
    );
    let codes: Vec<&str> = errors
        .iter()
        .filter_map(|e| e["extensions"]["code"].as_str())
        .collect();
    assert!(
        codes.contains(&"AUTHENTICATION_REQUIRED"),
        "error code should require authentication: {codes:?}"
    );
}

/// After obtaining a JWT via the login mutation, the caller can authenticate
/// that token to retrieve the User and use it on a protected query.
#[tokio::test]
async fn authenticated_request_with_valid_token_succeeds() {
    let ctx = TestContext::new().await;

    // Create a user with an explicit password and ViewCatalog so the
    // protected `titles` query can succeed.
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let view_grant = scryer_domain::LibraryGrant {
        user_id: String::new(),
        library_id: scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie),
        permissions: scryer_domain::LibraryPermissionMask::from_permission(
            scryer_domain::LibraryPermission::View,
        ),
    };
    ctx.app
        .create_user(
            &admin,
            "authtest".to_string(),
            "s3cr3t!!".to_string(),
            scryer_domain::AppPermissionMask::NONE,
            vec![view_grant],
        )
        .await
        .unwrap();

    // Step 1: log in and capture the token.
    let login_body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "authtest", password: "s3cr3t!!" }) { token } }"#,
        None,
    )
    .await;
    assert!(
        login_body["errors"].is_null(),
        "login should succeed: {login_body}"
    );
    let token = login_body["data"]["login"]["token"]
        .as_str()
        .expect("token should be a string")
        .to_string();

    // Step 2: validate the token to recover the User.
    let user = ctx
        .app
        .authenticate_token(&token)
        .await
        .expect("token should be valid");

    // Step 3: execute a protected query with the authenticated user attached.
    let body = schema_exec(&ctx, "{ titles { items { id } } }", Some(user)).await;
    assert!(
        body["errors"].is_null(),
        "authenticated query should not error: {body}"
    );
    assert!(body["data"]["titles"]["items"].is_array());
}

#[tokio::test]
async fn a_permission_change_applies_to_the_existing_session() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);

    let create_body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{
            createUser(input: {{
                username: "entrevoketest",
                password: "s3cr3t!!",
                appPermissions: [],
                libraryPermissions: [{{ libraryId: "{library_id}", permissions: [VIEW] }}]
            }}) {{
                id
                username
            }}
        }}"#
        ),
        Some(admin.clone()),
    )
    .await;
    assert!(
        create_body["errors"].is_null(),
        "createUser should succeed: {create_body}"
    );
    let user_id = create_body["data"]["createUser"]["id"]
        .as_str()
        .expect("created user id")
        .to_string();

    let login_before = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "entrevoketest", password: "s3cr3t!!" }) { token } }"#,
        None,
    )
    .await;
    assert!(
        login_before["errors"].is_null(),
        "initial login should succeed: {login_before}"
    );
    let old_token = login_before["data"]["login"]["token"]
        .as_str()
        .expect("token should be a string")
        .to_string();

    let update_body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{
                setUserLibraryPermissions(input: {{
                    userId: "{user_id}",
                    grants: [{{ libraryId: "{library_id}", permissions: [VIEW, REQUEST, AUTO_APPROVE_REQUESTS, MANAGE_TITLES] }}]
                }}) {{
                    id
                    libraryPermissions {{ libraryId permissions }}
                }}
            }}"#
        ),
        Some(admin),
    )
    .await;
    assert!(
        update_body["errors"].is_null(),
        "setUserLibraryPermissions should succeed: {update_body}"
    );
    let permissions =
        update_body["data"]["setUserLibraryPermissions"]["libraryPermissions"][0]["permissions"]
            .as_array()
            .expect("permissions should be an array")
            .iter()
            .map(|value| value.as_str().expect("permission string"))
            .collect::<Vec<_>>();
    assert!(permissions.contains(&"VIEW"));
    assert!(permissions.contains(&"MANAGE_TITLES"));
    assert!(permissions.contains(&"REQUEST"));
    assert!(permissions.contains(&"AUTO_APPROVE_REQUESTS"));
    // Manage Titles shadows Manage Subtitles: storage strips the bit, and the
    // identity mapper expands it again on read, so the grant a title manager
    // gets back names every permission the server will honour for them.
    assert!(permissions.contains(&"MANAGE_SUBTITLES"));

    // A permission change keeps the session: the token carries no
    // permissions, so the next request sees the new ones.
    let decoded = ctx
        .app
        .authenticate_token(&old_token)
        .await
        .expect("a token issued before a permission change still authenticates");
    let authorization = ctx
        .app
        .load_user_authorization(&decoded)
        .await
        .expect("load authorization");
    assert!(
        authorization
            .has_library_permission(&library_id, scryer_domain::LibraryPermission::ManageTitles,)
    );
    assert!(
        !authorization
            .has_library_permission(&library_id, scryer_domain::LibraryPermission::Request)
    );
}

/// A token issued for a different issuer (or an arbitrary tampered token)
/// must be rejected by `authenticate_token` — not by a GraphQL error but as
/// a hard application-level failure.
#[tokio::test]
async fn tampered_token_is_rejected_by_authenticate_token() {
    let ctx = TestContext::new().await;

    // Craft a syntactically valid-looking but unsigned JWT (three base64 parts).
    let fake_token = "eyJhbGciOiJFUzI1NiJ9.eyJzdWIiOiJoYWNrZXIifQ.invalidsig";

    let result = ctx.app.authenticate_token(fake_token).await;
    assert!(
        result.is_err(),
        "tampered/unsigned token must not be accepted"
    );
}

#[tokio::test]
async fn bootstrap_admin_noop_preserves_saved_sign_in_settings() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    for (key, value) in [
        ("auth.form_login_enabled", "false"),
        ("auth.skip_login_for_local_ips", "true"),
    ] {
        ctx.settings_store
            .upsert_setting_value("system", key, None, value, "test", None)
            .await
            .unwrap();
    }
    let before = ctx.app.security_settings().await.unwrap();
    assert!(!before.form_login_enabled);
    assert!(before.skip_login_for_local_ips);
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    assert_eq!(ctx.app.security_settings().await.unwrap(), before);
}

#[tokio::test]
async fn bootstrap_admin_custom_account_disables_default_and_blocks_reenable() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app
        .configure_bootstrap_admin(
            Some("box-owner"),
            Some("temporary-owner-secret"),
            false,
            true,
        )
        .await
        .unwrap();
    let owner = ctx
        .users
        .get_by_username("box-owner")
        .await
        .unwrap()
        .unwrap();
    let admin = ctx.app.find_default_user().await.unwrap().unwrap();
    assert!(!admin.login_status().is_enabled());
    assert!(owner.password_change_required);
    assert!(ctx.app.usable_admin_login_exists().await.unwrap());
    assert!(
        ctx.app
            .set_user_login_enabled(&owner, &admin.id, true, true)
            .await
            .is_err()
    );
    ctx.app
        .configure_bootstrap_admin(Some("box-owner"), Some("ignored"), false, true)
        .await
        .unwrap();
    assert_eq!(
        ctx.users
            .get_by_id(&owner.id)
            .await
            .unwrap()
            .unwrap()
            .password_hash,
        owner.password_hash
    );
    ctx.app
        .configure_bootstrap_admin(None, None, false, true)
        .await
        .unwrap();
    assert!(
        ctx.app
            .authenticate_credentials("admin", "temporary-owner-secret")
            .await
            .is_err()
    );
    assert!(
        ctx.app
            .authenticate_credentials("box-owner", "temporary-owner-secret")
            .await
            .is_ok()
    );
    assert!(ctx.app.find_or_create_default_user().await.is_err());
    // Simulate a database where the default account is absent; startup policy still forbids recreation.
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(&admin.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    assert!(ctx.app.find_or_create_default_user().await.is_err());
    assert!(ctx.app.find_default_user().await.unwrap().is_none());
}

#[tokio::test]
async fn bootstrap_admin_disable_requires_usable_alternate_even_when_default_disabled() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app
        .bootstrap_admin_password("fixture-password")
        .await
        .unwrap();
    assert!(
        ctx.app
            .configure_bootstrap_admin(None, None, false, true)
            .await
            .is_err()
    );
    let admin = ctx.app.find_default_user().await.unwrap().unwrap();
    ctx.users
        .update_login_status_and_rotate_session(
            &admin.id,
            scryer_domain::UserLoginStatus::Disabled,
            "disabled",
        )
        .await
        .unwrap();
    assert!(
        ctx.app
            .configure_bootstrap_admin(None, None, false, true)
            .await
            .is_err()
    );
    for (name, kind, disabled, password, full) in [
        (
            "restricted",
            scryer_domain::UserAccountKind::Local,
            false,
            true,
            false,
        ),
        (
            "passwordless",
            scryer_domain::UserAccountKind::Local,
            false,
            false,
            true,
        ),
        (
            "external",
            scryer_domain::UserAccountKind::ExternalAutoProvisioned,
            false,
            true,
            true,
        ),
        (
            "disabled",
            scryer_domain::UserAccountKind::Local,
            true,
            true,
            true,
        ),
        (
            "recovery-admin",
            scryer_domain::UserAccountKind::Local,
            false,
            true,
            true,
        ),
    ] {
        let mut user = User::new_admin(name);
        user.account_kind = kind;
        user.password_hash = if password {
            admin.password_hash.clone()
        } else {
            None
        };
        let permissions = scryer_domain::PermissionSet {
            app: if full {
                scryer_domain::UserAuthorization::full_admin().app
            } else {
                Default::default()
            },
            ..Default::default()
        };
        let user = ctx.users.create(user, permissions).await.unwrap();
        if disabled {
            ctx.users
                .update_login_status_and_rotate_session(
                    &user.id,
                    scryer_domain::UserLoginStatus::Disabled,
                    "disabled",
                )
                .await
                .unwrap();
        }
        assert!(
            ctx.app
                .configure_bootstrap_admin(None, None, false, true)
                .await
                .is_err(),
            "{name} must not satisfy alternate admin requirement"
        );
        if name != "passwordless" {
            assert!(
                ctx.app
                    .configure_bootstrap_admin(Some(name), Some("reset-secret"), true, false)
                    .await
                    .is_err()
            );
        }
    }
}

#[tokio::test]
async fn bootstrap_admin_invalid_requests_do_not_change_credentials() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    for name in ["", "  ", "anonymous", "recovery-admin", "ADMIN"] {
        assert!(
            ctx.app
                .configure_bootstrap_admin(Some(name), Some("temporary-secret"), false, false)
                .await
                .is_err()
        );
    }
    assert!(
        ctx.app
            .configure_bootstrap_admin(None, Some("temporary-secret"), false, true)
            .await
            .is_err()
    );
    assert!(
        ctx.app
            .configure_bootstrap_admin(Some("missing"), None, false, false)
            .await
            .is_err()
    );
    assert!(
        ctx.app
            .configure_bootstrap_admin(None, None, true, false)
            .await
            .is_err()
    );
    assert!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_hash
            .is_none()
    );
}

#[tokio::test]
async fn bootstrap_admin_reset_preserves_mfa_and_invalidates_sessions() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    ctx.app
        .configure_bootstrap_admin(
            Some("box-owner"),
            Some("initial-owner-password"),
            false,
            false,
        )
        .await
        .unwrap();
    let owner = ctx
        .users
        .get_by_username("box-owner")
        .await
        .unwrap()
        .unwrap();
    let epoch = ctx.users.auth_session_version(&owner.id).await.unwrap();
    ctx.app
        .complete_required_password_change(&owner, "permanent-owner-password".into(), &epoch)
        .await
        .unwrap();
    enroll_totp_for_test(&ctx, &owner).await;
    seed_test_passkey(&ctx, &owner.id, "bootstrap-test-passkey").await;
    ctx.settings_store
        .upsert_setting_value(
            "system",
            "auth.mfa.require_password_login",
            None,
            "true",
            "test",
            None,
        )
        .await
        .unwrap();
    let totp = TotpStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    let before_totp = totp.get_credential_for_user(&owner.id).await.unwrap();
    let before_codes = totp.list_recovery_codes_for_user(&owner.id).await.unwrap();
    let webauthn = WebauthnStore::new(ctx.db.datastore());
    let before_passkeys = webauthn.list_credentials_for_user(&owner.id).await.unwrap();
    let policy = ctx.app.security_settings().await.unwrap();
    for _ in 0..2 {
        let previous = ctx.users.auth_session_version(&owner.id).await.unwrap();
        ctx.app
            .configure_bootstrap_admin(Some("box-owner"), Some("reset-owner-password"), true, false)
            .await
            .unwrap();
        assert_ne!(
            ctx.users.auth_session_version(&owner.id).await.unwrap(),
            previous
        );
        assert!(
            ctx.users
                .get_by_id(&owner.id)
                .await
                .unwrap()
                .unwrap()
                .password_change_required
        );
        assert_eq!(
            totp.get_credential_for_user(&owner.id).await.unwrap(),
            before_totp
        );
        assert_eq!(
            totp.list_recovery_codes_for_user(&owner.id).await.unwrap(),
            before_codes
        );
        assert_eq!(
            webauthn.list_credentials_for_user(&owner.id).await.unwrap(),
            before_passkeys
        );
        assert_eq!(ctx.app.security_settings().await.unwrap(), policy);
    }
    let login = schema_exec(&ctx, r#"mutation { login(input: { username: "box-owner", password: "reset-owner-password" }) { token } }"#, None).await;
    assert!(
        login["errors"].is_array(),
        "MFA must not be bypassed: {login}"
    );
}

#[tokio::test]
async fn bootstrap_admin_creation_is_atomic_and_disable_failure_can_resume() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    sqlx::query("CREATE TRIGGER reject_admin_grant BEFORE INSERT ON permission_sets BEGIN SELECT RAISE(ABORT, 'fixture grant failure'); END").execute(ctx.db.pool()).await.unwrap();
    assert!(
        ctx.app
            .configure_bootstrap_admin(
                Some("box-owner"),
                Some("temporary-owner-password"),
                false,
                true
            )
            .await
            .is_err()
    );
    assert!(
        ctx.users
            .get_by_username("box-owner")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        ctx.app
            .security_settings()
            .await
            .unwrap()
            .form_login_enabled
    );
    sqlx::query("DROP TRIGGER reject_admin_grant")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    sqlx::query("CREATE TRIGGER reject_admin_disable BEFORE UPDATE OF status ON users WHEN OLD.username = 'admin' BEGIN SELECT RAISE(ABORT, 'fixture disable failure'); END").execute(ctx.db.pool()).await.unwrap();
    assert!(
        ctx.app
            .configure_bootstrap_admin(
                Some("box-owner"),
                Some("temporary-owner-password"),
                false,
                true
            )
            .await
            .is_err()
    );
    let before = ctx
        .users
        .get_by_username("box-owner")
        .await
        .unwrap()
        .unwrap();
    sqlx::query("DROP TRIGGER reject_admin_disable")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    ctx.app
        .configure_bootstrap_admin(
            Some("box-owner"),
            Some("temporary-owner-password"),
            false,
            true,
        )
        .await
        .unwrap();
    assert_eq!(
        ctx.users
            .get_by_id(&before.id)
            .await
            .unwrap()
            .unwrap()
            .password_hash,
        before.password_hash
    );
    assert!(
        !ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .login_status()
            .is_enabled()
    );
}

#[tokio::test]
async fn bootstrap_admin_password_preserves_disabled_and_external_accounts() {
    for external in [false, true] {
        let ctx = TestContext::new().await;
        seed_typed_settings_definitions(&ctx).await;
        sqlx::query("UPDATE users SET username = 'fixture-owner' WHERE username = 'admin'")
            .execute(ctx.db.pool())
            .await
            .unwrap();
        let mut admin = User::new_admin("admin");
        if external {
            admin.account_kind = scryer_domain::UserAccountKind::ExternalAutoProvisioned;
        }
        let admin = ctx.users.create(admin, Default::default()).await.unwrap();
        if !external {
            ctx.users
                .update_login_status_and_rotate_session(
                    &admin.id,
                    scryer_domain::UserLoginStatus::Disabled,
                    "disabled-session",
                )
                .await
                .unwrap();
        }
        assert!(
            ctx.app
                .bootstrap_admin_password("temporary-admin-secret")
                .await
                .is_err()
        );
        let unchanged = ctx.app.find_default_user().await.unwrap().unwrap();
        assert!(unchanged.password_hash.is_none());
        assert_eq!(unchanged.account_kind, admin.account_kind);
        assert_eq!(unchanged.login_status().is_enabled(), external);
    }
}

#[tokio::test]
async fn bootstrap_admin_password_failure_remains_closed_and_can_resume() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    sqlx::query("CREATE TRIGGER reject_bootstrap_password BEFORE UPDATE OF password_hash ON users BEGIN SELECT RAISE(ABORT, 'fixture credential failure'); END")
        .execute(ctx.db.pool()).await.unwrap();
    assert!(
        ctx.app
            .bootstrap_admin_password("temporary-admin-secret")
            .await
            .is_err()
    );
    assert!(
        ctx.app
            .security_settings()
            .await
            .unwrap()
            .form_login_enabled
    );
    assert!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_hash
            .is_none()
    );
    assert!(!ctx.app.usable_admin_login_exists().await.unwrap());
    sqlx::query("DROP TRIGGER reject_bootstrap_password")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    assert!(ctx.app.usable_admin_login_exists().await.unwrap());
    assert!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_change_required
    );
}

#[tokio::test]
async fn bootstrap_admin_password_initializes_passwordless_but_rejects_invalid_secret() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    assert!(ctx.app.bootstrap_admin_password("").await.is_err());
    assert!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_hash
            .is_none()
    );
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    let initialized = ctx.app.find_default_user().await.unwrap().unwrap();
    assert_eq!(initialized.id, admin.id);
    assert!(initialized.password_change_required);
    assert!(ctx.app.usable_admin_login_exists().await.unwrap());
}

#[tokio::test]
async fn bootstrap_admin_password_requires_replacement_and_never_reapplies() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    sqlx::query("UPDATE users SET username = 'fixture-owner' WHERE username = 'admin'")
        .execute(ctx.db.pool())
        .await
        .unwrap();
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    ctx.auth_runtime.apply_saved_security_settings(true, false);
    let anonymous = schema_exec(&ctx, "{ users { id } }", None).await;
    assert!(anonymous["errors"].is_array());
    let original = ctx.app.find_default_user().await.unwrap().unwrap();
    assert!(original.password_change_required);
    assert!(
        ctx.app
            .security_settings()
            .await
            .unwrap()
            .form_login_enabled
    );
    assert!(
        !ctx.app
            .security_settings()
            .await
            .unwrap()
            .skip_login_for_local_ips
    );
    ctx.app.bootstrap_admin_password("old").await.unwrap();
    assert_eq!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_hash,
        original.password_hash
    );

    let login = schema_exec(&ctx,
        r#"mutation { login(input: { username: "admin", password: "temporary-admin-secret" }) { token passwordChangeRequired } }"#, None).await;
    assert_no_errors(&login);
    assert_eq!(login["data"]["login"]["passwordChangeRequired"], true);
    let token = login["data"]["login"]["token"].as_str().unwrap();
    let blocked = gql_with_token(&ctx, "{ me { id } }", json!({}), token).await;
    assert_eq!(
        blocked["errors"][0]["extensions"]["code"],
        "PASSWORD_CHANGE_REQUIRED"
    );
    let reused = gql_with_token(&ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "temporary-admin-secret" }) { token } }"#, json!({}), token).await;
    assert!(reused["errors"].is_array());
    assert!(
        ctx.app
            .find_default_user()
            .await
            .unwrap()
            .unwrap()
            .password_change_required
    );
    let replacement = gql_with_token(&ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "permanent-admin-secret" }) { token passwordChangeRequired } }"#, json!({}), token).await;
    assert_no_errors(&replacement);
    assert_eq!(
        replacement["data"]["completeRequiredPasswordChange"]["passwordChangeRequired"],
        false
    );
    assert!(ctx.app.authenticate_token(token).await.is_err());
    let changed = ctx.app.find_default_user().await.unwrap().unwrap();
    ctx.app
        .bootstrap_admin_password("temporary-admin-secret")
        .await
        .unwrap();
    let restarted = ctx.app.find_default_user().await.unwrap().unwrap();
    assert_eq!(changed.password_hash, restarted.password_hash);
    assert!(!restarted.password_change_required);
    let login = schema_exec(&ctx,
        r#"mutation { login(input: { username: "admin", password: "permanent-admin-secret" }) { passwordChangeRequired } }"#, None).await;
    assert_no_errors(&login);
    assert_eq!(login["data"]["login"]["passwordChangeRequired"], false);
}

/// An administrator-created password is valid only for the short-lived
/// replacement flow, which must issue the full session after completion.
#[tokio::test]
async fn newly_created_user_can_login() {
    let ctx = TestContext::new().await;

    // The admin user must exist before we can create another user
    // (createUser requires user and permission management access).
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    // Create a new user as admin.
    let create_body = schema_exec(
        &ctx,
        r#"mutation { createUser(input: { username: "newuser", password: "s3cr3t!!", appPermissions: [], libraryPermissions: [] }) { id username } }"#,
        Some(admin),
    )
    .await;
    assert!(
        create_body["errors"].is_null(),
        "createUser should succeed: {create_body}"
    );
    assert_eq!(create_body["data"]["createUser"]["username"], "newuser");

    // Log in as the newly created user.
    let login_body = schema_exec(
        &ctx,
        r#"mutation { login(input: { username: "newuser", password: "s3cr3t!!" }) { token passwordChangeRequired user { username } } }"#,
        None,
    )
    .await;
    assert!(
        login_body["errors"].is_null(),
        "new user login should succeed: {login_body}"
    );
    let token = login_body["data"]["login"]["token"].as_str().unwrap();
    assert!(!token.is_empty());
    assert_eq!(login_body["data"]["login"]["user"]["username"], "newuser");
    assert_eq!(login_body["data"]["login"]["passwordChangeRequired"], true);
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("temporary-password token should authenticate");
    assert_eq!(
        claims.session_scope,
        JwtSessionScope::PasswordChangeRequired
    );

    let blocked = gql_with_token(&ctx, "{ me { id } }", json!({}), token).await;
    assert_eq!(
        blocked["errors"][0]["extensions"]["code"],
        "PASSWORD_CHANGE_REQUIRED"
    );

    let reused_temporary_password = gql_with_token(
        &ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "s3cr3t!!" }) { token } }"#,
        json!({}),
        token,
    )
    .await;
    assert_eq!(
        reused_temporary_password["errors"][0]["message"],
        "validation: new password must differ from the temporary password"
    );

    let previous_epoch = ctx.auth_runtime.snapshot().epoch;
    let replacement = gql_with_token(
        &ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "user-owned-password1" }) { token passwordChangeRequired } }"#,
        json!({}),
        token,
    )
    .await;
    assert_no_errors(&replacement);
    assert_eq!(
        replacement["data"]["completeRequiredPasswordChange"]["passwordChangeRequired"],
        false
    );
    assert_eq!(ctx.auth_runtime.snapshot().epoch, previous_epoch + 1);
    let full_token = replacement["data"]["completeRequiredPasswordChange"]["token"]
        .as_str()
        .expect("full token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(full_token)
        .await
        .expect("replacement should issue a full token");
    assert_eq!(claims.session_scope, JwtSessionScope::Full);
}

#[tokio::test]
async fn graphql_local_password_login_masks_account_disclosure() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    let create_body = schema_exec(
        &ctx,
        r#"mutation { createUser(input: { username: "maskedlocal", password: "s3cr3t!!", appPermissions: [], libraryPermissions: [] }) { id username } }"#,
        Some(admin),
    )
    .await;
    assert_no_errors(&create_body);

    ctx.users
        .create(
            User {
                id: "masked-no-password-user".to_string(),
                username: "maskednopass".to_string(),
                password_hash: None,
                password_change_required: false,
                account_kind: Default::default(),
                authorization: Default::default(),
            },
            Default::default(),
        )
        .await
        .expect("create passwordless user");

    async fn failed_login_shape(
        ctx: &TestContext,
        username: &str,
        password: &str,
    ) -> (String, String) {
        let body = schema_exec(
            ctx,
            &format!(
                r#"
                mutation {{
                  login(input: {{ username: "{username}", password: "{password}" }}) {{
                    token
                  }}
                }}
                "#
            ),
            None,
        )
        .await;
        let serialized = body.to_string().to_lowercase();
        for leaked in [
            "not invited",
            "not found",
            "disabled",
            "credentials unavailable",
        ] {
            assert!(
                !serialized.contains(leaked),
                "login response leaked {leaked}: {body}"
            );
        }
        first_graphql_error_message_and_code(&body)
    }

    let unknown = failed_login_shape(&ctx, "maskedmissing", "s3cr3t!!").await;
    let wrong_password = failed_login_shape(&ctx, "maskedlocal", "wrongpass").await;
    let no_password = failed_login_shape(&ctx, "maskednopass", "s3cr3t!!").await;
    let empty_username = failed_login_shape(&ctx, "", "s3cr3t!!").await;
    let empty_password = failed_login_shape(&ctx, "maskedlocal", "").await;

    assert_eq!(
        unknown.0,
        "Sign-in failed. Check your sign-in details and try again."
    );
    assert_eq!(unknown.1, "LOGIN_FAILED");
    assert_eq!(wrong_password, unknown);
    assert_eq!(no_password, unknown);
    assert_eq!(empty_username, unknown);
    assert_eq!(empty_password, unknown);
}

#[tokio::test]
async fn graphql_local_password_login_requires_mfa_enrollment_when_enabled() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");

    let create_body = schema_exec(
        &ctx,
        r#"mutation { createUser(input: { username: "localmfa", password: "s3cr3t!!", appPermissions: [], libraryPermissions: [] }) { id username } }"#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&create_body);

    let update = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: true
            totpRequireJellyfinLogin: false
            totpRequireEmbyLogin: false
          }) {
            effectiveFormLoginEnabled
            mfaRequirePasswordLogin
          }
        }
        "#,
        Some(admin),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateSecuritySettings"]["effectiveFormLoginEnabled"],
        true
    );
    assert_eq!(
        update["data"]["updateSecuritySettings"]["mfaRequirePasswordLogin"],
        true
    );

    let login_body = schema_exec(
        &ctx,
        r#"
        mutation {
          login(input: { username: "localmfa", password: "s3cr3t!!", persistSession: true }) {
            token
            mfaEnrollmentRequired
            mfaVerifiedUntil
            persistSession
            user { username }
          }
        }
        "#,
        None,
    )
    .await;
    assert_no_errors(&login_body);
    let payload = &login_body["data"]["login"];
    assert_eq!(payload["mfaEnrollmentRequired"], true);
    assert_eq!(payload["persistSession"], true);
    assert!(payload["mfaVerifiedUntil"].is_null());
    assert_eq!(payload["user"]["username"], "localmfa");

    let token = payload["token"].as_str().expect("enrollment token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("authenticate enrollment token");
    assert_eq!(claims.session_scope, JwtSessionScope::MfaEnrollment);
    assert!(claims.persist_session);

    let enrollment_start = gql_with_token(
        &ctx,
        r#"mutation { totpEnrollmentStart { challengeId secretBase32 } }"#,
        json!({}),
        token,
    )
    .await;
    assert_no_errors(&enrollment_start);
    let challenge_id = enrollment_start["data"]["totpEnrollmentStart"]["challengeId"]
        .as_str()
        .expect("challenge id");
    let secret_base32 = enrollment_start["data"]["totpEnrollmentStart"]["secretBase32"]
        .as_str()
        .expect("secret");
    let code = test_totp_code(secret_base32);

    let complete = gql_with_token(
        &ctx,
        r#"
        mutation CompleteLoginMfaEnrollment($input: TotpEnrollmentCompleteInput!) {
          completeLoginMfaEnrollment(input: $input) {
            recoveryCodes
            login {
              token
              mfaEnrollmentRequired
              passwordChangeRequired
              mfaVerifiedUntil
              persistSession
              user { username }
            }
          }
        }
        "#,
        json!({
            "input": {
                "challengeId": challenge_id,
                "code": code
            }
        }),
        token,
    )
    .await;
    assert_no_errors(&complete);
    let complete_payload = &complete["data"]["completeLoginMfaEnrollment"];
    assert!(
        complete_payload["recoveryCodes"]
            .as_array()
            .is_some_and(|codes| !codes.is_empty()),
        "login MFA enrollment should return recovery codes: {complete}"
    );
    let login_payload = &complete_payload["login"];
    assert_eq!(login_payload["mfaEnrollmentRequired"], false);
    assert_eq!(login_payload["passwordChangeRequired"], true);
    assert_eq!(login_payload["persistSession"], true);
    assert!(login_payload["mfaVerifiedUntil"].as_str().is_some());
    assert_eq!(login_payload["user"]["username"], "localmfa");
    let password_change_token = login_payload["token"]
        .as_str()
        .expect("password-replacement token");
    let (_user, password_change_claims) = ctx
        .app
        .authenticate_token_with_claims(password_change_token)
        .await
        .expect("authenticate password-replacement token");
    assert_eq!(
        password_change_claims.session_scope,
        JwtSessionScope::PasswordChangeRequired
    );
    assert!(password_change_claims.persist_session);
    assert!(password_change_claims.mfa_verified_until.is_some());

    let replacement = gql_with_token(
        &ctx,
        r#"mutation { completeRequiredPasswordChange(input: { password: "required-enrollment-password1" }) { token passwordChangeRequired } }"#,
        json!({}),
        password_change_token,
    )
    .await;
    assert_no_errors(&replacement);
    let full_token = replacement["data"]["completeRequiredPasswordChange"]["token"]
        .as_str()
        .expect("full token");
    let (_user, full_claims) = ctx
        .app
        .authenticate_token_with_claims(full_token)
        .await
        .expect("authenticate full token");
    assert_eq!(full_claims.session_scope, JwtSessionScope::Full);
    assert!(full_claims.persist_session);
    assert!(full_claims.mfa_verified_until.is_some());
}

#[tokio::test]
async fn graphql_jellyfin_login_requires_mfa_enrollment_when_enabled() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");

    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: "jellyfin-main".to_string(),
            provider: MediaServerProvider::Jellyfin,
            display_name: "Main Jellyfin".to_string(),
            base_url: ctx.smg_server.uri(),
            external_url: None,
            enabled: true,
            login_enabled: true,
            linking_enabled: false,
            auto_add_enabled: true,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("jellyfin-api-key".to_string()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Jellyfin media server connection");

    Mock::given(method("POST"))
        .and(path("/Users/AuthenticateByName"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "User": {
                "Id": "jellyfin-mfa-user-id",
                "Name": "jellyfin-mfa"
            }
        })))
        .mount(&ctx.smg_server)
        .await;

    let update = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            totpRequireJellyfinLogin: true
            totpRequireEmbyLogin: false
          }) {
            effectiveFormLoginEnabled
            totpRequireJellyfinLogin
          }
        }
        "#,
        Some(admin),
    )
    .await;
    assert_no_errors(&update);
    assert_eq!(
        update["data"]["updateSecuritySettings"]["effectiveFormLoginEnabled"],
        true
    );
    assert_eq!(
        update["data"]["updateSecuritySettings"]["totpRequireJellyfinLogin"],
        true
    );

    let login_body = gql(
        &ctx,
        r#"
        mutation LoginWithJellyfin($connectionId: ID!, $username: String!, $password: String!) {
          omitted: loginWithJellyfin(input: {
            connectionId: $connectionId
            username: $username
            password: $password
          }) {
            token mfaEnrollmentRequired mfaVerifiedUntil persistSession user { username }
          }
          explicitPersistent: loginWithJellyfin(input: {
            connectionId: $connectionId
            username: $username
            password: $password
            persistSession: true
          }) {
            token mfaEnrollmentRequired persistSession
          }
          explicitTab: loginWithJellyfin(input: {
            connectionId: $connectionId
            username: $username
            password: $password
            persistSession: false
          }) {
            token
            mfaEnrollmentRequired
            mfaVerifiedUntil
            persistSession
            user { username }
          }
        }
        "#,
        json!({
            "connectionId": "jellyfin-main",
            "username": "jellyfin-mfa",
            "password": "jellyfin-pass1",
        }),
    )
    .await;
    assert_no_errors(&login_body);
    let payload = &login_body["data"]["explicitTab"];
    assert_eq!(login_body["data"]["omitted"]["persistSession"], false);
    assert_eq!(
        login_body["data"]["explicitPersistent"]["persistSession"],
        true
    );
    assert_eq!(payload["persistSession"], false);
    assert_eq!(payload["mfaEnrollmentRequired"], true);
    assert!(payload["mfaVerifiedUntil"].is_null());
    assert_eq!(payload["user"]["username"], "jellyfin-mfa");

    let token = payload["token"].as_str().expect("enrollment token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("authenticate enrollment token");
    assert_eq!(claims.session_scope, JwtSessionScope::MfaEnrollment);
    assert!(!claims.persist_session);
    let persistent_token = login_body["data"]["explicitPersistent"]["token"]
        .as_str()
        .expect("persistent enrollment token");
    let (_user, persistent_claims) = ctx
        .app
        .authenticate_token_with_claims(persistent_token)
        .await
        .expect("authenticate persistent enrollment token");
    assert!(persistent_claims.persist_session);

    let enrollment_start = gql_with_token(
        &ctx,
        r#"mutation { totpEnrollmentStart { challengeId secretBase32 } }"#,
        json!({}),
        token,
    )
    .await;
    assert_no_errors(&enrollment_start);
    let challenge_id = enrollment_start["data"]["totpEnrollmentStart"]["challengeId"]
        .as_str()
        .expect("challenge id");
    let secret_base32 = enrollment_start["data"]["totpEnrollmentStart"]["secretBase32"]
        .as_str()
        .expect("secret");
    let code = test_totp_code(secret_base32);

    let complete = gql_with_token(
        &ctx,
        r#"
        mutation CompleteLoginMfaEnrollment($input: TotpEnrollmentCompleteInput!) {
          completeLoginMfaEnrollment(input: $input) {
            recoveryCodes
            login {
              token
              mfaEnrollmentRequired
              mfaVerifiedUntil
              persistSession
              user { username }
            }
          }
        }
        "#,
        json!({
            "input": {
                "challengeId": challenge_id,
                "code": code
            }
        }),
        token,
    )
    .await;
    assert_no_errors(&complete);
    let complete_payload = &complete["data"]["completeLoginMfaEnrollment"];
    assert!(
        complete_payload["recoveryCodes"]
            .as_array()
            .is_some_and(|codes| !codes.is_empty()),
        "Jellyfin login MFA enrollment should return recovery codes: {complete}"
    );
    let login_payload = &complete_payload["login"];
    assert_eq!(login_payload["mfaEnrollmentRequired"], false);
    assert_eq!(login_payload["persistSession"], false);
    assert!(login_payload["mfaVerifiedUntil"].as_str().is_some());
    assert_eq!(login_payload["user"]["username"], "jellyfin-mfa");
    let full_token = login_payload["token"].as_str().expect("full token");
    let (_user, full_claims) = ctx
        .app
        .authenticate_token_with_claims(full_token)
        .await
        .expect("authenticate full token");
    assert_eq!(full_claims.session_scope, JwtSessionScope::Full);
    assert!(full_claims.mfa_verified_until.is_some());
}

/// The connection `PlexPersistenceVerifier` answers for.
async fn seed_plex_persistence_connection(ctx: &TestContext) {
    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: "plex-persistence".to_string(),
            provider: MediaServerProvider::Plex,
            display_name: "Plex persistence".to_string(),
            base_url: "https://plex.invalid".to_string(),
            external_url: None,
            enabled: true,
            login_enabled: true,
            linking_enabled: false,
            auto_add_enabled: true,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: Some("plex-machine-id".to_string()),
            api_key: None,
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Plex media server connection");
}

#[tokio::test]
async fn graphql_plex_login_omitted_and_explicit_session_persistence() {
    let ctx =
        TestContext::new_with_external_identity_verifier(Arc::new(PlexPersistenceVerifier)).await;
    seed_plex_persistence_connection(&ctx).await;

    let body = gql(
        &ctx,
        r#"
        mutation {
          omitted: loginWithPlex(input: {
            connectionId: "plex-persistence" plexAuthToken: "plex-token"
          }) { token persistSession }
          explicitPersistent: loginWithPlex(input: {
            connectionId: "plex-persistence" plexAuthToken: "plex-token" persistSession: true
          }) { token persistSession }
          explicitTab: loginWithPlex(input: {
            connectionId: "plex-persistence" plexAuthToken: "plex-token" persistSession: false
          }) { token persistSession }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    for (field, expected) in [
        ("omitted", false),
        ("explicitPersistent", true),
        ("explicitTab", false),
    ] {
        assert_eq!(body["data"][field]["persistSession"], expected);
        let token = body["data"][field]["token"].as_str().expect("login token");
        let (_user, claims) = ctx
            .app
            .authenticate_token_with_claims(token)
            .await
            .expect("authenticate login token");
        assert_eq!(claims.persist_session, expected, "{field} token claim");
    }
}

/// Enrolls TOTP as a signed-in user and leaves the next code usable.
async fn enroll_test_totp(ctx: &TestContext, user: &User) -> String {
    let enrollment = ctx
        .app
        .totp_enrollment_start(user)
        .await
        .expect("start TOTP enrollment");
    ctx.app
        .totp_enrollment_complete(
            user,
            &enrollment.challenge_id,
            &test_totp_code(&enrollment.secret_base32),
        )
        .await
        .expect("complete TOTP enrollment");
    let totp_store = TotpStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    let mut credential = totp_store
        .get_credential_for_user(&user.id)
        .await
        .expect("load TOTP credential")
        .expect("TOTP credential");
    credential.last_accepted_step = None;
    totp_store
        .upsert_credential(credential)
        .await
        .expect("reset accepted TOTP step");
    enrollment.secret_base32
}

#[tokio::test]
async fn graphql_plex_login_asks_an_enrolled_account_for_its_second_factor() {
    const PLEX_LOGIN: &str = r#"mutation {
      loginWithPlex(input: {
        connectionId: "plex-persistence" plexAuthToken: "plex-token" persistSession: true
      }) { token mfaEnrollmentRequired mfaVerifiedUntil }
    }"#;
    const VERIFY: &str = r#"mutation Verify($input: LoginVerificationTotpCompleteInput!) {
      loginVerificationTotpComplete(input: $input) {
        token mfaEnrollmentRequired mfaVerifiedUntil persistSession user { username }
      }
    }"#;
    let ctx =
        TestContext::new_with_external_identity_verifier(Arc::new(PlexPersistenceVerifier)).await;
    seed_plex_persistence_connection(&ctx).await;

    // Without a factor the sign-in finishes at once.
    let direct = gql(&ctx, PLEX_LOGIN, json!({})).await;
    assert_no_errors(&direct);
    assert_eq!(
        direct["data"]["loginWithPlex"]["mfaEnrollmentRequired"],
        false
    );
    let token = direct["data"]["loginWithPlex"]["token"]
        .as_str()
        .expect("login token");
    let (user, _claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("authenticate login token");

    // With a passkey it is asked for.
    seed_test_passkey(&ctx, &user.id, "plex-user-passkey").await;
    let challenged = gql(&ctx, PLEX_LOGIN, json!({})).await;
    let extensions = &challenged["errors"][0]["extensions"];
    assert_eq!(extensions["code"], "MFA_STEP_UP_REQUIRED", "{challenged}");
    assert_eq!(extensions["hasPasskey"], true);
    assert_eq!(extensions["hasTotp"], false);

    // With an authenticator app its code finishes the sign-in, no other does.
    let secret = enroll_test_totp(&ctx, &user).await;
    let challenged = gql(&ctx, PLEX_LOGIN, json!({})).await;
    let extensions = &challenged["errors"][0]["extensions"];
    assert_eq!(extensions["code"], "MFA_STEP_UP_REQUIRED", "{challenged}");
    assert_eq!(extensions["hasTotp"], true);
    let challenge_id = extensions["loginChallengeId"]
        .as_str()
        .expect("login challenge id");
    let refused = gql(
        &ctx,
        VERIFY,
        json!({ "input": { "loginChallengeId": challenge_id, "code": "abc123" } }),
    )
    .await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "TOTP_INVALID_CODE",
        "{refused}"
    );
    let verified = gql(
        &ctx,
        VERIFY,
        json!({ "input": { "loginChallengeId": challenge_id, "code": test_totp_code(&secret) } }),
    )
    .await;
    assert_no_errors(&verified);
    let payload = &verified["data"]["loginVerificationTotpComplete"];
    assert_eq!(payload["user"]["username"], user.username);
    assert_eq!(payload["persistSession"], true);
    assert_eq!(payload["mfaEnrollmentRequired"], false);
    assert!(payload["mfaVerifiedUntil"].as_str().is_some());
}

/// A sign-in enrolls the first factor; whichever kind the account has, it adds
/// no other. The profile page still does.
#[tokio::test]
async fn a_sign_in_enrolls_only_an_accounts_first_factor() {
    use scryer_application::{FactorEnrollment, SecurityReason, WebauthnRepository};
    const TOTP_EXISTS: Option<&str> = Some(SecurityReason::TotpAlreadyEnabled.code());
    const FACTOR_EXISTS: Option<&str> =
        Some(SecurityReason::AuthenticationSessionInvalidated.code());
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let create = async |username: &str| {
        ctx.app
            .create_user(
                &admin,
                username.to_string(),
                "s3cr3t!!".to_string(),
                AppPermissionMask::NONE,
                Vec::new(),
            )
            .await
            .expect("create user")
    };
    let passkey = |user: &User, credential_id: &str| WebauthnCredentialRecord {
        id: Id::new().0,
        user_id: user.id.clone(),
        credential_id: credential_id.to_string(),
        credential_json: "{}".to_string(),
        friendly_name: None,
        created_at: Utc::now().to_rfc3339(),
        last_used_at: None,
    };
    let passkeys = WebauthnStore::new(ctx.db.datastore());
    let session_version =
        async |user: &User| ctx.users.auth_session_version(&user.id).await.unwrap();

    // An authenticator app first: nothing follows it from a sign-in.
    let user = create("totp-first").await;
    let first = ctx
        .app
        .start_login_mfa_enrollment(&user)
        .await
        .expect("the first enrolment starts");
    ctx.app
        .complete_login_mfa_enrollment(
            &user,
            &first.challenge_id,
            &test_totp_code(&first.secret_base32),
        )
        .await
        .expect("the first enrolment completes");
    let refused = ctx.app.start_login_mfa_enrollment(&user).await;
    assert_eq!(refused.unwrap_err().reason(), TOTP_EXISTS);
    let refused = ctx.app.webauthn_login_enrollment_start(&user, true).await;
    assert_eq!(refused.unwrap_err().reason(), TOTP_EXISTS);
    let refused = ctx
        .app
        .webauthn_login_enrollment_complete(&user, "challenge", "{}", None, true)
        .await;
    assert_eq!(refused.unwrap_err().reason(), TOTP_EXISTS);
    // The write refuses it as well, and accepts one added from the profile.
    let version = session_version(&user).await;
    passkeys
        .create_credential_for_current_session(
            passkey(&user, "after-totp"),
            version.as_deref(),
            FactorEnrollment::FirstOnly,
        )
        .await
        .expect_err("not the first factor");
    passkeys
        .create_credential_for_current_session(
            passkey(&user, "after-totp"),
            version.as_deref(),
            FactorEnrollment::Additional,
        )
        .await
        .expect("a passkey added from the profile");

    // A passkey first, while an authenticator enrolment is under way.
    let user = create("passkey-first").await;
    let started = ctx
        .app
        .start_login_mfa_enrollment(&user)
        .await
        .expect("an enrolment starts");
    let version = session_version(&user).await;
    passkeys
        .create_credential_for_current_session(
            passkey(&user, "first"),
            version.as_deref(),
            FactorEnrollment::FirstOnly,
        )
        .await
        .expect("the first factor");
    passkeys
        .create_credential_for_current_session(
            passkey(&user, "second"),
            version.as_deref(),
            FactorEnrollment::FirstOnly,
        )
        .await
        .expect_err("not the first factor");
    let code = test_totp_code(&started.secret_base32);
    let refused = ctx
        .app
        .complete_login_mfa_enrollment(&user, &started.challenge_id, &code)
        .await;
    assert_eq!(refused.unwrap_err().reason(), FACTOR_EXISTS);
    let refused = ctx.app.start_login_mfa_enrollment(&user).await;
    assert_eq!(refused.unwrap_err().reason(), FACTOR_EXISTS);
    let refused = ctx.app.webauthn_login_enrollment_start(&user, true).await;
    assert_eq!(refused.unwrap_err().reason(), FACTOR_EXISTS);
    let record = scryer_application::TotpCredentialRecord {
        id: Id::new().0,
        user_id: user.id.clone(),
        secret_base32: started.secret_base32.clone(),
        algorithm: "SHA1".to_string(),
        digits: 6,
        period_seconds: 30,
        last_accepted_step: None,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
        last_used_at: None,
    };
    TotpStore::new(ctx.db.datastore(), ctx.db.encryption_key_state())
        .complete_enrollment_for_current_session(
            record,
            &started.challenge_id,
            Vec::new(),
            version.as_deref(),
            FactorEnrollment::FirstOnly,
        )
        .await
        .expect_err("not the first factor");
    enroll_test_totp(&ctx, &user).await;
}

#[tokio::test]
async fn graphql_emby_login_omitted_and_explicit_session_persistence() {
    let ctx = TestContext::new().await;
    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: "emby-persistence".to_string(),
            provider: MediaServerProvider::Emby,
            display_name: "Emby persistence".to_string(),
            base_url: ctx.smg_server.uri(),
            external_url: None,
            enabled: true,
            login_enabled: true,
            linking_enabled: false,
            auto_add_enabled: true,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("emby-api-key".to_string()),
            emby_server_id: Some("emby-server-1".to_string()),
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Emby media server connection");

    Mock::given(method("GET"))
        .and(path("/System/Info/Public"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Id": "emby-server-1", "ServerName": "Test Emby", "Version": "4.9.5.0"
        })))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/Users/AuthenticateByName"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "User": {"Id": "emby-user-1", "Name": "Emby persistence", "Policy": {"IsDisabled": false}},
            "AccessToken": "emby-temporary-token", "ServerId": "emby-server-1"
        })))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/System/Info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Id": "emby-server-1", "ServerName": "Test Emby", "Version": "4.9.5.0"
        })))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/Users/emby-user-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Id": "emby-user-1", "Name": "Emby persistence", "HasPassword": true,
            "Policy": {"IsDisabled": false}
        })))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/Sessions/Logout"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&ctx.smg_server)
        .await;

    let body = gql(
        &ctx,
        r#"
        mutation {
          omitted: loginWithEmby(input: {
            connectionId: "emby-persistence" mode: LOCAL username: "emby" password: "password"
          }) { token persistSession }
          explicitPersistent: loginWithEmby(input: {
            connectionId: "emby-persistence" mode: LOCAL username: "emby" password: "password"
            persistSession: true
          }) { token persistSession }
          explicitTab: loginWithEmby(input: {
            connectionId: "emby-persistence" mode: LOCAL username: "emby" password: "password"
            persistSession: false
          }) { token persistSession }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    for (field, expected) in [
        ("omitted", false),
        ("explicitPersistent", true),
        ("explicitTab", false),
    ] {
        assert_eq!(body["data"][field]["persistSession"], expected);
        let token = body["data"][field]["token"].as_str().expect("login token");
        let (_user, claims) = ctx
            .app
            .authenticate_token_with_claims(token)
            .await
            .expect("authenticate login token");
        assert_eq!(claims.persist_session, expected, "{field} token claim");
    }
}

#[tokio::test]
async fn graphql_jellyfin_pending_invite_for_existing_user_starts_mfa_enrollment() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");

    let user = schema_exec(
        &ctx,
        r#"mutation { createUser(input: { username: "jellyfin-invite-mfa", password: "testpass123", appPermissions: [], libraryPermissions: [] }) { id username } }"#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&user);
    let user_id = user["data"]["createUser"]["id"]
        .as_str()
        .expect("created user id");

    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: "jellyfin-invite-main".to_string(),
            provider: MediaServerProvider::Jellyfin,
            display_name: "Jellyfin Invite MFA".to_string(),
            base_url: ctx.smg_server.uri(),
            external_url: None,
            enabled: true,
            login_enabled: true,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("jellyfin-api-key".to_string()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Jellyfin media server connection");

    Mock::given(method("GET"))
        .and(path("/Users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "Id": "jellyfin-invite-user-id",
            "Name": "jellyfin-invite-user"
        }])))
        .mount(&ctx.smg_server)
        .await;

    let invite = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{
              createExternalAccountInvite(input: {{
                userId: "{user_id}"
                provider: JELLYFIN
                connectionId: "jellyfin-invite-main"
                providerUserIdentifier: "jellyfin-invite-user"
                providerUserId: "jellyfin-invite-user-id"
              }}) {{ status }}
            }}"#,
        ),
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&invite);
    assert_eq!(
        invite["data"]["createExternalAccountInvite"]["status"],
        "PENDING_CLAIM"
    );

    Mock::given(method("POST"))
        .and(path("/Users/AuthenticateByName"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "User": {
                "Id": "jellyfin-invite-user-id",
                "Name": "jellyfin-invite-user"
            }
        })))
        .mount(&ctx.smg_server)
        .await;

    let security = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            totpRequireJellyfinLogin: true
            totpRequireEmbyLogin: false
          }) {
            totpRequireJellyfinLogin
          }
        }
        "#,
        Some(admin),
    )
    .await;
    assert_no_errors(&security);

    let login = gql(
        &ctx,
        r#"
        mutation LoginWithJellyfin($connectionId: ID!, $username: String!, $password: String!) {
          loginWithJellyfin(input: {
            connectionId: $connectionId
            username: $username
            password: $password
          }) {
            token
            mfaEnrollmentRequired
            user { username }
          }
        }
        "#,
        json!({
            "connectionId": "jellyfin-invite-main",
            "username": "jellyfin-invite-user",
            "password": "jellyfin-pass1",
        }),
    )
    .await;
    assert_no_errors(&login);
    let payload = &login["data"]["loginWithJellyfin"];
    assert_eq!(payload["mfaEnrollmentRequired"], true);
    assert_eq!(payload["user"]["username"], "jellyfin-invite-mfa");

    let token = payload["token"].as_str().expect("enrollment token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("authenticate enrollment token");
    assert_eq!(claims.session_scope, JwtSessionScope::MfaEnrollment);

    let enrollment_start = gql_with_token(
        &ctx,
        r#"mutation { totpEnrollmentStart { challengeId secretBase32 } }"#,
        json!({}),
        token,
    )
    .await;
    assert_no_errors(&enrollment_start);
    assert!(
        enrollment_start["data"]["totpEnrollmentStart"]["challengeId"]
            .as_str()
            .is_some(),
        "pending Jellyfin invite should start MFA enrollment: {enrollment_start}"
    );
}

#[tokio::test]
async fn graphql_local_password_login_with_voluntary_totp_requires_and_accepts_code() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");

    let create_body = schema_exec(
        &ctx,
        r#"mutation { createUser(input: { username: "localmfa_totp", password: "s3cr3t!!", appPermissions: [], libraryPermissions: [] }) { id username } }"#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&create_body);

    let user = ctx
        .app
        .authenticate_credentials("localmfa_totp", "s3cr3t!!")
        .await
        .expect("authenticate local user");
    let enrollment = ctx
        .app
        .totp_enrollment_start(&user)
        .await
        .expect("start TOTP enrollment");
    let enrollment_code = test_totp_code(&enrollment.secret_base32);
    ctx.app
        .totp_enrollment_complete(&user, &enrollment.challenge_id, &enrollment_code)
        .await
        .expect("complete TOTP enrollment");

    let totp_store = TotpStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    let mut credential = totp_store
        .get_credential_for_user(&user.id)
        .await
        .expect("load TOTP credential")
        .expect("TOTP credential");
    credential.last_accepted_step = None;
    totp_store
        .upsert_credential(credential)
        .await
        .expect("reset accepted TOTP step");

    let update = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            totpRequireJellyfinLogin: false
            totpRequireEmbyLogin: false
          }) {
            effectiveFormLoginEnabled
            mfaRequirePasswordLogin
          }
        }
        "#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&update);

    let missing_code = schema_exec(
        &ctx,
        r#"
        mutation {
          login(input: { username: "localmfa_totp", password: "s3cr3t!!" }) {
            token
          }
        }
        "#,
        None,
    )
    .await;
    let errors = missing_code["errors"]
        .as_array()
        .expect("expected missing-code GraphQL errors");
    assert!(
        !errors.is_empty(),
        "expected local password login to require TOTP: {missing_code}"
    );
    assert_eq!(
        errors[0]["extensions"]["code"], "MFA_STEP_UP_REQUIRED",
        "unexpected missing-code rejection shape: {missing_code}"
    );
    let login_challenge_id = errors[0]["extensions"]["loginChallengeId"]
        .as_str()
        .expect("login verification challenge ID");
    assert_eq!(errors[0]["extensions"]["hasPasskey"], false);
    assert_eq!(errors[0]["extensions"]["hasTotp"], true);

    let invalid_code = schema_exec(
        &ctx,
        r#"
        mutation {
          login(input: { username: "localmfa_totp", password: "s3cr3t!!", totpCode: "abc123" }) {
            token
          }
        }
        "#,
        None,
    )
    .await;
    let errors = invalid_code["errors"]
        .as_array()
        .expect("expected invalid-code GraphQL errors");
    assert!(
        !errors.is_empty(),
        "expected invalid TOTP code to be rejected: {invalid_code}"
    );
    assert_eq!(
        errors[0]["extensions"]["code"], "TOTP_INVALID_CODE",
        "unexpected invalid-code rejection shape: {invalid_code}"
    );

    let valid_code = test_totp_code(&enrollment.secret_base32);
    let valid_login = schema_exec(
        &ctx,
        &format!(
            r#"
            mutation {{
              loginVerificationTotpComplete(input: {{ loginChallengeId: "{login_challenge_id}", code: "{valid_code}" }}) {{
                token
                mfaEnrollmentRequired
                passwordChangeRequired
                mfaVerifiedUntil
                user {{ username }}
              }}
            }}
            "#
        ),
        None,
    )
    .await;
    assert_no_errors(&valid_login);
    let payload = &valid_login["data"]["loginVerificationTotpComplete"];
    assert_eq!(payload["mfaEnrollmentRequired"], false);
    assert_eq!(payload["passwordChangeRequired"], true);
    assert!(payload["mfaVerifiedUntil"].as_str().is_some());
    assert_eq!(payload["user"]["username"], "localmfa_totp");
    let token = payload["token"]
        .as_str()
        .expect("password-replacement token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(token)
        .await
        .expect("authenticate password-replacement token");
    assert_eq!(
        claims.session_scope,
        JwtSessionScope::PasswordChangeRequired
    );
    assert!(claims.mfa_verified_until.is_some());

    let replacement = gql_with_token(
        &ctx,
        r#"
        mutation {
          completeRequiredPasswordChange(input: { password: "changed-password1" }) {
            token
            passwordChangeRequired
            mfaVerifiedUntil
          }
        }
        "#,
        json!({}),
        token,
    )
    .await;
    assert_no_errors(&replacement);
    let replacement = &replacement["data"]["completeRequiredPasswordChange"];
    assert_eq!(replacement["passwordChangeRequired"], false);
    let full_token = replacement["token"].as_str().expect("full token");
    let (_user, claims) = ctx
        .app
        .authenticate_token_with_claims(full_token)
        .await
        .expect("authenticate full token");
    assert_eq!(claims.session_scope, JwtSessionScope::Full);
    assert!(claims.mfa_verified_until.is_some());

    let verified_auth_session_version = ctx
        .users
        .auth_session_version(&user.id)
        .await
        .expect("load verified session version");
    ctx.app
        .reset_user_mfa(&admin, &user.id)
        .await
        .expect("reset authentication factors");
    let error = ctx
        .app
        .issue_access_token_with_mfa_and_persistence_at_auth_session_version(
            &user,
            Some(Utc::now()),
            None,
            false,
            &verified_auth_session_version,
        )
        .await
        .expect_err("stale factor-verification epoch must not issue a session");
    assert!(matches!(
        error,
        scryer_application::AppError::Unauthorized(_)
            | scryer_application::AppError::UnauthorizedReason { .. }
    ));
}

#[tokio::test]
async fn graphql_local_password_login_with_voluntary_passkey_requires_verification() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let admin = ctx
        .app
        .set_initial_own_password(&admin, "admin-pass1".to_string())
        .await
        .expect("set initial default admin password");
    let user = ctx
        .app
        .create_user(
            &admin,
            "localmfa_passkey".to_string(),
            "s3cr3t!!".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create passkey user");
    seed_test_passkey(&ctx, &user.id, "voluntary-passkey").await;

    let update = schema_exec(
        &ctx,
        r#"
        mutation UpdateSecuritySettings {
          updateSecuritySettings(input: {
            formLoginEnabled: true
            passwordMinLength: 8
            skipLoginForLocalIps: false
            mfaRequireConfigStepUp: false
            mfaRequirePasswordLogin: false
            mfaRequireJellyfinLogin: false
            mfaRequireEmbyLogin: false
          }) { mfaRequirePasswordLogin }
        }
        "#,
        Some(admin),
    )
    .await;
    assert_no_errors(&update);

    let login = schema_exec(
        &ctx,
        r#"
        mutation {
          login(input: { username: "localmfa_passkey", password: "s3cr3t!!" }) { token }
        }
        "#,
        None,
    )
    .await;
    let errors = login["errors"]
        .as_array()
        .expect("verification challenge error");
    assert_eq!(errors[0]["extensions"]["code"], "MFA_STEP_UP_REQUIRED");
    assert_eq!(errors[0]["extensions"]["hasPasskey"], true);
    assert_eq!(errors[0]["extensions"]["hasTotp"], false);
    assert_eq!(errors[0]["extensions"]["preferredFactor"], "PASSKEY");
    assert!(errors[0]["extensions"]["loginChallengeId"].is_string());
}

#[tokio::test]
async fn media_server_connection_accounts_need_connection_management_permission() {
    let ctx = TestContext::new().await;
    let now = Utc::now();
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    for (id, provider) in [
        ("jellyfin-emberfall", MediaServerProvider::Jellyfin),
        ("emby-cinderwake", MediaServerProvider::Emby),
    ] {
        MediaServerConnectionRepository::create(
            &media_servers,
            MediaServerConnection {
                id: id.to_string(),
                provider,
                display_name: id.to_string(),
                base_url: ctx.smg_server.uri(),
                external_url: None,
                enabled: true,
                login_enabled: false,
                linking_enabled: true,
                auto_add_enabled: false,
                default_app_permissions: AppPermissionMask::NONE,
                default_library_grants: Vec::new(),
                machine_id: None,
                api_key: Some(format!("{id}-api-key")),
                emby_server_id: None,
                emby_connect_enabled: false,
                silo_api_url: None,
                silo_server_id: None,
                path_mappings: Vec::new(),
                created_at: now,
                updated_at: now,
            },
        )
        .await
        .expect("seed media server connection");
    }

    Mock::given(method("GET"))
        .and(path("/Users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"Id": "jf-cinderwake", "Name": "Cinderwake"},
            {"Id": "jf-ashgrove", "Name": "Ashgrove"},
        ])))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/Users/Query"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Items": [{"Id": "emby-emberfall", "Name": "Emberfall", "Policy": {"IsDisabled": false}}],
            "TotalRecordCount": 1
        })))
        .mount(&ctx.smg_server)
        .await;

    // Ashgrove already carries a verified link on the Jellyfin connection.
    sqlx::query(
        "INSERT INTO user_external_accounts
            (id, user_id, provider, connection_id, external_user_id, username,
             status, verified_at, created_at, updated_at)
         VALUES ('link-ashgrove', ?, 'jellyfin', 'jellyfin-emberfall', 'jf-ashgrove',
                 'Ashgrove', 'active', ?, ?, ?)",
    )
    .bind(&admin.id)
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(ctx.db.pool())
    .await
    .expect("seed verified link");

    // Managing users is not managing connections.
    let user_manager = User {
        id: Id::new().0,
        username: "ashgrove-user-manager".to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: UserAuthorization {
            app: AppPermissionMask::MANAGE_USERS,
            libraries: HashMap::new(),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: Default::default(),
            loaded: true,
            caller: Default::default(),
        },
    };
    UserRepository::create(&ctx.users, user_manager.clone(), Default::default())
        .await
        .expect("create user manager");

    let query = |connection_id: &str| {
        format!(
            r#"{{ mediaServerConnectionAccounts(connectionId: "{connection_id}") {{ id username linked }} }}"#
        )
    };

    let refused = schema_exec(&ctx, &query("jellyfin-emberfall"), Some(user_manager)).await;
    let (_, code) = first_graphql_error_message_and_code(&refused);
    assert_eq!(code, "UNAUTHORIZED", "{refused}");
    assert!(refused["data"].is_null(), "{refused}");

    let jellyfin = schema_exec(&ctx, &query("jellyfin-emberfall"), Some(admin.clone())).await;
    assert_no_errors(&jellyfin);
    assert_eq!(
        jellyfin["data"]["mediaServerConnectionAccounts"],
        json!([
            {"id": "jf-ashgrove", "username": "Ashgrove", "linked": true},
            {"id": "jf-cinderwake", "username": "Cinderwake", "linked": false},
        ])
    );

    let emby = schema_exec(&ctx, &query("emby-cinderwake"), Some(admin)).await;
    assert_no_errors(&emby);
    assert_eq!(
        emby["data"]["mediaServerConnectionAccounts"],
        json!([{"id": "emby-emberfall", "username": "Emberfall", "linked": false}])
    );
}

const EMBERFALL_JELLYFIN_ID: &str = "0f6c2b9e7d4a4e1b9c3f5a8d2e7b1c40";

/// A Jellyfin connection that lets users link, on the mock server, with the
/// sign-in and the user list a link and a sweep read.
async fn seed_linkable_jellyfin(ctx: &TestContext, connection_id: &str) {
    let now = Utc::now();
    let media_servers =
        MediaServerConnectionStore::new(ctx.db.datastore(), ctx.db.encryption_key_state());
    MediaServerConnectionRepository::create(
        &media_servers,
        MediaServerConnection {
            id: connection_id.to_string(),
            provider: MediaServerProvider::Jellyfin,
            display_name: "Emberfall Jellyfin".to_string(),
            base_url: ctx.smg_server.uri(),
            external_url: None,
            enabled: true,
            login_enabled: false,
            linking_enabled: true,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("emberfall-api-key".to_string()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .expect("seed Jellyfin connection");

    Mock::given(method("POST"))
        .and(path("/Users/AuthenticateByName"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "User": { "Id": EMBERFALL_JELLYFIN_ID, "Name": "Emberfall" }
        })))
        .mount(&ctx.smg_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/Users"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!([{ "Id": EMBERFALL_JELLYFIN_ID }])),
        )
        .mount(&ctx.smg_server)
        .await;
}

async fn link_emberfall(ctx: &TestContext, actor: &User, connection_id: &str) -> Value {
    schema_exec(
        ctx,
        &format!(
            r#"mutation {{
              linkJellyfinAccount(input: {{
                connectionId: "{connection_id}", username: "Emberfall", password: "ember-pass1"
              }}) {{ externalUserId status }}
            }}"#
        ),
        Some(actor.clone()),
    )
    .await
}

/// Waits for a finished watch-signal sweep. Each check follows a stored
/// domain event, and a run's end is one, so the wait wakes on the run itself.
async fn wait_for_finished_signal_sweep(
    ctx: &TestContext,
    actor: &User,
    events: &mut tokio::sync::broadcast::Receiver<i64>,
) -> Vec<scryer_application::JobRun> {
    timeout(crate::common::WAIT_UNTIL_TIMEOUT, async {
        loop {
            let runs = ctx
                .app
                .list_job_runs(actor, JobKey::MediaServerSignalSync, 10)
                .await
                .expect("list signal sweep runs");
            if runs.iter().any(|run| run.status.is_terminal()) {
                return runs;
            }
            match events.recv().await {
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("domain events closed before the sweep finished")
                }
            }
        }
    })
    .await
    .expect("the sweep started by the link should finish")
}

async fn linked_signal_count(ctx: &TestContext, user_id: &str, connection_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_server_user_media_signals
         WHERE scryer_user_id = ? AND connection_id = ? AND external_user_id = ?",
    )
    .bind(user_id)
    .bind(connection_id)
    .bind(EMBERFALL_JELLYFIN_ID)
    .fetch_one(ctx.db.pool())
    .await
    .expect("count linked signals")
}

#[tokio::test]
async fn linking_a_jellyfin_account_reads_its_watch_history_right_away() {
    let ctx = TestContext::new_with_http_media_server_signals().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_linkable_jellyfin(&ctx, "jellyfin-emberfall").await;
    Mock::given(method("GET"))
        .and(path(format!("/Users/{EMBERFALL_JELLYFIN_ID}/Items")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Items": [{
                "Id": "jf-ashgrove-feature",
                "Type": "Movie",
                "Name": "Ashgrove",
                "ProviderIds": { "Tmdb": "424242" },
                "UserData": { "Played": true, "PlayCount": 1 }
            }],
            "TotalRecordCount": 1
        })))
        .mount(&ctx.smg_server)
        .await;
    let mut events = ctx
        .app
        .subscribe_domain_event_sequences(&admin)
        .await
        .expect("subscribe to domain events");

    let linked = link_emberfall(&ctx, &admin, "jellyfin-emberfall").await;
    assert_no_errors(&linked);
    assert_eq!(linked["data"]["linkJellyfinAccount"]["status"], "ACTIVE");

    let runs = wait_for_finished_signal_sweep(&ctx, &admin, &mut events).await;
    assert_eq!(runs.len(), 1, "one link starts one sweep: {runs:?}");
    let last_error: Option<String> = sqlx::query_scalar(
        "SELECT last_error FROM media_server_signal_sync_state WHERE connection_id = ?",
    )
    .bind("jellyfin-emberfall")
    .fetch_one(ctx.db.pool())
    .await
    .expect("the sweep recorded the connection");
    assert_eq!(runs[0].status, JobRunStatus::Completed, "{last_error:?}");
    assert_eq!(
        runs[0].trigger_source,
        scryer_application::JobTriggerSource::SystemInternal
    );
    assert_eq!(
        linked_signal_count(&ctx, &admin.id, "jellyfin-emberfall").await,
        1,
        "the sweep stored the linked user's played movie"
    );
}

#[tokio::test]
async fn a_failed_sweep_after_linking_leaves_the_link_in_place() {
    let ctx = TestContext::new_with_http_media_server_signals().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    seed_linkable_jellyfin(&ctx, "jellyfin-cinderwake").await;
    Mock::given(method("GET"))
        .and(path(format!("/Users/{EMBERFALL_JELLYFIN_ID}/Items")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&ctx.smg_server)
        .await;
    let mut events = ctx
        .app
        .subscribe_domain_event_sequences(&admin)
        .await
        .expect("subscribe to domain events");

    let linked = link_emberfall(&ctx, &admin, "jellyfin-cinderwake").await;
    assert_no_errors(&linked);
    assert_eq!(
        linked["data"]["linkJellyfinAccount"],
        json!({ "externalUserId": EMBERFALL_JELLYFIN_ID, "status": "ACTIVE" })
    );

    let runs = wait_for_finished_signal_sweep(&ctx, &admin, &mut events).await;
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_ne!(runs[0].status, JobRunStatus::Completed, "the read failed");
    assert_eq!(
        linked_signal_count(&ctx, &admin.id, "jellyfin-cinderwake").await,
        0
    );

    let status: String = sqlx::query_scalar(
        "SELECT status FROM user_external_accounts
         WHERE connection_id = 'jellyfin-cinderwake' AND external_user_id = ?",
    )
    .bind(EMBERFALL_JELLYFIN_ID)
    .fetch_one(ctx.db.pool())
    .await
    .expect("the link is stored");
    assert_eq!(status, "active");
}

/// Upgrading moves every user's stored permissions into permission sets
/// without changing what anyone can do.
#[tokio::test]
async fn upgrading_to_permission_sets_keeps_every_users_effective_permissions() {
    use scryer_domain::{AppPermissionMask, LibraryPermission, LibraryPermissionMask, MediaFacet};

    let temp = tempfile::tempdir().unwrap();
    let db_path = temp.path().join("permission-sets-upgrade.db");
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&format!("sqlite://{}?mode=rwc", db_path.display()))
        .await
        .unwrap();
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool,
        Some(383),
        true,
    )
    .await
    .expect("migrations before permission sets should apply");

    let movies = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let series = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let full_app = scryer_domain::UserAuthorization::full_admin().app;
    let now = "2026-12-01T00:00:00Z";
    for user_id in ["owner", "requester", "nobody", "curator"] {
        sqlx::query("INSERT INTO users (id, username, created_at, updated_at) VALUES (?, ?, ?, ?)")
            .bind(user_id)
            .bind(user_id)
            .bind(now)
            .bind(now)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO user_app_permission_masks (user_id, permission_mask, updated_at)
         VALUES ('owner', ?, ?)",
    )
    .bind(full_app.bits() as i64)
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    for (user_id, library_id, mask) in [
        // An administrator narrowed to View on one library.
        ("owner", movies.as_str(), LibraryPermissionMask::VIEW),
        // A user with library rows and no app permissions.
        ("requester", series.as_str(), LibraryPermissionMask::REQUEST),
        // Manage Titles stored without the permissions it implies.
        (
            "curator",
            movies.as_str(),
            LibraryPermissionMask::MANAGE_TITLES,
        ),
    ] {
        sqlx::query(
            "INSERT INTO user_library_permission_masks
                 (user_id, library_id, permission_mask, updated_at)
             VALUES (?, ?, ?, ?)",
        )
        .bind(user_id)
        .bind(library_id)
        .bind(mask.bits() as i64)
        .bind(now)
        .execute(&pool)
        .await
        .unwrap();
    }
    pool.close().await;

    let ctx = TestContext::new_with_database_path(&db_path.to_string_lossy()).await;
    let effective = |user_id: &'static str| {
        let ctx = &ctx;
        async move {
            let user = ctx.users.get_by_id(user_id).await.unwrap().unwrap();
            ctx.app.load_user_authorization(&user).await.unwrap()
        }
    };
    let full_library = scryer_domain::UserAuthorization::full_admin().default_library;

    let owner = effective("owner").await;
    assert_eq!(owner.app, full_app);
    assert_eq!(
        owner.library_permissions(&movies),
        LibraryPermissionMask::VIEW
    );
    assert!(!owner.has_library_permission(&movies, LibraryPermission::ManageTitles));
    assert_eq!(owner.library_permissions(&series), full_library);
    assert_eq!(
        owner.library_permissions("library-created-later"),
        full_library
    );

    let requester = effective("requester").await;
    assert_eq!(requester.app, AppPermissionMask::NONE);
    assert!(requester.has_library_permission(&series, LibraryPermission::Request));
    assert!(!requester.has_library_permission(&series, LibraryPermission::View));
    assert_eq!(
        requester.library_permissions(&movies),
        LibraryPermissionMask::NONE
    );

    let nobody = effective("nobody").await;
    assert_eq!(nobody.app, AppPermissionMask::NONE);
    assert_eq!(
        nobody.library_permissions(&movies),
        LibraryPermissionMask::NONE
    );
    assert_eq!(
        nobody.library_permissions(&series),
        LibraryPermissionMask::NONE
    );

    let curator = effective("curator").await;
    assert_eq!(curator.app, AppPermissionMask::NONE);
    assert_eq!(
        curator.library_permissions(&movies),
        LibraryPermissionMask::MANAGE_TITLES
    );
    for permission in [
        LibraryPermission::View,
        LibraryPermission::ManageTitles,
        LibraryPermission::ManageSubtitles,
    ] {
        assert!(curator.has_library_permission(&movies, permission));
    }
    assert_eq!(
        curator.library_permissions(&series),
        LibraryPermissionMask::NONE
    );

    let set_owners: Vec<String> = sqlx::query_scalar(
        "SELECT user_id FROM permission_sets
              WHERE user_id IN ('owner', 'requester', 'nobody', 'curator')
              ORDER BY user_id",
    )
    .fetch_all(ctx.db.pool())
    .await
    .unwrap();
    assert_eq!(set_owners, ["curator", "owner", "requester"]);
}

/// The caller this credential is on its next request, or `None` when it is
/// refused.
async fn next_request(ctx: &TestContext, credential: &str) -> Option<User> {
    ctx.app
        .identify_caller(
            scryer_application::CallerCredential::Bearer(credential),
            scryer_application::CallerRequestFacts {
                login_required: true,
                host_allows_access_without_login: false,
                trusted_local_address: false,
                device_session: false,
                from_plugin: false,
            },
        )
        .await
        .ok()
        .flatten()
        .map(|caller| caller.user)
}

/// Every step asks once more after the change it makes, so each change meets
/// an account the previous request already loaded.
#[tokio::test]
async fn each_access_change_applies_to_the_next_request() {
    use scryer_application::{ApiKeyExpiryPreset, CreateApiKey, GroupDraft};
    use scryer_domain::{AppPermission, LibraryGrant, PermissionSet};

    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let library = ctx
        .app
        .create_library(
            &admin,
            MediaFacet::Movie,
            "Synthetic Loaded Movies".to_string(),
            vec![LibraryRootDraft {
                id: None,
                path: "/loaded-accounts/movies".to_string(),
                is_default: true,
            }],
            None,
        )
        .await
        .expect("create library");
    let member = ctx
        .app
        .create_user(
            &admin,
            "loaded-member".into(),
            "s3cr3t!!s3cr3t".into(),
            AppPermissionMask::MANAGE_LISTS,
            vec![LibraryGrant {
                user_id: String::new(),
                library_id: library.id.clone(),
                permissions: LibraryPermissionMask::MANAGE_TITLES,
            }],
        )
        .await
        .expect("create member");
    let token = ctx.app.issue_access_token(&member).await.expect("session");
    let key = ctx
        .app
        .create_api_key(
            &member,
            CreateApiKey {
                label: "loaded fixture".into(),
                expiry: ApiKeyExpiryPreset::Never,
                permissions: PermissionSet {
                    libraries: [(library.id.clone(), LibraryPermissionMask::VIEW)].into(),
                    ..PermissionSet::default()
                },
                mcp_access: false,
            },
        )
        .await
        .expect("create key");

    let holds = |user: &User, permission| user.authorization.has_app_permission(permission);
    let in_library = |user: &User| user.authorization.library_permissions(&library.id);

    // The person's request loads the account; the key's reuses it, and the
    // key still holds only what it was given, every time.
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(holds(&person, AppPermission::ManageLists));
    for _ in 0..2 {
        let by_key = next_request(&ctx, &key.raw_key).await.expect("key");
        assert!(!holds(&by_key, AppPermission::ManageLists));
        assert_eq!(in_library(&by_key), LibraryPermissionMask::VIEW);
    }
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(holds(&person, AppPermission::ManageLists));

    // Own permissions.
    ctx.app
        .set_user_app_permissions(&admin, &member.id, AppPermissionMask::NONE)
        .await
        .expect("set own permissions");
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(!holds(&person, AppPermission::ManageLists));

    // A group's members, then its permissions, then the group itself.
    let draft = |app| GroupDraft {
        name: "Synthetic Loaded Group".into(),
        description: String::new(),
        permissions: PermissionSet {
            app,
            ..PermissionSet::default()
        },
    };
    let group = ctx
        .app
        .create_permission_group(&admin, draft(AppPermissionMask::MANAGE_LISTS))
        .await
        .expect("create group");
    ctx.app
        .add_permission_group_members(&admin, &group.id, vec![member.id.clone()])
        .await
        .expect("add member");
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(holds(&person, AppPermission::ManageLists));
    ctx.app
        .update_permission_group(
            &admin,
            &group.id,
            draft(AppPermissionMask::MANAGE_CATALOG_SETTINGS),
        )
        .await
        .expect("change group");
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(!holds(&person, AppPermission::ManageLists));
    assert!(holds(&person, AppPermission::ManageCatalogSettings));
    ctx.app
        .delete_permission_group(&admin, &group.id)
        .await
        .expect("delete group");
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert!(!holds(&person, AppPermission::ManageCatalogSettings));

    // Deleting a library takes the permissions held on it.
    assert_ne!(in_library(&person), LibraryPermissionMask::NONE);
    let deletion = ctx
        .app
        .start_delete_library_job(&admin, &library.id)
        .await
        .expect("delete library");
    let deletion =
        wait_for_interactive_job(&ctx, &admin, JobKey::LibraryDeletion, &deletion.job_run.id).await;
    assert_eq!(deletion.status, JobRunStatus::Completed);
    let person = next_request(&ctx, &token).await.expect("signed in");
    assert_eq!(in_library(&person), LibraryPermissionMask::NONE);

    // A new password ends the session; a disabled or deleted account is
    // refused on the very next request, by session and by key.
    ctx.app
        .set_user_password(&admin, &member.id, "an0ther!!s3cr3t".into())
        .await
        .expect("set password");
    assert!(next_request(&ctx, &token).await.is_none());

    let guest = ctx
        .app
        .create_user(
            &admin,
            "loaded-guest".into(),
            "s3cr3t!!s3cr3t".into(),
            AppPermissionMask::MANAGE_LISTS,
            Vec::new(),
        )
        .await
        .expect("create guest");
    let guest_key = ctx
        .app
        .create_api_key(
            &guest,
            CreateApiKey {
                label: "guest fixture".into(),
                expiry: ApiKeyExpiryPreset::Never,
                permissions: PermissionSet {
                    app: AppPermissionMask::MANAGE_LISTS,
                    ..PermissionSet::default()
                },
                mcp_access: false,
            },
        )
        .await
        .expect("create guest key")
        .raw_key;
    assert!(next_request(&ctx, &guest_key).await.is_some());
    ctx.app
        .set_user_login_enabled(&admin, &guest.id, false, true)
        .await
        .expect("disable");
    assert!(next_request(&ctx, &guest_key).await.is_none());
    ctx.app
        .set_user_login_enabled(&admin, &guest.id, true, true)
        .await
        .expect("enable");
    assert!(next_request(&ctx, &guest_key).await.is_some());
    ctx.app
        .delete_user(&admin, &guest.id)
        .await
        .expect("delete");
    assert!(next_request(&ctx, &guest_key).await.is_none());
}

const AUTHORITY_TEST_PASSWORD: &str = "s3cr3t!!s3cr3t";

/// A stored user with these app permissions of their own, as they are when
/// they make a request.
async fn stored_user(ctx: &TestContext, admin: &User, name: &str, app: AppPermissionMask) -> User {
    let user = ctx
        .app
        .create_user(
            admin,
            name.to_string(),
            AUTHORITY_TEST_PASSWORD.to_string(),
            app,
            Vec::new(),
        )
        .await
        .expect("create user");
    ctx.app
        .attach_user_authorization(user)
        .await
        .expect("load the user's permissions")
}

fn refusal_reason(body: &Value) -> Option<&str> {
    body["errors"][0]["extensions"]["reason"].as_str()
}

/// What an operation on someone's account could change.
async fn account_state(ctx: &TestContext, user_id: &str) -> (Option<String>, bool, i64) {
    let row = sqlx::query("SELECT password_hash FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(ctx.db.pool())
        .await
        .expect("the account still exists");
    let user = ctx
        .users
        .get_by_id(user_id)
        .await
        .expect("read user")
        .expect("the account still exists");
    let accounts =
        sqlx::query_scalar("SELECT COUNT(*) FROM user_external_accounts WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(ctx.db.pool())
            .await
            .expect("count linked accounts");
    (
        row.get("password_hash"),
        user.login_status().is_enabled(),
        accounts,
    )
}

async fn insert_jellyfin_connection(ctx: &TestContext, id: &str) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO media_server_connections (
             id, provider, display_name, base_url, enabled, login_enabled,
             linking_enabled, auto_add_enabled, default_app_permissions, created_at, updated_at
         ) VALUES (?, 'jellyfin', 'Fixture', 'https://jellyfin.example.test', 1, 1, 1, 0, 0, ?, ?)",
    )
    .bind(id)
    .bind(&now)
    .bind(&now)
    .execute(ctx.db.pool())
    .await
    .expect("insert connection fixture");
}

/// Every operation on another user's account, deletion last.
fn account_operations(user_id: &str) -> [(&'static str, String); 5] {
    [
        (
            "setUserPassword",
            format!(
                r#"mutation {{ setUserPassword(input: {{ userId: "{user_id}", password: "another-pass-1" }}) {{ id }} }}"#
            ),
        ),
        (
            "resetUserMfa",
            format!(r#"mutation {{ resetUserMfa(id: "{user_id}") {{ id }} }}"#),
        ),
        (
            "createExternalAccountInvite",
            format!(
                r#"mutation {{ createExternalAccountInvite(input: {{
                    userId: "{user_id}", connectionId: "authority-jellyfin", provider: JELLYFIN,
                    providerUserIdentifier: "fixture"
                }}) {{ id }} }}"#
            ),
        ),
        (
            "setUserLoginEnabled",
            format!(
                r#"mutation {{ setUserLoginEnabled(input: {{ userId: "{user_id}", enabled: false }}) {{ id }} }}"#
            ),
        ),
        (
            "deleteUser",
            format!(r#"mutation {{ deleteUser(id: "{user_id}") {{ id }} }}"#),
        ),
    ]
}

/// Someone managing users acts on accounts holding no more than they do,
/// and is refused on one holding more, whether of its own or through a
/// group or on a library.
#[tokio::test]
async fn a_user_manager_acts_only_on_accounts_holding_no_more_than_theirs() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    insert_jellyfin_connection(&ctx, "authority-jellyfin").await;
    let manager = stored_user(&ctx, &admin, "manager", AppPermissionMask::MANAGE_USERS).await;
    let full = scryer_domain::UserAuthorization::full_admin().app;

    let second_admin = stored_user(&ctx, &admin, "second-admin", full).await;
    let settings = stored_user(
        &ctx,
        &admin,
        "settings",
        AppPermissionMask::MANAGE_SYSTEM_SETTINGS,
    )
    .await;
    let grouped = stored_user(&ctx, &admin, "grouped", AppPermissionMask::NONE).await;
    let group = schema_exec(
        &ctx,
        r#"mutation { createPermissionGroup(input: {
            name: "Operators", appPermissions: [MANAGE_SYSTEM_SETTINGS],
            allLibrariesPermissions: [], libraryPermissions: []
        }) { id } }"#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&group);
    let group_id = group["data"]["createPermissionGroup"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    ctx.app
        .add_permission_group_members(&admin, &group_id, vec![grouped.id.clone()])
        .await
        .expect("join the group");
    let viewer = ctx
        .app
        .create_user(
            &admin,
            "viewer".to_string(),
            AUTHORITY_TEST_PASSWORD.to_string(),
            AppPermissionMask::NONE,
            vec![scryer_domain::LibraryGrant {
                user_id: String::new(),
                library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
                permissions: LibraryPermissionMask::from_permission(LibraryPermission::View),
            }],
        )
        .await
        .expect("create viewer");

    for target in [&second_admin, &settings, &grouped, &viewer] {
        let before = account_state(&ctx, &target.id).await;
        for (operation, query) in account_operations(&target.id) {
            let body = schema_exec(&ctx, &query, Some(manager.clone())).await;
            assert_eq!(
                refusal_reason(&body),
                Some(scryer_application::SecurityReason::TargetOutranksActor.code()),
                "{operation} on {}: {body}",
                target.username
            );
        }
        assert_eq!(
            account_state(&ctx, &target.id).await,
            before,
            "{} is untouched",
            target.username
        );
    }

    // An account at or below their own, and anyone for a full administrator.
    let equal = stored_user(&ctx, &admin, "equal", AppPermissionMask::MANAGE_USERS).await;
    let plain = stored_user(&ctx, &admin, "plain", AppPermissionMask::NONE).await;
    for (actor, target) in [
        (&manager, &equal),
        (&manager, &plain),
        (&admin, &second_admin),
        (&admin, &grouped),
    ] {
        for (operation, query) in account_operations(&target.id) {
            let body = schema_exec(&ctx, &query, Some(actor.clone())).await;
            if operation == "createExternalAccountInvite" {
                // Past the check on the account; the fixture picked nobody.
                assert_eq!(
                    refusal_reason(&body),
                    Some(
                        scryer_application::SecurityReason::JellyfinInvitesRequireSelectingJellyfinUserPicker
                            .code()
                    ),
                    "{body}"
                );
            } else {
                assert!(
                    body["errors"].is_null(),
                    "{operation} by {} on {}: {body}",
                    actor.username,
                    target.username
                );
            }
        }
        assert!(ctx.users.get_by_id(&target.id).await.unwrap().is_none());
    }
}

/// A caller gives permissions they hold and is refused any other, whatever
/// the change, and changes no permission or group of a user holding more.
#[tokio::test]
async fn an_access_change_gives_nothing_the_caller_does_not_hold() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let access = AppPermissionMask::from_permissions([
        scryer_domain::AppPermission::ManageUsers,
        scryer_domain::AppPermission::ManagePermissions,
    ]);
    // Manage Permissions carries every library permission, except on a
    // library where the user's own row says less.
    let manager = stored_user(&ctx, &admin, "manager", access).await;
    ctx.app
        .set_user_library_permissions(
            &admin,
            &manager.id,
            vec![scryer_domain::LibraryGrant {
                user_id: manager.id.clone(),
                library_id: library_id.clone(),
                permissions: LibraryPermissionMask::from_permission(LibraryPermission::View),
            }],
        )
        .await
        .expect("narrow the manager on one library");
    let manager = ctx
        .app
        .attach_user_authorization(manager)
        .await
        .expect("reload the manager");
    let plain = stored_user(&ctx, &admin, "plain", AppPermissionMask::NONE).await;
    let richer = stored_user(
        &ctx,
        &admin,
        "richer",
        AppPermissionMask::from_permissions([
            scryer_domain::AppPermission::ManageSystemSettings,
            scryer_domain::AppPermission::ManageLists,
        ]),
    )
    .await;
    let group = async |name: &str, app: &str| {
        let body = schema_exec(
            &ctx,
            &format!(
                r#"mutation {{ createPermissionGroup(input: {{
                    name: "{name}", appPermissions: [{app}],
                    allLibrariesPermissions: [], libraryPermissions: []
                }}) {{ id }} }}"#
            ),
            Some(admin.clone()),
        )
        .await;
        assert_no_errors(&body);
        body["data"]["createPermissionGroup"]["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let operators = group("Operators", "MANAGE_SYSTEM_SETTINGS").await;
    let managers = group("Managers", "MANAGE_USERS").await;
    // One group with a member holding more than the manager, one without.
    let staff = group("Staff", "MANAGE_USERS").await;
    let crew = group("Crew", "MANAGE_USERS").await;
    let equal = stored_user(&ctx, &admin, "equal", AppPermissionMask::MANAGE_USERS).await;
    for (group_id, user) in [(&staff, &richer), (&crew, &equal)] {
        ctx.app
            .add_permission_group_members(&admin, group_id, vec![user.id.clone()])
            .await
            .expect("join the group");
    }
    let run = async |actor: &User, query: &str| schema_exec(&ctx, query, Some(actor.clone())).await;

    let app_edit = |user: &User, app: &str| {
        format!(
            r#"mutation {{ setUserAppPermissions(input: {{ userId: "{}", permissions: [{app}] }}) {{ id }} }}"#,
            user.id
        )
    };
    let library_edit = |user: &User, permission: &str| {
        format!(
            r#"mutation {{ setUserLibraryPermissions(input: {{ userId: "{}", grants: [{{ libraryId: "{library_id}", permissions: [{permission}] }}] }}) {{ id }} }}"#,
            user.id
        )
    };
    let create_user = |name: &str, app: &str| {
        format!(
            r#"mutation {{ createUser(input: {{ username: "{name}", password: "{AUTHORITY_TEST_PASSWORD}", appPermissions: [{app}], libraryPermissions: [] }}) {{ id }} }}"#
        )
    };
    let edit_group = |id: &str, name: &str, app: &str| {
        format!(
            r#"mutation {{ updatePermissionGroup(input: {{ id: "{id}", group: {{
                name: "{name}", appPermissions: [{app}],
                allLibrariesPermissions: [], libraryPermissions: []
            }} }}) {{ id }} }}"#
        )
    };
    let join = |id: &str, user: &User| {
        format!(
            r#"mutation {{ addPermissionGroupMembers(input: {{ groupId: "{id}", userIds: ["{}"] }}) {{ groupId }} }}"#,
            user.id
        )
    };
    let set_groups = |id: &str, user: &User| {
        format!(
            r#"mutation {{ setUserPermissionGroups(input: {{ userId: "{}", groupIds: ["{id}"] }}) {{ id }} }}"#,
            user.id
        )
    };
    let leave = |id: &str, user: &User| {
        format!(
            r#"mutation {{ removePermissionGroupMembers(input: {{ groupId: "{id}", userIds: ["{}"] }}) {{ groupId }} }}"#,
            user.id
        )
    };
    let delete_group =
        |id: &str| format!(r#"mutation {{ deletePermissionGroup(id: "{id}") {{ id }} }}"#);
    let outranked = [
        app_edit(&richer, "MANAGE_SYSTEM_SETTINGS, MANAGE_LISTS"),
        app_edit(&richer, "MANAGE_SYSTEM_SETTINGS"),
        app_edit(&richer, ""),
        library_edit(&richer, ""),
        join(&managers, &richer),
        set_groups(&managers, &richer),
        leave(&staff, &richer),
        edit_group(&staff, "Staff", ""),
        delete_group(&staff),
    ];
    let exceeding = [
        app_edit(
            &manager,
            "MANAGE_USERS, MANAGE_PERMISSIONS, MANAGE_SYSTEM_SETTINGS",
        ),
        library_edit(&manager, "MANAGE_TITLES"),
        app_edit(&plain, "MANAGE_SYSTEM_SETTINGS"),
        library_edit(&plain, "MANAGE_TITLES"),
        create_user("too-much", "MANAGE_SYSTEM_SETTINGS"),
        r#"mutation { createPermissionGroup(input: {
            name: "Too much", appPermissions: [MANAGE_SYSTEM_SETTINGS],
            allLibrariesPermissions: [], libraryPermissions: []
        }) { id } }"#
            .to_string(),
        r#"mutation { createPermissionGroup(input: {
            name: "Too much", appPermissions: [],
            allLibrariesPermissions: [MANAGE_TITLES], libraryPermissions: []
        }) { id } }"#
            .to_string(),
        edit_group(&managers, "Managers", "MANAGE_USERS, MANAGE_LISTS"),
        join(&operators, &plain),
        join(&operators, &manager),
        set_groups(&operators, &plain),
    ];
    let stored = async || {
        type StoredSet = (Option<String>, Option<String>, i64, i64, i64);
        let sets: Vec<StoredSet> = sqlx::query_as(
            "SELECT s.user_id, s.group_id, s.app_permission_mask, s.all_libraries_permission_mask,
                    COALESCE((SELECT SUM(l.permission_mask) FROM permission_set_libraries l
                               WHERE l.set_id = s.id), 0)
               FROM permission_sets s
              ORDER BY s.user_id, s.group_id",
        )
        .fetch_all(ctx.db.pool())
        .await
        .unwrap();
        let members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM permission_group_members")
            .fetch_one(ctx.db.pool())
            .await
            .unwrap();
        (sets, members)
    };
    let before = stored().await;
    for query in &exceeding {
        let body = run(&manager, query).await;
        assert_eq!(
            refusal_reason(&body),
            Some(scryer_application::SecurityReason::GrantExceedsActor.code()),
            "{query}: {body}"
        );
    }
    for query in &outranked {
        let body = run(&manager, query).await;
        assert_eq!(
            refusal_reason(&body),
            Some(scryer_application::SecurityReason::TargetOutranksActor.code()),
            "{query}: {body}"
        );
    }
    assert_eq!(stored().await, before, "a refused change stores nothing");

    // Giving what they hold, changing users holding no more than they do,
    // and editing a group without adding to it. A group's new name changes
    // no member's permissions.
    for query in [
        app_edit(&plain, "MANAGE_USERS"),
        library_edit(&plain, "VIEW"),
        create_user("within", "MANAGE_USERS"),
        join(&managers, &plain),
        edit_group(&operators, "Operators renamed", "MANAGE_SYSTEM_SETTINGS"),
        edit_group(&staff, "Staff renamed", "MANAGE_USERS"),
        app_edit(&equal, ""),
        library_edit(&equal, ""),
        set_groups(&managers, &equal),
        leave(&managers, &equal),
        join(&crew, &equal),
        edit_group(&crew, "Crew", ""),
        delete_group(&crew),
    ] {
        let body = run(&manager, &query).await;
        assert!(body["errors"].is_null(), "{query}: {body}");
    }

    // A full administrator makes every one of the refused changes.
    for query in outranked.iter().chain(&exceeding) {
        let body = run(&admin, &query.replace("Too much", &Id::new().0)).await;
        assert!(body["errors"].is_null(), "{query}: {body}");
    }
}

/// The login server says who signs in as a linked account, so moving it takes
/// a rank at or above everyone linked, an unclaimed invitation included.
#[tokio::test]
async fn moving_a_login_server_needs_the_rank_of_everyone_linked_to_it() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ProductName": "Jellyfin Server"
        })))
        .mount(&ctx.smg_server)
        .await;
    let first = format!("{}/first", ctx.smg_server.uri());
    let second = format!("{}/second", ctx.smg_server.uri());
    for id in ["rank-jellyfin", "other-jellyfin"] {
        insert_jellyfin_connection(&ctx, id).await;
        sqlx::query("UPDATE media_server_connections SET base_url = ? WHERE id = ?")
            .bind(&first)
            .bind(id)
            .execute(ctx.db.pool())
            .await
            .expect("point the fixture at the test server");
    }
    let full = scryer_domain::UserAuthorization::full_admin().app;
    let above = stored_user(&ctx, &admin, "above", full).await;
    let below = stored_user(&ctx, &admin, "below", AppPermissionMask::NONE).await;
    let editor = stored_user(
        &ctx,
        &admin,
        "editor",
        AppPermissionMask::MANAGE_SYSTEM_SETTINGS,
    )
    .await;
    let link = async |id: &str, user: &User, connection_id: &str, status: &str| {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO user_external_accounts
                (id, user_id, provider, connection_id, username, status, created_at, updated_at)
             VALUES (?, ?, 'jellyfin', ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(&user.id)
        .bind(connection_id)
        .bind(&user.username)
        .bind(status)
        .bind(&now)
        .bind(&now)
        .execute(ctx.db.pool())
        .await
        .expect("link fixture");
    };
    link("link-below", &below, "rank-jellyfin", "active").await;
    // Someone above the editor on another connection does not count here.
    link("link-elsewhere", &above, "other-jellyfin", "active").await;

    let update = |fields: &str| {
        format!(
            r#"mutation {{ updateMediaServerConnection(input: {{
                id: "rank-jellyfin" {fields}
            }}) {{ id }} }}"#
        )
    };
    let move_to = |base_url: &str| update(&format!(r#"baseUrl: "{base_url}""#));
    assert_no_errors(&schema_exec(&ctx, &move_to(&second), Some(editor.clone())).await);
    assert_no_errors(&schema_exec(&ctx, &move_to(&first), Some(editor.clone())).await);

    for status in ["pending_claim", "active", "disabled"] {
        link("link-above", &above, "rank-jellyfin", status).await;
        let refused = schema_exec(&ctx, &move_to(&second), Some(editor.clone())).await;
        assert_eq!(
            refusal_reason(&refused),
            Some(scryer_application::SecurityReason::TargetOutranksActor.code()),
            "{status}: {refused}"
        );
        sqlx::query("DELETE FROM user_external_accounts WHERE id = 'link-above'")
            .execute(ctx.db.pool())
            .await
            .expect("remove link fixture");
    }
    link("link-above", &above, "rank-jellyfin", "active").await;

    // Edits that keep the server are not held back.
    let kept = format!(
        r#"displayName: "Renamed", baseUrl: "{first}",
           pathMappings: [{{ sourcePath: "/media", destinationPath: "/data" }}]"#
    );
    assert_no_errors(&schema_exec(&ctx, &update(&kept), Some(editor)).await);
    // Nor is an administrator, and nobody loses their link.
    assert_no_errors(&schema_exec(&ctx, &move_to(&second), Some(admin)).await);
    let links: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_external_accounts WHERE connection_id = 'rank-jellyfin'",
    )
    .fetch_one(ctx.db.pool())
    .await
    .expect("count links");
    assert_eq!(links, 2);
}
