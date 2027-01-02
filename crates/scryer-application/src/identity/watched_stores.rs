//! The stores whose writes decide who may do what, wrapped so that every
//! write forgets the accounts and permissions kept in memory.
//!
//! The services builder wraps these stores, so nothing in the application
//! holds one that is not watched. Each write counts, whichever user it names
//! and whether or not it changes a permission. Every method is written out: a
//! provided method left out here would run the trait's default instead of the
//! store's own.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use scryer_domain::{
    ExternalAccountProvider, Library, MediaFacet, PermissionGroup, PermissionSet, User,
    UserExternalAccount, UserLoginStatus,
};

use super::loaded_accounts::LoadedAccounts;
use super::{
    AccessChange, AccessChangeOutcome, AccessGuard, AccessRepository, AdminCensus, GroupListParts,
    GroupMemberPage, GroupPage, MemberListParts, UserGroupMembership, UserPermissionSets,
};
use crate::{
    AppResult, LibraryRepository, LibraryRootDraft, UnreadableLibrary,
    UserExternalAccountRepository, UserRepository,
};

struct Watched<S: ?Sized> {
    store: Arc<S>,
    accounts: Arc<LoadedAccounts>,
}

impl LoadedAccounts {
    fn watch<S: ?Sized>(self: &Arc<Self>, store: Arc<S>) -> Arc<Watched<S>> {
        // What an earlier store answered says nothing about this one.
        self.forget_all();
        Arc::new(Watched {
            store,
            accounts: self.clone(),
        })
    }

    pub(crate) fn watch_users(
        self: &Arc<Self>,
        store: Arc<dyn UserRepository>,
    ) -> Arc<dyn UserRepository> {
        self.watch(store)
    }

    pub(crate) fn watch_access(
        self: &Arc<Self>,
        store: Arc<dyn AccessRepository>,
    ) -> Arc<dyn AccessRepository> {
        self.watch(store)
    }

    pub(crate) fn watch_external_accounts(
        self: &Arc<Self>,
        store: Arc<dyn UserExternalAccountRepository>,
    ) -> Arc<dyn UserExternalAccountRepository> {
        self.watch(store)
    }

    pub(crate) fn watch_libraries(
        self: &Arc<Self>,
        store: Arc<dyn LibraryRepository>,
    ) -> Arc<dyn LibraryRepository> {
        self.watch(store)
    }
}

#[async_trait]
#[deny(clippy::missing_trait_methods)]
impl UserRepository for Watched<dyn UserRepository> {
    async fn initial_authentication_state(
        &self,
    ) -> AppResult<Option<crate::initial_auth::SetupState>> {
        self.store.initial_authentication_state().await
    }

    async fn complete_initial_authentication(&self, user: User) -> AppResult<User> {
        self.accounts
            .through_write(self.store.complete_initial_authentication(user))
            .await
    }

    async fn prepare_initial_authentication_recovery(&self, id: &str) -> AppResult<Option<User>> {
        self.accounts
            .through_write(self.store.prepare_initial_authentication_recovery(id))
            .await
    }

    async fn get_by_username(&self, username: &str) -> AppResult<Option<User>> {
        self.store.get_by_username(username).await
    }

    async fn account_timestamps(
        &self,
        user_id: &str,
    ) -> AppResult<Option<crate::types::UserAccountTimestamps>> {
        self.store.account_timestamps(user_id).await
    }

    async fn record_sign_in(
        &self,
        user_id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        self.accounts
            .through_write(self.store.record_sign_in(user_id, at))
            .await
    }

    async fn get_login_snapshot_by_username(
        &self,
        username: &str,
    ) -> AppResult<Option<crate::types::UserLoginSnapshot>> {
        self.store.get_login_snapshot_by_username(username).await
    }

    async fn create(&self, user: User, permissions: PermissionSet) -> AppResult<User> {
        self.accounts
            .through_write(self.store.create(user, permissions))
            .await
    }

    async fn bootstrap_seed_is_uninitialized(&self, id: &str) -> AppResult<bool> {
        self.store.bootstrap_seed_is_uninitialized(id).await
    }

    async fn create_bootstrap_admin(
        &self,
        user: User,
        permissions: PermissionSet,
        initialize_seed: bool,
    ) -> AppResult<User> {
        self.accounts
            .through_write(
                self.store
                    .create_bootstrap_admin(user, permissions, initialize_seed),
            )
            .await
    }

    async fn list_all(&self) -> AppResult<Vec<User>> {
        self.store.list_all().await
    }

    async fn list_usernames(&self) -> AppResult<Vec<String>> {
        self.store.list_usernames().await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<User>> {
        self.store.get_by_id(id).await
    }

    async fn auth_session_version(&self, user_id: &str) -> AppResult<Option<String>> {
        self.store.auth_session_version(user_id).await
    }

    async fn rotate_auth_session_version(
        &self,
        user_id: &str,
        auth_session_version: &str,
    ) -> AppResult<User> {
        self.accounts
            .through_write(
                self.store
                    .rotate_auth_session_version(user_id, auth_session_version),
            )
            .await
    }

    async fn reset_authentication_factors_and_invalidate_sessions(
        &self,
        user_id: &str,
        auth_session_version: &str,
    ) -> AppResult<()> {
        self.accounts
            .through_write(
                self.store
                    .reset_authentication_factors_and_invalidate_sessions(
                        user_id,
                        auth_session_version,
                    ),
            )
            .await
    }

    async fn update_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
    ) -> AppResult<User> {
        self.accounts
            .through_write(self.store.update_password_and_invalidate_sessions(
                id,
                password_hash,
                password_change_required,
                auth_session_version,
            ))
            .await
    }

    async fn update_own_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
        expected_password_hash: Option<&str>,
    ) -> AppResult<User> {
        self.accounts
            .through_write(self.store.update_own_password_and_invalidate_sessions(
                id,
                password_hash,
                password_change_required,
                auth_session_version,
                expected_password_hash,
            ))
            .await
    }

    async fn complete_required_password_change(
        &self,
        id: &str,
        password_hash: String,
        expected_auth_session_version: &Option<String>,
        auth_session_version: &str,
    ) -> AppResult<User> {
        self.accounts
            .through_write(self.store.complete_required_password_change(
                id,
                password_hash,
                expected_auth_session_version,
                auth_session_version,
            ))
            .await
    }

    async fn update_login_status_and_rotate_session(
        &self,
        id: &str,
        status: UserLoginStatus,
        auth_session_version: &str,
    ) -> AppResult<User> {
        self.accounts
            .through_write(self.store.update_login_status_and_rotate_session(
                id,
                status,
                auth_session_version,
            ))
            .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.accounts.through_write(self.store.delete(id)).await
    }
}

#[async_trait]
#[deny(clippy::missing_trait_methods)]
impl AccessRepository for Watched<dyn AccessRepository> {
    async fn permission_sets_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, UserPermissionSets>> {
        self.store.permission_sets_for_users(user_ids).await
    }

    async fn list_groups(
        &self,
        limit: usize,
        offset: usize,
        parts: GroupListParts,
    ) -> AppResult<GroupPage> {
        self.store.list_groups(limit, offset, parts).await
    }

    async fn groups_by_ids(&self, group_ids: &[String]) -> AppResult<Vec<PermissionGroup>> {
        self.store.groups_by_ids(group_ids).await
    }

    async fn list_group_members(
        &self,
        group_id: &str,
        limit: usize,
        offset: usize,
        parts: MemberListParts,
    ) -> AppResult<GroupMemberPage> {
        self.store
            .list_group_members(group_id, limit, offset, parts)
            .await
    }

    async fn group_memberships_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserGroupMembership>>> {
        self.store.group_memberships_for_users(user_ids).await
    }

    async fn admin_census(&self) -> AppResult<AdminCensus> {
        self.store.admin_census().await
    }

    async fn apply_access_change(
        &self,
        change: AccessChange,
        guard: AccessGuard,
    ) -> AppResult<AccessChangeOutcome> {
        self.accounts
            .through_write(self.store.apply_access_change(change, guard))
            .await
    }
}

#[async_trait]
#[deny(clippy::missing_trait_methods)]
impl UserExternalAccountRepository for Watched<dyn UserExternalAccountRepository> {
    async fn create(&self, account: UserExternalAccount) -> AppResult<UserExternalAccount> {
        self.accounts
            .through_write(self.store.create(account))
            .await
    }

    async fn create_or_get_by_provider_identity(
        &self,
        account: UserExternalAccount,
    ) -> AppResult<UserExternalAccount> {
        self.accounts
            .through_write(self.store.create_or_get_by_provider_identity(account))
            .await
    }

    async fn list_by_user_id(&self, user_id: &str) -> AppResult<Vec<UserExternalAccount>> {
        self.store.list_by_user_id(user_id).await
    }

    async fn list_by_user_ids(&self, user_ids: &[String]) -> AppResult<Vec<UserExternalAccount>> {
        self.store.list_by_user_ids(user_ids).await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<UserExternalAccount>> {
        self.store.get_by_id(id).await
    }

    async fn get_by_provider_identity(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
        external_user_id: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        self.store
            .get_by_provider_identity(provider, connection_id, external_user_id)
            .await
    }

    async fn get_pending_claim_by_provider_username(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
        username: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        self.store
            .get_pending_claim_by_provider_username(provider, connection_id, username)
            .await
    }

    async fn list_verified_by_connection(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
    ) -> AppResult<Vec<UserExternalAccount>> {
        self.store
            .list_verified_by_connection(provider, connection_id)
            .await
    }

    async fn list_user_ids_by_connection(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
    ) -> AppResult<Vec<String>> {
        self.store
            .list_user_ids_by_connection(provider, connection_id)
            .await
    }

    async fn update(&self, account: UserExternalAccount) -> AppResult<UserExternalAccount> {
        self.accounts
            .through_write(self.store.update(account))
            .await
    }

    async fn create_auto_added_user_with_account(
        &self,
        user: User,
        permissions: PermissionSet,
        account: UserExternalAccount,
    ) -> AppResult<(User, UserExternalAccount)> {
        self.accounts
            .through_write(self.store.create_auto_added_user_with_account(
                user,
                permissions,
                account,
            ))
            .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.accounts.through_write(self.store.delete(id)).await
    }

    async fn get_by_oidc_identity(
        &self,
        provider_id: &str,
        issuer: &str,
        subject: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        self.store
            .get_by_oidc_identity(provider_id, issuer, subject)
            .await
    }

    async fn create_or_get_by_oidc_identity(
        &self,
        account: UserExternalAccount,
        issuer: &str,
    ) -> AppResult<UserExternalAccount> {
        self.accounts
            .through_write(self.store.create_or_get_by_oidc_identity(account, issuer))
            .await
    }

    async fn create_auto_added_user_with_oidc_identity(
        &self,
        user: User,
        permissions: PermissionSet,
        account: UserExternalAccount,
        issuer: &str,
    ) -> AppResult<(User, UserExternalAccount)> {
        self.accounts
            .through_write(self.store.create_auto_added_user_with_oidc_identity(
                user,
                permissions,
                account,
                issuer,
            ))
            .await
    }
}

/// Deleting a library deletes every permission held on it, and a library
/// made later may have the same id.
#[async_trait]
#[deny(clippy::missing_trait_methods)]
impl LibraryRepository for Watched<dyn LibraryRepository> {
    async fn list(&self, facet: Option<MediaFacet>) -> AppResult<Vec<Library>> {
        self.store.list(facet).await
    }

    async fn list_unreadable(&self) -> AppResult<Vec<UnreadableLibrary>> {
        self.store.list_unreadable().await
    }

    async fn list_root_paths(&self) -> AppResult<Vec<String>> {
        self.store.list_root_paths().await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<Library>> {
        self.store.get_by_id(id).await
    }

    async fn default_for_facet(&self, facet: MediaFacet) -> AppResult<Option<Library>> {
        self.store.default_for_facet(facet).await
    }

    async fn create(&self, library: Library, roots: Vec<LibraryRootDraft>) -> AppResult<Library> {
        self.accounts
            .through_write(self.store.create(library, roots))
            .await
    }

    async fn update(
        &self,
        library_id: &str,
        name: String,
        slug: String,
        roots: Vec<LibraryRootDraft>,
    ) -> AppResult<Library> {
        self.accounts
            .through_write(self.store.update(library_id, name, slug, roots))
            .await
    }

    async fn set_root_path(&self, root_id: &str, path: &str) -> AppResult<Library> {
        self.accounts
            .through_write(self.store.set_root_path(root_id, path))
            .await
    }

    async fn delete_library(&self, library_id: &str) -> AppResult<bool> {
        self.accounts
            .through_write(self.store.delete_library(library_id))
            .await
    }

    async fn title_library_id(&self, title_id: &str) -> AppResult<Option<String>> {
        self.store.title_library_id(title_id).await
    }

    async fn root_title_counts(&self) -> AppResult<HashMap<String, i64>> {
        self.store.root_title_counts().await
    }

    async fn unreadable_title_counts_by_root(
        &self,
        library_id: &str,
    ) -> AppResult<HashMap<String, i64>> {
        self.store.unreadable_title_counts_by_root(library_id).await
    }

    async fn full_hash_backfill_enabled(
        &self,
        library_ids: &[String],
    ) -> AppResult<HashMap<String, bool>> {
        self.store.full_hash_backfill_enabled(library_ids).await
    }

    async fn set_full_hash_backfill_enabled(
        &self,
        library_id: &str,
        enabled: bool,
    ) -> AppResult<bool> {
        self.accounts
            .through_write(
                self.store
                    .set_full_hash_backfill_enabled(library_id, enabled),
            )
            .await
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use chrono::Utc;
    use scryer_domain::{ExternalAccountStatus, UserAuthorization};

    use super::*;
    use crate::identity::NullAccessRepository;
    use crate::null_repositories::test_nulls::NullUserRepository;
    use crate::null_repositories::{NullLibraryRepository, NullUserExternalAccountRepository};

    async fn read(accounts: &LoadedAccounts, reads: &AtomicUsize) {
        accounts
            .permissions("synthetic-user", || async {
                reads.fetch_add(1, Ordering::SeqCst);
                Ok(UserAuthorization::default())
            })
            .await
            .expect("read permissions");
    }

    /// Calls each method on a watched store of its own, and checks how many
    /// reads a request before it and one after it need together.
    macro_rules! reads_around {
        ($reads:literal, $watch:ident($store:expr): $($method:ident($($argument:expr),*)),+ $(,)?) => {
            $({
                let accounts = Arc::new(LoadedAccounts::default());
                let store = accounts.$watch(Arc::new($store));
                let reads = AtomicUsize::new(0);
                read(&accounts, &reads).await;
                let _ = store.$method($($argument),*).await;
                read(&accounts, &reads).await;
                assert_eq!(reads.load(Ordering::SeqCst), $reads, stringify!($method));
            })+
        };
    }

    fn user() -> User {
        User::new_admin("synthetic-user")
    }

    fn account() -> UserExternalAccount {
        let now = Utc::now();
        UserExternalAccount {
            id: "synthetic-link".into(),
            user_id: "synthetic-user".into(),
            provider: ExternalAccountProvider::Oidc,
            connection_id: "synthetic-provider".into(),
            external_user_id: None,
            username: "synthetic".into(),
            display_name: None,
            avatar_url: None,
            status: ExternalAccountStatus::Active,
            verified_at: None,
            last_login_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn library() -> Library {
        let now = Utc::now();
        Library {
            id: "synthetic-library".into(),
            facet: MediaFacet::Movie,
            name: "Synthetic".into(),
            slug: "synthetic".into(),
            is_default: false,
            roots: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    #[tokio::test]
    async fn every_write_to_a_watched_store_forgets_what_was_loaded() {
        let set = PermissionSet::default;
        reads_around!(2, watch_users(NullUserRepository):
            complete_initial_authentication(user()),
            prepare_initial_authentication_recovery("u"),
            record_sign_in("u", Utc::now()),
            create(user(), set()),
            create_bootstrap_admin(user(), set(), false),
            rotate_auth_session_version("u", "v"),
            reset_authentication_factors_and_invalidate_sessions("u", "v"),
            update_password_and_invalidate_sessions("u", "h".into(), false, "v"),
            update_own_password_and_invalidate_sessions("u", "h".into(), false, "v", None),
            complete_required_password_change("u", "h".into(), &None, "v"),
            update_login_status_and_rotate_session("u", UserLoginStatus::Disabled, "v"),
            delete("u"),
        );
        reads_around!(2, watch_access(NullAccessRepository):
            apply_access_change(
                AccessChange::DeleteUser { user_id: "u".into() },
                AccessGuard::new(|_, _| Ok(()))
            ),
        );
        reads_around!(2, watch_external_accounts(NullUserExternalAccountRepository):
            create(account()),
            create_or_get_by_provider_identity(account()),
            update(account()),
            create_auto_added_user_with_account(user(), set(), account()),
            delete("a"),
            create_or_get_by_oidc_identity(account(), "issuer"),
            create_auto_added_user_with_oidc_identity(user(), set(), account(), "issuer"),
        );
        reads_around!(2, watch_libraries(NullLibraryRepository):
            create(library(), Vec::new()),
            update("l", "Name".into(), "slug".into(), Vec::new()),
            set_root_path("r", "/synthetic"),
            delete_library("l"),
            set_full_hash_backfill_enabled("l", true),
        );
    }

    #[tokio::test]
    async fn reading_a_watched_store_forgets_nothing() {
        reads_around!(1, watch_users(NullUserRepository):
            get_by_id("u"),
            get_by_username("u"),
            list_all(),
            auth_session_version("u"),
        );
        reads_around!(1, watch_access(NullAccessRepository):
            permission_sets_for_users(&[]),
            admin_census(),
        );
        reads_around!(1, watch_external_accounts(NullUserExternalAccountRepository):
            list_by_user_id("u"),
        );
        reads_around!(1, watch_libraries(NullLibraryRepository):
            list(None),
            get_by_id("l"),
        );
    }
}
