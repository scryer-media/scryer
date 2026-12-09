use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

const RELEASE_PATH: &str = "/repos/example/worker/releases/latest";

async fn lookup(server: &MockServer) -> WorkerReleaseLookup {
    scryer_outbound_http::install_default_rustls_provider();
    WorkerReleaseLookup::new(format!("{}{RELEASE_PATH}", server.uri()))
}

fn known(version: &str) -> LatestWorkerRelease {
    LatestWorkerRelease::Known(Version::parse(version).unwrap())
}

const OURS: WorkerProtocolRange = WorkerProtocolRange {
    current: LINK_PROTOCOL_VERSION,
    min: MIN_LINK_PROTOCOL_VERSION,
};

#[test]
fn a_worker_is_judged_against_the_newest_release() {
    let latest = known("1.4.0");
    let at = |version: &str| version_standing(Some(version), Some(OURS), &latest);
    assert_eq!(at("1.3.9"), WorkerVersionStanding::Behind);
    assert_eq!(at("1.4.0"), WorkerVersionStanding::Current);
    assert_eq!(
        at("1.5.0"),
        WorkerVersionStanding::Current,
        "ahead of the newest release"
    );
    assert_eq!(
        at("1.4.0-rc.1"),
        WorkerVersionStanding::Behind,
        "a pre-release is below its release"
    );
    assert_eq!(
        version_standing(Some("1.3.0"), Some(OURS), &LatestWorkerRelease::Unknown),
        WorkerVersionStanding::LatestUnknown
    );
    assert_eq!(
        version_standing(Some("1.3.0"), Some(OURS), &LatestWorkerRelease::NoReleases),
        WorkerVersionStanding::Current,
        "with no release published it is judged on protocol alone"
    );
    assert_eq!(
        version_standing(None, None, &latest),
        WorkerVersionStanding::NotReported
    );
}

#[test]
fn a_worker_version_is_read_as_the_link_reads_it() {
    let latest = known("1.4.0");
    for refused in [
        "v1.4.0",
        "1.4.0+build.7",
        "01.4.0",
        "1.4",
        "",
        &"1".repeat(65),
    ] {
        assert_eq!(
            version_standing(Some(refused), Some(OURS), &latest),
            WorkerVersionStanding::NotReported,
            "{refused:?} is not a version the link accepts"
        );
    }
    assert_eq!(parse_release_tag("v2.1.0"), Version::parse("2.1.0").ok());
}

#[test]
fn a_worker_protocol_range_is_judged_as_the_link_judges_it() {
    let latest = known("1.4.0");
    let with = |current: i64, min: i64| {
        version_standing(
            Some("1.5.0"),
            Some(WorkerProtocolRange { current, min }),
            &latest,
        )
    };
    assert_eq!(
        with(MIN_LINK_PROTOCOL_VERSION - 1, MIN_LINK_PROTOCOL_VERSION - 1),
        WorkerVersionStanding::Refused,
        "an old protocol is refused whatever the version"
    );
    assert_eq!(
        with(LINK_PROTOCOL_VERSION + 2, LINK_PROTOCOL_VERSION + 1),
        WorkerVersionStanding::TooNew,
        "a worker that no longer speaks Scryer's protocol is refused"
    );
    assert_eq!(
        with(LINK_PROTOCOL_VERSION + 1, MIN_LINK_PROTOCOL_VERSION),
        WorkerVersionStanding::Current,
        "a newer worker that still speaks Scryer's protocol is used"
    );
}

#[tokio::test]
async fn the_newest_release_is_read_from_its_tag_and_kept() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .and(header("accept", "application/vnd.github+json"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"tag_name": "v2.1.0"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let lookup = lookup(&server).await;
    assert_eq!(
        lookup.latest(),
        LatestWorkerRelease::Unknown,
        "nothing is fetched on read"
    );

    assert_eq!(lookup.refresh_if_stale().await.unwrap(), known("2.1.0"));
    // A fresh answer is reused, and concurrent refreshes share one lookup.
    let (first, second) = tokio::join!(lookup.refresh_if_stale(), lookup.refresh_if_stale());
    assert_eq!(first.unwrap(), known("2.1.0"));
    assert_eq!(second.unwrap(), known("2.1.0"));
    assert_eq!(lookup.latest(), known("2.1.0"));
}

#[tokio::test]
async fn a_refresh_says_whether_it_asked() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"tag_name": "v2.1.0"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let lookup = lookup(&server).await;
    let asked = lookup
        .refresh_if_older_than(FRESH_FOR)
        .await
        .expect("asked");
    assert_eq!(asked.answered, Answered::Asked);
    assert_eq!(asked.release, known("2.1.0"));
    let reused = lookup
        .refresh_if_older_than(FRESH_FOR)
        .await
        .expect("reused");
    assert_eq!(reused.answered, Answered::Kept);
    assert_eq!(reused.release, known("2.1.0"));
}

#[tokio::test]
async fn a_repository_without_releases_is_a_normal_answer() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let lookup = lookup(&server).await;
    assert_eq!(
        lookup.refresh_if_stale().await.unwrap(),
        LatestWorkerRelease::NoReleases
    );
    assert_eq!(lookup.latest(), LatestWorkerRelease::NoReleases);
}

#[tokio::test]
async fn a_failed_lookup_is_not_kept() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"tag_name": "0.3.0"})),
        )
        .mount(&server)
        .await;
    let lookup = lookup(&server).await;

    assert!(lookup.refresh_if_stale().await.is_err());
    assert_eq!(lookup.latest(), LatestWorkerRelease::Unknown);
    // The next refresh asks again instead of reusing the failure.
    assert_eq!(lookup.refresh_if_stale().await.unwrap(), known("0.3.0"));
}

#[tokio::test]
async fn a_tag_that_is_not_a_version_is_a_failure() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(RELEASE_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"tag_name": "nightly"})),
        )
        .mount(&server)
        .await;
    let lookup = lookup(&server).await;
    assert!(lookup.refresh_if_stale().await.is_err());
    assert_eq!(lookup.latest(), LatestWorkerRelease::Unknown);
}
