//! Who stored work is for. Queued jobs, imports, searches and lists name
//! their owner with [`WorkOwner`], and [`AppUseCase::caller_for_work`] turns
//! it back into a caller with today's permissions when the work runs.

use scryer_domain::{CallerAuthentication, CallerIdentity, CallerKind, PermissionSet, User};

use crate::{AppResult, AppUseCase};

/// Who queued a piece of work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkOwner {
    /// Scryer's own work.
    Scryer,
    /// A user's work. `limit` is a copy of the limit of the API key that
    /// queued it: the work runs with the user's permissions at that time,
    /// cut to it.
    User {
        user_id: String,
        limit: Option<PermissionSet>,
    },
}

impl WorkOwner {
    /// Who owns work started by this caller.
    pub fn of(actor: &User) -> Self {
        if is_scryer(actor) {
            Self::Scryer
        } else {
            Self::User {
                user_id: actor.id.clone(),
                limit: actor.permission_limit().cloned(),
            }
        }
    }

    /// The owner of a user's work queued without an API key's limit.
    pub fn user(user_id: impl Into<String>) -> Self {
        Self::User {
            user_id: user_id.into(),
            limit: None,
        }
    }

    /// Reads an owner back from a stored user id, where no id means Scryer.
    pub fn from_stored_user_id(user_id: Option<&str>) -> Self {
        match user_id {
            Some(user_id) if user_id != User::SYSTEM_EXECUTION_ID => Self::user(user_id),
            _ => Self::Scryer,
        }
    }

    /// The user id to store, if the owner is a user. Scryer has no user row.
    pub fn user_id(&self) -> Option<&str> {
        match self {
            Self::Scryer => None,
            Self::User { user_id, .. } => Some(user_id),
        }
    }

    /// Adds the stored copy of the limit the work was queued under.
    pub fn with_limit(self, stored: Option<PermissionSet>) -> Self {
        match self {
            Self::User { user_id, .. } => Self::User {
                user_id,
                limit: stored,
            },
            Self::Scryer => Self::Scryer,
        }
    }

    /// The copy of the limit to store beside the owner's id, if any.
    pub fn limit(&self) -> Option<&PermissionSet> {
        match self {
            Self::Scryer => None,
            Self::User { limit, .. } => limit.as_ref(),
        }
    }

    pub fn is_scryer(&self) -> bool {
        matches!(self, Self::Scryer)
    }
}

/// True when this caller is Scryer itself.
pub fn is_scryer(actor: &User) -> bool {
    actor.caller().kind == CallerKind::Scryer || actor.is_system_execution_actor()
}

/// The one caller Scryer's own work runs as.
pub fn scryer_caller() -> User {
    User::system_execution_actor()
}

impl AppUseCase {
    /// The caller stored work runs as, with today's permissions. `None` when
    /// the owning user no longer exists; the caller decides what that means
    /// for its work. A disabled user is returned as stored, and each caller
    /// keeps its own rule for that.
    pub async fn caller_for_work(&self, owner: &WorkOwner) -> AppResult<Option<User>> {
        let (user_id, limit) = match owner {
            WorkOwner::Scryer => return Ok(Some(scryer_caller())),
            WorkOwner::User { user_id, limit } => (user_id, limit),
        };
        let Some(mut user) = self.services.identity.users.get_by_id(user_id).await? else {
            return Ok(None);
        };
        if let Some(limit) = limit {
            user.set_caller(CallerIdentity::new(
                CallerKind::ApiKey,
                CallerAuthentication::ApiKey,
            ));
            super::set_key_limit(&mut user, Some(limit.clone()));
        }
        // Like every permission check, a user whose permissions are already
        // in hand keeps them, cut to the stored limit.
        if user.authorization.loaded {
            if let Some(limit) = user.authorization.caller.limit.clone() {
                super::key_limits::apply_key_limit(&mut user.authorization, &limit);
            }
            return Ok(Some(user));
        }
        self.attach_user_authorization(user).await.map(Some)
    }

    /// The same caller, read again for work that outlives the request: the
    /// account's current permissions and login status, with the caller's
    /// kind and any API key limit kept. `None` when the account no longer
    /// exists.
    pub async fn refreshed_caller(&self, actor: &User) -> AppResult<Option<User>> {
        if is_scryer(actor) {
            return Ok(Some(scryer_caller()));
        }
        let Some(mut user) = self.services.identity.users.get_by_id(&actor.id).await? else {
            return Ok(None);
        };
        user.authorization.caller = actor.authorization.caller.clone();
        if user.authorization.loaded {
            if let Some(limit) = user.authorization.caller.limit.clone() {
                super::key_limits::apply_key_limit(&mut user.authorization, &limit);
            }
            return Ok(Some(user));
        }
        self.attach_user_authorization(user).await.map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scryer_has_no_stored_user_id() {
        let system = User::system_execution_actor();
        assert_eq!(WorkOwner::of(&system), WorkOwner::Scryer);
        assert_eq!(WorkOwner::of(&system).user_id(), None);
        assert_eq!(
            WorkOwner::from_stored_user_id(Some(User::SYSTEM_EXECUTION_ID)),
            WorkOwner::Scryer
        );
        assert_eq!(WorkOwner::from_stored_user_id(None), WorkOwner::Scryer);
    }

    #[test]
    fn a_person_owns_their_work_by_id() {
        let person = User::new_admin("someone");
        let owner = WorkOwner::of(&person);
        assert_eq!(owner.user_id(), Some(person.id.as_str()));
        assert_eq!(WorkOwner::from_stored_user_id(owner.user_id()), owner);
    }

    #[test]
    fn a_limited_key_s_work_keeps_a_copy_of_its_limit() {
        let mut key = User::new_admin("key-owner");
        let limit = PermissionSet {
            app: scryer_domain::AppPermissionMask::MANAGE_LISTS,
            ..PermissionSet::default()
        };
        super::super::set_key_limit(&mut key, Some(limit.clone()));
        let owner = WorkOwner::of(&key);
        assert_eq!(owner.limit(), Some(&limit.expanded()));
        let stored = owner.limit().cloned();
        assert_eq!(
            WorkOwner::from_stored_user_id(owner.user_id()).with_limit(stored),
            owner
        );
    }
}
