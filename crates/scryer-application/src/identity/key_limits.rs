//! API key permissions: what a key may be given, and how a limited key's
//! own set cuts its owner's permissions.
//!
//! A limited key acts only with what both its owner and its set allow,
//! worked out again on every load, so access its owner gains later does not
//! widen the key. Implied permissions are expanded on both sides first: a
//! key given Request by an owner who manages titles may request, and may
//! not manage.

use std::collections::HashMap;
use std::sync::Arc;

use scryer_domain::{
    AppPermissionMask, LibraryPermission, LibraryPermissionMask, PermissionSet, User,
    UserAuthorization,
};

use crate::{AppError, AppResult, AppUseCase};

/// App permissions never offered on a key: a key holding either could
/// raise its own access.
pub fn never_on_a_key() -> AppPermissionMask {
    AppPermissionMask::from_permissions([
        scryer_domain::AppPermission::ManageUsers,
        scryer_domain::AppPermission::ManagePermissions,
    ])
}

/// Everything `owner` holds now that a key may be given: their app
/// permissions except those never on a key, what they hold on every
/// library, and each library they hold a row for.
pub fn everything_held_by(owner: &User) -> PermissionSet {
    let held = &owner.authorization;
    let everywhere = held
        .libraries
        .values()
        .fold(held.default_library, |all, mask| both(all, *mask));
    PermissionSet {
        app: AppPermissionMask::from_bits_retain(held.app.bits() & !never_on_a_key().bits()),
        all_libraries: everywhere,
        libraries: held
            .libraries
            .iter()
            .map(|(library_id, mask)| (library_id.clone(), *mask))
            .collect(),
    }
}

/// Cut `authorization` to what `limit` allows as well.
pub(crate) fn apply_key_limit(authorization: &mut UserAuthorization, limit: &PermissionSet) {
    let limit_everywhere = limit.all_libraries.with_request_shadowing();
    let limit_on = |library_id: &str| {
        limit
            .libraries
            .get(library_id)
            .map(|mask| mask.with_request_shadowing())
            .unwrap_or(limit_everywhere)
    };
    let owner_default = authorization.default_library.with_request_shadowing();
    let mut libraries = HashMap::new();
    for library_id in authorization.libraries.keys().chain(limit.libraries.keys()) {
        if libraries.contains_key(library_id) {
            continue;
        }
        let owner = authorization
            .libraries
            .get(library_id)
            .map(|mask| mask.with_request_shadowing())
            .unwrap_or(owner_default);
        libraries.insert(library_id.clone(), both(owner, limit_on(library_id)));
    }
    authorization.libraries = libraries;
    authorization.default_library = both(owner_default, limit_everywhere);
    authorization.app = AppPermissionMask::from_bits_retain(
        authorization.app.bits() & limit.app.bits() & !never_on_a_key().bits(),
    );
}

fn both(left: LibraryPermissionMask, right: LibraryPermissionMask) -> LibraryPermissionMask {
    LibraryPermissionMask::from_bits_retain(left.bits() & right.bits())
}

/// Whether a caller's limit, if it has one, allows `permission` on the
/// library. Checks that pass through an app permission rather than a
/// library grant ask this too, so a key never passes a library check it
/// was not given.
pub(crate) fn limit_allows_library(
    authorization: &UserAuthorization,
    library_id: &str,
    permission: LibraryPermission,
) -> bool {
    let Some(limit) = authorization.caller.limit.as_deref() else {
        return true;
    };
    limit
        .libraries
        .get(library_id)
        .copied()
        .unwrap_or(limit.all_libraries)
        .with_request_shadowing()
        .contains(LibraryPermissionMask::from_permission(permission))
}

/// Whether a refusal of this app permission comes from the caller's limit.
pub(crate) fn limit_refuses_app(
    authorization: &UserAuthorization,
    permissions: AppPermissionMask,
) -> bool {
    authorization
        .caller
        .limit
        .as_deref()
        .is_some_and(|limit| !limit.app.intersects(permissions))
}

/// The refusal for a check a limited key failed because of its limit.
pub(crate) fn outside_key_permissions() -> AppError {
    AppError::unauthorized_reason(
        crate::error_reasons::api_keys::OUTSIDE_KEY_PERMISSIONS,
        "This API key was not given permission to perform this action".to_string(),
    )
}

/// Give a caller a key's limit. Only the identity module does this.
pub(crate) fn set_key_limit(user: &mut User, limit: Option<PermissionSet>) {
    user.authorization.caller.limit = limit.map(|limit| Arc::new(limit.expanded()));
}

impl AppUseCase {
    /// The permissions chosen for one of `owner`'s keys, checked: none that
    /// no key may hold, none the owner does not hold, and only libraries
    /// that exist. Returns the set as it is stored.
    pub(crate) async fn checked_key_permissions(
        &self,
        owner: &User,
        permissions: PermissionSet,
    ) -> AppResult<PermissionSet> {
        let permissions = permissions.normalized_for_storage();
        if permissions.app.intersects(never_on_a_key()) {
            return Err(AppError::validation_refused(
                crate::error_reasons::api_keys::PERMISSION_NOT_OFFERED,
                "an API key cannot hold Manage Users or Manage Permissions",
            ));
        }
        if !permissions.libraries.is_empty() {
            let known: std::collections::HashSet<String> = self
                .services
                .catalog
                .libraries
                .list(None)
                .await?
                .into_iter()
                .map(|library| library.id)
                .collect();
            if permissions
                .libraries
                .keys()
                .any(|library_id| !known.contains(library_id))
            {
                return Err(AppError::validation_refused(
                    crate::error_reasons::api_keys::LIBRARY_NOT_FOUND,
                    "a library named in the key's permissions does not exist",
                ));
            }
        }
        let held = self.authorization_for_actor(owner).await?;
        if !owner_holds(&held, &permissions) {
            return Err(AppError::validation_refused(
                crate::error_reasons::api_keys::PERMISSION_NOT_HELD,
                "an API key can only be given permissions its owner holds",
            ));
        }
        Ok(permissions)
    }
}

/// Whether the owner holds everything in `set`. A library permission is held
/// on a library when the owner's mask there grants it, or, for permissions
/// it covers, through Manage Catalog Settings; an all-libraries permission
/// must be held on every library, so on the owner's default and on each
/// library they hold a row for.
fn owner_holds(held: &UserAuthorization, set: &PermissionSet) -> bool {
    if !held.app.contains(set.app) {
        return false;
    }
    let holds_on = |owner: LibraryPermissionMask, wanted: LibraryPermissionMask| {
        let owner = owner.with_request_shadowing();
        wanted
            .with_request_shadowing()
            .to_permissions()
            .into_iter()
            .all(|permission| {
                owner.contains(LibraryPermissionMask::from_permission(permission))
                    || (held
                        .app
                        .contains(AppPermissionMask::MANAGE_CATALOG_SETTINGS)
                        && super::authorization::permission_allows_app_library_override(permission))
            })
    };
    let everywhere_ok = holds_on(held.default_library, set.all_libraries)
        && held
            .libraries
            .values()
            .all(|mask| holds_on(*mask, set.all_libraries));
    everywhere_ok
        && set
            .libraries
            .iter()
            .all(|(library_id, mask)| holds_on(held.library_permissions(library_id), *mask))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner(app: AppPermissionMask, default_library: LibraryPermissionMask) -> UserAuthorization {
        UserAuthorization {
            app,
            default_library,
            loaded: true,
            ..UserAuthorization::default()
        }
    }

    fn limited(set: PermissionSet, mut authorization: UserAuthorization) -> UserAuthorization {
        let mut user = User::new_admin("key-owner");
        user.authorization = authorization.clone();
        set_key_limit(&mut user, Some(set.clone()));
        authorization.caller = user.authorization.caller.clone();
        apply_key_limit(&mut authorization, &set.expanded());
        authorization
    }

    #[test]
    fn a_key_given_request_by_a_title_manager_requests_and_does_not_manage() {
        let set = PermissionSet {
            all_libraries: LibraryPermissionMask::REQUEST,
            ..PermissionSet::default()
        };
        let key = limited(
            set,
            owner(
                AppPermissionMask::NONE,
                LibraryPermissionMask::MANAGE_TITLES,
            ),
        );
        assert!(key.has_library_permission("any", LibraryPermission::Request));
        assert!(!key.has_library_permission("any", LibraryPermission::ManageTitles));
        assert!(!key.has_library_permission("any", LibraryPermission::View));
    }

    #[test]
    fn a_key_never_holds_more_than_its_owner() {
        let set = PermissionSet {
            app: AppPermissionMask::from_bits_retain(
                AppPermissionMask::MANAGE_LISTS.bits()
                    | AppPermissionMask::MANAGE_SYSTEM_SETTINGS.bits(),
            ),
            all_libraries: LibraryPermissionMask::MANAGE_LIBRARY,
            ..PermissionSet::default()
        };
        let key = limited(
            set,
            owner(AppPermissionMask::MANAGE_LISTS, LibraryPermissionMask::VIEW),
        );
        assert_eq!(key.app, AppPermissionMask::MANAGE_LISTS);
        assert!(!key.has_library_permission("any", LibraryPermission::View));
        assert!(!key.has_library_permission("any", LibraryPermission::ManageLibrary));
    }

    #[test]
    fn a_key_keeps_only_its_chosen_libraries() {
        let set = PermissionSet {
            libraries: [("chosen".to_string(), LibraryPermissionMask::VIEW)].into(),
            ..PermissionSet::default()
        };
        let key = limited(
            set,
            owner(
                AppPermissionMask::NONE,
                LibraryPermissionMask::MANAGE_TITLES,
            ),
        );
        assert!(key.has_library_permission("chosen", LibraryPermission::View));
        assert!(!key.has_library_permission("other", LibraryPermission::View));
        assert!(limit_allows_library(
            &key,
            "chosen",
            LibraryPermission::View
        ));
        assert!(!limit_allows_library(
            &key,
            "other",
            LibraryPermission::View
        ));
    }

    #[test]
    fn an_owner_holds_only_what_their_masks_and_catalog_settings_give() {
        let held = owner(
            AppPermissionMask::MANAGE_LISTS,
            LibraryPermissionMask::MANAGE_TITLES,
        );
        let request_everywhere = PermissionSet {
            app: AppPermissionMask::MANAGE_LISTS,
            all_libraries: LibraryPermissionMask::REQUEST,
            ..PermissionSet::default()
        };
        assert!(owner_holds(&held, &request_everywhere));
        let manage_library = PermissionSet {
            all_libraries: LibraryPermissionMask::MANAGE_LIBRARY,
            ..PermissionSet::default()
        };
        assert!(!owner_holds(&held, &manage_library));
        let catalog = owner(
            AppPermissionMask::MANAGE_CATALOG_SETTINGS,
            LibraryPermissionMask::NONE,
        );
        assert!(owner_holds(&catalog, &manage_library));
        let extra_app = PermissionSet {
            app: AppPermissionMask::MANAGE_SYSTEM_SETTINGS,
            ..PermissionSet::default()
        };
        assert!(!owner_holds(&held, &extra_app));
    }

    #[test]
    fn a_limit_never_passes_manage_users_or_manage_permissions() {
        let set = PermissionSet {
            app: AppPermissionMask::ALL,
            ..PermissionSet::default()
        };
        let key = limited(
            set,
            owner(AppPermissionMask::ALL, LibraryPermissionMask::NONE),
        );
        assert!(!key.app.intersects(never_on_a_key()));
    }
}
