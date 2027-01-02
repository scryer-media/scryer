//! The one administrator guard every access change runs under.

use std::collections::HashMap;
use std::sync::Arc;

use scryer_domain::{AppPermission, AppPermissionMask, PermissionSet, UserAuthorization};

use super::UserPermissionSets;
use super::authorization::{build_authorization, held_library_mask};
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

/// The permission sets a change can add to, at one moment of a write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GrantedSets {
    /// Each user's own set and their groups' sets, keyed by user id; a user
    /// holding nothing is absent.
    pub users: HashMap<String, UserPermissionSets>,
    /// The changed group's own set.
    pub group: PermissionSet,
}

/// What the person making a change may give, and whom they may change:
/// nothing they do not hold, and nobody who holds more.
#[derive(Clone, Debug)]
pub struct GrantLimit {
    actor_id: String,
    held: UserAuthorization,
}

impl GrantLimit {
    /// The limit for the user `actor_id`, holding `held`. `None` for an administrator
    /// holding every app permission: nothing is above them, even with a
    /// narrower row of their own on one library.
    pub(crate) fn of(actor_id: String, held: UserAuthorization) -> Option<Self> {
        (!super::authorization::holds_every_administrator_app_permission(&held))
            .then_some(Self { actor_id, held })
    }

    /// Whether `after` holds nothing beyond `before` that this person does
    /// not hold too. Permissions are compared as they take effect, on every
    /// library any side names and on every other library.
    fn allows(&self, before: &UserAuthorization, after: &UserAuthorization) -> bool {
        let gained = AppPermissionMask::from_bits_retain(after.app.bits() & !before.app.bits());
        if !self.held.app.contains(gained) {
            return false;
        }
        // No library has an empty id, so it reads what unnamed libraries get.
        after
            .libraries
            .keys()
            .chain(before.libraries.keys())
            .chain(self.held.libraries.keys())
            .map(String::as_str)
            .chain([""])
            .all(|library_id| {
                let on = |authorization: &UserAuthorization| {
                    held_library_mask(
                        authorization.app,
                        authorization.library_permissions(library_id),
                    )
                };
                on(after).bits() & !on(before).bits() & !on(&self.held).bits() == 0
            })
    }

    /// Whether this person holds everything someone with `sets` holds.
    fn covers(&self, sets: &UserPermissionSets) -> bool {
        self.allows(&UserAuthorization::default(), &build_authorization(sets))
    }

    /// Refuses unless this person holds everything each of these users
    /// holds. Themself passes; the operation's own rules decide there.
    pub fn check_rank(&self, users: &HashMap<String, UserPermissionSets>) -> AppResult<()> {
        if users
            .iter()
            .all(|(user_id, sets)| *user_id == self.actor_id || self.covers(sets))
        {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::SecurityReason::TargetOutranksActor,
                "this user holds permissions you do not hold",
            ))
        }
    }

    /// Refuses a set that grants something `before` did not and this person
    /// does not hold.
    pub(crate) fn check_set(&self, before: &PermissionSet, after: &PermissionSet) -> AppResult<()> {
        if self.allows(
            &build_authorization(&granted_by(before)),
            &build_authorization(&granted_by(after)),
        ) {
            Ok(())
        } else {
            Err(grant_exceeds_actor())
        }
    }

    /// Refuses a change that gives a user, or the changed group, something
    /// this person does not hold. What was held before never counts.
    pub fn check(&self, before: &GrantedSets, after: &GrantedSets) -> AppResult<()> {
        let nothing = UserPermissionSets::default();
        let users_within = after.users.iter().all(|(user_id, sets)| {
            let before = before.users.get(user_id).unwrap_or(&nothing);
            before == sets || self.allows(&build_authorization(before), &build_authorization(sets))
        });
        if !users_within {
            return Err(grant_exceeds_actor());
        }
        self.check_set(&before.group, &after.group)
    }
}

/// A set as someone holds it through a group: on top of nothing.
fn granted_by(set: &PermissionSet) -> UserPermissionSets {
    UserPermissionSets {
        own: PermissionSet::default(),
        groups: set.clone(),
    }
}

/// The refusal for giving a permission the caller does not hold.
pub(super) fn grant_exceeds_actor() -> AppError {
    AppError::unauthorized_reason(
        crate::SecurityReason::GrantExceedsActor,
        "you cannot grant a permission you do not hold",
    )
}

type AdminCheck = Arc<dyn Fn(&AdminCensus, &AdminCensus) -> AppResult<()> + Send + Sync>;

/// What an access change must pass inside its write: a check of the
/// administrators before and after it, and the limit on what it may give and
/// whom it may change when a person without every permission makes it.
#[derive(Clone)]
pub struct AccessGuard {
    administrators: AdminCheck,
    grant_limit: Option<GrantLimit>,
}

impl AccessGuard {
    pub fn new(
        administrators: impl Fn(&AdminCensus, &AdminCensus) -> AppResult<()> + Send + Sync + 'static,
    ) -> Self {
        Self {
            administrators: Arc::new(administrators),
            grant_limit: None,
        }
    }

    pub fn with_grant_limit(mut self, limit: Option<GrantLimit>) -> Self {
        self.grant_limit = limit;
        self
    }

    pub fn check_administrators(&self, before: &AdminCensus, after: &AdminCensus) -> AppResult<()> {
        (self.administrators)(before, after)
    }

    /// The limit on what the change may give and whom it may change. With
    /// none, the sets it touches need not be read.
    pub fn grant_limit(&self) -> Option<&GrantLimit> {
        self.grant_limit.as_ref()
    }
}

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
    AccessGuard::new(move |before: &AdminCensus, after: &AdminCensus| {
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

#[cfg(all(test, unit_test_group = "4"))]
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
            reason(guard.check_administrators(&before, &after)),
            Some(super::super::refusal::GroupRefusal::LastAdministrator.code())
        );
        let other = census(&[("a", true, None, full()), ("b", false, None, full())]);
        let after = census(&[("b", false, None, full())]);
        assert!(guard.check_administrators(&other, &after).is_ok());
    }

    #[test]
    fn the_last_administrator_who_can_sign_in_counts_only_with_form_login() {
        let before = census(&[("a", true, Some(HASH), full()), ("b", false, None, full())]);
        let after = census(&[("b", false, None, full())]);
        let without_form_login = admin_guard(None, false, GuardRefusals::groups());
        assert!(
            without_form_login
                .check_administrators(&before, &after)
                .is_ok()
        );
        let with_form_login = admin_guard(None, true, GuardRefusals::groups());
        assert_eq!(
            reason(with_form_login.check_administrators(&before, &after)),
            Some(super::super::refusal::GroupRefusal::LastAdministrator.code())
        );
        // Nobody could sign in before either: nothing is lost.
        let unusable = census(&[("a", true, None, full()), ("b", false, None, full())]);
        assert!(
            with_form_login
                .check_administrators(&unusable, &after)
                .is_ok()
        );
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
            reason(guard.check_administrators(&before, &after)),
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
        assert!(guard.check_administrators(&before, &kept).is_ok());
    }
}
