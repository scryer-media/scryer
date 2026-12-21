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
        item_kind: Some(item_kind(kind)),
        source_file: Some(source_file.into()),
        segment_map: Some(segment_map.into()),
        duration: Some(duration.into()),
        ..Default::default()
    }
}

fn record(titles: Vec<DiscDbTitle>) -> DiscDbRecord {
    DiscDbRecord {
        tmdb_id: Some("424242".into()),
        imdb_id: Some("tt4242424".into()),
        media_kind: DiscDbMediaKind::Movie,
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
            media_kind: DiscDbMediaKind::Movie,
            titles: vec![
                DiscDbTitle {
                    name: Some("Quillon".into()),
                    ..title("MainMovie", "00800.mpls", "10,11", "2:01:05")
                },
                DiscDbTitle {
                    name: Some("Making Of".into()),
                    ..title("Extra", "00801.mpls", "20", "0:12:00")
                },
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

/// A lookup that counts its calls, answers "not known" or an outage, and
/// can be held until the test releases it.
struct CountingLookup {
    calls: std::sync::atomic::AtomicUsize,
    outage: std::sync::atomic::AtomicBool,
    gate: tokio::sync::Semaphore,
}

impl CountingLookup {
    fn new(open: bool) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            calls: Default::default(),
            outage: Default::default(),
            gate: tokio::sync::Semaphore::new(if open {
                tokio::sync::Semaphore::MAX_PERMITS
            } else {
                0
            }),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait]
impl DiscDbLookup for CountingLookup {
    async fn lookup(&self, _content_hash: &str) -> Result<Option<DiscDbRecord>, DiscDbOutage> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let _permit = self.gate.acquire().await.expect("gate open");
        if self.outage.load(std::sync::atomic::Ordering::SeqCst) {
            Err(DiscDbOutage)
        } else {
            Ok(None)
        }
    }
}

#[tokio::test(start_paused = true)]
async fn the_cache_keeps_an_answer_for_its_lifetime_and_never_an_outage() {
    let inner = CountingLookup::new(true);
    let cached = CachedDiscDbLookup::new(inner.clone());

    inner
        .outage
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(cached.lookup(HASH).await, Err(DiscDbOutage));
    inner
        .outage
        .store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        cached.lookup(HASH).await,
        Ok(None),
        "an outage is asked again"
    );
    assert_eq!(inner.calls(), 2);

    assert_eq!(cached.lookup(&HASH.to_ascii_lowercase()).await, Ok(None));
    assert_eq!(inner.calls(), 2, "the answer is reused, whatever the case");

    tokio::time::advance(ANSWER_TTL).await;
    assert_eq!(cached.lookup(HASH).await, Ok(None));
    assert_eq!(inner.calls(), 3, "an expired answer is asked again");
}

#[tokio::test]
async fn concurrent_lookups_of_one_disc_ask_once() {
    let inner = CountingLookup::new(false);
    let cached = std::sync::Arc::new(CachedDiscDbLookup::new(inner.clone()));
    let first = tokio::spawn({
        let cached = cached.clone();
        async move { cached.lookup(HASH).await }
    });
    let second = tokio::spawn({
        let cached = cached.clone();
        async move { cached.lookup(HASH).await }
    });
    // Wait until the first lookup is inside the service before releasing it.
    while inner.calls() == 0 {
        tokio::task::yield_now().await;
    }
    inner.gate.add_permits(tokio::sync::Semaphore::MAX_PERMITS);
    assert_eq!(first.await.expect("first"), Ok(None));
    assert_eq!(second.await.expect("second"), Ok(None));
    assert_eq!(inner.calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn the_cache_holds_a_bounded_number_of_answers() {
    let inner = CountingLookup::new(true);
    let cached = CachedDiscDbLookup::new(inner.clone());
    for at in 0..=ANSWER_CAPACITY {
        assert_eq!(cached.lookup(&format!("{at:032X}")).await, Ok(None));
        tokio::time::advance(Duration::from_secs(1)).await;
    }
    assert_eq!(
        cached.answers.lock().expect("answers").len(),
        ANSWER_CAPACITY
    );
    // The oldest answer went; the newest stayed.
    assert_eq!(
        cached.lookup(&format!("{ANSWER_CAPACITY:032X}")).await,
        Ok(None)
    );
    assert_eq!(inner.calls(), ANSWER_CAPACITY + 1);
    assert_eq!(cached.lookup(&format!("{:032X}", 0)).await, Ok(None));
    assert_eq!(inner.calls(), ANSWER_CAPACITY + 2);
}

// Synthetic series record: a play-all split into three episodes, a fourth
// episode on its own playlist, and an extra.
fn series_body() -> serde_json::Value {
    json!({
        "content_hash": HASH,
        "media": {
            "title": "Lanternfall",
            "type": "Series",
            "external_ids": { "tmdb": "515151", "imdb": "tt5151515" }
        },
        "titles": [
            { "source_file": "00101.mpls", "segment_map": "5", "duration": "0:24:00",
              "item": { "title": "Ember", "type": "Episode", "season": "1", "episode": "1" } },
            { "source_file": "00101.mpls(1)", "segment_map": "6", "duration": "0:24:00",
              "item": { "title": "Cinder", "type": "Episode", "season": 1, "episode": 2 } },
            { "source_file": "00101.mpls(2)", "segment_map": "7", "duration": "0:24:00",
              "item": { "title": "Ash", "type": "Episode", "season": "1", "episode": "3" } },
            { "source_file": "00102.mpls", "segment_map": "8", "duration": "0:24:00",
              "item": { "title": "Smoke", "type": "Episode", "season": "1", "episode": "4" } },
            { "source_file": "00009.m2ts", "segment_map": "9", "duration": "0:03:00",
              "item": { "title": "Promo", "type": "Featurette" } },
            { "source_file": "00010.m2ts", "segment_map": "10", "duration": "0:00:05" }
        ]
    })
}

fn episode(source_file: &str, segment_map: &str, season: u32, number: u32) -> DiscDbTitle {
    DiscDbTitle {
        season: Some(season),
        episode: Some(number),
        ..title("Episode", source_file, segment_map, "0:24:00")
    }
}

fn series(titles: Vec<DiscDbTitle>) -> DiscDbRecord {
    DiscDbRecord {
        tmdb_id: Some("515151".into()),
        imdb_id: Some("tt5151515".into()),
        media_kind: DiscDbMediaKind::Series,
        titles,
    }
}

fn disc_title(id: &str, clips: &[u32]) -> scryer_media_types::DiscTitle {
    scryer_media_types::DiscTitle {
        id: id.into(),
        segments: clips
            .iter()
            .map(|clip| scryer_media_types::DiscSegment {
                path: format!("BDMV/STREAM/{clip:05}.m2ts"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// Playlist 00101 plays clips 5, 6 and 7 and the reader lists each item as
/// a part; 00102 plays clip 8.
fn series_disc() -> scryer_media_types::DiscMetadata {
    let mut titles = vec![disc_title("00101", &[5, 6, 7])];
    for (item, clip) in [5, 6, 7].into_iter().enumerate() {
        let mut part = disc_title(&format!("00101.{}", item + 1), &[clip]);
        part.part_of = Some(scryer_media_types::DiscTitlePart {
            title_id: "00101".into(),
            item: u32::try_from(item).expect("item"),
        });
        titles.push(part);
    }
    titles.push(disc_title("00102", &[8]));
    scryer_media_types::DiscMetadata {
        disc_type: "bluray".into(),
        titles,
        ..Default::default()
    }
}

fn pairs(found: &[EpisodeSuggestion]) -> Vec<(&str, u32, u32)> {
    found
        .iter()
        .map(|each| (each.title_id.as_str(), each.season, each.episode))
        .collect()
}

#[tokio::test]
async fn a_series_record_keeps_each_titles_kind_season_episode_and_name() {
    let server = MockServer::start().await;
    mount(
        &server,
        ResponseTemplate::new(200).set_body_json(series_body()),
    )
    .await;
    let found = lookup_for(&server)
        .lookup(HASH)
        .await
        .expect("no outage")
        .expect("a record");
    assert_eq!(found.media_kind, DiscDbMediaKind::Series);
    assert_eq!(found.titles.len(), 6);
    assert_eq!(
        found.titles[1],
        DiscDbTitle {
            name: Some("Cinder".into()),
            ..episode("00101.mpls(1)", "6", 1, 2)
        }
    );
    assert_eq!(found.titles[4].item_kind, Some(DiscDbItemKind::Unknown));
    assert_eq!(found.titles[5].item_kind, None);
    assert_eq!(
        pairs(&episode_suggestions(&found, &series_disc(), Some("515151"), None).unwrap()),
        [
            ("00101.1", 1, 1),
            ("00101.2", 1, 2),
            ("00101.3", 1, 3),
            ("00102", 1, 4)
        ]
    );
}

#[test]
fn a_suggestion_carries_the_records_name_unless_two_names_disagree() {
    let named = |source: &str, clip: &str, number: u32, name: &str| DiscDbTitle {
        name: Some(name.into()),
        ..episode(source, clip, 1, number)
    };
    let found = episode_suggestions(
        &series(vec![
            named("00101.mpls(1)", "6", 2, "Cinder"),
            named("00101.mpls(1)", "6", 2, "Cinder"),
            named("00101.mpls(2)", "7", 3, "Ash"),
            named("00101.mpls(2)", "7", 3, "Soot"),
            episode("00102.mpls", "8", 1, 4),
        ]),
        &series_disc(),
        Some("515151"),
        None,
    )
    .unwrap();
    let names: Vec<_> = found
        .iter()
        .map(|each| (each.title_id.as_str(), each.name.as_deref()))
        .collect();
    assert_eq!(
        names,
        [
            ("00101.2", Some("Cinder")),
            ("00101.3", None),
            ("00102", None)
        ]
    );
}

#[test]
fn item_numbers_and_names_out_of_bounds_are_dropped() {
    for (text, expected) in [("1", Some(1)), (" 12 ", Some(12)), ("9999", Some(9999))] {
        assert_eq!(
            ResponseNumber::Text(text.into()).value(),
            expected,
            "{text}"
        );
    }
    for text in ["", "10000", "1a", "-1", "1.5"] {
        assert_eq!(ResponseNumber::Text(text.into()).value(), None, "{text}");
    }
    assert_eq!(ResponseNumber::Number(10_000).value(), None);
    assert_eq!(media_kind("Series"), DiscDbMediaKind::Series);
    assert_eq!(media_kind("Movie"), DiscDbMediaKind::Movie);
    assert_eq!(media_kind("Boxset"), DiscDbMediaKind::Unknown);
}

#[test]
fn suggestions_need_a_series_record_for_this_series() {
    let titles = vec![episode("00102.mpls", "8", 1, 4)];
    let disc = series_disc();
    let good = series(titles.clone());
    let only = [EpisodeSuggestion {
        title_id: "00102".into(),
        season: 1,
        episode: 4,
        name: None,
    }];
    assert_eq!(
        episode_suggestions(&good, &disc, Some("515151"), None).unwrap(),
        only
    );
    assert_eq!(
        episode_suggestions(&good, &disc, None, Some("TT5151515")).unwrap(),
        only
    );
    assert!(episode_suggestions(&good, &disc, Some("999"), Some("tt0000001")).is_none());
    assert!(episode_suggestions(&good, &disc, None, None).is_none());
    // A film record with the same id is not this series.
    for kind in [DiscDbMediaKind::Movie, DiscDbMediaKind::Unknown] {
        let other = DiscDbRecord {
            media_kind: kind,
            ..good.clone()
        };
        assert!(episode_suggestions(&other, &disc, Some("515151"), None).is_none());
    }
}

#[test]
fn a_record_title_lands_only_where_the_clips_confirm_it() {
    let disc = series_disc();
    let suggest = |titles: Vec<DiscDbTitle>| {
        pairs(&episode_suggestions(&series(titles), &disc, Some("515151"), None).unwrap())
            .into_iter()
            .map(|(id, season, number)| (id.to_owned(), season, number))
            .collect::<Vec<_>>()
    };
    // The split number is not a part number: clip 7 is the third part.
    assert_eq!(
        suggest(vec![episode("00101.mpls(1)", "7", 1, 3)]),
        [("00101.3".to_owned(), 1, 3)]
    );
    // The whole playlist, by its clips.
    assert_eq!(
        suggest(vec![episode("00101.mpls", "5,6,7", 1, 1)]),
        [("00101".to_owned(), 1, 1)]
    );
    for refused in [
        // Clips no member of the family plays.
        episode("00101.mpls(1)", "8", 1, 1),
        episode("00101.mpls", "5,6", 1, 1),
        // A playlist the disc does not have.
        episode("00199.mpls", "5", 1, 1),
        // Not a playlist, or a malformed source or map.
        episode("00005.m2ts", "5", 1, 1),
        episode("00101.mpls(x)", "5", 1, 1),
        episode("00101.mpls(1", "5", 1, 1),
        episode("00101.mpls", "5,", 1, 1),
        // An episode without its numbers, and a title that is not an episode.
        DiscDbTitle {
            episode: None,
            ..episode("00102.mpls", "8", 1, 4)
        },
        title("Extra", "00102.mpls", "8", "0:24:00"),
    ] {
        assert!(suggest(vec![refused.clone()]).is_empty(), "{refused:?}");
    }
}

#[test]
fn conflicting_suggestions_are_dropped_not_settled() {
    let disc = series_disc();
    let suggest = |titles: Vec<DiscDbTitle>| {
        pairs(&episode_suggestions(&series(titles), &disc, Some("515151"), None).unwrap())
            .into_iter()
            .map(|(id, season, number)| (id.to_owned(), season, number))
            .collect::<Vec<_>>()
    };
    // One episode on two disc titles: neither keeps it.
    assert_eq!(
        suggest(vec![
            episode("00101.mpls(1)", "6", 1, 2),
            episode("00102.mpls", "8", 1, 2),
            episode("00101.mpls(2)", "7", 1, 3),
        ]),
        [("00101.3".to_owned(), 1, 3)]
    );
    // One disc title given two episodes: it gets none; agreeing twice is fine.
    assert!(
        suggest(vec![
            episode("00102.mpls", "8", 1, 4),
            episode("00102.mpls", "8", 1, 5),
        ])
        .is_empty()
    );
    assert_eq!(
        suggest(vec![
            episode("00102.mpls", "8", 1, 4),
            episode("00102.mpls", "8", 1, 4),
        ]),
        [("00102".to_owned(), 1, 4)]
    );
}

#[test]
fn an_alias_of_a_disc_title_names_its_family() {
    let mut disc = series_disc();
    disc.titles[4].aliases = vec!["00300".into()];
    assert_eq!(
        pairs(
            &episode_suggestions(
                &series(vec![episode("00300.mpls", "8", 2, 1)]),
                &disc,
                Some("515151"),
                None
            )
            .unwrap()
        ),
        [("00102", 2, 1)]
    );
}
