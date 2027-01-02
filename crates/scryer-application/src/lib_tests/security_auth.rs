use super::*;
use std::assert_matches;

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn session_duration_controls_new_tokens_for_both_persistence_modes() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let user = app
        .create_user(
            &admin,
            "session-duration-user".into(),
            "test-password-123".into(),
            Default::default(),
            vec![],
        )
        .await
        .unwrap();
    let claims = |token: &str| {
        jsonwebtoken::dangerous::insecure_decode::<JwtClaims>(token)
            .unwrap()
            .claims
    };
    let original = app.issue_access_token(&user).await.unwrap();
    let original_claims = claims(&original);
    assert_eq!(original_claims.exp - original_claims.iat, 3 * 86_400);
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::SESSION_DURATION_DAYS_KEY,
            "14",
        )
        .await;
    for persistent in [false, true] {
        let token = app
            .issue_access_token_with_mfa_and_persistence(&user, None, None, persistent)
            .await
            .unwrap();
        let decoded = claims(&token);
        assert_eq!(decoded.exp - decoded.iat, 14 * 86_400);
        assert_eq!(decoded.persist_session, persistent);
        app.authenticate_token(&token).await.unwrap();
    }
    app.authenticate_token(&original)
        .await
        .expect("saved duration does not invalidate existing tokens");
    assert_eq!(claims(&original).exp, original_claims.exp);
    assert_eq!(app.mfa_enrollment_token_lifetime(), 10 * 60);
}

#[cfg_attr(unit_test_group = "6", test)]
fn hash_and_validate_password_round_trip() {
    let (app, _user) = bootstrap();
    let hashed = app
        .hash_password("P@ssw0rd")
        .expect("hash should be generated");
    assert!(app.validate_password_hash(&hashed).is_ok());
    assert!(
        app.validate_password("P@ssw0rd", &hashed)
            .expect("hash should be valid")
    );
    assert!(
        !app.validate_password("wrong", &hashed)
            .expect("hash should validate")
    );
}

#[cfg_attr(unit_test_group = "6", test)]
fn hash_version_is_explicit() {
    let (app, _user) = bootstrap();

    assert!(app.hash_password("abc").expect("hash").starts_with("v2$"));
}

#[cfg_attr(unit_test_group = "6", test)]
fn v1_password_hashes_are_rejected() {
    let (app, _user) = bootstrap();
    // The legacy `v1$<salt>$<sha256(salt+password)>` form is retired. Migration
    // 0191 clears surviving rows; anything still presenting one fails closed.
    let salt = "abcdef0123456789abcdef0123456789";
    let v1_hash =
        format!("v1${salt}$0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef");
    assert!(app.validate_password_hash(&v1_hash).is_err());
    assert!(app.validate_password("legacy-pass", &v1_hash).is_err());
}

#[cfg_attr(unit_test_group = "6", test)]
fn login_failure_delay_targets_stay_in_configured_ranges() {
    assert_eq!(
        AppUseCase::login_failure_delay_target_for_random(
            LoginFailureTimingClass::PasswordBackedLocal,
            0,
        ),
        Duration::from_millis(400),
    );
    assert_eq!(
        AppUseCase::login_failure_delay_target_for_random(
            LoginFailureTimingClass::PasswordBackedLocal,
            300,
        ),
        Duration::from_millis(700),
    );
    assert_eq!(
        AppUseCase::login_failure_delay_target_for_random(LoginFailureTimingClass::FastMasked, 0,),
        Duration::from_millis(400),
    );
    assert_eq!(
        AppUseCase::login_failure_delay_target_for_random(LoginFailureTimingClass::FastMasked, 300,),
        Duration::from_millis(700),
    );
}

#[cfg_attr(unit_test_group = "6", test)]
fn login_failure_delay_ranges_match_and_do_not_go_negative() {
    assert_eq!(
        AppUseCase::login_failure_delay_target_for_random(
            LoginFailureTimingClass::PasswordBackedLocal,
            123,
        ),
        AppUseCase::login_failure_delay_target_for_random(LoginFailureTimingClass::FastMasked, 123),
    );
    assert_eq!(
        AppUseCase::login_failure_remaining_delay_for_elapsed(
            LoginFailureTimingClass::FastMasked,
            300,
            Duration::from_millis(900),
        ),
        None,
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn empty_local_login_inputs_use_masked_failure_delay() {
    let (app, _) = bootstrap();
    let started = std::time::Instant::now();

    let result = app.authenticate_credentials("", "s3cr3t!!").await;

    assert!(result.is_err());
    assert!(
        started.elapsed() >= Duration::from_millis(400),
        "empty credential failure returned before the masked delay band"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn existing_short_password_remains_valid_after_minimum_is_raised() {
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let short_password = "short7!";
    let user = User {
        id: "existing-short-password-user".to_string(),
        username: "existing_short_password".to_string(),
        password_hash: Some(
            app.hash_password(short_password)
                .expect("hash short password"),
        ),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .expect("create short-password user");

    app.update_security_settings(
        &admin,
        UpdateSecuritySettings {
            session_duration_days: None,
            form_login_enabled: false,
            password_min_length: 12,
            skip_login_for_local_ips: false,
            api_keys_restrict_to_system_settings_users: Some(false),
            mcp_enabled: None,
            mfa_require_config_step_up: false,
            mfa_require_password_login: false,
            totp_require_jellyfin_login: false,
            totp_require_emby_login: Some(false),
            local_trust_allowed_hosts: None,
            restrict_local_trust_to_trusted_proxies: None,
            request_host: None,
        },
    )
    .await
    .expect("raise password minimum");

    let refusal = app
        .validate_new_local_password("too-short")
        .await
        .unwrap_err();
    let AppError::ValidationRefused { reason, facts, .. } = refusal else {
        panic!("expected password refusal facts");
    };
    assert_eq!(
        crate::SecurityReason::parse(reason),
        Some(crate::SecurityReason::PasswordOutOfRange)
    );
    assert_eq!(facts, vec![crate::RefusalFact::new("minLength", "12")]);
    app.validate_new_local_password(&"x".repeat(11))
        .await
        .unwrap_err();
    app.validate_new_local_password(&"x".repeat(12))
        .await
        .unwrap();

    let authenticated = app
        .authenticate_credentials("existing_short_password", short_password)
        .await
        .expect("authenticate existing short password");
    assert_eq!(authenticated.id, user.id);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn security_settings_read_legacy_totp_mfa_keys_when_new_keys_are_unset() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let settings_handle = settings.clone();
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::LEGACY_TOTP_REQUIRE_CONFIG_STEP_UP_KEY,
            "true",
        )
        .await;
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::LEGACY_TOTP_REQUIRE_PASSWORD_LOGIN_KEY,
            "true",
        )
        .await;
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );

    let loaded = app
        .security_settings()
        .await
        .expect("load security settings");

    assert!(loaded.mfa_require_config_step_up);
    assert!(loaded.mfa_require_password_login);
    assert_eq!(
        settings_handle
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                settings::keys::MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            )
            .await
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        settings_handle
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                settings::keys::MFA_REQUIRE_PASSWORD_LOGIN_KEY,
            )
            .await
            .as_deref(),
        Some("true")
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn emby_totp_requirement_round_trips_through_settings_values() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let settings_handle = settings.clone();
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );

    app.update_security_settings(
        &admin,
        UpdateSecuritySettings {
            session_duration_days: None,
            form_login_enabled: false,
            password_min_length: 8,
            skip_login_for_local_ips: false,
            api_keys_restrict_to_system_settings_users: Some(false),
            mcp_enabled: None,
            mfa_require_config_step_up: false,
            mfa_require_password_login: false,
            totp_require_jellyfin_login: false,
            totp_require_emby_login: Some(true),
            local_trust_allowed_hosts: None,
            restrict_local_trust_to_trusted_proxies: None,
            request_host: None,
        },
    )
    .await
    .expect("save Emby TOTP setting");

    assert_eq!(
        settings_handle
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                settings::keys::TOTP_REQUIRE_EMBY_LOGIN_KEY,
            )
            .await
            .as_deref(),
        Some("true")
    );
    assert!(
        app.security_settings()
            .await
            .expect("reload security settings")
            .totp_require_emby_login
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn security_settings_do_not_overwrite_new_mfa_keys_with_legacy_values() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let settings_handle = settings.clone();
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            "false",
        )
        .await;
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::LEGACY_TOTP_REQUIRE_CONFIG_STEP_UP_KEY,
            "true",
        )
        .await;
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::MFA_REQUIRE_PASSWORD_LOGIN_KEY,
            "false",
        )
        .await;
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            settings::keys::LEGACY_TOTP_REQUIRE_PASSWORD_LOGIN_KEY,
            "true",
        )
        .await;
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );

    let loaded = app
        .security_settings()
        .await
        .expect("load security settings");

    assert!(!loaded.mfa_require_config_step_up);
    assert!(!loaded.mfa_require_password_login);
    assert_eq!(
        settings_handle
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                settings::keys::MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            )
            .await
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        settings_handle
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                settings::keys::MFA_REQUIRE_PASSWORD_LOGIN_KEY,
            )
            .await
            .as_deref(),
        Some("false")
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn local_password_login_requires_exact_spacing() {
    let (app, _) = bootstrap();
    let password = "  exact-pass  ";
    let user = User {
        id: "exact-spacing-login-user".to_string(),
        username: "exact_spacing_login".to_string(),
        password_hash: Some(app.hash_password(password).expect("hash spaced password")),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .expect("create spaced-password user");

    let authenticated = app
        .authenticate_credentials("exact_spacing_login", password)
        .await
        .expect("exact password should authenticate");
    assert_eq!(authenticated.id, user.id);

    let trimmed = app
        .authenticate_credentials("exact_spacing_login", password.trim())
        .await;
    assert!(trimmed.is_err(), "trimmed password must be rejected");
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn change_own_password_requires_exact_current_password_spacing() {
    let (app, _) = bootstrap();
    let old_password = "  old-pass  ";
    let user = User {
        id: "exact-current-password-user".to_string(),
        username: "exact_current_password".to_string(),
        password_hash: Some(app.hash_password(old_password).expect("hash old password")),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    let user = app
        .services
        .identity
        .users
        .create(user, Default::default())
        .await
        .expect("create exact-current-password user");

    let trimmed_current = app
        .change_own_password(
            &user,
            "new-pass-1".to_string(),
            old_password.trim().to_string(),
        )
        .await;
    assert!(
        trimmed_current.is_err(),
        "trimmed current password must be rejected"
    );

    let changed = app
        .change_own_password(&user, "new-pass-1".to_string(), old_password.to_string())
        .await
        .expect("exact current password should succeed");
    assert!(
        app.validate_password(
            "new-pass-1",
            changed.password_hash.as_deref().expect("new password hash")
        )
        .expect("new password should validate")
    );
}

// ── password edge cases ───────────────────────────────────────────────────

#[cfg_attr(unit_test_group = "6", test)]
fn hash_password_empty_returns_error() {
    let (app, _) = bootstrap();
    assert!(app.hash_password("").is_err());
}

#[cfg_attr(unit_test_group = "6", test)]
fn hash_password_preserves_password_spacing() {
    let (app, _) = bootstrap();
    let password = "  P@ssw0rd  ";
    let hash = app.hash_password(password).expect("hash password");

    assert!(
        app.validate_password(password, &hash)
            .expect("exact password should validate")
    );
    assert!(
        !app.validate_password(password.trim(), &hash)
            .expect("trimmed password should be rejected")
    );
}

#[cfg_attr(unit_test_group = "6", test)]
fn validate_password_v1_malformed_no_salt_separator() {
    let (app, _) = bootstrap();
    // Only "v1" prefix, no $ after it
    let bad_hash = "v1nope";
    assert!(app.validate_password_hash(bad_hash).is_err());
    let result = app.validate_password("anything", bad_hash);
    assert!(
        result.is_err(),
        "malformed v1 hash (no $) should return Err"
    );
}

#[cfg_attr(unit_test_group = "6", test)]
fn validate_password_v1_malformed_no_hash_component() {
    let (app, _) = bootstrap();
    // Has v1$salt but no third segment
    let bad_hash = "v1$somesalt";
    assert!(app.validate_password_hash(bad_hash).is_err());
    let result = app.validate_password("anything", bad_hash);
    assert!(
        result.is_err(),
        "malformed v1 hash (no hash segment) should return Err"
    );
}

#[cfg_attr(unit_test_group = "6", test)]
fn validate_password_unknown_version_returns_error() {
    let (app, _) = bootstrap();
    assert!(app.validate_password_hash("v99$somehash").is_err());
    let result = app.validate_password("pass", "v99$somehash");
    assert!(result.is_err(), "unknown hash version should return Err");
}

// ── JWT round-trip ────────────────────────────────────────────────────────

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn issue_and_authenticate_token_round_trips() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-1".to_string(),
        username: "jwt_user".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    let token = app.issue_access_token(&user).await.expect("issue token");
    let decoded = app
        .authenticate_token(&token)
        .await
        .expect("authenticate token");
    assert_eq!(decoded.id, user.id);
    assert_eq!(decoded.username, user.username);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn token_signed_without_auth_session_version_authenticates() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-no-session-version".to_string(),
        username: "jwt_no_session_version".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec![],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: None,
        oauth_grant_id: None,
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("encode token");

    let decoded = app
        .authenticate_token(&token)
        .await
        .expect("token without auth session version should authenticate");
    assert_eq!(decoded.id, user.id);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn token_forged_with_the_credential_salt_is_rejected() {
    let (app, _) = bootstrap();
    assert_ne!(app.auth.jwt_signing_salt, app.auth.session_signing_salt);
    let user = User {
        id: "user-jwt-credential-salt".to_string(),
        username: "jwt_credential_salt".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec![],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: None,
        oauth_grant_id: None,
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let encode_with = |salt: &str| {
        let signing_key = test_derive_jwt_key(salt, TEST_PASSWORD_HASH);
        jsonwebtoken::encode(
            &header,
            &claims,
            &jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key"),
        )
        .expect("encode token")
    };

    // The derivation every session used before sessions got their own salt:
    // the credential salt, which can be the registration secret in the binary.
    let forged = encode_with(&app.auth.jwt_signing_salt);
    assert!(app.authenticate_token(&forged).await.is_err());

    let genuine = encode_with(&app.auth.session_signing_salt);
    let decoded = app
        .authenticate_token(&genuine)
        .await
        .expect("token signed with the session salt authenticates");
    assert_eq!(decoded.id, user.id);
}

#[cfg_attr(unit_test_group = "6", test)]
fn session_signing_salt_follows_explicit_secret_or_master_key() {
    let master_key = base64_simd::STANDARD.encode_to_string([7u8; 32]);
    let other_master_key = base64_simd::STANDARD.encode_to_string([8u8; 32]);

    assert_eq!(
        JwtAuthConfig::select_session_signing_salt(Some("explicit-secret"), &master_key).unwrap(),
        "explicit-secret"
    );
    assert_eq!(
        JwtAuthConfig::select_session_signing_salt(Some("explicit-secret"), &other_master_key)
            .unwrap(),
        "explicit-secret"
    );

    let derived = JwtAuthConfig::select_session_signing_salt(None, &master_key).unwrap();
    // A fixed vector: any change to the derivation signs every session out.
    assert_eq!(derived, "lsTTNZ4b9f73kFiYVw_htSr8fs3Wtou40UbN2DfYSaM");
    assert_ne!(
        derived,
        JwtAuthConfig::derive_session_signing_salt(&other_master_key).unwrap()
    );
    assert_ne!(derived, master_key);
    assert!(JwtAuthConfig::derive_session_signing_salt("not base64!").is_err());
    assert!(
        JwtAuthConfig::derive_session_signing_salt(
            &base64_simd::STANDARD.encode_to_string([7u8; 16])
        )
        .is_err()
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn issue_mfa_enrollment_token_sets_enrollment_scope() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-mfa-enroll".to_string(),
        username: "jwt_mfa_enroll".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();

    let token = app
        .issue_mfa_enrollment_token(&user, false, false, None)
        .await
        .expect("issue enrollment token");
    let (decoded, claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("authenticate enrollment token");

    assert_eq!(decoded.id, user.id);
    assert_eq!(claims.session_scope, JwtSessionScope::MfaEnrollment);
    assert_eq!(claims.mfa_verified_until, None);
    assert_eq!(claims.mfa_step_up_verified_until, None);
    assert!(!claims.persist_session);

    let persistent_token = app
        .issue_mfa_enrollment_token(&user, true, false, None)
        .await
        .expect("issue persistent enrollment token");
    let (_, persistent_claims) = app
        .authenticate_token_with_claims(&persistent_token)
        .await
        .expect("authenticate persistent enrollment token");
    assert!(persistent_claims.persist_session);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn login_mfa_claim_does_not_imply_step_up_claim() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-login-mfa".to_string(),
        username: "jwt_login_mfa".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();

    let login_mfa_until = app.mfa_freshness_verified_until();
    let token = app
        .issue_access_token_with_mfa(&user, Some(login_mfa_until), None)
        .await
        .expect("issue login MFA token");
    let (_, claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("authenticate login MFA token");

    assert_eq!(claims.mfa_verified_until, Some(login_mfa_until.timestamp()));
    assert_eq!(claims.mfa_step_up_verified_until, None);

    let step_up_until = app.mfa_freshness_verified_until();
    let token = app
        .issue_access_token_with_mfa(&user, Some(login_mfa_until), Some(step_up_until))
        .await
        .expect("issue step-up MFA token");
    let (_, claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("authenticate step-up MFA token");

    assert_eq!(claims.mfa_verified_until, Some(login_mfa_until.timestamp()));
    assert_eq!(
        claims.mfa_step_up_verified_until,
        Some(step_up_until.timestamp())
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn legacy_token_without_scope_claim_defaults_to_full_scope() {
    #[derive(serde::Serialize)]
    struct LegacyJwtClaims {
        sub: String,
        exp: i64,
        iat: i64,
        iss: String,
        username: String,
        #[serde(rename = "appPermissions")]
        app_permissions: Vec<String>,
        #[serde(rename = "libraryPermissions")]
        library_permissions: Vec<serde_json::Value>,
        #[serde(rename = "mfaVerifiedUntil")]
        mfa_verified_until: Option<i64>,
    }

    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-legacy-scope".to_string(),
        username: "jwt_legacy_scope".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    let claims = LegacyJwtClaims {
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec![],
        library_permissions: vec![],
        mfa_verified_until: None,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("encode legacy token");

    let (decoded, token_claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("legacy token should authenticate");

    assert_eq!(decoded.id, user.id);
    assert_eq!(token_claims.session_scope, JwtSessionScope::Full);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn issued_tokens_carry_no_permission_claims() {
    let (app, admin) = bootstrap();
    let user = create_user_with_permissions(
        &app,
        &admin,
        "permission_claims_user",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
            TestPermissionPreset::UserManagement,
        ],
    )
    .await
    .expect("create user");
    let token = app.issue_access_token(&user).await.expect("issue token");
    let decoded = jsonwebtoken::dangerous::insecure_decode::<serde_json::Value>(&token)
        .expect("token should decode");
    let claims = decoded.claims.as_object().expect("claims are an object");
    assert!(!claims.contains_key("appPermissions"));
    assert!(!claims.contains_key("libraryPermissions"));

    // The permissions come from the account on every request instead.
    let authenticated = app.authenticate_token(&token).await.expect("authenticate");
    let authorization = app
        .load_user_authorization(&authenticated)
        .await
        .expect("load authorization");
    assert!(authorization.has_app_permission(scryer_domain::AppPermission::ManageUsers));
    assert!(
        authorization.has_any_library_permission(scryer_domain::LibraryPermission::ManageTitles)
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn oauth_access_token_omits_app_permissions_and_actor_capabilities() {
    let (app, admin) = bootstrap();
    let user = create_user_with_permissions(
        &app,
        &admin,
        "oauth_admin_claims",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
            TestPermissionPreset::UserManagement,
            TestPermissionPreset::ConfigManagement,
        ],
    )
    .await
    .expect("create user");

    let token = app
        .issue_oauth_access_token(&user, "generic-native", "grant-oauth-admin-claims")
        .await
        .expect("issue OAuth access token");
    let decoded =
        jsonwebtoken::dangerous::insecure_decode::<JwtClaims>(&token).expect("token should decode");

    assert!(decoded.claims.app_permissions.is_empty());
    assert!(decoded.claims.actor_capabilities.is_empty());
    assert_eq!(
        decoded.claims.oauth_client_id.as_deref(),
        Some("generic-native")
    );
    assert_eq!(
        decoded.claims.oauth_grant_id.as_deref(),
        Some("grant-oauth-admin-claims")
    );
    assert_eq!(
        decoded.claims.oauth_authorization_source,
        crate::OAuthAuthorizationSource::Authenticated
    );

    let (_, token_claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("authenticate OAuth token");
    assert!(token_claims.is_oauth_access_token());
    assert_eq!(
        token_claims.oauth_authorization_source,
        crate::OAuthAuthorizationSource::Authenticated
    );
    assert!(token_claims.actor_capabilities.is_empty());
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn authless_oauth_access_token_carries_authless_source_without_app_permissions() {
    let (app, admin) = bootstrap();
    let user = create_user_with_permissions(
        &app,
        &admin,
        "authless_oauth_claims",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
            TestPermissionPreset::UserManagement,
            TestPermissionPreset::ConfigManagement,
        ],
    )
    .await
    .expect("create user");

    let token = app
        .issue_oauth_access_token_with_source(
            &user,
            "generic-native",
            "grant-authless-claims",
            crate::OAuthAuthorizationSource::Authless,
        )
        .await
        .expect("issue authless OAuth access token");
    let decoded =
        jsonwebtoken::dangerous::insecure_decode::<JwtClaims>(&token).expect("token should decode");

    assert!(decoded.claims.app_permissions.is_empty());
    assert!(decoded.claims.actor_capabilities.is_empty());
    assert_eq!(
        decoded.claims.oauth_authorization_source,
        crate::OAuthAuthorizationSource::Authless
    );

    let (_, token_claims) = app
        .authenticate_token_with_claims(&token)
        .await
        .expect("authenticate authless OAuth token");
    assert!(token_claims.is_oauth_access_token());
    assert_eq!(
        token_claims.oauth_authorization_source,
        crate::OAuthAuthorizationSource::Authless
    );
    assert!(token_claims.actor_capabilities.is_empty());
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn oauth_redirect_validation_and_code_exchange_reject_fragments() {
    let (app, _) = bootstrap();
    let redirect_uri = "http://127.0.0.1:49152/callback";
    let fragment_redirect_uri = "http://127.0.0.1:49152/callback#token";
    let verifier = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._~abcdef";

    app.validate_oauth_redirect_uri(OAUTH_GENERIC_NATIVE_CLIENT_ID, redirect_uri)
        .await
        .expect("fragment-free redirect should remain valid");
    match app
        .validate_oauth_redirect_uri(OAUTH_GENERIC_NATIVE_CLIENT_ID, fragment_redirect_uri)
        .await
        .expect_err("fragment-bearing redirect should be rejected")
    {
        AppError::ValidationRefused { reason, .. } => {
            assert_eq!(
                crate::OAuthReason::parse(reason),
                Some(crate::OAuthReason::RedirectUriFragmentForbidden)
            );
        }
        other => panic!("expected redirect_uri validation error, got {other}"),
    }

    match app
        .exchange_oauth_authorization_code(
            OAUTH_GENERIC_NATIVE_CLIENT_ID,
            "scryer_oac_test.invalid",
            fragment_redirect_uri,
            verifier,
            true,
        )
        .await
        .expect_err("fragment-bearing token redirect should be rejected")
    {
        AppError::ValidationRefused { reason, .. } => {
            assert_eq!(
                crate::OAuthReason::parse(reason),
                Some(crate::OAuthReason::RedirectUriFragmentForbidden)
            );
        }
        other => panic!("expected token redirect_uri validation error, got {other}"),
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn oauth_token_with_app_permissions_is_rejected_during_authentication() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-oauth-app-permission-claim".to_string(),
        username: "oauth_app_permission_claim".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");
    app.ensure_jwt_signing_keys_loaded()
        .await
        .expect("seed signing key cache");

    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec!["manageSystemSettings".to_string()],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: Some("generic-native".to_string()),
        oauth_grant_id: Some("grant-with-app-permission".to_string()),
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("encode token");

    let error = app
        .authenticate_token_with_claims(&token)
        .await
        .expect_err("OAuth token with app permissions should be rejected");
    match error {
        AppError::UnauthorizedReason { reason, .. } => {
            assert_eq!(
                crate::SecurityReason::parse(reason),
                Some(crate::SecurityReason::OauthTokensCannotCarryAppPermissions)
            );
        }
        other => panic!("expected OAuth app-permission rejection, got {other}"),
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn oauth_token_with_actor_capabilities_is_rejected_during_authentication() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-oauth-actor-capability-claim".to_string(),
        username: "oauth_actor_capability_claim".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");
    app.ensure_jwt_signing_keys_loaded()
        .await
        .expect("seed signing key cache");

    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec![],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec!["manageOwnAccount".to_string()],
        oauth_client_id: Some("generic-native".to_string()),
        oauth_grant_id: Some("grant-with-actor-capability".to_string()),
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("encode token");

    let error = app
        .authenticate_token_with_claims(&token)
        .await
        .expect_err("OAuth token with actor capabilities should be rejected");
    match error {
        AppError::UnauthorizedReason { reason, .. } => {
            assert_eq!(
                crate::SecurityReason::parse(reason),
                Some(crate::SecurityReason::OauthTokensCannotCarryActorCapabilities)
            );
        }
        other => panic!("expected OAuth actor-capability rejection, got {other}"),
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_resolves_password_without_exposing_it() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_user",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: Some("indexer-1".to_string()),
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: Some(" release-password ".to_string()),
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-1",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    let payload = token.split('.').nth(1).expect("jwt payload segment");
    let payload_json = String::from_utf8(
        base64_simd::URL_SAFE_NO_PAD
            .decode_to_vec(payload)
            .expect("jwt payload should decode"),
    )
    .expect("jwt payload should be utf-8");
    assert!(
        !payload_json.contains("release-password"),
        "candidate token payload must not contain archive password: {payload_json}"
    );
    let claims = jsonwebtoken::dangerous::insecure_decode::<ReleaseCandidateTokenClaims>(&token)
        .expect("candidate token should decode")
        .claims;
    assert_eq!(claims.indexer_id.as_deref(), Some("indexer-1"));
    assert!(claims.password_ref.is_some());
    let decoded = app
        .verify_release_candidate_token(
            &authenticated_user,
            "title-1",
            &SubmissionScope::Title,
            &token,
        )
        .await
        .expect("candidate token should verify");

    assert_eq!(decoded.indexer_id, selection.indexer_id);
    assert_eq!(decoded.source_hint, selection.source_hint);
    assert_eq!(decoded.source_kind, selection.source_kind);
    assert_eq!(decoded.source_title, selection.source_title);
    // Passwords are literal secrets: surrounding whitespace is part of them.
    assert_eq!(
        decoded.source_password.as_deref(),
        Some(" release-password ")
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_rejects_missing_password_ticket() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_missing_ticket_user",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: Some("release-password".to_string()),
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-missing-ticket",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    app.runtime
        .acquisition
        .release_candidate_passwords
        .lock()
        .expect("ticket store")
        .clear();

    let error = app
        .verify_release_candidate_token(
            &authenticated_user,
            "title-missing-ticket",
            &SubmissionScope::Title,
            &token,
        )
        .await
        .expect_err("missing password ticket should reject token");
    assert!(
        error
            .to_string()
            .contains("release candidate expired; search again"),
        "unexpected error: {error}"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_keeps_flag_like_passwords_behind_a_ticket() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_placeholder_password_user",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: Some("protected".to_string()),
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-placeholder-password",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    let claims = jsonwebtoken::dangerous::insecure_decode::<ReleaseCandidateTokenClaims>(&token)
        .expect("candidate token should decode")
        .claims;
    // Provider marker fields are classified by the indexer adapter; a value
    // that reaches the token issuer is a literal password and stays behind a
    // server-side ticket like any other.
    assert!(claims.password_ref.is_some());
    let decoded = app
        .verify_release_candidate_token(
            &authenticated_user,
            "title-placeholder-password",
            &SubmissionScope::Title,
            &token,
        )
        .await
        .expect("candidate token should verify");
    assert_eq!(decoded.source_password.as_deref(), Some("protected"));
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_round_trips_episode_set_scope() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_episode_set_user",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::TitleManagement,
        ],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/range-pack.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.S01E01-E03.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };
    let scope = SubmissionScope::EpisodeSet {
        episode_ids: vec![
            "episode-1".to_string(),
            "episode-2".to_string(),
            "episode-3".to_string(),
        ],
    };

    let token = app
        .issue_release_candidate_token(&authenticated_user, "title-1", &scope, &selection)
        .await
        .expect("candidate token should issue");
    let (decoded, signed_scope) = app
        .verify_release_candidate_token_for_signed_scope(&authenticated_user, "title-1", &token)
        .await
        .expect("candidate token should verify");

    assert_eq!(decoded.source_hint, selection.source_hint);
    assert_eq!(signed_scope, scope);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_carries_size_and_seeder_count_to_redemption() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_seeders_user",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    // No indexer id, so admission accepts regardless; this is about the count
    // surviving the round trip rather than about the verdict.
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("magnet:?xt=urn:btih:abc".to_string()),
        source_kind: Some(DownloadSourceKind::MagnetUri),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
        size_bytes: Some(1_234_567_890),
        seeders: Some(42),
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-seeders",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    let (decoded, _) = app
        .verify_release_candidate_token_for_signed_scope(
            &authenticated_user,
            "title-seeders",
            &token,
        )
        .await
        .expect("candidate token should verify");

    assert_eq!(
        decoded.seeders,
        Some(42),
        "redemption must be able to re-judge admission from the token alone"
    );
    assert_eq!(decoded.size_bytes, Some(1_234_567_890));
    assert_eq!(
        decoded.info_hash_hint.as_deref(),
        Some("abcdef0123456789abcdef0123456789abcdef01")
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_token_minted_before_this_feature_still_redeems() {
    // The legacy-token grace: claims without a `seeders` field deserialize as
    // unknown, and unknown is eligible. A candidate whose count was known to be
    // zero therefore slips through for the remainder of its short TTL. That is
    // a deliberate, bounded migration window — not the same thing as an indexer
    // that genuinely reports nothing.
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_legacy_token_user",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("magnet:?xt=urn:btih:def".to_string()),
        source_kind: Some(DownloadSourceKind::MagnetUri),
        source_title: Some("Example.Legacy.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-legacy",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    let (decoded, _) = app
        .verify_release_candidate_token_for_signed_scope(
            &authenticated_user,
            "title-legacy",
            &token,
        )
        .await
        .expect("a token without a seeder count must still redeem");

    assert_eq!(decoded.seeders, None);
    assert_eq!(decoded.info_hash_hint, None);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_rejects_tampering() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_user_2",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-2",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");
    let tampered = format!("{token}x");

    assert!(
        app.verify_release_candidate_token(
            &authenticated_user,
            "title-2",
            &SubmissionScope::Title,
            &tampered,
        )
        .await
        .is_err(),
        "tampered token should be rejected"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_rejects_actor_title_and_scope_mismatch() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_user_3",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let (_other_created, other_authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "release_user_4",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };

    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-3",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");

    assert!(
        app.verify_release_candidate_token(
            &other_authenticated_user,
            "title-3",
            &SubmissionScope::Title,
            &token,
        )
        .await
        .is_err(),
        "actor mismatch should be rejected"
    );
    assert!(
        app.verify_release_candidate_token(
            &authenticated_user,
            "other-title",
            &SubmissionScope::Title,
            &token,
        )
        .await
        .is_err(),
        "title mismatch should be rejected"
    );
    assert!(
        app.verify_release_candidate_token(
            &authenticated_user,
            "title-3",
            &SubmissionScope::Episode {
                episode_id: "episode-1".to_string(),
            },
            &token,
        )
        .await
        .is_err(),
        "scope mismatch should be rejected"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_is_invalidated_by_password_rotation() {
    let (app, admin) = bootstrap();
    let (created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "candidate_pw_rotate",
        "before-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };
    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-password-rotate",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");

    app.set_user_password(&admin, &created.id, "after-pass".to_string())
        .await
        .expect("rotate password");

    let result = app
        .verify_release_candidate_token(
            &authenticated_user,
            "title-password-rotate",
            &SubmissionScope::Title,
            &token,
        )
        .await;
    assert!(
        result.is_err(),
        "candidate token should be rejected after password rotation"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn release_candidate_token_survives_a_permission_change() {
    let (app, admin) = bootstrap();
    let (created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "candidate_permission_rotate",
        "same-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;
    let selection = QueuedReleaseSelection {
        indexer_id: None,
        source_hint: Some("https://example.invalid/download.nzb".to_string()),
        source_kind: Some(DownloadSourceKind::NzbUrl),
        source_title: Some("Example.Release.1080p.WEB-DL".to_string()),
        source_password: None,
        info_hash_hint: None,
        size_bytes: None,
        seeders: None,
    };
    let token = app
        .issue_release_candidate_token(
            &authenticated_user,
            "title-permission-rotate",
            &SubmissionScope::Title,
            &selection,
        )
        .await
        .expect("candidate token should issue");

    let grants = test_library_grants_from_presets(&[
        TestPermissionPreset::CatalogView,
        TestPermissionPreset::TitleManagement,
    ]);
    app.set_user_library_permissions(&admin, &created.id, grants)
        .await
        .expect("update permissions");

    let result = app
        .verify_release_candidate_token(
            &authenticated_user,
            "title-permission-rotate",
            &SubmissionScope::Title,
            &token,
        )
        .await;
    // Using the candidate checks the library permission live; the token
    // itself stays valid while the session does.
    assert!(
        result.is_ok(),
        "candidate token should survive a permission change: {result:?}"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn backup_download_token_round_trips() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "backup_download_user",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let ticket = app
        .issue_backup_download_token(&authenticated_user, "backup_20260515_abcd1234.tar.zst")
        .await
        .expect("backup download token should issue");

    app.verify_backup_download_token(
        &authenticated_user,
        "backup_20260515_abcd1234.tar.zst",
        &ticket.token,
    )
    .await
    .expect("backup download token should verify");
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn backup_download_token_rejects_tampering_and_filename_mismatch() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "backup_download_user_2",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let ticket = app
        .issue_backup_download_token(&authenticated_user, "backup_20260515_abcd1234.tar.zst")
        .await
        .expect("backup download token should issue");

    assert!(
        app.verify_backup_download_token(
            &authenticated_user,
            "backup_20260515_different.tar.zst",
            &ticket.token,
        )
        .await
        .is_err(),
        "filename mismatch should be rejected"
    );

    let tampered = format!("{}x", ticket.token);
    assert!(
        app.verify_backup_download_token(
            &authenticated_user,
            "backup_20260515_abcd1234.tar.zst",
            &tampered,
        )
        .await
        .is_err(),
        "tampered token should be rejected"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn backup_download_token_rejects_wrong_kind_and_expired_claims() {
    let (app, admin) = bootstrap();
    let (_created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "backup_download_user_3",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let signing_key = app
        .backup_download_signing_key_for_actor(&authenticated_user)
        .await
        .expect("signing key should resolve");
    let now = Utc::now();
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);

    let wrong_kind = crate::types::BackupDownloadTokenClaims {
        sub: authenticated_user.id.clone(),
        exp: (now + chrono::Duration::minutes(5)).timestamp(),
        iat: now.timestamp(),
        iss: app.auth.issuer.clone(),
        kind: "wrong_backup_kind".to_string(),
        filename: "backup_20260515_abcd1234.tar.zst".to_string(),
    };
    let wrong_kind_token =
        jsonwebtoken::encode(&header, &wrong_kind, &key).expect("wrong kind token should encode");
    assert!(
        app.verify_backup_download_token(
            &authenticated_user,
            "backup_20260515_abcd1234.tar.zst",
            &wrong_kind_token,
        )
        .await
        .is_err(),
        "wrong kind token should be rejected"
    );

    let expired = crate::types::BackupDownloadTokenClaims {
        sub: authenticated_user.id.clone(),
        exp: (now - chrono::Duration::minutes(5)).timestamp(),
        iat: (now - chrono::Duration::minutes(10)).timestamp(),
        iss: app.auth.issuer.clone(),
        kind: "backup_download_v1".to_string(),
        filename: "backup_20260515_abcd1234.tar.zst".to_string(),
    };
    let expired_token =
        jsonwebtoken::encode(&header, &expired, &key).expect("expired token should encode");
    assert!(
        app.verify_backup_download_token(
            &authenticated_user,
            "backup_20260515_abcd1234.tar.zst",
            &expired_token,
        )
        .await
        .is_err(),
        "expired token should be rejected"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn backup_download_token_survives_a_permission_change() {
    let (app, admin) = bootstrap();
    let (created, authenticated_user) = create_authenticated_user(
        &app,
        &admin,
        "backup_download_permission_rotate",
        "same-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await;

    let ticket = app
        .issue_backup_download_token(
            &authenticated_user,
            "backup_20260515_permission_rotate.tar.zst",
        )
        .await
        .expect("backup download token should issue");

    let grants = test_library_grants_from_presets(&[
        TestPermissionPreset::CatalogView,
        TestPermissionPreset::TitleManagement,
    ]);
    app.set_user_library_permissions(&admin, &created.id, grants)
        .await
        .expect("update permissions");

    let result = app
        .verify_backup_download_token(
            &authenticated_user,
            "backup_20260515_permission_rotate.tar.zst",
            &ticket.token,
        )
        .await;
    // Downloading checks Manage System Settings live; the ticket itself
    // stays valid while the session does.
    assert!(
        result.is_ok(),
        "backup download token should survive a permission change: {result:?}"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn expired_token_returns_unauthorized() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-3".to_string(),
        username: "exp_user".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    // Encode a token with an exp 100 seconds in the past
    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() - 100,
        iat: Utc::now().timestamp() - 200,
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec![],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: None,
        oauth_grant_id: None,
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let expired_token = jsonwebtoken::encode(&header, &claims, &key).expect("encode");
    let result = app.authenticate_token(&expired_token).await;
    assert!(result.is_err(), "expired token should be rejected");
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn wrong_issuer_token_returns_unauthorized() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-4".to_string(),
        username: "iss_user".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: "wrong-issuer".to_string(),
        username: user.username.clone(),
        app_permissions: vec![],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: None,
        oauth_grant_id: None,
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let bad_token = jsonwebtoken::encode(&header, &claims, &key).expect("encode");
    let result = app.authenticate_token(&bad_token).await;
    assert!(
        result.is_err(),
        "token with wrong issuer should be rejected"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn authenticate_token_uses_cached_signing_key_and_loads_current_user() {
    let users = Arc::new(MockUserRepo::default());
    let (app, _) = bootstrap_with_user_repo(users.clone());
    let user = User {
        id: "user-jwt-cache-1".to_string(),
        username: "cache_user".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();

    let token = app.issue_access_token(&user).await.expect("issue token");
    app.authenticate_token(&token)
        .await
        .expect("authenticate token");
    app.authenticate_token(&token)
        .await
        .expect("authenticate token from warm cache");

    // Issuing reads the account for its password, and the first request
    // loads it.
    assert_eq!(users.get_by_id_call_count(), 2);
    assert_eq!(users.list_all_call_count(), 1);
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn passkey_registration_allows_external_user() {
    let users = Arc::new(MockUserRepo::default());
    let mut user = test_user_with_app_permissions("jellyfin_user", AppPermissionMask::NONE);
    user.account_kind = scryer_domain::UserAccountKind::ExternalAutoProvisioned;
    user.authorization.actor_capabilities = scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT;
    users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");

    let (mut app, _) = bootstrap_with_user_repo(users);
    let origin = url::Url::parse("https://scryer.test").expect("valid WebAuthn origin");
    let webauthn = scryer_media_auth::passkey::WebauthnBuilder::new("scryer.test", &origin)
        .expect("valid WebAuthn builder")
        .build()
        .expect("valid WebAuthn runtime");
    app.webauthn = services::RuntimeFeature::enabled(Arc::new(webauthn));

    let result = app.webauthn_register_start(&user, true).await;

    assert_matches!(
        &result, Err(AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. }) if message == "not configured",
        "the external user should pass eligibility checks before reaching the WebAuthn repository: {result:?}"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn passkey_registration_requires_own_account_capability() {
    let users = Arc::new(MockUserRepo::default());
    let user = test_user_with_app_permissions("passkey_unauthorized", AppPermissionMask::NONE);
    users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");

    let (app, _) = bootstrap_with_user_repo(users);

    let result = app.webauthn_register_start(&user, true).await;

    assert_matches!(
        result,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn passkey_management_requires_enabled_form_login() {
    let users = Arc::new(MockUserRepo::default());
    let user = User {
        id: "passkey-form-login-user".to_string(),
        username: "passkey_form_login".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");

    let (mut app, _) = bootstrap_with_user_repo(users);
    let origin = url::Url::parse("https://scryer.test").expect("valid WebAuthn origin");
    let webauthn = scryer_media_auth::passkey::WebauthnBuilder::new("scryer.test", &origin)
        .expect("valid WebAuthn builder")
        .build()
        .expect("valid WebAuthn runtime");
    app.webauthn = services::RuntimeFeature::enabled(Arc::new(webauthn));

    fn assert_form_login_required<T>(result: AppResult<T>) {
        match result {
            Err(
                AppError::Validation(message)
                | AppError::ValidationRefused { message, .. }
                | AppError::ValidationRefusedWithCount { message, .. },
            ) => {
                assert_eq!(
                    message,
                    "passkey authentication is unavailable while form login is disabled"
                );
            }
            Err(error) => panic!("expected form-login validation error, got {error}"),
            Ok(_) => panic!("expected form-login validation error"),
        }
    }

    assert_form_login_required(app.webauthn_register_start(&user, false).await);
    assert_form_login_required(app.list_my_passkeys(&user, false).await);
    assert_form_login_required(
        app.delete_my_passkey(&user, "credential-id", false, None)
            .await,
    );
}

#[derive(Default)]
struct InMemoryWebauthnChallengeRepository {
    challenges: Mutex<HashMap<String, WebauthnChallengeRecord>>,
    /// Passkey enrollment to report; absent reports a read failure.
    enrollment_counts: Option<crate::PasskeyEnrollmentCounts>,
}

#[async_trait]
impl WebauthnRepository for InMemoryWebauthnChallengeRepository {
    async fn list_credentials_for_user(&self, _: &str) -> AppResult<Vec<WebauthnCredentialRecord>> {
        Ok(Vec::new())
    }

    async fn get_credential_by_id_for_user(
        &self,
        _: &str,
        _: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>> {
        Ok(None)
    }

    async fn get_credential_by_credential_id(
        &self,
        _: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>> {
        Ok(None)
    }

    async fn create_credential(
        &self,
        _: WebauthnCredentialRecord,
    ) -> AppResult<WebauthnCredentialRecord> {
        Err(AppError::Repository(
            "not needed for discoverable starts".into(),
        ))
    }

    async fn update_credential(
        &self,
        _: WebauthnCredentialRecord,
    ) -> AppResult<WebauthnCredentialRecord> {
        Err(AppError::Repository(
            "not needed for discoverable starts".into(),
        ))
    }

    async fn update_credential_if_current(
        &self,
        _: WebauthnCredentialRecord,
        _: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>> {
        Err(AppError::Repository(
            "not needed for discoverable starts".into(),
        ))
    }

    async fn delete_credential_for_user(&self, _: &str, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn create_challenge(
        &self,
        challenge: WebauthnChallengeRecord,
    ) -> AppResult<WebauthnChallengeRecord> {
        self.challenges
            .lock()
            .await
            .insert(challenge.id.clone(), challenge.clone());
        Ok(challenge)
    }

    async fn get_challenge(&self, id: &str) -> AppResult<Option<WebauthnChallengeRecord>> {
        Ok(self.challenges.lock().await.get(id).cloned())
    }

    async fn take_challenge(&self, id: &str) -> AppResult<Option<WebauthnChallengeRecord>> {
        Ok(self.challenges.lock().await.remove(id))
    }

    async fn delete_challenge(&self, id: &str) -> AppResult<()> {
        self.challenges.lock().await.remove(id);
        Ok(())
    }

    async fn delete_expired_challenges(&self, _: &str) -> AppResult<u64> {
        Ok(0)
    }

    async fn passkey_enrollment_counts(&self) -> AppResult<crate::PasskeyEnrollmentCounts> {
        self.enrollment_counts
            .ok_or_else(|| AppError::Repository("synthetic enrollment read failure".into()))
    }
}

fn public_url_app(
    enrollment_counts: Option<crate::PasskeyEnrollmentCounts>,
    passkey_rp_source: crate::public_url::PasskeyRelyingPartySource,
) -> (AppUseCase, User) {
    let (app, admin) = bootstrap_with_user_repo(Arc::new(MockUserRepo::default()));
    let webauthn = Arc::new(InMemoryWebauthnChallengeRepository {
        enrollment_counts,
        ..Default::default()
    });
    let app = app.with_test_overrides(|services| services.with_webauthn_store(webauthn));
    app.install_public_url(
        crate::public_url::PublicUrlPolicy::new(None, Some("https://media.home")),
        crate::public_url::InstanceAddressing {
            passkey_rp_id: Some("media.home".into()),
            passkey_rp_origin: Some("https://media.home".into()),
            passkey_rp_source,
            ..Default::default()
        },
    );
    (app, admin)
}

fn public_url_change(value: Option<&str>, acknowledge: bool) -> UpdateServiceSettings {
    UpdateServiceSettings {
        tls_cert_path: None,
        tls_key_path: None,
        trusted_proxy_ips: None,
        reset_trusted_proxy_ips: false,
        public_url: value.map(str::to_string),
        reset_public_url: value.is_none(),
        acknowledge_passkey_impact: acknowledge,
        bind_host: None,
        reset_bind_host: false,
    }
}

fn is_rejected(error: &AppError, expected: &str) -> bool {
    matches!(error, AppError::PublicUrlRejected { code, .. } if code.as_str() == expected)
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_public_url_change_that_breaks_registered_passkeys_needs_acknowledgement() {
    use crate::public_url::{PasskeyImpact, PasskeyRelyingPartySource};
    let counts = crate::PasskeyEnrollmentCounts {
        users_with_passkeys: 2,
        passkey_only_users: 1,
    };
    let (app, admin) = public_url_app(Some(counts), PasskeyRelyingPartySource::PublicUrl);

    // Same host over plain http leaves no relying party: passkeys turn off.
    let preview = app
        .preview_public_url_change(&admin, Some("http://media.home"), false)
        .await
        .expect("preview");
    assert_eq!(preview.passkey_impact, PasskeyImpact::Disabled);
    assert_eq!(preview.current_passkey_rp_id.as_deref(), Some("media.home"));
    assert_eq!(preview.next_passkey_rp_id, None);
    assert_eq!(preview.passkey_enrollment, Some(counts));
    assert!(preview.acknowledgement_required);

    let preview = app
        .preview_public_url_change(&admin, Some("https://other.home"), false)
        .await
        .expect("preview");
    assert_eq!(preview.passkey_impact, PasskeyImpact::Changed);
    assert_eq!(preview.next_passkey_rp_id.as_deref(), Some("other.home"));
    assert!(preview.acknowledgement_required);

    for change in [Some("http://media.home"), Some("https://other.home"), None] {
        let error = app
            .update_service_settings(&admin, public_url_change(change, false))
            .await
            .expect_err("a breaking change needs acknowledgement");
        assert!(
            is_rejected(&error, "passkey_acknowledgement_required"),
            "{change:?}: {error}"
        );
    }
    assert_eq!(
        app.public_url_runtime().snapshot().saved_value(),
        Some("https://media.home"),
        "a refused change writes nothing"
    );

    // The same domain on another port keeps the relying party.
    let settings = app
        .update_service_settings(
            &admin,
            public_url_change(Some("https://media.home:8443"), false),
        )
        .await
        .expect("same relying party saves without acknowledgement");
    assert_eq!(
        settings.public_url.saved.as_deref(),
        Some("https://media.home:8443")
    );
    assert_eq!(settings.public_url.passkey_enrollment, Some(counts));

    let settings = app
        .update_service_settings(&admin, public_url_change(Some("http://media.home"), true))
        .await
        .expect("an acknowledged change saves");
    assert_eq!(
        settings.public_url.saved.as_deref(),
        Some("http://media.home")
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn passkey_acknowledgement_follows_enrollment_and_relying_party_source() {
    use crate::public_url::{PasskeyImpact, PasskeyRelyingPartySource};

    // Nobody has a passkey: a breaking change needs no acknowledgement.
    let (app, admin) = public_url_app(
        Some(crate::PasskeyEnrollmentCounts::default()),
        PasskeyRelyingPartySource::PublicUrl,
    );
    let preview = app
        .preview_public_url_change(&admin, None, true)
        .await
        .expect("preview");
    assert_eq!(preview.passkey_impact, PasskeyImpact::Disabled);
    assert!(!preview.acknowledgement_required);
    app.update_service_settings(&admin, public_url_change(None, false))
        .await
        .expect("clearing saves when no passkeys are registered");

    // The count cannot be read: settings still load, and a breaking change
    // fails safe by requiring acknowledgement.
    let (app, admin) = public_url_app(None, PasskeyRelyingPartySource::PublicUrl);
    let settings = app
        .get_service_settings(&admin)
        .await
        .expect("settings load");
    assert_eq!(settings.public_url.passkey_enrollment, None);
    let error = app
        .update_service_settings(&admin, public_url_change(Some("https://other.home"), false))
        .await
        .expect_err("unknown enrollment needs acknowledgement");
    assert!(
        is_rejected(&error, "passkey_acknowledgement_required"),
        "{error}"
    );

    // Explicit WebAuthn variables: the public URL cannot affect passkeys.
    let (app, admin) = public_url_app(
        Some(crate::PasskeyEnrollmentCounts {
            users_with_passkeys: 3,
            passkey_only_users: 3,
        }),
        PasskeyRelyingPartySource::Environment,
    );
    let preview = app
        .preview_public_url_change(&admin, Some("https://other.home"), false)
        .await
        .expect("preview");
    assert_eq!(preview.passkey_impact, PasskeyImpact::Unaffected);
    assert_eq!(preview.next_passkey_rp_id.as_deref(), Some("media.home"));
    assert!(!preview.acknowledgement_required);
    app.update_service_settings(&admin, public_url_change(Some("https://other.home"), false))
        .await
        .expect("an unaffected change saves");

    // Rejected values come back with their reason code instead of failing.
    let preview = app
        .preview_public_url_change(&admin, Some("https://*.home"), false)
        .await
        .expect("preview");
    assert_eq!(
        preview.error.map(|error| error.code.as_str()),
        Some("wildcard_host")
    );
    let error = app
        .update_service_settings(
            &admin,
            public_url_change(Some("https://media.home/x"), false),
        )
        .await
        .expect_err("a path at the root is refused");
    assert!(is_rejected(&error, "path_not_allowed"), "{error}");
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn discoverable_passkey_start_does_not_enumerate_disabled_or_unknown_users() {
    let users = Arc::new(MockUserRepo::default());
    let mut disabled_user = User::with_password_hash("disabled_passkey", TEST_PASSWORD_HASH);
    disabled_user.set_login_status(scryer_domain::UserLoginStatus::Disabled);
    users
        .create(disabled_user.clone(), Default::default())
        .await
        .expect("create disabled user");
    let enabled_user = User::with_password_hash("enabled_passkey", TEST_PASSWORD_HASH);
    users
        .create(enabled_user.clone(), Default::default())
        .await
        .expect("create enabled user");

    let challenges = Arc::new(InMemoryWebauthnChallengeRepository::default());
    let (app, _) = bootstrap_with_user_repo(users);
    let app = app.with_test_overrides(|services| services.with_webauthn_store(challenges));
    let origin = url::Url::parse("https://scryer.test").expect("valid WebAuthn origin");
    let webauthn = scryer_media_auth::passkey::WebauthnBuilder::new("scryer.test", &origin)
        .expect("valid WebAuthn builder")
        .build()
        .expect("valid WebAuthn runtime");
    let mut app = app;
    app.webauthn = services::RuntimeFeature::enabled(Arc::new(webauthn));

    for username in [
        disabled_user.username.as_str(),
        "unknown_passkey_user",
        enabled_user.username.as_str(),
    ] {
        let challenge = app
            .webauthn_authenticate_start(Some(username), true)
            .await
            .expect("discoverable authentication start should not enumerate users");
        assert!(!challenge.challenge_id.is_empty());
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn passkey_client_data_past_its_bounds_or_not_utf8_is_refused_with_the_registration_reason() {
    use base64_simd::URL_SAFE_NO_PAD;

    let users = Arc::new(MockUserRepo::default());
    let mut user = test_user_with_app_permissions("passkey_bounds", AppPermissionMask::NONE);
    user.authorization.actor_capabilities = scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT;
    users
        .create(user.clone(), Default::default())
        .await
        .expect("create user");
    let (app, _) = bootstrap_with_user_repo(users);
    let mut app = app.with_test_overrides(|services| {
        services.with_webauthn_store(Arc::new(InMemoryWebauthnChallengeRepository::default()))
    });
    let origin = url::Url::parse("https://scryer.test").expect("valid WebAuthn origin");
    let webauthn = scryer_media_auth::passkey::WebauthnBuilder::new("scryer.test", &origin)
        .expect("valid WebAuthn builder")
        .build()
        .expect("valid WebAuthn runtime");
    app.webauthn = services::RuntimeFeature::enabled(Arc::new(webauthn));

    let nested = |depth: usize| format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    // The outer object is one level of the eight. Client data within bounds
    // gets as far as the attestation, which is empty here.
    for (extra, past_bounds) in [
        (nested(7).into_bytes(), false),
        (nested(8).into_bytes(), true),
        (format!("\"{}\"", "a".repeat(64 * 1024)).into_bytes(), true),
        // Not UTF-8, in a member the ceremony does not read.
        (b"\"\xff\"".to_vec(), true),
    ] {
        let start = app
            .webauthn_register_start(&user, true)
            .await
            .expect("registration starts");
        let options: serde_json::Value =
            serde_json::from_str(&start.options_json).expect("registration options");
        let challenge = options["publicKey"]["challenge"]
            .as_str()
            .expect("a challenge");
        let mut client_data = format!(
            r#"{{"type":"webauthn.create","challenge":"{challenge}","origin":"https://scryer.test","extra":"#
        )
        .into_bytes();
        client_data.extend_from_slice(&extra);
        client_data.push(b'}');
        let response = serde_json::json!({
            "id": "AQID",
            "rawId": "AQID",
            "type": "public-key",
            "response": {
                "attestationObject": "",
                "clientDataJSON": URL_SAFE_NO_PAD.encode_to_string(client_data),
            },
        });

        let refused = app
            .webauthn_register_complete(
                &user,
                &start.challenge_id,
                &response.to_string(),
                None,
                true,
            )
            .await
            .expect_err("the registration is refused");
        let AppError::ValidationRefused {
            message, reason, ..
        } = &refused
        else {
            panic!("expected a coded refusal, got {refused:?}");
        };
        assert_eq!(*reason, "SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION");
        assert_eq!(
            message == "failed to finish passkey registration: invalid client data",
            past_bounds,
            "{message}"
        );
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn password_change_invalidates_existing_token_immediately() {
    let (app, admin) = bootstrap();
    let created = create_user_with_permissions(
        &app,
        &admin,
        "pw_rotate",
        "before-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create user");
    let token = app.issue_access_token(&created).await.expect("issue token");

    app.set_user_password(&admin, &created.id, "after-pass".to_string())
        .await
        .expect("rotate password");

    let result = app.authenticate_token(&token).await;
    assert!(
        result.is_err(),
        "old token should be rejected after password change"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn verified_old_password_cannot_continue_after_password_epoch_changes() {
    let (app, admin) = bootstrap();
    let created = create_user_with_permissions(
        &app,
        &admin,
        "password_epoch_race",
        "before-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create user");
    let verified = app
        .authenticate_local_credentials("password_epoch_race", "before-pass", None)
        .await
        .expect("verify old password");

    app.set_user_password(&admin, &created.id, "after-pass".to_string())
        .await
        .expect("rotate password epoch");

    let old_login = app
        .login_verification_requirement(
            &verified.user,
            LoginVerificationMethod::LocalPassword,
            false,
            false,
            None,
            Some(&verified.auth_session_version),
        )
        .await;
    assert_matches!(
        old_login,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }),
        "the paused old-password request must not issue a token or challenge"
    );
    assert!(
        app.authenticate_local_credentials("password_epoch_race", "after-pass", None)
            .await
            .is_ok(),
        "the replacement password should authenticate normally"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn permission_change_keeps_the_session_and_applies_new_permissions() {
    let (app, admin) = bootstrap();
    let created = create_user_with_permissions(
        &app,
        &admin,
        "permission_rotate",
        "same-pass",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create user");
    let token = app.issue_access_token(&created).await.expect("issue token");

    let grants = test_library_grants_from_presets(&[
        TestPermissionPreset::CatalogView,
        TestPermissionPreset::TitleManagement,
    ]);
    app.set_user_library_permissions(&admin, &created.id, grants)
        .await
        .expect("grant title management");
    let decoded = app
        .authenticate_token(&token)
        .await
        .expect("the session survives a permission change");
    assert_eq!(decoded.id, created.id);
    let authorization = app
        .load_user_authorization(&decoded)
        .await
        .expect("load authorization");
    assert!(
        authorization.has_any_library_permission(scryer_domain::LibraryPermission::ManageTitles)
    );

    app.set_user_library_permissions(&admin, &created.id, Vec::new())
        .await
        .expect("remove every grant");
    let decoded = app
        .authenticate_token(&token)
        .await
        .expect("the session survives losing permissions");
    let authorization = app
        .load_user_authorization(&decoded)
        .await
        .expect("load authorization");
    assert!(!authorization.has_any_library_permission(scryer_domain::LibraryPermission::View));
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn deleting_user_invalidates_existing_token_immediately() {
    let (app, admin) = bootstrap();
    let created = create_user_with_permissions(
        &app,
        &admin,
        "gone_user",
        "password123",
        vec![TestPermissionPreset::CatalogView],
    )
    .await
    .expect("create user");
    let token = app.issue_access_token(&created).await.expect("issue token");

    app.delete_user(&admin, &created.id)
        .await
        .expect("delete user");

    let result = app.authenticate_token(&token).await;
    assert!(result.is_err(), "deleted user token should be rejected");
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn token_permission_claims_do_not_override_database_authorization() {
    let (app, _) = bootstrap();
    let user = User {
        id: "user-jwt-malformed".to_string(),
        username: "jwt_claims".to_string(),
        password_hash: Some(TEST_PASSWORD_HASH.to_string()),
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    app.services
        .identity
        .users
        .create(user.clone(), Default::default())
        .await
        .unwrap();
    app.ensure_jwt_signing_keys_loaded()
        .await
        .expect("seed signing key cache");

    let claims = JwtClaims {
        paired_device_id: None,
        sign_in: crate::types::SessionSignIn::Scryer,
        sub: user.id.clone(),
        exp: Utc::now().timestamp() + 3600,
        iat: Utc::now().timestamp(),
        iss: app.auth.issuer.clone(),
        username: user.username.clone(),
        app_permissions: vec!["manageSystemSettings".to_string()],
        mfa_verified_until: None,
        mfa_step_up_verified_until: None,
        security_action_verified_until: None,
        actor_capabilities: vec![],
        oauth_client_id: None,
        oauth_grant_id: None,
        oauth_authorization_source: crate::types::OAuthAuthorizationSource::Authenticated,
        auth_scope: JwtSessionScope::Full,
        persist_session: false,
        auth_session_version: None,
        password_change_required_after_enrollment: false,
    };
    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
    let signing_key = test_derive_jwt_key(&app.auth.session_signing_salt, TEST_PASSWORD_HASH);
    let key = jsonwebtoken::EncodingKey::from_secret(&signing_key).expect("valid test signing key");
    let token = jsonwebtoken::encode(&header, &claims, &key).expect("encode");

    let authenticated = app
        .authenticate_token(&token)
        .await
        .expect("token identity should authenticate from DB permissions");
    assert_eq!(authenticated.id, user.id);
}

/// Records every event's fields and its level; enough of a subscriber to assert on what a
/// login failure writes to the log without pulling in tracing-subscriber.
#[derive(Clone, Default)]
pub(crate) struct CapturedEvents(
    pub(crate) Arc<std::sync::Mutex<Vec<std::collections::BTreeMap<String, String>>>>,
);

struct CapturedEventFields<'a>(&'a mut std::collections::BTreeMap<String, String>);

impl tracing::field::Visit for CapturedEventFields<'_> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.0.insert(field.name().to_string(), value.to_string());
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0
            .insert(field.name().to_string(), format!("{value:?}"));
    }
}

impl tracing::Subscriber for CapturedEvents {
    fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut fields = std::collections::BTreeMap::from([(
            "level".to_string(),
            event.metadata().level().to_string(),
        )]);
        event.record(&mut CapturedEventFields(&mut fields));
        self.0.lock().unwrap().push(fields);
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn failed_local_login_logs_username_client_ip_and_reason_without_the_password() {
    let (app, _) = bootstrap();
    let stored_hash = app
        .hash_password("correct-password-marker-3K")
        .expect("hash stored password");
    app.services
        .identity
        .users
        .create(
            User {
                id: "user-failed-login-log".to_string(),
                username: "failed_login_log".to_string(),
                password_hash: Some(stored_hash.clone()),
                password_change_required: false,
                account_kind: Default::default(),
                authorization: Default::default(),
            },
            Default::default(),
        )
        .await
        .unwrap();
    let captured = CapturedEvents::default();
    let submitted_password = "wrong-password-marker-7Q";
    let client_ip: std::net::IpAddr = "203.0.113.7".parse().unwrap();

    // The test runtime is single-threaded, so the thread-local default
    // subscriber sees every event the login emits.
    let guard = tracing::subscriber::set_default(captured.clone());
    let result = app
        .authenticate_local_credentials("  failed_login_log  ", submitted_password, Some(client_ip))
        .await;
    drop(guard);

    assert_matches!(
        result,
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
    );
    let events = captured.0.lock().unwrap().clone();
    let failures = events
        .iter()
        .filter(|fields| fields.get("message").map(String::as_str) == Some("login failed"))
        .collect::<Vec<_>>();
    assert_eq!(failures.len(), 1, "exactly one failure line: {events:?}");
    let failure = failures[0];
    assert_eq!(
        failure.get("username").map(String::as_str),
        Some("failed_login_log")
    );
    assert_eq!(
        failure.get("client_ip").map(String::as_str),
        Some("203.0.113.7")
    );
    assert_eq!(
        failure.get("reason").map(String::as_str),
        Some("invalid_password")
    );
    for fields in &events {
        for value in fields.values() {
            assert!(
                !value.contains(submitted_password),
                "password leaked: {fields:?}"
            );
            assert!(!value.contains(&stored_hash), "hash leaked: {fields:?}");
        }
    }
}

fn bind_change(host: Option<&str>, reset: bool) -> UpdateServiceSettings {
    UpdateServiceSettings {
        tls_cert_path: None,
        tls_key_path: None,
        trusted_proxy_ips: None,
        reset_trusted_proxy_ips: false,
        public_url: None,
        reset_public_url: false,
        acknowledge_passkey_impact: false,
        bind_host: host.map(str::to_string),
        reset_bind_host: reset,
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_saved_listening_host_asks_for_a_restart_until_it_matches_startup() {
    let (app, admin) = public_url_app(
        Some(crate::PasskeyEnrollmentCounts::default()),
        crate::public_url::PasskeyRelyingPartySource::PublicUrl,
    );

    let settings = app
        .update_service_settings(&admin, bind_change(Some(" 0.0.0.0 "), false))
        .await
        .expect("a wildcard host saves");
    let bind = &settings.public_url.addressing.bind;
    assert_eq!(bind.saved_host, Some("0.0.0.0".parse().unwrap()));
    assert_eq!(bind.pending(), "0.0.0.0:8080".parse().unwrap());
    assert!(bind.restart_required());

    // Saving the address startup already uses clears the pending restart.
    let settings = app
        .update_service_settings(&admin, bind_change(Some("127.0.0.1"), false))
        .await
        .expect("loopback saves");
    assert!(!settings.public_url.addressing.bind.restart_required());

    let settings = app
        .update_service_settings(&admin, bind_change(None, true))
        .await
        .expect("reset clears the saved host");
    assert_eq!(settings.public_url.addressing.bind.saved_host, None);
    assert!(!settings.public_url.addressing.bind.restart_required());

    for (change, reason) in [
        (
            bind_change(Some("media.home"), false),
            crate::NetworkReason::BindHostInvalid,
        ),
        (
            bind_change(Some("0.0.0.0:9000"), false),
            crate::NetworkReason::BindHostInvalid,
        ),
        (
            bind_change(Some("0.0.0.0"), true),
            crate::NetworkReason::BindSaveAndReset,
        ),
    ] {
        let error = app
            .update_service_settings(&admin, change)
            .await
            .expect_err("refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::NetworkReason::parse),
            Some(reason),
            "{error}"
        );
    }

    let error = app
        .restart_for_bind_change(&admin)
        .await
        .expect_err("nothing is pending");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::NetworkReason::parse),
        Some(crate::NetworkReason::RestartNotRequired),
        "{error}"
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn a_listening_address_pinned_by_the_environment_is_read_only() {
    let (app, admin) = public_url_app(
        Some(crate::PasskeyEnrollmentCounts::default()),
        crate::public_url::PasskeyRelyingPartySource::PublicUrl,
    );
    let mut addressing = (*app.public_url_runtime().addressing()).clone();
    addressing.bind.source = crate::public_url::ConfigValueSource::Environment;
    addressing.bind.pinned_by = Some(crate::network_bind::BindPin::Container);
    app.install_public_url((*app.public_url_runtime().snapshot()).clone(), addressing);
    for change in [bind_change(Some("0.0.0.0"), false), bind_change(None, true)] {
        let error = app
            .update_service_settings(&admin, change)
            .await
            .expect_err("pinned");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::NetworkReason::parse),
            Some(crate::NetworkReason::BindEnvPinned),
            "{error}"
        );
    }
    let outcome = app
        .apply_initial_network_access(crate::network_bind::InitialNetworkAccess::OtherComputers)
        .await
        .expect("the setup choice is ignored, not refused");
    assert!(outcome.ignored_because_pinned);
    assert!(!outcome.restart_required);
}

fn local_trust_change(
    hosts: Option<&[&str]>,
    restrict: Option<bool>,
    request_host: Option<&str>,
) -> UpdateSecuritySettings {
    UpdateSecuritySettings {
        session_duration_days: None,
        form_login_enabled: false,
        password_min_length: 8,
        skip_login_for_local_ips: false,
        api_keys_restrict_to_system_settings_users: None,
        mcp_enabled: None,
        mfa_require_config_step_up: false,
        mfa_require_password_login: false,
        totp_require_jellyfin_login: false,
        totp_require_emby_login: None,
        local_trust_allowed_hosts: hosts
            .map(|hosts| hosts.iter().map(|host| host.to_string()).collect()),
        restrict_local_trust_to_trusted_proxies: restrict,
        request_host: request_host.map(str::to_string),
    }
}

fn trusted_proxy_change(addresses: Option<&[&str]>) -> UpdateServiceSettings {
    UpdateServiceSettings {
        tls_cert_path: None,
        tls_key_path: None,
        trusted_proxy_ips: addresses
            .map(|addresses| addresses.iter().map(|value| value.to_string()).collect()),
        reset_trusted_proxy_ips: addresses.is_none(),
        public_url: None,
        reset_public_url: false,
        acknowledge_passkey_impact: false,
        bind_host: None,
        reset_bind_host: false,
    }
}

fn refusal_reason(error: &AppError) -> Option<crate::SettingsReason> {
    error
        .validation_reason()
        .and_then(crate::SettingsReason::parse)
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn local_trust_settings_default_off_and_a_save_without_them_keeps_them() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    app.initialize_local_trust_policy().await.unwrap();
    let loaded = app.security_settings().await.unwrap();
    assert!(loaded.local_trust_allowed_hosts.is_empty());
    assert!(!loaded.restrict_local_trust_to_trusted_proxies);
    assert_eq!(
        *app.local_trust_runtime().snapshot(),
        crate::local_trust::LocalTrustPolicy::default()
    );

    let saved = app
        .update_security_settings(&admin, local_trust_change(None, None, None))
        .await
        .unwrap();
    assert!(saved.local_trust_allowed_hosts.is_empty());
    assert!(!saved.restrict_local_trust_to_trusted_proxies);
    assert_eq!(
        settings
            .get_value(SETTINGS_SCOPE_SYSTEM, crate::local_trust::ALLOWED_HOSTS_KEY)
            .await,
        None
    );
    assert_eq!(
        settings
            .get_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::local_trust::RESTRICT_TO_TRUSTED_PROXIES_KEY
            )
            .await,
        None
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn allowed_hosts_save_normalizes_installs_and_survives_a_restart() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        settings.clone(),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );

    let saved = app
        .update_security_settings(
            &admin,
            local_trust_change(
                Some(&[" Scryer.LAN ", "scryer.lan", "media-box"]),
                None,
                Some("scryer.lan:8080"),
            ),
        )
        .await
        .unwrap();
    assert_eq!(saved.local_trust_allowed_hosts, ["scryer.lan", "media-box"]);
    assert_eq!(
        app.local_trust_runtime().snapshot().allowed_hosts,
        ["scryer.lan", "media-box"]
    );

    let (restarted, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    restarted.initialize_local_trust_policy().await.unwrap();
    assert_eq!(
        restarted.local_trust_runtime().snapshot().allowed_hosts,
        ["scryer.lan", "media-box"]
    );

    // Clearing the list turns the check off from any host.
    let cleared = app
        .update_security_settings(
            &admin,
            local_trust_change(Some(&[]), None, Some("attacker.example")),
        )
        .await
        .unwrap();
    assert!(cleared.local_trust_allowed_hosts.is_empty());
    assert!(
        app.local_trust_runtime()
            .snapshot()
            .allowed_hosts
            .is_empty()
    );
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn allowed_hosts_save_refuses_invalid_names_and_a_list_that_locks_out_the_saver() {
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    let invalid = app
        .update_security_settings(
            &admin,
            local_trust_change(Some(&["http://scryer.lan"]), None, Some("scryer.lan")),
        )
        .await
        .unwrap_err();
    assert_eq!(
        refusal_reason(&invalid),
        Some(crate::SettingsReason::LocalTrustHostInvalid)
    );

    let too_many: Vec<String> = (0..=crate::local_trust::MAX_ALLOWED_HOSTS)
        .map(|index| format!("host{index}.lan"))
        .collect();
    let too_many: Vec<&str> = too_many.iter().map(String::as_str).collect();
    let refused = app
        .update_security_settings(
            &admin,
            local_trust_change(Some(&too_many), None, Some("127.0.0.1")),
        )
        .await
        .unwrap_err();
    assert_eq!(
        refusal_reason(&refused),
        Some(crate::SettingsReason::LocalTrustHostInvalid)
    );

    for request_host in [Some("other.lan:8080"), None] {
        let locked_out = app
            .update_security_settings(
                &admin,
                local_trust_change(Some(&["scryer.lan"]), None, request_host),
            )
            .await
            .unwrap_err();
        assert_eq!(
            refusal_reason(&locked_out),
            Some(crate::SettingsReason::LocalTrustHostsWouldLockOut),
            "{request_host:?}"
        );
    }
    assert!(
        app.local_trust_runtime()
            .snapshot()
            .allowed_hosts
            .is_empty()
    );

    // An IP literal or localhost always passes, whatever the list holds.
    for request_host in ["192.168.1.20:8080", "localhost:3000", "[::1]:8080"] {
        app.update_security_settings(
            &admin,
            local_trust_change(Some(&["scryer.lan"]), None, Some(request_host)),
        )
        .await
        .unwrap_or_else(|error| panic!("{request_host}: {error}"));
    }
}

#[cfg_attr(unit_test_group = "6", tokio::test)]
async fn restricting_local_trust_to_listed_proxies_needs_a_proxy_list() {
    let (app, admin) = bootstrap_with_settings_repo_and_profiles(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(MockQualityProfileRepo),
        Arc::new(MockIndexerClient),
    );
    app.initialize_trusted_proxy_policy("").await.unwrap();
    let refused = app
        .update_security_settings(&admin, local_trust_change(None, Some(true), None))
        .await
        .unwrap_err();
    assert_eq!(
        refusal_reason(&refused),
        Some(crate::SettingsReason::LocalTrustProxyListEmpty)
    );
    assert!(
        !app.local_trust_runtime()
            .snapshot()
            .restrict_to_trusted_proxies
    );

    app.update_service_settings(&admin, trusted_proxy_change(Some(&["10.0.0.2"])))
        .await
        .unwrap();
    let saved = app
        .update_security_settings(&admin, local_trust_change(None, Some(true), None))
        .await
        .unwrap();
    assert!(saved.restrict_local_trust_to_trusted_proxies);
    assert!(
        app.local_trust_runtime()
            .snapshot()
            .restrict_to_trusted_proxies
    );

    // The list cannot be emptied, by a save or a reset to an empty
    // environment, while the restriction is on.
    for change in [trusted_proxy_change(Some(&[])), trusted_proxy_change(None)] {
        let refused = app
            .update_service_settings(&admin, change)
            .await
            .unwrap_err();
        assert_eq!(
            refusal_reason(&refused),
            Some(crate::SettingsReason::LocalTrustProxyListEmpty)
        );
    }

    app.update_security_settings(&admin, local_trust_change(None, Some(false), None))
        .await
        .unwrap();
    app.update_service_settings(&admin, trusted_proxy_change(Some(&[])))
        .await
        .unwrap();
}
