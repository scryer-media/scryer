mod http;
mod infinidysk;
mod nzbget;
mod router;
mod sabnzbd;
pub mod torbox;
pub mod weaver;
pub mod weaver_graphql;
#[cfg(test)]
mod weaver_link_tests;
pub mod weaver_subscription;
pub mod weaver_supervisor;

use std::io::{BufRead, BufReader as StdBufReader, Cursor, Read, Write};
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use quick_xml::Reader;
use quick_xml::events::Event;
use scryer_application::disk::{Disk, DiskFile, Open, Remove};
use scryer_application::{
    AppError, AppResult, ArtifactBytes, DownloadClientAddRequest, ResolvedDownloadArtifact,
    StagedNzbRef, StagedNzbStore, enforce_nzb_category_gate,
};
use scryer_domain::MediaFacet;
use serde_json::{Value, json};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub use http::HttpDownloadClient;
pub use infinidysk::InfinidyskDownloadClient;
pub use nzbget::NzbgetDownloadClient;
pub use router::{
    PrioritizedDownloadClientRouter, describe_download_client_router_metrics,
    download_client_feedback_timeout,
};
pub use sabnzbd::SabnzbdDownloadClient;
pub use weaver::WeaverDownloadClient;
pub use weaver_subscription::{WeaverSubscriptionBridgeClient, start_weaver_subscription_bridge};
pub use weaver_supervisor::start_weaver_bridge_supervisor;

const MAX_NZB_BYTES: u64 = 32 * 1024 * 1024;
const STAGED_NZB_ZSTD_LEVEL: i32 = 3;

/// Bring the long-lived state of the clients that keep it (the HTTP
/// downloader's engine, the TorBox client's runtime) in line with a saved
/// configuration.
pub(crate) fn apply_saved_http_config(config: &scryer_domain::DownloadClientConfig) {
    http::apply_saved_config(config);
    torbox::client::apply_saved_config(config);
}

/// Stop the long-lived state of a deleted configuration.
pub(crate) fn forget_http_engine(config_id: &str) {
    http::forget_engine(config_id);
    torbox::client::forget_runtime(config_id);
}

/// The HTTP client a native (non-plugin) download client should use.
///
/// Native clients — NZBGet, SABnzbd, Weaver — build their own reqwest client
/// rather than going through the plugin HTTP host, so this is where an assigned
/// proxy has to be honoured for them.
///
/// * No proxy — the ordinary shared client.
/// * Transport or tunnel — the proxied client. A tunnel currently fails here,
///   which is deliberate: the client is not constructed at all rather than
///   constructed unproxied.
/// * Challenge solver — a documented no-op. The solve/replay flow lives only in
///   the plugin HTTP host, and a native client has no guest to replay for, so
///   the assignment carries no transport meaning. It warns rather than failing,
///   because the operator may legitimately have one proxy row shared between an
///   indexer (where the solver works) and a client (where it does not).
pub(crate) fn native_download_client_http_client(
    client_name: &str,
    proxy_config: Option<&scryer_domain::ProxyConfig>,
) -> AppResult<reqwest::Client> {
    let Some(proxy_config) = proxy_config else {
        return Ok(scryer_outbound_http::generic_reqwest_client());
    };
    if proxy_config.is_challenge_solver() {
        tracing::warn!(
            download_client = client_name,
            proxy_config_id = proxy_config.id.as_str(),
            proxy = proxy_config.name.as_str(),
            "challenge-solver proxies do not carry download client traffic; this assignment has no effect"
        );
        return Ok(scryer_outbound_http::generic_reqwest_client());
    }
    scryer_application::transport_proxy::transport_proxied_reqwest_client(proxy_config, "").map_err(
        |message| {
            scryer_application::transport_proxy::record_transport_proxy_failure(
                proxy_config,
                &message,
            );
            AppError::validation_refused(
                crate::error_reasons::ACQUISITION_TRANSPORT_PROXY_INVALID,
                message,
            )
        },
    )
}

#[derive(Clone, Default)]
pub struct BuiltinDownloadClientConnectionTester;

#[async_trait]
impl scryer_application::BuiltinDownloadClientConnectionTester
    for BuiltinDownloadClientConnectionTester
{
    async fn test_connection(
        &self,
        client_type: &str,
        config_json: &str,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<()> {
        let client_type = client_type.trim().to_lowercase();
        if client_type == "http" {
            // A local directory, not a server: nothing to dial.
            return http::test_http_download_dir(config_json).await;
        }
        if client_type == torbox::client::CLIENT_TYPE {
            // TorBox's own host and a local directory: no host setting.
            let http_client = native_download_client_http_client(&client_type, proxy_config)?;
            return torbox::client::test_unsaved_config(config_json, http_client).await;
        }
        let config = parse_download_client_config_json(config_json)?;
        let base_url = resolve_download_client_base_url(&config).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED,
                "cannot compute base URL from config - host is required",
            )
        })?;
        validate_test_flight_url(&base_url)?;
        // The test has to dial the way live traffic will, or it proves nothing
        // about a proxied client.
        let http_client = native_download_client_http_client(&client_type, proxy_config)?;

        match client_type.as_str() {
            "nzbget" => {
                let username = read_config_string(&config, &["username"]);
                let password = read_config_string(&config, &["password"]);
                NzbgetDownloadClient::new(base_url, username, password, "SCORE".to_string())
                    .with_http_client(http_client)
                    .test_connection()
                    .await?;
            }
            "sabnzbd" => {
                let api_key = read_config_string(&config, &["api_key", "apiKey", "apikey"]);
                let username = read_config_string(&config, &["username"]);
                let password = read_config_string(&config, &["password"]);
                if api_key.is_none() && (username.is_none() || password.is_none()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED,
                        "sabnzbd requires an API key or username/password",
                    ));
                }
                SabnzbdDownloadClient::with_auth(base_url, api_key, username, password)
                    .with_http_client(http_client)
                    .test_connection()
                    .await?;
            }
            "weaver" => {
                let api_key = read_config_string(&config, &["api_key", "apiKey", "apikey"]);
                WeaverDownloadClient::new(base_url, api_key)
                    .with_http_client(http_client)
                    .test_connection()
                    .await?;
            }
            infinidysk::CLIENT_TYPE => {
                let api_key = infinidysk::api_key_for_test(&config)?;
                InfinidyskDownloadClient::new(base_url, api_key)
                    .with_http_client(http_client)
                    .test_connection()
                    .await?;
            }
            _ => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::ACQUISITION_CONNECTION_TEST_UNSUPPORTED,
                    format!("test connection is not supported for client type '{client_type}'"),
                ));
            }
        }

        Ok(())
    }

    async fn test_linked_weaver(
        &self,
        config_json: &str,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
        access: scryer_application::weaver_link::WeaverLinkAccess,
    ) -> AppResult<()> {
        let config = parse_download_client_config_json(config_json)?;
        let base_url = resolve_download_client_base_url(&config).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED,
                "cannot compute base URL from config - host is required",
            )
        })?;
        validate_test_flight_url(&base_url)?;
        WeaverDownloadClient::new(base_url, None)
            .with_http_client(native_download_client_http_client("weaver", proxy_config)?)
            .with_link(access)
            .test_connection()
            .await?;
        Ok(())
    }
}

/// Compute a base URL from host/port/use_ssl/url_base in a config_json string.
/// Public for use by the GraphQL mapper layer.
pub fn resolve_base_url_from_config_json(config_json: &str) -> Option<String> {
    let parsed = parse_download_client_config_json(config_json).ok()?;
    resolve_download_client_base_url(&parsed)
}

fn validate_test_flight_url(raw: &str) -> AppResult<()> {
    let url = url::Url::parse(raw).map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID,
            format!("invalid URL: {error}"),
        )
    })?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED,
            "URL must use http or https",
        ));
    }
    if url.host_str().is_none() {
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED,
            "URL must include a host",
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN,
            "URL must not include embedded credentials",
        ));
    }
    Ok(())
}

fn parse_download_client_config_json(raw: &str) -> AppResult<Value> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(json!({}));
    }
    scryer_codec::json::from_str::<Value>(trimmed).map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID,
            format!("invalid download client config JSON: {error}"),
        )
    })
}

fn read_config_string(config: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(value) = config.get(*key).and_then(Value::as_str) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn read_config_bool(config: &Value, keys: &[&str], default_value: bool) -> bool {
    for key in keys {
        if let Some(value) = config.get(*key) {
            if let Some(bool_value) = value.as_bool() {
                return bool_value;
            }
            if let Some(raw_string) = value.as_str() {
                let normalized = raw_string.trim().to_ascii_lowercase();
                if normalized == "true" || normalized == "1" || normalized == "yes" {
                    return true;
                }
                if normalized == "false" || normalized == "0" || normalized == "no" {
                    return false;
                }
            }
        }
    }
    default_value
}

/// Build a base URL from config_json component parts (host, port, use_ssl, url_base).
pub fn resolve_download_client_base_url(json_config: &Value) -> Option<String> {
    let host = read_config_string(json_config, &["host"])?;
    let port = read_config_string(json_config, &["port"]);
    let use_ssl = read_config_bool(json_config, &["use_ssl", "useSsl"], false);
    let url_base = read_config_string(json_config, &["url_base", "urlBase"]);

    let mut value = String::new();
    if use_ssl {
        value.push_str("https://");
    } else {
        value.push_str("http://");
    }
    value.push_str(&host);

    if let Some(port_value) = port
        && !port_value.is_empty()
    {
        value.push(':');
        value.push_str(&port_value);
    }

    if let Some(path_value) = url_base {
        let normalized_path = path_value.trim_start_matches('/');
        if !normalized_path.is_empty() {
            value.push('/');
            value.push_str(normalized_path);
        }
    }

    Some(value)
}

// ---------------------------------------------------------------------------
// Shared helpers used by multiple download client implementations
// ---------------------------------------------------------------------------

pub struct StagedNzbLease {
    pub staged_nzb: StagedNzbRef,
    pub self_staged: bool,
    store: Arc<dyn StagedNzbStore>,
    _permit: Option<OwnedSemaphorePermit>,
}

impl Drop for StagedNzbLease {
    fn drop(&mut self) {
        if let Err(error) = self
            .store
            .mark_artifact_inactive(&self.staged_nzb.compressed_path)
        {
            tracing::warn!(
                path = %self.staged_nzb.compressed_path.display(),
                error = %error,
                "failed to mark staged nzb artifact inactive"
            );
        }
    }
}

impl StagedNzbLease {
    pub(crate) fn new(
        staged_nzb: StagedNzbRef,
        store: Arc<dyn StagedNzbStore>,
        permit: Option<OwnedSemaphorePermit>,
    ) -> Self {
        Self {
            staged_nzb,
            self_staged: false,
            store,
            _permit: permit,
        }
    }
}

/// A download-client reply body as text, the way reading it with reqwest's
/// `text()` always has in this build (reqwest without its `charset`
/// feature): invalid UTF-8 is replaced, never refused, and a declared
/// Content-Type charset is not consulted. A valid body is not copied.
fn reply_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

pub fn extract_i64_value(value: Option<&Value>) -> Option<i64> {
    value.and_then(|value| {
        value.as_i64().or_else(|| {
            value
                .as_str()
                .and_then(|raw| raw.trim().parse::<i64>().ok())
        })
    })
}

pub fn extract_f64_value(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value.as_f64().or_else(|| {
            value
                .as_str()
                .and_then(|raw| raw.trim().parse::<f64>().ok())
        })
    })
}

pub fn size_to_bytes(size_mb: f64) -> Option<i64> {
    if !size_mb.is_finite() {
        return None;
    }
    if size_mb <= 0.0 {
        return Some(0);
    }
    let bytes = (size_mb * 1_048_576f64).round() as i64;
    Some(bytes.max(0))
}

pub fn progress_percent_from_sizes(size_mb: f64, remaining_mb: f64) -> u8 {
    if size_mb <= 0.0 || !size_mb.is_finite() || !remaining_mb.is_finite() {
        return 0;
    }

    let completed_mb = (size_mb - remaining_mb).clamp(0.0, size_mb);
    if completed_mb <= 0.0 {
        return 0;
    }

    let percent = ((completed_mb / size_mb) * 100.0).round();
    let clamped = if percent.is_nan() {
        0.0
    } else {
        percent.clamp(0.0, 100.0)
    };
    clamped as u8
}

pub fn parse_duration_seconds(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Ok(seconds) = trimmed.parse::<i64>() {
        return Some(seconds.max(0));
    }

    let mut parts = trimmed.split(':');
    let first = parts.next()?;
    let second = parts.next()?;
    let third = parts.next();
    if parts.next().is_some() {
        return None;
    }

    let (hours, minutes, seconds) = if let Some(third_part) = third {
        let hours = first.parse::<i64>().ok()?;
        let minutes = second.parse::<i64>().ok()?;
        let seconds = third_part.parse::<i64>().ok()?;
        (hours, minutes, seconds)
    } else {
        let minutes = first.parse::<i64>().ok()?;
        let seconds = second.parse::<i64>().ok()?;
        (0, minutes, seconds)
    };

    if hours < 0 || minutes < 0 || seconds < 0 || minutes >= 60 || seconds >= 60 {
        return None;
    }

    Some(hours * 3600 + minutes * 60 + seconds)
}

pub fn is_http_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

fn is_nzb_root_name(name: &str) -> bool {
    name.rsplit(':')
        .next()
        .is_some_and(|local_name| local_name == "nzb")
}

struct MpscChunkReader {
    receiver: tokio::sync::mpsc::Receiver<ArtifactBytes>,
    current: Cursor<ArtifactBytes>,
    closed: bool,
}

impl MpscChunkReader {
    fn new(receiver: tokio::sync::mpsc::Receiver<ArtifactBytes>) -> Self {
        Self {
            receiver,
            current: Cursor::new(ArtifactBytes::new()),
            closed: false,
        }
    }
}

impl Read for MpscChunkReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            let position = self.current.position() as usize;
            if position < self.current.get_ref().len() {
                return self.current.read(buf);
            }
            if self.closed {
                return Ok(0);
            }
            match self.receiver.blocking_recv() {
                Some(chunk) => self.current = Cursor::new(chunk),
                None => {
                    self.closed = true;
                    return Ok(0);
                }
            }
        }
    }
}

struct TeeZstdReader<R: Read> {
    inner: R,
    encoder: zstd::stream::Encoder<'static, std::io::BufWriter<DiskFile>>,
}

impl<R: Read> TeeZstdReader<R> {
    fn new(inner: R, output_path: &Path) -> AppResult<Self> {
        let file = Disk::process()
            .open_blocking(output_path, Open::create())
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to create staged nzb file {}: {}",
                    output_path.display(),
                    error.words()
                ))
            })?;
        let writer = std::io::BufWriter::new(file);
        let encoder =
            zstd::stream::Encoder::new(writer, STAGED_NZB_ZSTD_LEVEL).map_err(|error| {
                AppError::Repository(format!(
                    "failed to initialize staged nzb zstd stream: {error}"
                ))
            })?;
        Ok(Self { inner, encoder })
    }

    fn finish(mut self) -> AppResult<()> {
        self.encoder.flush().map_err(|error| {
            AppError::Repository(format!("failed to flush staged nzb encoder: {error}"))
        })?;
        let mut writer = self.encoder.finish().map_err(|error| {
            AppError::Repository(format!(
                "failed to finalize staged nzb zstd stream: {error}"
            ))
        })?;
        writer.flush().map_err(|error| {
            AppError::Repository(format!("failed to flush staged nzb artifact: {error}"))
        })?;
        Ok(())
    }
}

impl<R: Read> Read for TeeZstdReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let bytes_read = self.inner.read(buf)?;
        if bytes_read > 0 {
            self.encoder.write_all(&buf[..bytes_read])?;
        }
        Ok(bytes_read)
    }
}

fn validate_nzb_reader<R: BufRead>(mut reader: Reader<R>) -> AppResult<Reader<R>> {
    let mut event_buf = Vec::new();
    let mut saw_root = false;
    let mut depth = 0usize;

    loop {
        match reader.read_event_into(&mut event_buf) {
            Ok(Event::Decl(_))
            | Ok(Event::Comment(_))
            | Ok(Event::PI(_))
            | Ok(Event::DocType(_)) => {}
            Ok(Event::Text(text)) if !saw_root => {
                let text = scryer_codec::xml::unescape(text.as_ref()).map_err(|err| {
                    AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_TEXT_DECODE_FAILED,
                        format!("nzb XML text decode failed: {err}"),
                    )
                })?;
                if !text
                    .trim_matches(|ch: char| ch.is_whitespace() || ch == '\u{feff}')
                    .is_empty()
                {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_PAYLOAD_NOT_XML,
                        "nzb download payload did not look like xml",
                    ));
                }
            }
            Ok(Event::Start(start)) if !saw_root => {
                if !is_nzb_root_name(start.name().as_ref()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_ROOT_INVALID,
                        "nzb download payload root element must be <nzb>",
                    ));
                }
                saw_root = true;
                depth = 1;
            }
            Ok(Event::Empty(start)) if !saw_root => {
                if !is_nzb_root_name(start.name().as_ref()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_ROOT_INVALID,
                        "nzb download payload root element must be <nzb>",
                    ));
                }
                saw_root = true;
                depth = 0;
            }
            Ok(Event::Start(_)) if saw_root => {
                depth += 1;
            }
            Ok(Event::End(_)) if saw_root => {
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => {
                if !saw_root {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_ROOT_INVALID,
                        "nzb download payload root element must be <nzb>",
                    ));
                }
                if depth != 0 {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::ACQUISITION_NZB_XML_INVALID,
                        "nzb download payload was not valid xml: unexpected end of file",
                    ));
                }
                return Ok(reader);
            }
            Ok(_) => {}
            Err(error) => {
                let error = scryer_codec::xml::XmlError::from_quick_xml(
                    error,
                    Some(reader.error_position()),
                );
                return Err(AppError::validation_refused(
                    crate::error_reasons::ACQUISITION_NZB_XML_INVALID,
                    format!("nzb download payload was not valid xml: {error}"),
                ));
            }
        }
        event_buf.clear();
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "streamed NZB validation: the NZB flows through the staging channel and is never held whole in memory"
)]
fn stream_validate_and_compress_nzb(
    receiver: tokio::sync::mpsc::Receiver<ArtifactBytes>,
    output_path: &Path,
) -> AppResult<()> {
    let source = MpscChunkReader::new(receiver);
    let tee = TeeZstdReader::new(source, output_path)?;
    // The staged copy keeps the original bytes; only the validator reads the
    // Latin-1 bytes of an older NZB as text.
    let text = scryer_application::nzb_text::Utf8OrLatin1::new(StdBufReader::new(tee));
    let mut reader = Reader::from_reader(StdBufReader::new(text));
    reader.config_mut().trim_text(false);
    let reader = validate_nzb_reader(reader)?;
    let tee = reader.into_inner().into_inner().into_inner().into_inner();
    tee.finish()
}

#[cfg(test)]
fn validate_nzb_xml(bytes: &[u8]) -> AppResult<()> {
    if bytes.is_empty() {
        return Err(AppError::Repository(
            "nzb download response body was empty".into(),
        ));
    }

    if bytes.len() as u64 > MAX_NZB_BYTES {
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_STAGED_PAYLOAD_TOO_LARGE,
            format!("nzb download payload exceeded {} bytes", MAX_NZB_BYTES),
        ));
    }

    let mut reader = Reader::from_reader(StdBufReader::new(
        scryer_application::nzb_text::Utf8OrLatin1::new(Cursor::new(bytes)),
    ));
    reader.config_mut().trim_text(false);
    validate_nzb_reader(reader).map(|_| ())
}

pub fn request_source_hint_for_nzb(request: &DownloadClientAddRequest) -> AppResult<String> {
    let source_hint = request
        .source_hint
        .clone()
        .and_then(|value| {
            let value = value.trim().to_string();
            (!value.is_empty()).then_some(value)
        })
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::ACQUISITION_DOWNLOAD_SOURCE_REQUIRED,
                "source hint is required to queue a download",
            )
        })?;

    if !is_http_url(&source_hint) {
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL,
            format!("source hint must be an NZB URL; got {source_hint}"),
        ));
    }

    Ok(source_hint)
}

pub async fn stage_nzb_from_bytes(
    store: &Arc<dyn StagedNzbStore>,
    pipeline_limit: &Arc<Semaphore>,
    source_label: &str,
    title_id: Option<&str>,
    expected_facet: Option<&MediaFacet>,
    cancellation: &tokio_util::sync::CancellationToken,
    bytes: ArtifactBytes,
) -> AppResult<StagedNzbLease> {
    if cancellation.is_cancelled() {
        return Err(AppError::TemporaryUnavailable {
            reason: None,
            message: "nzb artifact resolution was cancelled".into(),
            retry_after: None,
            rate_limit_cooldown: scryer_application::RateLimitCooldownAction::None,
        });
    }
    if bytes.is_empty() {
        return Err(AppError::Repository(
            "resolved NZB download artifact was empty".into(),
        ));
    }
    if bytes.len() as u64 > MAX_NZB_BYTES {
        // A property of the artifact, not a storage fault: reported, not masked.
        return Err(AppError::validation_refused(
            crate::error_reasons::ACQUISITION_NZB_ARTIFACT_TOO_LARGE,
            format!(
                "resolved NZB download artifact exceeded {} bytes",
                MAX_NZB_BYTES
            ),
        ));
    }
    let probe_len = bytes.len().min(scryer_application::NZB_HEAD_PROBE_BYTES);
    if let Some(expected_facet) = expected_facet {
        enforce_nzb_category_gate(&bytes[..probe_len], expected_facet)?;
    }

    let permit = pipeline_limit
        .clone()
        .acquire_owned()
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to acquire nzb pipeline permit: {error}"))
        })?;
    let pending = store
        .create_pending_staged_nzb(source_label, title_id)
        .await?;
    let partial_path = pending.partial_path.clone();
    let raw_size_bytes = bytes.len() as u64;
    let stage_result = async {
        let (validator_tx, validator_rx) = tokio::sync::mpsc::channel::<ArtifactBytes>(1);
        let validator_path = partial_path.clone();
        let validator_task = tokio::task::spawn_blocking(move || {
            stream_validate_and_compress_nzb(validator_rx, &validator_path)
        });
        validator_tx.send(bytes).await.map_err(|_| {
            AppError::Repository("nzb validation task stopped before artifact was staged".into())
        })?;
        drop(validator_tx);
        validator_task.await.map_err(|error| {
            AppError::Repository(format!("nzb validation task failed to join: {error}"))
        })??;
        store
            .finalize_pending_staged_nzb(pending, raw_size_bytes)
            .await
    }
    .await;

    if let Err(error) = Disk::process().remove(&partial_path, Remove::File).await
        && stage_result.is_err()
    {
        tracing::warn!(
            path = %partial_path.display(),
            error = %error,
            "failed to remove partial staged nzb artifact"
        );
    }

    let staged_nzb = stage_result?;
    store.mark_artifact_active(&staged_nzb.compressed_path)?;
    Ok(StagedNzbLease {
        staged_nzb,
        self_staged: false,
        store: Arc::clone(store),
        _permit: Some(permit),
    })
}

pub async fn resolve_staged_nzb_for_request(
    store: &Arc<dyn StagedNzbStore>,
    pipeline_limit: &Arc<Semaphore>,
    request: &DownloadClientAddRequest,
) -> AppResult<StagedNzbLease> {
    if let Some(staged_nzb) = request.staged_nzb.clone() {
        store.mark_artifact_active(&staged_nzb.compressed_path)?;
        return Ok(StagedNzbLease {
            staged_nzb,
            self_staged: false,
            store: Arc::clone(store),
            _permit: None,
        });
    }

    let Some(ResolvedDownloadArtifact::Nzb { bytes, .. }) =
        request.resolved_download_artifact.as_ref()
    else {
        return Err(AppError::DownloadSubmitUnavailable(
            "The indexer did not stage this NZB before it reached a download client.".into(),
        ));
    };
    let mut staged = stage_nzb_from_bytes(
        store,
        pipeline_limit,
        request
            .download_id
            .map(|id| id.to_wire())
            .as_deref()
            .or(request.source_title.as_deref())
            .unwrap_or("inline-nzb"),
        Some(&request.title.id),
        request.search_facet.as_ref().or(Some(&request.title.facet)),
        &tokio_util::sync::CancellationToken::new(),
        bytes.clone(),
    )
    .await?;
    staged.self_staged = true;
    Ok(staged)
}

/// An integer field of a download-client reply: a JSON integer, or a
/// trimmed string holding one.
fn lenient_i64(value: Option<&scryer_codec::json::lenient::Scalar<'_>>) -> Option<i64> {
    value?.integer(scryer_codec::json::lenient::IntegerRule::NUMBER_OR_TEXT)
}

/// A numeric field of a download-client reply: any JSON number, or a
/// trimmed string holding one.
fn lenient_f64(value: Option<&scryer_codec::json::lenient::Scalar<'_>>) -> Option<f64> {
    value?.float(scryer_codec::json::lenient::FloatRule::NUMBER_OR_TEXT)
}

#[cfg(test)]
mod tests {
    use scryer_application::StagedNzbStore;
    use scryer_outbound_http::OutboundHttpError;
    use serde_json::{Value, json};
    use std::assert_matches;
    use std::path::Path;
    use tempfile::TempDir;
    use wiremock::matchers::{any, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::downloads::staged_nzb_store::FileSystemStagedNzbStore;

    use super::{MAX_NZB_BYTES, stream_validate_and_compress_nzb, validate_nzb_xml};

    fn load_real_nzb_fixture_bytes() -> Vec<u8> {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let fixture_path = Path::new(manifest_dir)
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests")
            .join("fixtures")
            .join("nzbgeek")
            .join("nzb_content.xml");
        std::fs::read(&fixture_path).unwrap_or_else(|error| {
            panic!("failed to load fixture {}: {error}", fixture_path.display())
        })
    }

    async fn materialize_real_staged_nzb_fixture(
        output_root: &Path,
    ) -> scryer_application::AppResult<scryer_application::StagedNzbRef> {
        let store = FileSystemStagedNzbStore::new(output_root).await?;
        let pending = store
            .create_pending_staged_nzb(
                "https://example.invalid/nzbgeek/nzb_content.xml",
                Some("real-nzb-fixture"),
            )
            .await?;
        let partial_path = pending.partial_path.clone();
        let raw_nzb = load_real_nzb_fixture_bytes();
        let raw_size_bytes = raw_nzb.len() as u64;
        use scryer_application::ArtifactBytes;

        let (tx, rx) = tokio::sync::mpsc::channel::<ArtifactBytes>(2);
        let validator = tokio::task::spawn_blocking(move || {
            stream_validate_and_compress_nzb(rx, &partial_path)
        });
        let chunk_sizes = [1usize, 2, 5, 3, 8, 13, 21];
        let mut offset = 0usize;
        let mut chunk_index = 0usize;

        while offset < raw_nzb.len() {
            let chunk_size = chunk_sizes[chunk_index % chunk_sizes.len()];
            let end = (offset + chunk_size).min(raw_nzb.len());
            tx.send(ArtifactBytes::copy_from_slice(&raw_nzb[offset..end]))
                .await
                .expect("fixture stream receiver should stay alive");
            offset = end;
            chunk_index += 1;
        }
        drop(tx);

        validator
            .await
            .expect("validator task should join successfully")?;
        store
            .finalize_pending_staged_nzb(pending, raw_size_bytes)
            .await
    }

    #[test]
    fn validate_nzb_xml_accepts_well_formed_nzb_root() {
        let bytes = br#"<?xml version="1.0" encoding="utf-8"?>
            <!-- comment -->
            <nzb xmlns="http://www.newzbin.com/DTD/2003/nzb"></nzb>"#;

        validate_nzb_xml(bytes).expect("valid nzb xml should pass");
    }

    #[test]
    fn validate_nzb_xml_rejects_malformed_xml() {
        let error = validate_nzb_xml(br#"<?xml version="1.0"?><nzb>"#)
            .expect_err("malformed xml should fail");

        assert!(error.to_string().contains("unexpected end of file"));
    }

    #[test]
    fn malformed_nzb_xml_names_the_byte_it_stopped_at() {
        let error = validate_nzb_xml(b"<nzb><file></nzb>").expect_err("mismatched tag");
        assert!(
            error
                .to_string()
                .contains(" at byte 11: a closing tag does not match the open element"),
            "{error}"
        );
    }

    #[test]
    fn validate_nzb_xml_rejects_wrong_root_element() {
        let error = validate_nzb_xml(br#"<?xml version="1.0"?><rss></rss>"#)
            .expect_err("wrong root should fail");

        assert!(error.to_string().contains("root element must be <nzb>"));
    }

    #[test]
    fn validate_nzb_xml_accepts_utf8_bom_before_root() {
        let bytes = b"\xEF\xBB\xBF<?xml version=\"1.0\"?><nzb></nzb>";

        validate_nzb_xml(bytes).expect("utf-8 bom should be tolerated");
    }

    #[test]
    fn validate_nzb_xml_accepts_prefixed_nzb_root() {
        let bytes = br#"<?xml version="1.0"?><ns:nzb xmlns:ns="urn:test"></ns:nzb>"#;

        validate_nzb_xml(bytes).expect("prefixed nzb root should pass");
    }

    #[test]
    fn validate_nzb_xml_rejects_html_payload() {
        let error = validate_nzb_xml(br#"<!doctype html><html><body>nope</body></html>"#)
            .expect_err("html payload should fail");

        assert!(error.to_string().contains("root element must be <nzb>"));
    }

    /// Documents SABnzbd, NZBGet and Weaver read: Latin-1 bytes, HTML named
    /// entities and CDATA inside the root.
    fn loosely_encoded_nzbs() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            (
                "latin-1",
                b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>\n<nzb><head><meta type=\"poster\">Andr\xe9</meta></head><file poster=\"Andr\xe9\" subject=\"Synthetic.Caf\xe9.mkv yEnc (1/1)\"><groups><group>alt.binaries.test</group></groups><segments><segment number=\"1\">a@example.invalid</segment></segments></file></nzb>".to_vec(),
            ),
            (
                "named entities",
                b"<nzb><file subject=\"Synthetic&nbsp;Caf&eacute;.mkv&unknownentity; yEnc\"><groups><group>alt.binaries.test</group></groups><segments><segment number=\"1\">a&nbsp;b@example.invalid</segment></segments></file></nzb>".to_vec(),
            ),
            (
                "cdata",
                b"<nzb><file subject=\"Synthetic.mkv\"><groups><group><![CDATA[alt.binaries.test]]></group></groups><segments><segment number=\"1\"><![CDATA[a<b>@example.invalid]]></segment></segments></file></nzb>".to_vec(),
            ),
        ]
    }

    #[test]
    fn validate_nzb_xml_accepts_latin1_entities_and_cdata_inside_the_root() {
        for (label, bytes) in loosely_encoded_nzbs() {
            validate_nzb_xml(&bytes).unwrap_or_else(|error| panic!("{label}: {error:?}"));
        }
    }

    #[test]
    fn validate_nzb_xml_rejects_empty_payload() {
        let error = validate_nzb_xml(b"").expect_err("empty payload should fail");

        assert!(error.to_string().contains("body was empty"));
    }

    #[test]
    fn validate_nzb_xml_rejects_oversized_payload() {
        let mut bytes = vec![b' '; MAX_NZB_BYTES as usize + 1];
        bytes[0] = b'<';

        let error = validate_nzb_xml(&bytes).expect_err("oversized payload should fail");

        assert!(error.to_string().contains("payload exceeded"));
    }

    #[tokio::test]
    async fn real_nzb_fixture_round_trips_through_streaming_staged_zstd_pipeline() {
        let tempdir = TempDir::new().expect("tempdir");
        let staged = materialize_real_staged_nzb_fixture(tempdir.path())
            .await
            .expect("real fixture should stage successfully");
        let compressed = std::fs::read(&staged.compressed_path).expect("staged file should exist");
        let decompressed = zstd::stream::decode_all(std::io::Cursor::new(compressed))
            .expect("staged artifact should decode");

        assert_eq!(decompressed, load_real_nzb_fixture_bytes());
        assert!(
            staged
                .compressed_path
                .extension()
                .is_some_and(|ext| ext == "zst"),
            "staged artifact should use .zst extension"
        );
        assert!(
            staged
                .compressed_path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().ends_with(".nzb.zst")),
            "staged artifact should use the same .nzb.zst suffix as production"
        );
    }

    /// Head shape taken from the incident NZB: the indexer declared the
    /// release as anime, and Scryer submitted it for a live-action series.
    fn anime_categorized_nzb() -> Vec<u8> {
        br#"<?xml version="1.0" encoding="iso-8859-1" ?>
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
<head>
 <meta type="name">Tide.Chart.S02.DANiSH.JAPANESE.1080p.WEB.H264</meta>
 <meta type="title">Tide.Chart.S02.DANiSH.JAPANESE.1080p.WEB.H264</meta>
 <meta type="category">TV &gt; Anime</meta>
</head>
<file poster="poster@example.invalid" date="1700000000" subject="[1/1] - &quot;tide.chart.par2&quot; yEnc (1/1)">
<groups><group>alt.binaries.test</group></groups>
<segments><segment bytes="1024" number="1">segment@example.invalid</segment></segments>
</file>
</nzb>"#
            .to_vec()
    }

    async fn serve_nzb_once(body: Vec<u8>) -> std::net::SocketAddr {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("nzb listener should bind");
        let addr = listener.local_addr().expect("nzb listener addr");
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept nzb request");
            let mut buf = [0u8; 1024];
            let _ = socket.read(&mut buf).await;
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/x-nzb\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            socket
                .write_all(header.as_bytes())
                .await
                .expect("write nzb header");
            socket.write_all(&body).await.expect("write nzb body");
        });

        addr
    }

    async fn stage_served_nzb(
        body: Vec<u8>,
        facet: scryer_domain::MediaFacet,
        tempdir: &TempDir,
    ) -> scryer_application::AppResult<super::StagedNzbLease> {
        let addr = serve_nzb_once(body).await;
        let response = scryer_outbound_http::generic_reqwest_client()
            .get(format!("http://{addr}/getnzb?id=1"))
            .send()
            .await
            .expect("fixture response");
        let store: std::sync::Arc<dyn StagedNzbStore> = std::sync::Arc::new(
            FileSystemStagedNzbStore::new(tempdir.path())
                .await
                .expect("staging store"),
        );
        match crate::indexers::artifact_staging::stage_or_buffer_nzb_response(
            response,
            None,
            &store,
            &std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
            "category-gate-test",
            None,
            Some(&facet),
            &tokio_util::sync::CancellationToken::new(),
        )
        .await?
        {
            crate::indexers::artifact_staging::BufferedOrStagedNzb::Staged(lease) => Ok(lease),
            _ => panic!("NZB fixture must be staged"),
        }
    }

    #[tokio::test]
    async fn indexer_staging_blocks_an_anime_categorized_nzb_for_a_series_subject() {
        let tempdir = TempDir::new().expect("tempdir");
        let error = match stage_served_nzb(
            anime_categorized_nzb(),
            scryer_domain::MediaFacet::Series,
            &tempdir,
        )
        .await
        {
            Ok(_) => panic!("anime NZB must not stage for a series"),
            Err(error) => error,
        };
        assert_eq!(error.validation_reason(), Some("INDEXER_CATEGORY_MISMATCH"));
        assert_matches!(
            error,
            scryer_application::AppError::Validation(_)
                | scryer_application::AppError::ValidationRefused { .. }
        );
    }

    #[tokio::test]
    async fn indexer_staging_allows_an_anime_categorized_nzb_for_an_anime_subject() {
        let tempdir = TempDir::new().expect("tempdir");
        let staged = stage_served_nzb(
            anime_categorized_nzb(),
            scryer_domain::MediaFacet::Anime,
            &tempdir,
        )
        .await
        .expect("matching anime NZB");
        let compressed = std::fs::read(&staged.staged_nzb.compressed_path).unwrap();
        assert_eq!(
            zstd::stream::decode_all(std::io::Cursor::new(compressed)).unwrap(),
            anime_categorized_nzb()
        );
    }

    #[tokio::test]
    async fn indexer_staging_allows_an_nzb_without_a_category_meta() {
        let tempdir = TempDir::new().expect("tempdir");
        stage_served_nzb(
            load_real_nzb_fixture_bytes(),
            scryer_domain::MediaFacet::Series,
            &tempdir,
        )
        .await
        .expect("missing category remains permissive");
    }

    /// A reqwest connect failure from a port nothing listens on.
    ///
    /// The socket stays bound, but never listens, until the request has
    /// failed. That keeps the port reserved, so a server from a concurrent
    /// test cannot take it and answer, while connections to it are refused.
    pub(super) async fn refused_connection_error() -> reqwest::Error {
        scryer_outbound_http::install_default_rustls_provider();
        let reserved = tokio::net::TcpSocket::new_v4().expect("create a TCP socket");
        reserved
            .bind("127.0.0.1:0".parse().expect("loopback address"))
            .expect("bind a free port");
        let port = reserved.local_addr().expect("local addr").port();
        let error = reqwest::Client::new()
            .get(format!("http://127.0.0.1:{port}/"))
            .send()
            .await
            .expect_err("a bound socket that never listens refuses connections");
        drop(reserved);
        error
    }

    pub(super) async fn refused_transport_error(label: &'static str) -> OutboundHttpError {
        OutboundHttpError::Transport {
            scope: scryer_outbound_http::RateLimitScopeKey::from(label),
            request_label: std::borrow::Cow::Borrowed(label),
            attempts: 1,
            source: refused_connection_error().await,
        }
    }

    fn assert_auth_failed(error: scryer_application::AppError) {
        match &error {
            scryer_application::AppError::PluginFailed { failure, .. } => assert_eq!(
                failure.reason,
                scryer_application::PluginFailureReason::AuthFailed,
                "{error:?}"
            ),
            other => panic!("expected an auth failure, got {other:?}"),
        }
    }

    async fn test_builtin_connection(client_type: &str, server: &MockServer, extra: Value) {
        let mut config = json!({
            "host": "127.0.0.1",
            "port": server.address().port().to_string(),
        });
        config
            .as_object_mut()
            .expect("object")
            .extend(extra.as_object().expect("object").clone());
        let error = <super::BuiltinDownloadClientConnectionTester as scryer_application::BuiltinDownloadClientConnectionTester>::test_connection(
            &super::BuiltinDownloadClientConnectionTester,
            client_type,
            &config.to_string(),
            None,
        )
        .await
        .expect_err("the client refused the credentials");
        assert_auth_failed(error);
    }

    #[tokio::test]
    async fn a_wrong_credential_is_an_auth_failure_for_every_builtin_client() {
        let weaver = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&weaver)
            .await;
        test_builtin_connection("weaver", &weaver, json!({"api_key": "synthetic-wrong-key"})).await;

        let nzbget = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&nzbget)
            .await;
        test_builtin_connection(
            "nzbget",
            &nzbget,
            json!({"username": "synthetic-user", "password": "synthetic-wrong"}),
        )
        .await;

        let sabnzbd = MockServer::start().await;
        Mock::given(any())
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"status": false, "error": "API Key Incorrect"})),
            )
            .mount(&sabnzbd)
            .await;
        test_builtin_connection(
            "sabnzbd",
            &sabnzbd,
            json!({"api_key": "synthetic-wrong-key"}),
        )
        .await;

        // The version answers without a key; the keyed call that follows is
        // refused.
        let infinidysk = MockServer::start().await;
        Mock::given(method("GET"))
            .and(wiremock::matchers::query_param("mode", "version"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"status": true, "version": "9.9.9"})),
            )
            .mount(&infinidysk)
            .await;
        Mock::given(any())
            .respond_with(
                ResponseTemplate::new(401)
                    .set_body_json(json!({"status": false, "error": "API Key Incorrect"})),
            )
            .mount(&infinidysk)
            .await;
        test_builtin_connection(
            "infinidysk",
            &infinidysk,
            json!({"api_key": "synthetic-wrong-key"}),
        )
        .await;
    }
}
