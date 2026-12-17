use std::collections::HashMap;

use scryer_domain::{
    ActorCapability, ActorCapabilityMask, AppPermission, AppPermissionMask, GroupGrants,
    LibraryPermission, LibraryPermissionMask, MediaFacet, User, UserAuthorization,
};

use crate::{AppError, AppResult, AppUseCase};

/// A user's authorization from its stored app mask and library grants.
fn build_user_authorization(
    actor: &User,
    app: AppPermissionMask,
    grants: Vec<scryer_domain::LibraryGrant>,
) -> UserAuthorization {
    let mut libraries = HashMap::with_capacity(grants.len());
    for grant in grants {
        libraries.insert(grant.library_id, grant.permissions);
    }

    // An administrator who can grant library permissions holds every
    // library permission on every library, including libraries created
    // after the account was provisioned and therefore missing a grant
    // row. Explicit rows still win where one exists.
    let default_library = if app.contains(AppPermissionMask::MANAGE_PERMISSIONS) {
        UserAuthorization::full_admin().default_library
    } else {
        LibraryPermissionMask::NONE
    };

    UserAuthorization {
        app,
        libraries,
        default_library,
        actor_capabilities: ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
        login_status: actor.login_status(),
        loaded: true,
    }
}

/// Add what a user's groups grant to the user's own authorization.
///
/// ```text
/// app            = own app | every group's app
/// group(library) = the groups' masks for the library | their all-libraries
///                  masks | every library permission, if a group grants
///                  Manage Permissions
/// library        = own(library) | group(library)
/// default        = own default | the groups' all-libraries part
/// ```
///
/// A group only ever adds: a group's row for a library never replaces the
/// default an administrator holds there, and a user's own row never hides
/// what a group grants on every library. Masks are expanded before they are
/// added. A user whose groups grant nothing keeps their own authorization
/// exactly as built.
fn merge_group_grants(mut own: UserAuthorization, groups: &GroupGrants) -> UserAuthorization {
    if groups.is_empty() {
        return own;
    }
    let mut everywhere = groups.all_libraries;
    if groups.app.contains(AppPermissionMask::MANAGE_PERMISSIONS) {
        everywhere.insert(UserAuthorization::full_admin().default_library);
    }
    let own_default = own.default_library.with_request_shadowing();
    let mut libraries = HashMap::with_capacity(own.libraries.len() + groups.libraries.len());
    for (library_id, own_mask) in own.libraries.drain() {
        let mut mask = own_mask.with_request_shadowing();
        mask.insert(everywhere);
        if let Some(group_mask) = groups.libraries.get(&library_id) {
            mask.insert(*group_mask);
        }
        libraries.insert(library_id, mask);
    }
    for (library_id, group_mask) in &groups.libraries {
        libraries.entry(library_id.clone()).or_insert_with(|| {
            let mut mask = own_default;
            mask.insert(everywhere);
            mask.insert(*group_mask);
            mask
        });
    }
    let mut default_library = own_default;
    default_library.insert(everywhere);
    own.app.insert(groups.app);
    own.libraries = libraries;
    own.default_library = default_library;
    own
}

fn permission_allows_app_library_override(permission: LibraryPermission) -> bool {
    !matches!(
        permission,
        LibraryPermission::Request
            | LibraryPermission::AutoApproveRequests
            | LibraryPermission::ManageTitles
    )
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
            && permission_allows_app_library_override(permission))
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
        || authorization.has_any_app_permission(AppPermissionMask::from_permissions([
            AppPermission::ManageSystemSettings,
            AppPermission::ManageCatalogSettings,
        ]))
}

fn default_library_ids(facet: Option<MediaFacet>) -> Vec<String> {
    match facet {
        Some(facet) => vec![scryer_domain::default_library_id_for_facet(&facet)],
        None => [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
            .into_iter()
            .map(|facet| scryer_domain::default_library_id_for_facet(&facet))
            .collect(),
    }
}

impl AppUseCase {
    /// The user's effective authorization: their own permissions and
    /// everything their groups grant. Every check uses this.
    pub async fn load_user_authorization(&self, actor: &User) -> AppResult<UserAuthorization> {
        let own = self.load_own_user_authorization(actor).await?;
        let group_grants = self
            .services
            .identity
            .groups
            .group_grants_for_users(std::slice::from_ref(&actor.id))
            .await?
            .remove(&actor.id)
            .unwrap_or_default();
        Ok(merge_group_grants(own, &group_grants))
    }

    /// The permissions stored on the user's own account, without their
    /// groups. Only the user editor reads these; saving them back must not
    /// copy group permissions onto the account.
    pub async fn load_own_user_authorization(&self, actor: &User) -> AppResult<UserAuthorization> {
        let app = self
            .services
            .catalog
            .libraries
            .app_permission_mask_for_user(&actor.id)
            .await?;

        let grants = self
            .services
            .catalog
            .libraries
            .permission_masks_for_user(&actor.id)
            .await?;
        Ok(build_user_authorization(actor, app, grants))
    }

    pub async fn attach_user_authorization(&self, mut actor: User) -> AppResult<User> {
        let login_status = actor.login_status();
        actor.authorization = self.load_user_authorization(&actor).await?;
        actor.set_login_status(login_status);
        Ok(actor)
    }

    /// [`Self::attach_user_authorization`] for several users, with one
    /// app-mask read, one grant read and one group read for all of them.
    pub async fn attach_users_authorization(&self, users: Vec<User>) -> AppResult<Vec<User>> {
        let user_ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
        let own = self.own_users_authorization(&users).await?;
        let group_grants = self
            .services
            .identity
            .groups
            .group_grants_for_users(&user_ids)
            .await?;
        Ok(users
            .into_iter()
            .zip(own)
            .map(|(mut user, own)| {
                let login_status = user.login_status();
                let grants = group_grants.get(&user.id).cloned().unwrap_or_default();
                user.authorization = merge_group_grants(own, &grants);
                user.set_login_status(login_status);
                user
            })
            .collect())
    }

    /// [`Self::load_own_user_authorization`] for several users, in the
    /// order given, with one app-mask read and one grant read.
    pub async fn own_users_authorization(
        &self,
        users: &[User],
    ) -> AppResult<Vec<UserAuthorization>> {
        let user_ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
        let libraries = &self.services.catalog.libraries;
        let app_masks = libraries.app_permission_masks_for_users(&user_ids).await?;
        let grants = libraries.permission_masks_for_users(&user_ids).await?;
        Ok(users
            .iter()
            .map(|user| {
                let app = app_masks
                    .get(&user.id)
                    .copied()
                    .unwrap_or(AppPermissionMask::NONE);
                let user_grants = grants.get(&user.id).cloned().unwrap_or_default();
                build_user_authorization(user, app, user_grants)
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

    pub async fn require_app_permission(
        &self,
        actor: &User,
        permission: AppPermission,
    ) -> AppResult<()> {
        let authorization = self.authorization_for_actor(actor).await?;
        if authorization
            .app
            .contains(AppPermissionMask::from_permission(permission))
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::error_reasons::authorization::ACTION_PERMISSION_DENIED,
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
                crate::error_reasons::authorization::ACTION_PERMISSION_DENIED,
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
                crate::error_reasons::authorization::ACTION_PERMISSION_DENIED,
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
        if self
            .has_library_permission(actor, library_id, permission)
            .await?
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::error_reasons::authorization::LIBRARY_ACCESS_DENIED,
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
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
                .into_iter()
                .map(|facet| {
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
        for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
            let usable = candidates.iter().any(|(library_facet, library_id)| {
                *library_facet == facet
                    && CATALOG_PERMISSIONS.iter().any(|permission| {
                        effective_library_permission(&authorization, library_id, *permission)
                    })
            });
            if usable {
                viewable.push(facet);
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
                crate::error_reasons::authorization::LIBRARY_ACCESS_DENIED,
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
                crate::error_reasons::authorization::LIBRARY_ACCESS_DENIED,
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

#[cfg(test)]
mod group_merge_tests {
    use super::*;
    use scryer_domain::LibraryGrant;

    fn user() -> User {
        User::new_admin("member")
    }

    fn own(app: AppPermissionMask, rows: &[(&str, LibraryPermissionMask)]) -> UserAuthorization {
        let actor = user();
        build_user_authorization(
            &actor,
            app,
            rows.iter()
                .map(|(library_id, permissions)| LibraryGrant {
                    user_id: actor.id.clone(),
                    library_id: (*library_id).to_string(),
                    permissions: *permissions,
                })
                .collect(),
        )
    }

    fn full_library() -> LibraryPermissionMask {
        UserAuthorization::full_admin().default_library
    }

    #[test]
    fn a_user_whose_groups_grant_nothing_keeps_their_own_authorization() {
        let own = own(
            AppPermissionMask::MANAGE_LISTS,
            &[("lib-a", LibraryPermissionMask::MANAGE_TITLES)],
        );
        assert_eq!(
            merge_group_grants(own.clone(), &GroupGrants::default()),
            own
        );
    }

    #[test]
    fn a_group_row_never_narrows_an_administrator_default() {
        let administrator = own(UserAuthorization::full_admin().app, &[]);
        let mut groups = GroupGrants::default();
        groups.add_library("lib-a".into(), LibraryPermissionMask::VIEW);
        let merged = merge_group_grants(administrator, &groups);
        assert_eq!(merged.library_permissions("lib-a"), full_library());
        assert_eq!(merged.library_permissions("lib-other"), full_library());
    }

    #[test]
    fn an_own_row_does_not_hide_an_all_libraries_group_grant() {
        let viewer = own(
            AppPermissionMask::NONE,
            &[("lib-a", LibraryPermissionMask::VIEW)],
        );
        let mut groups = GroupGrants::default();
        groups.add_group(AppPermissionMask::NONE, LibraryPermissionMask::REQUEST);
        let merged = merge_group_grants(viewer, &groups);
        let lib_a = merged.library_permissions("lib-a");
        assert!(lib_a.contains(LibraryPermissionMask::VIEW));
        assert!(lib_a.contains(LibraryPermissionMask::REQUEST));
        assert!(merged.has_library_permission("lib-a", LibraryPermission::Request));
        assert_eq!(
            merged.library_permissions("lib-new"),
            LibraryPermissionMask::REQUEST
        );
    }

    #[test]
    fn implied_permissions_are_expanded_before_masks_are_added() {
        // Stored Manage Titles implies View, Request, Auto-Approve and
        // Manage Subtitles; adding a group's Request must keep all of them.
        let manager = own(
            AppPermissionMask::NONE,
            &[("lib-a", LibraryPermissionMask::MANAGE_TITLES)],
        );
        let mut groups = GroupGrants::default();
        groups.add_library("lib-a".into(), LibraryPermissionMask::REQUEST);
        groups.add_library("lib-b".into(), LibraryPermissionMask::AUTO_APPROVE_REQUESTS);
        let merged = merge_group_grants(manager, &groups);
        assert_eq!(
            merged.library_permissions("lib-a"),
            LibraryPermissionMask::MANAGE_TITLES.with_request_shadowing()
        );
        assert!(merged.has_library_permission("lib-a", LibraryPermission::ManageSubtitles));
        assert!(merged.has_library_permission("lib-b", LibraryPermission::Request));
        assert!(merged.has_library_permission("lib-b", LibraryPermission::AutoApproveRequests));
        assert!(!merged.has_library_permission("lib-c", LibraryPermission::View));
    }

    #[test]
    fn a_group_granting_manage_permissions_grants_every_library() {
        let member = own(
            AppPermissionMask::NONE,
            &[("lib-a", LibraryPermissionMask::VIEW)],
        );
        let mut groups = GroupGrants::default();
        groups.add_group(
            UserAuthorization::full_admin().app,
            LibraryPermissionMask::NONE,
        );
        let merged = merge_group_grants(member, &groups);
        assert_eq!(merged.app, UserAuthorization::full_admin().app);
        assert_eq!(merged.default_library, full_library());
        assert_eq!(merged.library_permissions("lib-a"), full_library());
    }
}
