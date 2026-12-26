use crate::*;
use chrono::Utc;
use graphql_turbo::{Error, ErrorExtensions, Result as GqlResult};
use scryer_interface_core::to_gql_error;
use scryer_interface_media::mappers::from_user_with_auth_factor_status;

pub(crate) fn emby_connection_mode(
    value: EmbyConnectionModeValue,
) -> scryer_application::EmbyConnectionMode {
    match value {
        EmbyConnectionModeValue::Local => scryer_application::EmbyConnectionMode::Local,
        EmbyConnectionModeValue::Connect => scryer_application::EmbyConnectionMode::Connect,
    }
}

pub(crate) fn to_oauth_jellyfin_link_gql_error(error: scryer_application::AppError) -> Error {
    if matches!(
        error.validation_reason().and_then(SecurityReason::parse),
        Some(
            SecurityReason::ExternalAccountLinkedElsewhere
                | SecurityReason::ExternalAccountIdentityMismatch
                | SecurityReason::ExternalAccountLinkFailed
        )
    ) {
        return Error::new("Jellyfin account could not be linked").extend_with(|_, extensions| {
            extensions.set(
                "code",
                scryer_interface_core::refusal::GraphqlErrorCode::RequestConflict.code(),
            );
            extensions.set("reason", SecurityReason::ExternalAccountLinkFailed.code());
        });
    }
    to_gql_error(error)
}

pub(crate) async fn user_payload_from_user(
    app: &scryer_application::AppUseCase,
    user: scryer_domain::User,
) -> GqlResult<UserPayload> {
    let auth_factor_status = app
        .user_auth_factor_status(&user.id)
        .await
        .map_err(to_gql_error)?;
    Ok(from_user_with_auth_factor_status(user, auth_factor_status))
}

pub(crate) async fn login_payload_from_user(
    app: &scryer_application::AppUseCase,
    user: scryer_domain::User,
    mfa_verified_until: Option<chrono::DateTime<Utc>>,
    mfa_step_up_verified_until: Option<chrono::DateTime<Utc>>,
    persist_session: bool,
    expected_auth_session_version: Option<&Option<String>>,
    password_change_required: bool,
) -> GqlResult<LoginPayload> {
    let user = app
        .load_user_for_auth_payload(&user)
        .await
        .map_err(to_gql_error)?;
    let token = if password_change_required {
        app.issue_password_change_required_token(
            &user,
            mfa_verified_until,
            persist_session,
            expected_auth_session_version,
        )
        .await
    } else {
        match expected_auth_session_version {
            Some(expected_auth_session_version) => {
                app.issue_access_token_with_mfa_and_persistence_at_auth_session_version(
                    &user,
                    mfa_verified_until,
                    mfa_step_up_verified_until,
                    persist_session,
                    expected_auth_session_version,
                )
                .await
            }
            None => {
                app.issue_access_token_with_mfa_and_persistence(
                    &user,
                    mfa_verified_until,
                    mfa_step_up_verified_until,
                    persist_session,
                )
                .await
            }
        }
    }
    .map_err(to_gql_error)?;
    if !password_change_required {
        // Every caller is a media-server sign-in; a required password change
        // stamps when it issues the full session.
        app.record_interactive_sign_in(&user.id).await;
    }
    let expires_at = Utc::now()
        + chrono::Duration::seconds(if password_change_required {
            app.mfa_enrollment_token_lifetime()
        } else {
            app.token_lifetime().await.map_err(to_gql_error)?
        });
    Ok(LoginPayload {
        token,
        user: user_payload_from_user(app, user).await?,
        expires_at,
        mfa_verified_until,
        security_action_verified_until: (!password_change_required)
            .then(|| app.security_action_verified_until()),
        mfa_enrollment_required: false,
        password_change_required,
        persist_session,
    })
}

pub(crate) async fn login_mfa_enrollment_payload_from_user(
    app: &scryer_application::AppUseCase,
    user: scryer_domain::User,
    persist_session: bool,
    password_change_required_after_enrollment: bool,
    expected_auth_session_version: &Option<String>,
) -> GqlResult<LoginPayload> {
    let user = app
        .load_user_for_auth_payload(&user)
        .await
        .map_err(to_gql_error)?;
    let token = app
        .issue_mfa_enrollment_token(
            &user,
            persist_session,
            password_change_required_after_enrollment,
            Some(expected_auth_session_version),
        )
        .await
        .map_err(to_gql_error)?;
    let expires_at = Utc::now() + chrono::Duration::seconds(app.mfa_enrollment_token_lifetime());
    Ok(LoginPayload {
        token,
        user: user_payload_from_user(app, user).await?,
        expires_at,
        mfa_verified_until: None,
        security_action_verified_until: None,
        mfa_enrollment_required: true,
        password_change_required: false,
        persist_session,
    })
}
