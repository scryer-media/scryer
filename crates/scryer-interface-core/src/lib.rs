use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use graphql_turbo::{Context, Error, ErrorExtensions, Result as GqlResult, value};
use scryer_application::{
    AppError, AppUseCase, BackupRestorePreparedBundle, JwtSessionScope, LoginFailureTimingClass,
    OAuthAuthorizationSource, application_upgrade::InstallationAssessment,
};
use scryer_domain::{AppPermission, Id, LibraryPermission, User};
use tokio::sync::{broadcast, watch};

pub mod loaders;
pub mod refusal;
pub mod toast_history;

use refusal::GraphqlErrorCode;

const AUTHENTICATION_REQUIRED_MESSAGE: &str = "authentication required";
const INTERNAL_SERVER_ERROR_MESSAGE: &str = "Internal server error";
pub const LOGIN_FAILED_MESSAGE: &str = "Sign-in failed. Check your sign-in details and try again.";

/// Opaque handle to a log snapshot provider and subscription source.
/// The `scryer` crate constructs this from its `LogRingBuffer`.
#[derive(Clone)]
pub struct LogBuffer {
    snapshot_fn: Arc<dyn Fn(usize) -> Vec<String> + Send + Sync>,
    subscribe_fn: Arc<dyn Fn() -> broadcast::Receiver<String> + Send + Sync>,
}

impl LogBuffer {
    pub fn new(
        snapshot: impl Fn(usize) -> Vec<String> + Send + Sync + 'static,
        subscribe: impl Fn() -> broadcast::Receiver<String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            snapshot_fn: Arc::new(snapshot),
            subscribe_fn: Arc::new(subscribe),
        }
    }

    pub fn snapshot(&self, limit: usize) -> Vec<String> {
        (self.snapshot_fn)(limit)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        (self.subscribe_fn)()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthRuntimeStateSnapshot {
    pub form_login_enabled: bool,
    pub skip_login_for_local_ips: bool,
    pub effective_form_login_enabled: bool,
    pub webauthn_configured: bool,
    pub passkey_enabled: bool,
    pub env_override_active: bool,
    pub env_override_description: Option<String>,
    pub epoch: u64,
}

#[derive(Clone)]
pub struct AuthRuntimeStateHandle {
    pub initial_authentication: Arc<scryer_application::initial_auth::SetupChallenge>,
    // Outer None means unread; inner None identifies an existing installation.
    initial_authentication_cache:
        Arc<RwLock<Option<Option<scryer_application::initial_auth::SetupState>>>>,
    snapshot: Arc<RwLock<AuthRuntimeStateSnapshot>>,
    epoch_tx: watch::Sender<u64>,
    user_revocations: Arc<Mutex<UserRevocationState>>,
    local_login_bypass_disabled: bool,
    /// An app runs this instance on a phone or TV: other devices get in by
    /// pairing with the code on its screen, not by signing in.
    pairs_devices: bool,
}

/// How many recent per-user revocations are remembered for connections that
/// were still resolving their user when the revocation landed. A connection
/// that began before the oldest remembered one is treated as revoked.
const RECENT_USER_REVOCATIONS: usize = 256;

/// Per-user counterpart of the auth epoch: revoking one user ends only that
/// user's live connections. A user has a channel only while one of their
/// connections holds a receiver; channels nobody holds are dropped whenever a
/// connection subscribes or a user is revoked, so the map never outgrows the
/// set of users with a live connection. `recent` is a fixed-size ring.
#[derive(Default)]
struct UserRevocationState {
    /// Bumped once per revocation; a connection notes it before it resolves
    /// its user.
    sequence: u64,
    /// Each live user's channel carries the sequence of their last revocation.
    users: HashMap<String, watch::Sender<u64>>,
    recent: VecDeque<(String, u64)>,
}

impl UserRevocationState {
    fn prune_unwatched(&mut self) {
        self.users.retain(|_, sender| sender.receiver_count() > 0);
    }
}

/// Where the revocation sequence stood when a connection started resolving its
/// user. Taken before the user's permissions are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserRevocationMark(u64);

/// Tells one connection whether its user has been revoked since it started.
/// Waiting on it does no polling.
#[derive(Clone)]
pub struct UserRevocationWatch {
    receiver: watch::Receiver<u64>,
    since: u64,
    revoked_before_watch: bool,
}

impl UserRevocationWatch {
    pub fn is_revoked(&self) -> bool {
        self.revoked_before_watch || *self.receiver.borrow() > self.since
    }

    /// Resolves once the user is revoked. Never resolves if the channel is gone.
    pub async fn until_revoked(mut self) {
        if self.revoked_before_watch {
            return;
        }
        let since = self.since;
        if self
            .receiver
            .wait_for(|revoked_at| *revoked_at > since)
            .await
            .is_err()
        {
            std::future::pending::<()>().await;
        }
    }
}

/// Attached to a WebSocket connection's data once its user is known.
#[derive(Clone)]
pub struct ConnectionUserRevocation(pub UserRevocationWatch);

impl scryer_application::ConnectionRevoker for AuthRuntimeStateHandle {
    fn revoke_user_connections(&self, user_id: &str) {
        AuthRuntimeStateHandle::revoke_user_connections(self, user_id);
    }
}

impl AuthRuntimeStateHandle {
    pub fn new(snapshot: AuthRuntimeStateSnapshot) -> Self {
        Self::with_local_login_bypass_policy(snapshot, false)
    }

    pub fn with_local_login_bypass_policy(
        mut snapshot: AuthRuntimeStateSnapshot,
        local_login_bypass_disabled: bool,
    ) -> Self {
        snapshot.skip_login_for_local_ips &= !local_login_bypass_disabled;
        let (epoch_tx, _) = watch::channel(snapshot.epoch);
        Self {
            snapshot: Arc::new(RwLock::new(snapshot)),
            initial_authentication: Arc::new(Default::default()),
            initial_authentication_cache: Arc::new(RwLock::new(None)),
            epoch_tx,
            user_revocations: Arc::new(Mutex::new(UserRevocationState::default())),
            local_login_bypass_disabled,
            pairs_devices: false,
        }
    }

    /// Marks an instance that an app runs on a phone or TV.
    pub fn with_device_pairing(mut self, pairs_devices: bool) -> Self {
        self.pairs_devices = pairs_devices;
        self
    }

    /// Whether other devices get in by pairing with a code.
    pub fn pairs_devices(&self) -> bool {
        self.pairs_devices
    }

    pub async fn initial_authentication_state(
        &self,
        app: &AppUseCase,
    ) -> scryer_application::AppResult<Option<scryer_application::initial_auth::SetupState>> {
        use scryer_application::initial_auth::SetupState;
        if app.restore_coordinator().blocks_application() {
            // Restore can replace this state. Never carry the destination's
            // terminal decision into the restored database or a failed restore.
            *self
                .initial_authentication_cache
                .write()
                .expect("initial auth cache lock poisoned") = None;
        } else if let Some(state) = self
            .initial_authentication_cache
            .read()
            .expect("initial auth cache lock poisoned")
            .clone()
        {
            return Ok(state);
        }
        let setup = app.initial_authentication_state().await?;
        // Publish the saved security policy before caching completed admission.
        if matches!(setup, Some(SetupState::Complete)) && self.initial_authentication.is_available()
        {
            let settings = app.refresh_initial_authentication_settings().await?;
            self.apply_saved_security_settings(
                settings.form_login_enabled,
                settings.skip_login_for_local_ips,
            );
            self.initial_authentication.consume();
        }
        if !setup.as_ref().is_some_and(SetupState::is_pending)
            && !app.restore_coordinator().blocks_application()
        {
            *self
                .initial_authentication_cache
                .write()
                .expect("initial auth cache lock poisoned") = Some(setup.clone());
        }
        Ok(setup)
    }

    pub fn snapshot(&self) -> AuthRuntimeStateSnapshot {
        self.snapshot
            .read()
            .expect("auth runtime snapshot lock poisoned")
            .clone()
    }

    pub fn apply_saved_security_settings(
        &self,
        form_login_enabled: bool,
        skip_login_for_local_ips: bool,
    ) -> AuthRuntimeStateSnapshot {
        let mut snapshot = self
            .snapshot
            .write()
            .expect("auth runtime snapshot lock poisoned");
        let previous_policy = (
            snapshot.effective_form_login_enabled,
            snapshot.effective_form_login_enabled && snapshot.skip_login_for_local_ips,
            snapshot.passkey_enabled,
        );
        snapshot.form_login_enabled = form_login_enabled;
        snapshot.skip_login_for_local_ips =
            skip_login_for_local_ips && !self.local_login_bypass_disabled;
        if !snapshot.env_override_active {
            snapshot.effective_form_login_enabled = form_login_enabled;
        }
        snapshot.passkey_enabled =
            snapshot.webauthn_configured && snapshot.effective_form_login_enabled;
        let next_policy = (
            snapshot.effective_form_login_enabled,
            snapshot.effective_form_login_enabled && snapshot.skip_login_for_local_ips,
            snapshot.passkey_enabled,
        );
        if next_policy != previous_policy {
            snapshot.epoch += 1;
        }
        // Stored even when no connection is listening, and under the
        // snapshot lock, so a later connection never reads an epoch the
        // watch has not reached.
        self.epoch_tx.send_replace(snapshot.epoch);
        snapshot.clone()
    }

    pub fn subscribe_epoch(&self) -> watch::Receiver<u64> {
        self.epoch_tx.subscribe()
    }

    pub fn invalidate_connections(&self) -> u64 {
        let mut snapshot = self
            .snapshot
            .write()
            .expect("auth runtime snapshot lock poisoned");
        snapshot.epoch += 1;
        // See `apply_saved_security_settings`.
        self.epoch_tx.send_replace(snapshot.epoch);
        snapshot.epoch
    }

    pub fn user_revocation_mark(&self) -> UserRevocationMark {
        UserRevocationMark(self.lock_user_revocations().sequence)
    }

    /// Watches `user_id` for revocations after `mark`, including one that
    /// landed between the mark and this call.
    pub fn watch_user_revocation(
        &self,
        user_id: &str,
        mark: UserRevocationMark,
    ) -> UserRevocationWatch {
        let mut state = self.lock_user_revocations();
        state.prune_unwatched();
        let revoked_before_watch = state
            .recent
            .front()
            .is_some_and(|(_, oldest)| mark.0 + 1 < *oldest)
            || state
                .recent
                .iter()
                .any(|(revoked, sequence)| *sequence > mark.0 && revoked == user_id);
        let receiver = state
            .users
            .entry(user_id.to_string())
            .or_insert_with(|| watch::channel(0).0)
            .subscribe();
        UserRevocationWatch {
            receiver,
            since: mark.0,
            revoked_before_watch,
        }
    }

    /// Ends `user_id`'s live connections and subscription streams; other
    /// users' connections are untouched. Call it after the change is stored,
    /// so the client's reconnect reads the new state.
    pub fn revoke_user_connections(&self, user_id: &str) {
        let mut state = self.lock_user_revocations();
        state.sequence += 1;
        let sequence = state.sequence;
        if state.recent.len() == RECENT_USER_REVOCATIONS {
            state.recent.pop_front();
        }
        state.recent.push_back((user_id.to_string(), sequence));
        if let Some(sender) = state.users.get(user_id) {
            sender.send_replace(sequence);
        }
        state.prune_unwatched();
    }

    fn lock_user_revocations(&self) -> std::sync::MutexGuard<'_, UserRevocationState> {
        self.user_revocations
            .lock()
            .expect("user revocation lock poisoned")
    }
}

#[derive(Clone, Copy)]
pub struct ConnectionAuthEpoch(pub u64);

/// Attached to every HTTP GraphQL request with its resolved client address.
/// This identifies the transport; callers must still verify setup state and proof.
#[derive(Clone, Copy)]
pub struct InitialAuthenticationRequest {
    /// Client address resolved through the configured rate-limit proxy trust policy.
    pub client_ip: std::net::IpAddr,
}

#[derive(Clone, Default)]
pub struct MfaVerification {
    pub verified_until: Option<i64>,
    pub step_up_verified_until: Option<i64>,
    pub security_action_verified_until: Option<i64>,
    pub session_scope: JwtSessionScope,
    pub persist_session: bool,
    pub auth_session_version: Option<String>,
    pub password_change_required_after_enrollment: bool,
    pub oauth_authorization_source: OAuthAuthorizationSource,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum LoginAttemptPrincipal {
    Local {
        username: String,
    },
    Jellyfin {
        connection_id: String,
        username: String,
    },
    Emby {
        connection_id: String,
        username: String,
    },
}

impl LoginAttemptPrincipal {
    pub fn local(username: &str) -> Option<Self> {
        let username = username.trim();
        (!username.is_empty()).then(|| Self::Local {
            username: username.to_string(),
        })
    }

    pub fn jellyfin(connection_id: &str, username: &str) -> Option<Self> {
        Self::external(connection_id, username, |connection_id, username| {
            Self::Jellyfin {
                connection_id,
                username,
            }
        })
    }

    pub fn emby(connection_id: &str, username: &str) -> Option<Self> {
        Self::external(connection_id, username, |connection_id, username| {
            Self::Emby {
                connection_id,
                username,
            }
        })
    }

    fn external(
        connection_id: &str,
        username: &str,
        build: impl FnOnce(String, String) -> Self,
    ) -> Option<Self> {
        let connection_id = connection_id.trim();
        let username = username.trim();
        (!connection_id.is_empty() && !username.is_empty())
            .then(|| build(connection_id.to_string(), username.to_ascii_lowercase()))
    }
}

type LoginAttemptCheck = dyn Fn(&LoginAttemptPrincipal) -> GqlResult<()> + Send + Sync;
type LoginAttemptOutcome = dyn Fn(&LoginAttemptPrincipal) + Send + Sync;

#[derive(Clone)]
pub struct LoginAttemptLimiter {
    check: Arc<LoginAttemptCheck>,
    record_failure: Arc<LoginAttemptOutcome>,
    clear_success: Arc<LoginAttemptOutcome>,
}

impl LoginAttemptLimiter {
    pub fn new(
        check: impl Fn(&LoginAttemptPrincipal) -> GqlResult<()> + Send + Sync + 'static,
        record_failure: impl Fn(&LoginAttemptPrincipal) + Send + Sync + 'static,
        clear_success: impl Fn(&LoginAttemptPrincipal) + Send + Sync + 'static,
    ) -> Self {
        Self {
            check: Arc::new(check),
            record_failure: Arc::new(record_failure),
            clear_success: Arc::new(clear_success),
        }
    }

    pub fn check(&self, principal: &LoginAttemptPrincipal) -> GqlResult<()> {
        (self.check)(principal)
    }

    pub fn record_failure(&self, principal: &LoginAttemptPrincipal) {
        (self.record_failure)(principal);
    }

    pub fn clear_success(&self, principal: &LoginAttemptPrincipal) {
        (self.clear_success)(principal);
    }
}

#[derive(Clone)]
pub struct ApiContext {
    pub app: AppUseCase,
    pub auth_runtime: AuthRuntimeStateHandle,
    pub restore: Option<RestoreContext>,
    pub application_upgrade_assessment: InstallationAssessment,
}

pub fn login_attempt_limiter_from_ctx<'a>(ctx: &'a Context<'a>) -> Option<&'a LoginAttemptLimiter> {
    ctx.data_opt::<LoginAttemptLimiter>()
}

/// Per-HTTP-request session persistence policy. This is intentionally absent
/// from schema-level contexts, where callers must fail closed.
#[derive(Clone, Copy)]
pub struct RequestSessionPersistence {
    pub default_persist_session: bool,
}

pub fn default_persist_session_from_ctx(ctx: &Context<'_>) -> bool {
    ctx.data_opt::<RequestSessionPersistence>()
        .is_some_and(|policy| policy.default_persist_session)
}

/// Client address of the HTTP request, resolved through the trusted-proxy
/// rules. Absent from schema-level and WebSocket contexts.
#[derive(Clone, Copy)]
pub struct RequestClientIp(pub std::net::IpAddr);

/// The host the HTTP request named, from `Host` or the HTTP/2 authority.
/// Absent from schema-level and WebSocket contexts.
#[derive(Clone)]
pub struct RequestHost(pub Option<String>);

/// Where the HTTP request reached Scryer, when the transport adapter can tell.
/// Absent from schema-level and WebSocket contexts.
#[derive(Clone)]
pub struct RequestReachedAt(pub Option<scryer_application::public_url::RequestAddress>);

/// The single sign-on code binding cookie the HTTP request brought.
/// Absent from schema-level and WebSocket contexts.
#[derive(Clone)]
pub struct RequestOidcCodeBinding(pub Option<String>);

/// What the HTTP request's client says it is, cut to a bounded length.
/// Free text from the client: a label, never a decision. Absent from
/// schema-level and WebSocket contexts.
#[derive(Clone)]
pub struct RequestUserAgent(pub Option<String>);

pub fn request_user_agent_from_ctx(ctx: &Context<'_>) -> Option<String> {
    ctx.data_opt::<RequestUserAgent>()
        .and_then(|user_agent| user_agent.0.clone())
}

pub fn oidc_code_binding_from_ctx(ctx: &Context<'_>) -> Option<String> {
    ctx.data_opt::<RequestOidcCodeBinding>()
        .and_then(|binding| binding.0.clone())
}

/// Scryer's public origin, present only when the browser made this request
/// there, so a cookie set with the answer reaches a callback at that origin.
/// Absent from schema-level and WebSocket contexts.
#[derive(Clone)]
pub struct RequestPublicOrigin(pub Option<String>);

pub fn request_public_origin_from_ctx(ctx: &Context<'_>) -> Option<String> {
    ctx.data_opt::<RequestPublicOrigin>()
        .and_then(|origin| origin.0.clone())
}

/// The cookie that ties a started Weaver connection to the browser that
/// started it. Only the callback receives it; an empty value with no age
/// removes it.
pub fn weaver_link_cookie(base_path: &str, value: &str, max_age: u64, secure: bool) -> String {
    format!(
        "{}={value}; Path={}/auth/weaver; Max-Age={max_age}; HttpOnly; SameSite=Lax{}",
        scryer_application::weaver_link::LINK_COOKIE,
        base_path.trim_end_matches('/'),
        if secure { "; Secure" } else { "" }
    )
}

pub fn request_host_from_ctx(ctx: &Context<'_>) -> Option<String> {
    ctx.data_opt::<RequestHost>()
        .and_then(|host| host.0.clone())
}

pub fn request_address_from_ctx(
    ctx: &Context<'_>,
) -> Option<scryer_application::public_url::RequestAddress> {
    ctx.data_opt::<RequestReachedAt>()
        .and_then(|reached| reached.0.clone())
}

/// Where the callback origins approved for account linking come from.
/// Transport adapters implement it from operator configuration, never from
/// client headers. It is consulted only when a resolver links an account, so
/// ordinary requests pay nothing for it.
pub trait ListAccountLinkOriginSource: Send + Sync {
    fn approved_origins(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = std::sync::Arc<[String]>> + Send + '_>>;
}

/// The account-link origin source for this HTTP request. Absent from
/// schema-level and WebSocket contexts, which therefore approve nothing.
#[derive(Clone, Default)]
pub struct RequestListAccountLinkOrigins(Option<std::sync::Arc<dyn ListAccountLinkOriginSource>>);

impl RequestListAccountLinkOrigins {
    pub fn new(source: std::sync::Arc<dyn ListAccountLinkOriginSource>) -> Self {
        Self(Some(source))
    }

    pub async fn approved_origins(&self) -> std::sync::Arc<[String]> {
        match &self.0 {
            Some(source) => source.approved_origins().await,
            None => std::sync::Arc::from([]),
        }
    }
}

pub async fn list_account_link_origin_from_ctx(
    ctx: &Context<'_>,
    requested: &str,
) -> GqlResult<String> {
    let approved = match ctx.data_opt::<RequestListAccountLinkOrigins>() {
        Some(source) => source.approved_origins().await,
        None => std::sync::Arc::from([]),
    };
    approved
        .iter()
        .find(|origin| origin.as_str() == requested)
        .cloned()
        .ok_or_else(|| {
            coded_gql_error(
                "Account linking is unavailable from this address. When Scryer is reached through a published container port, a reverse proxy, or a hostname, set the public URL in settings or SCRYER_PUBLIC_URL; otherwise open Scryer at localhost or the address it listens on",
                GraphqlErrorCode::ListAccountOriginNotAllowed,
            )
        })
}

pub fn request_client_ip_from_ctx(ctx: &Context<'_>) -> Option<std::net::IpAddr> {
    ctx.data_opt::<RequestClientIp>()
        .map(|client_ip| client_ip.0)
}

pub fn persist_session_or_default(requested: Option<bool>, default: bool) -> bool {
    requested.unwrap_or(default)
}

#[cfg(test)]
mod request_list_account_origin_tests {
    use super::{
        ListAccountLinkOriginSource, RequestListAccountLinkOrigins,
        list_account_link_origin_from_ctx,
    };
    use graphql_turbo::{Context, EmptyMutation, EmptySubscription, Object, Request, Schema};
    use std::sync::Arc;

    struct FixedOrigins(Arc<[String]>);

    impl ListAccountLinkOriginSource for FixedOrigins {
        fn approved_origins(
            &self,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Arc<[String]>> + Send + '_>>
        {
            Box::pin(async move { self.0.clone() })
        }
    }

    struct Query;

    #[Object]
    impl Query {
        async fn approved_origin(
            &self,
            ctx: &Context<'_>,
            origin: String,
        ) -> graphql_turbo::Result<String> {
            list_account_link_origin_from_ctx(ctx, &origin).await
        }
    }

    #[tokio::test]
    async fn account_link_origin_requires_transport_context_and_exact_approved_origin() {
        let schema = Schema::build(Query, EmptyMutation, EmptySubscription)
            .int_width(graphql_turbo::IntWidth::Bits64)
            .finish()
            .expect("the schema is valid");
        let policy = RequestListAccountLinkOrigins::new(Arc::new(FixedOrigins(
            vec!["https://media.home".to_string()].into(),
        )));
        for (requested, context, accepted) in [
            ("https://media.home", None, false),
            (
                "https://media.home",
                Some(RequestListAccountLinkOrigins::default()),
                false,
            ),
            ("https://attacker.invalid", Some(policy.clone()), false),
            (
                "https://media.home.attacker.invalid",
                Some(policy.clone()),
                false,
            ),
            ("http://media.home", Some(policy.clone()), false),
            ("https://media.home", Some(policy), true),
        ] {
            let mut request =
                Request::new(format!("{{ approvedOrigin(origin: \"{requested}\") }}"));
            if let Some(context) = context {
                request = request.data(context);
            }
            let response =
                tokio::time::timeout(std::time::Duration::from_secs(30), schema.execute(request))
                    .await
                    .expect("origin check completes");
            if accepted {
                assert!(response.errors.is_empty());
                assert_eq!(
                    response.data,
                    graphql_turbo::value!({"approvedOrigin": requested})
                );
            } else {
                assert_eq!(response.errors.len(), 1);
                assert_eq!(
                    response.errors[0].sent_code(),
                    Some("LIST_ACCOUNT_ORIGIN_NOT_ALLOWED")
                );
            }
        }
    }
}

#[cfg(test)]
mod request_session_persistence_tests {
    use super::persist_session_or_default;

    #[test]
    fn explicit_preference_overrides_the_request_default() {
        assert!(persist_session_or_default(Some(true), false));
        assert!(!persist_session_or_default(Some(false), true));
    }

    #[test]
    fn omitted_preference_uses_the_request_default() {
        assert!(persist_session_or_default(None, true));
        assert!(!persist_session_or_default(None, false));
    }
}

#[derive(Clone)]
pub struct RestoreRestartHandle {
    schedule_fn: Arc<dyn Fn() + Send + Sync>,
}

pub struct RestoreSqliteDatastoreRequest {
    pub target_db_path: PathBuf,
    pub migration_mode: RestoreMigrationMode,
    pub bundle_path: PathBuf,
    pub passphrase: Option<String>,
}

#[derive(Clone)]
pub struct RestoreDatastoreHandle {
    restore_sqlite_fn: Arc<
        dyn Fn(RestoreSqliteDatastoreRequest) -> Result<BackupRestorePreparedBundle, AppError>
            + Send
            + Sync,
    >,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreDatastoreEngine {
    Sqlite,
    Postgres,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestoreMigrationMode {
    ValidateOnly,
    Apply,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RestoreDatastoreConfig {
    pub engine: RestoreDatastoreEngine,
    pub migration_mode: RestoreMigrationMode,
}

impl RestoreRestartHandle {
    pub fn new(schedule: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            schedule_fn: Arc::new(schedule),
        }
    }

    pub fn schedule_restart(&self) {
        (self.schedule_fn)();
    }
}

impl RestoreDatastoreHandle {
    pub fn new(
        restore_sqlite: impl Fn(
            RestoreSqliteDatastoreRequest,
        ) -> Result<BackupRestorePreparedBundle, AppError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            restore_sqlite_fn: Arc::new(restore_sqlite),
        }
    }

    pub fn unavailable() -> Self {
        Self::new(|_| {
            Err(AppError::validation_refused(
                crate::refusal::InterfaceReason::RestoreUnavailable,
                "restore datastore operations are not configured",
            ))
        })
    }

    pub fn restore_sqlite_bundle_to_path(
        &self,
        request: RestoreSqliteDatastoreRequest,
    ) -> Result<BackupRestorePreparedBundle, AppError> {
        (self.restore_sqlite_fn)(request)
    }
}

#[derive(Clone)]
pub struct RestoreContext {
    pub data_dir: PathBuf,
    pub datastore_config: RestoreDatastoreConfig,
    pub datastore: RestoreDatastoreHandle,
    pub restart: RestoreRestartHandle,
}

pub fn app_from_ctx(ctx: &Context<'_>) -> GqlResult<AppUseCase> {
    Ok(ctx.data_unchecked::<ApiContext>().app.clone())
}

pub fn application_upgrade_assessment_from_ctx(ctx: &Context<'_>) -> InstallationAssessment {
    ctx.data_unchecked::<ApiContext>()
        .application_upgrade_assessment
}

pub fn auth_runtime_from_ctx(ctx: &Context<'_>) -> AuthRuntimeStateHandle {
    ctx.data_unchecked::<ApiContext>().auth_runtime.clone()
}

pub fn restore_context_from_ctx(ctx: &Context<'_>) -> GqlResult<RestoreContext> {
    ctx.data_unchecked::<ApiContext>()
        .restore
        .clone()
        .ok_or_else(|| {
            to_gql_error(AppError::validation_refused(
                crate::refusal::InterfaceReason::RestoreUnavailable,
                "restore is not configured",
            ))
        })
}

pub fn to_gql_error(err: AppError) -> Error {
    match err {
        AppError::Unauthorized(message) => coded_gql_error(
            format!("unauthorized: {message}"),
            GraphqlErrorCode::Unauthorized,
        ),
        AppError::UnauthorizedReason { message, reason } => coded_gql_error(
            format!("unauthorized: {message}"),
            GraphqlErrorCode::Unauthorized,
        )
        .extend_with(|_, extensions| extensions.set("reason", reason)),
        AppError::NotFoundReason { message, reason } => {
            coded_gql_error(format!("not found: {message}"), GraphqlErrorCode::NotFound)
                .extend_with(|_, extensions| extensions.set("reason", reason))
        }
        AppError::ValidationRefusedWithCount {
            message,
            reason,
            current_count,
        } => coded_gql_error(
            format!("validation: {message}"),
            GraphqlErrorCode::ValidationError,
        )
        .extend_with(|_, extensions| {
            extensions.set("reason", reason);
            extensions.set("currentCount", current_count);
        }),
        AppError::Validation(message) => coded_gql_error(
            format!("validation: {message}"),
            GraphqlErrorCode::ValidationError,
        ),
        // Still a validation error to every client that reads `code`. The
        // reason rides beside it for clients that translate the failure
        // instead of showing the sentence.
        AppError::ValidationRefused {
            message,
            reason,
            facts,
            diagnostics,
        } => Error::new(format!("validation: {message}")).extend_with(|_, extensions| {
            extensions.set("code", GraphqlErrorCode::ValidationError.code());
            extensions.set("reason", reason);
            if !diagnostics.is_empty() {
                extensions.set(
                    "diagnostics",
                    diagnostics
                        .iter()
                        .map(|diagnostic| {
                            value!({
                                "code": diagnostic.code,
                                "message": diagnostic.message.clone(),
                                "line": diagnostic.line,
                                "column": diagnostic.column,
                                "path": diagnostic.path.clone(),
                            })
                        })
                        .collect::<Vec<_>>(),
                );
            }
            for fact in &facts {
                match &fact.value {
                    scryer_application::RefusalFactValue::Text(value) => {
                        extensions.set(fact.key, value.as_str());
                    }
                    scryer_application::RefusalFactValue::List(values) => {
                        extensions.set(fact.key, values.clone());
                    }
                }
            }
        }),
        AppError::LocationOperationBusy(message) => {
            coded_gql_error(message, GraphqlErrorCode::LocationOperationBusy)
        }
        // A refused location plan is a validation failure the client acts on:
        // `stale_plan` means re-preview, `blocked_items` means unblock the
        // selection, `insufficient_space` means neither will help and the user
        // has to free room. The reason travels as a code so the client never
        // has to parse the sentence (FR-016, FR-080, FR-081).
        AppError::LocationPlanRefused { message, code } => {
            Error::new(format!("validation: {message}")).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::LocationPlanRefused.code());
                extensions.set("refusalCode", code.as_str());
            })
        }
        // A root-scoped workflow refused the request before planning: the
        // destination is not admissible, the source root cannot be read, or the
        // user asked the wrong half of FR-020's one control. The code is the
        // application's own vocabulary and travels typed, so the client
        // cross-routes between "change root" and "consolidate" without reading
        // a sentence (FR-020 to FR-029).
        AppError::LocationRootRefused { message, code } => {
            Error::new(format!("validation: {message}")).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::LocationRootRefused.code());
                extensions.set("refusalCode", code);
            })
        }
        // A refused public URL change. The reason is a stable code the web
        // client localizes.
        AppError::PublicUrlRejected { message, code } => {
            Error::new(format!("validation: {message}")).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::PublicUrlRejected.code());
                // Spelled like the PublicUrlErrorCodeValue enum, so one client
                // lookup serves both this error and the preview payloads.
                extensions.set("reason", code.as_str().to_ascii_uppercase());
            })
        }
        // The retired direct root write (FR-077). Its own code, so a client can
        // route the user into the move workflow instead of surfacing a generic
        // validation failure, and the title id so a bulk edit can name the row
        // that refused.
        AppError::DirectRootWriteRetired { message, title_id } => {
            Error::new(format!("validation: {message}")).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::DirectRootWriteRetired.code());
                extensions.set("titleId", title_id);
            })
        }
        AppError::NoAutoEligibleRelease {
            candidate_count,
            reasons,
        } => {
            Error::new("validation: no auto-eligible release found").extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::ValidationError.code());
                extensions.set("autoCandidateCount", candidate_count as i64);
                extensions.set(
                    "autoDecisionReasons",
                    reasons
                        .into_iter()
                        .map(|reason| {
                            value!({
                                "code": reason.code,
                                "summary": reason.summary,
                                "count": reason.count as i64,
                                "blockCodes": reason.block_codes,
                            })
                        })
                        .collect::<Vec<_>>(),
                );
            })
        }
        AppError::DownloadFeedbackTimeout(message) => {
            coded_gql_error(message, GraphqlErrorCode::DownloadFeedbackTimeout)
        }
        // Failover exhaustion is a distinct internal kind for diagnostics but
        // the same external contract: the submission is retryable later.
        AppError::DownloadSubmitUnavailable(message)
        | AppError::DownloadSubmitFailoverExhausted(message)
        | AppError::DownloadSourceGone(message) => {
            coded_gql_error(message, GraphqlErrorCode::DownloadSubmitUnavailable)
        }
        AppError::ArchiveExtractionPluginRequired {
            message,
            source_path,
        } => Error::new(message).extend_with(|_, extensions| {
            extensions.set(
                "code",
                GraphqlErrorCode::ArchiveExtractionPluginRequired.code(),
            );
            if let Some(source_path) = source_path {
                extensions.set("sourcePath", source_path);
            }
        }),
        AppError::ArchiveExtractionTimedOut { message } => {
            coded_gql_error(message, GraphqlErrorCode::ArchiveExtractionTimedOut)
        }
        AppError::ArchiveExtractionFailed { message } => {
            coded_gql_error(message, GraphqlErrorCode::ArchiveExtractionFailed)
        }
        AppError::ArchivePasswordRequired { message } => {
            coded_gql_error(message, GraphqlErrorCode::ArchivePasswordRequired)
        }
        AppError::NewznabQuotaExceeded { code, message } => {
            Error::new(message).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::TemporaryUnavailable.code());
                extensions.set("providerErrorCode", code);
            })
        }
        AppError::TemporaryUnavailable {
            message,
            reason,
            retry_after,
            ..
        } => Error::new(message).extend_with(|_, extensions| {
            extensions.set("code", GraphqlErrorCode::TemporaryUnavailable.code());
            if let Some(delay) = retry_after {
                extensions.set("retryAfterSeconds", delay.as_secs());
            }
            // A rate-limited list account request names its condition the way
            // a lists refusal does, beside this code and its pause.
            if let Some(reason) = reason {
                extensions.set("reason", reason);
            }
        }),
        AppError::PluginInstallInProgress(message) => {
            coded_gql_error(message, GraphqlErrorCode::PluginInstallInProgress)
        }
        AppError::NotFound(message) => {
            coded_gql_error(format!("not found: {message}"), GraphqlErrorCode::NotFound)
        }
        AppError::DownloadSubmitAmbiguous(message) => {
            coded_gql_error(message, GraphqlErrorCode::DownloadSubmitAmbiguous)
        }
        AppError::DownloadSubmitAmbiguousWithClient { message, .. } => {
            coded_gql_error(message, GraphqlErrorCode::DownloadSubmitAmbiguous)
        }
        AppError::DownloadSubmitRejected(message) => {
            coded_gql_error(message, GraphqlErrorCode::DownloadSubmitRejected)
        }
        AppError::MfaStepUpRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::MfaStepUpRequired)
        }
        AppError::ReauthenticationRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::ReauthenticationRequired)
        }
        AppError::TotpEnrollmentRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::TotpEnrollmentRequired)
        }
        AppError::MfaEnrollmentRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::MfaEnrollmentRequired)
        }
        AppError::PasswordChangeRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::PasswordChangeRequired)
        }
        AppError::TotpInvalidCode(message) => {
            coded_gql_error(message, GraphqlErrorCode::TotpInvalidCode)
        }
        AppError::TotpRecoveryCodeUsed(message) => {
            coded_gql_error(message, GraphqlErrorCode::TotpRecoveryCodeUsed)
        }
        AppError::Canceled(message) => coded_gql_error(message, GraphqlErrorCode::Canceled),
        AppError::ManualReconciliationRequired(message) => {
            coded_gql_error(message, GraphqlErrorCode::ManualReconciliationRequired)
        }
        AppError::ManualReconciliationRefused {
            message,
            reason,
            facts,
        } => coded_gql_error(message, GraphqlErrorCode::ManualReconciliationRequired).extend_with(
            |_, extensions| {
                extensions.set("reason", reason);
                set_refusal_facts(extensions, &facts);
            },
        ),
        // A plugin's failure is the plugin's, not Scryer's, so it is not
        // masked: the sentence is the host's own, the reason names the
        // condition for clients that translate it, and the plugin's own public
        // sentence, when it gave one, rides beside it as the detail.
        // Neither text is masked, so a credential echoed back in a URL is
        // redacted on the way out whichever constructor built the error.
        AppError::PluginFailed { message, failure } => Error::new(
            scryer_application::url_redaction::redact_url_credentials(&message),
        )
        .extend_with(|_, extensions| {
            extensions.set("code", GraphqlErrorCode::PluginFailed.code());
            extensions.set("reason", failure.reason.as_str());
            if let Some(detail) = failure.detail {
                extensions.set(
                    "detail",
                    scryer_application::url_redaction::redact_url_credentials(&detail),
                );
            }
        }),
        AppError::ImportEvidenceUnavailable(message) => repository_gql_error(message),
        error @ AppError::ImportSourceInspection { .. }
        | error @ AppError::UnsupportedImportSource { .. }
        | error @ AppError::ImportSourceChanged { .. }
        | error @ AppError::DiscoveryPresentationSuperseded { .. } => {
            repository_gql_error(error.to_string())
        }
        AppError::Repository(message) | AppError::RepositoryFailure { message, .. } => {
            repository_gql_error(message)
        }
        AppError::RepositoryFailed { message, reason } => repository_gql_error(message)
            .extend_with(|_, extensions| {
                extensions.set("reason", reason);
            }),
        AppError::RepositoryFailedWithFacts {
            message,
            reason,
            facts,
        } => repository_gql_error(message).extend_with(|_, extensions| {
            extensions.set("reason", reason);
            set_refusal_facts(extensions, &facts);
        }),
    }
}

/// Each fact as its own extension, keyed by its name.
fn set_refusal_facts(
    extensions: &mut graphql_turbo::ErrorExtensionValues,
    facts: &[scryer_application::RefusalFact],
) {
    for fact in facts {
        match &fact.value {
            scryer_application::RefusalFactValue::Text(value) => {
                extensions.set(fact.key, value.as_str());
            }
            scryer_application::RefusalFactValue::List(values) => {
                extensions.set(fact.key, values.clone());
            }
        }
    }
}

fn coded_gql_error(message: impl Into<String>, code: GraphqlErrorCode) -> Error {
    Error::new(message).extend_with(|_, extensions| {
        extensions.set("code", code.code());
    })
}

fn repository_gql_error(message: String) -> Error {
    let error_id = Id::new().0;
    tracing::error!(
        error_id = %error_id,
        error_kind = "Repository",
        error = %message,
        "masked internal repository error"
    );
    Error::new(INTERNAL_SERVER_ERROR_MESSAGE).extend_with(|_, extensions| {
        extensions.set("code", GraphqlErrorCode::InternalError.code());
        extensions.set("errorId", error_id);
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoginErrorClassification {
    Progression,
    InfrastructureFailure,
    MaskedPrimaryFailure,
}

pub fn classify_login_error(err: &AppError) -> LoginErrorClassification {
    if login_progression_error(err) {
        LoginErrorClassification::Progression
    } else if matches!(
        err,
        AppError::Repository(_)
            | AppError::RepositoryFailed { .. }
            | AppError::RepositoryFailedWithFacts { .. }
            | AppError::RepositoryFailure { .. }
    ) {
        LoginErrorClassification::InfrastructureFailure
    } else {
        LoginErrorClassification::MaskedPrimaryFailure
    }
}

fn login_progression_error(err: &AppError) -> bool {
    matches!(
        err,
        AppError::MfaStepUpRequired(_)
            | AppError::TotpEnrollmentRequired(_)
            | AppError::MfaEnrollmentRequired(_)
            | AppError::PasswordChangeRequired(_)
            | AppError::TotpInvalidCode(_)
            | AppError::TotpRecoveryCodeUsed(_)
    )
}

fn app_error_kind(err: &AppError) -> &'static str {
    match err {
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => "Unauthorized",
        // Named or not, it is the same kind of failure to logs and metrics.
        AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. } => "Validation",
        AppError::LocationOperationBusy(_) => "LocationOperationBusy",
        AppError::LocationPlanRefused { .. } => "LocationPlanRefused",
        AppError::LocationRootRefused { .. } => "LocationRootRefused",
        AppError::PublicUrlRejected { .. } => "PublicUrlRejected",
        AppError::DirectRootWriteRetired { .. } => "DirectRootWriteRetired",
        AppError::NoAutoEligibleRelease { .. } => "NoAutoEligibleRelease",
        AppError::PluginInstallInProgress(_) => "PluginInstallInProgress",
        AppError::NotFound(_) | AppError::NotFoundReason { .. } => "NotFound",
        AppError::DownloadFeedbackTimeout(_) => "DownloadFeedbackTimeout",
        AppError::DownloadSubmitAmbiguous(_) => "DownloadSubmitAmbiguous",
        AppError::DownloadSubmitAmbiguousWithClient { .. } => "DownloadSubmitAmbiguous",
        AppError::DownloadSubmitRejected(_) => "DownloadSubmitRejected",
        AppError::DownloadSubmitUnavailable(_) => "DownloadSubmitUnavailable",
        AppError::DownloadSourceGone(_) => "DownloadSourceGone",
        AppError::DownloadSubmitFailoverExhausted(_) => "DownloadSubmitFailoverExhausted",
        AppError::ArchiveExtractionPluginRequired { .. } => "ArchiveExtractionPluginRequired",
        AppError::ArchiveExtractionTimedOut { .. } => "ArchiveExtractionTimedOut",
        AppError::ArchiveExtractionFailed { .. } => "ArchiveExtractionFailed",
        AppError::ArchivePasswordRequired { .. } => "ArchivePasswordRequired",
        AppError::TemporaryUnavailable { .. } => "TemporaryUnavailable",
        AppError::NewznabQuotaExceeded { .. } => "NewznabQuotaExceeded",
        AppError::MfaStepUpRequired(_) => "MfaStepUpRequired",
        AppError::ReauthenticationRequired(_) => "ReauthenticationRequired",
        AppError::TotpEnrollmentRequired(_) => "TotpEnrollmentRequired",
        AppError::MfaEnrollmentRequired(_) => "MfaEnrollmentRequired",
        AppError::PasswordChangeRequired(_) => "PasswordChangeRequired",
        AppError::TotpInvalidCode(_) => "TotpInvalidCode",
        AppError::TotpRecoveryCodeUsed(_) => "TotpRecoveryCodeUsed",
        AppError::Canceled(_) => "Canceled",
        AppError::ManualReconciliationRequired(_)
        | AppError::ManualReconciliationRefused { .. } => "ManualReconciliationRequired",
        AppError::ImportEvidenceUnavailable(_) => "ImportEvidenceUnavailable",
        AppError::ImportSourceInspection { .. } => "ImportSourceInspection",
        AppError::UnsupportedImportSource { .. } => "UnsupportedImportSource",
        AppError::ImportSourceChanged { .. } => "ImportSourceChanged",
        AppError::DiscoveryPresentationSuperseded { .. } => "DiscoveryPresentationSuperseded",
        AppError::PluginFailed { .. } => "PluginFailed",
        AppError::Repository(_)
        | AppError::RepositoryFailed { .. }
        | AppError::RepositoryFailedWithFacts { .. }
        | AppError::RepositoryFailure { .. } => "Repository",
    }
}

pub fn to_login_gql_error(method: &'static str, err: AppError) -> Error {
    let error_kind = app_error_kind(&err);
    match classify_login_error(&err) {
        LoginErrorClassification::Progression => to_gql_error(err),
        LoginErrorClassification::InfrastructureFailure => {
            let message = match err {
                AppError::Repository(message)
                | AppError::RepositoryFailed { message, .. }
                | AppError::RepositoryFailedWithFacts { message, .. }
                | AppError::RepositoryFailure { message, .. } => message,
                other => return to_gql_error(other),
            };
            repository_gql_error(message)
        }
        LoginErrorClassification::MaskedPrimaryFailure => {
            tracing::debug!(login_method = method, error_kind, "masked login failure");
            Error::new(LOGIN_FAILED_MESSAGE).extend_with(|_, extensions| {
                extensions.set("code", GraphqlErrorCode::LoginFailed.code());
            })
        }
    }
}

pub fn login_verification_required_gql_error(
    challenge_id: &str,
    expires_at: &str,
    has_passkey: bool,
    has_totp: bool,
) -> Error {
    Error::new("Additional verification is required.").extend_with(|_, extensions| {
        extensions.set("code", GraphqlErrorCode::MfaStepUpRequired.code());
        extensions.set("loginChallengeId", challenge_id);
        extensions.set("expiresAt", expires_at);
        extensions.set("hasPasskey", has_passkey);
        extensions.set("hasTotp", has_totp);
        extensions.set(
            "preferredFactor",
            if has_passkey { "PASSKEY" } else { "TOTP" },
        );
    })
}

pub async fn to_login_gql_error_after_timing(
    method: &'static str,
    timing_class: LoginFailureTimingClass,
    started_at: Instant,
    err: AppError,
) -> Error {
    if classify_login_error(&err) == LoginErrorClassification::Progression {
        return to_gql_error(err);
    }

    AppUseCase::apply_login_failure_timing(timing_class, started_at).await;
    to_login_gql_error(method, err)
}

pub fn actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    match mfa_verification_from_ctx(ctx).session_scope {
        JwtSessionScope::MfaEnrollment => {
            return Err(to_gql_error(AppError::MfaEnrollmentRequired(
                "MFA enrollment must be completed before accessing Scryer".into(),
            )));
        }
        JwtSessionScope::PasswordChangeRequired => {
            return Err(to_gql_error(AppError::PasswordChangeRequired(
                "password replacement must be completed before accessing Scryer".into(),
            )));
        }
        JwtSessionScope::Full => {}
    }
    current_user_any_scope_from_ctx(ctx).ok_or_else(authentication_required_error)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthActorSession {
    pub client_id: String,
    pub grant_id: String,
}

/// Marker added only for browser or native interactive sessions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InteractiveSession;

/// Marker for the intentional unauthenticated default actor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AuthlessDefaultSession;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApiKeyManagementSession;

/// Returns the actor only when the request may manage its own API keys.
pub fn api_key_management_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if ctx.data_opt::<ApiKeyManagementSession>().is_none() {
        return Err(to_gql_error(AppError::unauthorized_reason(
            crate::refusal::InterfaceReason::InteractiveSessionRequired,
            "an interactive session is required for this operation",
        )));
    }
    actor_from_ctx(ctx)
}

/// Returns the actor only when the request was authenticated by an interactive session.
pub fn interactive_session_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if ctx.data_opt::<InteractiveSession>().is_none() {
        return Err(to_gql_error(AppError::unauthorized_reason(
            crate::refusal::InterfaceReason::InteractiveSessionRequired,
            "an interactive session is required for this operation",
        )));
    }
    actor_from_ctx(ctx)
}

/// Returns the actor allowed to manage TOTP factors.
///
/// The intentionally configured authless default actor retains this legacy
/// capability; API-key and OAuth actors do not receive either marker.
pub fn totp_management_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if ctx.data_opt::<InteractiveSession>().is_none()
        && ctx.data_opt::<AuthlessDefaultSession>().is_none()
    {
        return Err(to_gql_error(AppError::unauthorized_reason(
            crate::refusal::InterfaceReason::InteractiveSessionRequired,
            "an interactive session is required for this operation",
        )));
    }
    actor_from_ctx(ctx)
}

/// Starts TOTP enrollment only with an account-security grant, except for the
/// intentional authless default actor's established management behavior.
pub fn totp_enrollment_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if ctx.data_opt::<AuthlessDefaultSession>().is_some() {
        return actor_from_ctx(ctx);
    }
    account_security_actor_from_ctx(ctx)
}

/// Returns the interactive actor only while its account-security freshness grant is valid.
pub fn account_security_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    let actor = actor_from_ctx(ctx)?;
    if ctx.data_opt::<InteractiveSession>().is_none() {
        return Err(to_gql_error(AppError::unauthorized_reason(
            crate::refusal::InterfaceReason::InteractiveSessionRequired,
            "interactive session authentication is required",
        )));
    }
    if mfa_verification_from_ctx(ctx)
        .security_action_verified_until
        .is_some_and(|expires_at| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or_default(|now| expires_at > now.as_secs() as i64)
        })
    {
        return Ok(actor);
    }

    Err(to_gql_error(AppError::ReauthenticationRequired(
        "reauthentication is required before changing authentication factors".into(),
    )))
}

pub fn oauth_actor_session_from_ctx(ctx: &Context<'_>) -> Option<OAuthActorSession> {
    ctx.data_opt::<OAuthActorSession>().cloned()
}

pub fn mfa_enrollment_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if mfa_verification_from_ctx(ctx).session_scope != JwtSessionScope::MfaEnrollment {
        return Err(to_gql_error(AppError::MfaEnrollmentRequired(
            "MFA enrollment session required".into(),
        )));
    }
    current_user_any_scope_from_ctx(ctx).ok_or_else(authentication_required_error)
}

pub fn password_change_required_actor_from_ctx(ctx: &Context<'_>) -> GqlResult<User> {
    if mfa_verification_from_ctx(ctx).session_scope != JwtSessionScope::PasswordChangeRequired {
        return Err(to_gql_error(AppError::PasswordChangeRequired(
            "password-replacement session required".into(),
        )));
    }
    current_user_any_scope_from_ctx(ctx).ok_or_else(authentication_required_error)
}

/// The refusal of a request that no one is signed in for.
pub fn authentication_required_error() -> Error {
    Error::new(AUTHENTICATION_REQUIRED_MESSAGE).extend_with(|_, extensions| {
        extensions.set("code", GraphqlErrorCode::AuthenticationRequired.code());
    })
}

pub async fn require_app_permission(
    ctx: &Context<'_>,
    permission: AppPermission,
) -> GqlResult<User> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.require_app_permission(&actor, permission)
        .await
        .map_err(to_gql_error)?;
    Ok(actor)
}

pub async fn require_config_app_permission(
    ctx: &Context<'_>,
    permission: AppPermission,
) -> GqlResult<User> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.require_app_permission(&actor, permission)
        .await
        .map_err(to_gql_error)?;
    if !auth_runtime_from_ctx(ctx)
        .snapshot()
        .effective_form_login_enabled
    {
        return Ok(actor);
    }
    let mfa = mfa_verification_from_ctx(ctx);
    app.require_mfa_step_up(&actor, mfa.step_up_verified_until)
        .await
        .map_err(to_gql_error)?;
    Ok(actor)
}

pub async fn actor_has_app_permission(
    ctx: &Context<'_>,
    permission: AppPermission,
) -> GqlResult<bool> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.has_app_permission(&actor, permission)
        .await
        .map_err(to_gql_error)
}

pub async fn actor_has_any_library_permission(
    ctx: &Context<'_>,
    permission: LibraryPermission,
) -> GqlResult<bool> {
    let app = app_from_ctx(ctx)?;
    let actor = actor_from_ctx(ctx)?;
    app.has_any_library_permission(&actor, permission)
        .await
        .map_err(to_gql_error)
}

pub fn current_user_from_ctx(ctx: &Context<'_>) -> Option<User> {
    if mfa_verification_from_ctx(ctx).session_scope != JwtSessionScope::Full {
        return None;
    }
    current_user_any_scope_from_ctx(ctx)
}

fn current_user_any_scope_from_ctx(ctx: &Context<'_>) -> Option<User> {
    if let Some(connection_epoch) = ctx.data_opt::<ConnectionAuthEpoch>()
        && connection_epoch.0 != auth_runtime_from_ctx(ctx).snapshot().epoch
    {
        return None;
    }
    if ctx
        .data_opt::<ConnectionUserRevocation>()
        .is_some_and(|revocation| revocation.0.is_revoked())
    {
        return None;
    }

    ctx.data_opt::<User>().cloned()
}

pub fn mfa_verification_from_ctx(ctx: &Context<'_>) -> MfaVerification {
    ctx.data_opt::<MfaVerification>()
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    fn example_auth_runtime() -> AuthRuntimeStateHandle {
        AuthRuntimeStateHandle::new(AuthRuntimeStateSnapshot {
            form_login_enabled: true,
            skip_login_for_local_ips: false,
            effective_form_login_enabled: true,
            webauthn_configured: false,
            passkey_enabled: false,
            env_override_active: false,
            env_override_description: None,
            epoch: 3,
        })
    }

    #[test]
    fn an_invalidation_with_no_connection_listening_still_reaches_later_connections() {
        let auth = example_auth_runtime();

        let epoch = auth.invalidate_connections();

        assert_eq!(epoch, 4);
        assert_eq!(auth.snapshot().epoch, epoch);
        assert_eq!(*auth.subscribe_epoch().borrow(), auth.snapshot().epoch);
    }

    #[tokio::test]
    async fn revoking_a_user_ends_only_that_users_watches() {
        let auth = example_auth_runtime();
        let mark = auth.user_revocation_mark();
        let target = auth.watch_user_revocation("user-target", mark);
        let bystander = auth.watch_user_revocation("user-bystander", mark);
        let until_target = tokio::spawn(target.clone().until_revoked());

        auth.revoke_user_connections("user-target");

        tokio::time::timeout(std::time::Duration::from_secs(30), until_target)
            .await
            .expect("the revoked user's watch resolves")
            .expect("watch task completes");
        assert!(target.is_revoked());
        assert!(!bystander.is_revoked());
        assert_eq!(
            auth.snapshot().epoch,
            3,
            "a per-user revocation leaves the global epoch alone"
        );
    }

    #[test]
    fn a_revocation_while_the_user_was_resolving_still_counts() {
        let auth = example_auth_runtime();
        let mark = auth.user_revocation_mark();
        auth.revoke_user_connections("user-target");

        assert!(auth.watch_user_revocation("user-target", mark).is_revoked());
        assert!(
            !auth
                .watch_user_revocation("user-bystander", mark)
                .is_revoked()
        );
        let later = auth.user_revocation_mark();
        assert!(
            !auth
                .watch_user_revocation("user-target", later)
                .is_revoked(),
            "a connection that starts after the revocation reads fresh permissions"
        );
    }

    #[test]
    fn a_connection_older_than_the_remembered_revocations_is_treated_as_revoked() {
        let auth = example_auth_runtime();
        let mark = auth.user_revocation_mark();
        for index in 0..=RECENT_USER_REVOCATIONS {
            auth.revoke_user_connections(&format!("user-{index}"));
        }
        assert!(
            auth.watch_user_revocation("user-bystander", mark)
                .is_revoked()
        );
        let later = auth.user_revocation_mark();
        assert!(
            !auth
                .watch_user_revocation("user-bystander", later)
                .is_revoked()
        );
    }

    #[test]
    fn user_revocation_state_holds_only_watched_users() {
        let auth = example_auth_runtime();
        let mark = auth.user_revocation_mark();
        let watches = Vec::from_fn(50, |index| {
            auth.watch_user_revocation(&format!("user-{index}"), mark)
        });
        assert_eq!(auth.lock_user_revocations().users.len(), 50);
        drop(watches);

        let _kept = auth.watch_user_revocation("user-kept", mark);
        let state = auth.lock_user_revocations();
        assert_eq!(state.users.len(), 1, "closed connections leave no channel");
        assert!(state.recent.len() <= RECENT_USER_REVOCATIONS);
    }

    #[test]
    fn a_policy_change_with_no_connection_listening_still_reaches_later_connections() {
        let auth = example_auth_runtime();

        let snapshot = auth.apply_saved_security_settings(false, false);

        assert_eq!(
            snapshot.epoch, 4,
            "turning form login off changes the policy"
        );
        assert_eq!(*auth.subscribe_epoch().borrow(), auth.snapshot().epoch);
    }

    scryer_application::reason_codes! {
        /// Reasons as an application refusal carries them.
        enum SampleReason {
            /// A rule failed validation.
            RuleValidationFailed => "RULE_VALIDATION_FAILED",
            /// The confirmed count is out of date.
            LifecycleArmCountMismatch => "LIFECYCLE_ARM_COUNT_MISMATCH",
            /// A sample condition.
            AlreadyPresent => "SAMPLE_ALREADY_PRESENT",
        }
    }

    #[test]
    fn save_validation_refusal_carries_structured_diagnostics() {
        let mut diagnostic = scryer_application::RuleValidationDiagnostic::new(
            "RULE_UNKNOWN_INPUT_PATH",
            "reworded diagnostic",
        );
        diagnostic.line = Some(4);
        diagnostic.column = Some(7);
        diagnostic.path = Some("input.subject.unknown".into());
        let error = to_gql_error(AppError::validation_refused_with_diagnostics(
            SampleReason::RuleValidationFailed,
            "reworded save refusal",
            vec![diagnostic],
        ));
        assert_eq!(graphql_error_code(&error), Some("VALIDATION_ERROR"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("RULE_VALIDATION_FAILED")
        );
        let diagnostics = error
            .extensions()
            .get("diagnostics")
            .expect("diagnostics extension");
        let graphql_turbo::Value::List(items) = diagnostics else {
            panic!("structured list expected")
        };
        let graphql_turbo::Value::Object(fields) = &items[0] else {
            panic!("structured diagnostic expected")
        };
        assert_eq!(fields.get("line"), Some(&value!(4)));
        assert_eq!(fields.get("column"), Some(&value!(7)));
        assert_eq!(fields.get("path"), Some(&value!("input.subject.unknown")));
    }

    #[test]
    fn public_reason_and_numeric_facts_survive_rewording() {
        for (error, code, reason) in [
            (
                AppError::not_found_reason(
                    crate::refusal::InterfaceReason::TitleNotFound,
                    "new words",
                ),
                "NOT_FOUND",
                "TITLE_NOT_FOUND",
            ),
            (
                AppError::unauthorized_reason(
                    scryer_application::SecurityReason::ReleaseTokenExpired,
                    "new words",
                ),
                "UNAUTHORIZED",
                "RELEASE_TOKEN_EXPIRED",
            ),
            (
                AppError::validation_refused_with_count(
                    SampleReason::LifecycleArmCountMismatch,
                    "new words",
                    17,
                ),
                "VALIDATION_ERROR",
                "LIFECYCLE_ARM_COUNT_MISMATCH",
            ),
        ] {
            assert_eq!(error.reason(), Some(reason));
            let gql = to_gql_error(error);
            assert_eq!(graphql_error_code(&gql), Some(code));
            assert_eq!(graphql_error_extension_string(&gql, "reason"), Some(reason));
            if reason == "LIFECYCLE_ARM_COUNT_MISMATCH" {
                assert_matches!(
                    gql.extensions().get("currentCount"), Some(graphql_turbo::Value::Number(value)) if value.as_i64() == Some(17)
                );
            }
        }
    }

    #[test]
    fn classified_repository_failures_remain_masked() {
        let error = to_gql_error(AppError::repository_failure(
            scryer_application::RepositoryErrorKind::UniqueViolation,
            "private driver details",
        ));
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::InternalError.code())
        );
        assert_eq!(error.message, INTERNAL_SERVER_ERROR_MESSAGE);
    }

    #[test]
    fn bootstrap_login_bypass_policy_survives_settings_refresh() {
        let runtime = AuthRuntimeStateHandle::with_local_login_bypass_policy(
            AuthRuntimeStateSnapshot {
                form_login_enabled: true,
                skip_login_for_local_ips: true,
                effective_form_login_enabled: true,
                webauthn_configured: false,
                passkey_enabled: false,
                env_override_active: true,
                env_override_description: None,
                epoch: 0,
            },
            true,
        );
        assert!(!runtime.snapshot().skip_login_for_local_ips);
        let refreshed = runtime.apply_saved_security_settings(false, true);
        assert!(refreshed.effective_form_login_enabled);
        assert!(!refreshed.skip_login_for_local_ips);
    }

    fn graphql_error_extension_string<'a>(error: &'a Error, key: &str) -> Option<&'a str> {
        error.extensions().get(key).and_then(|value| match value {
            graphql_turbo::Value::String(value) => Some(value.as_str()),
            _ => None,
        })
    }

    fn graphql_error_code(error: &Error) -> Option<&str> {
        graphql_error_extension_string(error, "code")
    }

    #[test]
    fn login_errors_mask_disclosure_details() {
        for err in [
            AppError::Unauthorized("external account is not invited".into()),
            AppError::NotFound("user 00000000-0000-0000-0000-000000000001".into()),
            AppError::Validation("passkeys require a password-backed account".into()),
        ] {
            let error = to_login_gql_error("jellyfin", err);
            assert_eq!(error.message, LOGIN_FAILED_MESSAGE);
            assert_eq!(graphql_error_code(&error), Some("LOGIN_FAILED"));
        }
    }

    #[test]
    fn a_rejected_public_url_carries_its_reason_code() {
        let error = to_gql_error(AppError::PublicUrlRejected {
            message: "the public URL must name a single host".into(),
            code: scryer_application::public_url::PublicUrlErrorCode::WildcardHost,
        });
        assert_eq!(
            error.message,
            "validation: the public URL must name a single host"
        );
        assert_eq!(graphql_error_code(&error), Some("PUBLIC_URL_REJECTED"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("WILDCARD_HOST")
        );
    }

    #[test]
    fn a_plugin_failure_is_unmasked_and_carries_its_reason_and_detail() {
        use scryer_application::{PluginFailure, PluginFailureReason};

        let failed = AppError::PluginFailed {
            message: "indexer connection test failed: tracker login refused".into(),
            failure: PluginFailure {
                reason: PluginFailureReason::AuthFailed,
                detail: Some("Tracker login failed: wrong password".into()),
            },
        };
        assert_eq!(app_error_kind(&failed), "PluginFailed");

        let error = to_gql_error(failed);
        assert_eq!(
            error.message,
            "indexer connection test failed: tracker login refused"
        );
        assert_eq!(graphql_error_code(&error), Some("PLUGIN_FAILED"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("PLUGIN_AUTH_FAILED")
        );
        assert_eq!(
            graphql_error_extension_string(&error, "detail"),
            Some("Tracker login failed: wrong password")
        );

        let bare = to_gql_error(AppError::plugin_host_failed(
            PluginFailureReason::TimedOut,
            "indexer component timed out",
        ));
        assert_eq!(graphql_error_code(&bare), Some("PLUGIN_FAILED"));
        assert_eq!(
            graphql_error_extension_string(&bare, "reason"),
            Some("PLUGIN_TIMED_OUT")
        );
        assert_eq!(graphql_error_extension_string(&bare, "detail"), None);
    }

    #[test]
    fn a_plugin_failure_never_carries_a_url_credential_to_the_client() {
        use scryer_application::{PluginFailure, PluginFailureReason};

        let secret = "synthetic-secret-value";
        let echoed = format!(
            "fetch of https://user:{secret}@tracker.invalid/api?apikey={secret} was refused"
        );
        let built = [
            AppError::plugin_host_failed(PluginFailureReason::HostFailure, echoed.clone()),
            AppError::PluginFailed {
                message: echoed.clone(),
                failure: PluginFailure {
                    reason: PluginFailureReason::AuthFailed,
                    detail: Some(echoed.clone()),
                },
            },
        ];
        for failed in built {
            let error = to_gql_error(failed);
            assert_eq!(graphql_error_code(&error), Some("PLUGIN_FAILED"));
            assert!(!error.message.contains(secret), "{}", error.message);
            assert!(
                error.message.contains("tracker.invalid"),
                "{}",
                error.message
            );
            if let Some(detail) = graphql_error_extension_string(&error, "detail") {
                assert!(!detail.contains(secret), "{detail}");
            }
        }
    }

    #[test]
    fn a_rejected_builtin_client_key_is_an_auth_failure_not_an_internal_error() {
        use scryer_application::PluginFailureReason;

        let error = to_gql_error(AppError::native_client_failed(
            PluginFailureReason::AuthFailed,
            "weaver rejected the API key",
        ));
        assert_eq!(error.message, "weaver rejected the API key");
        assert_eq!(graphql_error_code(&error), Some("PLUGIN_FAILED"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("PLUGIN_AUTH_FAILED")
        );
        assert_eq!(
            graphql_error_extension_string(&error, "detail"),
            Some("weaver rejected the API key")
        );
    }

    #[test]
    fn a_plugin_reason_the_host_does_not_know_is_carried_verbatim() {
        use scryer_application::{PluginFailure, PluginFailureReason};

        let error = to_gql_error(AppError::PluginFailed {
            message: "indexer connection test failed: plugin error invalid_username_password"
                .into(),
            failure: PluginFailure {
                reason: PluginFailureReason::PluginCode("PLUGIN_INVALID_USERNAME_PASSWORD".into()),
                detail: Some("Login refused".into()),
            },
        });
        assert_eq!(graphql_error_code(&error), Some("PLUGIN_FAILED"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("PLUGIN_INVALID_USERNAME_PASSWORD")
        );
        assert_eq!(
            graphql_error_extension_string(&error, "detail"),
            Some("Login refused")
        );
    }

    #[test]
    fn a_named_validation_failure_stays_a_validation_error_and_carries_its_reason() {
        let named =
            AppError::validation_refused(SampleReason::AlreadyPresent, "that is already here");
        assert_eq!(named.to_string(), "validation: that is already here");
        assert_eq!(app_error_kind(&named), "Validation");

        let error = to_gql_error(named);
        assert_eq!(error.message, "validation: that is already here");
        assert_eq!(graphql_error_code(&error), Some("VALIDATION_ERROR"));
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some("SAMPLE_ALREADY_PRESENT")
        );

        let plain = to_gql_error(AppError::Validation("that is already here".into()));
        assert_eq!(plain.message, error.message);
        assert_eq!(graphql_error_code(&plain), Some("VALIDATION_ERROR"));
        assert_eq!(graphql_error_extension_string(&plain, "reason"), None);
    }

    #[test]
    fn a_list_account_sign_in_failure_names_its_reason_whatever_its_code() {
        use scryer_application::lists::account_transport::{auth_failure, rate_limited_failure};

        let refused = to_gql_error(auth_failure(
            scryer_application::lists::account_transport::AuthFailureCode::ProviderNotConfigured,
        ));
        assert_eq!(graphql_error_code(&refused), Some("VALIDATION_ERROR"));
        assert_eq!(
            graphql_error_extension_string(&refused, "reason"),
            Some("LIST_ACCOUNT_AUTH_PROVIDER_NOT_CONFIGURED")
        );

        let limited = to_gql_error(rate_limited_failure(Some(std::time::Duration::from_secs(
            45,
        ))));
        assert_eq!(graphql_error_code(&limited), Some("TEMPORARY_UNAVAILABLE"));
        assert_eq!(
            graphql_error_extension_string(&limited, "reason"),
            Some("LIST_ACCOUNT_AUTH_RATE_LIMITED")
        );
        assert_eq!(
            limited
                .extensions()
                .get("retryAfterSeconds")
                .map(ToString::to_string)
                .as_deref(),
            Some("45")
        );

        let other = to_gql_error(AppError::temporary_unavailable(
            "list account refresh is temporarily unavailable",
            None,
        ));
        assert_eq!(graphql_error_extension_string(&other, "reason"), None);
    }

    #[test]
    fn a_root_scoped_refusal_promotes_its_code_and_carries_no_machine_tail() {
        let error = to_gql_error(AppError::LocationRootRefused {
            message: "that path is already the root “/media/new” of this library; consolidate \
                      instead"
                .into(),
            code: "root_change_destination_is_configured_root",
        });
        assert_eq!(
            error.message,
            "validation: that path is already the root “/media/new” of this library; consolidate instead"
        );
        assert!(
            !error.message.contains('['),
            "the code travels in extensions, never as a bracketed tail on the sentence"
        );
        assert_eq!(graphql_error_code(&error), Some("LOCATION_ROOT_REFUSED"));
        assert_eq!(
            graphql_error_extension_string(&error, "refusalCode"),
            Some("root_change_destination_is_configured_root")
        );
    }

    #[test]
    fn location_operation_busy_is_an_actionable_error() {
        let error = to_gql_error(AppError::LocationOperationBusy("title is moving".into()));
        assert_eq!(graphql_error_code(&error), Some("LOCATION_OPERATION_BUSY"));
        assert_eq!(error.message, "title is moving");
    }

    #[test]
    fn a_plain_validation_failure_from_a_root_workflow_stays_a_validation_error() {
        // Nothing parses prose any more: a sentence that merely *looks* like a
        // coded refusal is still an ordinary validation failure.
        for message in [
            "choose a new path for this root",
            "something went wrong [root_change_paths_overlap]",
        ] {
            let error = to_gql_error(AppError::Validation(message.into()));
            assert_eq!(error.message, format!("validation: {message}"));
            assert_eq!(graphql_error_code(&error), Some("VALIDATION_ERROR"));
            assert_eq!(
                graphql_error_extension_string(&error, "refusalCode"),
                None,
                "a plain validation failure carries no refusal code"
            );
        }
    }

    #[test]
    fn login_error_classification_matches_masking_behavior() {
        assert_eq!(
            classify_login_error(&AppError::Unauthorized("invalid credentials".into())),
            LoginErrorClassification::MaskedPrimaryFailure
        );
        assert_eq!(
            classify_login_error(&AppError::Repository("connection unavailable".into())),
            LoginErrorClassification::InfrastructureFailure
        );
        assert_eq!(
            classify_login_error(&AppError::MfaStepUpRequired("MFA required".into())),
            LoginErrorClassification::Progression
        );
    }

    #[test]
    fn login_errors_preserve_mfa_progression() {
        let error = to_login_gql_error(
            "local",
            AppError::MfaStepUpRequired("MFA code is required for password login".into()),
        );
        assert_eq!(error.message, "MFA code is required for password login");
        assert_eq!(graphql_error_code(&error), Some("MFA_STEP_UP_REQUIRED"));
    }

    #[test]
    fn app_errors_have_stable_graphql_codes() {
        for (err, expected_message, expected_code) in [
            (
                AppError::Unauthorized("settings access is restricted".into()),
                "unauthorized: settings access is restricted",
                "UNAUTHORIZED",
            ),
            (
                AppError::Validation("invalid title id".into()),
                "validation: invalid title id",
                "VALIDATION_ERROR",
            ),
            (
                AppError::PluginInstallInProgress("plugin-a".into()),
                "plugin-a",
                "PLUGIN_INSTALL_IN_PROGRESS",
            ),
            (
                AppError::NotFound("title title-1".into()),
                "not found: title title-1",
                "NOT_FOUND",
            ),
            (
                AppError::DownloadFeedbackTimeout("download feedback timed out".into()),
                "download feedback timed out",
                "DOWNLOAD_FEEDBACK_TIMEOUT",
            ),
            (
                AppError::DownloadSubmitAmbiguous("download submission is ambiguous".into()),
                "download submission is ambiguous",
                "DOWNLOAD_SUBMIT_AMBIGUOUS",
            ),
            (
                AppError::DownloadSubmitRejected("sabnzbd rejected the nzb: Duplicate NZB".into()),
                "sabnzbd rejected the nzb: Duplicate NZB",
                "DOWNLOAD_SUBMIT_REJECTED",
            ),
            (
                AppError::DownloadSubmitUnavailable("download submitter unavailable".into()),
                "download submitter unavailable",
                "DOWNLOAD_SUBMIT_UNAVAILABLE",
            ),
            // A distinct internal kind, the same external contract.
            (
                AppError::download_submit_failover_exhausted(
                    "all prioritized download clients failed to enqueue this release",
                ),
                "all prioritized download clients failed to enqueue this release",
                "DOWNLOAD_SUBMIT_UNAVAILABLE",
            ),
            (
                AppError::temporary_unavailable("provider is deferred", None),
                "provider is deferred",
                "TEMPORARY_UNAVAILABLE",
            ),
            (
                AppError::MfaStepUpRequired("MFA code is required".into()),
                "MFA code is required",
                "MFA_STEP_UP_REQUIRED",
            ),
            (
                AppError::TotpEnrollmentRequired("TOTP enrollment is required".into()),
                "TOTP enrollment is required",
                "TOTP_ENROLLMENT_REQUIRED",
            ),
            (
                AppError::MfaEnrollmentRequired("MFA enrollment is required".into()),
                "MFA enrollment is required",
                "MFA_ENROLLMENT_REQUIRED",
            ),
            (
                AppError::TotpInvalidCode("invalid MFA code".into()),
                "invalid MFA code",
                "TOTP_INVALID_CODE",
            ),
            (
                AppError::TotpRecoveryCodeUsed("recovery code used".into()),
                "recovery code used",
                "TOTP_RECOVERY_CODE_USED",
            ),
        ] {
            let error = to_gql_error(err);
            assert_eq!(error.message, expected_message);
            assert_eq!(graphql_error_code(&error), Some(expected_code));
        }
    }

    #[test]
    fn temporary_unavailable_graphql_error_preserves_retry_after() {
        let error = to_gql_error(AppError::temporary_unavailable(
            "subtitle provider is temporarily deferred",
            Some(std::time::Duration::from_mins(2)),
        ));

        assert_eq!(error.message, "subtitle provider is temporarily deferred");
        assert_eq!(graphql_error_code(&error), Some("TEMPORARY_UNAVAILABLE"));
        let retry_after = error
            .extensions()
            .get("retryAfterSeconds")
            .expect("retryAfterSeconds extension should be present");
        assert_eq!(retry_after.to_string(), "120");
    }

    #[test]
    fn a_search_no_indexer_answered_names_its_reason_and_delay() {
        let error = to_gql_error(AppError::temporary_unavailable_reason(
            scryer_application::IndexerSearchFailureReason::Deferred,
            "all attempted indexer strategies failed",
            Some(std::time::Duration::from_secs(90)),
        ));

        assert_eq!(graphql_error_code(&error), Some("TEMPORARY_UNAVAILABLE"));
        let extension = |name: &str| error.extensions().get(name).map(ToString::to_string);
        assert_eq!(
            extension("reason").as_deref(),
            Some("\"INDEXER_SEARCH_DEFERRED\"")
        );
        assert_eq!(extension("retryAfterSeconds").as_deref(), Some("90"));
    }

    #[test]
    fn no_auto_eligible_release_graphql_error_includes_reason_counts() {
        let error = to_gql_error(AppError::NoAutoEligibleRelease {
            candidate_count: 3,
            reasons: vec![
                scryer_application::AutoEligibilityReason {
                    code: "title_mismatch".to_string(),
                    summary: "release title does not match the target title".to_string(),
                    count: 2,
                    block_codes: Vec::new(),
                },
                scryer_application::AutoEligibilityReason {
                    code: "quality_blocked".to_string(),
                    summary: "quality profile blocked this release".to_string(),
                    count: 1,
                    block_codes: vec!["managed_required_audio_missing".to_string()],
                },
            ],
        });

        assert_eq!(error.message, "validation: no auto-eligible release found");
        assert_eq!(graphql_error_code(&error), Some("VALIDATION_ERROR"));
        let extensions = error.extensions();
        assert_eq!(
            extensions
                .get("autoCandidateCount")
                .expect("candidate count extension is present")
                .to_string(),
            "3"
        );
        assert_eq!(
            extensions
                .get("autoDecisionReasons")
                .expect("reason counts extension is present")
                .to_string(),
            "[{code: \"title_mismatch\", summary: \"release title does not match the target title\", count: 2, blockCodes: []}, {code: \"quality_blocked\", summary: \"quality profile blocked this release\", count: 1, blockCodes: [\"managed_required_audio_missing\"]}]"
        );
    }

    #[test]
    fn repository_errors_are_masked_with_internal_error_code() {
        let error = to_gql_error(AppError::Repository(
            "metadata gateway request failed (502): <html>bad gateway</html>".into(),
        ));

        assert_eq!(error.message, INTERNAL_SERVER_ERROR_MESSAGE);
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::InternalError.code())
        );
        assert!(
            graphql_error_extension_string(&error, "errorId")
                .is_some_and(|value| !value.is_empty())
        );
        assert!(!error.message.contains("metadata gateway"));
        assert!(!error.message.contains("<html>"));
    }

    #[test]
    fn repository_reason_preserves_internal_error_masking() {
        let reason =
            scryer_application::title_delete::TitleDeleteReason::CatalogCleanupFailed.code();
        let error = to_gql_error(AppError::RepositoryFailed {
            message: "database connection failed at private path".into(),
            reason,
        });
        assert_eq!(error.message, INTERNAL_SERVER_ERROR_MESSAGE);
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::InternalError.code())
        );
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some(reason)
        );
        assert!(graphql_error_extension_string(&error, "errorId").is_some());
    }

    #[test]
    fn repository_facts_travel_beside_the_masked_sentence() {
        let reason = scryer_application::ImportReason::CopyKeptSourceGone.code();
        let key = scryer_application::error_reasons::import::KEPT_PATH_FACT;
        let error = to_gql_error(AppError::RepositoryFailedWithFacts {
            message: "copy verification failed at private path".into(),
            reason,
            facts: vec![scryer_application::RefusalFact::new(
                key,
                "/srv/fixture-media/library/Sample.Title.mkv",
            )],
        });
        assert_eq!(error.message, INTERNAL_SERVER_ERROR_MESSAGE);
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::InternalError.code())
        );
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some(reason)
        );
        assert_eq!(
            graphql_error_extension_string(&error, key),
            Some("/srv/fixture-media/library/Sample.Title.mkv")
        );
    }

    #[test]
    fn a_named_manual_reconciliation_keeps_its_code_and_names_its_reason() {
        let reason = scryer_application::ImportReason::DestinationIsSource.code();
        let error = to_gql_error(AppError::ManualReconciliationRefused {
            message: "the destination is the source".into(),
            reason,
            facts: Vec::new(),
        });
        assert_eq!(
            graphql_error_code(&error),
            Some("MANUAL_RECONCILIATION_REQUIRED")
        );
        assert_eq!(
            graphql_error_extension_string(&error, "reason"),
            Some(reason)
        );
    }

    #[test]
    fn login_repository_errors_use_internal_error_masking() {
        let error = to_login_gql_error(
            "local",
            AppError::Repository("login datastore unavailable: sqlite:///secret.db".into()),
        );

        assert_eq!(error.message, INTERNAL_SERVER_ERROR_MESSAGE);
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::InternalError.code())
        );
        assert!(
            graphql_error_extension_string(&error, "errorId")
                .is_some_and(|value| !value.is_empty())
        );
        assert!(!error.message.contains("sqlite"));
        assert!(!error.message.contains("secret.db"));
    }

    #[test]
    fn authentication_required_errors_are_coded() {
        let error = authentication_required_error();

        assert_eq!(error.message, AUTHENTICATION_REQUIRED_MESSAGE);
        assert_eq!(
            graphql_error_code(&error),
            Some(GraphqlErrorCode::AuthenticationRequired.code())
        );
    }
}
