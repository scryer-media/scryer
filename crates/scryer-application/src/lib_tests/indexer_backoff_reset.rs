use super::*;
use std::assert_matches;

#[tokio::test]
async fn editing_indexer_credentials_keeps_omitted_proxy_assignment_for_validation() {
    let mut config = synthetic_direct_nab_indexer_config("idx", "nzbgeek");
    config.config_json = Some(credentials("original"));
    config.proxy_config_id = Some("missing-assigned-proxy".into());
    let (app, admin) = bootstrap_with_search_settings_indexer_and_configs(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(BackoffRecordingIndexerClient::default()),
        vec![config],
    );
    let error = app
        .update_indexer_config(
            &admin,
            IndexerConfigUpdate {
                id: "idx".into(),
                config_json: Some(credentials("new")),
                ..Default::default()
            },
        )
        .await
        .expect_err("omission must validate through the assigned proxy");
    assert_matches!(
        &error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message == "Proxy configuration was not found.",
        "{error}"
    );
    let unchanged = app
        .get_indexer_config(&admin, "idx")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(unchanged.config_json, Some(credentials("original")));
    assert_eq!(
        unchanged.proxy_config_id.as_deref(),
        Some("missing-assigned-proxy")
    );
    let cleared = app
        .update_indexer_config(
            &admin,
            IndexerConfigUpdate {
                id: "idx".into(),
                config_json: Some(credentials("new")),
                proxy_config_id: Some(None),
                ..Default::default()
            },
        )
        .await
        .expect("an explicit proxy removal may validate a direct connection");
    assert!(cleared.proxy_config_id.is_none());
}

/// Records which indexers the search client was told to forget backoff for.
#[derive(Default)]
struct BackoffRecordingIndexerClient {
    resets: Mutex<Vec<String>>,
}

#[async_trait]
impl IndexerClient for BackoffRecordingIndexerClient {
    async fn search(
        &self,
        _query: String,
        _ids: std::collections::HashMap<String, String>,
        _category: Option<String>,
        _facet: Option<String>,
        _id_search_facet: Option<String>,
        _newznab_categories: Option<Vec<String>>,
        _indexer_routing: Option<IndexerRoutingPlan>,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _season: Option<u32>,
        _episode: Option<u32>,
        _absolute_episode: Option<u32>,
        _year: Option<i32>,
        _tagged_aliases: Vec<TaggedAlias>,
        _learning_context: Option<crate::IndexerSearchLearningContext>,
        _cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        Ok(IndexerSearchResponse {
            next_cursor: None,
            completion: crate::IndexerSearchCompletion::Complete,
            indexer_outcomes: Vec::new(),
            results: Vec::new(),
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
        })
    }

    async fn reset_indexer_backoff(&self, indexer_id: &str) {
        self.resets.lock().await.push(indexer_id.to_string());
    }
}

fn credentials(api_key: &str) -> String {
    serde_json::json!({
        "base_url": "https://example.invalid",
        "api_key": api_key
    })
    .to_string()
}

/// An indexer that failed enough to be backed off stays skipped until the
/// backoff expires. Saving it with new credentials is the operator saying
/// "try again", so the validated save clears both the persisted backoff and
/// the search client's in-memory copy. A save that changes nothing about
/// reachability leaves the backoff alone.
#[tokio::test]
async fn saving_validated_indexer_changes_clears_its_backoff() {
    let mut config = synthetic_direct_nab_indexer_config("idx", "nzbgeek");
    config.config_json = Some(credentials("stale"));
    config.disabled_until = Some(Utc::now() + chrono::Duration::hours(1));
    let client = Arc::new(BackoffRecordingIndexerClient::default());
    let (app, admin) = bootstrap_with_search_settings_indexer_and_configs(
        Arc::new(StoredSettingsRepo::default()),
        client.clone(),
        vec![config],
    );

    let renamed = app
        .update_indexer_config(
            &admin,
            IndexerConfigUpdate {
                id: "idx".to_string(),
                name: Some("Renamed".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("a rename saves without validation");
    assert!(
        renamed.disabled_until.is_some(),
        "a rename is not a reason to retry a backed-off indexer"
    );
    assert!(client.resets.lock().await.is_empty());

    let saved = app
        .update_indexer_config(
            &admin,
            IndexerConfigUpdate {
                id: "idx".to_string(),
                config_json: Some(credentials("fresh")),
                ..Default::default()
            },
        )
        .await
        .expect("new credentials validate and save");
    assert_eq!(
        saved.disabled_until, None,
        "the returned config reflects the clear"
    );
    let persisted = app
        .get_indexer_config(&admin, "idx")
        .await
        .expect("lookup")
        .expect("indexer exists");
    assert_eq!(
        persisted.disabled_until, None,
        "the persisted backoff is cleared"
    );
    assert_eq!(
        *client.resets.lock().await,
        vec!["idx".to_string()],
        "the search client forgets its in-memory backoff for that indexer"
    );
}

/// Re-enabling a disabled indexer is also a "try again", even when its
/// connection is unchanged: it validates the connection and clears the
/// backoff it was disabled with. Saving `is_enabled: true` on an indexer that
/// is already enabled with an unchanged connection stays a no-op.
#[tokio::test]
async fn re_enabling_an_unchanged_indexer_validates_and_clears_its_backoff() {
    let mut config = synthetic_direct_nab_indexer_config("idx", "nzbgeek");
    config.config_json = Some(credentials("unchanged"));
    config.is_enabled = false;
    config.disabled_until = Some(Utc::now() + chrono::Duration::hours(1));
    let client = Arc::new(BackoffRecordingIndexerClient::default());
    let (app, admin) = bootstrap_with_search_settings_indexer_and_configs(
        Arc::new(StoredSettingsRepo::default()),
        client.clone(),
        vec![config],
    );

    let enabled = app
        .update_indexer_config(
            &admin,
            IndexerConfigUpdate {
                id: "idx".to_string(),
                is_enabled: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("re-enabling validates and saves");
    assert!(enabled.is_enabled);
    assert_eq!(enabled.disabled_until, None, "the stale backoff is cleared");
    assert_eq!(*client.resets.lock().await, vec!["idx".to_string()]);

    app.update_indexer_config(
        &admin,
        IndexerConfigUpdate {
            id: "idx".to_string(),
            is_enabled: Some(true),
            ..Default::default()
        },
    )
    .await
    .expect("an unchanged enabled save succeeds");
    assert_eq!(
        *client.resets.lock().await,
        vec!["idx".to_string()],
        "an already-enabled, unchanged indexer is not revalidated"
    );
}
