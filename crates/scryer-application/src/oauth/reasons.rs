//! Reasons of authorizing OAuth clients, exchanging codes and refreshing
//! tokens.

crate::reason_codes! {
    /// Why an OAuth client, authorization code or token was refused.
    pub enum OAuthReason {
        /// The requested authorization scope is not supported.
        InvalidScope => "OAUTH_INVALID_SCOPE",
        /// Unknown OAuth client.
        ClientUnknown => "OAUTH_CLIENT_UNKNOWN",
        /// Invalid OAuth redirect URI.
        RedirectUriInvalid => "OAUTH_REDIRECT_URI_INVALID",
        /// Redirect_uri is not allowed for this OAuth client.
        RedirectUriNotAllowedOauthClient => "OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT",
        /// Oauth client was not found.
        ClientNotFound => "OAUTH_CLIENT_NOT_FOUND",
        /// OAuth client is disabled or unavailable.
        ClientDisabledUnavailable => "OAUTH_CLIENT_DISABLED_UNAVAILABLE",
        /// OAuth grant is revoked or unavailable.
        GrantRevokedUnavailable => "OAUTH_GRANT_REVOKED_UNAVAILABLE",
        /// Code_challenge_method must be S256.
        CodeChallengeMethodInvalid => "OAUTH_CODE_CHALLENGE_METHOD_INVALID",
        /// Authorization code is invalid.
        AuthorizationCodeInvalid => "OAUTH_AUTHORIZATION_CODE_INVALID",
        /// Authorization code is expired or already used.
        AuthorizationCodeExpiredAlreadyUsed => "OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED",
        /// Authorization code binding mismatch.
        AuthorizationCodeBindingMismatch => "OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH",
        /// Authless authorization code is no longer allowed.
        AuthlessAuthorizationCodeNoLongerAllowed => "OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED",
        /// PKCE verification failed.
        PkceVerificationFailed => "OAUTH_PKCE_VERIFICATION_FAILED",
        /// OAuth user no longer exists.
        UserNoLongerExists => "OAUTH_USER_NO_LONGER_EXISTS",
        /// Authorization code session is no longer valid.
        AuthorizationCodeSessionUnavailable => "OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE",
        /// Authorization code is no longer valid.
        AuthorizationCodeUnavailable => "OAUTH_AUTHORIZATION_CODE_UNAVAILABLE",
        /// Refresh token is invalid.
        RefreshTokenInvalid => "OAUTH_REFRESH_TOKEN_INVALID",
        /// Refresh token client mismatch.
        RefreshTokenClientMismatch => "OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH",
        /// Refresh token is revoked.
        RefreshTokenRevoked => "OAUTH_REFRESH_TOKEN_REVOKED",
        /// Authless refresh grant is no longer allowed.
        AuthlessRefreshGrantNoLongerAllowed => "OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED",
        /// Refresh token was reused.
        RefreshTokenReused => "OAUTH_REFRESH_TOKEN_REUSED",
        /// Refresh token session is no longer valid.
        RefreshTokenSessionUnavailable => "OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE",
        /// OAuth client display name is required.
        ClientDisplayNameRequired => "OAUTH_CLIENT_DISPLAY_NAME_REQUIRED",
        /// OAuth client display name must not exceed 120 characters.
        ClientDisplayNameTooLong => "OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG",
        /// At least one OAuth redirect URI is required.
        RedirectUriRequired => "OAUTH_REDIRECT_URI_REQUIRED",
        /// Custom OAuth redirect URIs must be absolute HTTPS URLs without credentials.
        CustomOauthRedirectUrisInvalid => "OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID",
        /// OAuth redirect URIs must be unique.
        RedirectUrisInvalid => "OAUTH_REDIRECT_URIS_INVALID",
        /// OAuth token is malformed.
        TokenMalformed => "OAUTH_TOKEN_MALFORMED",
        /// Code_challenge must be a valid S256 base64url value.
        CodeChallengeInvalid => "OAUTH_CODE_CHALLENGE_INVALID",
        /// Code_verifier must be 43-128 RFC7636 unreserved characters.
        CodeVerifierInvalid => "OAUTH_CODE_VERIFIER_INVALID",
        /// Redirect_uri must not contain a fragment.
        RedirectUriFragmentForbidden => "OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN",
        /// More than one Jellyfin connection matches. Choose a connection.
        JellyfinConnectionAmbiguous => "OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS",
    }
}
