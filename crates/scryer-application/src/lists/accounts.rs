//! Owner-only provider accounts and short-lived, single-use linking sessions.
use super::account_transport::*;
use super::privacy::ensure_account_owner;
use super::refusal::{self, refused};
use crate::{AppError, AppResult, AppUseCase, plugin_codes};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use scryer_domain::{
    Id, ListAccountCredential, ListPolicy, User, UserListAccount, UserListAccountStatus,
};
use scryer_plugin_sdk::{
    LIST_CREDENTIAL_TYPE_API_KEY, ListAccountFlow, ListCredential, ListMemberKeyUse,
    ListPluginAccountResponse, ListProviderAuth, PluginDescriptor, PluginErrorCode, PluginResult,
};
use std::collections::{BTreeMap, HashMap};
use tokio::sync::Mutex;

const MAX_LINK_SESSIONS: usize = 1024;
const LINK_TTL_SECONDS: i64 = 600;
/// Longest key a member may supply for their own account.
const MAX_MEMBER_KEY_BYTES: usize = 4096;
/// How long a rate-limited link waits before the provider is asked again,
/// whatever pace the browser polls at.
const RATE_LIMITED_PAUSE_SECONDS: i64 = 30;
/// Linked records kept per member only to replay an answer whose response was
/// lost; the oldest goes first.
const LINKED_RECORDS_PER_OWNER: usize = 4;
/// First pause after a failed renewal; each further failure doubles it.
const REFRESH_BACKOFF_FIRST_SECONDS: i64 = 5 * 60;
/// Longest pause between renewal attempts.
const REFRESH_BACKOFF_MAX_SECONDS: i64 = 6 * 60 * 60;
/// Accounts whose renewal pause is remembered. Beyond this the entries whose
/// pause has passed are dropped, then the oldest pauses.
const MAX_REFRESH_BACKOFFS: usize = 4096;
/// A credential that has failed to renew this many times in a row, over at
/// least `REFRESH_FAILURE_MIN_SPAN_HOURS`, is treated as gone even though no
/// provider said so. With the backoff above this takes about 40 hours.
const REFRESH_FAILURE_LIMIT: u32 = 12;
const REFRESH_FAILURE_MIN_SPAN_HOURS: i64 = 36;
/// Fixed pause after a renewal that failed short of the provider: on Scryer's
/// side of the wire or at the relay.
const LOCAL_FAILURE_PAUSE_SECONDS: i64 = 60;
/// Saves of a renewed credential tried before it is kept in memory instead.
const RENEWED_SAVE_ATTEMPTS: usize = 3;
/// How long an interactive read waits for the account lock, and then for a
/// renewal, before answering that the account is still refreshing.
const INTERACTIVE_LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(5);
const INTERACTIVE_REFRESH_WAIT: std::time::Duration = std::time::Duration::from_secs(15);
/// How long an unlink waits behind an in-flight renewal.
const UNLINK_LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(10);
/// The pause suggested to a caller told that the account is still refreshing.
const REFRESHING_RETRY_AFTER: std::time::Duration = std::time::Duration::from_secs(30);
/// How long the lists a provider reported for an account answer later reads
/// of that account. Reading an account straight after linking it, or opening
/// it again inside this window, asks the provider nothing.
pub(crate) const ACCOUNT_SOURCES_FRESH_SECONDS: i64 = 300;

pub struct ListAccountRuntime {
    /// Held only for map edits, never across an await, so a dropped poll can
    /// release its claim synchronously.
    sessions: std::sync::Mutex<HashMap<String, LinkSession>>,
    /// Orders linked records so the oldest is evicted first.
    linked_order: std::sync::atomic::AtomicU64,
    /// Fixed stripes bound coordination memory while separating most accounts.
    operations: [std::sync::Arc<Mutex<()>>; 64],
    links: Mutex<()>,
    revocations: std::sync::Arc<tokio::sync::Semaphore>,
    /// In-memory renewal pauses by account id, cleared on success. A restart
    /// forgets them; the persisted failure count still bounds the retries.
    refresh_backoffs: std::sync::Mutex<HashMap<String, RefreshBackoff>>,
    /// Renewed credentials whose save failed, by account id. The provider has
    /// already spent the stored grant, so each is saved before anything else
    /// is done with its account. A restart forgets them.
    unsaved_renewals: std::sync::Mutex<HashMap<String, UnsavedRenewal>>,
    /// What the provider last reported each account holds, by account id, and
    /// when it was read. A restart forgets them.
    account_sources: std::sync::Mutex<HashMap<String, (DateTime<Utc>, ListPluginAccountResponse)>>,
}
/// A renewed account that could not be saved, and the stored credential its
/// renewal spent.
struct UnsavedRenewal {
    renewed: UserListAccount,
    spent: ListAccountCredential,
}
#[derive(Clone, Copy)]
struct RefreshBackoff {
    failures: u32,
    next_attempt_at: DateTime<Utc>,
    rate_limited: bool,
}
impl Default for ListAccountRuntime {
    fn default() -> Self {
        Self {
            sessions: std::sync::Mutex::new(HashMap::new()),
            linked_order: std::sync::atomic::AtomicU64::new(0),
            operations: std::array::from_fn(|_| std::sync::Arc::new(Mutex::new(()))),
            links: Mutex::new(()),
            revocations: std::sync::Arc::new(tokio::sync::Semaphore::new(16)),
            refresh_backoffs: std::sync::Mutex::new(HashMap::new()),
            unsaved_renewals: std::sync::Mutex::new(HashMap::new()),
            account_sources: std::sync::Mutex::new(HashMap::new()),
        }
    }
}
impl ListAccountRuntime {
    fn stripe(&self, id: &str) -> std::sync::Arc<Mutex<()>> {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        id.hash(&mut hash);
        self.operations[(hash.finish() as usize) % self.operations.len()].clone()
    }
    pub(crate) async fn lock_account(&self, id: &str) -> tokio::sync::OwnedMutexGuard<()> {
        self.stripe(id).lock_owned().await
    }
    /// The account lock, or `None` when it is still held after `wait`.
    async fn lock_account_within(
        &self,
        id: &str,
        wait: std::time::Duration,
    ) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        tokio::time::timeout(wait, self.stripe(id).lock_owned())
            .await
            .ok()
    }
    /// The active renewal pause for `id`, if any.
    fn refresh_backoff(&self, id: &str, now: DateTime<Utc>) -> Option<RefreshBackoff> {
        let backoffs = self
            .refresh_backoffs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        backoffs
            .get(id)
            .filter(|backoff| backoff.next_attempt_at > now)
            .copied()
    }
    /// Record a failed renewal and return the pause before the next attempt.
    fn record_refresh_failure(
        &self,
        id: &str,
        now: DateTime<Utc>,
        retry_after: Option<std::time::Duration>,
        rate_limited: bool,
    ) -> RefreshBackoff {
        let mut backoffs = self
            .refresh_backoffs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if backoffs.len() >= MAX_REFRESH_BACKOFFS && !backoffs.contains_key(id) {
            backoffs.retain(|_, backoff| backoff.next_attempt_at > now);
            if backoffs.len() >= MAX_REFRESH_BACKOFFS
                && let Some(oldest) = backoffs
                    .iter()
                    .min_by_key(|(_, backoff)| backoff.next_attempt_at)
                    .map(|(key, _)| key.clone())
            {
                backoffs.remove(&oldest);
            }
        }
        let failures = backoffs
            .get(id)
            .map_or(1, |backoff| backoff.failures.saturating_add(1));
        let exponent = failures.saturating_sub(1).min(16);
        let pause = REFRESH_BACKOFF_FIRST_SECONDS
            .saturating_mul(1_i64 << exponent)
            .min(REFRESH_BACKOFF_MAX_SECONDS);
        let requested = retry_after
            .and_then(|delay| i64::try_from(delay.as_secs()).ok())
            .unwrap_or(0);
        let backoff = RefreshBackoff {
            failures,
            next_attempt_at: now + Duration::seconds(pause.max(requested)),
            rate_limited,
        };
        backoffs.insert(id.to_owned(), backoff);
        backoff
    }
    /// A short fixed pause that leaves the failure count where it was.
    fn pause_refresh(&self, id: &str, now: DateTime<Utc>) -> RefreshBackoff {
        let mut backoffs = self
            .refresh_backoffs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if backoffs.len() >= MAX_REFRESH_BACKOFFS && !backoffs.contains_key(id) {
            backoffs.retain(|_, backoff| backoff.next_attempt_at > now);
        }
        let failures = backoffs.get(id).map_or_default(|backoff| backoff.failures);
        let backoff = RefreshBackoff {
            failures,
            next_attempt_at: now + Duration::seconds(LOCAL_FAILURE_PAUSE_SECONDS),
            rate_limited: false,
        };
        if backoffs.len() < MAX_REFRESH_BACKOFFS || backoffs.contains_key(id) {
            backoffs.insert(id.to_owned(), backoff);
        }
        backoff
    }
    pub(crate) fn clear_refresh_backoff(&self, id: &str) {
        self.refresh_backoffs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
    }
    /// What the provider reported for `id` recently enough to answer with.
    fn recent_account_sources(
        &self,
        id: &str,
        now: DateTime<Utc>,
    ) -> Option<ListPluginAccountResponse> {
        let sources = self
            .account_sources
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        sources
            .get(id)
            .filter(|(read_at, _)| account_sources_fresh(*read_at, now))
            .map(|(_, sources)| sources.clone())
    }
    fn remember_account_sources(
        &self,
        id: &str,
        sources: &ListPluginAccountResponse,
        now: DateTime<Utc>,
    ) {
        let mut kept = self
            .account_sources
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        kept.retain(|_, (read_at, _)| account_sources_fresh(*read_at, now));
        kept.insert(id.to_owned(), (now, sources.clone()));
    }
    fn forget_account_sources(&self, id: &str) {
        self.account_sources
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
    }
    fn keep_unsaved_renewal(&self, unsaved: UnsavedRenewal) {
        self.unsaved_renewals
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(unsaved.renewed.id.clone(), unsaved);
    }
    fn take_unsaved_renewal(&self, id: &str) -> Option<UnsavedRenewal> {
        self.unsaved_renewals
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id)
    }
}
/// Whether lists read at `read_at` still answer a read at `now`. A read dated
/// after `now` is never fresh, so a clock set back cannot pin an old answer.
fn account_sources_fresh(read_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    read_at <= now && now - read_at < chrono::Duration::seconds(ACCOUNT_SOURCES_FRESH_SECONDS)
}
/// The answer for a renewal that is paused or still running elsewhere.
fn refresh_pending(backoff: Option<RefreshBackoff>, now: DateTime<Utc>) -> AppError {
    let retry_after = backoff.map_or(Some(REFRESHING_RETRY_AFTER), |backoff| {
        (backoff.next_attempt_at - now).to_std().ok()
    });
    if backoff.is_some_and(|backoff| backoff.rate_limited) {
        return rate_limited_failure(retry_after);
    }
    AppError::temporary_unavailable(
        "list account refresh is temporarily unavailable",
        retry_after,
    )
}
fn reconnect_this_account() -> AppError {
    refused(
        refusal::ACCOUNT_RECONNECT_REQUIRED,
        "reconnect this list account",
    )
}
fn needs_refresh(account: &UserListAccount, now: DateTime<Utc>) -> bool {
    account
        .credential
        .expires_at
        .is_some_and(|expires| expires <= now + Duration::seconds(60))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn session(now: DateTime<Utc>) -> LinkSession {
        LinkSession {
            owner: "owner".into(),
            provider: "trakt".into(),
            origin: "https://instance.invalid".into(),
            state: "expected-state".into(),
            verifier: "private-verifier".into(),
            expires_at: now + Duration::seconds(600),
            poll_token: None,
            app: None,
            phase: LinkPhase::Waiting,
            credential: None,
            paused_until: None,
        }
    }
    #[tokio::test]
    async fn link_sessions_bind_owner_provider_and_state_without_admin_bypass() {
        let runtime = ListAccountRuntime::default();
        let now = Utc::now();
        runtime.sessions().insert("session".into(), session(now));
        for (owner, state, provider) in [
            ("administrator", "expected-state", "trakt"),
            ("owner", "tampered", "trakt"),
            ("owner", "expected-state", "simkl"),
        ] {
            assert!(
                runtime
                    .take("session", owner, Some(state), Some(provider), now)
                    .is_err()
            );
        }
        assert!(
            runtime
                .take(
                    "session",
                    "owner",
                    Some("expected-state"),
                    Some("trakt"),
                    now
                )
                .is_ok()
        );
        assert!(
            runtime
                .take(
                    "session",
                    "owner",
                    Some("expected-state"),
                    Some("trakt"),
                    now
                )
                .is_err()
        );
    }
    #[tokio::test]
    async fn simultaneous_completion_consumes_exactly_one_session() {
        let runtime = ListAccountRuntime::default();
        let now = Utc::now();
        runtime.sessions().insert("session".into(), session(now));
        let take = || async {
            runtime.take(
                "session",
                "owner",
                Some("expected-state"),
                Some("trakt"),
                now,
            )
        };
        let (first, second) = tokio::join!(take(), take());
        assert_ne!(first.is_ok(), second.is_ok());
    }
    #[tokio::test]
    async fn expiry_and_process_restart_require_a_new_link() {
        let runtime = ListAccountRuntime::default();
        let now = Utc::now();
        runtime.sessions().insert("session".into(), session(now));
        assert!(
            runtime
                .take("session", "owner", None, None, now + Duration::seconds(600))
                .is_err()
        );
        assert!(
            ListAccountRuntime::default()
                .take("session", "owner", None, None, now)
                .is_err()
        );
    }
    #[test]
    fn pruning_drops_expired_links_and_the_grants_they_held() {
        let runtime = ListAccountRuntime::default();
        let now = Utc::now();
        let mut held = session(now);
        held.credential = Some(ListAccountCredential {
            access_token: "fixture-grant".into(),
            ..Default::default()
        });
        runtime.sessions().insert("expired".into(), held.clone());
        held.expires_at = now + Duration::seconds(1200);
        runtime.sessions().insert("live".into(), held);
        runtime.prune_expired_links(now + Duration::seconds(600));
        let sessions = runtime.sessions();
        assert!(!sessions.contains_key("expired"));
        assert!(sessions.contains_key("live"));
    }
    #[test]
    fn link_origins_are_origins_and_credentials_redact_every_secret() {
        assert!(origin("https://instance.invalid/prefix").is_err());
        assert!(origin("https://member:secret@instance.invalid").is_err());
        assert_eq!(
            origin("http://localhost:9000").unwrap(),
            "http://localhost:9000"
        );
        let token = ListAccountCredential {
            access_token: "access-secret".into(),
            refresh_token: Some("refresh-secret".into()),
            refresh_handle: Some("handle-secret".into()),
            app_config: Some(BTreeMap::from([(
                "client_secret".into(),
                "app-secret".into(),
            )])),
            ..Default::default()
        };
        let printed = format!("{token:?}");
        for secret in [
            "access-secret",
            "refresh-secret",
            "handle-secret",
            "app-secret",
        ] {
            assert!(!printed.contains(secret));
        }
    }
}
#[derive(Clone)]
struct LinkSession {
    owner: String,
    provider: String,
    origin: String,
    state: String,
    verifier: String,
    expires_at: DateTime<Utc>,
    poll_token: Option<String>,
    app: Option<ListProviderAppConfig>,
    phase: LinkPhase,
    /// A provider grant already obtained by an earlier poll whose account
    /// write did not finish; finishing again must not ask the provider twice.
    credential: Option<ListAccountCredential>,
    /// No provider check before this instant, after the provider said to slow down.
    paused_until: Option<DateTime<Utc>>,
}
#[derive(Clone, PartialEq, Eq)]
enum LinkPhase {
    /// Pollable.
    Waiting,
    /// One request is checking the provider or writing the account.
    Checking,
    /// Linked by an earlier poll; later polls replay that answer until expiry.
    /// Holds no provider material.
    Linked { account_id: String, order: u64 },
}
fn prune_expired(sessions: &mut HashMap<String, LinkSession>, now: DateTime<Utc>) {
    sessions.retain(|_, session| session.expires_at > now);
}
/// The answer to one poll of an account-link session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListAccountPollStatus {
    /// The member has not finished authorizing yet.
    Pending,
    /// The account is linked; the only answer that carries one.
    Linked,
    /// Another request for the same link is talking to the provider right now.
    Busy,
    /// The provider or this instance could not answer just now; poll again.
    Unavailable,
    /// The provider asked for fewer requests; poll again later.
    RateLimited,
}
enum PollClaim {
    Check(Box<LinkSession>),
    Answer(ListAccountPollStatus),
    Linked(String),
}
/// Ends one poll's claim on a session. Dropping it unsettled (the request was
/// cancelled) makes the session pollable again.
struct PollClaimGuard<'a> {
    runtime: &'a ListAccountRuntime,
    id: &'a str,
    settled: bool,
}
impl PollClaimGuard<'_> {
    fn settle(mut self, change: impl FnOnce(&mut HashMap<String, LinkSession>, &str)) {
        self.settled = true;
        let mut sessions = self.runtime.sessions();
        change(&mut sessions, self.id);
        prune_expired(&mut sessions, Utc::now());
    }
    fn release(self) {
        self.settle(|sessions, id| {
            if let Some(session) = sessions.get_mut(id) {
                session.phase = LinkPhase::Waiting;
            }
        });
    }
    fn pause(self, until: DateTime<Utc>) {
        self.settle(|sessions, id| {
            if let Some(session) = sessions.get_mut(id) {
                session.phase = LinkPhase::Waiting;
                session.paused_until = Some(until);
            }
        });
    }
    fn keep_credential(&self, credential: ListAccountCredential) {
        if let Some(session) = self.runtime.sessions().get_mut(self.id) {
            session.credential = Some(credential);
        }
    }
    fn linked(self, account_id: String) {
        let order = self
            .runtime
            .linked_order
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.settle(|sessions, id| {
            let Some(session) = sessions.get_mut(id) else {
                return;
            };
            session.phase = LinkPhase::Linked { account_id, order };
            session.credential = None;
            session.poll_token = None;
            session.app = None;
            session.verifier.clear();
            session.paused_until = None;
            let owner = session.owner.clone();
            let mut linked = sessions
                .iter()
                .filter_map(|(key, session)| match &session.phase {
                    LinkPhase::Linked { order, .. } if session.owner == owner => {
                        Some((*order, key.clone()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            if linked.len() > LINKED_RECORDS_PER_OWNER {
                linked.sort();
                for (_, key) in &linked[..linked.len() - LINKED_RECORDS_PER_OWNER] {
                    sessions.remove(key);
                }
            }
        });
    }
    fn end(self) {
        self.settle(|sessions, id| {
            sessions.remove(id);
        });
    }
}
impl Drop for PollClaimGuard<'_> {
    fn drop(&mut self) {
        if self.settled {
            return;
        }
        let mut sessions = self.runtime.sessions();
        if let Some(session) = sessions.get_mut(self.id)
            && session.phase == LinkPhase::Checking
        {
            session.phase = LinkPhase::Waiting;
        }
        prune_expired(&mut sessions, Utc::now());
    }
}
/// Whether a provider poll failure is worth asking again, as the status to
/// report. The metadata gateway reports every provider failure with a fixed
/// failure code; only transport, availability, relay-enrollment and
/// rate-limit codes are transient. Denials, bad app credentials and malformed
/// poll tokens end the link.
fn transient_poll_status(error: &AppError) -> Option<ListAccountPollStatus> {
    let code = auth_failure_code(error)?;
    match auth_failure_class(code) {
        AuthFailureClass::Transient => Some(ListAccountPollStatus::Unavailable),
        AuthFailureClass::RateLimited => Some(ListAccountPollStatus::RateLimited),
        // This instance's own enrollment with the relay is in flux; the
        // provider has said nothing about the link.
        AuthFailureClass::Final
            if matches!(code, "instance_auth_unavailable" | "instance_auth_required") =>
        {
            Some(ListAccountPollStatus::Unavailable)
        }
        AuthFailureClass::Final => None,
    }
}
/// Whether a failure while recording an approved link is worth retrying with
/// the same provider grant: storage trouble, a temporarily unavailable
/// service, or a transient gateway failure. Anything else (the lists feature
/// or the member's permission turned off, the provider plugin unavailable, no
/// account identity) cannot succeed by asking again, so the link ends and the
/// grant is dropped with it.
fn link_write_failure_is_transient(error: &AppError) -> bool {
    matches!(
        error,
        AppError::Repository(_)
            | AppError::RepositoryFailure { .. }
            | AppError::RepositoryFailed { .. }
            | AppError::TemporaryUnavailable { .. }
    ) || transient_poll_status(error).is_some()
}
fn poll_answer(status: ListAccountPollStatus) -> ListAccountPoll {
    ListAccountPoll {
        status,
        account: None,
    }
}
#[derive(Clone)]
pub struct ListAccountLink {
    pub session_id: String,
    pub state: String,
    pub authorize_url: String,
    pub authorization_origin: String,
    pub expires_at: DateTime<Utc>,
    pub poll_required: bool,
}
#[derive(Clone)]
pub struct ListAccountView {
    pub account: UserListAccount,
    pub sources: ListPluginAccountResponse,
}
pub struct ListAccountPoll {
    pub status: ListAccountPollStatus,
    pub account: Option<ListAccountView>,
}
/// Where linking with a member's own key leaves the member.
pub enum ListAccountKeyLink {
    /// The key is the credential, and the account is linked.
    Linked(Box<ListAccountView>),
    /// The provider still wants the member's approval; the link goes on like
    /// one started without a key.
    Approval(ListAccountLink),
}
/// The key as it is stored: surrounding space dropped, one bounded line of
/// printable ASCII.
fn member_key(value: &str) -> AppResult<String> {
    let key = value.trim();
    if key.is_empty()
        || key.len() > MAX_MEMBER_KEY_BYTES
        || !key.bytes().all(|byte| byte.is_ascii_graphic())
    {
        return Err(refused(
            refusal::ACCOUNT_KEY_INVALID,
            "enter the key as one line without spaces",
        ));
    }
    Ok(key.to_string())
}
fn key_unsupported() -> AppError {
    refused(
        refusal::ACCOUNT_KEY_UNSUPPORTED,
        "this provider's accounts are not linked with a key",
    )
}
fn key_required() -> AppError {
    refused(
        refusal::ACCOUNT_KEY_REQUIRED,
        "this provider's accounts are linked with the member's own key",
    )
}
fn key_rejected() -> AppError {
    refused(
        refusal::ACCOUNT_KEY_REJECTED,
        "the provider refused this key",
    )
}
fn missing() -> AppError {
    AppError::not_found_reason(
        crate::error_reasons::lists::ACCOUNT_LINK_NOT_FOUND,
        "list account link not found or expired",
    )
}
fn random_token() -> AppResult<String> {
    let mut bytes = [0u8; 32];
    aws_lc_rs::rand::fill(&mut bytes).map_err(|_| {
        AppError::validation_refused(
            crate::error_reasons::lists::COULD_NOT_START_ACCOUNT_LINK,
            "could not start account link",
        )
    })?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}
fn origin(value: &str) -> AppResult<String> {
    if value.len() > 2048 {
        return Err(refused(
            refusal::ACCOUNT_LINK_ORIGIN_INVALID,
            "invalid account link origin",
        ));
    }
    let url = url::Url::parse(value).map_err(|_| {
        refused(
            refusal::ACCOUNT_LINK_ORIGIN_INVALID,
            "an account link needs a valid origin",
        )
    })?;
    if !matches!(url.scheme(), "https" | "http")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() != "/"
    {
        return Err(refused(
            refusal::ACCOUNT_LINK_ORIGIN_INVALID,
            "an account link needs a valid origin",
        ));
    }
    Ok(url.origin().ascii_serialization())
}
fn credential(account: &UserListAccount) -> ListCredential {
    ListCredential {
        access_token: account.credential.access_token.clone(),
        token_type: account.credential.token_type.clone(),
        external_user_id: Some(account.external_user_id.clone()),
        username: Some(account.username.clone()),
    }
}
impl ListAccountRuntime {
    fn sessions(&self) -> std::sync::MutexGuard<'_, HashMap<String, LinkSession>> {
        self.sessions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    /// Drops every expired session, and with it any provider grant it held.
    pub(crate) fn prune_expired_links(&self, now: DateTime<Utc>) {
        prune_expired(&mut self.sessions(), now);
    }
    fn take(
        &self,
        id: &str,
        owner: &str,
        state: Option<&str>,
        provider: Option<&str>,
        now: DateTime<Utc>,
    ) -> AppResult<LinkSession> {
        let mut sessions = self.sessions();
        prune_expired(&mut sessions, now);
        let session = sessions.get(id).ok_or_else(missing)?;
        if session.owner != owner
            || session.phase != LinkPhase::Waiting
            || state.is_some_and(|state| state != session.state)
            || provider.is_some_and(|provider| provider != session.provider)
        {
            return Err(missing());
        }
        sessions.remove(id).ok_or_else(missing)
    }
    /// Removes a waiting session the owner abandoned. A session that is
    /// unknown, someone else's, being checked or already linked stays.
    fn cancel(&self, id: &str, owner: &str, now: DateTime<Utc>) -> Option<LinkSession> {
        let mut sessions = self.sessions();
        prune_expired(&mut sessions, now);
        let session = sessions.get(id)?;
        if session.owner != owner || session.phase != LinkPhase::Waiting {
            return None;
        }
        sessions.remove(id)
    }
    /// Claims a polled session for one provider check, leaving it in place so
    /// concurrent polls see it in progress rather than gone.
    fn claim_poll(&self, id: &str, owner: &str, now: DateTime<Utc>) -> AppResult<PollClaim> {
        let mut sessions = self.sessions();
        prune_expired(&mut sessions, now);
        let session = sessions
            .get_mut(id)
            .filter(|session| session.owner == owner)
            .ok_or_else(missing)?;
        Ok(match &session.phase {
            LinkPhase::Checking => PollClaim::Answer(ListAccountPollStatus::Busy),
            LinkPhase::Linked { account_id, .. } => PollClaim::Linked(account_id.clone()),
            LinkPhase::Waiting
                if session.credential.is_none()
                    && session.paused_until.is_some_and(|until| until > now) =>
            {
                PollClaim::Answer(ListAccountPollStatus::RateLimited)
            }
            LinkPhase::Waiting => {
                session.phase = LinkPhase::Checking;
                PollClaim::Check(Box::new(session.clone()))
            }
        })
    }
}
impl AppUseCase {
    pub(crate) async fn require_personal_lists_allowed(&self, actor: &User) -> AppResult<()> {
        if !actor.authorization.login_status.is_enabled() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::lists::ACCOUNT_DISABLED,
                "account is disabled",
            ));
        }
        if self.personal_lists_refused_by_policy(actor).await? {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::lists::PERSONAL_LISTS_NOT_ALLOWED_MEMBER,
                "personal lists are not allowed for this member",
            ));
        }
        Ok(())
    }

    /// Whether an admin has set this member's list policy to none, so nothing
    /// may be read from or done with their personal lists.
    pub(crate) async fn personal_lists_refused_by_policy(&self, actor: &User) -> AppResult<bool> {
        Ok(self
            .services
            .lists
            .policies
            .get(&actor.id)
            .await?
            .is_some_and(|policy| policy.policy == ListPolicy::None))
    }
    pub async fn my_list_accounts(&self, actor: &User) -> AppResult<Vec<ListAccountView>> {
        Ok(self
            .services
            .lists
            .accounts
            .list_by_user_id(&actor.id)
            .await?
            .into_iter()
            .filter(|account| account.user_id == actor.id)
            .map(|account| ListAccountView {
                account,
                sources: ListPluginAccountResponse::default(),
            })
            .collect())
    }
    pub async fn list_account(&self, actor: &User, id: &str) -> AppResult<ListAccountView> {
        self.list_account_at(actor, id, Utc::now()).await
    }
    /// Reads the account as of `now`, which decides whether the provider is
    /// asked for its lists again.
    pub(crate) async fn list_account_at(
        &self,
        actor: &User,
        id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<ListAccountView> {
        self.require_personal_lists_allowed(actor).await?;
        let (_guard, account) = self
            .refresh_list_account_interactive(id, |account| ensure_account_owner(actor, account))
            .await?;
        let account = account.ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::lists::ACCOUNT_NOT_FOUND,
                "list account not found",
            )
        })?;
        let runtime = &self.services.lists.account_runtime;
        // Only a working account answers from an earlier read; one that needs
        // reconnecting still asks, so the provider's refusal is what shows.
        if account.status == UserListAccountStatus::Active
            && let Some(sources) = runtime.recent_account_sources(&account.id, now)
        {
            return Ok(ListAccountView { account, sources });
        }
        let sources = self
            .list_account_identity(&account.provider, &account.credential, Some(&account))
            .await?;
        runtime.remember_account_sources(&account.id, &sources, now);
        Ok(ListAccountView { account, sources })
    }
    pub(crate) async fn owned_list_account(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<UserListAccount> {
        let account = self
            .services
            .lists
            .accounts
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::lists::ACCOUNT_NOT_FOUND,
                    "list account not found",
                )
            })?;
        ensure_account_owner(actor, &account)?;
        Ok(account)
    }
    fn list_account_provider(&self, provider: &str) -> AppResult<PluginDescriptor> {
        self.services
            .lists
            .plugins
            .descriptors()
            .into_iter()
            .find(|descriptor| {
                descriptor.list_provider().is_some_and(|list| {
                    list.provider_type == provider
                        || list.provider_aliases.iter().any(|alias| alias == provider)
                })
            })
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::lists::PROVIDER_NOT_FOUND,
                    "list provider not found",
                )
            })
    }
    pub async fn start_list_account_link(
        &self,
        actor: &User,
        provider: &str,
        browser_origin: &str,
    ) -> AppResult<ListAccountLink> {
        self.begin_list_account_link(actor, provider, browser_origin, None)
            .await
    }
    /// Link the member's account at `provider` with a key they supply, for a
    /// provider that declares one. The key becomes the member's credential, or
    /// is the application the member approves through; it is kept only on that
    /// member's account.
    pub async fn link_list_account_with_key(
        &self,
        actor: &User,
        provider: &str,
        key: &str,
        browser_origin: Option<&str>,
    ) -> AppResult<ListAccountKeyLink> {
        self.require_personal_lists_allowed(actor).await?;
        let descriptor = self.list_account_provider(provider)?;
        let list = descriptor.list_provider().ok_or_else(missing)?;
        let declared = list.member_key.as_ref().ok_or_else(key_unsupported)?;
        let key = member_key(key)?;
        match declared.use_as {
            ListMemberKeyUse::Credential => {
                if !list.capabilities.account {
                    return Err(key_unsupported());
                }
                let credential = ListAccountCredential {
                    access_token: key,
                    direct: true,
                    token_type: Some(LIST_CREDENTIAL_TYPE_API_KEY.into()),
                    ..Default::default()
                };
                self.finish_list_account_link(
                    actor,
                    list.provider_type.trim_end_matches("-list"),
                    credential,
                    None,
                    Utc::now() + Duration::seconds(LINK_TTL_SECONDS),
                )
                .await
                .map(|view| ListAccountKeyLink::Linked(Box::new(view)))
            }
            // Only TMDb's approval flow runs on a single application token.
            ListMemberKeyUse::AccountApp => {
                if !matches!(
                    list.auth,
                    ListProviderAuth::MemberAccount {
                        flow: ListAccountFlow::TmdbApproval,
                        ..
                    }
                ) {
                    return Err(key_unsupported());
                }
                let origin = browser_origin.ok_or_else(|| {
                    refused(
                        refusal::ACCOUNT_LINK_ORIGIN_INVALID,
                        "an account link needs a valid origin",
                    )
                })?;
                self.begin_list_account_link(actor, provider, origin, Some(key))
                    .await
                    .map(ListAccountKeyLink::Approval)
            }
        }
    }
    /// Starts a link session. `member_app_token` is the member's own key, the
    /// application token TMDb's approval runs on. The server holds none.
    // OAuth PKCE S256 challenge, fixed by RFC 7636.
    #[allow(clippy::disallowed_methods)]
    async fn begin_list_account_link(
        &self,
        actor: &User,
        provider: &str,
        browser_origin: &str,
        member_app_token: Option<String>,
    ) -> AppResult<ListAccountLink> {
        self.require_personal_lists_allowed(actor).await?;
        let origin = origin(browser_origin)?;
        let descriptor = self.list_account_provider(provider)?;
        let list = descriptor.list_provider().ok_or_else(missing)?;
        if !matches!(list.auth, ListProviderAuth::MemberAccount { .. })
            || !list.capabilities.account
        {
            return Err(refused(
                refusal::ACCOUNT_LINKING_UNSUPPORTED,
                "this provider does not support account linking",
            ));
        }
        let provider = list.provider_type.clone();
        let protocol_provider = provider.trim_end_matches("-list").to_string();
        let with_member_key = member_app_token.is_some();
        let app = if protocol_provider == "tmdb" {
            let Some(token) = member_app_token else {
                return Err(key_required());
            };
            Some(ListProviderAppConfig {
                access_token: Some(token),
                ..ListProviderAppConfig::default()
            })
        } else if with_member_key {
            return Err(key_unsupported());
        } else {
            self.list_provider_app_config(&protocol_provider).await?
        };
        let state = random_token()?;
        let verifier = random_token()?;
        let challenge = if protocol_provider == "mal" {
            verifier.clone()
        } else {
            URL_SAFE_NO_PAD.encode(
                aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, verifier.as_bytes()).as_ref(),
            )
        };
        let id = Id::new().0;
        let now = Utc::now();
        {
            let mut sessions = self.services.lists.account_runtime.sessions();
            sessions.retain(|_, session| session.expires_at > now);
            let unlinked =
                |session: &&LinkSession| !matches!(session.phase, LinkPhase::Linked { .. });
            if sessions.values().filter(unlinked).count() >= MAX_LINK_SESSIONS
                || sessions
                    .values()
                    .filter(unlinked)
                    .filter(|session| session.owner == actor.id)
                    .count()
                    >= 8
            {
                return Err(refused(
                    refusal::ACCOUNT_LINKS_TOO_MANY,
                    "too many pending account links",
                ));
            }
            sessions.insert(
                id.clone(),
                LinkSession {
                    owner: actor.id.clone(),
                    provider: protocol_provider.clone(),
                    origin: origin.clone(),
                    state: state.clone(),
                    verifier: verifier.clone(),
                    expires_at: now + Duration::seconds(LINK_TTL_SECONDS),
                    poll_token: None,
                    app: app.clone(),
                    phase: LinkPhase::Waiting,
                    credential: None,
                    paused_until: None,
                },
            );
        }
        let response = self
            .services
            .lists
            .auth
            .start(ListAccountStartRequest {
                provider: protocol_provider.clone(),
                origin: origin.clone(),
                state: state.clone(),
                code_challenge: challenge,
                app: app.clone(),
            })
            .await;
        let mut sessions = self.services.lists.account_runtime.sessions();
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                sessions.remove(&id);
                // The provider refused the first call made with the member's
                // own key, so the key is what it refused.
                if with_member_key && auth_failure_code(&error) == Some(PROVIDER_REJECTED) {
                    return Err(key_rejected());
                }
                return Err(error);
            }
        };
        let session = sessions.get_mut(&id).ok_or_else(missing)?;
        session.expires_at = now
            + Duration::seconds(
                i64::try_from(response.expires_in)
                    .unwrap_or(LINK_TTL_SECONDS)
                    .clamp(1, LINK_TTL_SECONDS),
            );
        session.poll_token = response.poll_token;
        Ok(ListAccountLink {
            session_id: id,
            state,
            authorize_url: response.authorize_url,
            authorization_origin: if app.is_some()
                || !matches!(
                    protocol_provider.as_str(),
                    "trakt" | "anilist" | "mal" | "simkl"
                ) {
                origin
            } else {
                "https://smg.scryer.media".into()
            },
            expires_at: session.expires_at,
            poll_required: matches!(protocol_provider.as_str(), "plex" | "tmdb"),
        })
    }
    pub async fn complete_list_account_link(
        &self,
        actor: &User,
        id: &str,
        state: &str,
        provider: &str,
        code: &str,
        issuer: Option<&str>,
    ) -> AppResult<ListAccountView> {
        self.require_personal_lists_allowed(actor).await?;
        if code.trim().is_empty() || code.len() > 8192 {
            return Err(refused(
                refusal::ACCOUNT_LINK_RESULT_INVALID,
                "invalid account link result",
            ));
        }
        let session = self.services.lists.account_runtime.take(
            id,
            &actor.id,
            Some(state),
            Some(provider.trim_end_matches("-list")),
            Utc::now(),
        )?;
        if session.provider == "simkl" && issuer != Some("https://simkl.com") {
            return Err(refused(
                refusal::ACCOUNT_LINK_ISSUER_INVALID,
                "invalid account link issuer",
            ));
        }
        let credential = self
            .services
            .lists
            .auth
            .complete(ListAccountCompleteRequest {
                provider: session.provider.clone(),
                code: code.into(),
                code_verifier: session.verifier,
                origin: session.origin,
                app: session.app.clone(),
                poll_token: session.poll_token,
            })
            .await?;
        // The session is spent, so a grant that is not stored here can never
        // be stored: hand it back to the provider rather than strand it.
        let issued = credential.clone();
        let app = session.app.clone();
        let outcome = if session.expires_at <= Utc::now() {
            Err(missing())
        } else {
            self.finish_list_account_link(
                actor,
                &session.provider,
                credential,
                session.app,
                session.expires_at,
            )
            .await
        };
        if let Err(error) = &outcome {
            let revoked = tokio::time::timeout(
                std::time::Duration::from_secs(25),
                self.services
                    .lists
                    .auth
                    .revoke(&session.provider, &issued, app.as_ref()),
            )
            .await;
            if !matches!(revoked, Ok(Ok(()))) {
                tracing::warn!(
                    provider = %session.provider,
                    error = %error,
                    "a list account grant that could not be linked was not revoked"
                );
            }
        }
        outcome
    }
    /// Abandons an account link the member started, so it can no longer be
    /// polled or completed. A grant an earlier poll already obtained for it
    /// is handed back to the provider. The answer is the same whether or not
    /// there was a session to cancel.
    pub async fn cancel_list_account_link(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_personal_lists_allowed(actor).await?;
        let Some(session) = self
            .services
            .lists
            .account_runtime
            .cancel(id, &actor.id, Utc::now())
        else {
            return Ok(());
        };
        if let Some(credential) = session.credential {
            let revoked = tokio::time::timeout(
                std::time::Duration::from_secs(25),
                self.services.lists.auth.revoke(
                    &session.provider,
                    &credential,
                    session.app.as_ref(),
                ),
            )
            .await;
            if !matches!(revoked, Ok(Ok(()))) {
                tracing::warn!(
                    provider = %session.provider,
                    "the grant of a cancelled list account link was not revoked"
                );
            }
        }
        Ok(())
    }
    pub async fn poll_list_account_link(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<ListAccountPoll> {
        self.poll_list_account_link_at(actor, id, Utc::now()).await
    }
    /// Polls as of `now`, which decides session claims and the rate-limit pause.
    pub(crate) async fn poll_list_account_link_at(
        &self,
        actor: &User,
        id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<ListAccountPoll> {
        self.require_personal_lists_allowed(actor).await?;
        let runtime = &self.services.lists.account_runtime;
        let session = match runtime.claim_poll(id, &actor.id, now)? {
            PollClaim::Answer(status) => return Ok(poll_answer(status)),
            PollClaim::Linked(account_id) => {
                // The request that linked it may have lost its response; answer
                // the same way again instead of reporting the link gone.
                let account = self.owned_list_account(actor, &account_id).await?;
                let sources = runtime
                    .recent_account_sources(&account.id, now)
                    .unwrap_or_default();
                return Ok(ListAccountPoll {
                    status: ListAccountPollStatus::Linked,
                    account: Some(ListAccountView { account, sources }),
                });
            }
            PollClaim::Check(session) => *session,
        };
        let claim = PollClaimGuard {
            runtime,
            id,
            settled: false,
        };
        let credential = match session.credential.clone() {
            Some(credential) => credential,
            None => {
                let Some(token) = session.poll_token.as_deref() else {
                    claim.end();
                    return Err(refused(
                        refusal::ACCOUNT_LINK_NOT_POLLED,
                        "this account link does not use polling",
                    ));
                };
                let polled = self
                    .services
                    .lists
                    .auth
                    .poll(&session.provider, token, session.app.as_ref())
                    .await;
                match polled {
                    Ok(Some(credential)) => {
                        claim.keep_credential(credential.clone());
                        credential
                    }
                    Ok(None) if session.expires_at > Utc::now() => {
                        claim.release();
                        return Ok(poll_answer(ListAccountPollStatus::Pending));
                    }
                    Ok(None) => {
                        claim.end();
                        return Err(missing());
                    }
                    Err(error) => match transient_poll_status(&error) {
                        Some(ListAccountPollStatus::RateLimited) => {
                            tracing::info!(
                                provider = %session.provider,
                                "list account provider rate-limited a link check; pausing it"
                            );
                            claim.pause(now + Duration::seconds(RATE_LIMITED_PAUSE_SECONDS));
                            return Ok(poll_answer(ListAccountPollStatus::RateLimited));
                        }
                        Some(status) => {
                            tracing::info!(
                                provider = %session.provider,
                                error = %error,
                                "list account link check failed; the member can poll again"
                            );
                            claim.release();
                            return Ok(poll_answer(status));
                        }
                        None => {
                            claim.end();
                            return Err(error);
                        }
                    },
                }
            }
        };
        if session.expires_at <= Utc::now() {
            claim.end();
            return Err(missing());
        }
        match self
            .finish_list_account_link(
                actor,
                &session.provider,
                credential,
                session.app,
                session.expires_at,
            )
            .await
        {
            Ok(view) => {
                claim.linked(view.account.id.clone());
                Ok(ListAccountPoll {
                    status: ListAccountPollStatus::Linked,
                    account: Some(view),
                })
            }
            Err(error) if link_write_failure_is_transient(&error) => {
                tracing::warn!(
                    provider = %session.provider,
                    error = %error,
                    "could not record an approved list account link; the member can poll again"
                );
                claim.release();
                Ok(poll_answer(ListAccountPollStatus::Unavailable))
            }
            Err(error) => {
                claim.end();
                Err(error)
            }
        }
    }
    async fn finish_list_account_link(
        &self,
        actor: &User,
        provider: &str,
        mut token: ListAccountCredential,
        app: Option<ListProviderAppConfig>,
        expires_at: DateTime<Utc>,
    ) -> AppResult<ListAccountView> {
        self.require_personal_lists_allowed(actor).await?;
        let _link_guard = self.services.lists.account_runtime.links.lock().await;
        let sources = self.list_account_identity(provider, &token, None).await?;
        if expires_at <= Utc::now() {
            return Err(missing());
        }
        let current = self
            .services
            .identity
            .users
            .get_by_id(&actor.id)
            .await?
            .ok_or_else(missing)?;
        self.require_personal_lists_allowed(&current).await?;
        if sources.external_user_id.trim().is_empty() {
            return Err(refused(
                refusal::ACCOUNT_IDENTITY_MISSING,
                "provider returned no account identity",
            ));
        }
        token.app_config = app.as_ref().map(|app| {
            BTreeMap::from([
                ("client_id".into(), app.client_id.clone()),
                ("client_secret".into(), app.client_secret.clone()),
                ("redirect_uri".into(), app.redirect_uri.clone()),
                (
                    "access_token".into(),
                    app.access_token.clone().unwrap_or_default(),
                ),
            ])
        });
        let now = Utc::now();
        let existing = self
            .services
            .lists
            .accounts
            .list_by_user_id(&actor.id)
            .await?
            .into_iter()
            .find(|account| {
                account.provider == provider && account.external_user_id == sources.external_user_id
            });
        let _guard = if let Some(account) = &existing {
            Some(
                self.services
                    .lists
                    .account_runtime
                    .lock_account(&account.id)
                    .await,
            )
        } else {
            None
        };
        if expires_at <= Utc::now() {
            return Err(missing());
        }
        let current = self
            .services
            .identity
            .users
            .get_by_id(&actor.id)
            .await?
            .ok_or_else(missing)?;
        self.require_personal_lists_allowed(&current).await?;
        let account = UserListAccount {
            id: existing
                .as_ref()
                .map(|account| account.id.clone())
                .unwrap_or_else(|| Id::new().0),
            user_id: actor.id.clone(),
            provider: provider.into(),
            external_user_id: sources.external_user_id.clone(),
            username: sources.username.clone(),
            display_name: sources.display_name.clone(),
            credential: token,
            status: UserListAccountStatus::Active,
            error_message: None,
            linked_at: existing
                .as_ref()
                .map(|account| account.linked_at)
                .unwrap_or(now),
            last_used_at: None,
            last_refresh_at: None,
            updated_at: now,
        };
        let account = if existing.is_some() {
            self.services.lists.accounts.update(account).await?
        } else {
            self.services.lists.accounts.create(account).await?
        };
        self.services
            .lists
            .account_runtime
            .remember_account_sources(&account.id, &sources, now);
        // The credential is committed: an event failure must not revoke it.
        if self
            .append_domain_event(crate::events::domain_events::new_user_domain_event(
                actor,
                actor.id.clone(),
                scryer_domain::DomainEventPayload::ConfigurationChanged(
                    scryer_domain::ConfigurationChangedEventData {
                        resource_type: "list_account".into(),
                        resource_id: Some(account.id.clone()),
                        action: if existing.is_some() {
                            scryer_domain::ConfigurationChangeAction::Updated
                        } else {
                            scryer_domain::ConfigurationChangeAction::Saved
                        },
                    },
                ),
            ))
            .await
            .is_err()
        {
            tracing::warn!("could not record the committed list account event");
        }
        Ok(ListAccountView { account, sources })
    }
    async fn list_account_identity(
        &self,
        provider: &str,
        token: &ListAccountCredential,
        account: Option<&UserListAccount>,
    ) -> AppResult<ListPluginAccountResponse> {
        let mut config = self.list_provider_config_for(provider).await;
        if let Some(id) = token.client_id.as_ref() {
            config.insert("client_id".into(), id.clone());
        }
        let client = self
            .services
            .lists
            .plugins
            .client_for_provider(provider, &config)
            .ok_or_else(|| {
                refused(
                    refusal::PROVIDER_UNAVAILABLE,
                    "list provider is unavailable",
                )
            })?;
        let input = account.map(credential).unwrap_or_else(|| ListCredential {
            access_token: token.access_token.clone(),
            token_type: token.token_type.clone(),
            external_user_id: token.account_id.clone(),
            username: None,
        });
        match client.account(input).await {
            Ok(PluginResult::Ok(identity)) => Ok(identity),
            // The provider could not be asked right now; the same credential
            // may verify on the next attempt.
            Ok(PluginResult::Err(error))
                if error.code == PluginErrorCode::RateLimited
                    || error.code.as_str() == plugin_codes::QUOTA_EXCEEDED
                    || error.code == PluginErrorCode::UpstreamUnavailable
                    || error.code == PluginErrorCode::Temporary =>
            {
                Err(AppError::temporary_unavailable(
                    "list account identity could not be verified right now",
                    None,
                ))
            }
            Err(
                error @ (AppError::Repository(_)
                | AppError::RepositoryFailure { .. }
                | AppError::RepositoryFailed { .. }
                | AppError::TemporaryUnavailable { .. }),
            ) => Err(error),
            // A key being linked was refused by the provider; nothing is stored
            // yet, so the member is asked for the right key rather than to reconnect.
            Ok(PluginResult::Err(error))
                if account.is_none()
                    && (error.code == PluginErrorCode::AuthFailed
                        || error.code.as_str() == plugin_codes::INVALID_API_KEY)
                    && token.token_type.as_deref() == Some(LIST_CREDENTIAL_TYPE_API_KEY) =>
            {
                Err(key_rejected())
            }
            _ => Err(refused(
                refusal::ACCOUNT_IDENTITY_UNVERIFIED,
                "list account identity could not be verified; reconnect the account",
            )),
        }
    }
    /// Refresh account `id` for a caller that is waiting on the answer. The
    /// lock wait and the renewal are both bounded: a renewal still running
    /// after `INTERACTIVE_REFRESH_WAIT` finishes in the background, under the
    /// account lock, and the caller is told the account is still refreshing.
    /// `check` vets the stored row before any renewal. The returned guard keeps
    /// the account lock for the caller's remaining work.
    pub(crate) async fn refresh_list_account_interactive(
        &self,
        id: &str,
        check: impl FnOnce(&UserListAccount) -> AppResult<()>,
    ) -> AppResult<(tokio::sync::OwnedMutexGuard<()>, Option<UserListAccount>)> {
        let runtime = &self.services.lists.account_runtime;
        let guard = runtime
            .lock_account_within(id, INTERACTIVE_LOCK_WAIT)
            .await
            .ok_or_else(|| refresh_pending(None, Utc::now()))?;
        let Some(account) = self.services.lists.accounts.get_by_id(id).await? else {
            return Ok((guard, None));
        };
        check(&account)?;
        if account.status != UserListAccountStatus::Active || !needs_refresh(&account, Utc::now()) {
            let account = self.refresh_list_account_locked(account).await?;
            return Ok((guard, Some(account)));
        }
        let app = self.clone();
        // A renewal is never abandoned mid-flight: the provider may already
        // have spent the stored refresh credential.
        let renewal = tokio::spawn(async move {
            let result = app.refresh_list_account_locked(account).await;
            (guard, result)
        });
        match tokio::time::timeout(INTERACTIVE_REFRESH_WAIT, renewal).await {
            Ok(Ok((guard, result))) => Ok((guard, Some(result?))),
            Ok(Err(_)) => Err(AppError::Repository(
                "list account refresh task failed".into(),
            )),
            Err(_) => Err(refresh_pending(None, Utc::now())),
        }
    }
    pub(crate) async fn refresh_list_account_locked(
        &self,
        account: UserListAccount,
    ) -> AppResult<UserListAccount> {
        let mut account = self.settle_unsaved_renewal(account).await?;
        if account.status != UserListAccountStatus::Active {
            return Err(reconnect_this_account());
        }
        let now = Utc::now();
        if !needs_refresh(&account, now) {
            return Ok(account);
        }
        let runtime = &self.services.lists.account_runtime;
        // Callers hold the account lock, so concurrent refreshes cannot spend a
        // rotating refresh credential twice. Only an answer that the grant is
        // gone requires reconnect; any other failure leaves the account linked
        // and retries it after a growing pause, until the safety net below.
        // The stored refresh deadline is not checked locally: a fast host clock
        // would expire good accounts, and the provider answers for itself.
        if let Some(backoff) = runtime.refresh_backoff(&account.id, now) {
            return Err(refresh_pending(Some(backoff), now));
        }
        let app = account
            .credential
            .app_config
            .as_ref()
            .map(|values| ListProviderAppConfig {
                client_id: values.get("client_id").cloned().unwrap_or_default(),
                client_secret: values.get("client_secret").cloned().unwrap_or_default(),
                redirect_uri: values.get("redirect_uri").cloned().unwrap_or_default(),
                access_token: values.get("access_token").cloned(),
            });
        let previous = account.clone();
        let error = match self
            .services
            .lists
            .auth
            .renew(&account.provider, &account.credential, app.as_ref())
            .await
        {
            Ok(mut token) => {
                runtime.clear_refresh_backoff(&account.id);
                token.app_config = account.credential.app_config;
                account.credential = token;
                account.status = UserListAccountStatus::Active;
                account.error_message = None;
                account.last_refresh_at = Some(now);
                account.updated_at = now;
                // The provider has already spent the stored refresh credential,
                // so the renewed one in hand is the only usable grant. When it
                // cannot be saved it is kept in memory and used for this
                // request, and the next use of the account saves it first.
                if let Some(saved) = self.save_renewed_account(account.clone()).await {
                    return Ok(saved);
                }
                runtime.keep_unsaved_renewal(UnsavedRenewal {
                    renewed: account.clone(),
                    spent: previous.credential,
                });
                return Ok(account);
            }
            Err(error) => error,
        };
        let code = auth_failure_code(&error);
        if code.is_some_and(renew_requires_reconnect) {
            self.mark_list_account_reconnect_required(previous, now)
                .await?;
            return Err(reconnect_this_account());
        }
        // Trouble short of the provider, with no answer about the grant:
        // the local request slots, a connection that never got an HTTP answer,
        // this instance's own enrollment with the relay, or the relay itself
        // being busy or down. Reconnecting the account cannot fix any of these,
        // so they neither count towards the safety net nor grow the backoff.
        if code.is_none_or(|code| {
            matches!(
                code,
                "busy"
                    | "transport_unavailable"
                    | "instance_auth_unavailable"
                    | "instance_auth_required"
                    | "relay_unavailable"
            )
        }) {
            let backoff = runtime.pause_refresh(&account.id, now);
            return Err(refresh_pending(Some(backoff), now));
        }
        let rate_limited = code == Some(RATE_LIMITED);
        let retry_after = match &error {
            AppError::TemporaryUnavailable { retry_after, .. } if rate_limited => *retry_after,
            _ => None,
        };
        let backoff = runtime.record_refresh_failure(&account.id, now, retry_after, rate_limited);
        let mut failures = account.credential.refresh_failures.unwrap_or(
            scryer_domain::ListAccountRefreshFailures {
                count: 0,
                since: now,
            },
        );
        failures.count = failures.count.saturating_add(1);
        if failures.count >= REFRESH_FAILURE_LIMIT
            && now - failures.since >= Duration::hours(REFRESH_FAILURE_MIN_SPAN_HOURS)
        {
            self.mark_list_account_reconnect_required(previous, now)
                .await?;
            return Err(reconnect_this_account());
        }
        account.credential.refresh_failures = Some(failures);
        account.updated_at = now;
        // Best effort: losing one count only delays the safety net.
        let _ = self.services.lists.accounts.update(account).await;
        if rate_limited {
            return Err(rate_limited_failure(retry_after));
        }
        Err(refresh_pending(Some(backoff), now))
    }
    /// Save a renewed account, retrying a failed write a few times.
    async fn save_renewed_account(&self, account: UserListAccount) -> Option<UserListAccount> {
        for _ in 0..RENEWED_SAVE_ATTEMPTS {
            match self.services.lists.accounts.update(account.clone()).await {
                Ok(saved) => return Some(saved),
                Err(_) => tokio::task::yield_now().await,
            }
        }
        None
    }
    /// Save a renewed credential kept in memory after its save failed, before
    /// the stored row is used for anything: the stored grant is already spent.
    /// Until that save succeeds the account answers that it is still
    /// refreshing, and nothing is asked of the provider. A stored row that has
    /// changed since the renewal (saved, relinked or expired) supersedes it.
    async fn settle_unsaved_renewal(&self, stored: UserListAccount) -> AppResult<UserListAccount> {
        let runtime = &self.services.lists.account_runtime;
        let Some(unsaved) = runtime.take_unsaved_renewal(&stored.id) else {
            return Ok(stored);
        };
        if stored.status != UserListAccountStatus::Active || stored.credential != unsaved.spent {
            return Ok(stored);
        }
        if let Some(saved) = self.save_renewed_account(unsaved.renewed.clone()).await {
            return Ok(saved);
        }
        runtime.keep_unsaved_renewal(unsaved);
        Err(refresh_pending(None, Utc::now()))
    }
    async fn mark_list_account_reconnect_required(
        &self,
        mut account: UserListAccount,
        now: DateTime<Utc>,
    ) -> AppResult<UserListAccount> {
        account.status = UserListAccountStatus::Expired;
        account.error_message = Some("Reconnect this list account to resume syncing.".into());
        account.updated_at = now;
        self.services
            .lists
            .account_runtime
            .forget_account_sources(&account.id);
        self.services.lists.accounts.update(account).await
    }
    pub async fn unlink_list_account(&self, actor: &User, id: &str) -> AppResult<String> {
        // A renewal in flight holds the lock for up to the relay deadline. Waiting
        // for it, rather than unlinking beside it, means the revoke below reads
        // the credential that renewal saved instead of one it already spent.
        let guard = self
            .services
            .lists
            .account_runtime
            .lock_account_within(id, UNLINK_LOCK_WAIT)
            .await
            .ok_or_else(|| {
                AppError::temporary_unavailable(
                    "list account is refreshing; try unlinking again shortly",
                    Some(REFRESHING_RETRY_AFTER),
                )
            })?;
        let account = self.owned_list_account(actor, id).await?;
        // Reserve bounded task capacity before removing the only durable handle.
        let permit = self
            .services
            .lists
            .account_runtime
            .revocations
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| AppError::Repository("list account unlink unavailable".into()))?;
        let event = crate::events::domain_events::new_user_domain_event(
            actor,
            actor.id.clone(),
            scryer_domain::DomainEventPayload::ConfigurationChanged(
                scryer_domain::ConfigurationChangedEventData {
                    resource_type: "list_account".into(),
                    resource_id: Some(id.into()),
                    action: scryer_domain::ConfigurationChangeAction::Deleted,
                },
            ),
        );
        let app = self.clone();
        let gateway = self.services.lists.auth.clone();
        let id = id.to_owned();
        let owner = actor.id.clone();
        // Detaching the caller must not cancel a committed unlink's revoke attempt.
        tokio::spawn(async move {
            let _guard = guard;
            let _permit = permit;
            app.services.lists.accounts.unlink(&id, &owner).await?;
            app.services
                .lists
                .account_runtime
                .forget_account_sources(&id);
            // A renewal that could not be saved holds the only live grant.
            let credential = app
                .services
                .lists
                .account_runtime
                .take_unsaved_renewal(&id)
                .filter(|unsaved| unsaved.spent == account.credential)
                .map_or(account.credential, |unsaved| unsaved.renewed.credential);
            // Never retry an ambiguous revoke or restore the erased local credential.
            let _ = tokio::time::timeout(
                std::time::Duration::from_secs(25),
                gateway.revoke(&account.provider, &credential, None),
            )
            .await;
            if app.append_domain_event(event).await.is_err() {
                tracing::warn!("could not record the committed list account unlink event");
            }
            Ok::<String, AppError>(id)
        })
        .await
        .map_err(|_| AppError::Repository("list account unlink task failed".into()))?
    }
}
