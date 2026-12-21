//! Choosing a title's poster and background among the artworks the metadata
//! gateway lists, and adopting the artwork a title should present.
//!
//! The title's `poster_url` and `background_url` are decided in the store, in
//! the transaction that changes their inputs. Everything here fetches and
//! encodes outside any transaction and hands the store a finished image.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use scryer_domain::{
    DomainEventPayload, DomainEventStream, Id, MediaFacet, NewDomainEvent,
    TitleArtworkChangedEventData, User,
};

use crate::events::domain_events::DomainEventActor;
use crate::{
    AppError, AppResult, AppUseCase, ImageProxyKind, TitleArtworkRecord, TitleImageKind,
    TitleImageSourceResult, title_image_variant_specs,
};

/// Whether a fetch failed because the image host said the image is gone.
pub fn is_image_source_gone(error: &AppError) -> bool {
    error.reason() == Some(crate::error_reasons::media::IMAGE_SOURCE_GONE)
}

/// Told when the image proxy finds a title's artwork gone at its host.
pub trait TitleArtworkGoneReporter: Send + Sync {
    /// Called on the request path: must return at once.
    fn report(&self, title_id: &str, kind: TitleImageKind, url: &str);
}

/// One artwork the operator can pick, as the picker shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArtworkOptionView {
    pub id: String,
    pub thumbnail_url: String,
    pub source: String,
    pub language: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub automatic: bool,
    pub chosen: bool,
    pub unavailable: bool,
    pub listed: bool,
}

/// A title's artworks of one kind. `options` is `None` when the caller did
/// not ask for them, and then nothing was listed or registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArtworkView {
    pub kind: TitleImageKind,
    pub has_choice: bool,
    pub options: Option<Vec<TitleArtworkOptionView>>,
}

/// One in-flight report per artwork, so a burst of requests for an image
/// that is gone marks it once.
#[derive(Clone, Default)]
pub(crate) struct TitleArtworkGoneReports {
    inflight: Arc<Mutex<HashSet<(String, TitleImageKind, String)>>>,
}

impl TitleArtworkGoneReports {
    fn claim(&self, key: (String, TitleImageKind, String)) -> Option<GoneReportClaim> {
        let mut inflight = self
            .inflight
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        inflight.insert(key.clone()).then(|| GoneReportClaim {
            reports: self.clone(),
            key,
        })
    }
}

struct GoneReportClaim {
    reports: TitleArtworkGoneReports,
    key: (String, TitleImageKind, String),
}

impl Drop for GoneReportClaim {
    fn drop(&mut self) {
        self.reports
            .inflight
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&self.key);
    }
}

struct AppTitleArtworkGoneReporter {
    app: AppUseCase,
}

impl TitleArtworkGoneReporter for AppTitleArtworkGoneReporter {
    fn report(&self, title_id: &str, kind: TitleImageKind, url: &str) {
        let Some(claim) = self.app.runtime.catalog.title_artwork_gone_reports.claim((
            title_id.to_string(),
            kind,
            url.to_string(),
        )) else {
            return;
        };
        let app = self.app.clone();
        tokio::spawn(async move {
            let (title_id, kind, url) = claim.key.clone();
            if let Err(error) = app.report_title_artwork_gone(&title_id, kind, &url).await {
                tracing::warn!(%error, title_id, kind = kind.as_str(), "failed to mark title artwork gone");
            }
            drop(claim);
        });
    }
}

fn proxy_kind(kind: TitleImageKind) -> ImageProxyKind {
    match kind {
        TitleImageKind::Poster => ImageProxyKind::Poster,
        TitleImageKind::Fanart => ImageProxyKind::Fanart,
    }
}

/// The picker's thumbnail size of each kind.
fn thumbnail_variant(kind: TitleImageKind) -> &'static str {
    match kind {
        TitleImageKind::Poster => "w250",
        TitleImageKind::Fanart => "w300",
    }
}

pub(crate) fn title_artwork_changed_event(
    title_id: &str,
    kind: TitleImageKind,
    facet: Option<MediaFacet>,
    actor: DomainEventActor,
) -> NewDomainEvent {
    NewDomainEvent {
        event_id: Id::new().0,
        occurred_at: Utc::now(),
        actor_kind: actor.kind,
        actor_user_id: actor.user_id,
        actor_display_name: actor.display_name,
        title_id: Some(title_id.to_string()),
        facet,
        correlation_id: None,
        causation_id: None,
        schema_version: 1,
        stream: DomainEventStream::Title {
            title_id: title_id.to_string(),
        },
        payload: DomainEventPayload::TitleArtworkChanged(TitleArtworkChangedEventData {
            title_id: title_id.to_string(),
            kind: kind.as_str().to_string(),
        }),
    }
}

impl AppUseCase {
    /// The reporter the image proxy tells about a title's artwork that is
    /// gone at its host.
    pub fn title_artwork_gone_reporter(&self) -> Arc<dyn TitleArtworkGoneReporter> {
        Arc::new(AppTitleArtworkGoneReporter { app: self.clone() })
    }

    fn wake_title_artwork(&self, kind: TitleImageKind) {
        match kind {
            TitleImageKind::Poster => self.runtime.catalog.poster_wake.notify_one(),
            TitleImageKind::Fanart => self.runtime.catalog.fanart_wake.notify_one(),
        }
    }

    /// The image host said the title's artwork at `url` is gone: mark it, so
    /// the title presents its next artwork, and wake adoption when the title's
    /// address changed. Marking an artwork already marked, or one the title
    /// does not have, writes nothing.
    pub async fn report_title_artwork_gone(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        url: &str,
    ) -> AppResult<()> {
        let resolution = {
            let _title = self
                .runtime
                .catalog
                .title_hydration_locks
                .acquire(title_id)
                .await;
            self.services
                .library
                .title_images
                .mark_title_artwork_unavailable(title_id, kind, url)
                .await?
        };
        if resolution.is_some_and(|resolution| resolution.changed) {
            self.wake_title_artwork(kind);
        }
        Ok(())
    }

    /// Fetch and encode the artwork at `url` the way the title stores it.
    async fn fetch_title_artwork(
        &self,
        kind: TitleImageKind,
        url: &str,
    ) -> AppResult<TitleImageSourceResult> {
        let processor = &self.services.library.title_image_processor;
        processor.start_encoding_workers().await?;
        processor
            .fetch_and_process_image(kind, url, title_image_variant_specs(kind))
            .await
    }

    /// Adopt `url` as the title's stored artwork of `kind` now: fetch and
    /// encode it, then store it if it is still what the title presents. The
    /// store emits [`DomainEventPayload::TitleArtworkChanged`] in the same
    /// transaction when the presented image changed. A host that says the
    /// image is gone marks the artwork, so the title moves on to its next one.
    ///
    /// `Ok(false)` when the title presents another address by the time the
    /// image is ready.
    pub(crate) async fn adopt_title_artwork(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        url: &str,
        variants: Vec<crate::TitleImageVariantSpec>,
    ) -> AppResult<bool> {
        let fetched = self
            .services
            .library
            .title_image_processor
            .fetch_and_process_image(kind, url, variants)
            .await;
        let image = match fetched {
            Ok(image) => image,
            Err(error) => {
                if is_image_source_gone(&error)
                    && let Err(report_error) =
                        self.report_title_artwork_gone(title_id, kind, url).await
                {
                    tracing::warn!(error = %report_error, title_id, "failed to mark title artwork gone");
                }
                return Err(error);
            }
        };
        let event = title_artwork_changed_event(title_id, kind, None, DomainEventActor::system());
        self.services
            .library
            .title_images
            .upsert_title_image_source_result(title_id, image, Some(event))
            .await
            .map(|upsert| upsert.stored)
    }

    /// A title's artworks of one kind for the picker. With `with_options`
    /// false only the choice is read: nothing is listed and no image address
    /// is registered.
    pub async fn title_artwork(
        &self,
        actor: &User,
        title_id: &str,
        kind: TitleImageKind,
        with_options: bool,
    ) -> AppResult<TitleArtworkView> {
        let not_found = || {
            AppError::not_found_reason(
                crate::error_reasons::catalog::TITLE_NOT_FOUND,
                format!("title {title_id}"),
            )
        };
        // A title the actor cannot see is answered like one that does not
        // exist.
        match self.get_title(actor, title_id).await {
            Ok(Some(_)) => {}
            Ok(None) | Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                return Err(not_found());
            }
            Err(error) => return Err(error),
        }
        let images = &self.services.library.title_images;
        if !with_options {
            return Ok(TitleArtworkView {
                kind,
                has_choice: images.has_title_artwork_choice(title_id, kind).await?,
                options: None,
            });
        }
        let catalog = images.list_title_artworks(title_id, kind).await?;
        let automatic = catalog
            .artworks
            .iter()
            .filter(|artwork| artwork.listed && !artwork.unavailable)
            .min_by_key(|artwork| artwork.rank)
            .map(|artwork| artwork.id.clone());
        let chosen = catalog.chosen_artwork_id.clone();
        let options = catalog
            .artworks
            .into_iter()
            .map(|artwork| {
                self.title_artwork_option(artwork, automatic.as_deref(), chosen.as_deref())
            })
            .collect();
        Ok(TitleArtworkView {
            kind,
            has_choice: chosen.is_some(),
            options: Some(options),
        })
    }

    fn title_artwork_option(
        &self,
        artwork: TitleArtworkRecord,
        automatic: Option<&str>,
        chosen: Option<&str>,
    ) -> TitleArtworkOptionView {
        let preview = artwork.thumbnail_url.as_deref().unwrap_or(&artwork.url);
        // Unowned: the proxy fetches the thumbnail itself, never the title's
        // stored image.
        let thumbnail_url = self
            .media_image_url(
                Some(preview),
                None,
                None,
                proxy_kind(artwork.kind),
                thumbnail_variant(artwork.kind),
            )
            .unwrap_or_default();
        TitleArtworkOptionView {
            automatic: automatic == Some(artwork.id.as_str()),
            chosen: chosen == Some(artwork.id.as_str()),
            id: artwork.id,
            thumbnail_url,
            source: artwork.source,
            language: artwork.language,
            width: artwork.width,
            height: artwork.height,
            unavailable: artwork.unavailable,
            listed: artwork.listed,
        }
    }

    /// Present the artwork the operator picked. The image is fetched first;
    /// nothing changes unless it arrives. A host that says it is gone marks it
    /// and refuses with `TITLE_ARTWORK_UNAVAILABLE`; any other failure refuses
    /// with `TITLE_ARTWORK_FETCH_FAILED` and marks nothing. Picking an
    /// artwork marked gone fetches it again and, when it arrives, clears the
    /// mark.
    pub async fn set_title_artwork(
        &self,
        actor: &User,
        title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
    ) -> AppResult<scryer_domain::Title> {
        let title = self.title_for_artwork_change(actor, title_id).await?;
        let images = &self.services.library.title_images;
        let artwork = images
            .get_title_artwork(title_id, kind, artwork_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_ARTWORK_NOT_FOUND,
                    format!("title artwork {artwork_id}"),
                )
            })?;
        let _maintenance = self
            .runtime
            .catalog
            .title_image_maintenance_lock
            .read()
            .await;
        let image = match self.fetch_title_artwork(kind, &artwork.url).await {
            Ok(image) => image,
            Err(error) if is_image_source_gone(&error) => {
                self.report_title_artwork_gone(title_id, kind, &artwork.url)
                    .await?;
                return Err(AppError::validation_refused(
                    crate::error_reasons::catalog::TITLE_ARTWORK_UNAVAILABLE,
                    "the image host no longer has this artwork",
                ));
            }
            Err(error) => {
                tracing::warn!(%error, title_id, kind = kind.as_str(), "picked title artwork could not be fetched");
                return Err(AppError::temporary_unavailable_reason(
                    crate::error_reasons::catalog::TITLE_ARTWORK_FETCH_FAILED,
                    "the artwork could not be fetched; try again later",
                    None,
                ));
            }
        };
        let event = title_artwork_changed_event(
            title_id,
            kind,
            Some(title.facet.clone()),
            DomainEventActor::user(actor),
        );
        {
            // The fetch above runs unlocked; the store re-decides the address
            // and stores the image only while it is still the title's.
            let _title = self
                .runtime
                .catalog
                .title_hydration_locks
                .acquire(title_id)
                .await;
            images
                .choose_title_artwork(
                    title_id,
                    kind,
                    artwork_id,
                    Some(actor.id.clone()),
                    image,
                    event,
                )
                .await?;
        }
        self.reload_title_after_artwork_change(title_id).await
    }

    /// Go back to the artwork Scryer picks. The automatic artwork is adopted
    /// right away when it can be fetched; when it cannot, the nightly
    /// artwork job adopts it later and the choice stays cleared.
    pub async fn clear_title_artwork_choice(
        &self,
        actor: &User,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<scryer_domain::Title> {
        self.title_for_artwork_change(actor, title_id).await?;
        let resolution = {
            let _title = self
                .runtime
                .catalog
                .title_hydration_locks
                .acquire(title_id)
                .await;
            self.services
                .library
                .title_images
                .clear_title_artwork_choice(title_id, kind)
                .await?
        };
        if resolution.changed
            && let Some(url) = resolution.url.as_deref()
        {
            let _maintenance = self
                .runtime
                .catalog
                .title_image_maintenance_lock
                .read()
                .await;
            let adopted = match self
                .services
                .library
                .title_image_processor
                .start_encoding_workers()
                .await
            {
                Ok(()) => {
                    self.adopt_title_artwork(title_id, kind, url, title_image_variant_specs(kind))
                        .await
                }
                Err(error) => Err(error),
            };
            if let Err(error) = adopted {
                tracing::warn!(%error, title_id, kind = kind.as_str(), "automatic title artwork could not be fetched; the artwork job retries it");
                self.wake_title_artwork(kind);
            }
        }
        self.reload_title_after_artwork_change(title_id).await
    }

    async fn title_for_artwork_change(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<scryer_domain::Title> {
        self.get_title_for_management(actor, title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })
    }

    async fn reload_title_after_artwork_change(
        &self,
        title_id: &str,
    ) -> AppResult<scryer_domain::Title> {
        self.services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })
    }
}
