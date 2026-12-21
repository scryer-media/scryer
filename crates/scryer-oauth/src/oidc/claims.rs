//! The facts about the signed-in person, typed and bounded.

use crate::error::OAuthError;
use crate::oidc::token::Object;

/// The most entries accepted in one groups claim. A longer list is
/// [`GroupsClaim::TooMany`], never cut short: dropping entries would drop
/// memberships. Set far above any real directory.
pub const MAX_GROUPS: usize = 16_384;
/// The longest group name kept, in bytes. A longer entry is skipped: no
/// mapping can name it.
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

/// What the groups claim said. `Absent`, `Malformed` and `TooMany` say
/// nothing about membership; `Present` with an empty list says "in no
/// groups".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupsClaim {
    /// Neither the ID token nor UserInfo carries the claim (or it is `null`).
    Absent,
    /// The claim is there but has the wrong type.
    Malformed(GroupsClaimProblem),
    /// The claim lists more than [`MAX_GROUPS`] entries. The membership is
    /// unknown; a caller refuses the sign-in rather than act on part of it.
    TooMany {
        /// How many entries the claim held.
        count: usize,
    },
    /// The usable group names, without duplicates, in the provider's order.
    Present {
        groups: Vec<String>,
        /// Entries left out because they were empty or longer than
        /// [`MAX_GROUP_LEN`]; no mapping can match them.
        skipped: usize,
    },
}

impl GroupsClaim {
    /// The group names, when the claim gave a usable list.
    pub fn groups(&self) -> Option<&[String]> {
        match self {
            Self::Present { groups, .. } => Some(groups),
            _ => None,
        }
    }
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
        return GroupsClaim::TooMany {
            count: entries.len(),
        };
    }
    let mut names: Vec<&str> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(group) = entry.as_str() else {
            return GroupsClaim::Malformed(GroupsClaimProblem::EntryNotAString);
        };
        names.push(group);
    }
    let mut seen = std::collections::HashSet::with_capacity(names.len());
    let mut groups = Vec::with_capacity(names.len());
    let mut skipped = 0;
    for group in names {
        if group.is_empty() || group.len() > MAX_GROUP_LEN {
            skipped += 1;
        } else if seen.insert(group) {
            groups.push(group.to_string());
        }
    }
    GroupsClaim::Present { groups, skipped }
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

    fn present(names: &[&str], skipped: usize) -> GroupsClaim {
        GroupsClaim::Present {
            groups: names.iter().map(|name| name.to_string()).collect(),
            skipped,
        }
    }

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
        assert_eq!(groups(serde_json::json!([]), "groups"), present(&[], 0));
        assert_eq!(
            groups(serde_json::json!(["b", "a", "b"]), "groups"),
            present(&["b", "a"], 0)
        );
    }

    #[test]
    fn a_single_string_counts_only_for_groups_and_roles() {
        assert_eq!(
            groups(serde_json::json!("admins"), "groups"),
            present(&["admins"], 0)
        );
        assert_eq!(
            groups(serde_json::json!("admins"), "roles"),
            present(&["admins"], 0)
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
        ];
        for (value, problem) in cases {
            assert_eq!(groups(value, "groups"), GroupsClaim::Malformed(problem));
        }
    }

    #[test]
    fn unusable_entries_are_skipped_and_counted() {
        let long = "x".repeat(MAX_GROUP_LEN + 1);
        let at_len = "y".repeat(MAX_GROUP_LEN);
        assert_eq!(
            groups(
                serde_json::json!(["admins", "", long, "media", at_len.clone(), ""]),
                "groups"
            ),
            present(&["admins", "media", &at_len], 3)
        );
        assert_eq!(groups(serde_json::json!(""), "groups"), present(&[], 1));
    }

    #[test]
    fn too_many_entries_is_its_own_outcome() {
        let list = |count: usize| {
            serde_json::Value::Array(
                (0..count)
                    .map(|i| serde_json::Value::String(format!("g{i}")))
                    .collect(),
            )
        };
        assert_eq!(
            groups(list(MAX_GROUPS + 1), "groups"),
            GroupsClaim::TooMany {
                count: MAX_GROUPS + 1
            }
        );
        assert!(matches!(
            groups(list(MAX_GROUPS), "groups"),
            GroupsClaim::Present { groups, skipped: 0 } if groups.len() == MAX_GROUPS
        ));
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
        assert_eq!(identity.groups, present(&["a"], 0));
        assert!(identity.used_userinfo);
    }
}
