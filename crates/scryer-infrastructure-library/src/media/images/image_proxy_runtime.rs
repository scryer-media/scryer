use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::header::{
    ACCEPT, CONTENT_LENGTH, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED,
};
use scryer_application::disk::{Access, Disk, DiskError, Parents, Remove, Replace, reason};
use scryer_application::{
    AppError, AppResult, ImageFormat, ImageProxyCacheControl, ImageProxyCacheEntryRecord,
    ImageProxyCacheUsage, ImageProxyKind, ImageProxyOwnerType, ImageProxyRepository,
    ImageProxySourceRecord, TitleArtworkGoneReporter, TitleImageKind, TitleImageProcessor,
    TitleImageRepository, image_proxy_variant, image_proxy_variants, image_upstream_variant_url,
};
use scryer_outbound_http::{
    HostRpsProfile, OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy,
    no_redirect_reqwest_client,
};
use tokio::sync::{Mutex, Notify, OnceCell, OwnedRwLockReadGuard, RwLock};

use super::MAX_SOURCE_BYTES;
use super::image_proxy_store::approved_upstream_url;
use crate::error_reasons::ImageDecodeReason;

const DEFAULT_CACHE_BYTES: u64 = 256 * 1024 * 1024;
const FRESH_DAYS: i64 = 7;
const STALE_DAYS: i64 = 30;
const ACCESS_TOUCH_MINUTES: i64 = 60;
/// Least-recently-used rows fetched per eviction round while the cache is
/// over budget; keeps enforcement bounded instead of loading the whole table.
const EVICTION_BATCH: u32 = 64;
const IMAGE_PROXY_HOST_RPS: f64 = 100.0;
const IMAGE_PROXY_HOST_RPS_BURST: u32 = 100;
const IMAGE_PROXY_HOST_RPS_LANE: &str = "image_proxy";
const IMAGE_PROXY_ACCEPT: &str = "image/webp,image/jpeg;q=0.9,image/png;q=0.8";

#[derive(Clone, Debug)]
pub struct ImageProxyBlob {
    pub content_type: ImageFormat,
    pub etag: String,
    pub bytes: Vec<u8>,
}

/// How the proxy answers a request for an image.
#[derive(Clone, Debug)]
pub enum ImageProxyAnswer {
    /// Bytes the proxy holds: a title's stored artwork or a cached copy.
    Image(ImageProxyBlob),
    /// The image's address at its host, sized for the variant where the host
    /// serves sizes. The proxy holds no usable copy yet; it fetches one in the
    /// background, and the nightly artwork window re-encodes it.
    Upstream(String),
}

/// What the proxy holds for a request, before any upstream fetch.
enum ImageProxyLookup {
    Held(ImageProxyBlob),
    Missing(ImageProxySourceRecord),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CacheFreshness {
    Fresh,
    Stale,
    Expired,
}

/// A fetch's outcome, shared with every request that joined it; the error
/// keeps its variant and reason for each of them. It holds no image: a
/// fetch fills the cache, and later requests are answered from there.
type SharedFetchResult = AppResult<()>;
type InflightFetch = OnceCell<SharedFetchResult>;

#[derive(Clone)]
pub struct ImageProxyRuntime {
    repository: Arc<dyn ImageProxyRepository>,
    title_images: Arc<dyn TitleImageRepository>,
    cache_dir: PathBuf,
    outbound_http: OutboundHttpClient,
    configured_cache_bytes: Arc<AtomicU64>,
    environment_override_bytes: Option<u64>,
    inflight: Arc<Mutex<HashMap<String, Weak<InflightFetch>>>>,
    source_flush: Arc<Mutex<()>>,
    cache_lifecycle: Arc<RwLock<()>>,
    /// Readers must see bytes and MIME metadata from the same publication.
    cache_publication: Arc<RwLock<()>>,
    /// Coalesces budget enforcement across concurrent background persists:
    /// one pass runs at a time and overlapping writers request another pass.
    budget_gate: Arc<Mutex<()>>,
    budget_dirty: Arc<AtomicBool>,
    jpeg_wake: Arc<Notify>,
    conversions: Arc<ActiveConversions>,
    /// Told when a title's poster or fanart is gone at its host.
    gone_reporter: Arc<std::sync::OnceLock<Arc<dyn TitleArtworkGoneReporter>>>,
    #[cfg(test)]
    jpeg_source_reads: Arc<AtomicU64>,
    #[cfg(test)]
    stale_refreshes_started: Arc<AtomicU64>,
    #[cfg(test)]
    background_fetches_started: Arc<AtomicU64>,
}

/// Only in-flight conversions are tracked; no permanent per-cache-entry state.
#[derive(Default)]
struct ActiveConversions {
    entries: std::sync::Mutex<HashMap<PathBuf, Vec<Weak<AtomicBool>>>>,
}

impl ActiveConversions {
    fn watch(self: &Arc<Self>, path: PathBuf) -> ConversionWatch {
        let valid = Arc::new(AtomicBool::new(true));
        self.entries
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .entry(path.clone())
            .or_default()
            .push(Arc::downgrade(&valid));
        ConversionWatch {
            registry: self.clone(),
            path,
            valid,
        }
    }

    fn invalidate(&self, path: Option<&Path>) {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        for (_, watchers) in entries
            .iter()
            .filter(|(key, _)| path.is_none_or(|path| key.as_path() == path))
        {
            for valid in watchers.iter().filter_map(Weak::upgrade) {
                valid.store(false, Ordering::Release);
            }
        }
    }
}

struct ConversionWatch {
    registry: Arc<ActiveConversions>,
    path: PathBuf,
    valid: Arc<AtomicBool>,
}

impl Drop for ConversionWatch {
    fn drop(&mut self) {
        let mut entries = self
            .registry
            .entries
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(watchers) = entries.get_mut(&self.path) {
            watchers.retain(|watcher| !std::ptr::eq(watcher.as_ptr(), Arc::as_ptr(&self.valid)));
            if watchers.is_empty() {
                entries.remove(&self.path);
            }
        }
    }
}

impl ImageProxyRuntime {
    pub fn new(
        repository: Arc<dyn ImageProxyRepository>,
        title_images: Arc<dyn TitleImageRepository>,
        data_dir: impl AsRef<Path>,
    ) -> Self {
        let environment_override_bytes = std::env::var("SCRYER_IMAGE_CACHE_MAX_BYTES")
            .ok()
            .and_then(|value| value.parse::<u64>().ok());
        Self {
            repository,
            title_images,
            cache_dir: data_dir.as_ref().join("cache").join("images"),
            outbound_http: image_outbound_http_client(),
            configured_cache_bytes: Arc::new(AtomicU64::new(DEFAULT_CACHE_BYTES)),
            environment_override_bytes,
            inflight: Arc::new(Mutex::new(HashMap::new())),
            source_flush: Arc::new(Mutex::new(())),
            cache_lifecycle: Arc::new(RwLock::new(())),
            cache_publication: Arc::new(RwLock::new(())),
            budget_gate: Arc::new(Mutex::new(())),
            budget_dirty: Arc::new(AtomicBool::new(false)),
            jpeg_wake: Arc::new(Notify::new()),
            conversions: Arc::new(ActiveConversions::default()),
            gone_reporter: Arc::new(std::sync::OnceLock::new()),
            #[cfg(test)]
            jpeg_source_reads: Arc::new(AtomicU64::new(0)),
            #[cfg(test)]
            stale_refreshes_started: Arc::new(AtomicU64::new(0)),
            #[cfg(test)]
            background_fetches_started: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Set once at startup, after the application exists.
    pub fn set_title_artwork_gone_reporter(&self, reporter: Arc<dyn TitleArtworkGoneReporter>) {
        let _ = self.gone_reporter.set(reporter);
    }

    /// Tell the reporter when a fetch the host refused as gone was of a
    /// title's own poster or fanart. See [`gone_title_artwork`].
    fn report_gone(&self, source: &ImageProxySourceRecord, fetched_url: &str) {
        let Some(reporter) = self.gone_reporter.get() else {
            return;
        };
        if let Some((title_id, kind, url)) = gone_title_artwork(source, fetched_url) {
            reporter.report(title_id, kind, url);
        }
    }

    pub fn configured_max_bytes(&self) -> u64 {
        self.configured_cache_bytes.load(Ordering::Relaxed)
    }

    pub fn effective_max_bytes(&self) -> u64 {
        self.environment_override_bytes
            .unwrap_or_else(|| self.configured_max_bytes())
    }

    /// Answers a request without waiting on the image's host: the bytes the
    /// proxy holds, or else the host's own address while a background fetch
    /// caches a copy for later requests.
    pub async fn answer(self: &Arc<Self>, token: &str, variant: &str) -> Option<ImageProxyAnswer> {
        let source = match self.lookup(token, variant).await? {
            ImageProxyLookup::Held(blob) => return Some(ImageProxyAnswer::Image(blob)),
            ImageProxyLookup::Missing(source) => source,
        };
        let upstream_url =
            image_upstream_variant_url(source.upstream_url.as_deref()?, source.image_kind, variant)
                .and_then(|url| approved_upstream_url(&url))?;
        // With the cache turned off a fetch would keep nothing.
        if self.effective_max_bytes() > 0 {
            #[cfg(test)]
            self.background_fetches_started
                .fetch_add(1, Ordering::Relaxed);
            let runtime = Arc::clone(self);
            let token = token.to_string();
            let variant = variant.to_string();
            // Joins any fetch of this image already in flight, so repeated
            // requests start one upstream fetch.
            tokio::spawn(async move {
                if let Err(error) = runtime.fetch_singleflight(&source, &token, &variant).await {
                    tracing::debug!(
                        error = %error,
                        token,
                        kind = source.image_kind.as_str(),
                        variant,
                        "background image proxy fetch failed"
                    );
                }
            });
        }
        Some(ImageProxyAnswer::Upstream(upstream_url))
    }

    /// The held image; a miss runs the fetch that fills the cache, and
    /// answers nothing.
    #[cfg(test)]
    pub async fn resolve(self: &Arc<Self>, token: &str, variant: &str) -> Option<ImageProxyBlob> {
        let source = match self.lookup(token, variant).await? {
            ImageProxyLookup::Held(blob) => return Some(blob),
            ImageProxyLookup::Missing(source) => source,
        };
        match self.fetch_singleflight(&source, token, variant).await {
            Ok(()) => None,
            Err(error) => {
                tracing::debug!(error = %error, token, "image proxy fetch failed");
                None
            }
        }
    }

    /// What the proxy holds for `variant` of `token`. A stale copy is held
    /// and starts one refresh; an expired or absent one is missing.
    async fn lookup(self: &Arc<Self>, token: &str, variant: &str) -> Option<ImageProxyLookup> {
        if !valid_token(token) {
            return None;
        }
        let source = match self.repository.get_image_proxy_source(token).await {
            Ok(Some(source)) => source,
            Ok(None) => return None,
            Err(error) => {
                tracing::warn!(error = %error, token, "failed to load image proxy source");
                return None;
            }
        };
        self.flush_source_touches_in_background(token.to_string());

        if !variant_allowed(source.image_kind, variant) {
            return None;
        }

        if let Some(blob) = self.local_blob(&source, variant).await {
            return Some(ImageProxyLookup::Held(blob));
        }

        let cached = {
            let _guard = self.cache_lifecycle.read().await;
            self.read_cached(token, variant).await
        };
        if let Some((entry, bytes, freshness)) = cached {
            if freshness == CacheFreshness::Fresh {
                return Some(ImageProxyLookup::Held(cached_blob(&entry, bytes)));
            }
            if freshness == CacheFreshness::Stale {
                // One refresh per image at a time: a stale hit while one is
                // already running serves the cached bytes and starts nothing.
                if let Some(fetch) = self
                    .reserve_stale_refresh(format!("{token}:{variant}"))
                    .await
                {
                    #[cfg(test)]
                    self.stale_refreshes_started.fetch_add(1, Ordering::Relaxed);
                    let runtime = Arc::clone(self);
                    let source_for_refresh = source.clone();
                    let token = token.to_string();
                    let variant = variant.to_string();
                    let observed_fetched_at = entry.fetched_at;
                    // The task owns the reservation, so it is released however
                    // the task ends: finished, panicked or dropped.
                    tokio::spawn(async move {
                        let _ = runtime
                            .refresh_stale_singleflight(
                                fetch,
                                &source_for_refresh,
                                &token,
                                &variant,
                                observed_fetched_at,
                            )
                            .await;
                    });
                }
                return Some(ImageProxyLookup::Held(cached_blob(&entry, bytes)));
            }
        }
        Some(ImageProxyLookup::Missing(source))
    }

    pub async fn clear_cache(&self) -> AppResult<()> {
        let _lifecycle_guard = self.cache_lifecycle.write().await;
        self.conversions.invalidate(None);
        let disk = Disk::process();
        if disk.follow(&self.cache_dir).await.exists() == Some(true) {
            let cleared = disk.remove(&self.cache_dir, Remove::Tree).await;
            cleared.map_err(cache_failure("clear image cache"))?;
        }
        let created = disk.create_dir(&self.cache_dir, Parents::Create).await;
        created.map_err(cache_failure("recreate image cache"))?;
        self.repository.clear_image_proxy_cache_entries().await?;
        self.repository.clear_image_proxy_memory();
        self.inflight.lock().await.clear();
        Ok(())
    }

    pub async fn prune(&self) -> AppResult<()> {
        let _lifecycle_guard = self.cache_lifecycle.write().await;
        let cutoff = Utc::now() - chrono::Duration::days(STALE_DAYS);
        self.repository
            .prune_image_proxy_sources_before(cutoff)
            .await?;
        let orphaned = self
            .repository
            .prune_orphaned_discovery_image_proxy_sources()
            .await?;
        if orphaned > 0 {
            tracing::info!(
                removed = orphaned,
                "pruned image proxy sources whose discovery items no longer exist"
            );
        }
        self.reconcile_cache_state().await?;
        self.enforce_budget().await?;
        Ok(())
    }

    /// A title's own stored artwork for `variant`, which the caller has
    /// checked the proxy serves. Only posters and fanart are stored as
    /// title artwork.
    async fn local_blob(
        &self,
        source: &ImageProxySourceRecord,
        variant: &str,
    ) -> Option<ImageProxyBlob> {
        let (title_id, kind) = title_artwork_owner(source)?;
        // Only the image of the address the token was issued for: a token
        // for an earlier poster never gets the title's newer one, and the
        // stored image's ETag is the answer for exactly that address. A
        // token issued without an address names no particular image.
        let blob = match source.upstream_url.as_deref() {
            Some(upstream_url) => {
                self.title_images
                    .get_title_image_blob_for_source(title_id, kind, variant, upstream_url)
                    .await
            }
            None => {
                self.title_images
                    .get_title_image_blob(title_id, kind, variant)
                    .await
            }
        };
        let blob = blob.ok().flatten()?;
        Some(ImageProxyBlob {
            content_type: ImageFormat::from_content_type(&blob.content_type)?,
            etag: blob.etag,
            bytes: blob.bytes,
        })
    }

    async fn read_cached(
        self: &Arc<Self>,
        token: &str,
        variant: &str,
    ) -> Option<(ImageProxyCacheEntryRecord, Vec<u8>, CacheFreshness)> {
        let _publication = self.cache_publication.read().await;
        let mut entry = self
            .repository
            .get_image_proxy_cache_entry(token, variant)
            .await
            .ok()??;
        let bytes = match self.read_cache_file(&entry).await {
            Ok(bytes) if bytes.len() as i64 == entry.byte_size => bytes,
            _ => {
                let _ = self
                    .repository
                    .delete_image_proxy_cache_entry(token, variant)
                    .await;
                return None;
            }
        };
        let age = Utc::now().signed_duration_since(entry.fetched_at);
        let freshness = if age <= chrono::Duration::days(FRESH_DAYS) {
            CacheFreshness::Fresh
        } else if age <= chrono::Duration::days(STALE_DAYS) {
            CacheFreshness::Stale
        } else {
            CacheFreshness::Expired
        };
        let now = Utc::now();
        if now.signed_duration_since(entry.last_accessed_at)
            >= chrono::Duration::minutes(ACCESS_TOUCH_MINUTES)
        {
            let observed_fetched_at = entry.fetched_at;
            entry.last_accessed_at = now;
            self.touch_cache_entry_in_background(
                token.to_string(),
                variant.to_string(),
                observed_fetched_at,
                now,
            );
        }
        Some((entry, bytes, freshness))
    }

    async fn fetch_singleflight(
        self: &Arc<Self>,
        source: &ImageProxySourceRecord,
        token: &str,
        variant: &str,
    ) -> AppResult<()> {
        let lifecycle_guard = self.cache_lifecycle.clone().read_owned().await;
        let fetch = self.inflight_fetch(format!("{token}:{variant}")).await;
        let result = fetch
            .get_or_init(move || async move {
                if let Some((_, _, freshness)) = self.read_cached(token, variant).await
                    && freshness != CacheFreshness::Expired
                {
                    return Ok(());
                }
                let existing = self
                    .repository
                    .get_image_proxy_cache_entry(token, variant)
                    .await?;
                self.fetch_and_cache(source, token, variant, existing, lifecycle_guard)
                    .await
            })
            .await;
        result.clone()
    }

    async fn refresh_stale_singleflight(
        self: &Arc<Self>,
        fetch: Arc<InflightFetch>,
        source: &ImageProxySourceRecord,
        token: &str,
        variant: &str,
        observed_fetched_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let lifecycle_guard = self.cache_lifecycle.clone().read_owned().await;
        let result = fetch
            .get_or_init(move || async move {
                let existing = self
                    .repository
                    .get_image_proxy_cache_entry(token, variant)
                    .await?;
                if existing
                    .as_ref()
                    .is_some_and(|entry| entry.fetched_at > observed_fetched_at)
                {
                    return Ok(());
                }
                self.fetch_and_cache(source, token, variant, existing, lifecycle_guard)
                    .await
            })
            .await;
        result.clone()
    }

    /// Claims the fetch slot for `key` for a stale refresh, or returns `None`
    /// when a fetch for that image is already in flight. The slot is held by
    /// the returned `Arc` and frees itself when the last holder drops it.
    async fn reserve_stale_refresh(&self, key: String) -> Option<Arc<InflightFetch>> {
        let mut inflight = self.inflight.lock().await;
        inflight.retain(|_, fetch| fetch.strong_count() > 0);
        if inflight.get(&key).and_then(Weak::upgrade).is_some() {
            return None;
        }
        let created = Arc::new(OnceCell::new());
        inflight.insert(key, Arc::downgrade(&created));
        Some(created)
    }

    async fn inflight_fetch(&self, key: String) -> Arc<InflightFetch> {
        let mut inflight = self.inflight.lock().await;
        inflight.retain(|_, fetch| fetch.strong_count() > 0);
        if let Some(existing) = inflight.get(&key).and_then(Weak::upgrade) {
            existing
        } else {
            let created = Arc::new(OnceCell::new());
            inflight.insert(key, Arc::downgrade(&created));
            created
        }
    }

    async fn fetch_and_cache(
        self: &Arc<Self>,
        source: &ImageProxySourceRecord,
        token: &str,
        variant: &str,
        existing: Option<ImageProxyCacheEntryRecord>,
        lifecycle_guard: OwnedRwLockReadGuard<()>,
    ) -> AppResult<()> {
        let Some(source_url) = source.upstream_url.as_deref() else {
            return Ok(());
        };
        let upstream_url = image_upstream_variant_url(source_url, source.image_kind, variant)
            .and_then(|url| approved_upstream_url(&url))
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::ImageProxyReason::SourceUnapproved,
                    "unapproved image proxy source".to_string(),
                )
            })?;
        let response = self
            .outbound_http
            .send(image_fetch_policy(), || {
                let mut request = self
                    .outbound_http
                    .client()
                    .get(&upstream_url)
                    .header(ACCEPT, IMAGE_PROXY_ACCEPT);
                if let Some(entry) = existing.as_ref() {
                    if let Some(etag) = entry.upstream_etag.as_deref() {
                        request = request.header(IF_NONE_MATCH, etag);
                    }
                    if let Some(last_modified) = entry.upstream_last_modified.as_deref() {
                        request = request.header(IF_MODIFIED_SINCE, last_modified);
                    }
                }
                request
            })
            .await
            .map_err(outbound_error)?;

        if response.status() == reqwest::StatusCode::NOT_MODIFIED {
            let Some(mut entry) = existing else {
                return Ok(());
            };
            // A copy that cannot be read is not marked fresh.
            let read = self.read_cache_file(&entry).await;
            read.map_err(cache_failure("read image cache"))?;
            entry.fetched_at = Utc::now();
            entry.last_accessed_at = entry.fetched_at;
            self.update_cache_metadata_in_background(entry, lifecycle_guard);
            return Ok(());
        }
        if let Some(gone) = super::image_source_gone(response.status()) {
            self.report_gone(source, &upstream_url);
            return Err(gone);
        }
        if response.status().is_redirection() || !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "image proxy fetch failed with status {}",
                response.status()
            )));
        }
        if let Some(length) = response
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<usize>().ok())
            && length > MAX_SOURCE_BYTES
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::ImageProxyReason::ResponseTooLarge,
                "image proxy response is too large".to_string(),
            ));
        }
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(approved_content_type)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::ImageProxyReason::ContentTypeUnsupported,
                    "unsupported image proxy content type".to_string(),
                )
            })?;
        let etag = response
            .headers()
            .get(ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let last_modified = response
            .headers()
            .get(LAST_MODIFIED)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let bytes = scryer_outbound_http::read_body_bounded(response, MAX_SOURCE_BYTES)
            .await
            .map_err(|error| match error {
                scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                    AppError::validation_refused(
                        crate::error_reasons::ImageProxyReason::ResponseTooLarge,
                        "image proxy response is too large".to_string(),
                    )
                }
                scryer_outbound_http::BoundedBodyError::Read(error) => {
                    AppError::Repository(format!("failed to read image proxy response: {error}"))
                }
            })?;
        if !valid_raster_bytes(content_type, &bytes) {
            return Err(AppError::validation_refused(
                crate::error_reasons::ImageProxyReason::ContentTypeMismatch,
                "image proxy response bytes do not match its image content type".to_string(),
            ));
        }

        let now = Utc::now();
        let entry = ImageProxyCacheEntryRecord {
            token: token.to_string(),
            variant: variant.to_string(),
            content_type,
            byte_size: bytes.len() as i64,
            upstream_etag: etag,
            upstream_last_modified: last_modified,
            fetched_at: now,
            last_accessed_at: now,
        };
        if self.effective_max_bytes() > 0 {
            self.persist_cache_entry_in_background(
                token.to_string(),
                variant.to_string(),
                bytes,
                entry,
                lifecycle_guard,
            );
        }
        Ok(())
    }

    fn flush_source_touches_in_background(self: &Arc<Self>, token: String) {
        let Ok(flush_guard) = self.source_flush.clone().try_lock_owned() else {
            return;
        };
        let runtime = Arc::clone(self);
        tokio::spawn(async move {
            let _flush_guard = flush_guard;
            if let Err(error) = runtime.repository.flush_image_proxy_sources().await {
                tracing::warn!(
                    error = %error,
                    token,
                    "failed to persist image proxy source access"
                );
            }
        });
    }

    fn touch_cache_entry_in_background(
        self: &Arc<Self>,
        token: String,
        variant: String,
        observed_fetched_at: DateTime<Utc>,
        last_accessed_at: DateTime<Utc>,
    ) {
        let runtime = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(error) = runtime
                .repository
                .touch_image_proxy_cache_entry(
                    &token,
                    &variant,
                    observed_fetched_at,
                    last_accessed_at,
                )
                .await
            {
                tracing::warn!(
                    error = %error,
                    token,
                    variant,
                    "failed to update image proxy cache access time"
                );
            }
        });
    }

    fn update_cache_metadata_in_background(
        self: &Arc<Self>,
        entry: ImageProxyCacheEntryRecord,
        lifecycle_guard: OwnedRwLockReadGuard<()>,
    ) {
        let runtime = Arc::clone(self);
        tokio::spawn(async move {
            let _lifecycle_guard = lifecycle_guard;
            if let Err(error) = runtime
                .repository
                .upsert_image_proxy_cache_entry(&entry)
                .await
            {
                tracing::warn!(
                    error = %error,
                    token = %entry.token,
                    variant = %entry.variant,
                    "failed to update image proxy cache metadata"
                );
            }
        });
    }

    fn persist_cache_entry_in_background(
        self: &Arc<Self>,
        token: String,
        variant: String,
        bytes: Vec<u8>,
        entry: ImageProxyCacheEntryRecord,
        lifecycle_guard: OwnedRwLockReadGuard<()>,
    ) {
        let runtime = Arc::clone(self);
        tokio::spawn(async move {
            let _lifecycle_guard = lifecycle_guard;
            if let Err(error) = runtime.persist_cache_entry(&entry, bytes).await {
                tracing::warn!(
                    error = %error,
                    token,
                    variant,
                    "failed to persist image proxy cache entry"
                );
            }
        });
    }

    /// Writes the row's file, then publishes the row, then removes the file
    /// another format of the same row left. A failed write removes nothing.
    async fn persist_cache_entry(
        &self,
        entry: &ImageProxyCacheEntryRecord,
        bytes: Vec<u8>,
    ) -> AppResult<()> {
        let _publication = self.cache_publication.write().await;
        self.write_cache_file_at(&self.entry_cache_path(entry), bytes)
            .await?;
        self.repository
            .upsert_image_proxy_cache_entry(entry)
            .await?;
        self.remove_obsolete_cache_file(entry).await?;
        if entry.content_type == ImageFormat::Jpeg {
            self.jpeg_wake.notify_one();
        }
        self.enforce_budget_after_write().await
    }

    async fn enforce_budget_after_write(&self) -> AppResult<()> {
        self.budget_dirty.store(true, Ordering::Release);
        let mut result = Ok(());
        loop {
            let Ok(gate) = self.budget_gate.try_lock() else {
                return result;
            };
            if self.budget_dirty.swap(false, Ordering::AcqRel)
                && let Err(error) = self.enforce_budget().await
            {
                result = Err(error);
            }
            // Release before checking for another write. A writer arriving
            // after this check can then acquire the gate itself; one that
            // skipped while we held it leaves dirty set for this loop.
            drop(gate);
            if !self.budget_dirty.load(Ordering::Acquire) {
                return result;
            }
        }
    }

    #[cfg(test)]
    async fn write_cache_file(&self, token: &str, variant: &str, bytes: &[u8]) -> AppResult<()> {
        self.write_cache_file_at(&self.cache_path(token, variant), bytes.to_vec())
            .await
    }

    async fn write_cache_file_at(&self, path: &Path, bytes: Vec<u8>) -> AppResult<()> {
        self.conversions.invalidate(Some(path));
        self.create_cache_dir().await?;
        // A staging file a crash leaves behind is a file no row names, which
        // the next reconcile removes.
        Disk::process()
            .write_atomic(path, bytes, Replace::Allowed, Access::Default)
            .await
            .map(drop)
            .map_err(cache_failure("write image cache"))
    }

    async fn create_cache_dir(&self) -> AppResult<()> {
        let disk = Disk::process();
        let created = disk.create_dir(&self.cache_dir, Parents::Create).await;
        created.map_err(cache_failure("create image cache"))
    }

    /// Brings the cache folder and its rows into agreement: a file no row
    /// names is removed, and a row whose file is missing or of the wrong
    /// size loses both. One visit of the folder answers which files exist;
    /// each file a row could name is measured from its own directory entry
    /// (no call on Windows, one `fstatat` on unix), and nothing else is
    /// probed.
    async fn reconcile_cache_state(&self) -> AppResult<()> {
        self.create_cache_dir().await?;
        let entries = self.repository.list_image_proxy_cache_entries_lru().await?;
        let candidates: std::collections::HashSet<PathBuf> = entries
            .iter()
            .flat_map(|entry| {
                let primary = self.entry_cache_path(entry);
                let legacy = self.cache_path(&entry.token, &entry.variant);
                [Some(primary.clone()), (legacy != primary).then_some(legacy)]
            })
            .flatten()
            .collect();
        let (listed, failure) = Disk::process()
            .visit(
                self.cache_dir.clone(),
                (Vec::new(), None),
                move |(listed, failure): &mut (Vec<(PathBuf, Option<u64>)>, Option<DiskError>),
                      entry| match entry {
                    Ok(entry) => {
                        let len = candidates
                            .contains(entry.path())
                            .then(|| entry.len().ok())
                            .flatten();
                        listed.push((entry.into_path(), len));
                        std::ops::ControlFlow::Continue(())
                    }
                    Err(error) => {
                        *failure = Some(error);
                        std::ops::ControlFlow::Break(())
                    }
                },
            )
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to inspect image cache: {}", error.words()))
            })?;
        let present: std::collections::HashSet<&Path> =
            listed.iter().map(|(path, _)| path.as_path()).collect();
        // The path each row's file lives at: the format's own name, or the
        // format-independent one older AVIF and WebP files used.
        let mut expected = HashMap::new();
        for entry in entries {
            let primary = self.entry_cache_path(&entry);
            let path = if own_extension(entry.content_type).is_some()
                && !present.contains(primary.as_path())
            {
                self.cache_path(&entry.token, &entry.variant)
            } else {
                primary
            };
            expected.insert(path, entry);
        }
        // Rows are deleted together at the end. The caller holds the cache
        // lifecycle lock for the whole pass, so nothing publishes in between;
        // on a failure, the rows already condemned are deleted before the
        // error returns.
        let mut stale_rows = Vec::new();
        let scanned = async {
            for (path, len) in &listed {
                let Some(entry) = expected.remove(path) else {
                    self.remove_cache_file(path).await?;
                    continue;
                };
                if *len != Some(entry.byte_size.max(0) as u64) {
                    self.remove_cache_file(path).await?;
                    stale_rows.push((entry.token, entry.variant));
                }
            }
            match failure {
                Some(error) => Err(AppError::Repository(format!(
                    "failed to inspect image cache: {}",
                    error.words()
                ))),
                None => AppResult::Ok(()),
            }
        }
        .await;
        if scanned.is_ok() {
            stale_rows.extend(
                expected
                    .into_values()
                    .map(|entry| (entry.token, entry.variant)),
            );
        }
        self.repository
            .delete_image_proxy_cache_entries(&stale_rows)
            .await?;
        scanned
    }

    async fn enforce_budget(&self) -> AppResult<()> {
        let max = self.effective_max_bytes();
        let ImageProxyCacheUsage {
            mut total_bytes,
            mut entry_count,
        } = self.repository.image_proxy_cache_usage().await?;
        while total_bytes > max && entry_count > 0 {
            let batch = self
                .repository
                .list_image_proxy_cache_entries_lru_oldest(EVICTION_BATCH)
                .await?;
            if batch.is_empty() {
                break;
            }
            // Every caller excludes other publishers for the whole pass (the
            // lifecycle write lock, or the publication write lock), so a
            // batch's rows are deleted together once its files are gone. A
            // file that fails to go leaves the rows before it deleted, as one
            // at a time did.
            let mut evicted = Vec::new();
            let mut removed = Ok(());
            let mut budget_met = false;
            for entry in batch {
                if total_bytes <= max {
                    budget_met = true;
                    break;
                }
                // The row's file is at its own name or its older one;
                // removing both needs no probe for which.
                removed = async {
                    self.remove_cache_file(&self.entry_cache_path(&entry))
                        .await?;
                    self.remove_obsolete_cache_file(&entry).await
                }
                .await;
                if removed.is_err() {
                    break;
                }
                total_bytes = total_bytes.saturating_sub(entry.byte_size.max(0) as u64);
                entry_count = entry_count.saturating_sub(1);
                evicted.push((entry.token, entry.variant));
            }
            self.repository
                .delete_image_proxy_cache_entries(&evicted)
                .await?;
            removed?;
            if budget_met {
                return Ok(());
            }
        }
        Ok(())
    }

    async fn remove_cache_file(&self, path: &Path) -> AppResult<()> {
        self.conversions.invalidate(Some(path));
        match Disk::process().remove(path, Remove::File).await {
            Ok(_) => Ok(()),
            Err(error) => Err(AppError::Repository(format!(
                "failed to remove image cache file {}: {}",
                path.display(),
                error.words()
            ))),
        }
    }

    fn entry_cache_path(&self, entry: &ImageProxyCacheEntryRecord) -> PathBuf {
        let path = self.cache_path(&entry.token, &entry.variant);
        match own_extension(entry.content_type) {
            Some(extension) => path.with_extension(extension),
            None => path,
        }
    }

    /// The row's file. AVIF and WebP written before they had their own
    /// names are at the format-independent one, which is read only when the
    /// own name is missing.
    async fn read_cache_file(
        &self,
        entry: &ImageProxyCacheEntryRecord,
    ) -> Result<Vec<u8>, DiskError> {
        let disk = Disk::process();
        match disk.read(self.entry_cache_path(entry)).await {
            Err(error)
                if error.reason() == reason::DISK_PATH_MISSING
                    && own_extension(entry.content_type).is_some() =>
            {
                disk.read(self.cache_path(&entry.token, &entry.variant))
                    .await
            }
            read => read,
        }
    }

    /// Removes the files this row's other formats would have left: the
    /// format-independent name for a row whose format has its own, or the
    /// row's own `.avif` and `.webp` for a row stored under the
    /// format-independent name. Only names of this token and variant are
    /// touched, and a name with no file is no error, so nothing is probed.
    async fn remove_obsolete_cache_file(
        &self,
        entry: &ImageProxyCacheEntryRecord,
    ) -> AppResult<()> {
        let legacy = self.cache_path(&entry.token, &entry.variant);
        if own_extension(entry.content_type).is_some() {
            return self.remove_cache_file(&legacy).await;
        }
        self.remove_cache_file(&legacy.with_extension(ImageFormat::Avif.as_str()))
            .await?;
        self.remove_cache_file(&legacy.with_extension(ImageFormat::Webp.as_str()))
            .await
    }

    /// Removes a cached JPEG the conversion refused as cut short: that row's
    /// own file, then that row, under the lifecycle write lock, and only
    /// while the row is still the one that was read and nothing touched its
    /// file since. The file goes first, so a removal that fails leaves the
    /// row and its file as they were.
    async fn drop_truncated_jpeg(
        &self,
        entry: &ImageProxyCacheEntryRecord,
        conversion: &ConversionWatch,
    ) -> AppResult<()> {
        let _guard = self.cache_lifecycle.write().await;
        let Some(current) = self
            .repository
            .get_image_proxy_cache_entry(&entry.token, &entry.variant)
            .await?
        else {
            return Ok(());
        };
        if !conversion.valid.load(Ordering::Acquire) || !same_cached_image(entry, &current) {
            return Ok(());
        }
        self.remove_cache_file(&self.entry_cache_path(&current))
            .await?;
        self.repository
            .delete_image_proxy_cache_entries(&[(current.token, current.variant)])
            .await?;
        tracing::debug!(token = %entry.token, variant = %entry.variant, "dropped cached JPEG cut short");
        Ok(())
    }

    fn cache_path(&self, token: &str, variant: &str) -> PathBuf {
        let key = blake3::hash(format!("{token}\0{variant}").as_bytes())
            .to_hex()
            .to_string();
        self.cache_dir.join(format!("{key}.image"))
    }
}

#[async_trait]
impl ImageProxyCacheControl for ImageProxyRuntime {
    async fn list_cached_jpegs(
        &self,
        limit: usize,
        after: Option<(&str, &str)>,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
        if !cfg!(feature = "image-processing") {
            return Ok(Vec::new());
        }
        self.repository.list_cached_jpegs(limit, after).await
    }

    async fn wait_for_cached_jpeg(&self) {
        self.jpeg_wake.notified().await;
    }

    async fn optimize_cached_jpeg(
        &self,
        entry: ImageProxyCacheEntryRecord,
        processor: Arc<dyn TitleImageProcessor>,
    ) -> AppResult<bool> {
        let (bytes, width, conversion) = {
            let _guard = self.cache_lifecycle.read().await;
            let _publication = self.cache_publication.read().await;
            let Some(current) = self
                .repository
                .get_image_proxy_cache_entry(&entry.token, &entry.variant)
                .await?
            else {
                return Ok(false);
            };
            if entry.content_type != ImageFormat::Jpeg || !same_cached_image(&entry, &current) {
                return Ok(false);
            }
            if entry.byte_size <= 0 || entry.byte_size as u64 > MAX_SOURCE_BYTES as u64 {
                return Err(AppError::validation_refused(
                    crate::error_reasons::CachedImageReason::JpegTooLarge,
                    "cached JPEG exceeds source size limit",
                ));
            }
            let Some(source) = self.repository.get_image_proxy_source(&entry.token).await? else {
                return Ok(false);
            };
            let Some(width) = conversion_width(source.image_kind, &entry.variant) else {
                return Err(AppError::validation_refused(
                    crate::error_reasons::CachedImageReason::JpegKindUnsupported,
                    "unsupported cached JPEG kind",
                ));
            };
            let source_path = self.cache_path(&entry.token, &entry.variant);
            let conversion = self.conversions.watch(source_path.clone());
            #[cfg(test)]
            self.jpeg_source_reads.fetch_add(1, Ordering::Relaxed);
            let bytes = match Disk::process().read(source_path).await {
                Ok(bytes) => bytes,
                Err(error) if error.reason() == reason::DISK_PATH_MISSING => return Ok(false),
                Err(error) => return Err(cache_failure("read cached JPEG")(error)),
            };
            if bytes.len() as i64 != entry.byte_size {
                return Ok(false);
            }
            (bytes, width, conversion)
        };
        let encoded = match processor.encode_cached_jpeg(bytes, width).await {
            Ok(encoded) => encoded,
            Err(error) => {
                // A JPEG cut short is dropped, so the next request for it
                // downloads it again; any other refusal leaves it cached.
                match error.validation_reason().and_then(ImageDecodeReason::parse) {
                    Some(ImageDecodeReason::Truncated) => {
                        self.drop_truncated_jpeg(&entry, &conversion).await?;
                    }
                    Some(
                        ImageDecodeReason::DecodeFailed
                        | ImageDecodeReason::FormatDetectionFailed
                        | ImageDecodeReason::DimensionsEmpty
                        | ImageDecodeReason::DimensionsTooLarge
                        | ImageDecodeReason::JpegSamplingUnsupported
                        | ImageDecodeReason::FormatUnsupported,
                    )
                    | None => {}
                }
                return Err(error);
            }
        };
        if !valid_raster_bytes(ImageFormat::Webp, &encoded) {
            return Err(AppError::validation_refused(
                crate::error_reasons::CachedImageReason::WebpInvalid,
                "cached JPEG encoder returned invalid WebP",
            ));
        }

        // Encoding holds no cache lock. Recheck after refresh/eviction/reset, then publish
        // the separate WebP file before switching metadata and deleting the JPEG.
        let _guard = self.cache_lifecycle.write().await;
        let Some(mut current) = self
            .repository
            .get_image_proxy_cache_entry(&entry.token, &entry.variant)
            .await?
        else {
            return Ok(false);
        };
        if !conversion.valid.load(Ordering::Acquire) || !same_cached_image(&entry, &current) {
            return Ok(false);
        }
        let legacy = self.cache_path(&entry.token, &entry.variant);
        current.content_type = ImageFormat::Webp;
        let webp_bytes = encoded.len();
        current.byte_size = webp_bytes as i64;
        self.write_cache_file_at(&self.entry_cache_path(&current), encoded)
            .await?;
        self.repository
            .upsert_image_proxy_cache_entry(&current)
            .await?;
        self.remove_cache_file(&legacy).await?;
        self.enforce_budget().await?;
        tracing::debug!(token = %entry.token, variant = %entry.variant, width, source_bytes = entry.byte_size, webp_bytes, "optimized cached JPEG");
        Ok(true)
    }

    async fn clear_cache(&self) -> AppResult<()> {
        ImageProxyRuntime::clear_cache(self).await
    }

    async fn set_configured_max_bytes(&self, value: u64) -> AppResult<()> {
        let _lifecycle_guard = self.cache_lifecycle.write().await;
        self.configured_cache_bytes.store(value, Ordering::Relaxed);
        self.enforce_budget().await
    }
}

fn same_cached_image(a: &ImageProxyCacheEntryRecord, b: &ImageProxyCacheEntryRecord) -> bool {
    a.content_type == b.content_type
        && a.byte_size == b.byte_size
        && a.fetched_at == b.fetched_at
        && a.upstream_etag == b.upstream_etag
        && a.upstream_last_modified == b.upstream_last_modified
}

/// The title artwork a refused fetch says is gone: the title, kind and
/// address the token was issued for. Only a title-owned poster or fanart
/// counts, and only a fetch of that exact address: a host that refuses a size
/// variant (a TMDB `w300`, say) has said nothing about the original, and a
/// picker thumbnail is not owned by any title.
fn gone_title_artwork<'a>(
    source: &'a ImageProxySourceRecord,
    fetched_url: &str,
) -> Option<(&'a str, TitleImageKind, &'a str)> {
    let source_url = source.upstream_url.as_deref()?;
    if approved_upstream_url(source_url).as_deref() != Some(fetched_url) {
        return None;
    }
    let (title_id, kind) = title_artwork_owner(source)?;
    Some((title_id, kind, source_url))
}

/// The title and artwork kind a source stands for, when it is a title's
/// poster or fanart: the only images stored as title artwork.
fn title_artwork_owner(source: &ImageProxySourceRecord) -> Option<(&str, TitleImageKind)> {
    if source.owner_type != Some(ImageProxyOwnerType::Title) {
        return None;
    }
    let kind = match source.image_kind {
        ImageProxyKind::Poster => TitleImageKind::Poster,
        ImageProxyKind::Fanart => TitleImageKind::Fanart,
        ImageProxyKind::EpisodeStill | ImageProxyKind::Person => return None,
    };
    Some((source.owner_id.as_deref()?, kind))
}

fn image_outbound_http_client() -> OutboundHttpClient {
    OutboundHttpClient::new(no_redirect_reqwest_client(), RateLimitRegistry::isolated())
}

fn image_fetch_policy() -> RequestPolicy {
    RequestPolicy::safe_read("image_proxy", "image_proxy_fetch")
        .with_max_retries(1)
        .with_backoff(Duration::from_millis(250), Duration::from_secs(3))
        .with_host_rps_limit(
            IMAGE_PROXY_HOST_RPS_LANE,
            HostRpsProfile::limited(IMAGE_PROXY_HOST_RPS, IMAGE_PROXY_HOST_RPS_BURST),
        )
}

/// Whether the proxy serves `variant` of `kind`.
fn variant_allowed(kind: ImageProxyKind, variant: &str) -> bool {
    image_proxy_variant(kind, variant).is_some()
}

/// The widest a cached JPEG of `variant` of `kind` is re-encoded at. A
/// variant the proxy no longer serves, cached by an earlier version, takes
/// its kind's widest.
fn conversion_width(kind: ImageProxyKind, variant: &str) -> Option<u32> {
    let variants = image_proxy_variants(kind);
    let chosen = variants
        .iter()
        .find(|candidate| candidate.name == variant)
        .or(variants.first())?;
    Some(chosen.width)
}

/// The extension of a format whose cache file has its own name. Other
/// formats share the format-independent `.image` name.
fn own_extension(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Avif | ImageFormat::Webp => Some(format.as_str()),
        ImageFormat::Jpeg | ImageFormat::Png => None,
    }
}

fn valid_token(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The image format a response's `Content-Type` header names, parameters
/// and case aside, when it is one the proxy serves.
fn approved_content_type(value: &str) -> Option<ImageFormat> {
    ImageFormat::from_content_type(&value.split(';').next()?.trim().to_ascii_lowercase())
}

/// Structural container check only: the bytes are served verbatim to the
/// browser, so a full decode buys nothing and costs a CPU-bound pass per
/// fetch. Walk container boundaries so a complete image may have trailing
/// bytes without mistaking a marker inside metadata for its actual trailer.
fn valid_raster_bytes(format: ImageFormat, bytes: &[u8]) -> bool {
    match format {
        ImageFormat::Jpeg => complete_jpeg_container(bytes),
        ImageFormat::Png => complete_png_container(bytes),
        ImageFormat::Webp => {
            bytes.len() >= 12
                && bytes.starts_with(b"RIFF")
                && &bytes[8..12] == b"WEBP"
                && u32::from_le_bytes(bytes[4..8].as_array().copied().unwrap_or_default()) as usize
                    + 8
                    == bytes.len()
        }
        ImageFormat::Avif => {
            bytes.len() >= 12
                && &bytes[4..8] == b"ftyp"
                && bytes[8..bytes.len().min(64)]
                    .array_windows::<4>()
                    .any(|brand| matches!(brand, b"avif" | b"avis"))
        }
    }
}

fn complete_jpeg_container(bytes: &[u8]) -> bool {
    if !bytes.starts_with(&[0xff, 0xd8]) {
        return false;
    }
    let mut offset = 2;
    let mut in_scan = false;
    let mut saw_scan = false;
    while offset < bytes.len() {
        if in_scan {
            let Some(next_marker) = bytes[offset..].iter().position(|byte| *byte == 0xff) else {
                return false;
            };
            offset += next_marker;
        }
        if bytes.get(offset) != Some(&0xff) {
            return false;
        }
        while bytes.get(offset) == Some(&0xff) {
            offset += 1;
        }
        let Some(&marker) = bytes.get(offset) else {
            return false;
        };
        offset += 1;
        match marker {
            0x00 | 0xd0..=0xd7 if in_scan => continue,
            0xd9 => return saw_scan,
            0x01 => continue,
            0x00 | 0xd0..=0xd8 => return false,
            _ => {}
        }
        let Some(length_bytes) = bytes.get(offset..offset + 2) else {
            return false;
        };
        let length = usize::from(u16::from_be_bytes([length_bytes[0], length_bytes[1]]));
        if length < 2 || length > bytes.len() - offset {
            return false;
        }
        offset += length;
        // DNL can interrupt entropy data without ending the current scan.
        in_scan = marker == 0xda || (in_scan && marker == 0xdc);
        saw_scan |= in_scan;
    }
    false
}

fn complete_png_container(bytes: &[u8]) -> bool {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    let mut offset = 8;
    while let Some(header) = bytes.get(offset..offset + 8) {
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let Some(end) = offset
            .checked_add(12)
            .and_then(|start| start.checked_add(length))
        else {
            return false;
        };
        if end > bytes.len() {
            return false;
        }
        if &header[4..] == b"IEND" {
            return length == 0 && &bytes[offset + 8..end] == b"\xaeB`\x82";
        }
        offset = end;
    }
    false
}

fn cached_blob(entry: &ImageProxyCacheEntryRecord, bytes: Vec<u8>) -> ImageProxyBlob {
    ImageProxyBlob {
        content_type: entry.content_type,
        etag: content_etag(&bytes),
        bytes,
    }
}

fn content_etag(bytes: &[u8]) -> String {
    format!("\"blake3:{}\"", blake3::hash(bytes).to_hex())
}

fn outbound_error(error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::DispatchRejected => AppError::canceled("outbound dispatch is closed"),
        OutboundHttpError::RateLimited(rate_limited) => AppError::Repository(format!(
            "image proxy fetch was rate limited{}",
            rate_limited
                .retry_after
                .map_or_default(|delay| format!(" for {}s", delay.as_secs()))
        )),
        OutboundHttpError::Transport { source, .. } => {
            AppError::Repository(format!("image proxy fetch failed: {source}"))
        }
    }
}

/// The repository error the image cache raises for a failed disk call.
fn cache_failure(action: &'static str) -> impl FnOnce(DiskError) -> AppError {
    move |error| AppError::Repository(format!("failed to {action}: {}", error.words()))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, Weak};
    use std::time::Duration;

    /// Polls `condition` until it holds, panicking after a 30 s hang guard.
    async fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
        let reached = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            while !condition() {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        })
        .await;
        assert!(reached.is_ok(), "timed out waiting until {what}");
    }

    /// Returns once every task on the runtime is parked. Only valid on a
    /// paused clock: tokio advances paused time only when no task can run
    /// and no blocking work is in flight, so this sleep cannot complete while
    /// a spawned task still has work.
    async fn run_until_idle() {
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    }

    use super::{
        DEFAULT_CACHE_BYTES, IMAGE_PROXY_HOST_RPS, IMAGE_PROXY_HOST_RPS_BURST,
        IMAGE_PROXY_HOST_RPS_LANE, ImageProxyAnswer, ImageProxyRuntime, conversion_width,
        image_fetch_policy, image_outbound_http_client, image_upstream_variant_url,
        valid_raster_bytes, valid_token, variant_allowed,
    };
    use super::{approved_content_type, approved_upstream_url, gone_title_artwork};
    use async_trait::async_trait;
    use chrono::Utc;
    use scryer_application::{
        AppResult, ImageFormat, ImageProxyCacheControl, ImageProxyCacheEntryRecord,
        ImageProxyCacheUsage, ImageProxyKind, ImageProxyOwnerType, ImageProxyRegistration,
        ImageProxyRepository, ImageProxySourceRecord, TitleImageBlob, TitleImageKind,
        TitleImageRepository, TitleImageSourceResult, TitleImageSyncTask,
    };
    use scryer_domain::NewDomainEvent;
    use scryer_outbound_http::{HostKey, HostRpsProfile, HostRpsProfileSource, RateLimitRegistry};
    use tokio::sync::Notify;

    struct GatedJpegProcessor {
        started: Notify,
        release: tokio::sync::Semaphore,
    }

    #[async_trait]
    impl scryer_application::TitleImageProcessor for GatedJpegProcessor {
        async fn start_encoding_workers(&self) -> AppResult<()> {
            Ok(())
        }

        async fn encode_cached_jpeg(&self, _bytes: Vec<u8>, width: u32) -> AppResult<Vec<u8>> {
            assert_eq!(width, 300);
            self.started.notify_one();
            self.release.acquire().await.unwrap().forget();
            Ok([&b"RIFF"[..], &20u32.to_le_bytes(), b"WEBP", &[0u8; 16]].concat())
        }

        async fn fetch_and_process_image(
            &self,
            _: TitleImageKind,
            _: &str,
            _: Vec<scryer_application::TitleImageVariantSpec>,
        ) -> AppResult<TitleImageSourceResult> {
            unreachable!("disk conversion must never fetch a library master")
        }
    }

    async fn jpeg_fixture(
        block_metadata: bool,
    ) -> (
        tempfile::TempDir,
        Arc<ImageProxyRuntime>,
        Arc<TestImageRepository>,
        ImageProxyCacheEntryRecord,
        Arc<GatedJpegProcessor>,
    ) {
        let temp = tempfile::tempdir().unwrap();
        let entry = ImageProxyCacheEntryRecord {
            token: "a".repeat(64),
            variant: "w250".into(),
            content_type: ImageFormat::Jpeg,
            byte_size: 4,
            upstream_etag: Some("original-etag".into()),
            upstream_last_modified: None,
            fetched_at: Utc::now(),
            last_accessed_at: Utc::now(),
        };
        let repo = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: entry.token.clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Discovery),
                owner_id: Some("discovery-1".into()),
                image_kind: ImageProxyKind::Poster,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(vec![entry.clone()]),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: block_metadata.then(|| Arc::new(Notify::new())),
            cache_write_release: block_metadata.then(|| Arc::new(Notify::new())),
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let titles = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "unused".into(),
                bytes: vec![],
            },
            reads: AtomicUsize::new(0),
        });
        let mut runtime = ImageProxyRuntime::new(repo.clone(), titles, temp.path());
        runtime.environment_override_bytes = None;
        let runtime = Arc::new(runtime);
        runtime
            .write_cache_file(&entry.token, &entry.variant, b"jpeg")
            .await
            .unwrap();
        let processor = Arc::new(GatedJpegProcessor {
            started: Notify::new(),
            release: tokio::sync::Semaphore::new(0),
        });
        (temp, runtime, repo, entry, processor)
    }

    #[tokio::test]
    async fn jpeg_conversion_reads_once_and_rejects_replaced_or_recreated_sources() {
        tokio::time::timeout(Duration::from_secs(30), async {
            for change in ["replace", "clear", "evict"] {
                let (_temp, runtime, repo, entry, processor) = jpeg_fixture(false).await;
                let task_runtime = runtime.clone();
                let task_entry = entry.clone();
                let task_processor = processor.clone();
                let task = tokio::spawn(async move {
                    task_runtime
                        .optimize_cached_jpeg(task_entry, task_processor)
                        .await
                });
                processor.started.notified().await;
                assert_eq!(runtime.jpeg_source_reads.load(Ordering::Relaxed), 1);
                match change {
                    "clear" => runtime.clear_cache().await.unwrap(),
                    "evict" => {
                        runtime.set_configured_max_bytes(0).await.unwrap();
                        runtime
                            .set_configured_max_bytes(DEFAULT_CACHE_BYTES)
                            .await
                            .unwrap();
                    }
                    _ => {}
                }
                // Even identical metadata must not let a stale conversion
                // overwrite a newly published source with the same byte count.
                runtime
                    .write_cache_file(&entry.token, &entry.variant, b"new!")
                    .await
                    .unwrap();
                repo.upsert_image_proxy_cache_entry(&entry).await.unwrap();
                processor.release.add_permits(1);
                assert!(!task.await.unwrap().unwrap(), "{change}");
                assert_eq!(runtime.jpeg_source_reads.load(Ordering::Relaxed), 1);
                assert_eq!(
                    tokio::fs::read(runtime.cache_path(&entry.token, &entry.variant))
                        .await
                        .unwrap(),
                    b"new!"
                );
                assert!(runtime.conversions.entries.lock().unwrap().is_empty());
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn jpeg_conversion_failed_publication_preserves_source() {
        tokio::time::timeout(Duration::from_secs(30), async {
            let (_temp, runtime, _repo, entry, processor) = jpeg_fixture(false).await;
            tokio::fs::create_dir(
                runtime
                    .cache_path(&entry.token, &entry.variant)
                    .with_extension("webp"),
            )
            .await
            .unwrap();
            processor.release.add_permits(1);
            assert!(
                runtime
                    .optimize_cached_jpeg(entry.clone(), processor)
                    .await
                    .is_err()
            );
            assert_eq!(runtime.jpeg_source_reads.load(Ordering::Relaxed), 1);
            assert_eq!(
                tokio::fs::read(runtime.cache_path(&entry.token, &entry.variant))
                    .await
                    .unwrap(),
                b"jpeg"
            );
            assert!(runtime.conversions.entries.lock().unwrap().is_empty());
        })
        .await
        .unwrap();
    }

    /// Refuses a cached JPEG whose bytes are `cut!` as cut short and one
    /// whose bytes are `bad!` as undecodable, and converts any other. While
    /// it encodes, it can make the cache folder read-only, so removing a file
    /// there fails.
    #[cfg(unix)]
    #[derive(Default)]
    struct RefusingJpegProcessor {
        lock_folder: Option<std::path::PathBuf>,
    }

    #[cfg(unix)]
    #[async_trait]
    impl scryer_application::TitleImageProcessor for RefusingJpegProcessor {
        async fn start_encoding_workers(&self) -> AppResult<()> {
            Ok(())
        }

        async fn encode_cached_jpeg(&self, bytes: Vec<u8>, _width: u32) -> AppResult<Vec<u8>> {
            use std::os::unix::fs::PermissionsExt;
            if let Some(folder) = &self.lock_folder {
                std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555)).unwrap();
            }
            match bytes.as_slice() {
                b"cut!" => Err(scryer_application::AppError::validation_refused(
                    crate::error_reasons::ImageDecodeReason::Truncated,
                    "JPEG data ends before the last pixel",
                )),
                b"bad!" => Err(scryer_application::AppError::validation_refused(
                    crate::error_reasons::CachedImageReason::JpegDecodeFailed,
                    "failed to decode cached JPEG",
                )),
                _ => Ok([&b"RIFF"[..], &20u32.to_le_bytes(), b"WEBP", &[0u8; 16]].concat()),
            }
        }

        async fn fetch_and_process_image(
            &self,
            _: TitleImageKind,
            _: &str,
            _: Vec<scryer_application::TitleImageVariantSpec>,
        ) -> AppResult<TitleImageSourceResult> {
            unreachable!("disk conversion must never fetch a library master")
        }
    }

    /// A cached JPEG the conversion refuses as cut short loses its own row
    /// and file, so the next request downloads it again. Another variant of
    /// the same image, another image and a healthy JPEG keep theirs; another
    /// refusal leaves the JPEG cached; a removal that fails leaves the row
    /// and its file.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_cached_jpeg_cut_short_loses_only_its_own_row_and_file() {
        use std::os::unix::fs::PermissionsExt;
        let (_temp, runtime, repo, cut, _) = jpeg_fixture(false).await;
        let others = [
            ImageProxyCacheEntryRecord {
                variant: "w500".into(),
                ..cut.clone()
            },
            ImageProxyCacheEntryRecord {
                token: "b".repeat(64),
                ..cut.clone()
            },
            ImageProxyCacheEntryRecord {
                variant: "w92".into(),
                ..cut.clone()
            },
        ];
        let others_bytes: [&[u8]; 3] = [b"cut!", b"cut!", b"jpeg"];
        for (other, bytes) in others.iter().zip(others_bytes) {
            runtime
                .write_cache_file(&other.token, &other.variant, bytes)
                .await
                .unwrap();
            repo.upsert_image_proxy_cache_entry(other).await.unwrap();
        }
        let path = runtime.cache_path(&cut.token, &cut.variant);
        let kept = async |runtime: &ImageProxyRuntime, repo: &TestImageRepository| {
            for (other, bytes) in others.iter().zip(others_bytes) {
                assert!(
                    repo.get_image_proxy_cache_entry(&other.token, &other.variant)
                        .await
                        .unwrap()
                        .is_some(),
                    "{} {}",
                    other.token,
                    other.variant
                );
                assert_eq!(
                    tokio::fs::read(runtime.cache_path(&other.token, &other.variant))
                        .await
                        .unwrap(),
                    bytes
                );
            }
        };
        let cached = async |repo: &TestImageRepository| {
            repo.get_image_proxy_cache_entry(&cut.token, &cut.variant)
                .await
                .unwrap()
                .is_some()
        };

        // Another refusal leaves the JPEG cached.
        runtime
            .write_cache_file(&cut.token, &cut.variant, b"bad!")
            .await
            .unwrap();
        let processor = Arc::new(RefusingJpegProcessor::default());
        let refused = runtime
            .optimize_cached_jpeg(cut.clone(), processor.clone())
            .await
            .unwrap_err();
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::CachedImageReason::JpegDecodeFailed.code())
        );
        assert!(cached(&repo).await);
        assert_eq!(tokio::fs::read(&path).await.unwrap(), b"bad!");

        // A removal that fails leaves the row and its file.
        runtime
            .write_cache_file(&cut.token, &cut.variant, b"cut!")
            .await
            .unwrap();
        let folder = path.parent().unwrap().to_path_buf();
        let locking = Arc::new(RefusingJpegProcessor {
            lock_folder: Some(folder.clone()),
        });
        let failed = runtime.optimize_cached_jpeg(cut.clone(), locking).await;
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(failed.unwrap_err().validation_reason().is_none());
        assert!(cached(&repo).await);
        assert_eq!(tokio::fs::read(&path).await.unwrap(), b"cut!");
        assert_eq!(repo.cache_deletes.load(Ordering::Relaxed), 0);

        // Cut short: its own row and file go, and nothing else.
        let refused = runtime
            .optimize_cached_jpeg(cut.clone(), processor)
            .await
            .unwrap_err();
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::ImageDecodeReason::Truncated.code())
        );
        assert!(!cached(&repo).await);
        assert_eq!(
            tokio::fs::read(&path).await.unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        assert_eq!(repo.cache_deletes.load(Ordering::Relaxed), 1);
        kept(&runtime, &repo).await;
        assert!(runtime.conversions.entries.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn jpeg_conversion_survives_restart_and_obeys_cache_budget() {
        let (temp, runtime, repo, entry, processor) = jpeg_fixture(false).await;
        processor.release.add_permits(1);
        assert!(
            runtime
                .optimize_cached_jpeg(entry.clone(), processor.clone())
                .await
                .unwrap()
        );
        assert!(
            !tokio::fs::try_exists(runtime.cache_path(&entry.token, &entry.variant))
                .await
                .unwrap()
        );
        let converted = repo
            .get_image_proxy_cache_entry(&entry.token, &entry.variant)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(converted.content_type, ImageFormat::Webp);
        assert_eq!(runtime.jpeg_source_reads.load(Ordering::Relaxed), 1);
        assert!(runtime.conversions.entries.lock().unwrap().is_empty());
        assert_eq!(converted.upstream_etag, entry.upstream_etag);
        assert_eq!(converted.fetched_at, entry.fetched_at);
        assert!(
            !runtime
                .optimize_cached_jpeg(entry.clone(), processor)
                .await
                .unwrap()
        );
        let mut restarted = ImageProxyRuntime::new(repo, runtime.title_images.clone(), temp.path());
        restarted.environment_override_bytes = None;
        let restarted = Arc::new(restarted);
        restarted.prune().await.unwrap();
        let blob = restarted
            .resolve(&entry.token, &entry.variant)
            .await
            .unwrap();
        assert_eq!(blob.content_type, ImageFormat::Webp);
        assert_eq!(blob.bytes.len() as i64, converted.byte_size);
        restarted.set_configured_max_bytes(0).await.unwrap();
        assert!(
            !tokio::fs::try_exists(restarted.entry_cache_path(&converted))
                .await
                .unwrap()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn jpeg_refresh_publishes_format_and_bytes_together_and_wakes_encoding() {
        let (_temp, runtime, repo, jpeg, _processor) = jpeg_fixture(true).await;
        let mut avif = jpeg.clone();
        avif.content_type = ImageFormat::Avif;
        avif.byte_size = 3;
        repo.cache_entries.lock().unwrap()[0] = avif.clone();
        runtime
            .write_cache_file_at(&runtime.entry_cache_path(&avif), b"old".to_vec())
            .await
            .unwrap();
        let guard = runtime.cache_lifecycle.clone().read_owned().await;
        runtime.persist_cache_entry_in_background(
            jpeg.token.clone(),
            jpeg.variant.clone(),
            b"jpeg".to_vec(),
            jpeg.clone(),
            guard,
        );
        repo.cache_write_started.as_ref().unwrap().notified().await;
        let reader_runtime = runtime.clone();
        let reader_entry = jpeg.clone();
        let reader = tokio::spawn(async move {
            reader_runtime
                .resolve(&reader_entry.token, &reader_entry.variant)
                .await
                .unwrap()
        });
        // The reader is now parked behind the in-flight publication.
        run_until_idle().await;
        assert!(!reader.is_finished());
        repo.cache_write_release.as_ref().unwrap().notify_one();
        tokio::time::timeout(
            std::time::Duration::from_secs(30),
            runtime.wait_for_cached_jpeg(),
        )
        .await
        .unwrap();
        let blob = reader.await.unwrap();
        assert_eq!(blob.content_type, ImageFormat::Jpeg);
        assert_eq!(blob.bytes, b"jpeg");
        assert!(
            !tokio::fs::try_exists(runtime.entry_cache_path(&avif))
                .await
                .unwrap()
        );
        assert_eq!(repo.cache_deletes.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn jpeg_conversion_does_not_resurrect_a_cleared_cache() {
        let (_temp, runtime, _repo, entry, processor) = jpeg_fixture(false).await;
        let task_runtime = runtime.clone();
        let task_processor = processor.clone();
        let task_entry = entry.clone();
        let task = tokio::spawn(async move {
            task_runtime
                .optimize_cached_jpeg(task_entry, task_processor)
                .await
        });
        processor.started.notified().await;
        runtime.clear_cache().await.unwrap();
        processor.release.add_permits(1);
        assert!(!task.await.unwrap().unwrap());
        assert!(
            runtime
                .resolve(&entry.token, &entry.variant)
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn jpeg_conversion_abandoned_before_metadata_commit_preserves_original() {
        let (_temp, runtime, repo, entry, processor) = jpeg_fixture(true).await;
        processor.release.add_permits(1);
        let task_runtime = runtime.clone();
        let task_entry = entry.clone();
        let task = tokio::spawn(async move {
            task_runtime
                .optimize_cached_jpeg(task_entry, processor)
                .await
        });
        repo.cache_write_started.as_ref().unwrap().notified().await;
        let webp_path = runtime
            .cache_path(&entry.token, &entry.variant)
            .with_extension("webp");
        assert!(tokio::fs::try_exists(&webp_path).await.unwrap());
        assert_eq!(
            tokio::fs::read(runtime.cache_path(&entry.token, &entry.variant))
                .await
                .unwrap(),
            b"jpeg"
        );
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        let blob = runtime.resolve(&entry.token, &entry.variant).await.unwrap();
        assert_eq!(blob.content_type, ImageFormat::Jpeg);
        assert_eq!(blob.bytes, b"jpeg");
        runtime.prune().await.unwrap();
        assert!(!tokio::fs::try_exists(webp_path).await.unwrap());
        assert!(
            tokio::fs::try_exists(runtime.cache_path(&entry.token, &entry.variant))
                .await
                .unwrap()
        );
    }

    /// AVIF rows already converted, and WebP rows, are served from their own
    /// name or the older format-independent one, survive a reconcile, and
    /// leave nothing behind when evicted.
    #[tokio::test]
    async fn avif_and_webp_rows_are_served_from_either_name_and_evicted_whole() {
        for (content_type, legacy_name) in [
            (ImageFormat::Avif, false),
            (ImageFormat::Avif, true),
            (ImageFormat::Webp, false),
            (ImageFormat::Webp, true),
        ] {
            let case = format!("{content_type:?} legacy={legacy_name}");
            let (_temp, runtime, repo, jpeg, _processor) = jpeg_fixture(false).await;
            let mut entry = jpeg.clone();
            entry.content_type = content_type;
            entry.byte_size = 6;
            repo.cache_entries.lock().unwrap()[0] = entry.clone();
            let legacy = runtime.cache_path(&entry.token, &entry.variant);
            let own = runtime.entry_cache_path(&entry);
            assert_ne!(legacy, own, "{case}");
            let path = if legacy_name { &legacy } else { &own };
            runtime
                .write_cache_file_at(path, b"pixels".to_vec())
                .await
                .unwrap();
            for _ in 0..2 {
                let blob = runtime.resolve(&entry.token, &entry.variant).await;
                let blob = blob.unwrap_or_else(|| panic!("{case}"));
                assert_eq!(blob.content_type, content_type, "{case}");
                assert_eq!(blob.bytes, b"pixels", "{case}");
                // The reconcile keeps the row and its file.
                runtime.prune().await.unwrap();
            }
            assert!(tokio::fs::try_exists(path).await.unwrap(), "{case}");
            runtime.set_configured_max_bytes(0).await.unwrap();
            for gone in [&legacy, &own] {
                assert!(!tokio::fs::try_exists(gone).await.unwrap(), "{case}");
            }
            assert!(repo.cache_entries.lock().unwrap().is_empty(), "{case}");
        }
    }

    /// A converted row refetched as a fresh JPEG or PNG loses its own `.webp`
    /// and `.avif` once the new file is written, and only those: another
    /// token's and another variant's files stay, and so does the new file. A
    /// write that fails removes nothing.
    #[tokio::test]
    async fn a_refetched_jpeg_or_png_removes_only_its_own_converted_files() {
        for content_type in [ImageFormat::Jpeg, ImageFormat::Png] {
            let (_temp, runtime, repo, jpeg, _processor) = jpeg_fixture(false).await;
            let mut row = jpeg.clone();
            row.content_type = content_type;
            row.byte_size = 5;
            let fresh = runtime.entry_cache_path(&row);
            let own = runtime.cache_path(&row.token, &row.variant);
            let own_webp = own.with_extension("webp");
            let own_avif = own.with_extension("avif");
            let other_token = runtime
                .cache_path(&"b".repeat(64), &row.variant)
                .with_extension("webp");
            let other_variant = runtime.cache_path(&row.token, "w70").with_extension("webp");
            let unrelated = [&other_token, &other_variant];
            for path in [&own_webp, &own_avif, &other_token, &other_variant] {
                runtime
                    .write_cache_file_at(path, b"older".to_vec())
                    .await
                    .unwrap();
            }

            // A directory where the new file goes makes its write fail.
            let _ = tokio::fs::remove_file(&fresh).await;
            tokio::fs::create_dir(&fresh).await.unwrap();
            let refused = runtime.persist_cache_entry(&row, b"fresh".to_vec()).await;
            assert!(refused.is_err(), "{content_type:?}");
            for path in [&own_webp, &own_avif, &other_token, &other_variant] {
                assert_eq!(
                    tokio::fs::read(path).await.unwrap(),
                    b"older",
                    "{content_type:?} {}",
                    path.display()
                );
            }
            assert_eq!(
                repo.cache_entries.lock().unwrap()[0].content_type,
                ImageFormat::Jpeg,
                "{content_type:?}"
            );
            tokio::fs::remove_dir(&fresh).await.unwrap();

            runtime
                .persist_cache_entry(&row, b"fresh".to_vec())
                .await
                .unwrap();
            assert_eq!(tokio::fs::read(&fresh).await.unwrap(), b"fresh");
            for gone in [&own_webp, &own_avif] {
                assert!(
                    !tokio::fs::try_exists(gone).await.unwrap(),
                    "{content_type:?} {}",
                    gone.display()
                );
            }
            for kept in unrelated {
                assert_eq!(
                    tokio::fs::read(kept).await.unwrap(),
                    b"older",
                    "{content_type:?} {}",
                    kept.display()
                );
            }
        }
    }

    struct TestImageRepository {
        source: ImageProxySourceRecord,
        cache_entries: Mutex<Vec<ImageProxyCacheEntryRecord>>,
        cache_reads: AtomicUsize,
        /// Holds cache read number `n` (1-based) until the sender has released
        /// at least `n` reads.
        cache_read_gate: Option<tokio::sync::watch::Receiver<usize>>,
        cache_write_started: Option<Arc<Notify>>,
        cache_write_release: Option<Arc<Notify>>,
        cache_deletes: AtomicUsize,
        cache_clears: AtomicUsize,
        memory_clears: AtomicUsize,
        full_lru_lists: AtomicUsize,
        usage_reads: AtomicUsize,
        usage_pause: Mutex<Option<(Arc<Notify>, Arc<Notify>)>>,
        orphan_sweeps: AtomicUsize,
    }

    #[async_trait]
    impl ImageProxyRepository for TestImageRepository {
        fn register_image_source(&self, _registration: ImageProxyRegistration) -> String {
            unreachable!("test repository does not register sources")
        }

        async fn flush_image_proxy_sources(&self) -> AppResult<()> {
            Ok(())
        }

        fn clear_image_proxy_memory(&self) {
            self.memory_clears.fetch_add(1, Ordering::Relaxed);
        }

        async fn get_image_proxy_source(
            &self,
            token: &str,
        ) -> AppResult<Option<ImageProxySourceRecord>> {
            Ok((token == self.source.token).then(|| self.source.clone()))
        }

        async fn get_image_proxy_cache_entry(
            &self,
            token: &str,
            variant: &str,
        ) -> AppResult<Option<ImageProxyCacheEntryRecord>> {
            let read = self.cache_reads.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(gate) = &self.cache_read_gate {
                gate.clone()
                    .wait_for(|released| *released >= read)
                    .await
                    .expect("cache read gate sender");
            }
            Ok(self
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .iter()
                .find(|entry| entry.token == token && entry.variant == variant)
                .cloned())
        }

        async fn upsert_image_proxy_cache_entry(
            &self,
            entry: &ImageProxyCacheEntryRecord,
        ) -> AppResult<()> {
            if let Some(started) = self.cache_write_started.as_ref() {
                started.notify_one();
            }
            if let Some(release) = self.cache_write_release.as_ref() {
                release.notified().await;
            }
            let mut entries = self.cache_entries.lock().expect("cache entries lock");
            if let Some(existing) = entries
                .iter_mut()
                .find(|existing| existing.token == entry.token && existing.variant == entry.variant)
            {
                *existing = entry.clone();
            } else {
                entries.push(entry.clone());
            }
            Ok(())
        }

        async fn touch_image_proxy_cache_entry(
            &self,
            token: &str,
            variant: &str,
            observed_fetched_at: chrono::DateTime<Utc>,
            last_accessed_at: chrono::DateTime<Utc>,
        ) -> AppResult<()> {
            let mut entries = self.cache_entries.lock().expect("cache entries lock");
            if let Some(entry) = entries.iter_mut().find(|entry| {
                entry.token == token
                    && entry.variant == variant
                    && entry.fetched_at == observed_fetched_at
            }) {
                entry.last_accessed_at = last_accessed_at;
            }
            Ok(())
        }

        async fn delete_image_proxy_cache_entry(
            &self,
            token: &str,
            variant: &str,
        ) -> AppResult<()> {
            let mut entries = self.cache_entries.lock().expect("cache entries lock");
            let original_len = entries.len();
            entries.retain(|entry| entry.token != token || entry.variant != variant);
            if entries.len() != original_len {
                self.cache_deletes.fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        }

        async fn delete_image_proxy_cache_entries(
            &self,
            keys: &[(String, String)],
        ) -> AppResult<()> {
            for (token, variant) in keys {
                self.delete_image_proxy_cache_entry(token, variant).await?;
            }
            Ok(())
        }

        /// No test here pages cached JPEGs; the store's own tests cover it.
        async fn list_cached_jpegs(
            &self,
            _limit: usize,
            _after: Option<(&str, &str)>,
        ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
            Ok(Vec::new())
        }

        async fn list_image_proxy_cache_entries_lru(
            &self,
        ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
            self.full_lru_lists.fetch_add(1, Ordering::Relaxed);
            let mut entries = self
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .clone();
            entries.sort_by_key(|entry| entry.last_accessed_at);
            Ok(entries)
        }

        async fn list_image_proxy_cache_entries_lru_oldest(
            &self,
            limit: u32,
        ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
            let mut entries = self
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .clone();
            entries.sort_by_key(|entry| entry.last_accessed_at);
            entries.truncate(limit as usize);
            Ok(entries)
        }

        async fn image_proxy_cache_usage(&self) -> AppResult<ImageProxyCacheUsage> {
            self.usage_reads.fetch_add(1, Ordering::Relaxed);
            let usage = {
                let entries = self.cache_entries.lock().expect("cache entries lock");
                ImageProxyCacheUsage {
                    total_bytes: entries
                        .iter()
                        .map(|entry| entry.byte_size.max(0) as u64)
                        .sum(),
                    entry_count: entries.len() as u64,
                }
            };
            let pause = self.usage_pause.lock().expect("usage pause lock").take();
            if let Some((started, release)) = pause {
                started.notify_one();
                release.notified().await;
            }
            Ok(usage)
        }

        async fn clear_image_proxy_cache_entries(&self) -> AppResult<()> {
            self.cache_entries
                .lock()
                .expect("cache entries lock")
                .clear();
            self.cache_clears.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        async fn prune_image_proxy_sources_before(
            &self,
            _cutoff: chrono::DateTime<Utc>,
        ) -> AppResult<u64> {
            Ok(0)
        }

        async fn prune_orphaned_discovery_image_proxy_sources(&self) -> AppResult<u64> {
            self.orphan_sweeps.fetch_add(1, Ordering::Relaxed);
            Ok(0)
        }
    }

    struct TestTitleImageRepository {
        blob: TitleImageBlob,
        reads: AtomicUsize,
    }

    #[async_trait]
    impl TitleImageRepository for TestTitleImageRepository {
        async fn list_title_image_refresh_work(
            &self,
            _limit: usize,
            _skipped: &[TitleImageSyncTask],
        ) -> AppResult<Vec<TitleImageSyncTask>> {
            Ok(Vec::new())
        }

        async fn clear_title_image_cache(&self) -> AppResult<()> {
            Ok(())
        }

        async fn upsert_title_image_source_result(
            &self,
            _title_id: &str,
            _result: TitleImageSourceResult,
            _event: Option<NewDomainEvent>,
        ) -> AppResult<scryer_application::TitleImageUpsert> {
            Ok(scryer_application::TitleImageUpsert::stored(None))
        }

        async fn get_title_image_blob(
            &self,
            _title_id: &str,
            _kind: TitleImageKind,
            _variant_key: &str,
        ) -> AppResult<Option<TitleImageBlob>> {
            self.reads.fetch_add(1, Ordering::Relaxed);
            Ok(Some(TitleImageBlob {
                content_type: self.blob.content_type.clone(),
                etag: self.blob.etag.clone(),
                bytes: self.blob.bytes.clone(),
            }))
        }

        async fn get_title_image_blob_for_source(
            &self,
            title_id: &str,
            kind: TitleImageKind,
            variant_key: &str,
            _source_url: &str,
        ) -> AppResult<Option<TitleImageBlob>> {
            self.get_title_image_blob(title_id, kind, variant_key).await
        }
    }

    #[test]
    fn only_a_refused_fetch_of_a_titles_own_address_marks_its_artwork_gone() {
        let record =
            |upstream: &str, owner: Option<&str>, kind: ImageProxyKind| ImageProxySourceRecord {
                token: "e".repeat(64),
                upstream_url: Some(upstream.to_string()),
                owner_type: owner.map(|_| ImageProxyOwnerType::Title),
                owner_id: owner.map(str::to_string),
                image_kind: kind,
                last_seen_at: Utc::now(),
            };
        let fetched = |source: &ImageProxySourceRecord, variant: &str| {
            image_upstream_variant_url(
                source.upstream_url.as_deref().unwrap(),
                source.image_kind,
                variant,
            )
            .and_then(|url| approved_upstream_url(&url))
            .unwrap()
        };
        // A 403 is one of the answers that mean the image is gone.
        assert!(super::super::image_source_gone(reqwest::StatusCode::FORBIDDEN).is_some());

        let owned = record(
            "https://artworks.thetvdb.com/banners/fixtures/poster-a.jpg",
            Some("title-1"),
            ImageProxyKind::Poster,
        );
        assert_eq!(
            gone_title_artwork(&owned, &fetched(&owned, "w250")),
            Some((
                "title-1",
                TitleImageKind::Poster,
                "https://artworks.thetvdb.com/banners/fixtures/poster-a.jpg"
            )),
            "a title-owned poster fetched at its own address is reported"
        );

        let picker = record(
            "https://artworks.thetvdb.com/banners/fixtures/poster-b.jpg",
            None,
            ImageProxyKind::Poster,
        );
        assert_eq!(
            gone_title_artwork(&picker, &fetched(&picker, "w250")),
            None,
            "an unowned picker thumbnail never marks anything"
        );

        let tmdb = record(
            "https://image.tmdb.org/t/p/original/fixture-backdrop.jpg",
            Some("title-1"),
            ImageProxyKind::Fanart,
        );
        let variant = fetched(&tmdb, "w300");
        assert_ne!(variant, tmdb.upstream_url.clone().unwrap());
        assert_eq!(
            gone_title_artwork(&tmdb, &variant),
            None,
            "a refused size variant says nothing about the original"
        );
        assert_eq!(
            gone_title_artwork(&tmdb, tmdb.upstream_url.as_deref().unwrap()),
            Some((
                "title-1",
                TitleImageKind::Fanart,
                "https://image.tmdb.org/t/p/original/fixture-backdrop.jpg"
            ))
        );

        let episode = record(
            "https://artworks.thetvdb.com/banners/fixtures/still.jpg",
            Some("title-1"),
            ImageProxyKind::EpisodeStill,
        );
        assert_eq!(
            gone_title_artwork(&episode, &fetched(&episode, "w300")),
            None
        );
    }

    #[test]
    fn image_http_client_has_an_isolated_governor_and_dedicated_lane() {
        let host = HostKey::from("image-proxy-isolation.example.test");
        let shared_registry = RateLimitRegistry::new();
        shared_registry.register_host_profile(
            host.clone(),
            HostRpsProfile::limited(1.0, 1),
            HostRpsProfileSource::ExplicitRegistration,
        );

        let image_http = image_outbound_http_client();
        assert_ne!(
            image_http.registry().profile_for_host(&host).source,
            HostRpsProfileSource::ExplicitRegistration
        );

        let policy = image_fetch_policy();
        let image_limit = policy
            .host_rps_override
            .expect("image fetches use a dedicated governor lane");
        assert_eq!(image_limit.lane.as_ref(), IMAGE_PROXY_HOST_RPS_LANE);
        assert_eq!(
            image_limit.profile.requests_per_second,
            IMAGE_PROXY_HOST_RPS
        );
        assert_eq!(image_limit.profile.burst, IMAGE_PROXY_HOST_RPS_BURST);
    }

    #[tokio::test]
    async fn clear_waits_for_background_cache_persistence_then_removes_it() {
        let token = "e".repeat(64);
        let write_started = Arc::new(Notify::new());
        let write_release = Arc::new(Notify::new());
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-3".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(Vec::new()),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: Some(write_started.clone()),
            cache_write_release: Some(write_release.clone()),
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let runtime = Arc::new(ImageProxyRuntime::new(
            image_repository.clone(),
            title_images,
            temp.path(),
        ));
        let bytes = b"background-cache-write".to_vec();
        let now = Utc::now();
        let entry = ImageProxyCacheEntryRecord {
            token: token.clone(),
            variant: "original".to_string(),
            content_type: ImageFormat::Png,
            byte_size: bytes.len() as i64,
            upstream_etag: None,
            upstream_last_modified: None,
            fetched_at: now,
            last_accessed_at: now,
        };
        let lifecycle_guard = runtime.cache_lifecycle.clone().read_owned().await;

        runtime.persist_cache_entry_in_background(
            token.clone(),
            "original".to_string(),
            bytes.clone(),
            entry,
            lifecycle_guard,
        );

        tokio::time::timeout(std::time::Duration::from_secs(30), write_started.notified())
            .await
            .expect("background cache write should reach the repository");
        assert!(
            image_repository
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .is_empty(),
            "the caller returned while cache persistence remained blocked"
        );

        let clear_runtime = Arc::clone(&runtime);
        let clear_task = tokio::spawn(async move { clear_runtime.clear_cache().await });
        // The in-flight write holds a read guard, so a new reader is refused
        // only once clear is queued for the write lock.
        wait_until("clear queues for the cache lifecycle write lock", || {
            runtime.cache_lifecycle.try_read().is_err()
        })
        .await;
        assert!(
            !clear_task.is_finished(),
            "clear must wait until the in-flight cache write releases its lifecycle guard"
        );

        write_release.notify_one();
        clear_task
            .await
            .expect("clear task")
            .expect("clear image proxy cache");
        assert!(
            image_repository
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .is_empty(),
            "clear removes metadata written by the completed background task"
        );
        assert!(
            !tokio::fs::try_exists(runtime.cache_path(&token, "original"))
                .await
                .expect("inspect cleared cache file"),
            "clear removes bytes written by the completed background task"
        );
    }

    #[test]
    fn policies_are_kind_specific_and_never_full_size() {
        assert!(variant_allowed(ImageProxyKind::Poster, "w250"));
        assert!(variant_allowed(ImageProxyKind::Poster, "w70"));
        assert!(!variant_allowed(ImageProxyKind::Poster, "w1280"));
        assert!(variant_allowed(ImageProxyKind::Fanart, "w1280"));
        assert!(variant_allowed(ImageProxyKind::EpisodeStill, "w300"));
        assert!(!variant_allowed(ImageProxyKind::EpisodeStill, "w1280"));
        assert!(variant_allowed(ImageProxyKind::Person, "w185"));
        for kind in ImageProxyKind::ALL {
            assert!(!variant_allowed(kind, "original"), "{kind:?}");
        }
    }

    /// Each served variant converts at its own width; a variant cached by
    /// an earlier version and no longer served converts at its kind's
    /// widest.
    #[test]
    fn cached_jpegs_convert_at_their_variants_width() {
        let cases = [
            (ImageProxyKind::Poster, "w250", Some(300)),
            (ImageProxyKind::Poster, "w70", Some(70)),
            (ImageProxyKind::Poster, "original", Some(300)),
            (ImageProxyKind::Poster, "w500", Some(300)),
            (ImageProxyKind::Poster, "w92", Some(300)),
            (ImageProxyKind::Fanart, "w1280", Some(1280)),
            (ImageProxyKind::Fanart, "original", Some(1280)),
            (ImageProxyKind::EpisodeStill, "w300", Some(300)),
            (ImageProxyKind::EpisodeStill, "original", Some(300)),
            (ImageProxyKind::Person, "w185", Some(185)),
            (ImageProxyKind::Person, "original", Some(185)),
        ];
        for (kind, variant, width) in cases {
            assert_eq!(conversion_width(kind, variant), width, "{kind:?} {variant}");
        }
    }

    #[test]
    fn tmdb_variant_mapping_preserves_asset_identity() {
        assert_eq!(
            image_upstream_variant_url(
                "https://image.tmdb.org/t/p/w500/poster.jpg",
                ImageProxyKind::Poster,
                "w70"
            )
            .as_deref(),
            Some("https://image.tmdb.org/t/p/w92/poster.jpg")
        );
        assert_eq!(
            image_upstream_variant_url(
                "https://image.tmdb.org/t/p/original/poster.jpg",
                ImageProxyKind::Poster,
                "w250"
            )
            .as_deref(),
            Some("https://image.tmdb.org/t/p/w300/poster.jpg")
        );
        assert_eq!(
            image_upstream_variant_url(
                "https://image.tmdb.org/t/p/original/background.jpg",
                ImageProxyKind::Fanart,
                "w1280"
            )
            .as_deref(),
            Some("https://image.tmdb.org/t/p/w1280/background.jpg")
        );
        assert_eq!(
            image_upstream_variant_url(
                "https://image.tmdb.org/t/p/original/episode.jpg",
                ImageProxyKind::EpisodeStill,
                "w300"
            )
            .as_deref(),
            Some("https://image.tmdb.org/t/p/w300/episode.jpg")
        );
        assert_eq!(
            image_upstream_variant_url(
                "https://artworks.thetvdb.com/banners/poster.jpg",
                ImageProxyKind::Poster,
                "w250"
            )
            .as_deref(),
            Some("https://artworks.thetvdb.com/banners/poster.jpg")
        );
        for kind in ImageProxyKind::ALL {
            assert_eq!(
                image_upstream_variant_url(
                    "https://image.tmdb.org/t/p/w500/asset.jpg",
                    kind,
                    "original"
                ),
                None,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn tokens_are_fixed_length_blake3_hex() {
        assert!(valid_token(&"a".repeat(64)));
        assert!(!valid_token("abc"));
        assert!(!valid_token(&format!("{}z", "a".repeat(63))));
    }

    #[tokio::test]
    async fn local_title_avif_wins_and_clear_resets_all_proxy_cache_state() {
        let token = "a".repeat(64);
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.clone(),
                upstream_url: Some("https://image.tmdb.org/t/p/original/poster.jpg".to_string()),
                owner_type: Some(ImageProxyOwnerType::Title),
                owner_id: Some("title-1".to_string()),
                image_kind: ImageProxyKind::Poster,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(Vec::new()),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"local\"".to_string(),
                bytes: vec![1, 2, 3],
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let runtime = Arc::new(ImageProxyRuntime::new(
            image_repository.clone(),
            title_images.clone(),
            temp.path(),
        ));

        let blob = runtime
            .resolve(&token, "w250")
            .await
            .expect("local image should resolve");

        assert_eq!(blob.content_type, ImageFormat::Avif);
        assert_eq!(blob.bytes, vec![1, 2, 3]);
        assert_eq!(title_images.reads.load(Ordering::Relaxed), 1);
        assert_eq!(image_repository.cache_reads.load(Ordering::Relaxed), 0);

        let unknown = runtime.resolve(&"b".repeat(64), "w250").await;
        assert!(unknown.is_none());
        assert_eq!(title_images.reads.load(Ordering::Relaxed), 1);
        assert_eq!(image_repository.cache_reads.load(Ordering::Relaxed), 0);

        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create proxy cache directory");
        tokio::fs::write(runtime.cache_dir.join("orphan.image"), b"cached")
            .await
            .expect("seed proxy cache file");
        runtime.clear_cache().await.expect("clear proxy cache");
        assert!(
            tokio::fs::read_dir(&runtime.cache_dir)
                .await
                .expect("read cleared proxy cache")
                .next_entry()
                .await
                .expect("read next cache entry")
                .is_none()
        );
        assert_eq!(image_repository.cache_clears.load(Ordering::Relaxed), 1);
        assert_eq!(image_repository.memory_clears.load(Ordering::Relaxed), 1);
    }

    fn uncached_discovery_poster_runtime(
        token: &str,
        upstream_url: &str,
        cache_entries: Vec<ImageProxyCacheEntryRecord>,
    ) -> (
        tempfile::TempDir,
        Arc<ImageProxyRuntime>,
        Arc<TestTitleImageRepository>,
    ) {
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.to_string(),
                upstream_url: Some(upstream_url.to_string()),
                owner_type: Some(ImageProxyOwnerType::Discovery),
                owner_id: Some("run-1:item:0".to_string()),
                image_kind: ImageProxyKind::Poster,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(cache_entries),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let mut runtime =
            ImageProxyRuntime::new(image_repository, title_images.clone(), temp.path());
        // A cache with no room keeps no fetch, so none starts and the test
        // stays off the network.
        runtime.environment_override_bytes = Some(0);
        (temp, Arc::new(runtime), title_images)
    }

    #[tokio::test]
    async fn an_uncached_image_answers_with_its_sized_host_address_at_once() {
        let token = "e".repeat(64);
        let (_temp, runtime, _) = uncached_discovery_poster_runtime(
            &token,
            "https://image.tmdb.org/t/p/original/fixture-poster.jpg",
            Vec::new(),
        );

        let small = runtime.answer(&token, "w70").await;
        let large = runtime.answer(&token, "w250").await;

        assert!(matches!(
            small,
            Some(ImageProxyAnswer::Upstream(url))
                if url == "https://image.tmdb.org/t/p/w92/fixture-poster.jpg"
        ));
        assert!(matches!(
            large,
            Some(ImageProxyAnswer::Upstream(url))
                if url == "https://image.tmdb.org/t/p/w300/fixture-poster.jpg"
        ));
        assert_eq!(
            runtime.background_fetches_started.load(Ordering::Relaxed),
            0
        );
        // A variant the kind does not serve is still refused.
        assert!(runtime.answer(&token, "w1280").await.is_none());
    }

    #[tokio::test]
    async fn an_uncached_image_from_a_host_without_sizes_keeps_its_address() {
        let token = "f".repeat(64);
        let (_temp, runtime, _) = uncached_discovery_poster_runtime(
            &token,
            "http://artworks.thetvdb.com/banners/posters/fixture.jpg#frag",
            Vec::new(),
        );

        let answer = runtime.answer(&token, "w250").await;

        assert!(matches!(
            answer,
            Some(ImageProxyAnswer::Upstream(url))
                if url == "https://artworks.thetvdb.com/banners/posters/fixture.jpg"
        ));
    }

    #[tokio::test]
    async fn a_cached_image_is_served_from_the_cache_not_its_host() {
        let token = "9".repeat(64);
        let bytes = b"cached-poster".to_vec();
        let now = Utc::now();
        let (_temp, runtime, _) = uncached_discovery_poster_runtime(
            &token,
            "https://image.tmdb.org/t/p/original/fixture-poster.jpg",
            vec![ImageProxyCacheEntryRecord {
                token: token.clone(),
                variant: "w250".to_string(),
                content_type: ImageFormat::Webp,
                byte_size: bytes.len() as i64,
                upstream_etag: None,
                upstream_last_modified: None,
                fetched_at: now,
                last_accessed_at: now,
            }],
        );
        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create image cache");
        tokio::fs::write(runtime.cache_path(&token, "w250"), &bytes)
            .await
            .expect("write cached image");

        let answer = runtime.answer(&token, "w250").await;

        assert!(matches!(
            answer,
            Some(ImageProxyAnswer::Image(blob)) if blob.bytes == bytes
        ));
        assert_eq!(
            runtime.background_fetches_started.load(Ordering::Relaxed),
            0
        );
    }

    #[tokio::test]
    async fn disk_cache_obeys_fresh_stale_expired_and_budget_boundaries() {
        let token = "c".repeat(64);
        let bytes = b"disk-cache".to_vec();
        let now = Utc::now();
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-1".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: now,
            },
            cache_entries: Mutex::new(vec![ImageProxyCacheEntryRecord {
                token: token.clone(),
                variant: "w300".to_string(),
                content_type: ImageFormat::Png,
                byte_size: bytes.len() as i64,
                upstream_etag: Some("upstream-etag".to_string()),
                upstream_last_modified: None,
                fetched_at: now,
                last_accessed_at: now,
            }]),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let mut runtime =
            ImageProxyRuntime::new(image_repository.clone(), title_images.clone(), temp.path());
        runtime.environment_override_bytes = None;
        let runtime = Arc::new(runtime);
        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create image cache");
        let cache_path = runtime.cache_path(&token, "w300");
        tokio::fs::write(&cache_path, &bytes)
            .await
            .expect("write cached image");

        let fresh = runtime
            .resolve(&token, "w300")
            .await
            .expect("fresh cached image should resolve");
        assert_eq!(fresh.bytes, bytes);

        image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")[0]
            .fetched_at = now - chrono::Duration::days(8);
        let stale = runtime
            .resolve(&token, "w300")
            .await
            .expect("stale cached image should remain usable");
        assert_eq!(stale.bytes, bytes);

        image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")[0]
            .fetched_at = now - chrono::Duration::days(31);
        let expired = runtime.resolve(&token, "w300").await;
        assert!(expired.is_none());

        image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")[0]
            .fetched_at = now;
        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 0)
            .await
            .expect("reduce cache budget");
        assert!(!tokio::fs::try_exists(cache_path).await.expect("cache path"));
        assert!(
            image_repository
                .cache_entries
                .lock()
                .expect("cache entries lock")
                .is_empty()
        );
        assert_eq!(title_images.reads.load(Ordering::Relaxed), 0);
        assert!(image_repository.cache_deletes.load(Ordering::Relaxed) >= 1);
    }

    async fn stale_cache_fixture(
        token: &str,
        bytes: &[u8],
    ) -> (tempfile::TempDir, Arc<ImageProxyRuntime>) {
        let stale_at = Utc::now() - chrono::Duration::days(8);
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.to_string(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-1".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(vec![ImageProxyCacheEntryRecord {
                token: token.to_string(),
                variant: "w300".to_string(),
                content_type: ImageFormat::Png,
                byte_size: bytes.len() as i64,
                upstream_etag: None,
                upstream_last_modified: None,
                fetched_at: stale_at,
                last_accessed_at: Utc::now(),
            }]),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let mut runtime = ImageProxyRuntime::new(image_repository, title_images, temp.path());
        runtime.environment_override_bytes = None;
        let runtime = Arc::new(runtime);
        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create image cache");
        tokio::fs::write(runtime.cache_path(token, "w300"), bytes)
            .await
            .expect("write cached image");
        (temp, runtime)
    }

    #[tokio::test]
    async fn a_stale_image_starts_one_refresh_at_a_time_and_serves_stale_bytes() {
        let token = "d".repeat(64);
        let bytes = b"stale-bytes".to_vec();
        let (_temp, runtime) = stale_cache_fixture(&token, &bytes).await;
        let key = format!("{token}:w300");
        let refreshes = || runtime.stale_refreshes_started.load(Ordering::Relaxed);

        // A fetch for this image is already in flight.
        let held = runtime.inflight_fetch(key.clone()).await;
        for _ in 0..8 {
            let blob = runtime
                .resolve(&token, "w300")
                .await
                .expect("stale bytes are served while a refresh runs");
            assert_eq!(blob.bytes, bytes);
        }
        assert_eq!(refreshes(), 0);

        drop(held);
        let blob = runtime
            .resolve(&token, "w300")
            .await
            .expect("stale bytes are served");
        assert_eq!(blob.bytes, bytes);
        assert_eq!(refreshes(), 1);

        // The refresh has no upstream to reach, finishes, and frees its slot,
        // so the next stale hit may refresh again.
        wait_until("the refresh slot is released", || {
            runtime
                .inflight
                .try_lock()
                .is_ok_and(|inflight| inflight.get(&key).and_then(Weak::upgrade).is_none())
        })
        .await;
        let blob = runtime
            .resolve(&token, "w300")
            .await
            .expect("stale bytes are served");
        assert_eq!(blob.bytes, bytes);
        assert_eq!(refreshes(), 2);
    }

    #[tokio::test]
    async fn a_stale_refresh_slot_frees_itself_when_its_task_panics_or_is_dropped() {
        let token = "d".repeat(64);
        let (_temp, runtime) = stale_cache_fixture(&token, b"stale-bytes").await;
        let key = "fixture-token:w300".to_string();

        let slot = runtime
            .reserve_stale_refresh(key.clone())
            .await
            .expect("slot is free");
        assert!(runtime.reserve_stale_refresh(key.clone()).await.is_none());
        let panicked = tokio::spawn(async move {
            let _slot = slot;
            panic!("synthetic refresh failure");
        })
        .await
        .expect_err("task should panic");
        assert!(panicked.is_panic());

        let slot = runtime
            .reserve_stale_refresh(key.clone())
            .await
            .expect("a panicked refresh frees its slot");
        let cancelled = tokio::spawn(async move {
            let _slot = slot;
            std::future::pending::<()>().await;
        });
        cancelled.abort();
        assert!(cancelled.await.expect_err("task is aborted").is_cancelled());
        assert!(
            runtime.reserve_stale_refresh(key).await.is_some(),
            "a dropped refresh frees its slot"
        );
    }

    #[tokio::test]
    async fn lifecycle_reconciles_files_and_evicts_the_least_recently_used_entries() {
        let tokens = ["e".repeat(64), "f".repeat(64), "1".repeat(64)];
        let now = Utc::now();
        let entry = |token: &str, age_minutes: i64| ImageProxyCacheEntryRecord {
            token: token.to_string(),
            variant: "original".to_string(),
            content_type: ImageFormat::Png,
            byte_size: 4,
            upstream_etag: None,
            upstream_last_modified: None,
            fetched_at: now,
            last_accessed_at: now - chrono::Duration::minutes(age_minutes),
        };
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: tokens[0].clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-lru".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: now,
            },
            cache_entries: Mutex::new(vec![
                entry(&tokens[0], 30),
                entry(&tokens[1], 20),
                entry(&tokens[2], 10),
            ]),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let mut runtime =
            ImageProxyRuntime::new(image_repository.clone(), title_images, temp.path());
        runtime.environment_override_bytes = None;
        let runtime = Arc::new(runtime);
        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create image cache directory");
        for token in &tokens {
            tokio::fs::write(runtime.cache_path(token, "original"), [1, 2, 3, 4])
                .await
                .expect("seed cached image");
        }

        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 8)
            .await
            .expect("enforce image cache budget");
        assert!(
            !tokio::fs::try_exists(runtime.cache_path(&tokens[0], "original"))
                .await
                .expect("oldest cache path")
        );
        assert!(
            tokio::fs::try_exists(runtime.cache_path(&tokens[1], "original"))
                .await
                .expect("second cache path")
        );
        assert!(
            tokio::fs::try_exists(runtime.cache_path(&tokens[2], "original"))
                .await
                .expect("newest cache path")
        );

        let missing_token = "2".repeat(64);
        image_repository
            .upsert_image_proxy_cache_entry(&entry(&missing_token, 5))
            .await
            .expect("seed metadata without bytes");
        let orphan = runtime.cache_dir.join("orphan.image");
        tokio::fs::write(&orphan, b"orphan")
            .await
            .expect("seed bytes without metadata");
        runtime
            .prune()
            .await
            .expect("run startup-style maintenance");

        assert!(!tokio::fs::try_exists(orphan).await.expect("orphan path"));
        assert!(
            image_repository
                .get_image_proxy_cache_entry(&missing_token, "original")
                .await
                .expect("read reconciled metadata")
                .is_none()
        );
        let remaining_tokens = image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")
            .iter()
            .map(|entry| entry.token.clone())
            .collect::<Vec<_>>();
        assert_eq!(remaining_tokens, vec![tokens[1].clone(), tokens[2].clone()]);

        let undeletable_path = runtime.cache_path(&tokens[1], "original");
        tokio::fs::remove_file(&undeletable_path)
            .await
            .expect("replace cached file with a directory");
        tokio::fs::create_dir(&undeletable_path)
            .await
            .expect("create undeletable cache-path fixture");
        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 0)
            .await
            .expect_err("eviction must report a filesystem deletion failure");
        assert!(
            image_repository
                .get_image_proxy_cache_entry(&tokens[1], "original")
                .await
                .expect("read retained metadata")
                .is_some(),
            "failed file deletion must retain accounting metadata"
        );
    }

    #[tokio::test]
    async fn concurrent_resolve_calls_share_one_cache_miss_initializer() {
        const REQUEST_COUNT: usize = 8;
        let token = "d".repeat(64);
        let (release_reads, _) = tokio::sync::watch::channel(0_usize);
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: token.clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-2".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: Utc::now(),
            },
            cache_entries: Mutex::new(Vec::new()),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: Some(release_reads.subscribe()),
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let runtime = Arc::new(ImageProxyRuntime::new(
            image_repository.clone(),
            title_images,
            temp.path(),
        ));

        let mut tasks = Vec::new();
        for _ in 0..REQUEST_COUNT {
            let runtime = Arc::clone(&runtime);
            let token = token.clone();
            tasks.push(tokio::spawn(async move {
                runtime.resolve(&token, "w300").await
            }));
        }
        // Let the initial lookups through only once all of them have started,
        // so every later read belongs to the shared initializer.
        wait_until("every request starts its initial cache lookup", || {
            image_repository.cache_reads.load(Ordering::Relaxed) >= REQUEST_COUNT
        })
        .await;
        release_reads.send_replace(REQUEST_COUNT);
        // Hold the initializer's lookups until every request has joined it.
        let key = format!("{token}:w300");
        let inflight = Arc::clone(&runtime.inflight);
        let joined = || {
            inflight
                .try_lock()
                .ok()
                .and_then(|inflight| inflight.get(&key).map(std::sync::Weak::strong_count))
                .unwrap_or(0)
        };
        wait_until("every request joins the shared initializer", || {
            joined() == REQUEST_COUNT
        })
        .await;
        release_reads.send_replace(usize::MAX);
        for task in tasks {
            assert!(task.await.expect("concurrent image resolve").is_none());
        }

        assert_eq!(
            image_repository.cache_reads.load(Ordering::Relaxed),
            REQUEST_COUNT + 2,
            "each request performs its initial cache lookup, while one shared initializer performs the two miss-path lookups"
        );
    }

    #[test]
    fn raster_validation_checks_container_structure_without_decoding() {
        // Truncated payloads fail on their trailers.
        assert!(!valid_raster_bytes(ImageFormat::Jpeg, &[0xff, 0xd8, 0xff]));
        assert!(!valid_raster_bytes(
            ImageFormat::Png,
            b"\x89PNG\r\n\x1a\ntruncated"
        ));
        assert!(!valid_raster_bytes(
            ImageFormat::Webp,
            b"RIFF\x10\x00\x00\x00WEBPVP8 "
        ));
        // A format the proxy does not serve is refused at its header.
        assert_eq!(approved_content_type("image/gif"), None);

        // Well-formed containers pass without the pixel data being decodable:
        // the bytes are relayed verbatim, never rasterised on the server.
        let jpeg = [
            &[0xff, 0xd8, 0xff, 0xda, 0x00, 0x02][..],
            &[0x01, 0x02, 0x03],
            &[0xff, 0xd9],
        ]
        .concat();
        assert!(valid_raster_bytes(ImageFormat::Jpeg, &jpeg));
        let mut jpeg_with_trailer = jpeg.clone();
        jpeg_with_trailer.extend_from_slice(b"trailer");
        assert!(valid_raster_bytes(ImageFormat::Jpeg, &jpeg_with_trailer));
        assert!(!valid_raster_bytes(
            ImageFormat::Jpeg,
            &jpeg[..jpeg.len() - 2]
        ));
        let jpeg_with_embedded_eoi = [
            &[0xff, 0xd8, 0xff, 0xe0, 0x00, 0x06][..],
            &[0xff, 0xd9, 0x00, 0x00],
            &[0xff, 0xda, 0x00, 0x02, 0x01, 0xff, 0xd9],
        ]
        .concat();
        assert!(valid_raster_bytes(
            ImageFormat::Jpeg,
            &jpeg_with_embedded_eoi
        ));
        let png = [
            &b"\x89PNG\r\n\x1a\n"[..],
            &[0u8; 12],
            b"\x00\x00\x00\x00IEND\xaeB`\x82",
        ]
        .concat();
        assert!(valid_raster_bytes(ImageFormat::Png, &png));
        let mut png_with_trailer = png.clone();
        png_with_trailer.extend_from_slice(b"trailer");
        assert!(valid_raster_bytes(ImageFormat::Png, &png_with_trailer));
        assert!(!valid_raster_bytes(ImageFormat::Png, &png[..png.len() - 1]));
        let png_with_embedded_iend = [
            &b"\x89PNG\r\n\x1a\n"[..],
            &4u32.to_be_bytes(),
            b"IDAT",
            b"IEND",
            &[0u8; 4],
        ]
        .concat();
        assert!(!valid_raster_bytes(
            ImageFormat::Png,
            &png_with_embedded_iend
        ));
        let webp = [&b"RIFF"[..], &12u32.to_le_bytes(), b"WEBPVP8 ", &[0u8; 4]].concat();
        assert!(valid_raster_bytes(ImageFormat::Webp, &webp));
        let avif = [&[0, 0, 0, 0x1c][..], b"ftypavif", &[0u8; 16]].concat();
        assert!(valid_raster_bytes(ImageFormat::Avif, &avif));
    }

    #[cfg(feature = "image-processing")]
    #[test]
    fn raster_validation_accepts_decodable_images_with_trailing_bytes() {
        let image = image::DynamicImage::new_rgb8(1, 1);
        for (content_type, format) in [
            (ImageFormat::Jpeg, image::ImageFormat::Jpeg),
            (ImageFormat::Png, image::ImageFormat::Png),
        ] {
            let mut bytes = if format == image::ImageFormat::Jpeg {
                crate::test_jpeg::of(&image)
            } else {
                let mut encoded = std::io::Cursor::new(Vec::new());
                image
                    .write_to(&mut encoded, format)
                    .expect("encode fixture image");
                encoded.into_inner()
            };
            assert!(valid_raster_bytes(content_type, &bytes));
            bytes.extend_from_slice(b"\ntrailer");
            assert!(valid_raster_bytes(content_type, &bytes));
        }
    }

    #[tokio::test]
    async fn budget_enforcement_reads_the_usage_scalar_and_evicts_in_bounded_batches() {
        let tokens = ["2".repeat(64), "3".repeat(64), "4".repeat(64)];
        let now = Utc::now();
        let entry = |token: &str, age_minutes: i64| ImageProxyCacheEntryRecord {
            token: token.to_string(),
            variant: "original".to_string(),
            content_type: ImageFormat::Png,
            byte_size: 4,
            upstream_etag: None,
            upstream_last_modified: None,
            fetched_at: now,
            last_accessed_at: now - chrono::Duration::minutes(age_minutes),
        };
        let image_repository = Arc::new(TestImageRepository {
            source: ImageProxySourceRecord {
                token: tokens[0].clone(),
                upstream_url: None,
                owner_type: Some(ImageProxyOwnerType::Episode),
                owner_id: Some("episode-budget".to_string()),
                image_kind: ImageProxyKind::EpisodeStill,
                last_seen_at: now,
            },
            cache_entries: Mutex::new(vec![
                entry(&tokens[0], 30),
                entry(&tokens[1], 20),
                entry(&tokens[2], 10),
            ]),
            cache_reads: AtomicUsize::new(0),
            cache_read_gate: None,
            cache_write_started: None,
            cache_write_release: None,
            cache_deletes: AtomicUsize::new(0),
            cache_clears: AtomicUsize::new(0),
            memory_clears: AtomicUsize::new(0),
            full_lru_lists: AtomicUsize::new(0),
            usage_reads: AtomicUsize::new(0),
            usage_pause: Mutex::new(None),
            orphan_sweeps: AtomicUsize::new(0),
        });
        let title_images = Arc::new(TestTitleImageRepository {
            blob: TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "\"unused\"".to_string(),
                bytes: Vec::new(),
            },
            reads: AtomicUsize::new(0),
        });
        let temp = tempfile::tempdir().expect("temporary image cache");
        let mut runtime =
            ImageProxyRuntime::new(image_repository.clone(), title_images, temp.path());
        runtime.environment_override_bytes = None;
        let runtime = Arc::new(runtime);
        tokio::fs::create_dir_all(&runtime.cache_dir)
            .await
            .expect("create image cache directory");
        for token in &tokens {
            tokio::fs::write(runtime.cache_path(token, "original"), [1, 2, 3, 4])
                .await
                .expect("seed cached image");
        }

        // 12 bytes cached against an 8 byte budget: exactly the oldest entry goes.
        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 8)
            .await
            .expect("apply cache budget");

        let remaining = image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")
            .iter()
            .map(|entry| entry.token.clone())
            .collect::<Vec<_>>();
        assert_eq!(remaining, vec![tokens[1].clone(), tokens[2].clone()]);
        assert!(
            !tokio::fs::try_exists(runtime.cache_path(&tokens[0], "original"))
                .await
                .expect("evicted path")
        );
        assert_eq!(image_repository.cache_deletes.load(Ordering::Relaxed), 1);
        assert_eq!(
            image_repository.full_lru_lists.load(Ordering::Relaxed),
            0,
            "budget enforcement must never list the whole cache table"
        );
        assert_eq!(image_repository.usage_reads.load(Ordering::Relaxed), 1);

        // Under budget: one scalar read, no listing, no deletes.
        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 1024)
            .await
            .expect("raise cache budget");
        assert_eq!(image_repository.cache_deletes.load(Ordering::Relaxed), 1);
        assert_eq!(image_repository.full_lru_lists.load(Ordering::Relaxed), 0);
        assert_eq!(image_repository.usage_reads.load(Ordering::Relaxed), 2);

        // Maintenance still reconciles with the full listing and sweeps
        // orphaned discovery sources exactly once per pass.
        runtime.prune().await.expect("prune image cache");
        assert_eq!(image_repository.orphan_sweeps.load(Ordering::Relaxed), 1);
        assert_eq!(image_repository.full_lru_lists.load(Ordering::Relaxed), 1);

        // A writer that arrives after the active pass read an under-budget
        // snapshot leaves dirty set; the active owner must take a second pass.
        ImageProxyCacheControl::set_configured_max_bytes(runtime.as_ref(), 8)
            .await
            .expect("restore constrained cache budget");
        let usage_started = Arc::new(Notify::new());
        let usage_release = Arc::new(Notify::new());
        *image_repository
            .usage_pause
            .lock()
            .expect("usage pause lock") = Some((usage_started.clone(), usage_release.clone()));
        let reads_before = image_repository.usage_reads.load(Ordering::Relaxed);
        let active_runtime = runtime.clone();
        let active = tokio::spawn(async move { active_runtime.enforce_budget_after_write().await });
        usage_started.notified().await;
        image_repository
            .cache_entries
            .lock()
            .expect("cache entries lock")
            .push(entry(&tokens[0], 5));
        tokio::fs::write(runtime.cache_path(&tokens[0], "original"), [1, 2, 3, 4])
            .await
            .expect("seed concurrently persisted cache image");
        runtime
            .enforce_budget_after_write()
            .await
            .expect("request a second budget pass");
        usage_release.notify_one();
        active
            .await
            .expect("active budget task")
            .expect("active budget enforcement");
        assert!(
            image_repository
                .image_proxy_cache_usage()
                .await
                .expect("read budget after coalesced enforcement")
                .total_bytes
                <= 8
        );
        assert_eq!(
            image_repository.usage_reads.load(Ordering::Relaxed),
            reads_before + 3,
            "the active owner performs the initial and dirty rerun; the final assertion reads once"
        );
    }
}
