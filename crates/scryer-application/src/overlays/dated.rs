//! The countdown template the overlay settings choose, resolved for each
//! pass. Every copy Scryer stores or pushes for a dated title draws it.

use std::sync::{Arc, Mutex};

use super::ports::{PosterCountdownStyle, PosterOverlaySettings};
use super::service::AppPosterOverlayServices;
use crate::AppResult;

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
}
