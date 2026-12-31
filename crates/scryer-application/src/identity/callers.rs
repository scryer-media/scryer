//! Who is calling: turns a credential and the facts of a request into a
//! caller with today's permissions. HTTP, the WebSocket, OAuth
//! authorization and every route behind them come through here; they read
//! headers and decide which facts hold, and nothing else.

use scryer_domain::{ActorCapabilityMask, CallerAuthentication, CallerIdentity, CallerKind, User};

use crate::api_keys::API_KEY_PREFIX;
use crate::types::{
    AuthenticatedTokenClaims, JwtSessionScope, OAuthAuthorizationSource, SessionSignIn,
};
use crate::{AppError, AppResult, AppUseCase};

/// The display name a caller acting without a login is shown under.
const WITHOUT_LOGIN_DISPLAY_NAME: &str = "Anonymous";

/// What the caller presented.
#[derive(Clone, Copy, Debug)]
pub enum CallerCredential<'a> {
    /// Nothing.
    None,
    /// A bearer value: a session token, an OAuth access token or an API key.
    Bearer(&'a str),
}

/// The facts of a request that decide whether a caller without a credential
/// is let in. The entry point works them out; identity only reads them.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallerRequestFacts {
    /// Sign-in is required on this instance.
    pub login_required: bool,
    /// The request names a host that may be used without a login.
    pub host_allows_access_without_login: bool,
    /// The request came from an address trusted to skip sign-in.
    pub trusted_local_address: bool,
    /// The request came from the screen of the app that runs this instance
    /// and carried the secret that app shares with its server.
    pub device_session: bool,
    /// A plugin of this instance sent the request. It is never let in
    /// without a credential, whatever the other facts say.
    pub from_plugin: bool,
}

/// A caller identified from a credential, with today's permissions.
#[derive(Clone, Debug)]
pub struct IdentifiedCaller {
    pub user: User,
    pub token_claims: AuthenticatedTokenClaims,
    pub api_key_id: Option<String>,
    /// Whether the caller may use the MCP endpoint: an API key whose owner
    /// allowed it. False for every other caller.
    pub mcp_access: bool,
}

/// The API key a caller presented, as its owner set it up.
#[derive(Clone, Debug)]
pub struct AdmittedKey {
    pub id: String,
    pub access: crate::ApiKeyAccess,
    pub mcp_access: bool,
}

impl AdmittedKey {
    /// A key with its owner's full permissions and MCP use, as every key
    /// made before keys held permissions of their own.
    pub fn full(id: String) -> Self {
        Self {
            id,
            access: crate::ApiKeyAccess::Full,
            mcp_access: true,
        }
    }
}

impl IdentifiedCaller {
    pub fn kind(&self) -> CallerKind {
        self.user.caller().kind
    }
}

/// True when a bearer value is an API key rather than a token.
pub fn is_api_key_credential(token: &str) -> bool {
    token
        .strip_prefix(API_KEY_PREFIX)
        .is_some_and(|suffix| suffix.starts_with('_'))
}

/// Takes away what an API key may never do, whoever owns it.
pub fn restrict_to_api_key_access(user: &mut User) {
    user.authorization.actor_capabilities = ActorCapabilityMask::NONE;
}

/// Takes away what an OAuth client may never do, whoever granted it.
pub fn restrict_to_oauth_access(user: &mut User) {
    user.authorization.actor_capabilities = ActorCapabilityMask::NONE;
    user.authorization.app = scryer_domain::AppPermissionMask::NONE;
}

/// True when two snapshots of a caller hold the same permissions.
pub fn same_permissions(left: &User, right: &User) -> bool {
    left.authorization.app == right.authorization.app
        && left.authorization.libraries == right.authorization.libraries
        && left.authorization.default_library == right.authorization.default_library
}

/// The person who authorizes an OAuth client.
#[derive(Clone, Copy, Debug)]
pub enum OAuthAuthorizerCredential<'a> {
    /// Sign-in is turned off; the default administrator authorizes.
    WithoutLogin,
    /// A signed-in person's session token.
    Session(&'a str),
}

/// Who authorizes an OAuth client, and the session facts the grant keeps.
#[derive(Clone, Debug)]
pub struct OAuthAuthorizer {
    pub user: User,
    pub source: OAuthAuthorizationSource,
    pub auth_session_version: Option<String>,
    pub security_action_verified_until: Option<i64>,
}

/// Why a session may not authorize an OAuth client.
#[derive(Debug)]
pub enum OAuthAuthorizerRefusal {
    /// The session token is not valid.
    InvalidSession,
    /// The session is valid but of a kind that cannot authorize clients.
    SessionCannotAuthorize,
    /// Reading the account failed.
    Failed(AppError),
}

impl AppUseCase {
    /// Whether this caller may read the permissions and groups stored on an
    /// account. An account manager may read anyone's. A person, or access
    /// without login, may read their own. An API key, an OAuth client or an
    /// indexer client sees only what checks use, never what is stored.
    pub async fn may_read_stored_permissions(
        &self,
        caller: &User,
        account_id: &str,
    ) -> AppResult<bool> {
        let authorization = self.authorization_for_actor(caller).await?;
        if authorization.has_app_permission(scryer_domain::AppPermission::ManageUsers)
            || authorization.has_app_permission(scryer_domain::AppPermission::ManagePermissions)
        {
            return Ok(true);
        }
        Ok(matches!(
            caller.caller().kind,
            CallerKind::Person | CallerKind::AccessWithoutLogin
        ) && caller.id == account_id)
    }

    /// Who is calling, given this credential and the facts of the request.
    /// `None` means nobody: the entry point decides whether that is allowed.
    pub async fn identify_caller(
        &self,
        credential: CallerCredential<'_>,
        facts: CallerRequestFacts,
    ) -> AppResult<Option<IdentifiedCaller>> {
        let token = match credential {
            CallerCredential::Bearer(token) => token,
            CallerCredential::None => return self.identify_caller_without_credential(facts).await,
        };
        if is_api_key_credential(token) {
            let authentication = self.authenticate_api_key(token).await?;
            let mut user = authentication.user;
            user.username = format!("api ({}) obo {}", authentication.key_label, user.username);
            return self
                .admit_caller(
                    user,
                    AuthenticatedTokenClaims::default(),
                    CallerIdentity::new(CallerKind::ApiKey, CallerAuthentication::ApiKey),
                    Some(AdmittedKey {
                        id: authentication.key_id,
                        access: authentication.access,
                        mcp_access: authentication.mcp_access,
                    }),
                )
                .await
                .map(Some);
        }
        let (user, token_claims) = self.authenticate_token_with_claims(token).await?;
        if facts.login_required && authorized_without_login(&token_claims) {
            return Ok(None);
        }
        self.admit_token_caller(user, token_claims).await.map(Some)
    }

    /// Who is calling, given a token sent after a WebSocket opened. The
    /// request facts were applied to the upgrade request; API keys are
    /// refused by the WebSocket before this is called. A token authorized
    /// while login was off admits nobody once `login_required`, as in
    /// [`Self::identify_caller`].
    pub async fn identify_websocket_token_caller(
        &self,
        token: &str,
        login_required: bool,
    ) -> AppResult<IdentifiedCaller> {
        let (user, token_claims) = self.authenticate_token_with_claims(token).await?;
        if login_required && authorized_without_login(&token_claims) {
            return Err(AppError::unauthorized_reason(
                crate::SecurityReason::AuthenticationSessionInvalidated,
                "the token was authorized while login was off",
            ));
        }
        self.admit_token_caller(user, token_claims).await
    }

    /// Which indexer client this key belongs to. An indexer client has no
    /// user and keeps its own grants per indexer.
    pub async fn identify_indexer_client(
        &self,
        raw_key: &str,
    ) -> AppResult<crate::indexer_clients::AuthenticatedIndexerClient> {
        self.authenticate_indexer_client(raw_key).await
    }

    /// Checks again that an OAuth client's grant still stands, for a
    /// connection that outlives the request that opened it.
    pub async fn recheck_oauth_caller(&self, client_id: &str, grant_id: &str) -> AppResult<()> {
        self.validate_oauth_access_token(client_id, grant_id).await
    }

    /// Who authorizes an OAuth client: the default administrator when sign-in
    /// is off, otherwise the person whose full, recently confirmed session
    /// this is.
    pub async fn identify_oauth_authorizer(
        &self,
        credential: OAuthAuthorizerCredential<'_>,
    ) -> Result<OAuthAuthorizer, OAuthAuthorizerRefusal> {
        match credential {
            OAuthAuthorizerCredential::WithoutLogin => {
                let user = self
                    .find_or_create_default_user()
                    .await
                    .map_err(OAuthAuthorizerRefusal::Failed)?;
                let auth_session_version = self
                    .current_actor_auth_session_version(&user)
                    .await
                    .map_err(OAuthAuthorizerRefusal::Failed)?;
                Ok(OAuthAuthorizer {
                    user,
                    source: OAuthAuthorizationSource::Authless,
                    auth_session_version,
                    security_action_verified_until: None,
                })
            }
            OAuthAuthorizerCredential::Session(token) => {
                let (user, claims) = self
                    .authenticate_token_with_claims(token)
                    .await
                    .map_err(|_| OAuthAuthorizerRefusal::InvalidSession)?;
                if claims.session_scope != JwtSessionScope::Full
                    || claims.is_oauth_access_token()
                    || Self::is_reserved_recovery_username(&user.username)
                {
                    return Err(OAuthAuthorizerRefusal::SessionCannotAuthorize);
                }
                Ok(OAuthAuthorizer {
                    user,
                    source: OAuthAuthorizationSource::Authenticated,
                    auth_session_version: claims.auth_session_version,
                    security_action_verified_until: claims.security_action_verified_until,
                })
            }
        }
    }

    async fn identify_caller_without_credential(
        &self,
        facts: CallerRequestFacts,
    ) -> AppResult<Option<IdentifiedCaller>> {
        if facts.from_plugin {
            return Ok(None);
        }
        let (user, token_claims, authentication) = if facts.device_session {
            // The owner of the device at its own screen: nothing to type, so
            // no sign-in and no second factor.
            let Some(user) = self.access_without_login_account(true).await else {
                return Ok(None);
            };
            (
                user,
                trusted_local_address_claims(),
                CallerAuthentication::DeviceSession,
            )
        } else if !facts.login_required {
            if !facts.host_allows_access_without_login {
                return Ok(None);
            }
            let Some(user) = self.access_without_login_account(true).await else {
                return Ok(None);
            };
            (
                user,
                AuthenticatedTokenClaims::default(),
                CallerAuthentication::LoginDisabled,
            )
        } else if facts.trusted_local_address {
            let Some(user) = self.access_without_login_account(false).await else {
                return Ok(None);
            };
            (
                user,
                trusted_local_address_claims(),
                CallerAuthentication::TrustedLocalAddress,
            )
        } else {
            return Ok(None);
        };
        let mut user = user;
        user.username = WITHOUT_LOGIN_DISPLAY_NAME.to_string();
        self.admit_caller(
            user,
            token_claims,
            CallerIdentity::new(CallerKind::AccessWithoutLogin, authentication),
            None,
        )
        .await
        .map(Some)
    }

    /// The account access without login acts as: the default administrator.
    async fn access_without_login_account(&self, create_if_missing: bool) -> Option<User> {
        match self.default_administrator_for_request().await {
            Ok(Some(user)) => Some(user),
            Ok(None) if create_if_missing => self.find_or_create_default_user().await.ok(),
            Ok(None) | Err(_) => None,
        }
    }

    async fn admit_token_caller(
        &self,
        user: User,
        token_claims: AuthenticatedTokenClaims,
    ) -> AppResult<IdentifiedCaller> {
        let caller = if token_claims.paired_device_id.is_some() {
            CallerIdentity::new(CallerKind::Person, CallerAuthentication::PairedDevice)
        } else if !token_claims.is_oauth_access_token() {
            CallerIdentity::new(
                CallerKind::Person,
                match token_claims.sign_in {
                    SessionSignIn::Scryer => CallerAuthentication::SessionToken,
                    SessionSignIn::SingleSignOn => CallerAuthentication::SingleSignOnSession,
                },
            )
        } else if token_claims.oauth_authorization_source == OAuthAuthorizationSource::Authless {
            CallerIdentity::new(
                CallerKind::OAuthClient,
                CallerAuthentication::OAuthAccessTokenWithoutLogin,
            )
        } else {
            CallerIdentity::new(
                CallerKind::OAuthClient,
                CallerAuthentication::OAuthAccessToken,
            )
        };
        self.admit_caller(user, token_claims, caller, None).await
    }

    /// Gives an authenticated account its permissions as this kind of caller.
    /// Public for the entry points' own tests, which build callers directly.
    pub async fn admit_caller(
        &self,
        user: User,
        token_claims: AuthenticatedTokenClaims,
        caller: CallerIdentity,
        api_key: Option<AdmittedKey>,
    ) -> AppResult<IdentifiedCaller> {
        if token_claims.is_oauth_access_token() {
            self.validate_oauth_access_token(
                token_claims
                    .oauth_client_id
                    .as_deref()
                    .expect("OAuth token includes a client ID"),
                token_claims
                    .oauth_grant_id
                    .as_deref()
                    .expect("OAuth token includes a grant ID"),
            )
            .await?;
        }
        if let Some(device_id) = token_claims.paired_device_id.as_deref() {
            self.ensure_device_still_paired(device_id).await?;
        }
        let mut user = user;
        user.set_caller(caller);
        let limit = api_key
            .as_ref()
            .and_then(|key| key.access.limit().cloned())
            .filter(|_| caller.kind == CallerKind::ApiKey);
        super::set_key_limit(&mut user, limit);
        let mut user = self.attach_user_authorization(user).await?;
        user.authorization.actor_capabilities = match caller.kind {
            CallerKind::Person | CallerKind::OAuthClient => token_claims.actor_capabilities,
            CallerKind::AccessWithoutLogin => ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            CallerKind::ApiKey | CallerKind::IndexerClient | CallerKind::Scryer => {
                ActorCapabilityMask::NONE
            }
        };
        if caller.kind == CallerKind::ApiKey {
            restrict_to_api_key_access(&mut user);
        }
        if token_claims.is_oauth_access_token() {
            if token_claims.oauth_authorization_source == OAuthAuthorizationSource::Authless {
                user.username = WITHOUT_LOGIN_DISPLAY_NAME.to_string();
            }
            restrict_to_oauth_access(&mut user);
        }
        user.set_caller(caller);
        let mcp_access =
            caller.kind == CallerKind::ApiKey && api_key.as_ref().is_some_and(|key| key.mcp_access);
        Ok(IdentifiedCaller {
            user,
            token_claims,
            api_key_id: api_key.map(|key| key.id),
            mcp_access,
        })
    }
}

/// Marks an account that just signed in at the single sign-on provider, so
/// the session issued for it records where the sign-in happened.
pub(crate) fn single_sign_on_person(user: &mut User) {
    user.set_caller(CallerIdentity::new(
        CallerKind::Person,
        CallerAuthentication::SingleSignOnSession,
    ));
}

/// Whether this person's session comes from a sign-in at the single
/// sign-on provider. Such a session never typed the account's password, so
/// a temporary password waiting to be replaced does not hold it up; the
/// replacement is asked for when that password is next used to sign in.
pub fn signed_in_with_single_sign_on(user: &User) -> bool {
    user.caller().authentication == CallerAuthentication::SingleSignOnSession
}

/// Where the person behind this caller signed in, for a session issued to
/// them. A re-issued session keeps it.
pub(crate) fn session_sign_in_of(user: &User) -> SessionSignIn {
    if user.caller().authentication == CallerAuthentication::SingleSignOnSession {
        SessionSignIn::SingleSignOn
    } else {
        SessionSignIn::Scryer
    }
}

/// After a second factor, the person is the one who signed in with
/// `method`: a single sign-on sign-in stays one.
pub(crate) fn mark_signed_in_with(user: &mut User, method: crate::types::LoginVerificationMethod) {
    if method == crate::types::LoginVerificationMethod::Oidc {
        single_sign_on_person(user);
    }
}

/// A session re-issued from a reloaded copy of the user keeps having signed
/// in at the single sign-on provider. Nothing else carries over.
pub(crate) fn keep_sign_in_place(from: &User, loaded: &mut User) {
    if from.id == loaded.id
        && from.caller().authentication == CallerAuthentication::SingleSignOnSession
    {
        single_sign_on_person(loaded);
    }
}

/// Whether an OAuth client's token was authorized while login was off.
fn authorized_without_login(claims: &AuthenticatedTokenClaims) -> bool {
    claims.oauth_authorization_source == OAuthAuthorizationSource::Authless
}

/// A trusted local address skips the second factor as well as sign-in.
fn trusted_local_address_claims() -> AuthenticatedTokenClaims {
    AuthenticatedTokenClaims {
        mfa_verified_until: Some(i64::MAX),
        mfa_step_up_verified_until: Some(i64::MAX),
        ..AuthenticatedTokenClaims::default()
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn local_ip_bypass_claims_satisfy_step_up_checks() {
        let claims = trusted_local_address_claims();

        assert_eq!(claims.mfa_verified_until, Some(i64::MAX));
        assert_eq!(claims.session_scope, JwtSessionScope::Full);
    }
}
