use super::*;

#[tokio::test]
async fn completing_a_scope_clears_the_grab_only_when_a_file_landed() {
    let db = std::env::temp_dir().join(format!(
        "scryer_complete_wanted_item_for_title_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now().to_rfc3339();

    let title = make_test_title("title-series", None);
    TitleRepository::create(&catalog, title)
        .await
        .expect("title should insert");

    sqlx::query(
        "INSERT INTO wanted_items
         (id, title_id, media_type, status,
          grabbed_release, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("wanted-episode")
    .bind("title-series")
    .bind("movie")
    .bind("wanted")
    .bind("Existing Release")
    .bind(&now)
    .bind(&now)
    .execute(services.pool())
    .await
    .expect("wanted item should insert");

    // A passive completion — a scan noticing a file, or a manual close — leaves
    // any in-flight grab alone: nothing landed through it.
    let completed = workflow
        .complete_acquisition_scope_for_title(
            "title-series",
            None,
            Some("2026-04-20T00:00:00Z"),
            false,
        )
        .await
        .expect("completion should succeed");
    assert!(completed);

    let row = sqlx::query(
        "SELECT status, last_search_at, grabbed_release
         FROM wanted_items
         WHERE id = ?",
    )
    .bind("wanted-episode")
    .fetch_one(services.pool())
    .await
    .expect("wanted item should load");

    assert_eq!(row.get::<String, _>("status"), "completed");
    assert_eq!(
        row.get::<Option<String>, _>("last_search_at"),
        Some("2026-04-20T00:00:00Z".to_string())
    );
    assert_eq!(
        row.get::<Option<String>, _>("grabbed_release"),
        Some("Existing Release".to_string()),
        "a passive completion must not erase an in-flight grab"
    );

    // A landed import clears it. That cleared grab is the signal the search and
    // convergence paths read, now that no score is stored on the row.
    sqlx::query("UPDATE wanted_items SET status = ?, grabbed_release = ? WHERE id = ?")
        .bind("wanted")
        .bind("Stale Grabbed Release")
        .bind("wanted-episode")
        .execute(services.pool())
        .await
        .expect("wanted item should reset");

    workflow
        .complete_acquisition_scope_for_title(
            "title-series",
            None,
            Some("2026-04-20T01:00:00Z"),
            true,
        )
        .await
        .expect("landed completion should succeed");

    let row = sqlx::query("SELECT grabbed_release FROM wanted_items WHERE id = ?")
        .bind("wanted-episode")
        .fetch_one(services.pool())
        .await
        .expect("wanted item should load after landed completion");

    assert_eq!(
        row.get::<Option<String>, _>("grabbed_release"),
        None,
        "a landed import clears the in-flight grab"
    );

    let _ = std::fs::remove_file(db);
}

/// Completing several episodes of one title in one write leaves every row as
/// completing them one by one does, rows of other titles and other episodes
/// untouched, and an episode with no row still without one.
#[tokio::test]
async fn completing_episode_scopes_together_matches_completing_them_one_by_one() {
    let (services, db) = temp_services("scryer_complete_episode_scopes_batch").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now().to_rfc3339();

    for title_id in ["title-emberfall-batch", "title-emberfall-single"] {
        TitleRepository::create(&catalog, make_test_title(title_id, None))
            .await
            .expect("title should insert");
        sqlx::query(
            "INSERT INTO collections
             (id, title_id, collection_type, collection_index, created_at)
             VALUES (?, ?, 'season', '1', ?)",
        )
        .bind(format!("{title_id}-season"))
        .bind(title_id)
        .bind(&now)
        .execute(services.pool())
        .await
        .expect("collection should insert");
        for number in 1..=4 {
            let episode_id = format!("{title_id}-ep-{number}");
            sqlx::query(
                "INSERT INTO episodes
                 (id, title_id, collection_id, episode_type, episode_number, season_number,
                  created_at)
                 VALUES (?, ?, ?, 'standard', ?, '1', ?)",
            )
            .bind(&episode_id)
            .bind(title_id)
            .bind(format!("{title_id}-season"))
            .bind(number.to_string())
            .bind(&now)
            .execute(services.pool())
            .await
            .expect("episode should insert");
            // Episode 3 has no row; the others start in different states.
            let (status, grab) = match number {
                1 => ("wanted", None),
                2 => ("grabbed", Some("Emberfall.S01E02.Grab")),
                4 => ("completed", Some("Emberfall.S01E04.Grab")),
                _ => continue,
            };
            sqlx::query(
                "INSERT INTO wanted_items
                 (id, title_id, episode_id, media_type, status, grabbed_release,
                  created_at, updated_at)
                 VALUES (?, ?, ?, 'episode', ?, ?, ?, ?)",
            )
            .bind(format!("wanted-{episode_id}"))
            .bind(title_id)
            .bind(&episode_id)
            .bind(status)
            .bind(grab)
            .bind(&now)
            .bind(&now)
            .execute(services.pool())
            .await
            .expect("wanted item should insert");
        }
    }

    let episodes = |title_id: &str| {
        [1, 2, 3]
            .into_iter()
            .map(|number| format!("{title_id}-ep-{number}"))
            .collect::<Vec<_>>()
    };
    workflow
        .complete_acquisition_scopes_for_episodes(
            "title-emberfall-batch",
            &episodes("title-emberfall-batch"),
            Some("2026-04-20T00:00:00Z"),
            true,
        )
        .await
        .expect("batched completion should succeed");
    for episode_id in episodes("title-emberfall-single") {
        workflow
            .complete_acquisition_scope_for_title(
                "title-emberfall-single",
                Some(&episode_id),
                Some("2026-04-20T00:00:00Z"),
                true,
            )
            .await
            .expect("completion should succeed");
    }

    type ScopeRow = (String, String, Option<String>, Option<String>, bool);
    async fn rows(pool: &sqlx::SqlitePool, now: &str, title_id: &str) -> Vec<ScopeRow> {
        sqlx::query(
            "SELECT episode_id, status, last_search_at, grabbed_release,
                    updated_at = ? AS untouched
               FROM wanted_items WHERE title_id = ? ORDER BY episode_id",
        )
        .bind(now)
        .bind(title_id)
        .fetch_all(pool)
        .await
        .expect("rows should load")
        .into_iter()
        .map(|row| {
            (
                row.get::<String, _>("episode_id")
                    .replace(title_id, "title"),
                row.get::<String, _>("status"),
                row.get::<Option<String>, _>("last_search_at"),
                row.get::<Option<String>, _>("grabbed_release"),
                row.get::<bool, _>("untouched"),
            )
        })
        .collect()
    }
    let batched = rows(services.pool(), &now, "title-emberfall-batch").await;
    assert_eq!(
        batched,
        rows(services.pool(), &now, "title-emberfall-single").await
    );
    let stamp = Some("2026-04-20T00:00:00Z".to_string());
    assert_eq!(
        batched,
        vec![
            (
                "title-ep-1".into(),
                "completed".into(),
                stamp.clone(),
                None,
                false
            ),
            ("title-ep-2".into(), "completed".into(), stamp, None, false),
            (
                "title-ep-4".into(),
                "completed".into(),
                None,
                Some("Emberfall.S01E04.Grab".into()),
                true
            ),
        ]
    );

    let _ = std::fs::remove_file(db);
}

/// An unpersisted episode-scoped state view, shaped the way the acquisition
/// paths build one: it carries the episode identity *and* the owning collection
/// id, which is attribution rather than scope key.
fn episode_scope_view(
    title_id: &str,
    id: &str,
    episode_id: &str,
    collection_id: &str,
) -> AcquisitionScopeState {
    let now = Utc::now().to_rfc3339();
    AcquisitionScopeState {
        id: id.to_string(),
        title_id: title_id.to_string(),
        title_name: None,
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: Some(episode_id.to_string()),
        collection_id: Some(collection_id.to_string()),
        series_movie_link_id: None,
        season_number: Some("1".to_string()),
        episode_number: None,
        media_type: "episode".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.clone(),
        updated_at: now,
    }
}

/// The two batch deletes a file delete ends with take every wanted row of what
/// they name and no other, and only the named films of a series change.
#[tokio::test]
async fn batch_unmonitoring_removes_only_the_named_wanted_rows() {
    let (services, db) = temp_services("scryer_batch_scope_deletes").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let shows = super::show_store(&services);
    for id in ["film-one", "film-two", "film-kept", "series"] {
        TitleRepository::create(&catalog, make_test_title(id, None))
            .await
            .expect("title should insert");
    }
    for id in ["link-one", "link-two", "link-kept"] {
        let mut link = super::title_tags::series_movie_link(id, "series");
        // The store takes films of one name and year for the same film.
        link.movie.title = format!("Film {id}");
        ShowRepository::upsert_series_movie_link(&shows, link)
            .await
            .expect("series movie should insert");
    }
    let scope = |title_id: &str, id: &str, link_id: Option<&str>| AcquisitionScopeState {
        episode_id: None,
        collection_id: None,
        season_number: None,
        series_movie_link_id: link_id.map(str::to_string),
        media_type: "movie".to_string(),
        ..episode_scope_view(title_id, id, "", "")
    };
    for state in [
        scope("film-one", "wanted-one", None),
        scope("film-two", "wanted-two", None),
        scope("film-kept", "wanted-kept", None),
        scope("series", "wanted-link-one", Some("link-one")),
        scope("series", "wanted-link-two", Some("link-two")),
        scope("series", "wanted-link-kept", Some("link-kept")),
    ] {
        workflow
            .ensure_acquisition_scope_state(&state)
            .await
            .expect("wanted row should insert");
    }
    let rows = || async {
        sqlx::query_scalar::<_, String>("SELECT id FROM wanted_items ORDER BY id")
            .fetch_all(services.pool())
            .await
            .expect("list wanted rows")
    };
    let before = rows().await;
    assert_eq!(before.len(), 6, "{before:?}");

    workflow
        .delete_acquisition_scope_states_for_titles(&["film-one".into(), "film-two".into()])
        .await
        .expect("delete the films' rows");
    assert_eq!(
        rows().await,
        [
            "wanted-kept",
            "wanted-link-kept",
            "wanted-link-one",
            "wanted-link-two"
        ]
    );

    let link_ids = ["link-one".to_string(), "link-two".to_string()];
    ShowRepository::set_series_movie_links_monitored(&shows, &link_ids, false)
        .await
        .expect("unmonitor the series movies");
    workflow
        .delete_acquisition_scope_states_for_series_movie_links(&link_ids)
        .await
        .expect("delete the series movies' rows");
    assert_eq!(rows().await, ["wanted-kept", "wanted-link-kept"]);
    let mut links = ShowRepository::list_series_movie_links_for_titles(&shows, &["series".into()])
        .await
        .expect("list the series movies")
        .into_iter()
        .map(|link| (link.id, link.monitored, link.monitoring_override))
        .collect::<Vec<_>>();
    links.sort();
    assert_eq!(
        links,
        [
            ("link-kept".to_string(), true, None),
            ("link-one".to_string(), false, Some(false)),
            ("link-two".to_string(), false, Some(false)),
        ]
    );

    workflow
        .delete_acquisition_scope_states_for_titles(&[])
        .await
        .expect("no titles");
    workflow
        .delete_acquisition_scope_states_for_series_movie_links(&[])
        .await
        .expect("no series movies");
    assert_eq!(rows().await, ["wanted-kept", "wanted-link-kept"]);

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn episode_scopes_of_one_collection_get_their_own_state_rows() {
    let (services, db) = temp_services("scryer_episode_scope_rows").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now().to_rfc3339();

    let title = make_test_title("title-collection-scope", None);
    TitleRepository::create(&catalog, title)
        .await
        .expect("title should insert");

    sqlx::query(
        "INSERT INTO collections
         (id, title_id, collection_type, collection_index, created_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind("collection-one")
    .bind("title-collection-scope")
    .bind("season")
    .bind("1")
    .bind(&now)
    .execute(services.pool())
    .await
    .expect("collection should insert");

    for (episode_id, episode_number) in [("episode-one", "1"), ("episode-two", "2")] {
        sqlx::query(
            "INSERT INTO episodes
             (id, title_id, collection_id, episode_type, episode_number, season_number, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(episode_id)
        .bind("title-collection-scope")
        .bind("collection-one")
        .bind("standard")
        .bind(episode_number)
        .bind("1")
        .bind(&now)
        .execute(services.pool())
        .await
        .expect("episode should insert");
    }

    // Both episodes belong to the same season, so both views carry the same
    // collection id. The episode identity is what picks the row.
    let first_id = workflow
        .ensure_acquisition_scope_state(&episode_scope_view(
            "title-collection-scope",
            "wanted-episode-one",
            "episode-one",
            "collection-one",
        ))
        .await
        .expect("first episode scope should seed");
    let second_id = workflow
        .ensure_acquisition_scope_state(&episode_scope_view(
            "title-collection-scope",
            "wanted-episode-two",
            "episode-two",
            "collection-one",
        ))
        .await
        .expect("second episode scope should seed");

    assert_eq!(first_id, "wanted-episode-one");
    assert_eq!(
        second_id, "wanted-episode-two",
        "a sibling episode of the same season must not reuse the first episode's row"
    );

    // Re-ensuring resolves back to each episode's own row rather than the
    // collection-matched sibling.
    assert_eq!(
        workflow
            .ensure_acquisition_scope_state(&episode_scope_view(
                "title-collection-scope",
                "wanted-episode-two-again",
                "episode-two",
                "collection-one",
            ))
            .await
            .expect("re-ensure should resolve"),
        "wanted-episode-two"
    );

    // A grab recorded against one episode leaves the other alone.
    workflow
        .update_acquisition_scope_status(
            &second_id,
            AcquisitionScopeStatus::Grabbed.as_str(),
            Some("2026-04-20T00:00:00Z"),
            Some("Synthetic Series S01E02"),
        )
        .await
        .expect("status update should apply");

    let first = workflow
        .get_acquisition_scope_state_for_title("title-collection-scope", Some("episode-one"))
        .await
        .expect("first episode state should load")
        .expect("first episode state should exist");
    assert_eq!(first.id, "wanted-episode-one");
    assert_eq!(first.status, AcquisitionScopeStatus::Wanted);
    assert_eq!(first.grabbed_release, None);
    assert_eq!(first.collection_id.as_deref(), Some("collection-one"));

    let second = workflow
        .get_acquisition_scope_state_for_title("title-collection-scope", Some("episode-two"))
        .await
        .expect("second episode state should load")
        .expect("second episode state should exist");
    assert_eq!(second.id, "wanted-episode-two");
    assert_eq!(second.status, AcquisitionScopeStatus::Grabbed);
    assert_eq!(
        second.grabbed_release.as_deref(),
        Some("Synthetic Series S01E02")
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn list_wanted_items_filters_on_latest_decision_code() {
    let (services, db) = temp_services("scryer_wanted_latest_decision").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now();

    let title = make_test_title("title-latest-decision", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");
    let other_title = make_test_title("title-latest-decision-other", None);
    TitleRepository::create(&catalog, other_title.clone())
        .await
        .expect("other title should insert");

    let wanted_mismatch = AcquisitionScopeState {
        id: "wanted-mismatch".to_string(),
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.to_rfc3339(),
        updated_at: now.to_rfc3339(),
    };
    let wanted_quality_blocked = AcquisitionScopeState {
        id: "wanted-quality-blocked".to_string(),
        title_id: other_title.id.clone(),
        title_name: Some(other_title.name.clone()),
        ..wanted_mismatch.clone()
    };

    workflow
        .upsert_acquisition_scope_state(&wanted_mismatch)
        .await
        .expect("first wanted item should insert");
    workflow
        .upsert_acquisition_scope_state(&wanted_quality_blocked)
        .await
        .expect("second wanted item should insert");

    workflow
        .insert_release_decision(&ReleaseDecision {
            id: "decision-1".to_string(),
            wanted_item_id: wanted_mismatch.id.clone(),
            title_id: title.id.clone(),
            release_title: "Mismatch Release".to_string(),
            release_url: None,
            release_size_bytes: None,
            decision_code: "title_mismatch".to_string(),
            candidate_score: 0,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: now.to_rfc3339(),
        })
        .await
        .expect("mismatch decision should insert");
    workflow
        .insert_release_decision(&ReleaseDecision {
            id: "decision-2".to_string(),
            wanted_item_id: wanted_quality_blocked.id.clone(),
            title_id: other_title.id.clone(),
            release_title: "Old Mismatch Release".to_string(),
            release_url: None,
            release_size_bytes: None,
            decision_code: "title_mismatch".to_string(),
            candidate_score: 0,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: (now - chrono::Duration::minutes(2)).to_rfc3339(),
        })
        .await
        .expect("older mismatch decision should insert");
    workflow
        .insert_release_decision(&ReleaseDecision {
            id: "decision-3".to_string(),
            wanted_item_id: wanted_quality_blocked.id.clone(),
            title_id: other_title.id.clone(),
            release_title: "New Blocked Release".to_string(),
            release_url: None,
            release_size_bytes: None,
            decision_code: "quality_blocked".to_string(),
            candidate_score: 0,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: now.to_rfc3339(),
        })
        .await
        .expect("latest blocked decision should insert");

    let items = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            latest_decision_codes: vec!["title_mismatch".into()],
            limit: 50,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("filtered wanted items should load");
    let count = workflow
        .count_acquisition_scope_states(AcquisitionScopeStatesQuery {
            latest_decision_codes: vec!["title_mismatch".into()],
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("filtered wanted count should load");

    assert_eq!(items.len(), 1);
    assert_eq!(count, 1);
    assert_eq!(items[0].id, wanted_mismatch.id);
    assert!(items[0].mismatch_recovery_eligible);
    let latest_decision = items[0]
        .latest_release_decision
        .as_ref()
        .expect("latest decision should be hydrated");
    assert_eq!(latest_decision.decision_code, "title_mismatch");
    assert_eq!(latest_decision.release_title, "Mismatch Release");

    let _ = std::fs::remove_file(db);
}

/// Re-evaluating the same release for the same scope with the same verdict is
/// one ledger row that ages forward, not a row per cycle. RSS re-sees the same
/// feed every cadence, which is what grew this table by thousands of identical
/// rows an hour on an idle instance.
#[tokio::test]
async fn repeated_identical_release_decisions_update_in_place() {
    let (services, db) = temp_services("scryer_release_decision_dedupe").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now();
    let title = make_test_title("title-dedupe", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let wanted = AcquisitionScopeState {
        id: "wanted-dedupe".to_string(),
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.to_rfc3339(),
        updated_at: now.to_rfc3339(),
    };
    workflow
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("wanted item should insert");

    let decision =
        |id: &str, created_at: chrono::DateTime<Utc>, candidate_score: i32| ReleaseDecision {
            id: id.to_string(),
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Repeated Release 1080p".to_string(),
            release_url: Some(
                "https://indexer.invalid/api?t=get&id=repeated&apikey=live-indexer-key".to_string(),
            ),
            release_size_bytes: Some(4_096),
            decision_code: "queued_better_or_equal".to_string(),
            candidate_score,
            current_score: Some(10),
            score_delta: Some(candidate_score - 10),
            explanation_json: None,
            created_at: created_at.to_rfc3339(),
        };

    let first_id = workflow
        .insert_release_decision(&decision("decision-first", now, 10))
        .await
        .expect("first decision should insert");
    let later = now + chrono::Duration::minutes(2);
    let second_id = workflow
        .insert_release_decision(&decision("decision-second", later, 12))
        .await
        .expect("repeat decision should be accepted");

    assert_eq!(
        second_id, first_id,
        "a repeat of the same verdict addresses the row that already holds it"
    );
    let stored = workflow
        .list_release_decisions_for_acquisition_scope_state(
            &wanted.id,
            50,
            0,
            scryer_application::ExplanationRead::Read,
        )
        .await
        .expect("decisions should load");
    assert_eq!(
        stored.len(),
        1,
        "an identical re-evaluation appends nothing"
    );
    assert_eq!(
        stored[0].candidate_score, 12,
        "the surviving row carries the freshest scoring"
    );
    assert_eq!(
        stored[0].release_url.as_deref(),
        Some("https://indexer.invalid/api?t=get&id=repeated&apikey=[redacted]"),
        "the ledger keeps the release URL but never the indexer key"
    );
    assert_eq!(
        stored[0].created_at.trim_end_matches("+00:00"),
        later.to_rfc3339().trim_end_matches("+00:00"),
        "the surviving row carries the freshest timestamp"
    );

    // A different verdict about the same release is a change, and changes are
    // still history.
    let mut changed = decision("decision-changed", later, 12);
    changed.decision_code = "quality_blocked".to_string();
    workflow
        .insert_release_decision(&changed)
        .await
        .expect("changed decision should insert");
    // So is the same verdict about a different release.
    let mut other_release = decision("decision-other-release", later, 12);
    other_release.release_url = Some("https://indexer.invalid/other.nzb".to_string());
    other_release.release_title = "Other Release 1080p".to_string();
    workflow
        .insert_release_decision(&other_release)
        .await
        .expect("other release decision should insert");

    let count = workflow
        .count_release_decisions_for_acquisition_scope_state(&wanted.id)
        .await
        .expect("decision count should load");
    assert_eq!(count, 3, "changed verdicts and other releases still append");

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn release_decision_explanations_are_compressed_and_hydrated_across_read_paths() {
    let (services, db) = temp_services("scryer_release_decision_explanation").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now();
    let title = make_test_title("title-explanation", None);
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let wanted = AcquisitionScopeState {
        id: "wanted-explanation".to_string(),
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.to_rfc3339(),
        updated_at: now.to_rfc3339(),
    };
    workflow
        .upsert_acquisition_scope_state(&wanted)
        .await
        .expect("wanted item should insert");

    let explanation = serde_json::json!({
        "candidate": {
            "source": "synthetic-indexer",
            "source_kind": "torrent",
            "guid": "synthetic-guid",
            "download_url_present": true,
            "link_present": true,
            "external_id_conflicts": null,
        },
        "auto_decision": {
            "eligible": false,
            "code": "episode_mismatch",
            "summary": "Synthetic episode mismatch decision",
        },
        "quality_profile_decision": {
            "allowed": true,
            "block_codes": [],
            "release_score": 1050,
            "preference_score": 50,
            "scoring_log": [
                {"code": "quality_tier", "delta": 1000},
                {"code": "preferred_protocol", "delta": 50},
            ],
        },
        "parsed": {
            "raw_title": "Synthetic.Show.S03E07.WEBDL-1080p.x265-EXAMPLE",
            "normalized_title": "synthetic show",
            "normalized_title_variants": ["synthetic show"],
            "year": null,
            "quality": "WEBDL-1080p",
            "source": "Web",
            "release_group": "EXAMPLE",
            "disposition": "Parsed",
            "parse_family": "Episode",
            "parse_confidence": 0.98,
            "is_ambiguous": false,
            "parse_hints": ["synthetic exact identity"],
        },
    });
    let explanation_json = explanation.to_string();
    workflow
        .insert_release_decision(&ReleaseDecision {
            id: "decision-explanation".to_string(),
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: "Synthetic Show S03E07".to_string(),
            release_url: Some("https://example.invalid/release".to_string()),
            release_size_bytes: Some(1_000_000),
            decision_code: "episode_mismatch".to_string(),
            candidate_score: 1050,
            current_score: Some(1000),
            score_delta: Some(50),
            explanation_json: Some(
                scryer_codec::json::from_str(&explanation_json)
                    .expect("the explanation document reads"),
            ),
            created_at: now.to_rfc3339(),
        })
        .await
        .expect("decision should insert");

    let stored = sqlx::query(
        "SELECT typeof(explanation_json) AS storage_type, explanation_json
           FROM release_decisions
          WHERE id = ?",
    )
    .bind("decision-explanation")
    .fetch_one(services.pool())
    .await
    .expect("stored explanation should load");
    assert_eq!(stored.get::<String, _>("storage_type"), "blob");
    let encoded = stored.get::<Vec<u8>, _>("explanation_json");
    assert_eq!(encoded.first(), Some(&1));
    assert!(encoded.len() < explanation_json.len());

    let decisions = workflow
        .list_release_decisions_for_title(
            &title.id,
            10,
            0,
            scryer_application::ExplanationRead::Read,
        )
        .await
        .expect("decisions should list");
    assert_eq!(decisions.len(), 1);
    let unexplained = workflow
        .list_release_decisions_for_title(
            &title.id,
            10,
            0,
            scryer_application::ExplanationRead::Skip,
        )
        .await
        .expect("decisions should list without explanations");
    assert_eq!(unexplained.len(), 1);
    assert!(unexplained[0].explanation_json.is_none());
    assert_eq!(unexplained[0].id, decisions[0].id);
    assert_eq!(unexplained[0].decision_code, decisions[0].decision_code);
    assert_eq!(unexplained[0].created_at, decisions[0].created_at);
    assert_eq!(
        scryer_codec::json::to_string(
            decisions[0]
                .explanation_json
                .as_ref()
                .expect("listed explanation should decode")
        )
        .expect("listed explanation writes"),
        explanation_json
    );

    let wanted_items = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_id: Some(title.id.clone()),
            limit: 10,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("wanted item should list");
    let latest = wanted_items[0]
        .latest_release_decision
        .as_ref()
        .expect("latest decision should hydrate");
    assert_eq!(
        scryer_codec::json::to_string(
            latest
                .explanation_json
                .as_ref()
                .expect("latest explanation should decode")
        )
        .expect("latest explanation writes"),
        explanation_json
    );

    let unexplained = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_id: Some(title.id.clone()),
            limit: 10,
            explanation: scryer_application::ExplanationRead::Skip,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("wanted item should list without its explanation");
    let mut expected = wanted_items.clone();
    expected[0]
        .latest_release_decision
        .as_mut()
        .expect("latest decision")
        .explanation_json = None;
    assert_eq!(format!("{unexplained:?}"), format!("{expected:?}"));
    for (explanation, explained) in [
        (scryer_application::ExplanationRead::Read, true),
        (scryer_application::ExplanationRead::Skip, false),
    ] {
        let single = workflow
            .get_acquisition_scope_state_by_id_reading(&wanted.id, explanation)
            .await
            .expect("wanted item should load")
            .expect("wanted item exists");
        let decision = single
            .latest_release_decision
            .expect("latest decision is read either way");
        assert_eq!(decision.id, "decision-explanation");
        assert_eq!(decision.decision_code, "episode_mismatch");
        assert_eq!(decision.explanation_json.is_some(), explained);
    }

    sqlx::query("UPDATE release_decisions SET explanation_json = x'0200' WHERE id = ?")
        .bind("decision-explanation")
        .execute(services.pool())
        .await
        .expect("explanation should corrupt for the read-path test");
    let corrupt = workflow
        .list_release_decisions_for_title(
            &title.id,
            10,
            0,
            scryer_application::ExplanationRead::Read,
        )
        .await
        .expect("corrupt explanation must not fail the decision list");
    assert_eq!(corrupt.len(), 1);
    assert_eq!(corrupt[0].explanation_json, None);
    let corrupt_wanted_items = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_id: Some(title.id.clone()),
            limit: 10,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("corrupt explanation must not fail the latest-decision projection");
    let corrupt_latest = corrupt_wanted_items[0]
        .latest_release_decision
        .as_ref()
        .expect("corruption must preserve the latest decision");
    assert_eq!(corrupt_latest.id, "decision-explanation");
    assert_eq!(corrupt_latest.explanation_json, None);

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn catalog_search_uses_index_for_scoped_pages_and_counts() -> AppResult<()> {
    let dir = tempfile::tempdir().expect("fixture directory");
    let services = SqliteServices::new(dir.path().join("catalog.db").to_string_lossy()).await?;
    let (catalog, wanted, _index_dir) = super::search_stores(&services).await;
    assert_catalog_search(&catalog, &wanted).await
}

pub(super) async fn assert_catalog_search(
    catalog: &TitleStore,
    wanted: &WantedStore,
) -> AppResult<()> {
    let mut first = make_test_title("catalog-search-a", None);
    first.name = "Lanternhouse".into();
    first.aliases = vec!["Hidden Aurora".into()];
    first.slug = Some("separate-locator".into());
    first.monitored = true;
    let mut second = first.clone();
    second.id = "catalog-search-b".into();
    second.name = "Lanternhouse Two".into();
    second.slug = Some("second-locator".into());
    second.monitored = false;
    let mut excluded = first.clone();
    excluded.id = "catalog-search-excluded".into();
    excluded.slug = Some("excluded-locator".into());
    excluded.facet = MediaFacet::Series;
    excluded.library_id = scryer_domain::default_library_id_for_facet(&excluded.facet);
    let libraries = vec![first.library_id.clone()];
    for title in [first, second, excluded] {
        TitleRepository::create(catalog, title).await?;
    }
    for query in ["lanterhouse", "hidden aurora", "locator", "!!!"] {
        for offset in [0, 1] {
            let page = TitleRepository::list_for_libraries_catalog(
                catalog,
                None,
                &libraries,
                Some(query.into()),
                TitleCatalogFilter::default(),
                TitleCatalogSort::default(),
                1,
                offset,
                TitleListProjection::default(),
                TitleCatalogAggregates {
                    total_count: true,
                    filter_counts: true,
                    file_state_counts: true,
                    managed_bytes: false,
                },
            )
            .await?;
            if query == "!!!" {
                assert_eq!(page.total_count, 0);
                assert_eq!(page.filter_counts.all, 0);
                assert!(page.items.is_empty());
                assert!(!page.has_more);
                continue;
            }
            assert_eq!(page.total_count, 2, "query={query}");
            assert_eq!(page.filter_counts.all, 2);
            assert_eq!(page.filter_counts.monitored, 1);
            assert_eq!(page.filter_counts.unmonitored, 1);
            assert_eq!(page.items.len(), 1);
            assert_eq!(page.has_more, offset == 0);
            assert_eq!(
                page.items[0].id,
                ["catalog-search-a", "catalog-search-b"][offset]
            );
        }
    }
    let filtered = TitleRepository::list_for_libraries_catalog(
        catalog,
        None,
        &libraries,
        Some("lanterhouse".into()),
        TitleCatalogFilter {
            monitored: Some(false),
            ..TitleCatalogFilter::default()
        },
        TitleCatalogSort::default(),
        10,
        0,
        TitleListProjection::default(),
        TitleCatalogAggregates {
            total_count: true,
            filter_counts: true,
            file_state_counts: true,
            managed_bytes: false,
        },
    )
    .await?;
    assert_eq!(filtered.total_count, 1);
    assert_eq!(filtered.items[0].id, "catalog-search-b");
    let scoped = TitleRepository::list_for_libraries_without_external_ids(
        catalog,
        None,
        &libraries,
        Some("lanterhouse".into()),
    )
    .await?;
    assert_eq!(scoped.len(), 2);
    assert!(
        scoped
            .iter()
            .all(|title| libraries.contains(&title.library_id))
    );

    for id in [
        "catalog-search-a",
        "catalog-search-b",
        "catalog-search-excluded",
    ] {
        wanted
            .upsert_acquisition_scope_state(&AcquisitionScopeState {
                id: format!("wanted-{id}"),
                title_id: id.into(),
                title_name: None,
                title_slug: None,
                title_facet: None,
                library_id: None,
                library_name: None,
                library_slug: None,
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                season_number: None,
                episode_number: None,
                media_type: "movie".into(),
                last_search_at: None,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: None,
                landed_bar: None,
                latest_release_decision: None,
                mismatch_recovery_eligible: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
                created_at: "2026-01-01T00:00:00Z".into(),
                updated_at: if id == "catalog-search-a" {
                    "2026-01-02T00:00:00Z"
                } else {
                    "2026-01-01T00:00:00Z"
                }
                .into(),
            })
            .await?;
    }
    for search in ["lanterhouse", "hidden aurora", "locator"] {
        let mut found = Vec::new();
        for offset in [0, 1] {
            let query = AcquisitionScopeStatesQuery {
                title_search: Some(search.into()),
                library_ids: libraries.clone(),
                limit: 1,
                offset,
                ..AcquisitionScopeStatesQuery::default()
            };
            assert_eq!(
                wanted.count_acquisition_scope_states(query.clone()).await?,
                2
            );
            let page = wanted.list_acquisition_scope_states(query).await?;
            assert_eq!(page.len(), 1);
            found.push(page[0].title_id.clone());
        }
        found.sort();
        assert_eq!(found, ["catalog-search-a", "catalog-search-b"]);
    }
    Ok(())
}

#[tokio::test]
async fn title_search_matches_aliases_slug_and_typos_with_direct_priority() {
    let (services, db) = temp_services("scryer_catalog_title_search").await;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;

    let mut direct_title = make_test_title("title-search-direct", None);
    direct_title.name = "Lanternhouse Rock! Earth".to_string();
    direct_title.slug = Some("lanternhouse-rock-earth".to_string());
    direct_title.aliases = vec!["Lantern House Rock".to_string()];
    direct_title.tagged_aliases = vec![TaggedAlias {
        name: "Lanternhouse Planet Earth".to_string(),
        language: "eng".to_string(),
        country: None,
    }];
    TitleRepository::create(&catalog, direct_title.clone())
        .await
        .expect("direct title should insert");

    let mut typo_title = make_test_title("title-search-typo", None);
    typo_title.name = "Lanternhouze Rock Earth".to_string();
    TitleRepository::create(&catalog, typo_title.clone())
        .await
        .expect("typo title should insert");

    let alias_hits = TitleRepository::list(&catalog, None, Some("lantern house rock".to_string()))
        .await
        .expect("alias search should load");
    assert_eq!(
        alias_hits.first().map(|title| title.id.as_str()),
        Some(direct_title.id.as_str())
    );

    let slug_hits =
        TitleRepository::list(&catalog, None, Some("lanternhouse rock earth".to_string()))
            .await
            .expect("slug search should load");
    assert_eq!(
        slug_hits.first().map(|title| title.id.as_str()),
        Some(direct_title.id.as_str())
    );

    let typo_hits =
        TitleRepository::list(&catalog, None, Some("lanterhouse rock earth".to_string()))
            .await
            .expect("typo search should load");
    assert_eq!(
        typo_hits.first().map(|title| title.id.as_str()),
        Some(direct_title.id.as_str())
    );
    assert!(typo_hits.iter().any(|title| title.id == typo_title.id));

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn title_search_short_typo_does_not_return_loose_fuzzy_neighbors() {
    let (services, db) = temp_services("scryer_catalog_title_search_short_typo").await;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;

    let mut aokumo = make_test_title("title-search-aokumo", None);
    aokumo.name = "Aokumo".to_string();
    aokumo.facet = MediaFacet::Anime;
    aokumo.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    TitleRepository::create(&catalog, aokumo.clone())
        .await
        .expect("close typo target should insert");

    let mut nagami = make_test_title("title-search-nagami", None);
    nagami.name = "Nagami 1/2 (2024)".to_string();
    nagami.facet = MediaFacet::Anime;
    nagami.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    TitleRepository::create(&catalog, nagami.clone())
        .await
        .expect("loose neighbor should insert");

    let mut azure_crate = make_test_title("title-search-azure-crate", None);
    azure_crate.name = "Azure Crate".to_string();
    azure_crate.facet = MediaFacet::Anime;
    azure_crate.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    TitleRepository::create(&catalog, azure_crate.clone())
        .await
        .expect("loose neighbor should insert");

    let mut her_quiet_sky = make_test_title("title-search-her-quiet-sky", None);
    her_quiet_sky.name = "Her Quiet Sky".to_string();
    TitleRepository::create(&catalog, her_quiet_sky.clone())
        .await
        .expect("movie loose neighbor should insert");

    let hits = TitleRepository::list(&catalog, None, Some("akumo".to_string()))
        .await
        .expect("short typo search should load");
    let hit_ids = hits
        .into_iter()
        .map(|title| title.id)
        .collect::<HashSet<_>>();

    assert!(hit_ids.contains(&aokumo.id));
    assert!(!hit_ids.contains(&nagami.id));
    assert!(!hit_ids.contains(&azure_crate.id));
    assert!(!hit_ids.contains(&her_quiet_sky.id));

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn title_search_returns_valid_single_substitution_typo_for_frielen() {
    let (services, db) = temp_services("scryer_catalog_title_search_frielen_typo").await;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;

    let mut frielen = make_test_title("title-search-frielen", None);
    frielen.name = "Silver Horizon: Beyond Harbor's End".to_string();
    frielen.facet = MediaFacet::Anime;
    frielen.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Anime);
    frielen.aliases = vec!["Sora no Vale".to_string(), "Frielen".to_string()];
    TitleRepository::create(&catalog, frielen.clone())
        .await
        .expect("frielen should insert");

    let mut friend = make_test_title("title-search-friend", None);
    friend.name = "Friend".to_string();
    TitleRepository::create(&catalog, friend.clone())
        .await
        .expect("friend should insert");

    let mut signal_run = make_test_title("title-search-signal-run", None);
    signal_run.name = "Signal Run".to_string();
    TitleRepository::create(&catalog, signal_run.clone())
        .await
        .expect("signal_run should insert");

    let hits = TitleRepository::list(&catalog, None, Some("friefen".to_string()))
        .await
        .expect("frielen typo search should load");

    assert_eq!(
        hits.first().map(|title| title.id.as_str()),
        Some(frielen.id.as_str())
    );
    assert!(!hits.iter().any(|title| title.id == friend.id));
    assert!(!hits.iter().any(|title| title.id == signal_run.id));

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn title_search_projection_refreshes_after_hydrated_metadata_update_and_delete() {
    let (services, db) = temp_services("scryer_title_search_projection_refresh").await;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;

    let mut title = make_test_title("title-projection-refresh", None);
    title.name = "Example Show".to_string();
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("title should insert");

    let missing_hits = TitleRepository::list(&catalog, None, Some("earth defenders".to_string()))
        .await
        .expect("pre-update search should load");
    assert!(missing_hits.is_empty());

    TitleRepository::update_title_hydrated_metadata(
        &catalog,
        &title.id,
        TitleMetadataUpdate {
            slug: Some("earth-defenders".to_string()),
            aliases: vec!["Earth's Defenders".to_string()],
            tagged_aliases: vec![TaggedAlias {
                name: "Earth Defenders".to_string(),
                language: "eng".to_string(),
                country: None,
            }],
            metadata_fetched_at: Some(Utc::now().to_rfc3339()),
            ..Default::default()
        },
    )
    .await
    .expect("hydrated metadata should update");

    let alias_hits = TitleRepository::list(&catalog, None, Some("earth defenders".to_string()))
        .await
        .expect("alias search should load");
    assert_eq!(
        alias_hits
            .first()
            .map(|match_title| match_title.id.as_str()),
        Some(title.id.as_str())
    );

    TitleRepository::delete(&catalog, &title.id)
        .await
        .expect("title should delete");

    let deleted_hits = TitleRepository::list(&catalog, None, Some("earth defenders".to_string()))
        .await
        .expect("post-delete search should load");
    assert!(deleted_hits.is_empty());

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn list_wanted_items_filters_with_fuzzy_title_search() {
    let (services, db) = temp_services("scryer_wanted_title_search").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now();

    let mut title = make_test_title("title-search-match", None);
    title.name = "Lanternhouse Rock! Earth".to_string();
    title.aliases = vec!["Lantern House Rock".to_string()];
    TitleRepository::create(&catalog, title.clone())
        .await
        .expect("matching title should insert");
    let mut other_title = make_test_title("title-search-other", None);
    other_title.name = "Different Show".to_string();
    TitleRepository::create(&catalog, other_title.clone())
        .await
        .expect("other title should insert");

    let wanted_match = AcquisitionScopeState {
        id: "wanted-search-match".to_string(),
        title_id: title.id.clone(),
        title_name: Some("Lanternhouse Rock! Earth".to_string()),
        title_slug: None,
        title_facet: None,
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "episode".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: now.to_rfc3339(),
        updated_at: now.to_rfc3339(),
    };
    let wanted_other = AcquisitionScopeState {
        id: "wanted-search-other".to_string(),
        title_id: other_title.id.clone(),
        title_name: Some("Different Show".to_string()),
        ..wanted_match.clone()
    };

    workflow
        .upsert_acquisition_scope_state(&wanted_match)
        .await
        .expect("matching wanted item should insert");
    workflow
        .upsert_acquisition_scope_state(&wanted_other)
        .await
        .expect("other wanted item should insert");

    let items = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_search: Some("lanterhouse erth".into()),
            limit: 50,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("filtered wanted items should load");
    let count = workflow
        .count_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_search: Some("lanterhouse erth".into()),
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("filtered wanted count should load");

    assert_eq!(items.len(), 1);
    assert_eq!(count, 1);
    assert_eq!(items[0].id, wanted_match.id);

    let short_items = workflow
        .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_search: Some("roc".into()),
            limit: 50,
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("short filtered wanted items should load");
    let short_count = workflow
        .count_acquisition_scope_states(AcquisitionScopeStatesQuery {
            title_search: Some("roc".into()),
            ..AcquisitionScopeStatesQuery::default()
        })
        .await
        .expect("short filtered wanted count should load");

    assert_eq!(short_items.len(), 1);
    assert_eq!(short_count, 1);
    assert_eq!(short_items[0].id, wanted_match.id);

    let short_title_hits = TitleRepository::list(&catalog, None, Some("roc".to_string()))
        .await
        .expect("short title list search should load");
    assert_eq!(short_title_hits.len(), 1);
    assert_eq!(short_title_hits[0].id, title.id);

    let _ = std::fs::remove_file(db);
}

async fn seed_grab_batch_fixture(
    prefix: &str,
) -> (SqliteServices, std::path::PathBuf, WantedStore) {
    let (services, db) = temp_services(prefix).await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    let now = Utc::now().to_rfc3339();
    TitleRepository::create(&catalog, make_test_title("emberfall", None))
        .await
        .expect("title should insert");
    sqlx::query(
        "INSERT INTO collections (id, title_id, collection_type, collection_index, created_at)
         VALUES ('emberfall-s1', 'emberfall', 'season', '1', ?)",
    )
    .bind(&now)
    .execute(services.pool())
    .await
    .expect("collection should insert");
    for (episode_id, number) in [("ep-1", "1"), ("ep-2", "2"), ("ep-3", "3")] {
        sqlx::query(
            "INSERT INTO episodes
             (id, title_id, collection_id, episode_type, episode_number, season_number, created_at)
             VALUES (?, 'emberfall', 'emberfall-s1', 'standard', ?, '1', ?)",
        )
        .bind(episode_id)
        .bind(number)
        .bind(&now)
        .execute(services.pool())
        .await
        .expect("episode should insert");
    }
    sqlx::query(
        "INSERT INTO wanted_items
         (id, title_id, episode_id, collection_id, media_type, last_search_at, status,
          created_at, updated_at)
         VALUES ('wanted-ep-1', 'emberfall', 'ep-1', 'emberfall-s1', 'episode',
                 '2026-04-20T00:00:00Z', 'wanted', ?, ?)",
    )
    .bind(&now)
    .bind(&now)
    .execute(services.pool())
    .await
    .expect("existing wanted row should insert");
    drop(workflow);
    let store = WantedStore::new(services.datastore());
    (services, db, store)
}

fn grab_batch_candidates() -> Vec<AcquisitionScopeState> {
    ["ep-1", "ep-2", "ep-3", "ep-2"]
        .into_iter()
        .enumerate()
        .map(|(index, episode_id)| {
            let mut candidate = episode_scope_view(
                "emberfall",
                &format!("candidate-{index}-{episode_id}"),
                episode_id,
                "emberfall-s1",
            );
            // A new row seeded with a search time keeps it through the grab.
            if episode_id == "ep-3" {
                candidate.last_search_at = Some("2026-04-22T00:00:00Z".to_string());
            }
            candidate
        })
        .collect()
}

async fn grab_batch_rows(
    services: &SqliteServices,
) -> Vec<(
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
)> {
    sqlx::query(
        "SELECT id, episode_id, status, last_search_at, grabbed_release
           FROM wanted_items ORDER BY id",
    )
    .fetch_all(services.pool())
    .await
    .expect("wanted rows should load")
    .into_iter()
    .map(|row| {
        (
            row.get("id"),
            row.get("episode_id"),
            row.get("status"),
            row.get("last_search_at"),
            row.get("grabbed_release"),
        )
    })
    .collect()
}

#[tokio::test]
async fn grab_batch_writes_the_same_rows_as_the_per_row_path() {
    let (batch_services, batch_db, batch_store) =
        seed_grab_batch_fixture("scryer_grab_batch_ok_batch").await;
    let (row_services, row_db, row_store) =
        seed_grab_batch_fixture("scryer_grab_batch_ok_rows").await;
    let candidates = grab_batch_candidates();

    batch_store
        .ensure_acquisition_scopes_grabbed(&candidates, "{\"title\":\"Emberfall S01\"}")
        .await
        .expect("batch should apply");
    scryer_application::ensure_acquisition_scopes_grabbed_per_row(
        &row_store,
        &candidates,
        "{\"title\":\"Emberfall S01\"}",
    )
    .await
    .expect("per-row path should apply");

    let batch_rows = grab_batch_rows(&batch_services).await;
    assert_eq!(batch_rows, grab_batch_rows(&row_services).await);
    assert_eq!(batch_rows.len(), 3, "one row per episode, duplicate folded");
    let existing = batch_rows
        .iter()
        .find(|row| row.0 == "wanted-ep-1")
        .expect("existing row kept its id");
    assert_eq!(existing.2, "grabbed");
    assert_eq!(existing.3.as_deref(), Some("2026-04-20T00:00:00Z"));
    let seeded = batch_rows
        .iter()
        .find(|row| row.1.as_deref() == Some("ep-3"))
        .expect("new row for the third episode");
    assert_eq!(seeded.3.as_deref(), Some("2026-04-22T00:00:00Z"));
    assert!(batch_rows.iter().all(|row| row.2 == "grabbed"));

    let _ = std::fs::remove_file(batch_db);
    let _ = std::fs::remove_file(row_db);
}

#[tokio::test]
async fn grab_batch_failure_leaves_the_per_row_partial_state() {
    let (batch_services, batch_db, batch_store) =
        seed_grab_batch_fixture("scryer_grab_batch_fail_batch").await;
    let (row_services, row_db, row_store) =
        seed_grab_batch_fixture("scryer_grab_batch_fail_rows").await;
    for services in [&batch_services, &row_services] {
        sqlx::query(
            "CREATE TRIGGER fail_grab_ep_2 BEFORE UPDATE ON wanted_items
             WHEN NEW.episode_id = 'ep-2' AND NEW.status = 'grabbed'
             BEGIN SELECT RAISE(ABORT, 'synthetic grab failure'); END",
        )
        .execute(services.pool())
        .await
        .expect("failure trigger should install");
    }
    let candidates = grab_batch_candidates();

    let batch_error = batch_store
        .ensure_acquisition_scopes_grabbed(&candidates, "{\"title\":\"Emberfall S01\"}")
        .await
        .expect_err("batch should fail on the second row");
    let row_error = scryer_application::ensure_acquisition_scopes_grabbed_per_row(
        &row_store,
        &candidates,
        "{\"title\":\"Emberfall S01\"}",
    )
    .await
    .expect_err("per-row path should fail on the second row");
    assert_eq!(batch_error.to_string(), row_error.to_string());

    let batch_rows = grab_batch_rows(&batch_services).await;
    assert_eq!(batch_rows, grab_batch_rows(&row_services).await);
    let statuses = batch_rows
        .iter()
        .map(|row| (row.1.clone().unwrap_or_default(), row.2.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        statuses,
        vec![
            ("ep-2".to_string(), "wanted".to_string()),
            ("ep-1".to_string(), "grabbed".to_string()),
        ],
        "first row grabbed, second row seeded but not grabbed, third untouched"
    );

    let _ = std::fs::remove_file(batch_db);
    let _ = std::fs::remove_file(row_db);
}

fn decision_batch_fixture() -> Vec<scryer_application::ReleaseDecision> {
    let decision =
        |id: &str, release_title: &str, score: i32| scryer_application::ReleaseDecision {
            id: id.to_string(),
            wanted_item_id: "wanted-ep-1".to_string(),
            title_id: "emberfall".to_string(),
            release_title: release_title.to_string(),
            release_url: Some(format!("https://indexer.invalid/{release_title}")),
            release_size_bytes: Some(1_000),
            decision_code: "quality_blocked".to_string(),
            candidate_score: score,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: "2026-04-20T00:00:00Z".to_string(),
        };
    vec![
        decision("decision-a", "Emberfall.S01.1080p", 10),
        decision("decision-b", "Emberfall.S01.720p", 20),
        decision("decision-c", "Emberfall.S01.1080p", 30),
        decision("decision-d", "Emberfall.S01.2160p", 40),
    ]
}

async fn decision_batch_rows(services: &SqliteServices) -> Vec<(String, String, i64)> {
    sqlx::query("SELECT id, release_title, candidate_score FROM release_decisions ORDER BY id")
        .fetch_all(services.pool())
        .await
        .expect("decision rows should load")
        .into_iter()
        .map(|row| {
            (
                row.get("id"),
                row.get("release_title"),
                row.get("candidate_score"),
            )
        })
        .collect()
}

fn decision_batch_results(results: Vec<AppResult<String>>) -> Vec<Result<String, String>> {
    results
        .into_iter()
        .map(|result| result.map_err(|error| error.to_string()))
        .collect()
}

async fn assert_decision_batch_matches_per_row(prefix: &str, fail_title: Option<&str>) {
    let (batch_services, batch_db, batch_store) =
        seed_grab_batch_fixture(&format!("{prefix}_batch")).await;
    let (row_services, row_db, row_store) =
        seed_grab_batch_fixture(&format!("{prefix}_rows")).await;
    if let Some(fail_title) = fail_title {
        for services in [&batch_services, &row_services] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "CREATE TRIGGER fail_decision BEFORE INSERT ON release_decisions
                 WHEN NEW.release_title = '{fail_title}'
                 BEGIN SELECT RAISE(ABORT, 'synthetic decision failure'); END"
            )))
            .execute(services.pool())
            .await
            .expect("failure trigger should install");
        }
    }
    let decisions = decision_batch_fixture();

    let batch = decision_batch_results(
        batch_store
            .insert_release_decisions(decisions.clone())
            .await,
    );
    let mut per_row = Vec::new();
    for decision in &decisions {
        per_row.push(row_store.insert_release_decision(decision).await);
    }
    let per_row = decision_batch_results(per_row);

    assert_eq!(batch, per_row);
    assert_eq!(
        decision_batch_rows(&batch_services).await,
        decision_batch_rows(&row_services).await
    );
    // The repeated verdict ages the first row forward instead of appending.
    assert_eq!(batch[2], Ok("decision-a".to_string()));
    if fail_title.is_some() {
        assert!(batch[1].is_err(), "the failing row keeps its own error");
        assert_eq!(batch[3], Ok("decision-d".to_string()));
    }

    let _ = std::fs::remove_file(batch_db);
    let _ = std::fs::remove_file(row_db);
}

#[tokio::test]
async fn release_decision_batch_matches_per_row_outcomes() {
    assert_decision_batch_matches_per_row("scryer_decision_batch_ok", None).await;
}

/// A search-sized batch, spanning several preparation chunks, with
/// explanations that encode, repeat, and fail to encode, lands exactly the rows,
/// ids and stored explanation bytes the per-row path does.
#[tokio::test]
async fn release_decision_batch_with_explanations_matches_per_row_across_chunks() {
    let (batch_services, batch_db, batch_store) =
        seed_grab_batch_fixture("scryer_decision_batch_explained_batch").await;
    let (row_services, row_db, row_store) =
        seed_grab_batch_fixture("scryer_decision_batch_explained_rows").await;
    let decisions = (0..700)
        .map(|index| {
            // Every seventh release repeats an earlier one, so it ages that
            // row forward instead of appending.
            let release = if index % 7 == 6 { index - 3 } else { index };
            let explanation = || {
                serde_json::json!({
                        "candidate": {"source": "synthetic-indexer", "guid": format!("guid-{index}")},
                        "auto_decision": {"eligible": false, "code": "quality_blocked"},
                        "quality_profile_decision": {
                            "allowed": index % 2 == 0,
                            "release_score": index * 13,
                            "scoring_log": (0..index % 9)
                                .map(|step| serde_json::json!({"code": format!("rule_{step}"), "delta": step}))
                                .collect::<Vec<_>>(),
                        },
                        "parsed": {"raw_title": format!("Emberfall.S01E{release:03}.1080p-SYNTH")},
                    })
            };
            let explanation_json = match index % 11 {
                0 => None,
                // A scoring log alone, as a parked release records it.
                5 => Some(
                    scryer_codec::json::from_str(
                        r#"[{"code":"rule_0","delta":0,"kind":"score_contribution"}]"#,
                    )
                    .unwrap(),
                ),
                _ => Some(scryer_codec::json::from_str(&explanation().to_string()).unwrap()),
            };
            scryer_application::ReleaseDecision {
                id: format!("decision-{index:04}"),
                wanted_item_id: "wanted-ep-1".to_string(),
                title_id: "emberfall".to_string(),
                release_title: format!("Emberfall.S01E{release:03}.1080p-SYNTH"),
                release_url: Some(format!("https://indexer.invalid/{release}")),
                release_size_bytes: Some(1_000 + i64::from(release)),
                decision_code: "quality_blocked".to_string(),
                candidate_score: index,
                current_score: None,
                score_delta: None,
                explanation_json,
                created_at: "2026-04-20T00:00:00Z".to_string(),
            }
        })
        .collect::<Vec<_>>();

    let batch = decision_batch_results(
        batch_store
            .insert_release_decisions(decisions.clone())
            .await,
    );
    let mut per_row = Vec::new();
    for decision in &decisions {
        per_row.push(row_store.insert_release_decision(decision).await);
    }
    let per_row = decision_batch_results(per_row);

    assert_eq!(batch, per_row);
    assert_eq!(batch.len(), decisions.len());
    assert_eq!(batch[6], Ok("decision-0003".to_string()));
    let stored = |services: &SqliteServices| {
        let pool = services.pool().clone();
        async move {
            sqlx::query(
                "SELECT id, release_title, candidate_score, explanation_json
                   FROM release_decisions ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .expect("decision rows should load")
            .into_iter()
            .map(|row| {
                (
                    row.get::<String, _>("id"),
                    row.get::<String, _>("release_title"),
                    row.get::<i64, _>("candidate_score"),
                    row.get::<Option<Vec<u8>>, _>("explanation_json"),
                )
            })
            .collect::<Vec<_>>()
        }
    };
    let batch_rows = stored(&batch_services).await;
    assert_eq!(batch_rows, stored(&row_services).await);
    assert!(batch_rows.iter().any(|row| row.3.is_some()));
    assert!(batch_rows.iter().any(|row| row.3.is_none()));

    let _ = std::fs::remove_file(batch_db);
    let _ = std::fs::remove_file(row_db);
}

#[tokio::test]
async fn release_decision_batch_failure_keeps_per_row_outcomes() {
    assert_decision_batch_matches_per_row("scryer_decision_batch_fail", Some("Emberfall.S01.720p"))
        .await;
}

#[tokio::test]
async fn scope_coordinates_by_status_match_the_full_state_read() {
    let (services, db) = temp_services("scryer_scope_coordinates_by_status").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    TitleRepository::create(&catalog, make_test_title("title-emberfall", None))
        .await
        .expect("title should insert");

    // State rows of every status, some for a title no longer in the catalog.
    let mut conn = services.pool().acquire().await.expect("connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("waive foreign keys");
    let statuses = ["wanted", "paused", "grabbed", "completed"];
    for n in 0..48_usize {
        sqlx::query(
            "INSERT INTO wanted_items
                (id, title_id, episode_id, collection_id, series_movie_link_id, media_type,
                 status, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, 'episode', ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(format!("wanted-{n:02}"))
        // A scope with no episode and no collection is the title's own, and
        // a title has one of those.
        .bind(if n % 3 == 2 {
            format!("title-whole-{n}")
        } else if n.is_multiple_of(5) {
            "title-not-in-catalog".to_string()
        } else {
            "title-emberfall".to_string()
        })
        .bind(n.is_multiple_of(3).then(|| format!("episode-{n}")))
        .bind((n % 3 == 1).then(|| format!("collection-{n}")))
        .bind((n % 7 == 2).then(|| format!("link-{n}")))
        .bind(statuses[n % statuses.len()])
        .execute(&mut *conn)
        .await
        .expect("state row should insert");
    }
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .expect("restore foreign keys");
    drop(conn);

    for wanted in [
        vec![
            AcquisitionScopeStatus::Paused,
            AcquisitionScopeStatus::Grabbed,
        ],
        vec![AcquisitionScopeStatus::Grabbed],
        vec![AcquisitionScopeStatus::Wanted],
        Vec::new(),
    ] {
        let mut full = workflow
            .list_acquisition_scope_states(scryer_application::AcquisitionScopeStatesQuery {
                statuses: wanted
                    .iter()
                    .map(|status| status.as_str().to_string())
                    .collect(),
                limit: i64::MAX,
                ..Default::default()
            })
            .await
            .expect("full state read")
            .into_iter()
            .filter(|state| wanted.contains(&state.status))
            .map(|state| {
                (
                    state.title_id,
                    state.episode_id,
                    state.collection_id,
                    state.series_movie_link_id,
                )
            })
            .collect::<Vec<_>>();
        let mut narrow = workflow
            .list_acquisition_scope_coordinates_for_statuses(&wanted)
            .await
            .expect("coordinate read")
            .into_iter()
            .map(|scope| {
                (
                    scope.title_id,
                    scope.episode_id,
                    scope.collection_id,
                    scope.series_movie_link_id,
                )
            })
            .collect::<Vec<_>>();
        full.sort();
        narrow.sort();
        assert_eq!(narrow, full, "{wanted:?}");
        if wanted.len() == 2 {
            assert_eq!(narrow.len(), 24);
        }
    }

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn scope_reads_find_the_oldest_rows_of_a_title_with_many_scopes() {
    use scryer_application::AcquisitionScopeKey;

    let (services, db) = temp_services("scryer_scope_read_by_key").await;
    let (catalog, workflow, _index_dir) = super::search_stores(&services).await;
    TitleRepository::create(&catalog, make_test_title("title-cinderwick", None))
        .await
        .expect("title should insert");

    // More episode rows than one list page, all newer than the collection and
    // link rows, so a newest-first page of the title's rows never reaches them.
    // Every episode row carries the collection id, as episode scopes do.
    let mut conn = services.pool().acquire().await.expect("connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("waive foreign keys");
    sqlx::query("BEGIN")
        .execute(&mut *conn)
        .await
        .expect("begin");
    for n in 0..520_usize {
        sqlx::query(
            "INSERT INTO wanted_items
                (id, title_id, episode_id, collection_id, media_type, status, created_at,
                 updated_at)
             VALUES (?, 'title-cinderwick', ?, 'collection-cinderwick', 'episode', 'wanted',
                     '2026-01-01T00:00:00Z', ?)",
        )
        .bind(format!("wanted-episode-{n:03}"))
        .bind(format!("episode-{n:03}"))
        .bind(format!("2026-03-01T00:{:02}:{:02}Z", n / 60, n % 60))
        .execute(&mut *conn)
        .await
        .expect("episode row should insert");
    }
    for (id, collection_id, link_id, media_type) in [
        (
            "wanted-collection",
            Some("collection-cinderwick"),
            None,
            "episode",
        ),
        ("wanted-link", None, Some("link-cinderwick"), "series_movie"),
    ] {
        sqlx::query(
            "INSERT INTO wanted_items
                (id, title_id, episode_id, collection_id, series_movie_link_id, media_type,
                 status, created_at, updated_at)
             VALUES (?, 'title-cinderwick', NULL, ?, ?, ?, 'wanted',
                     '2020-01-01T00:00:00Z', '2020-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(collection_id)
        .bind(link_id)
        .bind(media_type)
        .execute(&mut *conn)
        .await
        .expect("scope row should insert");
    }
    sqlx::query("COMMIT")
        .execute(&mut *conn)
        .await
        .expect("commit");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *conn)
        .await
        .expect("restore foreign keys");
    drop(conn);

    // A title-mismatch decision on the link row, so the joined projection has
    // something to carry.
    workflow
        .insert_release_decision(&scryer_application::ReleaseDecision {
            id: "decision-link".to_string(),
            wanted_item_id: "wanted-link".to_string(),
            title_id: "title-cinderwick".to_string(),
            release_title: "Cinderwick.Special.1080p".to_string(),
            release_url: None,
            release_size_bytes: Some(1_000),
            decision_code: "title_mismatch".to_string(),
            candidate_score: 5,
            current_score: None,
            score_delta: None,
            explanation_json: None,
            created_at: "2026-04-20T00:00:00Z".to_string(),
        })
        .await
        .expect("decision should insert");

    let collection = workflow
        .get_acquisition_scope_state_for_scope(
            "title-cinderwick",
            AcquisitionScopeKey::Collection("collection-cinderwick"),
        )
        .await
        .expect("collection read")
        .expect("the collection row is found past the episode rows");
    assert_eq!(collection.id, "wanted-collection");
    assert_eq!(
        collection.episode_id, None,
        "an episode row sharing the collection id is not the collection's row"
    );

    let link = workflow
        .get_acquisition_scope_state_for_scope(
            "title-cinderwick",
            AcquisitionScopeKey::SeriesMovieLink("link-cinderwick"),
        )
        .await
        .expect("link read")
        .expect("the link row is found past the episode rows");
    assert_eq!(link.id, "wanted-link");
    assert_eq!(
        link.latest_release_decision
            .as_ref()
            .map(|decision| decision.id.as_str()),
        Some("decision-link")
    );
    assert!(link.mismatch_recovery_eligible);

    // The scope read returns the same projection as the full-row reads.
    for state in [&collection, &link] {
        let by_id = workflow
            .get_acquisition_scope_state_by_id(&state.id)
            .await
            .expect("by-id read")
            .expect("row exists");
        assert_eq!(format!("{state:?}"), format!("{by_id:?}"));
    }

    // A collection with only episode rows has no collection row of its own.
    sqlx::query("DELETE FROM wanted_items WHERE id = 'wanted-collection'")
        .execute(services.pool())
        .await
        .expect("drop the collection row");
    assert!(
        workflow
            .get_acquisition_scope_state_for_scope(
                "title-cinderwick",
                AcquisitionScopeKey::Collection("collection-cinderwick"),
            )
            .await
            .expect("collection read")
            .is_none(),
        "episode rows never answer for their collection"
    );

    // Another title's key finds nothing.
    assert!(
        workflow
            .get_acquisition_scope_state_for_scope(
                "title-elsewhere",
                AcquisitionScopeKey::SeriesMovieLink("link-cinderwick"),
            )
            .await
            .expect("link read")
            .is_none()
    );

    let _ = std::fs::remove_file(db);
}
