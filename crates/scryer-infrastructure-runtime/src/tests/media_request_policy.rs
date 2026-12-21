//! Round-trips for the policy columns 0223 added to `media_requests` and for
//! the three history reads the request-fact builder needs (spec 0003 FR-030,
//! FR-040, FR-050).

use super::media_request_requesters::{
    new_request, request_event, request_store, seed_library, seed_user, user,
};
use super::*;
use scryer_application::{ApprovalProfileChoices, MediaRequestRepository, MediaRequestResolution};
use scryer_domain::MediaRequestStatus;

#[tokio::test]
async fn list_movie_approval_preserves_parent_and_scopes_request_ownership() {
    use scryer_domain::{MediaRequestOrigin, MonitorSelection, MonitorSelectionMovie};
    for existing in [false, true] {
        let (services, _db) = temp_services("list_movie_approval").await;
        seed_library(&services, "library-1").await;
        sqlx::query("UPDATE libraries SET facet = 'anime' WHERE id = 'library-1'")
            .execute(services.pool())
            .await
            .unwrap();
        seed_user(&services, "requester-1").await;
        let selection = MonitorSelection {
            seasons: vec![],
            series_movies: vec![MonitorSelectionMovie {
                name: "Selected movie".into(),
                external_ids: vec![ExternalId::new("tmdb", "802401")],
            }],
        };
        let mut title = make_test_title("parent-title", None);
        title.library_id = "library-1".into();
        title.facet = MediaFacet::Anime;
        title.external_ids = vec![ExternalId::new("tvdb", "9000001")];
        title.assign_from_tag_bag(&vec!["scryer:monitor-type:advanced".into()]);
        let titles = title_store(&services);
        if existing {
            title.monitored = false;
            titles.create(title.clone()).await.unwrap();
        }
        let mut requested = new_request("movie-request", "library-1", "requester-1");
        requested.facet = MediaFacet::Anime;
        requested.origin = MediaRequestOrigin::PublicList {
            subscription_id: "fixture-list".into(),
        };
        requested.identity_fingerprint = "list-movie:fixture-movie".into();
        requested.external_ids = title.external_ids.clone();
        requested.requested_monitor_type = Some("advanced".into());
        requested.requested_monitor_selection = Some(selection.clone());
        let store = request_store(&services);
        let mut sibling = requested.clone();
        sibling.id = "sibling-request".into();
        sibling.identity_fingerprint = "list-movie:sibling".into();
        sibling
            .requested_monitor_selection
            .as_mut()
            .unwrap()
            .series_movies[0]
            .external_ids = vec![ExternalId::new("tmdb", "802402")];
        store
            .submit(
                sibling,
                &user("requester-1"),
                request_event("sibling-request"),
            )
            .await
            .unwrap();
        let request = store
            .submit(
                requested,
                &user("requester-1"),
                request_event("movie-request"),
            )
            .await
            .unwrap()
            .request;
        let before = titles.get_by_id(&title.id).await.unwrap();
        title.monitored = true;
        let (created, resolved, _) = store
            .approve_with_title(
                &request,
                title.clone(),
                scryer_application::TitleOptionsPatch {
                    monitor_selection: Some(Some(selection.clone())),
                    ..Default::default()
                },
                ApprovalProfileChoices::SwitchedOff(Vec::new()),
                MediaRequestResolution {
                    status: MediaRequestStatus::Approved,
                    resolved_by_user_id: Some("requester-1".into()),
                    resolved_at: Utc::now(),
                    created_title_id: Some(title.id.clone()),
                    approved_quality_profile_id: None,
                    approved_quality_profile_name: None,
                    approved_lease_days: None,
                    decision_id: None,
                    decided_by_rule_set_ids: vec![],
                    policy_tags: vec![],
                    event: request_event("approved-movie"),
                },
                request_event("added-parent"),
            )
            .await
            .unwrap();
        assert_eq!(resolved.updated, 1);
        assert_eq!(created.reused_existing, existing);
        assert_eq!(
            store.get("sibling-request").await.unwrap().unwrap().status,
            MediaRequestStatus::Pending
        );
        if let Some(before) = before {
            assert_eq!(created.title.monitored, before.monitored);
            assert_eq!(created.title.tags, before.tags);
            assert_eq!(created.title.options, before.options);
            assert!(
                titles
                    .get_title_monitor_selection(&title.id)
                    .await
                    .unwrap()
                    .is_none()
            );
        } else {
            assert_eq!(
                titles.get_title_monitor_selection(&title.id).await.unwrap(),
                Some(selection)
            );
        }
        let claims: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM lifecycle_claims WHERE title_id = ?")
                .bind(&title.id)
                .fetch_one(services.pool())
                .await
                .unwrap();
        assert_eq!(
            claims, 0,
            "movie approval must not establish parent ownership"
        );
        assert!(
            store
                .requester_user_ids_by_title_ids(&[title.id])
                .await
                .unwrap()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn list_movie_admission_retains_each_selected_movie_before_hydration() {
    use scryer_domain::{MonitorSelection, MonitorSelectionMovie};
    let (services, _db) = temp_services("list_movie_selections").await;
    seed_library(&services, "library-1").await;
    sqlx::query("UPDATE libraries SET facet = 'anime' WHERE id = 'library-1'")
        .execute(services.pool())
        .await
        .unwrap();
    let titles = title_store(&services);
    let mut parent = make_test_title("container", None);
    parent.library_id = "library-1".into();
    parent.facet = MediaFacet::Anime;
    parent.monitored = true;
    parent.assign_from_tag_bag(&vec!["scryer:monitor-type:advanced".into()]);
    parent.external_ids = vec![ExternalId::new("tvdb", "9000001")];
    for (index, id) in ["9000002", "9000003"].into_iter().enumerate() {
        let selection = MonitorSelection {
            seasons: vec![],
            series_movies: vec![MonitorSelectionMovie {
                name: format!("Movie {index}"),
                external_ids: vec![ExternalId::new("tmdb", id)],
            }],
        };
        let outcome = titles
            .create_or_get_existing_preserving_options(parent.clone(), selection)
            .await
            .unwrap();
        assert_eq!(outcome.reused_existing, index > 0);
    }
    let selection = titles
        .get_title_monitor_selection(&parent.id)
        .await
        .unwrap()
        .unwrap();
    assert!(selection.seasons.is_empty());
    assert_eq!(selection.series_movies.len(), 2);
    let stored_parent = titles.get_by_id(&parent.id).await.unwrap().unwrap();
    assert_eq!(stored_parent.tags, parent.tags);
    assert_eq!(stored_parent.options, parent.options);
}

#[tokio::test]
async fn approval_rolls_back_title_events_and_claims_together() {
    let (services, _db) = temp_services("atomic_request_approval").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    let store = request_store(&services);
    let request = store
        .submit(
            new_request("atomic-request", "library-1", "requester-1"),
            &user("requester-1"),
            request_event("atomic-request"),
        )
        .await
        .unwrap()
        .request;
    let mut title = make_test_title("atomic-title", None);
    title.library_id = "library-1".into();
    let resolution = MediaRequestResolution {
        status: MediaRequestStatus::Approved,
        resolved_by_user_id: Some("requester-1".into()),
        resolved_at: Utc::now(),
        created_title_id: Some(title.id.clone()),
        approved_quality_profile_id: None,
        approved_quality_profile_name: None,
        approved_lease_days: Some(14),
        decision_id: None,
        decided_by_rule_set_ids: vec![],
        policy_tags: vec![],
        event: request_event("atomic-approved"),
    };
    let added = request_event("atomic-added");
    sqlx::query(
        "CREATE TRIGGER fail_claim BEFORE INSERT ON lifecycle_claims
        BEGIN SELECT RAISE(ABORT, 'injected claim failure'); END",
    )
    .execute(services.pool())
    .await
    .unwrap();
    assert!(
        store
            .approve_with_title(
                &request,
                title.clone(),
                Default::default(),
                ApprovalProfileChoices::SwitchedOff(Vec::new()),
                resolution.clone(),
                added.clone()
            )
            .await
            .is_err()
    );
    assert!(
        title_store(&services)
            .get_by_id(&title.id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        store.get(&request.id).await.unwrap().unwrap().status,
        MediaRequestStatus::Pending
    );
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM domain_events WHERE event_id IN (?, ?)")
            .bind(&added.event_id)
            .bind(&resolution.event.event_id)
            .fetch_one(services.pool())
            .await
            .unwrap();
    assert_eq!(events, 0);
    sqlx::query("DROP TRIGGER fail_claim")
        .execute(services.pool())
        .await
        .unwrap();
    let (created, result, added) = store
        .approve_with_title(
            &request,
            title.clone(),
            Default::default(),
            ApprovalProfileChoices::SwitchedOff(Vec::new()),
            resolution,
            added,
        )
        .await
        .unwrap();
    assert!(!created.reused_existing);
    assert_eq!(result.updated, 1);
    assert!(added.is_some());
    assert_eq!(
        store.get(&request.id).await.unwrap().unwrap().status,
        MediaRequestStatus::Approved
    );
    let claims: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM lifecycle_claims WHERE title_id = ?")
            .bind(&title.id)
            .fetch_one(services.pool())
            .await
            .unwrap();
    assert_eq!(claims, 1);
}

/// A quality profile an approval switches off is stored in the approval's
/// own transaction, so the new title never keeps files under it; a failed
/// approval leaves no choice behind, and a title already in the library keeps
/// its own choices.
#[tokio::test]
async fn approval_switches_added_quality_profiles_off_in_the_same_unit() {
    use scryer_application::QualityProfileSlotRepository;
    use scryer_domain::{
        EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement,
        TitleProfileSlotOverride,
    };
    let (services, _db) = temp_services("request_approval_profile_choices").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    let slots = crate::QualityProfileSlotStore::new(services.datastore());
    let uhd = ProfileSlot::parse_added("q0000000000000001").expect("generated form");
    let remux = ProfileSlot::parse_added("q0000000000000002").expect("generated form");
    for (key, profile, position) in [(&uhd, "profile-uhd", 1), (&remux, "profile-remux", 2)] {
        slots
            .upsert_library_profile_slot(&LibraryProfileSlot {
                library_id: "library-1".into(),
                profile_slot: key.clone(),
                quality_profile_id: profile.into(),
                position,
                placement: ProfileSlotPlacement::SameFolder,
            })
            .await
            .expect("add the quality profile to the library");
    }
    let store = request_store(&services);
    let request = store
        .submit(
            new_request("choice-request", "library-1", "requester-1"),
            &user("requester-1"),
            request_event("choice-request"),
        )
        .await
        .unwrap()
        .request;
    let mut title = make_test_title("choice-title", None);
    title.library_id = "library-1".into();
    let switched_off = vec![TitleProfileSlotOverride {
        title_id: title.id.clone(),
        profile_slot: uhd.clone(),
        enabled: false,
        quality_profile_id: None,
    }];
    let resolution = |event: &str| MediaRequestResolution {
        status: MediaRequestStatus::Approved,
        resolved_by_user_id: Some("requester-1".into()),
        resolved_at: Utc::now(),
        created_title_id: Some(title.id.clone()),
        approved_quality_profile_id: None,
        approved_quality_profile_name: None,
        approved_lease_days: Some(14),
        decision_id: None,
        decided_by_rule_set_ids: vec![],
        policy_tags: vec![],
        event: request_event(event),
    };

    sqlx::query(
        "CREATE TRIGGER fail_claim BEFORE INSERT ON lifecycle_claims
        BEGIN SELECT RAISE(ABORT, 'injected claim failure'); END",
    )
    .execute(services.pool())
    .await
    .unwrap();
    assert!(
        store
            .approve_with_title(
                &request,
                title.clone(),
                Default::default(),
                ApprovalProfileChoices::SwitchedOff(vec![uhd.clone()]),
                resolution("choice-approved-failed"),
                request_event("choice-added-failed"),
            )
            .await
            .is_err()
    );
    assert!(
        slots
            .list_title_profile_slot_overrides(&title.id)
            .await
            .unwrap()
            .is_empty(),
        "a failed approval leaves no choice behind"
    );
    sqlx::query("DROP TRIGGER fail_claim")
        .execute(services.pool())
        .await
        .unwrap();

    let (created, result, _) = store
        .approve_with_title(
            &request,
            title.clone(),
            Default::default(),
            ApprovalProfileChoices::SwitchedOff(vec![uhd.clone()]),
            resolution("choice-approved"),
            request_event("choice-added"),
        )
        .await
        .unwrap();
    assert!(!created.reused_existing);
    assert_eq!(result.updated, 1);
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&title.id)
            .await
            .unwrap(),
        switched_off
    );
    let effective = slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await
        .unwrap()
        .remove(&title.id)
        .unwrap();
    let keys: Vec<ProfileSlot> = effective
        .iter()
        .map(|slot| match slot {
            EffectiveProfileSlot::Main => ProfileSlot::main(),
            EffectiveProfileSlot::Added { profile_slot, .. } => profile_slot.clone(),
        })
        .collect();
    assert_eq!(
        keys,
        vec![ProfileSlot::main(), remux.clone()],
        "the title keeps files under the main profile and the one left on"
    );

    // A request whose title is already in the library reuses it and leaves
    // its choices as they are.
    let mut existing = make_test_title("choice-existing", None);
    existing.library_id = "library-1".into();
    existing.external_ids = vec![ExternalId::new("tvdb", "9000101")];
    title_store(&services)
        .create(existing.clone())
        .await
        .unwrap();
    let mut again = new_request("choice-request-again", "library-1", "requester-1");
    again.identity_fingerprint = "choice-again".into();
    let again = store
        .submit(
            again,
            &user("requester-1"),
            request_event("choice-request-again"),
        )
        .await
        .unwrap()
        .request;
    let (created, _, added) = store
        .approve_with_title(
            &again,
            existing.clone(),
            Default::default(),
            ApprovalProfileChoices::SwitchedOff(vec![remux.clone()]),
            MediaRequestResolution {
                created_title_id: Some(existing.id.clone()),
                ..resolution("choice-approved-again")
            },
            request_event("choice-added-again"),
        )
        .await
        .unwrap();
    assert!(created.reused_existing);
    assert!(added.is_none());
    assert!(
        slots
            .list_title_profile_slot_overrides(&existing.id)
            .await
            .unwrap()
            .is_empty(),
        "a request never edits a title already in the library"
    );
}

/// An approval that leaves the choice to the rules applies what the rules
/// stamped on the request row, read in the approval's own transaction; a key
/// the library stopped adding since is skipped rather than stored.
#[tokio::test]
async fn approval_applies_the_rules_stamped_choice_and_skips_a_removed_key() {
    use scryer_application::QualityProfileSlotRepository;
    use scryer_domain::{
        LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement, TitleProfileSlotOverride,
    };
    let (services, _db) = temp_services("request_approval_rule_profile_choices").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    let slots = crate::QualityProfileSlotStore::new(services.datastore());
    let uhd = ProfileSlot::parse_added("q0000000000000001").expect("generated form");
    let removed = ProfileSlot::parse_added("q0000000000000002").expect("generated form");
    slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: "library-1".into(),
            profile_slot: uhd.clone(),
            quality_profile_id: "profile-uhd".into(),
            position: 1,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("add the quality profile to the library");
    let store = request_store(&services);
    let resolution = |title_id: &str, event: &str| MediaRequestResolution {
        status: MediaRequestStatus::Approved,
        resolved_by_user_id: Some("requester-1".into()),
        resolved_at: Utc::now(),
        created_title_id: Some(title_id.to_string()),
        approved_quality_profile_id: None,
        approved_quality_profile_name: None,
        approved_lease_days: None,
        decision_id: None,
        decided_by_rule_set_ids: vec![],
        policy_tags: vec![],
        event: request_event(event),
    };
    let switched_off = |title_id: &str| {
        vec![TitleProfileSlotOverride {
            title_id: title_id.to_string(),
            profile_slot: uhd.clone(),
            enabled: false,
            quality_profile_id: None,
        }]
    };

    // The rules switched off the 4K profile and one the library no longer
    // adds; the approver left the choice to them.
    let request = store
        .submit(
            new_request("rules-request", "library-1", "requester-1"),
            &user("requester-1"),
            request_event("rules-request"),
        )
        .await
        .unwrap()
        .request;
    store
        .record_decision_on_request(&request.id, None, &[], &[], &[uhd.clone(), removed.clone()])
        .await
        .expect("stamp the verdict");
    let mut title = make_test_title("rules-title", None);
    title.library_id = "library-1".into();
    store
        .approve_with_title(
            &request,
            title.clone(),
            Default::default(),
            ApprovalProfileChoices::RequestRules,
            resolution(&title.id, "rules-approved"),
            request_event("rules-added"),
        )
        .await
        .unwrap();
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&title.id)
            .await
            .unwrap(),
        switched_off(&title.id),
        "the rules' choice lands, without the key the library no longer adds"
    );

    // An approver's own keys replace the rules' choice, and a key the library
    // does not add is skipped there too.
    let mut other = new_request("own-request", "library-1", "requester-1");
    other.identity_fingerprint = "own-request".into();
    let other = store
        .submit(other, &user("requester-1"), request_event("own-request"))
        .await
        .unwrap()
        .request;
    store
        .record_decision_on_request(&other.id, None, &[], &[], std::slice::from_ref(&uhd))
        .await
        .expect("stamp the verdict");
    let mut own_title = make_test_title("own-title", None);
    own_title.library_id = "library-1".into();
    own_title.external_ids = vec![ExternalId::new("tvdb", "9000202")];
    store
        .approve_with_title(
            &other,
            own_title.clone(),
            Default::default(),
            ApprovalProfileChoices::SwitchedOff(vec![removed.clone()]),
            resolution(&own_title.id, "own-approved"),
            request_event("own-added"),
        )
        .await
        .unwrap();
    assert!(
        slots
            .list_title_profile_slot_overrides(&own_title.id)
            .await
            .unwrap()
            .is_empty(),
        "the approver kept the 4K profile, and the removed key leaves no row"
    );
}

#[tokio::test]
async fn media_request_policy_columns_round_trip() {
    let (services, db) = temp_services("scryer_media_request_policy").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    seed_user(&services, "resolver-1").await;
    super::media_request_requesters::seed_title(&services, "title-1").await;
    let store = request_store(&services);

    let mut request = new_request("request-1", "library-1", "requester-1");
    request.requested_lease_days = Some(14);
    request.metadata_snapshot_json =
        r#"{"schema_version":1,"genres":["Drama"],"partial":false}"#.to_string();
    store
        .submit(request, &user("requester-1"), request_event("request-1"))
        .await
        .expect("submit request");

    let stored = store
        .get("request-1")
        .await
        .expect("read request")
        .expect("request exists");
    assert_eq!(stored.requested_lease_days, Some(14));
    assert!(stored.approved_lease_days.is_none());
    assert!(stored.decision_id.is_none());
    assert!(stored.decided_by_rule_set_ids.is_empty());
    assert!(stored.policy_tags.is_empty());
    assert!(
        stored.metadata_snapshot_json.contains("\"Drama\""),
        "the snapshot is stored verbatim: {}",
        stored.metadata_snapshot_json
    );

    // A submit that captured nothing lands as the column's empty-object
    // default rather than as an empty string.
    let mut bare = new_request("request-bare", "library-1", "requester-1");
    bare.metadata_snapshot_json = String::new();
    store
        .submit(bare, &user("requester-1"), request_event("request-bare"))
        .await
        .expect("submit request");
    assert_eq!(
        store
            .get("request-bare")
            .await
            .unwrap()
            .expect("request exists")
            .metadata_snapshot_json,
        "{}"
    );

    store
        .resolve_pending(
            "request-1",
            MediaRequestResolution {
                status: MediaRequestStatus::Approved,
                resolved_by_user_id: Some("resolver-1".to_string()),
                resolved_at: Utc::now(),
                created_title_id: Some("title-1".to_string()),
                approved_quality_profile_id: None,
                approved_quality_profile_name: None,
                approved_lease_days: Some(30),
                decision_id: Some("decision-1".to_string()),
                decided_by_rule_set_ids: vec!["rule-a".to_string(), "rule-b".to_string()],
                policy_tags: vec!["family".to_string()],
                event: request_event("request-1"),
            },
        )
        .await
        .expect("resolve request");

    let resolved = store
        .get("request-1")
        .await
        .unwrap()
        .expect("request exists");
    assert_eq!(resolved.status, MediaRequestStatus::Approved);
    assert_eq!(
        resolved.requested_lease_days,
        Some(14),
        "the requested lease is history and the approval must not overwrite it"
    );
    assert_eq!(resolved.approved_lease_days, Some(30));
    assert_eq!(resolved.decision_id.as_deref(), Some("decision-1"));
    assert_eq!(
        resolved.decided_by_rule_set_ids,
        vec!["rule-a".to_string(), "rule-b".to_string()]
    );
    assert_eq!(resolved.policy_tags, vec!["family".to_string()]);

    // `list` reads the same column set as `get`; a path that missed the new
    // columns would show them empty here.
    let listed = store
        .list(scryer_application::MediaRequestQuery::default())
        .await
        .expect("list requests");
    let listed = listed
        .iter()
        .find(|request| request.id == "request-1")
        .expect("request in listing");
    assert_eq!(listed.approved_lease_days, Some(30));
    assert_eq!(listed.policy_tags, vec!["family".to_string()]);

    let _ = std::fs::remove_file(db);
}

/// The `library_title_count` fact's read (spec 0003 §3.2). The port defaults it
/// over a full listing; the store answers it in SQL, so the two must agree.
#[tokio::test]
async fn counting_titles_in_a_library_answers_the_library_fact() {
    use super::media_request_requesters::seed_title;
    use scryer_application::TitleRepository;

    let (services, db) = temp_services("scryer_library_title_count").await;
    seed_library(&services, "library-1").await;
    let titles = crate::TitleStore::new(services.datastore());

    assert_eq!(
        TitleRepository::count_titles_in_library(&titles, "library-1")
            .await
            .expect("count titles"),
        0,
        "an empty library is a real answer, not an unknown"
    );

    seed_title(&services, "title-1").await;
    seed_title(&services, "title-2").await;
    let library_id = TitleRepository::get_by_id(&titles, "title-1")
        .await
        .expect("read title")
        .expect("title exists")
        .library_id;
    assert_eq!(
        TitleRepository::count_titles_in_library(&titles, &library_id)
            .await
            .expect("count titles"),
        2
    );
    assert_eq!(
        TitleRepository::count_titles_in_library(&titles, "library-nowhere")
            .await
            .expect("count titles"),
        0
    );

    let _ = std::fs::remove_file(db);
}

/// The two writes the evaluation and edit paths need on a request that is still
/// pending: the verdict stamp, and the lease the requester changed their mind
/// about (spec 0003 FR-016, FR-040).
#[tokio::test]
async fn pending_request_writes_carry_the_verdict_and_the_edited_lease() {
    let (services, db) = temp_services("scryer_media_request_pending_writes").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    let store = request_store(&services);

    let mut request = new_request("request-1", "library-1", "requester-1");
    request.requested_lease_days = Some(14);
    store
        .submit(request, &user("requester-1"), request_event("request-1"))
        .await
        .expect("submit request");

    store
        .record_decision_on_request(
            "request-1",
            Some("decision-7"),
            &["rule-a".to_string()],
            &["kids".to_string(), "family".to_string()],
            &[],
        )
        .await
        .expect("stamp the verdict");

    let stamped = store
        .get("request-1")
        .await
        .unwrap()
        .expect("request exists");
    assert_eq!(stamped.status, MediaRequestStatus::Pending);
    assert_eq!(stamped.decision_id.as_deref(), Some("decision-7"));
    assert_eq!(stamped.decided_by_rule_set_ids, vec!["rule-a".to_string()]);
    assert_eq!(
        stamped.policy_tags,
        vec!["kids".to_string(), "family".to_string()]
    );

    // An edit rewrites the requested lease, including back to "forever".
    store
        .update_pending_request_preferences(
            "request-1",
            "1080p".to_string(),
            "1080P".to_string(),
            None,
            None,
            Some(Vec::new()),
            Some(vec!["original".to_string(), "deu".to_string()]),
            Some(7),
            request_event("request-1"),
        )
        .await
        .expect("edit preferences");
    let edited = store
        .get("request-1")
        .await
        .unwrap()
        .expect("request exists");
    assert_eq!(edited.requested_lease_days, Some(7));
    assert_eq!(
        edited.requested_required_audio_languages,
        Some(Vec::new()),
        "an empty required list survives the store, distinct from inherit"
    );
    assert_eq!(
        edited.requested_preferred_audio_languages,
        Some(vec!["original".to_string(), "deu".to_string()])
    );
    store
        .update_pending_request_preferences(
            "request-1",
            "1080p".to_string(),
            "1080P".to_string(),
            None,
            None,
            None,
            None,
            None,
            request_event("request-1"),
        )
        .await
        .expect("edit preferences");
    assert_eq!(
        store
            .get("request-1")
            .await
            .unwrap()
            .expect("request exists")
            .requested_lease_days,
        None,
        "an edit back to forever clears the lease rather than leaving the old one"
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn media_request_history_reads_answer_the_fact_builder() {
    let (services, db) = temp_services("scryer_media_request_history").await;
    seed_library(&services, "library-1").await;
    seed_user(&services, "requester-1").await;
    seed_user(&services, "requester-2").await;
    seed_user(&services, "resolver-1").await;
    let store = request_store(&services);

    // Two requests from one user for the same identity, one from another user.
    let mut first = new_request("request-1", "library-1", "requester-1");
    first.identity_fingerprint = "fingerprint-shared".to_string();
    let mut second = new_request("request-2", "library-1", "requester-1");
    second.identity_fingerprint = "fingerprint-shared".to_string();
    let mut third = new_request("request-3", "library-1", "requester-2");
    third.identity_fingerprint = "fingerprint-shared".to_string();
    let fourth = new_request("request-4", "library-1", "requester-1");

    for (request, submitter) in [
        (first, "requester-1"),
        (second, "requester-1"),
        (third, "requester-2"),
        (fourth, "requester-1"),
    ] {
        let request_id = request.id.clone();
        store
            .submit(request, &user(submitter), request_event(&request_id))
            .await
            .expect("submit request");
    }

    store
        .resolve_pending(
            "request-1",
            MediaRequestResolution {
                status: MediaRequestStatus::Rejected,
                resolved_by_user_id: Some("resolver-1".to_string()),
                resolved_at: Utc::now(),
                created_title_id: None,
                approved_quality_profile_id: None,
                approved_quality_profile_name: None,
                approved_lease_days: None,
                decision_id: None,
                decided_by_rule_set_ids: Vec::new(),
                policy_tags: Vec::new(),
                event: request_event("request-1"),
            },
        )
        .await
        .expect("reject request");

    // Counts are per submitter, and a status narrows them.
    assert_eq!(
        store
            .count_for_requester("requester-1", None, None, None)
            .await
            .unwrap(),
        3
    );
    assert_eq!(
        store
            .count_for_requester("requester-1", Some(MediaRequestStatus::Pending), None, None)
            .await
            .unwrap(),
        2
    );
    assert_eq!(
        store
            .count_for_requester(
                "requester-1",
                Some(MediaRequestStatus::Rejected),
                None,
                None
            )
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        store
            .count_for_requester("requester-2", None, None, None)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        store
            .count_for_requester(
                "requester-1",
                None,
                Some(Utc::now() + chrono::Duration::days(1)),
                None,
            )
            .await
            .unwrap(),
        0,
        "the `since` window excludes everything older"
    );
    assert_eq!(
        store
            .count_for_requester(
                "requester-1",
                None,
                Some(Utc::now() - chrono::Duration::days(1)),
                None,
            )
            .await
            .unwrap(),
        3
    );

    // History is every requester and every status: a previous denial is
    // exactly the row a status filter would hide.
    let history = store
        .history_for_fingerprint("fingerprint-shared")
        .await
        .expect("read history");
    assert_eq!(history.len(), 3);
    assert!(
        history
            .iter()
            .any(|request| request.status == MediaRequestStatus::Rejected),
        "the denial must be visible to the history facts"
    );
    assert!(
        history
            .iter()
            .any(|request| request.created_by_user_id == "requester-2"),
        "history spans every requester, not just the one asking"
    );
    assert!(
        store
            .history_for_fingerprint("fingerprint-unknown")
            .await
            .unwrap()
            .is_empty()
    );

    assert_eq!(
        store
            .count_for_requester(
                "requester-1",
                Some(MediaRequestStatus::Pending),
                None,
                Some("request-2")
            )
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        store
            .count_for_requester(
                "requester-1",
                Some(MediaRequestStatus::Rejected),
                None,
                Some("request-1")
            )
            .await
            .unwrap(),
        0
    );
    assert!(
        store
            .latest_request_at_for_user("requester-2", Some("request-3"))
            .await
            .unwrap()
            .is_none()
    );

    // Never having asked is a real answer, not an unknown.
    assert!(
        store
            .latest_request_at_for_user("requester-1", None)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .latest_request_at_for_user("nobody", None)
            .await
            .unwrap()
            .is_none()
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn the_requester_history_summary_answers_what_the_separate_reads_answer() {
    let (services, db) = temp_services("scryer_media_request_history_summary").await;
    seed_library(&services, "library-1").await;
    for id in ["requester-1", "requester-2", "resolver-1"] {
        seed_user(&services, id).await;
    }
    let store = request_store(&services);

    // (id, submitter, final status, age in days)
    let seeded: [(&str, &str, Option<MediaRequestStatus>, i64); 12] = [
        ("summary-1", "requester-1", None, 0),
        (
            "summary-2",
            "requester-1",
            Some(MediaRequestStatus::Approved),
            2,
        ),
        (
            "summary-3",
            "requester-1",
            Some(MediaRequestStatus::Approved),
            29,
        ),
        (
            "summary-4",
            "requester-1",
            Some(MediaRequestStatus::Approved),
            31,
        ),
        (
            "summary-5",
            "requester-1",
            Some(MediaRequestStatus::Rejected),
            5,
        ),
        (
            "summary-6",
            "requester-1",
            Some(MediaRequestStatus::Rejected),
            60,
        ),
        ("summary-7", "requester-1", None, 40),
        (
            "summary-8",
            "requester-1",
            Some(MediaRequestStatus::Approved),
            400,
        ),
        ("summary-9", "requester-2", None, 1),
        (
            "summary-10",
            "requester-2",
            Some(MediaRequestStatus::Rejected),
            10,
        ),
        (
            "summary-11",
            "requester-2",
            Some(MediaRequestStatus::Approved),
            90,
        ),
        (
            "summary-12",
            "requester-2",
            Some(MediaRequestStatus::Approved),
            3,
        ),
    ];
    let now = Utc::now();
    for (id, submitter, status, age_days) in seeded {
        store
            .submit(
                new_request(id, "library-1", submitter),
                &user(submitter),
                request_event(id),
            )
            .await
            .expect("submit request");
        if let Some(status) = status {
            store
                .resolve_pending(
                    id,
                    MediaRequestResolution {
                        status,
                        resolved_by_user_id: Some("resolver-1".to_string()),
                        resolved_at: now,
                        created_title_id: None,
                        approved_quality_profile_id: None,
                        approved_quality_profile_name: None,
                        approved_lease_days: None,
                        decision_id: None,
                        decided_by_rule_set_ids: Vec::new(),
                        policy_tags: Vec::new(),
                        event: request_event(id),
                    },
                )
                .await
                .expect("resolve request");
        }
        sqlx::query("UPDATE media_requests SET created_at = ? WHERE id = ?")
            .bind((now - chrono::Duration::days(age_days)).to_rfc3339())
            .bind(id)
            .execute(services.pool())
            .await
            .expect("age the request");
    }

    let mut checked = 0;
    for user_id in ["requester-1", "requester-2", "nobody"] {
        for since in [
            now - chrono::Duration::days(30),
            now - chrono::Duration::days(365),
            now + chrono::Duration::days(1),
        ] {
            let excluded = std::iter::once(None)
                .chain(seeded.iter().map(|(id, ..)| Some(*id)))
                .collect::<Vec<_>>();
            for excluding in excluded {
                let summary = store
                    .requester_history_summary(user_id, since, excluding)
                    .await
                    .expect("summary");
                let count = |status, since| {
                    let store = &store;
                    async move {
                        store
                            .count_for_requester(user_id, Some(status), since, excluding)
                            .await
                            .expect("count")
                    }
                };
                let separate = scryer_application::MediaRequestRequesterSummary {
                    pending_count: count(MediaRequestStatus::Pending, None).await,
                    approved_since_count: count(MediaRequestStatus::Approved, Some(since)).await,
                    rejected_since_count: count(MediaRequestStatus::Rejected, Some(since)).await,
                    approved_count: count(MediaRequestStatus::Approved, None).await,
                    latest_request_at: store
                        .latest_request_at_for_user(user_id, excluding)
                        .await
                        .expect("latest"),
                };
                assert_eq!(
                    summary, separate,
                    "{user_id} since {since} excluding {excluding:?}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 3 * 3 * 13);

    // The seeding gives the comparison something to tell apart.
    let summary = store
        .requester_history_summary("requester-1", now - chrono::Duration::days(30), None)
        .await
        .unwrap();
    assert_eq!(summary.pending_count, 2);
    assert_eq!(summary.approved_since_count, 2);
    assert_eq!(summary.rejected_since_count, 1);
    assert_eq!(summary.approved_count, 4);
    assert!(summary.latest_request_at.is_some());

    let _ = std::fs::remove_file(db);
}

/// Two Advanced season requests for one series: the first approval creates
/// the title and the second reuses it.
async fn advanced_season_requests(
    label: &str,
) -> (
    SqliteServices,
    std::path::PathBuf,
    crate::MediaRequestStore,
    Title,
    [scryer_domain::MediaRequest; 2],
) {
    use scryer_domain::MonitorSelection;
    let (services, db) = temp_services(label).await;
    seed_library(&services, "library-1").await;
    sqlx::query("UPDATE libraries SET facet = 'series' WHERE id = 'library-1'")
        .execute(services.pool())
        .await
        .unwrap();
    seed_user(&services, "requester-1").await;
    let mut title = make_test_title("advanced-series", None);
    title.library_id = "library-1".into();
    title.facet = MediaFacet::Series;
    title.external_ids = vec![ExternalId::new("tvdb", "9000101")];
    title.assign_from_tag_bag(&vec!["scryer:monitor-type:advanced".into()]);
    let store = request_store(&services);
    let mut requests = Vec::new();
    for (id, season) in [("season-1-request", 1), ("season-5-request", 5)] {
        let mut requested = new_request(id, "library-1", "requester-1");
        requested.facet = MediaFacet::Series;
        requested.external_ids = title.external_ids.clone();
        requested.requested_monitor_type = Some("advanced".into());
        requested.requested_monitor_selection = Some(MonitorSelection {
            seasons: vec![season],
            series_movies: vec![],
        });
        requests.push(
            store
                .submit(requested, &user("requester-1"), request_event(id))
                .await
                .unwrap()
                .request,
        );
    }
    let requests: [scryer_domain::MediaRequest; 2] = requests.try_into().unwrap();
    (services, db, store, title, requests)
}

fn season_resolution(
    request: &scryer_domain::MediaRequest,
    title_id: &str,
    status: MediaRequestStatus,
) -> MediaRequestResolution {
    let approved = status == MediaRequestStatus::Approved;
    MediaRequestResolution {
        status,
        resolved_by_user_id: Some("requester-1".into()),
        resolved_at: Utc::now(),
        created_title_id: approved.then(|| title_id.to_string()),
        approved_quality_profile_id: None,
        approved_quality_profile_name: None,
        approved_lease_days: None,
        decision_id: None,
        decided_by_rule_set_ids: vec![],
        policy_tags: vec![],
        event: request_event(&format!("{}-resolved", request.id)),
    }
}

async fn approve_season_request(
    store: &crate::MediaRequestStore,
    title: &Title,
    request: &scryer_domain::MediaRequest,
) -> bool {
    let (created, resolved, _) = store
        .approve_with_title(
            request,
            title.clone(),
            scryer_application::TitleOptionsPatch {
                monitor_selection: Some(request.requested_monitor_selection.clone()),
                ..Default::default()
            },
            ApprovalProfileChoices::SwitchedOff(Vec::new()),
            season_resolution(request, &title.id, MediaRequestStatus::Approved),
            request_event(&format!("{}-added", request.id)),
        )
        .await
        .unwrap();
    assert_eq!(resolved.updated, 1);
    created.reused_existing
}

/// A second Advanced season approval on a title the first one created adds
/// its season to the title's selection, whichever is approved first.
#[tokio::test]
async fn second_advanced_season_approval_adds_to_the_title_selection() {
    for first in [0, 1] {
        let (services, _db, store, title, requests) =
            advanced_season_requests("advanced_season_union").await;
        let titles = title_store(&services);
        assert!(!approve_season_request(&store, &title, &requests[first]).await);
        assert!(approve_season_request(&store, &title, &requests[1 - first]).await);
        let selection = titles
            .get_title_monitor_selection(&title.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(selection.seasons, [1, 5], "first approved: {first}");
    }
}

/// Rejecting the other season's request, before or after the approval,
/// leaves the approved season's selection as it was.
#[tokio::test]
async fn rejecting_other_advanced_season_leaves_the_title_selection() {
    for reject_first in [false, true] {
        let (services, _db, store, title, [season_1, season_5]) =
            advanced_season_requests("advanced_season_reject").await;
        let reject = || async {
            let resolved = store
                .resolve_pending_overlapping(
                    &season_5,
                    season_resolution(&season_5, &title.id, MediaRequestStatus::Rejected),
                )
                .await
                .unwrap();
            assert_eq!(resolved.updated, 1);
        };
        if reject_first {
            reject().await;
        }
        assert!(!approve_season_request(&store, &title, &season_1).await);
        if !reject_first {
            reject().await;
        }
        let selection = title_store(&services)
            .get_title_monitor_selection(&title.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(selection.seasons, [1], "rejected first: {reject_first}");
        assert_eq!(
            store.get(&season_1.id).await.unwrap().unwrap().status,
            MediaRequestStatus::Approved
        );
        assert_eq!(
            store.get(&season_5.id).await.unwrap().unwrap().status,
            MediaRequestStatus::Rejected
        );
    }
}
