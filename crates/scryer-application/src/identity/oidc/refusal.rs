//! Stable names for the conditions a single sign-on request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, or
//! as `oidc_error` in the address the browser returns to, so a client can say
//! the same thing in its own language. A failure inside the protocol (the
//! provider, its tokens, its keys) carries the `OIDC_` or `OAUTH_` reason of
//! [`scryer_media_auth::Reason`] instead; the names here never repeat one. A name states the condition, never the
//! wording, and is API once released.

/// No single sign-on provider is set up, or it is turned off.
pub const PROVIDER_NOT_CONFIGURED: &str = "OIDC_PROVIDER_NOT_CONFIGURED";
/// Single sign-on needs the public URL, and none is set.
pub const PUBLIC_URL_REQUIRED: &str = "OIDC_PUBLIC_URL_REQUIRED";
/// The display name is blank, too long, or holds a control character.
pub const DISPLAY_NAME_INVALID: &str = "OIDC_DISPLAY_NAME_INVALID";
/// A new provider needs a client secret.
pub const CLIENT_SECRET_REQUIRED: &str = "OIDC_CLIENT_SECRET_REQUIRED";
/// The required group name is blank or too long.
pub const REQUIRED_GROUP_INVALID: &str = "OIDC_REQUIRED_GROUP_INVALID";
/// A provider group name in a mapping is blank or too long.
pub const GROUP_MAPPING_INVALID: &str = "OIDC_GROUP_MAPPING_INVALID";
/// The sign-in was not started here, was already used, or took too long.
pub const SIGN_IN_EXPIRED: &str = "OIDC_SIGN_IN_EXPIRED";
/// Too many sign-ins are waiting for the provider; try again shortly.
pub const SIGN_IN_BUSY: &str = "OIDC_SIGN_IN_BUSY";
/// The page to return to after signing in is not a page of this app.
pub const RETURN_PATH_INVALID: &str = "OIDC_RETURN_PATH_INVALID";
/// No Scryer account is linked to this identity, and new users are not
/// added.
pub const ACCOUNT_NOT_LINKED: &str = "OIDC_ACCOUNT_NOT_LINKED";
/// The linked Scryer account cannot sign in.
pub const ACCOUNT_DISABLED: &str = "OIDC_ACCOUNT_DISABLED";
/// The provider did not place this person in the group sign-in requires.
pub const REQUIRED_GROUP_MISSING: &str = "OIDC_REQUIRED_GROUP_MISSING";
/// The provider sent more groups than Scryer accepts.
pub const GROUPS_CLAIM_TOO_MANY: &str = "OIDC_GROUPS_CLAIM_TOO_MANY";
/// Applying the provider's groups would leave no administrator. The guard
/// raises it inside a sign-in, which then keeps the memberships it would
/// have removed and goes on; no client receives it.
pub const GROUP_SYNC_REFUSED: &str = "OIDC_GROUP_SYNC_REFUSED";
/// The claim link is unknown, used, expired, or for another provider.
pub const CLAIM_LINK_INVALID: &str = "OIDC_CLAIM_LINK_INVALID";
/// This identity is already linked to another Scryer account.
pub const IDENTITY_ALREADY_LINKED: &str = "OIDC_IDENTITY_ALREADY_LINKED";
/// This Scryer account is already linked to an identity at the provider.
pub const USER_ALREADY_LINKED: &str = "OIDC_USER_ALREADY_LINKED";
/// The person who confirmed at the provider is not the one linked to this
/// account.
pub const STEP_UP_SUBJECT_MISMATCH: &str = "OIDC_STEP_UP_SUBJECT_MISMATCH";
/// The provider does not say when the person signed in, so it cannot
/// confirm a protected change.
pub const AUTH_TIME_REQUIRED: &str = "OIDC_AUTH_TIME_REQUIRED";
/// The one-time code is unknown, used, or expired.
pub const CODE_INVALID: &str = "OIDC_CODE_INVALID";
/// This account has no identity at the provider to confirm with.
pub const NOT_LINKED_FOR_STEP_UP: &str = "OIDC_NOT_LINKED_FOR_STEP_UP";
/// This account confirms protected changes with Scryer's own second
/// factor, so the provider cannot confirm them instead.
pub const STEP_UP_NOT_ALLOWED: &str = "OIDC_STEP_UP_NOT_ALLOWED";
/// The sign-in code was brought by a browser other than the one that
/// finished signing in at the provider.
pub const SIGN_IN_OTHER_BROWSER: &str = "OIDC_SIGN_IN_OTHER_BROWSER";
/// A logout token with this id was already accepted.
pub const LOGOUT_TOKEN_REPLAYED: &str = "OIDC_LOGOUT_TOKEN_REPLAYED";
/// Too many logout tokens are still remembered; the provider should retry.
pub const LOGOUT_BUSY: &str = "OIDC_LOGOUT_BUSY";

/// Every reason owned by single sign-on.
pub const ALL: &[&str] = &[
    PROVIDER_NOT_CONFIGURED,
    PUBLIC_URL_REQUIRED,
    DISPLAY_NAME_INVALID,
    CLIENT_SECRET_REQUIRED,
    REQUIRED_GROUP_INVALID,
    GROUP_MAPPING_INVALID,
    SIGN_IN_EXPIRED,
    SIGN_IN_BUSY,
    RETURN_PATH_INVALID,
    ACCOUNT_NOT_LINKED,
    ACCOUNT_DISABLED,
    REQUIRED_GROUP_MISSING,
    GROUPS_CLAIM_TOO_MANY,
    GROUP_SYNC_REFUSED,
    CLAIM_LINK_INVALID,
    IDENTITY_ALREADY_LINKED,
    USER_ALREADY_LINKED,
    STEP_UP_SUBJECT_MISMATCH,
    AUTH_TIME_REQUIRED,
    CODE_INVALID,
    NOT_LINKED_FOR_STEP_UP,
    STEP_UP_NOT_ALLOWED,
    SIGN_IN_OTHER_BROWSER,
    LOGOUT_TOKEN_REPLAYED,
    LOGOUT_BUSY,
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_reason_is_a_distinct_oidc_name_in_screaming_snake() {
        let mut seen = std::collections::HashSet::new();
        for reason in super::ALL {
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
