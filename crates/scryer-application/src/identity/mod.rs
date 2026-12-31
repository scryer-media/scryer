//! Identity: who holds which permissions, and every change to that.
//!
//! Users and groups each hold one [`PermissionSet`]. Effective permissions
//! are worked out in one place, [`authorization`], from a user's own set and
//! their groups' sets. Every change that can grant or take away access runs
//! through [`AccessRepository::apply_access_change`] with the administrator
//! guard checked inside the same write, and the users it reports as affected
//! have their live connections closed here, whoever asked for the change.

pub(crate) mod authorization;
mod callers;
mod credentials;
mod groups;
mod guard;
mod key_limits;
mod loaded_accounts;
pub mod oidc;
pub mod paired_devices;
pub mod pairing;
pub mod refusal;
#[cfg(all(test, unit_test_group = "4"))]
mod source_check_tests;
mod stored_work;
mod watched_stores;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use scryer_domain::{
    AppPermissionMask, GroupMembershipSource, LibraryPermissionMask, PermissionGroup,
    PermissionSet, User, UserLoginStatus,
};

use crate::{AppError, AppResult, AppUseCase};

pub use callers::signed_in_with_single_sign_on;
pub use callers::{
    AdmittedKey, CallerCredential, CallerRequestFacts, IdentifiedCaller, OAuthAuthorizer,
    OAuthAuthorizerCredential, OAuthAuthorizerRefusal, is_api_key_credential,
    restrict_to_api_key_access, restrict_to_oauth_access, same_permissions,
};
pub(crate) use callers::{
    keep_sign_in_place, mark_signed_in_with, session_sign_in_of, single_sign_on_person,
};
pub use guard::{AccessGuard, AdminCensus, AdminCensusEntry, GrantLimit, GrantedSets};
pub(crate) use guard::{GuardRefusals, admin_guard};
pub(crate) use key_limits::set_key_limit;
pub use key_limits::{everything_held_by, never_on_a_key};
pub(crate) use loaded_accounts::LoadedAccounts;
pub use stored_work::{WorkOwner, is_scryer, scryer_caller};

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

/// A group's name, description and permissions, as a client sends them and
/// as they are written once checked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupDraft {
    pub name: String,
    pub description: String,
    pub permissions: PermissionSet,
}

/// One change that can grant or take away access. Each runs in one write
/// with the administrator guard.
#[derive(Clone, Debug)]
pub enum AccessChange {
    CreateGroup {
        group_id: String,
        group: GroupDraft,
    },
    UpdateGroup {
        group_id: String,
        group: GroupDraft,
    },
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
    /// Replace the user's own app permissions; their library permissions stay.
    SetUserAppPermissions {
        user_id: String,
        permissions: AppPermissionMask,
    },
    /// Replace the user's own library rows with these; their app and
    /// all-libraries permissions stay.
    SetUserLibraryPermissions {
        user_id: String,
        libraries: BTreeMap<String, LibraryPermissionMask>,
    },
    /// Replace the user's whole own set.
    SetUserPermissions {
        user_id: String,
        permissions: PermissionSet,
    },
    SetUserLoginStatus {
        user_id: String,
        status: UserLoginStatus,
        auth_session_version: String,
    },
    DeleteUser {
        user_id: String,
    },
    /// Make the user's memberships from this single sign-on provider
    /// exactly `group_ids`, when given, and add these manual memberships.
    /// Nothing is written when both already hold.
    SyncOidcMemberships {
        user_id: String,
        provider_id: String,
        group_ids: Option<Vec<String>>,
        add_manual_group_ids: Vec<String>,
    },
    /// Replace the provider's group mappings, and remove the memberships it
    /// set in groups no mapping leads to any more.
    SetOidcGroupMappings {
        provider_id: String,
        mappings: Vec<oidc::OidcGroupMapping>,
    },
    /// Remove the provider with its links, mappings, claim links and the
    /// memberships it set.
    DeleteOidcProvider {
        provider_id: String,
    },
    /// Give the provider a new issuer. Identities at the old issuer are
    /// other people, so its links and the memberships it set are removed.
    ChangeOidcIssuer {
        provider_id: String,
        issuer: String,
    },
    /// Remove one single sign-on link and the memberships the provider set
    /// for its user, keeping the user a way to sign in.
    UnlinkOidcIdentity {
        account_id: String,
    },
}

/// Whose permissions a change sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrantScope<'a> {
    /// These users' effective permissions.
    Users(&'a [String]),
    /// What this group grants, to its members now and later.
    Group(&'a str),
    /// The change sets nobody's permissions here.
    Nothing,
}

/// Whom a change alters without naming them: through their group, or by
/// removing what ties them to a provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegroupedMembers<'a> {
    /// Nobody beyond the users the change names.
    Nobody,
    /// Everyone belonging to this group.
    OfGroup(&'a str),
    /// Everyone holding a membership this provider set in a group outside
    /// `kept_group_ids`.
    FromProvider {
        provider_id: &'a str,
        kept_group_ids: BTreeSet<&'a str>,
    },
    /// Everyone tied to this provider: holding a link to it, or any
    /// membership it set.
    OfProvider(&'a str),
}

impl AccessChange {
    /// Whose permissions this change sets, so the store reads only those to
    /// check the change against what its actor holds. The actor must hold
    /// everything each of these users holds.
    pub fn grant_scope(&self) -> GrantScope<'_> {
        match self {
            Self::CreateGroup { group_id, .. } | Self::UpdateGroup { group_id, .. } => {
                GrantScope::Group(group_id)
            }
            Self::AddGroupMembers { user_ids, .. } | Self::RemoveGroupMembers { user_ids, .. } => {
                GrantScope::Users(user_ids)
            }
            Self::SetUserManualGroups { user_id, .. }
            | Self::SetUserAppPermissions { user_id, .. }
            | Self::SetUserLibraryPermissions { user_id, .. }
            | Self::SetUserPermissions { user_id, .. }
            | Self::SyncOidcMemberships { user_id, .. } => {
                GrantScope::Users(std::slice::from_ref(user_id))
            }
            // A mapping gives a membership only at a later sign-in; the
            // groups it leads to are checked when it is saved. Whoever
            // loses a membership or a link is in `regrouped_members`.
            Self::DeleteGroup { .. }
            | Self::SetUserLoginStatus { .. }
            | Self::DeleteUser { .. }
            | Self::SetOidcGroupMappings { .. }
            | Self::DeleteOidcProvider { .. }
            | Self::ChangeOidcIssuer { .. }
            | Self::UnlinkOidcIdentity { .. } => GrantScope::Nothing,
        }
    }

    /// Whose permissions, memberships or provider links this change alters
    /// without naming them, given what the changed group grants now. The actor must hold
    /// everything each of them holds. A new name or description alters
    /// nobody's permissions, and mappings that still lead to a group leave
    /// the memberships in it.
    pub fn regrouped_members(&self, granted_now: &PermissionSet) -> RegroupedMembers<'_> {
        match self {
            Self::UpdateGroup { group_id, group } => {
                if group.permissions.clone().normalized_for_storage() == *granted_now {
                    RegroupedMembers::Nobody
                } else {
                    RegroupedMembers::OfGroup(group_id)
                }
            }
            Self::DeleteGroup { group_id } => RegroupedMembers::OfGroup(group_id),
            Self::SetOidcGroupMappings {
                provider_id,
                mappings,
            } => RegroupedMembers::FromProvider {
                provider_id,
                kept_group_ids: mappings
                    .iter()
                    .map(|mapping| mapping.group_id.as_str())
                    .collect(),
            },
            Self::DeleteOidcProvider { provider_id }
            | Self::ChangeOidcIssuer { provider_id, .. } => {
                RegroupedMembers::OfProvider(provider_id)
            }
            // A new group has no members.
            Self::CreateGroup { .. }
            | Self::AddGroupMembers { .. }
            | Self::RemoveGroupMembers { .. }
            | Self::SetUserManualGroups { .. }
            | Self::SetUserAppPermissions { .. }
            | Self::SetUserLibraryPermissions { .. }
            | Self::SetUserPermissions { .. }
            | Self::SetUserLoginStatus { .. }
            | Self::DeleteUser { .. }
            | Self::SyncOidcMemberships { .. }
            | Self::UnlinkOidcIdentity { .. } => RegroupedMembers::Nobody,
        }
    }
}

/// What an applied [`AccessChange`] touched.
#[derive(Clone, Debug, Default)]
pub struct AccessChangeOutcome {
    /// Users whose effective permissions may have changed.
    pub affected_user_ids: Vec<String>,
    /// The user as stored after a login status change.
    pub user: Option<User>,
}

/// A user's own set and what their groups grant together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserPermissionSets {
    pub own: PermissionSet,
    pub groups: PermissionSet,
}

/// The parts of a group list a caller wants read besides the groups'
/// names and masks. What is not asked for is left `None` or empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupListParts {
    pub total: bool,
    pub member_counts: bool,
    pub library_rows: bool,
}

/// The parts of a member list a caller wants read besides the members.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberListParts {
    pub total: bool,
    pub sources: bool,
}

/// A group in a list, with how many users belong to it when asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupListEntry {
    pub group: PermissionGroup,
    pub member_count: Option<i64>,
}

/// One page of groups, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupPage {
    pub groups: Vec<GroupListEntry>,
    pub total: Option<i64>,
}

/// A member of a group, with every source the membership comes from when
/// asked.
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
    pub total: Option<i64>,
}

/// A group a user belongs to, from one source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserGroupMembership {
    pub group_id: String,
    pub group_name: String,
    pub source: GroupMembershipSource,
}

/// The identity store's access side: permission sets, groups, memberships,
/// the administrator census and the guarded write.
#[async_trait]
pub trait AccessRepository: Send + Sync {
    /// Each user's own set and their groups' sets added together, keyed by
    /// user id; users holding nothing are absent. Reads a fixed number of
    /// statements per bind-safe chunk of ids.
    async fn permission_sets_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, UserPermissionSets>>;

    /// One page of groups by name, reading only the `parts` asked for.
    async fn list_groups(
        &self,
        limit: usize,
        offset: usize,
        parts: GroupListParts,
    ) -> AppResult<GroupPage>;

    /// The groups with these ids, with all their permissions; unknown ids
    /// are absent. Reads a fixed number of statements per bind-safe chunk.
    async fn groups_by_ids(&self, group_ids: &[String]) -> AppResult<Vec<PermissionGroup>>;

    /// One page of a group's members by username, reading only the `parts`
    /// asked for. An unknown group is refused as not found.
    async fn list_group_members(
        &self,
        group_id: &str,
        limit: usize,
        offset: usize,
        parts: MemberListParts,
    ) -> AppResult<GroupMemberPage>;

    /// Each user's memberships, by group name then source, keyed by user id.
    async fn group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>>;

    /// Every user who holds at least one app permission, of their own or
    /// from a group.
    async fn admin_census(&self) -> AppResult<AdminCensus>;

    /// Apply one change and check `guard` against the administrators before
    /// and after it, in the same write. A refusal from the guard leaves
    /// nothing changed. Two changes never pass the guard against the same
    /// starting state. When the guard has a grant limit, the sets in the
    /// change's [`GrantScope`] are read before and after and checked too, and
    /// so is the rank of everyone whose permissions the change alters.
    async fn apply_access_change(
        &self,
        change: AccessChange,
        guard: AccessGuard,
    ) -> AppResult<AccessChangeOutcome>;
}

/// The repository of an assembly with no access storage: nobody holds
/// anything, and no access change can be applied.
pub struct NullAccessRepository;

#[async_trait]
impl AccessRepository for NullAccessRepository {
    async fn permission_sets_for_users(
        &self,
        _user_ids: &[String],
    ) -> AppResult<HashMap<String, UserPermissionSets>> {
        Ok(HashMap::new())
    }

    async fn list_groups(
        &self,
        _limit: usize,
        _offset: usize,
        _parts: GroupListParts,
    ) -> AppResult<GroupPage> {
        Ok(GroupPage::default())
    }

    async fn groups_by_ids(&self, _group_ids: &[String]) -> AppResult<Vec<PermissionGroup>> {
        Ok(Vec::new())
    }

    async fn list_group_members(
        &self,
        _group_id: &str,
        _limit: usize,
        _offset: usize,
        _parts: MemberListParts,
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
            "access storage is not configured".into(),
        ))
    }
}

/// The name as compared for uniqueness: trimmed and case-folded.
pub fn group_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Closes a user's live connections, so they reconnect with their current
/// permissions. The interface layer provides it.
pub trait ConnectionRevoker: Send + Sync {
    fn revoke_user_connections(&self, user_id: &str);
}

/// Where the application finds the [`ConnectionRevoker`] once the interface
/// layer has registered one. Until then nothing is closed.
#[derive(Clone, Default)]
pub struct ConnectionRevocation(Arc<RwLock<Option<Arc<dyn ConnectionRevoker>>>>);

impl ConnectionRevocation {
    pub fn set(&self, revoker: Arc<dyn ConnectionRevoker>) {
        *self.0.write().expect("connection revoker lock poisoned") = Some(revoker);
    }

    fn revoke(&self, user_ids: &[String]) {
        let revoker = self
            .0
            .read()
            .expect("connection revoker lock poisoned")
            .clone();
        if let Some(revoker) = revoker {
            for user_id in user_ids {
                revoker.revoke_user_connections(user_id);
            }
        }
    }
}

impl AppUseCase {
    /// Register what closes users' live connections after their access
    /// changes.
    pub fn set_connection_revoker(&self, revoker: Arc<dyn ConnectionRevoker>) {
        self.runtime.security.connection_revocation.set(revoker);
    }

    /// Close a user's live connections: a session they were opened with has
    /// ended. A connection whose session still stands opens again.
    pub(crate) fn close_user_connections(&self, user_id: &str) {
        self.runtime
            .security
            .connection_revocation
            .revoke(&[user_id.to_string()]);
    }

    /// Apply one access change under the administrator guard, then close the
    /// live connections of every user it affected. Every change to who holds
    /// what goes through here. A change an actor makes gives nobody a
    /// permission the actor does not hold, unless they had it already, and
    /// alters the permissions of nobody else who holds more than the actor.
    ///
    /// The guard counts administrators who can sign in with a password while
    /// form login is on in saved settings, or when `form_login_enabled` says
    /// it is on for this process.
    pub(crate) async fn apply_access_change<
        R: crate::reason_codes::IntoReasonCode + Copy + Send + Sync + 'static,
    >(
        &self,
        actor: Option<&User>,
        change: AccessChange,
        refusals: GuardRefusals<R>,
        form_login_enabled: bool,
    ) -> AppResult<AccessChangeOutcome> {
        let form_login_enabled =
            form_login_enabled || self.load_security_settings().await?.form_login_enabled;
        // Scryer's own changes have no actor and no limit.
        let grant_limit = match actor {
            Some(actor) => self.grant_limit_for(actor).await?,
            None => None,
        };
        let guard = admin_guard(
            actor.map(|actor| actor.id.clone()),
            form_login_enabled,
            refusals,
        )
        .with_grant_limit(grant_limit);
        let outcome = self
            .services
            .identity
            .access
            .apply_access_change(change, guard)
            .await?;
        self.runtime
            .security
            .connection_revocation
            .revoke(&outcome.affected_user_ids);
        Ok(outcome)
    }

    /// Every app permission, and every library permission on every library
    /// that exists now.
    pub(crate) async fn administrator_permission_set(&self) -> AppResult<PermissionSet> {
        let admin = authorization::administrator_authorization();
        Ok(PermissionSet {
            app: admin.app,
            all_libraries: scryer_domain::LibraryPermissionMask::NONE,
            libraries: self
                .services
                .catalog
                .libraries
                .list(None)
                .await?
                .into_iter()
                .map(|library| (library.id, admin.default_library))
                .collect(),
        }
        .normalized_for_storage())
    }

    /// Make the user's own set exactly `permissions`. Reads first and
    /// changes nothing, so revokes nothing, when it already is.
    pub(crate) async fn ensure_user_own_permissions<
        R: crate::reason_codes::IntoReasonCode + Copy + Send + Sync + 'static,
    >(
        &self,
        user_id: &str,
        permissions: PermissionSet,
        refusals: GuardRefusals<R>,
    ) -> AppResult<()> {
        let permissions = permissions.normalized_for_storage();
        let own = self
            .services
            .identity
            .access
            .permission_sets_for_users(&[user_id.to_string()])
            .await?
            .remove(user_id)
            .map(|sets| sets.own)
            .unwrap_or_default();
        if own == permissions {
            return Ok(());
        }
        self.apply_access_change(
            None,
            AccessChange::SetUserPermissions {
                user_id: user_id.to_string(),
                permissions,
            },
            refusals,
            false,
        )
        .await?;
        Ok(())
    }

    /// Whether an administrator holding every app permission can sign in
    /// with a password.
    pub async fn usable_admin_login_exists(&self) -> AppResult<bool> {
        Ok(self
            .services
            .identity
            .access
            .admin_census()
            .await?
            .has_usable_full_admin())
    }
}
