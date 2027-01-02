//! What a list route asks of the titles it lands.
//!
//! A route's options reach a title two ways: a list add creates the title
//! directly, and a Request or Hold list files a request that a reviewer or a
//! rule approves later. Both read the route through here, so a title the list
//! brought in carries the same settings whichever way it arrived.

use scryer_domain::{
    FillerPolicy, ListFilter, ListRoute, ListSubscription, MediaFacet, MediaRequest,
    MediaRequestOrigin, MonitorType, NewTitle, RecapPolicy, ReleaseNumbering, TitleOptions,
};

use crate::AppUseCase;
use crate::media_requests::normalize_requested_monitor_type;

/// Set the title overrides the list's episode filters ask for, read by the
/// ordinary metadata hydration and wanted policies. A later filter for the
/// same setting wins. Absence preserves library inheritance.
pub(crate) fn apply_episode_policy_options(
    filters: &[ListFilter],
    facet: &MediaFacet,
    options: &mut TitleOptions,
) {
    if !crate::facet_definition(facet).has_episodes {
        return;
    }
    for filter in filters {
        match filter {
            ListFilter::MonitorSpecials {
                facet: scope,
                enabled,
            } if scope == facet => {
                options.monitor_specials = Some(*enabled);
            }
            ListFilter::FillerPolicy { facet: scope, skip }
                if scope == facet && crate::facet_definition(scope).has_filler_policies =>
            {
                options.filler_policy = Some(if *skip {
                    FillerPolicy::SkipFiller
                } else {
                    FillerPolicy::DownloadAll
                });
            }
            ListFilter::RecapPolicy { facet: scope, skip }
                if scope == facet && crate::facet_definition(scope).has_filler_policies =>
            {
                options.recap_policy = Some(if *skip {
                    RecapPolicy::SkipRecap
                } else {
                    RecapPolicy::DownloadAll
                });
            }
            // Another kind of title's policy, or a filter on which items the
            // list brings in.
            ListFilter::MonitorSpecials { .. }
            | ListFilter::FillerPolicy { .. }
            | ListFilter::RecapPolicy { .. }
            | ListFilter::Ratings { .. }
            | ListFilter::ExcludeCanonicalTags { .. }
            | ListFilter::ExcludeAdult { .. }
            | ListFilter::RatingAtLeast { .. }
            | ListFilter::ReleaseYear { .. }
            | ListFilter::ExcludeGenres { .. }
            | ListFilter::Format { .. }
            | ListFilter::Language { .. }
            | ListFilter::SkipOnMyStreamingServices
            | ListFilter::ReleasedOnly
            | ListFilter::DirectorCreditsOnly
            | ListFilter::NotSequelWithoutBase => {}
        }
    }
}

/// The route's monitor type, or `None` when it names none or one the title
/// cannot carry.
pub(crate) fn route_monitor_type(route: &ListRoute) -> Option<MonitorType> {
    normalize_requested_monitor_type(&route.kind, Some(route.monitor_type.clone()))
        .ok()
        .flatten()
        .and_then(|code| MonitorType::from_code(&code))
}

/// Set the folder layout and episode numbering the route asks for. A request
/// carries its own quality profile and monitor type, so these are the options
/// a request alone would lose.
pub(crate) fn apply_route_layout_options(route: &ListRoute, options: &mut TitleOptions) {
    if !crate::facet_definition(&route.kind).has_episodes {
        return;
    }
    if let Some(enabled) = route.use_season_folders {
        options.use_season_folders = Some(enabled);
    }
    // `Auto` is the absence of a value.
    let numbering = route.release_numbering.as_deref().map_or(
        ReleaseNumbering::Auto,
        ReleaseNumbering::from_str_or_default,
    );
    if numbering != ReleaseNumbering::Auto {
        options.release_numbering = Some(numbering);
    }
}

/// Every setting a title the route adds is created with: its quality
/// profile, monitor type, folder layout and numbering.
pub(crate) fn route_title_options(route: &ListRoute) -> TitleOptions {
    let mut options = TitleOptions {
        quality_profile_id: route
            .quality_profile_id
            .as_deref()
            .map(str::trim)
            .filter(|profile_id| !profile_id.is_empty())
            .map(str::to_owned),
        monitor_type: route_monitor_type(route),
        ..TitleOptions::default()
    };
    apply_route_layout_options(route, &mut options);
    options
}

/// The route a list request came through, while its list still routes the
/// request's kind into the request's library. A manual request, an
/// unfollowed list, or a route since moved to another library has none.
pub(crate) fn route_for_request(
    subscription: &ListSubscription,
    facet: &MediaFacet,
    library_id: &str,
) -> Option<ListRoute> {
    subscription
        .route_for(facet.clone())
        .filter(|route| route.library_id == library_id)
        .cloned()
}

impl AppUseCase {
    /// The route of the list a request came from. Best effort: a request
    /// whose list cannot be read is approved as a manual one would be.
    pub(crate) async fn list_route_for_request(
        &self,
        origin: &MediaRequestOrigin,
        facet: &MediaFacet,
        library_id: &str,
    ) -> Option<ListRoute> {
        self.list_route_and_filters_for_request(origin, facet, library_id)
            .await
            .map(|(route, _)| route)
    }

    async fn list_route_and_filters_for_request(
        &self,
        origin: &MediaRequestOrigin,
        facet: &MediaFacet,
        library_id: &str,
    ) -> Option<(ListRoute, Vec<ListFilter>)> {
        let subscription_id = origin.subscription_id()?;
        match self
            .services
            .lists
            .subscriptions
            .get_by_id(subscription_id)
            .await
        {
            Ok(subscription) => subscription.and_then(|subscription| {
                route_for_request(&subscription, facet, library_id)
                    .map(|route| (route, subscription.filters))
            }),
            Err(error) => {
                tracing::warn!(
                    subscription_id,
                    error = %error,
                    "could not read the list a request came from"
                );
                None
            }
        }
    }

    /// Add the labels a list request's route applies to `tags`, the tags the
    /// request carries to its title. They sit beside the policy's tags, so a
    /// reviewer sees them on the request and may remove them at approval.
    /// Narrowed to labels the registry defines, like the policy's own: a
    /// label deleted since the list was set up never blocks the approval.
    pub(crate) async fn add_list_request_tags(
        &self,
        origin: &MediaRequestOrigin,
        facet: &MediaFacet,
        library_id: &str,
        tags: &mut Vec<String>,
    ) {
        let Some(route) = self.list_route_for_request(origin, facet, library_id).await else {
            return;
        };
        let labels = route
            .tags
            .iter()
            .map(|label| label.trim().to_lowercase())
            .filter(|label| !label.is_empty() && !crate::is_reserved_title_tag(label))
            .collect::<Vec<_>>();
        if labels.is_empty() {
            return;
        }
        let undefined = match self.undefined_title_tag_labels(&labels).await {
            Ok(undefined) => undefined,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the tag registry for a list request");
                return;
            }
        };
        for label in labels {
            if !undefined.contains(&label) && !tags.contains(&label) {
                tags.push(label);
            }
        }
    }

    /// Give a list request's title the folder and numbering its route asks
    /// for. The request already carries the route's quality profile and
    /// monitor type, and its labels ride in its tags.
    pub(crate) async fn apply_list_route_to_request_title(
        &self,
        request: &MediaRequest,
        title: &mut NewTitle,
    ) {
        let Some((route, filters)) = self
            .list_route_and_filters_for_request(
                &request.origin,
                &request.facet,
                &request.library_id,
            )
            .await
        else {
            return;
        };
        apply_route_layout_options(&route, &mut title.options);
        apply_episode_policy_options(&filters, &route.kind, &mut title.options);
        if crate::facet_definition(&route.kind).has_release_windows {
            title.min_availability = route.min_availability.clone();
        }
        // A root removed from the library since the list was set up falls
        // back to the library default rather than failing the approval.
        if let Some(root_folder_id) = route.root_folder_id.as_deref() {
            match self
                .services
                .catalog
                .libraries
                .get_by_id(&request.library_id)
                .await
            {
                Ok(Some(library)) if library.roots.iter().any(|root| root.id == root_folder_id) => {
                    title.root_folder_id = Some(root_folder_id.to_string());
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(
                        request_id = %request.id,
                        error = %error,
                        "could not read the library for a list request's root folder"
                    );
                }
            }
        }
    }
}

#[cfg(all(test, unit_test_group = "3"))]
mod episode_policy_tests {
    use super::*;

    fn episode_options(filters: &[ListFilter], facet: &MediaFacet) -> TitleOptions {
        let mut options = TitleOptions::default();
        apply_episode_policy_options(filters, facet, &mut options);
        options
    }

    #[test]
    fn list_episode_policies_reuse_title_overrides_and_keep_facets_isolated() {
        let filters = vec![
            ListFilter::MonitorSpecials {
                facet: MediaFacet::Series,
                enabled: false,
            },
            ListFilter::MonitorSpecials {
                facet: MediaFacet::Anime,
                enabled: true,
            },
            ListFilter::FillerPolicy {
                facet: MediaFacet::Anime,
                skip: true,
            },
            ListFilter::RecapPolicy {
                facet: MediaFacet::Anime,
                skip: false,
            },
        ];
        assert_eq!(
            episode_options(&filters, &MediaFacet::Series),
            TitleOptions {
                monitor_specials: Some(false),
                ..TitleOptions::default()
            }
        );
        assert_eq!(
            episode_options(&filters, &MediaFacet::Anime),
            TitleOptions {
                monitor_specials: Some(true),
                filler_policy: Some(FillerPolicy::SkipFiller),
                recap_policy: Some(RecapPolicy::DownloadAll),
                ..TitleOptions::default()
            }
        );
        assert_eq!(
            episode_options(&filters, &MediaFacet::Movie),
            TitleOptions::default()
        );
        assert_eq!(
            episode_options(&[], &MediaFacet::Anime),
            TitleOptions::default()
        );
    }

    #[test]
    fn a_later_episode_filter_for_the_same_setting_wins() {
        let filters = vec![
            ListFilter::FillerPolicy {
                facet: MediaFacet::Anime,
                skip: true,
            },
            ListFilter::FillerPolicy {
                facet: MediaFacet::Anime,
                skip: false,
            },
        ];
        assert_eq!(
            episode_options(&filters, &MediaFacet::Anime).filler_policy,
            Some(FillerPolicy::DownloadAll)
        );
    }

    #[test]
    fn list_episode_policy_json_round_trip_preserves_explicit_download_all() {
        let filters = vec![ListFilter::FillerPolicy {
            facet: MediaFacet::Anime,
            skip: false,
        }];
        let json = serde_json::to_string(&filters).unwrap();
        let restored: Vec<ListFilter> = scryer_codec::json::from_str(&json).unwrap();
        assert_eq!(filters, restored);
        assert_eq!(
            episode_options(&restored, &MediaFacet::Anime).filler_policy,
            Some(FillerPolicy::DownloadAll)
        );
    }

    #[test]
    fn only_routes_of_episodic_facets_set_the_layout_and_numbering() {
        for (kind, set) in [
            (MediaFacet::Movie, false),
            (MediaFacet::Series, true),
            (MediaFacet::Anime, true),
        ] {
            let route: ListRoute = scryer_codec::json::from_str(&format!(
                r#"{{"kind":"{}","library_id":"fixture","monitor_type":"allEpisodes","use_season_folders":false,"release_numbering":"alternate"}}"#,
                kind.as_str()
            ))
            .unwrap();
            let mut options = TitleOptions::default();
            apply_route_layout_options(&route, &mut options);
            assert_eq!(options.use_season_folders, set.then_some(false), "{kind:?}");
            assert_eq!(
                options.release_numbering,
                set.then_some(ReleaseNumbering::Alternate),
                "{kind:?}"
            );
        }
    }
}
