use super::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CompletedLookupRegistry {
    ids: HashMap<String, scryer_domain::download_identity::DownloadId>,
    failing_item_ids: HashSet<String>,
    /// Registry transactions this fake was asked to run. The poller's memo is
    /// only doing its job while this stops growing.
    resolutions: Arc<AtomicUsize>,
}

impl CompletedLookupRegistry {
    fn new(ids: HashMap<String, scryer_domain::download_identity::DownloadId>) -> Self {
        Self {
            ids,
            failing_item_ids: HashSet::new(),
            resolutions: Arc::new(AtomicUsize::new(0)),
        }
    }
}

#[async_trait]
impl crate::DownloadRegistryRepository for CompletedLookupRegistry {
    async fn resolve_observation(
        &self,
        observation: &crate::ObservedClientJob,
    ) -> AppResult<crate::ObservationResolution> {
        self.resolutions.fetch_add(1, Ordering::SeqCst);
        if self.failing_item_ids.contains(&observation.locator.item_id) {
            return Err(AppError::Repository(
                "injected completed lookup registry failure".to_string(),
            ));
        }
        let download_id = self
            .ids
            .get(&observation.locator.item_id)
            .copied()
            .ok_or_else(|| AppError::Repository("missing completed lookup registry id".into()))?;
        Ok(crate::ObservationResolution::Resolved {
            download_id,
            newly_foreign: false,
            attached: false,
        })
    }

    async fn load_download(
        &self,
        _: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<crate::DownloadRecord>> {
        Ok(None)
    }

    async fn load_binding(
        &self,
        _: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<crate::DownloadClientBindingRecord>> {
        Ok(None)
    }

    async fn find_active_binding_by_locator(
        &self,
        _: &crate::ClientJobLocator,
    ) -> AppResult<Option<crate::DownloadClientBindingRecord>> {
        Ok(None)
    }

    async fn end_binding(&self, _: &scryer_domain::download_identity::DownloadId) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Clone, Default)]
struct DownloadIdentityResolverWarningRecorder {
    warnings: Arc<AtomicUsize>,
}

impl tracing::Subscriber for DownloadIdentityResolverWarningRecorder {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        metadata.target() == "download_identity_resolver"
            && *metadata.level() == tracing::Level::WARN
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        if event.metadata().target() == "download_identity_resolver"
            && *event.metadata().level() == tracing::Level::WARN
        {
            self.warnings.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn enter(&self, _: &tracing::span::Id) {}

    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
fn completed_download_lookup_keeps_same_native_id_from_different_clients() {
    let first = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", Some("movie"));
    let mut second =
        build_completed_download("Paper.Lantern.2012.1080p", "/downloads/b", Some("movie"));
    second.client_id = "client-2".to_string();

    let lookup =
        index_completed_downloads(vec![first, second], CompletedDownloadLookupCoverage::Recent);

    assert_eq!(lookup.by_source.len(), 2);
    assert!(
        lookup
            .by_source
            .contains_key(&completed_download_lookup_key(
                Some("client-1"),
                "nzbget",
                "dl-1"
            ))
    );
    assert!(
        lookup
            .by_source
            .contains_key(&completed_download_lookup_key(
                Some("client-2"),
                "nzbget",
                "dl-1"
            ))
    );
}

#[tokio::test]
async fn check_with_lookup_remaps_remote_completed_download_paths_before_readiness_checks() {
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let local_root = std::env::temp_dir().join(format!("scryer-remote-path-map-{}", Id::new().0));
    let local_download_dir = local_root.join("Paper.Lantern.2012.1080p");
    std::fs::create_dir_all(&local_download_dir).expect("create mapped download directory");

    let remote_completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        "/downloads/Paper.Lantern.2012.1080p",
        Some("movie"),
    );
    let lookup = index_completed_downloads(
        vec![remote_completed],
        CompletedDownloadLookupCoverage::Recent,
    );
    let download_client = Arc::new(TestDownloadClient::default());
    let app = build_app_with_download_client_and_configs(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        download_client,
        Arc::new(TestDownloadClientConfigRepo {
            configs: vec![DownloadClientConfig {
                id: "client-1".to_string(),
                name: "qBittorrent".to_string(),
                client_type: "qbittorrent".to_string(),
                config_json: serde_json::json!({
                    "remote_path_mappings": format!("/downloads => {}", local_root.display())
                })
                .to_string(),
                is_enabled: true,
                status: scryer_domain::DownloadClientStatus::Healthy,
                last_error: None,
                last_seen_at: None,
                client_priority: 0,
                created_at: Utc::now(),
                updated_at: Utc::now(),
                proxy_config_id: None,
            }],
        }),
    );
    let mut td = build_tracked_download(&title.id, "movie", "Paper.Lantern.2012.1080p");

    check_with_lookup(&app, &mut td, Some(&lookup)).await;

    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert!(td.status_messages.is_empty());

    std::fs::remove_dir_all(&local_root).expect("remove mapped download directory");
}

#[tokio::test]
async fn check_requires_canonical_completion_evidence_for_title_parse_observation() {
    let title = build_title("title-1", "Paper Lantern", MediaFacet::Movie);
    let completed_dir = tempfile::tempdir().expect("create completed directory");
    let mut completed = build_completed_download(
        "downloader display label",
        completed_dir.path().to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.release_name = Some("unrecognized-completed-release".to_string());
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);
    let app = build_app(vec![title.clone()], vec![], vec![], vec![]);
    let mut td = build_tracked_download(&title.id, "movie", "Paper.Lantern.2012.1080p");
    td.match_type = TitleMatchType::TitleParse;
    td.client_item.is_scryer_origin = false;

    check_with_lookup(&app, &mut td, Some(&lookup)).await;

    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert!(td.status_messages.iter().any(|message| {
        message
            .text
            .contains("completed release name no longer proves")
    }));
}

#[tokio::test]
async fn check_with_lookup_matches_qbit_torrent_hash_download_id() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let release_title = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb";
    let info_hash = "5b4ba671c3729e34718de86e3372be2ecb527b15";
    let accepted_identity = crate::download_identity::accepted_download_submission_identity(
        crate::download_identity::AcceptedDownloadIdentityInput {
            initial_download_id: Some("scryer-download:test-qbit"),
            source_kind: Some(crate::DownloadSourceKind::TorrentFile),
            source_hint: Some("http://torrent-indexer/download/paperman.torrent"),
            info_hash_hint: None,
            client_type: Some("qbittorrent"),
            client_item_id: Some(info_hash),
            accepted_info_hash: Some(info_hash),
        },
    );
    assert_eq!(accepted_identity.download_id.as_deref(), Some(info_hash));

    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    submission_repo
        .record_submission_with_identity(
            DownloadSubmission {
    download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: title.facet.as_str().to_string(),
                download_client_id: Some("client-1".to_string()),
                download_client_type: "qbittorrent".to_string(),
                download_client_item_id: info_hash.to_string(),
                source_hint: Some("http://torrent-indexer/download/paperman.torrent".to_string()),
                source_provider_id: None,
                source_provider_name: None,
                source_kind: Some(crate::DownloadSourceKind::TorrentFile),
                source_title: Some(release_title.to_string()),
                info_hash: None,
                release_size_bytes: None,
                request_signature: Some(
                    "torrent_file|http://torrent-indexer/download/paperman.torrent|Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb"
                        .to_string(),
                ),
                scope: crate::SubmissionScope::Title,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
            accepted_identity,
            None,
        )
        .await
        .expect("record submission");

    let completed_dir = std::env::temp_dir().join(format!("scryer-qbit-completed-{}", Id::new().0));
    std::fs::create_dir_all(&completed_dir).expect("create completed dir");
    let mut completed = build_completed_download(
        "qBit display label",
        completed_dir.to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.release_name = Some("downloader-provided-name".to_string());
    completed.client_type = "qbittorrent".to_string();
    completed.client_id = "client-1".to_string();
    completed.download_client_item_id = info_hash.to_string();
    completed.download_id = Some(info_hash.to_string());
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);

    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo,
    );
    let mut td = build_tracked_download(&title.id, "movie", release_title);
    td.id = format!("download:{info_hash}");
    td.client_type = "qbittorrent".to_string();
    td.client_id = "client-1".to_string();
    td.client_item.client_id = "client-1".to_string();
    td.client_item.client_name = "qBittorrent".to_string();
    td.client_item.client_type = "qbittorrent".to_string();
    td.client_item.download_client_item_id = info_hash.to_string();
    td.client_item.download_id = Some(info_hash.to_string());

    check_with_lookup(&app, &mut td, Some(&lookup)).await;

    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert!(td.status_messages.is_empty());
    let evidence = crate::import_workflow::resolve_release_evidence_for_completed_download(
        &app,
        td.completed_source.as_ref().expect("completed source"),
        None,
    )
    .await
    .expect("resolve persisted qBit submission evidence");
    assert_eq!(evidence.release_title(None).as_deref(), Some(release_title));

    std::fs::remove_dir_all(&completed_dir).expect("remove completed dir");
}

// Weaver reports the grab's download id on its torrents, not the torrent's
// hash, so the import finds the grab, and the indexer's release title, by
// that id rather than falling back to the torrent's own name.
#[tokio::test]
async fn check_with_lookup_matches_weaver_torrent_by_round_trip_download_id() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let release_title = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb {Tags:A=en,S=en}";
    let torrent_name = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb";
    let info_hash = "5b4ba671c3729e34718de86e3372be2ecb527b15";
    let download_id = "scryer-download:test-weaver";
    let item_id = "91";
    let accepted_identity = crate::download_identity::accepted_download_submission_identity(
        crate::download_identity::AcceptedDownloadIdentityInput {
            initial_download_id: Some(download_id),
            source_kind: Some(crate::DownloadSourceKind::TorrentFile),
            source_hint: Some("http://torrent-indexer/download/paperman.torrent"),
            info_hash_hint: None,
            client_type: Some("weaver"),
            client_item_id: Some(item_id),
            accepted_info_hash: Some(info_hash),
        },
    );
    assert_eq!(accepted_identity.download_id.as_deref(), Some(download_id));

    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    submission_repo
        .record_submission_with_identity(
            DownloadSubmission {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: title.facet.as_str().to_string(),
                download_client_id: Some("client-1".to_string()),
                download_client_type: "weaver".to_string(),
                download_client_item_id: item_id.to_string(),
                source_hint: Some("http://torrent-indexer/download/paperman.torrent".to_string()),
                source_provider_id: None,
                source_provider_name: None,
                source_kind: Some(crate::DownloadSourceKind::TorrentFile),
                source_title: Some(release_title.to_string()),
                info_hash: Some(info_hash.to_string()),
                release_size_bytes: None,
                request_signature: None,
                scope: crate::SubmissionScope::Title,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
            accepted_identity,
            None,
        )
        .await
        .expect("record submission");

    let completed_dir =
        std::env::temp_dir().join(format!("scryer-weaver-completed-{}", Id::new().0));
    std::fs::create_dir_all(&completed_dir).expect("create completed dir");
    let mut completed = build_completed_download(
        torrent_name,
        completed_dir.to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.release_name = Some(torrent_name.to_string());
    completed.client_type = "weaver".to_string();
    completed.client_id = "client-1".to_string();
    completed.download_client_item_id = item_id.to_string();
    completed.download_id = Some(download_id.to_string());
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);

    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo,
    );
    let mut td = build_tracked_download(&title.id, "movie", release_title);
    td.id = format!("download:{download_id}");
    td.client_type = "weaver".to_string();
    td.client_id = "client-1".to_string();
    td.client_item.client_id = "client-1".to_string();
    td.client_item.client_name = "Weaver".to_string();
    td.client_item.client_type = "weaver".to_string();
    td.client_item.download_client_item_id = item_id.to_string();
    td.client_item.download_id = Some(download_id.to_string());

    check_with_lookup(&app, &mut td, Some(&lookup)).await;

    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    let evidence = crate::import_workflow::resolve_release_evidence_for_completed_download(
        &app,
        td.completed_source.as_ref().expect("completed source"),
        None,
    )
    .await
    .expect("resolve persisted Weaver submission evidence");
    assert_eq!(evidence.release_title(None).as_deref(), Some(release_title));

    std::fs::remove_dir_all(&completed_dir).expect("remove completed dir");
}

const IN_FLIGHT_RELEASE_TITLE: &str = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb {Tags:A=en,S=en}";
const IN_FLIGHT_TORRENT_NAME: &str = "Paperman.2012.720p.WEB-DL.AV1.AAC2.0-NTb";
const IN_FLIGHT_INFO_HASH: &str = "5b4ba671c3729e34718de86e3372be2ecb527b15";

// The release title an import of a finished Weaver torrent resolves, when its
// grab was recorded under `stored_download_id` with `recorded_hash`, and
// Weaver reports the grab's download id as every Weaver row does.
async fn weaver_in_flight_release_title(
    stored_download_id: &str,
    recorded_hash: Option<&str>,
) -> Option<String> {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let item_id = "92";
    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    submission_repo
        .record_submission_with_identity(
            DownloadSubmission {
                download_id: scryer_domain::download_identity::DownloadId::new(),
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: title.facet.as_str().to_string(),
                download_client_id: Some("client-1".to_string()),
                download_client_type: "weaver".to_string(),
                download_client_item_id: item_id.to_string(),
                source_hint: Some("http://torrent-indexer/download/paperman.torrent".to_string()),
                source_provider_id: None,
                source_provider_name: None,
                source_kind: Some(crate::DownloadSourceKind::TorrentFile),
                source_title: Some(IN_FLIGHT_RELEASE_TITLE.to_string()),
                info_hash: recorded_hash.map(str::to_string),
                release_size_bytes: None,
                request_signature: None,
                scope: crate::SubmissionScope::Title,
                release_listing_json: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
            crate::DownloadSubmissionIdentity {
                download_id: Some(stored_download_id.to_string()),
            },
            None,
        )
        .await
        .expect("record submission");

    let mut completed = build_completed_download(IN_FLIGHT_TORRENT_NAME, "/downloads", None);
    completed.release_name = Some(IN_FLIGHT_TORRENT_NAME.to_string());
    completed.client_type = "weaver".to_string();
    completed.client_id = "client-1".to_string();
    completed.download_client_item_id = item_id.to_string();
    completed.download_id = Some("scryer-download:in-flight".to_string());

    let app = build_app_with_download_client_configs_and_submissions(
        vec![title],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo,
    );
    crate::import_workflow::resolve_release_evidence_for_completed_download(&app, &completed, None)
        .await
        .expect("resolve release evidence")
        .release_title(None)
}

// A Weaver torrent grabbed before the download id became its identity was
// recorded under its hash. It is found by its client job, so the import
// keeps the indexer's release title.
#[tokio::test]
async fn an_in_flight_weaver_torrent_recorded_under_its_hash_keeps_its_release_title() {
    assert_eq!(
        weaver_in_flight_release_title(IN_FLIGHT_INFO_HASH, Some(IN_FLIGHT_INFO_HASH))
            .await
            .as_deref(),
        Some(IN_FLIGHT_RELEASE_TITLE)
    );
}

// A grab for the same client job whose identity is not the hash it recorded
// is not that kind of grab, and a reported id that misses it does not take it.
#[tokio::test]
async fn a_weaver_grab_not_recorded_under_its_hash_is_not_taken_by_its_client_job() {
    for (stored, recorded) in [
        ("scryer-download:other", Some(IN_FLIGHT_INFO_HASH)),
        (IN_FLIGHT_INFO_HASH, None),
        (
            IN_FLIGHT_INFO_HASH,
            Some("0123456789abcdef0123456789abcdef01234567"),
        ),
    ] {
        assert_ne!(
            weaver_in_flight_release_title(stored, recorded)
                .await
                .as_deref(),
            Some(IN_FLIGHT_RELEASE_TITLE),
            "{stored} / {recorded:?}"
        );
    }
}

fn assert_lookup_matches_tracked_download(
    lookup: &CompletedDownloadLookup,
    td: &TrackedDownload,
    expected: bool,
) {
    assert_eq!(
        find_completed_download_in_lookup(lookup, td).is_some(),
        expected
    );
    assert_eq!(lookup.matches_tracked_download(td), expected);
}

#[test]
fn lookup_identity_download_id_miss_falls_back_to_exact_source_without_completed_identity() {
    let mut completed = build_completed_download(
        "Paperman.2012.720p.WEB-DL",
        "/downloads/Paperman.2012.720p.WEB-DL",
        Some("movie"),
    );
    completed.download_id = None;
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);
    let mut td = build_tracked_download("title-1", "movie", "Paperman.2012.720p.WEB-DL");
    td.client_item.download_id = Some("scryer-download:managed".to_string());

    assert_lookup_matches_tracked_download(&lookup, &td, true);
}

#[test]
fn lookup_identity_download_id_miss_falls_back_to_exact_source_with_matching_identity() {
    let download_id = "scryer-download:managed";
    let mut completed = build_completed_download(
        "Paperman.2012.720p.WEB-DL",
        "/downloads/Paperman.2012.720p.WEB-DL",
        Some("movie"),
    );
    completed.download_id = Some(download_id.to_string());
    let mut lookup = CompletedDownloadLookup::empty_recent();
    lookup.by_source.insert(
        completed_download_lookup_key(Some("client-1"), "nzbget", "dl-1"),
        completed,
    );
    let mut td = build_tracked_download("title-1", "movie", "Paperman.2012.720p.WEB-DL");
    td.client_item.download_id = Some(download_id.to_string());

    assert_lookup_matches_tracked_download(&lookup, &td, true);
}

#[test]
fn lookup_identity_download_id_miss_rejects_exact_source_with_conflicting_identity() {
    let mut completed = build_completed_download(
        "Paperman.2012.720p.WEB-DL",
        "/downloads/Paperman.2012.720p.WEB-DL",
        Some("movie"),
    );
    completed.download_id = Some("scryer-download:other".to_string());
    let mut lookup = CompletedDownloadLookup::empty_recent();
    lookup.by_source.insert(
        completed_download_lookup_key(Some("client-1"), "nzbget", "dl-1"),
        completed,
    );
    let mut td = build_tracked_download("title-1", "movie", "Paperman.2012.720p.WEB-DL");
    td.client_item.download_id = Some("scryer-download:managed".to_string());

    assert_lookup_matches_tracked_download(&lookup, &td, false);
}

#[test]
fn lookup_identity_download_id_conflict_suppresses_exact_source_fallback() {
    let download_id = "scryer-download:managed";
    let mut first =
        build_completed_download("First.Release.2026", "/downloads/first", Some("movie"));
    first.download_id = Some(download_id.to_string());
    first.download_client_item_id = "other-1".to_string();
    let mut second =
        build_completed_download("Second.Release.2026", "/downloads/second", Some("movie"));
    second.download_id = Some(download_id.to_string());
    second.download_client_item_id = "other-2".to_string();
    let mut source = build_completed_download(
        "Paperman.2012.720p.WEB-DL",
        "/downloads/Paperman.2012.720p.WEB-DL",
        Some("movie"),
    );
    source.download_id = None;
    let lookup = index_completed_downloads(
        vec![first, second, source],
        CompletedDownloadLookupCoverage::Recent,
    );
    let mut td = build_tracked_download("title-1", "movie", "Paperman.2012.720p.WEB-DL");
    td.client_item.download_id = Some(download_id.to_string());

    assert_lookup_matches_tracked_download(&lookup, &td, false);
}

#[test]
fn lookup_identity_matches_exact_source_with_mixed_case_client_type() {
    let mut completed = build_completed_download(
        "Paperman.2012.720p.WEB-DL",
        "/downloads/Paperman.2012.720p.WEB-DL",
        Some("movie"),
    );
    completed.client_type = "WeAvEr".to_string();
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);
    let mut td = build_tracked_download("title-1", "movie", "Paperman.2012.720p.WEB-DL");
    td.client_type = "weaver".to_string();
    td.client_item.client_type = "weaver".to_string();

    assert_lookup_matches_tracked_download(&lookup, &td, true);
}

#[tokio::test]
async fn check_with_lookup_retries_scryer_origin_when_completed_history_is_missing() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let download_id = "cc025b54883bbdc61258e9d5627b3bd1613241b2";
    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo.clone(),
    );
    let lookup = index_completed_downloads(vec![], CompletedDownloadLookupCoverage::Recent);
    let mut td = build_tracked_download(&title.id, "movie", "Paperman.2012.720p.WEB-DL");
    td.id = format!("download:client-1:qbittorrent:{download_id}");
    td.client_type = "qbittorrent".to_string();
    td.client_item.client_type = "qbittorrent".to_string();
    td.client_item.client_name = "qBittorrent".to_string();
    td.client_item.download_client_item_id = "2".to_string();
    td.client_item.download_id = Some(download_id.to_string());
    td.client_item.is_scryer_origin = true;
    td.match_type = TitleMatchType::Submission;

    check_with_lookup(&app, &mut td, Some(&lookup)).await;

    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(
        td.status_messages
            .iter()
            .any(|message| message.text.contains("waiting for client history"))
    );
    assert!(
        submission_repo
            .identity_tracked_states
            .lock()
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn check_with_recent_lookup_retries_local_identity_miss_without_manual_block() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let download_id = "10010";
    let identity = DownloadSubmissionIdentity {
        download_id: Some(download_id.to_string()),
    };
    let source_identity = ClientJobLocator::new(Some("client-1"), "nzbget", "dl-1");
    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo.clone(),
    );
    let mut td = build_tracked_download(&title.id, "movie", "Paperman.2012.720p.WEB-DL");
    td.id = format!("download:{download_id}");
    td.client_item.download_id = Some(download_id.to_string());

    check_with_lookup(
        &app,
        &mut td,
        Some(&CompletedDownloadLookup::empty_recent()),
    )
    .await;

    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(
        td.status_messages
            .iter()
            .any(|message| message.text.contains("waiting for client history"))
    );
    let recorded_state = submission_repo
        .get_identity_tracked_state(&identity, Some(&source_identity))
        .await
        .expect("identity state lookup");
    assert!(recorded_state.is_none());
}

#[tokio::test]
async fn check_with_lookup_uses_durable_terminal_state_before_redispatch() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let download_id = "scryer-download:terminal";
    let identity = DownloadSubmissionIdentity {
        download_id: Some(download_id.to_string()),
    };
    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    submission_repo
        .record_identity_tracked_state(
            &identity,
            Some(&ClientJobLocator::new(Some("client-1"), "nzbget", "dl-1")),
            TrackedDownloadState::Imported.as_str(),
            None,
            None,
        )
        .await
        .expect("record identity state");

    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo,
    );
    let mut td = build_tracked_download(&title.id, "movie", "Paperman.2012.720p.WEB-DL");
    td.id = format!("download:{download_id}");
    td.client_item.download_id = Some(download_id.to_string());

    check_with_lookup(
        &app,
        &mut td,
        Some(&CompletedDownloadLookup::empty_recent()),
    )
    .await;

    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(td.status, TrackedDownloadStatus::Ok);
    assert!(td.status_messages.is_empty());
}

#[tokio::test]
async fn check_with_lookup_does_not_apply_client_local_terminal_state_from_other_client() {
    let title = build_title("title-1", "Paperman", MediaFacet::Movie);
    let download_id = "10010";
    let identity = DownloadSubmissionIdentity {
        download_id: Some(download_id.to_string()),
    };
    let other_client_source = ClientJobLocator::new(Some("client-2"), "nzbget", "dl-1");
    let current_client_source = ClientJobLocator::new(Some("client-1"), "nzbget", "dl-1");
    let submission_repo = Arc::new(TestDownloadSubmissionRepo::default());
    submission_repo
        .record_identity_tracked_state(
            &identity,
            Some(&other_client_source),
            TrackedDownloadState::Imported.as_str(),
            None,
            None,
        )
        .await
        .expect("record other client identity state");

    let app = build_app_with_download_client_configs_and_submissions(
        vec![title.clone()],
        vec![],
        vec![],
        vec![],
        Arc::new(TestDownloadClient::default()),
        Arc::new(NullDownloadClientConfigRepository),
        submission_repo.clone(),
    );
    let mut td = build_tracked_download(&title.id, "movie", "Paperman.2012.720p.WEB-DL");
    td.id = format!("download:{download_id}");
    td.client_item.download_id = Some(download_id.to_string());

    check_with_lookup(&app, &mut td, Some(&CompletedDownloadLookup::empty_full())).await;

    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    let current_client_state = submission_repo
        .get_identity_tracked_state(&identity, Some(&current_client_source))
        .await
        .expect("current client state lookup");
    let other_client_state = submission_repo
        .get_identity_tracked_state(&identity, Some(&other_client_source))
        .await
        .expect("other client state lookup");
    assert_eq!(
        current_client_state.as_deref(),
        Some(TrackedDownloadState::ImportBlocked.as_str())
    );
    assert_eq!(
        other_client_state.as_deref(),
        Some(TrackedDownloadState::Imported.as_str())
    );
}

#[tokio::test]
async fn load_completed_download_lookup_for_items_fetches_client_history_once_per_cycle() {
    let completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        std::env::temp_dir().to_string_lossy().as_ref(),
        Some("movie"),
    );
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed.clone()])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let first = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    let mut second = build_tracked_download("title-2", "movie", "Paper.Lantern.2012.1080p.REPACK");
    second.client_item.download_client_item_id = "dl-2".to_string();
    second.client_item.title_id = Some("title-2".to_string());

    let lookup = load_completed_download_lookup_for_items(
        &app,
        &[first.client_item.clone(), second.client_item.clone()],
        100,
    )
    .await
    .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    assert_eq!(
        download_client
            .completed_download_calls
            .load(Ordering::SeqCst),
        0
    );
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        1
    );
}

#[tokio::test]
async fn load_completed_download_lookup_for_items_scopes_to_completed_item_clients() {
    let mut completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        std::env::temp_dir().to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.client_id = "qbit-client".to_string();
    completed.client_type = "qbittorrent".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut qbit = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    qbit.client_item.client_id = "qbit-client".to_string();
    qbit.client_item.client_type = "qbittorrent".to_string();
    let mut nzbget = build_tracked_download("title-2", "movie", "Other.Release.2012.1080p");
    nzbget.client_item.client_id = "nzbget-client".to_string();
    nzbget.client_item.client_type = "nzbget".to_string();
    nzbget.client_item.state = DownloadQueueState::Downloading;

    let lookup = load_completed_download_lookup_for_items(
        &app,
        &[qbit.client_item.clone(), nzbget.client_item.clone()],
        100,
    )
    .await
    .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    let calls = download_client.scoped_recent_completed_calls.lock().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, vec!["qbit-client".to_string()]);
    assert!(calls[0].1.is_empty());
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        1
    );
}

#[tokio::test]
async fn load_completed_download_lookup_for_items_scopes_import_pending_items() {
    let mut completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        std::env::temp_dir().to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.client_id = "qbit-client".to_string();
    completed.client_type = "qbittorrent".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut qbit = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    qbit.client_item.client_id = "qbit-client".to_string();
    qbit.client_item.client_type = "qbittorrent".to_string();
    qbit.client_item.state = DownloadQueueState::ImportPending;

    let lookup = load_completed_download_lookup_for_items(&app, &[qbit.client_item.clone()], 100)
        .await
        .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    let calls = download_client.scoped_recent_completed_calls.lock().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, vec!["qbit-client".to_string()]);
    assert!(calls[0].1.is_empty());
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        1
    );
}

#[tokio::test]
async fn load_completed_download_lookup_for_items_uses_exact_id_when_client_id_is_present() {
    let mut completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        std::env::temp_dir().to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.client_id = "default".to_string();
    completed.client_type = "qbittorrent".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut qbit = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    qbit.client_item.client_id = "default".to_string();
    qbit.client_item.client_type = "qbittorrent".to_string();
    qbit.client_item.state = DownloadQueueState::ImportPending;

    let lookup = load_completed_download_lookup_for_items(&app, &[qbit.client_item.clone()], 100)
        .await
        .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    let calls = download_client.scoped_recent_completed_calls.lock().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, vec!["default".to_string()]);
    assert!(calls[0].1.is_empty());
}

#[tokio::test]
async fn load_completed_download_lookup_for_items_uses_type_scope_for_idless_items() {
    let mut completed = build_completed_download(
        "Paper.Lantern.2012.1080p",
        std::env::temp_dir().to_string_lossy().as_ref(),
        Some("movie"),
    );
    completed.client_id = String::new();
    completed.client_type = "qbittorrent".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut qbit = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    qbit.client_item.client_id = String::new();
    qbit.client_item.client_type = "qbittorrent".to_string();
    qbit.client_item.state = DownloadQueueState::ImportPending;

    let lookup = load_completed_download_lookup_for_items(&app, &[qbit.client_item.clone()], 100)
        .await
        .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    let calls = download_client.scoped_recent_completed_calls.lock().await;
    assert_eq!(calls.len(), 1);
    assert!(calls[0].0.is_empty());
    assert_eq!(calls[0].1, vec!["qbittorrent".to_string()]);
}

#[tokio::test]
async fn completed_lookup_indexes_token_locator_and_legacy_identity_observations_by_one_canonical_id()
 {
    let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
    let registry = Arc::new(CompletedLookupRegistry {
        ids: HashMap::from([
            ("token-observation".to_string(), canonical_download_id),
            ("locator-observation".to_string(), canonical_download_id),
            ("legacy-observation".to_string(), canonical_download_id),
        ]),
        failing_item_ids: HashSet::new(),
        resolutions: Arc::new(AtomicUsize::new(0)),
    });
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));

    let mut token = build_completed_download("Token", "/downloads/token", Some("movie"));
    token.download_client_item_id = "token-observation".to_string();
    token.download_id = Some(canonical_download_id.to_wire());
    let mut locator = build_completed_download("Locator", "/downloads/locator", Some("movie"));
    locator.download_client_item_id = "locator-observation".to_string();
    locator.download_id = None;
    let mut legacy = build_completed_download("Legacy", "/downloads/legacy", Some("movie"));
    legacy.download_client_item_id = "legacy-observation".to_string();
    legacy.download_id = Some("legacy-client-identity".to_string());
    let completed_downloads = vec![token, locator, legacy];

    let resolutions = resolve_completed_download_observations(&app, &completed_downloads).await;
    assert_eq!(
        resolutions,
        vec![
            crate::download_identity::ObservedClientJobResolution::Resolved(canonical_download_id,),
            crate::download_identity::ObservedClientJobResolution::Resolved(canonical_download_id,),
            crate::download_identity::ObservedClientJobResolution::Resolved(canonical_download_id,),
        ]
    );
    let canonical_download_ids = resolutions
        .into_iter()
        .map(|resolution| match resolution {
            crate::download_identity::ObservedClientJobResolution::Resolved(download_id) => {
                Some(download_id)
            }
            crate::download_identity::ObservedClientJobResolution::Conflict
            | crate::download_identity::ObservedClientJobResolution::Unavailable
            | crate::download_identity::ObservedClientJobResolution::BindingAlreadyEnded => {
                panic!("canonical observations should resolve")
            }
        })
        .collect();
    let lookup = index_completed_downloads_with_canonical_download_ids(
        completed_downloads,
        canonical_download_ids,
        CompletedDownloadLookupCoverage::Recent,
    );
    assert_eq!(lookup.by_canonical.len(), 1);

    for observation_shape in ["token", "locator", "legacy"] {
        let mut td = build_tracked_download("title-1", "movie", observation_shape);
        td.download_id = canonical_download_id;
        td.client_item.download_client_item_id = format!("tracked-{observation_shape}");

        let found = find_completed_download_in_lookup(&lookup, &td)
            .expect("canonical lookup should resolve the completed download");
        assert_eq!(found.download_client_item_id, "legacy-observation");
    }
}

#[test]
fn completed_lookup_without_canonical_id_uses_the_legacy_route() {
    let completed = build_completed_download("Legacy", "/downloads/legacy", Some("movie"));
    let lookup =
        index_completed_downloads(vec![completed], CompletedDownloadLookupCoverage::Recent);
    let mut td = build_tracked_download("title-1", "movie", "Legacy");
    td.download_id =
        scryer_domain::download_identity::DownloadId::parse("00000000-0000-0000-0000-000000000000")
            .expect("legacy fallback id");

    assert_lookup_matches_tracked_download(&lookup, &td, true);
}

#[tokio::test]
async fn completed_lookup_registry_failure_keeps_that_item_available_to_legacy_matching() {
    let registry = Arc::new(CompletedLookupRegistry {
        ids: HashMap::new(),
        failing_item_ids: HashSet::from(["failed-observation".to_string()]),
        resolutions: Arc::new(AtomicUsize::new(0)),
    });
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));
    let mut completed = build_completed_download("Legacy", "/downloads/legacy", Some("movie"));
    completed.download_client_item_id = "failed-observation".to_string();
    let resolutions = resolve_completed_download_observations(&app, &[completed.clone()]).await;
    assert_eq!(
        resolutions,
        vec![crate::download_identity::ObservedClientJobResolution::Unavailable]
    );
    let canonical_download_ids = resolutions
        .into_iter()
        .map(|resolution| match resolution {
            crate::download_identity::ObservedClientJobResolution::Unavailable => None,
            crate::download_identity::ObservedClientJobResolution::Resolved(_)
            | crate::download_identity::ObservedClientJobResolution::Conflict
            | crate::download_identity::ObservedClientJobResolution::BindingAlreadyEnded => {
                panic!("registry failure should remain unavailable")
            }
        })
        .collect();
    let lookup = index_completed_downloads_with_canonical_download_ids(
        vec![completed],
        canonical_download_ids,
        CompletedDownloadLookupCoverage::Recent,
    );
    let mut td = build_tracked_download("title-1", "movie", "Legacy");
    td.download_id =
        scryer_domain::download_identity::DownloadId::parse("00000000-0000-0000-0000-000000000000")
            .expect("legacy fallback id");
    td.client_item.download_client_item_id = "failed-observation".to_string();

    assert_lookup_matches_tracked_download(&lookup, &td, true);
}

#[test]
fn completed_lookup_divergence_uses_legacy_result_and_warns() {
    let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
    let legacy = build_completed_download("Legacy", "/downloads/legacy", Some("movie"));
    let mut canonical =
        build_completed_download("Canonical", "/downloads/canonical", Some("movie"));
    canonical.download_client_item_id = "canonical-observation".to_string();
    let mut lookup =
        index_completed_downloads(vec![legacy], CompletedDownloadLookupCoverage::Recent);
    lookup.by_canonical.insert(canonical_download_id, canonical);
    let mut td = build_tracked_download("title-1", "movie", "Legacy");
    td.download_id = canonical_download_id;

    let recorder = DownloadIdentityResolverWarningRecorder::default();
    let warnings = recorder.warnings.clone();
    let found = tracing::subscriber::with_default(recorder, || {
        find_completed_download_in_lookup(&lookup, &td)
            .expect("the legacy result should be selected")
    });

    assert_eq!(found.download_client_item_id, "dl-1");
    assert_eq!(warnings.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn completed_observation_resolution_is_reused_on_an_unchanged_second_tick() {
    let mut completed = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    completed.download_client_item_id = "memo-observation".to_string();
    completed.completed_at = Some(Utc::now());
    let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
    let registry = Arc::new(CompletedLookupRegistry::new(HashMap::from([(
        "memo-observation".to_string(),
        canonical_download_id,
    )])));
    let resolutions_run = registry.resolutions.clone();
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));
    let mut cache = CompletedDownloadResolutionCache::default();

    let first = resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone()],
        Some(&mut cache),
    )
    .await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 1);
    assert_eq!(cache.len(), 1);

    let second = resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone()],
        Some(&mut cache),
    )
    .await;

    assert_eq!(first, second);
    // The row is unchanged and the registry has not moved, so the second tick
    // runs no registry transaction at all.
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 1);

    // A registry change (a binding created, attached or ended) retires the memo.
    app.runtime
        .acquisition
        .invalidate_download_registry_observations();
    let third =
        resolve_completed_download_observations_with_cache(&app, &[completed], Some(&mut cache))
            .await;
    assert_eq!(first, third);
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn completed_observation_memo_re_resolves_entries_past_the_age_backstop() {
    let mut completed = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    completed.download_client_item_id = "memo-observation".to_string();
    completed.completed_at = Some(Utc::now());
    let registry = Arc::new(CompletedLookupRegistry::new(HashMap::from([(
        "memo-observation".to_string(),
        scryer_domain::download_identity::DownloadId::new(),
    )])));
    let resolutions_run = registry.resolutions.clone();
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));
    let mut cache = CompletedDownloadResolutionCache::default();

    let first = resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone()],
        Some(&mut cache),
    )
    .await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 1);

    // Bindings are also created and retired inside the workflow stores' own
    // transactions. The generation covers the call sites we know about; the age
    // backstop covers any writer we did not, so no entry is trusted forever
    // even though the registry generation never moved.
    cache.age_entries_for_test(std::time::Duration::from_secs(601));
    let second = resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone()],
        Some(&mut cache),
    )
    .await;

    assert_eq!(first, second);
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
    assert_eq!(cache.len(), 1);

    // The refreshed entry is young again, so the next tick is served from the memo.
    resolve_completed_download_observations_with_cache(&app, &[completed], Some(&mut cache)).await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn completed_observation_memo_re_resolves_changed_and_dropped_rows() {
    let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
    let mut completed = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    completed.download_client_item_id = "memo-observation".to_string();
    completed.completed_at = Some(Utc::now());
    let mut other = completed.clone();
    other.download_client_item_id = "other-observation".to_string();
    let registry = Arc::new(CompletedLookupRegistry::new(HashMap::from([
        ("memo-observation".to_string(), canonical_download_id),
        ("other-observation".to_string(), canonical_download_id),
    ])));
    let resolutions_run = registry.resolutions.clone();
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));
    let mut cache = CompletedDownloadResolutionCache::default();

    resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone(), other],
        Some(&mut cache),
    )
    .await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
    assert_eq!(cache.len(), 2);

    // A row the client no longer reports leaves the memo with it.
    resolve_completed_download_observations_with_cache(
        &app,
        &[completed.clone()],
        Some(&mut cache),
    )
    .await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
    assert_eq!(cache.len(), 1);

    // A row whose completion moved is a different sighting and is resolved again.
    completed.completed_at = Some(Utc::now() + chrono::Duration::seconds(30));
    resolve_completed_download_observations_with_cache(&app, &[completed], Some(&mut cache)).await;
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 3);
    assert_eq!(cache.len(), 1);
}

#[tokio::test]
async fn completed_observation_memo_retries_unavailable_resolutions() {
    let mut completed = build_completed_download("Legacy", "/downloads/legacy", None);
    completed.download_client_item_id = "failed-observation".to_string();
    let registry = Arc::new(CompletedLookupRegistry {
        ids: HashMap::new(),
        failing_item_ids: HashSet::from(["failed-observation".to_string()]),
        resolutions: Arc::new(AtomicUsize::new(0)),
    });
    let resolutions_run = registry.resolutions.clone();
    let app = build_app(vec![], vec![], vec![], vec![])
        .with_test_overrides(|services| services.with_download_registry(registry));
    let mut cache = CompletedDownloadResolutionCache::default();

    for _ in 0..2 {
        let resolutions = resolve_completed_download_observations_with_cache(
            &app,
            &[completed.clone()],
            Some(&mut cache),
        )
        .await;
        assert_eq!(
            resolutions,
            vec![crate::download_identity::ObservedClientJobResolution::Unavailable]
        );
    }

    // A read failure is never memoized; the next tick asks again.
    assert_eq!(resolutions_run.load(Ordering::SeqCst), 2);
    assert_eq!(cache.len(), 0);
}

#[tokio::test]
async fn completed_lookup_reuses_the_rows_the_snapshot_read_already_returned() {
    let mut completed = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    completed.client_id = "sab-client".to_string();
    completed.client_type = "sabnzbd".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed.clone()])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut tracked = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    tracked.client_item.client_id = "sab-client".to_string();
    tracked.client_item.client_type = "sabnzbd".to_string();
    let prefetched = crate::ports::PrefetchedCompletedDownloads {
        rows: vec![completed],
        client_ids: HashSet::from(["sab-client".to_string()]),
    };

    let lookup = load_completed_download_lookup_for_items_excluding_client_types(
        &app,
        &[tracked.client_item.clone()],
        100,
        &[],
        CompletedDownloadLookupCycle {
            resolutions: None,
            prefetched: Some(&prefetched),
        },
    )
    .await
    .expect("completed lookup should load");

    assert_eq!(lookup.by_source.len(), 1);
    // The snapshot read already produced these rows, so the tick issues no
    // second history request.
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        0
    );
}

/// The snapshot holds up to `limit` rows for each covered client, so trimming
/// the merged rows to `limit` would drop a quiet client's completions whenever
/// a busier one had newer timestamps — while coverage still claimed the whole
/// scope, so no fallback read would make up for it.
#[tokio::test]
async fn completed_lookup_applies_the_snapshot_limit_per_client() {
    const LIMIT: usize = 3;

    let newest = Utc::now();
    let mut rows = Vec::new();
    for index in 0..LIMIT {
        let mut row = build_completed_download(
            &format!("Paper.Lantern.2012.1080p.PART{index}"),
            "/downloads/a",
            None,
        );
        row.client_id = "sab-client".to_string();
        row.client_type = "sabnzbd".to_string();
        row.download_client_item_id = format!("sab-job-{index}");
        row.completed_at = Some(newest - chrono::Duration::seconds(index as i64));
        rows.push(row);
    }
    // Older than every one of the busy client's rows, and therefore the first
    // casualty of a merged truncation.
    let mut quiet = build_completed_download("Harbor.Pals.S01E01.1080p", "/downloads/b", None);
    quiet.client_id = "nzbget-client".to_string();
    quiet.client_type = "nzbget".to_string();
    quiet.download_client_item_id = "nzbget-job-1".to_string();
    quiet.completed_at = Some(newest - chrono::Duration::hours(1));
    rows.push(quiet);

    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(Vec::new())),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut busy = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p.PART0");
    // The lookup keys on the tracked download's own client fields, so they
    // have to agree with the queue item's.
    busy.client_id = "sab-client".to_string();
    busy.client_type = "sabnzbd".to_string();
    busy.client_item.client_id = "sab-client".to_string();
    busy.client_item.client_type = "sabnzbd".to_string();
    busy.client_item.download_client_item_id = "sab-job-0".to_string();
    let mut tracked_quiet = build_tracked_download("title-2", "series", "Harbor.Pals.S01E01.1080p");
    tracked_quiet.client_id = "nzbget-client".to_string();
    tracked_quiet.client_type = "nzbget".to_string();
    tracked_quiet.client_item.client_id = "nzbget-client".to_string();
    tracked_quiet.client_item.client_type = "nzbget".to_string();
    tracked_quiet.client_item.download_client_item_id = "nzbget-job-1".to_string();

    let prefetched = crate::ports::PrefetchedCompletedDownloads {
        rows,
        client_ids: HashSet::from(["sab-client".to_string(), "nzbget-client".to_string()]),
    };

    let lookup = load_completed_download_lookup_for_items_excluding_client_types(
        &app,
        &[busy.client_item.clone(), tracked_quiet.client_item.clone()],
        LIMIT,
        &[],
        CompletedDownloadLookupCycle {
            resolutions: None,
            prefetched: Some(&prefetched),
        },
    )
    .await
    .expect("completed lookup should load");

    assert!(
        lookup.matches_tracked_download(&tracked_quiet),
        "the quiet client's completion was truncated away by the busy client's rows"
    );
    assert!(lookup.matches_tracked_download(&busy));
    // Coverage was full, so nothing re-read the history to paper over the loss.
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        0
    );
}

#[tokio::test]
async fn completed_lookup_falls_back_when_the_snapshot_rows_miss_a_client() {
    let mut completed = build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    completed.client_id = "nzbget-client".to_string();
    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());
    let mut tracked = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    tracked.client_item.client_id = "nzbget-client".to_string();
    tracked.client_item.client_type = "nzbget".to_string();
    // The prefetch covers a different client, so it proves nothing about this
    // one and the read happens as before.
    let prefetched = crate::ports::PrefetchedCompletedDownloads {
        rows: Vec::new(),
        client_ids: HashSet::from(["sab-client".to_string()]),
    };

    load_completed_download_lookup_for_items_excluding_client_types(
        &app,
        &[tracked.client_item.clone()],
        100,
        &[],
        CompletedDownloadLookupCycle {
            resolutions: None,
            prefetched: Some(&prefetched),
        },
    )
    .await
    .expect("completed lookup should load");

    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        1
    );
}

#[tokio::test]
async fn completed_lookup_reads_only_the_clients_the_snapshot_did_not_cover() {
    let mut prefetched_row =
        build_completed_download("Paper.Lantern.2012.1080p", "/downloads/a", None);
    prefetched_row.client_id = "sab-client".to_string();
    prefetched_row.client_type = "sabnzbd".to_string();
    prefetched_row.download_client_item_id = "sab-job-1".to_string();
    prefetched_row.completed_at = Some(Utc::now());

    let mut read_row = build_completed_download("Tin.Whistle.2019.1080p", "/downloads/b", None);
    read_row.client_id = "nzbget-client".to_string();
    read_row.client_type = "nzbget".to_string();
    read_row.download_client_item_id = "nzbget-job-1".to_string();
    read_row.completed_at = Some(Utc::now());

    let download_client = Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![read_row])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    });
    let app =
        build_app_with_download_client(vec![], vec![], vec![], vec![], download_client.clone());

    let mut sab_tracked = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p");
    sab_tracked.client_item.client_id = "sab-client".to_string();
    sab_tracked.client_item.client_type = "sabnzbd".to_string();
    let mut nzbget_tracked = build_tracked_download("title-2", "movie", "Tin.Whistle.2019.1080p");
    nzbget_tracked.client_item.client_id = "nzbget-client".to_string();
    nzbget_tracked.client_item.client_type = "nzbget".to_string();

    // Only one of the two configured clients produced its completed rows from
    // this tick's own history read.
    let prefetched = crate::ports::PrefetchedCompletedDownloads {
        rows: vec![prefetched_row],
        client_ids: HashSet::from(["sab-client".to_string()]),
    };

    let lookup = load_completed_download_lookup_for_items_excluding_client_types(
        &app,
        &[
            sab_tracked.client_item.clone(),
            nzbget_tracked.client_item.clone(),
        ],
        100,
        &[],
        CompletedDownloadLookupCycle {
            resolutions: None,
            prefetched: Some(&prefetched),
        },
    )
    .await
    .expect("completed lookup should load");

    // Both clients' rows are in the lookup...
    assert_eq!(lookup.by_source.len(), 2);
    // ...but the covered client is never asked again; the read is scoped to
    // the uncovered one alone.
    assert_eq!(
        download_client
            .recent_completed_download_calls
            .load(Ordering::SeqCst),
        1
    );
    let calls = download_client.scoped_recent_completed_calls.lock().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, vec!["nzbget-client".to_string()]);
    assert!(calls[0].1.is_empty());
}

/// A tracked download that knows no title and no facet says nothing about
/// them: the parameters the client reported are kept as they are.
#[test]
fn a_download_without_a_facet_is_given_none() {
    let mut tracked = build_tracked_download("title-1", "series", "Lantern.Harbor.S01E01");
    let reported = vec![("*scryer_facet".to_string(), "anime".to_string())];
    let completed = |parameters: Vec<(String, String)>| CompletedDownload {
        parameters,
        ..build_completed_download("Lantern.Harbor.S01E01", "/downloads/lantern", None)
    };

    let stamped = with_tracked_metadata(&tracked, completed(reported.clone())).parameters;
    assert!(stamped.contains(&("*scryer_facet".to_string(), "series".to_string())));
    assert!(stamped.contains(&("*scryer_title_id".to_string(), "title-1".to_string())));

    tracked.title_id = None;
    tracked.facet = crate::RecordedFacet::Missing;
    assert_eq!(
        with_tracked_metadata(&tracked, completed(reported.clone())).parameters,
        reported
    );
    assert!(
        with_tracked_metadata(&tracked, completed(Vec::new()))
            .parameters
            .is_empty()
    );
}

#[tokio::test]
async fn a_folder_the_client_s_own_list_shows_shared_is_not_taken_for_one_download() {
    use scryer_domain::DownloadContent;
    let row = |item: &str, name: &str, dest_dir: &str| {
        let mut row = build_completed_download(name, dest_dir, Some("series"));
        row.download_client_item_id = item.to_string();
        row
    };
    let job = "/downloads/complete/series/renamed-by-the-client";
    let category = "/downloads/complete/series";
    let other_job = "/downloads/complete/series/Other.Show.S01E01-GRP";
    for (dest_dir, other, expected) in [
        (
            job,
            row("dl-2", "Other.Show.S01E01-GRP", other_job),
            DownloadContent::OwnUnconfirmed,
        ),
        // The same release downloaded again.
        (
            job,
            row("dl-2", "Synthetic.Show.S01E01-GRP", job),
            DownloadContent::OwnUnconfirmed,
        ),
        (
            category,
            row("dl-2", "Other.Show.S01E01-GRP", category),
            DownloadContent::Shared,
        ),
        (
            category,
            row("dl-2", "Other.Show.S01E01-GRP", other_job),
            DownloadContent::Shared,
        ),
    ] {
        let app = build_app_with_download_client(
            vec![],
            vec![],
            vec![],
            vec![],
            Arc::new(TestDownloadClient {
                content: Some(DownloadContent::OwnUnconfirmed),
                ..TestDownloadClient::default()
            }),
        );
        let lookup = CompletedDownloadLookup::from_recent_downloads(vec![
            row("dl-1", "Synthetic.Show.S01E01-GRP", dest_dir),
            other.clone(),
        ]);
        let td = build_tracked_download("title-1", "series", "Synthetic.Show.S01E01-GRP");
        let found = find_completed_download(&app, &td, Some(&lookup))
            .await
            .expect("the finished download");
        assert_eq!(found.content, expected, "{dest_dir} beside {other:?}");
    }
}
