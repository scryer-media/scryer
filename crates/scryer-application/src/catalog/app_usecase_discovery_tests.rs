use super::*;
use crate::DownloadSourceKind;
use std::assert_matches;

// ── extract_http_status_from_message ─────────────────────────────────────────

#[test]
fn extracts_404_from_error_message() {
    assert_eq!(
        extract_http_status_from_message("request failed with status 404"),
        Some(404)
    );
}

#[test]
fn extracts_503_from_error_message() {
    assert_eq!(
        extract_http_status_from_message("HTTP status 503 Service Unavailable"),
        Some(503)
    );
}

#[test]
fn extracts_status_case_insensitive() {
    assert_eq!(
        extract_http_status_from_message("received STATUS 429 too many requests"),
        Some(429)
    );
}

#[test]
fn returns_none_when_no_status_keyword() {
    assert_eq!(extract_http_status_from_message("connection refused"), None);
}

#[test]
fn returns_none_for_empty_message() {
    assert_eq!(extract_http_status_from_message(""), None);
}

#[test]
fn returns_none_when_status_keyword_has_no_digits() {
    assert_eq!(extract_http_status_from_message("status ok"), None);
}

// ── is_4xx_or_5xx_status ─────────────────────────────────────────────────────

#[test]
fn is_4xx_true_for_client_errors() {
    for status in [400u16, 401, 403, 404, 422, 429] {
        assert!(is_4xx_or_5xx_status(status), "{status} should be 4xx/5xx");
    }
}

#[test]
fn is_5xx_true_for_server_errors() {
    for status in [500u16, 502, 503, 504] {
        assert!(is_4xx_or_5xx_status(status), "{status} should be 4xx/5xx");
    }
}

#[test]
fn is_2xx_false() {
    assert!(!is_4xx_or_5xx_status(200));
    assert!(!is_4xx_or_5xx_status(201));
    assert!(!is_4xx_or_5xx_status(204));
}

#[test]
fn is_3xx_false() {
    assert!(!is_4xx_or_5xx_status(301));
    assert!(!is_4xx_or_5xx_status(302));
}

// ── is_indexer_http_error ─────────────────────────────────────────────────────

#[test]
fn repository_error_with_status_404_is_http_error() {
    let err = AppError::Repository("indexer returned status 404 not found".to_string());
    assert!(is_indexer_http_error(&err));
}

#[test]
fn repository_error_with_status_503_is_http_error() {
    let err = AppError::Repository("upstream status 503".to_string());
    assert!(is_indexer_http_error(&err));
}

#[test]
fn repository_error_with_200_is_not_http_error() {
    let err = AppError::Repository("status 200 ok".to_string());
    assert!(!is_indexer_http_error(&err));
}

#[test]
fn non_repository_error_is_not_http_error() {
    let err = AppError::Validation("bad input".to_string());
    assert!(!is_indexer_http_error(&err));
}

#[test]
fn connection_refused_is_not_http_error() {
    let err = AppError::Repository("connection refused".to_string());
    assert!(!is_indexer_http_error(&err));
}

fn make_search_result(
    source: &str,
    title: &str,
    download_url: &str,
    source_kind: DownloadSourceKind,
) -> IndexerSearchResult {
    IndexerSearchResult {
        http: None,
        indexer_id: None,
        source: source.to_string(),
        title: title.to_string(),
        link: None,
        download_url: Some(download_url.to_string()),
        source_kind: Some(source_kind),
        size_bytes: None,
        published_at: None,
        thumbs_up: None,
        thumbs_down: None,
        indexer_languages: None,
        indexer_subtitles: None,
        indexer_grabs: None,
        password_hint: None,
        parsed_release_metadata: Some(Box::new(parse_release_metadata(title))),
        quality_profile_decision: None,
        extra: HashMap::new(),
        response_attributes: Default::default(),
        guid: None,
        info_url: None,
        provenance: None,
        candidate_token: None,
        queue_scope: None,
        coverage_scope: None,
        auto_eligible: None,
        auto_decision_code: None,
        auto_decision_summary: None,
        release_listing_json: None,
    }
}

#[test]
fn cross_indexer_release_dedup_prefers_higher_priority_source() {
    let results = vec![
        make_search_result(
            "Lower Priority",
            "Signal.Run.S01E12.720p.WEB-DL.x264-NTb",
            "https://example.test/low",
            DownloadSourceKind::NzbUrl,
        ),
        make_search_result(
            "Higher Priority",
            "Signal.Run.S01E12.720p.WEB-DL.x264-NTb",
            "https://example.test/high",
            DownloadSourceKind::NzbUrl,
        ),
    ];

    let deduped = dedupe_cross_indexer_release_results(
        results,
        &HashMap::from([
            ("Lower Priority".to_string(), 50),
            ("Higher Priority".to_string(), 10),
        ]),
        "nzb",
    );

    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0].source, "Higher Priority");
    assert_eq!(
        deduped[0].download_url.as_deref(),
        Some("https://example.test/high")
    );
}

#[test]
fn cross_indexer_release_dedup_tells_apart_indexers_that_share_a_name() {
    let listing = |indexer_id: &str, url: &str| {
        let mut result = make_search_result(
            "Synthetic Indexer",
            "Signal.Run.S01E12.720p.WEB-DL.x264-NTb",
            url,
            DownloadSourceKind::NzbUrl,
        );
        result.indexer_id = Some(indexer_id.to_string());
        result
    };

    // Two configurations with one name are two indexers: one copy survives.
    let deduped = dedupe_cross_indexer_release_results(
        vec![
            listing("indexer-a", "https://example.test/a"),
            listing("indexer-b", "https://example.test/b"),
        ],
        &HashMap::new(),
        "nzb",
    );
    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0].indexer_id.as_deref(), Some("indexer-a"));

    // Two listings from one indexer are distinct and both stay.
    let deduped = dedupe_cross_indexer_release_results(
        vec![
            listing("indexer-a", "https://example.test/a1"),
            listing("indexer-a", "https://example.test/a2"),
        ],
        &HashMap::new(),
        "nzb",
    );
    assert_eq!(deduped.len(), 2);
}

#[test]
fn cross_indexer_release_dedup_prefers_unlimited_grabs() {
    let mut limited = make_search_result(
        "Limited Source",
        "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
        "https://example.test/limited",
        DownloadSourceKind::NzbUrl,
    );
    limited
        .extra
        .insert("grab_current".into(), serde_json::json!(1));
    limited
        .extra
        .insert("grab_max".into(), serde_json::json!(100));
    let unlimited = make_search_result(
        "Unlimited Source",
        "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
        "https://example.test/unlimited",
        DownloadSourceKind::NzbUrl,
    );

    let deduped = dedupe_cross_indexer_release_results(
        vec![limited, unlimited],
        &HashMap::from([
            ("Limited Source".to_string(), 1),
            ("Unlimited Source".to_string(), 50),
        ]),
        "nzb",
    );

    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0].source, "Unlimited Source");
}

#[test]
fn cross_indexer_release_dedup_prefers_lower_grab_usage() {
    let mut higher_usage = make_search_result(
        "Higher Usage",
        "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
        "https://example.test/higher",
        DownloadSourceKind::NzbUrl,
    );
    higher_usage
        .extra
        .insert("grab_current".into(), serde_json::json!(80));
    higher_usage
        .extra
        .insert("grab_max".into(), serde_json::json!(100));
    let mut lower_usage = make_search_result(
        "Lower Usage",
        "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
        "https://example.test/lower",
        DownloadSourceKind::NzbUrl,
    );
    lower_usage
        .extra
        .insert("grab_current".into(), serde_json::json!(2));
    lower_usage
        .extra
        .insert("grab_max".into(), serde_json::json!(10));

    let deduped = dedupe_cross_indexer_release_results(
        vec![higher_usage, lower_usage],
        &HashMap::new(),
        "nzb",
    );

    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0].source, "Lower Usage");
}

const SAME_KEY_FIRST: &str = "[GRP] Synthetic Run S02E06 1080p BILI WEB-DL AAC2.0 H.264";
const SAME_KEY_SECOND: &str =
    "[GRP] Synthetic Run S02E06 The Paper Lantern 1080p CR WEB-DL AAC2.0 H.264";

fn assert_same_dedup_key(left: &str, right: &str) {
    assert_eq!(
        crate::release_dedup::build_release_dedup_key(&parse_release_metadata(left)),
        crate::release_dedup::build_release_dedup_key(&parse_release_metadata(right)),
    );
}

#[test]
fn cross_indexer_release_dedup_keeps_distinct_releases_from_one_indexer() {
    assert_same_dedup_key(SAME_KEY_FIRST, SAME_KEY_SECOND);
    let results = vec![
        make_search_result(
            "Shared Source",
            SAME_KEY_FIRST,
            "https://example.test/first",
            DownloadSourceKind::NzbUrl,
        ),
        make_search_result(
            "Shared Source",
            SAME_KEY_SECOND,
            "https://example.test/second",
            DownloadSourceKind::NzbUrl,
        ),
    ];

    let deduped = dedupe_cross_indexer_release_results(
        results,
        &HashMap::from([("Shared Source".to_string(), 10)]),
        "nzb",
    );

    let urls: Vec<_> = deduped
        .iter()
        .map(|result| result.download_url.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(
        urls,
        ["https://example.test/first", "https://example.test/second"]
    );
}

#[test]
fn cross_indexer_release_dedup_judges_one_indexers_releases_together() {
    assert_same_dedup_key(SAME_KEY_FIRST, SAME_KEY_SECOND);
    let priorities = HashMap::from([
        ("Shared Source".to_string(), 50),
        ("Other Source".to_string(), 10),
    ]);
    let unrelated = "Synthetic.Lantern.S01E01.720p.WEB-DL.x264-OTH";

    // The other indexer wins on priority, so the shared indexer's copy of the
    // release it also carries gives way. The second release, which only the
    // shared indexer has, stays.
    let deduped = dedupe_cross_indexer_release_results(
        vec![
            make_search_result(
                "Shared Source",
                SAME_KEY_FIRST,
                "https://example.test/shared-first",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Shared Source",
                unrelated,
                "https://example.test/unrelated",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Other Source",
                SAME_KEY_FIRST,
                "https://example.test/other",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Shared Source",
                SAME_KEY_SECOND,
                "https://example.test/shared-second",
                DownloadSourceKind::NzbUrl,
            ),
        ],
        &priorities,
        "nzb",
    );
    let urls: Vec<_> = deduped
        .iter()
        .map(|result| result.download_url.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(
        urls,
        [
            "https://example.test/unrelated",
            "https://example.test/other",
            "https://example.test/shared-second"
        ]
    );

    // The shared indexer wins, so both of its releases stay, in order.
    let priorities = HashMap::from([
        ("Shared Source".to_string(), 10),
        ("Other Source".to_string(), 50),
    ]);
    let deduped = dedupe_cross_indexer_release_results(
        vec![
            make_search_result(
                "Other Source",
                SAME_KEY_FIRST,
                "https://example.test/other",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Shared Source",
                SAME_KEY_FIRST,
                "https://example.test/shared-first",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Shared Source",
                SAME_KEY_SECOND,
                "https://example.test/shared-second",
                DownloadSourceKind::NzbUrl,
            ),
        ],
        &priorities,
        "nzb",
    );
    let urls: Vec<_> = deduped
        .iter()
        .map(|result| result.download_url.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(
        urls,
        [
            "https://example.test/shared-first",
            "https://example.test/shared-second"
        ]
    );
}

#[test]
fn cross_indexer_release_dedup_matches_names_differing_only_in_non_ascii_case() {
    let upper = "Synthetic.Ärende.S01E02.1080p.WEB-DL.AAC2.0.H.264-GRP";
    let lower = "Synthetic ärende S01E02 1080p WEBDL AAC2 0 H264-GRP";
    assert_same_dedup_key(upper, lower);
    let priorities = HashMap::from([
        ("Shared Source".to_string(), 50),
        ("Preferred Source".to_string(), 10),
    ]);
    let deduped = dedupe_cross_indexer_release_results(
        vec![
            make_search_result(
                "Shared Source",
                upper,
                "https://example.test/shared",
                DownloadSourceKind::NzbUrl,
            ),
            make_search_result(
                "Preferred Source",
                lower,
                "https://example.test/preferred",
                DownloadSourceKind::NzbUrl,
            ),
        ],
        &priorities,
        "nzb",
    );
    assert_eq!(
        deduped
            .into_iter()
            .map(|result| result.download_url.unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["https://example.test/preferred".to_string()]
    );
}

#[test]
fn cross_indexer_release_dedup_keeps_a_release_only_one_indexer_carries() {
    assert_same_dedup_key(SAME_KEY_FIRST, SAME_KEY_SECOND);
    let priorities = HashMap::from([
        ("Shared Source".to_string(), 50),
        ("Preferred Source".to_string(), 10),
    ]);
    let shared_first = || {
        make_search_result(
            "Shared Source",
            SAME_KEY_FIRST,
            "https://example.test/shared-first",
            DownloadSourceKind::NzbUrl,
        )
    };
    let shared_second = || {
        make_search_result(
            "Shared Source",
            SAME_KEY_SECOND,
            "https://example.test/shared-second",
            DownloadSourceKind::NzbUrl,
        )
    };
    // The preferred indexer spells the same release with dots.
    let preferred = || {
        make_search_result(
            "Preferred Source",
            "[GRP].Synthetic.Run.S02E06.1080p.BILI.WEB-DL.AAC2.0.H.264",
            "https://example.test/preferred",
            DownloadSourceKind::NzbUrl,
        )
    };
    let urls = |results: Vec<IndexerSearchResult>| {
        let mut urls = dedupe_cross_indexer_release_results(results, &priorities, "nzb")
            .into_iter()
            .map(|result| result.download_url.unwrap_or_default())
            .collect::<Vec<_>>();
        urls.sort();
        urls
    };
    let expected = [
        "https://example.test/preferred".to_string(),
        "https://example.test/shared-second".to_string(),
    ];

    assert_eq!(
        urls(vec![shared_first(), shared_second(), preferred()]),
        expected
    );
    assert_eq!(
        urls(vec![preferred(), shared_first(), shared_second()]),
        expected
    );
}

#[test]
fn only_admissible_automatic_decisions_are_reusable() {
    for decision in [
        "eligible",
        "pending_delay",
        "minimum_age",
        "download_client_unavailable",
    ] {
        let mut candidate = make_search_result(
            "Synthetic Source",
            "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
            "https://example.test/admissible",
            DownloadSourceKind::NzbUrl,
        );
        candidate.auto_decision_code = Some(decision.into());
        assert!(candidate_is_reusable(&candidate), "{decision}");
    }

    for decision in ["quality_rejected", "title_mismatch", "blocked"] {
        let mut candidate = make_search_result(
            "Synthetic Source",
            "Synthetic.Run.S01E12.720p.WEB-DL.x264-GRP",
            "https://example.test/rejected",
            DownloadSourceKind::NzbUrl,
        );
        candidate.auto_decision_code = Some(decision.into());
        assert!(!candidate_is_reusable(&candidate), "{decision}");
    }
}

#[test]
fn cross_indexer_release_dedup_prefers_profile_protocol_before_indexer_priority() {
    let results = vec![
        make_search_result(
            "Preferred Torrent",
            "Signal.Run.S01E12.720p.WEB-DL.x264-NTb",
            "https://example.test/torrent",
            DownloadSourceKind::TorrentFile,
        ),
        make_search_result(
            "Higher Priority Usenet",
            "Signal.Run.S01E12.720p.WEB-DL.x264-NTb",
            "https://example.test/usenet",
            DownloadSourceKind::NzbUrl,
        ),
    ];

    let deduped = dedupe_cross_indexer_release_results(
        results,
        &HashMap::from([
            ("Preferred Torrent".to_string(), 50),
            ("Higher Priority Usenet".to_string(), 10),
        ]),
        "torrent",
    );

    assert_eq!(deduped.len(), 1);
    assert_eq!(deduped[0].source, "Preferred Torrent");
}

#[test]
fn release_blocklist_matches_the_release_name_case_and_whitespace_insensitively() {
    // Grab paths keep the indexer's casing and failure paths lowercase, so the
    // stored key and the candidate are both normalized before comparison.
    let blocklist = TitleReleaseBlocklistSignatures {
        release_names: HashSet::from([(
            "idx-1".to_string(),
            "signal.run.s01e12.1080p.web-dl.x265-ntb".to_string(),
        )]),
        info_hashes: HashSet::new(),
    };

    assert!(is_release_blocklisted(
        Some("idx-1"),
        "Signal.Run.S01E12.1080p.WEB-DL.x265-NTb",
        None,
        &blocklist,
    ));
    assert!(is_release_blocklisted(
        Some("idx-1"),
        "  signal.run.s01e12.1080p.web-dl.x265-ntb\n",
        None,
        &blocklist,
    ));
    assert!(!is_release_blocklisted(
        Some("idx-1"),
        "Signal.Run.S01E13.1080p.WEB-DL.x265-NTb",
        None,
        &blocklist,
    ));
    assert!(!is_release_blocklisted(Some("idx-1"), "", None, &blocklist));
    assert!(!is_release_blocklisted(
        Some("idx-1"),
        "   ",
        None,
        &blocklist
    ));
    assert!(!is_release_blocklisted(
        Some("idx-1"),
        "Signal.Run.S01E12.1080p.WEB-DL.x265-NTb",
        None,
        &TitleReleaseBlocklistSignatures::default(),
    ));
}

#[test]
fn a_block_is_scoped_to_its_indexer_unless_it_names_none() {
    let name = "signal.run.s01e12.1080p.web-dl.x265-ntb";
    let scoped = TitleReleaseBlocklistSignatures {
        release_names: HashSet::from([("idx-1".to_string(), name.to_string())]),
        info_hashes: HashSet::new(),
    };
    assert!(is_release_blocklisted(Some("idx-1"), name, None, &scoped));
    // The same release from a different indexer is still grabbable.
    assert!(!is_release_blocklisted(Some("idx-2"), name, None, &scoped));

    // An empty stored indexer is the every-indexer wildcard.
    let wildcard = TitleReleaseBlocklistSignatures {
        release_names: HashSet::from([(String::new(), name.to_string())]),
        info_hashes: HashSet::new(),
    };
    assert!(is_release_blocklisted(Some("idx-2"), name, None, &wildcard));
    assert!(is_release_blocklisted(None, name, None, &wildcard));
}

#[test]
fn an_infohash_block_ignores_both_the_indexer_and_the_name() {
    let info_hash = "0123456789abcdef0123456789abcdef01234567";
    let blocklist = TitleReleaseBlocklistSignatures {
        release_names: HashSet::new(),
        info_hashes: HashSet::from([info_hash.to_string()]),
    };
    assert!(is_release_blocklisted(
        Some("idx-2"),
        "Signal.Run.S01E12.REPACK.1080p.WEB-DL.x265-NTb",
        Some(&info_hash.to_ascii_uppercase()),
        &blocklist,
    ));
    assert!(!is_release_blocklisted(
        Some("idx-2"),
        "Signal.Run.S01E12.REPACK.1080p.WEB-DL.x265-NTb",
        Some("fedcba9876543210fedcba9876543210fedcba98"),
        &blocklist,
    ));
}

#[test]
fn structured_dispatch_queries_collapse_only_the_title_into_the_episode_request() {
    let queries = vec![
        "Synthetic Atlas 035".to_string(),
        "Synthetic Atlas S02E11".to_string(),
        "Synthetic Atlas S02".to_string(),
        "Synthetic Atlas".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries, Some(2), Some(11), Some(35));

    assert_eq!(
        deduped,
        vec![
            "Synthetic Atlas 035".to_string(),
            "Synthetic Atlas S02E11".to_string(),
            "Synthetic Atlas S02".to_string(),
        ]
    );
}

#[test]
fn structured_dispatch_queries_keep_distinct_base_titles() {
    let queries = vec![
        "Synthetic Atlas S02E11".to_string(),
        "Alternate Atlas S02E11".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries.clone(), Some(2), Some(11), None);

    assert_eq!(deduped, queries);
}

#[test]
fn structured_dispatch_query_dedupe_does_not_run_for_plain_title_searches() {
    let queries = vec![
        "Synthetic Atlas 035".to_string(),
        "Synthetic Atlas S02E11".to_string(),
        "Synthetic Atlas".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries.clone(), None, None, None);

    assert_eq!(deduped, queries);
}

/// A season/episode token that names something other than what the dispatch
/// carries is a second, different ask — not a duplicate. This is how an anime
/// numbered per cour is searched for alongside its official numbering: the
/// wanted episode is official S01E53, and the same episode is community
/// S04E17.
#[test]
fn structured_dispatch_queries_keep_a_contradicting_season_episode_token() {
    let queries = vec![
        "Synthetic Atlas 053".to_string(),
        "Synthetic Atlas S01E53".to_string(),
        "Synthetic Atlas S01".to_string(),
        "Synthetic Atlas".to_string(),
        "Synthetic Atlas S04E17".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries, Some(1), Some(53), Some(53));

    // Only the plain title, sent as the S01E53 request, collapses.
    assert_eq!(
        deduped,
        vec![
            "Synthetic Atlas 053".to_string(),
            "Synthetic Atlas S01E53".to_string(),
            "Synthetic Atlas S01".to_string(),
            "Synthetic Atlas S04E17".to_string(),
        ]
    );
}

/// The same holds for the text-safe path, which keeps one query per shape:
/// two `SxxEyy` forms asking for different episodes are both kept.
#[test]
fn text_safe_dispatch_queries_keep_a_contradicting_season_episode_token() {
    let queries = vec![
        "Synthetic Atlas S01E53".to_string(),
        "Synthetic Atlas S04E17".to_string(),
    ];

    let deduped =
        dedupe_text_safe_structured_dispatch_queries(queries.clone(), Some(1), Some(53), None);

    assert_eq!(deduped, queries);
}

/// A bare `Sxx` asks for the season alone, so it is kept whether or not it
/// names the dispatch's season.
#[test]
fn structured_dispatch_queries_keep_a_contradicting_season_token() {
    let queries = vec![
        "Synthetic Atlas".to_string(),
        "Synthetic Atlas S01".to_string(),
        "Synthetic Atlas S04".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries.clone(), Some(1), Some(53), None);

    assert_eq!(deduped, queries);
}

#[test]
fn structured_dispatch_queries_keep_legitimate_numbered_titles_when_absolute_episode_differs() {
    let queries = vec![
        "Synthetic Atlas 2049".to_string(),
        "Synthetic Atlas S02E11".to_string(),
    ];

    let deduped = dedupe_structured_dispatch_queries(queries.clone(), Some(2), Some(11), Some(35));

    assert_eq!(deduped, queries);
}

fn synthetic_indexer_config(
    id: &str,
    provider_type: &str,
    is_enabled: bool,
    enable_interactive_search: bool,
    enable_auto_search: bool,
    managed_parent_config_id: Option<&str>,
) -> scryer_domain::IndexerConfig {
    scryer_domain::IndexerConfig {
        id: id.to_string(),
        name: format!("Synthetic {id}"),
        provider_type: provider_type.to_string(),
        base_url: "https://example.invalid".to_string(),
        api_key_encrypted: None,
        rate_limit_seconds: None,
        rate_limit_burst: None,
        max_queries_per_minute: None,
        max_requests_per_month: None,
        max_grabs_per_month: None,
        max_requests_per_day: None,
        max_grabs_per_day: None,
        disabled_until: None,
        is_enabled,
        enable_interactive_search,
        enable_auto_search,
        proxy_config_id: None,
        download_client_id: None,
        seeding_profile_id: None,
        managed_parent_config_id: managed_parent_config_id.map(str::to_string),
        managed_child_key: None,
        managed_metadata_json: None,
        caps_snapshot_json: None,
        last_health_status: None,
        last_error_code: None,
        last_error_message: None,
        last_error_at: None,
        config_json: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    }
}

#[test]
fn structured_query_collapse_runs_for_nab_only_search_sets() {
    let configs = vec![
        synthetic_indexer_config("direct", "nzbgeek", true, true, true, None),
        synthetic_indexer_config("proxy", "newznab", true, true, true, Some("parent")),
        synthetic_indexer_config("parent", "prowlarr", true, false, false, None),
    ];

    assert!(should_collapse_structured_nab_queries(
        &configs,
        None,
        None,
        SearchMode::Interactive,
        chrono::Utc::now(),
    ));
}

#[test]
fn structured_query_collapse_skips_when_no_configs_are_eligible() {
    assert!(!should_collapse_structured_nab_queries(
        &[],
        None,
        None,
        SearchMode::Interactive,
        chrono::Utc::now(),
    ));
}

#[test]
fn structured_query_collapse_skips_when_auto_mode_is_disabled_in_managed_metadata() {
    let mut proxy = synthetic_indexer_config("proxy", "newznab", true, true, true, Some("parent"));
    proxy.managed_metadata_json = Some(
        serde_json::json!({
            "enable_automatic_search": false
        })
        .to_string(),
    );

    assert!(!should_collapse_structured_nab_queries(
        &[proxy],
        None,
        None,
        SearchMode::Auto,
        chrono::Utc::now(),
    ));
}

#[test]
fn structured_query_collapse_skips_when_non_nab_indexers_are_eligible() {
    let configs = vec![
        synthetic_indexer_config("direct", "nzbgeek", true, true, true, None),
        synthetic_indexer_config("other", "id_only_anime_indexer", true, true, true, None),
    ];

    assert!(!should_collapse_structured_nab_queries(
        &configs,
        None,
        None,
        SearchMode::Interactive,
        chrono::Utc::now(),
    ));
}

// ── D11: the merge comparator orders tier-first ─────────────────────────────

/// One scored result, as the search lane would have produced it.
fn scored_search_result(
    title: &str,
    tier_index: Option<usize>,
    preference_score: i32,
    allowed: bool,
) -> IndexerSearchResult {
    let mut result = make_search_result(
        "indexer",
        title,
        &format!("https://example.invalid/{title}.nzb"),
        DownloadSourceKind::NzbUrl,
    );
    result.quality_profile_decision = Some(crate::QualityProfileDecision {
        release_score: preference_score,
        scoring_log: Vec::new(),
        allowed,
        block_codes: if allowed {
            Vec::new()
        } else {
            vec!["source_in_profile_blocklist".to_string()]
        },
        preference_score,
        tier_index,
        size_fit_penalty: 0,
        revision_preference: 0,
        language: crate::AudioLanguageRank::default(),
        decision_pipeline: Default::default(),
        decided_by: None,
    });
    result
}

/// **D11.** The interactive search's incremental merge re-sorts a partial
/// snapshot with `compare_release_search_results`, and the payload then
/// truncates to the requested limit — so the comparator decides which releases
/// the operator sees at all.
///
/// It ordered allowed → score. With the quality tier no longer inside the score
/// (it is a comparison step now), a 720p release scoring +300 listed above a
/// 2160p one scoring +100, and on a truncated page the 2160p release simply
/// vanished.
#[test]
fn the_merge_comparator_orders_tier_before_score() {
    let mut merged = [
        scored_search_result("Portmere.2024.720p.WEB-DL-GRP", Some(2), 300, true),
        scored_search_result("Portmere.2024.1080p.WEB-DL-GRP", Some(1), -50, true),
        scored_search_result("Portmere.2024.2160p.WEB-DL-GRP", Some(0), 100, true),
        // Blocked sorts last whatever its tier and score.
        scored_search_result(
            "Portmere.2024.2160p.BluRay.REMUX-GRP",
            Some(0),
            5_000,
            false,
        ),
        // A quality the profile does not list sorts below every listed tier.
        scored_search_result("Portmere.2024.480p.DVDRip-GRP", None, 900, true),
    ];

    merged.sort_by(compare_release_search_results);

    let order = merged
        .iter()
        .map(|result| result.title.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        order,
        vec![
            "Portmere.2024.2160p.WEB-DL-GRP",
            "Portmere.2024.1080p.WEB-DL-GRP",
            "Portmere.2024.720p.WEB-DL-GRP",
            "Portmere.2024.480p.DVDRip-GRP",
            "Portmere.2024.2160p.BluRay.REMUX-GRP",
        ]
    );
}

/// Missing scopes have no automatic revision preference (issue #323).
#[test]
fn missing_scope_merge_orders_score_before_revision() {
    let mut merged = [
        scored_search_result("Portmere.2024.1080p.WEB-DL-GRP", Some(1), 900, true),
        scored_search_result(
            "Portmere.2024.REPACK3.1080p.WEB-DL-OTHER",
            Some(1),
            100,
            true,
        ),
    ];
    merged.sort_by(compare_release_search_results);
    assert_eq!(merged[0].title, "Portmere.2024.1080p.WEB-DL-GRP");
    // Admission assigns this stable key only for a related installed release.
    merged[1]
        .quality_profile_decision
        .as_mut()
        .unwrap()
        .revision_preference = 3;
    merged.sort_by(compare_release_search_results);
    assert_eq!(merged[0].title, "Portmere.2024.REPACK3.1080p.WEB-DL-OTHER");
}

/// **D21.** Seeders rank after indexer priority, and "no information" (usenet,
/// or a torrent indexer that omits the field) ties with them rather than sorting
/// below a torrent with one seeder.
#[test]
fn seeders_rank_more_is_better_and_unknown_is_not_zero() {
    use crate::acquisition::scoring::listing_negated_seeders;

    let mut healthy = make_search_result(
        "indexer",
        "Portmere.2024.1080p.WEB-DL-GRP",
        "magnet:?xt=urn:btih:aaaa",
        DownloadSourceKind::MagnetUri,
    );
    healthy
        .extra
        .insert("seeders".to_string(), serde_json::json!(42));

    let mut dead = healthy.clone();
    dead.extra
        .insert("seeders".to_string(), serde_json::json!(0));

    let usenet = make_search_result(
        "indexer",
        "Portmere.2024.1080p.WEB-DL-GRP",
        "https://example.invalid/a.nzb",
        DownloadSourceKind::NzbUrl,
    );

    assert_eq!(listing_negated_seeders(&healthy), -42);
    assert!(listing_negated_seeders(&healthy) < listing_negated_seeders(&dead));
    assert_eq!(
        listing_negated_seeders(&usenet),
        listing_negated_seeders(&dead),
        "no seeder information must not sort below a torrent with none"
    );
}

// ── incomplete_indexer_reason ────────────────────────────────────────────────

#[test]
fn a_rate_limited_indexer_reads_as_a_cooldown_with_its_retry_time() {
    let reason = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: true,
        reason: Some(IndexerSearchIncompleteReason::RateLimited),
        retry_after: Some(std::time::Duration::from_mins(2)),
    })
    .expect("a rate limit is an incomplete outcome");

    assert_eq!(
        reason.message,
        "indexer is cooling down after a rate limit; retry after 120s"
    );
    assert!(reason_is_rate_limit(&reason));
    assert_matches!(
        reason.kind,
        IncompleteIndexerKind::RateLimited | IncompleteIndexerKind::QueryBudget
    );

    // Everything else that leaves a search incomplete is still a failure, and
    // the snapshot must not dress it up as a cooldown.
    let upstream = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: true,
        reason: Some(IndexerSearchIncompleteReason::UpstreamFailure),
        retry_after: None,
    })
    .expect("an upstream failure is an incomplete outcome");
    assert!(!reason_is_rate_limit(&upstream));
    assert!(!reason_is_rate_limit(&IncompleteIndexerReason::failed(
        "timed out".to_string()
    )));
}

#[test]
fn a_contained_indexer_reads_as_contained_with_its_retry_time() {
    let reason = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: false,
        reason: Some(IndexerSearchIncompleteReason::PageCeilingReached),
        retry_after: Some(std::time::Duration::from_hours(1)),
    })
    .expect("a contained indexer is an incomplete outcome");

    assert_eq!(
        reason.message,
        "indexer search contained at the provider's result limit; retry after 3600s"
    );
    // Containment is the provider's own limit, not a cooldown it asked for.
    assert!(!reason_is_rate_limit(&reason));
}

#[test]
fn an_indexer_over_its_query_budget_reads_as_a_wait_with_its_next_slot() {
    let reason = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: true,
        reason: Some(IndexerSearchIncompleteReason::QueryBudgetExhausted),
        retry_after: Some(std::time::Duration::from_secs(45)),
    })
    .expect("a skipped over-budget indexer is an incomplete outcome");

    assert_eq!(
        reason.message,
        "indexer is over its query budget; retry after 45s"
    );
    assert!(reason_is_rate_limit(&reason));
    assert_matches!(
        reason.kind,
        IncompleteIndexerKind::RateLimited | IncompleteIndexerKind::QueryBudget
    );
    assert_eq!(
        reason.code.and_then(crate::IndexerQueryBudgetReason::parse),
        Some(crate::IndexerQueryBudgetReason::NotSearched)
    );
    assert_eq!(reason.retry_after, Some(std::time::Duration::from_secs(45)));
    assert!(reason.is_not_searched_for_query_budget());
    assert!(!reason.is_partly_searched());
}

#[test]
fn an_indexer_its_query_budget_stopped_part_way_reads_as_searched_in_part() {
    let reason = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: false,
        reason: Some(IndexerSearchIncompleteReason::QueryBudgetPartial),
        retry_after: Some(std::time::Duration::from_secs(52)),
    })
    .expect("a partly searched indexer is an incomplete outcome");

    assert_eq!(
        reason.code.and_then(crate::IndexerQueryBudgetReason::parse),
        Some(crate::IndexerQueryBudgetReason::PartlySearched)
    );
    assert_eq!(reason.retry_after, Some(std::time::Duration::from_secs(52)));
    assert!(reason_is_rate_limit(&reason));
    assert!(reason.is_partly_searched());
    assert!(!reason.is_not_searched_for_query_budget());
}

#[test]
fn a_query_budget_skip_becomes_partial_only_for_an_indexer_another_query_reached() {
    let not_searched = || {
        incomplete_indexer_reason(IndexerSearchOutcome::Partial {
            empty: true,
            reason: Some(IndexerSearchIncompleteReason::QueryBudgetExhausted),
            retry_after: Some(std::time::Duration::from_secs(40)),
        })
        .expect("over budget")
    };
    let mut reasons = HashMap::from([
        ("idx-reached".to_string(), not_searched()),
        ("idx-unasked".to_string(), not_searched()),
    ]);
    let searched = HashSet::from(["idx-reached".to_string()]);

    settle_query_budget_reasons(&mut reasons, &searched);

    let reached = &reasons["idx-reached"];
    assert!(reached.is_partly_searched());
    assert_eq!(
        reached.retry_after,
        Some(std::time::Duration::from_secs(40))
    );
    assert!(reasons["idx-unasked"].is_not_searched_for_query_budget());
}

#[test]
fn an_indexer_reason_does_not_depend_on_which_query_finishes_first() {
    let answer = |outcome: IndexerSearchOutcome| {
        vec![IndexerQueryOutcome {
            indexer_id: "idx-a".to_string(),
            outcome,
            page: None,
        }]
    };
    let kept_back = answer(IndexerSearchOutcome::Partial {
        empty: true,
        reason: Some(IndexerSearchIncompleteReason::QueryBudgetExhausted),
        retry_after: Some(std::time::Duration::from_secs(40)),
    });
    for partial_reason in [
        IndexerSearchIncompleteReason::RateLimited,
        IndexerSearchIncompleteReason::UpstreamFailure,
        IndexerSearchIncompleteReason::FanoutBranchFailed,
        IndexerSearchIncompleteReason::MalformedContent,
    ] {
        // This query reached the indexer and returned rows, then ended short.
        let answered = answer(IndexerSearchOutcome::Partial {
            empty: false,
            reason: Some(partial_reason),
            retry_after: None,
        });
        let settle = |first: &[IndexerQueryOutcome], second: &[IndexerQueryOutcome]| {
            let mut reasons = HashMap::new();
            let mut searched = HashSet::new();
            record_query_indexer_outcomes(&mut reasons, &mut searched, first);
            record_query_indexer_outcomes(&mut reasons, &mut searched, second);
            settle_query_budget_reasons(&mut reasons, &searched);
            let reason = reasons.remove("idx-a").expect("idx-a fell short");
            (
                searched.contains("idx-a"),
                reason.kind,
                reason.code,
                reason.message,
            )
        };

        let budget_first = settle(&kept_back, &answered);
        let budget_last = settle(&answered, &kept_back);
        assert_eq!(budget_first, budget_last, "{partial_reason:?}");
        assert!(budget_first.0, "{partial_reason:?}: rows mean it was asked");
        assert_ne!(
            budget_first
                .2
                .and_then(crate::IndexerQueryBudgetReason::parse),
            Some(crate::IndexerQueryBudgetReason::NotSearched),
            "{partial_reason:?}"
        );
    }

    // One query its budget cut short and another that stopped at the
    // provider's result limit or a rate limit, both with rows: whichever
    // reason is kept, the indexer still reads as answered, in either order.
    let cut_short = answer(IndexerSearchOutcome::Partial {
        empty: false,
        reason: Some(IndexerSearchIncompleteReason::QueryBudgetPartial),
        retry_after: Some(std::time::Duration::from_secs(40)),
    });
    for stopped_reason in [
        IndexerSearchIncompleteReason::PageCeilingReached,
        IndexerSearchIncompleteReason::SaturatedPartition,
        IndexerSearchIncompleteReason::RateLimited,
    ] {
        let stopped = answer(IndexerSearchOutcome::Partial {
            empty: false,
            reason: Some(stopped_reason),
            retry_after: None,
        });
        let settle = |first: &[IndexerQueryOutcome], second: &[IndexerQueryOutcome]| {
            let mut reasons = HashMap::new();
            let mut searched = HashSet::new();
            record_query_indexer_outcomes(&mut reasons, &mut searched, first);
            record_query_indexer_outcomes(&mut reasons, &mut searched, second);
            settle_query_budget_reasons(&mut reasons, &searched);
            let reason = reasons.remove("idx-a").expect("idx-a fell short");
            (
                searched.contains("idx-a"),
                reason.answered_when_rows_delivered(),
                reason.kind,
                reason.code,
                reason.message,
            )
        };

        let budget_first = settle(&cut_short, &stopped);
        let budget_last = settle(&stopped, &cut_short);
        assert_eq!(budget_first, budget_last, "{stopped_reason:?}");
        assert!(budget_first.0, "{stopped_reason:?}: rows mean it was asked");
        assert!(
            budget_first.1,
            "{stopped_reason:?}: an indexer that delivered rows reads as answered"
        );
    }

    // A failure stays a failure even beside rows.
    let failed = incomplete_indexer_reason(IndexerSearchOutcome::Partial {
        empty: false,
        reason: Some(IndexerSearchIncompleteReason::UpstreamFailure),
        retry_after: None,
    })
    .expect("an upstream failure falls short");
    assert!(!failed.answered_when_rows_delivered());
}

#[test]
fn a_failed_search_reports_the_first_failure_unless_a_later_one_names_a_delay() {
    let outright = |text: &str| AppError::Repository(text.to_string());
    let deferral = |seconds| {
        AppError::temporary_unavailable(
            format!("wait {seconds}"),
            Some(std::time::Duration::from_secs(seconds)),
        )
    };
    let reported = |failures: Vec<AppError>| {
        failures
            .into_iter()
            .fold(None, |kept, next| Some(failure_to_report(kept, next)))
            .expect("at least one failure")
            .to_string()
    };

    assert_eq!(
        reported(vec![outright("first"), outright("second")]),
        "repository: first"
    );
    assert_eq!(reported(vec![outright("first"), deferral(20)]), "wait 20");
    assert_eq!(reported(vec![deferral(20), outright("second")]), "wait 20");
    assert_eq!(reported(vec![deferral(20), deferral(10)]), "wait 20");
}
