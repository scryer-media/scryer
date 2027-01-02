//! Request-scoped dataloaders for relationship and enrichment fields.
//!
//! Freshness contract: a [`RequestLoaders`] instance lives for exactly one
//! GraphQL HTTP request — it is built in the axum handler after the actor is
//! resolved and injected via `request.data(...)`. The dataloader cache is
//! therefore a per-request consistency snapshot, never a cross-request cache;
//! it needs no TTL and no invalidation because it dies with the request.
//!
//! The WebSocket subscription path deliberately gets NO loaders: WS data is
//! per-connection, and a loader there would cache for the socket lifetime.
//! Resolvers must treat the absence of `RequestLoaders` in context as normal
//! and fall back to direct application calls.
//!
//! Permission semantics: every batch application method is actor-scoped and
//! silently drops ids the actor cannot see, so a missing key in a loader
//! result means "absent or not visible" — exactly the `None`/empty semantics
//! the nullable relationship fields already have.

use std::collections::HashMap;
use std::sync::Arc;

use graphql_turbo::dataloader::{DataLoader, Loader, in_order};
use graphql_turbo::runtime::{TokioSpawner, TokioTimer};
use scryer_application::{
    AcquisitionScopeState, AppUseCase, CollectionEpisodeProgressSummary,
    CollectionMediaSizeSummary, EpisodeMediaAvailability, EpisodeMediaSizeSummary,
    LibraryAudioLanguageDefaults, MediaServerPlaybackLink, PrimaryCollectionSummary,
    RequestQualityProfileSettings, TitleEpisodeProgressSummary, TitleMediaFile,
    TitleMediaSizeSummary, TitleMovieMediaSummary, TitleQualitySummary, TitleRatingSummary,
};
use scryer_domain::{Collection, Episode, Library, SeriesMovieLink, Title, User};

use crate::to_gql_error;

type GqlError = graphql_turbo::Error;

/// Shared per-request context captured by every loader.
struct LoaderCtx {
    app: AppUseCase,
    actor: User,
    /// Library rows read once per request and shared by every request-default
    /// loader, so sibling fields do not read the library again.
    request_default_libraries:
        tokio::sync::OnceCell<Result<Arc<HashMap<String, Library>>, GqlError>>,
}

impl LoaderCtx {
    async fn request_default_libraries(&self) -> Result<Arc<HashMap<String, Library>>, GqlError> {
        self.request_default_libraries
            .get_or_init(|| async {
                self.app
                    .libraries_for_request_defaults()
                    .await
                    .map(Arc::new)
                    .map_err(to_gql_error)
            })
            .await
            .clone()
    }
}

/// Converts per-library application outcomes into loader values.
fn per_library_outcomes<T>(
    outcomes: HashMap<String, scryer_application::AppResult<T>>,
) -> HashMap<String, Result<T, GqlError>> {
    outcomes
        .into_iter()
        .map(|(library_id, outcome)| (library_id, outcome.map_err(to_gql_error)))
        .collect()
}

macro_rules! loader {
    ($name:ident, $key:ty, $value:ty, |$ctx:ident, $keys:ident| $body:expr) => {
        pub struct $name(Arc<LoaderCtx>);

        impl Loader<$key> for $name {
            type Value = $value;
            type Error = GqlError;

            async fn load(&self, $keys: &[$key]) -> Result<Vec<Option<Self::Value>>, Self::Error> {
                let $ctx = &*self.0;
                let values: Result<HashMap<$key, Self::Value>, Self::Error> = async { $body }.await;
                Ok(in_order($keys, values?))
            }
        }
    };
}

/// Index a `Vec<T>` into a map keyed by an id extractor.
fn by_id<K, T>(items: Vec<T>, key: impl Fn(&T) -> K) -> HashMap<K, T>
where
    K: std::hash::Hash + Eq,
{
    items.into_iter().map(|item| (key(&item), item)).collect()
}

/// Distinct first elements of pair keys, preserving first-seen order.
fn dedup_first(keys: &[(String, String)]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    keys.iter()
        .filter(|(first, _)| seen.insert(first.clone()))
        .map(|(first, _)| first.clone())
        .collect()
}

loader!(TitleLoader, String, Title, |ctx, keys| {
    let titles = ctx
        .app
        .get_titles_by_ids(&ctx.actor, keys)
        .await
        .map_err(to_gql_error)?;
    Ok(by_id(titles, |t| t.id.clone()))
});

loader!(TitleForManagementLoader, String, Title, |ctx, keys| {
    let titles = ctx
        .app
        .get_titles_by_ids_for_management(&ctx.actor, keys)
        .await
        .map_err(to_gql_error)?;
    Ok(by_id(titles, |t| t.id.clone()))
});

loader!(LibraryLoader, String, Library, |ctx, keys| {
    // One permission-scoped listing covers every key; libraries are few.
    let libraries = ctx
        .app
        .list_libraries_for_permission(&ctx.actor, None, scryer_domain::LibraryPermission::View)
        .await
        .map_err(to_gql_error)?;
    let mut map = by_id(libraries, |l| l.id.clone());
    map.retain(|id, _| keys.contains(id));
    Ok(map)
});

// Each library's outcome is kept per key, so a library the actor may not read
// fails only its own fields, as the direct call does.
loader!(
    RequestQualityProfileSettingsLoader,
    String,
    Result<RequestQualityProfileSettings, GqlError>,
    |ctx, keys| {
        let libraries = ctx.request_default_libraries().await?;
        let outcomes = ctx
            .app
            .request_quality_profile_settings_for_libraries(&ctx.actor, keys, &libraries)
            .await
            .map_err(to_gql_error)?;
        Ok(per_library_outcomes(outcomes))
    }
);

loader!(
    DefaultMonitorTypeLoader,
    String,
    Result<String, GqlError>,
    |ctx, keys| {
        let libraries = ctx.request_default_libraries().await?;
        let outcomes = ctx
            .app
            .default_monitor_types_for_libraries(&ctx.actor, keys, &libraries)
            .await
            .map_err(to_gql_error)?;
        Ok(per_library_outcomes(outcomes))
    }
);

loader!(
    TitleQualityProfileIdLoader,
    String,
    Result<String, GqlError>,
    |ctx, keys| {
        let libraries = ctx.request_default_libraries().await?;
        let outcomes = ctx
            .app
            .title_quality_profile_ids_for_libraries(&ctx.actor, keys, &libraries)
            .await
            .map_err(to_gql_error)?;
        Ok(per_library_outcomes(outcomes))
    }
);

// One batch per request for every library a query lists; each library's
// outcome is kept per key, as above.
loader!(
    LibraryAudioLanguageDefaultsLoader,
    String,
    Result<LibraryAudioLanguageDefaults, GqlError>,
    |ctx, keys| {
        Ok(ctx
            .app
            .library_audio_language_defaults(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|(library_id, outcome)| (library_id, outcome.map_err(to_gql_error)))
            .collect())
    }
);

loader!(CollectionLoader, String, Collection, |ctx, keys| {
    let collections = ctx
        .app
        .get_collections_by_ids(&ctx.actor, keys)
        .await
        .map_err(to_gql_error)?;
    Ok(by_id(collections, |c| c.id.clone()))
});

loader!(EpisodeLoader, String, Episode, |ctx, keys| {
    let episodes = ctx
        .app
        .get_episodes_by_ids(&ctx.actor, keys)
        .await
        .map_err(to_gql_error)?;
    Ok(by_id(episodes, |e| e.id.clone()))
});

// An episode the actor can view always has an entry, empty when no linked
// server holds it. A missing key is an episode that is gone or not visible.
loader!(
    EpisodePlaybackLinksLoader,
    String,
    Vec<MediaServerPlaybackLink>,
    |ctx, keys| {
        ctx.app
            .media_server_playback_links_for_episodes(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    MediaFilesForTitleLoader,
    String,
    Vec<TitleMediaFile>,
    |ctx, keys| {
        ctx.app
            .list_media_files_for_titles(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    CollectionsForTitleLoader,
    String,
    Vec<Collection>,
    |ctx, keys| {
        // Two batched calls: resolve visible titles, then their collections.
        let titles = ctx
            .app
            .get_titles_by_ids(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        ctx.app
            .list_collections_for_titles(&ctx.actor, &titles)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    EpisodesForCollectionLoader,
    String,
    Vec<Episode>,
    |ctx, keys| {
        ctx.app
            .list_episodes_for_collections(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    RequiredAudioOverrideLoader,
    String,
    Vec<String>,
    |ctx, keys| {
        ctx.app
            .load_title_required_audio_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    PreferredAudioOverrideLoader,
    String,
    Vec<String>,
    |ctx, keys| {
        ctx.app
            .load_title_preferred_audio_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    TitleMetadataLanguageOverrideLoader,
    String,
    String,
    |ctx, keys| {
        ctx.app
            .load_title_metadata_language_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    LibraryMetadataLanguageOverrideLoader,
    String,
    String,
    |ctx, keys| {
        ctx.app
            .load_library_metadata_language_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    LibraryUseSeasonFoldersOverrideLoader,
    String,
    bool,
    |ctx, keys| {
        ctx.app
            .load_use_season_folders_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    FacetUseSeasonFoldersOverrideLoader,
    String,
    bool,
    |ctx, keys| {
        ctx.app
            .load_use_season_folders_overrides(keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(GlobalMetadataLanguageLoader, String, String, |ctx, keys| {
    let language = ctx.app.global_metadata_language().await;
    Ok(keys
        .iter()
        .cloned()
        .map(|key| (key, language.clone()))
        .collect())
});

loader!(
    PrimaryCollectionSummaryLoader,
    String,
    PrimaryCollectionSummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_primary_collection_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

loader!(
    MediaSizeSummaryLoader,
    String,
    TitleMediaSizeSummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_title_media_size_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

loader!(
    CollectionMediaSizeSummaryLoader,
    (String, String),
    CollectionMediaSizeSummary,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let summaries = ctx
            .app
            .list_collection_media_size_summaries(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        let mut summaries = by_id(summaries, |summary| {
            (summary.title_id.clone(), summary.collection_id.clone())
        });
        summaries.retain(|key, _| keys.contains(key));
        Ok(summaries)
    }
);

loader!(
    CollectionPosterUrlLoader,
    (String, String),
    String,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let posters = ctx
            .app
            .list_collection_poster_urls(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        let wanted: std::collections::HashSet<&(String, String)> = keys.iter().collect();
        Ok(posters
            .into_iter()
            .map(|poster| ((poster.title_id, poster.collection_id), poster.poster_url))
            .filter(|(key, _)| wanted.contains(key))
            .collect::<HashMap<_, _>>())
    }
);

loader!(
    EpisodeMediaSizeSummaryLoader,
    (String, String),
    EpisodeMediaSizeSummary,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let summaries = ctx
            .app
            .list_episode_media_size_summaries(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        let mut summaries = by_id(summaries, |summary| {
            (summary.title_id.clone(), summary.episode_id.clone())
        });
        summaries.retain(|key, _| keys.contains(key));
        Ok(summaries)
    }
);

loader!(
    QualitySummaryLoader,
    String,
    TitleQualitySummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_title_quality_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

loader!(
    EffectiveQualitySummaryLoader,
    String,
    TitleQualitySummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_title_effective_quality_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

loader!(
    EpisodeProgressSummaryLoader,
    String,
    TitleEpisodeProgressSummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_title_episode_progress_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

// Keyed (title_id, collection_id): the batch app method takes title ids while
// the summaries come back keyed by collection id.
loader!(
    CollectionEpisodeProgressLoader,
    (String, String),
    CollectionEpisodeProgressSummary,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let summaries = ctx
            .app
            .list_collection_episode_progress_summaries(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        let by_collection: HashMap<String, CollectionEpisodeProgressSummary> = summaries
            .into_iter()
            .map(|summary| (summary.collection_id.clone(), summary))
            .collect();
        Ok(keys
            .iter()
            .filter_map(|key| {
                by_collection
                    .get(&key.1)
                    .map(|summary| (key.clone(), summary.clone()))
            })
            .collect())
    }
);

loader!(
    SeriesMovieLinksForTitleLoader,
    String,
    Vec<SeriesMovieLink>,
    |ctx, keys| {
        ctx.app
            .list_series_movie_links_for_titles(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    WantedItemLoader,
    String,
    AcquisitionScopeState,
    |ctx, keys| {
        let items = ctx
            .app
            .get_wanted_items_by_ids(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(items, |item| item.id.clone()))
    }
);

loader!(
    WantedItemForManagementLoader,
    String,
    AcquisitionScopeState,
    |ctx, keys| {
        let items = ctx
            .app
            .get_wanted_items_by_ids_for_management(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(items, |item| item.id.clone()))
    }
);

// Keyed (title_id, episode_id): resolves the episode-scoped acquisition state.
loader!(
    TitleWantedItemLoader,
    (String, String),
    AcquisitionScopeState,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let states = ctx
            .app
            .get_title_wanted_items_for_titles(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        Ok(states
            .into_iter()
            .filter_map(|state| {
                state
                    .episode_id
                    .clone()
                    .map(|episode_id| ((state.title_id.clone(), episode_id), state))
            })
            .collect())
    }
);

// Keyed (title_id, episode_id): compact primary-file availability for collapsed
// episode rows. This deliberately does not hydrate TitleMediaFile values.
loader!(
    EpisodeMediaAvailabilityLoader,
    (String, String),
    EpisodeMediaAvailability,
    |ctx, keys| {
        let title_ids = dedup_first(keys);
        let availability = ctx
            .app
            .list_episode_media_availability(&ctx.actor, &title_ids)
            .await
            .map_err(to_gql_error)?;
        Ok(availability
            .into_iter()
            .map(|summary| {
                (
                    (summary.title_id.clone(), summary.episode_id.clone()),
                    summary,
                )
            })
            .collect())
    }
);

// Keyed (title_id, episode_id): one scoped-files read for the whole batch.
loader!(
    EpisodeMediaFilesLoader,
    (String, String),
    Vec<TitleMediaFile>,
    |ctx, keys| {
        let mut requests: Vec<(String, Vec<String>)> = Vec::new();
        let mut index: HashMap<&str, usize> = HashMap::new();
        for (title_id, episode_id) in keys {
            let slot = *index.entry(title_id.as_str()).or_insert_with(|| {
                requests.push((title_id.clone(), Vec::new()));
                requests.len() - 1
            });
            requests[slot].1.push(episode_id.clone());
        }
        ctx.app
            .list_episode_media_files_for_titles(&ctx.actor, &requests)
            .await
            .map_err(to_gql_error)
    }
);

loader!(RatingsLoader, String, TitleRatingSummary, |ctx, keys| {
    let ratings = ctx
        .app
        .list_title_ratings(&ctx.actor, keys)
        .await
        .map_err(to_gql_error)?;
    Ok(ratings.into_iter().collect())
});

loader!(
    ContentRatingsLoader,
    String,
    Vec<scryer_application::ContentRating>,
    |ctx, keys| {
        let ratings = ctx
            .app
            .list_title_content_ratings(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(ratings.into_iter().collect())
    }
);

loader!(
    ListMembershipsForTitleLoader,
    String,
    Vec<scryer_application::lists::TitleListMembership>,
    |ctx, keys| {
        ctx.app
            .public_list_memberships_for_titles(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

loader!(
    MovieMediaSummaryLoader,
    String,
    TitleMovieMediaSummary,
    |ctx, keys| {
        let summaries = ctx
            .app
            .list_title_movie_media_summaries(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?;
        Ok(by_id(summaries, |s| s.title_id.clone()))
    }
);

// One read for every library a query lists. The libraries were already
// resolved for the actor by the field that listed them.
loader!(LibraryFullHashBackfillLoader, String, bool, |ctx, keys| {
    ctx.app
        .library_full_hash_backfill_enabled(keys)
        .await
        .map_err(to_gql_error)
});

// One external-account read for every user a query lists. The field that
// listed the users already decided the actor may see them.
loader!(
    LinkedMediaServersLoader,
    String,
    Vec<scryer_domain::ExternalAccountProvider>,
    |ctx, keys| {
        ctx.app
            .users_linked_media_servers(keys)
            .await
            .map_err(to_gql_error)
    }
);

// One read of the permissions stored on every user a query lists. The field
// that listed the users already decided the actor may see them.
loader!(
    UserOwnAuthorizationLoader,
    String,
    scryer_domain::PermissionSet,
    |ctx, keys| {
        Ok(ctx
            .app
            .user_permission_sets(keys)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|(user_id, sets)| (user_id, sets.own))
            .collect())
    }
);

// One membership read for every user a query lists. The field that listed
// the users already decided the actor may see them.
loader!(
    UserGroupMembershipsLoader,
    String,
    Vec<scryer_application::UserGroupMembership>,
    |ctx, keys| {
        ctx.app
            .permission_group_memberships_for_users(keys)
            .await
            .map_err(to_gql_error)
    }
);

// One read of every group the listed users' memberships name. The field
// that listed the users already decided the actor may see them.
loader!(
    PermissionGroupLoader,
    String,
    scryer_domain::PermissionGroup,
    |ctx, keys| {
        Ok(by_id(
            ctx.app
                .permission_groups_by_ids(keys)
                .await
                .map_err(to_gql_error)?,
            |group| group.id.clone(),
        ))
    }
);

// Keyed by queue item: one import listing covers every row of the queue.
loader!(
    HeldSourcesOfferLoader,
    scryer_application::ClientJobLocator,
    scryer_application::HeldSourcesReleaseOffer,
    |ctx, keys| {
        ctx.app
            .held_sources_release_offers(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)
    }
);

// One read of the quality profiles of every title a request names, shared by
// the titles, their files, wanted items and decisions. Titles the actor cannot
// see are absent.
loader!(
    TitleQualityProfilesLoader,
    String,
    Arc<Vec<scryer_application::TitleQualityProfileView>>,
    |ctx, keys| {
        Ok(ctx
            .app
            .title_quality_profiles(&ctx.actor, keys)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|(title_id, profiles)| (title_id, Arc::new(profiles)))
            .collect())
    }
);

loader!(
    TranscodeWorkerScheduleLoader,
    String,
    scryer_application::transcoding::worker_schedule::WorkerScheduleState,
    |ctx, keys| {
        let schedules = ctx
            .app
            .transcode_worker_schedules()
            .await
            .map_err(to_gql_error)?;
        Ok(keys
            .iter()
            .map(|worker_id| (worker_id.clone(), schedules.of(worker_id)))
            .collect())
    }
);

/// Everything a request needs to resolve relationships with batched reads.
///
/// Build once per HTTP request; never store beyond it.
pub struct RequestLoaders {
    pub title: DataLoader<TitleLoader>,
    pub title_for_management: DataLoader<TitleForManagementLoader>,
    pub library: DataLoader<LibraryLoader>,
    pub request_quality_profile_settings: DataLoader<RequestQualityProfileSettingsLoader>,
    pub default_monitor_type: DataLoader<DefaultMonitorTypeLoader>,
    pub title_quality_profile_id: DataLoader<TitleQualityProfileIdLoader>,
    pub library_audio_language_defaults: DataLoader<LibraryAudioLanguageDefaultsLoader>,
    pub library_full_hash_backfill: DataLoader<LibraryFullHashBackfillLoader>,
    pub collection: DataLoader<CollectionLoader>,
    pub episode: DataLoader<EpisodeLoader>,
    pub episode_playback_links: DataLoader<EpisodePlaybackLinksLoader>,
    pub media_files_for_title: DataLoader<MediaFilesForTitleLoader>,
    pub collections_for_title: DataLoader<CollectionsForTitleLoader>,
    pub episodes_for_collection: DataLoader<EpisodesForCollectionLoader>,
    pub required_audio_override: DataLoader<RequiredAudioOverrideLoader>,
    pub preferred_audio_override: DataLoader<PreferredAudioOverrideLoader>,
    pub title_metadata_language_override: DataLoader<TitleMetadataLanguageOverrideLoader>,
    pub library_metadata_language_override: DataLoader<LibraryMetadataLanguageOverrideLoader>,
    pub library_use_season_folders_override: DataLoader<LibraryUseSeasonFoldersOverrideLoader>,
    pub facet_use_season_folders_override: DataLoader<FacetUseSeasonFoldersOverrideLoader>,
    pub global_metadata_language: DataLoader<GlobalMetadataLanguageLoader>,
    pub primary_collection_summary: DataLoader<PrimaryCollectionSummaryLoader>,
    pub media_size_summary: DataLoader<MediaSizeSummaryLoader>,
    pub collection_media_size_summary: DataLoader<CollectionMediaSizeSummaryLoader>,
    pub collection_poster_url: DataLoader<CollectionPosterUrlLoader>,
    pub episode_media_size_summary: DataLoader<EpisodeMediaSizeSummaryLoader>,
    pub quality_summary: DataLoader<QualitySummaryLoader>,
    pub effective_quality_summary: DataLoader<EffectiveQualitySummaryLoader>,
    pub episode_progress_summary: DataLoader<EpisodeProgressSummaryLoader>,
    pub collection_episode_progress: DataLoader<CollectionEpisodeProgressLoader>,
    pub ratings: DataLoader<RatingsLoader>,
    pub content_ratings: DataLoader<ContentRatingsLoader>,
    pub movie_media_summary: DataLoader<MovieMediaSummaryLoader>,
    pub list_memberships_for_title: DataLoader<ListMembershipsForTitleLoader>,
    pub series_movie_links_for_title: DataLoader<SeriesMovieLinksForTitleLoader>,
    pub wanted_item: DataLoader<WantedItemLoader>,
    pub wanted_item_for_management: DataLoader<WantedItemForManagementLoader>,
    pub title_wanted_item: DataLoader<TitleWantedItemLoader>,
    pub episode_media_availability: DataLoader<EpisodeMediaAvailabilityLoader>,
    pub episode_media_files: DataLoader<EpisodeMediaFilesLoader>,
    pub held_sources_offer: DataLoader<HeldSourcesOfferLoader>,
    pub linked_media_servers: DataLoader<LinkedMediaServersLoader>,
    pub user_own_authorization: DataLoader<UserOwnAuthorizationLoader>,
    pub user_group_memberships: DataLoader<UserGroupMembershipsLoader>,
    pub permission_groups: DataLoader<PermissionGroupLoader>,
    pub title_quality_profiles: DataLoader<TitleQualityProfilesLoader>,
    pub transcode_worker_schedule: DataLoader<TranscodeWorkerScheduleLoader>,
}

impl RequestLoaders {
    pub fn new(app: AppUseCase, actor: User) -> Arc<Self> {
        let ctx = Arc::new(LoaderCtx {
            app,
            actor,
            request_default_libraries: tokio::sync::OnceCell::new(),
        });
        macro_rules! dl {
            ($loader:ident) => {
                DataLoader::new(
                    $loader(ctx.clone()),
                    TokioSpawner::current(),
                    TokioTimer::default(),
                )
            };
        }
        Arc::new(Self {
            title: dl!(TitleLoader),
            title_for_management: dl!(TitleForManagementLoader),
            library: dl!(LibraryLoader),
            request_quality_profile_settings: dl!(RequestQualityProfileSettingsLoader),
            default_monitor_type: dl!(DefaultMonitorTypeLoader),
            title_quality_profile_id: dl!(TitleQualityProfileIdLoader),
            library_audio_language_defaults: dl!(LibraryAudioLanguageDefaultsLoader),
            library_full_hash_backfill: dl!(LibraryFullHashBackfillLoader),
            collection: dl!(CollectionLoader),
            episode: dl!(EpisodeLoader),
            episode_playback_links: dl!(EpisodePlaybackLinksLoader),
            media_files_for_title: dl!(MediaFilesForTitleLoader),
            collections_for_title: dl!(CollectionsForTitleLoader),
            episodes_for_collection: dl!(EpisodesForCollectionLoader),
            required_audio_override: dl!(RequiredAudioOverrideLoader),
            preferred_audio_override: dl!(PreferredAudioOverrideLoader),
            title_metadata_language_override: dl!(TitleMetadataLanguageOverrideLoader),
            library_metadata_language_override: dl!(LibraryMetadataLanguageOverrideLoader),
            library_use_season_folders_override: dl!(LibraryUseSeasonFoldersOverrideLoader),
            facet_use_season_folders_override: dl!(FacetUseSeasonFoldersOverrideLoader),
            global_metadata_language: dl!(GlobalMetadataLanguageLoader),
            primary_collection_summary: dl!(PrimaryCollectionSummaryLoader),
            media_size_summary: dl!(MediaSizeSummaryLoader),
            collection_media_size_summary: dl!(CollectionMediaSizeSummaryLoader),
            collection_poster_url: dl!(CollectionPosterUrlLoader),
            episode_media_size_summary: dl!(EpisodeMediaSizeSummaryLoader),
            quality_summary: dl!(QualitySummaryLoader),
            effective_quality_summary: dl!(EffectiveQualitySummaryLoader),
            episode_progress_summary: dl!(EpisodeProgressSummaryLoader),
            collection_episode_progress: dl!(CollectionEpisodeProgressLoader),
            ratings: dl!(RatingsLoader),
            content_ratings: dl!(ContentRatingsLoader),
            movie_media_summary: dl!(MovieMediaSummaryLoader),
            list_memberships_for_title: dl!(ListMembershipsForTitleLoader),
            series_movie_links_for_title: dl!(SeriesMovieLinksForTitleLoader),
            wanted_item: dl!(WantedItemLoader),
            wanted_item_for_management: dl!(WantedItemForManagementLoader),
            title_wanted_item: dl!(TitleWantedItemLoader),
            episode_media_availability: dl!(EpisodeMediaAvailabilityLoader),
            episode_media_files: dl!(EpisodeMediaFilesLoader),
            held_sources_offer: dl!(HeldSourcesOfferLoader),
            linked_media_servers: dl!(LinkedMediaServersLoader),
            user_own_authorization: dl!(UserOwnAuthorizationLoader),
            user_group_memberships: dl!(UserGroupMembershipsLoader),
            permission_groups: dl!(PermissionGroupLoader),
            title_quality_profiles: dl!(TitleQualityProfilesLoader),
            transcode_worker_schedule: dl!(TranscodeWorkerScheduleLoader),
        })
    }
}

/// Fetch the request's loaders, if this execution path injected them.
///
/// `None` on the WebSocket/subscription path (and any other path that does
/// not inject loaders) — callers must fall back to direct application calls.
pub fn loaders_from_ctx<'a>(
    ctx: &'a graphql_turbo::Context<'_>,
) -> Option<&'a Arc<RequestLoaders>> {
    ctx.data_opt::<Arc<RequestLoaders>>()
}
