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
use crate::ports::DiscoveryHomeFilters;
use crate::{AdultTitles, UiSettingsFacet};

fn facet_for_ui_settings(facet: UiSettingsFacet) -> MediaFacet {
    match facet {
        UiSettingsFacet::Movies => MediaFacet::Movie,
        UiSettingsFacet::Series => MediaFacet::Series,
        UiSettingsFacet::Anime => MediaFacet::Anime,
    }
}

/// The facets left out of one answer, and whether adult titles are too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DiscoveryPresentation {
    hidden_facets: Vec<MediaFacet>,
    /// Left out until [`DiscoveryVisibility::follow_viewer`] says otherwise, so
    /// a read that never asked about its viewer holds no adult title.
    adult_titles: AdultTitles,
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
            adult_titles: AdultTitles::LeaveOut,
        }
    }

    pub(super) fn leaves_out_adult(&self) -> bool {
        !self.adult_titles.included()
    }

    /// Whether `item` may be shown to the viewer as far as adult titles go.
    /// Only a title known to be adult is ever left out.
    pub(super) fn adult_setting_shows(&self, item: &DiscoveryItemRecord) -> bool {
        self.adult_titles.shows(item.is_adult)
    }

    /// Sets what storage has to follow on `filters`, over any value a caller
    /// sent.
    pub(super) fn apply_to(&self, filters: &mut DiscoveryHomeFilters) {
        filters.anime_films_as_movies = self.anime_films_as_movies();
        filters.leave_out_adult = self.leaves_out_adult();
    }

    /// [`Self::apply_to`] on no filters at all.
    pub(super) fn home_filters(&self) -> DiscoveryHomeFilters {
        let mut filters = DiscoveryHomeFilters::default();
        self.apply_to(&mut filters);
        filters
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
            self.presentation = DiscoveryPresentation {
                adult_titles: self.presentation.adult_titles,
                ..DiscoveryPresentation::new(&self.presentation.hidden_facets, hidden)
            };
        }
    }

    /// The one place a viewer's settings change what an answer leaves out.
    /// `adult_titles` is what [`AppUseCase::adult_titles_with`] made of them.
    fn follow_viewer(
        &mut self,
        settings: &crate::UiSettings,
        adult_titles: AdultTitles,
        apply_hidden_facets: bool,
    ) {
        if apply_hidden_facets {
            self.leave_out_hidden_facets(&settings.hidden_facets);
        }
        self.presentation.adult_titles = adult_titles;
    }
}

impl AppUseCase {
    /// Leaves adult titles out of `visibility` unless `actor` is shown them, and
    /// the facets `actor` hid for themselves when the caller asked for that.
    pub(super) async fn apply_viewer_presentation(
        &self,
        actor: &User,
        visibility: &mut DiscoveryVisibility,
        apply_hidden_facets: bool,
    ) -> AppResult<()> {
        let settings = self.get_my_ui_settings(actor).await?;
        let adult_titles = self.adult_titles_with(&settings).await?;
        visibility.follow_viewer(&settings, adult_titles, apply_hidden_facets);
        Ok(())
    }

    /// What `actor` is shown of adult titles alone, for a list built around one title,
    /// whose facet the caller named.
    pub(super) async fn viewer_adult_presentation(
        &self,
        actor: &User,
    ) -> AppResult<DiscoveryPresentation> {
        let mut visibility = DiscoveryVisibility::default();
        self.apply_viewer_presentation(actor, &mut visibility, false)
            .await?;
        Ok(visibility.presentation)
    }

    /// [`Self::apply_viewer_presentation`] and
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
        let adult_titles = self.adult_titles_with(&settings).await?;
        visibility.follow_viewer(&settings, adult_titles, apply_hidden_facets);
        self.discovery_suggestion_exclusions(actor, personalized && settings.discovery_hide_watched)
            .await
    }
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "presentation_tests.rs"]
mod tests;
