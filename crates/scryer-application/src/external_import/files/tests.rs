use std::time::Duration;

use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{ArrMovie, ExternalArrApiBucket, ExternalArrClient, embedded_file};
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
                    "revision": {"version": 2, "real": 1, "isRepack": false}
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
        (1, Some(2), Some(1))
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

#[tokio::test]
async fn radarr_batches_missing_files_and_reads_only_linked_paged_history() {
    tokio::time::timeout(Duration::from_secs(60), async {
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
    tokio::time::timeout(Duration::from_secs(60), async {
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
            let warnings = client.enrich_episode_files(&mut episodes).await;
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
