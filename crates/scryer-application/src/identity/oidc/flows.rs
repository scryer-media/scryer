//! What single sign-on keeps between requests, in memory: the provider
//! client, sign-ins waiting for the provider, one-time codes the browser
//! trades for a session, and logout tokens already accepted. Connections to a
//! Weaver waiting for its answer are kept beside them. Nothing here outlives
//! the process; a restart asks people waiting on the other side to start
//! again.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use scryer_media_auth::oidc::{OidcProvider, PendingSignIn};
use scryer_outbound_http::OAuthTransport;

use crate::integration::weaver_link::PendingWeaverLink;

/// How long a started sign-in waits for the provider, in seconds.
pub const FLOW_TTL_SECS: i64 = 10 * 60;
/// The most sign-ins waiting for the provider at once.
pub const MAX_PENDING_FLOWS: usize = 1_024;
/// The most sign-ins one client address may have waiting at once, so a few
/// addresses cannot fill the table for everyone.
pub const MAX_PENDING_FLOWS_PER_CLIENT: usize = 16;
/// How long a ticket from GraphQL waits for the browser to open the start
/// address, in seconds.
pub const TICKET_TTL_SECS: i64 = 2 * 60;
/// How long a one-time code waits to be traded, in seconds.
pub const CODE_TTL_SECS: i64 = 2 * 60;
/// The most tickets, or one-time codes, held at once.
pub const MAX_PENDING_CODES: usize = 1_024;
/// How long the group memberships a sign-in asks for wait for it to be let
/// through, in seconds: the code, a second-factor prompt, a first enrollment.
/// One that runs out changes nothing; the next sign-in asks again.
pub const GROUP_SYNC_TTL_SECS: i64 = 30 * 60;
/// The most users with group memberships waiting at once.
pub const MAX_PENDING_GROUP_SYNCS: usize = 16_384;
/// The most accepted logout token ids remembered at once.
pub const MAX_SEEN_LOGOUT_TOKENS: usize = 4_096;

/// What a sign-in at the provider is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OidcFlowPurpose {
    /// Sign in, then open this in-app path.
    SignIn { return_to: String },
    /// Join the identity to the account an administrator's claim link names.
    Claim { token_hash: String },
    /// Join the identity to this signed-in user's account.
    Link { user_id: String },
    /// Confirm a protected change as this user, then open this in-app path.
    StepUp { user_id: String, return_to: String },
}

/// A sign-in waiting for the provider's callback.
pub(crate) struct PendingFlow {
    pub purpose: OidcFlowPurpose,
    /// The address the sign-in was started from.
    pub client: IpAddr,
    pub pending: PendingSignIn,
    /// The value of the browser's flow cookie; the callback must bring it.
    pub browser_binding: scryer_media_auth::Secret,
    /// The provider settings the flow was started under.
    pub provider_version: String,
    pub created_at: i64,
}

/// What a one-time code leads to.
#[derive(Clone, Debug)]
pub(crate) enum CodeOutcome {
    /// A session for this user, for the browser holding the binding
    /// cookie the callback set.
    SignIn {
        user_id: String,
        browser_binding: scryer_media_auth::Secret,
        /// The person signed in again at the provider just now to confirm
        /// a protected change, so the session starts with it confirmed.
        confirms_protected_change: bool,
        /// The provider settings the identity was verified under.
        provider_version: String,
        /// The identity that signed in, linked to the user then.
        subject: String,
        /// The user's session version when the code was made.
        auth_session_version: Option<String>,
    },
    /// Join this identity at the provider to this user's account, once that
    /// user, signed in, asks for it.
    Link {
        user_id: String,
        /// The provider settings the identity was verified under.
        provider_version: String,
        subject: String,
        username: String,
        display_name: Option<String>,
    },
}

/// The group memberships a verified identity asks for. Kept from the
/// provider's callback until the sign-in is let through, so that signing in
/// at the provider alone changes nobody's permissions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PendingGroupSync {
    pub provider_id: String,
    /// The provider settings the identity was verified under.
    pub provider_version: String,
    /// The groups the claim maps to. `None` leaves the provider's
    /// memberships as they are.
    pub group_ids: Option<Vec<String>>,
    /// Starting groups of a user this sign-in added.
    pub add_manual_group_ids: Vec<String>,
}

struct Expiring<T> {
    value: T,
    expires_at: i64,
}

#[derive(Default)]
struct State {
    flows: HashMap<String, PendingFlow>,
    weaver_links: HashMap<String, PendingWeaverLink>,
    tickets: HashMap<String, Expiring<OidcFlowPurpose>>,
    codes: HashMap<String, Expiring<CodeOutcome>>,
    /// By user: the newest sign-in's memberships replace an older one's.
    group_syncs: HashMap<String, Expiring<PendingGroupSync>>,
    seen_logout_tokens: HashMap<(String, String), i64>,
}

/// The protocol client for one version of the provider's settings, and the
/// transport its requests take.
pub(crate) struct OidcClient {
    pub provider: OidcProvider,
    pub http: OAuthTransport,
}

/// The provider client and its settings version, rebuilt when settings
/// change.
pub(crate) struct CachedProvider {
    pub version: String,
    pub client: Arc<OidcClient>,
}

/// Single sign-on state for one process.
#[derive(Clone, Default)]
pub struct OidcRuntime {
    state: Arc<Mutex<State>>,
    provider: Arc<Mutex<Option<Arc<CachedProvider>>>>,
}

/// Why something could not be kept.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum KeepRefusal {
    Full,
    /// This client address already has as many sign-ins waiting as it may.
    ClientFull,
}

fn is_waiting(created_at: i64, now: i64) -> bool {
    now - created_at < FLOW_TTL_SECS && created_at <= now
}

impl OidcRuntime {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn cached_provider(&self, version: &str) -> Option<Arc<CachedProvider>> {
        self.provider
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .filter(|cached| cached.version == version)
            .cloned()
    }

    pub(crate) fn cache_provider(&self, cached: Arc<CachedProvider>) {
        *self
            .provider
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(cached);
    }

    /// Forget the provider client and every sign-in started under other
    /// settings.
    pub(crate) fn forget_provider(&self) {
        *self
            .provider
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }

    pub(crate) fn keep_flow(
        &self,
        state_value: String,
        flow: PendingFlow,
        now: i64,
    ) -> Result<(), KeepRefusal> {
        let mut state = self.state();
        state
            .flows
            .retain(|_, flow| is_waiting(flow.created_at, now));
        if state.flows.len() >= MAX_PENDING_FLOWS {
            return Err(KeepRefusal::Full);
        }
        let client = flow.client.to_canonical();
        let from_client = state
            .flows
            .values()
            .filter(|waiting| waiting.client.to_canonical() == client)
            .count();
        if from_client >= MAX_PENDING_FLOWS_PER_CLIENT {
            return Err(KeepRefusal::ClientFull);
        }
        state.flows.insert(state_value, flow);
        Ok(())
    }

    /// Takes the flow named by `state_value`, once. An expired flow is
    /// dropped and not returned.
    pub(crate) fn take_flow(&self, state_value: &str, now: i64) -> Option<PendingFlow> {
        let flow = self.state().flows.remove(state_value)?;
        is_waiting(flow.created_at, now).then_some(flow)
    }

    /// Keeps a started connection to a Weaver. A person has one waiting per
    /// download client: starting again replaces it.
    pub(crate) fn keep_weaver_link(
        &self,
        state_value: String,
        pending: PendingWeaverLink,
        now: i64,
    ) -> Result<(), KeepRefusal> {
        let mut state = self.state();
        state.weaver_links.retain(|_, waiting| {
            is_waiting(waiting.created_at, now)
                && (waiting.user_id != pending.user_id
                    || waiting.download_client_id != pending.download_client_id)
        });
        if state.weaver_links.len() >= MAX_PENDING_FLOWS {
            return Err(KeepRefusal::Full);
        }
        state.weaver_links.insert(state_value, pending);
        Ok(())
    }

    /// Takes the connection named by `state_value`, once. An expired one is
    /// dropped and not returned.
    pub(crate) fn take_weaver_link(
        &self,
        state_value: &str,
        now: i64,
    ) -> Option<PendingWeaverLink> {
        let pending = self.state().weaver_links.remove(state_value)?;
        is_waiting(pending.created_at, now).then_some(pending)
    }

    pub(crate) fn keep_ticket(
        &self,
        ticket: String,
        purpose: OidcFlowPurpose,
        now: i64,
    ) -> Result<(), KeepRefusal> {
        let mut state = self.state();
        state.tickets.retain(|_, entry| entry.expires_at > now);
        if state.tickets.len() >= MAX_PENDING_CODES {
            return Err(KeepRefusal::Full);
        }
        state.tickets.insert(
            ticket,
            Expiring {
                value: purpose,
                expires_at: now + TICKET_TTL_SECS,
            },
        );
        Ok(())
    }

    pub(crate) fn take_ticket(&self, ticket: &str, now: i64) -> Option<OidcFlowPurpose> {
        let entry = self.state().tickets.remove(ticket)?;
        (entry.expires_at > now).then_some(entry.value)
    }

    pub(crate) fn keep_code(
        &self,
        code: String,
        outcome: CodeOutcome,
        now: i64,
    ) -> Result<(), KeepRefusal> {
        let mut state = self.state();
        state.codes.retain(|_, entry| entry.expires_at > now);
        if state.codes.len() >= MAX_PENDING_CODES {
            return Err(KeepRefusal::Full);
        }
        state.codes.insert(
            code,
            Expiring {
                value: outcome,
                expires_at: now + CODE_TTL_SECS,
            },
        );
        Ok(())
    }

    pub(crate) fn take_code(&self, code: &str, now: i64) -> Option<CodeOutcome> {
        let entry = self.state().codes.remove(code)?;
        (entry.expires_at > now).then_some(entry.value)
    }

    /// Replaces what waits for `user_id` with `sync`, or with nothing: the
    /// newest verified identity is the only one that counts.
    pub(crate) fn keep_group_sync(
        &self,
        user_id: &str,
        sync: Option<PendingGroupSync>,
        now: i64,
    ) -> Result<(), KeepRefusal> {
        let mut state = self.state();
        state.group_syncs.remove(user_id);
        let Some(sync) = sync else {
            return Ok(());
        };
        state.group_syncs.retain(|_, entry| entry.expires_at > now);
        if state.group_syncs.len() >= MAX_PENDING_GROUP_SYNCS {
            return Err(KeepRefusal::Full);
        }
        state.group_syncs.insert(
            user_id.to_string(),
            Expiring {
                value: sync,
                expires_at: now + GROUP_SYNC_TTL_SECS,
            },
        );
        Ok(())
    }

    pub(crate) fn take_group_sync(&self, user_id: &str, now: i64) -> Option<PendingGroupSync> {
        let entry = self.state().group_syncs.remove(user_id)?;
        (entry.expires_at > now).then_some(entry.value)
    }

    /// Records a logout token id until `remember_until`. Refuses one already
    /// recorded, and refuses when the store is full of ids still in force.
    pub(crate) fn remember_logout_token(
        &self,
        issuer: &str,
        token_id: &str,
        remember_until: i64,
        now: i64,
    ) -> Result<bool, KeepRefusal> {
        let mut state = self.state();
        let key = (issuer.to_string(), token_id.to_string());
        if state
            .seen_logout_tokens
            .get(&key)
            .is_some_and(|until| *until >= now)
        {
            return Ok(false);
        }
        state.seen_logout_tokens.retain(|_, until| *until >= now);
        if state.seen_logout_tokens.len() >= MAX_SEEN_LOGOUT_TOKENS {
            return Err(KeepRefusal::Full);
        }
        state.seen_logout_tokens.insert(key, remember_until);
        Ok(true)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_traded_once_and_not_after_it_expires() {
        let runtime = OidcRuntime::default();
        let outcome = CodeOutcome::SignIn {
            user_id: "u".into(),
            browser_binding: scryer_media_auth::Secret::new("b".to_string()),
            confirms_protected_change: true,
            provider_version: "p".into(),
            subject: "s".into(),
            auth_session_version: None,
        };
        runtime.keep_code("a".into(), outcome.clone(), 100).unwrap();
        assert!(matches!(
            runtime.take_code("a", 101),
            Some(CodeOutcome::SignIn { user_id, confirms_protected_change: true, .. })
                if user_id == "u"
        ));
        assert!(runtime.take_code("a", 101).is_none());

        runtime.keep_code("b".into(), outcome, 100).unwrap();
        assert!(runtime.take_code("b", 100 + CODE_TTL_SECS).is_none());
    }

    #[test]
    fn waiting_group_memberships_are_the_newest_taken_once_and_expire() {
        let runtime = OidcRuntime::default();
        let sync = |group: &str| PendingGroupSync {
            provider_id: "p".into(),
            provider_version: "v".into(),
            group_ids: Some(vec![group.to_string()]),
            add_manual_group_ids: Vec::new(),
        };
        runtime
            .keep_group_sync("u", Some(sync("old")), 100)
            .unwrap();
        runtime
            .keep_group_sync("u", Some(sync("new")), 101)
            .unwrap();
        assert_eq!(runtime.take_group_sync("u", 102), Some(sync("new")));
        assert!(runtime.take_group_sync("u", 102).is_none());

        // A sign-in that asks for nothing drops what an older one asked for.
        runtime
            .keep_group_sync("u", Some(sync("old")), 100)
            .unwrap();
        runtime.keep_group_sync("u", None, 101).unwrap();
        assert!(runtime.take_group_sync("u", 102).is_none());

        runtime
            .keep_group_sync("u", Some(sync("late")), 100)
            .unwrap();
        assert!(
            runtime
                .take_group_sync("u", 100 + GROUP_SYNC_TTL_SECS)
                .is_none()
        );
    }

    #[test]
    fn a_logout_token_id_is_accepted_once_while_remembered() {
        let runtime = OidcRuntime::default();
        assert_eq!(runtime.remember_logout_token("i", "j", 200, 100), Ok(true));
        assert_eq!(runtime.remember_logout_token("i", "j", 200, 150), Ok(false));
        assert_eq!(
            runtime.remember_logout_token("other", "j", 200, 150),
            Ok(true)
        );
        assert_eq!(runtime.remember_logout_token("i", "j", 400, 201), Ok(true));
    }

    #[test]
    fn tickets_stop_at_the_limit_until_old_ones_expire() {
        let runtime = OidcRuntime::default();
        let purpose = OidcFlowPurpose::Link {
            user_id: "u".into(),
        };
        for index in 0..MAX_PENDING_CODES {
            runtime
                .keep_ticket(format!("t{index}"), purpose.clone(), 100)
                .unwrap();
        }
        assert_eq!(
            runtime.keep_ticket("over".into(), purpose.clone(), 100),
            Err(KeepRefusal::Full)
        );
        assert_eq!(
            runtime.keep_ticket("later".into(), purpose, 100 + TICKET_TTL_SECS),
            Ok(())
        );
    }

    #[test]
    fn one_client_address_cannot_hold_more_than_its_share_of_sign_ins() {
        let runtime = OidcRuntime::default();
        let flow = |client: IpAddr| PendingFlow {
            purpose: OidcFlowPurpose::SignIn {
                return_to: "/".into(),
            },
            client,
            pending: PendingSignIn {
                state: scryer_media_auth::Secret::new("s"),
                nonce: scryer_media_auth::Secret::new("n"),
                code_verifier: scryer_media_auth::Secret::new("v"),
                redirect_uri: "https://scryer.example/auth/oidc/callback".parse().unwrap(),
                max_age: None,
                min_auth_time: None,
            },
            browser_binding: scryer_media_auth::Secret::new("b"),
            provider_version: "v".into(),
            created_at: 100,
        };
        let busy: IpAddr = "192.0.2.1".parse().unwrap();
        let other: IpAddr = "192.0.2.2".parse().unwrap();
        for index in 0..MAX_PENDING_FLOWS_PER_CLIENT {
            runtime
                .keep_flow(format!("s{index}"), flow(busy), 100)
                .unwrap();
        }
        assert_eq!(
            runtime.keep_flow("over".into(), flow(busy), 100),
            Err(KeepRefusal::ClientFull)
        );
        // The same address written as IPv4-mapped IPv6 counts as the same.
        assert_eq!(
            runtime.keep_flow(
                "mapped".into(),
                flow("::ffff:192.0.2.1".parse().unwrap()),
                100
            ),
            Err(KeepRefusal::ClientFull)
        );
        assert_eq!(runtime.keep_flow("other".into(), flow(other), 100), Ok(()));
    }
}
