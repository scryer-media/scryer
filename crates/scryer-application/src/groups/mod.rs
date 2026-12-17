//! Groups: named sets of permissions that every member holds on top of the
//! permissions stored on their own account.
//!
//! Effective permissions are worked out in one place,
//! [`crate::authorization`]. Every change that can take access away runs
//! through [`PermissionGroupRepository::apply_access_change`], which checks
//! the administrator guard inside the same write.

pub mod refusal;

mod guard;
mod use_cases;

use std::collections::{BTreeMap, HashMap};

use async_trait::async_trait;
use scryer_domain::{
    AppPermissionMask, GroupGrants, GroupMembershipSource, LibraryPermissionMask, PermissionGroup,
    User, UserLoginStatus,
};

use crate::{AppError, AppResult};

pub use guard::{AccessGuard, AdminCensus, AdminCensusEntry};
pub(crate) use guard::{GuardRefusals, admin_guard};
pub use use_cases::{GroupDraft, PermissionSource, PermissionSourceGrant};

/// The most groups one page lists, and the default page size.
pub const MAX_GROUP_PAGE: usize = 200;
/// The most members one page lists, and the default page size.
pub const MAX_MEMBER_PAGE: usize = 200;
/// The most users or groups one request may name.
pub const MAX_ITEMS_PER_CHANGE: usize = 1_000;
/// The longest group name, in characters.
pub const MAX_GROUP_NAME_CHARS: usize = 100;
/// The longest group description, in characters.
pub const MAX_GROUP_DESCRIPTION_CHARS: usize = 500;

/// A group as it is written: masks normalized for storage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupWrite {
    pub id: String,
    pub name: String,
    /// The name folded for comparison; unique across groups.
    pub name_key: String,
    pub description: String,
    pub app_permissions: AppPermissionMask,
    pub all_libraries_permissions: LibraryPermissionMask,
    pub library_permissions: BTreeMap<String, LibraryPermissionMask>,
}

/// One change that can grant or take away access. Each runs in one write
/// with the administrator guard.
#[derive(Clone, Debug)]
pub enum AccessChange {
    CreateGroup(GroupWrite),
    UpdateGroup(GroupWrite),
    DeleteGroup {
        group_id: String,
    },
    /// Add manual memberships. Users already holding one keep it.
    AddGroupMembers {
        group_id: String,
        user_ids: Vec<String>,
    },
    /// Remove manual memberships. A membership from single sign-on is
    /// refused, never removed.
    RemoveGroupMembers {
        group_id: String,
        user_ids: Vec<String>,
    },
    /// Make the user's manual memberships exactly these groups. Memberships
    /// from single sign-on are left as they are.
    SetUserManualGroups {
        user_id: String,
        group_ids: Vec<String>,
    },
    SetUserAppPermissions {
        user_id: String,
        permissions: AppPermissionMask,
    },
    SetUserLoginStatus {
        user_id: String,
        status: UserLoginStatus,
        auth_session_version: String,
    },
    DeleteUser {
        user_id: String,
    },
}

/// What an applied [`AccessChange`] touched.
#[derive(Clone, Debug, Default)]
pub struct AccessChangeOutcome {
    /// Users whose effective permissions may have changed.
    pub affected_user_ids: Vec<String>,
    /// The user as stored after a login status change.
    pub user: Option<User>,
}

/// A group in a list, with how many users belong to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupListEntry {
    pub group: PermissionGroup,
    pub member_count: i64,
}

/// One page of groups, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupPage {
    pub groups: Vec<GroupListEntry>,
    pub total: i64,
}

/// A member of a group, with every source the membership comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupMember {
    pub user_id: String,
    pub username: String,
    pub sources: Vec<GroupMembershipSource>,
}

/// One page of a group's members, by username.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupMemberPage {
    pub members: Vec<GroupMember>,
    pub total: i64,
}

/// A group a user belongs to, from one source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserGroupMembership {
    pub group_id: String,
    pub group_name: String,
    pub source: GroupMembershipSource,
}

#[async_trait]
pub trait PermissionGroupRepository: Send + Sync {
    /// What each user's groups grant, keyed by user id. Users who belong to
    /// no group granting anything are absent. Reads a fixed number of
    /// statements per bind-safe chunk of ids, whatever the number of groups.
    async fn group_grants_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, GroupGrants>>;

    /// One page of groups by name, with member counts.
    async fn list_groups(&self, limit: usize, offset: usize) -> AppResult<GroupPage>;

    /// One group with its library masks.
    async fn get_group(&self, group_id: &str) -> AppResult<Option<PermissionGroup>>;

    /// Several groups with their library masks; unknown ids are skipped.
    async fn groups_by_ids(&self, group_ids: &[String]) -> AppResult<Vec<PermissionGroup>>;

    /// One page of a group's members by username.
    async fn list_group_members(
        &self,
        group_id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<GroupMemberPage>;

    /// Each user's memberships, by group name then source, keyed by user id.
    async fn group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>>;

    /// Every user who holds at least one app permission, of their own or
    /// from a group, read in one statement.
    async fn admin_census(&self) -> AppResult<AdminCensus>;

    /// Apply one change and check `guard` against the administrators before
    /// and after it, in the same write. A refusal from the guard leaves
    /// nothing changed. Two changes never pass the guard against the same
    /// starting state.
    async fn apply_access_change(
        &self,
        change: AccessChange,
        guard: AccessGuard,
    ) -> AppResult<AccessChangeOutcome>;
}

/// The repository of an assembly with no group storage: nobody belongs to a
/// group, and no access change can be applied.
pub struct NullPermissionGroupRepository;

#[async_trait]
impl PermissionGroupRepository for NullPermissionGroupRepository {
    async fn group_grants_for_users(
        &self,
        _user_ids: &[String],
    ) -> AppResult<HashMap<String, GroupGrants>> {
        Ok(HashMap::new())
    }

    async fn list_groups(&self, _limit: usize, _offset: usize) -> AppResult<GroupPage> {
        Ok(GroupPage::default())
    }

    async fn get_group(&self, _group_id: &str) -> AppResult<Option<PermissionGroup>> {
        Ok(None)
    }

    async fn groups_by_ids(&self, _group_ids: &[String]) -> AppResult<Vec<PermissionGroup>> {
        Ok(Vec::new())
    }

    async fn list_group_members(
        &self,
        _group_id: &str,
        _limit: usize,
        _offset: usize,
    ) -> AppResult<GroupMemberPage> {
        Ok(GroupMemberPage::default())
    }

    async fn group_memberships_for_users(
        &self,
        _user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>> {
        Ok(HashMap::new())
    }

    async fn admin_census(&self) -> AppResult<AdminCensus> {
        Ok(AdminCensus::default())
    }

    async fn apply_access_change(
        &self,
        _change: AccessChange,
        _guard: AccessGuard,
    ) -> AppResult<AccessChangeOutcome> {
        Err(AppError::Repository(
            "permission group storage is not configured".into(),
        ))
    }
}

/// The name as compared for uniqueness: trimmed and case-folded.
pub fn group_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}
