use std::collections::HashSet;
use std::time::Duration;

use serde_json::{Value, json};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::{ArrEpisode, ArrMovie, ExternalArrApiBucket, ExternalArrClient, embedded_file};
use crate::ArrFileReleaseType;
use crate::release_parser::{ReleaseSource, VideoCodec};

#[test]
fn radarr_normalizes_file_facts_and_preserves_primary_audio() {
    let file = embedded_file(
        &json!({
            "movieFileId": 19,
            "movieFile": {
                "id": 19,
                "movieId": 8,
                "relativePath": "Clean Name.mkv",
                "originalFilePath": "D:\\downloads\\Original.Release.mkv",
                "sceneName": "Original.Release.2024.PROPER.2160p.BluRay.REMUX-GRP",
                "releaseGroup": "GRP",
                "dateAdded": "2026-01-02T03:04:05Z",
                "indexerFlags": 8,
                "edition": "Director's Cut",
                "quality": {
                    "quality": {"source": "bluray", "resolution": 2160, "modifier": "remux"},
                    "revision": {"version": 4, "real": 1, "isRepack": false}
                },
                "mediaInfo": {
                    "resolution": "3840x1600", "videoCodec": "x265",
                    "videoDynamicRangeType": "DV HDR10Plus",
                    "audioCodec": "DTS", "audioLanguages": "eng/jpn", "subtitles": "jpn",
                    "audioStreams": [
                        {"codec": "AAC", "channels": 2.0, "language": "eng"},
                        {"codec": "TrueHD Atmos", "channels": 7.1, "language": "jpn"}
                    ],
                    "subtitleStreams": [{"format": "PGS", "language": "eng", "forced": true}]
                }
            }
        }),
        8,
        ExternalArrApiBucket::RadarrV6,
    )
    .expect("file record");
    assert!(file.details_loaded);
    assert_eq!(file.size_bytes, None);
    assert_eq!(file.facts.source, Some(ReleaseSource::BluRay));
    assert_eq!(file.facts.is_remux, Some(true));
    assert_eq!(file.facts.quality.as_deref(), Some("2160p"));
    assert_eq!(
        file.facts.original_file_name.as_deref(),
        Some("Original.Release.mkv")
    );
    assert!(file.facts.date_added.is_some());
    assert_eq!(file.facts.indexer_flags, Some(8));
    assert_eq!(file.facts.edition.as_deref(), Some("Director's Cut"));
    let revision = file.facts.revision.expect("revision");
    assert_eq!(
        (revision.version, revision.reported_version, revision.real),
        (1, Some(4), Some(1))
    );
    assert!(revision.is_proper);
    let media = file.facts.media;
    assert_eq!(media.video_codec, Some(VideoCodec::H265));
    assert_eq!(media.video_height, Some(1600));
    assert_eq!(media.video_hdr_format.as_deref(), Some("DV HDR10+"));
    assert_eq!(media.derived_labels().audio_codec.as_deref(), Some("AAC"));
    assert_eq!(media.audio_streams[1].channels, Some(8));
    assert_eq!(media.subtitle_languages, ["eng"]);
    assert!(media.subtitle_streams[0].forced);
    assert_eq!(file.facts.atmos, Some(true));
}

#[test]
fn radarr_maps_dvd_screeners_and_reported_proper_revisions() {
    for modifier in [json!("screener"), json!(2)] {
        let file = embedded_file(
            &json!({"movieFile": {
                "id": 19, "movieId": 8, "path": "/movies/Example.mkv",
                "quality": {
                    "quality": {"source": "dvd", "resolution": 480, "modifier": modifier},
                    "revision": {"version": 3, "real": 0, "isRepack": false}
                }
            }}),
            8,
            ExternalArrApiBucket::RadarrV6,
        )
        .expect("file record");
        assert_eq!(file.facts.source, Some(ReleaseSource::DvdScr));
        assert_eq!(file.facts.is_remux, Some(false));
        let revision = file.facts.revision.expect("reported revision");
        assert_eq!((revision.version, revision.reported_version), (2, Some(3)));
        assert!(revision.is_proper);
        assert!(!revision.is_repack);
    }
}

#[test]
fn sonarr_maps_raw_bluray_and_uses_legacy_media_and_language_fallback() {
    let file = embedded_file(
        &json!({
            "episodeFile": {
                "id": 12, "seriesId": 8, "path": "/series/Example.mkv", "size": 0,
                "sceneName": "[GROUP] Example - 01v2 [1080p]",
                "quality": {
                    "quality": {"source": "blurayRaw", "resolution": 1080},
                    "revision": {"version": 2, "real": 0, "isRepack": false}
                },
                "releaseType": "multiSeasonPack",
                "languages": [{"id": 1, "name": "English"}],
                "mediaInfo": {
                    "audioCodec": "EAC3", "audioChannels": 5.1, "audioStreamCount": 2,
                    "subtitles": "eng/jpn", "runTime": "1:04:15",
                    "videoDynamicRangeType": "DV SDR"
                }
            }
        }),
        8,
        ExternalArrApiBucket::SonarrV4,
    )
    .expect("file record");
    assert!(file.details_loaded);
    assert_eq!(file.size_bytes, None);
    assert_eq!(file.facts.source, Some(ReleaseSource::BluRay));
    assert_eq!(file.facts.is_remux, Some(true));
    assert_eq!(
        file.facts.release_type,
        Some(ArrFileReleaseType::MultiSeasonPack)
    );
    let revision = file.facts.revision.expect("reported revision");
    assert_eq!(revision.reported_version, Some(2));
    assert_eq!(revision.version, 0);
    assert!(!revision.is_proper);
    assert!(!revision.is_repack);
    let media = file.facts.media;
    assert_eq!(media.audio_codec.as_deref(), Some("EAC3"));
    assert_eq!(media.audio_channels, Some(6));
    assert_eq!(media.audio_languages, ["English"]);
    assert_eq!(media.subtitle_languages, ["eng", "jpn"]);
    assert!(media.has_multiaudio);
    assert_eq!(media.duration_seconds, Some(3855));
    assert_eq!(media.video_hdr_format.as_deref(), Some("DV"));
    assert_eq!(file.facts.atmos, None);
}

#[test]
fn older_movie_snapshot_loads_without_evidence() {
    let saved: ArrMovie = serde_json::from_value(json!({
        "id": 8, "root_folder_path": "/movies", "path": "/movies/Example",
        "file_path": "/movies/Example/Example.mkv", "monitored": true
    }))
    .expect("previous snapshot shape");
    assert!(saved.file_evidence.is_none());
    assert_eq!(
        saved.file_path.as_deref(),
        Some("/movies/Example/Example.mkv")
    );
}

async fn source_server(app: &str, version: &str, prefix: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"current": prefix})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/api/{prefix}/system/status")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"appName": app, "version": version})),
        )
        .mount(&server)
        .await;
    server
}

fn sonarr_episode(series_id: i64, scene_name: Option<&str>) -> ArrEpisode {
    let file_evidence = embedded_file(
        &json!({ "episodeFile": {
            "id": series_id * 100, "seriesId": series_id, "path": "/series/Example.mkv",
            "sceneName": scene_name, "releaseGroup": "GRP",
            "quality": { "revision": {"version": 3, "isRepack": false} }
        }}),
        series_id,
        ExternalArrApiBucket::SonarrV4,
    );
    ArrEpisode {
        id: series_id * 10,
        series_id,
        tvdb_id: None,
        season_number: 1,
        episode_number: 1,
        file_path: Some("/series/Example.mkv".to_owned()),
        file_evidence,
        monitored: true,
    }
}

#[tokio::test]
async fn sonarr_applies_reported_proper_revision_only_outside_anime() {
    tokio::time::timeout(Duration::from_mins(1), async {
        let server = source_server("Sonarr", "4.0.15", "v3").await;
        let client =
            ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into()).expect("client");
        let mut episodes = [
            sonarr_episode(1, Some("Cedar.Signal.S01E01.1080p.WEB-DL-GRP")),
            sonarr_episode(2, Some("[GRP] Cedar Signal - 01 [1080p]")),
            sonarr_episode(3, Some("[GRP] Cedar Signal - 01.REPACK [1080p]")),
        ];
        let warnings = client
            .enrich_episode_files(&mut episodes, &HashSet::from([2, 3]))
            .await;
        assert!(warnings.is_empty(), "{warnings:?}");
        let revisions =
            episodes.map(|episode| episode.file_evidence.unwrap().facts.revision.unwrap());
        assert_eq!(
            (revisions[0].version, revisions[0].reported_version),
            (2, Some(3))
        );
        assert!(revisions[0].is_proper && !revisions[0].is_repack);
        assert_eq!(
            (revisions[1].version, revisions[1].reported_version),
            (0, Some(3))
        );
        assert!(!revisions[1].is_proper && !revisions[1].is_repack);
        assert_eq!(revisions[2].version, 1);
        assert!(revisions[2].is_repack);
        assert!(server.received_requests().await.unwrap().is_empty());
    })
    .await
    .expect("bounded Sonarr fixture");
}

#[test]
fn sonarr_named_v2_overrides_inferred_proper_for_non_anime() {
    let scene = "[GRP] Cedar Signal - 01v2 [1080p]";
    assert_eq!(
        crate::release_parser::parse_release_metadata(scene).anime_version,
        Some(2)
    );
    let mut facts = sonarr_episode(1, Some(scene)).file_evidence.unwrap().facts;
    super::facts::apply_reported_proper_revision(&mut facts);
    let revision = facts.revision.expect("reported revision");
    assert_eq!((revision.version, revision.reported_version), (0, Some(3)));
    assert!(!revision.is_proper && !revision.is_repack);
}

#[tokio::test]
async fn sonarr_retries_overflowing_import_and_grab_history_by_owner() {
    tokio::time::timeout(Duration::from_mins(1), async {
        let server = source_server("Sonarr", "4.0.15", "v3").await;
        Mock::given(method("GET"))
            .and(path("/api/v3/history"))
            .respond_with(overflow_history_fixture)
            .expect(7)
            .mount(&server)
            .await;
        let client =
            ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into()).expect("client");
        let mut episodes = [
            sonarr_episode(1, None),
            sonarr_episode(2, None),
            sonarr_episode(3, None),
        ];
        let warnings = client
            .enrich_episode_files(&mut episodes, &HashSet::new())
            .await;
        assert_eq!(warnings, ["Arr file history was incomplete for 2 titles."]);
        let files = episodes.map(|episode| episode.file_evidence.unwrap());
        assert_eq!(
            files[0].facts.grabbed_release_title.as_deref(),
            Some("Cedar.Signal.S01E01.1080p.WEB-DL-GRP")
        );
        assert_eq!(files[1].facts.scene_name.as_deref(), Some("opaque-2"));
        assert!(files[1].facts.grabbed_release_title.is_none());
        assert!(!files[2].history_enriched);
        assert_eq!(files[2].facts.release_group.as_deref(), Some("GRP"));
    })
    .await
    .expect("bounded Sonarr fixture");
}

fn overflow_history_fixture(request: &Request) -> ResponseTemplate {
    let mut owners = Vec::new();
    let mut event = 0;
    let mut page = 0;
    for (key, value) in request.url.query_pairs() {
        match key.as_ref() {
            "seriesIds" => owners.push(value.parse::<i64>().unwrap()),
            "eventType" => event = value.parse().unwrap(),
            "page" => page = value.parse::<i64>().unwrap(),
            _ => {}
        }
    }
    assert_eq!(page, 1);
    let records = match (event, owners.as_slice()) {
        (3, [1, 2, 3] | [3]) | (1, [1, 2] | [2]) => {
            let records: Vec<Value> = (1..=100).map(|id| json!({"id": id})).collect();
            return ResponseTemplate::new(200)
                .set_body_json(json!({"totalRecords": 2001, "records": records}));
        }
        (3, [owner @ (1 | 2)]) => json!([{
            "id": owner, "eventType": 3, "seriesId": owner, "episodeId": owner * 10,
            "date": "2026-01-02T00:00:00Z", "downloadId": format!("download-{owner}"),
            "sourceTitle": format!("opaque-{owner}"),
            "data": {"fileId": owner * 100, "releaseType": "singleEpisode"}
        }]),
        (1, [1]) => json!([{
            "id": 8, "eventType": 1, "seriesId": 1, "episodeId": 10,
            "date": "2026-01-01T00:00:00Z", "downloadId": "download-1",
            "sourceTitle": "Cedar.Signal.S01E01.1080p.WEB-DL-GRP",
            "data": {"releaseType": "singleEpisode"}
        }]),
        _ => panic!("unexpected history request {request:?}"),
    };
    ResponseTemplate::new(200).set_body_json(json!({"totalRecords": 1, "records": records}))
}

#[tokio::test]
async fn sonarr_history_request_failure_does_not_retry_each_owner() {
    tokio::time::timeout(Duration::from_mins(1), async {
        for failing_event in ["3", "1"] {
            let server = source_server("Sonarr", "4.0.15", "v3").await;
            if failing_event == "1" {
                let records: Vec<Value> = [1, 2]
                    .into_iter()
                    .map(|owner| {
                        json!({
                            "id": owner, "eventType": 3, "seriesId": owner, "episodeId": owner * 10,
                            "downloadId": format!("download-{owner}"),
                            "sourceTitle": format!("opaque-{owner}"),
                            "data": {"fileId": owner * 100, "releaseType": "singleEpisode"}
                        })
                    })
                    .collect();
                Mock::given(method("GET"))
                    .and(path("/api/v3/history"))
                    .and(query_param("eventType", "3"))
                    .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                        "totalRecords": 2, "records": records
                    })))
                    .expect(1)
                    .mount(&server)
                    .await;
            }
            Mock::given(method("GET"))
                .and(path("/api/v3/history"))
                .and(query_param("eventType", failing_event))
                .respond_with(ResponseTemplate::new(404))
                .expect(1)
                .mount(&server)
                .await;
            let client = ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into())
                .expect("client");
            let mut episodes = [sonarr_episode(1, None), sonarr_episode(2, None)];
            let warnings = client
                .enrich_episode_files(&mut episodes, &HashSet::new())
                .await;
            assert_eq!(warnings, ["Arr file history was incomplete for 2 titles."]);
            for episode in episodes {
                let file = episode.file_evidence.unwrap();
                assert_eq!(file.facts.release_group.as_deref(), Some("GRP"));
                assert!(file.facts.grabbed_release_title.is_none());
                assert_eq!(file.history_enriched, failing_event == "1");
            }
        }
    })
    .await
    .expect("bounded Sonarr fixture");
}

#[tokio::test]
async fn radarr_batches_missing_files_and_reads_only_linked_paged_history() {
    tokio::time::timeout(Duration::from_mins(1), async {
        let server = source_server("Radarr", "6.0.4.10291", "v3").await;
        Mock::given(method("GET")).and(path("/api/v3/movie"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": 1, "rootFolderPath": "/movies", "movieFileId": 100},
                {"id": 2, "rootFolderPath": "/movies", "movieFileId": 101},
                {"id": 3, "rootFolderPath": "/movies", "movieFileId": 102},
                {"id": 4, "rootFolderPath": "/movies", "movieFile": {
                    "id": 103, "movieId": 4, "path": "/movies/complete.mkv",
                    "sceneName": "Complete.2024.1080p.WEB-DL-GRP", "releaseGroup": "GRP",
                    "mediaInfo": {"videoDynamicRange": "SDR"}
                }}
            ])))
            .expect(1).mount(&server).await;
        Mock::given(method("GET")).and(path("/api/v3/moviefile"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": 100, "movieId": 1, "path": "/movies/a.mkv",
                    "sceneName": "Clean Name", "releaseGroup": "DIRECT"},
                {"id": 101, "movieId": 2, "path": "/movies/b.mkv", "releaseGroup": "SECOND"},
                {"id": 102, "movieId": 99, "path": "/movies/wrong.mkv"}
            ])))
            .expect(1).mount(&server).await;
        Mock::given(method("GET")).and(path("/api/v3/history"))
            .and(query_param("eventType", "3")).and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "totalRecords": 3,
                "records": [
                    {"id": 1, "eventType": 3, "movieId": 1, "sourceTitle": "Replacement",
                        "downloadId": "other", "data": {"fileId": "999", "releaseGroup": "OTHER"}},
                    {"id": 4, "eventType": 3, "movieId": 2, "downloadId": "second",
                        "date": "2026-01-02T03:04:05Z",
                        "data": {"fileId": 101, "droppedPath": "/downloads/opaque.mkv"}}
                ]
            })))
            .expect(1).mount(&server).await;
        Mock::given(method("GET")).and(path("/api/v3/history"))
            .and(query_param("eventType", "3")).and(query_param("page", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "totalRecords": 3,
                "records": [{"id": 2, "eventType": "downloadFolderImported", "movieId": 1,
                    "downloadId": "linked", "date": "2026-01-02T03:04:05Z", "data": {"FileId": 100}}]
            })))
            .expect(1).mount(&server).await;
        Mock::given(method("GET")).and(path("/api/v3/history"))
            .and(query_param("eventType", "1")).and(query_param("page", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "totalRecords": 2,
                "records": [
                    {"id": 3, "eventType": "grabbed", "movieId": 1, "downloadId": "linked",
                        "sourceTitle": "Correct.2024.2160p.BluRay.REMUX-GRAB",
                        "date": "2026-01-01T03:04:05Z",
                        "data": {"releaseGroup": "GRAB", "downloadUrl": "https://source.invalid/private"}},
                    {"id": 5, "eventType": "grabbed", "movieId": 2, "downloadId": "second",
                        "sourceTitle": "Another.2024.1080p.WEB-DL-GRAB",
                        "date": "2026-01-01T03:04:05Z", "data": {"releaseGroup": "GRAB"}}
                ]
            })))
            .expect(1).mount(&server).await;

        let client = ExternalArrClient::for_radarr_v6(server.uri(), "synthetic-key".into()).expect("client");
        let mut movies = client.list_movies().await.expect("movies");
        let warnings = client.enrich_movie_files(&mut movies).await;
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("1 file records"));
        let evidence = movies[0].file_evidence.as_ref().expect("enriched movie");
        assert_eq!(evidence.facts.release_group.as_deref(), Some("DIRECT"));
        assert_eq!(evidence.facts.scene_name.as_deref(), Some("Clean Name"));
        assert_eq!(evidence.facts.grabbed_release_title.as_deref(), Some("Correct.2024.2160p.BluRay.REMUX-GRAB"));
        assert!(evidence.history_enriched);
        let second = movies[1].file_evidence.as_ref().expect("second enriched movie");
        assert_eq!(second.facts.release_group.as_deref(), Some("SECOND"));
        assert_eq!(second.facts.scene_name.as_deref(), Some("opaque"));
        assert_eq!(second.facts.grabbed_release_title.as_deref(), Some("Another.2024.1080p.WEB-DL-GRAB"));
        assert!(!movies[2].file_evidence.as_ref().expect("unresolved file ID").details_loaded);
        let complete = movies[3].file_evidence.as_ref().expect("complete file");
        assert!(!complete.history_enriched);
        assert_eq!(complete.facts.media.video_hdr_format.as_deref(), Some("SDR"));
        assert_eq!(second.facts.media.video_hdr_format, None);
        assert!(!serde_json::to_string(&movies).expect("snapshot").contains("source.invalid"));
        let requests = server.received_requests().await.expect("requests");
        let queries: Vec<_> = requests.iter().filter_map(|request| request.url.query()).collect();
        assert_eq!(queries, [
            "movieFileIds=100&movieFileIds=101&movieFileIds=102",
            "page=1&pageSize=100&sortKey=date&sortDirection=descending&eventType=3&movieIds=1&movieIds=2",
            "page=2&pageSize=100&sortKey=date&sortDirection=descending&eventType=3&movieIds=1&movieIds=2",
            "page=1&pageSize=100&sortKey=date&sortDirection=descending&eventType=1&movieIds=1&movieIds=2",
        ]);
    }).await.expect("bounded Arr fixture");
}

#[tokio::test]
async fn sonarr_v3_and_v5_preserve_partial_file_data_and_skip_pack_grabs() {
    tokio::time::timeout(Duration::from_mins(1), async {
        for (prefix, flag, version) in [
            ("v3", "includeEpisodeFile", "4.0.15"),
            ("v5", "includeSubresources", "5.0.0"),
        ] {
            let server = source_server("Sonarr", version, prefix).await;
            let route = |resource| format!("/api/{prefix}/{resource}");
            Mock::given(method("GET"))
                .and(path(route("episode")))
                .and(query_param(
                    flag,
                    if prefix == "v3" {
                        "true"
                    } else {
                        "EpisodeFile"
                    },
                ))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    {"id": 10, "seasonNumber": 1, "episodeNumber": 1, "episodeFileId": 101},
                    {"id": 11, "seasonNumber": 1, "episodeNumber": 2, "episodeFileId": 101},
                ])))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path(route("episodefile")))
                .and(query_param("episodeFileIds", "101"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    {"id": 101, "seriesId": 7, "path": "/series/a.mkv", "releaseGroup": "DIRECT"}
                ])))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path(route("history")))
                .and(query_param("eventType", "3"))
                .and(query_param("page", "1"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "totalRecords": if prefix == "v3" { 3 } else { 2 },
                    "records": [
                        {"id": 1, "seriesId": 7, "episodeId": 10, "eventType": 3,
                            "sourceTitle": "Complete.Season.Pack-GROUP", "downloadId": "pack",
                            "data": {"fileId": 101, "releaseType": "SeasonPack",
                                "droppedPath": "/downloads/pack/one-file.mkv"}},
                        {"id": 2, "seriesId": 7, "episodeId": 11, "eventType": 3,
                            "sourceTitle": "Complete.Season.Pack-GROUP", "downloadId": "pack",
                            "data": {"fileId": 101, "releaseType": "SeasonPack",
                                "droppedPath": "/downloads/pack/one-file.mkv"}},
                    ]
                })))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path(route("history")))
                .and(query_param("eventType", "3"))
                .and(query_param("page", "2"))
                .respond_with(ResponseTemplate::new(404))
                .expect(u64::from(prefix == "v3"))
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path(route("history")))
                .and(query_param("eventType", "1"))
                .respond_with(ResponseTemplate::new(404))
                .expect(0)
                .mount(&server)
                .await;

            let client = ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into())
                .expect("client");
            let mut episodes = client
                .list_episodes_for_series(7, Some("/series"))
                .await
                .expect("episodes");
            let warnings = client
                .enrich_episode_files(&mut episodes, &HashSet::new())
                .await;
            assert_eq!(warnings.len(), usize::from(prefix == "v3"));
            for episode in episodes {
                let evidence = episode.file_evidence.expect("file evidence");
                assert_eq!(evidence.id, 101);
                assert_eq!(evidence.facts.release_group.as_deref(), Some("DIRECT"));
                assert_eq!(
                    evidence.facts.scene_name.as_deref(),
                    (prefix == "v5").then_some("one-file")
                );
                assert!(evidence.facts.grabbed_release_title.is_none());
                assert_eq!(evidence.history_enriched, prefix == "v5");
            }
        }
    })
    .await
    .expect("bounded Sonarr fixtures");
}

#[tokio::test]
async fn a_history_page_without_a_records_list_is_a_failed_read() {
    tokio::time::timeout(Duration::from_mins(1), async {
        for body in [
            r#"{"totalRecords": 1}"#,
            r#"{"totalRecords": 1, "records": null}"#,
            r#"{"totalRecords": 1, "records": {"0": {}}}"#,
            r#"[{"records": []}]"#,
            "not json",
        ] {
            let server = source_server("Sonarr", "4.0.15", "v3").await;
            Mock::given(method("GET"))
                .and(path("/api/v3/history"))
                .respond_with(ResponseTemplate::new(200).set_body_string(body))
                .expect(1)
                .mount(&server)
                .await;
            let client = ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into())
                .expect("client");
            let mut episodes = [sonarr_episode(1, None)];
            let warnings = client
                .enrich_episode_files(&mut episodes, &HashSet::new())
                .await;
            assert_eq!(
                warnings,
                ["Arr file history was incomplete for 1 titles."],
                "{body}"
            );
        }
    })
    .await
    .expect("bounded Sonarr fixture");
}

#[tokio::test]
async fn history_rows_that_are_not_objects_count_and_repeated_keys_keep_their_last_value() {
    tokio::time::timeout(Duration::from_mins(1), async {
        let server = source_server("Sonarr", "4.0.15", "v3").await;
        // `data` keys match ignoring case; the first spelling is the one
        // read, and its exact repeat replaces it.
        let body = r#"{"totalRecords": 2, "records": [
            "junk",
            {"id": 1, "eventType": 3, "seriesId": 1, "episodeId": 10,
             "sourceTitle": "Wrong.Title", "sourceTitle": "Cedar.Signal.S01E01.1080p.WEB-DL-GRP",
             "data": {"fileId": 999, "FILEID": 100, "fileId": 100,
                      "releaseType": "seasonPack", "releaseType": "singleEpisode"}}
        ]}"#;
        Mock::given(method("GET"))
            .and(path("/api/v3/history"))
            .and(query_param("eventType", "3"))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            ExternalArrClient::for_sonarr_v4(server.uri(), "synthetic-key".into()).expect("client");
        let mut episodes = [sonarr_episode(1, None)];
        let warnings = client
            .enrich_episode_files(&mut episodes, &HashSet::new())
            .await;
        assert!(warnings.is_empty(), "{warnings:?}");
        let [episode] = episodes;
        let file = episode.file_evidence.expect("file");
        assert!(file.history_enriched);
        assert_eq!(
            file.facts.scene_name.as_deref(),
            Some("Cedar.Signal.S01E01.1080p.WEB-DL-GRP")
        );
    })
    .await
    .expect("bounded Sonarr fixture");
}

#[tokio::test]
async fn a_file_batch_that_is_not_a_list_leaves_its_files_missing() {
    tokio::time::timeout(Duration::from_mins(1), async {
        for (body, loaded) in [
            (
                r#"{"id": 100, "movieId": 1, "path": "/movies/a.mkv"}"#,
                false,
            ),
            ("not json", false),
            (
                r#"["junk", 7, {"id": 100, "movieId": "1", "path": " /movies/a.mkv "}]"#,
                true,
            ),
        ] {
            let server = source_server("Radarr", "6.0.4.10291", "v3").await;
            Mock::given(method("GET"))
                .and(path("/api/v3/movie"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    {"id": 1, "rootFolderPath": "/movies", "movieFileId": 100, "movieFile": null}
                ])))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/api/v3/moviefile"))
                .respond_with(ResponseTemplate::new(200).set_body_string(body))
                .expect(1)
                .mount(&server)
                .await;
            let client = ExternalArrClient::for_radarr_v6(server.uri(), "synthetic-key".into())
                .expect("client");
            let mut movies = client.list_movies().await.expect("movies");
            let file = movies[0].file_evidence.as_ref().expect("a file id");
            assert_eq!(file.id, 100);
            assert!(!file.details_loaded);
            let warnings = client.enrich_movie_files(&mut movies).await;
            let file = movies[0].file_evidence.as_ref().expect("a file id");
            assert_eq!(file.details_loaded, loaded, "{body}");
            if loaded {
                assert_eq!(file.path.as_deref(), Some("/movies/a.mkv"));
                assert_eq!(movies[0].file_path.as_deref(), Some("/movies/a.mkv"));
            } else {
                assert_eq!(
                    warnings,
                    ["Could not read Arr file details for 1 file records."],
                    "{body}"
                );
            }
        }
    })
    .await
    .expect("bounded Radarr fixture");
}

/// `body` followed by enough whitespace to be read on the blocking pool.
fn past_inline_decode(body: &str) -> String {
    let mut padded = String::from(body);
    padded.push_str(&" ".repeat(super::super::INLINE_SOURCE_DECODE_MAX_BYTES + 1));
    padded
}

#[tokio::test]
async fn small_and_large_file_and_history_bodies_read_alike() {
    // File 300 is named twice and 999 was not asked for: neither is taken.
    let files = r#"["junk", {"id": 100, "movieId": 1, "path": "/movies/a.mkv"},
        {"id": 300, "movieId": 3, "path": "/movies/c.mkv"},
        {"id": 300, "movieId": 3, "path": "/movies/d.mkv"},
        {"id": 999, "movieId": 1, "path": "/movies/z.mkv"}]"#;
    let history = r#"{"totalRecords": 2, "records": ["junk",
        {"id": 1, "eventType": 3, "movieId": 1,
         "sourceTitle": "Cedar.Signal.2024.1080p.WEB-DL-GRP", "data": {"fileId": 100}}]}"#;
    for (files, history) in [
        (files.to_owned(), history.to_owned()),
        (past_inline_decode(files), past_inline_decode(history)),
    ] {
        tokio::time::timeout(Duration::from_mins(1), async {
            let server = source_server("Radarr", "6.0.4.10291", "v3").await;
            Mock::given(method("GET"))
                .and(path("/api/v3/movie"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    {"id": 1, "rootFolderPath": "/movies", "movieFileId": 100, "movieFile": null},
                    {"id": 3, "rootFolderPath": "/movies", "movieFileId": 300, "movieFile": null}
                ])))
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/api/v3/moviefile"))
                .respond_with(ResponseTemplate::new(200).set_body_string(files))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/api/v3/history"))
                .and(query_param("eventType", "3"))
                .respond_with(ResponseTemplate::new(200).set_body_string(history))
                .expect(1)
                .mount(&server)
                .await;
            let client = ExternalArrClient::for_radarr_v6(server.uri(), "synthetic-key".into())
                .expect("client");
            let mut movies = client.list_movies().await.expect("movies");
            let warnings = client.enrich_movie_files(&mut movies).await;
            assert_eq!(
                warnings,
                ["Could not read Arr file details for 1 file records."]
            );
            let [first, third] = movies.as_slice() else {
                panic!("two movies: {}", movies.len());
            };
            let file = first.file_evidence.as_ref().expect("a file id");
            assert_eq!(file.path.as_deref(), Some("/movies/a.mkv"));
            assert!(file.history_enriched);
            assert_eq!(
                file.facts.scene_name.as_deref(),
                Some("Cedar.Signal.2024.1080p.WEB-DL-GRP")
            );
            let file = third.file_evidence.as_ref().expect("a file id");
            assert!(!file.details_loaded);
        })
        .await
        .expect("bounded Radarr fixture");
    }
}
