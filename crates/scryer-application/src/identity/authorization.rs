use std::collections::HashMap;

use scryer_domain::{
    ActorCapability, ActorCapabilityMask, AppPermission, AppPermissionMask, CallerKind,
    LibraryPermission, LibraryPermissionMask, MediaFacet, PermissionSet, User, UserAuthorization,
};

use super::UserPermissionSets;
use crate::{AppError, AppResult, AppUseCase};

crate::reason_codes! {
    /// Every reason a permission check can refuse with.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum AuthorizationReason {
        /// You do not have permission to perform this action.
        ActionPermissionDenied => "AUTHORIZATION_ACTION_PERMISSION_DENIED",
        /// You do not have access to this library.
        LibraryAccessDenied => "AUTHORIZATION_LIBRARY_ACCESS_DENIED",
    }
}

/// What a set grants on every library: its all-libraries mask, and every
/// library permission if the set grants Manage Permissions.
fn everywhere(set: &PermissionSet) -> LibraryPermissionMask {
    let mut mask = set.all_libraries;
    if set.app.contains(AppPermissionMask::MANAGE_PERMISSIONS) {
        mask.insert(UserAuthorization::full_admin().default_library);
    }
    mask
}

/// A user's effective authorization from their own set and their groups'
/// sets. The one place permissions are turned into an authorization.
///
/// ```text
/// own(library)   = the own row for the library, or else own all-libraries
///                  | every library permission, if the own set has Manage Permissions
/// group(library) = the groups' rows for the library | their all-libraries masks
///                  | every library permission, if a group has Manage Permissions
/// library        = own(library) | group(library)
/// app            = own app | every group's app
/// ```
///
/// Only an own row replaces the own default on its library, which keeps an
/// administrator's narrower row for one library. A group only ever adds: its
/// row never replaces anything, and an own row never hides what a group
/// grants on every library. Masks are added as stored: every check expands
/// what a mask implies, and expanding a union expands each part, so a user
/// in no group keeps exactly the masks stored for them.
pub(super) fn build_authorization(sets: &UserPermissionSets) -> UserAuthorization {
    let own_default = everywhere(&sets.own);
    let group_default = everywhere(&sets.groups);
    let library_ids = sets
        .own
        .libraries
        .keys()
        .chain(sets.groups.libraries.keys());
    let mut libraries = HashMap::new();
    for library_id in library_ids {
        if libraries.contains_key(library_id) {
            continue;
        }
        let mut mask = sets
            .own
            .libraries
            .get(library_id)
            .copied()
            .unwrap_or(own_default);
        mask.insert(group_default);
        if let Some(group) = sets.groups.libraries.get(library_id) {
            mask.insert(*group);
        }
        libraries.insert(library_id.clone(), mask);
    }
    let mut default_library = own_default;
    default_library.insert(group_default);
    let mut app = sets.own.app;
    app.insert(sets.groups.app);
    UserAuthorization {
        app,
        libraries,
        default_library,
        actor_capabilities: ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        login_status: Default::default(),
        loaded: true,
        caller: Default::default(),
    }
}

/// The user holding what is stored for them, less what their kind of caller
/// and credential take away. The user's login status and caller stay.
fn with_stored_authorization(mut user: User, stored: UserAuthorization) -> User {
    let login_status = user.login_status();
    let caller = std::mem::take(&mut user.authorization.caller);
    user.authorization = stored;
    user.set_login_status(login_status);
    // A reload keeps what the caller's kind and credential take away, so
    // code that loads the owner again cannot drop it.
    if let Some(limit) = caller.limit.as_deref() {
        super::key_limits::apply_key_limit(&mut user.authorization, limit);
    }
    match caller.identity.kind {
        CallerKind::ApiKey => super::restrict_to_api_key_access(&mut user),
        CallerKind::OAuthClient => super::restrict_to_oauth_access(&mut user),
        CallerKind::Person
        | CallerKind::AccessWithoutLogin
        | CallerKind::IndexerClient
        | CallerKind::Scryer => {}
    }
    user.authorization.caller = caller;
    user
}

fn permission_allows_app_library_override(permission: LibraryPermission) -> bool {
    !matches!(
        permission,
        LibraryPermission::Request
            | LibraryPermission::AutoApproveRequests
            | LibraryPermission::ManageTitles
    )
}

/// Everything a stored library mask holds in effect: what it implies, and
/// what Manage Catalog Settings gives on every library.
pub(super) fn held_library_mask(
    app: AppPermissionMask,
    stored: LibraryPermissionMask,
) -> LibraryPermissionMask {
    let mut mask = stored.with_request_shadowing();
    if app.contains(AppPermissionMask::MANAGE_CATALOG_SETTINGS) {
        mask.insert(LibraryPermissionMask::from_permissions(
            administrator_authorization()
                .default_library
                .to_permissions()
                .into_iter()
                .filter(|permission| permission_allows_app_library_override(*permission)),
        ));
    }
    mask
}

/// The one rule for library access.
///
/// Every listing, filter, and per-library check in the application resolves
/// through this function, so an actor who can see a library on one surface
/// can act on it on every other. An explicit grant row wins; otherwise the
/// actor's default-library mask applies (full for permission administrators,
/// see [`AppUseCase::load_user_authorization`]); otherwise catalog
/// administrators pass for every permission that is not request- or
/// title-management-scoped.
pub(crate) fn effective_library_permission(
    authorization: &UserAuthorization,
    library_id: &str,
    permission: LibraryPermission,
) -> bool {
    authorization.has_library_permission(library_id, permission)
        || (authorization
            .app
            .contains(AppPermissionMask::MANAGE_CATALOG_SETTINGS)
            && permission_allows_app_library_override(permission)
            && super::key_limits::limit_allows_library(authorization, library_id, permission))
}

/// Whether `allowed` holds for some library: one granted by name, or any
/// other through the access every library gets.
pub(crate) fn effective_library_access_anywhere(
    authorization: &UserAuthorization,
    allowed: impl Fn(&UserAuthorization, &str) -> bool,
) -> bool {
    if authorization
        .libraries
        .keys()
        .any(|library_id| allowed(authorization, library_id))
    {
        return true;
    }
    let unnamed = UserAuthorization {
        libraries: std::collections::HashMap::new(),
        ..authorization.clone()
    };
    allowed(&unnamed, "")
}

/// A caller whose permissions are loaded and are none.
#[cfg(test)]
pub(crate) fn caller_without_permissions(username: &str) -> User {
    User {
        authorization: UserAuthorization {
            loaded: true,
            ..Default::default()
        },
        ..User::new_admin(username)
    }
}

/// The one administrator: every app permission, and every library
/// permission on every library. Accounts and Scryer's own caller are built
/// from this alone.
pub(crate) fn administrator_authorization() -> UserAuthorization {
    UserAuthorization::full_admin()
}

/// A new administrator account, before it is stored.
pub(crate) fn administrator_account(
    id: String,
    username: String,
    password_hash: Option<String>,
    password_change_required: bool,
    account_kind: scryer_domain::UserAccountKind,
) -> scryer_domain::User {
    scryer_domain::User {
        id,
        username,
        password_hash,
        password_change_required,
        account_kind,
        authorization: administrator_authorization(),
    }
}

/// True when the authorization holds every app permission there is.
pub(crate) fn holds_every_app_permission(authorization: &UserAuthorization) -> bool {
    authorization.app.contains(AppPermissionMask::ALL)
}

/// True when the authorization holds every app permission an administrator
/// holds.
pub(crate) fn holds_every_administrator_app_permission(authorization: &UserAuthorization) -> bool {
    authorization
        .app
        .contains(administrator_authorization().app)
}

/// The one rule for privileged library access: where a library's media lives
/// on disk, how it was acquired, and its history.
///
/// Holding `View` on a library lets an actor browse its catalog. Paths,
/// release provenance, scoring, queue, wanted and history data are reserved
/// for actors who can manage the library's titles or the library itself, and
/// for system or catalog administrators. Full administrators hold
/// `ManageTitles` through their default-library mask, so the library check
/// covers them.
pub(crate) fn privileged_library_access(
    authorization: &UserAuthorization,
    library_id: &str,
) -> bool {
    effective_library_permission(authorization, library_id, LibraryPermission::ManageTitles)
        || effective_library_permission(authorization, library_id, LibraryPermission::ManageLibrary)
        || (authorization.has_any_app_permission(AppPermissionMask::from_permissions([
            AppPermission::ManageSystemSettings,
            AppPermission::ManageCatalogSettings,
        ])) && super::key_limits::limit_allows_library(
            authorization,
            library_id,
            LibraryPermission::View,
        ))
}

fn default_library_ids(facet: Option<MediaFacet>) -> Vec<String> {
    match facet {
        Some(facet) => vec![scryer_domain::default_library_id_for_facet(&facet)],
        None => crate::facet_definitions()
            .iter()
            .map(|definition| scryer_domain::default_library_id_for_facet(&definition.facet))
            .collect(),
    }
}

impl AppUseCase {
    /// Each user's own set and their groups' sets, keyed by user id, in a
    /// fixed number of reads. Users holding nothing are absent. The caller
    /// has already decided the actor may see these users.
    pub async fn user_permission_sets(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, UserPermissionSets>> {
        self.services
            .identity
            .access
            .permission_sets_for_users(user_ids)
            .await
    }

    /// The user's effective authorization: their own permissions and
    /// everything their groups grant. Every check uses this.
    pub async fn load_user_authorization(&self, actor: &User) -> AppResult<UserAuthorization> {
        Ok(self
            .attach_user_authorization(actor.clone())
            .await?
            .authorization)
    }

    /// The user with their effective authorization, from memory when nothing
    /// that decides access was written since it was last read.
    pub async fn attach_user_authorization(&self, actor: User) -> AppResult<User> {
        let stored = self
            .services
            .identity
            .loaded_accounts
            .permissions(&actor.id, || async {
                let mut sets = self
                    .user_permission_sets(std::slice::from_ref(&actor.id))
                    .await?;
                Ok(build_authorization(
                    &sets.remove(&actor.id).unwrap_or_default(),
                ))
            })
            .await?;
        Ok(with_stored_authorization(actor, stored))
    }

    /// [`Self::attach_user_authorization`] for several users, in one read of
    /// the store.
    pub async fn attach_users_authorization(&self, users: Vec<User>) -> AppResult<Vec<User>> {
        let user_ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
        let mut sets = self.user_permission_sets(&user_ids).await?;
        Ok(users
            .into_iter()
            .map(|user| {
                let stored = build_authorization(&sets.remove(&user.id).unwrap_or_default());
                with_stored_authorization(user, stored)
            })
            .collect())
    }

    pub(crate) async fn authorization_for_actor(
        &self,
        actor: &User,
    ) -> AppResult<UserAuthorization> {
        if actor.authorization.loaded {
            Ok(actor.authorization.clone())
        } else {
            self.load_user_authorization(actor).await
        }
    }

    /// What this caller may give; `None` when nothing is above them.
    pub(crate) async fn grant_limit_for(
        &self,
        actor: &User,
    ) -> AppResult<Option<super::guard::GrantLimit>> {
        Ok(super::guard::GrantLimit::of(
            actor.id.clone(),
            self.authorization_for_actor(actor).await?,
        ))
    }

    /// Refuses unless the actor holds everything the target user holds,
    /// their groups included. Every operation on another user's
    /// credentials, factors, sign-in methods, login status or existence asks
    /// this after the actor's own permission check; a change to their
    /// permissions or groups is checked inside its own write. Someone acting on
    /// themself passes; the operation's own rules decide there. One read of
    /// the target's stored permissions, never a cached one.
    pub(crate) async fn require_may_manage_user(
        &self,
        actor: &User,
        target_user_id: &str,
    ) -> AppResult<()> {
        if actor.id == target_user_id {
            return Ok(());
        }
        self.require_may_manage_users(actor, &[target_user_id.to_string()])
            .await
    }

    /// [`Self::require_may_manage_user`] for every one of these users, in one
    /// read of their stored permissions.
    pub(crate) async fn require_may_manage_users(
        &self,
        actor: &User,
        target_user_ids: &[String],
    ) -> AppResult<()> {
        if target_user_ids.is_empty() {
            return Ok(());
        }
        let Some(limit) = self.grant_limit_for(actor).await? else {
            return Ok(());
        };
        // A user with no stored set is absent, and holds nothing.
        limit.check_rank(&self.user_permission_sets(target_user_ids).await?)
    }

    /// Refuses unless the actor holds every permission an administrator
    /// holds. Asked before a setting starts admitting callers as the default
    /// administrator.
    pub(crate) async fn require_may_grant_administrator(&self, actor: &User) -> AppResult<()> {
        match self.grant_limit_for(actor).await? {
            Some(_) => Err(super::guard::grant_exceeds_actor()),
            None => Ok(()),
        }
    }

    /// Refuses unless the actor holds everything `after` grants beyond
    /// `before`: a new user's own set, or what a setting gives new users.
    pub(crate) async fn require_may_grant(
        &self,
        actor: &User,
        before: &PermissionSet,
        after: &PermissionSet,
    ) -> AppResult<()> {
        match self.grant_limit_for(actor).await? {
            Some(limit) => limit.check_set(before, after),
            None => Ok(()),
        }
    }

    /// Refuses unless the actor holds everything each of these groups
    /// grants. Asked before a setting starts leading people into them.
    pub(super) async fn require_may_grant_groups(
        &self,
        actor: &User,
        group_ids: &[String],
    ) -> AppResult<()> {
        if group_ids.is_empty() {
            return Ok(());
        }
        let Some(limit) = self.grant_limit_for(actor).await? else {
            return Ok(());
        };
        let groups = self.permission_groups_by_ids(group_ids).await?;
        groups
            .iter()
            .try_for_each(|group| limit.check_set(&PermissionSet::default(), &group.permissions))
    }

    pub async fn require_app_permission(
        &self,
        actor: &User,
        permission: AppPermission,
    ) -> AppResult<()> {
        let authorization = self.authorization_for_actor(actor).await?;
        let required = AppPermissionMask::from_permission(permission);
        if authorization.app.contains(required) {
            Ok(())
        } else if super::key_limits::limit_refuses_app(&authorization, required) {
            Err(super::key_limits::outside_key_permissions())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::ActionPermissionDenied,
                "You do not have permission to perform this action".to_string(),
            ))
        }
    }

    pub async fn require_actor_capability(
        &self,
        actor: &User,
        capability: ActorCapability,
    ) -> AppResult<()> {
        let authorization = self.authorization_for_actor(actor).await?;
        if authorization
            .actor_capabilities
            .contains(ActorCapabilityMask::from_capability(capability))
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::ActionPermissionDenied,
                "You do not have permission to perform this action".to_string(),
            ))
        }
    }

    pub async fn has_app_permission(
        &self,
        actor: &User,
        permission: AppPermission,
    ) -> AppResult<bool> {
        Ok(self
            .authorization_for_actor(actor)
            .await?
            .has_app_permission(permission))
    }

    pub async fn has_any_app_permission(
        &self,
        actor: &User,
        permissions: AppPermissionMask,
    ) -> AppResult<bool> {
        Ok(self
            .authorization_for_actor(actor)
            .await?
            .has_any_app_permission(permissions))
    }

    pub async fn require_library_settings_read_permission(&self, actor: &User) -> AppResult<()> {
        let app_permissions = AppPermissionMask::from_permissions([
            AppPermission::ManageSystemSettings,
            AppPermission::ManageCatalogSettings,
        ]);
        if self.has_any_app_permission(actor, app_permissions).await?
            || self
                .has_any_library_permission(actor, LibraryPermission::ManageLibrary)
                .await?
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::ActionPermissionDenied,
                "You do not have permission to perform this action".to_string(),
            ))
        }
    }

    pub async fn require_library_permission(
        &self,
        actor: &User,
        library_id: &str,
        permission: LibraryPermission,
    ) -> AppResult<()> {
        let authorization = self.authorization_for_actor(actor).await?;
        if effective_library_permission(&authorization, library_id, permission) {
            Ok(())
        } else if !super::key_limits::limit_allows_library(&authorization, library_id, permission) {
            Err(super::key_limits::outside_key_permissions())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ))
        }
    }

    pub async fn has_library_permission(
        &self,
        actor: &User,
        library_id: &str,
        permission: LibraryPermission,
    ) -> AppResult<bool> {
        let authorization = self.authorization_for_actor(actor).await?;
        Ok(effective_library_permission(
            &authorization,
            library_id,
            permission,
        ))
    }

    pub async fn has_any_library_permission(
        &self,
        actor: &User,
        permission: LibraryPermission,
    ) -> AppResult<bool> {
        Ok(!self
            .authorized_library_ids(actor, None, permission)
            .await?
            .is_empty())
    }

    /// The libraries the actor holds `permission` on, in catalog order.
    pub async fn list_libraries_for_permission(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        permission: LibraryPermission,
    ) -> AppResult<Vec<scryer_domain::Library>> {
        let libraries = self.services.catalog.libraries.list(facet).await?;
        let authorization = self.authorization_for_actor(actor).await?;
        Ok(libraries
            .into_iter()
            .filter(|library| effective_library_permission(&authorization, &library.id, permission))
            .collect())
    }

    /// The facets whose catalog the actor has a use for: View, Request,
    /// Manage Titles or Manage Library on at least one of its libraries, in
    /// facet order. One library listing answers every facet.
    pub async fn viewable_facets(&self, actor: &User) -> AppResult<Vec<MediaFacet>> {
        const CATALOG_PERMISSIONS: [LibraryPermission; 4] = [
            LibraryPermission::View,
            LibraryPermission::Request,
            LibraryPermission::ManageTitles,
            LibraryPermission::ManageLibrary,
        ];
        let libraries = self.services.catalog.libraries.list(None).await?;
        let authorization = self.authorization_for_actor(actor).await?;
        // Before any library row exists the built-in default libraries stand
        // in, as they do for every other permission check.
        let candidates = if libraries.is_empty() {
            crate::facet_definitions()
                .iter()
                .map(|definition| {
                    let facet = definition.facet.clone();
                    let id = scryer_domain::default_library_id_for_facet(&facet);
                    (facet, id)
                })
                .collect::<Vec<_>>()
        } else {
            libraries
                .into_iter()
                .map(|library| (library.facet, library.id))
                .collect()
        };
        let mut viewable = Vec::new();
        for definition in crate::facet_definitions() {
            let facet = &definition.facet;
            let usable = candidates.iter().any(|(library_facet, library_id)| {
                library_facet == facet
                    && CATALOG_PERMISSIONS.iter().any(|permission| {
                        effective_library_permission(&authorization, library_id, *permission)
                    })
            });
            if usable {
                viewable.push(facet.clone());
            }
        }
        Ok(viewable)
    }

    /// The library ids a permission check resolves against, before any actor is
    /// considered. Before any library row exists the built-in default library
    /// ids stand in, so bootstrap-time callers still resolve a scope.
    ///
    /// Held apart from [`Self::authorized_library_ids`] so a caller that
    /// filters many actors against the same catalog — the navigation badge
    /// counts — can read it once instead of per actor.
    pub(crate) async fn permission_candidate_library_ids(
        &self,
        facet: Option<MediaFacet>,
    ) -> AppResult<Vec<String>> {
        let libraries = self.services.catalog.libraries.list(facet.clone()).await?;
        Ok(if libraries.is_empty() {
            default_library_ids(facet)
        } else {
            libraries.into_iter().map(|library| library.id).collect()
        })
    }

    /// Whether the actor holds privileged access to `library_id`; see
    /// [`privileged_library_access`].
    pub async fn has_privileged_library_access(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<bool> {
        let authorization = self.authorization_for_actor(actor).await?;
        Ok(privileged_library_access(&authorization, library_id))
    }

    /// Ids of the libraries the actor holds privileged access to; see
    /// [`privileged_library_access`]. Batch callers read this once and filter
    /// or redact per library.
    pub async fn privileged_library_ids(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
    ) -> AppResult<Vec<String>> {
        let candidates = self.permission_candidate_library_ids(facet).await?;
        let authorization = self.authorization_for_actor(actor).await?;
        Ok(candidates
            .into_iter()
            .filter(|library_id| privileged_library_access(&authorization, library_id))
            .collect())
    }

    /// Refuses with `LIBRARY_ACCESS_DENIED` unless the actor holds privileged
    /// access to `library_id`.
    pub async fn require_privileged_library_access(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<()> {
        if self
            .has_privileged_library_access(actor, library_id)
            .await?
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ))
        }
    }

    /// [`Self::privileged_library_ids`] for a root listing: refuses with
    /// `LIBRARY_ACCESS_DENIED` when the actor holds privileged access to no
    /// library at all, so a viewer is told the surface is closed rather than
    /// handed an empty page.
    pub async fn require_privileged_library_ids(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
    ) -> AppResult<Vec<String>> {
        let library_ids = self.privileged_library_ids(actor, facet).await?;
        if library_ids.is_empty() {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ))
        } else {
            Ok(library_ids)
        }
    }

    /// Media files of one library as the actor may see them: unchanged with
    /// privileged access, otherwise each one
    /// [redacted](crate::TitleMediaFile::redacted_for_viewer).
    pub(crate) async fn redact_media_files_for_library(
        &self,
        actor: &User,
        library_id: &str,
        files: Vec<crate::TitleMediaFile>,
    ) -> AppResult<Vec<crate::TitleMediaFile>> {
        if self
            .has_privileged_library_access(actor, library_id)
            .await?
        {
            Ok(files)
        } else {
            Ok(files
                .into_iter()
                .map(crate::TitleMediaFile::redacted_for_viewer)
                .collect())
        }
    }

    /// Ids of the libraries the actor holds `permission` on.
    pub async fn authorized_library_ids(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
        permission: LibraryPermission,
    ) -> AppResult<Vec<String>> {
        Ok(self
            .library_permission_context(actor, facet)
            .await?
            .library_ids(permission))
    }

    /// The libraries and the actor's authorization, read once so a caller
    /// that needs several permissions filters them without reading either
    /// again.
    pub(crate) async fn library_permission_context(
        &self,
        actor: &User,
        facet: Option<MediaFacet>,
    ) -> AppResult<LibraryPermissionContext> {
        let libraries = self.services.catalog.libraries.list(facet.clone()).await?;
        let candidate_library_ids = if libraries.is_empty() {
            default_library_ids(facet)
        } else {
            libraries.iter().map(|library| library.id.clone()).collect()
        };
        Ok(LibraryPermissionContext {
            libraries,
            candidate_library_ids,
            authorization: self.authorization_for_actor(actor).await?,
        })
    }
}

/// What [`AppUseCase::library_permission_context`] read.
pub(crate) struct LibraryPermissionContext {
    pub(crate) libraries: Vec<scryer_domain::Library>,
    candidate_library_ids: Vec<String>,
    authorization: UserAuthorization,
}

impl LibraryPermissionContext {
    /// Whether the actor holds at least one of `permissions` on any library.
    pub(crate) fn has_any_library_with_any(&self, permissions: &[LibraryPermission]) -> bool {
        self.candidate_library_ids.iter().any(|library_id| {
            permissions.iter().any(|permission| {
                effective_library_permission(&self.authorization, library_id, *permission)
            })
        })
    }

    /// The stored libraries on which the actor holds at least one of
    /// `permissions`, in catalog order.
    pub(crate) fn libraries_with_any(
        &self,
        permissions: &[LibraryPermission],
    ) -> impl Iterator<Item = &scryer_domain::Library> {
        self.libraries.iter().filter(move |library| {
            permissions.iter().any(|permission| {
                effective_library_permission(&self.authorization, &library.id, *permission)
            })
        })
    }

    /// Whether the actor holds `permission` on `library_id`.
    pub(crate) fn allows(&self, library_id: &str, permission: LibraryPermission) -> bool {
        effective_library_permission(&self.authorization, library_id, permission)
    }

    /// Whether the actor holds `permission` on every library.
    pub(crate) fn allows_on_every_library(&self, permission: LibraryPermission) -> bool {
        self.candidate_library_ids.iter().all(|library_id| {
            effective_library_permission(&self.authorization, library_id, permission)
        })
    }

    /// [`AppUseCase::authorized_library_ids`] for `permission`.
    pub(crate) fn library_ids(&self, permission: LibraryPermission) -> Vec<String> {
        self.candidate_library_ids
            .iter()
            .filter(|library_id| {
                effective_library_permission(&self.authorization, library_id, permission)
            })
            .cloned()
            .collect()
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod group_merge_tests {
    use super::*;

    fn set(app: AppPermissionMask, rows: &[(&str, LibraryPermissionMask)]) -> PermissionSet {
        PermissionSet {
            app,
            libraries: rows
                .iter()
                .map(|(library_id, mask)| ((*library_id).to_string(), *mask))
                .collect(),
            ..PermissionSet::default()
        }
    }

    fn all_libraries(mask: LibraryPermissionMask) -> PermissionSet {
        PermissionSet {
            all_libraries: mask,
            ..PermissionSet::default()
        }
    }

    fn build(own: PermissionSet, groups: &[PermissionSet]) -> UserAuthorization {
        let mut sets = UserPermissionSets {
            own,
            groups: PermissionSet::default(),
        };
        for group in groups {
            sets.groups.add(group);
        }
        build_authorization(&sets)
    }

    fn full_library() -> LibraryPermissionMask {
        UserAuthorization::full_admin().default_library
    }

    #[test]
    fn an_own_row_replaces_the_administrator_default_on_its_library() {
        let administrator = build(
            set(
                UserAuthorization::full_admin().app,
                &[("lib-a", LibraryPermissionMask::VIEW)],
            ),
            &[],
        );
        assert_eq!(
            administrator.library_permissions("lib-a"),
            LibraryPermissionMask::VIEW
        );
        assert_eq!(
            administrator.library_permissions("lib-other"),
            full_library()
        );
        assert_eq!(
            build(PermissionSet::default(), &[]).default_library,
            LibraryPermissionMask::NONE
        );
    }

    #[test]
    fn a_group_row_never_narrows_an_administrator_default() {
        let merged = build(
            set(UserAuthorization::full_admin().app, &[]),
            &[set(
                AppPermissionMask::NONE,
                &[("lib-a", LibraryPermissionMask::VIEW)],
            )],
        );
        assert_eq!(merged.library_permissions("lib-a"), full_library());
        assert_eq!(merged.library_permissions("lib-other"), full_library());
    }

    #[test]
    fn an_own_row_does_not_hide_an_all_libraries_group_grant() {
        let merged = build(
            set(
                AppPermissionMask::NONE,
                &[("lib-a", LibraryPermissionMask::VIEW)],
            ),
            &[all_libraries(LibraryPermissionMask::REQUEST)],
        );
        let lib_a = merged.library_permissions("lib-a");
        assert!(lib_a.contains(LibraryPermissionMask::VIEW));
        assert!(lib_a.contains(LibraryPermissionMask::REQUEST));
        assert!(merged.has_library_permission("lib-a", LibraryPermission::Request));
        assert!(merged.has_library_permission("lib-new", LibraryPermission::Request));
        assert!(!merged.has_library_permission("lib-new", LibraryPermission::View));
    }

    #[test]
    fn implied_permissions_survive_adding_masks() {
        // Stored Manage Titles implies View, Request and
        // Manage Subtitles; adding a group's Request must keep all of them.
        let merged = build(
            set(
                AppPermissionMask::NONE,
                &[("lib-a", LibraryPermissionMask::MANAGE_TITLES)],
            ),
            &[set(
                AppPermissionMask::NONE,
                &[
                    ("lib-a", LibraryPermissionMask::REQUEST),
                    ("lib-b", LibraryPermissionMask::AUTO_APPROVE_REQUESTS),
                ],
            )],
        );
        assert!(merged.has_library_permission("lib-a", LibraryPermission::View));
        assert!(merged.has_library_permission("lib-a", LibraryPermission::ManageSubtitles));
        assert!(merged.has_library_permission("lib-b", LibraryPermission::Request));
        assert!(merged.has_library_permission("lib-b", LibraryPermission::AutoApproveRequests));
        assert!(!merged.has_library_permission("lib-c", LibraryPermission::View));
    }

    #[test]
    fn a_group_granting_manage_permissions_grants_every_library() {
        let merged = build(
            set(
                AppPermissionMask::NONE,
                &[("lib-a", LibraryPermissionMask::VIEW)],
            ),
            &[set(UserAuthorization::full_admin().app, &[])],
        );
        assert_eq!(merged.app, UserAuthorization::full_admin().app);
        assert_eq!(merged.default_library, full_library());
        assert_eq!(merged.library_permissions("lib-a"), full_library());
    }

    #[test]
    fn groups_add_up_app_and_library_permissions() {
        let merged = build(
            PermissionSet::default(),
            &[
                set(
                    AppPermissionMask::MANAGE_LISTS,
                    &[("lib-a", LibraryPermissionMask::VIEW)],
                ),
                set(
                    AppPermissionMask::MANAGE_USERS,
                    &[("lib-a", LibraryPermissionMask::REQUEST)],
                ),
            ],
        );
        assert_eq!(
            merged.app,
            AppPermissionMask::from_permissions([
                AppPermission::ManageLists,
                AppPermission::ManageUsers
            ])
        );
        assert!(merged.has_library_permission("lib-a", LibraryPermission::View));
        assert!(merged.has_library_permission("lib-a", LibraryPermission::Request));
    }
}
