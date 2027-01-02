//! What the two indexer fixtures answer, so that one provider answer can be
//! read through either way of handing over its rows: `indexer_json` puts them in
//! the JSON, `indexer_rows` streams them.

use std::collections::HashMap;

use scryer_plugin_sdk::{
    HttpAudioRole, HttpAvailability, HttpRangeSupport, HttpResourceRole, HttpSubtitleRole,
    HttpTransport, IndexerProtocol, IndexerSearchIncompleteReason, IndexerSearchPluginError,
    IndexerSourceKind, PluginError, PluginErrorCode, PluginErrorDetails, PluginHttpAudioTrack,
    PluginHttpChannel, PluginHttpHeader, PluginHttpPlaylistPosition, PluginHttpRelease,
    PluginHttpResolve, PluginHttpResource, PluginHttpRightsWindow, PluginHttpSubtitleTrack,
    PluginHttpValidators, PluginHttpVideoTrack, PluginReleaseAttribute,
    PluginReleaseAttributeOrigin, PluginResult, PluginSearchResponse, PluginSearchResult,
};
use serde_json::json;

const TORZNAB: &str = "http://torznab.com/schemas/2015/feed";

fn attribute(name: &str, value: String) -> PluginReleaseAttribute {
    PluginReleaseAttribute {
        origin: PluginReleaseAttributeOrigin::Attribute,
        namespace: Some("torznab".to_string()),
        namespace_uri: Some(TORZNAB.to_string()),
        name: name.to_string(),
        value,
    }
}

/// A release as a tracker's feed describes one.
pub fn release(number: usize) -> PluginSearchResult {
    let page = format!("https://tracker.invalid/details/{number}");
    let file = format!("https://tracker.invalid/download/{number}/example.torrent");
    PluginSearchResult {
        title: format!("Example.Show.S01E{number:04}.1080p.WEB-DL.DDP5.1.H.264-GROUP"),
        attributes: vec![
            attribute("category", "5040".to_string()),
            attribute("seeders", number.to_string()),
            attribute("tvdbid", "123456".to_string()),
            attribute("infohash", format!("{number:040x}")),
        ],
        link: Some(page.clone()),
        download_url: Some(file),
        size_bytes: Some(1_500_000_000),
        published_at: Some("2026-05-01T12:00:00Z".to_string()),
        grabs: Some(12),
        languages: vec!["English".to_string()],
        provider_extra: HashMap::from([
            ("freeleech".to_string(), json!(true)),
            ("uploader".to_string(), json!("example")),
            ("files".to_string(), json!(3)),
            (
                "tags".to_string(),
                json!(["web-dl", { "group": "GROUP", "score": 7.5 }]),
            ),
        ]),
        guid: Some(page.clone()),
        info_url: Some(page),
        source_kind: Some(IndexerSourceKind::Torrent),
        protocol: Some(IndexerProtocol::Torrent),
        external_ids: HashMap::from([
            ("tvdb_id".to_string(), "123456".to_string()),
            ("imdb_id".to_string(), "tt1234567".to_string()),
        ]),
        categories: vec!["5000".to_string(), "5040".to_string()],
        info_hash_v1: Some(format!("{number:040x}")),
        seeders: i64::try_from(number).ok(),
        peers: Some(40),
        download_volume_factor: Some(0.0),
        upload_volume_factor: Some(1.0),
        ..PluginSearchResult::default()
    }
}

/// A row with a title and nothing else.
pub fn bare(title: String) -> PluginSearchResult {
    PluginSearchResult {
        title,
        ..PluginSearchResult::default()
    }
}

/// A row that sets every field.
pub fn every_field() -> PluginSearchResult {
    let text = |value: &str| Some(value.to_string());
    let list = |value: &str| vec![value.to_string()];
    PluginSearchResult {
        title: "Example.Film.2026.2160p.WEB-DL".to_string(),
        attributes: vec![PluginReleaseAttribute {
            origin: PluginReleaseAttributeOrigin::Element,
            namespace: None,
            namespace_uri: None,
            name: "comments".to_string(),
            value: "4".to_string(),
        }],
        link: text("https://video.invalid/watch/1"),
        download_url: text("https://video.invalid/file/1"),
        size_bytes: Some(5_000_000_000),
        published_at: text("2026-05-02T00:00:00Z"),
        grabs: Some(9),
        languages: list("Japanese"),
        thumbs_up: Some(5),
        thumbs_down: Some(1),
        subtitles: list("English"),
        password_hint: text("example-password"),
        protected: Some(true),
        provider_extra: HashMap::from([("nested".to_string(), json!({"a": [1, null, "b"]}))]),
        guid: text("video-1"),
        info_url: text("https://video.invalid/about/1"),
        source_kind: Some(IndexerSourceKind::Http),
        protocol: Some(IndexerProtocol::Http),
        external_ids: HashMap::from([("tmdb_id".to_string(), "77".to_string())]),
        categories: list("2000"),
        provider_categories: list("Films"),
        magnet_url: text("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567"),
        info_hash_v1: text("0123456789abcdef0123456789abcdef01234567"),
        info_hash_v2: text("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
        seeders: Some(3),
        peers: Some(4),
        leechers: Some(1),
        download_volume_factor: Some(0.5),
        upload_volume_factor: Some(2.0),
        origin: text("scene"),
        source: text("WEB-DL"),
        container: text("mkv"),
        codec: text("h265"),
        resolution: text("2160p"),
        indexer_flags: list("internal"),
        comment_url: text("https://video.invalid/comments/1"),
        minimum_seed_ratio: Some(1.5),
        minimum_seed_time_minutes: Some(60),
        season_pack_seed_ratio: Some(2.5),
        season_pack_seed_time_minutes: Some(120),
        http: Some(PluginHttpRelease {
            provider: "example-video".to_string(),
            item_id: "1".to_string(),
            page_url: "https://video.invalid/watch/1".to_string(),
            duration_seconds: Some(5400),
            channel: Some(PluginHttpChannel {
                id: text("channel-1"),
                name: "Example Channel".to_string(),
            }),
            availability: HttpAvailability::GeoRestricted,
            rights_window: Some(PluginHttpRightsWindow {
                starts_at: text("2026-05-01T00:00:00Z"),
                ends_at: text("2026-06-01T00:00:00Z"),
            }),
            playlist: Some(PluginHttpPlaylistPosition {
                id: "list-1".to_string(),
                index: Some(2),
                count: Some(8),
            }),
            resources: vec![PluginHttpResource {
                transport: HttpTransport::Hls,
                role: HttpResourceRole::Muxed,
                url: "https://video.invalid/master.m3u8".to_string(),
                expires_at: text("2026-05-03T00:00:00Z"),
                headers: vec![PluginHttpHeader {
                    name: "Referer".to_string(),
                    value: "https://video.invalid".to_string(),
                }],
                auth_ref: text("session"),
                size_bytes: Some(4_000_000_000),
                size_estimate: Some(4_100_000_000),
                validators: PluginHttpValidators {
                    etag: text("tag"),
                    last_modified: text("Fri, 01 May 2026 00:00:00 GMT"),
                    checksum: text("sum"),
                },
                container: text("ts"),
                video: Some(PluginHttpVideoTrack {
                    codec: text("h265"),
                    width: Some(3840),
                    height: Some(2160),
                    fps: Some(23.976),
                    bitrate: Some(12_000_000),
                }),
                audio: Some(PluginHttpAudioTrack {
                    codec: text("aac"),
                    language: text("ja"),
                    role: Some(HttpAudioRole::Original),
                    channels: Some(2),
                    bitrate: Some(192_000),
                }),
                subtitle: Some(PluginHttpSubtitleTrack {
                    language: text("en"),
                    role: Some(HttpSubtitleRole::Forced),
                    format: text("vtt"),
                }),
                separate_tracks: true,
                range_support: HttpRangeSupport::KnownYes,
            }],
            resolve: Some(PluginHttpResolve {
                action: "resolve".to_string(),
                ttl_seconds: Some(600),
            }),
        }),
    }
}

/// The error a search ends with when the provider refused it.
pub fn refused() -> PluginResult<PluginSearchResponse> {
    failed(None)
}

fn failed(details: Option<IndexerSearchPluginError>) -> PluginResult<PluginSearchResponse> {
    PluginResult::Err(PluginError {
        code: PluginErrorCode::Temporary,
        public_message: "the provider refused".to_string(),
        debug_message: None,
        retry_after_seconds: None,
        details: details.map(PluginErrorDetails::IndexerSearch),
    })
}

fn page(results: Vec<PluginSearchResult>) -> PluginSearchResponse {
    PluginSearchResponse {
        results,
        api_current: Some(3),
        api_max: Some(100),
        grab_current: Some(1),
        grab_max: Some(10),
        next_cursor: None,
    }
}

/// The provider's answer to `query`:
///
/// - `releases <count>`: that many of [`release`]
/// - `shapes`: a bare row, a row with every field, and a release
/// - `partial <count>`: that many releases, and then a rate limit
/// - `refused`: an error with no rows
pub fn answer(query: &str) -> Option<PluginResult<PluginSearchResponse>> {
    let releases = |count: &str| {
        let count = count.parse::<usize>().ok()?;
        Some(page((0..count).map(release).collect()))
    };
    match query.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["releases", count] => releases(count).map(PluginResult::Ok),
        ["shapes"] => Some(PluginResult::Ok(page(vec![
            bare("Bare".to_string()),
            every_field(),
            release(7),
        ]))),
        ["partial", count] => releases(count).map(|response| {
            failed(Some(IndexerSearchPluginError::PartialResults {
                response: Box::new(response),
                reason: IndexerSearchIncompleteReason::RateLimited,
                retry_after_seconds: Some(30),
            }))
        }),
        ["refused"] => Some(refused()),
        _ => None,
    }
}
