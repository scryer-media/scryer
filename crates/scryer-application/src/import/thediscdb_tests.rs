use super::*;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The hash of one clip of one byte.
const HASH: &str = "33CDECCCCEBE80329F1FDBEE7F5874CB";

/// One registry per test: the shared one would serialize every case behind
/// one bucket and fail the losers outright.
fn lookup_for(server: &MockServer) -> TheDiscDbHttpLookup {
    TheDiscDbHttpLookup::with_rate_limits(
        reqwest::Url::parse(&server.uri()).expect("base url"),
        RateLimitRegistry::isolated(),
    )
}

async fn mount(server: &MockServer, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(format!("/api/dischash/{HASH}")))
        .respond_with(response)
        .mount(server)
        .await;
}

// Synthetic record: a film and one extra.
fn record_body() -> serde_json::Value {
    json!({
        "format": "Blu-ray",
        "content_hash": HASH,
        "media": {
            "title": "Quillon",
            "year": 2026,
            "type": "Movie",
            "external_ids": { "tmdb": "424242", "imdb": "tt4242424" }
        },
        "disc": { "slug": "disc-1", "name": "Disc 1", "index": 1 },
        "titles": [
            {
                "index": 0,
                "source_file": "00800.mpls",
                "segment_map": "10,11",
                "duration": "2:01:05",
                "size": 31_000_000_000_u64,
                "chapters": [{ "index": 1, "title": "Opening" }],
                "tracks": [],
                "item": { "title": "Quillon", "type": "MainMovie" }
            },
            {
                "index": 1,
                "source_file": "00801.mpls",
                "segment_map": "20",
                "duration": "0:12:00",
                "item": { "title": "Making Of", "type": "Extra" }
            },
            { "index": 2, "source_file": "00802.mpls" }
        ]
    })
}

fn title(kind: &str, source_file: &str, segment_map: &str, duration: &str) -> DiscDbTitle {
    DiscDbTitle {
        item_type: Some(kind.into()),
        source_file: Some(source_file.into()),
        segment_map: Some(segment_map.into()),
        duration: Some(duration.into()),
    }
}

fn record(titles: Vec<DiscDbTitle>) -> DiscDbRecord {
    DiscDbRecord {
        tmdb_id: Some("424242".into()),
        imdb_id: Some("tt4242424".into()),
        titles,
    }
}

#[test]
fn the_content_hash_matches_the_services_published_vectors() {
    let hash = |sizes: &[u64]| {
        let clips: Vec<(String, u64)> = sizes
            .iter()
            .enumerate()
            .map(|(at, size)| (format!("{at:05}.m2ts"), *size))
            .collect();
        content_hash(&clips)
    };
    assert_eq!(hash(&[]), "D41D8CD98F00B204E9800998ECF8427E");
    assert_eq!(hash(&[0]), "7DEA362B3FAC8E00956A4952A3D4F474");
    assert_eq!(hash(&[1]), HASH);
    assert_eq!(hash(&[1, 2]), "CA57733A518406F3197F92EC197B0A0A");
    assert_eq!(hash(&[2, 1]), "B3FE775066BFA282320DDE52390FED36");
}

#[test]
fn the_content_hash_orders_clips_by_name_and_skips_other_files() {
    let clips = vec![
        ("00002.m2ts".to_owned(), 1),
        ("00001.M2TS".to_owned(), 2),
        ("00001.clpi".to_owned(), 9),
        ("notes".to_owned(), 9),
    ];
    assert_eq!(content_hash(&clips), "B3FE775066BFA282320DDE52390FED36");
}

#[tokio::test]
async fn a_known_disc_answers_with_its_ids_and_titles() {
    let server = MockServer::start().await;
    mount(
        &server,
        ResponseTemplate::new(200).set_body_json(record_body()),
    )
    .await;
    let found = lookup_for(&server)
        .lookup(HASH)
        .await
        .expect("no outage")
        .expect("a record");
    assert_eq!(
        found,
        DiscDbRecord {
            tmdb_id: Some("424242".into()),
            imdb_id: Some("tt4242424".into()),
            titles: vec![
                title("MainMovie", "00800.mpls", "10,11", "2:01:05"),
                title("Extra", "00801.mpls", "20", "0:12:00"),
                DiscDbTitle {
                    source_file: Some("00802.mpls".into()),
                    ..Default::default()
                },
            ],
        }
    );
    let film = main_title(&found, Some("424242"), None).expect("the film");
    assert_eq!(film.title_id, "00800");
    assert_eq!(film.clips, [10, 11]);
    assert_eq!(film.duration_seconds, 7265.0);
}

#[tokio::test]
async fn misses_and_bad_answers_are_no_record() {
    for response in [
        ResponseTemplate::new(404),
        ResponseTemplate::new(400).set_body_json(json!("Invalid disc hash")),
        ResponseTemplate::new(302).insert_header("location", "/elsewhere"),
        ResponseTemplate::new(200).set_body_string("<html>not json</html>"),
        // A record for some other disc.
        ResponseTemplate::new(200).set_body_json(json!({
            "content_hash": "CA57733A518406F3197F92EC197B0A0A",
            "titles": []
        })),
        ResponseTemplate::new(200).set_body_json(json!({ "titles": [] })),
        ResponseTemplate::new(200).set_body_bytes(vec![b' '; BODY_CAP_BYTES + 1]),
    ] {
        let server = MockServer::start().await;
        mount(&server, response).await;
        assert_eq!(lookup_for(&server).lookup(HASH).await, Ok(None));
    }
}

#[tokio::test]
async fn a_hash_that_is_not_32_hex_digits_is_never_sent() {
    let server = MockServer::start().await;
    for hash in ["", "nothex", "33CDECCCCEBE80329F1FDBEE7F5874C", "../../etc"] {
        assert_eq!(lookup_for(&server).lookup(hash).await, Ok(None));
    }
    assert!(
        server
            .received_requests()
            .await
            .expect("recorded")
            .is_empty()
    );
}

#[tokio::test]
async fn outage_statuses_and_transport_failures_are_outages() {
    for status in [429, 500, 503] {
        let server = MockServer::start().await;
        mount(&server, ResponseTemplate::new(status)).await;
        assert_eq!(lookup_for(&server).lookup(HASH).await, Err(DiscDbOutage));
    }
    // A server that hangs up without answering.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        loop {
            let Ok((socket, _)) = listener.accept().await else {
                return;
            };
            drop(socket);
        }
    });
    let lookup = TheDiscDbHttpLookup::with_rate_limits(
        reqwest::Url::parse(&format!("http://{address}")).expect("base url"),
        RateLimitRegistry::isolated(),
    );
    assert_eq!(lookup.lookup(HASH).await, Err(DiscDbOutage));
    server.abort();
}

#[tokio::test]
async fn an_answer_slower_than_the_ceiling_is_an_outage() {
    let server = MockServer::start().await;
    mount(
        &server,
        ResponseTemplate::new(200)
            .set_body_json(record_body())
            .set_delay(REQUEST_TIMEOUT + Duration::from_secs(2)),
    )
    .await;
    assert_eq!(lookup_for(&server).lookup(HASH).await, Err(DiscDbOutage));
}

#[test]
fn the_film_is_named_only_by_a_record_for_this_movie_with_one_main_title() {
    let film = || title("MainMovie", "00800.mpls", "10,11", "2:01:05");
    let good = record(vec![film(), title("Extra", "00801.mpls", "20", "0:12:00")]);
    assert!(main_title(&good, Some("424242"), None).is_some());
    assert!(main_title(&good, Some(" 424242 "), Some("tt0000001")).is_some());
    assert!(main_title(&good, None, Some("TT4242424")).is_some());
    // Another movie's record, or a movie with no known id.
    assert!(main_title(&good, Some("999"), Some("tt0000001")).is_none());
    assert!(main_title(&good, None, None).is_none());
    assert!(main_title(&good, Some(""), None).is_none());
    let no_ids = DiscDbRecord {
        tmdb_id: None,
        imdb_id: None,
        ..good.clone()
    };
    assert!(main_title(&no_ids, Some("424242"), None).is_none());

    for titles in [
        // Two main titles, or none.
        vec![film(), title("MainMovie", "00801.mpls", "12", "2:08:00")],
        vec![title("Extra", "00801.mpls", "20", "0:12:00")],
        vec![],
        // A source that is not a playlist, or not a number.
        vec![title("MainMovie", "title_t00.mkv", "10", "2:01:05")],
        vec![title("MainMovie", "movie.mpls", "10", "2:01:05")],
        vec![title("MainMovie", "00800", "10", "2:01:05")],
        // A segment map that is not a list of clip numbers.
        vec![title("MainMovie", "00800.mpls", "", "2:01:05")],
        vec![title("MainMovie", "00800.mpls", "10,", "2:01:05")],
        vec![title("MainMovie", "00800.mpls", "10-12", "2:01:05")],
        vec![title("MainMovie", "00800.mpls", "10,x", "2:01:05")],
        // A length that is not hours, minutes and seconds.
        vec![title("MainMovie", "00800.mpls", "10", "121:05")],
        vec![title("MainMovie", "00800.mpls", "10", "2:01:05.5")],
        vec![title("MainMovie", "00800.mpls", "10", "")],
    ] {
        assert!(
            main_title(&record(titles.clone()), Some("424242"), None).is_none(),
            "{titles:?}"
        );
    }
    let missing = DiscDbTitle {
        segment_map: None,
        ..film()
    };
    assert!(main_title(&record(vec![missing]), Some("424242"), None).is_none());
}
