//! The deletion countdown each template draws, resolved once per pass.
//! Every copy Scryer stores or pushes for a dated title draws the countdown
//! of the poster template its library uses, and every episode image the
//! landscape form of the one its episode template uses.

use std::collections::HashMap;
use std::sync::Arc;

use super::fields::countdown_version;
use super::ports::{
    DEFAULT_COUNTDOWN_STYLE, OverlayTemplateShape, PosterCountdownStyle, PosterOverlayInputs,
};
use super::service::AppPosterOverlayServices;
use crate::AppResult;

/// One countdown template and the version it adds to the change keys of
/// the copies it is drawn on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Countdown {
    pub svg: Arc<str>,
    pub version: String,
}

impl Countdown {
    pub fn new(svg: &str) -> Self {
        Self {
            svg: Arc::from(svg),
            version: countdown_version(svg),
        }
    }
}

/// The countdown of each template: a stored template's own style, in its
/// portrait form on a poster and its landscape form on an episode image; the
/// shape's default template's for a library that chooses none or one that
/// is gone.
#[derive(Clone, Debug)]
pub struct Countdowns {
    poster_default: Countdown,
    episode_default: Countdown,
    templates: Arc<HashMap<String, Countdown>>,
    episode_templates: Arc<HashMap<String, Countdown>>,
}

/// Each template's countdown by id, one [`Countdown`] per distinct SVG.
fn by_id<'a>(templates: impl IntoIterator<Item = (String, &'a str)>) -> HashMap<String, Countdown> {
    let mut by_svg: HashMap<&str, Countdown> = HashMap::new();
    templates
        .into_iter()
        .map(|(id, svg)| {
            let countdown = by_svg
                .entry(svg)
                .or_insert_with(|| Countdown::new(svg))
                .clone();
            (id, countdown)
        })
        .collect()
}

impl Countdowns {
    /// `poster_default` for the default poster template and `templates`'
    /// own by id; `episode_default` for the default episode template and
    /// `episode_templates`' own by id.
    pub fn new<'a>(
        poster_default: &str,
        templates: impl IntoIterator<Item = (String, &'a str)>,
        episode_default: &str,
        episode_templates: impl IntoIterator<Item = (String, &'a str)>,
    ) -> Self {
        Self {
            poster_default: Countdown::new(poster_default),
            episode_default: Countdown::new(episode_default),
            templates: Arc::new(by_id(templates)),
            episode_templates: Arc::new(by_id(episode_templates)),
        }
    }

    /// The countdown the poster template `template_id` draws; the default
    /// poster template's when `None` or not stored.
    pub fn for_template(&self, template_id: Option<&str>) -> &Countdown {
        template_id
            .and_then(|id| self.templates.get(id))
            .unwrap_or(&self.poster_default)
    }

    /// The countdown a title draws, from the poster template its library
    /// uses.
    pub fn for_inputs(&self, inputs: Option<&PosterOverlayInputs>) -> &Countdown {
        self.for_template(inputs.and_then(|inputs| inputs.template_id.as_deref()))
    }

    /// The landscape countdown the episode template `template_id` draws;
    /// the default episode template's when `None` or not stored.
    pub fn for_episode_template(&self, template_id: Option<&str>) -> &Countdown {
        template_id
            .and_then(|id| self.episode_templates.get(id))
            .unwrap_or(&self.episode_default)
    }

    /// The countdown a title's episode images draw, from the episode
    /// template its library uses.
    pub fn for_episode_inputs(&self, inputs: Option<&PosterOverlayInputs>) -> &Countdown {
        self.for_episode_template(inputs.and_then(|inputs| inputs.episode_template_id.as_deref()))
    }
}

impl AppPosterOverlayServices {
    /// The countdown of every stored template: one read of their styles. A
    /// default template draws its shipped countdown until it is stored.
    pub(crate) async fn countdowns(&self) -> AppResult<Countdowns> {
        let styles = self.repository.list_template_countdown_styles().await?;
        let mut poster_default = DEFAULT_COUNTDOWN_STYLE;
        let mut episode_default = DEFAULT_COUNTDOWN_STYLE;
        let mut posters = Vec::new();
        let mut episodes = Vec::new();
        for (id, shape, style) in styles {
            let is_default = id == shape.default_template_id();
            match shape {
                OverlayTemplateShape::Poster if is_default => poster_default = style,
                OverlayTemplateShape::Poster => {
                    posters.push((id, self.engine.countdown_style_template(style)));
                }
                OverlayTemplateShape::Episode if is_default => episode_default = style,
                OverlayTemplateShape::Episode => {
                    episodes.push((id, self.engine.landscape_countdown_template(style)));
                }
            }
        }
        Ok(Countdowns::new(
            self.engine.countdown_style_template(poster_default),
            posters,
            self.engine.landscape_countdown_template(episode_default),
            episodes,
        ))
    }

    /// The countdown `style` draws on a `shape` image, for one request: in
    /// portrait form on a poster, landscape on an episode image. The
    /// shape's default template's when `None`.
    pub(crate) async fn countdown_of_style(
        &self,
        shape: OverlayTemplateShape,
        style: Option<PosterCountdownStyle>,
    ) -> AppResult<Arc<str>> {
        let style = match style {
            Some(style) => style,
            None => self
                .repository
                .get_template(shape.default_template_id())
                .await?
                .map_or(DEFAULT_COUNTDOWN_STYLE, |template| template.countdown_style),
        };
        Ok(Arc::from(match shape {
            OverlayTemplateShape::Poster => self.engine.countdown_style_template(style),
            OverlayTemplateShape::Episode => self.engine.landscape_countdown_template(style),
        }))
    }
}
