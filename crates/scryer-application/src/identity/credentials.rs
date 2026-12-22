//! Credentials: the only code that checks a session token, an API key or an
//! indexer client key and says whose it is. Entry points do not call these
//! directly; they go through [`super::callers`].

use chrono::Utc;
use scryer_domain::User;

use crate::api_keys::{ApiKeyAuthentication, parse_api_key, verify_key_material};
use crate::indexer_clients::{
    AuthenticatedIndexerClient, indexer_client_key_lookup, invalid_indexer_client_key,
    verify_indexer_client_key,
};
use crate::types::{
    AuthenticatedTokenClaims, JwtClaims, JwtSessionScope, OAuthAuthorizationSource,
};
use crate::{AppError, AppResult, AppUseCase};

impl AppUseCase {
    pub async fn authenticate_token(&self, token: &str) -> AppResult<User> {
        self.authenticate_token_with_claims(token)
            .await
            .map(|(user, _)| user)
    }

    pub async fn authenticate_token_with_claims(
        &self,
        token: &str,
    ) -> AppResult<(User, AuthenticatedTokenClaims)> {
        // Decode claims without signature verification to extract the subject (user ID).
        let unverified =
            jsonwebtoken::dangerous::insecure_decode::<JwtClaims>(token).map_err(|err| {
                AppError::unauthorized_reason(
                    crate::error_reasons::security::MALFORMED_TOKEN,
                    format!("malformed token: {err}"),
                )
            })?;

        let user_id = &unverified.claims.sub;
        self.ensure_jwt_signing_keys_loaded().await?;

        // Now verify the signature with the per-user key.
        let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
        validation.validate_exp = true;
        validation.set_issuer(&[self.auth.issuer.as_str()]);

        let signing_key = self
            .jwt_signing_keys
            .read()
            .await
            .get(user_id)
            .cloned()
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    crate::error_reasons::security::TOKEN_SUBJECT_UNKNOWN,
                    "unknown token subject",
                )
            })?;
        let key = jsonwebtoken::DecodingKey::from_secret(&signing_key)
            .map_err(|err| AppError::Repository(format!("invalid JWT signing key: {err}")))?;

        let verified =
            jsonwebtoken::decode::<JwtClaims>(token, &key, &validation).map_err(|err| {
                AppError::unauthorized_reason(
                    crate::error_reasons::security::TOKEN_INVALID,
                    format!("invalid token: {err}"),
                )
            })?;
        let claims = verified.claims;
        let oauth_client_present = claims.oauth_client_id.is_some();
        let oauth_grant_present = claims.oauth_grant_id.is_some();
        if oauth_client_present ^ oauth_grant_present {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::security::OAUTH_TOKEN_CLAIMS_INVALID,
                "invalid OAuth token claims",
            ));
        }
        let is_oauth = oauth_client_present && oauth_grant_present;
        if is_oauth && claims.paired_device_id.is_some() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::security::OAUTH_TOKEN_CLAIMS_INVALID,
                "invalid OAuth token claims",
            ));
        }
        let is_authless_oauth = is_oauth
            && matches!(
                claims.oauth_authorization_source,
                OAuthAuthorizationSource::Authless
            );
        if is_oauth && !claims.app_permissions.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::security::OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS,
                "OAuth tokens cannot carry app permissions",
            ));
        }
        if claims.password_change_required_after_enrollment
            && claims.auth_scope != JwtSessionScope::MfaEnrollment
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::security::PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID,
                "invalid password-change enrollment token claims",
            ));
        }
        let actor_capabilities = if claims.actor_capabilities.is_empty() {
            if is_oauth
                || matches!(
                    claims.auth_scope,
                    JwtSessionScope::MfaEnrollment | JwtSessionScope::PasswordChangeRequired
                )
            {
                scryer_domain::ActorCapabilityMask::NONE
            } else {
                scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT
            }
        } else {
            let mask = AppUseCase::actor_capability_claims_to_mask(&claims.actor_capabilities)?;
            if is_oauth && !mask.is_empty() {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::security::OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES,
                    "OAuth tokens cannot carry actor capabilities",
                ));
            }
            if matches!(
                claims.auth_scope,
                JwtSessionScope::MfaEnrollment | JwtSessionScope::PasswordChangeRequired
            ) && !mask.is_empty()
            {
                return Err(AppError::unauthorized_reason(crate::error_reasons::security::RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES, "restricted authentication tokens cannot carry actor capabilities"));
            }
            mask
        };
        let subject = claims.sub.clone();
        let token_claims = AuthenticatedTokenClaims {
            mfa_verified_until: claims.mfa_verified_until,
            mfa_step_up_verified_until: claims.mfa_step_up_verified_until,
            security_action_verified_until: claims.security_action_verified_until,
            session_scope: claims.auth_scope,
            persist_session: claims.persist_session,
            auth_session_version: claims.auth_session_version,
            password_change_required_after_enrollment: claims
                .password_change_required_after_enrollment,
            oauth_client_id: claims.oauth_client_id,
            oauth_grant_id: claims.oauth_grant_id,
            oauth_authorization_source: claims.oauth_authorization_source,
            actor_capabilities,
            sign_in: claims.sign_in,
            paired_device_id: claims.paired_device_id,
        };
        let mut user = self
            .services
            .identity
            .users
            .get_by_id(&subject)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    crate::error_reasons::security::TOKEN_SUBJECT_NO_LONGER_EXISTS,
                    "token subject no longer exists",
                )
            })?;
        let disabled_authless_grant_allowed =
            is_authless_oauth && AppUseCase::is_default_admin_username(&user.username);
        // A paired device acts as the device's owner, who has no sign-in.
        let paired_owner_allowed = token_claims.paired_device_id.is_some()
            && AppUseCase::is_default_admin_username(&user.username);
        if !(user.login_status().is_enabled()
            || disabled_authless_grant_allowed
            || paired_owner_allowed)
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::security::CREDENTIALS_UNAVAILABLE,
                "credentials unavailable",
            ));
        }
        user.password_hash = None;
        Ok((user, token_claims))
    }

    pub async fn authenticate_api_key(&self, raw_key: &str) -> AppResult<ApiKeyAuthentication> {
        let (lookup_id, secret) = parse_api_key(raw_key).ok_or_else(|| {
            AppError::unauthorized_reason(
                crate::error_reasons::api_keys::VALUE_INVALID,
                "invalid API key",
            )
        })?;
        let record = self
            .services
            .identity
            .oauth
            .get_api_key_by_lookup_id(&lookup_id)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    crate::error_reasons::api_keys::VALUE_INVALID,
                    "invalid API key",
                )
            })?;
        if record.revoked_at.is_some()
            || record
                .expires_at
                .is_some_and(|expires_at| expires_at <= Utc::now())
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::api_keys::EXPIRED_REVOKED,
                "API key is expired or revoked",
            ));
        }
        if !verify_key_material(
            &self.auth.jwt_signing_salt,
            "api-key",
            &lookup_id,
            &secret,
            &record.secret_hash,
        ) {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::api_keys::VALUE_INVALID,
                "invalid API key",
            ));
        }
        let user = self
            .services
            .identity
            .users
            .get_by_id(&record.user_id)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    crate::error_reasons::api_keys::OWNER_NO_LONGER_EXISTS,
                    "API key owner no longer exists",
                )
            })?;
        if !user.login_status().is_enabled() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::api_keys::OWNER_DISABLED,
                "API key owner is disabled",
            ));
        }
        let user = self.attach_user_authorization(user).await?;
        self.ensure_api_key_owner_is_eligible(&user).await?;
        let still_active = self
            .services
            .identity
            .oauth
            .touch_api_key_last_used(&record.id, Utc::now())
            .await?;
        if !still_active {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::api_keys::EXPIRED_REVOKED,
                "API key is expired or revoked",
            ));
        }
        Ok(ApiKeyAuthentication {
            user,
            key_id: record.id,
            key_label: record.label,
            access: record.access,
            mcp_access: record.mcp_access,
        })
    }

    pub async fn authenticate_indexer_client(
        &self,
        raw_key: &str,
    ) -> AppResult<AuthenticatedIndexerClient> {
        let lookup = indexer_client_key_lookup(raw_key).ok_or_else(invalid_indexer_client_key)?;
        let client = self
            .indexer_client_repository()?
            .get_by_lookup_id(&lookup)
            .await?
            .ok_or_else(invalid_indexer_client_key)?;
        if !client.configuration.enabled
            || !client.secret_hash.as_ref().is_some_and(|hash| {
                verify_indexer_client_key(&self.auth.jwt_signing_salt, raw_key, hash)
            })
        {
            return Err(invalid_indexer_client_key());
        }
        Ok(AuthenticatedIndexerClient { client })
    }

    /// Recheck before delivering a retained page. A grant change, rotation,
    /// disablement or revocation during source execution denies stale access.
    pub async fn revalidate_indexer_client(
        &self,
        authenticated: &AuthenticatedIndexerClient,
    ) -> AppResult<()> {
        let current = self
            .indexer_client_repository()?
            .get_by_id(&authenticated.client.id)
            .await?
            .ok_or_else(invalid_indexer_client_key)?;
        if !current.configuration.enabled
            || current.secret_hash.is_none()
            || current.configuration != authenticated.client.configuration
            || current.revision != authenticated.client.revision
            || current.key_generation != authenticated.client.key_generation
        {
            return Err(invalid_indexer_client_key());
        }
        Ok(())
    }
}
