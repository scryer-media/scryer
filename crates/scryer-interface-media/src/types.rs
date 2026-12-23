use async_graphql::{Enum, ID, InputObject, Json, SimpleObject};
use chrono::{DateTime, Utc};

pub use crate::conversions::{FromApplication, IntoApplication};
pub use scryer_interface_media_types::*;

/// Explicit scope for an on-demand score refresh. Exactly one selection kind is required.
#[derive(async_graphql::OneofObject)]
pub enum FileScoreSelectionInput {
    /// Media file IDs to evaluate, limited to 1000 selections.
    FileIds(Vec<ID>),
    /// Episode IDs whose live files should be evaluated, limited to 1000 selections.
    EpisodeIds(Vec<ID>),
    /// Season IDs whose live files should be evaluated, limited to 1000 selections.
    SeasonIds(Vec<ID>),
    /// Title IDs whose live files should be evaluated, limited to 1000 selections.
    TitleIds(Vec<ID>),
}

/// The saved title and the rename that moved its files.
#[derive(SimpleObject, Clone)]
pub struct SwitchLibraryNumberingPayload {
    /// The title with its new Library numbering.
    pub title: TitlePayload,
    /// The rename that was applied; null for a title without files.
    pub rename: Option<MediaRenameApplyPayload>,
}

/// A file moved to another of its title's quality profiles.
#[derive(SimpleObject, Clone)]
pub struct MoveMediaFileToQualityProfilePayload {
    /// The file as stored now: its quality profile, role and path.
    pub file: TitleMediaFilePayload,
    /// Where the file was before the move.
    pub previous_path: String,
    /// Key of the quality profile the file left; empty for the main one.
    pub previous_quality_profile_key: String,
    /// Whether the file is a primary file under its new quality profile. It
    /// arrives as an additional file where that profile already has one.
    pub arrived_as_primary: bool,
    /// Whether the file was a primary file under the quality profile it left,
    /// which then wants a file again.
    pub left_primary: bool,
}

/// Current-rule evaluation, separate from the score recorded on acquisition.
#[derive(SimpleObject, Clone)]
pub struct FileScoreEvaluationPayload {
    /// Score under the rules used by this saved evaluation.
    pub score: i32,
    /// UTC evaluation time in RFC 3339 format.
    pub evaluated_at: String,
    /// Whether the scoring inputs have changed since this evaluation.
    pub needs_refresh: bool,
    /// Whether scoring rules read the clock, so the saved score can age.
    pub time_sensitive: bool,
    /// Recorded contributions and rejections from this evaluation.
    pub entries: Vec<ScoreEvaluationEntryPayload>,
    /// Reasons the file failed the evaluated quality policy.
    pub rejection_codes: Vec<String>,
}

impl From<scryer_application::FileScoreEvaluationView> for FileScoreEvaluationPayload {
    fn from(view: scryer_application::FileScoreEvaluationView) -> Self {
        let evaluation = view.evaluation;
        Self {
            score: evaluation.score,
            evaluated_at: evaluation.evaluated_at,
            needs_refresh: view.stale,
            time_sensitive: evaluation.time_sensitive,
            entries: evaluation
                .entries
                .into_iter()
                .map(|entry| ScoreEvaluationEntryPayload {
                    code: entry.code,
                    delta: entry.delta,
                    kind: entry.kind,
                    source: entry.source,
                    origin: entry.origin,
                })
                .collect(),
            rejection_codes: evaluation.rejection_codes,
        }
    }
}

/// Session or restricted authentication result returned after authentication.
#[derive(SimpleObject, Clone)]
pub struct LoginPayload {
    /// Access token or short-lived MFA-enrollment token; clients must treat it as secret.
    pub token: String,
    /// Authenticated user summary without password or credential secrets.
    pub user: UserPayload,
    /// Token expiry as a UTC timestamp.
    pub expires_at: DateTime<Utc>,
    /// UTC time through which MFA verification remains fresh, or null when not verified.
    pub mfa_verified_until: Option<DateTime<Utc>>,
    /// UTC time through which account-security changes may be authorized.
    pub security_action_verified_until: Option<DateTime<Utc>>,
    /// True when the token can only complete MFA enrollment.
    pub mfa_enrollment_required: bool,
    /// True when the token can only replace an administrator-provided temporary password.
    pub password_change_required: bool,
    /// Whether the session was requested to persist.
    pub persist_session: bool,
}

/// Result of the operator's first-run authentication decision.
#[derive(SimpleObject)]
pub struct InitialAuthenticationPayload {
    /// Whether the initial authentication decision is durably complete.
    pub completed: bool,
    /// Login tokens for password authentication; null when authentication is disabled.
    pub login: Option<LoginPayload>,
    /// Whether the saved network choice takes effect only after a restart.
    pub restart_required_for_bind: bool,
    /// Whether the network choice was not saved because SCRYER_BIND sets the address.
    pub bind_ignored_because_pinned: bool,
}

/// Result of completing MFA enrollment during login.
#[derive(SimpleObject, Clone)]
pub struct LoginMfaEnrollmentCompletePayload {
    /// Updated TOTP status without the shared secret.
    pub status: TotpStatusPayload,
    /// Newly generated one-time recovery codes.
    pub recovery_codes: Vec<String>,
    /// Authenticated login payload issued after enrollment completes.
    pub login: LoginPayload,
}

/// Result of completing passkey enrollment during a restricted login enrollment session.
#[derive(SimpleObject, Clone)]
pub struct LoginPasskeyEnrollmentCompletePayload {
    /// Registered passkey summary.
    pub passkey: PasskeySummaryPayload,
    /// Authenticated login payload issued after enrollment completes.
    pub login: LoginPayload,
}

/// A group a user belongs to, from one source.
#[derive(SimpleObject, Clone)]
#[graphql(complex)]
pub struct UserGroupMembershipPayload {
    /// ID of the group.
    pub group_id: ID,
    /// Name of the group.
    pub group_name: String,
    /// Where this membership comes from.
    pub source: GroupMembershipSourcePayload,
}

/// User summary with authorization and credential-presence flags, never credential values.
#[derive(SimpleObject, Clone)]
#[graphql(complex)]
pub struct UserPayload {
    /// ID of the user.
    pub id: ID,
    /// Login username.
    pub username: String,
    /// Whether password or external login is enabled.
    pub login_enabled: bool,
    /// Whether this is the default administrator account.
    pub is_default_admin: bool,
    /// Whether a password is configured, without revealing it.
    pub has_password: bool,
    /// Whether a local password must be replaced before the next local-password session is full.
    pub password_change_required: bool,
    /// Whether MFA is configured, without revealing its secret.
    pub has_mfa: bool,
    /// Whether a passkey is configured.
    pub has_passkey: bool,
    /// Local or externally provisioned account origin.
    pub account_kind: UserAccountKindValue,
    /// Application-wide permissions granted to the user.
    pub app_permissions: Vec<AppPermissionValue>,
    /// Library-specific permission grants.
    pub library_permissions: Vec<UserLibraryPermissionGrantPayload>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Catalog metadata, monitoring settings, and media identity for a title.
pub struct TitlePayload {
    /// Stable title identifier.
    pub id: ID,
    /// Identifier of the library containing this title.
    pub library_id: ID,
    /// Display title from the catalog metadata.
    pub name: String,
    /// Media facet that determines the title's domain, such as movie or series.
    pub facet: MediaFacetValue,
    /// Whether acquisition and monitoring are enabled for the title.
    pub monitored: bool,
    /// The title's labels followed by its settings and anime facts as
    /// reserved `scryer:` entries, in a fixed order.
    #[graphql(
        deprecation = "Read `labels` and the typed settings fields instead; settings are no longer stored as tags."
    )]
    pub tags: Vec<String>,
    /// Operator labels from the title tag registry, in the title's order.
    pub labels: Vec<String>,
    /// Languages the title's searches use instead of its library's, or null
    /// when it inherits them. An empty list searches in no language.
    pub search_languages: Option<Vec<String>>,
    /// Extra names the title is searched and matched by, in order.
    pub search_aliases: Vec<String>,
    /// The title's MyAnimeList score, or null when unknown or not anime.
    pub mal_score: Option<f64>,
    /// The anime media type metadata reports, or null when it reports none.
    pub anime_media_type: Option<AnimeMediaTypeValue>,
    /// The anime airing status metadata reports, or null when it reports none.
    pub anime_status: Option<AnimeStatusValue>,
    /// External catalog identifiers attached to the title.
    pub external_ids: Vec<ExternalIdPayload>,
    /// Time when the title record was created, in UTC.
    pub created_at: DateTime<Utc>,
    /// Release year, when catalog metadata supplies one.
    pub year: Option<i32>,
    /// Plot or synopsis text, or null before metadata provides it.
    pub overview: Option<String>,
    /// Proxied poster URL, or null when no poster source is available.
    pub poster_url: Option<String>,
    /// Poster source URL exposed alongside `poster_url`, or null when unavailable.
    pub poster_source_url: Option<String>,
    /// Proxied background URL, or null when no background source is available.
    pub background_url: Option<String>,
    /// Background source URL exposed alongside `background_url`, or null when unavailable.
    pub background_source_url: Option<String>,
    /// Normalized title used for ordering, or null when not computed.
    pub sort_title: Option<String>,
    /// Stable URL-friendly title key, or null when not assigned.
    pub slug: Option<String>,
    /// IMDb identifier, or null when the title has no IMDb match.
    pub imdb_id: Option<String>,
    /// Runtime in minutes, or null when unknown.
    pub runtime_minutes: Option<i32>,
    /// Catalog popularity score, or null when unavailable.
    pub popularity: Option<f64>,
    /// Canonical genre and theme tags resolved from source metadata.
    pub canonical_tags: Vec<CanonicalMediaTagPayload>,
    /// Catalog content status, or null before metadata provides it.
    pub content_status: Option<String>,
    /// Original content language code, or null when unknown.
    pub language: Option<String>,
    /// First air date as a calendar date, or null when unavailable.
    pub first_aired: Option<Date>,
    /// Broadcasting network, or null when unknown.
    pub network: Option<String>,
    /// Production studio, or null when unknown.
    pub studio: Option<String>,
    /// Production country, or null when unknown.
    pub country: Option<String>,
    /// Alternate title strings from catalog metadata.
    pub aliases: Vec<String>,
    /// Alternate titles with their source language and country, when known.
    pub tagged_aliases: Vec<TitleAliasPayload>,
    /// Language used for the latest metadata fetch, or null when not recorded.
    pub metadata_language: Option<String>,
    /// Time of the latest metadata fetch in UTC, or null before a fetch completes.
    pub metadata_fetched_at: Option<DateTime<Utc>>,
    /// Explicit minimum availability override, or null for legacy Announced behavior.
    pub min_availability: Option<String>,
    /// Identifier of the selected quality profile, or null when the title uses no profile.
    pub quality_profile_id: Option<ID>,
    /// Identifier of the root folder that stores this title's files.
    pub root_folder_id: ID,
    /// Monitoring mode, or null when no explicit mode is configured.
    pub monitor_type: Option<MonitorTypeValue>,
    /// Whether episodic files use season directories, or null when unset.
    pub use_season_folders: Option<bool>,
    /// Whether specials are monitored, or null when unset.
    pub monitor_specials: Option<bool>,
    /// Whether movies between seasons are included, or null when unset.
    pub inter_season_movies: Option<bool>,
    /// Policy for filler episodes, or null when unset.
    pub filler_policy: Option<FillerPolicyValue>,
    /// Policy for recap episodes, or null when unset.
    pub recap_policy: Option<RecapPolicyValue>,
    /// Which episode numbering this title's releases are read in, or null when
    /// the title follows the default (`AUTO`).
    pub release_numbering: Option<ReleaseNumberingValue>,
    /// How this title's episodes are laid out in the library, or null when
    /// the title follows the default (`OFFICIAL`).
    pub library_numbering: Option<LibraryNumberingValue>,
    /// Whether SMG serves a community layout for this title, so
    /// `libraryNumbering: COMMUNITY` lays any episode out differently. False
    /// means the community layout is the same as the official one.
    pub community_layout_available: bool,
    /// Whether this title's files are known to follow its library layout:
    /// a rename put every laid-out file in place, the title had no files
    /// when it switched to `COMMUNITY`, or its first scan found its files
    /// already named that way. False while a rename is pending, and always
    /// false for a title on `OFFICIAL` numbering.
    pub library_layout_applied: bool,
}

#[derive(SimpleObject, Clone)]
/// Alternate title metadata associated with a catalog title.
pub struct TitleAliasPayload {
    /// Alternate title text.
    pub name: String,
    /// Language code for this title, or an empty string when unknown.
    pub language: String,
    /// Country code associated with this title, or null when unknown.
    pub country: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Effective movie release-date availability under this instance's policy.
pub struct MovieAvailabilityPayload {
    /// `available`, `waiting`, or `unknown`.
    pub status: String,
    /// Effective calendar date after applying the configured offset.
    pub effective_date: Option<String>,
    /// Whether the effective date is an estimate rather than a home release
    /// date for the configured market: a theatrical date plus 90 days, or a
    /// date taken from another market.
    pub estimated: bool,
    /// Stable reason code for waiting or unknown state.
    pub reason: String,
    /// ISO-3166-1 alpha-2 market used for the dates.
    pub market: String,
    /// Effective minimum-availability threshold.
    pub minimum_availability: String,
}

#[derive(SimpleObject, Clone)]
/// One external rating source and its normalized score.
pub struct TitleExternalRatingPayload {
    /// Rating provider name.
    pub source: String,
    /// Provider rating value before normalization, or null when absent.
    pub value: Option<f64>,
    /// Provider score on its native scale, or null when absent.
    pub score: Option<f64>,
    /// Score normalized to the shared comparison scale.
    pub normalized: f64,
    /// Number of votes reported by the provider, or null when absent.
    pub votes: Option<i32>,
    /// Provider page for this rating.
    pub url: String,
}

#[derive(SimpleObject, Clone)]
/// Combined title rating and the sources that contributed it.
pub struct TitleRatingPayload {
    /// Combined rating, or null when no source supplied one.
    pub rating: Option<f64>,
    /// Names of rating sources included in the combined value.
    pub rating_sources: Vec<String>,
    /// Per-provider ratings used to calculate or explain the combined value.
    pub external_ratings: Vec<TitleExternalRatingPayload>,
}

#[derive(SimpleObject, Clone)]
/// One cast or crew credit cached from the title's last metadata hydration.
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
/// Fields supported when sorting the title catalog.
pub enum TitleCatalogSortKeyValue {
    /// Sort by display title.
    Title,
    /// Sort by library name.
    Library,
    /// Sort by monitored status.
    Monitored,
    /// Sort by the quality of the title's media; ascending runs from lowest to highest resolution.
    Quality,
    /// Sort by the name of the title's effective quality profile.
    Profile,
    /// Sort by episode count.
    Episodes,
    /// Sort by content status.
    Status,
    /// Sort by managed file size.
    Size,
    /// Sort by title creation time.
    Added,
    /// Sort by release year.
    Year,
    /// Sort by runtime in minutes.
    Runtime,
    /// Sort by root folder.
    Root,
    /// Sort by catalog popularity.
    Popularity,
    /// Sort by media resolution.
    MediaResolution,
    /// Sort by HDR format.
    MediaHdr,
    /// Sort by audio codec.
    MediaAudioCodec,
    /// Sort by the combined Scryer rating.
    RatingScryer,
    /// Sort by IMDb rating.
    RatingImdb,
    /// Sort by Rotten Tomatoes rating.
    RatingRottenTomatoes,
    /// Sort by Popcornmeter rating.
    RatingPopcornmeter,
    /// Sort by Metacritic critic rating.
    RatingMetacritic,
    /// Sort by Metacritic user rating.
    RatingMetacriticUser,
    /// Sort by Letterboxd rating.
    RatingLetterboxd,
    /// Sort by TMDB rating.
    RatingTmdb,
    /// Sort by TVDB rating.
    RatingTvdb,
    /// Sort by Trakt rating.
    RatingTrakt,
    /// Sort by MyAnimeList rating.
    RatingMyanimelist,
    /// Sort by AniList rating.
    RatingAnilist,
    /// Sort by AniDB rating.
    RatingAnidb,
    /// Sort by MDBList rating.
    RatingMdblist,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Broad content lifecycle states used by title catalog filters.
pub enum TitleCatalogContentStatusValue {
    /// Content is still being released.
    Continuing,
    /// Content has finished releasing.
    Ended,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How much of a title is on disk.
pub enum TitleCatalogPresenceValue {
    /// Nothing usable is on disk.
    Missing,
    /// Something is on disk and the run is not finished.
    Partial,
    /// Everything monitored is on disk.
    Complete,
}

#[derive(InputObject, Clone)]
/// Ordering applied to a title catalog page.
pub struct TitleCatalogSortInput {
    /// Field used for ordering.
    pub key: TitleCatalogSortKeyValue,
    /// Ascending or descending direction; omitted or null defaults to ascending.
    pub direction: Option<SortDirectionValue>,
}

#[derive(InputObject, Clone, Default)]
/// Optional predicates for narrowing a title catalog page.
pub struct TitleCatalogFilterInput {
    /// Restrict results to monitored or unmonitored titles; null leaves both included.
    pub monitored: Option<bool>,
    /// Restrict results to these content statuses; null leaves all statuses included.
    pub content_statuses: Option<Vec<TitleCatalogContentStatusValue>>,
    /// Restrict results to titles stored under these root folder IDs; null leaves all roots included.
    pub root_folder_ids: Option<Vec<ID>>,
    /// Restrict results to titles having one of these canonical genre tag keys; null leaves all genres included.
    pub genre_tag_keys: Option<Vec<String>>,
    /// Restrict results to titles having one of these canonical theme tag keys; null leaves all themes included.
    pub theme_tag_keys: Option<Vec<String>>,
    /// Restrict results to titles carrying at least one of these user-defined tag labels; null or empty leaves all titles included. Labels are normalized the way the tag registry stores them, and reserved `scryer:` entries are rejected.
    pub tags: Option<Vec<String>>,
    /// Inclusive lower bound for release year; null imposes no lower bound.
    pub minimum_year: Option<i32>,
    /// Inclusive upper bound for release year; null imposes no upper bound.
    pub maximum_year: Option<i32>,
    /// Minimum combined rating on the catalog rating scale; null imposes no rating bound.
    pub minimum_rating: Option<f64>,
    /// Restrict results to these file-presence states, any-of; null or empty keeps every title.
    pub presences: Option<Vec<TitleCatalogPresenceValue>>,
    /// Keep titles holding a file whose scan failed or that needs review when true, and titles holding none when false; null keeps both.
    pub needs_attention: Option<bool>,
    /// Restrict results to these title IDs; null or empty keeps every title. Lets a client refresh a few titles under its other filters without reloading the whole list.
    pub title_ids: Option<Vec<ID>>,
    /// Drop titles having any of these canonical genre tag keys.
    pub exclude_genre_tag_keys: Option<Vec<String>>,
    /// Drop titles having any of these canonical theme tag keys.
    pub exclude_theme_tag_keys: Option<Vec<String>>,
    /// Drop titles carrying any of these user-defined tag labels, normalized like `tags`.
    pub exclude_tags: Option<Vec<String>>,
    /// Drop titles in any of these content statuses.
    pub exclude_content_statuses: Option<Vec<TitleCatalogContentStatusValue>>,
    /// Rating conditions, each on one source's own scale. Combined with `ratingsMatch`.
    pub ratings: Option<Vec<TitleCatalogRatingConditionInput>>,
    /// Whether a title must pass every rating condition or any one; null means ALL.
    pub ratings_match: Option<TitleCatalogMatchValue>,
    /// Let a title that a condition's source has not rated pass that condition; null or false fails it.
    pub ratings_include_unrated: Option<bool>,
    /// Include and exclude lists over stored values such as language, country or release group. Conditions are ANDed.
    pub values: Option<Vec<TitleCatalogValueConditionInput>>,
    /// Date conditions, ANDed.
    pub dates: Option<Vec<TitleCatalogDateConditionInput>>,
    /// The viewer's clock offset from UTC in minutes, east positive, less
    /// than a day either way. Relative date conditions count from the
    /// viewer's today, and the added date is judged by the viewer's days.
    /// Null reads UTC.
    pub utc_offset_minutes: Option<i32>,
    /// Text conditions, ANDed. Matching ignores case.
    pub texts: Option<Vec<TitleCatalogTextConditionInput>>,
    /// Size and count conditions, ANDed.
    pub numbers: Option<Vec<TitleCatalogNumberConditionInput>>,
    /// Keep series whose numbered seasons are monitored to any of these extents.
    pub seasons_monitored: Option<Vec<TitleCatalogMonitoredShareValue>>,
    /// Keep series whose episodes are monitored to any of these extents.
    pub episodes_monitored: Option<Vec<TitleCatalogMonitoredShareValue>>,
    /// Keep series with a monitored, numbered season that holds no episode file when true, and the rest when false; null keeps both.
    pub has_missing_season: Option<bool>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What kind of episode a calendar entry is, from its stored season and episode numbers.
pub enum CalendarEntryKindValue {
    /// Season 1, episode 1.
    SeriesPremiere,
    /// Episode 1 of a numbered season.
    SeasonPremiere,
    /// The last stored episode of a numbered season, once a later season
    /// has an episode or the title has ended.
    SeasonFinale,
    /// An episode of season 0.
    Special,
}

#[derive(InputObject, Clone)]
/// A text match on an episode's own title. Matching ignores case.
pub struct CalendarTextConditionInput {
    /// How the episode title compares with `value`.
    pub operator: TitleCatalogTextOperatorValue,
    /// The text compared.
    pub value: String,
}

#[derive(InputObject, Clone, Default)]
/// Optional predicates for narrowing the calendar. They change what the calendar shows, never the calendar feed.
pub struct CalendarFilterInput {
    /// Conditions on each entry's title, the ones the catalog takes. `titleIds` and `rootFolderIds` are accepted as on the catalog.
    pub title_filter: Option<TitleCatalogFilterInput>,
    /// Keep entries of any of these kinds; null or empty keeps every kind. Movies have no kind, so any kind here leaves them out.
    pub kinds: Option<Vec<CalendarEntryKindValue>>,
    /// Drop entries of any of these kinds.
    pub exclude_kinds: Option<Vec<CalendarEntryKindValue>>,
    /// Conditions on an episode's own title, ANDed. A movie has no episode title, so it passes only the negated operators.
    pub episode_title: Option<Vec<CalendarTextConditionInput>>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What a wanted item is.
pub enum WantedItemTypeValue {
    /// A movie, including a movie that belongs to a series.
    Movie,
    /// An episode of a numbered season.
    Episode,
    /// An episode of season 0.
    Special,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A stored value a catalog can include or exclude titles by.
pub enum TitleCatalogValueFieldValue {
    /// The title's original language code, such as `jpn`.
    OriginalLanguage,
    /// The title's country of origin.
    Country,
    /// The movie's studio.
    Studio,
    /// The series' network.
    Network,
    /// A US certification, such as `PG-13` or `TV-MA`.
    AgeRating,
    /// The movie's minimum availability: `announced`, `in_cinemas` or `released`.
    MinimumAvailability,
    /// The effective quality profile ID.
    QualityProfile,
    /// The release group of any live primary file.
    ReleaseGroup,
    /// The resolution of any live primary file, such as `2160P`.
    Resolution,
    /// The HDR format of any live primary file; `SDR` matches a file with none.
    HdrFormat,
    /// The audio codec of any live primary file.
    AudioCodec,
}

#[derive(InputObject, Clone)]
/// Any-of and none-of lists over one stored value. Matching ignores case.
pub struct TitleCatalogValueConditionInput {
    /// The value compared.
    pub field: TitleCatalogValueFieldValue,
    /// Keep titles holding any of these; null or empty keeps every title.
    pub include: Option<Vec<String>>,
    /// Drop titles holding any of these.
    pub exclude: Option<Vec<String>>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A stored date a catalog can filter on.
pub enum TitleCatalogDateKindValue {
    /// Any stored release date: first aired, digital, and the movie release date lists.
    Release,
    /// The digital release date.
    DigitalRelease,
    /// The first air date.
    FirstAired,
    /// Any episode's air date.
    EpisodeAired,
    /// When the title was added to the library.
    Added,
}

#[derive(InputObject, Clone)]
/// One date condition.
pub struct TitleCatalogDateConditionInput {
    /// The date compared.
    pub kind: TitleCatalogDateKindValue,
    /// How days are picked.
    pub operator: TitleCatalogDateOperatorValue,
    /// Day count for the relative operators.
    pub days: Option<i32>,
    /// A `YYYY-MM-DD` day for `BEFORE`, `AFTER` and `BETWEEN`.
    pub date: Option<String>,
    /// The last `YYYY-MM-DD` day for `BETWEEN`.
    pub end_date: Option<String>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A stored text a catalog can match.
pub enum TitleCatalogTextFieldValue {
    /// The title's name.
    Title,
    /// The title's folder path.
    Path,
    /// The release group of any live primary file.
    ReleaseGroup,
    /// The file name of any live primary file.
    FileName,
}

#[derive(InputObject, Clone)]
/// One text condition. A file field matches when any live primary file matches; its negations keep titles where no file matches.
pub struct TitleCatalogTextConditionInput {
    /// The text compared.
    pub field: TitleCatalogTextFieldValue,
    /// How it is compared.
    pub operator: TitleCatalogTextOperatorValue,
    /// The value compared against.
    pub value: String,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A size or count a catalog can compare.
pub enum TitleCatalogNumberFieldValue {
    /// Bytes of the title's live primary files.
    SizeOnDisk,
    /// Runtime in minutes.
    Runtime,
    /// Numbered seasons, specials left out.
    SeasonCount,
    /// Episodes on disk over episodes expected, as a percentage.
    EpisodeProgress,
    /// Bytes of live primary episode files per episode they cover.
    AverageEpisodeSize,
    /// The minimum age the content ratings imply: the US rating's, else the first one that gives an age.
    MinimumAge,
    /// The US certification's level: 0 for G, TV-Y, TV-Y7 and TV-G; 1 for PG and TV-PG; 2 for PG-13 and TV-14; 3 for R; 4 for NC-17 and TV-MA.
    CertificationLevel,
}

#[derive(InputObject, Clone)]
/// One size or count condition.
pub struct TitleCatalogNumberConditionInput {
    /// The number compared.
    pub field: TitleCatalogNumberFieldValue,
    /// How it is compared.
    pub operator: TitleCatalogNumberOperatorValue,
    /// The bound: bytes for sizes, minutes for runtime, a percentage for progress, years for an age, a level for a certification.
    pub value: f64,
    /// Upper bound for `BETWEEN`.
    pub maximum: Option<f64>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How much of a series is monitored.
pub enum TitleCatalogMonitoredShareValue {
    /// Every one is monitored.
    All,
    /// Some are monitored and some are not.
    Some,
    /// None is monitored.
    None,
}

#[derive(SimpleObject, Clone)]
/// Available canonical tag filters and the observed release-year range.
pub struct TitleCatalogFilterOptionsPayload {
    /// Genre tag options available to the current catalog scope.
    pub genres: Vec<CanonicalTagFilterOptionPayload>,
    /// Theme tag options available to the current catalog scope.
    pub themes: Vec<CanonicalTagFilterOptionPayload>,
    /// Lowest observed release year, or null when no title has a year.
    pub minimum_year: Option<i32>,
    /// Highest observed release year, or null when no title has a year.
    pub maximum_year: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// A quality profile a catalog title in scope can resolve to.
pub struct TitleCatalogQualityProfileOptionPayload {
    /// Quality profile ID, the value the catalog quality profile filter takes.
    pub id: ID,
    /// Quality profile display name.
    pub name: String,
}

#[derive(SimpleObject, Clone)]
/// A page of catalog titles with counts and managed storage usage.
pub struct TitleCatalogPayload {
    /// Titles in the requested page, in the requested stable sort order.
    pub items: Vec<TitlePayload>,
    /// Whether another page exists after the current page.
    pub has_more: bool,
    /// Number of titles matching the filters across all pages.
    pub total_count: i32,
    /// Counts for the standard monitored and content-status facets.
    pub filter_counts: TitleCatalogFilterCountsPayload,
    /// Total managed media bytes represented by the matching catalog scope.
    pub managed_bytes: Long,
}

#[derive(SimpleObject, Clone)]
/// Counts for common title catalog filter facets.
pub struct TitleCatalogFilterCountsPayload {
    /// Number of matching titles before the facet is applied.
    pub all: i32,
    /// Number of matching monitored titles.
    pub monitored: i32,
    /// Number of matching unmonitored titles.
    pub unmonitored: i32,
    /// Number of matching continuing titles.
    pub continuing: i32,
    /// Number of matching ended titles.
    pub ended: i32,
    /// Number of matching titles with nothing on disk.
    pub missing: i32,
    /// Number of matching titles with something on disk and a run unfinished.
    pub partial: i32,
    /// Number of matching titles with everything monitored on disk.
    pub complete: i32,
    /// Number of matching titles holding a file that needs a person.
    pub needs_attention: i32,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// An ordered season, collection, or other grouped set of episodes for a title.
pub struct CollectionPayload {
    /// Stable collection identifier.
    pub id: ID,
    /// Identifier of the title owning this collection.
    pub title_id: ID,
    /// Collection kind, such as a season or special grouping.
    pub collection_type: CollectionTypeValue,
    /// Domain-specific collection index, preserved as text for non-numeric values.
    pub collection_index: String,
    /// Human-readable collection label, or null when unavailable.
    pub label: Option<String>,
    /// Ordered path used to place this collection among its parent collections, or null when absent.
    pub ordered_path: Option<String>,
    /// Narrative ordering value, or null when the source does not provide one.
    pub narrative_order: Option<String>,
    /// First episode number in the collection, or null when no episode number is known.
    pub first_episode_number: Option<String>,
    /// Last episode number in the collection, or null when no episode number is known.
    pub last_episode_number: Option<String>,
    /// Whether acquisition and monitoring are enabled for this collection.
    pub monitored: bool,
    /// Time when the collection record was created, in UTC.
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// Result of changing a collection's monitored state.
pub struct SetCollectionMonitoredPayload {
    /// Identifier of the collection that was updated.
    pub id: ID,
    /// The resulting monitored state.
    pub monitored: bool,
    /// Episodes in the collection after the monitoring change.
    pub episodes: Vec<EpisodePayload>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Persisted movie metadata.
pub struct MovieEntityPayload {
    #[graphql(skip)]
    pub permission_title_id: ID,
    /// Stable movie identifier.
    pub id: ID,
    /// Movie title.
    pub title: String,
    /// URL-friendly movie key, or null when unavailable.
    pub slug: Option<String>,
    /// Release year, or null when unknown.
    pub year: Option<i32>,
    /// Plot or synopsis text, or null before metadata provides it.
    pub overview: Option<String>,
    /// Poster URL, or null when no poster source is available.
    pub poster_url: Option<String>,
    /// Runtime in minutes, or null when unknown.
    pub runtime_minutes: Option<i32>,
    /// Catalog content status, or null when unavailable.
    pub content_status: Option<String>,
    /// IMDb identifier, or null when unmatched.
    pub imdb_id: Option<String>,
    /// TVDB identifier, or null when unmatched.
    pub tvdb_id: Option<String>,
    /// TMDB identifier, or null when unmatched.
    pub tmdb_id: Option<String>,
    /// MyAnimeList identifier, or null when unmatched.
    pub mal_id: Option<String>,
    /// AniDB identifier, or null when unmatched.
    pub anidb_id: Option<String>,
    /// Aggregated ratings cached during the movie's latest metadata hydration.
    pub ratings: TitleRatingPayload,
}

#[derive(SimpleObject, Clone)]
/// One film tracked twice: as a series movie of a show and as a movie title,
/// matched by TMDB movie id.
pub struct SameFilmPairingPayload {
    /// TMDB movie id both sides carry.
    pub tmdb_id: String,
    /// Series-movie link that tracks the film inside the show.
    pub series_movie_link_id: ID,
    /// Show that holds the series movie.
    pub series_title_id: ID,
    /// Name of the show.
    pub series_title_name: String,
    /// Facet of the show.
    pub series_title_facet: MediaFacetValue,
    /// Movie title that tracks the same film, or null before the movie is added.
    pub movie_title_id: Option<ID>,
    /// Name of the movie title, or null before the movie is added.
    pub movie_title_name: Option<String>,
    /// Facet of the movie title, or null before the movie is added.
    pub movie_title_facet: Option<MediaFacetValue>,
    /// The shared file record when the two sides are paired to share one file, or null when they are not.
    pub file_link: Option<FilmFileLinkPayload>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Whether a paired film's two names share one file.
pub enum FilmFileLinkStateValue {
    /// Both names hold one file, and imports into either follow into the other.
    Linked,
    /// The pair is kept but its names no longer share a file; see `reason`.
    Broken,
}

#[derive(SimpleObject, Clone)]
/// A series movie and the movie title of the same film, paired to share one file through a hard link.
pub struct FilmFileLinkPayload {
    /// Whether the two names share one file.
    pub state: FilmFileLinkStateValue,
    /// Why the pair is broken, as a `FILM_LINK_*` code, or null while linked.
    pub reason: Option<String>,
    /// When the pair was last linked, or null when never.
    pub linked_at: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// A movie's placement and continuity metadata within a series.
pub struct SeriesMovieLinkPayload {
    /// Stable series-movie link identifier.
    pub id: ID,
    /// Movie metadata referenced by this link.
    pub movie: MovieEntityPayload,
    /// Narrative position within the series, or null when unknown.
    pub narrative_order: Option<String>,
    /// Season after which the movie is placed, or null when not applicable.
    pub after_season: Option<i32>,
    /// Season before which the movie is placed, or null when not applicable.
    pub before_season: Option<i32>,
    /// Linked episode identifier, or null when this link has no episode anchor.
    pub linked_episode_id: Option<ID>,
    /// Continuity classification, or null when not determined.
    pub continuity_status: Option<String>,
    /// Form of the movie in the series chronology, or null when not determined.
    pub movie_form: Option<String>,
    /// Short explanation of the placement signals, or null when unavailable.
    pub signal_summary: Option<String>,
    /// Explicit operator monitoring choice, or null when title policy manages this link.
    pub monitoring_override: Option<bool>,
    /// Whether current metadata still reports this series-movie relationship.
    pub metadata_active: bool,
    /// Whether acquisition and monitoring are enabled for this link.
    pub monitored: bool,
    /// User tags applied to this series movie. Defined in the title-tag registry and stored on the link, not on the series title.
    pub tags: Vec<String>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Episode identity, schedule metadata, flags, and media readiness fields.
pub struct EpisodePayload {
    /// Stable episode identifier.
    pub id: ID,
    /// Identifier of the title containing this episode.
    pub title_id: ID,
    /// Identifier of the containing collection, or null when not assigned.
    pub collection_id: Option<ID>,
    /// Episode kind, such as regular, special, filler, or recap.
    pub episode_type: EpisodeTypeValue,
    /// Season-relative episode number, or null when unknown.
    pub episode_number: Option<String>,
    /// Season number, or null when the source does not provide one.
    pub season_number: Option<String>,
    /// Display label for the episode number, or null before metadata is available.
    pub episode_label: Option<String>,
    /// Episode title, or null before metadata is available.
    pub title: Option<String>,
    /// Episode synopsis, or null before metadata is available.
    pub overview: Option<String>,
    /// Air date as a calendar date without a time zone, or null when unknown.
    pub air_date: Option<Date>,
    /// Duration in seconds, or null when media or metadata has not supplied it.
    pub duration_seconds: Option<i64>,
    /// Whether more than one audio stream is present in the available media.
    pub has_multi_audio: bool,
    /// Whether at least one subtitle stream is present in the available media.
    pub has_subtitle: bool,
    /// Whether the episode is classified as filler.
    pub is_filler: bool,
    /// Whether the episode is classified as recap.
    pub is_recap: bool,
    /// Absolute episode number, or null when unknown.
    pub absolute_number: Option<String>,
    /// Season the title's library layout places this episode in, or null
    /// when it is laid out under `seasonNumber`.
    pub layout_season_number: Option<i32>,
    /// Episode number inside `layoutSeasonNumber`, or null when the episode
    /// is laid out under `episodeNumber`.
    pub layout_episode_number: Option<i32>,
    /// Name of the layout season, such as a community entry's title, or null
    /// when unknown or when the episode has no layout.
    pub layout_season_name: Option<String>,
    /// Proxied episode image URL, or null when no image source is available.
    pub image_url: Option<String>,
    /// Whether acquisition and monitoring are enabled for this episode.
    pub monitored: bool,
    /// Time when the episode record was created, in UTC.
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// One media file as the media-file page lists it, with the title and episode
/// it belongs to. A file covering several episodes is one row.
pub struct LibraryMediaFileRowPayload {
    /// Stable media file identifier.
    pub id: ID,
    /// Identifier of the title owning this file.
    pub title_id: ID,
    /// Name of the title owning this file.
    pub title_name: String,
    /// Release year of the title, or null when unknown.
    pub title_year: Option<i32>,
    /// Identifier of the library holding the title.
    pub library_id: ID,
    /// Media facet of the title.
    pub facet: MediaFacetValue,
    /// Lowest-numbered episode this file covers, or null when it covers none.
    pub episode_id: Option<ID>,
    /// Season number of that episode, or null when unknown.
    pub season_number: Option<String>,
    /// Number of that episode within its season, or null when unknown.
    pub episode_number: Option<String>,
    /// Title of that episode, or null when unknown.
    pub episode_title: Option<String>,
    /// How many episodes this file covers; 0 for a movie or an unassigned file.
    pub episode_count: i32,
    /// File role.
    pub role: MediaFileRoleValue,
    /// Absolute path to the media file; the file name alone for a caller without privileged library access.
    pub file_path: String,
    /// File size in bytes.
    pub size_bytes: Long,
    /// Human-readable quality label, or null before quality is known.
    pub quality_label: Option<String>,
    /// Parsed release group, or null when unavailable.
    pub release_group: Option<String>,
    /// Language codes reported for audio streams.
    pub audio_languages: Vec<String>,
    /// Codec discovered by media analysis, or null until a scan supplies it.
    pub video_codec: Option<String>,
    /// Video width in pixels, or null until a scan supplies it.
    pub video_width: Option<i32>,
    /// Video height in pixels, or null until a scan supplies it.
    pub video_height: Option<i32>,
    /// HDR format reported by the scan, or null when absent or not scanned.
    pub video_hdr_format: Option<String>,
    /// Audio codec reported by the scan, or null until known.
    pub audio_codec: Option<String>,
    /// Number of audio channels, or null until known.
    pub audio_channels: Option<i32>,
    /// Name of the quality profile the file is held under, or null when none resolves.
    pub quality_profile_name: Option<String>,
    /// Time when the file record was created, in UTC.
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// Offset-paginated media-file connection.
pub struct LibraryMediaFileConnectionPayload {
    /// Files in the requested page; empty means no files matched.
    pub items: Vec<LibraryMediaFileRowPayload>,
    /// Total matching files before pagination.
    pub total_count: i32,
    /// Combined size of every matching file, in bytes.
    pub total_size_bytes: Long,
}

#[derive(SimpleObject, Clone)]
/// Values present among the media files of a scope, for the media-file page's filters.
pub struct LibraryMediaFileFilterOptionsPayload {
    /// Distinct quality labels, best first; at most 500.
    pub quality_labels: Vec<String>,
    /// Distinct release groups in name order; at most 500. Only of libraries the caller has privileged access to.
    pub release_groups: Vec<String>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// A title media file with raw scan data and parsed acquisition metadata.
pub struct TitleMediaFilePayload {
    #[graphql(skip)]
    pub profile_slot: scryer_domain::ProfileSlot,
    /// Versioned analysis retained from the last successful inspection.
    pub analysis: scryer_interface_media_types::MediaAnalysisDetailsPayload,
    /// Latest probe attempt, including failures that did not replace successful metadata.
    pub analysis_attempt: Option<scryer_interface_media_types::MediaAnalysisAttemptPayload>,
    /// Stable media file identifier.
    pub id: ID,
    /// Identifier of the title owning this file.
    pub title_id: ID,
    /// Identifier of the episode represented by this file, or null for title-level media.
    pub episode_id: Option<ID>,
    /// Identifiers of series-movie links represented by this file, or an empty list when none are associated.
    pub series_movie_link_ids: Vec<ID>,
    /// Absolute path to the media file.
    pub file_path: String,
    /// File size in bytes.
    pub size_bytes: Long,
    /// File role, such as primary or additional media.
    pub role: String,
    /// Human-readable quality label, or null before quality is known.
    pub quality_label: Option<String>,
    /// Raw media scan state; analysis fields remain null until scanning completes.
    pub scan_status: String,
    /// Time when the file record was created, in UTC.
    pub created_at: DateTime<Utc>,
    /// Codec discovered by media analysis, or null until a scan supplies it.
    pub video_codec: Option<String>,
    /// Video width in pixels, or null until a scan supplies it.
    pub video_width: Option<i32>,
    /// Video height in pixels, or null until a scan supplies it.
    pub video_height: Option<i32>,
    /// Video bitrate in kilobits per second, or null until a scan supplies it.
    pub video_bitrate_kbps: Option<i32>,
    /// Video bit depth in bits per channel, or null until a scan supplies it.
    pub video_bit_depth: Option<i32>,
    /// HDR format reported by the scan, or null when absent or not scanned.
    pub video_hdr_format: Option<String>,
    /// Video frame rate as a source-formatted string, or null until known.
    pub video_frame_rate: Option<String>,
    /// Codec profile reported by the scan, or null until known.
    pub video_profile: Option<String>,
    /// Audio codec reported by the scan, or null until known.
    pub audio_codec: Option<String>,
    /// Number of audio channels, or null until known.
    pub audio_channels: Option<i32>,
    /// Audio bitrate in kilobits per second, or null until known.
    pub audio_bitrate_kbps: Option<i32>,
    /// Language codes reported for audio streams.
    pub audio_languages: Vec<String>,
    /// Detailed audio streams reported by the scan.
    pub audio_streams: Vec<AudioStreamDetailPayload>,
    /// Language codes reported for subtitle streams.
    pub subtitle_languages: Vec<String>,
    /// Codec names reported for subtitle streams.
    pub subtitle_codecs: Vec<String>,
    /// Detailed subtitle streams reported by the scan.
    pub subtitle_streams: Vec<SubtitleStreamDetailPayload>,
    /// Whether the file contains multiple audio streams.
    pub has_multiaudio: bool,
    /// Media duration in seconds, or null until known.
    pub duration_seconds: Option<i32>,
    /// Number of chapters, or null until known.
    pub num_chapters: Option<i32>,
    /// Container format, or null until known.
    pub container_format: Option<String>,
    /// Parsed scene or release name, or null when import metadata is unavailable.
    pub scene_name: Option<String>,
    /// Parsed release group, or null when unavailable.
    pub release_group: Option<String>,
    /// Parsed source type, or null when unavailable.
    pub source_type: Option<String>,
    /// Parsed resolution label, or null when unavailable.
    pub resolution: Option<String>,
    /// Parsed video codec label, or null when unavailable.
    pub video_codec_parsed: Option<String>,
    /// Parsed audio codec label, or null when unavailable.
    pub audio_codec_parsed: Option<String>,
    /// Acquisition score assigned during release matching, or null when not scored.
    pub acquisition_score: Option<i32>,
    /// Structured scoring explanation, or null when no scoring record exists.
    pub scoring_log: Option<String>,
    /// Indexer or provider that supplied the release, or null when unknown.
    pub indexer_source: Option<String>,
    /// Release title that was grabbed, or null when the file was not acquired from a release.
    pub grabbed_release_title: Option<String>,
    /// Time when the release was grabbed, in UTC, or null when not recorded.
    pub grabbed_at: Option<DateTime<Utc>>,
    /// Parsed edition label, or null when unavailable.
    pub edition: Option<String>,
    /// File path before import moved or renamed the file, or null when not recorded.
    pub original_file_path: Option<String>,
    /// Release identity hash, or null when unavailable.
    pub release_hash: Option<String>,
    /// Indexer listing facts frozen when the release was grabbed, or null when
    /// the file was not grabbed by Scryer or the stored snapshot is unreadable.
    pub release_listing: Option<ReleaseListingPayload>,
    /// What the file was produced from, as that file's row held it; read with the row.
    #[graphql(skip)]
    pub source: Option<Box<scryer_application::MediaFileSourceFacts>>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How a media file came to be produced from another file.
pub enum MediaFileSourceKindValue {
    /// An encode Scryer ran from a transcode profile.
    Transcode,
    /// A file a library scan found replaced in place by an encode Scryer did not run.
    ExternalEncode,
}

#[derive(SimpleObject, Clone)]
/// The file a media file was produced from, as its row held it when the encode
/// was recorded. The upgrade ladder judges the encode by these facts.
pub struct MediaFileSourcePayload {
    /// How the file was produced from this source.
    pub kind: MediaFileSourceKindValue,
    /// Where the source file lived.
    pub file_path: String,
    /// Source file size in bytes.
    pub size_bytes: Long,
    /// Human-readable quality label of the source, or null when unknown.
    pub quality_label: Option<String>,
    /// Parsed resolution label of the source, or null when unavailable.
    pub resolution: Option<String>,
    /// Parsed scene or release name of the source, or null when unavailable.
    pub scene_name: Option<String>,
    /// Parsed release group of the source, or null when unavailable.
    pub release_group: Option<String>,
    /// Parsed source type, such as a disc or web source, or null when unavailable.
    pub source_type: Option<String>,
    /// Parsed video codec label of the source, or null when unavailable.
    pub video_codec_parsed: Option<String>,
    /// Parsed audio codec label of the source, or null when unavailable.
    pub audio_codec_parsed: Option<String>,
    /// Parsed edition label of the source, or null when unavailable.
    pub edition: Option<String>,
    /// Release title that was grabbed for the source, or null when not recorded.
    pub grabbed_release_title: Option<String>,
    /// Indexer or provider that supplied the source's release, or null when unknown.
    pub indexer_source: Option<String>,
    /// Release identity hash of the source, or null when unavailable.
    pub release_hash: Option<String>,
    /// Acquisition score of the source, or null when not scored.
    pub acquisition_score: Option<i32>,
    /// Video codec the source's analysis reported, or null when it had no analysis.
    pub video_codec: Option<String>,
    /// Source video width in pixels, or null when it had no analysis.
    pub video_width: Option<i32>,
    /// Source video height in pixels, or null when it had no analysis.
    pub video_height: Option<i32>,
    /// Source duration in seconds, or null when it had no analysis.
    pub duration_seconds: Option<i32>,
    /// True when this is an encode kept beside its original and that
    /// original is no longer among the title's files: it was upgraded,
    /// replaced or deleted since the encode was made.
    pub original_replaced: bool,
}

#[derive(SimpleObject, Clone)]
/// Indexer listing facts about a grabbed release, as captured at grab time.
pub struct ReleaseListingPayload {
    /// Publish time the indexer reported, in UTC, or null when unknown.
    pub published_at: Option<DateTime<Utc>>,
    /// Whole days from publish to capture, or null when the publish time is unknown.
    pub age_days_at_grab: Option<i32>,
    /// Positive votes the indexer reported, or null when unreported.
    pub thumbs_up: Option<i32>,
    /// Negative votes the indexer reported, or null when unreported.
    pub thumbs_down: Option<i32>,
    /// Whether the release was reported password protected, or null when unknown.
    pub is_password_protected: Option<bool>,
    /// Languages the indexer reported for the release.
    pub indexer_languages: Vec<String>,
    /// Indexer-specific scalar attributes, as a JSON object.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub extra: Json<serde_json::Value>,
    /// Time when the listing facts were captured, in UTC.
    pub captured_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Library identity, facet, and configured storage roots.
pub struct LibraryPayload {
    /// Stable library identifier.
    pub id: ID,
    /// Media facet managed by the library.
    pub facet: MediaFacetValue,
    /// Display name of the library.
    pub name: String,
    /// Stable URL-friendly library key.
    pub slug: String,
    /// Whether this is the configured default library for its facet.
    pub is_default: bool,
    /// Whether the library was created by bootstrap root-folder setup.
    pub is_bootstrap_default_root_set: bool,
    /// Root folders configured for the library.
    pub roots: Vec<LibraryRootPayload>,
    /// Titles removed from the catalog because the root under them was dropped by this mutation; zero everywhere else.
    pub removed_title_count: i32,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Queue item state with download client, import, and tracked-download information.
pub struct DownloadQueueItemPayload {
    /// Identifier of this queue item.
    pub id: ID,
    /// Identifier of the associated title, or null for an unmatched item.
    pub title_id: Option<ID>,
    /// Identifier of the associated episode, or null for title-level or unmatched items.
    pub episode_id: Option<ID>,
    /// Title name resolved for display, including an unmatched release title when needed.
    pub title_name: String,
    /// Media facet of the matched title, or null when unmatched.
    pub facet: Option<MediaFacetValue>,
    /// Whether the item originated from Scryer's acquisition workflow.
    pub is_scryer_origin: bool,
    /// Provider label associated with the source release, or null when unknown.
    pub source_provider: Option<String>,
    /// Identifier of the download client owning this item.
    pub client_id: ID,
    /// Display name of the download client.
    pub client_name: String,
    /// Download client type identifier.
    pub client_type: String,
    /// State reported by the download client.
    pub state: DownloadQueueStateValue,
    /// Normalized state across the download client and import workflow.
    pub display_state: DownloadDisplayStateValue,
    /// Download progress percentage from 0 through 100.
    pub progress_percent: i32,
    /// Whether the download client can pause this item as it stands.
    pub supports_pause: bool,
    /// Whether the download client can resume this item once it is paused.
    pub supports_resume: bool,
    /// Import transfer stage, or null when no import transfer is active.
    pub import_transfer_phase: Option<ImportTransferPhaseValue>,
    /// Bytes transferred during import, or null when transfer accounting is unavailable.
    pub import_transfer_bytes: Option<Long>,
    /// Total bytes expected during import, or null when the total is unknown.
    pub import_transfer_total_bytes: Option<Long>,
    /// Time the import transfer started, in UTC, or null when not started.
    pub import_transfer_started_at: Option<DateTime<Utc>>,
    /// Time the import transfer was last updated, in UTC, or null when not updated.
    pub import_transfer_updated_at: Option<DateTime<Utc>>,
    /// Download size in bytes, or null when the client has not reported it.
    pub size_bytes: Option<Long>,
    /// Estimated remaining time in seconds, or null when unavailable.
    pub remaining_seconds: Option<i32>,
    /// Time the item entered the queue, in UTC, or null when unknown.
    pub queued_at: Option<DateTime<Utc>>,
    /// Time the client last updated the item, in UTC, or null when unknown.
    pub last_updated_at: Option<DateTime<Utc>>,
    /// Whether the item requires attention before the workflow can proceed.
    pub attention_required: bool,
    /// Reason for the attention flag, or null when no attention is required.
    pub attention_reason: Option<String>,
    /// Stable condition explaining why attention is needed.
    pub attention_reason_code: Option<String>,
    /// For an import held with `MEDIA_PROBE_CONTAINER_TRUNCATED`, the
    /// structure that declares the file reaches further than it does, with
    /// its declared end and the file's length; null otherwise.
    pub attention_declared_extent: Option<MediaDeclaredExtentPayload>,
    /// Stable password-related download failure classification; never contains credentials.
    pub password_failure_code: Option<DownloadPasswordFailureCodeValue>,
    /// Client-local item identifier; together with `client_id` it identifies the remote item.
    pub download_client_item_id: String,
    /// Application download identifier, or null when the item is not linked to one.
    pub download_id: Option<String>,
    /// Import lifecycle status, or null before import classification.
    pub import_status: Option<ImportStatusValue>,
    /// Import failure code, or null when there is no import failure.
    pub import_error_code: Option<ImportErrorCodeValue>,
    /// Import failure detail, or null when there is no import failure.
    pub import_error_message: Option<String>,
    /// Time the item was imported, in UTC, or null before successful import.
    pub imported_at: Option<DateTime<Utc>>,
    /// Deletion command status, or null when no deletion was requested.
    pub delete_status: Option<DownloadQueueDeleteStatusValue>,
    /// Deletion failure detail, or null when deletion has not failed.
    pub delete_error_message: Option<String>,
    /// Tracked-download lifecycle state, or null when no tracked record matches.
    pub tracked_state: Option<TrackedDownloadStateValue>,
    /// Tracked-download status, or null when no tracked record matches.
    pub tracked_status: Option<TrackedDownloadStatusValue>,
    /// Human-readable tracked-download status messages; empty when none are available.
    pub tracked_status_messages: Vec<String>,
    /// Match classification for the tracked download, or null when unmatched.
    pub tracked_match_type: Option<TitleMatchTypeValue>,
    /// Seeding obligation state, or null when the item carries no torrent seeding information.
    pub seeding_state: Option<DownloadSeedingStateValue>,
    /// Share ratio observed by the download client, or null when it reports none.
    pub seed_ratio: Option<f64>,
    /// Share ratio this download was grabbed under, or null when no profile applied.
    pub seed_ratio_goal: Option<f64>,
    /// Seconds spent seeding as reported by the client, or null when it has no counter.
    pub seed_time_seconds: Option<Long>,
    /// Seeding time in seconds this download was grabbed under, or null when no profile applied.
    pub seed_time_goal_seconds: Option<Long>,
    /// Whether the torrent's metainfo carries the private flag; null when the client cannot say.
    pub is_private: Option<bool>,
    /// Import actions this download currently offers; every client surface renders from this.
    pub import_actions: DownloadImportActionsPayload,
}

#[derive(SimpleObject, Clone, Copy)]
/// The import actions one queue item offers, decided by the server so every client surface agrees.
pub struct DownloadImportActionsPayload {
    /// Whether a manual import should open the file-mapping dialog first.
    pub manual_import_interactive: bool,
    /// Whether a manual import can run without the mapping dialog.
    pub manual_import_direct: bool,
    /// Whether the item can be assigned to a title.
    pub assign_title: bool,
    /// Whether the item can be ignored.
    pub ignore: bool,
    /// Whether the item can be marked failed.
    pub mark_failed: bool,
    /// Whether this blocked warning can be dismissed without changing its client entry.
    pub dismiss_import_warning: bool,
    /// Whether tracking can be explicitly resumed for this dismissed source.
    pub resume_import_tracking: bool,
    /// Whether the automatic import can run now instead of waiting out its retry backoff.
    pub retry_import_now: bool,
}

#[derive(SimpleObject, Clone)]
/// A page of completed or failed queue history items and clients available for filtering.
pub struct DownloadHistoryPagePayload {
    /// Items in the requested page in stable history order.
    pub items: Vec<DownloadQueueItemPayload>,
    /// Whether another page exists after this page.
    pub has_more: bool,
    /// Number of matching history items across all pages.
    pub total_count: i32,
    /// Clients represented after activity filters and before the client filter is applied.
    pub available_clients: Vec<DownloadClientFilterOptionPayload>,
}

#[derive(SimpleObject, Clone)]
/// A live download queue page with revision and readiness metadata.
pub struct DownloadQueuePagePayload {
    /// Items in the requested page in stable queue order.
    pub items: Vec<DownloadQueueItemPayload>,
    /// Whether another page exists after this page.
    pub has_more: bool,
    /// Number of matching queue items across all pages.
    pub total_count: i32,
    /// Clients represented after queue, title, and permission filters and before the client filter is applied.
    pub available_clients: Vec<DownloadClientFilterOptionPayload>,
    /// Monotonic queue revision used to detect updates.
    pub revision: Long,
    /// Time the queue data was updated, in UTC, or null before the first update.
    pub updated_at: Option<DateTime<Utc>>,
    /// Whether the queue data is complete enough to represent current state.
    pub ready: bool,
    /// Whether the queue data may be behind its source.
    pub stale: bool,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Runtime phase for an import operation currently awaiting or using a worker lane.
pub enum ActiveImportStreamPhaseValue {
    /// The import is waiting for a worker lane.
    Queued,
    /// Archive extraction is running for the import.
    Extracting,
    /// A fast filesystem placement is in progress.
    Placing,
    /// File content is being copied to its destination.
    Copying,
    /// Destination content is being read back and verified.
    Verifying,
    /// Filesystem placement metadata is being finalized.
    Finalizing,
}

#[derive(SimpleObject, Clone)]
/// A queued or active import operation. This reports real import work only, never worker capacity.
pub struct ActiveImportStreamPayload {
    /// Opaque runtime identity for this active import stream.
    pub id: ID,
    /// Identifier of the persisted import record.
    pub import_id: ID,
    /// Identifier of the library receiving the import.
    pub library_id: ID,
    /// Media category of the import target.
    pub facet: MediaFacetValue,
    /// Filesystem path of the source file or extraction directory.
    pub source_path: String,
    /// Filesystem path where the import is being placed.
    pub destination_path: String,
    /// Current runtime phase of the import.
    pub phase: ActiveImportStreamPhaseValue,
    /// Number of source bytes transferred so far.
    pub bytes: Long,
    /// Total source bytes expected for the transfer, or zero when unavailable.
    pub total_bytes: Long,
    /// Time the import entered the active worker queue.
    pub queued_at: DateTime<Utc>,
    /// Time work began, or null while the import remains queued.
    pub started_at: Option<DateTime<Utc>>,
    /// Time this stream was last updated.
    pub updated_at: DateTime<Utc>,
    /// Whether this stream can still be cancelled.
    pub cancellable: bool,
    /// Whether cancellation has been requested and is being processed.
    pub cancellation_requested: bool,
}

#[derive(SimpleObject, Clone)]
/// Revision metadata for active import stream updates.
pub struct ActiveImportStreamSyncPayload {
    /// Monotonic revision for active import stream changes.
    pub revision: Long,
    /// Time active import streams last changed, or null before the first change.
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject, Clone)]
/// Queue revision metadata returned after synchronization.
pub struct DownloadQueueSyncPayload {
    /// New monotonic queue revision.
    pub revision: Long,
    /// Time the queue data was updated, in UTC, or null when no update exists.
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject, Clone)]
/// A page of queue items classified for import.
pub struct DownloadImportPagePayload {
    /// Import items in the requested page in stable order.
    pub items: Vec<DownloadQueueItemPayload>,
    /// Whether another page exists after this page.
    pub has_more: bool,
    /// Number of matching import items across all pages.
    pub total_count: i32,
}

#[derive(SimpleObject, Clone)]
/// Result of adding or reusing a title and optionally queuing its acquisition.
pub struct AddTitleResult {
    /// Title created or reused by the operation.
    pub title: TitlePayload,
    /// Metadata processing outcome, including whether work was accepted or completed.
    pub metadata_hydration_state: AddTitleHydrationStateValue,
    /// Whether an existing title matched the requested identity.
    pub reused_existing_title: bool,
    /// Whether an existing queued download was reused instead of creating another one.
    pub reused_queued_download: bool,
    /// Identifier of the metadata or acquisition job, or null when no job was created.
    pub download_job_id: Option<ID>,
    /// Queued download created or reused by the operation, or null when nothing was queued.
    pub queued_download: Option<QueueDownloadPayload>,
    /// The shared file record when `linkSameFilm` paired the new title, or null.
    pub file_link: Option<FilmFileLinkPayload>,
    /// The `FILM_LINK_*` or other reason code when `linkSameFilm` was refused, or null.
    pub link_refusal: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Result of repairing a title match and any follow-up scan work.
pub struct FixTitleMatchPayload {
    /// Title after the identity repair.
    pub title: TitlePayload,
    /// Whether metadata became available during the repair.
    pub hydrated: bool,
    /// Library scan summary, or null when no scan was accepted or run.
    pub library_scan: Option<LibraryScanSummaryPayload>,
    /// Non-fatal warnings produced while repairing the match.
    pub warnings: Vec<String>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Review state of a media issue.
pub enum MediaIssueStatusValue {
    /// Awaiting a decision.
    Pending,
    /// The report was confirmed.
    Approved,
    /// The report was declined.
    Rejected,
    /// Review ended without approval or rejection.
    Canceled,
}

impl From<scryer_domain::MediaIssueStatus> for MediaIssueStatusValue {
    fn from(value: scryer_domain::MediaIssueStatus) -> Self {
        match value {
            scryer_domain::MediaIssueStatus::Pending => Self::Pending,
            scryer_domain::MediaIssueStatus::Approved => Self::Approved,
            scryer_domain::MediaIssueStatus::Rejected => Self::Rejected,
            scryer_domain::MediaIssueStatus::Canceled => Self::Canceled,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Durable execution state for an approved media issue.
pub enum MediaIssueExecutionStatusValue {
    /// No remediation has started.
    None,
    /// The file is marked bad.
    Blocked,
    /// The reviewed file is being moved to the recycle bin.
    Recycling,
    /// The file could not be recycled.
    RecycleFailed,
    /// The search did not find an eligible replacement.
    NoEligibleRelease,
    /// A replacement download is queued.
    DownloadQueued,
    /// A file not marked bad was imported for the report's media after the
    /// report last changed.
    ReplacementImported,
    /// A replacement search is underway.
    Searching,
}

impl From<scryer_domain::MediaIssueExecutionStatus> for MediaIssueExecutionStatusValue {
    fn from(value: scryer_domain::MediaIssueExecutionStatus) -> Self {
        match value {
            scryer_domain::MediaIssueExecutionStatus::None => Self::None,
            scryer_domain::MediaIssueExecutionStatus::Blocked => Self::Blocked,
            scryer_domain::MediaIssueExecutionStatus::Recycling => Self::Recycling,
            scryer_domain::MediaIssueExecutionStatus::RecycleFailed => Self::RecycleFailed,
            scryer_domain::MediaIssueExecutionStatus::NoEligibleRelease => Self::NoEligibleRelease,
            scryer_domain::MediaIssueExecutionStatus::DownloadQueued => Self::DownloadQueued,
            scryer_domain::MediaIssueExecutionStatus::ReplacementImported => {
                Self::ReplacementImported
            }
            scryer_domain::MediaIssueExecutionStatus::Searching => Self::Searching,
        }
    }
}

#[derive(InputObject, Clone)]
/// Report one existing media file as bad.
pub struct SubmitMediaIssueInput {
    /// ID of the existing library file being reported.
    pub media_file_id: ID,
    /// Reason for reporting the file: `corrupted`, `wrong_content`,
    /// `wrong_language`, `audio_out_of_sync`, `poor_quality` or `other`.
    /// `other` needs details.
    pub reason_code: String,
    /// Optional explanation from the reporter.
    pub details: Option<String>,
    /// Requested action; reporting does not authorize recycling.
    pub remediation: MediaIssueRemediationValue,
    /// A title manager's own delete: the fingerprint of the confirmed
    /// `mediaFileBadRecyclePreview`. Required for `RECYCLE_AND_SEARCH` by a
    /// title manager, whose mark applies at once instead of waiting for
    /// review; refused from anyone else.
    pub preview_fingerprint: Option<String>,
    /// Confirms deleting both names when the preview reported the file
    /// hard-linked to its download copy.
    #[graphql(default)]
    pub recycle_both_names: bool,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// A bad-media report and its review/execution state. The reported file is named without its folder.
pub struct MediaIssuePayload {
    /// ID of the report.
    pub id: ID,
    /// ID of the library where the file was reported.
    pub library_id: ID,
    /// ID of the title associated with the reported file.
    pub title_id: ID,
    /// ID of the reported file as recorded at submission.
    pub media_file_id: ID,
    /// Name of the reported file as recorded at submission, without its
    /// folder. Null in the answer to a submission.
    pub file_name: Option<String>,
    /// ID of the user who submitted the report.
    pub reporter_user_id: ID,
    /// Reason recorded for the report.
    pub reason_code: String,
    /// Optional explanation supplied by the reporter.
    pub details: Option<String>,
    /// Proposed action, not an authorization.
    pub remediation: MediaIssueRemediationValue,
    /// Action explicitly authorized by the final review or policy.
    pub authorized_remediation: Option<MediaIssueRemediationValue>,
    /// Current review state.
    pub status: MediaIssueStatusValue,
    /// IDs of the episodes associated with the reported file.
    pub affected_episode_ids: Vec<ID>,
    /// IDs of series-to-movie links associated with the reported file.
    pub affected_series_movie_link_ids: Vec<ID>,
    /// ID of the request-rule decision that explains the outcome, when
    /// report rules ran.
    pub rule_decision_id: Option<ID>,
    /// ID of the title blocklist entry that marks the file bad, while it exists.
    pub blocklist_entry_id: Option<ID>,
    /// ID of the user who reviewed the report, if reviewed by a user.
    pub reviewed_by_user_id: Option<ID>,
    /// When the report was reviewed, in UTC.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// Current execution state of the authorized action.
    pub execution_status: MediaIssueExecutionStatusValue,
    /// Stable reason code for an execution failure, when recorded.
    pub execution_error_code: Option<String>,
    /// When the report was submitted, in UTC.
    pub created_at: DateTime<Utc>,
    /// When the report was last updated, in UTC.
    pub updated_at: DateTime<Utc>,
}

impl MediaIssuePayload {
    pub fn from_domain(issue: scryer_domain::MediaIssue) -> async_graphql::Result<Self> {
        let parse_timestamp = |value: &str, field: &str| {
            DateTime::parse_from_rfc3339(value)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|error| {
                    async_graphql::Error::new(format!("invalid {field} timestamp: {error}"))
                })
        };
        Ok(Self {
            id: issue.id.into(),
            library_id: issue.library_id.into(),
            title_id: issue.title_id.into(),
            media_file_id: issue.media_file_id.into(),
            file_name: Some(scryer_application::stored_paths::stored_file_name(
                &issue.file_path_snapshot,
            )),
            reporter_user_id: issue.reporter_user_id.into(),
            reason_code: issue.reason.as_str().to_string(),
            details: issue.details,
            remediation: issue.remediation.into(),
            authorized_remediation: issue.authorized_remediation.map(Into::into),
            status: issue.status.into(),
            affected_episode_ids: issue
                .affected_episode_ids
                .into_iter()
                .map(ID::from)
                .collect(),
            affected_series_movie_link_ids: issue
                .affected_series_movie_link_ids
                .into_iter()
                .map(ID::from)
                .collect(),
            rule_decision_id: issue.rule_decision_id.map(ID::from),
            blocklist_entry_id: issue.blocklist_id.map(ID::from),
            reviewed_by_user_id: issue.reviewed_by_user_id.map(ID::from),
            reviewed_at: issue
                .reviewed_at
                .map(|value| parse_timestamp(&value, "media issue reviewed_at"))
                .transpose()?,
            execution_status: issue.execution_status.into(),
            execution_error_code: issue.execution_error_code,
            created_at: parse_timestamp(&issue.created_at, "media issue created_at")?,
            updated_at: parse_timestamp(&issue.updated_at, "media issue updated_at")?,
        })
    }
}

#[derive(SimpleObject, Clone)]
/// Result of assigning an imported file to different episodes of its title.
pub struct ReassignEpisodeFilePayload {
    /// The file after the change, at its new path.
    pub file: TitleMediaFilePayload,
    /// Absolute path the file had before the change.
    pub previous_path: String,
    /// Episodes the file was linked to before the change.
    pub previous_episode_ids: Vec<ID>,
    /// Episodes the file is linked to now, as their primary file.
    pub episode_ids: Vec<ID>,
    /// Files that were primary on a target episode and are now additional.
    pub demoted_file_ids: Vec<ID>,
    /// Always empty: a reassignment promotes no other file. Kept for clients of
    /// earlier releases.
    pub promoted_file_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// Preview of binding an unmatched imported file to a title and episode.
pub struct PendingImportBindingPreviewPayload {
    /// Title selected for the pending import.
    pub title: TitlePayload,
    /// File identity and parsed metadata available for binding.
    pub file: PendingImportBindingFilePreviewPayload,
    /// Episodes eligible for binding under the selected title.
    pub available_episodes: Vec<EpisodePayload>,
}

#[derive(SimpleObject, Clone)]
/// Result of resolving a pending import to a title.
pub struct ResolvePendingImportPayload {
    /// Title created or reused for the pending import.
    pub title: TitlePayload,
    /// Whether the operation created a new title.
    pub created: bool,
    /// Library scan summary, or null when no scan was accepted or run.
    pub library_scan: Option<LibraryScanSummaryPayload>,
    /// Metadata processing outcome for the resolved title.
    pub metadata_hydration_state: AddTitleHydrationStateValue,
}

#[derive(SimpleObject, Clone)]
/// Result of a queue command and the item state observed after it was issued.
pub struct DownloadQueueActionPayload {
    /// Command action accepted for the queue item.
    pub kind: DownloadQueueActionKindValue,
    /// Client-local item identifier targeted by the command.
    pub download_client_item_id: String,
    /// Identifier of the client targeted by the command, or null when unresolved.
    pub client_id: Option<ID>,
    /// Client type targeted by the command, or null when unresolved.
    pub client_type: Option<String>,
    /// Application import identifier affected by the command, or null when not applicable.
    pub import_id: Option<ID>,
    /// Command identifier for tracking asynchronous work, or null when no command was created.
    pub command_id: Option<ID>,
    /// Whether the item was removed from the queue.
    pub removed: bool,
    /// Updated queue item, or null when the item was removed or is unavailable.
    pub queue_item: Option<DownloadQueueItemPayload>,
}

#[derive(SimpleObject, Clone)]
/// Preview of files and targets available for a manual import.
pub struct ManualImportPreviewPayload {
    /// Files discovered for the import request.
    pub files: Vec<ManualImportFilePreviewPayload>,
    /// Episodes eligible as import targets.
    pub available_episodes: Vec<EpisodePayload>,
    /// Series-movie links eligible as import targets.
    pub available_series_movies: Vec<ManualImportSeriesMovieTargetPayload>,
}

#[derive(SimpleObject, Clone)]
/// Persisted manual-import selection that can be submitted for execution.
pub struct ManualImportSelectionPayload {
    /// Identifier of the persisted selection.
    pub selection_id: ID,
    /// The download contains archives and must be explicitly extracted before files can be mapped.
    pub archive_extraction_needed: bool,
    /// Files included in the selection.
    pub files: Vec<ManualImportFilePreviewPayload>,
    /// Episodes eligible as import targets for the selection.
    pub available_episodes: Vec<EpisodePayload>,
    /// Series-movie links eligible as import targets for the selection.
    pub available_series_movies: Vec<ManualImportSeriesMovieTargetPayload>,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// Acquisition target for a title scope, including missing and upgrade states.
pub struct WantedItemPayload {
    #[graphql(skip)]
    pub profile_slot: scryer_domain::ProfileSlot,
    /// Stable identifier for this scope, or an addressable key such as `episode:<id>`, `title:<id>`, or `series_movie:<id>`.
    pub id: ID,
    /// Identifier of the title targeted for acquisition.
    pub title_id: ID,
    /// Title name, or null when title metadata is unavailable.
    pub title_name: Option<String>,
    /// Stable title slug, or null when unavailable.
    pub title_slug: Option<String>,
    /// Title facet, or null when title context is unavailable.
    pub title_facet: Option<String>,
    /// Identifier of the containing library, or null when the scope has no library context.
    pub library_id: Option<ID>,
    /// Library name, or null when library metadata is unavailable.
    pub library_name: Option<String>,
    /// Stable library slug, or null when library metadata is unavailable.
    pub library_slug: Option<String>,
    /// Identifier of the targeted episode, or null for title and series-movie scopes.
    pub episode_id: Option<ID>,
    /// Identifier of the targeted collection, or null when not applicable.
    pub collection_id: Option<ID>,
    /// Season number for an episodic scope, or null when not applicable or unknown.
    pub season_number: Option<String>,
    /// Episode number for an episodic scope, or null when not applicable or unknown.
    pub episode_number: Option<String>,
    /// Acquisition media type represented by this scope.
    pub media_type: WantedMediaTypeValue,
    /// Time of the latest search in UTC, or null before a search runs.
    pub last_search_at: Option<DateTime<Utc>>,
    /// Acquisition status; missing targets report wanted until a stored status exists.
    pub status: WantedStatusValue,
    /// Serialized grabbed-release metadata, or null when no release has been grabbed.
    pub grabbed_release: Option<String>,
    /// Safe provider label extracted from grabbed-release metadata, with sensitive release details omitted.
    pub source_provider: Option<String>,
    /// The bar this scope's landed file sets, or null when nothing occupies it.
    ///
    /// The re-derived canonical score of the primary media file occupying the
    /// scope: computed on read from the row, never read back from the persisted
    /// `acquisition_score`, which is display history and is only valid while the
    /// profile, persona, rule packs and scoring algorithm that wrote it are all
    /// unchanged. This is the same number the admission gate compares a
    /// candidate against, so the value shown here and the value a grab or import
    /// decision used cannot disagree.
    ///
    /// It used to be a per-scope ledger column that only held a landed score in
    /// one of its five lifecycle states; after a rejected import it held the
    /// score of a release that never landed, which read lower than the
    /// incumbent.
    pub current_score: Option<i32>,
    /// Latest release decision, or null before a candidate decision exists.
    pub latest_release_decision: Option<ReleaseDecisionPayload>,
    /// Number of saved fallback candidates keyed to this scope. Season-pack
    /// candidates are keyed to their season's anchor episode, so sibling
    /// episodes can report zero while the anchor reports the saved candidates.
    pub standby_count: i64,
    /// Whether a changed title match permits a recovery search.
    pub mismatch_recovery_eligible: bool,
    /// Convergence state showing whether indexer coverage is queued, searching, complete, or deferred.
    pub convergence_state: ConvergenceStateValue,
    /// Number of routed indexers already searched under the current fingerprint.
    pub indexers_covered: i32,
    /// Number of routed indexers enabled for this scope.
    pub indexers_routed: i32,
    /// Scheduling lane used to prioritize convergence work.
    pub recency_lane: RecencyLaneValue,
    /// Creation time in UTC, using a fallback timestamp for synthesized scopes.
    pub created_at: DateTime<Utc>,
    /// Update time in UTC, using a fallback timestamp for synthesized scopes.
    pub updated_at: DateTime<Utc>,
    /// Why automatic search is waiting on this movie, when it is: the
    /// availability state, effective date and reason. Null for an episode, a
    /// series movie, a movie that is available, and a relation-field row.
    /// Set on every row of the AWAITING_AVAILABILITY view; automatic search skips a held movie while it waits.
    pub movie_availability: Option<MovieAvailabilityPayload>,
}

#[derive(SimpleObject, Clone)]
/// A complete or partial page of wanted acquisition scopes.
pub struct WantedItemsListPayload {
    /// Wanted items in stable order.
    pub items: Vec<WantedItemPayload>,
    /// Number of matching scopes across all pages.
    pub total_count: i64,
    /// Whether another page exists after this page.
    pub has_more: bool,
}

#[derive(SimpleObject, Clone)]
/// Wanted items returned without a total-count query.
pub struct WantedItemsPagePayload {
    /// Wanted items in stable order.
    pub items: Vec<WantedItemPayload>,
}

#[derive(SimpleObject, Clone)]
/// Acquisition diagnostics for a title, including decisions and state counts.
pub struct TitleAcquisitionDiagnosticsPayload {
    /// Recent release decisions, newest first.
    pub recent_decisions: Vec<ReleaseDecisionPayload>,
    /// Counts grouped by release decision code.
    pub decision_counts: Vec<DecisionCodeCountPayload>,
    /// Counts grouped by wanted status.
    pub wanted_status_counts: Vec<WantedStatusCountPayload>,
    /// Counts grouped by pending-release status.
    pub pending_release_counts: Vec<PendingReleaseStatusCountPayload>,
    /// Number of scopes eligible for mismatch-recovery search.
    pub mismatch_recovery_eligible_count: i64,
    /// Time of the latest release decision in UTC, or null when none exists.
    pub latest_decision_at: Option<DateTime<Utc>>,
    /// Time of the latest wanted search in UTC, or null when none exists.
    pub latest_wanted_search_at: Option<DateTime<Utc>>,
}

/// Why a stored release decision or a held release ended up as it did.
#[derive(async_graphql::Enum, Copy, Clone, Debug, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ReleaseDecisionCodeValue {
    /// An automatic search would grab the release.
    Eligible,
    /// Release parse is ambiguous and blocks auto-grab.
    ParseAmbiguous,
    /// Release could not be parsed and blocks auto-grab.
    ParseUnparseable,
    /// Numbering bridge cannot determine the episodes covered by this pack.
    NumberingPackUnresolved,
    /// Release title does not match the target title.
    TitleMismatch,
    /// Release numbering does not match the target episode.
    EpisodeMismatch,
    /// Release covers an episode this library is not monitoring.
    EpisodeNotMonitored,
    /// Episode has not reached its automatic acquisition window.
    EpisodeAvailabilityBlocked,
    /// Acquisition is paused for content covered by this release.
    AcquisitionPaused,
    /// Acquisition state could not be checked; try again.
    AcquisitionStateUnavailable,
    /// Indexer category contradicts the target title.
    CategoryMismatch,
    /// Canonical title is ambiguous and no disambiguator was present.
    AmbiguousIdentity,
    /// Quality profile blocked this release.
    QualityBlocked,
    /// Release score is negative after scoring penalties (no longer emitted).
    NegativeScore,
    /// Upgrade policy rejected this release.
    UpgradeRejected,
    /// Existing file already meets the configured cutoff.
    CutoffReached,
    /// The existing file is too old to be worth replacing with a PROPER.
    ProperForOldFile,
    /// Release is already active or covered in the queue.
    AlreadyActive,
    /// A release already downloading for this scope is equal or better.
    QueuedBetterOrEqual,
    /// A worse release is still downloading for this scope; this one waits until it leaves the queue.
    QueuedItemBlocksUpgrade,
    /// This release is already held for another quality profile of this title.
    HeldForOtherProfile,
    /// Release is blocklisted from prior failures.
    DbBlocklisted,
    /// Release is eligible but held by a delay profile.
    PendingDelay,
    /// Release has not reached the configured usenet minimum age.
    MinimumAge,
    /// Release age is unavailable for an active age gate.
    ReleaseAgeUnknown,
    /// Release protocol is disabled by the delay profile.
    ProtocolDisabled,
    /// Matching download clients are unavailable.
    DownloadClientUnavailable,
    /// The indexer no longer serves this release's download.
    DownloadSourceGone,
    /// Repack group does not match the existing file.
    RepackGroupMismatch,
    /// Too few seeders for this indexer's seeding profile.
    MinimumSeeders,
    /// Movie has not reached its configured availability.
    MovieAvailabilityBlocked,
    /// Series pack does not meet the missing-episode threshold.
    PackBelowMissingThreshold,
    /// Release carries subtitles only and no video.
    SubtitlesOnly,
    /// Release numbering has several equally-good readings for this anime.
    AnimeNumberingAmbiguous,
    /// Release is a season, pack or multi-episode release, not a movie.
    EpisodicReleaseForMovie,
    /// Release year is more than a year away from the movie's.
    TitleYearMismatch,
    /// An automatic single-episode search does not take a season or multi-episode pack.
    PackForSingleEpisode,
    /// Recorded by earlier versions: accepted with nothing in the way.
    AcceptInitial,
    /// Recorded by earlier versions: accepted as an upgrade.
    AcceptUpgrade,
    /// Recorded by earlier versions: not enough better than the existing file.
    RejectInsufficientDelta,
    /// Recorded by earlier versions: too soon after the last grab.
    RejectCooldown,
    /// Recorded by earlier versions: the quality profile does not allow it.
    RejectNotAllowed,
    /// A held release was dropped because nothing wants it any more.
    WantedItemMissing,
    /// A held release was refused when its wait ended.
    PendingReleaseRejected,
    /// A held release failed when its wait ended.
    PendingReleaseProcessingError,
    /// A held release was dropped because another grab covers it.
    GrabbedOverlapRetired,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// A scored release decision associated with a wanted scope.
pub struct ReleaseDecisionPayload {
    /// Stable release-decision identifier.
    pub id: ID,
    /// Identifier of the wanted scope evaluated by the decision.
    pub wanted_item_id: ID,
    /// Identifier of the title targeted by the decision.
    pub title_id: ID,
    /// Release title evaluated by the matcher.
    pub release_title: String,
    /// Release URL, or null when the provider did not supply one.
    pub release_url: Option<String>,
    /// Release size in bytes, or null when unavailable.
    pub release_size_bytes: Option<Long>,
    /// Machine-readable decision code.
    pub decision_code: String,
    /// `decisionCode` as a closed set, or null for a code this version does not
    /// know.
    pub decision: Option<ReleaseDecisionCodeValue>,
    /// Candidate score assigned by the scoring rules.
    pub candidate_score: i32,
    /// The bar this decision was measured against: the re-derived canonical
    /// score of the primary media file occupying the scope at decision time,
    /// never the persisted `acquisition_score`. Null when the decision was
    /// recorded before any comparison ran (a parse or identity refusal), or when
    /// nothing occupied the scope.
    pub current_score: Option<i32>,
    /// Candidate minus current score, or null when no current score exists.
    pub score_delta: Option<i32>,
    /// Structured scoring explanation, or null when no explanation was stored.
    pub explanation_json: Option<Json<scryer_application::ReleaseDecisionExplanation>>,
    /// The step of the profile's decision order that settled the comparison
    /// with what the scope held, or null when nothing was compared or the
    /// decision was recorded before this was captured.
    pub decided_by: Option<ReleaseDecidingStepValue>,
    /// Time when the decision was recorded, in UTC.
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// A page of release decisions with a total count.
pub struct ReleaseDecisionsPagePayload {
    /// Decisions in stable order.
    pub items: Vec<ReleaseDecisionPayload>,
    /// Number of matching decisions across all pages.
    pub total_count: i64,
    /// Whether another page exists after this page.
    pub has_more: bool,
}

#[derive(SimpleObject, Clone)]
#[graphql(complex)]
/// A release held for delayed acquisition evaluation.
pub struct PendingReleasePayload {
    /// Stable pending-release identifier.
    pub id: ID,
    /// Identifier of the wanted scope awaiting this release.
    pub wanted_item_id: ID,
    /// Identifier of the title targeted by the pending release.
    pub title_id: ID,
    /// Release title held for later evaluation.
    pub release_title: String,
    /// Release URL, or null when the provider did not supply one.
    pub release_url: Option<String>,
    /// Release size in bytes, or null when unavailable.
    pub release_size_bytes: Option<Long>,
    /// Score assigned to the pending release.
    pub release_score: i32,
    /// Structured scoring explanation, or null when unavailable.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub scoring_log_json: Option<Json<serde_json::Value>>,
    /// Provider label, or null when unavailable.
    pub indexer_source: Option<String>,
    /// Provider identifier, or null when the source is not linked.
    pub indexer_id: Option<ID>,
    /// RFC3339 publication time reported by the indexer, or null when unavailable.
    pub published_at: Option<DateTime<Utc>>,
    /// Number of torrent seeders reported when this release was saved, or null when unknown.
    pub seeders: Option<i64>,
    /// Time when the release entered the pending set, in UTC.
    pub added_at: DateTime<Utc>,
    /// Time before which the release is held, in UTC.
    pub delay_until: DateTime<Utc>,
    /// Current machine-readable reason this release is held, or null when none was recorded.
    pub last_decision_code: Option<String>,
    /// `lastDecisionCode` as a closed set, or null when none was recorded or the
    /// code is one this version does not know.
    pub last_decision: Option<ReleaseDecisionCodeValue>,
    /// Arbitration role independent of the release lifecycle state.
    pub role: PendingReleaseRoleValue,
    /// Lifecycle state of the pending release.
    pub status: PendingReleaseStatusValue,
    /// The title's quality profile the release is held for.
    #[graphql(skip)]
    pub profile_slot: scryer_domain::ProfileSlot,
}

#[derive(InputObject, Clone)]
/// Optional predicates for pending-release pages.
pub struct PendingReleaseFilterInput {
    /// Restrict results to a title identifier; null leaves all titles included.
    pub title_id: Option<ID>,
    /// Restrict results to a wanted scope identifier; null leaves all scopes included.
    pub wanted_item_id: Option<ID>,
    /// Restrict results to these pending-release statuses; null leaves all statuses included.
    pub statuses: Option<Vec<PendingReleaseStatusValue>>,
}

#[derive(SimpleObject, Clone)]
/// A page of pending releases with count and continuation metadata.
pub struct PendingReleasesPayload {
    /// Pending releases in stable order.
    pub items: Vec<PendingReleasePayload>,
    /// Whether another page exists after this page.
    pub has_more: bool,
    /// Number of matching pending releases across all pages.
    pub total_count: i32,
}

/// The kind of a toast notification, which sets its icon.
#[derive(Enum, Copy, Clone, Debug, PartialEq, Eq)]
#[graphql(name = "ToastTone")]
pub enum ToastToneValue {
    /// Something finished as asked.
    Success,
    /// Something failed.
    Error,
    /// Something needs attention.
    Warning,
    /// Information only.
    Info,
    /// A plain message with no kind.
    Neutral,
}

impl From<ToastToneValue> for scryer_interface_core::toast_history::ToastTone {
    fn from(value: ToastToneValue) -> Self {
        match value {
            ToastToneValue::Success => Self::Success,
            ToastToneValue::Error => Self::Error,
            ToastToneValue::Warning => Self::Warning,
            ToastToneValue::Info => Self::Info,
            ToastToneValue::Neutral => Self::Neutral,
        }
    }
}

impl From<scryer_interface_core::toast_history::ToastTone> for ToastToneValue {
    fn from(value: scryer_interface_core::toast_history::ToastTone) -> Self {
        use scryer_interface_core::toast_history::ToastTone;
        match value {
            ToastTone::Success => Self::Success,
            ToastTone::Error => Self::Error,
            ToastTone::Warning => Self::Warning,
            ToastTone::Info => Self::Info,
            ToastTone::Neutral => Self::Neutral,
        }
    }
}

/// The catalog title a toast notification was about, shown as its poster card.
#[derive(SimpleObject, Clone, Debug)]
#[graphql(name = "ToastTitleCard")]
pub struct ToastTitleCardPayload {
    /// The title's name.
    pub name: String,
    /// The title's year.
    pub year: Option<i32>,
    /// The title's poster.
    pub poster_url: Option<String>,
    /// The release the toast reported, in full.
    pub release_name: Option<String>,
    /// The app path of the title's page.
    pub title_path: Option<String>,
    /// The app path of the activity row the toast reported.
    pub activity_path: Option<String>,
}

impl From<scryer_interface_core::toast_history::ToastTitleCard> for ToastTitleCardPayload {
    fn from(card: scryer_interface_core::toast_history::ToastTitleCard) -> Self {
        Self {
            name: card.name,
            year: card.year,
            poster_url: card.poster_url,
            release_name: card.release_name,
            title_path: card.title_path,
            activity_path: card.activity_path,
        }
    }
}

/// The catalog title a toast notification was about.
#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ToastTitleCardInput")]
pub struct ToastTitleCardInput {
    /// The title's name. A card without a name is not kept.
    pub name: String,
    /// The title's year.
    pub year: Option<i32>,
    /// The title's poster: an http(s) address or an app path. Anything else is dropped.
    pub poster_url: Option<String>,
    /// The release the toast reported, in full.
    pub release_name: Option<String>,
    /// The app path of the title's page, starting with `/`. Anything else is dropped.
    pub title_path: Option<String>,
    /// The app path of the activity row the toast reported, starting with `/`. Anything else is dropped.
    pub activity_path: Option<String>,
}

impl From<ToastTitleCardInput> for scryer_interface_core::toast_history::ToastTitleCard {
    fn from(card: ToastTitleCardInput) -> Self {
        Self {
            name: card.name,
            year: card.year,
            poster_url: card.poster_url,
            release_name: card.release_name,
            title_path: card.title_path,
            activity_path: card.activity_path,
        }
    }
}

/// One toast notification that left the screen.
#[derive(SimpleObject, Clone, Debug)]
#[graphql(name = "ToastHistoryEntry")]
pub struct ToastHistoryEntryPayload {
    /// The client's key for the toast. Recording the same key again replaces this entry.
    pub key: String,
    /// The toast's kind, which sets its icon.
    pub tone: ToastToneValue,
    /// The toast's headline.
    pub title: String,
    /// The toast's second line, when it had one.
    pub description: Option<String>,
    /// The title the toast was about, when it showed one.
    pub card: Option<ToastTitleCardPayload>,
    /// When the server recorded the toast.
    pub dismissed_at: DateTime<Utc>,
    /// Whether the user has seen the entry in the notification list.
    pub seen: bool,
}

/// The signed-in user's recent toast notifications, kept in server memory until restart.
#[derive(SimpleObject, Clone, Debug)]
#[graphql(name = "ToastHistory")]
pub struct ToastHistoryPayload {
    /// Newest first, at most 100.
    pub entries: Vec<ToastHistoryEntryPayload>,
    /// Entries the user has not seen yet.
    pub unseen_count: i32,
}

impl From<scryer_interface_core::toast_history::ToastHistory> for ToastHistoryPayload {
    fn from(history: scryer_interface_core::toast_history::ToastHistory) -> Self {
        Self {
            unseen_count: i32::try_from(history.unseen_count).unwrap_or(i32::MAX),
            entries: history
                .entries
                .into_iter()
                .map(|entry| ToastHistoryEntryPayload {
                    key: entry.key,
                    tone: entry.tone.into(),
                    title: entry.title,
                    description: entry.description,
                    card: entry.card.map(Into::into),
                    dismissed_at: DateTime::<Utc>::from(entry.dismissed_at),
                    seen: entry.seen,
                })
                .collect(),
        }
    }
}

/// A toast notification to add to the signed-in user's history.
#[derive(InputObject, Clone, Debug)]
#[graphql(name = "RecordToastInput")]
pub struct RecordToastInput {
    /// The client's key for the toast. Recording the same key again replaces its entry; keys longer than 256 characters are cut.
    pub key: String,
    /// The toast's kind, which sets its icon.
    pub tone: ToastToneValue,
    /// The toast's headline. A blank title is not recorded; titles longer than 4096 characters are cut.
    pub title: String,
    /// The toast's second line; longer than 4096 characters is cut.
    pub description: Option<String>,
    /// The title the toast was about, when it showed one.
    pub card: Option<ToastTitleCardInput>,
}

impl From<RecordToastInput> for scryer_interface_core::toast_history::RecordToastInput {
    fn from(input: RecordToastInput) -> Self {
        Self {
            key: input.key,
            tone: input.tone.into(),
            title: input.title,
            description: input.description,
            card: input.card.map(Into::into),
        }
    }
}
