//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why a user, their password, session, sign-in method or API key was refused.
    pub enum AccountReason {
        /// an API key with this lookup ID is not environment-managed
        ApiKeyNotEnvironmentManaged => "IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED",
        /// authentication session was invalidated
        AuthenticationSessionInvalidated => "IDENTITY_AUTHENTICATION_SESSION_INVALIDATED",
        /// default administrator seed changed during bootstrap
        AdministratorBootstrapSeedStale => "IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE",
        /// password change is no longer required
        PasswordChangeNotRequired => "IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED",
        /// UI settings for user {user_id}
        UserUiSettingsNotFound => "IDENTITY_USER_UI_SETTINGS_NOT_FOUND",
        /// cannot remove the last available sign-in method
        LastSignInMethodRequired => "IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED",
        /// user {user_id}
        UserNotFound => "IDENTITY_USER_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a linked external account was refused.
    pub enum ExternalAccountReason {
        /// external account is already linked to a different provider identity
        IdentityMismatch => "EXTERNAL_ACCOUNT_IDENTITY_MISMATCH",
        /// external account identity must be present when claiming
        IdentityRequired => "IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED",
        /// external account {id}
        NotFound => "IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why an Emby server, account or credential was refused.
    pub enum EmbyReason {
        /// Emby account is disabled
        AccountDisabled => "IDENTITY_EMBY_ACCOUNT_DISABLED",
        /// Emby account must be a local administrator
        LocalAdministratorRequired => "IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED",
        /// Emby administrator cannot list API keys
        ApiKeyListAccessDenied => "IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED",
        /// Emby API key is invalid or cannot list users
        UserListAccessDenied => "IDENTITY_EMBY_USER_LIST_ACCESS_DENIED",
        /// Emby base URL must be an absolute HTTP(S) URL without credentials, query, or fragment
        BaseUrlUnsafe => "IDENTITY_EMBY_BASE_URL_UNSAFE",
        /// Emby base URL is invalid
        BaseUrlInvalid => "IDENTITY_EMBY_BASE_URL_INVALID",
        /// Emby base URL cannot contain path segments
        BaseUrlPathForbidden => "IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN",
        /// Emby Connect account cannot access the configured server
        ConnectServerAccessDenied => "IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED",
        /// Emby Connect sign-in failed
        ConnectSignInFailed => "IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED",
        /// Emby credential is invalid
        CredentialInvalid => "IDENTITY_EMBY_CREDENTIAL_INVALID",
        /// Emby endpoint URL is invalid
        EndpointUrlInvalid => "IDENTITY_EMBY_ENDPOINT_URL_INVALID",
        /// Emby server identity does not match the saved connection
        ServerIdentityMismatch => "IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH",
        /// Emby user verification failed
        UserVerificationFailed => "IDENTITY_EMBY_USER_VERIFICATION_FAILED",
        /// invalid Emby avatar identifier
        AvatarIdInvalid => "IDENTITY_EMBY_AVATAR_ID_INVALID",
        /// invalid Emby Connect credentials
        ConnectCredentialsInvalid => "IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID",
        /// invalid Emby credentials
        CredentialsInvalid => "IDENTITY_EMBY_CREDENTIALS_INVALID",
        /// the supplied URL is not an Emby server
        ServerNotRecognized => "IDENTITY_EMBY_SERVER_NOT_RECOGNIZED",
    }
}

scryer_application::reason_codes! {
    /// Why a Jellyfin server, account or credential was refused.
    pub enum JellyfinReason {
        /// invalid Jellyfin admin credentials
        AdminCredentialsInvalid => "IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID",
        /// invalid Jellyfin credentials
        CredentialsInvalid => "IDENTITY_JELLYFIN_CREDENTIALS_INVALID",
        /// Jellyfin account must be an administrator to create a Scryer API key
        AdministratorRequired => "IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED",
        /// Jellyfin admin token cannot list API keys
        ApiKeyListAccessDenied => "IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED",
        /// Jellyfin API key is invalid or does not have user-list access
        ApiKeyUserListAccessDenied => "IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED",
        /// Jellyfin API key is invalid or cannot list users
        UserListAccessDenied => "IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED",
        /// Jellyfin API key is unavailable
        ApiKeyUnavailable => "IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE",
        /// Jellyfin API key URL is invalid: {error}
        ApiKeyUrlInvalid => "IDENTITY_JELLYFIN_API_KEY_URL_INVALID",
        /// Jellyfin authentication URL is invalid: {error}
        AuthenticationUrlInvalid => "IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID",
        /// Jellyfin base URL is invalid: {error}
        BaseUrlInvalid => "IDENTITY_JELLYFIN_BASE_URL_INVALID",
        /// Jellyfin connection base URL must not include a query or fragment
        BaseUrlQueryFragmentForbidden => "IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN",
        /// Jellyfin system info URL is invalid: {error}
        SystemInfoUrlInvalid => "IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID",
        /// Jellyfin users URL is invalid: {error}
        UsersUrlInvalid => "IDENTITY_JELLYFIN_USERS_URL_INVALID",
        /// Jellyfin user ID is invalid
        UserIdInvalid => "IDENTITY_JELLYFIN_USER_ID_INVALID",
        /// Jellyfin user URL is invalid: {error}
        UserUrlInvalid => "IDENTITY_JELLYFIN_USER_URL_INVALID",
        /// Jellyfin user verification failed
        UserVerificationFailed => "IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED",
        /// the supplied URL did not identify itself as a Jellyfin server
        ServerNotRecognized => "IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED",
    }
}

scryer_application::reason_codes! {
    /// Why a Plex server, account or token was refused.
    pub enum PlexReason {
        /// invalid Plex auth token
        AuthTokenInvalid => "IDENTITY_PLEX_AUTH_TOKEN_INVALID",
        /// Plex account does not have access to the configured server
        ServerAccessDenied => "IDENTITY_PLEX_SERVER_ACCESS_DENIED",
        /// Plex auth token is required
        AuthTokenRequired => "IDENTITY_PLEX_AUTH_TOKEN_REQUIRED",
        /// Plex catalog scan requires a selected server
        ScanServerRequired => "IDENTITY_PLEX_SCAN_SERVER_REQUIRED",
        /// Plex refresh requires a selected server
        RefreshServerRequired => "IDENTITY_PLEX_REFRESH_SERVER_REQUIRED",
        /// Plex token is invalid or cannot list users
        UserListAccessDenied => "IDENTITY_PLEX_USER_LIST_ACCESS_DENIED",
    }
}

scryer_application::reason_codes! {
    /// Why a request to a media server of any kind was refused.
    pub enum MediaServerReason {
        /// media server base URL is invalid
        BaseUrlInvalid => "IDENTITY_MEDIA_SERVER_BASE_URL_INVALID",
        /// media server catalog scan requires an API key
        ScanApiKeyRequired => "IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED",
        /// media server refresh requires an API key
        RefreshApiKeyRequired => "IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED",
        /// a media-server signal read needs a provider user id
        SignalUserIdRequired => "IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED",
    }
}

scryer_application::reason_codes! {
    /// Why an OAuth client or grant was refused.
    pub enum OauthReason {
        /// OAuth client is disabled or unavailable
        ClientDisabledUnavailable => "IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE",
        /// OAuth grant {}
        GrantNotFound => "IDENTITY_OAUTH_GRANT_NOT_FOUND",
    }
}

scryer_application::reason_codes! {
    /// Why a sign-in verification, TOTP or recovery-code step was refused.
    pub enum VerificationReason {
        /// login verification challenge {}
        LoginVerificationChallengeNotFound => "IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND",
        /// recovery-code replacement session is no longer current
        RecoveryCodeSessionStale => "IDENTITY_RECOVERY_CODE_SESSION_STALE",
        /// TOTP challenge {}
        TotpChallengeNotFound => "IDENTITY_TOTP_CHALLENGE_NOT_FOUND",
        /// TOTP credential {}
        TotpCredentialNotFound => "IDENTITY_TOTP_CREDENTIAL_NOT_FOUND",
        /// TOTP disablement session is no longer current
        TotpDisablementSessionStale => "IDENTITY_TOTP_DISABLEMENT_SESSION_STALE",
        /// TOTP enrollment session is no longer current
        TotpEnrollmentSessionStale => "IDENTITY_TOTP_ENROLLMENT_SESSION_STALE",
    }
}

scryer_application::reason_codes! {
    /// Why a passkey step was refused.
    pub enum PasskeyReason {
        /// passkey deletion session is no longer current
        DeletionSessionStale => "IDENTITY_PASSKEY_DELETION_SESSION_STALE",
        /// passkey enrollment session is no longer current
        EnrollmentSessionStale => "IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE",
        /// webauthn challenge {}
        ChallengeNotFound => "IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND",
        /// webauthn credential {credential_record_id}
        CredentialNotFound => "IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND",
    }
}

#[cfg(test)]
mod tests {
    /// Every enum's codes beside the codes clients know, in order.
    const PINNED: &[(&[&str], &[&str])] = &[
        (
            super::AccountReason::CODES,
            &[
                "IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED",
                "IDENTITY_AUTHENTICATION_SESSION_INVALIDATED",
                "IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE",
                "IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED",
                "IDENTITY_USER_UI_SETTINGS_NOT_FOUND",
                "IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED",
                "IDENTITY_USER_NOT_FOUND",
            ],
        ),
        (
            super::ExternalAccountReason::CODES,
            &[
                "EXTERNAL_ACCOUNT_IDENTITY_MISMATCH",
                "IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED",
                "IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND",
            ],
        ),
        (
            super::EmbyReason::CODES,
            &[
                "IDENTITY_EMBY_ACCOUNT_DISABLED",
                "IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED",
                "IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED",
                "IDENTITY_EMBY_USER_LIST_ACCESS_DENIED",
                "IDENTITY_EMBY_BASE_URL_UNSAFE",
                "IDENTITY_EMBY_BASE_URL_INVALID",
                "IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN",
                "IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED",
                "IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED",
                "IDENTITY_EMBY_CREDENTIAL_INVALID",
                "IDENTITY_EMBY_ENDPOINT_URL_INVALID",
                "IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH",
                "IDENTITY_EMBY_USER_VERIFICATION_FAILED",
                "IDENTITY_EMBY_AVATAR_ID_INVALID",
                "IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID",
                "IDENTITY_EMBY_CREDENTIALS_INVALID",
                "IDENTITY_EMBY_SERVER_NOT_RECOGNIZED",
            ],
        ),
        (
            super::JellyfinReason::CODES,
            &[
                "IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID",
                "IDENTITY_JELLYFIN_CREDENTIALS_INVALID",
                "IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED",
                "IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED",
                "IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED",
                "IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED",
                "IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE",
                "IDENTITY_JELLYFIN_API_KEY_URL_INVALID",
                "IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID",
                "IDENTITY_JELLYFIN_BASE_URL_INVALID",
                "IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN",
                "IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID",
                "IDENTITY_JELLYFIN_USERS_URL_INVALID",
                "IDENTITY_JELLYFIN_USER_ID_INVALID",
                "IDENTITY_JELLYFIN_USER_URL_INVALID",
                "IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED",
                "IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED",
            ],
        ),
        (
            super::PlexReason::CODES,
            &[
                "IDENTITY_PLEX_AUTH_TOKEN_INVALID",
                "IDENTITY_PLEX_SERVER_ACCESS_DENIED",
                "IDENTITY_PLEX_AUTH_TOKEN_REQUIRED",
                "IDENTITY_PLEX_SCAN_SERVER_REQUIRED",
                "IDENTITY_PLEX_REFRESH_SERVER_REQUIRED",
                "IDENTITY_PLEX_USER_LIST_ACCESS_DENIED",
            ],
        ),
        (
            super::MediaServerReason::CODES,
            &[
                "IDENTITY_MEDIA_SERVER_BASE_URL_INVALID",
                "IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED",
                "IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED",
                "IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED",
            ],
        ),
        (
            super::OauthReason::CODES,
            &[
                "IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE",
                "IDENTITY_OAUTH_GRANT_NOT_FOUND",
            ],
        ),
        (
            super::VerificationReason::CODES,
            &[
                "IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND",
                "IDENTITY_RECOVERY_CODE_SESSION_STALE",
                "IDENTITY_TOTP_CHALLENGE_NOT_FOUND",
                "IDENTITY_TOTP_CREDENTIAL_NOT_FOUND",
                "IDENTITY_TOTP_DISABLEMENT_SESSION_STALE",
                "IDENTITY_TOTP_ENROLLMENT_SESSION_STALE",
            ],
        ),
        (
            super::PasskeyReason::CODES,
            &[
                "IDENTITY_PASSKEY_DELETION_SESSION_STALE",
                "IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE",
                "IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND",
                "IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND",
            ],
        ),
    ];

    #[test]
    fn every_reason_keeps_its_code() {
        for (codes, pinned) in PINNED {
            assert_eq!(codes, pinned);
        }
    }

    #[test]
    fn every_declared_reason_is_listed() {
        let declared = include_str!("error_reasons.rs")
            .lines()
            .filter(|line| line.contains(" => \""))
            .count();
        let listed: usize = PINNED.iter().map(|(_, pinned)| pinned.len()).sum();
        assert_eq!(declared, listed);
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in PINNED.iter().flat_map(|(codes, _)| codes.iter()) {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(
                ["EXTERNAL_", "IDENTITY_"]
                    .iter()
                    .any(|prefix| code.starts_with(prefix))
            );
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
