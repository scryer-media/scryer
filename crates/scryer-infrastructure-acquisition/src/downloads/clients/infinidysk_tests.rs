use super::*;

use chrono::Utc;
use scryer_application::{
    BuiltinDownloadClientConnectionTester as _, DownloadClientAddRequest, DownloadSourceKind,
};
use scryer_domain::{MediaFacet, Title};
use serde_json::json;
use wiremock::matchers::{
    any, body_string_contains, header, method, path, query_param, query_param_is_missing,
};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "synthetic-infinidysk-key";
const JOB: &str = "5f0c2a8e-3b1d-4c7a-9e21-0a6b7c8d9e10";
const NEW_JOB: &str = "8b1e7d42-6c3a-4f5e-a1b2-c3d4e5f60718";
const RELEASE: &str = "Synthetic.Show.S01E01.1080p.WEB-DL-GRP";
const NZB: &[u8] = b"<?xml version=\"1.0\"?><nzb xmlns=\"http://www.newzbin.com/DTD/2003/nzb\"><file subject=\"synthetic\"></file></nzb>";

fn client(server: &MockServer) -> InfinidyskDownloadClient {
    InfinidyskDownloadClient::new(server.uri(), KEY.to_string())
}

fn title() -> Title {
    let facet = MediaFacet::Series;
    Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: "title-synthetic".to_string(),
        name: "Synthetic Show".to_string(),
        library_id: scryer_domain::default_library_id_for_facet(&facet),
        facet,
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![],
        root_folder_id: scryer_domain::root_folder_id_for_path("/data/series"),
        created_by: None,
        created_at: Utc::now(),
        year: None,
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

fn nzb_request() -> DownloadClientAddRequest {
    let mut request = DownloadClientAddRequest::from_legacy(
        &title(),
        None,
        Some(DownloadSourceKind::NzbFile),
        Some(RELEASE.to_string()),
        None,
        Some("TV".to_string()),
    );
    request.resolved_download_artifact = Some(ResolvedDownloadArtifact::Nzb {
        password_candidates: Default::default(),
        bytes: NZB.to_vec().into(),
        file_name: Some("synthetic.nzb".to_string()),
        content_type: None,
    });
    request
}

fn url_request(url: &str) -> DownloadClientAddRequest {
    DownloadClientAddRequest::from_legacy(
        &title(),
        Some(url.to_string()),
        Some(DownloadSourceKind::NzbUrl),
        Some(RELEASE.to_string()),
        None,
        Some("TV".to_string()),
    )
}

fn history_slot(id: &str, status: &str) -> Value {
    json!({
        "nzo_id": id,
        "nzb_name": format!("{RELEASE}.nzb"),
        "name": RELEASE,
        "category": "TV",
        "status": status,
        "bytes": 1_073_741_824_i64,
        "completed": Utc::now().timestamp(),
        "storage": if status == "Completed" { json!(format!("/mnt/completed-symlinks/TV/{RELEASE}")) } else { Value::Null },
        "fail_message": if status == "Failed" { "Download folder no longer exists." } else { "" },
    })
}

fn history_body(slots: Vec<Value>) -> Value {
    let count = slots.len();
    json!({"history": {"noofslots": count, "slots": slots}})
}

fn queue_body(slots: Vec<Value>, paused: bool) -> Value {
    let count = slots.len();
    json!({"queue": {"paused": paused, "noofslots": count, "slots": slots}})
}

fn empty_queue() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(queue_body(vec![], false))
}

fn form_text(request: &Request, name: &str) -> Option<String> {
    let body = String::from_utf8_lossy(&request.body);
    let marker = format!("name=\"{name}\"");
    let start = body.find(&marker)?;
    Some(body[start..].lines().next()?.to_string())
}

async fn connection_test(config: Value) -> AppResult<()> {
    crate::downloads::clients::BuiltinDownloadClientConnectionTester
        .test_connection(CLIENT_TYPE, &config.to_string(), None)
        .await
}

#[tokio::test]
async fn every_request_carries_the_key_in_the_header_and_test_reports_the_version() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api"))
        .and(query_param("mode", "version"))
        .and(query_param("output", "json"))
        .and(header(API_KEY_HEADER, KEY))
        .and(query_param_is_missing("apikey"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"status": true, "version": "4.5.1"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api"))
        .and(query_param("mode", "get_cats"))
        .and(header(API_KEY_HEADER, KEY))
        .and(query_param_is_missing("apikey"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"categories": ["*", "TV"]})))
        .expect(1)
        .mount(&server)
        .await;

    let version = client(&server).test_connection().await.expect("connected");
    assert_eq!(version, "4.5.1");
}

#[tokio::test]
async fn an_api_path_in_the_base_url_is_not_doubled() {
    let server = MockServer::start().await;
    Mock::given(path("/api"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"categories": ["*", "TV", "Movies"]})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = InfinidyskDownloadClient::new(format!("{}/api/", server.uri()), KEY.to_string());
    let categories = client
        .discover_categories("client")
        .await
        .expect("categories");
    assert_eq!(
        categories,
        Some(vec!["TV".to_string(), "Movies".to_string()])
    );
}

#[tokio::test]
async fn connection_test_without_an_api_key_is_refused_by_code() {
    let error = connection_test(json!({"host": "127.0.0.1", "port": "8080"}))
        .await
        .expect_err("no key");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::DownloadClientReason::InfinidyskApiKeyRequired.code())
    );
}

#[tokio::test]
async fn connection_test_without_a_host_is_refused_by_code() {
    let error = connection_test(json!({"api_key": KEY}))
        .await
        .expect_err("no host");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::DownloadClientReason::HostRequired.code())
    );
}

fn failure_reason(error: &AppError) -> PluginFailureReason {
    match error {
        AppError::PluginFailed { failure, .. } => failure.reason.clone(),
        other => panic!("expected a typed client failure, got {other:?}"),
    }
}

#[tokio::test]
async fn connection_test_failures_are_classified_by_status() {
    for (status, expected) in [
        (401, PluginFailureReason::AuthFailed),
        (403, PluginFailureReason::AuthFailed),
        (503, PluginFailureReason::UpstreamUnavailable),
    ] {
        let server = MockServer::start().await;
        Mock::given(query_param("mode", "version"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"status": true, "version": "4.5.1"})),
            )
            .mount(&server)
            .await;
        Mock::given(query_param("mode", "get_cats"))
            .respond_with(
                ResponseTemplate::new(status)
                    .set_body_json(json!({"status": false, "error": "synthetic"})),
            )
            .mount(&server)
            .await;
        let config = json!({"host": "127.0.0.1", "port": server.address().port().to_string(), "api_key": KEY});
        let error = connection_test(config).await.expect_err("refused");
        assert_eq!(failure_reason(&error), expected, "HTTP {status}: {error:?}");
    }
}

#[tokio::test]
async fn a_server_that_reports_no_version_is_not_infinidysk() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>not an api</html>"))
        .mount(&server)
        .await;
    let error = client(&server)
        .test_connection()
        .await
        .expect_err("not InfiniDysk");
    assert_eq!(failure_reason(&error), PluginFailureReason::Permanent);
}

#[tokio::test]
async fn an_nzb_is_uploaded_with_its_release_name_and_category() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api"))
        .and(query_param("mode", "addfile"))
        .and(query_param("nzbname", RELEASE))
        .and(query_param("cat", "TV"))
        .and(header(API_KEY_HEADER, KEY))
        .and(query_param_is_missing("apikey"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"status": true, "nzo_ids": [JOB]})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let grab = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect("accepted");
    assert_eq!(grab.job_id, JOB);
    assert_eq!(grab.client_type, CLIENT_TYPE);

    let requests = server.received_requests().await.expect("recorded");
    let upload = form_text(&requests[0], NZB_UPLOAD_FIELD).expect("the NZB is a multipart field");
    assert!(
        upload.contains(&format!("filename=\"{RELEASE}.nzb\"")),
        "{upload}"
    );
    assert!(
        String::from_utf8_lossy(&requests[0].body).contains("<nzb "),
        "the NZB bytes are uploaded"
    );
}

#[tokio::test]
async fn a_release_password_never_reaches_infinidysk() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .and(query_param("nzbname", RELEASE))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"status": true, "nzo_ids": [JOB]})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let mut request = nzb_request();
    request.source_title = Some(format!("{RELEASE}{{{{synthetic-secret}}}}"));
    request.source_password = Some("synthetic-secret".to_string());
    client(&server)
        .submit_download(&request)
        .await
        .expect("accepted");
    let requests = server.received_requests().await.expect("recorded");
    assert!(!requests[0].url.as_str().contains("synthetic-secret"));
    assert!(!String::from_utf8_lossy(&requests[0].body).contains("synthetic-secret"));
}

#[tokio::test]
async fn an_nzb_url_is_sent_in_the_form_body() {
    let server = MockServer::start().await;
    let url = "https://indexer.invalid/getnzb/synthetic?apikey=synthetic-indexer-key";
    Mock::given(method("POST"))
        .and(path("/api"))
        .and(header(API_KEY_HEADER, KEY))
        .and(query_param_is_missing("name"))
        .and(body_string_contains("mode=addurl"))
        .and(body_string_contains(format!("nzbname={RELEASE}")))
        .and(body_string_contains("cat=TV"))
        .and(body_string_contains(
            "name=https%3A%2F%2Findexer.invalid%2Fgetnzb%2Fsynthetic%3Fapikey%3Dsynthetic-indexer-key",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": true, "nzo_ids": [JOB]})))
        .expect(1)
        .mount(&server)
        .await;

    let grab = client(&server)
        .submit_download(&url_request(url))
        .await
        .expect("accepted");
    assert_eq!(grab.job_id, JOB);
}

#[tokio::test]
async fn a_submission_without_an_nzb_or_url_is_refused_by_code() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(empty_queue())
        .expect(0)
        .mount(&server)
        .await;
    let request = url_request("magnet:?xt=urn:btih:synthetic");
    let error = client(&server)
        .submit_download(&request)
        .await
        .expect_err("refused");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::DownloadClientReason::SourceRequired.code())
    );
}

#[tokio::test]
async fn an_nzb_infinidysk_refuses_is_a_rejection() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({"status": false, "error": "Invalid NZB"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let error = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect_err("rejected");
    assert!(
        matches!(error, AppError::DownloadSubmitRejected(_)),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_refused_key_on_add_is_unavailable_not_ambiguous() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;
    let error = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect_err("refused");
    assert!(
        matches!(error, AppError::DownloadSubmitUnavailable(_)),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_lost_add_answer_adopts_the_queued_job_by_name() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .respond_with(ResponseTemplate::new(502))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "queue"))
        .and(query_param("search", RELEASE))
        .respond_with(ResponseTemplate::new(200).set_body_json(queue_body(
            vec![json!({"nzo_id": JOB, "filename": RELEASE, "status": "Queued"})],
            false,
        )))
        .expect(1)
        .mount(&server)
        .await;
    let grab = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect("reconciled");
    assert_eq!(grab.job_id, JOB);
}

#[tokio::test]
async fn an_add_answer_naming_no_job_id_is_reconciled_not_accepted() {
    for reply in [
        json!({"status": true, "nzo_ids": ["SABnzbd_nzo_synthetic"]}),
        json!({"status": true, "nzo_ids": []}),
    ] {
        let server = MockServer::start().await;
        Mock::given(query_param("mode", "addfile"))
            .respond_with(ResponseTemplate::new(200).set_body_json(reply.clone()))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(query_param("mode", "queue"))
            .and(query_param("search", RELEASE))
            .respond_with(ResponseTemplate::new(200).set_body_json(queue_body(
                vec![json!({"nzo_id": JOB, "filename": RELEASE, "status": "Queued"})],
                false,
            )))
            .expect(1)
            .mount(&server)
            .await;
        let grab = client(&server)
            .submit_download(&nzb_request())
            .await
            .expect("reconciled");
        assert_eq!(grab.job_id, JOB, "{reply}");
    }

    // With nothing to adopt, the add stays ambiguous.
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"status": true, "nzo_ids": ["not-a-job"]})),
        )
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(empty_queue())
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "history"))
        .respond_with(ResponseTemplate::new(200).set_body_json(history_body(vec![])))
        .mount(&server)
        .await;
    let error = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect_err("ambiguous");
    assert!(error.is_download_submit_ambiguous(), "{error:?}");
}

#[tokio::test]
async fn a_lost_add_answer_ignores_an_older_job_with_the_same_name() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "addfile"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(empty_queue())
        .mount(&server)
        .await;
    let mut old = history_slot(JOB, "Completed");
    old["completed"] = json!(Utc::now().timestamp() - 86_400);
    Mock::given(query_param("mode", "history"))
        .and(query_param("search", RELEASE))
        .respond_with(ResponseTemplate::new(200).set_body_json(history_body(vec![old])))
        .expect(1)
        .mount(&server)
        .await;
    let error = client(&server)
        .submit_download(&nzb_request())
        .await
        .expect_err("ambiguous");
    assert!(error.is_download_submit_ambiguous(), "{error:?}");
}

#[tokio::test]
async fn history_pages_by_page_size_and_start() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(query_param("mode", "history"))
        .and(query_param("start", "20"))
        .and(query_param("pageSize", "10"))
        .and(query_param_is_missing("limit"))
        .and(query_param_is_missing("category"))
        .respond_with(ResponseTemplate::new(200).set_body_json(history_body(vec![
            history_slot(JOB, "Completed"),
            history_slot(NEW_JOB, "Failed"),
        ])))
        .expect(1)
        .mount(&server)
        .await;
    let items = client(&server)
        .list_history_page(20, 10)
        .await
        .expect("page");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].download_client_item_id, JOB);
    assert_eq!(items[0].state, DownloadQueueState::Completed);
    assert_eq!(items[0].title_name, RELEASE);
    assert_eq!(items[0].category.as_deref(), Some("TV"));
}

#[tokio::test]
async fn an_empty_history_page_request_reads_nothing() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(empty_queue())
        .expect(0)
        .mount(&server)
        .await;
    assert!(
        client(&server)
            .list_history_page(0, 0)
            .await
            .expect("empty")
            .is_empty()
    );
}

#[tokio::test]
async fn history_naming_one_job_twice_is_refused() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "history"))
        .respond_with(ResponseTemplate::new(200).set_body_json(history_body(vec![
            history_slot(JOB, "Completed"),
            history_slot(JOB, "Completed"),
        ])))
        .mount(&server)
        .await;
    assert!(client(&server).list_history_page(0, 10).await.is_err());
}

#[tokio::test]
async fn a_completed_job_hands_off_its_link_folder() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "history"))
        .and(query_param("nzo_ids", JOB))
        .and(query_param("pageSize", "1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(history_body(vec![history_slot(JOB, "Completed")])),
        )
        .expect(1)
        .mount(&server)
        .await;
    let completed = client(&server)
        .get_completed_download_for_source("client", CLIENT_TYPE, JOB)
        .await
        .expect("read")
        .expect("completed");
    assert_eq!(
        completed.dest_dir,
        format!("/mnt/completed-symlinks/TV/{RELEASE}")
    );
    assert_eq!(completed.release_name.as_deref(), Some(RELEASE));
    assert_eq!(completed.category.as_deref(), Some("TV"));
    assert_eq!(completed.download_client_item_id, JOB);
    assert_eq!(completed.client_type, CLIENT_TYPE);
    assert!(completed.completed_at.is_some());
}

#[tokio::test]
async fn a_failed_job_is_failed_with_its_reason_and_never_completed() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(empty_queue())
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "history"))
        .and(query_param("nzo_ids", JOB))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(history_body(vec![history_slot(JOB, "Failed")])),
        )
        .mount(&server)
        .await;
    let client = client(&server);
    let observation = client
        .observe_download(&ClientJobLocator::new(None, CLIENT_TYPE, JOB), 0)
        .await
        .expect("observed");
    let DownloadClientObservation::Present(item) = observation else {
        panic!("expected the job, got {observation:?}");
    };
    assert_eq!(item.state, DownloadQueueState::Failed);
    assert_eq!(
        item.attention_reason.as_deref(),
        Some("Download folder no longer exists.")
    );
    assert!(item.attention_required);
    assert!(
        client
            .get_completed_download_for_source("client", CLIENT_TYPE, JOB)
            .await
            .expect("read")
            .is_none()
    );
}

#[tokio::test]
async fn a_job_in_neither_list_is_absent() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(empty_queue())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "history"))
        .and(query_param("nzo_ids", JOB))
        .respond_with(ResponseTemplate::new(200).set_body_json(history_body(vec![])))
        .expect(1)
        .mount(&server)
        .await;
    let observation = client(&server)
        .observe_download(&ClientJobLocator::new(None, CLIENT_TYPE, JOB), 0)
        .await
        .expect("observed");
    assert!(
        matches!(observation, DownloadClientObservation::Absent),
        "{observation:?}"
    );
}

#[tokio::test]
async fn an_id_that_is_not_a_uuid_is_never_sent() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(empty_queue())
        .mount(&server)
        .await;
    Mock::given(query_param("mode", "history"))
        .respond_with(ResponseTemplate::new(400))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(query_param("name", "delete"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let client = client(&server);

    let observation = client
        .observe_download(
            &ClientJobLocator::new(None, CLIENT_TYPE, "SABnzbd_nzo_synthetic"),
            7,
        )
        .await
        .expect("observed");
    assert!(
        matches!(
            observation,
            DownloadClientObservation::Unknown {
                next_history_offset: 7,
                ..
            }
        ),
        "{observation:?}"
    );
    assert!(
        client
            .get_completed_download_for_source("client", CLIENT_TYPE, "all")
            .await
            .expect("read")
            .is_none()
    );
    // InfiniDysk reads `all` and `failed` as every job.
    for id in ["all", "failed", "ALL", ""] {
        let error = client
            .delete_queue_item(id, true, false)
            .await
            .expect_err("refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::DownloadClientReason::ItemNotFound.code())
        );
        assert!(client.pause_queue_item(id).await.is_err());
        assert!(client.resume_queue_item(id).await.is_err());
        assert!(matches!(
            client.retry_failed_job(id, "").await.expect("answered"),
            DownloadClientRetryOutcome::Refused
        ));
    }
}

#[tokio::test]
async fn removal_forgets_the_job_in_both_lists_and_never_asks_to_delete_files() {
    let server = MockServer::start().await;
    for list in ["queue", "history"] {
        Mock::given(method("GET"))
            .and(query_param("mode", list))
            .and(query_param("name", "delete"))
            .and(query_param("value", JOB))
            .and(header(API_KEY_HEADER, KEY))
            .and(query_param_is_missing("del_files"))
            .and(query_param_is_missing("del_completed_files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": true})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = client(&server);
    assert!(!client.supports_native_data_removal());
    client
        .delete_queue_item(JOB, true, true)
        .await
        .expect("removed");
}

#[tokio::test]
async fn a_refused_removal_is_reported() {
    let server = MockServer::start().await;
    Mock::given(query_param("name", "delete"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let error = client(&server)
        .delete_queue_item(JOB, false, false)
        .await
        .expect_err("refused");
    assert_eq!(failure_reason(&error), PluginFailureReason::AuthFailed);
}

#[tokio::test]
async fn pause_and_resume_name_the_job() {
    let server = MockServer::start().await;
    for action in ["pause", "resume"] {
        Mock::given(query_param("mode", "queue"))
            .and(query_param("name", action))
            .and(query_param("value", JOB))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"status": true, "nzo_ids": [JOB]})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = client(&server);
    client.pause_queue_item(JOB).await.expect("paused");
    client.resume_queue_item(JOB).await.expect("resumed");
}

#[tokio::test]
async fn a_retry_queues_a_new_job_and_refuses_a_password() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_string_contains("mode=retry"))
        .and(body_string_contains(format!("value={JOB}")))
        .and(header(API_KEY_HEADER, KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"status": true, "nzo_id": NEW_JOB, "nzo_ids": [NEW_JOB], "failed": []}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    assert!(matches!(
        client
            .retry_failed_job(JOB, "synthetic-password")
            .await
            .expect("answered"),
        DownloadClientRetryOutcome::Refused
    ));
    match client.retry_failed_job(JOB, "").await.expect("answered") {
        DownloadClientRetryOutcome::Accepted { item_id } => assert_eq!(item_id, NEW_JOB),
        other => panic!("expected a new job, got {other:?}"),
    }
}

#[tokio::test]
async fn a_retry_infinidysk_cannot_queue_is_refused() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({"status": false, "error": "nothing to retry"})),
        )
        .mount(&server)
        .await;
    assert!(matches!(
        client(&server)
            .retry_failed_job(JOB, "")
            .await
            .expect("answered"),
        DownloadClientRetryOutcome::Refused
    ));
}

#[tokio::test]
async fn the_queue_is_read_whole_and_mapped() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "queue"))
        .and(query_param_is_missing("limit"))
        .and(query_param_is_missing("category"))
        .respond_with(ResponseTemplate::new(200).set_body_json(queue_body(
            vec![
                json!({"nzo_id": JOB, "filename": RELEASE, "cat": "tv", "status": "Downloading",
                       "percentage": "42", "timeleft": "1:02:03:04", "mb": "1024", "mbleft": "512"}),
                json!({"nzo_id": NEW_JOB, "filename": "Synthetic.Movie.2020", "cat": "*", "status": "Queued",
                       "percentage": "0", "timeleft": "0:00:10", "mb": "10"}),
            ],
            true,
        )))
        .expect(1)
        .mount(&server)
        .await;
    let items = client(&server).list_queue().await.expect("queue");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].state, DownloadQueueState::Downloading);
    assert_eq!(items[0].progress_percent, 42);
    assert_eq!(
        items[0].remaining_seconds,
        Some(86_400 + 2 * 3600 + 3 * 60 + 4)
    );
    assert_eq!(items[0].size_bytes, Some(1024 * 1024 * 1024));
    // The category comes back as InfiniDysk spells it; matching ignores case.
    assert_eq!(items[0].category.as_deref(), Some("tv"));
    assert!(items[0].supports_pause && items[0].supports_resume);
    // A global pause holds jobs that have not started.
    assert_eq!(items[1].state, DownloadQueueState::Paused);
    assert_eq!(items[1].category, None);
}

#[tokio::test]
async fn a_short_queue_reply_is_an_error_not_a_partial_view() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "queue"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"queue": {"paused": false, "noofslots": 3, "slots": [{"nzo_id": JOB}]}}),
        ))
        .mount(&server)
        .await;
    assert!(client(&server).list_queue().await.is_err());
}

#[tokio::test]
async fn status_reports_the_completed_folder_roots() {
    let server = MockServer::start().await;
    Mock::given(query_param("mode", "get_config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"config": {
            "misc": {"complete_dir": "/mnt/completed-symlinks", "history_retention_option": "all"},
            "categories": [{"name": "*", "dir": ""}, {"name": "TV", "dir": "TV"}, {"name": "Movies", "dir": "Movies"}],
        }})))
        .mount(&server)
        .await;
    let status = client(&server).get_client_status().await.expect("status");
    assert_eq!(
        status.remote_output_roots,
        vec![
            "/mnt/completed-symlinks".to_string(),
            "/mnt/completed-symlinks/TV".to_string(),
            "/mnt/completed-symlinks/Movies".to_string(),
        ]
    );
    assert_eq!(status.removes_completed_downloads, Some(false));
    assert_eq!(status.is_localhost, Some(true));
}

#[test]
fn job_names_are_one_path_segment_without_nzb() {
    let mut request = nzb_request();
    request.source_title = Some("Synthetic\\Show\tS01E01.nzb".to_string());
    assert_eq!(job_name_for_request(&request), "Synthetic_Show_S01E01");
    request.source_title = Some("  ".to_string());
    assert_eq!(job_name_for_request(&request), "Synthetic Show");
}

#[test]
fn time_left_reads_days() {
    assert_eq!(time_left_seconds("0:00:10"), Some(10));
    assert_eq!(time_left_seconds("2:00:00:01"), Some(2 * 86_400 + 1));
    assert_eq!(time_left_seconds("nonsense"), None);
}
