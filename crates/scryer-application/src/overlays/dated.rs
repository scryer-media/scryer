//! The deletion countdown each poster template draws, resolved once per
//! pass. Every copy Scryer stores or pushes for a dated title draws the
//! countdown of the poster template its library uses.

use std::collections::HashMap;
use std::sync::Arc;

use super::fields::countdown_version;
use super::ports::{PosterCountdownStyle, PosterOverlayInputs, PosterOverlaySettings};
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

/// The countdown of each poster template: its own style for a stored
/// template, the settings' style for the built-in one and for a template
/// that is gone.
#[derive(Clone, Debug)]
pub struct Countdowns {
    builtin: Countdown,
    templates: Arc<HashMap<String, Countdown>>,
}

impl Countdowns {
    /// `svg` drawn whatever the template.
    pub fn uniform(svg: &str) -> Self {
        Self {
            builtin: Countdown::new(svg),
            templates: Arc::default(),
        }
    }

    /// `builtin` for the built-in template, and `templates`' own by id.
    pub fn new<'a>(builtin: &str, templates: impl IntoIterator<Item = (String, &'a str)>) -> Self {
        let mut by_svg: HashMap<&str, Countdown> = HashMap::new();
        let templates = templates
            .into_iter()
            .map(|(id, svg)| {
                let countdown = by_svg
                    .entry(svg)
                    .or_insert_with(|| Countdown::new(svg))
                    .clone();
                (id, countdown)
            })
            .collect();
        Self {
            builtin: Countdown::new(builtin),
            templates: Arc::new(templates),
        }
    }

    /// The countdown the poster template `template_id` draws; the built-in
    /// template's when `None` or not stored.
    pub fn for_template(&self, template_id: Option<&str>) -> &Countdown {
        template_id
            .and_then(|id| self.templates.get(id))
            .unwrap_or(&self.builtin)
    }

    /// The countdown a title draws, from the poster template its library
    /// uses.
    pub fn for_inputs(&self, inputs: Option<&PosterOverlayInputs>) -> &Countdown {
        self.for_template(inputs.and_then(|inputs| inputs.template_id.as_deref()))
    }
}

impl AppPosterOverlayServices {
    /// The countdowns `settings` and the stored poster templates choose:
    /// one read of the templates' styles.
    pub(crate) async fn countdowns_for(
        &self,
        settings: &PosterOverlaySettings,
    ) -> AppResult<Countdowns> {
        let styles = self.repository.list_template_countdown_styles().await?;
        Ok(Countdowns::new(
            self.engine
                .countdown_style_template(settings.countdown_style),
            styles
                .into_iter()
                .map(|(id, style)| (id, self.engine.countdown_style_template(style))),
        ))
    }

    /// The countdown `style` draws, for one request; the built-in
    /// template's when `None`.
    pub(crate) async fn countdown_of_style(
        &self,
        style: Option<PosterCountdownStyle>,
    ) -> AppResult<Arc<str>> {
        let style = match style {
            Some(style) => style,
            None => self.repository.get_settings().await?.countdown_style,
        };
        Ok(Arc::from(self.engine.countdown_style_template(style)))
    }
}
