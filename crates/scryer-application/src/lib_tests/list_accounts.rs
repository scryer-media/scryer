use super::*;
use crate::lists::account_transport::*;
use crate::lists::accounts::ListAccountPollStatus;
use crate::lists::test_support::{MemoryListStore, subscription};
use crate::lists::{ListPluginProvider, ListProviderClient, UserListAccountRepository};
use scryer_domain::{
    ListAccountCredential, ListPolicy, ListScope, UserListAccount, UserListAccountStatus,
    UserListPolicy,
};
use scryer_plugin_sdk::{
    ListCredential, ListPluginAccountResponse, ListPluginFetchRequest, ListPluginFetchResponse,
    ListPluginHealthResponse, PluginDescriptor, PluginResult,
};
use std::assert_matches;
use std::collections::BTreeMap;

#[derive(Default)]
struct Auth {
    exchanges: AtomicUsize,
    renewals: AtomicUsize,
    revocations: AtomicUsize,
    revocations_completed: AtomicUsize,
    block_revoke: bool,
    revoke_entered: Notify,
    revoke_release: Notify,
    revoke_finished: Notify,
    block_renew: bool,
    entered: Notify,
    release: Notify,
    renew_client: Mutex<Option<String>>,
    /// Failure codes answered by successive renewals before they succeed.
    renew_failures: std::sync::Mutex<Vec<AuthFailureCode>>,
    /// The refresh handle each renewal and revoke was given, in order.
    renewed_handles: std::sync::Mutex<Vec<Option<String>>>,
    revoked_handles: std::sync::Mutex<Vec<Option<String>>>,
    identity: Option<String>,
    /// Failure codes the provider poll answers with, in order, before it approves.
    poll_failures: std::sync::Mutex<std::collections::VecDeque<AuthFailureCode>>,
    polls: AtomicUsize,
    block_poll: bool,
    poll_entered: Notify,
    poll_release: Notify,
    /// Provider, challenge and app each start was asked to authorize with.
    starts: std::sync::Mutex<Vec<(String, String, Option<ListProviderAppConfig>)>>,
    /// Verifier each exchange was asked to prove the link with.
    verifiers: std::sync::Mutex<Vec<String>>,
}
impl Auth {
    fn failing_polls(codes: &[AuthFailureCode]) -> Self {
        Self {
            poll_failures: std::sync::Mutex::new(codes.iter().copied().collect()),
            ..Default::default()
        }
    }
}
/// The pause a rate-limited fixture renewal asks for: longer than the
/// subscription interval, so a sync pause is observable.
const RATE_LIMIT_PAUSE: Duration = Duration::from_hours(12);
fn token() -> ListAccountCredential {
    ListAccountCredential {
        access_token: "fixture-access".into(),
        refresh_handle: Some("fixture-rotated-handle".into()),
        expires_at: Some(chrono::Utc::now() + chrono::Duration::days(7)),
        ..Default::default()
    }
}
#[async_trait]
impl ListAccountAuthGateway for Auth {
    async fn start(&self, input: ListAccountStartRequest) -> AppResult<ListAccountStartResponse> {
        self.starts.lock().unwrap().push((
            input.provider.clone(),
            input.code_challenge.clone(),
            input.app.clone(),
        ));
        Ok(ListAccountStartResponse {
            authorize_url: format!("https://provider.invalid/authorize?state={}", input.state),
            poll_token: matches!(input.provider.as_str(), "plex" | "tmdb")
                .then(|| "fixture-pin".into()),
            expires_in: 600,
        })
    }
    async fn poll(
        &self,
        _: &str,
        _: &str,
        _: Option<&ListProviderAppConfig>,
    ) -> AppResult<Option<ListAccountCredential>> {
        self.polls.fetch_add(1, Ordering::SeqCst);
        self.poll_entered.notify_one();
        if self.block_poll {
            timeout(Duration::from_secs(30), self.poll_release.notified())
                .await
                .expect("poll released");
        }
        if let Some(code) = self.poll_failures.lock().unwrap().pop_front() {
            return Err(auth_failure(code));
        }
        self.exchanges.fetch_add(1, Ordering::SeqCst);
        Ok(Some(token()))
    }
    async fn complete(
        &self,
        input: ListAccountCompleteRequest,
    ) -> AppResult<ListAccountCredential> {
        self.exchanges.fetch_add(1, Ordering::SeqCst);
        self.verifiers
            .lock()
            .unwrap()
            .push(input.code_verifier.clone());
        let mut token = token();
        token.direct = input.app.is_some();
        token.account_id = self.identity.clone();
        Ok(token)
    }
    async fn renew(
        &self,
        _: &str,
        credential: &ListAccountCredential,
        app: Option<&ListProviderAppConfig>,
    ) -> AppResult<ListAccountCredential> {
        self.renewals.fetch_add(1, Ordering::SeqCst);
        self.renewed_handles
            .lock()
            .unwrap()
            .push(credential.refresh_handle.clone());
        *self.renew_client.lock().await = app.map(|app| app.client_id.clone());
        self.entered.notify_one();
        if self.block_renew {
            timeout(Duration::from_secs(30), self.release.notified())
                .await
                .expect("renew released");
        }
        let failure = {
            let mut failures = self.renew_failures.lock().unwrap();
            (!failures.is_empty()).then(|| failures.remove(0))
        };
        match failure {
            Some(AuthFailureCode::RateLimited) => Err(rate_limited_failure(Some(RATE_LIMIT_PAUSE))),
            Some(code) => Err(auth_failure(code)),
            None => Ok(token()),
        }
    }
    async fn revoke(
        &self,
        _: &str,
        credential: &ListAccountCredential,
        _: Option<&ListProviderAppConfig>,
    ) -> AppResult<()> {
        self.revocations.fetch_add(1, Ordering::SeqCst);
        self.revoked_handles
            .lock()
            .unwrap()
            .push(credential.refresh_handle.clone());
        self.revoke_entered.notify_one();
        if self.block_revoke {
            timeout(Duration::from_secs(30), self.revoke_release.notified())
                .await
                .expect("revoke released");
        }
        self.revocations_completed.fetch_add(1, Ordering::SeqCst);
        self.revoke_finished.notify_one();
        Ok(())
    }
}
struct Client {
    descriptor: PluginDescriptor,
    fetch_gate: Option<Arc<FetchGate>>,
    /// Identity reads that fail as "provider unavailable" before one succeeds.
    account_outages: AtomicUsize,
    /// Identity reads the provider was asked for.
    account_reads: AtomicUsize,
}
#[derive(Default)]
struct FetchGate {
    entered: Notify,
    release: Notify,
    fetches: AtomicUsize,
}
#[async_trait]
impl ListProviderClient for Client {
    fn descriptor(&self) -> &PluginDescriptor {
        &self.descriptor
    }
    async fn fetch(
        &self,
        _: ListPluginFetchRequest,
    ) -> AppResult<PluginResult<ListPluginFetchResponse>> {
        if let Some(gate) = &self.fetch_gate {
            if gate.fetches.fetch_add(1, Ordering::SeqCst) == 0 {
                gate.entered.notify_one();
                timeout(Duration::from_secs(30), gate.release.notified())
                    .await
                    .expect("fetch released");
            }
            let mut item = crate::lists::test_support::plugin_item("blocked-item");
            item.external_ids = vec![scryer_plugin_sdk::ListExternalId {
                source: "tvdb".into(),
                kind: None,
                id: "9055".into(),
            }];
            return Ok(PluginResult::Ok(ListPluginFetchResponse {
                items: vec![item],
                ..Default::default()
            }));
        }
        Ok(PluginResult::Ok(Default::default()))
    }
    async fn account(
        &self,
        input: ListCredential,
    ) -> AppResult<PluginResult<ListPluginAccountResponse>> {
        self.account_reads.fetch_add(1, Ordering::SeqCst);
        if self
            .account_outages
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok()
        {
            return Ok(PluginResult::Err(scryer_plugin_sdk::PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::UpstreamUnavailable,
                public_message: "provider unavailable".into(),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            }));
        }
        Ok(PluginResult::Ok(ListPluginAccountResponse {
            external_user_id: input
                .external_user_id
                .unwrap_or_else(|| "external-one".into()),
            username: "fixture-member".into(),
            ..Default::default()
        }))
    }
    async fn health(&self) -> AppResult<PluginResult<ListPluginHealthResponse>> {
        Ok(PluginResult::Ok(Default::default()))
    }
}
struct Plugins {
    clients: Vec<Arc<Client>>,
}
impl Plugins {
    fn new() -> Self {
        let clients=["trakt","plex","tmdb","anilist","mal","simkl"].into_iter().map(|provider|Arc::new(Client {fetch_gate:None,account_outages:AtomicUsize::new(0),account_reads:AtomicUsize::new(0),descriptor:serde_json::from_value(serde_json::json!({"id":format!("{provider}-list"),"name":provider,"version":"1.0.0","sdk_version":scryer_plugin_sdk::SDK_VERSION,"sdk_constraint":scryer_plugin_sdk::current_sdk_constraint(),"provider":{"kind":"list_provider","provider_type":provider,"auth":{"type":"member_account","flow":if provider=="tmdb"{serde_json::json!({"type":"tmdb_approval"})}else{serde_json::json!({"type":"authorization_code","pkce":true})},"exchange":"smg_relay"},"capabilities":{"account":true},"member_key":(provider=="tmdb").then(||serde_json::json!({"label":"Fixture read token","use_as":"account_app"})),"groups":[{"label":"Personal","auth_badge":"member_account","items":[{"id":"watchlist","name":"Watchlist","kinds":["movie"],"source_type":"watchlist","personal":true,"default_interval_seconds":3600}]}]}})).unwrap()})).collect();
        Self { clients }
    }
}
impl ListPluginProvider for Plugins {
    fn client_for_provider(
        &self,
        provider: &str,
        _: &BTreeMap<String, String>,
    ) -> Option<Arc<dyn ListProviderClient>> {
        self.clients
            .iter()
            .find(|client| client.descriptor.provider_type() == provider)
            .map(|client| client.clone() as Arc<dyn ListProviderClient>)
    }
    fn descriptors(&self) -> Vec<PluginDescriptor> {
        self.clients
            .iter()
            .map(|client| client.descriptor.clone())
            .collect()
    }
    fn available_provider_types(&self) -> Vec<String> {
        self.clients
            .iter()
            .map(|client| client.descriptor.provider_type().into())
            .collect()
    }
}
async fn harness(auth: Arc<Auth>) -> MediaRequestTestHarness {
    let mut harness = bootstrap_media_request_app_with_list_plugins(Arc::new(Plugins::new()));
    harness.app.services.lists.auth = auth;
    harness
        .users
        .create(harness.user.clone(), Default::default())
        .await
        .unwrap();
    harness
        .users
        .create(harness.manager.clone(), Default::default())
        .await
        .unwrap();
    super::list_experimental_gate::set_experimental_features(&harness, true).await;
    harness
}
async fn set_member_list_policy(harness: &MediaRequestTestHarness, policy: ListPolicy) {
    harness
        .app
        .services
        .lists
        .policies
        .set(UserListPolicy {
            user_id: harness.user.id.clone(),
            policy,
            updated_by_user_id: None,
            updated_at: chrono::Utc::now(),
        })
        .await
        .unwrap();
}
async fn seed_expired(harness: &MediaRequestTestHarness) -> UserListAccount {
    let now = chrono::Utc::now();
    let account = UserListAccount {
        id: "linked-account".into(),
        user_id: harness.user.id.clone(),
        provider: "trakt".into(),
        external_user_id: "external-one".into(),
        username: "fixture-member".into(),
        display_name: None,
        credential: ListAccountCredential {
            access_token: "fixture-old-access".into(),
            refresh_handle: Some("fixture-old-handle".into()),
            expires_at: Some(now - chrono::Duration::seconds(1)),
            app_config: Some(BTreeMap::from([
                ("client_id".into(), "issuing-client".into()),
                ("client_secret".into(), "issuing-secret".into()),
                (
                    "redirect_uri".into(),
                    "https://instance.invalid/lists/oauth/callback".into(),
                ),
            ])),
            direct: true,
            ..Default::default()
        },
        status: UserListAccountStatus::Active,
        error_message: None,
        linked_at: now,
        last_used_at: None,
        last_refresh_at: None,
        updated_at: now,
    };
    UserListAccountRepository::create(harness.lists.as_ref(), account.clone())
        .await
        .unwrap();
    account
}
#[tokio::test]
async fn a_member_reads_their_own_list_policy() {
    let harness = harness(Arc::new(Auth::default())).await;
    assert_eq!(
        harness.app.my_list_policy(&harness.user).await.unwrap(),
        ListPolicy::Approval
    );
    set_member_list_policy(&harness, ListPolicy::None).await;
    assert_eq!(
        harness.app.my_list_policy(&harness.user).await.unwrap(),
        ListPolicy::None
    );
    // Another member's policy is untouched by this one's.
    assert_eq!(
        harness.app.my_list_policy(&harness.manager).await.unwrap(),
        ListPolicy::Approval
    );
}

#[tokio::test]
async fn a_committed_account_is_not_revoked_when_its_event_fails() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    harness
        .domain_events
        .fail_append
        .store(true, Ordering::SeqCst);
    // Cover both a new account and replacing its credential.
    for _ in 0..2 {
        let start = harness
            .app
            .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
            .await
            .unwrap();
        let view = harness
            .app
            .complete_list_account_link(
                &harness.user,
                &start.session_id,
                &start.state,
                "trakt",
                "fixture-code",
                None,
            )
            .await
            .expect("the committed account remains linked despite the event failure");
        let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &view.account.id)
            .await
            .unwrap()
            .expect("account is stored");
        assert_eq!(stored.status, UserListAccountStatus::Active);
        assert_eq!(stored.credential.access_token, "fixture-access");
        assert_eq!(auth.revocations.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn a_committed_unlink_succeeds_when_its_event_fails() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    harness
        .domain_events
        .fail_append
        .store(true, Ordering::SeqCst);
    let id = harness
        .app
        .unlink_list_account(&harness.user, &account.id)
        .await
        .expect("committed unlink succeeds despite the event failure");
    assert_eq!(id, account.id);
    assert!(
        UserListAccountRepository::get_by_id(harness.lists.as_ref(), &id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(auth.revocations_completed.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn private_account_start_complete_and_poll_store_verified_owner_accounts() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    for provider in ["trakt", "anilist", "mal", "plex", "tmdb"] {
        let start = if provider == "tmdb" {
            // TMDb's approval runs on the member's own key.
            match harness
                .app
                .link_list_account_with_key(
                    &harness.user,
                    provider,
                    "synthetic-read-token",
                    Some("https://instance.invalid"),
                )
                .await
                .unwrap()
            {
                crate::lists::accounts::ListAccountKeyLink::Approval(start) => start,
                crate::lists::accounts::ListAccountKeyLink::Linked(_) => {
                    panic!("TMDb still needs the member's approval")
                }
            }
        } else {
            harness
                .app
                .start_list_account_link(&harness.user, provider, "https://instance.invalid")
                .await
                .unwrap()
        };
        let view = if start.poll_required {
            harness
                .app
                .poll_list_account_link(&harness.user, &start.session_id)
                .await
                .unwrap()
                .account
                .unwrap()
        } else {
            harness
                .app
                .complete_list_account_link(
                    &harness.user,
                    &start.session_id,
                    &start.state,
                    provider,
                    "fixture-code",
                    None,
                )
                .await
                .unwrap()
        };
        assert_eq!(view.account.user_id, harness.user.id);
        assert_eq!(view.account.external_user_id, "external-one");
        assert_eq!(
            UserListAccountRepository::get_by_id(harness.lists.as_ref(), &view.account.id)
                .await
                .unwrap()
                .unwrap()
                .credential
                .refresh_handle
                .as_deref(),
            Some("fixture-rotated-handle")
        );
    }
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 5);
    assert!(
        harness
            .app
            .my_list_accounts(&harness.manager)
            .await
            .unwrap()
            .is_empty()
    );
}
async fn start_plex(harness: &MediaRequestTestHarness) -> String {
    let start = harness
        .app
        .start_list_account_link(&harness.user, "plex", "https://instance.invalid")
        .await
        .unwrap();
    assert!(start.poll_required);
    start.session_id
}
async fn poll_status(harness: &MediaRequestTestHarness, session: &str) -> ListAccountPollStatus {
    harness
        .app
        .poll_list_account_link(&harness.user, session)
        .await
        .unwrap()
        .status
}
#[tokio::test]
async fn private_account_poll_keeps_the_session_after_a_failed_provider_check() {
    let auth = Arc::new(Auth::failing_polls(&[
        AuthFailureCode::ProviderUnavailable,
        AuthFailureCode::ProviderUnavailable,
    ]));
    let harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    for _ in 0..2 {
        assert_eq!(
            poll_status(&harness, &session).await,
            ListAccountPollStatus::Unavailable
        );
    }
    // Another member still cannot reach the retained session.
    assert!(matches!(
        harness
            .app
            .poll_list_account_link(&harness.manager, &session)
            .await,
        Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
    ));
    let view = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap()
        .account
        .expect("the retained session links once the provider answers");
    assert_eq!(view.account.user_id, harness.user.id);
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
    // A later poll repeats the answer without asking the provider again.
    let replay = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap();
    assert_eq!(replay.status, ListAccountPollStatus::Linked);
    assert_eq!(replay.account.unwrap().account.id, view.account.id);
    assert_eq!(auth.polls.load(Ordering::SeqCst), 3);
}
#[tokio::test]
async fn private_account_poll_ends_on_a_definitive_provider_refusal() {
    for code in [
        AuthFailureCode::AccessDenied,
        AuthFailureCode::ProviderNotConfigured,
        AuthFailureCode::ProviderRejected,
        AuthFailureCode::InvalidRequest,
    ] {
        let auth = Arc::new(Auth::failing_polls(&[code]));
        let harness = harness(auth.clone()).await;
        let session = start_plex(&harness).await;
        let Err(AppError::ValidationRefused {
            message, reason, ..
        }) = harness
            .app
            .poll_list_account_link(&harness.user, &session)
            .await
        else {
            panic!("{code} must end the link with the provider's reason");
        };
        assert!(message.ends_with(code.code()), "{message}");
        assert_eq!(reason, auth_failure_reason(code).code());
        assert!(matches!(
            harness
                .app
                .poll_list_account_link(&harness.user, &session)
                .await,
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
        ));
        assert_eq!(auth.polls.load(Ordering::SeqCst), 1);
        assert!(
            harness
                .app
                .my_list_accounts(&harness.user)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
#[tokio::test]
async fn private_account_poll_pauses_provider_checks_after_a_rate_limit() {
    let auth = Arc::new(Auth::failing_polls(&[AuthFailureCode::RateLimited]));
    let harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    let limited_at = chrono::Utc::now();
    let poll_at = |seconds: i64| {
        harness.app.poll_list_account_link_at(
            &harness.user,
            &session,
            limited_at + chrono::Duration::seconds(seconds),
        )
    };
    assert_eq!(
        poll_at(0).await.unwrap().status,
        ListAccountPollStatus::RateLimited
    );
    assert_eq!(
        poll_at(29).await.unwrap().status,
        ListAccountPollStatus::RateLimited
    );
    assert_eq!(
        auth.polls.load(Ordering::SeqCst),
        1,
        "a rate-limited link waits before asking the provider again"
    );
    let linked = poll_at(31).await.unwrap();
    assert_eq!(linked.status, ListAccountPollStatus::Linked);
    assert_eq!(auth.polls.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn private_account_poll_ends_when_the_approved_link_can_never_be_recorded() {
    let auth = Arc::new(Auth {
        block_poll: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    let mut first = Box::pin(harness.app.poll_list_account_link(&harness.user, &session));
    timeout(Duration::from_secs(30), async {
        tokio::select! {
            result = &mut first => panic!("poll finished before the provider answered: {}", result.is_ok()),
            _ = auth.poll_entered.notified() => {}
        }
    })
    .await
    .expect("provider check entered");
    // The member's lists are turned off while the provider is approving the link.
    set_member_list_policy(&harness, ListPolicy::None).await;
    auth.poll_release.notify_one();
    let Err(AppError::UnauthorizedReason { message, reason }) =
        timeout(Duration::from_secs(30), first)
            .await
            .expect("first poll finished")
    else {
        panic!("a write that cannot succeed must end the link with its reason");
    };
    assert_eq!(
        crate::lists::refusal::ListReason::parse(reason),
        Some(crate::lists::refusal::ListReason::PersonalListsNotAllowedMember)
    );
    assert!(message.contains("not allowed"), "{message}");
    set_member_list_policy(&harness, ListPolicy::Approval).await;
    assert!(matches!(
        harness
            .app
            .poll_list_account_link(&harness.user, &session)
            .await,
        Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
    ));
    assert_eq!(auth.polls.load(Ordering::SeqCst), 1);
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
}
#[tokio::test]
async fn private_account_linked_replays_are_bounded_per_member_and_do_not_block_new_links() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let mut sessions = Vec::new();
    // More completed links than the per-member pending cap of 8.
    for _ in 0..10 {
        let session = start_plex(&harness).await;
        assert_eq!(
            poll_status(&harness, &session).await,
            ListAccountPollStatus::Linked
        );
        sessions.push(session);
    }
    for (index, session) in sessions.iter().enumerate() {
        let replay = harness
            .app
            .poll_list_account_link(&harness.user, session)
            .await;
        if index < sessions.len() - 4 {
            assert!(
                matches!(
                    replay,
                    Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
                ),
                "older linked record {index} is evicted"
            );
        } else {
            assert_eq!(replay.unwrap().status, ListAccountPollStatus::Linked);
        }
    }
}
#[tokio::test]
async fn private_account_poll_retries_a_failed_account_write_without_asking_the_provider_again() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    harness.app.services.lists.accounts = Arc::new(FailRotatedWrite {
        store: harness.lists.clone(),
        failing_active_writes: AtomicUsize::new(1),
    });
    assert_eq!(
        poll_status(&harness, &session).await,
        ListAccountPollStatus::Unavailable
    );
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    let view = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap()
        .account
        .expect("the kept grant links on the next poll");
    assert_eq!(auth.polls.load(Ordering::SeqCst), 1);
    let accounts = harness.app.my_list_accounts(&harness.user).await.unwrap();
    assert_eq!(
        accounts.len(),
        1,
        "retrying the write never adds a second account"
    );
    assert_eq!(accounts[0].account.id, view.account.id);
}
#[tokio::test]
async fn private_account_poll_keeps_the_grant_when_the_identity_read_is_briefly_unavailable() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let mut plugins = Plugins::new();
    for client in &mut plugins.clients {
        Arc::get_mut(client).unwrap().account_outages = AtomicUsize::new(1);
    }
    harness.app.services.lists.plugins = Arc::new(plugins);
    let session = start_plex(&harness).await;
    assert_eq!(
        poll_status(&harness, &session).await,
        ListAccountPollStatus::Unavailable
    );
    let view = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap()
        .account
        .expect("the kept grant links once the identity can be read");
    assert_eq!(view.account.user_id, harness.user.id);
    assert_eq!(auth.polls.load(Ordering::SeqCst), 1);
}
fn account_reads(plugins: &Plugins, provider: &str) -> usize {
    plugins
        .clients
        .iter()
        .find(|client| client.descriptor.provider_type() == provider)
        .expect("fixture provider")
        .account_reads
        .load(Ordering::SeqCst)
}
#[tokio::test]
async fn private_account_lists_are_asked_of_the_provider_once_while_they_are_fresh() {
    let mut harness = harness(Arc::new(Auth::default())).await;
    let plugins = Arc::new(Plugins::new());
    harness.app.services.lists.plugins = plugins.clone();
    let account = seed_expired(&harness).await;
    let fresh = chrono::Duration::seconds(crate::lists::accounts::ACCOUNT_SOURCES_FRESH_SECONDS);
    let opened = chrono::Utc::now();
    for (at, reads) in [
        (opened, 1),
        (opened + fresh - chrono::Duration::seconds(1), 1),
        (opened + fresh, 2),
        (opened + fresh + chrono::Duration::seconds(1), 2),
    ] {
        harness
            .app
            .list_account_at(&harness.user, &account.id, at)
            .await
            .unwrap();
        assert_eq!(account_reads(&plugins, "trakt"), reads, "read at {at}");
    }
}
#[tokio::test]
async fn private_account_read_straight_after_linking_does_not_ask_the_provider_again() {
    let mut harness = harness(Arc::new(Auth::default())).await;
    let plugins = Arc::new(Plugins::new());
    harness.app.services.lists.plugins = plugins.clone();
    let session = start_plex(&harness).await;
    let linked = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap()
        .account
        .expect("the approved link");
    assert_eq!(account_reads(&plugins, "plex"), 1);
    let view = harness
        .app
        .list_account(&harness.user, &linked.account.id)
        .await
        .unwrap();
    assert_eq!(view.sources.username, linked.sources.username);
    assert_eq!(account_reads(&plugins, "plex"), 1);
    // A poll whose answer was lost replays the link with the same lists.
    let replayed = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap()
        .account
        .expect("the replayed link");
    assert_eq!(replayed.sources.username, linked.sources.username);
    assert_eq!(account_reads(&plugins, "plex"), 1);
}
#[tokio::test]
async fn private_account_poll_in_progress_is_busy_then_reports_the_link() {
    let auth = Arc::new(Auth {
        block_poll: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    let mut first = Box::pin(harness.app.poll_list_account_link(&harness.user, &session));
    timeout(Duration::from_secs(30), async {
        tokio::select! {
            result = &mut first => panic!("poll finished before the provider answered: {}", result.is_ok()),
            _ = auth.poll_entered.notified() => {}
        }
    })
    .await
    .expect("provider check entered");
    // The browser lost the first response and asks again meanwhile.
    assert_eq!(
        poll_status(&harness, &session).await,
        ListAccountPollStatus::Busy
    );
    auth.poll_release.notify_one();
    let linked = timeout(Duration::from_secs(30), first)
        .await
        .expect("first poll finished")
        .unwrap()
        .account
        .expect("first poll links");
    let again = harness
        .app
        .poll_list_account_link(&harness.user, &session)
        .await
        .unwrap();
    assert_eq!(again.status, ListAccountPollStatus::Linked);
    assert_eq!(again.account.unwrap().account.id, linked.account.id);
    assert_eq!(auth.polls.load(Ordering::SeqCst), 1);
    assert_eq!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .len(),
        1
    );
}
#[tokio::test]
async fn private_account_cancelled_poll_leaves_the_link_pollable() {
    let auth = Arc::new(Auth {
        block_poll: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let session = start_plex(&harness).await;
    {
        let mut first = Box::pin(harness.app.poll_list_account_link(&harness.user, &session));
        timeout(Duration::from_secs(30), async {
            tokio::select! {
                result = &mut first => panic!("poll finished before the provider answered: {}", result.is_ok()),
                _ = auth.poll_entered.notified() => {}
            }
        })
        .await
        .expect("provider check entered");
    }
    // The dropped request released its claim, so the next poll checks again.
    let next = harness.app.poll_list_account_link(&harness.user, &session);
    let next = async {
        auth.poll_release.notify_one();
        next.await
    };
    let view = timeout(Duration::from_secs(30), next)
        .await
        .expect("second poll finished")
        .unwrap()
        .account
        .expect("second poll links");
    assert_eq!(view.account.user_id, harness.user.id);
    assert_eq!(auth.polls.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn private_account_completion_is_single_use_and_gate_rechecked() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let start = harness
        .app
        .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
        .await
        .unwrap();
    assert!(
        harness
            .app
            .complete_list_account_link(
                &harness.manager,
                &start.session_id,
                &start.state,
                "trakt",
                "fixture-code",
                None
            )
            .await
            .is_err()
    );
    let (first, second) = tokio::join!(
        harness.app.complete_list_account_link(
            &harness.user,
            &start.session_id,
            &start.state,
            "trakt",
            "fixture-code",
            None
        ),
        harness.app.complete_list_account_link(
            &harness.user,
            &start.session_id,
            &start.state,
            "trakt",
            "fixture-code",
            None
        )
    );
    assert_ne!(first.is_ok(), second.is_ok());
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
    let pending = harness
        .app
        .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
        .await
        .unwrap();
    set_member_list_policy(&harness, ListPolicy::None).await;
    assert!(
        harness
            .app
            .complete_list_account_link(
                &harness.user,
                &pending.session_id,
                &pending.state,
                "trakt",
                "fixture-code",
                None
            )
            .await
            .is_err()
    );
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn private_account_concurrent_ui_and_sync_refresh_once_and_keep_issuing_app() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    list.source.provider = "trakt".into();
    list.sync.next_at = Some(chrono::Utc::now());
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();
    harness
        .app
        .update_list_provider_app(
            &harness.manager,
            "trakt",
            Some("replacement-client".into()),
            Some("replacement-secret".into()),
            Some("https://instance.invalid/lists/oauth/callback".into()),
            true,
        )
        .await
        .unwrap();
    let (view, report) = timeout(Duration::from_secs(30), async {
        tokio::join!(
            harness.app.list_account(&harness.user, &account.id),
            harness.app.run_list_sync_job(None)
        )
    })
    .await
    .expect("bounded concurrent operations");
    view.unwrap();
    report.unwrap();
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
    assert_eq!(
        auth.renew_client.lock().await.as_deref(),
        Some("issuing-client")
    );
}
struct FailRotatedWrite {
    store: Arc<MemoryListStore>,
    /// Writes of an Active account that fail before writes succeed again.
    failing_active_writes: AtomicUsize,
}
impl FailRotatedWrite {
    fn check_write(&self, account: &UserListAccount) -> AppResult<()> {
        if account.status == UserListAccountStatus::Active
            && self
                .failing_active_writes
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok()
        {
            Err(AppError::Repository(
                "injected rotated write failure".into(),
            ))
        } else {
            Ok(())
        }
    }
}
#[async_trait]
impl UserListAccountRepository for FailRotatedWrite {
    async fn create(&self, account: UserListAccount) -> AppResult<UserListAccount> {
        self.check_write(&account)?;
        UserListAccountRepository::create(self.store.as_ref(), account).await
    }
    async fn update(&self, account: UserListAccount) -> AppResult<UserListAccount> {
        self.check_write(&account)?;
        UserListAccountRepository::update(self.store.as_ref(), account).await
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<UserListAccount>> {
        UserListAccountRepository::get_by_id(self.store.as_ref(), id).await
    }
    async fn list_by_user_id(&self, id: &str) -> AppResult<Vec<UserListAccount>> {
        self.store.list_by_user_id(id).await
    }
    async fn unlink(&self, id: &str, user_id: &str) -> AppResult<()> {
        UserListAccountRepository::unlink(self.store.as_ref(), id, user_id).await
    }
    async fn delete(&self, id: &str) -> AppResult<()> {
        UserListAccountRepository::delete(self.store.as_ref(), id).await
    }
}
#[tokio::test]
async fn private_account_renewed_credential_outlives_a_store_that_keeps_failing() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    let accounts = Arc::new(FailRotatedWrite {
        store: harness.lists.clone(),
        failing_active_writes: AtomicUsize::new(usize::MAX),
    });
    harness.app.services.lists.accounts = accounts.clone();
    let stored = || async {
        UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
            .await
            .unwrap()
            .unwrap()
    };

    // Every save fails, more often than they are retried. The renewed
    // credential still serves this request and the account stays linked.
    let view = harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert_eq!(view.account.status, UserListAccountStatus::Active);
    assert_eq!(
        view.account.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    let unsaved = stored().await;
    assert_eq!(unsaved.status, UserListAccountStatus::Active);
    assert_eq!(
        unsaved.credential.refresh_handle.as_deref(),
        Some("fixture-old-handle")
    );

    // While the store is still failing, the account is reported as still
    // refreshing; the spent grant is never offered to the provider again.
    match harness.app.list_account(&harness.user, &account.id).await {
        Err(AppError::TemporaryUnavailable { .. }) => {}
        Err(other) => panic!("expected a temporary answer, got {other:?}"),
        Ok(_) => panic!("expected a temporary answer while the save keeps failing"),
    }
    assert_eq!(stored().await.status, UserListAccountStatus::Active);

    // Once the store recovers, the next use saves the renewed credential
    // before anything else, without renewing again.
    accounts.failing_active_writes.store(0, Ordering::SeqCst);
    let view = harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert_eq!(
        view.account.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    let saved = stored().await;
    assert_eq!(saved.status, UserListAccountStatus::Active);
    assert_eq!(
        saved.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn private_account_unlink_revokes_the_renewal_that_could_not_be_saved() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    harness.app.services.lists.accounts = Arc::new(FailRotatedWrite {
        store: harness.lists.clone(),
        failing_active_writes: AtomicUsize::new(usize::MAX),
    });
    harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .unwrap();
    harness
        .app
        .unlink_list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert_eq!(auth.revocations.load(Ordering::SeqCst), 1);
    assert_eq!(
        auth.revoked_handles.lock().unwrap().as_slice(),
        [Some("fixture-rotated-handle".to_string())]
    );
}
#[tokio::test]
async fn private_account_renewed_credential_survives_a_failed_save() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    harness.app.services.lists.accounts = Arc::new(FailRotatedWrite {
        store: harness.lists.clone(),
        failing_active_writes: AtomicUsize::new(2),
    });
    let view = harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert_eq!(view.account.status, UserListAccountStatus::Active);
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}
/// Holds the first save of a renewed credential until released.
struct GatedRotatedWrite {
    store: Arc<MemoryListStore>,
    gated: std::sync::atomic::AtomicBool,
    entered: Notify,
    release: Notify,
}
#[async_trait]
impl UserListAccountRepository for GatedRotatedWrite {
    async fn create(&self, account: UserListAccount) -> AppResult<UserListAccount> {
        UserListAccountRepository::create(self.store.as_ref(), account).await
    }
    async fn update(&self, account: UserListAccount) -> AppResult<UserListAccount> {
        if account.credential.refresh_handle.as_deref() == Some("fixture-rotated-handle")
            && self.gated.swap(false, Ordering::SeqCst)
        {
            self.entered.notify_one();
            timeout(Duration::from_secs(30), self.release.notified())
                .await
                .expect("renewed save released");
        }
        UserListAccountRepository::update(self.store.as_ref(), account).await
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<UserListAccount>> {
        UserListAccountRepository::get_by_id(self.store.as_ref(), id).await
    }
    async fn list_by_user_id(&self, id: &str) -> AppResult<Vec<UserListAccount>> {
        self.store.list_by_user_id(id).await
    }
    async fn delete(&self, id: &str) -> AppResult<()> {
        UserListAccountRepository::delete(self.store.as_ref(), id).await
    }
}
#[tokio::test]
async fn private_account_sync_cancelled_after_the_provider_answered_still_saves_the_renewal() {
    let auth = Arc::new(Auth::default());
    let mut harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    follow_private_list(&harness, &account).await;
    let accounts = Arc::new(GatedRotatedWrite {
        store: harness.lists.clone(),
        gated: std::sync::atomic::AtomicBool::new(true),
        entered: Notify::new(),
        release: Notify::new(),
    });
    harness.app.services.lists.accounts = accounts.clone();
    let app = harness.app.clone();
    let sync = tokio::spawn(async move { app.run_list_sync_job(None).await });
    timeout(Duration::from_secs(30), accounts.entered.notified())
        .await
        .expect("renewed save entered");
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
    sync.abort();
    assert!(
        timeout(Duration::from_secs(30), sync)
            .await
            .expect("cancelled sync finished")
            .unwrap_err()
            .is_cancelled()
    );
    // The renewal outlives the cancelled sync and keeps the lock until saved.
    accounts.release.notify_one();
    drop(
        timeout(
            Duration::from_secs(30),
            harness
                .app
                .services
                .lists
                .account_runtime
                .lock_account(&account.id),
        )
        .await
        .expect("renewal released the lock"),
    );
    let mut stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );

    // The next renewal starts from the saved handle, never the spent one.
    stored.credential.expires_at = Some(chrono::Utc::now() - chrono::Duration::seconds(1));
    UserListAccountRepository::update(harness.lists.as_ref(), stored)
        .await
        .unwrap();
    harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert_eq!(
        auth.renewed_handles.lock().unwrap().as_slice(),
        [
            Some("fixture-old-handle".to_string()),
            Some("fixture-rotated-handle".to_string())
        ]
    );
}
#[tokio::test]
async fn private_account_cancelled_sync_renewal_never_replays_the_old_handle() {
    let auth = Arc::new(Auth {
        block_renew: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    follow_private_list(&harness, &account).await;
    let app = harness.app.clone();
    let sync = tokio::spawn(async move { app.run_list_sync_job(None).await });
    timeout(Duration::from_secs(30), auth.entered.notified())
        .await
        .expect("sync renewal entered");
    sync.abort();
    assert!(
        timeout(Duration::from_secs(30), sync)
            .await
            .expect("cancelled sync finished")
            .unwrap_err()
            .is_cancelled()
    );
    // Cancelling the sync does not abandon its renewal mid-flight: until the
    // provider answers, the account keeps its stored grant.
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-old-handle")
    );
    auth.release.notify_one();
    drop(
        timeout(
            Duration::from_secs(30),
            harness
                .app
                .services
                .lists
                .account_runtime
                .lock_account(&account.id),
        )
        .await
        .expect("the renewal released the lock"),
    );
    // Once it answers, the renewed handle is saved, not lost with the sync.
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}
#[tokio::test]
async fn private_account_cancelled_view_finishes_its_renewal_then_releases_the_lock() {
    let auth = Arc::new(Auth {
        block_renew: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    {
        let mut pending = Box::pin(harness.app.list_account(&harness.user, &account.id));
        timeout(Duration::from_secs(30),async {tokio::select! {result=&mut pending=>panic!("renewal completed before cancellation: {}",result.is_ok()),_=auth.entered.notified()=>{}}}).await.expect("renewal entered");
    }
    // Dropping the caller does not abandon the renewal mid-flight.
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-old-handle")
    );
    auth.release.notify_one();
    drop(
        timeout(
            Duration::from_secs(30),
            harness
                .app
                .services
                .lists
                .account_runtime
                .lock_account(&account.id),
        )
        .await
        .expect("background renewal released the lock"),
    );
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}

async fn follow_private_list(
    harness: &MediaRequestTestHarness,
    account: &UserListAccount,
) -> String {
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    list.source.provider = "trakt".into();
    list.sync.next_at = Some(chrono::Utc::now());
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap()
        .id
}

#[tokio::test]
async fn private_account_transient_refresh_failures_keep_the_account_linked_and_retry() {
    for code in [
        AuthFailureCode::ProviderUnavailable,
        AuthFailureCode::RateLimited,
        AuthFailureCode::Busy,
        AuthFailureCode::TransportUnavailable,
        AuthFailureCode::RelayUnavailable,
    ] {
        assert_ne!(auth_failure_class(code), AuthFailureClass::Final, "{code}");
        let auth = Arc::new(Auth {
            renew_failures: std::sync::Mutex::new(vec![code]),
            ..Default::default()
        });
        let harness = harness(auth.clone()).await;
        let account = seed_expired(&harness).await;
        let follow = follow_private_list(&harness, &account).await;

        let report = harness.app.run_list_sync_job(None).await.unwrap();
        assert_eq!(report.failed, 1, "{code}");
        let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.status, UserListAccountStatus::Active, "{code}");
        assert_eq!(stored.error_message, None, "{code}");
        assert_eq!(
            stored.credential.refresh_handle.as_deref(),
            Some("fixture-old-handle"),
            "{code}"
        );
        let sync =
            crate::lists::ListSubscriptionRepository::get_by_id(harness.lists.as_ref(), &follow)
                .await
                .unwrap()
                .unwrap()
                .sync;
        assert_eq!(sync.state, scryer_domain::ListSyncState::Fail, "{code}");
        assert!(sync.next_at.is_some(), "{code}");
        assert_eq!(
            sync.paused_until.is_some(),
            code == AuthFailureCode::RateLimited,
            "{code}: only a rate limit pauses the subscription"
        );
        // Only the provider's own answer counts towards the safety net; the
        // local request slots, a connection with no answer and the relay's
        // own trouble do not.
        let counted = matches!(
            code,
            AuthFailureCode::ProviderUnavailable | AuthFailureCode::RateLimited
        );
        assert_eq!(
            stored
                .credential
                .refresh_failures
                .map(|failures| failures.count),
            counted.then_some(1),
            "{code}"
        );

        // Within the backoff the account answers without renewing again.
        let error = harness
            .app
            .list_account(&harness.user, &account.id)
            .await
            .err()
            .expect("the backoff answers with an error");
        assert_eq!(
            auth_failure_code(&error) == Some(AuthFailureCode::RateLimited),
            code == AuthFailureCode::RateLimited,
            "{code}"
        );
        match error {
            AppError::TemporaryUnavailable { retry_after, .. } => {
                let retry_after = retry_after.expect("a retry hint");
                assert!(retry_after > Duration::ZERO, "{code}");
                if code == AuthFailureCode::RateLimited {
                    assert!(retry_after > Duration::from_mins(5), "{code}");
                }
            }
            other => panic!("{code}: expected a temporary failure, got {other:?}"),
        }
        assert_eq!(auth.renewals.load(Ordering::SeqCst), 1, "{code}");

        // Once the pause passes, the next attempt renews again and recovers.
        harness
            .app
            .services
            .lists
            .account_runtime
            .clear_refresh_backoff(&account.id);
        let view = harness
            .app
            .list_account(&harness.user, &account.id)
            .await
            .unwrap();
        assert_eq!(view.account.status, UserListAccountStatus::Active, "{code}");
        assert_eq!(
            view.account.credential.refresh_handle.as_deref(),
            Some("fixture-rotated-handle"),
            "{code}"
        );
        assert_eq!(view.account.credential.refresh_failures, None, "{code}");
        assert_eq!(auth.renewals.load(Ordering::SeqCst), 2, "{code}");
    }
}

#[test]
fn every_auth_failure_code_has_a_pinned_class() {
    for &code in AuthFailureCode::ALL {
        let expected = match code.code() {
            "provider_unavailable" | "relay_unavailable" | "busy" | "transport_unavailable" => {
                AuthFailureClass::Transient
            }
            "rate_limited" => AuthFailureClass::RateLimited,
            _ => AuthFailureClass::Final,
        };
        assert_eq!(auth_failure_class(code), expected, "{code}");
    }
    assert!(AuthFailureCode::CODES.contains(&"relay_unavailable"));
    assert!(!renew_requires_reconnect(AuthFailureCode::RelayUnavailable));
}

#[test]
fn every_auth_failure_code_names_its_own_reason() {
    let mut reasons = std::collections::BTreeSet::new();
    for &code in AuthFailureCode::ALL {
        let reason = auth_failure_reason(code);
        assert_eq!(
            reason.code(),
            format!("LIST_ACCOUNT_AUTH_{}", code.code().to_ascii_uppercase())
        );
        assert!(reasons.insert(reason), "{reason} names two codes");

        let error = auth_failure(code);
        assert_eq!(auth_failure_code(&error), Some(code));
        assert_eq!(error.validation_reason(), Some(reason.code()));
        assert_eq!(
            error.to_string(),
            format!("validation: list account authentication failed: {code}")
        );
    }
    assert_eq!(AuthFailureCode::parse("not_a_code"), None);
    assert_eq!(
        auth_failure_code(&AppError::Validation("not_a_code".into())),
        None
    );

    // The rate-limited failure is not a validation refusal; its reason is
    // offered separately, and only for that failure.
    let limited = rate_limited_failure(None);
    assert_eq!(limited.validation_reason(), None);
    assert_eq!(
        temporary_failure_reason(&limited),
        Some(crate::lists::refusal::ListReason::AccountAuthRateLimited.code())
    );
    assert_eq!(
        temporary_failure_reason(&AppError::temporary_unavailable(
            "list account refresh is temporarily unavailable",
            None
        )),
        None
    );
    assert_eq!(
        temporary_failure_reason(&auth_failure(AuthFailureCode::RateLimited)),
        None
    );
}

#[tokio::test]
async fn private_account_refusals_on_renew_require_reconnect() {
    for code in [
        AuthFailureCode::ReconnectRequired,
        AuthFailureCode::ProviderRejected,
        AuthFailureCode::AccessDenied,
    ] {
        let auth = Arc::new(Auth {
            renew_failures: std::sync::Mutex::new(vec![code]),
            ..Default::default()
        });
        let harness = harness(auth.clone()).await;
        let account = seed_expired(&harness).await;
        assert!(
            harness
                .app
                .list_account(&harness.user, &account.id)
                .await
                .is_err()
        );
        let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.status, UserListAccountStatus::Expired, "{code}");
    }
    // Relay and configuration faults leave the account linked.
    for code in [
        AuthFailureCode::ProviderNotConfigured,
        AuthFailureCode::InstanceAuthRequired,
        AuthFailureCode::InvalidRequest,
        AuthFailureCode::UnsupportedProvider,
        AuthFailureCode::InvalidProviderResponse,
    ] {
        let auth = Arc::new(Auth {
            renew_failures: std::sync::Mutex::new(vec![code]),
            ..Default::default()
        });
        let harness = harness(auth.clone()).await;
        let account = seed_expired(&harness).await;
        assert!(
            harness
                .app
                .list_account(&harness.user, &account.id)
                .await
                .is_err()
        );
        let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.status, UserListAccountStatus::Active, "{code}");
    }
}

#[tokio::test]
async fn private_account_safety_net_expires_a_credential_that_keeps_failing_for_long_enough() {
    let now = chrono::Utc::now();
    // (prior failures, first failure age, expected status)
    // (prior failures, first failure age, renew answer, expected status, count after)
    let cases = [
        (
            11,
            chrono::Duration::hours(37),
            AuthFailureCode::ProviderUnavailable,
            UserListAccountStatus::Expired,
            0,
        ),
        (
            11,
            chrono::Duration::hours(1),
            AuthFailureCode::ProviderUnavailable,
            UserListAccountStatus::Active,
            12,
        ),
        (
            3,
            chrono::Duration::hours(72),
            AuthFailureCode::ProviderUnavailable,
            UserListAccountStatus::Active,
            4,
        ),
        // Scryer-side trouble leaves the count alone, however long it lasts.
        (
            11,
            chrono::Duration::hours(37),
            AuthFailureCode::TransportUnavailable,
            UserListAccountStatus::Active,
            11,
        ),
        (
            11,
            chrono::Duration::hours(37),
            AuthFailureCode::Busy,
            UserListAccountStatus::Active,
            11,
        ),
        (
            11,
            chrono::Duration::hours(37),
            AuthFailureCode::InstanceAuthRequired,
            UserListAccountStatus::Active,
            11,
        ),
        (
            11,
            chrono::Duration::hours(37),
            AuthFailureCode::RelayUnavailable,
            UserListAccountStatus::Active,
            11,
        ),
    ];
    for (count, age, answer, expected, count_after) in cases {
        let auth = Arc::new(Auth {
            renew_failures: std::sync::Mutex::new(vec![answer]),
            ..Default::default()
        });
        let harness = harness(auth.clone()).await;
        let mut account = seed_expired(&harness).await;
        account.credential.refresh_failures = Some(scryer_domain::ListAccountRefreshFailures {
            count,
            since: now - age,
        });
        UserListAccountRepository::update(harness.lists.as_ref(), account.clone())
            .await
            .unwrap();
        assert!(
            harness
                .app
                .list_account(&harness.user, &account.id)
                .await
                .is_err()
        );
        let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            stored.status, expected,
            "{count} failures over {age}, {answer}"
        );
        if expected == UserListAccountStatus::Active {
            assert_eq!(
                stored
                    .credential
                    .refresh_failures
                    .map(|failures| failures.count),
                Some(count_after),
                "{answer}"
            );
        }
        assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn private_account_past_local_refresh_deadline_still_asks_the_provider() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let mut account = seed_expired(&harness).await;
    account.credential.refresh_expires_at = Some(chrono::Utc::now() - chrono::Duration::minutes(1));
    UserListAccountRepository::update(harness.lists.as_ref(), account.clone())
        .await
        .unwrap();
    assert!(
        harness
            .app
            .list_account(&harness.user, &account.id)
            .await
            .is_ok()
    );
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    // A fast host clock must not expire a good grant: the provider decides.
    assert_eq!(stored.status, UserListAccountStatus::Active);
    assert_eq!(
        stored.credential.refresh_handle.as_deref(),
        Some("fixture-rotated-handle")
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn private_account_view_and_unlink_do_not_wait_out_a_slow_renewal() {
    let auth = Arc::new(Auth {
        block_renew: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;

    // The view answers that the account is still refreshing instead of
    // waiting on the provider.
    let error = harness
        .app
        .list_account(&harness.user, &account.id)
        .await
        .err()
        .expect("the view does not wait out the renewal");
    assert_matches!(
        error,
        AppError::TemporaryUnavailable {
            retry_after: Some(_),
            ..
        },
        "{error:?}"
    );
    // An unlink gives up waiting for the lock the renewal holds, rather than
    // revoking beside it; the account stays linked.
    assert_matches!(
        harness
            .app
            .unlink_list_account(&harness.user, &account.id)
            .await,
        Err(AppError::TemporaryUnavailable { .. })
    );
    assert_eq!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);

    // Once the renewal finishes and saves, unlink proceeds and revokes the
    // credential it saved.
    auth.release.notify_one();
    harness
        .app
        .unlink_list_account(&harness.user, &account.id)
        .await
        .unwrap();
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
    assert_eq!(auth.revocations.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn private_account_refused_grant_requires_reconnect_without_replay() {
    let auth = Arc::new(Auth {
        renew_failures: std::sync::Mutex::new(vec![AuthFailureCode::ReconnectRequired]),
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    let follow = follow_private_list(&harness, &account).await;

    let report = harness.app.run_list_sync_job(None).await.unwrap();
    assert_eq!(report.failed, 1);
    let stored = UserListAccountRepository::get_by_id(harness.lists.as_ref(), &account.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.status, UserListAccountStatus::Expired);
    assert!(stored.error_message.is_some());
    let sync = crate::lists::ListSubscriptionRepository::get_by_id(harness.lists.as_ref(), &follow)
        .await
        .unwrap()
        .unwrap()
        .sync;
    assert_eq!(sync.state, scryer_domain::ListSyncState::Fail);

    assert!(
        harness
            .app
            .list_account(&harness.user, &account.id)
            .await
            .is_err()
    );
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn private_account_unlink_revokes_even_when_event_write_fails_and_gate_is_off() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();
    super::list_experimental_gate::set_experimental_features(&harness, false).await;
    assert_eq!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        harness
            .app
            .my_list_subscriptions(&harness.user)
            .await
            .unwrap()
            .len(),
        1
    );
    harness
        .domain_events
        .fail_append
        .store(true, Ordering::SeqCst);
    assert_eq!(
        harness
            .app
            .unlink_list_account(&harness.user, &account.id)
            .await
            .unwrap(),
        account.id
    );
    assert_eq!(auth.revocations.load(Ordering::SeqCst), 1);
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        harness
            .app
            .my_list_subscriptions(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn private_account_disabled_owner_sync_skips_refresh_and_provider_fetch() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let account = seed_expired(&harness).await;
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    list.source.provider = "trakt".into();
    list.sync.next_at = Some(chrono::Utc::now());
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();
    harness
        .users
        .store
        .lock()
        .await
        .iter_mut()
        .find(|user| user.id == harness.user.id)
        .unwrap()
        .set_login_status(scryer_domain::UserLoginStatus::Disabled);
    let report = harness.app.run_list_sync_job(None).await.unwrap();
    assert_eq!(report.off, 1);
    assert_eq!(auth.renewals.load(Ordering::SeqCst), 0);
    assert!(harness.media_requests.requests.lock().await.is_empty());
}

#[tokio::test]
async fn private_account_byo_links_snapshot_registration_and_rejects_simkl_override() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth).await;
    for provider in ["trakt", "anilist", "mal"] {
        harness
            .app
            .update_list_provider_app(
                &harness.manager,
                provider,
                Some("issuing-client".into()),
                Some("issuing-secret".into()),
                Some("https://instance.invalid/lists/oauth/callback".into()),
                true,
            )
            .await
            .unwrap();
        let start = harness
            .app
            .start_list_account_link(&harness.user, provider, "https://instance.invalid")
            .await
            .unwrap();
        assert_eq!(start.authorization_origin, "https://instance.invalid");
        let linked = harness
            .app
            .complete_list_account_link(
                &harness.user,
                &start.session_id,
                &start.state,
                provider,
                "fixture-code",
                None,
            )
            .await
            .unwrap();
        assert!(linked.account.credential.direct);
        assert_eq!(
            linked.account.credential.app_config.as_ref().unwrap()["client_id"],
            "issuing-client"
        );
    }
    assert!(
        harness
            .app
            .update_list_provider_app(
                &harness.manager,
                "simkl",
                Some("client".into()),
                Some("secret".into()),
                Some("https://instance.invalid/lists/oauth/callback".into()),
                true
            )
            .await
            .is_err()
    );
}

#[tokio::test]
async fn provider_app_secret_is_optional_only_for_trakt_and_mal() {
    let harness = harness(Arc::new(Auth::default())).await;
    for (provider, secret, saved) in [
        ("trakt", None, true),
        ("trakt", Some("legacy-secret"), true),
        ("anilist", None, false),
        ("anilist", Some("issuing-secret"), true),
        ("mal", None, true),
        ("mal", Some("issuing-secret"), true),
        ("simkl", None, false),
        ("simkl", Some("issuing-secret"), false),
    ] {
        // Start each case from no stored app, so an earlier secret is never kept.
        let _ = harness
            .app
            .update_list_provider_app(&harness.manager, provider, None, None, None, false)
            .await;
        let result = harness
            .app
            .update_list_provider_app(
                &harness.manager,
                provider,
                Some("issuing-client".into()),
                secret.map(Into::into),
                Some("https://instance.invalid/lists/oauth/callback".into()),
                true,
            )
            .await;
        assert_eq!(result.is_ok(), saved, "{provider} with secret {secret:?}");
        if let Ok(view) = result {
            assert!(view.enabled);
            assert_eq!(view.client_secret_set, secret.is_some());
        }
    }
}

#[tokio::test]
// Recomputes the OAuth PKCE S256 challenge the way RFC 7636 fixes it.
#[allow(clippy::disallowed_methods)]
async fn byo_trakt_link_without_a_secret_proves_a_fresh_s256_verifier() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    harness
        .app
        .update_list_provider_app(
            &harness.manager,
            "trakt",
            Some("issuing-client".into()),
            None,
            Some("https://instance.invalid/lists/oauth/callback".into()),
            true,
        )
        .await
        .unwrap();
    for _ in 0..2 {
        let start = harness
            .app
            .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
            .await
            .unwrap();
        let linked = harness
            .app
            .complete_list_account_link(
                &harness.user,
                &start.session_id,
                &start.state,
                "trakt",
                "fixture-code",
                None,
            )
            .await
            .unwrap();
        assert!(linked.account.credential.direct);
        assert_eq!(
            linked.account.credential.app_config.as_ref().unwrap()["client_secret"],
            ""
        );
    }
    let starts = auth.starts.lock().unwrap().clone();
    let verifiers = auth.verifiers.lock().unwrap().clone();
    assert_eq!(starts.len(), 2);
    assert_eq!(verifiers.len(), 2);
    assert_ne!(verifiers[0], verifiers[1]);
    for ((provider, challenge, app), verifier) in starts.iter().zip(&verifiers) {
        assert_eq!(provider, "trakt");
        let app = app.as_ref().unwrap();
        assert_eq!(app.client_id, "issuing-client");
        assert!(app.client_secret.is_empty());
        assert!((43..=128).contains(&verifier.len()));
        assert!(
            verifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte))
        );
        let expected = base64_simd::URL_SAFE_NO_PAD.encode_to_string(
            aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, verifier.as_bytes()).as_ref(),
        );
        assert_eq!(challenge, &expected);
    }
}

#[tokio::test]
async fn a_grant_that_cannot_be_linked_after_the_exchange_is_revoked() {
    let auth = Arc::new(Auth {
        identity: Some("   ".into()),
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let start = harness
        .app
        .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
        .await
        .unwrap();

    let error = harness
        .app
        .complete_list_account_link(
            &harness.user,
            &start.session_id,
            &start.state,
            "trakt",
            "fixture-code",
            None,
        )
        .await
        .err()
        .expect("a grant without an account identity is not linked");

    assert!(
        error.to_string().contains("no account identity"),
        "{error:?}"
    );
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
    assert_eq!(auth.revocations.load(Ordering::SeqCst), 1);
    assert_eq!(
        auth.revoked_handles.lock().unwrap().as_slice(),
        &[Some("fixture-rotated-handle".to_string())]
    );
}

#[tokio::test]
async fn a_cancelled_link_can_no_longer_be_completed() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    let start = harness
        .app
        .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
        .await
        .unwrap();

    harness
        .app
        .cancel_list_account_link(&harness.user, &start.session_id)
        .await
        .expect("the owner cancels the link");
    // Cancelling again, or a session that never existed, answers the same.
    harness
        .app
        .cancel_list_account_link(&harness.user, &start.session_id)
        .await
        .expect("a second cancel is not an error");

    assert!(
        harness
            .app
            .complete_list_account_link(
                &harness.user,
                &start.session_id,
                &start.state,
                "trakt",
                "fixture-code",
                None,
            )
            .await
            .is_err(),
        "a cancelled link is gone"
    );
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn private_account_reconnect_different_identity_does_not_rebind_existing_follow() {
    let auth = Arc::new(Auth {
        identity: Some("external-two".into()),
        ..Default::default()
    });
    let harness = harness(auth).await;
    let account = seed_expired(&harness).await;
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    list.source.provider = "trakt".into();
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();
    let start = harness
        .app
        .start_list_account_link(&harness.user, "trakt", "https://instance.invalid")
        .await
        .unwrap();
    let linked = harness
        .app
        .complete_list_account_link(
            &harness.user,
            &start.session_id,
            &start.state,
            "trakt",
            "fixture-code",
            None,
        )
        .await
        .unwrap();
    assert_ne!(linked.account.id, account.id);
    assert_eq!(linked.account.external_user_id, "external-two");
    assert_eq!(
        harness
            .app
            .my_list_subscriptions(&harness.user)
            .await
            .unwrap()[0]
            .credential_id
            .as_deref(),
        Some(account.id.as_str())
    );
}

#[tokio::test]
async fn private_follow_lifecycle_waits_for_fetch_then_stale_sync_snapshot_is_skipped() {
    use crate::lists::ListSubscriptionRepository;
    use crate::lists::sync::{ListSyncContext, SubscriptionSyncOutcome, sync_subscription};
    use crate::lists::test_support::{FixtureResolver, ScriptedCharts, route};
    use std::future::Future;
    use std::task::Poll;
    for unfollow in [false, true] {
        let mut harness = harness(Arc::new(Auth::default())).await;
        let account = seed_expired(&harness).await;
        let gate = Arc::new(FetchGate::default());
        let mut plugins = Plugins::new();
        for client in &mut plugins.clients {
            Arc::get_mut(client).unwrap().fetch_gate = Some(gate.clone());
        }
        harness.app.services.lists.plugins = Arc::new(plugins);
        let mut snapshot = subscription("private-follow");
        snapshot.scope = ListScope::Personal;
        snapshot.owner_user_id = harness.user.id.clone();
        snapshot.credential_id = Some(account.id.clone());
        snapshot.source.provider = "trakt".into();
        snapshot.mode = scryer_domain::ListMode::Request;
        snapshot.routes = vec![route(
            MediaFacet::Movie,
            &scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        )];
        snapshot.sync.next_at = Some(chrono::Utc::now());
        ListSubscriptionRepository::create(harness.lists.as_ref(), snapshot.clone())
            .await
            .unwrap();
        // The gateway answers for the title, which is not adult: the owner here
        // is not shown adult titles, so an unknown one would stay out.
        let resolver = FixtureResolver {
            facts: std::sync::Mutex::new(Some(Default::default())),
            ..Default::default()
        };
        let charts = ScriptedCharts::default();
        let configs = crate::lists::provider_settings::ListProviderConfigs::default();
        let actions = crate::lists::AppListActions::new(&harness.app);
        let context = ListSyncContext {
            subscriptions: harness.lists.as_ref(),
            memberships: harness.lists.as_ref(),
            exclusions: harness.lists.as_ref(),
            accounts: harness.lists.as_ref(),
            policies: harness.lists.as_ref(),
            plugins: harness.app.services.lists.plugins.as_ref(),
            charts: &charts,
            resolver: &resolver,
            actions: &actions,
            provider_configs: &configs,
        };
        let mut syncing = Box::pin(sync_subscription(
            &context,
            &snapshot,
            chrono::Utc::now(),
            None,
        ));
        timeout(Duration::from_secs(30),async {tokio::select! { result=&mut syncing=>panic!("sync completed before controlled fetch: {}",result.is_ok()),_=gate.entered.notified()=>{} }}).await.expect("fetch entered");
        let mut lifecycle = Box::pin(async {
            if unfollow {
                harness
                    .app
                    .unsubscribe_visible_list(&harness.user, &snapshot.id)
                    .await
                    .map(|_| ())
            } else {
                harness
                    .app
                    .set_visible_list_enabled(&harness.user, &snapshot.id, false)
                    .await
                    .map(|_| ())
            }
        });
        std::future::poll_fn(|cx| {
            assert_matches!(
                lifecycle.as_mut().poll(cx),
                Poll::Pending,
                "lifecycle must wait behind the credentialed fetch"
            );
            Poll::Ready(())
        })
        .await;
        gate.release.notify_one();
        let (report, changed) = timeout(Duration::from_secs(30), async {
            tokio::join!(&mut syncing, &mut lifecycle)
        })
        .await
        .expect("sync and lifecycle complete");
        changed.unwrap();
        let SubscriptionSyncOutcome::Synced { acted, .. } = report.unwrap() else {
            panic!("in-flight sync must finish before lifecycle succeeds");
        };
        assert_eq!(
            acted.requested, 1,
            "the in-flight request must finish before lifecycle succeeds"
        );
        let before = harness.media_requests.requests.lock().await.len();
        let outcome = timeout(
            Duration::from_secs(30),
            sync_subscription(&context, &snapshot, chrono::Utc::now(), None),
        )
        .await
        .expect("stale sync bounded")
        .unwrap();
        assert_matches!(outcome, SubscriptionSyncOutcome::Off);
        assert_eq!(
            gate.fetches.load(Ordering::SeqCst),
            1,
            "stale queued snapshot must not fetch after disable or unfollow"
        );
        assert_eq!(
            harness.media_requests.requests.lock().await.len(),
            before,
            "no request after successful lifecycle call"
        );
        assert!(harness.titles.store.lock().await.is_empty());
    }
}

#[tokio::test]
async fn private_sync_failure_is_durable_and_visible_only_to_owner() {
    let harness = harness(Arc::new(Auth::default())).await;
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some("missing-account".into());
    list.sync.next_at = Some(chrono::Utc::now());
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();
    assert_eq!(harness.app.run_list_sync_job(None).await.unwrap().failed, 1);
    let filter = DomainEventFilter {
        event_types: Some(vec![DomainEventType::ListSyncFailed]),
        limit: 10,
        ..Default::default()
    };
    let events = harness
        .app
        .list_domain_events(&harness.user, &filter)
        .await
        .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].stream,
        scryer_domain::DomainEventStream::User {
            user_id: harness.user.id.clone()
        }
    );
    assert!(
        harness
            .app
            .list_domain_events(&harness.manager, &filter)
            .await
            .unwrap()
            .is_empty()
    );
    let mut other = harness.user.clone();
    other.id = "other-member".into();
    assert!(
        harness
            .app
            .list_domain_events(&other, &filter)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn private_account_cancelled_unlink_finishes_remote_revoke() {
    let auth = Arc::new(Auth {
        block_revoke: true,
        ..Default::default()
    });
    let harness = harness(auth.clone()).await;
    let mut account = seed_expired(&harness).await;
    account.provider = "simkl".into();
    account.credential.direct = false;
    account.credential.app_config = None;
    UserListAccountRepository::update(harness.lists.as_ref(), account.clone())
        .await
        .unwrap();
    let mut list = subscription("private-follow");
    list.scope = ListScope::Personal;
    list.owner_user_id = harness.user.id.clone();
    list.credential_id = Some(account.id.clone());
    list.source.provider = "simkl".into();
    crate::lists::ListSubscriptionRepository::create(harness.lists.as_ref(), list)
        .await
        .unwrap();

    let app = harness.app.clone();
    let actor = harness.user.clone();
    let account_id = account.id.clone();
    let unlink = tokio::spawn(async move { app.unlink_list_account(&actor, &account_id).await });
    timeout(Duration::from_secs(30), auth.revoke_entered.notified())
        .await
        .expect("unlink committed and revoke entered");
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        harness
            .app
            .my_list_subscriptions(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    unlink.abort();
    assert!(
        timeout(Duration::from_secs(30), unlink)
            .await
            .expect("caller cancellation finished")
            .unwrap_err()
            .is_cancelled()
    );
    auth.revoke_release.notify_one();
    timeout(Duration::from_secs(30), auth.revoke_finished.notified())
        .await
        .expect("detached revoke completed");
    drop(
        timeout(
            Duration::from_secs(30),
            harness
                .app
                .services
                .lists
                .account_runtime
                .lock_account(&account.id),
        )
        .await
        .expect("detached unlink finished"),
    );
    assert_eq!(auth.revocations.load(Ordering::SeqCst), 1);
    assert_eq!(auth.revocations_completed.load(Ordering::SeqCst), 1);
    assert!(
        harness
            .app
            .my_list_accounts(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        harness
            .app
            .my_list_subscriptions(&harness.user)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn private_account_simkl_issuer_is_required_before_single_use_exchange() {
    let auth = Arc::new(Auth::default());
    let harness = harness(auth.clone()).await;
    for issuer in [
        None,
        Some("https://attacker.invalid"),
        Some("https://smg.scryer.media"),
    ] {
        let start = harness
            .app
            .start_list_account_link(&harness.user, "simkl", "https://instance.invalid")
            .await
            .unwrap();
        assert!(matches!(harness
                .app
                .complete_list_account_link(
                    &harness.user,
                    &start.session_id,
                    &start.state,
                    "simkl",
                    "fixture-code",
                    issuer
                )
                .await, Err(error) if error.validation_reason()
                == Some(crate::lists::refusal::ListReason::AccountLinkIssuerInvalid.code())));
        assert_eq!(auth.exchanges.load(Ordering::SeqCst), 0);
        // A rejected issuer consumes the receipt; correcting it cannot replay it.
        assert!(matches!(
            harness
                .app
                .complete_list_account_link(
                    &harness.user,
                    &start.session_id,
                    &start.state,
                    "simkl",
                    "fixture-code",
                    Some("https://simkl.com")
                )
                .await,
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
        ));
        assert_eq!(auth.exchanges.load(Ordering::SeqCst), 0);
    }
    let start = harness
        .app
        .start_list_account_link(&harness.user, "simkl", "https://instance.invalid")
        .await
        .unwrap();
    let account = harness
        .app
        .complete_list_account_link(
            &harness.user,
            &start.session_id,
            &start.state,
            "simkl",
            "fixture-code",
            Some("https://simkl.com"),
        )
        .await
        .unwrap();
    assert_eq!(account.account.provider, "simkl");
    assert_eq!(account.account.user_id, harness.user.id);
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
    assert!(matches!(
        harness
            .app
            .complete_list_account_link(
                &harness.user,
                &start.session_id,
                &start.state,
                "simkl",
                "fixture-code",
                Some("https://simkl.com")
            )
            .await,
        Err(AppError::NotFound(_) | AppError::NotFoundReason { .. })
    ));
    assert_eq!(auth.exchanges.load(Ordering::SeqCst), 1);
}
