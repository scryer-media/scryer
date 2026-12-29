//! An indexer of contract 1.3: the rows of a search go through `accept-rows`.
//!
//! The query names the answer, as in `indexer_json`. The queries only this
//! indexer has are those of [`misbehave`] and [`Indexer::plan_event`]. Either
//! kind can also wait first: see [`wait_turn`].

use std::sync::atomic::{AtomicBool, Ordering};

use scryer::indexer1_1_0::host;
use scryer::indexer1_3_0::results as row;
use scryer_plugin_sdk::command::{PluginActionRequest, PluginActionResponse};
use scryer_plugin_sdk::{
    self as sdk, IndexerSearchPluginError, PluginErrorDetails, PluginResult,
    PluginSearchPlanRequest, PluginSearchPlanSummary, PluginSearchRequest, PluginSearchResponse,
    PluginSearchResult, PluginSearchStrategyEvent,
};
use test_components::search;
use wit_bindgen::StreamWriter;

wit_bindgen::generate!({
    world: "scryer:indexer/indexer-plugin@1.3.0",
    path: [
        "../../crates/scryer-plugins/wit/payload-v1.0.0",
        "../../crates/scryer-plugins/wit/indexer-v1.1.0",
        "../../crates/scryer-plugins/wit/indexer-v1.3.0",
    ],
    generate_all,
});

/// Set in the plugin's state by a search the host stopped listening to.
const STOPPED_KEY: &str = "stopped";
/// Set in the plugin's state by a `gated` call once it waits.
const WAITING_KEY: &str = "waiting";

// What the calls of one instance know of each other.
static GATED: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
static ANSWERED: AtomicBool = AtomicBool::new(false);

/// Held by a `gated` call until it has sent everything it sends.
struct Gated;

impl Drop for Gated {
    fn drop(&mut self) {
        ANSWERED.store(true, Ordering::Relaxed);
    }
}

async fn until(flag: &AtomicBool) {
    while !flag.load(Ordering::Relaxed) {
        host::sleep(1).await;
    }
}

/// Splits off how a call waits before it does what the rest of `text` names:
///
/// - `gated <text>`: until a `beside` call runs in this instance
/// - `beside <text>`: until the `gated` call left in this instance has answered.
///   In an instance without one it does not wait.
async fn wait_turn(text: &str) -> (&str, Option<Gated>) {
    if let Some(text) = text.strip_prefix("gated ") {
        GATED.store(true, Ordering::Relaxed);
        host::state_cas(WAITING_KEY, None, Some(b"yes"));
        until(&OPEN).await;
        return (text, Some(Gated));
    }
    if let Some(text) = text.strip_prefix("beside ") {
        if GATED.load(Ordering::Relaxed) {
            OPEN.store(true, Ordering::Relaxed);
            until(&ANSWERED).await;
        }
        return (text, None);
    }
    (text, None)
}

struct Indexer;

macro_rules! encode {
    ($value:expr) => {
        serde_json::to_vec($value).map_err(|_| InvocationError::Failed)
    };
}

/// Moves the rows out of an answer.
fn take_rows(answer: &mut PluginResult<PluginSearchResponse>) -> Vec<PluginSearchResult> {
    let response = match answer {
        PluginResult::Ok(response) => response,
        PluginResult::Err(error) => match &mut error.details {
            Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::PartialResults {
                response,
                ..
            })) => response.as_mut(),
            _ => return Vec::new(),
        },
    };
    std::mem::take(&mut response.results)
}

fn open(strategy: Option<&str>) -> StreamWriter<row::SearchRow> {
    let (writer, reader) = wit_stream::new();
    row::accept_rows(strategy, reader);
    writer
}

async fn write(
    writer: &mut StreamWriter<row::SearchRow>,
    result: PluginSearchResult,
) -> Result<(), InvocationError> {
    match writer.write_one(search_row(result)?).await {
        None => Ok(()),
        Some(_) => {
            host::state_cas(STOPPED_KEY, None, Some(b"yes"));
            Err(InvocationError::Cancelled)
        }
    }
}

/// Writes `rows` to one stream and closes it. No rows, no stream.
async fn send(
    strategy: Option<&str>,
    rows: impl IntoIterator<Item = PluginSearchResult>,
) -> Result<(), InvocationError> {
    let mut writer = None;
    for result in rows {
        write(writer.get_or_insert_with(|| open(strategy)), result).await?;
    }
    Ok(())
}

/// The searches that push the host's bounds or break the contract:
///
/// - `refused-after <count>`: rows, and then an error that has none
/// - `wide <bytes>`: one row with a title of that size
/// - `endless`: rows for as long as the host takes them
/// - `second-stream`: two streams for one reply
/// - `open-stream`: a second stream while the first is open
/// - `unclosed`: a reply while its stream is open
/// - `rows-in-json`: rows left in the reply
/// - `named-strategy`: a strategy id in a search
async fn misbehave(
    query: &str,
) -> Result<Option<PluginResult<PluginSearchResponse>>, InvocationError> {
    let number = |text: &str| text.parse::<usize>().map_err(|_| InvocationError::Failed);
    let one = || [search::release(1)];
    let empty = || PluginResult::Ok(PluginSearchResponse::default());
    let answer = match query.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["refused-after", count] => {
            send(None, (0..number(count)?).map(search::release)).await?;
            search::refused()
        }
        ["wide", bytes] => {
            send(None, [search::bare("x".repeat(number(bytes)?))]).await?;
            empty()
        }
        ["endless"] => {
            send(None, (0..).map(search::release)).await?;
            empty()
        }
        ["second-stream"] => {
            send(None, one()).await?;
            send(None, one()).await?;
            empty()
        }
        ["open-stream"] => {
            let mut first = open(None);
            write(&mut first, search::release(1)).await?;
            let _second = open(None);
            empty()
        }
        ["unclosed"] => {
            let mut writer = open(None);
            write(&mut writer, search::release(1)).await?;
            std::mem::forget(writer);
            empty()
        }
        ["rows-in-json"] => PluginResult::Ok(PluginSearchResponse {
            results: one().into(),
            ..PluginSearchResponse::default()
        }),
        ["named-strategy"] => {
            send(Some("first"), one()).await?;
            empty()
        }
        _ => return Ok(None),
    };
    Ok(Some(answer))
}

impl Indexer {
    /// The rows and the event of one strategy. The queries that break the
    /// contract:
    ///
    /// - `unnamed`: rows without a strategy
    /// - `unknown`: rows of a strategy the plan does not have
    /// - `for <id>`: rows of another strategy
    /// - `unclosed`: an event while its stream is open
    /// - `rows-in-json`: rows left in the event
    /// - `no-event`: rows no event follows
    async fn plan_event(strategy: &str, query: &str) -> Result<(), InvocationError> {
        let (query, _gated) = wait_turn(query).await;
        let one = || [search::release(1)];
        let mut result = PluginResult::Ok(PluginSearchResponse::default());
        match query.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["unnamed"] => send(None, one()).await?,
            ["unknown"] => send(Some("unknown"), one()).await?,
            ["for", other] => send(Some(other), one()).await?,
            ["unclosed"] => {
                let mut writer = open(Some(strategy));
                write(&mut writer, search::release(1)).await?;
                std::mem::forget(writer);
            }
            ["rows-in-json"] => {
                result = PluginResult::Ok(PluginSearchResponse {
                    results: one().into(),
                    ..PluginSearchResponse::default()
                });
            }
            ["no-event"] => return send(Some(strategy), one()).await,
            _ => {
                result = search::answer(query).ok_or(InvocationError::Failed)?;
                send(Some(strategy), take_rows(&mut result)).await?;
            }
        }
        let event = encode!(&PluginSearchStrategyEvent {
            strategy_id: strategy.to_string(),
            result,
        })?;
        host::emit_strategy_event(event)
            .await
            .map_err(|_| InvocationError::Cancelled)
    }
}

impl Guest for Indexer {
    fn describe() -> Vec<u8> {
        // The tests bring the descriptor of the test indexer.
        Vec::new()
    }

    async fn search(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginSearchRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let (query, _gated) = wait_turn(&request.query).await;
        if let Some(answer) = misbehave(query).await? {
            return encode!(&answer);
        }
        let mut answer = search::answer(query).ok_or(InvocationError::Failed)?;
        send(None, take_rows(&mut answer)).await?;
        encode!(&answer)
    }

    async fn search_plan(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let plan: PluginSearchPlanRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let mut emitted_strategy_ids = Vec::new();
        for strategy in plan.strategies {
            Self::plan_event(&strategy.strategy_id, &strategy.request.query).await?;
            emitted_strategy_ids.push(strategy.strategy_id);
        }
        encode!(&PluginSearchPlanSummary {
            plan_id: plan.plan_id,
            emitted_strategy_ids,
        })
    }

    async fn action(request: Vec<u8>) -> Result<Vec<u8>, InvocationError> {
        let request: PluginActionRequest =
            serde_json::from_slice(&request).map_err(|_| InvocationError::InvalidResponse)?;
        let _gated = wait_turn(&request.action).await;
        encode!(&PluginResult::Ok(PluginActionResponse {
            payload: serde_json::json!({}),
        }))
    }
}

fn attribute(attribute: sdk::PluginReleaseAttribute) -> row::ReleaseAttribute {
    row::ReleaseAttribute {
        origin: match attribute.origin {
            sdk::PluginReleaseAttributeOrigin::Attribute => row::AttributeOrigin::Attribute,
            sdk::PluginReleaseAttributeOrigin::Element => row::AttributeOrigin::Element,
        },
        namespace: attribute.namespace,
        namespace_uri: attribute.namespace_uri,
        name: attribute.name,
        value: attribute.value,
    }
}

fn resource(resource: sdk::PluginHttpResource) -> row::HttpResource {
    row::HttpResource {
        transport: match resource.transport {
            sdk::HttpTransport::ProviderPage => row::HttpTransport::ProviderPage,
            sdk::HttpTransport::DirectFile => row::HttpTransport::DirectFile,
            sdk::HttpTransport::Hls => row::HttpTransport::Hls,
            sdk::HttpTransport::Dash => row::HttpTransport::Dash,
        },
        role: match resource.role {
            sdk::HttpResourceRole::Video => row::HttpResourceRole::Video,
            sdk::HttpResourceRole::Audio => row::HttpResourceRole::Audio,
            sdk::HttpResourceRole::Muxed => row::HttpResourceRole::Muxed,
            sdk::HttpResourceRole::Subtitle => row::HttpResourceRole::Subtitle,
            sdk::HttpResourceRole::Thumbnail => row::HttpResourceRole::Thumbnail,
        },
        url: resource.url,
        expires_at: resource.expires_at,
        headers: resource
            .headers
            .into_iter()
            .map(|header| row::HttpHeader {
                name: header.name,
                value: header.value,
            })
            .collect(),
        auth_ref: resource.auth_ref,
        size_bytes: resource.size_bytes,
        size_estimate: resource.size_estimate,
        validators: row::HttpValidators {
            etag: resource.validators.etag,
            last_modified: resource.validators.last_modified,
            checksum: resource.validators.checksum,
        },
        container: resource.container,
        video: resource.video.map(|track| row::HttpVideoTrack {
            codec: track.codec,
            width: track.width,
            height: track.height,
            fps: track.fps,
            bitrate: track.bitrate,
        }),
        audio: resource.audio.map(|track| row::HttpAudioTrack {
            codec: track.codec,
            language: track.language,
            role: track.role.map(|role| match role {
                sdk::HttpAudioRole::Original => row::HttpAudioRole::Original,
                sdk::HttpAudioRole::Dubbed => row::HttpAudioRole::Dubbed,
                sdk::HttpAudioRole::AudioDescription => row::HttpAudioRole::AudioDescription,
                sdk::HttpAudioRole::Commentary => row::HttpAudioRole::Commentary,
            }),
            channels: track.channels,
            bitrate: track.bitrate,
        }),
        subtitle: resource.subtitle.map(|track| row::HttpSubtitleTrack {
            language: track.language,
            role: track.role.map(|role| match role {
                sdk::HttpSubtitleRole::Normal => row::HttpSubtitleRole::Normal,
                sdk::HttpSubtitleRole::Sdh => row::HttpSubtitleRole::Sdh,
                sdk::HttpSubtitleRole::Forced => row::HttpSubtitleRole::Forced,
            }),
            format: track.format,
        }),
        separate_tracks: resource.separate_tracks,
        range_support: match resource.range_support {
            sdk::HttpRangeSupport::KnownYes => row::HttpRangeSupport::KnownYes,
            sdk::HttpRangeSupport::KnownNo => row::HttpRangeSupport::KnownNo,
            sdk::HttpRangeSupport::Unknown => row::HttpRangeSupport::Unknown,
        },
    }
}

fn http_release(release: sdk::PluginHttpRelease) -> row::HttpRelease {
    row::HttpRelease {
        provider: release.provider,
        item_id: release.item_id,
        page_url: release.page_url,
        duration_seconds: release.duration_seconds,
        channel: release.channel.map(|channel| row::HttpChannel {
            id: channel.id,
            name: channel.name,
        }),
        availability: match release.availability {
            sdk::HttpAvailability::Available => row::HttpAvailability::Available,
            sdk::HttpAvailability::Expired => row::HttpAvailability::Expired,
            sdk::HttpAvailability::GeoRestricted => row::HttpAvailability::GeoRestricted,
            sdk::HttpAvailability::AuthRequired => row::HttpAvailability::AuthRequired,
            sdk::HttpAvailability::Drm => row::HttpAvailability::Drm,
            sdk::HttpAvailability::Removed => row::HttpAvailability::Removed,
            sdk::HttpAvailability::Live => row::HttpAvailability::Live,
            sdk::HttpAvailability::Upcoming => row::HttpAvailability::Upcoming,
            sdk::HttpAvailability::Unknown => row::HttpAvailability::Unknown,
        },
        rights_window: release.rights_window.map(|window| row::HttpRightsWindow {
            starts_at: window.starts_at,
            ends_at: window.ends_at,
        }),
        playlist: release.playlist.map(|position| row::HttpPlaylistPosition {
            id: position.id,
            index: position.index,
            count: position.count,
        }),
        resources: release.resources.into_iter().map(resource).collect(),
        resolve: release.resolve.map(|resolve| row::HttpResolve {
            action: resolve.action,
            ttl_seconds: resolve.ttl_seconds,
        }),
    }
}

/// The fixture's numbers are all finite.
fn search_row(result: PluginSearchResult) -> Result<row::SearchRow, InvocationError> {
    Ok(row::SearchRow {
        title: result.title,
        attributes: result.attributes.into_iter().map(attribute).collect(),
        link: result.link,
        download_url: result.download_url,
        size_bytes: result.size_bytes,
        published_at: result.published_at,
        grabs: result.grabs,
        languages: result.languages,
        thumbs_up: result.thumbs_up,
        thumbs_down: result.thumbs_down,
        subtitles: result.subtitles,
        password_hint: result.password_hint,
        protected: result.protected,
        provider_extra: result
            .provider_extra
            .into_iter()
            .map(|(key, value)| {
                serde_json::to_string(&value)
                    .map(|json| row::ExtraValue { key, json })
                    .map_err(|_| InvocationError::Failed)
            })
            .collect::<Result<_, _>>()?,
        guid: result.guid,
        info_url: result.info_url,
        source_kind: result.source_kind.map(|kind| match kind {
            sdk::IndexerSourceKind::Generic => row::SourceKind::Generic,
            sdk::IndexerSourceKind::Usenet => row::SourceKind::Usenet,
            sdk::IndexerSourceKind::Torrent => row::SourceKind::Torrent,
            sdk::IndexerSourceKind::Http => row::SourceKind::Http,
        }),
        protocol: result.protocol.map(|protocol| match protocol {
            sdk::IndexerProtocol::Usenet => row::Protocol::Usenet,
            sdk::IndexerProtocol::Torrent => row::Protocol::Torrent,
            sdk::IndexerProtocol::Http => row::Protocol::Http,
            sdk::IndexerProtocol::Mixed => row::Protocol::Mixed,
            sdk::IndexerProtocol::Unknown => row::Protocol::Unknown,
        }),
        external_ids: result
            .external_ids
            .into_iter()
            .map(|(key, value)| row::ExternalId { key, value })
            .collect(),
        categories: result.categories,
        provider_categories: result.provider_categories,
        magnet_url: result.magnet_url,
        info_hash_v1: result.info_hash_v1,
        info_hash_v2: result.info_hash_v2,
        seeders: result.seeders,
        peers: result.peers,
        leechers: result.leechers,
        download_volume_factor: result.download_volume_factor,
        upload_volume_factor: result.upload_volume_factor,
        origin: result.origin,
        source: result.source,
        container: result.container,
        codec: result.codec,
        resolution: result.resolution,
        indexer_flags: result.indexer_flags,
        comment_url: result.comment_url,
        minimum_seed_ratio: result.minimum_seed_ratio,
        minimum_seed_time_minutes: result.minimum_seed_time_minutes,
        season_pack_seed_ratio: result.season_pack_seed_ratio,
        season_pack_seed_time_minutes: result.season_pack_seed_time_minutes,
        http: result.http.map(http_release),
    })
}

export!(Indexer);
