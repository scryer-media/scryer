//! Who stored work is for. Queued jobs, imports, searches and lists name
//! their owner with [`WorkOwner`], and [`AppUseCase::caller_for_work`] turns
//! it back into a caller with today's permissions when the work runs.

use scryer_domain::{CallerKind, User};

use crate::{AppResult, AppUseCase};

/// Who queued a piece of work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkOwner {
    /// Scryer's own work.
    Scryer,
    /// A user's work.
    User { user_id: String },
}

impl WorkOwner {
    /// Who owns work started by this caller.
    pub fn of(actor: &User) -> Self {
        if is_scryer(actor) {
            Self::Scryer
        } else {
            Self::User {
                user_id: actor.id.clone(),
            }
        }
    }

    /// Reads an owner back from a stored user id, where no id means Scryer.
    pub fn from_stored_user_id(user_id: Option<&str>) -> Self {
        match user_id {
            Some(user_id) if user_id != User::SYSTEM_EXECUTION_ID => Self::User {
                user_id: user_id.to_string(),
            },
            _ => Self::Scryer,
        }
    }

    /// The user id to store, if the owner is a user. Scryer has no user row.
    pub fn user_id(&self) -> Option<&str> {
        match self {
            Self::Scryer => None,
            Self::User { user_id } => Some(user_id),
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
        let user_id = match owner {
            WorkOwner::Scryer => return Ok(Some(scryer_caller())),
            WorkOwner::User { user_id } => user_id,
        };
        let Some(user) = self.services.identity.users.get_by_id(user_id).await? else {
            return Ok(None);
        };
        // Like every permission check, a user whose permissions are already
        // in hand keeps them.
        if user.authorization.loaded {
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
}
