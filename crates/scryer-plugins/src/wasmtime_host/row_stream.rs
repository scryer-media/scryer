//! The rows of a search as an indexer of contract 1.3 sends them: typed
//! records on a stream, one at a time.
//!
//! The component hands over the read end of a stream before each reply or
//! strategy event that has rows ([`contract::results::Host`]). One consumer
//! reads it, a row per poll, and converts each row before it takes the next, so
//! the component is never more than a row ahead of the host. The converted rows
//! are kept in the store's [`RowInbox`] until their reply or event claims them.
//! An invocation that ends first takes them with it.
//!
//! The host holds the component to the contract's order. A breach is a
//! [`RowsRefusal`], which traps the component and ends the invocation;
//! [`RowsRefusal::of`] finds it in the call's error.

use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

use scryer_application::{IndexerSearchResult, PluginFailureReason};
use scryer_codec::json;
use scryer_plugin_sdk as sdk;
use wasmtime::component::{
    Access, HasSelf, Linker, Source, StreamConsumer, StreamReader, StreamResult,
};
use wasmtime::{StoreContextMut, Trap};

use super::component_host::ComponentCtx;
use crate::search_rows::RowContext;

mod contract {
    wasmtime::component::bindgen!({
        inline: "
            package scryer:indexer-rows;

            world search-rows {
                import scryer:indexer/results@1.3.0;
            }
        ",
        path: ["wit/payload-v1.0.0", "wit/indexer-v1.1.0", "wit/indexer-v1.3.0"],
        imports: {
            "scryer:indexer/results.accept-rows": store | trappable,
        },
    });

    pub(super) use self::scryer::indexer1_3_0::results;
}

use contract::results::{self as wit, SearchRow};

/// The import only an indexer of contract 1.3 has.
pub(super) const RESULTS_IMPORT: &str = "scryer:indexer/results@1.3.0";

/// How an indexer broke the contract of its row stream, or went past a bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowsRefusal {
    /// Rows outside a `search` or a `search-plan`.
    NotSearching,
    /// A second stream for one reply or event.
    SecondStream,
    /// A stream, a reply or an event while a stream was still open.
    StreamOpen,
    /// The reply or event carries rows in its JSON.
    RowsInJson,
    /// The stream names a strategy in a `search`; or in a `search-plan` none,
    /// one the plan does not have, or another than the event that followed.
    WrongStrategy,
    /// The plan ended with rows no event claimed.
    Unclaimed,
    /// An extra value of a row is not a JSON document.
    InvalidExtra,
    /// More rows on one stream than [`RowLimits::rows`].
    TooManyRows,
    /// More bytes on one stream than [`RowLimits::bytes`].
    TooManyBytes,
}

impl RowsRefusal {
    /// The refusal that ended a call, if one did.
    pub(super) fn of(error: &wasmtime::Error) -> Option<Self> {
        error.downcast_ref::<Self>().copied()
    }

    pub(crate) const fn reason(self) -> PluginFailureReason {
        match self {
            Self::NotSearching
            | Self::SecondStream
            | Self::StreamOpen
            | Self::RowsInJson
            | Self::WrongStrategy
            | Self::Unclaimed
            | Self::InvalidExtra => PluginFailureReason::HostFailure,
            Self::TooManyRows | Self::TooManyBytes => PluginFailureReason::ResourceLimit,
        }
    }
}

impl fmt::Display for RowsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotSearching => "the plugin sent search rows outside a search",
            Self::SecondStream => "the plugin sent a second stream of rows for one answer",
            Self::StreamOpen => "the plugin left a stream of rows open",
            Self::RowsInJson => "the plugin left rows in the JSON of its answer",
            Self::WrongStrategy => "the plugin sent rows for another strategy",
            Self::Unclaimed => "the plugin sent rows without an answer",
            Self::InvalidExtra => "the plugin sent a row with an unreadable extra value",
            Self::TooManyRows => "the plugin sent more rows than one answer may have",
            Self::TooManyBytes => "the plugin sent more row data than one answer may have",
        })
    }
}

impl std::error::Error for RowsRefusal {}

/// The bounds of one stream.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowLimits {
    pub(crate) rows: usize,
    /// Counted by [`row_weight`]. A single row is bounded by what its stream
    /// has left, before the host copies any of its text or lists.
    pub(crate) bytes: usize,
}

impl RowLimits {
    /// As many rows as the JSON of a reply may have items, and as many bytes
    /// as the host accepts of one provider response.
    pub(crate) const fn for_responses_of(max_response_bytes: usize) -> Self {
        Self {
            rows: json::Limits::DEFAULT.max_items,
            bytes: max_response_bytes,
        }
    }
}

/// Which strategies the running export may send rows for.
pub(crate) enum RowStrategies {
    /// A `search`: its rows name none.
    Search,
    /// A `search-plan`: each stream names one of these.
    Plan(Vec<String>),
}

impl RowStrategies {
    fn allow(&self, strategy: Option<&str>) -> bool {
        match (self, strategy) {
            (Self::Search, None) => true,
            (Self::Plan(ids), Some(strategy)) => ids.iter().any(|id| id == strategy),
            (Self::Search, Some(_)) | (Self::Plan(_), None) => false,
        }
    }
}

/// What a running `search` or `search-plan` does with its rows.
pub(crate) struct RowScope {
    pub(crate) context: Arc<RowContext>,
    pub(crate) strategies: RowStrategies,
    pub(crate) limits: RowLimits,
}

/// A reply or a strategy event, with the rows sent ahead of it.
#[derive(Debug)]
pub(crate) struct ComponentReply {
    pub(crate) json: Vec<u8>,
    pub(crate) rows: ReplyRows,
}

impl ComponentReply {
    /// How much the component sent for it.
    pub(crate) fn bytes(&self) -> usize {
        let rows = match &self.rows {
            ReplyRows::InJson | ReplyRows::Streamed(None) => 0,
            ReplyRows::Streamed(Some(rows)) => rows.bytes,
        };
        self.json.len().saturating_add(rows)
    }
}

/// Where the rows of a reply or an event are.
#[derive(Debug)]
pub(crate) enum ReplyRows {
    /// In its JSON, up to contract 1.2.
    InJson,
    /// Ahead of it on a stream, if it has any.
    Streamed(Option<StreamedRows>),
}

#[derive(Debug)]
pub(crate) struct StreamedRows {
    pub(crate) strategy: Option<String>,
    pub(crate) rows: Vec<IndexerSearchResult>,
    bytes: usize,
}

/// The rows a component has sent and no reply or event has claimed.
pub(super) struct RowInbox {
    /// The component speaks 1.3, so its rows are never in JSON.
    streamed: bool,
    scope: Option<RowScope>,
    pending: Option<PendingRows>,
}

struct PendingRows {
    rows: StreamedRows,
    open: Arc<AtomicBool>,
}

impl RowInbox {
    pub(super) const fn new(streamed: bool) -> Self {
        Self {
            streamed,
            scope: None,
            pending: None,
        }
    }

    pub(super) fn begin(&mut self, scope: Option<RowScope>) {
        self.scope = scope;
        self.pending = None;
    }

    /// Discards what the finished operation left.
    pub(super) fn end(&mut self) {
        self.begin(None);
    }

    fn accept(&mut self, strategy: Option<String>) -> Result<Arc<AtomicBool>, RowsRefusal> {
        let scope = self.scope.as_ref().ok_or(RowsRefusal::NotSearching)?;
        if let Some(pending) = &self.pending {
            return Err(if pending.open.load(Ordering::Relaxed) {
                RowsRefusal::StreamOpen
            } else {
                RowsRefusal::SecondStream
            });
        }
        if !scope.strategies.allow(strategy.as_deref()) {
            return Err(RowsRefusal::WrongStrategy);
        }
        let open = Arc::new(AtomicBool::new(true));
        self.pending = Some(PendingRows {
            rows: StreamedRows {
                strategy,
                rows: Vec::new(),
                bytes: 0,
            },
            open: Arc::clone(&open),
        });
        Ok(open)
    }

    /// The bytes the stream of `open` may still carry, or `None` once nothing
    /// waits for its rows.
    fn bytes_left(&self, open: &Arc<AtomicBool>) -> Option<usize> {
        let limits = self.scope.as_ref()?.limits;
        let pending = self
            .pending
            .as_ref()
            .filter(|pending| Arc::ptr_eq(&pending.open, open))?;
        Some(limits.bytes.saturating_sub(pending.rows.bytes))
    }

    /// Takes a row of the pending stream.
    fn take(&mut self, row: SearchRow) -> Result<(), RowsRefusal> {
        let (Some(scope), Some(pending)) = (&self.scope, &mut self.pending) else {
            return Err(RowsRefusal::NotSearching);
        };
        let pending = &mut pending.rows;
        if pending.rows.len() >= scope.limits.rows {
            return Err(RowsRefusal::TooManyRows);
        }
        let bytes = pending.bytes.saturating_add(row_weight(&row));
        if bytes > scope.limits.bytes {
            return Err(RowsRefusal::TooManyBytes);
        }
        pending.bytes = bytes;
        pending.rows.push(scope.context.result(sdk_row(row)?));
        Ok(())
    }

    /// The rows of the reply or event that just arrived.
    pub(super) fn claim(&mut self) -> Result<ReplyRows, RowsRefusal> {
        if !self.streamed {
            return Ok(ReplyRows::InJson);
        }
        let Some(pending) = self.pending.take() else {
            return Ok(ReplyRows::Streamed(None));
        };
        if pending.open.load(Ordering::Relaxed) {
            return Err(RowsRefusal::StreamOpen);
        }
        Ok(ReplyRows::Streamed(Some(pending.rows)))
    }

    /// Checks that a finished plan left no rows behind.
    pub(super) fn settled(&mut self) -> Result<(), RowsRefusal> {
        match self.claim()? {
            ReplyRows::InJson | ReplyRows::Streamed(None) => Ok(()),
            ReplyRows::Streamed(Some(_)) => Err(RowsRefusal::Unclaimed),
        }
    }
}

/// Reads one row per poll.
struct RowReader {
    open: Arc<AtomicBool>,
}

/// Wasmtime drops the consumer when either end of the stream closes.
impl Drop for RowReader {
    fn drop(&mut self) {
        self.open.store(false, Ordering::Relaxed);
    }
}

impl StreamConsumer<ComponentCtx> for RowReader {
    type Item = SearchRow;

    fn poll_consume(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        mut store: StoreContextMut<'_, ComponentCtx>,
        mut source: Source<'_, SearchRow>,
        _finish: bool,
    ) -> Poll<wasmtime::Result<StreamResult>> {
        // Leaving the stream tells the component to stop: its write finds the
        // read end gone.
        if store.data().search_cancelled() {
            return Poll::Ready(Ok(StreamResult::Dropped));
        }
        let Some(left) = store.data_mut().rows().bytes_left(&self.open) else {
            return Poll::Ready(Ok(StreamResult::Dropped));
        };
        // The fuel bounds what is copied out of the component for this row.
        // Wasmtime starts every read with the store's own amount.
        let fuel = store.hostcall_fuel();
        store.set_hostcall_fuel(left.min(fuel));
        let mut row = None;
        let read = source.read(&mut store, &mut row);
        store.set_hostcall_fuel(fuel);
        if let Err(error) = read {
            return Poll::Ready(Err(match error.downcast_ref::<Trap>() {
                Some(Trap::HostcallFuelExhausted) => RowsRefusal::TooManyBytes.into(),
                _ => error,
            }));
        }
        if let Some(row) = row {
            store.data_mut().rows().take(row)?;
        }
        Poll::Ready(Ok(StreamResult::Completed))
    }
}

pub(super) fn add_to_linker(linker: &mut Linker<ComponentCtx>) -> wasmtime::Result<()> {
    wit::add_to_linker::<ComponentCtx, HasSelf<ComponentCtx>>(linker, |ctx| ctx)
}

impl wit::Host for ComponentCtx {}

impl wit::HostWithStore<ComponentCtx> for HasSelf<ComponentCtx> {
    fn accept_rows(
        mut store: Access<'_, ComponentCtx, Self>,
        strategy: Option<String>,
        rows: StreamReader<SearchRow>,
    ) -> wasmtime::Result<()> {
        let open = store.get().rows().accept(strategy)?;
        rows.pipe(&mut store, RowReader { open })
    }
}

// ---------------------------------------------------------------------------
// The size of a row
// ---------------------------------------------------------------------------

/// The bytes a row holds: the record itself, its text, and the elements of its
/// lists.
fn row_weight(row: &SearchRow) -> usize {
    fn text(value: &Option<String>) -> usize {
        value.as_ref().map_or(0, String::len)
    }
    fn list<T>(items: &[T], weight: impl Fn(&T) -> usize) -> usize {
        size_of_val(items) + items.iter().map(weight).sum::<usize>()
    }
    let texts = [
        &row.link,
        &row.download_url,
        &row.published_at,
        &row.password_hint,
        &row.guid,
        &row.info_url,
        &row.magnet_url,
        &row.info_hash_v1,
        &row.info_hash_v2,
        &row.origin,
        &row.source,
        &row.container,
        &row.codec,
        &row.resolution,
        &row.comment_url,
    ];
    let names = [
        &row.languages,
        &row.subtitles,
        &row.categories,
        &row.provider_categories,
        &row.indexer_flags,
    ];
    let http = row.http.as_ref().map_or(0, |release| {
        release.provider.len()
            + release.item_id.len()
            + release.page_url.len()
            + release
                .channel
                .as_ref()
                .map_or(0, |channel| text(&channel.id) + channel.name.len())
            + release
                .rights_window
                .as_ref()
                .map_or(0, |window| text(&window.starts_at) + text(&window.ends_at))
            + release
                .playlist
                .as_ref()
                .map_or(0, |position| position.id.len())
            + release
                .resolve
                .as_ref()
                .map_or(0, |resolve| resolve.action.len())
            + list(&release.resources, |resource| {
                resource.url.len()
                    + text(&resource.expires_at)
                    + text(&resource.auth_ref)
                    + text(&resource.container)
                    + text(&resource.validators.etag)
                    + text(&resource.validators.last_modified)
                    + text(&resource.validators.checksum)
                    + resource
                        .video
                        .as_ref()
                        .map_or(0, |track| text(&track.codec))
                    + resource
                        .audio
                        .as_ref()
                        .map_or(0, |track| text(&track.codec) + text(&track.language))
                    + resource
                        .subtitle
                        .as_ref()
                        .map_or(0, |track| text(&track.language) + text(&track.format))
                    + list(&resource.headers, |header| {
                        header.name.len() + header.value.len()
                    })
            })
    });
    size_of::<SearchRow>()
        + row.title.len()
        + texts.into_iter().map(text).sum::<usize>()
        + names
            .into_iter()
            .map(|names| list(names, String::len))
            .sum::<usize>()
        + list(&row.attributes, |attribute| {
            text(&attribute.namespace)
                + text(&attribute.namespace_uri)
                + attribute.name.len()
                + attribute.value.len()
        })
        + list(&row.provider_extra, |extra| {
            extra.key.len() + extra.json.len()
        })
        + list(&row.external_ids, |id| id.key.len() + id.value.len())
        + http
}

// ---------------------------------------------------------------------------
// The record as the SDK's row
// ---------------------------------------------------------------------------

fn sdk_row(row: SearchRow) -> Result<sdk::PluginSearchResult, RowsRefusal> {
    // JSON has no form for a number that is not finite; it is absent there.
    let finite = |value: Option<f64>| value.filter(|value| value.is_finite());
    Ok(sdk::PluginSearchResult {
        title: row.title,
        attributes: row.attributes.into_iter().map(sdk_attribute).collect(),
        link: row.link,
        download_url: row.download_url,
        size_bytes: row.size_bytes,
        published_at: row.published_at,
        grabs: row.grabs,
        languages: row.languages,
        thumbs_up: row.thumbs_up,
        thumbs_down: row.thumbs_down,
        subtitles: row.subtitles,
        password_hint: row.password_hint,
        protected: row.protected,
        provider_extra: row
            .provider_extra
            .into_iter()
            .map(|extra| {
                json::from_str(&extra.json)
                    .map(|value| (extra.key, value))
                    .map_err(|_| RowsRefusal::InvalidExtra)
            })
            .collect::<Result<_, _>>()?,
        guid: row.guid,
        info_url: row.info_url,
        source_kind: row.source_kind.map(|kind| match kind {
            wit::SourceKind::Generic => sdk::IndexerSourceKind::Generic,
            wit::SourceKind::Usenet => sdk::IndexerSourceKind::Usenet,
            wit::SourceKind::Torrent => sdk::IndexerSourceKind::Torrent,
            wit::SourceKind::Http => sdk::IndexerSourceKind::Http,
        }),
        protocol: row.protocol.map(|protocol| match protocol {
            wit::Protocol::Usenet => sdk::IndexerProtocol::Usenet,
            wit::Protocol::Torrent => sdk::IndexerProtocol::Torrent,
            wit::Protocol::Http => sdk::IndexerProtocol::Http,
            wit::Protocol::Mixed => sdk::IndexerProtocol::Mixed,
            wit::Protocol::Unknown => sdk::IndexerProtocol::Unknown,
        }),
        external_ids: row
            .external_ids
            .into_iter()
            .map(|id| (id.key, id.value))
            .collect(),
        categories: row.categories,
        provider_categories: row.provider_categories,
        magnet_url: row.magnet_url,
        info_hash_v1: row.info_hash_v1,
        info_hash_v2: row.info_hash_v2,
        seeders: row.seeders,
        peers: row.peers,
        leechers: row.leechers,
        download_volume_factor: finite(row.download_volume_factor),
        upload_volume_factor: finite(row.upload_volume_factor),
        origin: row.origin,
        source: row.source,
        container: row.container,
        codec: row.codec,
        resolution: row.resolution,
        indexer_flags: row.indexer_flags,
        comment_url: row.comment_url,
        minimum_seed_ratio: finite(row.minimum_seed_ratio),
        minimum_seed_time_minutes: row.minimum_seed_time_minutes,
        season_pack_seed_ratio: finite(row.season_pack_seed_ratio),
        season_pack_seed_time_minutes: row.season_pack_seed_time_minutes,
        http: row.http.map(sdk_http_release),
    })
}

fn sdk_attribute(attribute: wit::ReleaseAttribute) -> sdk::PluginReleaseAttribute {
    sdk::PluginReleaseAttribute {
        origin: match attribute.origin {
            wit::AttributeOrigin::Attribute => sdk::PluginReleaseAttributeOrigin::Attribute,
            wit::AttributeOrigin::Element => sdk::PluginReleaseAttributeOrigin::Element,
        },
        namespace: attribute.namespace,
        namespace_uri: attribute.namespace_uri,
        name: attribute.name,
        value: attribute.value,
    }
}

fn sdk_http_release(release: wit::HttpRelease) -> sdk::PluginHttpRelease {
    sdk::PluginHttpRelease {
        provider: release.provider,
        item_id: release.item_id,
        page_url: release.page_url,
        duration_seconds: release.duration_seconds,
        channel: release.channel.map(|channel| sdk::PluginHttpChannel {
            id: channel.id,
            name: channel.name,
        }),
        availability: match release.availability {
            wit::HttpAvailability::Available => sdk::HttpAvailability::Available,
            wit::HttpAvailability::Expired => sdk::HttpAvailability::Expired,
            wit::HttpAvailability::GeoRestricted => sdk::HttpAvailability::GeoRestricted,
            wit::HttpAvailability::AuthRequired => sdk::HttpAvailability::AuthRequired,
            wit::HttpAvailability::Drm => sdk::HttpAvailability::Drm,
            wit::HttpAvailability::Removed => sdk::HttpAvailability::Removed,
            wit::HttpAvailability::Live => sdk::HttpAvailability::Live,
            wit::HttpAvailability::Upcoming => sdk::HttpAvailability::Upcoming,
            wit::HttpAvailability::Unknown => sdk::HttpAvailability::Unknown,
        },
        rights_window: release
            .rights_window
            .map(|window| sdk::PluginHttpRightsWindow {
                starts_at: window.starts_at,
                ends_at: window.ends_at,
            }),
        playlist: release
            .playlist
            .map(|position| sdk::PluginHttpPlaylistPosition {
                id: position.id,
                index: position.index,
                count: position.count,
            }),
        resources: release.resources.into_iter().map(sdk_resource).collect(),
        resolve: release.resolve.map(|resolve| sdk::PluginHttpResolve {
            action: resolve.action,
            ttl_seconds: resolve.ttl_seconds,
        }),
    }
}

fn sdk_resource(resource: wit::HttpResource) -> sdk::PluginHttpResource {
    sdk::PluginHttpResource {
        transport: match resource.transport {
            wit::HttpTransport::ProviderPage => sdk::HttpTransport::ProviderPage,
            wit::HttpTransport::DirectFile => sdk::HttpTransport::DirectFile,
            wit::HttpTransport::Hls => sdk::HttpTransport::Hls,
            wit::HttpTransport::Dash => sdk::HttpTransport::Dash,
        },
        role: match resource.role {
            wit::HttpResourceRole::Video => sdk::HttpResourceRole::Video,
            wit::HttpResourceRole::Audio => sdk::HttpResourceRole::Audio,
            wit::HttpResourceRole::Muxed => sdk::HttpResourceRole::Muxed,
            wit::HttpResourceRole::Subtitle => sdk::HttpResourceRole::Subtitle,
            wit::HttpResourceRole::Thumbnail => sdk::HttpResourceRole::Thumbnail,
        },
        url: resource.url,
        expires_at: resource.expires_at,
        headers: resource
            .headers
            .into_iter()
            .map(|header| sdk::PluginHttpHeader {
                name: header.name,
                value: header.value,
            })
            .collect(),
        auth_ref: resource.auth_ref,
        size_bytes: resource.size_bytes,
        size_estimate: resource.size_estimate,
        validators: sdk::PluginHttpValidators {
            etag: resource.validators.etag,
            last_modified: resource.validators.last_modified,
            checksum: resource.validators.checksum,
        },
        container: resource.container,
        video: resource.video.map(|track| sdk::PluginHttpVideoTrack {
            codec: track.codec,
            width: track.width,
            height: track.height,
            fps: track.fps.filter(|fps| fps.is_finite()),
            bitrate: track.bitrate,
        }),
        audio: resource.audio.map(|track| sdk::PluginHttpAudioTrack {
            codec: track.codec,
            language: track.language,
            role: track.role.map(|role| match role {
                wit::HttpAudioRole::Original => sdk::HttpAudioRole::Original,
                wit::HttpAudioRole::Dubbed => sdk::HttpAudioRole::Dubbed,
                wit::HttpAudioRole::AudioDescription => sdk::HttpAudioRole::AudioDescription,
                wit::HttpAudioRole::Commentary => sdk::HttpAudioRole::Commentary,
            }),
            channels: track.channels,
            bitrate: track.bitrate,
        }),
        subtitle: resource.subtitle.map(|track| sdk::PluginHttpSubtitleTrack {
            language: track.language,
            role: track.role.map(|role| match role {
                wit::HttpSubtitleRole::Normal => sdk::HttpSubtitleRole::Normal,
                wit::HttpSubtitleRole::Sdh => sdk::HttpSubtitleRole::Sdh,
                wit::HttpSubtitleRole::Forced => sdk::HttpSubtitleRole::Forced,
            }),
            format: track.format,
        }),
        separate_tracks: resource.separate_tracks,
        range_support: match resource.range_support {
            wit::HttpRangeSupport::KnownYes => sdk::HttpRangeSupport::KnownYes,
            wit::HttpRangeSupport::KnownNo => sdk::HttpRangeSupport::KnownNo,
            wit::HttpRangeSupport::Unknown => sdk::HttpRangeSupport::Unknown,
        },
    }
}

#[cfg(test)]
mod tests {
    /// The contract is published with the plugin development kit, which carries
    /// its own copy. An edit here alone would make the two differ.
    #[test]
    fn the_contract_file_is_the_published_one() {
        let contract = include_bytes!("../../wit/indexer-v1.3.0/indexer.wit");
        assert_eq!(
            blake3::hash(contract).to_hex().as_str(),
            "caaebce70c596a518bd75edaaa8c9b3748970564f741a0dcdb37b62194b7be99"
        );
    }
}
