//! `disable_quality_profiles`: a rule, or an approver, switches a library's
//! added quality profiles off for the title a request creates.

use super::*;
use crate::null_repositories::InMemoryQualityProfileSlotRepository;
use crate::ports::QualityProfileSlotRepository;
use scryer_domain::{
    EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement,
    TitleProfileSlotOverride,
};

const UHD_KEY: &str = "q0000000000000001";

fn movie_library() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
}

fn uhd_key() -> ProfileSlot {
    ProfileSlot::parse_added(UHD_KEY).expect("generated form")
}

/// The request harness with a profile store in which the movie library adds
/// the 4K quality profile beside each title's main one.
async fn harness_with_added_profile() -> (
    MediaRequestTestHarness,
    Arc<InMemoryQualityProfileSlotRepository>,
) {
    let mut harness = bootstrap_media_request_app();
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    harness.app = harness
        .app
        .with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    assert!(
        harness
            .media_requests
            .profile_slots
            .set(slots.clone())
            .is_ok()
    );
    slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: movie_library(),
            profile_slot: uhd_key(),
            quality_profile_id: "4k".to_string(),
            position: 1,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("the library adds the 4K profile");
    (harness, slots)
}

fn approve_switching_off(names: &str) -> String {
    format!(
        "package rules\nimport rego.v1\n\napprove if {{ input.request.origin == \"manual\" }}\n\n\
         disable_quality_profiles := [{names}] if {{ input.request.origin == \"manual\" }}\n"
    )
}

async fn created_title_id(harness: &MediaRequestTestHarness, request_id: &str) -> String {
    let requests = harness.media_requests.requests.lock().await;
    let request = requests
        .iter()
        .find(|request| request.id == request_id)
        .expect("request stored");
    assert_eq!(request.status, MediaRequestStatus::Approved);
    request
        .created_title_id
        .clone()
        .expect("the approval created a title")
}

async fn effective_keys(
    slots: &InMemoryQualityProfileSlotRepository,
    title_id: &str,
) -> Vec<ProfileSlot> {
    slots
        .effective_profile_slots_for_titles(&[title_id.to_string()])
        .await
        .expect("effective profiles")
        .remove(title_id)
        .unwrap_or_default()
        .into_iter()
        .map(|slot| match slot {
            EffectiveProfileSlot::Main => ProfileSlot::main(),
            EffectiveProfileSlot::Added { profile_slot, .. } => profile_slot,
        })
        .collect()
}

fn switched_off(title_id: &str) -> Vec<TitleProfileSlotOverride> {
    vec![TitleProfileSlotOverride {
        title_id: title_id.to_string(),
        profile_slot: uhd_key(),
        enabled: false,
        quality_profile_id: None,
    }]
}

#[tokio::test]
async fn an_automatic_approval_switches_the_named_profile_off_for_the_new_title() {
    let (harness, slots) = harness_with_added_profile().await;
    let detail = create_rule(&harness, "No 4K", &approve_switching_off("\"4K\"")).await;
    enable(&harness, &detail.rule_set.id).await;

    let request_id = submit(&harness, &movie_library(), 9401, None).await;
    let title_id = created_title_id(&harness, &request_id).await;

    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&title_id)
            .await
            .unwrap(),
        switched_off(&title_id)
    );
    assert_eq!(
        effective_keys(&slots, &title_id).await,
        vec![ProfileSlot::main()],
        "the title keeps files under its main quality profile only"
    );

    let decisions = harness.request_rule_decisions.recorded().await;
    let shaping: crate::request_rules::ArbitratedShaping =
        serde_json::from_str(decisions[0].shaping_json.as_deref().expect("stored"))
            .expect("the shaping reads back");
    let traced = shaping
        .value(RequestActionHead::DisableQualityProfiles)
        .expect("the choice is traced");
    assert_eq!(traced.rule_set_name, "No 4K");
    assert_eq!(traced.value, RequestHeadValue::List(vec!["4K".to_string()]));
}

#[tokio::test]
async fn without_the_head_an_approval_keeps_every_added_profile() {
    let (harness, slots) = harness_with_added_profile().await;
    let detail = create_rule(
        &harness,
        "Approve all",
        "package rules\nimport rego.v1\n\napprove if { input.request.origin == \"manual\" }\n",
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;

    let request_id = submit(&harness, &movie_library(), 9402, None).await;
    let title_id = created_title_id(&harness, &request_id).await;
    slots.place_title(&title_id, &movie_library());

    assert!(
        slots
            .list_title_profile_slot_overrides(&title_id)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        effective_keys(&slots, &title_id).await,
        vec![ProfileSlot::main(), uhd_key()]
    );
}

#[tokio::test]
async fn a_rule_naming_a_profile_no_library_adds_is_refused_at_save() {
    let (harness, _slots) = harness_with_added_profile().await;
    // "1080P" exists but no library adds it; "Nowhere" does not exist.
    for name in ["1080P", "Nowhere"] {
        let refusal = create_rule_result(
            &harness,
            "Switch off",
            &approve_switching_off(&format!("\"{name}\"")),
        )
        .await
        .expect_err("a profile no library adds cannot be switched off");
        let AppError::ValidationRefused { diagnostics, .. } = &refusal else {
            panic!("unexpected refusal: {refusal:?}");
        };
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| {
                diagnostic.code
                    == scryer_rules::diagnostic_codes::RULE_ADDED_QUALITY_PROFILE_UNKNOWN
            })
            .unwrap_or_else(|| panic!("{name}: unexpected diagnostics: {diagnostics:?}"));
        assert!(diagnostic.line.is_some() && diagnostic.column.is_some());
        assert_eq!(diagnostic.path.as_deref(), Some("disable_quality_profiles"));
    }
}

#[tokio::test]
async fn a_profile_the_library_no_longer_adds_sends_the_request_to_manual_review() {
    let (harness, slots) = harness_with_added_profile().await;
    let detail = create_rule(&harness, "No 4K", &approve_switching_off("\"4K\"")).await;
    enable(&harness, &detail.rule_set.id).await;
    slots
        .delete_library_profile_slot(&movie_library(), &uhd_key())
        .await
        .expect("the library stops adding the 4K profile");

    let request_id = submit(&harness, &movie_library(), 9403, None).await;

    let requests = harness.media_requests.requests.lock().await;
    let request = requests
        .iter()
        .find(|request| request.id == request_id)
        .expect("request stored");
    assert_eq!(request.status, MediaRequestStatus::Pending);
    assert!(request.created_title_id.is_none());
    drop(requests);

    let decisions = harness.request_rule_decisions.recorded().await;
    assert_eq!(
        decisions[0].fallback_reason.as_deref(),
        Some(RequestFallback::ShapingInvalid.code())
    );
    let shaping: crate::request_rules::ArbitratedShaping =
        serde_json::from_str(decisions[0].shaping_json.as_deref().expect("stored"))
            .expect("the shaping reads back");
    assert_eq!(shaping.invalid.len(), 1);
    assert_eq!(
        shaping.invalid[0].head,
        RequestActionHead::DisableQualityProfiles
    );
}

async fn approve_with_keys(
    harness: &MediaRequestTestHarness,
    request_id: &str,
    keys: Vec<String>,
) -> AppResult<crate::ApproveMediaRequestOutcome> {
    approve_as(harness, &harness.manager, request_id, Some(keys)).await
}

async fn approve_as(
    harness: &MediaRequestTestHarness,
    actor: &User,
    request_id: &str,
    keys: Option<Vec<String>>,
) -> AppResult<crate::ApproveMediaRequestOutcome> {
    harness
        .app
        .approve_media_request_with_audio_languages(
            actor,
            request_id,
            "1080p",
            None,
            None,
            None,
            None,
            crate::ApprovedAudioLanguages::default(),
            keys,
        )
        .await
}

/// A rule that sends every request to a person and switches the named
/// profiles off for the title an approval creates.
fn review_switching_off(names: &str) -> String {
    format!(
        "package rules\nimport rego.v1\n\nmanual if {{ input.request.origin == \"manual\" }}\n\n\
         disable_quality_profiles := [{names}] if {{ input.request.origin == \"manual\" }}\n"
    )
}

async fn pending_request_switching_off_4k(
    harness: &MediaRequestTestHarness,
    tvdb_id: i64,
) -> String {
    let detail = create_rule(harness, "Review, no 4K", &review_switching_off("\"4K\"")).await;
    enable(harness, &detail.rule_set.id).await;
    let request_id = submit(harness, &movie_library(), tvdb_id, None).await;
    let requests = harness.media_requests.requests.lock().await;
    let request = requests
        .iter()
        .find(|request| request.id == request_id)
        .expect("request stored");
    assert_eq!(request.status, MediaRequestStatus::Pending);
    request_id
}

#[tokio::test]
async fn a_manual_approval_without_a_choice_applies_the_rules_switch_off() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = pending_request_switching_off_4k(&harness, 9405).await;

    let approved = approve_as(&harness, &harness.manager, &request_id, None)
        .await
        .expect("approved");

    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&approved.title_id)
            .await
            .unwrap(),
        switched_off(&approved.title_id),
        "the rule's choice lands with the title the approval creates"
    );
    assert_eq!(
        effective_keys(&slots, &approved.title_id).await,
        vec![ProfileSlot::main()]
    );
}

#[tokio::test]
async fn an_approvers_choice_replaces_the_rules_switch_off() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = pending_request_switching_off_4k(&harness, 9406).await;

    let approved = approve_with_keys(&harness, &request_id, Vec::new())
        .await
        .expect("approved");

    assert!(
        slots
            .list_title_profile_slot_overrides(&approved.title_id)
            .await
            .unwrap()
            .is_empty(),
        "an empty choice keeps every added profile on"
    );
    slots.place_title(&approved.title_id, &movie_library());
    assert_eq!(
        effective_keys(&slots, &approved.title_id).await,
        vec![ProfileSlot::main(), uhd_key()]
    );
}

#[tokio::test]
async fn an_approver_without_library_management_cannot_choose_profiles() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = pending_request_switching_off_4k(&harness, 9407).await;
    let approver = library_permission_user(
        "titles-only-approver",
        &movie_library(),
        &[scryer_domain::LibraryPermission::ManageTitles],
    );

    // A key the library adds and one it does not are refused alike, so the
    // refusal says nothing about which keys exist.
    let mut refusals = Vec::new();
    for keys in [
        vec![UHD_KEY.to_string()],
        vec!["q00000000000000ff".to_string()],
        vec!["not-a-key".to_string()],
        Vec::new(),
    ] {
        let refusal = approve_as(&harness, &approver, &request_id, Some(keys.clone()))
            .await
            .expect_err("choosing profiles needs library management");
        assert_matches!(
            refusal,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. },
            "{keys:?}: {refusal:?}"
        );
        refusals.push(format!("{refusal:?}"));
    }
    refusals.dedup();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert!(harness.titles.store.lock().await.is_empty());

    // Without a choice the same approver approves, and the rule's choice lands.
    let approved = approve_as(&harness, &approver, &request_id, None)
        .await
        .expect("managing titles is enough to approve");
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&approved.title_id)
            .await
            .unwrap(),
        switched_off(&approved.title_id)
    );
}

#[tokio::test]
async fn approving_into_an_existing_title_skips_the_key_check_and_keeps_its_choices() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = submit(&harness, &movie_library(), 9408, None).await;
    harness
        .titles
        .store
        .lock()
        .await
        .push(make_due_hydration_title(
            "existing-movie",
            MediaFacet::Movie,
            9408,
        ));

    let approved = approve_with_keys(&harness, &request_id, vec!["q00000000000000ff".to_string()])
        .await
        .expect("a key the title will never use is not checked");

    assert_eq!(approved.title_id, "existing-movie");
    assert!(
        slots
            .list_title_profile_slot_overrides("existing-movie")
            .await
            .unwrap()
            .is_empty(),
        "an existing title keeps its own choices"
    );
}

#[test]
fn rules_naming_the_same_profiles_in_another_order_agree() {
    let names = |list: &[&str]| {
        RequestHeadValue::List(list.iter().map(|name| (*name).to_string()).collect())
    };
    let head = RequestActionHead::DisableQualityProfiles;

    let agreeing = vec![
        shaping_vote("a", RequestVote::Approve, head, names(&["4K", "Remux"])),
        shaping_vote("b", RequestVote::Approve, head, names(&["Remux", " 4K "])),
    ];
    let arbitration = arbitrate(&agreeing, &[], false);
    assert_eq!(
        arbitration.policy_outcome,
        RequestDecisionOutcome::AutoApprove
    );
    assert!(arbitration.shaping.conflicts.is_empty());
    assert!(arbitration.shaping.value(head).is_some());

    let differing = vec![
        shaping_vote("a", RequestVote::Approve, head, names(&["4K", "Remux"])),
        shaping_vote("b", RequestVote::Approve, head, names(&["4K"])),
    ];
    let arbitration = arbitrate(&differing, &[], false);
    assert_eq!(
        arbitration.policy_outcome,
        RequestDecisionOutcome::ManualReview
    );
    assert_eq!(
        arbitration.fallback_reason,
        Some(RequestFallback::ShapingConflict)
    );
}

const HD_KEY: &str = "q0000000000000002";

async fn add_profile(
    slots: &InMemoryQualityProfileSlotRepository,
    library_id: &str,
    key: &str,
    quality_profile_id: &str,
) {
    slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: library_id.to_string(),
            profile_slot: ProfileSlot::parse_added(key).expect("generated form"),
            quality_profile_id: quality_profile_id.to_string(),
            position: 2,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("the library adds the profile");
}

fn series_library() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Series)
}

#[tokio::test]
async fn a_name_only_another_library_adds_is_skipped_for_this_request() {
    let (harness, slots) = harness_with_added_profile().await;
    add_profile(&slots, &series_library(), HD_KEY, "1080p").await;
    let detail = create_rule(
        &harness,
        "No 4K or 1080P",
        &approve_switching_off("\"4K\", \"1080P\""),
    )
    .await;
    enable(&harness, &detail.rule_set.id).await;

    let request_id = submit(&harness, &movie_library(), 9409, None).await;
    let title_id = created_title_id(&harness, &request_id).await;

    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&title_id)
            .await
            .unwrap(),
        switched_off(&title_id),
        "the movie library adds only 4K, so only 4K is switched off"
    );
}

#[tokio::test]
async fn a_name_two_added_profiles_of_one_library_share_is_refused_at_save() {
    let (harness, slots) = harness_with_added_profile().await;
    add_profile(&slots, &movie_library(), HD_KEY, "4k").await;

    let refusal = create_rule_result(&harness, "No 4K", &approve_switching_off("\"4K\""))
        .await
        .expect_err("the name picks two profiles");
    let AppError::ValidationRefused { diagnostics, .. } = &refusal else {
        panic!("unexpected refusal: {refusal:?}");
    };
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| {
            diagnostic.code == scryer_rules::diagnostic_codes::RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS
        })
        .unwrap_or_else(|| panic!("unexpected diagnostics: {diagnostics:?}"));
    assert_eq!(diagnostic.path.as_deref(), Some("disable_quality_profiles"));

    // One added profile of each library with the name is not ambiguous.
    let (harness, slots) = harness_with_added_profile().await;
    add_profile(&slots, &series_library(), HD_KEY, "4k").await;
    create_rule_result(&harness, "No 4K", &approve_switching_off("\"4K\""))
        .await
        .expect("each library adds 4K once");
}

#[tokio::test]
async fn a_name_only_an_out_of_scope_library_adds_is_refused_at_save() {
    let (harness, slots) = harness_with_added_profile().await;
    add_profile(&slots, &series_library(), HD_KEY, "1080p").await;

    let refusal = create_scoped_rule(
        &harness,
        "Movies: no 1080P",
        &approve_switching_off("\"1080P\""),
        vec![movie_library()],
    )
    .await
    .expect_err("no library this rule applies to adds 1080P");
    let AppError::ValidationRefused { diagnostics, .. } = &refusal else {
        panic!("unexpected refusal: {refusal:?}");
    };
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code
            == scryer_rules::diagnostic_codes::RULE_ADDED_QUALITY_PROFILE_UNKNOWN),
        "{diagnostics:?}"
    );

    create_scoped_rule(
        &harness,
        "Series: no 1080P",
        &approve_switching_off("\"1080P\""),
        vec![series_library()],
    )
    .await
    .expect("the series library adds 1080P");
}

#[tokio::test]
async fn an_approver_switches_an_added_profile_off_by_its_key() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = submit(&harness, &movie_library(), 9404, None).await;

    for (key, reason) in [
        (
            "",
            crate::error_reasons::profile_slots::ProfileSlotsReason::InvalidKey.code(),
        ),
        (
            "not-a-key",
            crate::error_reasons::profile_slots::ProfileSlotsReason::InvalidKey.code(),
        ),
        (
            "q00000000000000ff",
            crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code(),
        ),
    ] {
        let refusal = approve_with_keys(&harness, &request_id, vec![key.to_string()])
            .await
            .expect_err("only the library's added profiles can be switched off");
        assert_eq!(refusal.validation_reason(), Some(reason), "{key:?}");
    }
    assert!(harness.titles.store.lock().await.is_empty());

    let approved = approve_with_keys(&harness, &request_id, vec![UHD_KEY.to_string()])
        .await
        .expect("approved");
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&approved.title_id)
            .await
            .unwrap(),
        switched_off(&approved.title_id)
    );
    assert_eq!(
        effective_keys(&slots, &approved.title_id).await,
        vec![ProfileSlot::main()]
    );
}
