use super::{Date, ExternalIdPayload, MediaServerPlaybackLinkPayload};
use async_graphql::{Enum, ID, InputObject, SimpleObject};

// ── Metadata Gateway (proxied from SMG) ────────────────────────────────────

#[derive(InputObject, Clone)]
/// Metadata gateway movie lookup by one supported identity and language.
pub struct MetadataMovieInput {
    /// TVDB movie ID, when known.
    pub tvdb_id: Option<String>,
    /// SMG canonical movie title ID, when known.
    pub smg_id: Option<i64>,
    /// TMDB movie ID, when known.
    pub tmdb_id: Option<i64>,
    /// IMDb movie ID, when known.
    pub imdb_id: Option<String>,
    /// Optional metadata language code.
    pub language: Option<String>,
}

#[derive(InputObject, Clone)]
/// Metadata gateway series lookup by any known identity and language.
///
/// Identities are tried in order: SMG title ID, then TVDB, then TMDB/IMDb.
/// At least one must be supplied.
pub struct MetadataSeriesInput {
    /// TVDB series ID, when known.
    pub tvdb_id: Option<String>,
    /// SMG canonical series title ID, when known.
    pub smg_id: Option<i64>,
    /// TMDB series ID, when known.
    pub tmdb_id: Option<i64>,
    /// IMDb series ID, when known.
    pub imdb_id: Option<String>,
    /// Whether episode metadata should be included; omitted uses the service default.
    pub include_episodes: Option<bool>,
    /// Optional metadata language code.
    pub language: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Search result from the metadata gateway with nullable provider metadata.
pub struct MetadataSearchItemPayload {
    /// TVDB provider ID.
    pub tvdb_id: String,
    /// SMG canonical title ID, or null for legacy-only results.
    pub smg_id: Option<i64>,
    /// TMDB provider ID, or null when unavailable.
    pub tmdb_id: Option<i64>,
    /// Primary metadata-provider source, or null for legacy-only results.
    pub primary_source: Option<String>,
    /// Every external identity supplied by the metadata provider.
    pub external_ids: Vec<ExternalIdPayload>,
    /// Metadata title.
    pub name: String,
    /// IMDb ID, or null when unavailable.
    pub imdb_id: Option<String>,
    /// Provider slug, or null when unavailable.
    pub slug: Option<String>,
    #[graphql(name = "type")]
    /// Provider content-type hint, or null when unavailable.
    pub type_hint: Option<String>,
    /// Release year, or null when unavailable.
    pub year: Option<i32>,
    /// Provider status, or null when unavailable.
    pub status: Option<String>,
    /// Overview text, or null when unavailable.
    pub overview: Option<String>,
    /// Popularity score, or null when unavailable.
    pub popularity: Option<f64>,
    /// Poster URL, or null when unavailable.
    pub poster_url: Option<String>,
    /// Metadata language, or null when unavailable.
    pub language: Option<String>,
    /// Runtime in minutes, or null when unavailable.
    pub runtime_minutes: Option<i32>,
    /// Normalized sort title, or null when unavailable.
    pub sort_title: Option<String>,
    /// Id of the title that already carries this identity in the pending
    /// import's library and facet, or null. Only the pending-import title
    /// search populates it; every other metadata-search surface returns null.
    pub existing_title_id: Option<ID>,
    /// Ids of the libraries of this result's facet that already hold a title
    /// with one of its external ids, limited to libraries the caller may
    /// view, request into or manage titles in. Carries no title id. Computed
    /// only by `searchMetadata` and `searchMetadataMulti`, and only when
    /// selected; every other metadata-search surface returns an empty list.
    pub present_in_library_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// Metadata search results grouped by content facet.
pub struct MetadataSearchMultiPayload {
    /// Movie results; empty when no movies matched.
    pub movies: Vec<MetadataSearchItemPayload>,
    /// Series results; empty when no series matched.
    pub series: Vec<MetadataSearchItemPayload>,
    /// Anime results; empty when no anime matched.
    pub anime: Vec<MetadataSearchItemPayload>,
}

#[derive(SimpleObject, Clone)]
/// One cast or crew credit of a title, as the metadata gateway last gave it.
pub struct TitleCreditPayload {
    /// Credit kind exactly as the metadata provider spelled it, e.g. `actor`,
    /// `voice_actor`, `director`, `writer`, `creator`, `composer`. Kept as a
    /// string so a new provider kind reaches clients without a schema break.
    pub kind: String,
    /// Person's display name in the hydration language.
    pub person_name: String,
    /// Person's name in their original language, or empty when the provider has none.
    pub person_original_name: String,
    /// Proxied portrait for this person, or null when the provider has no image.
    pub person_image_url: Option<String>,
    /// Character played, or empty for crew credits.
    pub character: String,
    /// Language tag this credit was hydrated in, or empty when the provider has none.
    pub language: String,
    /// Provider billing rank; lower sorts closer to top billing.
    pub billing_order: i32,
    /// Episodes this person appears in, or null for titles the provider does not count.
    pub episode_count: Option<i32>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// The video site a trailer is hosted on.
pub enum TitleTrailerSiteValue {
    /// YouTube; `key` is the video id.
    Youtube,
    /// Vimeo; `key` is the video id.
    Vimeo,
    /// Dailymotion; `key` is the video id.
    Dailymotion,
    /// Hosted elsewhere; `key` is empty and only `url` is usable.
    Other,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Whether a video is a full trailer or a teaser.
pub enum TitleTrailerKindValue {
    /// A full trailer.
    Trailer,
    /// A teaser.
    Teaser,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How a service offers a title.
pub enum TitleWatchAccessValue {
    /// Included in a subscription to the service.
    Stream,
    /// Available to rent.
    Rent,
    /// Available to buy.
    Buy,
}

#[derive(SimpleObject, Clone)]
/// One service offering a title in the instance's discovery country.
pub struct TitleWatchProviderPayload {
    /// The service's id at the gateway's source for it; stable per service.
    pub provider_id: i32,
    /// The service's name.
    pub name: String,
    /// How the service offers the title.
    pub access: TitleWatchAccessValue,
}

#[derive(SimpleObject, Clone)]
/// One trailer or teaser of a title.
pub struct TitleTrailerPayload {
    /// The site hosting the video.
    pub site: TitleTrailerSiteValue,
    /// The video id on `site`; empty when the site is `OTHER`.
    pub key: String,
    /// Link to the video on its site.
    pub url: String,
    /// ISO 639-1 language code, or null when the provider does not state one.
    pub language: Option<String>,
    /// The provider's name for the video, or null when it gives none.
    pub name: Option<String>,
    /// Trailer or teaser, or null when the provider does not say.
    pub kind: Option<TitleTrailerKindValue>,
    /// Whether the provider marks the video official, or null when it does not say.
    pub official: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// Full metadata gateway movie record.
pub struct MetadataMoviePayload {
    /// TVDB movie ID.
    pub tvdb_id: String,
    /// SMG canonical movie title ID, or null when unavailable.
    pub smg_id: Option<i64>,
    /// TMDB movie ID, or null when unavailable.
    pub tmdb_id: Option<i64>,
    /// Movie title.
    pub name: String,
    /// Provider slug.
    pub slug: String,
    /// Release year, or null when unavailable.
    pub year: Option<i32>,
    /// Provider status.
    pub status: String,
    /// Overview text.
    pub overview: String,
    /// Metadata-provider URL for the poster image.
    pub poster_url: String,
    /// Metadata language code.
    pub language: String,
    /// Runtime in minutes.
    pub runtime_minutes: i32,
    /// Normalized sort title.
    pub sort_title: String,
    /// IMDb title identifier.
    pub imdb_id: String,
    /// Studio name.
    pub studio: String,
    /// TMDB release date, or null when unavailable.
    pub tmdb_release_date: Option<Date>,
    /// Host address of the backdrop image, or null when the title has none.
    pub background_url: Option<String>,
    /// Ratings from external sources; empty when none are known.
    pub external_ratings: Vec<super::DiscoveryExternalRatingPayload>,
    /// Genre and theme names; empty when none are known.
    pub genres_and_themes: Vec<String>,
    /// Cast and crew in the gateway's order. Filled only when selected; empty
    /// when the gateway has none.
    pub credits: Vec<TitleCreditPayload>,
    /// Trailers and teasers in the gateway's order. Fetched only when
    /// selected; empty when the gateway has none.
    pub trailers: Vec<TitleTrailerPayload>,
    /// Services offering the title in the instance's discovery country:
    /// streaming first, then rental, then purchase. Fetched only when
    /// selected; empty when the gateway lists none.
    pub watch_providers: Vec<TitleWatchProviderPayload>,
}

#[derive(SimpleObject, Clone)]
/// Full metadata gateway series record with seasons and optional episodes.
pub struct MetadataSeriesPayload {
    /// TVDB series ID, or an empty string for a series TVDB does not have.
    pub tvdb_id: String,
    /// SMG canonical series title ID, or null when unavailable.
    pub smg_id: Option<i64>,
    /// TMDB series ID, or null when unavailable.
    pub tmdb_id: Option<i64>,
    /// Series title.
    pub name: String,
    /// Normalized sort name.
    pub sort_name: String,
    /// Provider slug.
    pub slug: String,
    /// First release year, or null when unavailable.
    pub year: Option<i32>,
    /// Provider status.
    pub status: String,
    /// First-air date, or null when the provider has none.
    pub first_aired: Option<Date>,
    /// Overview text.
    pub overview: String,
    /// Network name.
    pub network: String,
    /// Runtime in minutes.
    pub runtime_minutes: i32,
    /// Metadata-provider URL for the poster image.
    pub poster_url: String,
    /// Country code.
    pub country: String,
    /// Alternate titles.
    pub aliases: Vec<String>,
    /// Season metadata.
    pub seasons: Vec<MetadataSeasonPayload>,
    /// Episode metadata; empty when not requested or unavailable.
    pub episodes: Vec<MetadataEpisodePayload>,
    /// Companion movies reported for an anime series; empty for other series.
    pub anime_movies: Vec<MetadataAnimeMoviePayload>,
    /// Host address of the backdrop image, or null when the title has none.
    pub background_url: Option<String>,
    /// Ratings from external sources; empty when none are known.
    pub external_ratings: Vec<super::DiscoveryExternalRatingPayload>,
    /// Genre and theme names; empty when none are known.
    pub genres_and_themes: Vec<String>,
    /// Cast and crew in the gateway's order. Filled only when selected; empty
    /// when the gateway has none.
    pub credits: Vec<TitleCreditPayload>,
    /// Trailers and teasers in the gateway's order. Fetched only when
    /// selected; empty when the gateway has none.
    pub trailers: Vec<TitleTrailerPayload>,
    /// Services offering the title in the instance's discovery country:
    /// streaming first, then rental, then purchase. Fetched only when
    /// selected; empty when the gateway lists none.
    pub watch_providers: Vec<TitleWatchProviderPayload>,
}

#[derive(SimpleObject, Clone)]
/// Metadata gateway companion-movie record for an anime series.
pub struct MetadataAnimeMoviePayload {
    /// Movie name.
    pub name: String,
    /// Release year, or null when unavailable.
    pub year: Option<i32>,
    /// How confidently the provider associates the movie with the series.
    pub association_confidence: String,
    /// Whether the movie is canon to the series.
    pub continuity_status: String,
    /// Where the movie sits relative to the series seasons.
    pub placement: String,
    /// Provider identifiers for the movie.
    pub external_ids: Vec<ExternalIdPayload>,
}

#[derive(SimpleObject, Clone)]
/// Metadata gateway season record.
pub struct MetadataSeasonPayload {
    /// TVDB season ID, or an empty string when the season has none (a
    /// series TVDB does not have).
    pub tvdb_id: String,
    /// TMDB season ID, when the metadata provider knows one.
    pub tmdb_id: Option<i64>,
    /// Numeric season number assigned by the metadata provider.
    pub number: i32,
    /// Season label.
    pub label: String,
    /// Episode classification.
    pub episode_type: String,
}

#[derive(SimpleObject, Clone)]
/// Metadata gateway episode record.
pub struct MetadataEpisodePayload {
    /// TVDB episode ID, or an empty string when the episode has none.
    pub tvdb_id: String,
    /// TMDB episode ID, or null when unavailable.
    pub tmdb_id: Option<i64>,
    /// Episode number within the season.
    pub episode_number: i32,
    /// Numeric season containing this episode.
    pub season_number: i32,
    /// Episode title.
    pub name: String,
    /// Original air date, or null when the episode is undated.
    pub aired: Option<Date>,
    /// Runtime in minutes.
    pub runtime_minutes: i32,
    /// Whether the episode is marked filler.
    pub is_filler: bool,
    /// Episode image URL.
    pub image_url: String,
}

#[derive(SimpleObject, Clone)]
/// Availability summary for an episode's primary media.
pub struct EpisodeMediaAvailabilityPayload {
    /// Current availability or scan state.
    pub state: EpisodeMediaAvailabilityStateValue,
    /// Quality label of the primary file, or null before a file is available.
    pub primary_quality_label: Option<String>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// States used to describe an episode's media availability.
pub enum EpisodeMediaAvailabilityStateValue {
    /// A playable primary media file is available.
    Available,
    /// A library scan has not yet completed for the episode.
    PendingScan,
    /// The latest media scan failed.
    ScanFailed,
    /// A saved disc selection or episode mapping requires review.
    ReviewRequired,
    /// No media file currently satisfies the episode requirements.
    Missing,
    /// The episode is not monitored and is excluded from acquisition.
    Unmonitored,
}

#[derive(SimpleObject, Clone)]
/// Calendar episode with title, library, monitoring, and air-date context.
pub struct CalendarEpisodePayload {
    /// Episode ID.
    pub id: ID,
    /// Parent title ID.
    pub title_id: ID,
    /// ID of the library containing the parent title.
    pub library_id: ID,
    /// Library name, or null when unavailable.
    pub library_name: Option<String>,
    /// Library slug, or null when unavailable.
    pub library_slug: Option<String>,
    /// Display name of the parent title.
    pub title_name: String,
    /// Title slug, or null when unavailable.
    pub title_slug: Option<String>,
    /// Title facet string.
    pub title_facet: String,
    /// Season number text, or null when unavailable.
    pub season_number: Option<String>,
    /// Episode number text, or null when unavailable.
    pub episode_number: Option<String>,
    /// Episode title, or null when unavailable.
    pub episode_title: Option<String>,
    /// Movie or episode overview, or null when unavailable.
    pub overview: Option<String>,
    /// Proxied movie poster or episode-still URL.
    pub image_url: Option<String>,
    /// Proxied background of an episode's parent title, shown when the episode
    /// has no still of its own. Null for a movie or a title without one.
    pub title_background_url: Option<String>,
    /// Episode air date or movie eligibility date, or null when unavailable.
    pub air_date: Option<Date>,
    /// Whether the movie eligibility date uses an estimated release date.
    pub air_date_estimated: bool,
    /// Whether both the episode and its parent title are monitored.
    pub monitored: bool,
    /// Compact availability derived from the episode's primary media file.
    pub media_availability: EpisodeMediaAvailabilityPayload,
    /// Provider-native playback links available to the current user.
    pub playback_links: Vec<MediaServerPlaybackLinkPayload>,
}
