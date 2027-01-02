use async_trait::async_trait;
use chrono::{DateTime, Utc};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use scryer_domain::{MediaFacet, UnreadableFacet};

use super::collections::LogoChoice;
use super::episode_masters::{
    EpisodeMasterCandidate, EpisodeMasterDueRetry, EpisodeMasterFetch, EpisodeMasterLibraryCounts,
    EpisodeMasterServed, EpisodeOverlayCandidate, EpisodeOverlayRender,
};
use super::fields::{OverlayCountdown, OverlayFields, OverlayMediaFacts};
use super::item_artwork::{
    ItemArtworkKind, ItemArtworkRead, ItemArtworkState, ItemArtworkUpload, ItemBadgeCounts,
    PlexPosterUpload,
};
use super::push_format::{PushImageFormat, PushShape};
use crate::AppResult;

pub const DEFAULT_OVERLAY_RECONCILE_INTERVAL_SECONDS: u64 = 6 * 60 * 60;
pub const MIN_OVERLAY_RECONCILE_INTERVAL_SECONDS: u64 = 15 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterOverlaySettings {
    pub reconcile_interval_seconds: u64,
    /// Titles, seasons and episodes a lifecycle rule is about to delete show
    /// when it will. Off by default.
    pub show_deletion_dates: bool,
}

impl Default for PosterOverlaySettings {
    fn default() -> Self {
        Self {
            reconcile_interval_seconds: DEFAULT_OVERLAY_RECONCILE_INTERVAL_SECONDS,
            show_deletion_dates: false,
        }
    }
}

/// The built-in "leaving in N days" countdowns an administrator can pick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PosterCountdownStyle {
    /// A ribbon across the top-right corner.
    CornerRibbon,
    /// A ribbon across the top-left corner.
    CornerRibbonLeft,
    /// A flag flush to the right edge, below the top badges. The default.
    #[default]
    Flag,
    /// A bookmark hanging from the top edge, on the right.
    Bookmark,
    /// A rounded badge, top right, below the top badges.
    Badge,
}

impl PosterCountdownStyle {
    /// Every style, in the order the picker lists them.
    pub const ALL: [Self; 5] = [
        Self::CornerRibbon,
        Self::CornerRibbonLeft,
        Self::Flag,
        Self::Bookmark,
        Self::Badge,
    ];

    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CornerRibbon => "corner_ribbon",
            Self::CornerRibbonLeft => "corner_ribbon_left",
            Self::Flag => "flag",
            Self::Bookmark => "bookmark",
            Self::Badge => "badge",
        }
    }

    /// The style a stored value names; `None` for one this build does not
    /// know.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.as_str() == value)
    }
}

/// Whether rendered posters are pushed to one media-server connection. A
/// connection without a stored switch is off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterPushConnection {
    pub connection_id: String,
    pub enabled: bool,
    /// The format the server last took a poster in; pushes start from it.
    pub format: Option<PushImageFormat>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterOverlayLibraryConfig {
    pub library_id: String,
    pub library_name: String,
    /// What the library holds. Overlays of a library whose facet cannot be
    /// read are left as they are: nothing is drawn or pushed for it, and
    /// nothing it has is taken away until someone switches it off.
    pub facet: Result<MediaFacet, UnreadableFacet>,
    pub enabled: bool,
    /// Every episode with a file carries an overlay of its own. Only series
    /// and anime libraries take it.
    pub episodes_enabled: bool,
    /// `None` selects the default poster template.
    pub template_id: Option<String>,
    /// The episode template drawn on the library's episode images; `None`
    /// selects the default episode template.
    pub episode_template_id: Option<String>,
}

/// What a library's overlay settings become, written at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PosterOverlayLibraryUpdate<'a> {
    pub library_id: &'a str,
    pub enabled: bool,
    pub episodes_enabled: bool,
    /// `None` selects the default poster template.
    pub template_id: Option<&'a str>,
    /// `None` keeps the library's episode template; `Some(None)` selects
    /// the default episode template.
    pub episode_template_id: Option<Option<&'a str>>,
}

/// What a template is drawn on: a portrait title poster, or a landscape
/// episode image. A template keeps its shape once created.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OverlayTemplateShape {
    #[default]
    Poster,
    Episode,
}

impl OverlayTemplateShape {
    /// The stored value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Poster => "poster",
            Self::Episode => "episode",
        }
    }

    /// The shape of a stored value, or `None` for a value no release writes.
    /// Templates from before episode templates were given `poster` by the
    /// column default.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "poster" => Some(Self::Poster),
            "episode" => Some(Self::Episode),
            _ => None,
        }
    }

    /// The id of this shape's default template: the stored template a
    /// library that chooses none of this shape draws. It always exists once
    /// overlays have started, can be edited, and cannot be deleted.
    pub const fn default_template_id(self) -> &'static str {
        match self {
            Self::Poster => DEFAULT_POSTER_TEMPLATE_ID,
            Self::Episode => DEFAULT_EPISODE_TEMPLATE_ID,
        }
    }

    /// The name this shape's default template is stored with at first.
    pub const fn default_template_name(self) -> &'static str {
        match self {
            Self::Poster => "Default poster template",
            Self::Episode => "Default episode template",
        }
    }

    /// The shape whose default template has the id `id`, if any.
    pub fn of_default_template(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|shape| shape.default_template_id() == id)
    }

    /// Every shape.
    pub const ALL: [Self; 2] = [Self::Poster, Self::Episode];
}

/// The id of the default poster template. See
/// [`OverlayTemplateShape::default_template_id`].
pub const DEFAULT_POSTER_TEMPLATE_ID: &str = "poster-default";
/// The id of the default episode template. See
/// [`OverlayTemplateShape::default_template_id`].
pub const DEFAULT_EPISODE_TEMPLATE_ID: &str = "episode-default";
/// The countdown both default templates ship with: the flag, flush to the
/// right edge below the top badges, on a poster and in its landscape form
/// on an episode title card.
pub const DEFAULT_COUNTDOWN_STYLE: PosterCountdownStyle = PosterCountdownStyle::Flag;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterOverlayTemplate {
    pub id: String,
    pub name: String,
    pub svg: String,
    pub content_hash: String,
    pub shape: OverlayTemplateShape,
    /// The countdown drawn over a dated title, or episode, whose template
    /// shows no lifecycle field itself: in its portrait form on a poster,
    /// its landscape form on an episode image.
    pub countdown_style: PosterCountdownStyle,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PosterOverlayTemplate {
    /// Whether this is its shape's default template.
    pub fn is_default(&self) -> bool {
        self.id == self.shape.default_template_id()
    }
}

/// What a stored template is drawn with: its SVG and its countdown style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredTemplateDrawing {
    pub svg: String,
    pub countdown_style: PosterCountdownStyle,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterOverlayState {
    pub title_id: String,
    pub original_path: Option<String>,
    pub original_hash: Option<String>,
    pub source_identity: Option<String>,
    pub input_hash: Option<String>,
    pub output_hash: Option<String>,
    pub template_version: Option<String>,
    pub fields_json: Option<String>,
    pub rendered_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    /// The title's library has overlays off and a lifecycle rule dates it:
    /// Scryer serves its stored poster, and only the copy pushed to media
    /// servers carries the deletion countdown, until the date goes. The row
    /// keeps the original's identity the pushed copy is drawn from.
    pub countdown_only: bool,
}

/// The form of the poster master a source identity was stored for: AVIF,
/// within the portrait push bounds.
const MASTER_FORM: &str = "master-avif-1";

/// Everything the pipeline reads about one title, in one round trip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PosterOverlayInputs {
    pub title_id: String,
    pub library_id: Option<String>,
    pub overlay_enabled: bool,
    pub template_id: Option<String>,
    /// The episode template of the title's library; `None` draws the
    /// default one. Its countdown is the one the title's episode images
    /// show.
    pub episode_template_id: Option<String>,
    /// The poster Scryer currently presents, from `title_images`.
    pub poster_source_url: Option<String>,
    pub poster_source_etag: Option<String>,
    /// `titles.facet`; series status only applies to series and anime.
    pub facet: Option<MediaFacet>,
    /// The facet of the title, or of its library, is not one this version
    /// can read. The title is left exactly as it is: nothing is drawn or
    /// pushed for it, and nothing it shows is taken away.
    pub facet_unreadable: bool,
    /// `titles.content_status`, as metadata supplied it.
    pub content_status: Option<String>,
    /// The title's stored external ratings.
    pub ratings: Vec<crate::TitleExternalRating>,
    /// The title's genres, primary first.
    pub genres: Vec<super::OverlayGenre>,
    /// Facts about the title, not its files, that templates can show.
    pub title_facts: super::OverlayTitleFacts,
    /// `titles.name`, for finding a movie's versions in Plex.
    pub title_name: Option<String>,
    /// The title's TMDB id, which confirms a Plex item is this title.
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub files: Vec<OverlayMediaFacts>,
    /// The countdown to the date a lifecycle rule will delete the title.
    /// Not read by the repository: a pass fills it from
    /// [`PosterOverlayDeletionDates`] for the whole page at once.
    pub countdown: Option<OverlayCountdown>,
}

impl PosterOverlayInputs {
    /// The badge fields for the title's own poster.
    pub fn fields(&self) -> OverlayFields {
        self.fields_for(&self.files)
    }

    /// The badge fields drawn from `files`, with the title's own fields: a
    /// movie version's poster shows that version's files. A title whose
    /// library has overlays off is pushed with its deletion countdown and
    /// nothing else, so nothing but the countdown changes what is drawn.
    pub fn fields_for(&self, files: &[OverlayMediaFacts]) -> OverlayFields {
        if !self.overlay_enabled {
            return OverlayFields::default().with_countdown(self.countdown);
        }
        OverlayFields::aggregate(files)
            .with_title(self.facet.as_ref(), self.content_status.as_deref())
            .with_ratings(&self.ratings)
            .with_genres(&self.genres)
            .with_title_facts(&self.title_facts)
            .with_countdown(self.countdown)
    }

    /// Identity of the upstream artwork and of the master made from it: a
    /// change here means a new master. It names the master's form, so a
    /// title whose stored poster predates masters is fetched once more.
    pub fn source_identity(&self) -> Option<String> {
        let url = self.poster_source_url.as_deref()?;
        Some(poster_source_identity(
            url,
            self.poster_source_etag.as_deref(),
        ))
    }
}

/// The identity an overlay records for the poster it was drawn on: its
/// address and, when the host gave one, its ETag.
pub fn poster_source_identity(url: &str, etag: Option<&str>) -> String {
    match etag {
        Some(etag) if !etag.is_empty() => format!("{MASTER_FORM}:{url}#{etag}"),
        _ => format!("{MASTER_FORM}:{url}"),
    }
}

/// Whether an overlay recorded as drawn on `identity` was drawn on the
/// poster at `url`, whatever its ETag. An overlay is served only while the
/// title presents the address it was drawn on; a new image at the same
/// address is redrawn by the next pass, and the last good overlay is served
/// until then.
pub fn poster_source_identity_is_of(identity: &str, url: &str) -> bool {
    let bare = poster_source_identity(url, None);
    identity
        .strip_prefix(bare.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('#'))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterOverlayStatusCounts {
    pub enabled_titles: i64,
    pub rendered: i64,
    pub failed: i64,
    /// Enabled titles with no poster artwork to draw on yet.
    pub no_artwork: i64,
}

/// Push totals for one media-server connection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterPushConnectionCounts {
    pub connection_id: String,
    /// Items whose current overlay is their poster on the server.
    pub pushed: i64,
    /// Items whose poster was changed on the server after a push, left alone.
    pub changed: i64,
    /// Items whose last push or restore failed.
    pub failed: i64,
}

/// What was pushed to one media server for one title and server item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PosterPushState {
    pub connection_id: String,
    pub title_id: String,
    /// The server item the poster went to: a Plex `ratingKey`, a Jellyfin or
    /// Emby item id, or a Silo content id.
    pub provider_item_id: String,
    /// Identity of what was uploaded: the input hash of the title, or of one
    /// version of a movie. `None` until an upload succeeds.
    pub pushed_input_hash: Option<String>,
    /// The copy last uploaded carries a lifecycle countdown, which the day's
    /// rollover redraws. Set with `pushed_input_hash`.
    pub pushed_countdown: bool,
    /// The format the uploaded copy was in.
    pub pushed_format: Option<PushImageFormat>,
    /// Digest of the bytes last sent, to recognise them if read back.
    /// Recorded before the upload, so an upload whose answer was lost is
    /// still recognised as Scryer's.
    pub pushed_bytes_hash: Option<String>,
    /// The server's image tag right after the upload: Plex's `thumb`, the
    /// Jellyfin or Emby primary image tag, or Silo's thumbhash. A different
    /// value later means the poster was changed on the server.
    pub pushed_thumb: Option<String>,
    pub pushed_at: Option<DateTime<Utc>>,
    /// The poster was changed on the server after the push and is left alone.
    pub changed_on_server: bool,
    pub last_error: Option<String>,
}

impl PosterPushState {
    /// Scryer may have changed the server's poster: an upload was confirmed,
    /// or bytes were sent whose answer never arrived.
    pub fn may_show_ours(&self) -> bool {
        self.pushed_input_hash.is_some() || self.pushed_bytes_hash.is_some()
    }

    /// What `bytes`, read from the server for this item, are.
    pub fn see(&self, bytes: &[u8], marked: bool) -> super::item_artwork::SeenImage {
        super::item_artwork::SeenImage::of(bytes, marked, self.pushed_bytes_hash.as_deref(), None)
    }

    /// Nothing is pending: the upload is current and nothing failed.
    pub fn is_current(&self, change_key: &str) -> bool {
        self.pushed_input_hash.as_deref() == Some(change_key)
            && !self.changed_on_server
            && self.last_error.is_none()
    }
}

/// Whether a public list is mirrored into Plex as a collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexCollectionList {
    pub subscription_id: String,
    pub enabled: bool,
    /// Place inside its provider's block of sort numbers, from 0; `None`
    /// until one is given.
    pub position: Option<i64>,
    /// Whether Scryer draws the collection's poster.
    pub poster_enabled: bool,
    /// `#rrggbb`; `None` uses the provider's colour.
    pub poster_background: Option<String>,
    /// The poster's label; `None` uses the list's name.
    pub poster_text: Option<String>,
    /// Which logo the poster draws.
    pub poster_logo_source: LogoChoice,
}

/// What a collection poster shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionPosterRequest {
    pub background: [u8; 3],
    /// A bundled logo name, such as `imdb`.
    pub logo: Option<String>,
    /// An uploaded logo as PNG, drawn instead of the bundled one.
    pub custom_logo: Option<Vec<u8>>,
    pub text: String,
}

/// The sort title Scryer last gave a list's collection in one Plex section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexCollectionTitle {
    pub connection_id: String,
    pub subscription_id: String,
    pub section_id: String,
    /// The collection (`ratingKey`) it was set on. Plex makes a new one when
    /// it re-creates an emptied collection.
    pub collection_key: String,
    pub sort_title: String,
    /// Identity of the poster design last uploaded, if any.
    pub poster_hash: Option<String>,
    /// The collection's `thumb` right after that upload; a different value
    /// later means the poster was changed in Plex.
    pub poster_thumb: Option<String>,
}

/// A collection in one Plex library section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexCollectionRef {
    pub section_id: String,
    pub rating_key: String,
}

/// One Plex item Scryer added to a list's collection on one server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlexCollectionMember {
    pub connection_id: String,
    pub subscription_id: String,
    /// The Plex item (`ratingKey`) carrying the collection.
    pub provider_item_id: String,
    pub title_id: String,
    /// The collection name the item was given: the list's name at the time.
    pub collection_name: String,
    /// When the item was put in the collection; `None` until that succeeds.
    pub pushed_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

/// How a list's collection items stand across every server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlexCollectionMemberSummary {
    /// Items put in the collection with no error since.
    pub pushed_items: usize,
    pub failed_items: usize,
    /// The first error in `(connection id, provider item id)` order.
    pub last_error: Option<String>,
}

impl PlexCollectionMemberSummary {
    /// Summaries for members given in `(connection id, subscription id,
    /// provider item id)` order; the first error met is the one kept.
    pub fn of_members<'a>(
        members: impl IntoIterator<Item = &'a PlexCollectionMember>,
    ) -> HashMap<String, Self> {
        let mut summaries: HashMap<String, Self> = HashMap::new();
        for member in members {
            let summary = summaries.entry(member.subscription_id.clone()).or_default();
            match &member.last_error {
                Some(error) => {
                    summary.failed_items += 1;
                    if summary.last_error.is_none() {
                        summary.last_error = Some(error.clone());
                    }
                }
                None if member.pushed_at.is_some() => summary.pushed_items += 1,
                None => {}
            }
        }
        summaries
    }
}

/// One page's deletion dates.
#[derive(Clone, Debug, Default)]
pub struct PageDeletionDates {
    /// The earliest title-level date of each dated title.
    pub titles: HashMap<String, DateTime<Utc>>,
    /// Every dated subject of the page's titles, when the source read them.
    pub rows: Option<Arc<Vec<crate::ports::LifecyclePosterDeletionDateRow>>>,
}

/// The dates lifecycle rules will delete titles on, for countdown badges.
///
/// Every method is required: each answers a different question with its own
/// narrow read, and none can be derived from another without reading more
/// than it needs (dated titles from title dates alone would miss titles dated
/// only by a season or an episode).
#[async_trait]
pub trait PosterOverlayDeletionDates: Send + Sync {
    /// The earliest date a rule will delete each of `title_ids` as a whole,
    /// for the titles that have one. Season and episode dates are not
    /// title dates.
    async fn title_deletion_dates(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, DateTime<Utc>>>;

    /// [`Self::title_deletion_dates`] for one page, with the rows it was
    /// read from when the source has them, so the page's season and episode
    /// badges are planned without reading the dates again.
    async fn page_deletion_dates(&self, title_ids: &[String]) -> AppResult<PageDeletionDates>;

    /// Of `title_ids`, those with any dated subject (the title, a season or
    /// an episode).
    async fn dated_titles(&self, title_ids: &[String]) -> AppResult<HashSet<String>>;

    /// The titles with any dated subject (the title, a season or an
    /// episode), as `(rule set id, title id)` keyset-paged in that order. A
    /// title dated by several rules comes once, under the first. Only titles of
    /// `library_id` when given, and never titles of `skip_libraries`.
    async fn dated_title_ids(
        &self,
        library_id: Option<&str>,
        skip_libraries: &[String],
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>>;
}

#[async_trait]
pub trait PosterOverlayRepository: Send + Sync {
    async fn get_settings(&self) -> AppResult<PosterOverlaySettings>;
    async fn save_settings(&self, settings: &PosterOverlaySettings) -> AppResult<()>;

    /// Every library with its overlay settings, one with a facet that
    /// cannot be read included.
    async fn list_library_configs(&self) -> AppResult<Vec<PosterOverlayLibraryConfig>>;
    /// Write a library's overlay settings in one transaction. Switching
    /// posters or episodes off marks the library's rendered files for
    /// housekeeping; switching them on clears the mark.
    async fn set_library_config(&self, update: &PosterOverlayLibraryUpdate<'_>) -> AppResult<()>;

    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>>;
    /// Every template as a list shows it, by name: its `svg` is left empty.
    async fn list_template_summaries(&self) -> AppResult<Vec<PosterOverlayTemplate>>;
    /// The SVGs of the templates among `template_ids` that exist, by id.
    async fn get_template_svgs(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, String>>;
    /// The SVGs and countdown styles of the templates among `template_ids`
    /// that exist, by id.
    async fn get_template_drawings(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, StoredTemplateDrawing>>;
    /// The shape and countdown style of every template, by id.
    async fn list_template_countdown_styles(
        &self,
    ) -> AppResult<Vec<(String, OverlayTemplateShape, PosterCountdownStyle)>>;
    async fn get_template(&self, template_id: &str) -> AppResult<Option<PosterOverlayTemplate>>;
    async fn save_template(&self, template: &PosterOverlayTemplate) -> AppResult<()>;
    async fn delete_template(&self, template_id: &str) -> AppResult<bool>;

    /// Everything the pipeline reads about each title, in a few statements
    /// for the whole list. A title that no longer exists is absent.
    async fn load_inputs_many(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayInputs>>;
    async fn load_inputs(&self, title_id: &str) -> AppResult<Option<PosterOverlayInputs>>;
    /// What putting season and episode badges back reads about each title:
    /// its library, whether overlays are on there, its facet and its TMDB,
    /// TVDB and IMDb ids. Every other field is left at its default. A title
    /// that no longer exists is absent.
    async fn load_badge_inputs_many(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterOverlayInputs>>;
    /// Whether any title or library has a facet this version cannot read.
    /// One bounded read, whatever the size of the catalog.
    async fn has_unreadable_facets(&self) -> AppResult<bool>;
    /// Titles in overlay-enabled libraries, keyset-paged by id, leaving out
    /// titles of `excluded_facets`. This and every read below that takes
    /// `excluded_facets` also leaves out a title whose own facet or whose
    /// library's facet cannot be read.
    async fn list_enabled_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>>;
    /// Overlay state rows, keyset-paged by title id.
    async fn list_states(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayState>>;
    /// Titles whose library no longer has overlays, and whose render is not
    /// the countdown alone, while their presented poster URL still points at
    /// their overlay, as `(title id, output hash)`, keyset-paged by title id.
    async fn list_titles_to_unpresent(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>>;
    /// Titles whose output is the deletion countdown alone, keyset-paged by
    /// id, of `library_id` alone when given.
    async fn list_countdown_only_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Titles of `library_id` whose served copies show a deletion countdown,
    /// keyset-paged by id, leaving out titles of `excluded_facets`.
    async fn list_countdown_served_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>>;
    /// Titles of `library_id` with an episode overlay that shows a deletion
    /// countdown, keyset-paged by id, leaving out titles of
    /// `excluded_facets`.
    async fn list_countdown_episode_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>>;
    /// Titles of `frozen_facets`, turned off for the instance, that still
    /// carry a countdown Scryer drew: a stored copy or episode overlay that
    /// shows one, or a countdown-only state. Keyset-paged by id. Once each
    /// is brought back to its plain poster none is listed.
    async fn list_frozen_countdown_title_ids(
        &self,
        frozen_facets: &[MediaFacet],
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Titles of `library_id` with a pushed copy that shows a lifecycle
    /// countdown, keyset-paged by id.
    async fn list_countdown_pushed_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;

    /// Titles with a stored original that can stand behind a template
    /// preview: `title_id` alone when given and usable, otherwise up to
    /// `limit` at random, limited to `facet` when given.
    async fn preview_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>>;

    /// Titles with a poster, for a preview when no title has a stored
    /// original: `title_id` alone when given and usable, otherwise up to
    /// `limit` at random, limited to `facet` when given. Each carries the
    /// URL its poster is shown at: Scryer's own copy when it has one, else
    /// the upstream poster.
    async fn preview_library_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>>;

    /// Ready episode masters that can stand behind an episode template
    /// preview: `episode_id` alone when given and usable, otherwise up to
    /// `limit` at random, limited to `facet` when given.
    async fn preview_episode_masters(
        &self,
        facet: Option<&str>,
        episode_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<EpisodePreviewMaster>>;

    async fn get_states(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayState>>;
    /// Save every state, and point each title in `presented` at its overlay
    /// version, in one transaction. A state whose title was deleted in the
    /// meantime is skipped.
    async fn save_states(
        &self,
        states: &[PosterOverlayState],
        presented: &[(String, String)],
    ) -> AppResult<()>;
    async fn delete_states(&self, title_ids: &[String]) -> AppResult<()>;
    /// Up to `limit` titles, after `after_title_id` in id order, whose
    /// poster state carries the purge mark and whose master nothing needs
    /// any more: their library has overlays off, no countdown is pushed from
    /// the master, and no media server waits for it to be put back. A read
    /// only.
    async fn list_purgeable_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Delete the poster state of each of `title_ids` that is still
    /// purgeable, in one transaction, and return the ids deleted. Their
    /// files are removed only after this commits, and only for those ids.
    async fn purge_marked_states(&self, title_ids: &[String]) -> AppResult<Vec<String>>;
    /// Up to `limit` countdown titles, after `after_title_id` in id order,
    /// carrying the purge mark in a library with overlays off and still
    /// holding an overlay drawn before the library was turned off. A read
    /// only.
    async fn list_marked_countdown_overlays(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Clear the overlay fields of each of `title_ids` that still qualifies
    /// for [`Self::list_marked_countdown_overlays`], in one transaction, and
    /// return the ids cleared. The row stays; its copies are removed only
    /// after this commits, and its master is kept.
    async fn clear_marked_countdown_overlays(&self, title_ids: &[String])
    -> AppResult<Vec<String>>;
    async fn status_counts(&self) -> AppResult<PosterOverlayStatusCounts>;
    /// Titles in one library, for the disk estimate: one `COUNT`.
    async fn count_library_titles(&self, library_id: &str) -> AppResult<u64>;
    /// Episodes in one library that have at least one file linked, for the
    /// disk estimate: one `COUNT`.
    async fn count_library_episodes_with_file(&self, library_id: &str) -> AppResult<u64>;

    /// Titles in libraries with episode overlays on, or in `library_id` only
    /// when given, keyset-paged by id, leaving out titles of
    /// `excluded_facets`.
    async fn list_episode_master_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
        library_id: Option<&str>,
    ) -> AppResult<Vec<String>>;
    /// Up to `limit` failed masters whose retry is due by `now`, in the
    /// order they fell due, keyset-paged after `after` (a retry time and
    /// episode id). Each still qualifies as a candidate: its library has
    /// episode overlays on, its facet is not in `excluded_facets`, and it
    /// has at least one file and a stored still URL.
    async fn list_due_episode_master_retries(
        &self,
        after: Option<&(DateTime<Utc>, String)>,
        excluded_facets: &[MediaFacet],
        now: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<EpisodeMasterDueRetry>>;
    /// Up to `limit` episodes of `title_ids` whose master is to be fetched:
    /// each belongs to a library with episode overlays on and a facet not in
    /// `excluded_facets`, has at least one file and a stored still URL, and has
    /// either no master row or a failed one whose retry is due by `now`.
    /// Ordered by title and episode id. A fetch recorded for a candidate
    /// takes it out of the next read, so a caller reads again until a read
    /// comes back short.
    async fn list_episode_master_candidates(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
        now: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<EpisodeMasterCandidate>>;
    /// Record every fetch in one transaction. A fetch whose episode was
    /// deleted in the meantime is skipped.
    async fn save_episode_master_fetches(&self, fetches: &[EpisodeMasterFetch]) -> AppResult<()>;
    /// The ready masters among `episode_ids` whose library has the episode
    /// switch on, read by primary key. These are the masters to serve.
    async fn ready_episode_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMasterServed>>;
    /// Episode master counts of each library with the episode switch on
    /// that has an episode with a file, counted in one statement. The
    /// failure reason is left out.
    async fn episode_master_counts(&self) -> AppResult<Vec<EpisodeMasterLibraryCounts>>;
    /// How many failed masters carry each failure reason, per library with
    /// the episode switch on: `(library id, reason, failures)`.
    async fn episode_master_failure_reasons(&self) -> AppResult<Vec<(String, String, i64)>>;
    /// Remove the master rows of episodes of `title_ids` that have no file
    /// linked, leaving out titles of `excluded_facets`. A file's role or
    /// quality profile never matters. One read per chunk of titles; the
    /// removal is one transaction, written only when the read found
    /// something, and checks again that each episode still has no file.
    /// Returns the rows the read found, as `(episode id, title id)`; one
    /// whose episode gained a file before the removal keeps its row.
    async fn remove_episode_masters_without_file(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<(String, String)>>;
    /// The master rows whose episode id equals one of `episode_ids` when
    /// ASCII letter case is ignored, read in chunks through an index on the
    /// lowered id, as `(episode id as stored, title id)`. An id without such
    /// a row is left out; one id can match several rows.
    async fn episode_master_titles_ignoring_case(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>>;
    /// The ready masters of episodes of `title_ids` whose overlay is
    /// checked: each episode has at least one file, its library has the
    /// episode switch on and its facet is not in `excluded_facets`.
    async fn list_episode_overlay_candidates(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<EpisodeOverlayCandidate>>;
    /// Up to `limit` title ids, after `after_title_id` in id order, of
    /// `library_id` alone when given, with an episode overlay drawn in a
    /// library whose episode switch is on and whose poster switch is off: a
    /// pass over poster titles does not reach them.
    async fn list_episode_overlay_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// The files linked to every episode of the series among `title_ids`,
    /// by episode id, in one read and in file id order. Every
    /// `file_episode_map` link counts, whatever its role or quality profile;
    /// a file covering several episodes counts for each. Episodes without a
    /// file are left out.
    async fn load_episode_media_facts_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<OverlayMediaFacts>>>;
    /// Record every drawn overlay in one transaction, each only while its
    /// master is still the ready one it was drawn from.
    async fn save_episode_overlay_renders(&self, renders: &[EpisodeOverlayRender])
    -> AppResult<()>;
    /// Up to `limit` episode ids, after `after_episode_id` in id order, whose
    /// master carries the purge mark while its library has the episode
    /// switch off, and that no item on a connection with push on still shows
    /// drawn on that master. A read only.
    async fn list_purgeable_episode_masters(
        &self,
        after_episode_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Delete the master row of each of `episode_ids` that is still
    /// purgeable, in one transaction, and return the rows deleted as
    /// `(episode id, title id)`. Their files are removed only after this
    /// commits, and only for those rows.
    async fn purge_marked_episode_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>>;

    /// Every connection with a stored push switch.
    async fn list_push_connections(&self) -> AppResult<Vec<PosterPushConnection>>;
    async fn set_push_connection(&self, connection_id: &str, enabled: bool) -> AppResult<()>;
    /// Remember the format a connection's server took a poster in.
    async fn set_push_format(&self, connection_id: &str, format: PushImageFormat) -> AppResult<()>;
    /// Push totals, one row per connection that has push records.
    async fn push_counts(&self) -> AppResult<Vec<PosterPushConnectionCounts>>;
    /// Every push record of these titles.
    async fn list_push_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterPushState>>;
    /// Save these push records and remove those keyed in `deleted`, as
    /// `(connection id, title id, provider item id)`, in one transaction.
    async fn write_push_states(
        &self,
        saved: &[PosterPushState],
        deleted: &[(String, String, String)],
    ) -> AppResult<()>;
    /// Push records whose poster should be the original again: the
    /// connection's push switch is off, the title is gone or has no render,
    /// or its library no longer has overlays and its render is not the
    /// countdown alone, or its facet is one of `frozen_facets`, turned off
    /// for the instance. Keyset-paged by
    /// `(connection_id, title_id, provider_item_id)`.
    async fn list_inactive_push_states(
        &self,
        after: Option<(&str, &str, &str)>,
        limit: usize,
        frozen_facets: &[MediaFacet],
    ) -> AppResult<Vec<PosterPushState>>;
    /// Push records on one connection, keyset-paged by
    /// `(title_id, provider_item_id)`.
    async fn list_push_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<PosterPushState>>;

    /// The output hash to serve for a title, only when a render exists and
    /// its library has overlays enabled. A countdown drawn alone, for a
    /// library with overlays off, is pushed to media servers but never
    /// served: Scryer keeps serving its stored poster.
    ///
    /// The render is served only while it was drawn on the poster the title
    /// presents now, and, when `presented_url` is given (the address an image
    /// token was issued for), only while that is still the title's poster
    /// address. One read either way.
    async fn active_output_hash(
        &self,
        title_id: &str,
        presented_url: Option<&str>,
    ) -> AppResult<Option<String>>;

    /// Point each title's presented poster URL, given as `(title id,
    /// overlay version)`, back at the stored original variant, but only while
    /// it still carries that overlay version: an image refresh that already
    /// rewrote it is left alone. One read and one transaction for the list.
    async fn restore_presented_poster_versions(&self, titles: &[(String, String)])
    -> AppResult<()>;

    /// Every season and episode badge record of these titles.
    async fn list_item_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<ItemArtworkState>>;
    /// Save these season and episode records and remove those keyed in
    /// `deleted`, as `(connection id, kind, entity id)`, in one transaction.
    async fn write_item_states(
        &self,
        saved: &[ItemArtworkState],
        deleted: &[(String, ItemArtworkKind, String)],
    ) -> AppResult<()>;
    /// Titles with season or episode badge records, keyset-paged by id, of
    /// `library_id` alone when given.
    async fn list_item_state_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Season and episode badge records on one connection, keyset-paged by
    /// `(kind, entity id)`.
    async fn list_item_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(ItemArtworkKind, &str)>,
        limit: usize,
    ) -> AppResult<Vec<ItemArtworkState>>;
    /// Season and episode badge totals, one row per connection and kind that
    /// has records.
    async fn item_badge_counts(&self) -> AppResult<Vec<ItemBadgeCounts>>;

    /// Lists with a Plex collection setting, switched on or off.
    async fn list_plex_collection_lists(&self) -> AppResult<Vec<PlexCollectionList>>;
    async fn set_plex_collection_list(&self, subscription_id: &str, enabled: bool)
    -> AppResult<()>;
    /// Every item Scryer put in a list's collection on these servers, by
    /// server, list and item.
    async fn list_plex_collection_members_for_connections(
        &self,
        connection_ids: &[String],
    ) -> AppResult<Vec<PlexCollectionMember>>;
    /// Counts and first error of each of these lists' collection items. A
    /// list with no items is absent.
    async fn plex_collection_member_summaries(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<HashMap<String, PlexCollectionMemberSummary>>;
    /// Save these members and remove those keyed in `deleted`, as
    /// `(connection id, subscription id, provider item id)`, in one
    /// transaction.
    async fn write_plex_collection_members(
        &self,
        saved: &[PlexCollectionMember],
        deleted: &[(String, String, String)],
    ) -> AppResult<()>;
    async fn set_plex_collection_poster(
        &self,
        subscription_id: &str,
        enabled: bool,
        background: Option<&str>,
        text: Option<&str>,
        logo: LogoChoice,
    ) -> AppResult<()>;
    async fn set_plex_collection_list_position(
        &self,
        subscription_id: &str,
        position: Option<i64>,
    ) -> AppResult<()>;
    /// Give each `(subscription id, position)` its place in one transaction,
    /// so a list order is stored whole or not at all. Nothing is written
    /// when the list is empty.
    async fn set_plex_collection_list_positions(
        &self,
        positions: &[(String, i64)],
    ) -> AppResult<()>;
    /// Each provider's block of sort numbers, as `(provider, slot)`.
    async fn list_plex_collection_slots(&self) -> AppResult<Vec<(String, i64)>>;
    /// Replace every provider's block at once, so two can trade places.
    async fn replace_plex_collection_slots(&self, slots: &[(String, i64)]) -> AppResult<()>;
    async fn list_plex_collection_titles(&self) -> AppResult<Vec<PlexCollectionTitle>>;
    /// Save these collection appearance records and remove those keyed in
    /// `deleted`, as `(connection id, subscription id, section id)`, in one
    /// transaction.
    async fn write_plex_collection_titles(
        &self,
        saved: &[PlexCollectionTitle],
        deleted: &[(String, String, String)],
    ) -> AppResult<()>;
}

fn plex_collections_unsupported() -> crate::AppError {
    crate::AppError::validation_refused(
        super::reasons::OverlayReason::PlexCollectionsUnavailable,
        "Plex collections are not available here",
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosterOverlayVariant {
    Full,
    W250,
    W70,
}

impl PosterOverlayVariant {
    /// Maps the `/images/titles/{id}/poster/{variant}` route variants.
    pub fn from_route(variant: &str) -> Option<Self> {
        match variant {
            "original" | "w500" => Some(Self::Full),
            "w250" => Some(Self::W250),
            "w70" => Some(Self::W70),
            _ => None,
        }
    }

    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::W250 => "w250",
            Self::W70 => "w70",
        }
    }

    pub fn width(self) -> Option<u32> {
        match self {
            Self::Full => None,
            Self::W250 => Some(250),
            Self::W70 => Some(70),
        }
    }

    pub const ALL: [Self; 3] = [Self::Full, Self::W250, Self::W70];
}

/// The copies Scryer serves for one title: `template_svg` drawn with
/// `values`, which carry the countdown when the title has one, and
/// `countdown_svg` over it when the template does not draw the lifecycle
/// fields itself. The same image a media server is sent.
#[derive(Clone, Debug)]
pub struct PosterOverlayRenderRequest {
    pub original: Vec<u8>,
    pub template_svg: String,
    /// The countdown the title's template chooses, as the pass resolved
    /// it.
    pub countdown_svg: Arc<str>,
    pub values: std::collections::BTreeMap<&'static str, String>,
    /// Also return the composite fitted for pushing, so a push in the same
    /// pass neither decodes the original nor draws the template again.
    pub keep_push_base: bool,
}

#[derive(Clone, Debug)]
pub struct PosterOverlayRendered {
    /// AVIF bytes for every variant the UI serves.
    pub variants: Vec<(PosterOverlayVariant, Vec<u8>)>,
    /// Identity of the composed poster's pixels.
    pub output_hash: String,
    /// The composite fitted within the portrait push bounds, countdown
    /// included, when asked for: the pushed copy is made from it as it is.
    pub push_base: Option<PushPixels>,
}

/// RGBA pixels of a poster composed for pushing, fitted within the portrait
/// push bounds. Shared, never copied, between the copies made from it.
#[derive(Clone)]
pub struct PushPixels {
    pub width: u32,
    pub height: u32,
    pub rgba: std::sync::Arc<Vec<u8>>,
}

impl std::fmt::Debug for PushPixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PushPixels({}x{})", self.width, self.height)
    }
}

/// What a pushed copy is drawn on.
#[derive(Clone, Debug)]
pub enum PushComposeSource {
    /// The stored original: decoded, then the template drawn over it.
    Original(Vec<u8>),
    /// The title's own overlay as the same pass composed it for Scryer,
    /// already fitted and with its countdown: pushed as it is.
    Overlay(PushPixels),
}

/// A pushed title poster: `template_svg` drawn with `values`, which carry
/// the countdown when the title has one. `countdown_svg` is added when the
/// template does not draw the lifecycle fields itself.
#[derive(Clone, Debug)]
pub struct PushComposeRequest {
    pub source: PushComposeSource,
    pub template_svg: String,
    /// The countdown the title's template chooses, as the pass resolved
    /// it.
    pub countdown_svg: Arc<str>,
    pub values: std::collections::BTreeMap<&'static str, String>,
}

/// A title whose poster a template preview is drawn on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterOverlayPreviewPoster {
    pub title_id: String,
    pub name: String,
    /// The URL Scryer serves the title's poster at, when the preview is the
    /// template alone for the browser to show over that poster. `None` when
    /// the preview is drawn on the title's stored original.
    pub poster_url: Option<String>,
}

/// An episode whose stored master an episode template preview is drawn on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodePreviewMaster {
    pub episode_id: String,
    pub title_id: String,
    /// The series' name, then the episode's number and title where known.
    pub name: String,
}

/// A template rendered on a sample poster for the editor. Nothing is
/// written: the result goes straight back to the caller.
#[derive(Clone, Debug)]
pub struct PosterOverlayPreviewRequest {
    /// Poster or episode image to draw on; a neutral placeholder when
    /// absent.
    pub background: Option<Vec<u8>>,
    /// Draw the template alone on a transparent WebP, ignoring `background`.
    pub layer_only: bool,
    pub template_svg: String,
    /// The countdown drawn over a dated template that shows no lifecycle
    /// field itself: the one the draft template chooses, in its portrait
    /// form for a poster template and its landscape form for an episode
    /// template.
    pub countdown_svg: Arc<str>,
    pub values: std::collections::BTreeMap<&'static str, String>,
    /// Portrait for a poster template, landscape for an episode template.
    pub shape: OverlayTemplateShape,
}

/// One saved template to draw as a list thumbnail.
#[derive(Clone, Debug)]
pub struct PosterOverlayThumbnailRequest {
    pub template_svg: String,
    /// Portrait for a poster template, landscape for an episode template.
    pub shape: OverlayTemplateShape,
    /// The countdown the template draws, in the form of its shape.
    pub countdown_style: PosterCountdownStyle,
    pub values: std::collections::BTreeMap<&'static str, String>,
}

/// A Plex item's poster, as the push reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlexPosterItem {
    pub rating_key: String,
    /// `movie` or `show`.
    pub item_type: String,
    /// The library section holding the item.
    pub section_id: String,
    /// Path of the selected poster, such as `/library/metadata/1/thumb/1700`.
    /// Plex gives it a new value whenever a different poster is selected.
    pub thumb: Option<String>,
    /// Whether the poster field is locked, so metadata refreshes keep the
    /// selected poster. Read from the item's `Field` list; `false` when the
    /// read did not say.
    pub thumb_locked: bool,
}

/// One version of a movie in Plex: its own item, with the edition Plex
/// shows and the files it plays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlexMovieVersion {
    pub item: PlexPosterItem,
    /// Plex's `editionTitle`, such as `Theatrical Cut`.
    pub edition_title: Option<String>,
    /// Paths of the item's files, as Plex sees them.
    pub files: Vec<String>,
}

/// Hours Plex runs its scheduled maintenance, in the server's local time.
/// `end_hour` may be earlier than `start_hour` for a window past midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlexMaintenanceWindow {
    pub start_hour: u32,
    pub end_hour: u32,
}

/// Reads and replaces posters on a Jellyfin or Emby server through a stored
/// connection, and on a Silo server behind a Jellyfin connection through
/// Silo's own v2 API. Every call names the connection; the key it holds is
/// the credential. Nothing here deletes anything on the server.
#[async_trait]
pub trait PosterOverlayJellyfinClient: Send + Sync {
    /// Each item's primary image tag, `None` for an item without one. An item
    /// the server no longer has is absent from the map.
    async fn primary_tags(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Option<String>>>;
    /// Store `image` as the item's primary image. A refusal of the image
    /// type is `OVERLAY_PUSH_FORMAT_UNSUPPORTED`.
    async fn upload_primary(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()>;
    /// The content ids among `content_ids` that the Silo server has.
    async fn silo_existing(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_ids: &[String],
    ) -> AppResult<std::collections::HashSet<String>>;
    /// The thumbhash of the poster Silo shows for the title, `Some(None)`
    /// when it shows none, and `None` when Silo has no such title.
    async fn silo_poster_thumbhash(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_id: &str,
    ) -> AppResult<Option<Option<String>>>;
    /// Store `image` as the title's poster in Silo, which locks it, and
    /// return the stored image's thumbhash. A refusal of the image type is
    /// `OVERLAY_PUSH_FORMAT_UNSUPPORTED`.
    async fn silo_upload_poster(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<Option<String>>;
    /// The primary image of a Jellyfin or Emby season or episode, read as
    /// shown under `tag`.
    async fn read_primary_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _item_id: &str,
        _tag: Option<&str>,
    ) -> AppResult<ItemArtworkRead> {
        Ok(ItemArtworkRead::Unsupported)
    }
    /// Store `image` as a Jellyfin or Emby season's or episode's primary
    /// image. A refusal of the image type is `OVERLAY_PUSH_FORMAT_UNSUPPORTED`.
    async fn upload_primary_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _item_id: &str,
        _image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Ok(ItemArtworkUpload::Unsupported)
    }
    /// The poster Silo shows for a title or season content id, with its
    /// thumbhash as the tag.
    async fn silo_read_poster_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        Ok(ItemArtworkRead::Unsupported)
    }
    /// The poster Silo shows for a season content id; an episode is
    /// `Unsupported`.
    async fn silo_read_item_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _kind: ItemArtworkKind,
        _content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        Ok(ItemArtworkRead::Unsupported)
    }
    /// Store `image` as a Silo season's poster, returning its thumbhash as
    /// the tag; an episode is `Unsupported` and nothing is sent.
    async fn silo_upload_item_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _kind: ItemArtworkKind,
        _content_id: &str,
        _image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Ok(ItemArtworkUpload::Unsupported)
    }
}

/// Reads and replaces posters on a Plex server through a stored connection.
/// Nothing here deletes anything on the server: superseded uploads stay in
/// Plex until its own "Clean Bundles" task removes them.
#[async_trait]
pub trait PosterOverlayPlexClient: Send + Sync {
    /// The item, or `None` when the server no longer has it.
    async fn item(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        rating_key: &str,
    ) -> AppResult<Option<PlexPosterItem>>;
    /// Movie items titled `title` whose external ids include
    /// `tmdb://{tmdb_id}`: one per version when Plex splits a movie by
    /// edition.
    async fn find_movie_versions(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        title: &str,
        tmdb_id: &str,
    ) -> AppResult<Vec<PlexMovieVersion>>;
    /// The bytes of the item's selected poster.
    async fn current_poster(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item: &PlexPosterItem,
    ) -> AppResult<Option<Vec<u8>>>;
    /// Upload `image` (WebP or PNG) as the item's poster and
    /// make sure Plex shows it, returning the item as read back. A refusal
    /// of the image type is `OVERLAY_PUSH_FORMAT_UNSUPPORTED`.
    async fn upload_poster(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<PlexPosterUpload>;
    /// The image a season or episode `item` shows, with its `thumb` as the
    /// tag. `item` is what [`Self::item`] read for its rating key.
    async fn read_item_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _kind: ItemArtworkKind,
        _item: &PlexPosterItem,
    ) -> AppResult<ItemArtworkRead> {
        Ok(ItemArtworkRead::Unsupported)
    }
    /// Upload `image` as the season's poster or the episode's title card and
    /// make sure the item shows it; the tag is the `thumb` read back.
    async fn upload_item_artwork(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _kind: ItemArtworkKind,
        _item: &PlexPosterItem,
        _image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Ok(ItemArtworkUpload::Unsupported)
    }
    /// The server's scheduled maintenance hours (`ButlerStartHour` and
    /// `ButlerEndHour`), or `None` when it does not report them.
    async fn maintenance_window(
        &self,
        connection: &scryer_domain::MediaServerConnection,
    ) -> AppResult<Option<PlexMaintenanceWindow>>;
    /// Lock or unlock the poster field. A locked poster survives Plex's
    /// metadata refreshes.
    async fn set_poster_locked(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item: &PlexPosterItem,
        locked: bool,
    ) -> AppResult<()>;
    /// Put the item in each named collection, keeping the ones it is
    /// already in. Plex creates a collection the first time it is used.
    async fn add_item_collections(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _item: &PlexPosterItem,
        _names: &[String],
    ) -> AppResult<()> {
        Err(plex_collections_unsupported())
    }
    /// Take the item out of each named collection, leaving its others.
    async fn remove_item_collections(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _item: &PlexPosterItem,
        _names: &[String],
    ) -> AppResult<()> {
        Err(plex_collections_unsupported())
    }
    /// Collections titled exactly `name`, one per library section that has
    /// one.
    async fn find_collections(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _name: &str,
    ) -> AppResult<Vec<PlexCollectionRef>> {
        Err(plex_collections_unsupported())
    }
    /// Set and lock the collection's sort title.
    async fn set_collection_sort_title(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _collection: &PlexCollectionRef,
        _sort_title: &str,
    ) -> AppResult<()> {
        Err(plex_collections_unsupported())
    }
}

/// Rendering, marker detection and overlay file ownership. Everything this
/// port writes or removes lives under the overlay data root.
#[async_trait]
pub trait PosterOverlayEngine: Send + Sync {
    /// Download the poster to use as a pristine original.
    async fn fetch_source(&self, source_url: &str) -> AppResult<Vec<u8>>;
    /// The title's poster master: the original as AVIF, no larger than the
    /// portrait push bounds. Everything Scryer draws for the title starts
    /// from it.
    async fn read_original(&self, title_id: &str) -> AppResult<Option<Vec<u8>>>;
    /// CPU work on the artwork pool: make the master from a fetched poster
    /// and atomically replace any previous one. The fetched bytes are not
    /// kept.
    async fn store_original(&self, title_id: &str, fetched: Vec<u8>) -> AppResult<StoredOriginal>;
    /// CPU work on the artwork pool: a master as the plain poster a server
    /// gets back, fitted within the portrait push bounds and encoded as
    /// `format` without the marker. Never written to disk.
    async fn encode_original(&self, master: Vec<u8>, format: PushImageFormat)
    -> AppResult<Vec<u8>>;
    /// CPU work on the artwork pool: the composed poster and the AVIF
    /// copies the UI serves.
    async fn render(&self, request: PosterOverlayRenderRequest)
    -> AppResult<PosterOverlayRendered>;
    /// CPU work on the artwork pool: a title poster to push, composed once
    /// and fitted within the portrait push bounds. Never written to disk.
    async fn compose_push(&self, request: PushComposeRequest) -> AppResult<PushPixels>;
    /// CPU work on the artwork pool: `pixels` encoded as `format` with the
    /// marker carrying `change_key`, made smaller while too large to send.
    async fn encode_push(
        &self,
        pixels: PushPixels,
        format: PushImageFormat,
        change_key: &str,
    ) -> AppResult<Vec<u8>>;
    /// Write the rendered variants, taking them so no copy is made.
    async fn write_outputs(
        &self,
        title_id: &str,
        variants: Vec<(PosterOverlayVariant, Vec<u8>)>,
    ) -> AppResult<()>;
    async fn read_output(
        &self,
        title_id: &str,
        variant: PosterOverlayVariant,
    ) -> AppResult<Option<Vec<u8>>>;
    /// Removes the title's rendered outputs. Originals are kept.
    async fn remove_outputs(&self, title_id: &str) -> AppResult<()>;
    /// Removes the title's poster master and any half-written copy of it.
    /// A master already gone is not an error.
    async fn remove_master(&self, title_id: &str) -> AppResult<()>;
    /// True when the bytes are a poster this engine produced.
    fn has_marker(&self, bytes: &[u8]) -> bool;
    /// CPU work off the artwork pool, for a request. Returns a lossy WebP
    /// without the overlay marker, sized for the editor, or with
    /// `layer_only` a transparent lossy WebP of the template alone; it is
    /// never stored.
    async fn render_preview(&self, request: PosterOverlayPreviewRequest) -> AppResult<Vec<u8>>;
    /// CPU work off the artwork pool, for a request: a stored episode image
    /// fitted to the landscape editor preview as a lossy WebP, for the
    /// browser to show under the template layer. Never stored.
    async fn render_preview_still(&self, still: Vec<u8>) -> AppResult<Vec<u8>>;
    /// CPU work off the artwork pool, for a request: each template drawn
    /// small on the neutral placeholder as a lossy WebP, in order, in one
    /// blocking task. A template that cannot be drawn gives its own error.
    /// Never stored.
    async fn render_thumbnails(
        &self,
        templates: Vec<PosterOverlayThumbnailRequest>,
    ) -> AppResult<Vec<AppResult<Vec<u8>>>>;
    /// Check an uploaded logo and store it as the list's logo, replacing any
    /// earlier one. Nothing is removed.
    async fn store_collection_logo(&self, subscription_id: &str, bytes: Vec<u8>) -> AppResult<()>;
    /// The list's uploaded logo as PNG, if it has one.
    async fn read_collection_logo(&self, subscription_id: &str) -> AppResult<Option<Vec<u8>>>;
    /// The lists that have an uploaded logo, from one listing of the logo
    /// folder; no logo is read.
    async fn collection_logo_ids(&self) -> AppResult<std::collections::HashSet<String>>;
    /// CPU work on the artwork pool: a collection poster encoded as
    /// `format`.
    async fn render_collection_poster(
        &self,
        request: CollectionPosterRequest,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>>;
    /// The captured original of a season or episode image, if kept.
    async fn read_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
    ) -> AppResult<Option<Vec<u8>>>;
    /// Atomically write the captured original of a season or episode image,
    /// replacing any earlier one. Bytes that carry Scryer's marker are
    /// refused.
    async fn store_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
        bytes: Vec<u8>,
    ) -> AppResult<()>;
    /// Remove the captured original of a season or episode image, a file
    /// [`Self::store_item_original`] wrote, and the directories that leaves
    /// empty. Nothing else is touched.
    async fn remove_item_original(
        &self,
        connection_id: &str,
        kind: ItemArtworkKind,
        entity_id: &str,
    ) -> AppResult<()>;
    /// Once a connection is deleted, remove every image captured from its
    /// server: its directory under `overlays/item-originals`. A symlink in
    /// its place is removed, never followed. Nothing else is touched.
    async fn remove_connection_captures(&self, connection_id: &str) -> AppResult<()>;
    /// CPU work on the artwork pool: the countdown badge alone drawn over a
    /// captured season or episode image, fitted within `shape` and encoded
    /// as `format` with the marker. Never written to disk.
    async fn render_item_badge(
        &self,
        request: ItemBadgeRenderRequest,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>>;
    fn validate_template(&self, svg: &str) -> AppResult<()>;
    /// The SVG the default poster template ships with.
    fn shipped_poster_template(&self) -> &'static str;
    /// A built-in deletion countdown on its own.
    fn countdown_style_template(&self, style: PosterCountdownStyle) -> &'static str;
    /// The landscape form of a built-in deletion countdown, drawn on episode
    /// images: the countdown their episode template chooses.
    fn landscape_countdown_template(&self, style: PosterCountdownStyle) -> &'static str;
}

/// A title's poster master as stored.
#[derive(Clone, Debug)]
pub struct StoredOriginal {
    /// Where the master is kept.
    pub path: String,
    /// The master's bytes.
    pub master: Vec<u8>,
}

/// A countdown badge to draw over a season or episode image. With no
/// countdown the image is only fitted and encoded for the push, as an episode
/// overlay or plain master is.
#[derive(Clone, Debug)]
pub struct ItemBadgeRenderRequest {
    pub original: Vec<u8>,
    /// Drawn over `original` before the countdown: the episode template
    /// with the episode's badge fields, for a dated episode drawn from its
    /// plain master in one pass.
    pub template: Option<ItemBadgeTemplate>,
    pub countdown: Option<ItemBadgeCountdown>,
    pub shape: PushShape,
    /// Written into the copy's metadata marker; `None` leaves the marker
    /// out, as for a plain episode master put back on a server.
    pub input_hash: Option<String>,
}

/// A badge's countdown and the template it is drawn with: the one the
/// title's poster template chooses on a portrait image, the landscape form
/// of the one its episode template chooses on an episode title card. Drawn
/// only where the episode template shows no lifecycle field itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemBadgeCountdown {
    pub countdown: OverlayCountdown,
    pub template: Arc<str>,
}

/// The episode template and the badge fields it is drawn with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemBadgeTemplate {
    pub svg: Arc<str>,
    pub fields: OverlayFields,
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::{poster_source_identity, poster_source_identity_is_of};

    #[test]
    fn an_overlay_is_of_the_address_it_was_drawn_on_whatever_the_etag() {
        let url = "https://image.tmdb.org/t/p/w500/a.jpg";
        for identity in [
            poster_source_identity(url, None),
            poster_source_identity(url, Some("etag-1")),
        ] {
            assert!(poster_source_identity_is_of(&identity, url), "{identity}");
            assert!(!poster_source_identity_is_of(
                &identity,
                "https://image.tmdb.org/t/p/w500/b.jpg"
            ));
            // A longer address that starts with this one is another poster.
            assert!(!poster_source_identity_is_of(
                &identity,
                "https://image.tmdb.org/t/p/w500/a.jp"
            ));
        }
    }
}
