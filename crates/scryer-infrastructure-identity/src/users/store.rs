use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AdultOptIn, AppError, AppResult, SavedFilter, SavedFilterDraft, SavedFilterScope,
    SavedFilterUpdate, SortDirection, UiCatalogSort, UiCatalogViewMode, UiCatalogViewSetting,
    UiCatalogViewUpdate, UiDashboardBreakpoint, UiDashboardLayout, UiDashboardLayoutItem,
    UiDateTimeFormat, UiDefaultLandingView, UiDensity, UiDeviceClass, UiPalette, UiSettings,
    UiSettingsFacet, UiSettingsUpdate, UiSidebarMode, UiStyle, UiTableColumnSetting,
    UiTableViewMode, UiTheme, UiTourOutcome, UiTourProgress, UserExternalAccountRepository,
    UserLoginSnapshot, UserRepository, UserUiSettingsRepository,
};
use scryer_domain::{
    ExternalAccountProvider, ExternalAccountStatus, PermissionSet, User, UserAccountKind,
    UserExternalAccount, UserLoginStatus,
};

use super::access_store::{SetOwner, write_set_tx};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// `monitor_selections.owner_kind` for a media request's selection.
const MONITOR_SELECTION_OWNER_MEDIA_REQUEST: &str = "media_request";

#[derive(Clone)]
pub struct UserStore {
    pub(crate) datastore: StoreDatastore,
}

impl UserStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl UserRepository for UserStore {
    async fn initial_authentication_state(
        &self,
    ) -> AppResult<Option<scryer_application::initial_auth::SetupState>> {
        let row = SqlRuntime::fetch_optional(self.datastore.read_exec(),
            "SELECT CAST(value_json AS TEXT) AS state FROM settings_values WHERE id = 'initial-authentication-setup'", &[]).await?;
        row.map(|row| {
            scryer_codec::json::from_str(&row.text("state")?)
                .map_err(|_| AppError::Repository("invalid initial authentication state".into()))
        })
        .transpose()
    }

    async fn complete_initial_authentication(&self, user: User) -> AppResult<User> {
        SqlRuntime::run_in_transaction(&self.datastore, "complete_initial_authentication", move |tx| {
            let user = user.clone();
            Box::pin(async move {
                use scryer_application::initial_auth::{SetupState, refusal};
                if !transition_initial_auth_tx(tx, &SetupState::Choice, &SetupState::Complete).await? {
                    return Err(AppError::validation_refused(refusal::InitialAuthRefusal::AlreadyCompleted, "authentication setup is no longer awaiting a choice"));
                }
                let rows = tx.execute(
                    "UPDATE users SET password_hash = {}, password_change_required = {}, auth_session_version = {} WHERE id = {} AND username = 'admin' AND password_hash IS NULL",
                    &[SqlArg::OptText(user.password_hash.clone()), SqlArg::Bool(false), SqlArg::Text(scryer_domain::Id::new().0), SqlArg::Text(user.id.clone())],
                ).await?;
                if rows != 1 { return Err(AppError::validation_refused(refusal::InitialAuthRefusal::AlreadyCompleted, "the initial administrator has changed")); }
                let libraries = SqlRuntime::fetch_all(SqlExec::Tx(tx), "SELECT id FROM libraries", &[]).await?;
                let permissions = PermissionSet {
                    app: user.authorization.app,
                    all_libraries: Default::default(),
                    libraries: libraries.iter().map(|row| Ok((row.text("id")?, user.authorization.default_library))).collect::<AppResult<_>>()?,
                };
                write_set_tx(tx, SetOwner::User(&user.id), &permissions).await?;
                save_initial_auth_setting_tx(tx, "auth.form_login_enabled", user.password_hash.is_some()).await?;
                save_initial_auth_setting_tx(tx, "auth.skip_login_for_local_ips", false).await?;
                Ok(user)
            })
        }).await
    }

    async fn prepare_initial_authentication_recovery(&self, id: &str) -> AppResult<Option<User>> {
        let id = id.to_owned();
        SqlRuntime::run_in_transaction(&self.datastore, "prepare_initial_authentication_recovery", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                use scryer_application::initial_auth::{SetupState, refusal};
                let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT CAST(value_json AS TEXT) AS state FROM settings_values WHERE id = 'initial-authentication-setup'", &[]).await? else {
                    return Ok(None);
                };
                let previous: SetupState = scryer_codec::json::from_str(&row.text("state")?)
                    .map_err(|_| AppError::Repository("invalid initial authentication state".into()))?;
                if !previous.is_pending() { return Ok(None); }
                if !transition_initial_auth_tx(tx, &previous, &SetupState::PasswordReplacement { user_id: id.clone() }).await? {
                    return Err(AppError::validation_refused(refusal::InitialAuthRefusal::AlreadyCompleted, "authentication setup changed during recovery"));
                }
                let rows = tx.execute(
                    "UPDATE users SET password_change_required = {}, auth_session_version = {} WHERE id = {} AND password_hash IS NOT NULL",
                    &[SqlArg::Bool(true), SqlArg::Text(scryer_domain::Id::new().0), SqlArg::Text(id.clone())],
                ).await?;
                if rows != 1 { return Err(AppError::Repository("initial recovery administrator is missing credentials".into())); }
                save_initial_auth_setting_tx(tx, "auth.form_login_enabled", true).await?;
                save_initial_auth_setting_tx(tx, "auth.skip_login_for_local_ips", false).await?;
                load_user_by_id_tx(tx, &id).await
            })
        }).await
    }

    async fn get_by_username(&self, username: &str) -> AppResult<Option<User>> {
        load_user_by_username(self.datastore.read_exec(), username).await
    }

    async fn get_login_snapshot_by_username(
        &self,
        username: &str,
    ) -> AppResult<Option<UserLoginSnapshot>> {
        load_user_login_snapshot_by_username(self.datastore.read_exec(), username).await
    }

    async fn create(&self, user: User, permissions: PermissionSet) -> AppResult<User> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_user", move |tx| {
            let user = user.clone();
            let permissions = permissions.clone();
            Box::pin(async move {
                insert_user_tx(tx, &user).await?;
                // A new user with no permissions needs no set.
                if !permissions.is_empty() {
                    write_set_tx(tx, SetOwner::User(&user.id), &permissions).await?;
                }
                Ok(user)
            })
        })
        .await
    }

    // Canonical baselines seed this passwordless row without permission records.
    async fn bootstrap_seed_is_uninitialized(&self, id: &str) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(self.datastore.read_exec(),
            "SELECT id FROM users WHERE id = {} AND id = '00000000000000000000000000000001' AND username = 'admin' AND password_hash IS NULL AND auth_session_version IS NULL AND account_kind = 'local' AND status = 'active' AND NOT EXISTS (SELECT 1 FROM permission_sets WHERE user_id = users.id)",
            &[SqlArg::Text(id.to_string())],
        ).await?.is_some())
    }

    async fn create_bootstrap_admin(
        &self,
        user: User,
        permissions: PermissionSet,
        initialize_seed: bool,
    ) -> AppResult<User> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_bootstrap_admin", move |tx| {
            let user = user.clone();
            let permissions = permissions.clone();
            Box::pin(async move {
                if initialize_seed {
                    let rows = tx.execute(
                        "UPDATE users SET password_hash = {}, password_change_required = {} WHERE id = {} AND id = '00000000000000000000000000000001' AND username = 'admin' AND password_hash IS NULL AND auth_session_version IS NULL AND account_kind = 'local' AND status = 'active' AND NOT EXISTS (SELECT 1 FROM permission_sets WHERE user_id = users.id)",
                        &[SqlArg::OptText(user.password_hash.clone()), SqlArg::Bool(true), SqlArg::Text(user.id.clone())],
                    ).await?;
                    if rows != 1 { return Err(AppError::validation_refused(crate::error_reasons::AccountReason::AdministratorBootstrapSeedStale, "default administrator seed changed during bootstrap")); }
                } else {
                    insert_user_tx(tx, &user).await?;
                }
                write_set_tx(tx, SetOwner::User(&user.id), &permissions).await?;
                begin_initial_password_replacement_tx(tx, &user.id).await?;
                Ok(user)
            })
        })
        .await
    }

    async fn list_all(&self) -> AppResult<Vec<User>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, username, password_hash, password_change_required, account_kind, status FROM users",
            &[],
        )
        .await?;
        rows.iter().map(row_to_user).collect()
    }

    async fn list_usernames(&self) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT username FROM users",
            &[],
        )
        .await?;
        rows.iter().map(|row| row.text("username")).collect()
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<User>> {
        load_user_by_id(self.datastore.read_exec(), id).await
    }

    async fn account_timestamps(
        &self,
        user_id: &str,
    ) -> AppResult<Option<scryer_application::UserAccountTimestamps>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT created_at, last_login_at FROM users WHERE id = {}",
            &[SqlArg::Text(user_id.to_string())],
        )
        .await?;
        row.map(|row| {
            Ok(scryer_application::UserAccountTimestamps {
                created_at: row.opt_timestamp("created_at")?,
                last_login_at: row.opt_timestamp("last_login_at")?,
            })
        })
        .transpose()
    }

    async fn record_sign_in(&self, user_id: &str, at: chrono::DateTime<Utc>) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "record_user_sign_in",
            "UPDATE users SET last_login_at = {} WHERE id = {}",
            vec![SqlArg::Timestamp(at), SqlArg::Text(user_id.to_string())],
        )
        .await?;
        Ok(())
    }

    async fn auth_session_version(&self, user_id: &str) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT auth_session_version FROM users WHERE id = {}",
            &[SqlArg::Text(user_id.to_string())],
        )
        .await?;
        row.map(|row| row.opt_text("auth_session_version"))
            .unwrap_or(Ok(None))
    }

    async fn rotate_auth_session_version(
        &self,
        user_id: &str,
        auth_session_version: &str,
    ) -> AppResult<User> {
        let user_id = user_id.to_string();
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "rotate_auth_session_version", move |tx| {
            let user_id = user_id.clone();
            let auth_session_version = auth_session_version.clone();
            Box::pin(async move {
                let rows = tx
                    .execute(
                        "UPDATE users SET auth_session_version = {} WHERE id = {}",
                        &[
                            SqlArg::Text(auth_session_version),
                            SqlArg::Text(user_id.clone()),
                        ],
                    )
                    .await?;
                if rows == 0 {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::AccountReason::UserNotFound,
                        format!("user {user_id}"),
                    ));
                }
                load_user_by_id_tx(tx, &user_id).await?.ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::AccountReason::UserNotFound,
                        format!("user {user_id}"),
                    )
                })
            })
        })
        .await
    }

    async fn reset_authentication_factors_and_invalidate_sessions(
        &self,
        user_id: &str,
        auth_session_version: &str,
    ) -> AppResult<()> {
        let user_id = user_id.to_string();
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "reset_authentication_factors_and_invalidate_sessions",
            move |tx| {
                let user_id = user_id.clone();
                let auth_session_version = auth_session_version.clone();
                Box::pin(async move {
                    let rows = tx
                        .execute(
                            "UPDATE users SET auth_session_version = {} WHERE id = {}",
                            &[
                                SqlArg::Text(auth_session_version),
                                SqlArg::Text(user_id.clone()),
                            ],
                        )
                        .await?;
                    if rows == 0 {
                        return Err(AppError::not_found_reason(
                            crate::error_reasons::AccountReason::UserNotFound,
                            format!("user {user_id}"),
                        ));
                    }
                    for table in [
                        "totp_credentials",
                        "totp_recovery_codes",
                        "totp_failed_attempts",
                        "totp_enrollment_challenges",
                        "webauthn_challenges",
                        "webauthn_credentials",
                        "login_verification_challenges",
                    ] {
                        tx.execute(
                            &format!("DELETE FROM {table} WHERE user_id = {{}}"),
                            &[SqlArg::Text(user_id.clone())],
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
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
        let id = id.to_string();
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_password_and_invalidate_sessions",
            move |tx| {
                let id = id.clone();
                let password_hash = password_hash.clone();
                let auth_session_version = auth_session_version.clone();
                Box::pin(async move {
                    let rows = tx
                        .execute(
                            "UPDATE users
                             SET password_hash = {}, password_change_required = {}, auth_session_version = {}
                             WHERE id = {}",
                            &[
                                SqlArg::Text(password_hash),
                                SqlArg::Bool(password_change_required),
                                SqlArg::Text(auth_session_version),
                                SqlArg::Text(id.clone()),
                            ],
                        )
                        .await?;
                    if rows == 0 {
                        return Err(AppError::not_found_reason(crate::error_reasons::AccountReason::UserNotFound, format!("user {id}")));
                    }
                    for table in [
                        "totp_enrollment_challenges",
                        "webauthn_challenges",
                        "login_verification_challenges",
                    ] {
                        tx.execute(
                            &format!("DELETE FROM {table} WHERE user_id = {{}}"),
                            &[SqlArg::Text(id.clone())],
                        )
                        .await?;
                    }
                    load_user_by_id_tx(tx, &id)
                        .await?
                        .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::AccountReason::UserNotFound, format!("user {id}")))
                })
            },
        )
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
        let id = id.to_string();
        let expected_password_hash = expected_password_hash.map(str::to_string);
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_own_password_and_invalidate_sessions",
            move |tx| {
                let id = id.clone();
                let password_hash = password_hash.clone();
                let expected_password_hash = expected_password_hash.clone();
                let auth_session_version = auth_session_version.clone();
                Box::pin(async move {
                    let rows = if let Some(expected_password_hash) = expected_password_hash {
                        tx.execute(
                            "UPDATE users
                             SET password_hash = {}, password_change_required = {}, auth_session_version = {}
                             WHERE id = {} AND password_hash = {}",
                            &[
                                SqlArg::Text(password_hash),
                                SqlArg::Bool(password_change_required),
                                SqlArg::Text(auth_session_version),
                                SqlArg::Text(id.clone()),
                                SqlArg::Text(expected_password_hash),
                            ],
                        )
                        .await?
                    } else {
                        tx.execute(
                            "UPDATE users
                             SET password_hash = {}, password_change_required = {}, auth_session_version = {}
                             WHERE id = {} AND password_hash IS NULL",
                            &[
                                SqlArg::Text(password_hash),
                                SqlArg::Bool(password_change_required),
                                SqlArg::Text(auth_session_version),
                                SqlArg::Text(id.clone()),
                            ],
                        )
                        .await?
                    };
                    if rows == 0 {
                        return Err(AppError::ReauthenticationRequired(
                            "account credentials changed; authenticate again".into(),
                        ));
                    }
                    if password_change_required {
                        // Bootstrap may select an already initialized passwordless
                        // administrator when resuming an unfinished first boot.
                        begin_initial_password_replacement_tx(tx, &id).await?;
                    }
                    for table in [
                        "totp_enrollment_challenges",
                        "webauthn_challenges",
                        "login_verification_challenges",
                    ] {
                        tx.execute(
                            &format!("DELETE FROM {table} WHERE user_id = {{}}"),
                            &[SqlArg::Text(id.clone())],
                        )
                        .await?;
                    }
                    load_user_by_id_tx(tx, &id)
                        .await?
                        .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::AccountReason::UserNotFound, format!("user {id}")))
                })
            },
        )
        .await
    }

    async fn complete_required_password_change(
        &self,
        id: &str,
        password_hash: String,
        expected_auth_session_version: &Option<String>,
        auth_session_version: &str,
    ) -> AppResult<User> {
        let id = id.to_string();
        let expected_auth_session_version = expected_auth_session_version.clone();
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "complete_required_password_change",
            move |tx| {
                let id = id.clone();
                let password_hash = password_hash.clone();
                let expected_auth_session_version = expected_auth_session_version.clone();
                let auth_session_version = auth_session_version.clone();
                Box::pin(async move {
                    let rows = tx
                        .execute(
                            "UPDATE users
                             SET password_hash = {}, password_change_required = {}, auth_session_version = {}
                             WHERE id = {} AND password_change_required = {}
                               AND (auth_session_version = {} OR (auth_session_version IS NULL AND {} IS NULL))",
                            &[
                                SqlArg::Text(password_hash),
                                SqlArg::Bool(false),
                                SqlArg::Text(auth_session_version),
                                SqlArg::Text(id.clone()),
                                SqlArg::Bool(true),
                                SqlArg::OptText(expected_auth_session_version.clone()),
                                SqlArg::OptText(expected_auth_session_version),
                            ],
                        )
                        .await?;
                    if rows == 0 {
                        return Err(AppError::unauthorized_reason(crate::error_reasons::AccountReason::PasswordChangeNotRequired, "password change is no longer required"));
                    }
                    transition_initial_auth_tx(tx,
                        &scryer_application::initial_auth::SetupState::PasswordReplacement { user_id: id.clone() },
                        &scryer_application::initial_auth::SetupState::Complete,
                    ).await?;
                    load_user_by_id_tx(tx, &id)
                        .await?
                        .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::AccountReason::UserNotFound, format!("user {id}")))
                })
            },
        )
        .await
    }

    async fn update_login_status_and_rotate_session(
        &self,
        id: &str,
        status: UserLoginStatus,
        auth_session_version: &str,
    ) -> AppResult<User> {
        let id = id.to_string();
        let status = status.as_storage_str().to_string();
        let auth_session_version = auth_session_version.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "update_user_login_status", move |tx| {
            let id = id.clone();
            let status = status.clone();
            let auth_session_version = auth_session_version.clone();
            Box::pin(
                async move { update_login_status_tx(tx, &id, status, auth_session_version).await },
            )
        })
        .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_user", move |tx| {
            let id = id.clone();
            Box::pin(async move { delete_user_tx(tx, &id).await })
        })
        .await
    }
}

/// Set a user's login status and start a new session version, in `tx`.
pub(crate) async fn update_login_status_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
    status: String,
    auth_session_version: String,
) -> AppResult<User> {
    let rows = tx
        .execute(
            "UPDATE users SET status = {}, auth_session_version = {} WHERE id = {}",
            &[
                SqlArg::Text(status),
                SqlArg::Text(auth_session_version),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
    if rows == 0 {
        return Err(AppError::not_found_reason(
            crate::error_reasons::AccountReason::UserNotFound,
            format!("user {id}"),
        ));
    }
    load_user_by_id_tx(tx, id).await?.ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::AccountReason::UserNotFound,
            format!("user {id}"),
        )
    })
}

/// Delete a user, in `tx`.
pub(crate) async fn delete_user_tx(tx: &mut SqlTx<'_>, id: &str) -> AppResult<()> {
    // The user's media requests go with the user by cascade, but their
    // monitor selections have no foreign key to the request, so they are
    // cleared first: exactly the rows of the requests the cascade is about
    // to remove.
    tx.execute(
        "DELETE FROM monitor_selections
          WHERE owner_kind = {}
            AND owner_id IN (
                SELECT id FROM media_requests WHERE created_by_user_id = {}
            )",
        &[
            SqlArg::Text(MONITOR_SELECTION_OWNER_MEDIA_REQUEST.to_string()),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await?;
    let rows = tx
        .execute(
            "DELETE FROM users WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
    if rows == 0 {
        return Err(AppError::not_found_reason(
            crate::error_reasons::AccountReason::UserNotFound,
            format!("user {id}"),
        ));
    }
    Ok(())
}

#[async_trait]
impl UserUiSettingsRepository for UserStore {
    async fn get_by_user_id(&self, user_id: &str) -> AppResult<Option<UiSettings>> {
        load_ui_settings_by_user_id(&self.datastore, user_id).await
    }

    async fn upsert(&self, user_id: &str, settings: UiSettingsUpdate) -> AppResult<UiSettings> {
        let user_id = user_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "upsert_user_ui_settings", move |tx| {
            let user_id = user_id.clone();
            let settings = settings.clone();
            Box::pin(async move {
                upsert_ui_settings_tx(tx, &user_id, &settings).await?;
                if let Some(language) = &settings.language {
                    update_user_language_tx(tx, &user_id, language.as_deref()).await?;
                }
                if let Some(columns) = &settings.table_columns {
                    replace_ui_table_columns_tx(tx, &user_id, None, columns).await?;
                }
                load_ui_settings_by_user_id_tx(tx, &user_id).await
            })
        })
        .await
    }

    async fn set_catalog_view(
        &self,
        user_id: &str,
        update: UiCatalogViewUpdate,
    ) -> AppResult<UiSettings> {
        let user_id = user_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "set_user_ui_catalog_view", move |tx| {
            let user_id = user_id.clone();
            let update = update.clone();
            Box::pin(async move {
                let now = Utc::now();
                let (sort_key, sort_direction) = match &update.sort {
                    Some(sort) => (
                        SqlArg::Text(sort.key.clone()),
                        SqlArg::Text(sort.direction.as_str().to_string()),
                    ),
                    None => (SqlArg::OptText(None), SqlArg::OptText(None)),
                };
                if let Some(view_mode) = update.view_mode {
                    tx.execute(
                        "INSERT INTO user_ui_catalog_views (
                             user_id, device_class, facet, view_mode, sort_key,
                             sort_direction, created_at, updated_at
                         )
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {})
                         ON CONFLICT(user_id, device_class, facet) DO UPDATE SET
                             view_mode = excluded.view_mode,
                             sort_key = COALESCE(excluded.sort_key, user_ui_catalog_views.sort_key),
                             sort_direction = COALESCE(
                                 excluded.sort_direction, user_ui_catalog_views.sort_direction
                             ),
                             updated_at = excluded.updated_at",
                        &[
                            SqlArg::Text(user_id.clone()),
                            SqlArg::Text(update.device_class.as_str().to_string()),
                            SqlArg::Text(update.facet.as_str().to_string()),
                            SqlArg::Text(view_mode.as_str().to_string()),
                            sort_key,
                            sort_direction,
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                        ],
                    )
                    .await?;
                } else if update.sort.is_some() {
                    let updated = tx
                        .execute(
                            "UPDATE user_ui_catalog_views
                                SET sort_key = {}, sort_direction = {}, updated_at = {}
                              WHERE user_id = {} AND device_class = {} AND facet = {}",
                            &[
                                sort_key,
                                sort_direction,
                                SqlArg::Timestamp(now),
                                SqlArg::Text(user_id.clone()),
                                SqlArg::Text(update.device_class.as_str().to_string()),
                                SqlArg::Text(update.facet.as_str().to_string()),
                            ],
                        )
                        .await?;
                    if updated == 0 {
                        return Err(AppError::validation_refused(
                            scryer_application::SettingsReason::CatalogViewModeRequired,
                            "a catalog sort needs a saved layout; save it with a view mode",
                        ));
                    }
                }
                if let Some(columns) = &update.columns {
                    replace_ui_table_columns_tx(
                        tx,
                        &user_id,
                        Some((update.device_class, update.facet)),
                        columns,
                    )
                    .await?;
                }
                load_ui_settings_by_user_id_tx(tx, &user_id).await
            })
        })
        .await
    }

    async fn set_dashboard_layout(
        &self,
        user_id: &str,
        layout: UiDashboardLayout,
    ) -> AppResult<UiSettings> {
        let user_id = user_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "set_user_ui_dashboard_layout", move |tx| {
            let user_id = user_id.clone();
            let layout = layout.clone();
            Box::pin(async move {
                let now = Utc::now();
                let breakpoint = layout.breakpoint.as_str().to_string();
                tx.execute(
                    "INSERT INTO user_ui_dashboard_layouts (
                         user_id, breakpoint, column_count, created_at, updated_at
                     )
                     VALUES ({}, {}, {}, {}, {})
                     ON CONFLICT(user_id, breakpoint) DO UPDATE SET
                         column_count = excluded.column_count,
                         updated_at = excluded.updated_at",
                    &[
                        SqlArg::Text(user_id.clone()),
                        SqlArg::Text(breakpoint.clone()),
                        SqlArg::I64(i64::from(layout.columns)),
                        SqlArg::Timestamp(now),
                        SqlArg::Timestamp(now),
                    ],
                )
                .await?;
                tx.execute(
                    "DELETE FROM user_ui_dashboard_layout_items
                      WHERE user_id = {} AND breakpoint = {}",
                    &[
                        SqlArg::Text(user_id.clone()),
                        SqlArg::Text(breakpoint.clone()),
                    ],
                )
                .await?;
                for item in &layout.items {
                    tx.execute(
                        "INSERT INTO user_ui_dashboard_layout_items (
                             user_id, breakpoint, panel_id, x, y, w, h, settings_json
                         )
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {})",
                        &[
                            SqlArg::Text(user_id.clone()),
                            SqlArg::Text(breakpoint.clone()),
                            SqlArg::Text(item.panel_id.clone()),
                            SqlArg::I64(i64::from(item.x)),
                            SqlArg::I64(i64::from(item.y)),
                            SqlArg::I64(i64::from(item.w)),
                            SqlArg::I64(i64::from(item.h)),
                            SqlArg::OptText(
                                item.settings.as_ref().map(|settings| settings.to_string()),
                            ),
                        ],
                    )
                    .await?;
                }
                load_ui_settings_by_user_id_tx(tx, &user_id).await
            })
        })
        .await
    }

    async fn reset_dashboard_layouts(
        &self,
        user_id: &str,
        breakpoint: Option<UiDashboardBreakpoint>,
    ) -> AppResult<Option<UiSettings>> {
        let user_id = user_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "reset_user_ui_dashboard_layouts",
            move |tx| {
                let user_id = user_id.clone();
                Box::pin(async move {
                    // Item rows follow their layout row through ON DELETE CASCADE.
                    match breakpoint {
                        None => {
                            tx.execute(
                                "DELETE FROM user_ui_dashboard_layouts WHERE user_id = {}",
                                &[SqlArg::Text(user_id.clone())],
                            )
                            .await?;
                        }
                        Some(breakpoint) => {
                            tx.execute(
                                "DELETE FROM user_ui_dashboard_layouts
                                  WHERE user_id = {} AND breakpoint = {}",
                                &[
                                    SqlArg::Text(user_id.clone()),
                                    SqlArg::Text(breakpoint.as_str().to_string()),
                                ],
                            )
                            .await?;
                        }
                    }
                    load_ui_settings_by_user_id_tx(tx, &user_id).await.map(Some)
                })
            },
        )
        .await
    }

    async fn record_tours(
        &self,
        user_id: &str,
        tour_ids: &[String],
        outcome: UiTourOutcome,
    ) -> AppResult<UiSettings> {
        let user_id = user_id.to_string();
        let tour_ids = tour_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "record_user_ui_tours", move |tx| {
            let user_id = user_id.clone();
            let tour_ids = tour_ids.clone();
            Box::pin(async move {
                if !tour_ids.is_empty() {
                    let now = Utc::now();
                    let values = vec!["({}, {}, {}, {})"; tour_ids.len()].join(", ");
                    let mut args = Vec::with_capacity(tour_ids.len() * 4);
                    for tour_id in &tour_ids {
                        args.push(SqlArg::Text(user_id.clone()));
                        args.push(SqlArg::Text(tour_id.clone()));
                        args.push(SqlArg::Text(outcome.as_str().to_string()));
                        args.push(SqlArg::Timestamp(now));
                    }
                    tx.execute(
                        &format!(
                            "INSERT INTO user_ui_tours (user_id, tour_id, outcome, recorded_at)
                             VALUES {values}
                             ON CONFLICT(user_id, tour_id) DO UPDATE SET
                                 outcome = excluded.outcome,
                                 recorded_at = excluded.recorded_at"
                        ),
                        &args,
                    )
                    .await?;
                }
                load_ui_settings_by_user_id_tx(tx, &user_id).await
            })
        })
        .await
    }

    async fn list_saved_filters(
        &self,
        user_id: &str,
        scope: Option<SavedFilterScope>,
    ) -> AppResult<Vec<SavedFilter>> {
        let mut args = vec![SqlArg::Text(user_id.to_string())];
        let scope_test = match scope {
            Some(scope) => {
                args.push(SqlArg::Text(scope.as_str().to_string()));
                " AND scope = {}"
            }
            None => "",
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "{SAVED_FILTER_SELECT}
                  WHERE user_id = {{}}{scope_test}
                  ORDER BY name_key, scope
                  LIMIT {SAVED_FILTER_LIST_LIMIT}"
            ),
            &args,
        )
        .await?;
        let defaults = saved_filter_defaults(self.datastore.read_exec(), user_id).await?;
        rows.iter()
            // One saved on a page this version does not know is left out.
            .filter(|row| {
                !matches!(row.text("scope"), Ok(scope) if SavedFilterScope::parse(&scope).is_none())
            })
            .map(|row| row_to_saved_filter(row, &defaults))
            .collect()
    }

    async fn count_saved_filters(
        &self,
        user_id: &str,
        scope: SavedFilterScope,
    ) -> AppResult<usize> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS filter_count
               FROM user_saved_filters
              WHERE user_id = {} AND scope = {}",
            &[
                SqlArg::Text(user_id.to_string()),
                SqlArg::Text(scope.as_str().to_string()),
            ],
        )
        .await?;
        let count = match row {
            Some(row) => row.i64("filter_count")?,
            None => 0,
        };
        Ok(usize::try_from(count).unwrap_or(0))
    }

    async fn create_saved_filter(
        &self,
        user_id: &str,
        draft: SavedFilterDraft,
    ) -> AppResult<SavedFilter> {
        let user_id = user_id.to_string();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_user_saved_filter",
            move |tx| {
                let user_id = user_id.clone();
                let draft = draft.clone();
                Box::pin(async move {
                    let now = Utc::now();
                    let filter = SavedFilter {
                        id: scryer_domain::Id::new().0,
                        user_id: user_id.clone(),
                        scope: draft.scope,
                        name: draft.name.clone(),
                        conditions: draft.conditions.clone(),
                        view: draft.view.clone(),
                        default_for: Vec::new(),
                        created_at: now,
                        updated_at: now,
                    };
                    tx.execute(
                        "INSERT INTO user_saved_filters (
                             id, user_id, scope, name, name_key, conditions_json, view_json,
                             created_at, updated_at
                         )
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
                        &[
                            SqlArg::Text(filter.id.clone()),
                            SqlArg::Text(user_id.clone()),
                            SqlArg::Text(filter.scope.as_str().to_string()),
                            SqlArg::Text(filter.name.clone()),
                            SqlArg::Text(saved_filter_name_key(&filter.name)),
                            SqlArg::Text(filter.conditions.to_string()),
                            SqlArg::OptText(filter.view.as_ref().map(|view| view.to_string())),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                        ],
                    )
                    .await?;
                    if draft.is_default {
                        set_saved_filter_default_tx(tx, &user_id, draft.scope, &filter.id).await?;
                    }
                    let defaults = saved_filter_defaults(SqlExec::Tx(tx), &user_id).await?;
                    Ok(SavedFilter {
                        default_for: defaults_for(&defaults, &filter.id),
                        ..filter
                    })
                })
            },
        )
        .await;
        result.map_err(saved_filter_write_refusal)
    }

    async fn update_saved_filter(
        &self,
        user_id: &str,
        id: &str,
        update: SavedFilterUpdate,
    ) -> AppResult<Option<SavedFilter>> {
        let user_id = user_id.to_string();
        let id = id.to_string();
        let result = SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_user_saved_filter",
            move |tx| {
                let user_id = user_id.clone();
                let id = id.clone();
                let update = update.clone();
                Box::pin(async move {
                    let Some(row) = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        &format!("{SAVED_FILTER_SELECT} WHERE id = {{}} AND user_id = {{}}"),
                        &[SqlArg::Text(id.clone()), SqlArg::Text(user_id.clone())],
                    )
                    .await?
                    else {
                        return Ok(None);
                    };
                    let defaults = saved_filter_defaults(SqlExec::Tx(tx), &user_id).await?;
                    let mut filter = row_to_saved_filter(&row, &defaults)?;
                    if let Some(name) = update.name {
                        filter.name = name;
                    }
                    if let Some(conditions) = update.conditions {
                        filter.conditions = conditions;
                    }
                    if let Some(view) = update.view {
                        filter.view = view;
                    }
                    filter.updated_at = Utc::now();
                    tx.execute(
                        "UPDATE user_saved_filters
                            SET name = {}, name_key = {}, conditions_json = {}, view_json = {},
                                updated_at = {}
                          WHERE id = {} AND user_id = {}",
                        &[
                            SqlArg::Text(filter.name.clone()),
                            SqlArg::Text(saved_filter_name_key(&filter.name)),
                            SqlArg::Text(filter.conditions.to_string()),
                            SqlArg::OptText(filter.view.as_ref().map(|view| view.to_string())),
                            SqlArg::Timestamp(filter.updated_at),
                            SqlArg::Text(id.clone()),
                            SqlArg::Text(user_id.clone()),
                        ],
                    )
                    .await?;
                    Ok(Some(filter))
                })
            },
        )
        .await;
        result.map_err(saved_filter_write_refusal)
    }

    async fn delete_saved_filter(&self, user_id: &str, id: &str) -> AppResult<bool> {
        let user_id = user_id.to_string();
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_user_saved_filter", move |tx| {
            let user_id = user_id.clone();
            let id = id.clone();
            Box::pin(async move {
                // The foreign key cascades too; this keeps the delete whole
                // where foreign keys are not enforced.
                tx.execute(
                    "DELETE FROM user_saved_filter_defaults
                      WHERE user_id = {} AND saved_filter_id = {}",
                    &[SqlArg::Text(user_id.clone()), SqlArg::Text(id.clone())],
                )
                .await?;
                let rows = tx
                    .execute(
                        "DELETE FROM user_saved_filters WHERE id = {} AND user_id = {}",
                        &[SqlArg::Text(id), SqlArg::Text(user_id)],
                    )
                    .await?;
                Ok(rows > 0)
            })
        })
        .await
    }

    async fn set_default_saved_filter(
        &self,
        user_id: &str,
        scope: SavedFilterScope,
        id: Option<&str>,
    ) -> AppResult<bool> {
        let user_id = user_id.to_string();
        let id = id.map(str::to_string);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_default_user_saved_filter",
            move |tx| {
                let user_id = user_id.clone();
                let id = id.clone();
                Box::pin(async move {
                    let Some(id) = id else {
                        tx.execute(
                            "DELETE FROM user_saved_filter_defaults
                          WHERE user_id = {} AND surface = {}",
                            &[
                                SqlArg::Text(user_id.clone()),
                                SqlArg::Text(scope.as_str().to_string()),
                            ],
                        )
                        .await?;
                        return Ok(true);
                    };
                    let exists = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT id FROM user_saved_filters WHERE id = {} AND user_id = {}",
                        &[SqlArg::Text(id.clone()), SqlArg::Text(user_id.clone())],
                    )
                    .await?
                    .is_some();
                    if !exists {
                        return Ok(false);
                    }
                    set_saved_filter_default_tx(tx, &user_id, scope, &id).await?;
                    Ok(true)
                })
            },
        )
        .await
    }
}

/// Most saved filters one list read returns. Far above the per-scope cap
/// times the scopes the application enforces, so it only bounds a read, never
/// hides a filter.
const SAVED_FILTER_LIST_LIMIT: usize = 2000;

const SAVED_FILTER_SELECT: &str = "SELECT id, user_id, scope, name, conditions_json, view_json,
            created_at, updated_at
       FROM user_saved_filters";

/// The form of a saved filter name that the uniqueness index compares.
fn saved_filter_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Makes `id` the default of `scope` for the user, replacing the one before.
/// One row per user and scope, so concurrent writes cannot leave two.
async fn set_saved_filter_default_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    scope: SavedFilterScope,
    id: &str,
) -> AppResult<()> {
    tx.execute(
        "INSERT INTO user_saved_filter_defaults (user_id, surface, saved_filter_id)
         VALUES ({}, {}, {})
         ON CONFLICT (user_id, surface) DO UPDATE SET saved_filter_id = excluded.saved_filter_id",
        &[
            SqlArg::Text(user_id.to_string()),
            SqlArg::Text(scope.as_str().to_string()),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// The user's defaults as (scope, saved filter id), read by the primary key.
/// At most one row per scope.
async fn saved_filter_defaults(
    exec: SqlExec<'_, '_>,
    user_id: &str,
) -> AppResult<Vec<(SavedFilterScope, String)>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT surface, saved_filter_id FROM user_saved_filter_defaults WHERE user_id = {}",
        &[SqlArg::Text(user_id.to_string())],
    )
    .await?;
    let mut defaults = Vec::with_capacity(rows.len());
    for row in rows {
        // A scope this version does not know opens nothing here.
        if let Some(scope) = SavedFilterScope::parse(&row.text("surface")?) {
            defaults.push((scope, row.text("saved_filter_id")?));
        }
    }
    Ok(defaults)
}

fn defaults_for(defaults: &[(SavedFilterScope, String)], id: &str) -> Vec<SavedFilterScope> {
    let mut scopes = defaults
        .iter()
        .filter(|(_, filter_id)| filter_id == id)
        .map(|(scope, _)| *scope)
        .collect::<Vec<_>>();
    scopes.sort_by_key(|scope| {
        SavedFilterScope::ALL
            .iter()
            .position(|known| known == scope)
    });
    scopes
}

/// A saved filter write's unique violation as a refusal: the per-scope name.
fn saved_filter_write_refusal(error: AppError) -> AppError {
    match error.repository_kind() {
        Some(scryer_application::RepositoryErrorKind::UniqueViolation) => {
            AppError::validation_refused(
                scryer_application::SettingsReason::SavedFilterNameTaken,
                "a saved filter with this name already exists",
            )
        }
        _ => error,
    }
}

fn row_to_saved_filter(
    row: &SqlRow,
    defaults: &[(SavedFilterScope, String)],
) -> AppResult<SavedFilter> {
    let id = row.text("id")?;
    let scope = SavedFilterScope::parse(&row.text("scope")?)
        .ok_or_else(|| AppError::Repository("invalid saved filter scope".into()))?;
    let conditions =
        scryer_codec::json::from_str(&row.text("conditions_json")?).map_err(|error| {
            AppError::Repository(format!("invalid saved filter conditions: {error}"))
        })?;
    let view = match row.opt_text("view_json")? {
        Some(view) => Some(scryer_codec::json::from_str(&view).map_err(|error| {
            AppError::Repository(format!("invalid saved filter view: {error}"))
        })?),
        None => None,
    };
    Ok(SavedFilter {
        default_for: defaults_for(defaults, &id),
        id,
        user_id: row.text("user_id")?,
        scope,
        name: row.text("name")?,
        conditions,
        view,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

impl UserStore {
    /// Insert the link unless its identity is already linked, and return the
    /// link that holds that identity. `oidc_issuer` is set exactly for a
    /// single sign-on link.
    async fn create_or_get_identity(
        &self,
        account: UserExternalAccount,
        oidc_issuer: Option<String>,
    ) -> AppResult<UserExternalAccount> {
        if account
            .external_user_id
            .as_deref()
            .is_none_or(|external_user_id| external_user_id.trim().is_empty())
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::ExternalAccountReason::IdentityRequired,
                "external account identity must be present when claiming",
            ));
        }
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "claim_user_external_account_provider_identity",
            move |tx| {
                let account = account.clone();
                let oidc_issuer = oidc_issuer.clone();
                Box::pin(async move {
                    if insert_external_account_if_provider_identity_absent_tx(
                        tx,
                        &account,
                        oidc_issuer.as_deref(),
                    )
                    .await?
                    {
                        return load_external_account_by_id_tx(tx, &account.id)
                            .await?
                            .ok_or_else(|| {
                                AppError::not_found_reason(
                                    crate::error_reasons::ExternalAccountReason::NotFound,
                                    format!("external account {}", account.id),
                                )
                            });
                    }

                    if let Some(existing) = load_external_account_by_provider_identity_tx(
                        tx,
                        &account.provider,
                        &account.connection_id,
                        oidc_issuer.as_deref(),
                        account.external_user_id.as_deref().ok_or_else(|| {
                            AppError::validation_refused(
                                crate::error_reasons::ExternalAccountReason::IdentityRequired,
                                "external account identity must be present when claiming",
                            )
                        })?,
                    )
                    .await?
                    {
                        return Ok(existing);
                    }
                    if load_external_account_by_user_binding_tx(
                        tx,
                        &account.user_id,
                        &account.provider,
                        &account.connection_id,
                    )
                    .await?
                    .is_some()
                    {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::ExternalAccountReason::IdentityMismatch,
                            "external account is already linked to a different provider identity",
                        ));
                    }
                    Err(AppError::Repository(
                        "provider identity claim did not return its current external account"
                            .into(),
                    ))
                })
            },
        )
        .await
    }

    /// Add the user, their own permissions and the link in one unit of work.
    async fn create_auto_added(
        &self,
        user: User,
        permissions: PermissionSet,
        account: UserExternalAccount,
        oidc_issuer: Option<String>,
    ) -> AppResult<(User, UserExternalAccount)> {
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_auto_added_user_with_account",
            move |tx| {
                let user = user.clone();
                let account = account.clone();
                let permissions = permissions.clone();
                let oidc_issuer = oidc_issuer.clone();
                Box::pin(async move {
                    insert_user_tx(tx, &user).await?;
                    if !permissions.is_empty() {
                        write_set_tx(tx, SetOwner::User(&user.id), &permissions).await?;
                    }
                    insert_external_account_tx(tx, &account, oidc_issuer.as_deref()).await?;
                    let account = load_external_account_by_id_tx(tx, &account.id)
                        .await?
                        .ok_or_else(|| {
                            AppError::not_found_reason(
                                crate::error_reasons::ExternalAccountReason::NotFound,
                                format!("external account {}", account.id),
                            )
                        })?;
                    Ok((user, account))
                })
            },
        )
        .await
    }
}

#[async_trait]
impl UserExternalAccountRepository for UserStore {
    async fn create(&self, account: UserExternalAccount) -> AppResult<UserExternalAccount> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_user_external_account", move |tx| {
            let account = account.clone();
            Box::pin(async move {
                insert_external_account_tx(tx, &account, None).await?;
                load_external_account_by_id_tx(tx, &account.id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::ExternalAccountReason::NotFound,
                            format!("external account {}", account.id),
                        )
                    })
            })
        })
        .await
    }

    async fn create_or_get_by_provider_identity(
        &self,
        account: UserExternalAccount,
    ) -> AppResult<UserExternalAccount> {
        self.create_or_get_identity(account, None).await
    }

    async fn list_by_user_id(&self, user_id: &str) -> AppResult<Vec<UserExternalAccount>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE user_id = {}
              ORDER BY provider, username",
            &[SqlArg::Text(user_id.to_string())],
        )
        .await?;
        rows.iter().map(row_to_external_account).collect()
    }

    async fn list_by_user_ids(&self, user_ids: &[String]) -> AppResult<Vec<UserExternalAccount>> {
        if user_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Each user's rows come from one statement, in that statement's order.
        let mut distinct_ids: Vec<&String> = user_ids.iter().collect();
        distinct_ids.sort();
        distinct_ids.dedup();
        let mut rows = Vec::new();
        for chunk in distinct_ids.chunks(crate::users::USER_ID_BATCH) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let sql = format!(
                "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                        display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
                   FROM user_external_accounts
                  WHERE user_id IN ({placeholders})
                  ORDER BY provider, username"
            );
            let args: Vec<SqlArg> = chunk
                .iter()
                .map(|user_id| SqlArg::Text((*user_id).clone()))
                .collect();
            rows.extend(SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?);
        }
        let mut by_user: std::collections::HashMap<&str, Vec<&SqlRow>> = user_ids
            .iter()
            .map(|id| (id.as_str(), Vec::new()))
            .collect();
        for row in &rows {
            let user_id = row.text("user_id")?;
            if let Some(user_rows) = by_user.get_mut(user_id.as_str()) {
                user_rows.push(row);
            }
        }
        let mut accounts = Vec::with_capacity(rows.len());
        for user_id in user_ids {
            for row in by_user.get(user_id.as_str()).into_iter().flatten() {
                accounts.push(row_to_external_account(row)?);
            }
        }
        Ok(accounts)
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<UserExternalAccount>> {
        load_external_account_by_id(self.datastore.read_exec(), id).await
    }

    async fn get_by_provider_identity(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
        external_user_id: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                        display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
                   FROM user_external_accounts
                  WHERE provider = {{}} AND {} = {{}} AND external_user_id = {{}}",
                owner_column(&provider)
            ),
            &[
                SqlArg::Text(provider.as_str().to_string()),
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(external_user_id.to_string()),
            ],
        )
        .await?;
        row.as_ref().map(row_to_external_account).transpose()
    }

    async fn get_pending_claim_by_provider_username(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
        username: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE provider = {}
                AND connection_id = {}
                AND status = 'pending_claim'
                AND external_user_id IS NULL
                AND LOWER(username) = LOWER({})",
            &[
                SqlArg::Text(provider.as_str().to_string()),
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(username.trim().to_string()),
            ],
        )
        .await?;
        row.as_ref().map(row_to_external_account).transpose()
    }

    async fn list_verified_by_connection(
        &self,
        provider: ExternalAccountProvider,
        connection_id: &str,
    ) -> AppResult<Vec<UserExternalAccount>> {
        // The three conditions are the participant test, stated in SQL so a
        // caller cannot forget one: active, actually verified, and carrying a
        // provider user id we can address the provider's API with. The
        // emptiness check is written as a trimmed comparison because a link
        // repaired by hand can hold a blank string rather than NULL.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE provider = {}
                AND connection_id = {}
                AND status = 'active'
                AND verified_at IS NOT NULL
                AND external_user_id IS NOT NULL
                AND TRIM(external_user_id) <> ''
              ORDER BY username, id",
            &[
                SqlArg::Text(provider.as_str().to_string()),
                SqlArg::Text(connection_id.to_string()),
            ],
        )
        .await?;
        rows.iter().map(row_to_external_account).collect()
    }

    async fn update(&self, account: UserExternalAccount) -> AppResult<UserExternalAccount> {
        SqlRuntime::run_in_transaction(&self.datastore, "update_user_external_account", move |tx| {
            let account = account.clone();
            Box::pin(async move {
                let rows = tx
                    .execute(
                        "UPDATE user_external_accounts
                            SET user_id = {},
                                provider = {},
                                connection_id = {},
                                oidc_provider_id = {},
                                external_user_id = {},
                                username = {},
                                display_name = {},
                                avatar_url = {},
                                status = {},
                                verified_at = {},
                                last_login_at = {},
                                updated_at = {}
                           WHERE id = {}",
                        &[
                            SqlArg::Text(account.user_id.clone()),
                            SqlArg::Text(account.provider.as_str().to_string()),
                            connection_arg(&account),
                            oidc_provider_arg(&account),
                            SqlArg::OptText(account.external_user_id.clone()),
                            SqlArg::Text(account.username.clone()),
                            SqlArg::OptText(account.display_name.clone()),
                            SqlArg::OptText(account.avatar_url.clone()),
                            SqlArg::Text(account.status.as_str().to_string()),
                            SqlArg::OptTimestamp(account.verified_at),
                            SqlArg::OptTimestamp(account.last_login_at),
                            SqlArg::Timestamp(account.updated_at),
                            SqlArg::Text(account.id.clone()),
                        ],
                    )
                    .await?;
                if rows == 0 {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::ExternalAccountReason::NotFound,
                        format!("external account {}", account.id),
                    ));
                }
                load_external_account_by_id_tx(tx, &account.id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::ExternalAccountReason::NotFound,
                            format!("external account {}", account.id),
                        )
                    })
            })
        })
        .await
    }

    async fn create_auto_added_user_with_account(
        &self,
        user: User,
        permissions: PermissionSet,
        account: UserExternalAccount,
    ) -> AppResult<(User, UserExternalAccount)> {
        self.create_auto_added(user, permissions, account, None)
            .await
    }

    async fn get_by_oidc_identity(
        &self,
        provider_id: &str,
        issuer: &str,
        subject: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE oidc_provider_id = {} AND oidc_issuer = {} AND external_user_id = {}",
            &[
                SqlArg::Text(provider_id.to_string()),
                SqlArg::Text(issuer.to_string()),
                SqlArg::Text(subject.to_string()),
            ],
        )
        .await?;
        row.as_ref().map(row_to_external_account).transpose()
    }

    async fn create_or_get_by_oidc_identity(
        &self,
        account: UserExternalAccount,
        issuer: &str,
    ) -> AppResult<UserExternalAccount> {
        self.create_or_get_identity(account, Some(issuer.to_string()))
            .await
    }

    async fn create_auto_added_user_with_oidc_identity(
        &self,
        user: User,
        permissions: PermissionSet,
        account: UserExternalAccount,
        issuer: &str,
    ) -> AppResult<(User, UserExternalAccount)> {
        self.create_auto_added(user, permissions, account, Some(issuer.to_string()))
            .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_user_external_account", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                let Some(account) = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT user_id FROM user_external_accounts WHERE id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?
                else {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::ExternalAccountReason::NotFound,
                        format!("external account {id}"),
                    ));
                };
                let user_id = account.text("user_id")?;
                tx.execute(
                    "UPDATE users SET auth_session_version = auth_session_version WHERE id = {}",
                    &[SqlArg::Text(user_id.clone())],
                )
                .await?;
                let rows = tx
                    .execute(
                        "DELETE FROM user_external_accounts
                         WHERE id = {}
                           AND (
                                status = 'pending_claim'
                                OR EXISTS (SELECT 1 FROM users
                                        WHERE id = {} AND password_hash IS NOT NULL)
                                OR EXISTS (SELECT 1 FROM webauthn_credentials WHERE user_id = {})
                                OR EXISTS (SELECT 1 FROM user_external_accounts
                                           WHERE user_id = {} AND status = 'active' AND id <> {})
                           )",
                        &[
                            SqlArg::Text(id.clone()),
                            SqlArg::Text(user_id.clone()),
                            SqlArg::Text(user_id.clone()),
                            SqlArg::Text(user_id),
                            SqlArg::Text(id.clone()),
                        ],
                    )
                    .await?;
                if rows == 0 {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::AccountReason::LastSignInMethodRequired,
                        "cannot remove the last available sign-in method",
                    ));
                }
                Ok(())
            })
        })
        .await
    }
}

async fn load_user_by_username(exec: SqlExec<'_, '_>, username: &str) -> AppResult<Option<User>> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT id, username, password_hash, password_change_required, account_kind, status FROM users WHERE username = {}",
        &[SqlArg::Text(username.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_user).transpose()
}

async fn load_user_login_snapshot_by_username(
    exec: SqlExec<'_, '_>,
    username: &str,
) -> AppResult<Option<UserLoginSnapshot>> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT id, username, password_hash, password_change_required, account_kind, status, auth_session_version FROM users WHERE username = {}",
        &[SqlArg::Text(username.to_string())],
    )
    .await?;
    row.as_ref()
        .map(|row| {
            Ok(UserLoginSnapshot {
                user: row_to_user(row)?,
                auth_session_version: row.opt_text("auth_session_version")?,
            })
        })
        .transpose()
}

async fn load_user_by_id(exec: SqlExec<'_, '_>, id: &str) -> AppResult<Option<User>> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT id, username, password_hash, password_change_required, account_kind, status FROM users WHERE id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_user).transpose()
}

async fn load_user_by_id_tx(tx: &mut SqlTx<'_>, id: &str) -> AppResult<Option<User>> {
    load_user_by_id(SqlExec::Tx(tx), id).await
}

async fn begin_initial_password_replacement_tx(tx: &mut SqlTx<'_>, user_id: &str) -> AppResult<()> {
    use scryer_application::initial_auth::SetupState;
    if transition_initial_auth_tx(
        tx,
        &SetupState::Choice,
        &SetupState::PasswordReplacement {
            user_id: user_id.to_owned(),
        },
    )
    .await?
    {
        save_initial_auth_setting_tx(tx, "auth.form_login_enabled", true).await?;
        save_initial_auth_setting_tx(tx, "auth.skip_login_for_local_ips", false).await?;
    }
    Ok(())
}

async fn transition_initial_auth_tx(
    tx: &mut SqlTx<'_>,
    expected: &scryer_application::initial_auth::SetupState,
    next: &scryer_application::initial_auth::SetupState,
) -> AppResult<bool> {
    // serde_json: the SQL binding takes a `Value`, and `expected` is compared
    // with the stored text, which the same `Value` rendering wrote.
    Ok(tx.execute(
        "UPDATE settings_values SET value_json = {}, updated_at = {} WHERE id = 'initial-authentication-setup' AND value_json = {}",
        &[SqlArg::Json(serde_json::to_value(next).map_err(|e| AppError::Repository(e.to_string()))?),
          SqlArg::Timestamp(Utc::now()),
          SqlArg::Json(serde_json::to_value(expected).map_err(|e| AppError::Repository(e.to_string()))?)],
    ).await? == 1)
}

async fn save_initial_auth_setting_tx(tx: &mut SqlTx<'_>, key: &str, value: bool) -> AppResult<()> {
    let definition = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM settings_definitions WHERE scope = 'system' AND key_name = {}",
        &[SqlArg::Text(key.to_string())],
    )
    .await?
    .ok_or_else(|| AppError::Repository("authentication setting definition is missing".into()))?;
    let definition_id = definition.text("id")?;
    let now = Utc::now();
    let rows = tx.execute(
        "UPDATE settings_values SET value_json = {}, updated_at = {}, source = 'initial-authentication' WHERE setting_definition_id = {} AND scope = 'system' AND scope_id IS NULL",
        &[SqlArg::Json(serde_json::json!(value)), SqlArg::Timestamp(now), SqlArg::Text(definition_id.clone())],
    ).await?;
    if rows == 0 {
        tx.execute(
            "INSERT INTO settings_values (id, setting_definition_id, scope, value_json, source, created_at, updated_at) VALUES ({}, {}, 'system', {}, 'initial-authentication', {}, {})",
            &[SqlArg::Text(scryer_domain::Id::new().0), SqlArg::Text(definition_id), SqlArg::Json(serde_json::json!(value)), SqlArg::Timestamp(now), SqlArg::Timestamp(now)],
        ).await?;
    }
    Ok(())
}

async fn insert_user_tx(tx: &mut SqlTx<'_>, user: &User) -> AppResult<()> {
    tx.execute(
        "INSERT INTO users (id, username, password_hash, password_change_required, account_kind, status, created_at)
         VALUES ({}, {}, {}, {}, {}, {}, {})",
        &[
            SqlArg::Text(user.id.clone()),
            SqlArg::Text(user.username.clone()),
            SqlArg::OptText(user.password_hash.clone()),
            SqlArg::Bool(user.password_change_required),
            SqlArg::Text(user.account_kind.as_str().to_string()),
            SqlArg::Text(user.login_status().as_storage_str().to_string()),
            // SQLite's column defaults to '', so without this an account
            // never records when it was created.
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await?;
    Ok(())
}

fn row_to_user(row: &SqlRow) -> AppResult<User> {
    let login_status = UserLoginStatus::parse_storage(&row.text("status")?).ok_or_else(|| {
        AppError::Repository(format!(
            "invalid user login status for user {}",
            row.text("id").unwrap_or_else(|_| "<unknown>".to_string())
        ))
    })?;
    Ok(User {
        id: row.text("id")?,
        username: row.text("username")?,
        password_hash: row.opt_text("password_hash")?,
        password_change_required: row.bool("password_change_required")?,
        account_kind: UserAccountKind::parse(&row.text("account_kind")?).ok_or_else(|| {
            AppError::Repository(format!(
                "invalid user account kind for user {}",
                row.text("id").unwrap_or_else(|_| "<unknown>".to_string())
            ))
        })?,
        authorization: scryer_domain::UserAuthorization {
            login_status,
            ..Default::default()
        },
    })
}

// The language lives on the user's own row; the rest of the interface
// preferences live in user_ui_settings.
const UI_SETTINGS_SELECT: &str =
    "SELECT user_id, theme, palette, style, date_time_format, highlight_color, secondary_color, high_contrast_mode,
            reduce_motion, hide_sponsor_button, discovery_grid_hide_owned,
            discovery_grid_hide_requested, discovery_hide_watched, discovery_show_adult,
            restore_last_catalog_filters, density, sidebar_mode, default_landing_view, hidden_facets,
            (SELECT locale FROM users WHERE users.id = user_ui_settings.user_id) AS language,
            created_at, updated_at
       FROM user_ui_settings
      WHERE user_id = {}";

const UI_LANGUAGE_SELECT: &str = "SELECT locale FROM users WHERE id = {}";

// The general preferences and each per-surface table (columns, catalog views,
// dashboard layouts) are independent. A user without a user_ui_settings row
// has the general preferences at their application defaults, whatever the
// other tables hold, so a save on one surface never writes another's values.
// Settings read as `None` only for a user that does not exist.
async fn load_ui_settings_by_user_id(
    datastore: &StoreDatastore,
    user_id: &str,
) -> AppResult<Option<UiSettings>> {
    let args = [SqlArg::Text(user_id.to_string())];
    let row = SqlRuntime::fetch_optional(datastore.read_exec(), UI_SETTINGS_SELECT, &args).await?;
    let mut settings = match row {
        Some(row) => row_to_ui_settings(&row)?,
        None => {
            let Some(user) =
                SqlRuntime::fetch_optional(datastore.read_exec(), UI_LANGUAGE_SELECT, &args)
                    .await?
            else {
                return Ok(None);
            };
            default_ui_settings(user_id, Some(&user))?
        }
    };
    settings.table_columns = load_ui_table_columns(datastore.read_exec(), user_id).await?;
    settings.catalog_views = load_ui_catalog_views(datastore.read_exec(), user_id).await?;
    settings.dashboard_layouts = load_ui_dashboard_layouts(datastore.read_exec(), user_id).await?;
    settings.tours = load_ui_tours(datastore.read_exec(), user_id).await?;
    Ok(Some(settings))
}

async fn load_ui_settings_by_user_id_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
) -> AppResult<UiSettings> {
    let args = [SqlArg::Text(user_id.to_string())];
    let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx), UI_SETTINGS_SELECT, &args).await?;
    let mut settings = match row {
        Some(row) => row_to_ui_settings(&row)?,
        None => {
            let language =
                SqlRuntime::fetch_optional(SqlExec::Tx(tx), UI_LANGUAGE_SELECT, &args).await?;
            default_ui_settings(user_id, language.as_ref())?
        }
    };
    settings.table_columns = load_ui_table_columns(SqlExec::Tx(tx), user_id).await?;
    settings.catalog_views = load_ui_catalog_views(SqlExec::Tx(tx), user_id).await?;
    settings.dashboard_layouts = load_ui_dashboard_layouts(SqlExec::Tx(tx), user_id).await?;
    settings.tours = load_ui_tours(SqlExec::Tx(tx), user_id).await?;
    Ok(settings)
}

fn default_ui_settings(user_id: &str, language: Option<&SqlRow>) -> AppResult<UiSettings> {
    let mut settings = UiSettings::defaults_for_user(user_id);
    if let Some(row) = language {
        settings.language = row.opt_text("locale")?;
    }
    Ok(settings)
}

/// Hidden facets are stored as comma-separated facet ids, e.g. `anime`.
fn encode_hidden_facets(facets: &[UiSettingsFacet]) -> String {
    facets
        .iter()
        .map(|facet| facet.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

/// Ids a later version no longer knows are dropped, so they cannot block a
/// read; registry order, no duplicates.
fn decode_hidden_facets(value: &str) -> Vec<UiSettingsFacet> {
    let parsed: Vec<UiSettingsFacet> = value
        .split(',')
        .filter_map(UiSettingsFacet::parse)
        .collect();
    UiSettingsFacet::ALL
        .into_iter()
        .filter(|facet| parsed.contains(facet))
        .collect()
}

async fn upsert_ui_settings_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    settings: &UiSettingsUpdate,
) -> AppResult<()> {
    let now = Utc::now();
    tx.execute(
        "INSERT INTO user_ui_settings (
             user_id, theme, palette, style, date_time_format, highlight_color, secondary_color, high_contrast_mode, reduce_motion,
             hide_sponsor_button, discovery_grid_hide_owned, discovery_grid_hide_requested,
             discovery_hide_watched, discovery_show_adult, restore_last_catalog_filters, density, sidebar_mode,
             default_landing_view, hidden_facets,
             created_at, updated_at
         )
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
         ON CONFLICT(user_id) DO UPDATE SET
             theme = excluded.theme,
             palette = excluded.palette,
             style = excluded.style,
             date_time_format = excluded.date_time_format,
             highlight_color = excluded.highlight_color,
             secondary_color = excluded.secondary_color,
             high_contrast_mode = excluded.high_contrast_mode,
             reduce_motion = excluded.reduce_motion,
             hide_sponsor_button = excluded.hide_sponsor_button,
             discovery_grid_hide_owned = excluded.discovery_grid_hide_owned,
             discovery_grid_hide_requested = excluded.discovery_grid_hide_requested,
             discovery_hide_watched = excluded.discovery_hide_watched,
             discovery_show_adult = excluded.discovery_show_adult,
             restore_last_catalog_filters = excluded.restore_last_catalog_filters,
             density = excluded.density,
             sidebar_mode = excluded.sidebar_mode,
             default_landing_view = excluded.default_landing_view,
             hidden_facets = excluded.hidden_facets,
             updated_at = excluded.updated_at",
        &[
            SqlArg::Text(user_id.to_string()),
            SqlArg::Text(settings.theme.as_str().to_string()),
            SqlArg::Text(settings.palette.as_str().to_string()),
            SqlArg::Text(settings.style.as_str().to_string()),
            SqlArg::Text(settings.date_time_format.as_str().to_string()),
            SqlArg::OptText(settings.highlight_color.clone()),
            SqlArg::OptText(settings.secondary_color.clone()),
            SqlArg::Bool(settings.high_contrast_mode),
            SqlArg::Bool(settings.reduce_motion),
            SqlArg::Bool(settings.hide_sponsor_button),
            SqlArg::Bool(settings.discovery_grid_hide_owned),
            SqlArg::Bool(settings.discovery_grid_hide_requested),
            SqlArg::Bool(settings.discovery_hide_watched),
            SqlArg::Bool(settings.discovery_show_adult.saved_choice()),
            SqlArg::Bool(settings.restore_last_catalog_filters),
            SqlArg::Text(settings.density.as_str().to_string()),
            SqlArg::Text(settings.sidebar_mode.as_str().to_string()),
            SqlArg::Text(settings.default_landing_view.as_str().to_string()),
            SqlArg::Text(encode_hidden_facets(&settings.hidden_facets)),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    Ok(())
}

async fn update_user_language_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    language: Option<&str>,
) -> AppResult<()> {
    tx.execute(
        "UPDATE users SET locale = {} WHERE id = {}",
        &[
            SqlArg::OptText(language.map(str::to_string)),
            SqlArg::Text(user_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// Replaces the user's column rows: every row when `scope` is `None`, otherwise
/// only the rows of that device class and facet.
async fn replace_ui_table_columns_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    scope: Option<(UiDeviceClass, UiSettingsFacet)>,
    columns: &[UiTableColumnSetting],
) -> AppResult<()> {
    match scope {
        None => {
            tx.execute(
                "DELETE FROM user_ui_table_columns WHERE user_id = {}",
                &[SqlArg::Text(user_id.to_string())],
            )
            .await?;
        }
        Some((device_class, facet)) => {
            tx.execute(
                "DELETE FROM user_ui_table_columns
                  WHERE user_id = {} AND device_class = {} AND facet = {}",
                &[
                    SqlArg::Text(user_id.to_string()),
                    SqlArg::Text(device_class.as_str().to_string()),
                    SqlArg::Text(facet.as_str().to_string()),
                ],
            )
            .await?;
        }
    }

    let now = Utc::now();
    for column in columns {
        tx.execute(
            "INSERT INTO user_ui_table_columns (
                 user_id, device_class, facet, table_view_mode, column_id, column_order, visible,
                 created_at, updated_at
             )
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(user_id.to_string()),
                SqlArg::Text(column.device_class.as_str().to_string()),
                SqlArg::Text(column.facet.as_str().to_string()),
                SqlArg::Text(column.table_view_mode.as_str().to_string()),
                SqlArg::Text(column.column_id.clone()),
                SqlArg::I64(column.column_order as i64),
                SqlArg::Bool(column.visible),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    Ok(())
}

fn row_to_ui_settings(row: &SqlRow) -> AppResult<UiSettings> {
    Ok(UiSettings {
        user_id: row.text("user_id")?,
        theme: parse_ui_theme(row.text("theme")?)?,
        palette: UiPalette::parse(&row.text("palette")?)
            .ok_or_else(|| AppError::Repository("invalid UI palette".into()))?,
        style: UiStyle::parse(&row.text("style")?)
            .ok_or_else(|| AppError::Repository("invalid UI style".into()))?,
        date_time_format: parse_ui_date_time_format(row.text("date_time_format")?)?,
        highlight_color: row.opt_text("highlight_color")?,
        secondary_color: row.opt_text("secondary_color")?,
        high_contrast_mode: row.bool("high_contrast_mode")?,
        reduce_motion: row.bool("reduce_motion")?,
        hide_sponsor_button: row.bool("hide_sponsor_button")?,
        discovery_grid_hide_owned: row.bool("discovery_grid_hide_owned")?,
        discovery_grid_hide_requested: row.bool("discovery_grid_hide_requested")?,
        discovery_hide_watched: row.bool("discovery_hide_watched")?,
        discovery_show_adult: AdultOptIn::from_saved(row.bool("discovery_show_adult")?),
        restore_last_catalog_filters: row.bool("restore_last_catalog_filters")?,
        density: parse_ui_density(row.text("density")?)?,
        sidebar_mode: parse_ui_sidebar_mode(row.text("sidebar_mode")?)?,
        default_landing_view: parse_ui_default_landing_view(row.text("default_landing_view")?)?,
        hidden_facets: decode_hidden_facets(&row.text("hidden_facets")?),
        language: row.opt_text("language")?,
        table_columns: Vec::new(),
        catalog_views: Vec::new(),
        dashboard_layouts: Vec::new(),
        tours: Vec::new(),
        created_at: Some(row.timestamp("created_at")?),
        updated_at: Some(row.timestamp("updated_at")?),
    })
}

async fn load_ui_table_columns(
    exec: SqlExec<'_, '_>,
    user_id: &str,
) -> AppResult<Vec<UiTableColumnSetting>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT device_class, facet, table_view_mode, column_id, column_order, visible
           FROM user_ui_table_columns
          WHERE user_id = {}
          ORDER BY device_class, facet, table_view_mode, column_order, column_id",
        &[SqlArg::Text(user_id.to_string())],
    )
    .await?;
    rows.iter().map(row_to_ui_table_column).collect()
}

fn row_to_ui_table_column(row: &SqlRow) -> AppResult<UiTableColumnSetting> {
    Ok(UiTableColumnSetting {
        device_class: parse_ui_device_class(row.text("device_class")?)?,
        facet: parse_ui_settings_facet(row.text("facet")?)?,
        table_view_mode: parse_ui_table_view_mode(row.text("table_view_mode")?)?,
        column_id: row.text("column_id")?,
        column_order: row.i32("column_order")?,
        visible: row.bool("visible")?,
    })
}

/// Loads the guided tours the user has finished or skipped. One row per tour
/// the web has ever shipped, served by the primary key.
async fn load_ui_tours(exec: SqlExec<'_, '_>, user_id: &str) -> AppResult<Vec<UiTourProgress>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT tour_id, outcome, recorded_at
           FROM user_ui_tours
          WHERE user_id = {}
          ORDER BY tour_id",
        &[SqlArg::Text(user_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            let outcome = row.text("outcome")?;
            Ok(UiTourProgress {
                tour_id: row.text("tour_id")?,
                outcome: UiTourOutcome::parse(&outcome).ok_or_else(|| {
                    AppError::Repository(format!("unknown ui tour outcome {outcome:?}"))
                })?,
                recorded_at: row.timestamp("recorded_at")?,
            })
        })
        .collect()
}

async fn load_ui_catalog_views(
    exec: SqlExec<'_, '_>,
    user_id: &str,
) -> AppResult<Vec<UiCatalogViewSetting>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT device_class, facet, view_mode, sort_key, sort_direction
           FROM user_ui_catalog_views
          WHERE user_id = {}
          ORDER BY device_class, facet",
        &[SqlArg::Text(user_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(UiCatalogViewSetting {
                device_class: parse_ui_device_class(row.text("device_class")?)?,
                facet: parse_ui_settings_facet(row.text("facet")?)?,
                view_mode: parse_ui_catalog_view_mode(row.text("view_mode")?)?,
                sort: match (row.opt_text("sort_key")?, row.opt_text("sort_direction")?) {
                    (Some(key), Some(direction)) => Some(UiCatalogSort {
                        key,
                        direction: parse_sort_direction(direction)?,
                    }),
                    _ => None,
                },
            })
        })
        .collect()
}

/// Loads every saved dashboard layout of the user, including layouts whose
/// panels were all removed.
async fn load_ui_dashboard_layouts(
    exec: SqlExec<'_, '_>,
    user_id: &str,
) -> AppResult<Vec<UiDashboardLayout>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT layouts.breakpoint, layouts.column_count,
                items.panel_id, items.x, items.y, items.w, items.h, items.settings_json
           FROM user_ui_dashboard_layouts layouts
           LEFT JOIN user_ui_dashboard_layout_items items
             ON items.user_id = layouts.user_id
            AND items.breakpoint = layouts.breakpoint
          WHERE layouts.user_id = {}
          ORDER BY layouts.breakpoint, items.y, items.x, items.panel_id",
        &[SqlArg::Text(user_id.to_string())],
    )
    .await?;
    let mut layouts: Vec<UiDashboardLayout> = Vec::new();
    for row in &rows {
        let breakpoint = parse_ui_dashboard_breakpoint(row.text("breakpoint")?)?;
        if layouts
            .last()
            .is_none_or(|layout| layout.breakpoint != breakpoint)
        {
            layouts.push(UiDashboardLayout {
                breakpoint,
                columns: row.i32("column_count")?,
                items: Vec::new(),
            });
        }
        // A layout without items still yields one joined row with no panel.
        let Some(panel_id) = row.opt_text("panel_id")? else {
            continue;
        };
        if let Some(layout) = layouts.last_mut() {
            layout.items.push(UiDashboardLayoutItem {
                panel_id,
                x: row.i32("x")?,
                y: row.i32("y")?,
                w: row.i32("w")?,
                h: row.i32("h")?,
                settings: parse_ui_dashboard_panel_settings(row.opt_text("settings_json")?),
            });
        }
    }
    Ok(layouts)
}

/// Reads a panel's stored settings. Rows saved before panels had settings hold
/// NULL; text that no longer parses as a JSON object is treated as no settings
/// so one damaged panel cannot keep the dashboard from loading.
fn parse_ui_dashboard_panel_settings(value: Option<String>) -> Option<serde_json::Value> {
    let parsed = scryer_codec::json::from_str::<serde_json::Value>(&value?).ok()?;
    parsed.is_object().then_some(parsed)
}

fn parse_ui_dashboard_breakpoint(value: String) -> AppResult<UiDashboardBreakpoint> {
    UiDashboardBreakpoint::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI dashboard breakpoint {value:?}")))
}

fn parse_ui_device_class(value: String) -> AppResult<UiDeviceClass> {
    UiDeviceClass::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI device class {value:?}")))
}

fn parse_sort_direction(value: String) -> AppResult<SortDirection> {
    SortDirection::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid catalog sort direction {value:?}")))
}

fn parse_ui_catalog_view_mode(value: String) -> AppResult<UiCatalogViewMode> {
    UiCatalogViewMode::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI catalog view mode {value:?}")))
}

fn parse_ui_theme(value: String) -> AppResult<UiTheme> {
    UiTheme::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI theme {value:?}")))
}

fn parse_ui_date_time_format(value: String) -> AppResult<UiDateTimeFormat> {
    UiDateTimeFormat::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI date time format {value:?}")))
}

fn parse_ui_density(value: String) -> AppResult<UiDensity> {
    UiDensity::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI density {value:?}")))
}

fn parse_ui_sidebar_mode(value: String) -> AppResult<UiSidebarMode> {
    UiSidebarMode::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI sidebar mode {value:?}")))
}

fn parse_ui_default_landing_view(value: String) -> AppResult<UiDefaultLandingView> {
    UiDefaultLandingView::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI default landing view {value:?}")))
}

fn parse_ui_settings_facet(value: String) -> AppResult<UiSettingsFacet> {
    UiSettingsFacet::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI settings facet {value:?}")))
}

fn parse_ui_table_view_mode(value: String) -> AppResult<UiTableViewMode> {
    UiTableViewMode::parse(&value)
        .ok_or_else(|| AppError::Repository(format!("invalid UI table view mode {value:?}")))
}

async fn load_external_account_by_id(
    exec: SqlExec<'_, '_>,
    id: &str,
) -> AppResult<Option<UserExternalAccount>> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
           FROM user_external_accounts
          WHERE id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    row.as_ref().map(row_to_external_account).transpose()
}

async fn load_external_account_by_id_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
) -> AppResult<Option<UserExternalAccount>> {
    load_external_account_by_id(SqlExec::Tx(tx), id).await
}

async fn load_external_account_by_provider_identity_tx(
    tx: &mut SqlTx<'_>,
    provider: &ExternalAccountProvider,
    connection_id: &str,
    oidc_issuer: Option<&str>,
    external_user_id: &str,
) -> AppResult<Option<UserExternalAccount>> {
    let mut args = vec![
        SqlArg::Text(provider.as_str().to_string()),
        SqlArg::Text(connection_id.to_string()),
        SqlArg::Text(external_user_id.to_string()),
    ];
    let issuer_filter = match oidc_issuer {
        Some(issuer) => {
            args.push(SqlArg::Text(issuer.to_string()));
            " AND oidc_issuer = {}"
        }
        None => "",
    };
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE provider = {{}} AND {} = {{}} AND external_user_id = {{}}{issuer_filter}",
            owner_column(provider)
        ),
        &args,
    )
    .await?;
    row.as_ref().map(row_to_external_account).transpose()
}

async fn load_external_account_by_user_binding_tx(
    tx: &mut SqlTx<'_>,
    user_id: &str,
    provider: &ExternalAccountProvider,
    connection_id: &str,
) -> AppResult<Option<UserExternalAccount>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT id, user_id, provider, COALESCE(connection_id, oidc_provider_id) AS connection_id, external_user_id, username,
                    display_name, avatar_url, status, verified_at, last_login_at, created_at, updated_at
               FROM user_external_accounts
              WHERE user_id = {{}} AND provider = {{}} AND {} = {{}}",
            owner_column(provider)
        ),
        &[
            SqlArg::Text(user_id.to_string()),
            SqlArg::Text(provider.as_str().to_string()),
            SqlArg::Text(connection_id.to_string()),
        ],
    )
    .await?;
    row.as_ref().map(row_to_external_account).transpose()
}

async fn insert_external_account_tx(
    tx: &mut SqlTx<'_>,
    account: &UserExternalAccount,
    oidc_issuer: Option<&str>,
) -> AppResult<()> {
    tx.execute(
        "INSERT INTO user_external_accounts (
             id, user_id, provider, connection_id, oidc_provider_id, oidc_issuer, external_user_id,
             username, display_name, avatar_url, status, verified_at, last_login_at, created_at,
             updated_at
          )
          VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
        &[
            SqlArg::Text(account.id.clone()),
            SqlArg::Text(account.user_id.clone()),
            SqlArg::Text(account.provider.as_str().to_string()),
            connection_arg(account),
            oidc_provider_arg(account),
            SqlArg::OptText(oidc_issuer.map(str::to_string)),
            SqlArg::OptText(account.external_user_id.clone()),
            SqlArg::Text(account.username.clone()),
            SqlArg::OptText(account.display_name.clone()),
            SqlArg::OptText(account.avatar_url.clone()),
            SqlArg::Text(account.status.as_str().to_string()),
            SqlArg::OptTimestamp(account.verified_at),
            SqlArg::OptTimestamp(account.last_login_at),
            SqlArg::Timestamp(account.created_at),
            SqlArg::Timestamp(account.updated_at),
        ],
    )
    .await?;
    Ok(())
}

async fn insert_external_account_if_provider_identity_absent_tx(
    tx: &mut SqlTx<'_>,
    account: &UserExternalAccount,
    oidc_issuer: Option<&str>,
) -> AppResult<bool> {
    let rows = tx
        .execute(
            "INSERT INTO user_external_accounts (
                 id, user_id, provider, connection_id, oidc_provider_id, oidc_issuer, external_user_id,
                 username, display_name, avatar_url, status, verified_at, last_login_at, created_at,
                 updated_at
              )
              VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
              ON CONFLICT DO NOTHING",
            &[
                SqlArg::Text(account.id.clone()),
                SqlArg::Text(account.user_id.clone()),
                SqlArg::Text(account.provider.as_str().to_string()),
                connection_arg(account),
                oidc_provider_arg(account),
                SqlArg::OptText(oidc_issuer.map(str::to_string)),
                SqlArg::OptText(account.external_user_id.clone()),
                SqlArg::Text(account.username.clone()),
                SqlArg::OptText(account.display_name.clone()),
                SqlArg::OptText(account.avatar_url.clone()),
                SqlArg::Text(account.status.as_str().to_string()),
                SqlArg::OptTimestamp(account.verified_at),
                SqlArg::OptTimestamp(account.last_login_at),
                SqlArg::Timestamp(account.created_at),
                SqlArg::Timestamp(account.updated_at),
            ],
        )
        .await?;
    Ok(rows == 1)
}

/// The column that names where an account lives: the media server
/// connection, or the single sign-on provider.
fn owner_column(provider: &ExternalAccountProvider) -> &'static str {
    match provider {
        ExternalAccountProvider::Oidc => "oidc_provider_id",
        ExternalAccountProvider::Plex
        | ExternalAccountProvider::Jellyfin
        | ExternalAccountProvider::Emby => "connection_id",
    }
}

fn connection_arg(account: &UserExternalAccount) -> SqlArg {
    SqlArg::OptText(
        (account.provider != ExternalAccountProvider::Oidc).then(|| account.connection_id.clone()),
    )
}

fn oidc_provider_arg(account: &UserExternalAccount) -> SqlArg {
    SqlArg::OptText(
        (account.provider == ExternalAccountProvider::Oidc).then(|| account.connection_id.clone()),
    )
}

fn row_to_external_account(row: &SqlRow) -> AppResult<UserExternalAccount> {
    let provider = ExternalAccountProvider::parse(&row.text("provider")?)
        .ok_or_else(|| AppError::Repository("invalid external account provider".into()))?;
    let status = ExternalAccountStatus::parse(&row.text("status")?)
        .ok_or_else(|| AppError::Repository("invalid external account status".into()))?;
    Ok(UserExternalAccount {
        id: row.text("id")?,
        user_id: row.text("user_id")?,
        provider,
        connection_id: row.text("connection_id")?,
        external_user_id: row.opt_text("external_user_id")?,
        username: row.text("username")?,
        display_name: row.opt_text("display_name")?,
        avatar_url: row.opt_text("avatar_url")?,
        status,
        verified_at: row.opt_timestamp("verified_at")?,
        last_login_at: row.opt_timestamp("last_login_at")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

#[cfg(test)]
mod tests {
    use std::assert_matches;
    use std::collections::HashMap;
    use std::sync::Arc;

    use chrono::Utc;
    use scryer_application::{
        UserExternalAccountRepository, UserRepository, UserUiSettingsRepository,
    };
    use scryer_domain::{AppPermissionMask, LibraryPermissionMask, UserAuthorization};
    use sqlx::sqlite::SqlitePoolOptions;
    use tokio::sync::Mutex;

    use super::*;

    /// The 0.23.4 migration, one section per schema change in the order made.
    const RELEASE_0_23_4: &str =
        include_str!("../../../scryer/src/db/migrations/0377_release_0_23_4.sql");

    /// The SQL of the 0.23.4 migration's section named `name`, up to the
    /// next section.
    fn release_migration_section(name: &str) -> &'static str {
        let marker = format!("\n-- section: {name}\n");
        let start = RELEASE_0_23_4
            .find(&marker)
            .unwrap_or_else(|| panic!("the 0.23.4 migration has no section {name}"))
            + marker.len();
        let rest = &RELEASE_0_23_4[start..];
        let end = rest
            .find("\n-- section: ")
            .map_or(rest.len(), |end| end + 1);
        &rest[..end]
    }

    #[test]
    fn hidden_facets_decode_in_registry_order_and_drop_unknown_ids() {
        assert_eq!(decode_hidden_facets(""), Vec::<UiSettingsFacet>::new());
        assert_eq!(
            decode_hidden_facets("anime,cartoons,movies,anime"),
            vec![UiSettingsFacet::Movies, UiSettingsFacet::Anime]
        );
        assert_eq!(
            encode_hidden_facets(&[UiSettingsFacet::Series, UiSettingsFacet::Anime]),
            "series,anime"
        );
    }

    #[test]
    fn hidden_facets_migration_is_the_same_on_both_engines() {
        assert_eq!(
            include_str!("../../../scryer/src/db/migrations/0367_user_ui_hidden_facets.sql"),
            include_str!(
                "../../../scryer/src/db/postgres/migrations/0367_user_ui_hidden_facets.sql"
            ),
        );
    }

    #[tokio::test]
    async fn ui_settings_palette_migration_preserves_existing_preferences() {
        let sqlite = include_str!("../../../scryer/src/db/migrations/0309_user_ui_palette.sql");
        let postgres =
            include_str!("../../../scryer/src/db/postgres/migrations/0309_user_ui_palette.sql");
        assert_eq!(
            sqlite, postgres,
            "both engines use the same portable palette DDL"
        );
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("fixture");
        sqlx::raw_sql("CREATE TABLE user_ui_settings (user_id TEXT PRIMARY KEY NOT NULL, theme TEXT NOT NULL, highlight_color TEXT); INSERT INTO user_ui_settings VALUES ('existing', 'system', '#123456');")
            .execute(&pool).await.expect("legacy row");
        sqlx::raw_sql(sqlite)
            .execute(&pool)
            .await
            .expect("palette migration");
        let row: (String, String, String) = sqlx::query_as(
            "SELECT theme, highlight_color, palette FROM user_ui_settings WHERE user_id = 'existing'")
            .fetch_one(&pool).await.expect("migrated row");
        assert_eq!(row, ("system".into(), "#123456".into(), "CLASSIC".into()));
        sqlx::query("UPDATE user_ui_settings SET palette = 'OCEAN'")
            .execute(&pool)
            .await
            .expect("existing palette");
        let graphite = include_str!("../../../scryer/src/db/migrations/0310_graphite_palette.sql");
        assert_eq!(
            graphite,
            include_str!("../../../scryer/src/db/postgres/migrations/0310_graphite_palette.sql")
        );
        sqlx::raw_sql(graphite)
            .execute(&pool)
            .await
            .expect("extend palette constraint");
        let row: (String, String, String) = sqlx::query_as(
            "SELECT theme, highlight_color, palette FROM user_ui_settings WHERE user_id = 'existing'")
            .fetch_one(&pool).await.expect("preserved row");
        assert_eq!(row, ("system".into(), "#123456".into(), "OCEAN".into()));
        sqlx::query("UPDATE user_ui_settings SET palette = 'GRAPHITE'")
            .execute(&pool)
            .await
            .expect("new palette accepted");
        let papyrus = include_str!("../../../scryer/src/db/migrations/0311_papyrus_palette.sql");
        assert_eq!(
            papyrus,
            include_str!("../../../scryer/src/db/postgres/migrations/0311_papyrus_palette.sql")
        );
        sqlx::raw_sql(papyrus)
            .execute(&pool)
            .await
            .expect("papyrus migration");
        let row: (String, String, String) = sqlx::query_as(
            "SELECT theme, highlight_color, palette FROM user_ui_settings WHERE user_id = 'existing'")
            .fetch_one(&pool).await.expect("preserved graphite preference");
        assert_eq!(row, ("system".into(), "#123456".into(), "GRAPHITE".into()));
        sqlx::query("UPDATE user_ui_settings SET palette = 'PAPYRUS'")
            .execute(&pool)
            .await
            .expect("papyrus accepted");
        let terminal = include_str!("../../../scryer/src/db/migrations/0379_terminal_palette.sql");
        assert_eq!(
            terminal,
            include_str!("../../../scryer/src/db/postgres/migrations/0379_terminal_palette.sql")
        );
        sqlx::raw_sql(terminal)
            .execute(&pool)
            .await
            .expect("terminal migration");
        let row: (String, String, String) = sqlx::query_as(
            "SELECT theme, highlight_color, palette FROM user_ui_settings WHERE user_id = 'existing'")
            .fetch_one(&pool).await.expect("preserved papyrus preference");
        assert_eq!(row, ("system".into(), "#123456".into(), "PAPYRUS".into()));
        sqlx::query("UPDATE user_ui_settings SET palette = 'TERMINAL'")
            .execute(&pool)
            .await
            .expect("terminal accepted");
        let ui_style = include_str!("../../../scryer/src/db/migrations/0380_ui_style.sql");
        assert_eq!(
            ui_style,
            include_str!("../../../scryer/src/db/postgres/migrations/0380_ui_style.sql")
        );
        sqlx::query("UPDATE user_ui_settings SET theme = 'pride'")
            .execute(&pool)
            .await
            .expect("seed retired theme");
        sqlx::raw_sql(ui_style)
            .execute(&pool)
            .await
            .expect("ui style migration");
        let row: (String, String, String, String) = sqlx::query_as(
            "SELECT theme, highlight_color, palette, style FROM user_ui_settings WHERE user_id = 'existing'")
            .fetch_one(&pool).await.expect("preserved terminal preference");
        assert_eq!(
            row,
            (
                "dark".into(),
                "#123456".into(),
                "TERMINAL".into(),
                "STANDARD".into()
            )
        );
        for palette in [
            "ARCTIC",
            "HIGH_CONTRAST",
            "DUNE",
            "SEQUOIA",
            "DUSK",
            "LAGOON",
        ] {
            sqlx::query("UPDATE user_ui_settings SET palette = ?")
                .bind(palette)
                .execute(&pool)
                .await
                .expect("new palette accepted");
        }
        let honeycomb =
            include_str!("../../../scryer/src/db/migrations/0381_honeycomb_palettes.sql");
        assert_eq!(
            honeycomb,
            include_str!("../../../scryer/src/db/postgres/migrations/0381_honeycomb_palettes.sql")
        );
        sqlx::query("UPDATE user_ui_settings SET palette = 'DUSK'")
            .execute(&pool)
            .await
            .expect("seed dusk");
        sqlx::raw_sql(honeycomb)
            .execute(&pool)
            .await
            .expect("honeycomb palette migration");
        let palette: (String,) =
            sqlx::query_as("SELECT palette FROM user_ui_settings WHERE user_id = 'existing'")
                .fetch_one(&pool)
                .await
                .expect("preserved dusk preference");
        assert_eq!(palette.0, "DUSK");
        for palette in ["PSYCHOSIS", "NEON", "REACTOR", "ACID", "SYNTHWAVE"] {
            sqlx::query("UPDATE user_ui_settings SET palette = ?")
                .bind(palette)
                .execute(&pool)
                .await
                .expect("honeycomb palette accepted");
        }
        for style in ["SQUARE", "GLASS", "STANDARD"] {
            sqlx::query("UPDATE user_ui_settings SET style = ?")
                .bind(style)
                .execute(&pool)
                .await
                .expect("style accepted");
        }
        assert!(
            sqlx::query("UPDATE user_ui_settings SET style = 'ROUND'")
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(
            sqlx::query("UPDATE user_ui_settings SET palette = 'LIQUID_GLASS'")
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(
            sqlx::query("UPDATE user_ui_settings SET palette = 'CUSTOM'")
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(
            sqlx::query("UPDATE user_ui_settings SET palette = NULL")
                .execute(&pool)
                .await
                .is_err()
        );
    }

    async fn test_store() -> UserStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("create sqlite pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");
        sqlx::query(
            "CREATE TABLE users (
                id TEXT PRIMARY KEY NOT NULL,
                username TEXT NOT NULL UNIQUE,
                password_hash TEXT,
                password_change_required INTEGER NOT NULL DEFAULT 0,
                account_kind TEXT NOT NULL DEFAULT 'local',
                status TEXT NOT NULL DEFAULT 'active',
                auth_session_version TEXT,
                locale TEXT,
                created_at TEXT NOT NULL DEFAULT '',
                last_login_at TEXT
            )",
        )
        .execute(&pool)
        .await
        .expect("create users table");
        sqlx::query(
            "CREATE TABLE user_external_accounts (
                id TEXT PRIMARY KEY NOT NULL,
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                provider TEXT NOT NULL,
                connection_id TEXT,
                oidc_provider_id TEXT,
                oidc_issuer TEXT,
                external_user_id TEXT,
                username TEXT NOT NULL,
                display_name TEXT,
                avatar_url TEXT,
                status TEXT NOT NULL DEFAULT 'pending_claim',
                verified_at TEXT,
                last_login_at TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                CHECK (provider IN ('plex', 'jellyfin', 'emby')),
                CHECK (status IN ('pending_claim', 'active', 'disabled'))
            )",
        )
        .execute(&pool)
        .await
        .expect("create user_external_accounts table");
        sqlx::query(
            "CREATE TABLE user_ui_settings (
                user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                theme TEXT NOT NULL DEFAULT 'dark',
                palette TEXT NOT NULL DEFAULT 'CLASSIC',
                style TEXT NOT NULL DEFAULT 'STANDARD',
                date_time_format TEXT NOT NULL DEFAULT 'locale',
                highlight_color TEXT,
                secondary_color TEXT,
                high_contrast_mode INTEGER NOT NULL DEFAULT 0,
                reduce_motion INTEGER NOT NULL DEFAULT 0,
                hide_sponsor_button INTEGER NOT NULL DEFAULT 0,
                discovery_grid_hide_owned INTEGER NOT NULL DEFAULT 1,
                discovery_grid_hide_requested INTEGER NOT NULL DEFAULT 0,
                discovery_hide_watched INTEGER NOT NULL DEFAULT 1,
                discovery_show_adult INTEGER NOT NULL DEFAULT 0,
                density TEXT NOT NULL DEFAULT 'comfortable',
                sidebar_mode TEXT NOT NULL DEFAULT 'expanded',
                default_landing_view TEXT NOT NULL DEFAULT 'movies',
                hidden_facets TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )",
        )
        .execute(&pool)
        .await
        .expect("create user_ui_settings table");
        sqlx::raw_sql(release_migration_section("user_saved_filters"))
            .execute(&pool)
            .await
            .expect("create saved filter table");
        sqlx::raw_sql(release_migration_section("user_saved_filter_defaults"))
            .execute(&pool)
            .await
            .expect("create saved filter defaults table");
        sqlx::query(
            "CREATE TABLE user_ui_table_columns (
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                device_class TEXT NOT NULL DEFAULT 'desktop',
                facet TEXT NOT NULL,
                table_view_mode TEXT NOT NULL,
                column_id TEXT NOT NULL,
                column_order INTEGER NOT NULL,
                visible INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                PRIMARY KEY (user_id, device_class, facet, table_view_mode, column_id)
            )",
        )
        .execute(&pool)
        .await
        .expect("create user_ui_table_columns table");
        sqlx::query(
            "CREATE TABLE user_ui_catalog_views (
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                device_class TEXT NOT NULL,
                facet TEXT NOT NULL,
                view_mode TEXT NOT NULL,
                sort_key TEXT,
                sort_direction TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                PRIMARY KEY (user_id, device_class, facet)
            )",
        )
        .execute(&pool)
        .await
        .expect("create user_ui_catalog_views table");
        sqlx::raw_sql(include_str!(
            "../../../scryer/src/db/migrations/0316_user_dashboard_layouts.sql"
        ))
        .execute(&pool)
        .await
        .expect("create dashboard layout tables");
        sqlx::query("ALTER TABLE user_ui_dashboard_layout_items ADD COLUMN settings_json TEXT")
            .execute(&pool)
            .await
            .expect("add dashboard panel settings");
        sqlx::query(
            "CREATE TABLE user_ui_tours (
                user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                tour_id TEXT NOT NULL,
                outcome TEXT NOT NULL CHECK (outcome IN ('completed', 'skipped')),
                recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
                PRIMARY KEY (user_id, tour_id)
            )",
        )
        .execute(&pool)
        .await
        .expect("create user_ui_tours table");
        // Only the columns the user delete reads: a request's owner, and the
        // owner-keyed selection rows that have no foreign key to it.
        sqlx::query(
            "CREATE TABLE media_requests (
                id TEXT PRIMARY KEY NOT NULL,
                created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE
            )",
        )
        .execute(&pool)
        .await
        .expect("create media_requests table");
        sqlx::query(
            "CREATE TABLE monitor_selections (
                owner_kind TEXT NOT NULL,
                owner_id TEXT NOT NULL,
                entry_kind TEXT NOT NULL,
                entry_key TEXT NOT NULL,
                label TEXT,
                external_ids_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (owner_kind, owner_id, entry_kind, entry_key),
                CHECK (owner_kind IN ('title', 'media_request')),
                CHECK (entry_kind IN ('season', 'series_movie'))
            )",
        )
        .execute(&pool)
        .await
        .expect("create monitor_selections table");
        sqlx::query(
            "CREATE UNIQUE INDEX idx_user_external_accounts_provider_identity
               ON user_external_accounts(provider, connection_id, external_user_id)",
        )
        .execute(&pool)
        .await
        .expect("create provider identity index");
        sqlx::query(
            "CREATE UNIQUE INDEX idx_user_external_accounts_pending_username
               ON user_external_accounts(provider, connection_id, LOWER(username))
               WHERE status = 'pending_claim' AND external_user_id IS NULL",
        )
        .execute(&pool)
        .await
        .expect("create pending username index");
        sqlx::query(
            "CREATE UNIQUE INDEX idx_user_external_accounts_user_provider_connection
               ON user_external_accounts(user_id, provider, connection_id)",
        )
        .execute(&pool)
        .await
        .expect("create user provider connection index");

        UserStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(Mutex::new(())),
        })
    }

    fn test_user(id: &str) -> User {
        User {
            id: id.to_string(),
            username: format!("{id}_name"),
            password_hash: Some("hash".to_string()),
            password_change_required: false,
            account_kind: Default::default(),
            authorization: UserAuthorization {
                app: AppPermissionMask::NONE,
                libraries: HashMap::new(),
                default_library: LibraryPermissionMask::NONE,
                actor_capabilities: scryer_domain::ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
                login_status: Default::default(),
                loaded: true,
                caller: Default::default(),
            },
        }
    }

    fn test_account(
        id: &str,
        user_id: &str,
        provider: ExternalAccountProvider,
        connection_id: &str,
        external_user_id: &str,
    ) -> UserExternalAccount {
        let now = Utc::now();
        UserExternalAccount {
            id: id.to_string(),
            user_id: user_id.to_string(),
            provider,
            connection_id: connection_id.to_string(),
            external_user_id: Some(external_user_id.to_string()),
            username: format!("{external_user_id}_name"),
            display_name: None,
            avatar_url: None,
            status: ExternalAccountStatus::PendingClaim,
            verified_at: None,
            last_login_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    async fn assert_external_account_cancellation_guards(datastore: StoreDatastore) {
        // Only the columns read by the atomic delete guard are needed here.
        // Temporary tables isolate the PostgreSQL fixture from persisted accounts.
        SqlRuntime::run_in_transaction(&datastore, "seed_cancellation_tables", |tx| {
            Box::pin(async move {
                for statement in [
                    "CREATE TEMP TABLE users (id TEXT PRIMARY KEY NOT NULL, password_hash TEXT, auth_session_version TEXT)",
                    "CREATE TEMP TABLE user_external_accounts (id TEXT PRIMARY KEY NOT NULL, user_id TEXT NOT NULL, status TEXT NOT NULL, external_user_id TEXT)",
                    "CREATE TEMP TABLE webauthn_credentials (id TEXT PRIMARY KEY NOT NULL, user_id TEXT NOT NULL)",
                ] {
                    tx.execute(statement, &[]).await?;
                }
                Ok(())
            })
        })
        .await
        .expect("create isolated cancellation tables");
        let store = UserStore::new(datastore);

        // (account id, account status, user has password, user has passkey,
        //  sibling account status, account external user id, delete allowed)
        for (id, status, password, passkey, other_status, external_id, allowed) in [
            (
                "pending_named",
                "pending_claim",
                false,
                false,
                None,
                None,
                true,
            ),
            (
                "pending_identified",
                "pending_claim",
                false,
                false,
                None,
                Some("provider-user"),
                true,
            ),
            (
                "active_only",
                "active",
                false,
                false,
                None,
                Some("provider-user"),
                false,
            ),
            (
                "active_with_pending",
                "active",
                false,
                false,
                Some("pending_claim"),
                Some("provider-user"),
                false,
            ),
            (
                "active_with_disabled",
                "active",
                false,
                false,
                Some("disabled"),
                Some("provider-user"),
                false,
            ),
            (
                "active_with_password",
                "active",
                true,
                false,
                None,
                Some("provider-user"),
                true,
            ),
            (
                "active_with_passkey",
                "active",
                false,
                true,
                None,
                Some("provider-user"),
                true,
            ),
            (
                "active_with_active",
                "active",
                false,
                false,
                Some("active"),
                Some("provider-user"),
                true,
            ),
        ] {
            SqlRuntime::run_in_transaction(&store.datastore, "seed_cancellation_case", move |tx| {
                Box::pin(async move {
                    tx.execute(
                        "INSERT INTO users (id, password_hash) VALUES ({}, {})",
                        &[
                            SqlArg::Text(id.into()),
                            SqlArg::OptText(password.then(|| "hash".into())),
                        ],
                    )
                    .await?;
                    // Start pending, then activate when requested: cancellation must
                    // use the current persisted status, not an earlier UI snapshot.
                    tx.execute(
                        "INSERT INTO user_external_accounts (id, user_id, status, external_user_id) VALUES ({}, {}, 'pending_claim', {})",
                        &[
                            SqlArg::Text(id.into()),
                            SqlArg::Text(id.into()),
                            SqlArg::OptText(external_id.map(str::to_owned)),
                        ],
                    )
                    .await?;
                    tx.execute(
                        "UPDATE user_external_accounts SET status = {} WHERE id = {}",
                        &[SqlArg::Text(status.into()), SqlArg::Text(id.into())],
                    )
                    .await?;
                    if passkey {
                        tx.execute(
                            "INSERT INTO webauthn_credentials (id, user_id) VALUES ({}, {})",
                            &[SqlArg::Text(id.into()), SqlArg::Text(id.into())],
                        )
                        .await?;
                    }
                    if let Some(other_status) = other_status {
                        tx.execute(
                            "INSERT INTO user_external_accounts (id, user_id, status) VALUES ({}, {}, {})",
                            &[
                                SqlArg::Text(format!("{id}_other")),
                                SqlArg::Text(id.into()),
                                SqlArg::Text(other_status.into()),
                            ],
                        )
                        .await?;
                    }
                    Ok(())
                })
            })
            .await
            .expect("seed cancellation case");

            let result = UserExternalAccountRepository::delete(&store, id).await;
            if allowed {
                result.expect("cancel pending invite or unlink with a fallback");
            } else {
                assert_matches!(
                    result, Err(AppError::ValidationRefused { reason, .. })
                        if reason == crate::error_reasons::AccountReason::LastSignInMethodRequired.code(),
                    "{id}: {result:?}"
                );
            }
            let remaining = SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                "SELECT id FROM user_external_accounts WHERE id = {}",
                &[SqlArg::Text(id.into())],
            )
            .await
            .expect("read account after cancellation");
            assert_eq!(remaining.is_none(), allowed, "{id}");
            assert!(
                SqlRuntime::fetch_optional(
                    store.datastore.read_exec(),
                    "SELECT id FROM users WHERE id = {}",
                    &[SqlArg::Text(id.into())],
                )
                .await
                .expect("read preserved user")
                .is_some(),
                "{id}: user row must survive"
            );
            if other_status.is_some() {
                assert!(
                    SqlRuntime::fetch_optional(
                        store.datastore.read_exec(),
                        "SELECT id FROM user_external_accounts WHERE id = {}",
                        &[SqlArg::Text(format!("{id}_other"))],
                    )
                    .await
                    .expect("read preserved alternative account")
                    .is_some(),
                    "{id}: sibling account must survive"
                );
            }
        }
    }

    #[tokio::test]
    async fn sqlite_pending_invite_cancellation_preserves_active_login_guard() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("create SQLite cancellation fixture");
        assert_external_account_cancellation_guards(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(Mutex::new(())),
        })
        .await;
    }

    #[tokio::test]
    async fn postgres_pending_invite_cancellation_preserves_active_login_guard_from_env() {
        let Some(database_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL cancellation parity test; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return;
        };
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_url)
            .await
            .expect("create PostgreSQL cancellation fixture");
        assert_external_account_cancellation_guards(StoreDatastore::Postgres { pool }).await;
    }

    #[tokio::test]
    async fn emby_pending_invite_provider_round_trips_through_repository() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("emby_invited_user"), Default::default())
            .await
            .expect("create invited user");
        let expected = test_account(
            "emby-invite",
            "emby_invited_user",
            ExternalAccountProvider::Emby,
            "emby-main",
            "emby-local-user-id",
        );

        let stored = UserExternalAccountRepository::create(&store, expected.clone())
            .await
            .expect("persist Emby pending invite");

        assert_eq!(stored, expected);
        assert_eq!(stored.provider, ExternalAccountProvider::Emby);
        assert_eq!(stored.status, ExternalAccountStatus::PendingClaim);
        assert_eq!(
            stored.external_user_id.as_deref(),
            Some("emby-local-user-id")
        );
    }

    #[tokio::test]
    async fn ui_settings_defaults_upsert_replace_and_cascade() {
        let store = test_store().await;
        let user = UserRepository::create(&store, test_user("ui_user"), Default::default())
            .await
            .expect("create user");

        let missing = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load missing UI settings")
            .expect("unsaved settings read as defaults");
        assert_eq!(missing, UiSettings::defaults_for_user(user.id.clone()));
        assert!(!missing.discovery_show_adult.saved_choice());

        let stored = UserUiSettingsRepository::upsert(
            &store,
            &user.id,
            UiSettingsUpdate {
                theme: UiTheme::Dark,
                palette: UiPalette::Papyrus,
                style: UiStyle::Square,
                date_time_format: UiDateTimeFormat::Iso24h,
                highlight_color: Some("#ff3366".to_string()),
                secondary_color: Some("#2277aa".to_string()),
                high_contrast_mode: true,
                reduce_motion: true,
                hide_sponsor_button: true,
                discovery_grid_hide_owned: false,
                discovery_grid_hide_requested: true,
                discovery_hide_watched: false,
                discovery_show_adult: AdultOptIn::from_saved(true),
                restore_last_catalog_filters: false,
                density: UiDensity::Compact,
                sidebar_mode: UiSidebarMode::Collapsed,
                default_landing_view: UiDefaultLandingView::Calendar,
                hidden_facets: vec![UiSettingsFacet::Anime],
                language: Some(Some("fra".to_string())),
                table_columns: Some(vec![
                    UiTableColumnSetting {
                        device_class: UiDeviceClass::Desktop,
                        facet: UiSettingsFacet::Movies,
                        table_view_mode: UiTableViewMode::Compact,
                        column_id: "name".to_string(),
                        column_order: 0,
                        visible: true,
                    },
                    UiTableColumnSetting {
                        device_class: UiDeviceClass::Mobile,
                        facet: UiSettingsFacet::Series,
                        table_view_mode: UiTableViewMode::PosterTable,
                        column_id: "episodes".to_string(),
                        column_order: 1,
                        visible: false,
                    },
                ]),
            },
        )
        .await
        .expect("upsert UI settings");
        assert_eq!(stored.user_id, user.id);
        assert_eq!(stored.theme, UiTheme::Dark);
        assert_eq!(stored.palette, UiPalette::Papyrus);
        assert_eq!(stored.style, UiStyle::Square);
        assert_eq!(stored.date_time_format, UiDateTimeFormat::Iso24h);
        assert!(stored.hide_sponsor_button);
        assert!(!stored.discovery_grid_hide_owned);
        assert!(stored.discovery_grid_hide_requested);
        assert!(!stored.discovery_hide_watched);
        assert!(stored.discovery_show_adult.saved_choice());
        assert!(!stored.restore_last_catalog_filters);
        assert_eq!(stored.hidden_facets, vec![UiSettingsFacet::Anime]);
        assert_eq!(stored.table_columns.len(), 2);
        assert_eq!(stored.table_columns[0].column_id, "name");
        assert_eq!(stored.table_columns[1].column_id, "episodes");
        assert_eq!(stored.table_columns[1].device_class, UiDeviceClass::Mobile);
        assert_eq!(stored.language.as_deref(), Some("fra"));

        let replaced = UserUiSettingsRepository::upsert(
            &store,
            &user.id,
            UiSettingsUpdate {
                theme: UiTheme::System,
                palette: UiPalette::Classic,
                style: UiStyle::Standard,
                date_time_format: UiDateTimeFormat::Locale,
                highlight_color: None,
                secondary_color: None,
                high_contrast_mode: false,
                reduce_motion: false,
                hide_sponsor_button: false,
                discovery_grid_hide_owned: true,
                discovery_grid_hide_requested: false,
                discovery_hide_watched: true,
                discovery_show_adult: AdultOptIn::from_saved(false),
                restore_last_catalog_filters: true,
                density: UiDensity::Comfortable,
                sidebar_mode: UiSidebarMode::Expanded,
                default_landing_view: UiDefaultLandingView::Movies,
                hidden_facets: Vec::new(),
                language: None,
                table_columns: Some(vec![UiTableColumnSetting {
                    device_class: UiDeviceClass::Desktop,
                    facet: UiSettingsFacet::Anime,
                    table_view_mode: UiTableViewMode::Compact,
                    column_id: "status".to_string(),
                    column_order: 0,
                    visible: true,
                }]),
            },
        )
        .await
        .expect("replace UI settings");
        assert_eq!(replaced.theme, UiTheme::System);
        assert_eq!(replaced.date_time_format, UiDateTimeFormat::Locale);
        assert!(!replaced.hide_sponsor_button);
        assert!(replaced.restore_last_catalog_filters);
        assert_eq!(replaced.table_columns.len(), 1);
        assert_eq!(replaced.table_columns[0].facet, UiSettingsFacet::Anime);
        assert_eq!(replaced.table_columns[0].column_id, "status");
        // An update that leaves the language alone keeps the saved one.
        assert_eq!(replaced.language.as_deref(), Some("fra"));

        UserRepository::delete(&store, &user.id)
            .await
            .expect("delete user");
        let after_delete = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load UI settings after cascade");
        assert!(after_delete.is_none());
    }

    fn catalog_column(
        device_class: UiDeviceClass,
        facet: UiSettingsFacet,
        column_id: &str,
        visible: bool,
    ) -> UiTableColumnSetting {
        UiTableColumnSetting {
            device_class,
            facet,
            table_view_mode: UiTableViewMode::Compact,
            column_id: column_id.to_string(),
            column_order: 0,
            visible,
        }
    }

    async fn count_user_rows(store: &UserStore, table: &str, user_id: &str) -> i64 {
        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            panic!("expected SQLite test store");
        };
        let sql = match table {
            "user_ui_settings" => "SELECT COUNT(*) FROM user_ui_settings WHERE user_id = ?",
            "user_ui_table_columns" => {
                "SELECT COUNT(*) FROM user_ui_table_columns WHERE user_id = ?"
            }
            "user_ui_catalog_views" => {
                "SELECT COUNT(*) FROM user_ui_catalog_views WHERE user_id = ?"
            }
            "user_ui_dashboard_layouts" => {
                "SELECT COUNT(*) FROM user_ui_dashboard_layouts WHERE user_id = ?"
            }
            "user_ui_dashboard_layout_items" => {
                "SELECT COUNT(*) FROM user_ui_dashboard_layout_items WHERE user_id = ?"
            }
            "user_ui_tours" => "SELECT COUNT(*) FROM user_ui_tours WHERE user_id = ?",
            "user_saved_filters" => "SELECT COUNT(*) FROM user_saved_filters WHERE user_id = ?",
            "user_saved_filter_defaults" => {
                "SELECT COUNT(*) FROM user_saved_filter_defaults WHERE user_id = ?"
            }
            other => panic!("unexpected table {other}"),
        };
        sqlx::query_scalar(sql)
            .bind(user_id)
            .fetch_one(pool)
            .await
            .expect("count user rows")
    }

    fn dashboard_item(panel_id: &str, x: i32, y: i32) -> UiDashboardLayoutItem {
        UiDashboardLayoutItem {
            panel_id: panel_id.to_string(),
            x,
            y,
            w: 2,
            h: 3,
            settings: None,
        }
    }

    async fn has_ui_settings_row(store: &UserStore, user_id: &str) -> bool {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT user_id FROM user_ui_settings WHERE user_id = {}",
            &[SqlArg::Text(user_id.to_string())],
        )
        .await
        .expect("query settings row")
        .is_some()
    }

    #[tokio::test]
    async fn layout_and_catalog_saves_never_write_general_preferences() {
        let store = test_store().await;
        let user = UserRepository::create(&store, test_user("isolation_user"), Default::default())
            .await
            .expect("create user");
        let defaults = UiSettings::defaults_for_user(user.id.clone());

        let layout = UiDashboardLayout {
            breakpoint: UiDashboardBreakpoint::Lg,
            columns: 12,
            items: vec![dashboard_item("panel-one", 0, 0)],
        };
        let saved =
            UserUiSettingsRepository::set_dashboard_layout(&store, &user.id, layout.clone())
                .await
                .expect("save layout");
        assert_eq!(saved.hide_sponsor_button, defaults.hide_sponsor_button);
        assert_eq!(saved.theme, defaults.theme);
        assert_eq!(saved.dashboard_layouts, vec![layout.clone()]);

        let viewed = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Movies,
                view_mode: Some(UiCatalogViewMode::PosterTable),
                columns: None,
                sort: None,
            },
        )
        .await
        .expect("save catalog view");
        assert_eq!(viewed.hide_sponsor_button, defaults.hide_sponsor_button);

        let reset = UserUiSettingsRepository::reset_dashboard_layouts(&store, &user.id, None)
            .await
            .expect("reset layouts")
            .expect("settings after reset");
        assert_eq!(reset.hide_sponsor_button, defaults.hide_sponsor_button);
        assert!(!has_ui_settings_row(&store, &user.id).await);

        let loaded = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load settings")
            .expect("settings without a row");
        assert_eq!(loaded.hide_sponsor_button, defaults.hide_sponsor_button);
        assert_eq!(loaded.catalog_views.len(), 1);

        // A stored choice survives saves on the other surfaces untouched.
        let update = UiSettingsUpdate {
            theme: loaded.theme,
            palette: loaded.palette,
            style: loaded.style,
            date_time_format: loaded.date_time_format,
            highlight_color: None,
            secondary_color: None,
            high_contrast_mode: false,
            reduce_motion: false,
            hide_sponsor_button: true,
            discovery_grid_hide_owned: true,
            discovery_grid_hide_requested: false,
            discovery_hide_watched: true,
            discovery_show_adult: AdultOptIn::from_saved(false),
            restore_last_catalog_filters: true,
            density: loaded.density,
            sidebar_mode: loaded.sidebar_mode,
            default_landing_view: loaded.default_landing_view,
            hidden_facets: loaded.hidden_facets.clone(),
            language: None,
            table_columns: None,
        };
        UserUiSettingsRepository::upsert(&store, &user.id, update)
            .await
            .expect("hide the sponsor button");
        let saved = UserUiSettingsRepository::set_dashboard_layout(&store, &user.id, layout)
            .await
            .expect("save layout again");
        assert!(saved.hide_sponsor_button);
    }

    fn saved_filter_draft(
        scope: SavedFilterScope,
        name: &str,
        is_default: bool,
    ) -> SavedFilterDraft {
        SavedFilterDraft {
            scope,
            name: name.to_string(),
            conditions: serde_json::json!({ "tags": ["alpha"] }),
            view: None,
            is_default,
        }
    }

    #[test]
    fn saved_filter_unique_violations_refuse_by_index() {
        use scryer_application::RepositoryErrorKind;
        let refusal = |kind| {
            saved_filter_write_refusal(AppError::repository_failure(kind, "driver"))
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse)
        };
        assert_eq!(
            refusal(RepositoryErrorKind::UniqueViolation),
            Some(scryer_application::SettingsReason::SavedFilterNameTaken)
        );
        assert_eq!(refusal(RepositoryErrorKind::Other), None);
    }

    #[tokio::test]
    async fn saved_filters_stay_private_keep_one_default_and_cascade() {
        let store = test_store().await;
        let user_a = test_user("filter_a");
        let user_b = test_user("filter_b");
        UserRepository::create(&store, user_a.clone(), Default::default())
            .await
            .expect("create user a");
        UserRepository::create(&store, user_b.clone(), Default::default())
            .await
            .expect("create user b");

        let movies = SavedFilterScope::Movies;
        let first = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(movies, "Zulu picks", true),
        )
        .await
        .expect("create first");
        let second = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            SavedFilterDraft {
                view: Some(serde_json::json!({ "sortKey": "year" })),
                ..saved_filter_draft(movies, "alpha night", true)
            },
        )
        .await
        .expect("create second");
        UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(SavedFilterScope::Series, "Zulu picks", true),
        )
        .await
        .expect("same name in another scope");
        UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(SavedFilterScope::Discover, "Zulu picks", true),
        )
        .await
        .expect("same name on Discover");
        let discover = UserUiSettingsRepository::list_saved_filters(
            &store,
            &user_a.id,
            Some(SavedFilterScope::Discover),
        )
        .await
        .expect("list discover");
        assert_eq!(discover.len(), 1);
        assert_eq!(discover[0].scope, SavedFilterScope::Discover);
        assert_eq!(discover[0].default_for, [SavedFilterScope::Discover]);
        UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            SavedFilterDraft {
                view: Some(serde_json::json!({ "sort": { "key": "SIZE" } })),
                ..saved_filter_draft(SavedFilterScope::MovieFiles, "Zulu picks", true)
            },
        )
        .await
        .expect("same name on Files");
        let files_taken = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(SavedFilterScope::MovieFiles, " zulu PICKS", false),
        )
        .await
        .expect_err("duplicate name on Files");
        assert_eq!(
            files_taken
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse),
            Some(scryer_application::SettingsReason::SavedFilterNameTaken)
        );
        let files_second = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(SavedFilterScope::MovieFiles, "Yankee picks", true),
        )
        .await
        .expect("second filter on Files");
        let files = UserUiSettingsRepository::list_saved_filters(
            &store,
            &user_a.id,
            Some(SavedFilterScope::MovieFiles),
        )
        .await
        .expect("list files");
        let summary: Vec<_> = files
            .iter()
            .map(|filter| {
                (
                    filter.name.as_str(),
                    filter.scope,
                    filter.default_for.clone(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                (
                    "Yankee picks",
                    SavedFilterScope::MovieFiles,
                    vec![SavedFilterScope::MovieFiles]
                ),
                ("Zulu picks", SavedFilterScope::MovieFiles, Vec::new()),
            ]
        );
        let series_files = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(SavedFilterScope::SeriesFiles, "Yankee picks", true),
        )
        .await
        .expect("same name on another Files page");
        assert_eq!(series_files.default_for, [SavedFilterScope::SeriesFiles]);
        let movie_files = UserUiSettingsRepository::list_saved_filters(
            &store,
            &user_a.id,
            Some(SavedFilterScope::MovieFiles),
        )
        .await
        .expect("list the first Files page again");
        assert_eq!(
            movie_files[0].default_for,
            [SavedFilterScope::MovieFiles],
            "a default on one Files page leaves another's alone"
        );
        assert_eq!(
            files[1].view,
            Some(serde_json::json!({ "sort": { "key": "SIZE" } }))
        );
        assert!(
            UserUiSettingsRepository::delete_saved_filter(&store, &user_a.id, &files_second.id)
                .await
                .expect("delete on Files")
        );
        UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_b.id,
            saved_filter_draft(movies, "Zulu picks", false),
        )
        .await
        .expect("same name for another user");

        // Names compare without case or surrounding space within one scope.
        let taken = UserUiSettingsRepository::create_saved_filter(
            &store,
            &user_a.id,
            saved_filter_draft(movies, "ZULU PICKS", false),
        )
        .await
        .expect_err("duplicate name");
        assert_eq!(
            taken
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse),
            Some(scryer_application::SettingsReason::SavedFilterNameTaken)
        );

        // Ordered by name; the newer default replaced the older one.
        let listed = UserUiSettingsRepository::list_saved_filters(&store, &user_a.id, Some(movies))
            .await
            .expect("list");
        let summary: Vec<_> = listed
            .iter()
            .map(|filter| (filter.name.as_str(), filter.default_for.clone()))
            .collect();
        assert_eq!(
            summary,
            [("alpha night", vec![movies]), ("Zulu picks", Vec::new())]
        );
        assert_eq!(
            listed[0].view,
            Some(serde_json::json!({ "sortKey": "year" }))
        );
        assert_eq!(
            listed[1].conditions,
            serde_json::json!({ "tags": ["alpha"] })
        );
        assert_eq!(
            UserUiSettingsRepository::count_saved_filters(&store, &user_a.id, movies)
                .await
                .expect("count"),
            2
        );

        assert!(
            UserUiSettingsRepository::set_default_saved_filter(
                &store,
                &user_a.id,
                movies,
                Some(&first.id)
            )
            .await
            .expect("set default")
        );
        let listed = UserUiSettingsRepository::list_saved_filters(&store, &user_a.id, Some(movies))
            .await
            .expect("list after default");
        assert_eq!(
            listed
                .iter()
                .filter(|filter| filter.default_for.contains(&movies))
                .count(),
            1
        );
        assert!(
            listed
                .iter()
                .any(|filter| filter.id == first.id && filter.default_for == [movies])
        );

        // A filter saved on one page can be the default of another, and the
        // full list holds every page's filters.
        assert!(
            UserUiSettingsRepository::set_default_saved_filter(
                &store,
                &user_a.id,
                SavedFilterScope::Wanted,
                Some(&first.id)
            )
            .await
            .expect("default on another page")
        );
        let everything = UserUiSettingsRepository::list_saved_filters(&store, &user_a.id, None)
            .await
            .expect("list every page");
        assert_eq!(everything.len(), 6);
        assert_eq!(
            everything
                .iter()
                .find(|filter| filter.id == first.id)
                .map(|filter| filter.default_for.clone()),
            Some(vec![movies, SavedFilterScope::Wanted])
        );

        // Another user's filter, or one from another scope, cannot be touched.
        let other_listed =
            UserUiSettingsRepository::list_saved_filters(&store, &user_b.id, Some(movies))
                .await
                .expect("list other");
        assert!(
            !UserUiSettingsRepository::set_default_saved_filter(
                &store,
                &user_a.id,
                movies,
                Some(&other_listed[0].id)
            )
            .await
            .expect("foreign default")
        );
        assert!(
            UserUiSettingsRepository::update_saved_filter(
                &store,
                &user_a.id,
                &other_listed[0].id,
                SavedFilterUpdate::default()
            )
            .await
            .expect("foreign update")
            .is_none()
        );
        assert!(
            !UserUiSettingsRepository::delete_saved_filter(&store, &user_a.id, &other_listed[0].id)
                .await
                .expect("foreign delete")
        );

        // Renaming onto a taken name is refused; clearing a view keeps the rest.
        let rename = UserUiSettingsRepository::update_saved_filter(
            &store,
            &user_a.id,
            &second.id,
            SavedFilterUpdate {
                name: Some("zulu picks".to_string()),
                ..SavedFilterUpdate::default()
            },
        )
        .await
        .expect_err("rename onto a taken name");
        assert_eq!(
            rename
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse),
            Some(scryer_application::SettingsReason::SavedFilterNameTaken)
        );
        let updated = UserUiSettingsRepository::update_saved_filter(
            &store,
            &user_a.id,
            &second.id,
            SavedFilterUpdate {
                name: Some("Bravo night".to_string()),
                conditions: None,
                view: Some(None),
            },
        )
        .await
        .expect("update")
        .expect("filter exists");
        assert_eq!(updated.name, "Bravo night");
        assert_eq!(updated.view, None);
        assert_eq!(updated.conditions, serde_json::json!({ "tags": ["alpha"] }));

        assert!(
            UserUiSettingsRepository::set_default_saved_filter(&store, &user_a.id, movies, None)
                .await
                .expect("clear default")
        );
        assert!(
            UserUiSettingsRepository::list_saved_filters(&store, &user_a.id, Some(movies))
                .await
                .expect("list after clear")
                .iter()
                .all(|filter| !filter.default_for.contains(&movies))
        );

        assert!(
            UserUiSettingsRepository::delete_saved_filter(&store, &user_a.id, &first.id)
                .await
                .expect("delete")
        );
        // Deleting a filter takes its defaults with it.
        assert_eq!(
            count_user_rows(&store, "user_saved_filter_defaults", &user_a.id).await,
            3,
            "the series, Discover and series Files defaults remain"
        );
        // The renamed movies filter and the series, Discover and both Files
        // pages' ones remain.
        assert_eq!(
            count_user_rows(&store, "user_saved_filters", &user_a.id).await,
            5
        );

        UserRepository::delete(&store, &user_a.id)
            .await
            .expect("delete user");
        assert_eq!(
            count_user_rows(&store, "user_saved_filters", &user_a.id).await,
            0
        );
        assert_eq!(
            count_user_rows(&store, "user_saved_filters", &user_b.id).await,
            1
        );
    }

    #[tokio::test]
    async fn ui_tours_record_in_one_write_take_the_latest_outcome_and_cascade() {
        let store = test_store().await;
        let user_a = test_user("tourist_a");
        let user_b = test_user("tourist_b");
        UserRepository::create(&store, user_a.clone(), Default::default())
            .await
            .expect("create user a");
        UserRepository::create(&store, user_b.clone(), Default::default())
            .await
            .expect("create user b");

        let fresh = UserUiSettingsRepository::get_by_user_id(&store, &user_a.id)
            .await
            .expect("load settings")
            .expect("user exists");
        assert!(fresh.tours.is_empty(), "no tour has been shown yet");

        let recorded = UserUiSettingsRepository::record_tours(
            &store,
            &user_a.id,
            &["onboarding".to_string(), "release-0.23.0".to_string()],
            UiTourOutcome::Skipped,
        )
        .await
        .expect("record tours");
        let outcomes: Vec<_> = recorded
            .tours
            .iter()
            .map(|tour| (tour.tour_id.as_str(), tour.outcome))
            .collect();
        assert_eq!(
            outcomes,
            [
                ("onboarding", UiTourOutcome::Skipped),
                ("release-0.23.0", UiTourOutcome::Skipped),
            ]
        );

        // Recording a tour again keeps one row and takes the new outcome.
        let replayed = UserUiSettingsRepository::record_tours(
            &store,
            &user_a.id,
            &["onboarding".to_string()],
            UiTourOutcome::Completed,
        )
        .await
        .expect("record onboarding again");
        assert_eq!(replayed.tours.len(), 2);
        assert_eq!(replayed.tours[0].tour_id, "onboarding");
        assert_eq!(replayed.tours[0].outcome, UiTourOutcome::Completed);
        assert_eq!(
            UserUiSettingsRepository::get_by_user_id(&store, &user_a.id)
                .await
                .expect("reload")
                .expect("user exists")
                .tours,
            replayed.tours
        );

        // Nothing leaks to the other user.
        let other = UserUiSettingsRepository::get_by_user_id(&store, &user_b.id)
            .await
            .expect("load other user")
            .expect("other user exists");
        assert!(other.tours.is_empty());

        UserRepository::delete(&store, &user_a.id)
            .await
            .expect("delete user");
        assert_eq!(
            count_user_rows(&store, "user_ui_tours", &user_a.id).await,
            0
        );
    }

    #[tokio::test]
    async fn dashboard_layouts_replace_reset_and_cascade_with_the_user() {
        let store = test_store().await;
        let user = UserRepository::create(&store, test_user("dashboard_user"), Default::default())
            .await
            .expect("create user");

        let saved = UserUiSettingsRepository::set_dashboard_layout(
            &store,
            &user.id,
            UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Lg,
                columns: 12,
                items: vec![
                    dashboard_item("panel-two", 4, 0),
                    dashboard_item("panel-one", 0, 0),
                ],
            },
        )
        .await
        .expect("save lg layout");
        // A layout save leaves the general preferences at their defaults.
        assert_eq!(saved.theme, UiTheme::default());
        assert_eq!(
            saved.dashboard_layouts,
            vec![UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Lg,
                columns: 12,
                items: vec![
                    dashboard_item("panel-one", 0, 0),
                    dashboard_item("panel-two", 4, 0),
                ],
            }]
        );

        // An empty layout is kept as a row of its own.
        let emptied = UserUiSettingsRepository::set_dashboard_layout(
            &store,
            &user.id,
            UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Xs,
                columns: 2,
                items: Vec::new(),
            },
        )
        .await
        .expect("save empty xs layout");
        assert_eq!(emptied.dashboard_layouts.len(), 2);
        assert_eq!(
            emptied.dashboard_layouts[1],
            UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Xs,
                columns: 2,
                items: Vec::new(),
            }
        );

        let reset = UserUiSettingsRepository::reset_dashboard_layouts(
            &store,
            &user.id,
            Some(UiDashboardBreakpoint::Lg),
        )
        .await
        .expect("reset lg")
        .expect("settings exist");
        assert_eq!(
            reset
                .dashboard_layouts
                .iter()
                .map(|layout| layout.breakpoint)
                .collect::<Vec<_>>(),
            vec![UiDashboardBreakpoint::Xs]
        );
        assert_eq!(
            count_user_rows(&store, "user_ui_dashboard_layout_items", &user.id).await,
            0
        );

        UserUiSettingsRepository::set_dashboard_layout(
            &store,
            &user.id,
            UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Md,
                columns: 8,
                items: vec![dashboard_item("panel-one", 0, 0)],
            },
        )
        .await
        .expect("save md layout");

        // Deleting the user removes its layouts and their panels.
        UserRepository::delete(&store, &user.id)
            .await
            .expect("delete user");
        for table in [
            "user_ui_dashboard_layouts",
            "user_ui_dashboard_layout_items",
        ] {
            assert_eq!(count_user_rows(&store, table, &user.id).await, 0, "{table}");
        }
    }

    #[tokio::test]
    async fn dashboard_panel_settings_round_trip_and_tolerate_rows_without_them() {
        let store = test_store().await;
        let user =
            UserRepository::create(&store, test_user("panel_settings_user"), Default::default())
                .await
                .expect("create user");
        let configured = UiDashboardLayoutItem {
            settings: Some(serde_json::json!({ "actions": ["delete_files"], "name": "Soon" })),
            ..dashboard_item("lifecycle-upcoming--k3x9a2", 0, 0)
        };
        let plain = dashboard_item("panel-one", 4, 0);
        let saved = UserUiSettingsRepository::set_dashboard_layout(
            &store,
            &user.id,
            UiDashboardLayout {
                breakpoint: UiDashboardBreakpoint::Lg,
                columns: 12,
                items: vec![configured.clone(), plain.clone()],
            },
        )
        .await
        .expect("save layout");
        assert_eq!(saved.dashboard_layouts[0].items, vec![configured, plain]);

        // A row whose stored text is not an object reads as a panel without settings.
        SqlRuntime::execute_write(
            &store.datastore,
            "damage_dashboard_panel_settings",
            "UPDATE user_ui_dashboard_layout_items SET settings_json = {} WHERE panel_id = {}",
            vec![
                SqlArg::Text("not json".into()),
                SqlArg::Text("lifecycle-upcoming--k3x9a2".into()),
            ],
        )
        .await
        .expect("damage settings");
        let loaded = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load settings")
            .expect("settings exist");
        assert!(
            loaded.dashboard_layouts[0]
                .items
                .iter()
                .all(|item| item.settings.is_none())
        );
    }

    #[tokio::test]
    async fn catalog_sort_is_kept_with_the_view_mode() {
        let store = test_store().await;
        let user =
            UserRepository::create(&store, test_user("catalog_sort_user"), Default::default())
                .await
                .expect("create user");
        let layout = |view_mode: Option<UiCatalogViewMode>, sort: Option<(&str, SortDirection)>| {
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Series,
                view_mode,
                sort: sort.map(|(key, direction)| UiCatalogSort {
                    key: key.to_string(),
                    direction,
                }),
                columns: None,
            }
        };
        let saved_sort = |settings: &UiSettings| settings.catalog_views[0].sort.clone();

        // A sort alone cannot create a layout.
        let refused = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            layout(None, Some(("size", SortDirection::Desc))),
        )
        .await
        .expect_err("sort without a layout");
        assert_eq!(
            refused
                .validation_reason()
                .and_then(scryer_application::SettingsReason::parse),
            Some(scryer_application::SettingsReason::CatalogViewModeRequired)
        );

        // Saved with the view mode, the sort is returned with it.
        let saved = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            layout(
                Some(UiCatalogViewMode::Poster),
                Some(("size", SortDirection::Desc)),
            ),
        )
        .await
        .expect("save view mode and sort");
        assert_eq!(
            saved.catalog_views,
            vec![UiCatalogViewSetting {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Series,
                view_mode: UiCatalogViewMode::Poster,
                sort: Some(UiCatalogSort {
                    key: "size".to_string(),
                    direction: SortDirection::Desc,
                }),
            }]
        );

        // A view mode saved alone keeps the sort.
        let mode_only = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            layout(Some(UiCatalogViewMode::Compact), None),
        )
        .await
        .expect("save view mode");
        assert_eq!(
            mode_only.catalog_views[0].view_mode,
            UiCatalogViewMode::Compact
        );
        assert_eq!(saved_sort(&mode_only), saved_sort(&saved));

        // A sort saved alone replaces the sort and keeps the view mode.
        let sort_only = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            layout(None, Some(("added", SortDirection::Asc))),
        )
        .await
        .expect("save sort");
        assert_eq!(
            sort_only.catalog_views[0].view_mode,
            UiCatalogViewMode::Compact
        );
        assert_eq!(
            saved_sort(&sort_only),
            Some(UiCatalogSort {
                key: "added".to_string(),
                direction: SortDirection::Asc,
            })
        );
        let loaded = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load settings")
            .expect("settings exist");
        assert_eq!(loaded.catalog_views, sort_only.catalog_views);
    }

    #[tokio::test]
    async fn catalog_graph_view_mode_round_trips() {
        let store = test_store().await;
        let user =
            UserRepository::create(&store, test_user("catalog_graph_user"), Default::default())
                .await
                .expect("create user");

        UserUiSettingsRepository::set_catalog_view(
            &store,
            &user.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Anime,
                view_mode: Some(UiCatalogViewMode::Graph),
                columns: None,
                sort: None,
            },
        )
        .await
        .expect("save graph view mode");

        let loaded = UserUiSettingsRepository::get_by_user_id(&store, &user.id)
            .await
            .expect("load settings")
            .expect("settings exist");
        assert_eq!(
            loaded.catalog_views,
            vec![UiCatalogViewSetting {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Anime,
                view_mode: UiCatalogViewMode::Graph,
                sort: None,
            }]
        );
    }

    #[tokio::test]
    async fn catalog_views_are_kept_per_user_device_class_and_facet() {
        let store = test_store().await;
        let user_a =
            UserRepository::create(&store, test_user("catalog_user_a"), Default::default())
                .await
                .expect("create first user");
        let user_b =
            UserRepository::create(&store, test_user("catalog_user_b"), Default::default())
                .await
                .expect("create second user");

        // A catalog save leaves the general preferences at their defaults.
        let desktop = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user_a.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Movies,
                view_mode: Some(UiCatalogViewMode::PosterTable),
                columns: Some(vec![catalog_column(
                    UiDeviceClass::Desktop,
                    UiSettingsFacet::Movies,
                    "year",
                    true,
                )]),
                sort: None,
            },
        )
        .await
        .expect("save desktop movies view");
        assert_eq!(desktop.theme, UiTheme::default());
        assert_eq!(
            desktop.catalog_views,
            vec![UiCatalogViewSetting {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Movies,
                view_mode: UiCatalogViewMode::PosterTable,
                sort: None,
            }]
        );

        UserUiSettingsRepository::set_catalog_view(
            &store,
            &user_a.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Mobile,
                facet: UiSettingsFacet::Movies,
                view_mode: Some(UiCatalogViewMode::Poster),
                columns: Some(vec![catalog_column(
                    UiDeviceClass::Mobile,
                    UiSettingsFacet::Movies,
                    "size",
                    false,
                )]),
                sort: None,
            },
        )
        .await
        .expect("save mobile movies view");

        // Replacing the desktop columns without a view mode keeps the desktop
        // view mode and leaves the mobile layout untouched.
        let replaced = UserUiSettingsRepository::set_catalog_view(
            &store,
            &user_a.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Desktop,
                facet: UiSettingsFacet::Movies,
                view_mode: None,
                columns: Some(vec![catalog_column(
                    UiDeviceClass::Desktop,
                    UiSettingsFacet::Movies,
                    "runtime",
                    true,
                )]),
                sort: None,
            },
        )
        .await
        .expect("replace desktop movies columns");
        assert_eq!(
            replaced.catalog_views,
            vec![
                UiCatalogViewSetting {
                    device_class: UiDeviceClass::Desktop,
                    facet: UiSettingsFacet::Movies,
                    view_mode: UiCatalogViewMode::PosterTable,
                    sort: None,
                },
                UiCatalogViewSetting {
                    device_class: UiDeviceClass::Mobile,
                    facet: UiSettingsFacet::Movies,
                    view_mode: UiCatalogViewMode::Poster,
                    sort: None,
                },
            ]
        );
        assert_eq!(
            replaced.table_columns,
            vec![
                catalog_column(
                    UiDeviceClass::Desktop,
                    UiSettingsFacet::Movies,
                    "runtime",
                    true
                ),
                catalog_column(
                    UiDeviceClass::Mobile,
                    UiSettingsFacet::Movies,
                    "size",
                    false
                ),
            ]
        );

        // A view-mode-only save keeps the columns; whole-settings saves that
        // omit columns keep them too.
        UserUiSettingsRepository::set_catalog_view(
            &store,
            &user_a.id,
            UiCatalogViewUpdate {
                device_class: UiDeviceClass::Mobile,
                facet: UiSettingsFacet::Movies,
                view_mode: Some(UiCatalogViewMode::Compact),
                columns: None,
                sort: None,
            },
        )
        .await
        .expect("save mobile view mode");
        let current = UserUiSettingsRepository::get_by_user_id(&store, &user_a.id)
            .await
            .expect("load settings")
            .expect("settings exist");
        let mut update = UiSettingsUpdate {
            theme: UiTheme::Light,
            palette: UiPalette::Forest,
            style: UiStyle::Glass,
            date_time_format: current.date_time_format,
            highlight_color: None,
            secondary_color: None,
            high_contrast_mode: false,
            reduce_motion: false,
            hide_sponsor_button: false,
            discovery_grid_hide_owned: true,
            discovery_grid_hide_requested: false,
            discovery_hide_watched: true,
            discovery_show_adult: AdultOptIn::from_saved(false),
            restore_last_catalog_filters: true,
            density: current.density,
            sidebar_mode: current.sidebar_mode,
            default_landing_view: current.default_landing_view,
            hidden_facets: current.hidden_facets.clone(),
            language: None,
            table_columns: None,
        };
        let after_theme = UserUiSettingsRepository::upsert(&store, &user_a.id, update.clone())
            .await
            .expect("save theme");
        assert_eq!(after_theme.theme, UiTheme::Light);
        assert_eq!(after_theme.palette, UiPalette::Forest);
        assert_eq!(after_theme.table_columns, replaced.table_columns);
        assert_eq!(
            after_theme.catalog_views[1].view_mode,
            UiCatalogViewMode::Compact
        );

        // The language is saved on, and cleared from, the user's own row.
        update.language = Some(Some("deu".to_string()));
        let with_language = UserUiSettingsRepository::upsert(&store, &user_a.id, update.clone())
            .await
            .expect("save language");
        assert_eq!(with_language.language.as_deref(), Some("deu"));
        update.language = Some(None);
        let cleared = UserUiSettingsRepository::upsert(&store, &user_a.id, update)
            .await
            .expect("clear language");
        assert_eq!(cleared.language, None);

        // Nothing leaks to the other user.
        let other = UserUiSettingsRepository::get_by_user_id(&store, &user_b.id)
            .await
            .expect("load other user's settings")
            .expect("the other user exists");
        assert_eq!(other, UiSettings::defaults_for_user(user_b.id.clone()));

        // Deleting the user removes every preference row it owned.
        UserRepository::delete(&store, &user_a.id)
            .await
            .expect("delete user");
        for table in [
            "user_ui_settings",
            "user_ui_table_columns",
            "user_ui_catalog_views",
        ] {
            assert_eq!(
                count_user_rows(&store, table, &user_a.id).await,
                0,
                "{table}"
            );
        }
    }

    /// One batched read returns each requested user's accounts exactly as the
    /// per-user read orders them, users in request order, and nothing for
    /// users outside the request.
    #[tokio::test]
    async fn external_accounts_for_several_users_match_the_per_user_reads() {
        let store = test_store().await;
        for user_id in ["emberfall", "cinderwake", "ashgrove", "unrequested"] {
            UserRepository::create(&store, test_user(user_id), Default::default())
                .await
                .expect("create user");
        }
        for (id, user_id, provider, connection_id, external_user_id) in [
            (
                "acct-1",
                "emberfall",
                ExternalAccountProvider::Plex,
                "conn-a",
                "zeta",
            ),
            (
                "acct-2",
                "emberfall",
                ExternalAccountProvider::Jellyfin,
                "conn-a",
                "beta",
            ),
            (
                "acct-3",
                "emberfall",
                ExternalAccountProvider::Plex,
                "conn-b",
                "alpha",
            ),
            (
                "acct-4",
                "cinderwake",
                ExternalAccountProvider::Emby,
                "conn-c",
                "gamma",
            ),
            (
                "acct-5",
                "unrequested",
                ExternalAccountProvider::Plex,
                "conn-d",
                "delta",
            ),
            (
                "acct-6",
                "cinderwake",
                ExternalAccountProvider::Jellyfin,
                "conn-e",
                "omega",
            ),
        ] {
            UserExternalAccountRepository::create(
                &store,
                test_account(id, user_id, provider, connection_id, external_user_id),
            )
            .await
            .expect("create account");
        }

        let requested = [
            "cinderwake".to_string(),
            "ashgrove".to_string(),
            "emberfall".to_string(),
            "missing".to_string(),
        ];
        let mut expected = Vec::new();
        for user_id in &requested {
            expected.extend(
                UserExternalAccountRepository::list_by_user_id(&store, user_id)
                    .await
                    .expect("per-user accounts"),
            );
        }
        let batched = UserExternalAccountRepository::list_by_user_ids(&store, &requested)
            .await
            .expect("batched accounts");
        assert_eq!(batched, expected);
        assert_eq!(
            batched
                .iter()
                .map(|account| account.id.as_str())
                .collect::<Vec<_>>(),
            ["acct-4", "acct-6", "acct-2", "acct-3", "acct-1"]
        );

        // More ids than one statement binds, with the requested users split
        // across statements and one repeated: the answer is the same.
        let mut split_request: Vec<String> =
            Vec::from_fn(1_200, |index| format!("absent-{index:04}"));
        for (offset, user_id) in requested.iter().enumerate() {
            split_request.insert(offset * 400, user_id.clone());
        }
        split_request.push("emberfall".to_string());
        let mut split_expected = Vec::new();
        for user_id in &split_request {
            split_expected.extend(
                UserExternalAccountRepository::list_by_user_id(&store, user_id)
                    .await
                    .expect("per-user accounts"),
            );
        }
        assert_eq!(
            UserExternalAccountRepository::list_by_user_ids(&store, &split_request)
                .await
                .expect("split batched accounts"),
            split_expected
        );
        assert!(
            UserExternalAccountRepository::list_by_user_ids(&store, &[])
                .await
                .expect("empty request")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn external_account_provider_identity_is_unique() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create first user");
        UserRepository::create(&store, test_user("user_b"), Default::default())
            .await
            .expect("create second user");

        UserExternalAccountRepository::create(
            &store,
            test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await
        .expect("create account");

        let duplicate = UserExternalAccountRepository::create(
            &store,
            test_account(
                "account_b",
                "user_b",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await;

        assert!(duplicate.is_err());
    }

    #[tokio::test]
    async fn claim_external_account_provider_identity_returns_the_existing_owner() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create first user");
        UserRepository::create(&store, test_user("user_b"), Default::default())
            .await
            .expect("create second user");

        let created = UserExternalAccountRepository::create_or_get_by_provider_identity(
            &store,
            test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await
        .expect("claim unowned provider identity");
        let existing = UserExternalAccountRepository::create_or_get_by_provider_identity(
            &store,
            test_account(
                "account_b",
                "user_b",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await
        .expect("return the winner instead of surfacing a unique violation");

        assert_eq!(created.id, "account_a");
        assert_eq!(existing.id, "account_a");
        assert_eq!(existing.user_id, "user_a");
    }

    #[tokio::test]
    async fn claim_external_account_rejects_a_different_identity_for_the_same_user_binding() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");

        UserExternalAccountRepository::create_or_get_by_provider_identity(
            &store,
            test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await
        .expect("claim first provider identity");

        let conflict = UserExternalAccountRepository::create_or_get_by_provider_identity(
            &store,
            test_account(
                "account_b",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_2",
            ),
        )
        .await;

        assert_matches!(
            conflict,
            Err(AppError::ValidationRefused { reason, .. })
                if reason == crate::error_reasons::ExternalAccountReason::IdentityMismatch.code()
        );
    }

    #[tokio::test]
    async fn claim_external_account_provider_identity_requires_a_nonempty_identity() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");

        for external_user_id in [None, Some(String::new()), Some("   ".to_string())] {
            let mut account = test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            );
            account.external_user_id = external_user_id;
            let result =
                UserExternalAccountRepository::create_or_get_by_provider_identity(&store, account)
                    .await;

            assert_matches!(
                result,
                Err(AppError::ValidationRefused { reason, .. })
                    if reason == crate::error_reasons::ExternalAccountReason::IdentityRequired.code()
            );
        }
    }

    #[tokio::test]
    async fn pending_external_account_username_is_unique_for_connection() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create first user");
        UserRepository::create(&store, test_user("user_b"), Default::default())
            .await
            .expect("create second user");

        let mut first = test_account(
            "account_a",
            "user_a",
            ExternalAccountProvider::Jellyfin,
            "server_1",
            "external_1",
        );
        first.external_user_id = None;
        first.username = "JellyUser".to_string();
        UserExternalAccountRepository::create(&store, first)
            .await
            .expect("create pending account");

        let mut duplicate = test_account(
            "account_b",
            "user_b",
            ExternalAccountProvider::Jellyfin,
            "server_1",
            "external_2",
        );
        duplicate.external_user_id = None;
        duplicate.username = "jellyuser".to_string();
        let duplicate = UserExternalAccountRepository::create(&store, duplicate).await;

        assert!(duplicate.is_err());
    }

    #[tokio::test]
    async fn pending_external_account_can_be_found_by_username() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");

        let mut account = test_account(
            "account_a",
            "user_a",
            ExternalAccountProvider::Jellyfin,
            "server_1",
            "external_1",
        );
        account.external_user_id = None;
        account.username = "JellyUser".to_string();
        UserExternalAccountRepository::create(&store, account)
            .await
            .expect("create pending account");

        let found = UserExternalAccountRepository::get_pending_claim_by_provider_username(
            &store,
            ExternalAccountProvider::Jellyfin,
            "server_1",
            "jellyuser",
        )
        .await
        .expect("lookup pending account")
        .expect("pending account exists");

        assert_eq!(found.id, "account_a");
        assert_eq!(found.external_user_id, None);
    }

    #[tokio::test]
    async fn external_account_user_provider_connection_is_unique() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");

        UserExternalAccountRepository::create(
            &store,
            test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Plex,
                "plex_main",
                "external_1",
            ),
        )
        .await
        .expect("create account");

        let duplicate = UserExternalAccountRepository::create(
            &store,
            test_account(
                "account_b",
                "user_a",
                ExternalAccountProvider::Plex,
                "plex_main",
                "external_2",
            ),
        )
        .await;

        assert!(duplicate.is_err());
    }

    #[tokio::test]
    async fn external_account_status_transition_persists() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");
        let mut new_account = test_account(
            "account_a",
            "user_a",
            ExternalAccountProvider::Jellyfin,
            "server_1",
            "external_1",
        );
        let initial_login_at = Utc::now();
        new_account.status = ExternalAccountStatus::Active;
        new_account.verified_at = Some(initial_login_at);
        new_account.last_login_at = Some(initial_login_at);
        let mut account = UserExternalAccountRepository::create(&store, new_account)
            .await
            .expect("create account");
        assert_eq!(account.last_login_at, Some(initial_login_at));

        let listed = UserExternalAccountRepository::list_by_user_id(&store, "user_a")
            .await
            .expect("list accounts");
        assert_eq!(listed[0].last_login_at, Some(initial_login_at));

        account.status = ExternalAccountStatus::Active;
        let now = Utc::now();
        account.verified_at = Some(now);
        account.last_login_at = Some(now);
        let updated = UserExternalAccountRepository::update(&store, account)
            .await
            .expect("update account");

        assert_eq!(updated.status, ExternalAccountStatus::Active);
        assert!(updated.verified_at.is_some());
        assert!(updated.last_login_at.is_some());
    }

    #[tokio::test]
    async fn deleting_user_cascades_external_accounts() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user");
        UserExternalAccountRepository::create(
            &store,
            test_account(
                "account_a",
                "user_a",
                ExternalAccountProvider::Jellyfin,
                "server_1",
                "external_1",
            ),
        )
        .await
        .expect("create account");

        UserRepository::delete(&store, "user_a")
            .await
            .expect("delete user");

        let remaining = UserExternalAccountRepository::list_by_user_id(&store, "user_a")
            .await
            .expect("list accounts");
        assert!(remaining.is_empty());
    }

    #[tokio::test]
    async fn delete_user_clears_the_monitor_selections_of_their_media_requests() {
        let store = test_store().await;
        UserRepository::create(&store, test_user("user_a"), Default::default())
            .await
            .expect("create user a");
        UserRepository::create(&store, test_user("user_b"), Default::default())
            .await
            .expect("create user b");
        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            panic!("SQLite fixture required")
        };
        sqlx::raw_sql(
            "INSERT INTO media_requests (id, created_by_user_id) VALUES
                 ('request-a1', 'user_a'), ('request-a2', 'user_a'), ('request-b1', 'user_b');
             INSERT INTO monitor_selections (owner_kind, owner_id, entry_kind, entry_key,
                                             created_at, updated_at) VALUES
                 ('media_request', 'request-a1', 'season', '1', 'now', 'now'),
                 ('media_request', 'request-a1', 'season', '2', 'now', 'now'),
                 ('media_request', 'request-a2', 'season', '1', 'now', 'now'),
                 ('media_request', 'request-b1', 'season', '1', 'now', 'now'),
                 ('title', 'request-a1', 'season', '1', 'now', 'now'),
                 ('title', 'title-1', 'season', '1', 'now', 'now');",
        )
        .execute(pool)
        .await
        .expect("seed requests and selections");

        UserRepository::delete(&store, "user_a")
            .await
            .expect("delete user");

        let remaining: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT owner_kind, owner_id, entry_key FROM monitor_selections
              ORDER BY owner_kind, owner_id, entry_key",
        )
        .fetch_all(pool)
        .await
        .expect("list selections");
        assert_eq!(
            remaining,
            vec![
                ("media_request".into(), "request-b1".into(), "1".into()),
                // A title-owned row is never a request's, even when its owner
                // id happens to match one.
                ("title".into(), "request-a1".into(), "1".into()),
                ("title".into(), "title-1".into(), "1".into()),
            ]
        );
        let requests: Vec<String> = sqlx::query_scalar("SELECT id FROM media_requests ORDER BY id")
            .fetch_all(pool)
            .await
            .expect("list requests");
        assert_eq!(requests, vec!["request-b1".to_string()]);
    }
}
