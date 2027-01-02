//! The sign-in at the provider and what follows it: starting, the callback,
//! trading the one-time code for a session, linking, confirming a
//! protected change, signing out, and back-channel logout.

use std::collections::HashSet;
use std::net::IpAddr;
use std::time::SystemTime;

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64_simd::URL_SAFE_NO_PAD;
use chrono::{Duration, Utc};
use scryer_domain::{
    ActorCapability, AppPermission, CallerAuthentication, ExternalAccountProvider,
    ExternalAccountStatus, Id, User, UserAccountKind, UserExternalAccount,
};
use scryer_media_auth::oidc::claims::{GroupsClaim, VerifiedIdentity};
use scryer_media_auth::oidc::{
    GroupsUse, IdentityNeeds, LogoutRequest, ProfileUse, Prompt, SignInOptions,
};
use scryer_media_auth::{Error as OAuthError, OsRandom, Secret};

use super::flows::{CodeOutcome, KeepRefusal, OidcFlowPurpose, PendingFlow, PendingGroupSync};
use super::{CLAIM_LINK_TTL_HOURS, OidcClaimLink, OidcProviderRecord, protocol_refusal, refusal};
use crate::identity::{AccessChange, GuardRefusals};
use crate::reason_codes::{CarriedReason, IntoReasonCode};
use crate::{AppError, AppResult, AppUseCase};

/// Random bytes behind a binding, ticket, code or claim token.
const RANDOM_BYTES: usize = 32;
/// The longest in-app path a sign-in returns to.
const MAX_RETURN_PATH_LEN: usize = 2_048;
/// The longest username made for a new user.
const MAX_NEW_USERNAME_CHARS: usize = 64;
/// The page sign-in results return to.
pub const SIGN_IN_PATH: &str = "/login";
/// The page linking results return to.
pub const PROFILE_PATH: &str = "/settings/profile";

/// The cookie that ties a sign-in code to the browser that finished
/// signing in at the provider.
pub const CODE_BINDING_COOKIE: &str = "scryer_oidc_code";

/// How a sign-in at the provider is started.
#[derive(Clone, Debug)]
pub enum OidcStartRequest {
    /// Sign in from the sign-in page, then open `return_to`.
    SignIn { return_to: Option<String> },
    /// Use a ticket from GraphQL: to use a claim link, to link a signed-in
    /// user's account, or to confirm a protected change.
    Ticket { ticket: String },
}

/// A started sign-in: where to send the browser, and the value its flow
/// cookie must hold until the callback.
#[derive(Debug)]
pub struct OidcStart {
    pub provider_url: String,
    pub browser_binding: String,
}

/// Where the browser goes after the callback: an in-app path, a refusal's
/// reason code as the `oidc_error` query parameter, and the fragment
/// parameters the page reads. One-time codes travel only in the fragment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OidcCallbackOutcome {
    pub path: String,
    pub query: Vec<(&'static str, String)>,
    pub fragment: Vec<(&'static str, String)>,
    /// The value of the [`CODE_BINDING_COOKIE`] to set, when the fragment
    /// holds a sign-in code.
    pub code_binding: Option<String>,
}

impl OidcCallbackOutcome {
    pub fn refused(path: impl Into<String>, reason: impl IntoReasonCode) -> Self {
        Self {
            path: path.into(),
            query: vec![("oidc_error", reason.into_reason_code().to_string())],
            fragment: Vec::new(),
            code_binding: None,
        }
    }

    pub fn reached(path: impl Into<String>, fragment: Vec<(&'static str, String)>) -> Self {
        Self {
            path: path.into(),
            query: Vec::new(),
            fragment,
            code_binding: None,
        }
    }
}

/// A person who signed in at the provider, ready for a session.
#[derive(Debug)]
pub struct OidcSignedIn {
    pub user: User,
    pub auth_session_version: Option<String>,
    /// Whether the provider's settings also ask for Scryer's second factor.
    pub require_second_factor: bool,
    /// Set when this sign-in confirmed a protected change at the provider:
    /// when that confirmation stops counting as fresh.
    pub confirmed_until: Option<chrono::DateTime<Utc>>,
}

pub(crate) fn random_token() -> AppResult<String> {
    let mut bytes = [0_u8; RANDOM_BYTES];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::Repository("failed to generate a random value".into()))?;
    Ok(URL_SAFE_NO_PAD.encode_to_string(bytes))
}

fn unix_now() -> i64 {
    Utc::now().timestamp()
}

/// An in-app path: starts with one `/`, no scheme, host or backslash, no
/// control characters.
pub(crate) fn check_return_path(value: Option<&str>) -> AppResult<String> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok("/".to_string());
    };
    let ok = value.len() <= MAX_RETURN_PATH_LEN
        && value.starts_with('/')
        && !value.starts_with("//")
        && !value.contains('\\')
        && !value.chars().any(char::is_control)
        && !value.contains('#');
    if !ok {
        return Err(AppError::validation_refused(
            refusal::OidcRefusal::ReturnPathInvalid,
            "the page to return to must be a page of this app",
        ));
    }
    Ok(value.to_string())
}

fn keep_refused(_: KeepRefusal) -> AppError {
    // Whether the whole table or this address's share is full, the person
    // is told the same: try again shortly.
    AppError::validation_refused(
        refusal::OidcRefusal::SignInBusy,
        "too many sign-ins are waiting for the provider; try again shortly",
    )
}

fn reason_of(error: &AppError) -> CarriedReason {
    CarriedReason::of(error).unwrap_or(refusal::OidcRefusal::SignInExpired.into())
}

fn code_invalid() -> AppError {
    AppError::unauthorized_reason(
        refusal::OidcRefusal::CodeInvalid,
        "this code is not valid; start again",
    )
}

fn claim_link_invalid() -> AppError {
    AppError::validation_refused(
        refusal::OidcRefusal::ClaimLinkInvalid,
        "this claim link is not valid; ask for a new one",
    )
}

/// The issuer a link records: the provider's, without the one trailing
/// slash the issuer comparison already ignores, so adding or removing it
/// keeps every link.
pub(crate) fn link_issuer(provider: &OidcProviderRecord) -> &str {
    provider
        .issuer
        .strip_suffix('/')
        .unwrap_or(&provider.issuer)
}

/// The name a link shows for an identity at the provider.
fn link_username(identity: &VerifiedIdentity) -> String {
    identity
        .username
        .clone()
        .or_else(|| identity.email.clone())
        .unwrap_or_else(|| identity.subject.clone())
}

/// The username for a new user: `preferred_username`, then `name`, then
/// `email`, without control characters and cut to a sane length.
fn new_username_base(identity: &VerifiedIdentity) -> String {
    [&identity.username, &identity.name, &identity.email]
        .into_iter()
        .flatten()
        .map(|value| {
            value
                .chars()
                .filter(|c| !c.is_control())
                .take(MAX_NEW_USERNAME_CHARS)
                .collect::<String>()
                .trim()
                .to_string()
        })
        .find(|value| !value.is_empty())
        .unwrap_or_else(|| "sso-user".to_string())
}

impl AppUseCase {
    /// Start a sign-in at the provider.
    /// `client` is the address the request came from; each address may have
    /// only a few sign-ins waiting at once.
    pub async fn start_oidc_flow(
        &self,
        request: OidcStartRequest,
        client: IpAddr,
    ) -> AppResult<OidcStart> {
        let (provider, protocol) = self.oidc_client().await?;
        let now = unix_now();
        let purpose = match request {
            OidcStartRequest::SignIn { return_to } => OidcFlowPurpose::SignIn {
                return_to: check_return_path(return_to.as_deref())?,
            },
            OidcStartRequest::Ticket { ticket } => self
                .runtime
                .security
                .oidc
                .take_ticket(ticket.trim(), now)
                .ok_or_else(|| {
                    AppError::validation_refused(
                        refusal::OidcRefusal::SignInExpired,
                        "this sign-in link has expired; start again",
                    )
                })?,
        };
        let options = match purpose {
            OidcFlowPurpose::StepUp { .. } => SignInOptions {
                prompt: Some(Prompt::Login),
                max_age: Some(0),
                min_auth_time: Some(now),
            },
            _ => SignInOptions::default(),
        };
        let start = protocol
            .provider
            .start_sign_in(
                &protocol.http,
                &provider.callback_url,
                options,
                &OsRandom,
                SystemTime::now(),
            )
            .await
            .map_err(|error| protocol_refusal(&error))?;
        let browser_binding = random_token()?;
        self.runtime
            .security
            .oidc
            .keep_flow(
                start.pending.state.expose().to_string(),
                PendingFlow {
                    purpose,
                    client,
                    pending: start.pending,
                    browser_binding: Secret::new(browser_binding.clone()),
                    provider_version: provider.version(),
                    created_at: now,
                },
                now,
            )
            .map_err(keep_refused)?;
        Ok(OidcStart {
            provider_url: start.url.to_string(),
            browser_binding,
        })
    }

    /// Finish a sign-in from the provider's callback. `query` is the
    /// callback's query; `browser_binding` is the flow cookie. Every
    /// outcome, refusals included, is a page to open.
    pub async fn finish_oidc_flow(
        &self,
        query: &[(String, String)],
        browser_binding: Option<&str>,
    ) -> OidcCallbackOutcome {
        let now = unix_now();
        let flow = query
            .iter()
            .find(|(name, _)| name == "state")
            .and_then(|(_, state)| self.runtime.security.oidc.take_flow(state, now));
        let Some(flow) = flow else {
            return OidcCallbackOutcome::refused(SIGN_IN_PATH, refusal::OidcRefusal::SignInExpired);
        };
        let refused_path = match &flow.purpose {
            OidcFlowPurpose::SignIn { .. } | OidcFlowPurpose::Claim { .. } => {
                SIGN_IN_PATH.to_string()
            }
            OidcFlowPurpose::Link { .. } => PROFILE_PATH.to_string(),
            OidcFlowPurpose::StepUp { return_to, .. } => return_to.clone(),
        };
        if !browser_binding.is_some_and(|binding| flow.browser_binding.matches(binding)) {
            return OidcCallbackOutcome::refused(refused_path, refusal::OidcRefusal::SignInExpired);
        }
        match self.finish_oidc_flow_inner(query, flow).await {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::info!(
                    reason = reason_of(&error).code(),
                    "single sign-on was refused"
                );
                OidcCallbackOutcome::refused(refused_path, reason_of(&error))
            }
        }
    }

    async fn finish_oidc_flow_inner(
        &self,
        query: &[(String, String)],
        flow: PendingFlow,
    ) -> AppResult<OidcCallbackOutcome> {
        let (provider, client) = self.oidc_client().await?;
        if provider.version() != flow.provider_version {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::SignInExpired,
                "the single sign-on settings changed; start again",
            ));
        }
        let signed_in = client
            .provider
            .finish_sign_in(
                &client.http,
                query,
                &flow.pending,
                IdentityNeeds {
                    groups: GroupsUse::Needed,
                    profile: ProfileUse::Needed,
                },
                SystemTime::now(),
            )
            .await
            .map_err(|error| protocol_refusal(&error))?;
        let identity = signed_in.identity;
        let now = unix_now();
        match flow.purpose {
            OidcFlowPurpose::SignIn { return_to } => {
                check_groups_claim(&provider, &identity)?;
                let user_id = self.oidc_account_for_sign_in(&provider, &identity).await?;
                self.sign_in_code_outcome(&provider, &identity, user_id, return_to, false, now)
                    .await
            }
            OidcFlowPurpose::Claim { token_hash } => {
                check_groups_claim(&provider, &identity)?;
                let user_id = self
                    .oidc_account_for_claim(&provider, &identity, &token_hash)
                    .await?;
                self.sign_in_code_outcome(
                    &provider,
                    &identity,
                    user_id,
                    "/".to_string(),
                    false,
                    now,
                )
                .await
            }
            OidcFlowPurpose::Link { user_id } => {
                // The link is written only when this user, signed in,
                // brings the code back: a ticket alone cannot join someone
                // else's identity at the provider to this account.
                let code = self.oidc_code(
                    CodeOutcome::Link {
                        user_id,
                        provider_version: provider.version(),
                        subject: identity.subject.clone(),
                        username: link_username(&identity),
                        display_name: identity.name.clone(),
                    },
                    now,
                )?;
                Ok(OidcCallbackOutcome::reached(
                    PROFILE_PATH.to_string(),
                    vec![("oidc_link", code)],
                ))
            }
            OidcFlowPurpose::StepUp { user_id, return_to } => {
                self.require_oidc_step_up_allowed(&provider, &user_id)
                    .await?;
                if identity.auth_time.is_none() {
                    return Err(AppError::validation_refused(
                        refusal::OidcRefusal::AuthTimeRequired,
                        "the provider does not say when you signed in, so it cannot confirm this",
                    ));
                }
                let linked = self
                    .oidc_account_by_subject(&provider, &identity.subject)
                    .await?
                    .filter(|account| account.user_id == user_id)
                    .ok_or_else(|| {
                        AppError::unauthorized_reason(
                            refusal::OidcRefusal::StepUpSubjectMismatch,
                            "you confirmed as someone other than the person linked to this account",
                        )
                    })?;
                // Signing in again at the provider can end the session that
                // asked for the confirmation: a provider may replace its own
                // session and send a logout for the old one before the
                // browser is back. So a confirmation is a sign-in of its
                // own, in the browser that made it, and the session it
                // starts carries the confirmation.
                check_groups_claim(&provider, &identity)?;
                let user_id = self
                    .sign_in_linked_oidc_account(&provider, &identity, linked, false)
                    .await?;
                self.sign_in_code_outcome(&provider, &identity, user_id, return_to, true, now)
                    .await
            }
        }
    }

    /// A sign-in code in the fragment, and the cookie value that must come
    /// back with it. The code keeps the provider settings, the identity and
    /// the session version it was made under.
    async fn sign_in_code_outcome(
        &self,
        provider: &OidcProviderRecord,
        identity: &VerifiedIdentity,
        user_id: String,
        return_to: String,
        confirms_protected_change: bool,
        now: i64,
    ) -> AppResult<OidcCallbackOutcome> {
        let auth_session_version = self
            .services
            .identity
            .users
            .auth_session_version(&user_id)
            .await?;
        let browser_binding = random_token()?;
        let code = self.oidc_code(
            CodeOutcome::SignIn {
                user_id,
                browser_binding: Secret::new(browser_binding.clone()),
                confirms_protected_change,
                provider_version: provider.version(),
                subject: identity.subject.clone(),
                auth_session_version,
            },
            now,
        )?;
        let mut outcome = OidcCallbackOutcome::reached(
            SIGN_IN_PATH.to_string(),
            vec![("oidc_code", code), ("return_to", return_to)],
        );
        outcome.code_binding = Some(browser_binding);
        Ok(outcome)
    }

    fn oidc_code(&self, outcome: CodeOutcome, now: i64) -> AppResult<String> {
        let code = random_token()?;
        self.runtime
            .security
            .oidc
            .keep_code(code.clone(), outcome, now)
            .map_err(keep_refused)?;
        Ok(code)
    }

    async fn oidc_account_by_subject(
        &self,
        provider: &OidcProviderRecord,
        subject: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        self.services
            .identity
            .external_accounts
            .get_by_oidc_identity(&provider.id, link_issuer(provider), subject)
            .await
    }

    /// Whether this user can pass a step-up by confirming with the single
    /// sign-on provider: one is turned on, an identity there is linked to
    /// them, and they have no second factor of Scryer's own to use instead.
    /// Whether a protected change can be confirmed with the provider for
    /// this signed-in user, so the confirmation prompt can offer it.
    pub async fn oidc_step_up_offered(&self, actor: &User) -> AppResult<bool> {
        self.can_step_up_with_provider(&actor.id).await
    }

    pub(crate) async fn can_step_up_with_provider(&self, user_id: &str) -> AppResult<bool> {
        let Some(provider) = self.services.identity.oidc.get_provider().await? else {
            return Ok(false);
        };
        if !provider.enabled {
            return Ok(false);
        }
        Ok(self
            .oidc_step_up_refusal(&provider, user_id)
            .await?
            .is_none())
    }

    /// Why confirming with the provider cannot replace a step-up for this
    /// user, if it cannot. It never replaces Scryer's own second factor:
    /// not when the user has an authenticator or a passkey, and not when
    /// the provider's settings ask for Scryer's second factor as well.
    async fn oidc_step_up_refusal(
        &self,
        provider: &OidcProviderRecord,
        user_id: &str,
    ) -> AppResult<Option<AppError>> {
        let not_allowed = || {
            Some(AppError::validation_refused(
                refusal::OidcRefusal::StepUpNotAllowed,
                "confirm with your authenticator or passkey instead",
            ))
        };
        if provider.require_second_factor {
            return Ok(not_allowed());
        }
        if self
            .services
            .identity
            .totp
            .get_credential_for_user(user_id)
            .await?
            .is_some()
        {
            return Ok(not_allowed());
        }
        if !self
            .services
            .identity
            .webauthn
            .list_credentials_for_user(user_id)
            .await?
            .is_empty()
        {
            return Ok(not_allowed());
        }
        if self
            .oidc_account_of_user(provider, user_id)
            .await?
            .is_none()
        {
            return Ok(Some(AppError::validation_refused(
                refusal::OidcRefusal::NotLinkedForStepUp,
                "this account has no single sign-on identity to confirm with",
            )));
        }
        Ok(None)
    }

    async fn require_oidc_step_up_allowed(
        &self,
        provider: &OidcProviderRecord,
        user_id: &str,
    ) -> AppResult<()> {
        match self.oidc_step_up_refusal(provider, user_id).await? {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    async fn oidc_account_of_user(
        &self,
        provider: &OidcProviderRecord,
        user_id: &str,
    ) -> AppResult<Option<UserExternalAccount>> {
        Ok(self
            .services
            .identity
            .external_accounts
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .find(|account| {
                account.provider == ExternalAccountProvider::Oidc
                    && account.connection_id == provider.id
            }))
    }

    /// The account a sign-in is for: the linked one, or a new user when the
    /// provider adds them. Applies the provider's groups.
    async fn oidc_account_for_sign_in(
        &self,
        provider: &OidcProviderRecord,
        identity: &VerifiedIdentity,
    ) -> AppResult<String> {
        if let Some(account) = self
            .oidc_account_by_subject(provider, &identity.subject)
            .await?
        {
            return self
                .sign_in_linked_oidc_account(provider, identity, account, false)
                .await;
        }
        if !provider.add_new_users {
            return Err(AppError::unauthorized_reason(
                refusal::OidcRefusal::AccountNotLinked,
                "no Scryer account is linked to this sign-in",
            ));
        }
        let username = self
            .unique_auto_added_username(&new_username_base(identity))
            .await?;
        let now = Utc::now();
        let user = User {
            id: Id::new().0,
            username,
            password_hash: None,
            password_change_required: false,
            account_kind: UserAccountKind::ExternalAutoProvisioned,
            authorization: Default::default(),
        };
        let (_, account) = self
            .services
            .identity
            .external_accounts
            .create_auto_added_user_with_oidc_identity(
                user.clone(),
                scryer_domain::PermissionSet::default(),
                oidc_account(
                    provider,
                    &identity.subject,
                    link_username(identity),
                    identity.name.clone(),
                    &user.id,
                    now,
                ),
                link_issuer(provider),
            )
            .await?;
        self.sign_in_linked_oidc_account(provider, identity, account, true)
            .await
    }

    /// The claim link with this hash, unused and unexpired, for this
    /// provider. Reading it does not use it up.
    async fn usable_claim_link(
        &self,
        provider: &OidcProviderRecord,
        token_hash: &str,
    ) -> AppResult<OidcClaimLink> {
        self.services
            .identity
            .oidc
            .get_claim_link(token_hash, Utc::now())
            .await?
            .filter(|link| link.provider_id == provider.id)
            .ok_or_else(claim_link_invalid)
    }

    /// Join the identity to the user a claim link names. The link is used
    /// up only once the identity is joined; a refused join leaves it for
    /// another try.
    async fn oidc_account_for_claim(
        &self,
        provider: &OidcProviderRecord,
        identity: &VerifiedIdentity,
        token_hash: &str,
    ) -> AppResult<String> {
        let link = self.usable_claim_link(provider, token_hash).await?;
        let account = self
            .link_oidc_identity(
                provider,
                &identity.subject,
                link_username(identity),
                identity.name.clone(),
                &link.user_id,
            )
            .await?;
        // Another use of the same link may have finished first; it joined
        // this same identity or was refused, so the join above stands.
        self.services
            .identity
            .oidc
            .take_claim_link(token_hash, Utc::now())
            .await?;
        self.sign_in_linked_oidc_account(provider, identity, account, false)
            .await
    }

    /// Join the identity to this user's account. Linking the same identity
    /// again changes nothing.
    async fn link_oidc_identity(
        &self,
        provider: &OidcProviderRecord,
        subject: &str,
        username: String,
        display_name: Option<String>,
        user_id: &str,
    ) -> AppResult<UserExternalAccount> {
        if let Some(account) = self.oidc_account_by_subject(provider, subject).await? {
            if account.user_id == user_id {
                return Ok(account);
            }
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::IdentityAlreadyLinked,
                "this sign-in is already linked to another Scryer account",
            ));
        }
        if self
            .oidc_account_of_user(provider, user_id)
            .await?
            .is_some()
        {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::UserAlreadyLinked,
                "this Scryer account is already linked to a single sign-on identity",
            ));
        }
        self.services
            .identity
            .users
            .get_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SecurityReason::UserNotFound,
                    format!("user {user_id}"),
                )
            })?;
        let account = self
            .services
            .identity
            .external_accounts
            .create_or_get_by_oidc_identity(
                oidc_account(
                    provider,
                    subject,
                    username,
                    display_name,
                    user_id,
                    Utc::now(),
                ),
                link_issuer(provider),
            )
            .await?;
        if account.user_id != user_id {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::IdentityAlreadyLinked,
                "this sign-in is already linked to another Scryer account",
            ));
        }
        Ok(account)
    }

    /// Checks the account can sign in, applies the provider's groups, and
    /// records the sign-in on the link. A refused group change refuses the
    /// sign-in and leaves everything as it was.
    async fn sign_in_linked_oidc_account(
        &self,
        provider: &OidcProviderRecord,
        identity: &VerifiedIdentity,
        mut account: UserExternalAccount,
        new_user: bool,
    ) -> AppResult<String> {
        let user = self
            .services
            .identity
            .users
            .get_by_id(&account.user_id)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    refusal::OidcRefusal::AccountNotLinked,
                    "no Scryer account is linked to this sign-in",
                )
            })?;
        if !user.login_status().is_enabled() || account.status == ExternalAccountStatus::Disabled {
            return Err(AppError::unauthorized_reason(
                refusal::OidcRefusal::AccountDisabled,
                "this Scryer account cannot sign in",
            ));
        }
        self.keep_oidc_group_sync(provider, identity, &user.id, new_user)?;
        let now = Utc::now();
        account.status = ExternalAccountStatus::Active;
        account.username = link_username(identity);
        account.display_name = identity.name.clone();
        account.verified_at = Some(now);
        account.last_login_at = Some(now);
        account.updated_at = now;
        self.services
            .identity
            .external_accounts
            .update(account)
            .await?;
        Ok(user.id)
    }

    /// Keep the memberships this identity asks for until the sign-in is let
    /// through. The provider's callback writes none of them: a person who
    /// has signed in at the provider but not yet passed Scryer's second
    /// factor has changed nobody's permissions, their own older sessions
    /// included.
    fn keep_oidc_group_sync(
        &self,
        provider: &OidcProviderRecord,
        identity: &VerifiedIdentity,
        user_id: &str,
        new_user: bool,
    ) -> AppResult<()> {
        let group_ids = identity.groups.groups().map(|groups| {
            let held: HashSet<&str> = groups.iter().map(String::as_str).collect();
            let mut ids: Vec<String> = provider
                .mappings
                .iter()
                .filter(|mapping| held.contains(mapping.provider_group.as_str()))
                .map(|mapping| mapping.group_id.clone())
                .collect();
            ids.sort();
            ids.dedup();
            ids
        });
        let add_manual_group_ids = if new_user {
            provider.starting_group_ids.clone()
        } else {
            Vec::new()
        };
        let sync =
            (group_ids.is_some() || !add_manual_group_ids.is_empty()).then(|| PendingGroupSync {
                provider_id: provider.id.clone(),
                provider_version: provider.version(),
                group_ids,
                add_manual_group_ids,
            });
        self.runtime
            .security
            .oidc
            .keep_group_sync(user_id, sync, unix_now())
            .map_err(keep_refused)
    }

    /// Write the memberships the user's sign-in at the provider asked for.
    /// Called where a single sign-on sign-in is let through: no second
    /// factor is owed, or one has just been passed or enrolled. Nothing
    /// waiting, or provider settings changed since, writes nothing.
    pub(crate) async fn apply_pending_oidc_group_sync(&self, user_id: &str) -> AppResult<()> {
        let Some(sync) = self
            .runtime
            .security
            .oidc
            .take_group_sync(user_id, unix_now())
        else {
            return Ok(());
        };
        let provider = self.services.identity.oidc.get_provider().await?;
        if !provider
            .is_some_and(|provider| provider.enabled && provider.version() == sync.provider_version)
        {
            return Ok(());
        }
        self.sync_oidc_memberships(user_id, sync).await
    }

    /// Make the user's memberships from the provider match the groups
    /// claim, and give a new user the starting groups. Reads first: when
    /// nothing would change, nothing is written and no connection closes.
    /// A removal that would leave no administrator is skipped and logged.
    async fn sync_oidc_memberships(&self, user_id: &str, sync: PendingGroupSync) -> AppResult<()> {
        let PendingGroupSync {
            provider_id,
            group_ids,
            add_manual_group_ids,
            ..
        } = sync;
        let current = self
            .services
            .identity
            .access
            .group_memberships_for_users(&[user_id.to_string()])
            .await?
            .remove(user_id)
            .unwrap_or_default();
        let source = scryer_domain::GroupMembershipSource::Oidc {
            provider_id: provider_id.clone(),
        };
        let mut held: Vec<String> = current
            .iter()
            .filter(|membership| membership.source == source)
            .map(|membership| membership.group_id.clone())
            .collect();
        held.sort();
        held.dedup();
        let manual: HashSet<&str> = current
            .iter()
            .filter(|membership| membership.source == scryer_domain::GroupMembershipSource::Manual)
            .map(|membership| membership.group_id.as_str())
            .collect();
        let oidc_unchanged = group_ids.as_ref().is_none_or(|ids| *ids == held);
        let manual_unchanged = add_manual_group_ids
            .iter()
            .all(|group_id| manual.contains(group_id.as_str()));
        if oidc_unchanged && manual_unchanged {
            return Ok(());
        }
        let change = |group_ids: Option<Vec<String>>| AccessChange::SyncOidcMemberships {
            user_id: user_id.to_string(),
            provider_id: provider_id.clone(),
            group_ids,
            add_manual_group_ids: add_manual_group_ids.clone(),
        };
        let wanted = group_ids.clone();
        match self
            .apply_access_change(
                None,
                change(group_ids),
                GuardRefusals::single_sign_on(),
                false,
            )
            .await
        {
            Ok(_) => Ok(()),
            Err(error)
                if refusal::OidcRefusal::of(&error)
                    == Some(refusal::OidcRefusal::GroupSyncRefused) =>
            {
                // Removing these memberships would leave no administrator.
                // Keep every membership the provider gave before, add the new
                // ones, and let the sign-in go on.
                tracing::warn!(
                    user_id,
                    "single sign-on: removing provider group memberships would leave no administrator; kept them"
                );
                let mut kept = held;
                kept.extend(wanted.unwrap_or_default());
                kept.sort();
                kept.dedup();
                self.apply_access_change(
                    None,
                    change(Some(kept)),
                    GuardRefusals::single_sign_on(),
                    false,
                )
                .await?;
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Trade a sign-in code for the account it signed in, marked as signed
    /// in at the provider. `browser_binding` is the [`CODE_BINDING_COOKIE`]
    /// the request brought: a code works only in the browser that finished
    /// signing in, so a code from someone else's sign-in cannot sign this
    /// browser into their account. It works only while what it was made
    /// under stands: the same provider settings, the identity still linked
    /// to the account, and none of the account's sessions ended since.
    pub async fn complete_oidc_sign_in(
        &self,
        code: &str,
        browser_binding: Option<&str>,
    ) -> AppResult<OidcSignedIn> {
        let Some(CodeOutcome::SignIn {
            user_id,
            browser_binding: expected,
            confirms_protected_change,
            provider_version,
            subject,
            auth_session_version: issued_session_version,
        }) = self.runtime.security.oidc.take_code(code, unix_now())
        else {
            return Err(code_invalid());
        };
        if !browser_binding.is_some_and(|binding| expected.matches(binding)) {
            return Err(AppError::unauthorized_reason(
                refusal::OidcRefusal::SignInOtherBrowser,
                "finish signing in in the browser that started it",
            ));
        }
        let (provider, _) = self.oidc_client().await?;
        if provider.version() != provider_version {
            return Err(code_invalid());
        }
        let mut user = self
            .services
            .identity
            .users
            .get_by_id(&user_id)
            .await?
            .filter(|user| user.login_status().is_enabled())
            .ok_or_else(|| {
                AppError::unauthorized_reason(
                    refusal::OidcRefusal::AccountDisabled,
                    "this Scryer account cannot sign in",
                )
            })?;
        self.oidc_account_by_subject(&provider, &subject)
            .await?
            .filter(|account| {
                account.user_id == user.id && account.status != ExternalAccountStatus::Disabled
            })
            .ok_or_else(code_invalid)?;
        let auth_session_version = self
            .services
            .identity
            .users
            .auth_session_version(&user.id)
            .await?;
        // Confirming at the provider can make it send a logout for its
        // older session, which ends the user's sessions here before the
        // browser is back. A confirmation is a new sign-in of its own, so it
        // outlives that; its link and provider settings still have to stand.
        if !confirms_protected_change && auth_session_version != issued_session_version {
            return Err(code_invalid());
        }
        crate::identity::single_sign_on_person(&mut user);
        self.cache_jwt_signing_key(&user).await?;
        // A factor enrolled since the confirmation started takes over from
        // the provider: the person is signed in, and confirms with it.
        let confirmed_until = if confirms_protected_change
            && self
                .oidc_step_up_refusal(&provider, &user.id)
                .await?
                .is_none()
        {
            Some(self.mfa_freshness_verified_until())
        } else {
            None
        };
        Ok(OidcSignedIn {
            user,
            auth_session_version,
            require_second_factor: provider.require_second_factor,
            confirmed_until,
        })
    }

    /// A ticket that starts linking the actor's account to an identity at
    /// the provider. The caller has already confirmed a recent factor.
    pub async fn start_oidc_link(&self, actor: &User) -> AppResult<String> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        let (provider, _) = self.oidc_client().await?;
        if self
            .oidc_account_of_user(&provider, &actor.id)
            .await?
            .is_some()
        {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::UserAlreadyLinked,
                "this Scryer account is already linked to a single sign-on identity",
            ));
        }
        self.oidc_ticket(OidcFlowPurpose::Link {
            user_id: actor.id.clone(),
        })
    }

    /// Write the link a linking sign-in at the provider found, for the user
    /// who started it. Anyone else's code is refused and links nothing.
    pub async fn complete_oidc_link(&self, actor: &User, code: &str) -> AppResult<()> {
        self.require_actor_capability(actor, ActorCapability::ManageOwnAccount)
            .await?;
        let Some(CodeOutcome::Link {
            user_id,
            provider_version,
            subject,
            username,
            display_name,
        }) = self.runtime.security.oidc.take_code(code, unix_now())
        else {
            return Err(code_invalid());
        };
        if user_id != actor.id {
            return Err(code_invalid());
        }
        let (provider, _) = self.oidc_client().await?;
        if provider.version() != provider_version {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::SignInExpired,
                "the single sign-on settings changed; start again",
            ));
        }
        self.link_oidc_identity(&provider, &subject, username, display_name, &user_id)
            .await?;
        Ok(())
    }

    /// A ticket that starts using an administrator's claim link. The claim
    /// token stays out of every address: the sign-in page reads it from the
    /// fragment and trades it here. The link is not used up yet.
    pub async fn start_oidc_claim(&self, token: &str) -> AppResult<String> {
        let (provider, _) = self.oidc_client().await?;
        let token_hash = self.oauth_token_hash("oidc_claim", token.trim());
        self.usable_claim_link(&provider, &token_hash).await?;
        self.oidc_ticket(OidcFlowPurpose::Claim { token_hash })
    }

    /// A ticket that starts confirming a protected change at the provider,
    /// then returns to `return_to`.
    pub async fn start_oidc_step_up(
        &self,
        actor: &User,
        return_to: Option<&str>,
    ) -> AppResult<String> {
        let return_to = check_return_path(return_to)?;
        let (provider, _) = self.oidc_client().await?;
        self.require_oidc_step_up_allowed(&provider, &actor.id)
            .await?;
        self.oidc_ticket(OidcFlowPurpose::StepUp {
            user_id: actor.id.clone(),
            return_to,
        })
    }

    fn oidc_ticket(&self, purpose: OidcFlowPurpose) -> AppResult<String> {
        let ticket = random_token()?;
        self.runtime
            .security
            .oidc
            .keep_ticket(ticket.clone(), purpose, unix_now())
            .map_err(keep_refused)?;
        Ok(ticket)
    }

    /// A single-use link that joins a user's provider identity to their
    /// account, and when it stops working. It opens the sign-in page.
    pub async fn create_oidc_claim_link(
        &self,
        actor: &User,
        user_id: &str,
    ) -> AppResult<(String, chrono::DateTime<Utc>)> {
        self.require_app_permission(actor, AppPermission::ManageUsers)
            .await?;
        let provider = self
            .services
            .identity
            .oidc
            .get_provider()
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OidcRefusal::ProviderNotConfigured,
                    "no single sign-on provider is set up",
                )
            })?;
        self.services
            .identity
            .users
            .get_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SecurityReason::UserNotFound,
                    format!("user {user_id}"),
                )
            })?;
        self.require_may_manage_user(actor, user_id).await?;
        if self
            .oidc_account_of_user(&provider, user_id)
            .await?
            .is_some()
        {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::UserAlreadyLinked,
                "this Scryer account is already linked to a single sign-on identity",
            ));
        }
        let base = self.oidc_app_base_url()?;
        let token = random_token()?;
        let now = Utc::now();
        let expires_at = now + Duration::hours(CLAIM_LINK_TTL_HOURS);
        self.services
            .identity
            .oidc
            .create_claim_link(
                &OidcClaimLink {
                    id: Id::new().0,
                    provider_id: provider.id,
                    user_id: user_id.to_string(),
                    token_hash: self.oauth_token_hash("oidc_claim", &token),
                    created_at: now,
                    expires_at,
                },
                now,
            )
            .await?;
        // The sign-in page reads the token from the fragment, which never
        // reaches a server log, and starts the flow when the person asks.
        Ok((
            format!("{base}{SIGN_IN_PATH}#oidc_claim={token}"),
            expires_at,
        ))
    }

    /// Where to send the browser to also sign out at the provider, for a
    /// session that signed in there. `None` for any other session, or when
    /// the provider offers no sign-out.
    pub async fn oidc_sign_out_url(&self, actor: &User) -> Option<String> {
        if actor.caller().authentication != CallerAuthentication::SingleSignOnSession {
            return None;
        }
        let (_, client) = self.oidc_client().await.ok()?;
        let after = format!("{}{SIGN_IN_PATH}", self.oidc_app_base_url().ok()?);
        match client
            .provider
            .logout_url(
                &client.http,
                &LogoutRequest {
                    id_token_hint: None,
                    post_logout_redirect_uri: Some(&after),
                    state: None,
                },
                SystemTime::now(),
            )
            .await
        {
            Ok(url) => Some(url.to_string()),
            Err(OAuthError::LogoutNotSupported) => None,
            Err(error) => {
                tracing::warn!(
                    reason = error.reason().code(),
                    "provider sign-out address unavailable"
                );
                None
            }
        }
    }

    /// Back-channel logout: end every session of the user the token names.
    /// Answers the same whether or not such a user exists. API keys keep
    /// working.
    pub async fn oidc_back_channel_logout(&self, logout_token: &str) -> AppResult<()> {
        let (provider, client) = self.oidc_client().await?;
        let logout = client
            .provider
            .verify_logout_token(&client.http, logout_token, SystemTime::now())
            .await
            .map_err(|error| protocol_refusal(&error))?;
        let subject = logout
            .require_subject()
            .map_err(|error| protocol_refusal(&error))?
            .to_string();
        match self.runtime.security.oidc.remember_logout_token(
            &logout.issuer,
            &logout.token_id,
            logout.remember_until(),
            unix_now(),
        ) {
            Ok(true) => {}
            Ok(false) => {
                return Err(AppError::validation_refused(
                    refusal::OidcRefusal::LogoutTokenReplayed,
                    "this logout token was already used",
                ));
            }
            Err(_) => {
                return Err(AppError::validation_refused(
                    refusal::OidcRefusal::LogoutBusy,
                    "too many logout requests; try again shortly",
                ));
            }
        }
        let Some(account) = self.oidc_account_by_subject(&provider, &subject).await? else {
            return Ok(());
        };
        let Some(user) = self
            .services
            .identity
            .users
            .get_by_id(&account.user_id)
            .await?
        else {
            return Ok(());
        };
        self.rotate_auth_session_after_factor_change(&user).await?;
        self.runtime
            .security
            .connection_revocation
            .revoke(std::slice::from_ref(&user.id));
        Ok(())
    }
}

/// Refuses a sign-in whose groups claim lists more groups than Scryer
/// accepts, or that lacks the required group. A claim that is missing or
/// not a list of strings leaves memberships as they are, and cannot show
/// the required group.
fn check_groups_claim(provider: &OidcProviderRecord, identity: &VerifiedIdentity) -> AppResult<()> {
    match &identity.groups {
        GroupsClaim::TooMany { count } => {
            return Err(AppError::validation_refused(
                refusal::OidcRefusal::GroupsClaimTooMany,
                format!("the provider sent {count} groups, more than Scryer accepts"),
            ));
        }
        GroupsClaim::Malformed(problem) => {
            // Treated as a missing claim: memberships stay as they are, so a
            // wrongly configured provider cannot remove everyone's access.
            tracing::warn!(
                ?problem,
                "single sign-on: the groups claim is not a list of strings; memberships left as they are"
            );
        }
        GroupsClaim::Absent | GroupsClaim::Present { .. } => {}
    }
    if let Some(required) = provider.required_group.as_deref()
        && !identity
            .groups
            .groups()
            .is_some_and(|groups| groups.iter().any(|group| group == required))
    {
        return Err(AppError::unauthorized_reason(
            refusal::OidcRefusal::RequiredGroupMissing,
            "you are not in the group single sign-on requires",
        ));
    }
    Ok(())
}

fn oidc_account(
    provider: &OidcProviderRecord,
    subject: &str,
    username: String,
    display_name: Option<String>,
    user_id: &str,
    now: chrono::DateTime<Utc>,
) -> UserExternalAccount {
    UserExternalAccount {
        id: Id::new().0,
        user_id: user_id.to_string(),
        provider: ExternalAccountProvider::Oidc,
        connection_id: provider.id.clone(),
        external_user_id: Some(subject.to_string()),
        username,
        display_name,
        avatar_url: None,
        status: ExternalAccountStatus::Active,
        verified_at: Some(now),
        last_login_at: Some(now),
        created_at: now,
        updated_at: now,
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn a_return_path_must_stay_inside_the_app() {
        assert_eq!(check_return_path(None).unwrap(), "/");
        assert_eq!(check_return_path(Some("")).unwrap(), "/");
        assert_eq!(
            check_return_path(Some("/movies?view=grid")).unwrap(),
            "/movies?view=grid"
        );
        for bad in [
            "https://evil.example/",
            "//evil.example/",
            "/\\evil.example",
            "movies",
            "/movies#x",
            "/a\nb",
        ] {
            assert_eq!(
                check_return_path(Some(bad)).unwrap_err().reason(),
                Some(refusal::OidcRefusal::ReturnPathInvalid.code()),
                "{bad}"
            );
        }
    }

    fn identity(groups: GroupsClaim) -> VerifiedIdentity {
        VerifiedIdentity {
            issuer: "https://idp.example".into(),
            subject: "sub".into(),
            name: Some("Pat Doe".into()),
            username: None,
            email: Some("pat@example.invalid".into()),
            email_verified: Some(false),
            groups,
            auth_time: None,
            session_id: None,
            used_userinfo: false,
        }
    }

    fn provider(required_group: Option<&str>) -> OidcProviderRecord {
        OidcProviderRecord {
            id: "p".into(),
            display_name: "Provider".into(),
            enabled: true,
            issuer: "https://idp.example".into(),
            client_id: "c".into(),
            client_secret: "s".into(),
            extra_scopes: Vec::new(),
            groups_claim: "groups".into(),
            required_group: required_group.map(str::to_string),
            add_new_users: false,
            ca_certificate_pem: None,
            require_second_factor: false,
            callback_url: "https://scryer.example/auth/oidc/callback".into(),
            starting_group_ids: Vec::new(),
            mappings: Vec::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn only_an_oversized_groups_claim_refuses_the_sign_in() {
        let reason = |groups| {
            check_groups_claim(&provider(None), &identity(groups))
                .err()
                .and_then(|error| error.reason())
        };
        assert_eq!(
            reason(GroupsClaim::TooMany { count: 20_000 }),
            Some(refusal::OidcRefusal::GroupsClaimTooMany.code())
        );
        assert_eq!(
            reason(GroupsClaim::Malformed(
                scryer_media_auth::oidc::claims::GroupsClaimProblem::NotAList
            )),
            None
        );
        assert_eq!(reason(GroupsClaim::Absent), None);
    }

    #[test]
    fn a_required_group_must_be_in_a_present_claim() {
        let present = |groups: &[&str]| GroupsClaim::Present {
            groups: groups.iter().map(|g| g.to_string()).collect(),
            skipped: 0,
        };
        let required = provider(Some("scryer-users"));
        assert!(check_groups_claim(&required, &identity(present(&["scryer-users"]))).is_ok());
        for groups in [
            present(&["Scryer-Users"]),
            present(&[]),
            GroupsClaim::Absent,
            GroupsClaim::Malformed(scryer_media_auth::oidc::claims::GroupsClaimProblem::NotAList),
        ] {
            assert_eq!(
                check_groups_claim(&required, &identity(groups))
                    .unwrap_err()
                    .reason(),
                Some(refusal::OidcRefusal::RequiredGroupMissing.code())
            );
        }
    }

    #[test]
    fn a_new_username_prefers_the_username_then_the_name_then_the_email() {
        let mut person = identity(GroupsClaim::Absent);
        assert_eq!(new_username_base(&person), "Pat Doe");
        person.username = Some("pat".into());
        assert_eq!(new_username_base(&person), "pat");
        person.username = Some("  ".into());
        person.name = None;
        assert_eq!(new_username_base(&person), "pat@example.invalid");
        person.email = None;
        assert_eq!(new_username_base(&person), "sso-user");
    }
}
