//! GraphQL types for poster overlays: per-library enablement, custom SVG
//! templates, render settings and progress counts.

use chrono::{DateTime, Utc};
use graphql_turbo::{Enum, ID, InputObject, MaybeUndefined, SimpleObject};

use super::{Long, MediaServerProviderValue};

/// Render settings shared by every library.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlaySettings")]
pub struct OverlaySettingsPayload {
    /// Seconds between safety-net passes that pick up missed changes and new
    /// upstream artwork.
    pub reconcile_interval_seconds: i64,
    /// Titles, seasons and episodes a lifecycle rule is about to delete show
    /// a "leaving in N days" badge, in Scryer and on media servers with
    /// poster push on, whether or not a library has overlays turned on.
    pub show_deletion_dates: bool,
}

/// Limits the server enforces on overlay input, so a client can bound its
/// fields to the same values. Constants: reading them reads nothing else.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayLimits")]
pub struct OverlayLimitsPayload {
    /// The most characters a collection poster label may have.
    pub collection_poster_text_max_chars: i32,
    /// The most bytes an uploaded collection poster logo may have.
    pub collection_logo_max_bytes: i32,
}

/// A built-in "leaving in N days" countdown.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "PosterCountdownStyle", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PosterCountdownStyleValue {
    /// A ribbon across the top-right corner.
    CornerRibbon,
    /// A ribbon across the top-left corner.
    CornerRibbonLeft,
    /// A flag flush to the right edge, below the top badges. The default.
    Flag,
    /// A bookmark hanging from the top edge, on the right.
    Bookmark,
    /// A rounded badge, top right, below the top badges.
    Badge,
}

/// A built-in countdown style and its SVG.
#[derive(SimpleObject, Clone)]
#[graphql(name = "PosterCountdownStyleOption")]
pub struct PosterCountdownStyleOptionPayload {
    /// The style.
    pub style: PosterCountdownStyleValue,
    /// Its SVG.
    pub svg: String,
}

/// Whether a library's posters carry overlays, and with which template.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayLibrary")]
pub struct OverlayLibraryPayload {
    /// The library's identifier.
    pub library_id: ID,
    /// The library's display name.
    pub library_name: String,
    /// The library's media facet: `movie`, `series` or `anime`.
    pub facet: String,
    /// Whether posters in this library carry overlays.
    pub enabled: bool,
    /// Whether every episode with a file carries an overlay of its own.
    pub episodes_enabled: bool,
    /// Whether the library can switch episode overlays on: true for series
    /// and anime libraries.
    pub episodes_offered: bool,
    /// Null when the library uses the default poster template.
    pub template_id: Option<ID>,
    /// The episode template drawn on the library's episode images; null
    /// when it uses the default episode template.
    pub episode_template_id: Option<ID>,
}

/// What a template is drawn on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "OverlayTemplateShape")]
pub enum OverlayTemplateShapeValue {
    /// A portrait title poster, on a 1000x1500 canvas.
    Poster,
    /// A landscape episode image, on a 1280x720 canvas.
    Episode,
}

/// A custom overlay template: an SVG document with `{{field}}` placeholders
/// and `data-scryer-*` conditions, checked by `validateOverlayTemplate`.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayTemplate")]
pub struct OverlayTemplatePayload {
    /// The template's identifier.
    pub id: ID,
    /// The template's display name.
    pub name: String,
    /// The template SVG.
    pub svg: String,
    /// blake3 of the SVG; posters rebuild when it changes.
    pub content_hash: String,
    /// What the template is drawn on; fixed when it is created.
    pub shape: OverlayTemplateShapeValue,
    /// The countdown the template draws over a title a lifecycle rule is
    /// about to delete, unless the template shows a lifecycle field itself.
    /// An episode template draws the landscape form of it.
    pub countdown_style: PosterCountdownStyleValue,
    /// Whether this is its shape's default template, which libraries that
    /// choose no template of that shape use. It can be edited and started
    /// again, but not deleted (`OVERLAY_TEMPLATE_DEFAULT_UNDELETABLE`).
    pub is_default: bool,
    /// When the template was created.
    pub created_at: DateTime<Utc>,
    /// When the template was last changed.
    pub updated_at: DateTime<Utc>,
}

/// Progress across overlay-enabled libraries.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayCounts")]
pub struct OverlayCountsPayload {
    /// Titles in libraries with overlays enabled.
    pub enabled_titles: i64,
    /// Of those, titles with a rendered poster.
    pub rendered: i64,
    /// Of those, titles whose last render failed.
    pub failed: i64,
    /// Of those, titles with no poster artwork to draw on yet.
    pub no_artwork: i64,
}

/// A media-server connection rendered posters can be pushed to.
#[derive(SimpleObject, Clone)]
#[graphql(name = "PosterPushTarget")]
pub struct PosterPushTargetPayload {
    /// The media-server connection.
    pub connection_id: ID,
    /// The connection's display name.
    pub display_name: String,
    /// The connection's server type.
    pub provider: MediaServerProviderValue,
    /// A Jellyfin connection detected as Silo; posters go through Silo's own
    /// API.
    pub silo: bool,
    /// Whether rendered posters are pushed to this connection.
    pub enabled: bool,
    /// Whether Scryer can reach the connection now: it is enabled and holds
    /// a credential, and a Plex connection has a server selected.
    pub available: bool,
    /// Items whose current overlay is their poster on the server.
    pub pushed: i64,
    /// Items whose poster was changed on the server after a push and left
    /// alone.
    pub changed: i64,
    /// Items whose last push or restore failed.
    pub failed: i64,
    /// Countdown badges on season posters and episode title cards, one
    /// entry per kind that has any.
    pub item_badges: Vec<PosterItemBadgeCountsPayload>,
}

/// The kind of media-server image a countdown badge is drawn on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "PosterItemKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PosterItemKindValue {
    /// A season poster.
    Season,
    /// An episode title card.
    Episode,
}

/// Countdown badge totals of one kind on one media-server connection.
#[derive(SimpleObject, Clone)]
#[graphql(name = "PosterItemBadgeCounts")]
pub struct PosterItemBadgeCountsPayload {
    /// Season posters or episode title cards.
    pub kind: PosterItemKindValue,
    /// Items showing artwork Scryer uploaded: a countdown badge, an episode overlay, or both.
    pub badged: i64,
    /// Items the server takes no image for, such as Silo episodes.
    pub unsupported: i64,
    /// Items with no image to draw on, or one too large to put back.
    pub skipped: i64,
    /// Items whose image was changed on the server and left alone.
    pub changed: i64,
    /// Items whose last badge or restore failed.
    pub failed: i64,
}

/// A library-wide overlay pass, such as a requested rebuild.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayPass")]
pub struct OverlayPassPayload {
    /// A pass was requested and has not started yet.
    pub queued: bool,
    /// A pass is running now.
    pub running: bool,
    /// Titles the running pass covers.
    pub total: i64,
    /// Of those, titles checked so far.
    pub processed: i64,
    /// Of those, titles re-rendered so far; unchanged titles are skipped.
    pub rendered: i64,
    /// Of those, titles whose render failed.
    pub failed: i64,
}

/// Items overlays are kept for in one library and the disk space they are
/// estimated to take.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayDiskUsage")]
pub struct OverlayDiskUsagePayload {
    /// Titles for posters; episodes with a file for episode overlays.
    pub items: Long,
    /// The estimated disk space in bytes: a fixed average per item built
    /// into Scryer, times `items`. Nothing on the instance is measured.
    pub bytes: Long,
}

/// The disk space overlays are estimated to take in one library, shown
/// before poster or episode overlays are switched on.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayDiskEstimate")]
pub struct OverlayDiskEstimatePayload {
    /// The library's identifier.
    pub library_id: ID,
    /// Poster overlays, one per title.
    pub posters: OverlayDiskUsagePayload,
    /// Episode overlays, one per episode with a file. Null for a library
    /// that does not take episode overlays.
    pub episodes: Option<OverlayDiskUsagePayload>,
}

/// Episode master progress in one library with episode overlays on: the
/// copies of upstream episode stills Scryer keeps to draw episode overlays
/// from.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayEpisodeMasters")]
pub struct OverlayEpisodeMastersPayload {
    /// The library's identifier.
    pub library_id: ID,
    /// Episodes with a file.
    pub with_file: Long,
    /// Of those, episodes whose still is kept.
    pub ready: Long,
    /// Of those, episodes whose last still fetch failed.
    pub failed: Long,
    /// Of those, episodes with an upstream still not fetched yet.
    pub pending: Long,
    /// The reason code most failed fetches carry, or null when none failed.
    pub top_failure_reason: Option<String>,
}

/// A default template as Scryer ships it, which starting it again
/// restores.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayShippedTemplate")]
pub struct OverlayShippedTemplatePayload {
    /// The shipped SVG.
    pub svg: String,
    /// The countdown it ships with.
    pub countdown_style: PosterCountdownStyleValue,
}

/// Everything the overlay settings page shows.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayOverview")]
pub struct OverlayOverviewPayload {
    /// Render settings shared by every library.
    pub settings: OverlaySettingsPayload,
    /// Overlay enablement and template for every library.
    pub libraries: Vec<OverlayLibraryPayload>,
    /// The stored templates, by name, with each shape's default.
    pub templates: Vec<OverlayTemplatePayload>,
    /// Render progress across enabled libraries.
    pub counts: OverlayCountsPayload,
    /// Every built-in "leaving in N days" countdown style, the default
    /// first.
    pub countdown_styles: Vec<PosterCountdownStyleOptionPayload>,
    /// Highest `data-scryer-version` this server accepts.
    pub template_spec_version: i32,
    /// Every field a template may reference.
    pub template_fields: Vec<String>,
    /// Values the template preview can be set to.
    pub sample_options: OverlaySampleOptionsPayload,
    /// The library-wide pass in progress or queued.
    pub pass: OverlayPassPayload,
}

/// One value of a badge field: the token conditions match and the label
/// placeholders show.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlaySampleOption")]
pub struct OverlaySampleOptionPayload {
    /// The value conditions such as `data-scryer-if="hdr=dv"` match.
    pub token: String,
    /// The text the matching `_label` placeholder shows.
    pub label: String,
}

/// Every value each badge field can take, best first.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlaySampleOptions")]
pub struct OverlaySampleOptionsPayload {
    /// Values of `resolution` and `resolution_label`.
    pub resolutions: Vec<OverlaySampleOptionPayload>,
    /// Values of `hdr` and `hdr_label`.
    pub hdr: Vec<OverlaySampleOptionPayload>,
    /// Values of `audio_codec` and `audio_label`.
    pub audio: Vec<OverlaySampleOptionPayload>,
    /// Common values of `audio_channels`.
    pub audio_channels: Vec<String>,
    /// Values of `series_status` and `series_status_label`.
    pub series_status: Vec<OverlaySampleOptionPayload>,
    /// Values of `video_codec` and `video_codec_label`.
    pub video_codec: Vec<OverlaySampleOptionPayload>,
    /// Values of `source` and `source_label`.
    pub source: Vec<OverlaySampleOptionPayload>,
    /// Values of `frame_rate`; the label is the token.
    pub frame_rate: Vec<OverlaySampleOptionPayload>,
    /// Values of `aspect_ratio` and `aspect_ratio_label`.
    pub aspect_ratio: Vec<OverlaySampleOptionPayload>,
    /// Values of `streaming_original` and `streaming_original_label`.
    pub streaming_original: Vec<OverlaySampleOptionPayload>,
}

/// Result of checking a template without saving it.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayTemplateValidation")]
pub struct OverlayTemplateValidationPayload {
    /// Whether the template can be saved.
    pub valid: bool,
    /// Why the template was rejected; null when valid.
    pub error: Option<String>,
    /// The rejection's reason code, such as `OVERLAY_TEMPLATE_INVALID`;
    /// null when valid.
    pub error_reason: Option<String>,
}

/// Overlay enablement and template for one library.
#[derive(InputObject)]
#[graphql(name = "SetOverlayLibraryInput")]
pub struct SetOverlayLibraryInput {
    /// The library to change.
    pub library_id: ID,
    /// Whether posters in the library carry overlays.
    pub enabled: bool,
    /// Whether every episode with a file carries an overlay of its own.
    /// Omitted keeps the current value. Only series and anime libraries can
    /// switch it on (`OVERLAY_EPISODE_FACET_UNSUPPORTED` otherwise).
    pub episodes_enabled: Option<bool>,
    /// The poster template; null, or the default poster template's id,
    /// selects the default one.
    pub template_id: Option<ID>,
    /// The episode template, a template of shape `EPISODE`; null, or the
    /// default episode template's id, selects the default one and omitted
    /// keeps the current choice. Only series
    /// and anime libraries take one (`OVERLAY_EPISODE_FACET_UNSUPPORTED`
    /// otherwise); a poster template is refused with
    /// `OVERLAY_TEMPLATE_SHAPE_MISMATCH`.
    pub episode_template_id: MaybeUndefined<ID>,
}

/// New render settings, shared by every library.
#[derive(InputObject)]
#[graphql(name = "UpdateOverlaySettingsInput")]
pub struct UpdateOverlaySettingsInput {
    /// Seconds between safety-net passes.
    pub reconcile_interval_seconds: i64,
    /// Whether titles, seasons and episodes a lifecycle rule is about to
    /// delete show a "leaving in N days" badge. Omitted keeps the current
    /// value.
    pub show_deletion_dates: Option<bool>,
}

/// A custom template to create or replace.
#[derive(InputObject)]
#[graphql(name = "SaveOverlayTemplateInput")]
pub struct SaveOverlayTemplateInput {
    /// Null creates a new template.
    pub id: Option<ID>,
    /// The template's display name.
    pub name: String,
    /// The template SVG; it must pass validation.
    pub svg: String,
    /// What a new template is drawn on; `POSTER` when omitted. A saved
    /// template keeps its shape: naming another is refused with
    /// `OVERLAY_TEMPLATE_SHAPE_MISMATCH`.
    pub shape: Option<OverlayTemplateShapeValue>,
    /// The countdown the template draws; an episode template draws its
    /// landscape form. Omitted keeps a saved template's style and gives a
    /// new one the default.
    pub countdown_style: Option<PosterCountdownStyleValue>,
}

/// A draft template and the sample values to preview it with. Empty or
/// absent values leave that field unset, as for a title without the data.
#[derive(InputObject)]
#[graphql(name = "PreviewOverlayTemplateInput")]
pub struct PreviewOverlayTemplateInput {
    /// The draft template SVG.
    pub svg: String,
    /// A resolution token from `sampleOptions.resolutions`.
    pub resolution: Option<String>,
    /// An HDR token from `sampleOptions.hdr`.
    pub hdr: Option<String>,
    /// An audio token from `sampleOptions.audio`.
    pub audio: Option<String>,
    /// A layout from `sampleOptions.audioChannels`.
    pub audio_channels: Option<String>,
    /// Free text, as an edition would appear on a release.
    pub edition: Option<String>,
    /// A status token from `sampleOptions.seriesStatus`.
    pub series_status: Option<String>,
    /// A codec token from `sampleOptions.videoCodec`.
    pub video_codec: Option<String>,
    /// A source token from `sampleOptions.source`.
    pub source: Option<String>,
    /// Genre names, comma separated, primary first.
    pub genre: Option<String>,
    /// Days until a lifecycle rule deletes the title, from 0 (today) up to
    /// 9999. No countdown when null.
    pub lifecycle_days_left: Option<u32>,
    /// Draw on a poster from this kind of library: `movie`, `series` or
    /// `anime`. Any library when null.
    pub poster_facet: Option<String>,
    /// Keep drawing on this title's poster (from a previous preview's
    /// `posterTitleId`); a random one is picked when null. For an episode
    /// template, the episode.
    pub poster_title_id: Option<ID>,
    /// The template's shape; `POSTER` when omitted. An episode template is
    /// drawn on an episode still from a series or anime library.
    pub shape: Option<OverlayTemplateShapeValue>,
    /// The countdown the draft template draws, in its landscape form on an
    /// episode template. When omitted, the default template's of that
    /// shape.
    pub countdown_style: Option<PosterCountdownStyleValue>,
    /// True when the browser already shows the still of the episode in
    /// `posterTitleId` from an earlier preview, so only the template layer
    /// is sent back.
    pub still_shown: Option<bool>,
}

/// The sample values to draw the saved templates' list thumbnails with.
/// Empty or absent values leave that field unset.
#[derive(InputObject, Default)]
#[graphql(name = "OverlayTemplateThumbnailsInput")]
pub struct OverlayTemplateThumbnailsInput {
    /// A resolution token from `sampleOptions.resolutions`.
    pub resolution: Option<String>,
    /// An HDR token from `sampleOptions.hdr`.
    pub hdr: Option<String>,
    /// An audio token from `sampleOptions.audio`.
    pub audio: Option<String>,
    /// A layout from `sampleOptions.audioChannels`.
    pub audio_channels: Option<String>,
    /// Free text, as an edition would appear on a release.
    pub edition: Option<String>,
    /// A status token from `sampleOptions.seriesStatus`.
    pub series_status: Option<String>,
    /// A codec token from `sampleOptions.videoCodec`.
    pub video_codec: Option<String>,
    /// A source token from `sampleOptions.source`.
    pub source: Option<String>,
    /// Genre names, comma separated, primary first.
    pub genre: Option<String>,
}

/// A saved template drawn small for the template lists, or why it could
/// not be drawn.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayTemplateThumbnail")]
pub struct OverlayTemplateThumbnailPayload {
    /// The template.
    pub template_id: ID,
    /// The template's `contentHash` when it was drawn.
    pub content_hash: String,
    /// `data:image/webp;base64,...`, the template on a neutral background.
    /// Null when it could not be drawn.
    pub image: Option<String>,
    /// Why it could not be drawn.
    pub error: Option<String>,
    /// Stable reason code for `error`.
    pub error_reason: Option<String>,
}

/// A rendered template preview, or why it could not be rendered.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OverlayTemplatePreview")]
pub struct OverlayTemplatePreviewPayload {
    /// `data:image/webp;base64,...`, the template drawn on a poster; or,
    /// when `backgroundUrl` is set, the template alone on a transparent
    /// background. Null when the template or sample
    /// was rejected.
    pub image: Option<String>,
    /// The title poster to show under `image`, at the same size, when the
    /// library has no stored original to draw on. Null when `image` is the
    /// whole preview. For an episode template drawn as a layer, a
    /// `data:image/webp;base64,...` of the episode's still, null when the
    /// request said the browser already shows it.
    pub background_url: Option<String>,
    /// True when drawn on a poster from the library rather than a neutral
    /// placeholder. For an episode template, true when `image` is the
    /// template alone over an episode still.
    pub library_poster: bool,
    /// The title whose poster the preview is drawn on; pass it back as
    /// `posterTitleId` to keep the same poster while editing.
    pub poster_title_id: Option<ID>,
    /// That title's name.
    pub poster_title_name: Option<String>,
    /// Why the template or sample was rejected; null on success.
    pub error: Option<String>,
    /// The rejection's reason code, such as `OVERLAY_PREVIEW_FACET_UNKNOWN`;
    /// null on success.
    pub error_reason: Option<String>,
}

/// A public list and its Plex collection, which carries the list's name.
#[derive(SimpleObject, Clone)]
#[graphql(name = "PlexCollectionList")]
pub struct PlexCollectionListPayload {
    /// The list subscription.
    pub subscription_id: ID,
    /// The list's name, used as the collection's name in Plex.
    pub name: String,
    /// Whether the list is mirrored into Plex.
    pub enabled: bool,
    /// Titles on the list that are in the library.
    pub titles: i64,
    /// Plex items currently in the collection.
    pub pushed_items: i64,
    /// Plex items whose last collection change failed.
    pub failed_items: i64,
    /// One of those failures, if any.
    pub last_error: Option<String>,
    /// The list's provider, whose block of sort numbers it sits in.
    pub provider: String,
    /// The provider's block: 1 sorts as `!1000_`, 9 as `!9000_`.
    pub slot: Option<i32>,
    /// Place inside the provider's block, from 0, while mirrored.
    pub position: Option<i32>,
    /// The sort title Plex sorts the collection by, while mirrored.
    pub sort_title: Option<String>,
    /// Whether Scryer draws the collection's poster.
    pub poster_enabled: bool,
    /// The poster's colour as `#rrggbb`: the chosen one, else the provider's.
    pub poster_background: String,
    /// The poster's shortened label; null shows the list's name.
    pub poster_text: Option<String>,
    /// Whether Scryer has a logo for the provider.
    pub poster_logo_available: bool,
    /// Which logo is drawn: `provider`, `custom` (the uploaded image) or
    /// `none`.
    pub poster_logo_source: String,
    /// Whether an image has been uploaded for the list.
    pub poster_custom_logo: bool,
}

/// A collection poster design. `enabled` is ignored by the preview.
#[derive(InputObject, Clone)]
#[graphql(name = "PlexCollectionPosterInput")]
pub struct PlexCollectionPosterInput {
    /// The mirrored public list.
    pub subscription_id: ID,
    /// Whether Scryer draws the collection's poster.
    pub enabled: bool,
    /// `#rrggbb`; null or empty uses the provider's colour.
    pub background: Option<String>,
    /// A shorter label; null or empty shows the list's name.
    pub text: Option<String>,
    /// Which logo is drawn: `provider`, `custom` (the uploaded image) or
    /// `none`.
    pub logo_source: String,
}

/// A collection poster drawn for the editor.
#[derive(SimpleObject, Clone)]
#[graphql(name = "PlexCollectionPosterPreview")]
pub struct PlexCollectionPosterPreviewPayload {
    /// `data:image/webp;base64,...`; null when the design was rejected.
    pub image: Option<String>,
    /// Why the design was rejected; null on success.
    pub error: Option<String>,
    /// The rejection's reason code, when it has one.
    pub error_reason: Option<String>,
}
