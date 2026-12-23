//! Which facets a discovery answer shows.
//!
//! Two inputs, one rule: the facets an administrator turned off for the
//! instance, and the ones the viewer hid for themselves. Neither is a
//! permission, so [`DiscoveryVisibility`] carries the result beside what the
//! viewer may see and never mixes the two.
//!
//! With Anime left out, an anime film counts as a Movie and anime series are
//! left out, as the web app shows them.

use super::*;
use crate::UiSettingsFacet;

fn facet_for_ui_settings(facet: UiSettingsFacet) -> MediaFacet {
    match facet {
        UiSettingsFacet::Movies => MediaFacet::Movie,
        UiSettingsFacet::Series => MediaFacet::Series,
        UiSettingsFacet::Anime => MediaFacet::Anime,
    }
}

/// The facets left out of one answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DiscoveryPresentation {
    hidden_facets: Vec<MediaFacet>,
}

impl DiscoveryPresentation {
    /// Leaves out the facets turned off for the instance and the ones the
    /// viewer hid. A viewer cannot hide everything, so when the two together
    /// would, only the instance's stand.
    pub(super) fn new(disabled: &[MediaFacet], hidden_by_viewer: &[UiSettingsFacet]) -> Self {
        let hidden = |by_viewer: bool| {
            crate::facet_definitions()
                .iter()
                .map(|definition| definition.facet.clone())
                .filter(|facet| {
                    disabled.contains(facet)
                        || (by_viewer
                            && hidden_by_viewer
                                .iter()
                                .any(|hidden| facet_for_ui_settings(*hidden) == *facet))
                })
                .collect::<Vec<_>>()
        };
        let combined = hidden(true);
        Self {
            hidden_facets: if combined.len() < crate::facet_definitions().len() {
                combined
            } else {
                hidden(false)
            },
        }
    }

    pub(super) fn shows_facet(&self, facet: &MediaFacet) -> bool {
        !self.hidden_facets.contains(facet)
    }

    /// Whether anime films are listed as Movies.
    pub(super) fn anime_films_as_movies(&self) -> bool {
        !self.shows_facet(&MediaFacet::Anime) && self.shows_facet(&MediaFacet::Movie)
    }

    /// The facet `item` is listed under, whether or not that facet is shown.
    pub(super) fn item_facet(&self, item: &DiscoveryItemRecord) -> Option<MediaFacet> {
        let facet = discovery_item_media_kind(item).and_then(discovery_facet_for_media_kind)?;
        if crate::facet_definition(&facet).has_anime_entries
            && self.anime_films_as_movies()
            && normalized_discovery_media_kind(&item.target_kind)
                .and_then(discovery_facet_for_media_kind)
                .is_some_and(|kind| !crate::facet_definition(&kind).has_episodes)
        {
            return Some(MediaFacet::Movie);
        }
        Some(facet)
    }
}

impl DiscoveryVisibility {
    fn leave_out_hidden_facets(&mut self, hidden: &[UiSettingsFacet]) {
        if !hidden.is_empty() {
            self.presentation =
                DiscoveryPresentation::new(&self.presentation.hidden_facets, hidden);
        }
    }
}

impl AppUseCase {
    /// Leaves the facets `actor` hid for themselves out of `visibility` too,
    /// when the caller asked for that.
    pub(super) async fn apply_viewer_hidden_facets(
        &self,
        actor: &User,
        visibility: &mut DiscoveryVisibility,
        apply: bool,
    ) -> AppResult<()> {
        if apply {
            let settings = self.get_my_ui_settings(actor).await?;
            visibility.leave_out_hidden_facets(&settings.hidden_facets);
        }
        Ok(())
    }

    /// [`Self::apply_viewer_hidden_facets`] and
    /// [`Self::discovery_suggestion_exclusions`] over one read of the
    /// viewer's settings. With personalized discovery off for the instance,
    /// `personalized` is false and no watch history is read.
    pub(super) async fn apply_viewer_preferences(
        &self,
        actor: &User,
        visibility: &mut DiscoveryVisibility,
        apply_hidden_facets: bool,
        personalized: bool,
    ) -> AppResult<DiscoveryViewerExclusions> {
        let settings = self.get_my_ui_settings(actor).await?;
        if apply_hidden_facets {
            visibility.leave_out_hidden_facets(&settings.hidden_facets);
        }
        self.discovery_suggestion_exclusions(actor, personalized && settings.discovery_hide_watched)
            .await
    }
}

#[cfg(test)]
#[path = "presentation_tests.rs"]
mod tests;
