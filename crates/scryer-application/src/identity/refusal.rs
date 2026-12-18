//! Stable names for the conditions a group request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

/// Another group already has this name, ignoring case.
pub const NAME_TAKEN: &str = "GROUP_NAME_TAKEN";
/// The name is blank, too long, or holds a control character.
pub const NAME_INVALID: &str = "GROUP_NAME_INVALID";
/// The description is too long or holds a control character.
pub const DESCRIPTION_INVALID: &str = "GROUP_DESCRIPTION_INVALID";
/// No group has this id.
pub const NOT_FOUND: &str = "GROUP_NOT_FOUND";
/// A user named as a member does not exist.
pub const MEMBER_NOT_FOUND: &str = "GROUP_MEMBER_NOT_FOUND";
/// A library named in the group's permissions does not exist.
pub const LIBRARY_NOT_FOUND: &str = "GROUP_LIBRARY_NOT_FOUND";
/// The change would leave no administrator who holds every app permission,
/// or none who can still sign in.
pub const LAST_ADMINISTRATOR: &str = "GROUP_LAST_ADMINISTRATOR";
/// The change would take away the acting user's own access to manage users
/// and permissions.
pub const OWN_ACCESS_REQUIRED: &str = "GROUP_OWN_ACCESS_REQUIRED";
/// The membership was set by single sign-on and cannot be removed by hand.
pub const MEMBERSHIP_OWNED_BY_SSO: &str = "GROUP_MEMBERSHIP_OWNED_BY_SSO";
/// Too many users or groups were named in one request.
pub const TOO_MANY_ITEMS: &str = "GROUP_TOO_MANY_ITEMS";

/// Every reason owned by groups.
pub const ALL: &[&str] = &[
    NAME_TAKEN,
    NAME_INVALID,
    DESCRIPTION_INVALID,
    NOT_FOUND,
    MEMBER_NOT_FOUND,
    LIBRARY_NOT_FOUND,
    LAST_ADMINISTRATOR,
    OWN_ACCESS_REQUIRED,
    MEMBERSHIP_OWNED_BY_SSO,
    TOO_MANY_ITEMS,
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_reason_is_a_distinct_group_name_in_screaming_snake() {
        let mut seen = std::collections::HashSet::new();
        for reason in super::ALL {
            assert!(reason.starts_with("GROUP_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(seen.insert(*reason), "{reason} is listed twice");
        }
    }
}
