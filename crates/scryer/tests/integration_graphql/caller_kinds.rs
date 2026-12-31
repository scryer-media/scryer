use super::*;

use scryer_application::{CallerCredential, CallerRequestFacts, OAuthAuthorizationSource};
use scryer_domain::{
    ActorCapabilityMask, AppPermissionMask, CallerAuthentication, CallerIdentity, CallerKind,
};

const LOGIN_REQUIRED: CallerRequestFacts = CallerRequestFacts {
    login_required: true,
    host_allows_access_without_login: false,
    trusted_local_address: false,
    device_session: false,
    from_plugin: false,
};

const LOGIN_OFF: CallerRequestFacts = CallerRequestFacts {
    login_required: false,
    host_allows_access_without_login: true,
    trusted_local_address: false,
    device_session: false,
    from_plugin: false,
};

#[derive(Default)]
struct RecordingRevoker(std::sync::Mutex<Vec<String>>);

impl scryer_application::ConnectionRevoker for RecordingRevoker {
    fn revoke_user_connections(&self, user_id: &str) {
        self.0.lock().unwrap().push(user_id.to_string());
    }
}

async fn oauth_access_token(
    ctx: &TestContext,
    user: &scryer_domain::User,
    source: OAuthAuthorizationSource,
) -> String {
    const REDIRECT_URI: &str = "http://127.0.0.1:49152/callback";
    const CODE_VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    const CODE_CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
    let auth_session_version = ctx
        .app
        .current_actor_auth_session_version(user)
        .await
        .expect("session version");
    let issued = ctx
        .app
        .create_oauth_authorization_code(
            user,
            scryer_application::OAUTH_GENERIC_NATIVE_CLIENT_ID,
            REDIRECT_URI,
            scryer_application::OAUTH_LIBRARY_SCOPE,
            CODE_CHALLENGE,
            "S256",
            source,
            auth_session_version.as_deref(),
        )
        .await
        .expect("authorization code");
    ctx.app
        .exchange_oauth_authorization_code(
            scryer_application::OAUTH_GENERIC_NATIVE_CLIENT_ID,
            &issued.code,
            REDIRECT_URI,
            CODE_VERIFIER,
            true,
        )
        .await
        .expect("exchange authorization code")
        .access_token
}

async fn identify(
    ctx: &TestContext,
    credential: CallerCredential<'_>,
    facts: CallerRequestFacts,
) -> Option<scryer_application::IdentifiedCaller> {
    ctx.app
        .identify_caller(credential, facts)
        .await
        .expect("identify caller")
}

#[tokio::test]
async fn a_session_token_identifies_a_person() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let token = ctx.app.issue_access_token(&admin).await.unwrap();

    let caller = identify(&ctx, CallerCredential::Bearer(&token), LOGIN_REQUIRED)
        .await
        .expect("a person");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(CallerKind::Person, CallerAuthentication::SessionToken)
    );
    assert_eq!(caller.kind(), CallerKind::Person);
    assert!(
        caller
            .user
            .authorization
            .actor_capabilities
            .contains(ActorCapabilityMask::MANAGE_OWN_ACCOUNT)
    );
    assert!(caller.user.authorization.app_permissions() != AppPermissionMask::NONE);
    assert_eq!(caller.api_key_id, None);
    assert!(
        caller
            .token_claims
            .connection_ends_at()
            .is_some_and(|ends_at| ends_at > chrono::Utc::now().timestamp()),
        "a connection opened with a session ends with it"
    );
}

#[tokio::test]
async fn an_api_key_identifies_an_api_key_caller() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let created = ctx
        .app
        .create_api_key(
            &admin,
            scryer_application::CreateApiKey::with_everything_offered(
                "caller kinds",
                scryer_application::ApiKeyExpiryPreset::Never,
            ),
        )
        .await
        .unwrap();

    let caller = identify(
        &ctx,
        CallerCredential::Bearer(&created.raw_key),
        LOGIN_REQUIRED,
    )
    .await
    .expect("an API key caller");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(CallerKind::ApiKey, CallerAuthentication::ApiKey)
    );
    assert_eq!(
        caller.user.authorization.actor_capabilities,
        ActorCapabilityMask::NONE
    );
    assert_eq!(
        caller.api_key_id.as_deref(),
        Some(created.api_key.id.as_str())
    );
    assert_eq!(caller.user.id, admin.id);
}

#[tokio::test]
async fn an_oauth_access_token_identifies_an_oauth_client_without_app_permissions() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let token = oauth_access_token(&ctx, &admin, OAuthAuthorizationSource::Authenticated).await;

    let caller = identify(&ctx, CallerCredential::Bearer(&token), LOGIN_REQUIRED)
        .await
        .expect("an OAuth client");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(
            CallerKind::OAuthClient,
            CallerAuthentication::OAuthAccessToken
        )
    );
    assert!(!caller.user.caller().acts_without_login());
    assert_eq!(
        caller.user.authorization.actor_capabilities,
        ActorCapabilityMask::NONE
    );
    assert_eq!(
        caller.user.authorization.app_permissions(),
        AppPermissionMask::NONE
    );
    assert_eq!(caller.user.username, admin.username);

    let connected = ctx
        .app
        .identify_websocket_token_caller(&token, true)
        .await
        .expect("a connection while sign-in is required");
    assert!(connected.token_claims.refused_from.is_some());
    assert_eq!(connected.token_claims.connection_ends_at(), None);
}

#[tokio::test]
async fn an_oauth_client_authorized_without_login_acts_without_login() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let token = oauth_access_token(&ctx, &admin, OAuthAuthorizationSource::Authless).await;

    let caller = identify(&ctx, CallerCredential::Bearer(&token), LOGIN_OFF)
        .await
        .expect("an OAuth client while sign-in is off");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(
            CallerKind::OAuthClient,
            CallerAuthentication::OAuthAccessTokenWithoutLogin
        )
    );
    assert!(caller.user.caller().acts_without_login());
    assert_eq!(
        caller.user.authorization.actor_capabilities,
        ActorCapabilityMask::NONE
    );
    assert_eq!(
        caller.user.authorization.app_permissions(),
        AppPermissionMask::NONE
    );

    assert!(
        identify(&ctx, CallerCredential::Bearer(&token), LOGIN_REQUIRED)
            .await
            .is_none(),
        "once sign-in is required the token identifies nobody"
    );

    // A WebSocket that is sent the token answers the same.
    ctx.app
        .identify_websocket_token_caller(&token, false)
        .await
        .expect("a connection while sign-in is off");
    let refused = ctx
        .app
        .identify_websocket_token_caller(&token, true)
        .await
        .expect_err("once sign-in is required");
    assert_eq!(
        refused.reason(),
        Some(scryer_application::SecurityReason::AuthenticationSessionInvalidated.code())
    );
}

#[tokio::test]
async fn no_credential_with_sign_in_off_is_access_without_login() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    let caller = identify(&ctx, CallerCredential::None, LOGIN_OFF)
        .await
        .expect("access without login");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(
            CallerKind::AccessWithoutLogin,
            CallerAuthentication::LoginDisabled
        )
    );
    assert!(caller.user.caller().acts_without_login());
    assert_eq!(
        caller.user.authorization.actor_capabilities,
        ActorCapabilityMask::MANAGE_OWN_ACCOUNT
    );
    assert_eq!(caller.user.id, admin.id);
    assert_eq!(caller.user.username, "Anonymous");
}

#[tokio::test]
async fn no_credential_from_a_trusted_address_is_access_without_login() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    let caller = identify(
        &ctx,
        CallerCredential::None,
        CallerRequestFacts {
            trusted_local_address: true,
            ..LOGIN_REQUIRED
        },
    )
    .await
    .expect("access from a trusted address");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(
            CallerKind::AccessWithoutLogin,
            CallerAuthentication::TrustedLocalAddress
        )
    );
    assert_eq!(
        caller.user.authorization.actor_capabilities,
        ActorCapabilityMask::MANAGE_OWN_ACCOUNT
    );
    assert_eq!(
        caller.token_claims.mfa_step_up_verified_until,
        Some(i64::MAX)
    );
    assert_eq!(caller.user.id, admin.id);
}

#[tokio::test]
async fn no_credential_from_the_apps_own_screen_is_the_device_owner() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    // Sign-in is required of everyone else; the device session still admits.
    let caller = identify(
        &ctx,
        CallerCredential::None,
        CallerRequestFacts {
            device_session: true,
            ..LOGIN_REQUIRED
        },
    )
    .await
    .expect("access from the app's own screen");

    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(
            CallerKind::AccessWithoutLogin,
            CallerAuthentication::DeviceSession
        )
    );
    assert_eq!(
        caller.token_claims.mfa_step_up_verified_until,
        Some(i64::MAX)
    );
    assert_eq!(caller.user.id, admin.id);

    // Without it, the same request is nobody.
    assert!(
        identify(&ctx, CallerCredential::None, LOGIN_REQUIRED)
            .await
            .is_none()
    );
}

#[tokio::test]
async fn no_credential_otherwise_identifies_nobody() {
    let ctx = TestContext::new().await;
    ctx.app.find_or_create_default_user().await.unwrap();

    assert!(
        identify(&ctx, CallerCredential::None, LOGIN_REQUIRED)
            .await
            .is_none()
    );
    assert!(
        identify(
            &ctx,
            CallerCredential::None,
            CallerRequestFacts {
                host_allows_access_without_login: false,
                ..LOGIN_OFF
            },
        )
        .await
        .is_none(),
        "a host that may not skip sign-in identifies nobody"
    );
}

#[tokio::test]
async fn a_plugin_request_needs_a_credential_of_its_own() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();

    for facts in [
        LOGIN_OFF,
        CallerRequestFacts {
            trusted_local_address: true,
            ..LOGIN_REQUIRED
        },
        CallerRequestFacts {
            device_session: true,
            ..LOGIN_REQUIRED
        },
    ] {
        assert!(
            identify(&ctx, CallerCredential::None, facts)
                .await
                .is_some(),
            "{facts:?} lets a person in"
        );
        let from_plugin = CallerRequestFacts {
            from_plugin: true,
            ..facts
        };
        assert!(
            identify(&ctx, CallerCredential::None, from_plugin)
                .await
                .is_none(),
            "{from_plugin:?} lets nobody in"
        );
    }

    let token = ctx.app.issue_access_token(&admin).await.unwrap();
    let caller = identify(
        &ctx,
        CallerCredential::Bearer(&token),
        CallerRequestFacts {
            from_plugin: true,
            ..LOGIN_REQUIRED
        },
    )
    .await
    .expect("a credential still works");
    assert_eq!(caller.kind(), CallerKind::Person);
}

const ME_STORED: &str = r#"query {
    me { id ownAppPermissions ownLibraryPermissions { libraryId } groups { groupId group { id } } }
}"#;

/// A user with stored permissions of their own and one group, who cannot
/// manage users or permissions.
async fn member_with_stored_permissions(ctx: &TestContext) -> scryer_domain::User {
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let member = ctx
        .app
        .create_user(
            &admin,
            "stored-permissions-member".into(),
            "s3cr3t!!s3cr3t".into(),
            AppPermissionMask::MANAGE_LISTS,
            Vec::new(),
        )
        .await
        .unwrap();
    let body = schema_exec(
        ctx,
        r#"mutation { createPermissionGroup(input: {
            name: "Stored", appPermissions: [], allLibrariesPermissions: [VIEW], libraryPermissions: []
        }) { id } }"#,
        Some(admin.clone()),
    )
    .await;
    assert_no_errors(&body);
    let group_id = body["data"]["createPermissionGroup"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let body = schema_exec(
        ctx,
        &format!(
            r#"mutation {{ addPermissionGroupMembers(input: {{ groupId: "{group_id}", userIds: ["{}"] }}) {{ groupId }} }}"#,
            member.id
        ),
        Some(admin),
    )
    .await;
    assert_no_errors(&body);
    member
}

async fn me_stored(ctx: &TestContext, caller: scryer_domain::User) -> Value {
    let body = schema_exec(ctx, ME_STORED, Some(caller)).await;
    assert_no_errors(&body);
    body["data"]["me"].clone()
}

fn assert_stored_hidden(me: &Value, kind: &str) {
    assert_eq!(me["ownAppPermissions"], json!([]), "{kind}");
    assert_eq!(me["ownLibraryPermissions"], json!([]), "{kind}");
    assert_eq!(me["groups"], json!([]), "{kind}");
}

#[tokio::test]
async fn a_person_reads_their_own_stored_permissions() {
    let ctx = TestContext::new().await;
    let member = member_with_stored_permissions(&ctx).await;
    let token = ctx.app.issue_access_token(&member).await.unwrap();
    let caller = identify(&ctx, CallerCredential::Bearer(&token), LOGIN_REQUIRED)
        .await
        .unwrap();

    let me = me_stored(&ctx, caller.user).await;

    assert_eq!(me["ownAppPermissions"], json!(["MANAGE_LISTS"]));
    assert_eq!(me["groups"].as_array().map(Vec::len), Some(1));
    assert!(me["groups"][0]["group"]["id"].is_string());
}

#[tokio::test]
async fn an_api_key_does_not_read_stored_permissions() {
    let ctx = TestContext::new().await;
    let member = member_with_stored_permissions(&ctx).await;
    let token = ctx.app.issue_access_token(&member).await.unwrap();
    let person = identify(&ctx, CallerCredential::Bearer(&token), LOGIN_REQUIRED)
        .await
        .unwrap();
    let created = ctx
        .app
        .create_api_key(
            &person.user,
            scryer_application::CreateApiKey {
                label: "stored permissions".into(),
                expiry: scryer_application::ApiKeyExpiryPreset::Never,
                permissions: scryer_domain::PermissionSet {
                    app: AppPermissionMask::MANAGE_LISTS,
                    all_libraries: scryer_domain::LibraryPermissionMask::VIEW,
                    ..Default::default()
                },
                mcp_access: false,
            },
        )
        .await
        .unwrap();
    let caller = identify(
        &ctx,
        CallerCredential::Bearer(&created.raw_key),
        LOGIN_REQUIRED,
    )
    .await
    .unwrap();
    assert_eq!(caller.kind(), CallerKind::ApiKey);

    assert_stored_hidden(&me_stored(&ctx, caller.user).await, "API key");
}

#[tokio::test]
async fn an_oauth_client_does_not_read_stored_permissions() {
    let ctx = TestContext::new().await;
    let member = member_with_stored_permissions(&ctx).await;
    for (source, facts, kind) in [
        (
            OAuthAuthorizationSource::Authenticated,
            LOGIN_REQUIRED,
            "OAuth client",
        ),
        (
            OAuthAuthorizationSource::Authless,
            LOGIN_OFF,
            "OAuth client without login",
        ),
    ] {
        let token = oauth_access_token(&ctx, &member, source).await;
        let caller = identify(&ctx, CallerCredential::Bearer(&token), facts)
            .await
            .unwrap();
        assert_eq!(caller.kind(), CallerKind::OAuthClient);

        assert_stored_hidden(&me_stored(&ctx, caller.user).await, kind);
    }
}

#[tokio::test]
async fn a_device_pairs_with_the_code_on_the_screen_until_it_is_removed() {
    use scryer_application::identity::paired_devices::{
        PairedBrowser, PairedPlatform, PairingRefusal,
    };
    use scryer_application::identity::pairing::PairingOffer;

    const LAPTOP: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let screen = identify(
        &ctx,
        CallerCredential::None,
        CallerRequestFacts {
            device_session: true,
            ..LOGIN_REQUIRED
        },
    )
    .await
    .expect("the app's own screen")
    .user;

    // Nothing is on offer until the screen shows a code.
    let refused = ctx
        .app
        .redeem_device_pairing_code("234567", Some(LAPTOP))
        .await
        .expect_err("no code on offer");
    assert_eq!(refused.reason(), Some(PairingRefusal::NotOffered.code()));

    let PairingOffer::Code { code, .. } = ctx.app.show_device_pairing(&screen).unwrap() else {
        panic!("a code is on offer");
    };
    // Asking again shows the same code while it lasts.
    let PairingOffer::Code { code: again, .. } = ctx.app.show_device_pairing(&screen).unwrap()
    else {
        panic!("a code is on offer");
    };
    assert_eq!(code, again);

    // A wrong code pairs nothing. It differs from the real one in its first symbol.
    let wrong = format!(
        "{}{}",
        if code.starts_with('2') { '3' } else { '2' },
        &code[1..]
    );
    let refused = ctx
        .app
        .redeem_device_pairing_code(&wrong, Some(LAPTOP))
        .await
        .expect_err("wrong code");
    assert_eq!(refused.reason(), Some(PairingRefusal::WrongCode.code()));
    assert!(
        ctx.app
            .list_paired_devices(&screen)
            .await
            .unwrap()
            .is_empty()
    );

    // The code as a person types it: lower case, spaces, no dash.
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let paired = ctx
        .app
        .redeem_device_pairing_code(&typed, Some(LAPTOP))
        .await
        .expect("the right code pairs the device");
    assert_eq!(paired.owner.id, admin.id);
    // The reply carries what the owner may do, so the new page shows it at once.
    assert!(
        paired
            .owner
            .authorization
            .app_permissions()
            .to_permissions()
            .contains(&scryer_domain::AppPermission::ManageSystemSettings),
        "the paired owner's permissions are loaded"
    );
    assert_eq!(paired.device.browser, PairedBrowser::Safari);
    assert_eq!(paired.device.platform, PairedPlatform::MacOs);

    // A code is good once.
    let refused = ctx
        .app
        .redeem_device_pairing_code(&code, Some(LAPTOP))
        .await
        .expect_err("a used code");
    assert_eq!(refused.reason(), Some(PairingRefusal::NotOffered.code()));

    // The paired device is the owner, as a person, with nothing more to prove.
    let caller = identify(
        &ctx,
        CallerCredential::Bearer(&paired.token),
        LOGIN_REQUIRED,
    )
    .await
    .expect("the paired device");
    assert_eq!(
        caller.user.caller(),
        CallerIdentity::new(CallerKind::Person, CallerAuthentication::PairedDevice)
    );
    assert_eq!(caller.user.id, admin.id);
    assert_eq!(
        caller.token_claims.paired_device_id.as_deref(),
        Some(paired.device.id.as_str())
    );

    // It may not offer codes, list or remove devices, or swap its session.
    for refused in [
        ctx.app.show_device_pairing(&caller.user).map(|_| ()),
        ctx.app.close_device_pairing(&caller.user),
        ctx.app.list_paired_devices(&caller.user).await.map(|_| ()),
        ctx.app
            .remove_paired_device(&caller.user, &paired.device.id)
            .await
            .map(|_| ()),
    ] {
        assert_eq!(
            refused.expect_err("only the app's own screen").reason(),
            Some(PairingRefusal::OwnScreenOnly.code())
        );
    }
    let refused = ctx
        .app
        .issue_access_token(&caller.user)
        .await
        .expect_err("a paired device keeps its one session");
    assert_eq!(refused.reason(), Some(PairingRefusal::SessionFixed.code()));

    // A second device pairs with a new code.
    let PairingOffer::Code { code, .. } = ctx.app.show_device_pairing(&screen).unwrap() else {
        panic!("a new code is on offer");
    };
    let kept = ctx
        .app
        .redeem_device_pairing_code(&code, Some(LAPTOP))
        .await
        .expect("a second device pairs");

    // The screen lists them and removes the first; its session stops at once.
    let listed = ctx.app.list_paired_devices(&screen).await.unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.contains(&paired.device));
    let revoker = std::sync::Arc::new(RecordingRevoker::default());
    ctx.app.set_connection_revoker(revoker.clone());
    assert!(
        ctx.app
            .remove_paired_device(&screen, &paired.device.id)
            .await
            .unwrap()
    );
    assert_eq!(*revoker.0.lock().unwrap(), std::slice::from_ref(&admin.id));
    // Removing what is not there closes nobody's connections.
    assert!(
        !ctx.app
            .remove_paired_device(&screen, &paired.device.id)
            .await
            .unwrap()
    );
    assert_eq!(revoker.0.lock().unwrap().len(), 1);
    ctx.app
        .identify_websocket_token_caller(&kept.token, true)
        .await
        .expect("the other device connects again");
    let refused = ctx
        .app
        .identify_websocket_token_caller(&paired.token, true)
        .await
        .expect_err("a removed device");
    assert_eq!(refused.reason(), Some(PairingRefusal::Removed.code()));
    let refused = ctx
        .app
        .identify_caller(CallerCredential::Bearer(&paired.token), LOGIN_REQUIRED)
        .await
        .expect_err("a removed device");
    assert_eq!(refused.reason(), Some(PairingRefusal::Removed.code()));
}
