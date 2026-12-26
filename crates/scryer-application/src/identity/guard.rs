//! The one administrator guard every access change runs under.

use std::collections::HashMap;
use std::sync::Arc;

use scryer_domain::{AppPermission, AppPermissionMask, UserAuthorization};

use crate::reason_codes::IntoReasonCode;
use crate::{AppError, AppResult};

/// One user who holds at least one app permission, with what decides
/// whether they can still sign in as an administrator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminCensusEntry {
    pub user_id: String,
    /// Own app permissions and every group's, added together.
    pub app: AppPermissionMask,
    pub login_enabled: bool,
    pub local_credentials: bool,
    pub password_hash: Option<String>,
}

/// Every user who holds at least one app permission, at one moment of a
/// write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdminCensus {
    entries: HashMap<String, AdminCensusEntry>,
}

impl AdminCensus {
    /// Add one row: a user's own mask, or the mask of one of their groups.
    /// Rows of one user are added together.
    pub fn add(
        &mut self,
        user_id: String,
        login_enabled: bool,
        local_credentials: bool,
        password_hash: Option<String>,
        app: AppPermissionMask,
    ) {
        let entry = self
            .entries
            .entry(user_id.clone())
            .or_insert_with(|| AdminCensusEntry {
                user_id,
                app: AppPermissionMask::NONE,
                login_enabled,
                local_credentials,
                password_hash,
            });
        entry.app.insert(app);
    }

    pub fn entries(&self) -> impl Iterator<Item = &AdminCensusEntry> {
        self.entries.values()
    }

    fn app_of(&self, user_id: &str) -> AppPermissionMask {
        self.entries
            .get(user_id)
            .map_or(AppPermissionMask::NONE, |entry| entry.app)
    }

    fn full_admins(&self) -> impl Iterator<Item = &AdminCensusEntry> {
        let full = UserAuthorization::full_admin().app;
        self.entries
            .values()
            .filter(move |entry| entry.app.contains(full))
    }

    /// Whether anyone holds every app permission.
    pub fn has_full_admin(&self) -> bool {
        self.full_admins().next().is_some()
    }

    /// Whether an administrator holding every app permission can sign in
    /// with a password: enabled, local credentials and a usable hash.
    pub fn has_usable_full_admin(&self) -> bool {
        self.full_admins().any(|entry| {
            entry.login_enabled
                && entry.local_credentials
                && entry.password_hash.as_deref().is_some_and(|hash| {
                    crate::security::validate_password_hash_format(hash).is_ok()
                })
        })
    }
}

/// Checks the administrators before and after a change, inside the write.
pub type AccessGuard = Arc<dyn Fn(&AdminCensus, &AdminCensus) -> AppResult<()> + Send + Sync>;

/// The refusal each guard rule raises for one kind of change: a reason of
/// the area that owns the change, and the sentence.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardRefusals<R> {
    pub last_admin: (R, &'static str),
    pub last_usable_admin: (R, &'static str),
    pub own_access: (R, &'static str),
}

impl GuardRefusals<super::oidc::refusal::OidcRefusal> {
    /// A sign-in whose groups from the provider would leave no
    /// administrator is refused as a whole.
    pub(crate) fn single_sign_on() -> Self {
        let refused = (
            super::oidc::refusal::OidcRefusal::GroupSyncRefused,
            "signing in would apply group changes from the provider that leave no administrator",
        );
        Self {
            last_admin: refused,
            last_usable_admin: refused,
            own_access: refused,
        }
    }
}

impl GuardRefusals<super::refusal::GroupRefusal> {
    pub(crate) fn groups() -> Self {
        use super::refusal;
        Self {
            last_admin: (
                refusal::GroupRefusal::LastAdministrator,
                "this change would leave no administrator who holds every app permission",
            ),
            last_usable_admin: (
                refusal::GroupRefusal::LastAdministrator,
                "this change would leave no administrator who can sign in",
            ),
            own_access: (
                refusal::GroupRefusal::OwnAccessRequired,
                "this change would remove your own user-management or permission-management access",
            ),
        }
    }
}

/// The guard for one change.
///
/// - The acting user keeps Manage Users and Manage Permissions.
/// - If anyone held every app permission before, someone still does.
/// - With form login on, if an administrator holding every app permission
///   could sign in before (enabled, local credentials, a usable password),
///   one still can.
pub(crate) fn admin_guard<R: IntoReasonCode + Copy + Send + Sync + 'static>(
    actor_id: Option<String>,
    form_login_enabled: bool,
    refusals: GuardRefusals<R>,
) -> AccessGuard {
    Arc::new(move |before: &AdminCensus, after: &AdminCensus| {
        if let Some(actor_id) = actor_id.as_deref() {
            let management = AppPermissionMask::from_permissions([
                AppPermission::ManageUsers,
                AppPermission::ManagePermissions,
            ]);
            if before.app_of(actor_id).contains(management)
                && !after.app_of(actor_id).contains(management)
            {
                return Err(AppError::validation_refused(
                    refusals.own_access.0,
                    refusals.own_access.1,
                ));
            }
        }
        if before.has_full_admin() && !after.has_full_admin() {
            return Err(AppError::validation_refused(
                refusals.last_admin.0,
                refusals.last_admin.1,
            ));
        }
        if form_login_enabled && before.has_usable_full_admin() && !after.has_usable_full_admin() {
            return Err(AppError::validation_refused(
                refusals.last_usable_admin.0,
                refusals.last_usable_admin.1,
            ));
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "v2$$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0$aGFzaGhhc2hoYXNoaGFzaGhhc2hoYXNoaGFzaGhhc2g";

    fn census(rows: &[(&str, bool, Option<&str>, AppPermissionMask)]) -> AdminCensus {
        let mut census = AdminCensus::default();
        for (user_id, enabled, hash, app) in rows {
            census.add(
                (*user_id).to_string(),
                *enabled,
                true,
                hash.map(str::to_string),
                *app,
            );
        }
        census
    }

    fn full() -> AppPermissionMask {
        UserAuthorization::full_admin().app
    }

    fn reason(result: AppResult<()>) -> Option<&'static str> {
        result.err().and_then(|error| error.validation_reason())
    }

    #[test]
    fn rows_of_one_user_add_up_to_a_full_administrator() {
        let mut census = AdminCensus::default();
        census.add(
            "a".into(),
            true,
            true,
            None,
            AppPermissionMask::MANAGE_USERS,
        );
        census.add(
            "a".into(),
            true,
            true,
            None,
            AppPermissionMask::from_bits_retain(
                full().bits() & !AppPermissionMask::MANAGE_USERS.bits(),
            ),
        );
        assert!(census.has_full_admin());
    }

    #[test]
    fn removing_the_last_full_administrator_is_refused() {
        let guard = admin_guard(None, false, GuardRefusals::groups());
        let before = census(&[("a", true, None, full())]);
        let after = census(&[("a", true, None, AppPermissionMask::MANAGE_USERS)]);
        assert_eq!(
            reason(guard(&before, &after)),
            Some(super::super::refusal::GroupRefusal::LastAdministrator.code())
        );
        let other = census(&[("a", true, None, full()), ("b", false, None, full())]);
        let after = census(&[("b", false, None, full())]);
        assert!(guard(&other, &after).is_ok());
    }

    #[test]
    fn the_last_administrator_who_can_sign_in_counts_only_with_form_login() {
        let before = census(&[("a", true, Some(HASH), full()), ("b", false, None, full())]);
        let after = census(&[("b", false, None, full())]);
        let without_form_login = admin_guard(None, false, GuardRefusals::groups());
        assert!(without_form_login(&before, &after).is_ok());
        let with_form_login = admin_guard(None, true, GuardRefusals::groups());
        assert_eq!(
            reason(with_form_login(&before, &after)),
            Some(super::super::refusal::GroupRefusal::LastAdministrator.code())
        );
        // Nobody could sign in before either: nothing is lost.
        let unusable = census(&[("a", true, None, full()), ("b", false, None, full())]);
        assert!(with_form_login(&unusable, &after).is_ok());
    }

    #[test]
    fn the_actor_keeps_user_and_permission_management() {
        let guard = admin_guard(Some("a".into()), false, GuardRefusals::groups());
        let before = census(&[("a", true, None, full()), ("b", true, None, full())]);
        let after = census(&[
            ("a", true, None, AppPermissionMask::MANAGE_USERS),
            ("b", true, None, full()),
        ]);
        assert_eq!(
            reason(guard(&before, &after)),
            Some(super::super::refusal::GroupRefusal::OwnAccessRequired.code())
        );
        let kept = census(&[
            (
                "a",
                true,
                None,
                AppPermissionMask::from_permissions([
                    AppPermission::ManageUsers,
                    AppPermission::ManagePermissions,
                ]),
            ),
            ("b", true, None, full()),
        ]);
        assert!(guard(&before, &kept).is_ok());
    }
}
