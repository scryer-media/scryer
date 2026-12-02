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
        Some(FALLBACK_SHAPING_INVALID)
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
    harness
        .app
        .approve_media_request_with_audio_languages(
            &harness.manager,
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

#[tokio::test]
async fn an_approver_switches_an_added_profile_off_by_its_key() {
    let (harness, slots) = harness_with_added_profile().await;
    let request_id = submit(&harness, &movie_library(), 9404, None).await;

    for (key, reason) in [
        ("", crate::error_reasons::profile_slots::INVALID_KEY),
        (
            "not-a-key",
            crate::error_reasons::profile_slots::INVALID_KEY,
        ),
        (
            "q00000000000000ff",
            crate::error_reasons::profile_slots::UNKNOWN_KEY,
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
