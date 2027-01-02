//! The accounts and effective permissions requests have loaded, kept in
//! memory so that a request from someone already known reads neither again.
//!
//! What is kept is only what the stores hold about an account: its row
//! without the password hash, and its permissions before anything the
//! caller's kind or credential takes away. A session, an API key, an OAuth
//! grant and a paired device are checked on every request and never kept.
//!
//! Every write to a store that decides access goes through
//! [`super::watched_stores`], which forgets everything kept once the write is
//! over and before its caller learns the result. Forgetting replaces the whole
//! cache: a read still running then fills the one that was dropped, so what
//! it read before the write is never handed to a later request.

use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use scryer_domain::{User, UserAuthorization};
use tokio::time::Instant;

use crate::answer_cache::AnswerCache;
use crate::{AppError, AppResult, AppUseCase};

/// How long anything is kept after its read began. Writes made through the
/// application are seen at once; this bounds what another program changing
/// the database by hand can leave behind.
const KEPT_FOR: Duration = Duration::from_secs(60);

/// How long every request reads the stores after a write whose outcome is
/// not known: its caller went away, or the store failed, and the database may
/// still commit it.
const UNKNOWN_OUTCOME_READS: Duration = Duration::from_secs(60);

/// The most accounts, and the most sets of permissions, kept at once. The
/// oldest goes when room is needed.
const MOST_KEPT: usize = 256;

/// Which account a request asks for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum AccountKey {
    Id(String),
    /// Whoever holds the default administrator's username.
    DefaultAdministrator,
}

/// What was loaded since the last write.
struct Loaded {
    accounts: AnswerCache<AccountKey, User>,
    permissions: AnswerCache<String, UserAuthorization>,
}

impl Default for Loaded {
    fn default() -> Self {
        Self {
            accounts: AnswerCache::new(KEPT_FOR, MOST_KEPT),
            permissions: AnswerCache::new(KEPT_FOR, MOST_KEPT),
        }
    }
}

#[derive(Default)]
struct State {
    loaded: Arc<Loaded>,
    /// Until when nothing is kept, after a write of unknown outcome.
    read_stores_until: Option<Instant>,
}

/// Why a read left nothing to keep.
enum NotKept {
    NoSuchAccount,
    Failed(AppError),
}

#[derive(Default)]
pub(crate) struct LoadedAccounts {
    state: Mutex<State>,
}

impl LoadedAccounts {
    /// Where a read that starts now may keep its result, or `None` while
    /// nothing may be kept. Taken before the read, so a write that ends
    /// during the read leaves its result behind.
    fn current(&self) -> Option<Arc<Loaded>> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(until) = state.read_stores_until {
            if Instant::now() < until {
                return None;
            }
            state.read_stores_until = None;
        }
        Some(state.loaded.clone())
    }

    fn forget(&self, outcome_known: bool) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.loaded = Arc::default();
        if !outcome_known {
            state.read_stores_until = Some(Instant::now() + UNKNOWN_OUTCOME_READS);
        }
    }

    /// Forgets everything kept.
    pub(super) fn forget_all(&self) {
        self.forget(true);
    }

    /// Runs one write to a store that decides access, then forgets
    /// everything kept, however the write ends.
    pub(super) async fn through_write<T>(
        &self,
        write: impl Future<Output = AppResult<T>>,
    ) -> AppResult<T> {
        struct ForgetWhenOver<'a> {
            accounts: &'a LoadedAccounts,
            outcome_known: bool,
        }
        impl Drop for ForgetWhenOver<'_> {
            fn drop(&mut self) {
                self.accounts.forget(self.outcome_known);
            }
        }

        let mut over = ForgetWhenOver {
            accounts: self,
            outcome_known: false,
        };
        let result = write.await;
        over.outcome_known = !matches!(
            result,
            Err(AppError::Repository(_) | AppError::RepositoryFailure { .. })
        );
        result
    }

    /// The account, without its password hash. An account that does not
    /// exist and a failed read are never kept.
    async fn account<R>(&self, key: AccountKey, read: impl FnOnce() -> R) -> AppResult<Option<User>>
    where
        R: Future<Output = AppResult<Option<User>>>,
    {
        let read = || async {
            match read().await {
                Ok(Some(mut user)) => {
                    user.password_hash = None;
                    Ok(user)
                }
                Ok(None) => Err(NotKept::NoSuchAccount),
                Err(error) => Err(NotKept::Failed(error)),
            }
        };
        let found = match self.current() {
            Some(loaded) => loaded.accounts.get_or_ask(key, read).await,
            None => read().await,
        };
        match found {
            Ok(user) => Ok(Some(user)),
            Err(NotKept::NoSuchAccount) => Ok(None),
            Err(NotKept::Failed(error)) => Err(error),
        }
    }

    /// The effective permissions stored for an account.
    pub(super) async fn permissions<R>(
        &self,
        user_id: &str,
        read: impl FnOnce() -> R,
    ) -> AppResult<UserAuthorization>
    where
        R: Future<Output = AppResult<UserAuthorization>>,
    {
        match self.current() {
            Some(loaded) => {
                loaded
                    .permissions
                    .get_or_ask(user_id.to_string(), read)
                    .await
            }
            None => read().await,
        }
    }
}

impl AppUseCase {
    /// The account a request acts as, as stored now, without its password
    /// hash. Code that checks or changes a password, or decides a write from
    /// the row, reads the store itself.
    pub(crate) async fn account_for_request(&self, user_id: &str) -> AppResult<Option<User>> {
        let identity = &self.services.identity;
        identity
            .loaded_accounts
            .account(AccountKey::Id(user_id.to_string()), || {
                identity.users.get_by_id(user_id)
            })
            .await
    }

    /// The default administrator's account, as
    /// [`Self::account_for_request`] gives any other.
    pub(super) async fn default_administrator_for_request(&self) -> AppResult<Option<User>> {
        self.services
            .identity
            .loaded_accounts
            .account(AccountKey::DefaultAdministrator, || {
                self.find_default_user()
            })
            .await
    }

    /// Forgets every account and permission kept in memory. Only a test that
    /// writes to the stores without going through the application needs it:
    /// the application's own writes forget them already.
    #[doc(hidden)]
    pub fn forget_loaded_accounts(&self) {
        self.services.identity.loaded_accounts.forget_all();
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use scryer_domain::AppPermissionMask;
    use tokio::sync::oneshot;

    const USER: &str = "synthetic-user";

    fn holding(app: AppPermissionMask) -> UserAuthorization {
        UserAuthorization {
            app,
            ..UserAuthorization::default()
        }
    }

    async fn read_app(
        accounts: &LoadedAccounts,
        reads: &AtomicUsize,
        stored: AppPermissionMask,
    ) -> AppPermissionMask {
        accounts
            .permissions(USER, || async {
                reads.fetch_add(1, Ordering::SeqCst);
                Ok(holding(stored))
            })
            .await
            .expect("read")
            .app
    }

    #[tokio::test]
    async fn a_read_begun_before_a_write_is_never_served_after_it() {
        let accounts = LoadedAccounts::default();
        let reads = AtomicUsize::new(0);
        let (reply, stored_before) = oneshot::channel();
        let early = accounts.permissions(USER, || async {
            Ok(holding(stored_before.await.expect("store reply")))
        });
        tokio::pin!(early);
        assert!(futures_util::poll!(early.as_mut()).is_pending());

        accounts
            .through_write(async { Ok(()) })
            .await
            .expect("write");
        // The early read answers its own caller only now, with what the
        // store held before the write.
        reply.send(AppPermissionMask::MANAGE_LISTS).expect("reader");
        assert_eq!(
            early.await.expect("read").app,
            AppPermissionMask::MANAGE_LISTS
        );

        let after = read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(after, AppPermissionMask::NONE);
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_reader_that_comes_after_a_write_does_not_wait_for_an_older_read() {
        let accounts = LoadedAccounts::default();
        let reads = AtomicUsize::new(0);
        let (reply, stored_before) = oneshot::channel();
        let early = accounts.permissions(USER, || async {
            Ok(holding(stored_before.await.expect("store reply")))
        });
        tokio::pin!(early);
        assert!(futures_util::poll!(early.as_mut()).is_pending());
        accounts
            .through_write(async { Ok(()) })
            .await
            .expect("write");

        let after = read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(after, AppPermissionMask::NONE);

        // The older read ending last changes nothing either.
        reply.send(AppPermissionMask::MANAGE_LISTS).expect("reader");
        early.await.expect("read");
        let again = read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(again, AppPermissionMask::NONE);
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn what_is_read_while_a_write_is_open_is_forgotten_when_it_ends() {
        let accounts = LoadedAccounts::default();
        let reads = AtomicUsize::new(0);
        let (commit, committed) = oneshot::channel::<()>();
        let write = accounts.through_write(async {
            committed.await.expect("commit");
            Ok(())
        });
        tokio::pin!(write);
        assert!(futures_util::poll!(write.as_mut()).is_pending());

        read_app(&accounts, &reads, AppPermissionMask::MANAGE_LISTS).await;
        commit.send(()).expect("writer");
        write.await.expect("write");
        let after = read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(after, AppPermissionMask::NONE);
        assert_eq!(reads.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn nothing_is_kept_for_a_while_after_a_write_of_unknown_outcome() {
        for abandoned in [true, false] {
            let accounts = LoadedAccounts::default();
            let reads = AtomicUsize::new(0);
            read_app(&accounts, &reads, AppPermissionMask::MANAGE_LISTS).await;
            if abandoned {
                let mut write =
                    Box::pin(accounts.through_write(std::future::pending::<AppResult<()>>()));
                assert!(futures_util::poll!(write.as_mut()).is_pending());
                drop(write);
            } else {
                let failed: AppResult<()> = accounts
                    .through_write(async { Err(AppError::Repository("connection lost".into())) })
                    .await;
                assert!(failed.is_err());
            }

            // The database may commit between these two reads.
            read_app(&accounts, &reads, AppPermissionMask::MANAGE_LISTS).await;
            let after = read_app(&accounts, &reads, AppPermissionMask::NONE).await;
            assert_eq!(after, AppPermissionMask::NONE);
            assert_eq!(reads.load(Ordering::SeqCst), 3);

            tokio::time::advance(UNKNOWN_OUTCOME_READS).await;
            read_app(&accounts, &reads, AppPermissionMask::NONE).await;
            read_app(&accounts, &reads, AppPermissionMask::NONE).await;
            assert_eq!(reads.load(Ordering::SeqCst), 4, "kept again");
        }
    }

    #[tokio::test]
    async fn a_refused_write_forgets_but_reads_are_kept_again_at_once() {
        let accounts = LoadedAccounts::default();
        let reads = AtomicUsize::new(0);
        read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        let refused: AppResult<()> = accounts
            .through_write(async { Err(AppError::Validation("refused".into())) })
            .await;
        assert!(refused.is_err());
        read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(reads.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn accounts_are_kept_without_a_password_hash_and_only_when_they_exist() {
        let accounts = LoadedAccounts::default();
        let key = || AccountKey::Id(USER.to_string());
        let missing = accounts.account(key(), || async { Ok(None) }).await;
        assert!(missing.expect("read").is_none());
        let failed = accounts
            .account(key(), || async {
                Err(AppError::Repository("store down".into()))
            })
            .await;
        assert!(matches!(failed, Err(AppError::Repository(_))));

        let mut stored = User::new_admin("synthetic-user");
        stored.password_hash = Some("synthetic-hash".into());
        let first = accounts
            .account(key(), || async { Ok(Some(stored.clone())) })
            .await
            .expect("read")
            .expect("account");
        assert_eq!(first.password_hash, None);
        let kept = accounts
            .account(key(), || async { panic!("already kept") })
            .await
            .expect("read")
            .expect("account");
        assert_eq!(kept.id, stored.id);
        assert_eq!(kept.password_hash, None);
    }

    #[tokio::test(start_paused = true)]
    async fn what_is_kept_is_bounded_in_number_and_age() {
        let accounts = LoadedAccounts::default();
        for number in 0..MOST_KEPT + 40 {
            accounts
                .permissions(&format!("synthetic-{number}"), || async {
                    Ok(UserAuthorization::default())
                })
                .await
                .expect("read");
        }
        let loaded = accounts.current().expect("keeping");
        assert_eq!(loaded.permissions.len(), MOST_KEPT);

        tokio::time::advance(KEPT_FOR).await;
        let reads = AtomicUsize::new(0);
        read_app(&accounts, &reads, AppPermissionMask::NONE).await;
        assert_eq!(loaded.permissions.len(), 1);
    }
}
