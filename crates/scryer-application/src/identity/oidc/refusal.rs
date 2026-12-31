//! Stable names for the conditions a single sign-on request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or
//! as `oidc_error` in the address the browser returns to, so a client can say
//! the same thing in its own language. A failure inside the protocol (the
//! provider, its tokens, its keys) carries the `OIDC_` or `OAUTH_` reason of
//! [`scryer_media_auth::Reason`] instead; the names here never repeat one. A name states the condition, never the
//! wording, and is API once released.

crate::reason_codes! {
    /// Why single sign-on settings or a sign-in are refused.
    pub enum OidcRefusal {
        /// No single sign-on provider is set up, or it is turned off.
        ProviderNotConfigured => "OIDC_PROVIDER_NOT_CONFIGURED",
        /// Single sign-on needs the public URL, and none is set.
        PublicUrlRequired => "OIDC_PUBLIC_URL_REQUIRED",
        /// The display name is blank, too long, or holds a control character.
        DisplayNameInvalid => "OIDC_DISPLAY_NAME_INVALID",
        /// A new provider needs a client secret.
        ClientSecretRequired => "OIDC_CLIENT_SECRET_REQUIRED",
        /// The required group name is blank or too long.
        RequiredGroupInvalid => "OIDC_REQUIRED_GROUP_INVALID",
        /// A provider group name in a mapping is blank or too long.
        GroupMappingInvalid => "OIDC_GROUP_MAPPING_INVALID",
        /// The sign-in was not started here, was already used, or took too long.
        SignInExpired => "OIDC_SIGN_IN_EXPIRED",
        /// Too many sign-ins are waiting for the provider; try again shortly.
        SignInBusy => "OIDC_SIGN_IN_BUSY",
        /// The page to return to after signing in is not a page of this app.
        ReturnPathInvalid => "OIDC_RETURN_PATH_INVALID",
        /// No Scryer account is linked to this identity, and new users are not
        /// added.
        AccountNotLinked => "OIDC_ACCOUNT_NOT_LINKED",
        /// The linked Scryer account cannot sign in.
        AccountDisabled => "OIDC_ACCOUNT_DISABLED",
        /// The provider did not place this person in the group sign-in requires.
        RequiredGroupMissing => "OIDC_REQUIRED_GROUP_MISSING",
        /// The provider sent more groups than Scryer accepts.
        GroupsClaimTooMany => "OIDC_GROUPS_CLAIM_TOO_MANY",
        /// Applying the provider's groups would leave no administrator. The guard
        /// raises it inside a sign-in, which then keeps the memberships it would
        /// have removed and goes on; no client receives it.
        GroupSyncRefused => "OIDC_GROUP_SYNC_REFUSED",
        /// The claim link is unknown, used, expired, or for another provider.
        ClaimLinkInvalid => "OIDC_CLAIM_LINK_INVALID",
        /// This identity is already linked to another Scryer account.
        IdentityAlreadyLinked => "OIDC_IDENTITY_ALREADY_LINKED",
        /// This Scryer account is already linked to an identity at the provider.
        UserAlreadyLinked => "OIDC_USER_ALREADY_LINKED",
        /// The person who confirmed at the provider is not the one linked to this
        /// account.
        StepUpSubjectMismatch => "OIDC_STEP_UP_SUBJECT_MISMATCH",
        /// The provider does not say when the person signed in, so it cannot
        /// confirm a protected change.
        AuthTimeRequired => "OIDC_AUTH_TIME_REQUIRED",
        /// The one-time code is unknown, used, or expired.
        CodeInvalid => "OIDC_CODE_INVALID",
        /// This account has no identity at the provider to confirm with.
        NotLinkedForStepUp => "OIDC_NOT_LINKED_FOR_STEP_UP",
        /// This account confirms protected changes with Scryer's own second
        /// factor, so the provider cannot confirm them instead.
        StepUpNotAllowed => "OIDC_STEP_UP_NOT_ALLOWED",
        /// The sign-in code was brought by a browser other than the one that
        /// finished signing in at the provider.
        SignInOtherBrowser => "OIDC_SIGN_IN_OTHER_BROWSER",
        /// A logout token with this id was already accepted.
        LogoutTokenReplayed => "OIDC_LOGOUT_TOKEN_REPLAYED",
        /// Too many logout tokens are still remembered; the provider should retry.
        LogoutBusy => "OIDC_LOGOUT_BUSY",
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    #[test]
    fn every_reason_is_a_distinct_oidc_name_in_screaming_snake() {
        let mut seen = std::collections::HashSet::new();
        for reason in super::OidcRefusal::CODES {
            assert!(reason.starts_with("OIDC_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(seen.insert(*reason), "{reason} is listed twice");
            assert!(
                scryer_media_auth::Reason::from_code(reason).is_none(),
                "{reason} is also a protocol reason"
            );
        }
    }
}
