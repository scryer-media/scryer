//! The facts about the signed-in person, typed and bounded.

use crate::error::OAuthError;
use crate::oidc::token::Object;

/// The most groups accepted in one claim. A longer list is malformed, never
/// cut short: dropping entries would drop memberships.
pub const MAX_GROUPS: usize = 1024;
/// The longest group name accepted, in bytes.
pub const MAX_GROUP_LEN: usize = 512;
/// The longest name, username or email accepted, in bytes. A longer value
/// counts as absent.
const MAX_PROFILE_VALUE_LEN: usize = 512;
const MAX_CLAIM_NAME_LEN: usize = 128;

/// Claims that cannot carry groups: protocol claims, and profile claims a
/// person can often edit at the provider.
const FORBIDDEN_GROUPS_CLAIMS: &[&str] = &[
    "iss",
    "sub",
    "aud",
    "exp",
    "iat",
    "nbf",
    "jti",
    "azp",
    "nonce",
    "auth_time",
    "acr",
    "amr",
    "at_hash",
    "c_hash",
    "sid",
    "events",
    "name",
    "given_name",
    "family_name",
    "middle_name",
    "nickname",
    "preferred_username",
    "profile",
    "picture",
    "website",
    "email",
    "email_verified",
    "gender",
    "birthdate",
    "zoneinfo",
    "locale",
    "phone_number",
    "phone_number_verified",
    "address",
    "updated_at",
];

/// Claim names under which a single string counts as a one-group list.
const SINGLE_STRING_CLAIMS: &[&str] = &["groups", "roles"];

/// The name of the claim that carries group names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupsClaimName(String);

impl GroupsClaimName {
    pub const DEFAULT: &'static str = "groups";

    pub fn new(name: &str) -> Result<Self, OAuthError> {
        let name = name.trim();
        if name.is_empty()
            || name.len() > MAX_CLAIM_NAME_LEN
            || name.chars().any(|c| c.is_control() || c.is_whitespace())
            || FORBIDDEN_GROUPS_CLAIMS.contains(&name.to_ascii_lowercase().as_str())
        {
            return Err(OAuthError::GroupsClaimNameInvalid);
        }
        Ok(Self(name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn accepts_single_string(&self) -> bool {
        SINGLE_STRING_CLAIMS.contains(&self.0.as_str())
    }
}

impl Default for GroupsClaimName {
    fn default() -> Self {
        Self(Self::DEFAULT.to_string())
    }
}

/// What the groups claim said. `Absent` and `Malformed` say nothing about
/// membership; `Present` with an empty list says "in no groups".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupsClaim {
    /// Neither the ID token nor UserInfo carries the claim (or it is `null`).
    Absent,
    /// The claim is there but is not a usable list of group names.
    Malformed(GroupsClaimProblem),
    /// The group names, without duplicates, in the provider's order.
    Present(Vec<String>),
}

/// Why a groups claim is malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupsClaimProblem {
    /// Not a list (nor a string where a string is allowed).
    NotAList,
    /// A single string, under a claim name that only accepts a list.
    SingleStringNotAllowed,
    /// An entry is not a string.
    EntryNotAString,
    /// An entry is empty.
    EntryEmpty,
    /// An entry is longer than [`MAX_GROUP_LEN`].
    EntryTooLong,
    /// More than [`MAX_GROUPS`] entries.
    TooMany,
}

pub(crate) fn read_groups(claims: &Object, name: &GroupsClaimName) -> GroupsClaim {
    let entries: Vec<&serde_json::Value> = match claims.get(name.as_str()) {
        None | Some(serde_json::Value::Null) => return GroupsClaim::Absent,
        Some(single @ serde_json::Value::String(_)) => {
            if !name.accepts_single_string() {
                return GroupsClaim::Malformed(GroupsClaimProblem::SingleStringNotAllowed);
            }
            vec![single]
        }
        Some(serde_json::Value::Array(items)) => items.iter().collect(),
        Some(_) => return GroupsClaim::Malformed(GroupsClaimProblem::NotAList),
    };
    if entries.len() > MAX_GROUPS {
        return GroupsClaim::Malformed(GroupsClaimProblem::TooMany);
    }
    let mut groups: Vec<String> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(group) = entry.as_str() else {
            return GroupsClaim::Malformed(GroupsClaimProblem::EntryNotAString);
        };
        if group.is_empty() {
            return GroupsClaim::Malformed(GroupsClaimProblem::EntryEmpty);
        }
        if group.len() > MAX_GROUP_LEN {
            return GroupsClaim::Malformed(GroupsClaimProblem::EntryTooLong);
        }
        if !groups.iter().any(|seen| seen == group) {
            groups.push(group.to_string());
        }
    }
    GroupsClaim::Present(groups)
}

/// A verified person at the provider. Identity is `issuer` plus `subject`;
/// every other field is a profile fact, never a key to match an account by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedIdentity {
    pub issuer: String,
    pub subject: String,
    pub name: Option<String>,
    /// `preferred_username`.
    pub username: Option<String>,
    pub email: Option<String>,
    pub email_verified: Option<bool>,
    pub groups: GroupsClaim,
    /// When the person last authenticated at the provider, in Unix seconds.
    pub auth_time: Option<i64>,
    /// The provider's session id (`sid`), when it sends one.
    pub session_id: Option<String>,
    /// Whether UserInfo was asked for claims the ID token lacked.
    pub used_userinfo: bool,
}

impl VerifiedIdentity {
    pub(crate) fn from_claims(
        issuer: String,
        subject: String,
        claims: &Object,
        groups_claim: &GroupsClaimName,
    ) -> Self {
        Self {
            issuer,
            subject,
            name: profile_text(claims, "name"),
            username: profile_text(claims, "preferred_username"),
            email: profile_text(claims, "email"),
            email_verified: claims
                .get("email_verified")
                .and_then(serde_json::Value::as_bool),
            groups: read_groups(claims, groups_claim),
            auth_time: None,
            session_id: None,
            used_userinfo: false,
        }
    }

    /// Whether UserInfo could add something the ID token lacks.
    pub(crate) fn is_incomplete(&self) -> bool {
        self.groups == GroupsClaim::Absent
            || self.name.is_none()
            || self.username.is_none()
            || self.email.is_none()
    }

    /// Fills what the ID token lacked from UserInfo claims. ID token values
    /// win.
    pub(crate) fn fill_from(&mut self, userinfo: &Object, groups_claim: &GroupsClaimName) {
        self.used_userinfo = true;
        if self.name.is_none() {
            self.name = profile_text(userinfo, "name");
        }
        if self.username.is_none() {
            self.username = profile_text(userinfo, "preferred_username");
        }
        if self.email.is_none() {
            self.email = profile_text(userinfo, "email");
            self.email_verified = userinfo
                .get("email_verified")
                .and_then(serde_json::Value::as_bool);
        }
        if self.groups == GroupsClaim::Absent {
            self.groups = read_groups(userinfo, groups_claim);
        }
    }
}

fn profile_text(claims: &Object, claim: &str) -> Option<String> {
    claims
        .get(claim)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= MAX_PROFILE_VALUE_LEN)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(value: serde_json::Value, name: &str) -> GroupsClaim {
        let mut claims = Object::new();
        claims.insert(name.to_string(), value);
        read_groups(&claims, &GroupsClaimName::new(name).unwrap())
    }

    #[test]
    fn absent_empty_and_present_are_distinct() {
        let empty = Object::new();
        assert_eq!(
            read_groups(&empty, &GroupsClaimName::default()),
            GroupsClaim::Absent
        );
        assert_eq!(
            groups(serde_json::Value::Null, "groups"),
            GroupsClaim::Absent
        );
        assert_eq!(
            groups(serde_json::json!([]), "groups"),
            GroupsClaim::Present(vec![])
        );
        assert_eq!(
            groups(serde_json::json!(["b", "a", "b"]), "groups"),
            GroupsClaim::Present(vec!["b".into(), "a".into()])
        );
    }

    #[test]
    fn a_single_string_counts_only_for_groups_and_roles() {
        assert_eq!(
            groups(serde_json::json!("admins"), "groups"),
            GroupsClaim::Present(vec!["admins".into()])
        );
        assert_eq!(
            groups(serde_json::json!("admins"), "roles"),
            GroupsClaim::Present(vec!["admins".into()])
        );
        assert_eq!(
            groups(serde_json::json!("admins"), "scryer_groups"),
            GroupsClaim::Malformed(GroupsClaimProblem::SingleStringNotAllowed)
        );
    }

    #[test]
    fn malformed_shapes() {
        let cases = [
            (serde_json::json!({"a": 1}), GroupsClaimProblem::NotAList),
            (serde_json::json!(true), GroupsClaimProblem::NotAList),
            (
                serde_json::json!(["a", 1]),
                GroupsClaimProblem::EntryNotAString,
            ),
            (
                serde_json::json!(["a", null]),
                GroupsClaimProblem::EntryNotAString,
            ),
            (serde_json::json!(["a", ""]), GroupsClaimProblem::EntryEmpty),
            (
                serde_json::json!(["x".repeat(MAX_GROUP_LEN + 1)]),
                GroupsClaimProblem::EntryTooLong,
            ),
            (
                serde_json::Value::Array(
                    (0..=MAX_GROUPS)
                        .map(|i| serde_json::Value::String(format!("g{i}")))
                        .collect(),
                ),
                GroupsClaimProblem::TooMany,
            ),
        ];
        for (value, problem) in cases {
            assert_eq!(groups(value, "groups"), GroupsClaim::Malformed(problem));
        }
        let at_limit = serde_json::Value::Array(
            (0..MAX_GROUPS)
                .map(|i| serde_json::Value::String(format!("g{i}")))
                .collect(),
        );
        assert!(
            matches!(groups(at_limit, "groups"), GroupsClaim::Present(list) if list.len() == MAX_GROUPS)
        );
    }

    #[test]
    fn editable_and_protocol_claims_cannot_carry_groups() {
        for name in [
            "email",
            "name",
            "preferred_username",
            "sub",
            "Email",
            "",
            " ",
            "a b",
        ] {
            assert_eq!(
                GroupsClaimName::new(name).unwrap_err(),
                OAuthError::GroupsClaimNameInvalid,
                "{name}"
            );
        }
        for name in [
            "groups",
            "roles",
            "https://example.com/claims/groups",
            "cognito:groups",
        ] {
            GroupsClaimName::new(name).unwrap();
        }
    }

    #[test]
    fn userinfo_fills_only_what_is_missing() {
        let id_claims = serde_json::json!({"name": "From Token", "email": "  "})
            .as_object()
            .cloned()
            .unwrap();
        let mut identity = VerifiedIdentity::from_claims(
            "https://idp.example.com".into(),
            "sub-1".into(),
            &id_claims,
            &GroupsClaimName::default(),
        );
        assert!(identity.is_incomplete());
        let userinfo = serde_json::json!({
            "name": "From UserInfo", "preferred_username": "user1",
            "email": "user1@example.com", "email_verified": true, "groups": ["a"]
        })
        .as_object()
        .cloned()
        .unwrap();
        identity.fill_from(&userinfo, &GroupsClaimName::default());
        assert_eq!(identity.name.as_deref(), Some("From Token"));
        assert_eq!(identity.username.as_deref(), Some("user1"));
        assert_eq!(identity.email.as_deref(), Some("user1@example.com"));
        assert_eq!(identity.email_verified, Some(true));
        assert_eq!(identity.groups, GroupsClaim::Present(vec!["a".into()]));
        assert!(identity.used_userinfo);
    }
}
