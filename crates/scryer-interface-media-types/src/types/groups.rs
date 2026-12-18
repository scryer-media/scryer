use super::{
    AppPermissionValue, LibraryPermissionGrantInput, LibraryPermissionValue,
    UserLibraryPermissionGrantPayload,
};
use async_graphql::{Enum, ID, InputObject, SimpleObject};
use chrono::{DateTime, Utc};

/// Where a group membership comes from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum GroupMembershipSourceKindValue {
    /// Set by hand by someone who manages users and permissions.
    Manual,
    /// Set by a single sign-on provider when the user signs in; it cannot be
    /// removed by hand.
    Oidc,
}

/// One source of a group membership.
#[derive(SimpleObject, Clone)]
pub struct GroupMembershipSourcePayload {
    /// Whether the membership was set by hand or by single sign-on.
    pub kind: GroupMembershipSourceKindValue,
    /// The single sign-on provider that set the membership; null for a
    /// manual membership.
    pub provider_id: Option<ID>,
}

/// A group: permissions every member holds on top of their own.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupPayload {
    /// ID of the group.
    pub id: ID,
    /// Group name, unique ignoring case.
    pub name: String,
    /// Optional description; empty when none was given.
    pub description: String,
    /// Application-wide permissions the group grants.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library permissions the group grants on every library, including
    /// libraries created later.
    pub all_libraries_permissions: Vec<LibraryPermissionValue>,
    /// Library permissions the group grants on chosen libraries.
    pub library_permissions: Vec<UserLibraryPermissionGrantPayload>,
    /// When the group was created, in UTC.
    pub created_at: DateTime<Utc>,
    /// When the group was last changed, in UTC.
    pub updated_at: DateTime<Utc>,
}

/// A group in a list, with how many users belong to it.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupListEntryPayload {
    /// The group.
    pub group: PermissionGroupPayload,
    /// Number of users who belong to the group, from any source.
    pub member_count: i64,
}

/// One page of groups, ordered by name.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupPagePayload {
    /// Groups on this page.
    pub groups: Vec<PermissionGroupListEntryPayload>,
    /// Total number of groups.
    pub total: i64,
}

/// A member of a group.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupMemberPayload {
    /// ID of the member.
    pub user_id: ID,
    /// The member's login username.
    pub username: String,
    /// Every source the membership comes from.
    pub sources: Vec<GroupMembershipSourcePayload>,
}

/// One page of a group's members, ordered by username.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupMemberPagePayload {
    /// Members on this page.
    pub members: Vec<PermissionGroupMemberPayload>,
    /// Total number of members.
    pub total: i64,
}

/// A group's name, description and permissions.
#[derive(InputObject)]
pub struct PermissionGroupInput {
    /// Group name, unique ignoring case.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// Application-wide permissions the group grants.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library permissions the group grants on every library, including
    /// libraries created later.
    pub all_libraries_permissions: Vec<LibraryPermissionValue>,
    /// Library permissions the group grants on chosen libraries.
    pub library_permissions: Vec<LibraryPermissionGrantInput>,
}

/// Replacement name, description and permissions for a group.
#[derive(InputObject)]
pub struct UpdatePermissionGroupInput {
    /// ID of the group to change.
    pub id: ID,
    /// The group's new name, description and permissions.
    pub group: PermissionGroupInput,
}

/// Users to add to or remove from a group by hand.
#[derive(InputObject)]
pub struct PermissionGroupMembersInput {
    /// ID of the group.
    pub group_id: ID,
    /// IDs of the users.
    pub user_ids: Vec<ID>,
}

/// The groups a user belongs to by hand.
#[derive(InputObject)]
pub struct SetUserPermissionGroupsInput {
    /// ID of the user.
    pub user_id: ID,
    /// IDs of every group the user should belong to by hand. Memberships
    /// set by single sign-on are kept.
    pub group_ids: Vec<ID>,
}

/// Result of deleting a group.
#[derive(SimpleObject, Clone)]
pub struct DeletePermissionGroupPayload {
    /// ID of the deleted group.
    pub id: ID,
    /// Number of users who belonged to the group.
    pub affected_user_count: i64,
}

/// Result of adding users to or removing them from a group.
#[derive(SimpleObject, Clone)]
pub struct PermissionGroupMembersPayload {
    /// ID of the group.
    pub group_id: ID,
    /// IDs of the users whose membership changed.
    pub changed_user_ids: Vec<ID>,
}
