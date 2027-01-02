use super::*;
use crate::lib_tests::request_rules_support::InMemoryRequestRuleRepo;
use std::assert_matches;

#[tokio::test]
async fn unbuildable_persisted_rules_hold_only_their_enforcing_scope() {
    use crate::ports::RequestRuleSetRepository;
    for include_healthy_rule in [false, true] {
        for (enabled, in_scope, should_hold) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
        ] {
            let mut harness = bootstrap_media_request_app();
            harness.user.authorization.default_library =
                scryer_domain::LibraryPermissionMask::from_permissions([
                    scryer_domain::LibraryPermission::Request,
                    scryer_domain::LibraryPermission::AutoApproveRequests,
                ]);
            let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
            if include_healthy_rule {
                let healthy = create_rule(&harness, "Healthy approval", APPROVE_EVERYTHING).await;
                enable(&harness, &healthy.rule_set.id).await;
            }
            let broken = create_rule(&harness, "Broken policy", DENY_EVERYTHING).await;
            if enabled {
                enable(&harness, &broken.rule_set.id).await;
            }
            if !in_scope {
                harness
                    .request_rules
                    .update_rule_set_metadata(
                        &broken.rule_set.id,
                        "Broken policy",
                        "",
                        &["another-library".into()],
                        Utc::now(),
                    )
                    .await
                    .unwrap();
            }
            // Simulate a stored policy made invalid by a runtime upgrade, bypassing
            // authoring validation at the persistence boundary.
            let mut revision = broken.revision.clone();
            revision.revision_number += 1;
            revision.rego_source = "not valid rego {".into();
            harness
                .request_rules
                .add_revision(&revision, Utc::now(), None)
                .await
                .unwrap();
            harness.app.rebuild_request_rules_engine().await.unwrap();
            let cache = harness.app.request_rules_engine_snapshot();
            assert!(!cache.unavailable);
            assert_eq!(cache.load_errors.contains_key(&broken.rule_set.id), enabled);
            let id = submit(&harness, &library_id, 9047, None).await;
            let requests = harness.media_requests.requests.lock().await;
            let request = requests.iter().find(|request| request.id == id).unwrap();
            assert_eq!(
                request.status,
                if should_hold {
                    MediaRequestStatus::Pending
                } else {
                    MediaRequestStatus::Approved
                }
            );
            if should_hold {
                let traces = harness.request_rule_decisions.recorded().await;
                let trace = traces.last().unwrap();
                assert_eq!(
                    trace.fallback_reason.as_deref(),
                    Some(RequestFallback::Error.code())
                );
                assert!(trace.votes_json.contains(&broken.rule_set.id));
                assert!(harness.titles.store.lock().await.is_empty());
            }
        }
    }
}

#[tokio::test]
async fn unreadable_request_rule_tag_registry_holds_the_persisted_request() {
    let harness = bootstrap_media_request_app();
    let detail = create_rule(&harness, "Approve with tags", APPROVE_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;
    harness.titles.fail_tag_reads.store(true, Ordering::SeqCst);
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let request_id = submit(&harness, &library_id, 9047, Some(30)).await;
    let rows = harness.media_requests.requests.lock().await;
    let request = rows
        .iter()
        .find(|request| request.id == request_id)
        .unwrap();
    assert_eq!(request.status, MediaRequestStatus::Pending);
    assert!(request.policy_tags.is_empty());
    assert!(harness.titles.store.lock().await.is_empty());
    let traces = harness.request_rule_decisions.recorded().await;
    let trace = traces.last().unwrap();
    assert_eq!(trace.request_id, request_id);
    assert_eq!(
        trace.fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
    assert!(trace.tags.iter().any(|tag| tag == "auto-approved"));
}

#[tokio::test]
async fn request_rule_timeout_holds_an_armed_request_and_records_the_error() {
    use scryer_rules::request::{RequestPolicy, RequestRulesEngine, rewrite_package_declaration};
    let harness = bootstrap_media_request_app();
    let source = "package rules\nimport rego.v1\napprove if { count([1 | some i in numbers.range(1, 3000); some j in numbers.range(1, 3000); i == j]) > 0 }";
    // Create an accepted rule, then inject an expensive cached engine to
    // exercise submission-time limits independently of authoring validation.
    let detail = create_rule(&harness, "Bounded evaluation", APPROVE_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;
    let mut limits = scryer_rules::runtime::RuntimeLimits::request_defaults();
    limits.max_execution_time = std::time::Duration::from_millis(1);
    limits.timer_check_interval = std::num::NonZeroU32::new(1).unwrap();
    let engine = RequestRulesEngine::build_with_limits(
        &[RequestPolicy {
            id: detail.rule_set.id.clone(),
            name: "Bounded evaluation".into(),
            rego_source: rewrite_package_declaration(source, &detail.rule_set.id),
        }],
        limits,
    )
    .unwrap();
    {
        let mut guard = harness
            .app
            .services
            .customization
            .request_rules_engine
            .write()
            .unwrap();
        *guard = std::sync::Arc::new(crate::request_rules::RequestRulesEngineCache {
            engine,
            ..crate::request_rules::RequestRulesEngineCache::clone(&guard)
        });
    }
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Pending
    );
    let traces = harness.request_rule_decisions.recorded().await;
    let trace = traces.last().unwrap();
    assert_eq!(
        trace.fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
    assert!(trace.votes_json.contains("error"), "{}", trace.votes_json);
    assert!(harness.titles.store.lock().await.is_empty());
}

#[tokio::test]
async fn hiding_experimental_ui_does_not_disarm_existing_request_rules() {
    let harness = bootstrap_media_request_app();
    let detail = create_rule(&harness, "Deny everything", DENY_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;
    harness
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            crate::settings::keys::EXPERIMENTAL_FEATURES_ENABLED_KEY,
            None,
            "false".into(),
            "test",
            None,
        )
        .await
        .unwrap();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Rejected
    );
    assert!(harness.titles.store.lock().await.is_empty());
}

const APPROVE_WITH_NO_PREVIOUS_REQUEST: &str = r#"package rules
import rego.v1

approve if {
	input.facts.previous_request_count == 0
	input.facts.pending_request_count == 0
}
"#;

const DENY_RESTRICTED_LIBRARY_COPY: &str = r#"package rules
import rego.v1

deny if {
	"restricted-library" in input.facts.exists_in_library_ids
}
"#;

const APPROVE_WITHOUT_LINKED_PROVIDER: &str = r#"package rules
import rego.v1

approve if {
	count(input.requester.linked_providers) == 0
}
"#;

#[tokio::test]
async fn submission_rules_read_history_before_the_new_request_is_persisted() {
    let harness = bootstrap_media_request_app();
    let detail = create_rule(
        &harness,
        "Approve a first request",
        APPROVE_WITH_NO_PREVIOUS_REQUEST,
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;

    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Approved
    );
    assert_eq!(harness.titles.store.lock().await.len(), 1);
}

#[tokio::test]
async fn resubmission_rules_exclude_the_edited_request_from_history() {
    let harness = bootstrap_media_request_app();
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let request_id = submit(&harness, &library_id, 9047, None).await;
    let detail = create_rule(
        &harness,
        "First request on edit",
        r#"package rules
import rego.v1
approve if {
    input.facts.previous_request_count == 0
    input.facts.pending_request_count == 0
    not input.facts.days_since_last_request
}
"#,
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;
    let updated = harness
        .app
        .update_my_media_request(
            &harness.user,
            UpdateMediaRequestInput {
                request_id,
                requested_quality_profile_id: "1080p".into(),
                requested_monitor_type: None,
                requested_monitor_selection: None,
                requested_lease_days: Some(Some(7)),
                requested_required_audio_languages: None,
                requested_preferred_audio_languages: None,
            },
        )
        .await
        .expect("edit pending request");
    assert_eq!(updated.status, MediaRequestStatus::Approved);
}

#[tokio::test]
async fn catalog_fact_collects_every_library_with_a_matching_title() {
    let harness = bootstrap_media_request_app();
    let detail = create_rule(
        &harness,
        "Deny restricted copies",
        DENY_RESTRICTED_LIBRARY_COPY,
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;

    let mut unrestricted = make_due_hydration_title("unrestricted", MediaFacet::Movie, 9047);
    unrestricted.library_id = "unrestricted-library".to_string();
    let mut restricted = make_due_hydration_title("restricted", MediaFacet::Movie, 9047);
    restricted.library_id = "restricted-library".to_string();
    harness
        .titles
        .store
        .lock()
        .await
        .extend([unrestricted, restricted]);

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;

    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Rejected
    );
    assert_eq!(harness.titles.store.lock().await.len(), 2);
}

struct UnreadableExternalAccounts;

#[async_trait::async_trait]
impl crate::ports::UserExternalAccountRepository for UnreadableExternalAccounts {
    async fn create(
        &self,
        _: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn create_or_get_by_provider_identity(
        &self,
        _: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn list_by_user_id(&self, _: &str) -> AppResult<Vec<scryer_domain::UserExternalAccount>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn get_by_id(&self, _: &str) -> AppResult<Option<scryer_domain::UserExternalAccount>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn get_by_provider_identity(
        &self,
        _: scryer_domain::ExternalAccountProvider,
        _: &str,
        _: &str,
    ) -> AppResult<Option<scryer_domain::UserExternalAccount>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn get_pending_claim_by_provider_username(
        &self,
        _: scryer_domain::ExternalAccountProvider,
        _: &str,
        _: &str,
    ) -> AppResult<Option<scryer_domain::UserExternalAccount>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn list_user_ids_by_connection(
        &self,
        _: scryer_domain::ExternalAccountProvider,
        _: &str,
    ) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn list_verified_by_connection(
        &self,
        _: scryer_domain::ExternalAccountProvider,
        _: &str,
    ) -> AppResult<Vec<scryer_domain::UserExternalAccount>> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn update(
        &self,
        _: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn create_auto_added_user_with_account(
        &self,
        _: scryer_domain::User,
        _: scryer_domain::PermissionSet,
        _: scryer_domain::UserExternalAccount,
    ) -> AppResult<(scryer_domain::User, scryer_domain::UserExternalAccount)> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "synthetic external-account read failure".into(),
        ))
    }
}

#[tokio::test]
async fn unreadable_linked_accounts_hold_an_enforcing_request() {
    let mut harness = bootstrap_media_request_app();
    let detail = create_rule(
        &harness,
        "Approve unlinked requesters",
        APPROVE_WITHOUT_LINKED_PROVIDER,
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;
    harness.app = harness.app.clone().with_test_overrides(|services| {
        services.with_external_account_store(Arc::new(UnreadableExternalAccounts))
    });

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;

    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Pending
    );
    assert!(harness.titles.store.lock().await.is_empty());
    let traces = harness.request_rule_decisions.recorded().await;
    assert_eq!(
        traces.last().unwrap().fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
}

struct ReadFailingRequestRuleStore {
    inner: Arc<InMemoryRequestRuleRepo>,
    fail_list: std::sync::atomic::AtomicBool,
    block_first_list: std::sync::atomic::AtomicBool,
    first_list_started: Notify,
    release_first_list: Notify,
}

#[async_trait::async_trait]
impl crate::ports::RequestRuleSetRepository for ReadFailingRequestRuleStore {
    async fn list_rule_sets(&self) -> AppResult<Vec<scryer_domain::RequestRuleSet>> {
        if self.block_first_list.swap(false, Ordering::SeqCst) {
            // Capture the old persisted state before the concurrent mutation,
            // then let the test decide when this rebuild may continue.
            let rule_sets = self.inner.list_rule_sets().await?;
            self.first_list_started.notify_one();
            self.release_first_list.notified().await;
            return Ok(rule_sets);
        }
        if self.fail_list.load(Ordering::SeqCst) {
            return Err(AppError::Repository(
                "synthetic request-rule read failure".into(),
            ));
        }
        self.inner.list_rule_sets().await
    }

    async fn get_rule_set(&self, id: &str) -> AppResult<Option<scryer_domain::RequestRuleSet>> {
        self.inner.get_rule_set(id).await
    }

    async fn create_rule_set(
        &self,
        rule_set: &scryer_domain::RequestRuleSet,
        revision: &scryer_domain::RequestRuleRevision,
        builder_model_json: Option<&str>,
    ) -> AppResult<()> {
        self.inner
            .create_rule_set(rule_set, revision, builder_model_json)
            .await
    }

    async fn add_revision(
        &self,
        revision: &scryer_domain::RequestRuleRevision,
        updated_at: chrono::DateTime<chrono::Utc>,
        builder_model_json: Option<Option<&str>>,
    ) -> AppResult<()> {
        self.inner
            .add_revision(revision, updated_at, builder_model_json)
            .await
    }

    async fn get_builder_model(&self, rule_set_id: &str) -> AppResult<Option<String>> {
        self.inner.get_builder_model(rule_set_id).await
    }

    async fn get_revision(
        &self,
        rule_set_id: &str,
        revision_number: i64,
    ) -> AppResult<Option<scryer_domain::RequestRuleRevision>> {
        self.inner.get_revision(rule_set_id, revision_number).await
    }

    async fn list_revisions(
        &self,
        rule_set_id: &str,
    ) -> AppResult<Vec<scryer_domain::RequestRuleRevision>> {
        self.inner.list_revisions(rule_set_id).await
    }

    async fn update_rule_set_metadata(
        &self,
        id: &str,
        name: &str,
        description: &str,
        library_ids: &[String],
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        self.inner
            .update_rule_set_metadata(id, name, description, library_ids, updated_at)
            .await
    }

    async fn update_rule_set_enabled(
        &self,
        id: &str,
        enabled: bool,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        self.inner
            .update_rule_set_enabled(id, enabled, updated_at)
            .await
    }

    async fn delete_rule_set(&self, id: &str) -> AppResult<()> {
        self.inner.delete_rule_set(id).await
    }
}

#[tokio::test]
async fn failed_mode_refresh_holds_requests_instead_of_using_the_stale_engine() {
    let mut harness = bootstrap_media_request_app();
    let detail = create_rule(&harness, "Approve everything", APPROVE_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;

    let rules = Arc::new(ReadFailingRequestRuleStore {
        inner: harness.request_rules.clone(),
        fail_list: std::sync::atomic::AtomicBool::new(false),
        block_first_list: std::sync::atomic::AtomicBool::new(false),
        first_list_started: Notify::new(),
        release_first_list: Notify::new(),
    });
    harness.app = harness
        .app
        .clone()
        .with_test_overrides(|services| services.with_request_rule_set_store(rules.clone()));
    rules.fail_list.store(true, Ordering::SeqCst);

    let error = harness
        .app
        .set_request_rule_enabled(&harness.manager, &detail.rule_set.id, false)
        .await
        .expect_err("the refresh read should fail after persisting the disarm");
    assert_matches!(
        error,
        AppError::Repository(_)
            | AppError::RepositoryFailure { .. }
            | AppError::RepositoryFailed { .. }
    );
    assert!(harness.app.request_rules_engine_snapshot().unavailable);

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;

    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Pending
    );
    assert!(harness.titles.store.lock().await.is_empty());
    let traces = harness.request_rule_decisions.recorded().await;
    assert_eq!(
        traces.last().unwrap().fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
}

#[tokio::test]
async fn an_older_rebuild_cannot_replace_a_failed_newer_disarm_refresh() {
    let mut harness = bootstrap_media_request_app();
    let detail = create_rule(&harness, "Approve everything", APPROVE_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;

    let rules = Arc::new(ReadFailingRequestRuleStore {
        inner: harness.request_rules.clone(),
        fail_list: std::sync::atomic::AtomicBool::new(false),
        block_first_list: std::sync::atomic::AtomicBool::new(true),
        first_list_started: Notify::new(),
        release_first_list: Notify::new(),
    });
    harness.app = harness
        .app
        .clone()
        .with_test_overrides(|services| services.with_request_rule_set_store(rules.clone()));

    let first_refresh = harness.app.rebuild_request_rules_engine();
    tokio::pin!(first_refresh);
    tokio::select! {
        _ = rules.first_list_started.notified() => {}
        result = &mut first_refresh => {
            panic!("the first refresh should wait after reading the old state: {result:?}");
        }
    }

    rules.fail_list.store(true, Ordering::SeqCst);
    let error = harness
        .app
        .set_request_rule_enabled(&harness.manager, &detail.rule_set.id, false)
        .await
        .expect_err("the newer disarm refresh should fail after persisting the mode");
    assert_matches!(
        error,
        AppError::Repository(_)
            | AppError::RepositoryFailure { .. }
            | AppError::RepositoryFailed { .. }
    );
    assert!(harness.app.request_rules_engine_snapshot().unavailable);

    rules.release_first_list.notify_one();
    assert!(
        (&mut first_refresh).await.is_ok(),
        "the old rebuild may finish, but its result must be discarded"
    );
    assert!(harness.app.request_rules_engine_snapshot().unavailable);

    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    submit(&harness, &library_id, 9047, None).await;

    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Pending
    );
    assert!(harness.titles.store.lock().await.is_empty());
    let traces = harness.request_rule_decisions.recorded().await;
    assert_eq!(
        traces.last().unwrap().fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
}

/// A requester holding Auto-Approve, so only the rules stand between the
/// request and an approval.
fn auto_approving_requester(harness: &mut MediaRequestTestHarness) {
    harness.user.authorization.default_library =
        scryer_domain::LibraryPermissionMask::from_permissions([
            scryer_domain::LibraryPermission::Request,
            scryer_domain::LibraryPermission::AutoApproveRequests,
        ]);
}

#[tokio::test]
async fn unassemblable_facts_hold_a_request_an_enabled_rule_might_deny() {
    let mut harness = bootstrap_media_request_app();
    auto_approving_requester(&mut harness);
    let detail = create_rule(&harness, "Deny everything", DENY_EVERYTHING).await;
    enable(&harness, &detail.rule_set.id).await;
    harness.app = harness.app.clone().with_test_overrides(|services| {
        services.with_external_account_store(Arc::new(UnreadableExternalAccounts))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let preflight = harness
        .app
        .preview_my_request_decision(&harness.user, media_request_input(library_id.clone(), 9047))
        .await
        .expect("pre-flight should answer");
    assert_eq!(preflight.outcome, RequestDecisionOutcome::ManualReview);
    assert_eq!(
        preflight.policy_outcome,
        RequestDecisionOutcome::ManualReview
    );
    assert_eq!(
        preflight.fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );

    submit(&harness, &library_id, 9047, None).await;
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Pending
    );
    assert!(harness.titles.store.lock().await.is_empty());
    let traces = harness.request_rule_decisions.recorded().await;
    let trace = traces.last().unwrap();
    assert_eq!(trace.policy_outcome, RequestDecisionOutcome::ManualReview);
    assert_eq!(
        trace.effective_outcome,
        RequestDecisionOutcome::ManualReview
    );
    assert_eq!(
        trace.fallback_reason.as_deref(),
        Some(RequestFallback::Error.code())
    );
}

#[tokio::test]
async fn without_an_enabled_rule_the_permission_still_approves_when_facts_are_unreadable() {
    let mut harness = bootstrap_media_request_app();
    auto_approving_requester(&mut harness);
    // A disabled rule is not consulted, so nothing reads the facts.
    create_rule(&harness, "Deny everything", DENY_EVERYTHING).await;
    harness.app = harness.app.clone().with_test_overrides(|services| {
        services.with_external_account_store(Arc::new(UnreadableExternalAccounts))
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let preflight = harness
        .app
        .preview_my_request_decision(&harness.user, media_request_input(library_id.clone(), 9047))
        .await
        .expect("pre-flight should answer");
    assert_eq!(preflight.outcome, RequestDecisionOutcome::AutoApprove);
    assert_eq!(
        preflight.fallback_reason.as_deref(),
        Some(crate::request_rules::RequestFallback::LibraryPermission.code())
    );

    submit(&harness, &library_id, 9047, None).await;
    assert_eq!(
        harness.media_requests.requests.lock().await[0].status,
        MediaRequestStatus::Approved
    );
    assert!(harness.request_rule_decisions.recorded().await.is_empty());
}

const DENY_WITH_A_TAG: &str = r#"package rules
import rego.v1

deny if {
	input.request.origin == "manual"
}

add_tags := ["auto-approved"] if {
	input.request.origin == "manual"
}
"#;

#[tokio::test]
async fn a_denial_stands_without_reading_the_tag_registry() {
    let mut harness = bootstrap_media_request_app();
    auto_approving_requester(&mut harness);
    let detail = create_rule(&harness, "Deny with a tag", DENY_WITH_A_TAG).await;
    enable(&harness, &detail.rule_set.id).await;
    harness.titles.fail_tag_reads.store(true, Ordering::SeqCst);
    let reads_before = harness.titles.tag_reads.load(Ordering::SeqCst);
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let preflight = harness
        .app
        .preview_my_request_decision(&harness.user, media_request_input(library_id.clone(), 9047))
        .await
        .expect("pre-flight should answer");
    assert_eq!(preflight.outcome, RequestDecisionOutcome::Deny);
    assert!(preflight.tags.is_empty());

    let request_id = submit(&harness, &library_id, 9047, None).await;
    assert_eq!(
        harness.titles.tag_reads.load(Ordering::SeqCst),
        reads_before
    );
    let rows = harness.media_requests.requests.lock().await;
    let request = rows.iter().find(|row| row.id == request_id).unwrap();
    assert_eq!(request.status, MediaRequestStatus::Rejected);
    assert!(request.policy_tags.is_empty());
    drop(rows);
    let traces = harness.request_rule_decisions.recorded().await;
    let trace = traces.last().unwrap();
    assert_eq!(trace.policy_outcome, RequestDecisionOutcome::Deny);
    assert_eq!(trace.effective_outcome, RequestDecisionOutcome::Deny);
    assert_eq!(trace.fallback_reason, None);
    // The trace still records what the rule asked for.
    assert_eq!(trace.tags, vec!["auto-approved".to_string()]);
}

#[tokio::test]
async fn a_request_waiting_for_a_person_keeps_its_reason_when_tags_are_unreadable() {
    let harness = bootstrap_media_request_app();
    let detail = create_rule(&harness, "Manual with tags", MANUAL_WITH_TWO_TAGS).await;
    enable(&harness, &detail.rule_set.id).await;
    harness.titles.fail_tag_reads.store(true, Ordering::SeqCst);
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);

    let request_id = submit(&harness, &library_id, 9047, None).await;
    let rows = harness.media_requests.requests.lock().await;
    let request = rows.iter().find(|row| row.id == request_id).unwrap();
    assert_eq!(request.status, MediaRequestStatus::Pending);
    assert!(request.policy_tags.is_empty());
    drop(rows);
    let traces = harness.request_rule_decisions.recorded().await;
    let trace = traces.last().unwrap();
    assert_eq!(trace.policy_outcome, RequestDecisionOutcome::ManualReview);
    assert_eq!(
        trace.effective_outcome,
        RequestDecisionOutcome::ManualReview
    );
    assert_eq!(
        trace.fallback_reason.as_deref(),
        Some(crate::request_rules::RequestFallback::RuleManual.code())
    );
}
