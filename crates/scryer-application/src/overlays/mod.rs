//! Poster overlays: quality badges rendered over title posters from local
//! probe data. The template contract lives with the renderer, in
//! `scryer-infrastructure-library` (`media::overlays::template`).

mod collection_order;
mod collections;
mod dated;
mod disk_estimate;
mod episode_masters;
mod facts;
mod fields;
mod item_artwork;
mod item_badges;
mod pass_memo;
mod plex;
mod ports;
mod push;
mod push_format;
pub mod reasons;
mod record_writes;
mod runtime;
mod service;
mod silo;
#[cfg(all(test, unit_test_group = "6"))]
mod tests;

pub use collection_order::{
    MAX_LISTS_PER_PROVIDER, PROVIDER_SLOTS, sort_number, sort_title as collection_sort_title,
};
pub use collections::{
    LogoChoice, MAX_COLLECTION_LOGO_BYTES, MAX_COLLECTION_POSTER_TEXT, PlexCollectionCounts,
    PlexCollectionListStatus, PlexCollectionSource, parse_poster_colour, provider_poster_colour,
    provider_poster_logo,
};
pub use dated::{Countdown, Countdowns};
pub use disk_estimate::{
    EPISODE_OVERLAY_BYTES_PER_EPISODE, OverlayDiskEstimate, OverlayDiskEstimateParts,
    OverlayDiskUsage, POSTER_OVERLAY_BYTES_PER_TITLE,
};
pub use episode_masters::{
    EPISODE_MASTER_MAX_HEIGHT, EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_SMALL_WIDTH,
    EpisodeMasterCandidate, EpisodeMasterCleanup, EpisodeMasterContext, EpisodeMasterCountParts,
    EpisodeMasterDueRetry, EpisodeMasterFetch, EpisodeMasterFileRef, EpisodeMasterFiles,
    EpisodeMasterImage, EpisodeMasterLibraryCounts, EpisodeMasterListing, EpisodeMasterMade,
    EpisodeMasterOutcome, EpisodeMasterPassCounts, EpisodeMasterRemoval, EpisodeMasterRequest,
    EpisodeMasterScope, EpisodeMasterServed, EpisodeMasterState, EpisodeMasterSweep,
    EpisodeMasterVariant, EpisodeOverlayCandidate, EpisodeOverlayRender, episode_still_fetch_url,
    still_arrived,
};
pub use facts::{
    LaterGroup, MAX_CERTIFICATION_CHARS, OverlayAspectRatio, OverlayFrameRate, OverlayName,
    OverlayRatingCountry, OverlayStreamingOriginal, OverlayTitleFacts, overlay_code,
};
pub use fields::{
    CHANNEL_LAYOUTS, EDITION_LABEL_SEPARATOR, EDITION_TOKEN_SEPARATOR, FIRST_RELEASE_FIELDS,
    LIST_TOKEN_SEPARATOR, MAX_COUNTDOWN_DAYS, MAX_SAMPLE_EDITION_CHARS, MAX_SAMPLE_GENRE_CHARS,
    OverlayAudio, OverlayCountdown, OverlayFields, OverlayGenre, OverlayHdr, OverlayMediaFacts,
    OverlayRatingSource, OverlayResolution, OverlaySampleValues, OverlaySeriesStatus,
    OverlaySource, OverlayVideoCodec, RENDERER_REVISION, TEMPLATE_FIELDS, TEMPLATE_SPEC_VERSION,
    change_key_countdown, condition_value_set, condition_values, countdown_stamp,
    countdown_version, edition_from_file_name, edition_token, genre_token, input_hash,
    is_possible_condition_value, output_digest, output_digest_of_pixels, push_change_key,
    pushed_bytes_digest, source_digest, template_digest, template_version,
};
pub use item_artwork::{
    ItemArtwork, ItemArtworkKind, ItemArtworkRead, ItemArtworkState, ItemArtworkUpload,
    ItemBadgeCounts, PlexPosterUpload, SeenImage,
};
pub use item_badges::{
    ItemBadgeDate, ItemBadgePassCounts, ItemBadgePlan, ItemBadgeSource, ItemBadgeTarget, ItemBadges,
};
pub use plex::maintenance_remaining;
pub use ports::{
    CollectionPosterRequest, DEFAULT_COUNTDOWN_STYLE, DEFAULT_EPISODE_TEMPLATE_ID,
    DEFAULT_OVERLAY_RECONCILE_INTERVAL_SECONDS, DEFAULT_POSTER_TEMPLATE_ID, EpisodePreviewMaster,
    ItemBadgeCountdown, ItemBadgeRenderRequest, ItemBadgeTemplate,
    MIN_OVERLAY_RECONCILE_INTERVAL_SECONDS, OverlayTemplateShape, PageDeletionDates,
    PlexCollectionList, PlexCollectionMember, PlexCollectionMemberSummary, PlexCollectionRef,
    PlexCollectionTitle, PlexMaintenanceWindow, PlexMovieVersion, PlexPosterItem,
    PosterCountdownStyle, PosterOverlayDeletionDates, PosterOverlayEngine, PosterOverlayInputs,
    PosterOverlayJellyfinClient, PosterOverlayLibraryConfig, PosterOverlayLibraryUpdate,
    PosterOverlayPlexClient, PosterOverlayPreviewPoster, PosterOverlayPreviewRequest,
    PosterOverlayRenderRequest, PosterOverlayRendered, PosterOverlayRepository,
    PosterOverlaySettings, PosterOverlayState, PosterOverlayStatusCounts, PosterOverlayTemplate,
    PosterOverlayThumbnailRequest, PosterOverlayVariant, PosterPushConnection,
    PosterPushConnectionCounts, PosterPushState, PushComposeRequest, PushComposeSource, PushPixels,
    StoredOriginal, StoredTemplateDrawing, poster_source_identity, poster_source_identity_is_of,
};
pub use push::PosterPushCounts;
pub use push_format::{
    LANDSCAPE_PUSH_BOUNDS, MAX_PUSH_BYTES, MAX_PUSH_SIZE_STEPS, PORTRAIT_PUSH_BOUNDS,
    PUSH_SIZE_STEP_PERCENT, PushImageFormat, PushServer, PushShape, fit_within, image_content_type,
};
#[cfg(test)]
pub(crate) use runtime::{PassFailure, end_pass_run, follow_pass, start_pass_run};
pub use runtime::{drain_overlay_events, start_poster_overlay_worker};
pub(crate) use service::earliest_title_dates;
pub use service::{
    AppPosterOverlayServices, OverlayPass, OverviewTemplates, PosterOverlayImage,
    PosterOverlayImageRead, PosterOverlayOverview, PosterOverlayOverviewParts,
    PosterOverlayPassProgress, PosterOverlayPassSummary, PosterOverlayPreview,
    PosterOverlayPreviewChoice, PosterOverlayTemplateThumbnail, PosterPushTarget,
    episode_overlays_offered, master_episode_for_proxy_source, overlay_title_for_proxy_source,
};
pub use silo::{silo_content_id_from_item_id, silo_content_ids, silo_season_content_id};
