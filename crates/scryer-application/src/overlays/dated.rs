//! Dated title posters as Scryer shows them, and the countdown template the
//! overlay settings choose, resolved for each pass and request.
//!
//! The copies Scryer stores never carry a countdown, so a new day does not
//! render a library again. A dated poster is instead drawn when it is asked
//! for: the pushed copy itself, from the same original, template, values and
//! countdown template, made the requested width. Scryer therefore shows
//! exactly what a media server is sent. Nothing is written to disk; the
//! images are kept in memory, a bounded number at a time.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use super::fields::{
    OverlayCountdown, countdown_version, input_hash, push_change_key, template_digest,
    template_version,
};
use super::ports::{
    PosterCountdownStyle, PosterOverlaySettings, PosterOverlayVariant, PushComposeRequest,
    PushComposeSource,
};
use super::push_format::PushShape;
use super::service::{
    AppPosterOverlayServices, OverlayPass, PosterOverlayImage, PosterOverlayImageRead,
};
use crate::{AppResult, AppUseCase};

/// Dated posters kept in memory. A grid shows a few dozen at three widths.
const DATED_POSTERS_KEPT: usize = 192;
const DATED_POSTER_BYTES_KEPT: usize = 48 * 1024 * 1024;

/// The largest image a countdown layer is drawn for, each side.
pub const MAX_COUNTDOWN_LAYER_SIDE: u32 = 8192;

/// Recently drawn dated posters by ETag, oldest first out.
#[derive(Default)]
pub(crate) struct DatedPosters {
    images: HashMap<String, Arc<PosterOverlayImage>>,
    order: VecDeque<String>,
    bytes: usize,
}

impl DatedPosters {
    fn get(&self, etag: &str) -> Option<Arc<PosterOverlayImage>> {
        self.images.get(etag).cloned()
    }

    fn put(&mut self, image: Arc<PosterOverlayImage>) {
        if self.images.contains_key(&image.etag) {
            return;
        }
        self.bytes += image.bytes.len();
        self.order.push_back(image.etag.clone());
        self.images.insert(image.etag.clone(), image);
        while self.order.len() > DATED_POSTERS_KEPT || self.bytes > DATED_POSTER_BYTES_KEPT {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(gone) = self.images.remove(&oldest) {
                self.bytes -= gone.bytes.len();
            }
        }
    }
}

pub(crate) type DatedPosterCache = Arc<Mutex<DatedPosters>>;

/// What the overlay settings choose as the countdown.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CountdownChoice {
    template_id: Option<String>,
    style: PosterCountdownStyle,
}

/// The countdown template last resolved from the overlay settings, kept so
/// a pass or request that names a stored template does not read it again.
/// Forgotten whenever the settings or a stored template change; the
/// generation keeps a resolve that raced such a change from being kept.
#[derive(Default)]
pub(crate) struct CountdownTemplates {
    kept: Mutex<KeptCountdownTemplate>,
    /// Held while a miss is resolved, so misses that arrive together read
    /// the stored template once.
    resolving: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct KeptCountdownTemplate {
    generation: u64,
    resolved: Option<(CountdownChoice, Arc<str>)>,
}

impl KeptCountdownTemplate {
    fn for_choice(&self, choice: &CountdownChoice) -> Option<Arc<str>> {
        self.resolved
            .as_ref()
            .filter(|(kept_choice, _)| kept_choice == choice)
            .map(|(_, svg)| svg.clone())
    }
}

impl AppPosterOverlayServices {
    fn countdown_templates(&self) -> std::sync::MutexGuard<'_, KeptCountdownTemplate> {
        self.countdown_templates
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The countdown template `settings` choose: the stored template they
    /// name, or their built-in style when they name none or it is gone.
    pub(crate) async fn countdown_template_for(
        &self,
        settings: &PosterOverlaySettings,
    ) -> AppResult<Arc<str>> {
        let choice = CountdownChoice {
            template_id: settings.countdown_template_id.clone(),
            style: settings.countdown_style,
        };
        if let Some(svg) = self.countdown_templates().for_choice(&choice) {
            return Ok(svg);
        }
        let _resolving = self.countdown_templates.resolving.lock().await;
        // A miss resolved while this one waited is kept by now.
        let generation = {
            let kept = self.countdown_templates();
            if let Some(svg) = kept.for_choice(&choice) {
                return Ok(svg);
            }
            kept.generation
        };
        let stored = match choice.template_id.as_deref() {
            Some(id) => self
                .repository
                .get_template(id)
                .await?
                .map(|template| template.svg),
            None => None,
        };
        let svg: Arc<str> = match stored {
            Some(svg) => Arc::from(svg),
            None => Arc::from(self.engine.countdown_style_template(choice.style)),
        };
        let mut kept = self.countdown_templates();
        if kept.generation == generation {
            kept.resolved = Some((choice, svg.clone()));
        }
        Ok(svg)
    }

    /// The countdown template the saved settings choose, for a caller that
    /// has not read them.
    pub(crate) async fn current_countdown_template(&self) -> AppResult<Arc<str>> {
        let settings = self.repository.get_settings().await?;
        self.countdown_template_for(&settings).await
    }

    /// Forget the resolved countdown template once the settings or a stored
    /// template changed; the next pass or request resolves it again.
    pub(crate) fn forget_countdown_template(&self) {
        let mut kept = self.countdown_templates();
        kept.generation = kept.generation.wrapping_add(1);
        kept.resolved = None;
    }

    /// The dated poster of `title_id` at an image-route `variant`, when the
    /// title has a deletion date that `pass` draws. Its ETag is offered to
    /// `answer_current` first, so a matching revalidation is answered
    /// without drawing it. `Original` when the title has no date, or no
    /// stored original to draw from yet: then nothing is pushed either.
    pub async fn dated_image_or_answer<A: Send>(
        &self,
        title_id: &str,
        variant: &str,
        pass: &OverlayPass,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        let Some(variant) = PosterOverlayVariant::from_route(variant) else {
            return Ok(PosterOverlayImageRead::Original);
        };
        if pass.deletion_dates.is_none() {
            return Ok(PosterOverlayImageRead::Original);
        }
        let page = self.read_page(&[title_id.to_string()], pass).await?;
        let Some(inputs) = page.inputs.get(title_id) else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let Some(countdown) = inputs.countdown else {
            return Ok(PosterOverlayImageRead::Original);
        };
        if inputs.facet.as_deref().is_some_and(|facet| {
            pass.excluded_facets
                .iter()
                .any(|excluded| excluded == facet)
        }) {
            return Ok(PosterOverlayImageRead::Original);
        }
        // Drawn from the original a pass stored, as the push is; one taken
        // from other artwork is stale until the next pass.
        let Some(state) = page.states.get(title_id) else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let (Some(original_hash), Some(source)) =
            (state.original_hash.as_deref(), inputs.source_identity())
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        if state.source_identity.as_deref() != Some(source.as_str()) {
            return Ok(PosterOverlayImageRead::Original);
        }
        let countdown_svg = &pass.countdown;
        let template_svg =
            page.template_for(Some(inputs), self.engine.builtin_template(), countdown_svg);
        let fields = inputs.fields();
        let change_key = push_change_key(
            &input_hash(
                original_hash,
                &template_version(template_svg),
                &fields.without_countdown(),
            ),
            Some(countdown),
            &countdown_version(countdown_svg),
        );
        let etag = dated_etag(&change_key, variant);
        if let Some(answer) = answer_current(&etag) {
            return Ok(PosterOverlayImageRead::Answered(answer));
        }
        if let Some(image) = self.dated_cached(&etag) {
            return Ok(PosterOverlayImageRead::Image(image.as_ref().clone()));
        }
        let Some(original) = self
            .engine
            .read_original(title_id)
            .await?
            .filter(|bytes| !self.engine.has_marker(bytes))
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let drawn = self
            .engine
            .render_dated_poster(
                PushComposeRequest {
                    source: PushComposeSource::Original(original),
                    template_svg: template_svg.to_string(),
                    countdown_svg: countdown_svg.clone(),
                    values: fields.template_values(),
                },
                variant,
            )
            .await?;
        let image = Arc::new(PosterOverlayImage {
            bytes: drawn.bytes,
            content_type: drawn.content_type,
            etag,
        });
        if let Ok(mut kept) = self.dated_posters.lock() {
            kept.put(image.clone());
        }
        Ok(PosterOverlayImageRead::Image(image.as_ref().clone()))
    }

    fn dated_cached(&self, etag: &str) -> Option<Arc<PosterOverlayImage>> {
        self.dated_posters.lock().ok()?.get(etag)
    }

    /// The countdown a badge of `shape` shows for `countdown`, alone on a
    /// transparent PNG for an image of `width` x `height`, drawn from
    /// `countdown_svg`. Its ETag is offered to `answer_current` first.
    pub async fn countdown_layer<A: Send>(
        &self,
        countdown: OverlayCountdown,
        shape: PushShape,
        width: u32,
        height: u32,
        countdown_svg: Arc<str>,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        let template = match shape {
            PushShape::Portrait => countdown_version(&countdown_svg),
            PushShape::Landscape => "landscape".to_string(),
        };
        let etag = format!(
            "countdown:{}",
            template_digest(&format!(
                "{template}\0{}\0{}\0{width}x{height}",
                countdown.date.format("%Y-%m-%d"),
                countdown.days_left
            ))
        );
        if let Some(answer) = answer_current(&etag) {
            return Ok(PosterOverlayImageRead::Answered(answer));
        }
        let drawn = self
            .engine
            .render_countdown_layer(countdown, shape, width, height, countdown_svg)
            .await?;
        Ok(PosterOverlayImageRead::Image(PosterOverlayImage {
            bytes: drawn.bytes,
            content_type: drawn.content_type,
            etag,
        }))
    }
}

/// The format a dated poster is drawn in; part of its ETag, so a browser
/// holding one drawn in another format fetches it again.
const DATED_FORMAT: &str = "webp";

/// The ETag of a dated poster: its change key, width and format.
fn dated_etag(change_key: &str, variant: PosterOverlayVariant) -> String {
    format!(
        "dated:{}",
        template_digest(&format!(
            "{change_key}\0{}\0{DATED_FORMAT}",
            variant.file_stem()
        ))
    )
}

impl AppUseCase {
    /// The dated poster for the title image route, when the title has a
    /// deletion date that posters show. As on the plain route, a matching
    /// revalidation is answered from the ETag without drawing it.
    pub async fn poster_overlay_dated_image<A: Send>(
        &self,
        title_id: &str,
        variant: &str,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(PosterOverlayImageRead::Original);
        };
        let pass = self.overlay_pass().await?;
        overlays
            .dated_image_or_answer(title_id, variant, &pass, answer_current)
            .await
    }

    /// [`Self::poster_overlay_dated_image`] behind a `/images/media/{token}`
    /// URL, for the title the token records.
    pub async fn poster_overlay_dated_image_for_media_token<A: Send>(
        &self,
        token: &str,
        variant: &str,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        if self.poster_overlays().is_none() {
            return Ok(PosterOverlayImageRead::Original);
        }
        let Some(source) = self
            .image_proxy_repository()
            .get_image_proxy_source(token)
            .await?
        else {
            return Ok(PosterOverlayImageRead::Original);
        };
        match super::service::overlay_title_for_proxy_source(&source) {
            Some(title_id) => {
                self.poster_overlay_dated_image(title_id, variant, answer_current)
                    .await
            }
            None => Ok(PosterOverlayImageRead::Original),
        }
    }

    /// The countdown layer for a season poster or episode still Scryer
    /// shows. `Original`, meaning none, when posters show no deletion dates.
    pub async fn poster_countdown_layer<A: Send>(
        &self,
        countdown: OverlayCountdown,
        shape: PushShape,
        width: u32,
        height: u32,
        answer_current: impl FnOnce(&str) -> Option<A> + Send,
    ) -> AppResult<PosterOverlayImageRead<A>> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(PosterOverlayImageRead::Original);
        };
        // One settings read decides both whether dates show and which
        // countdown is drawn.
        let settings = overlays.repository.get_settings().await?;
        if !settings.show_deletion_dates || !self.load_lifecycle_gates().await?.enabled() {
            return Ok(PosterOverlayImageRead::Original);
        }
        // Only a portrait image draws the template the settings choose.
        let countdown_svg = match shape {
            PushShape::Portrait => overlays.countdown_template_for(&settings).await?,
            PushShape::Landscape => Arc::from(overlays.engine.landscape_countdown_template()),
        };
        let width = width.clamp(1, MAX_COUNTDOWN_LAYER_SIDE);
        let height = height.clamp(1, MAX_COUNTDOWN_LAYER_SIDE);
        overlays
            .countdown_layer(
                countdown,
                shape,
                width,
                height,
                countdown_svg,
                answer_current,
            )
            .await
    }
}
