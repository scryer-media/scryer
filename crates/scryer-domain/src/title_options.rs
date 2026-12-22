//! A title's own settings, typed.
//!
//! Releases up to 0.24.0 kept these as reserved `scryer:` entries in the
//! title's tag bag, beside the operator's labels. They are stored in typed
//! columns and child tables now; the bag form lives on only at two edges:
//!
//! - [`parse_title_tag_bag`] reads a stored or submitted bag, entry by entry,
//!   the way the code acting on each setting read it. The upgrade converts
//!   stored bags with it, and the deprecated `tags` inputs parse with it.
//! - [`TitleOptions::legacy_tag_entries`] writes the settings back out as bag
//!   entries, in one fixed order, for the deprecated `TitlePayload.tags` and
//!   for the consumers that matched against the whole bag (delay profiles,
//!   notification plugin payloads).

use serde::{Deserialize, Serialize};

use crate::{
    COMMUNITY_LAYOUT_AVAILABLE, COMMUNITY_LAYOUT_TAG_PREFIX, LIBRARY_LAYOUT_APPLIED_TAG,
    LIBRARY_NUMBERING_TAG_PREFIX, LibraryNumbering, MonitorSelection, RELEASE_NUMBERING_TAG_PREFIX,
    ReleaseNumbering, SEARCH_ALIASES_TAG_PREFIX, SEARCH_LANGUAGES_TAG_PREFIX,
};

/// Every reserved bag entry starts with this.
pub const RESERVED_TITLE_TAG_PREFIX: &str = "scryer:";
pub const QUALITY_PROFILE_TAG_PREFIX: &str = "scryer:quality-profile:";
pub const MONITOR_TYPE_TAG_PREFIX: &str = "scryer:monitor-type:";
pub const SEASON_FOLDER_TAG_PREFIX: &str = "scryer:season-folder:";
pub const MONITOR_SPECIALS_TAG_PREFIX: &str = "scryer:monitor-specials:";
pub const INTER_SEASON_MOVIES_TAG_PREFIX: &str = "scryer:inter-season-movies:";
pub const FILLER_POLICY_TAG_PREFIX: &str = "scryer:filler-policy:";
pub const RECAP_POLICY_TAG_PREFIX: &str = "scryer:recap-policy:";
pub const MAL_SCORE_TAG_PREFIX: &str = "scryer:mal-score:";
pub const ANIME_MEDIA_TYPE_TAG_PREFIX: &str = "scryer:anime-media-type:";
pub const ANIME_STATUS_TAG_PREFIX: &str = "scryer:anime-status:";
/// Written by releases before root folders had their own column. Nothing
/// reads it; the upgrade does not carry it. A label an operator named
/// `root-folder:...`, without the reserved prefix, is an ordinary label.
pub const LEGACY_ROOT_FOLDER_TAG_PREFIX: &str = "scryer:root-folder:";
/// The quality profile value that meant "use the library's profile".
pub const QUALITY_PROFILE_INHERIT_VALUE: &str = "__inherit__";

const SEASON_FOLDER_ENABLED: &str = "enabled";
const SEASON_FOLDER_DISABLED: &str = "disabled";

/// Whether `tag` is a reserved settings entry rather than an operator label.
#[must_use]
pub fn is_reserved_title_tag(tag: &str) -> bool {
    tag.starts_with(RESERVED_TITLE_TAG_PREFIX)
}

/// How a series or anime title chooses which seasons, episodes and series
/// movies to monitor. Every value a released build stored has a variant;
/// `Monitored` and `AllEpisodes` (and `Unmonitored` and `None`) act alike but
/// stay apart because the API reports which one the title holds.
///
/// The three `...WithoutMovies` variants hold what a stored entry did when
/// seasons and episodes read it one way and series movies another. Only a
/// bag entry produces them ([`Self::from_bag_value`]); no client can pick
/// one, and the API reports no monitor type for a title that holds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorType {
    /// Monitor every episode.
    Monitored,
    /// Monitor nothing.
    Unmonitored,
    /// Monitor episodes that have not aired yet.
    FutureEpisodes,
    /// Monitor episodes that are missing or have not aired yet.
    MissingAndFutureEpisodes,
    /// Monitor every episode, the default.
    AllEpisodes,
    /// Monitor exactly the seasons and canon series movies selected.
    Advanced,
    /// Monitor the first episode of season 1.
    Pilot,
    /// Monitor the first episode of every season.
    AllSeasonPilots,
    /// Monitor every episode of season 1.
    FirstSeason,
    /// Monitor nothing; chosen explicitly.
    None,
    /// Every episode and no series movie: a stored value monitoring did not
    /// know (`futureEpisodes`, `PILOT`, any other text) or an empty one.
    AllEpisodesWithoutMovies,
    /// [`Self::MissingAndFutureEpisodes`] for episodes and no series movie:
    /// the entry followed an empty one, which series movies read instead.
    MissingAndFutureEpisodesWithoutMovies,
    /// [`Self::Advanced`] for seasons and no series movie, for the same
    /// reason.
    AdvancedWithoutMovies,
}

impl MonitorType {
    /// Every variant, in declaration order.
    pub const ALL: [Self; 13] = [
        Self::Monitored,
        Self::Unmonitored,
        Self::FutureEpisodes,
        Self::MissingAndFutureEpisodes,
        Self::AllEpisodes,
        Self::Advanced,
        Self::Pilot,
        Self::AllSeasonPilots,
        Self::FirstSeason,
        Self::None,
        Self::AllEpisodesWithoutMovies,
        Self::MissingAndFutureEpisodesWithoutMovies,
        Self::AdvancedWithoutMovies,
    ];

    /// What a title with no stored monitor type is monitored as.
    pub const DEFAULT: Self = Self::AllEpisodes;

    /// The stored code: the database column, settings and bag entries.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Monitored => "monitored",
            Self::Unmonitored => "unmonitored",
            Self::FutureEpisodes => "futureepisodes",
            Self::MissingAndFutureEpisodes => "missingandfutureepisodes",
            Self::AllEpisodes => "allepisodes",
            Self::Advanced => "advanced",
            Self::Pilot => "pilot",
            Self::AllSeasonPilots => "allseasonpilots",
            Self::FirstSeason => "firstseason",
            Self::None => "none",
            Self::AllEpisodesWithoutMovies => "allepisodes_without_movies",
            Self::MissingAndFutureEpisodesWithoutMovies => {
                "missingandfutureepisodes_without_movies"
            }
            Self::AdvancedWithoutMovies => "advanced_without_movies",
        }
    }

    /// The variant a stored code names; `None` for anything else.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.code() == code)
    }

    /// The variant a client may ask for by `code`: every one but the three
    /// only a bag entry produces.
    #[must_use]
    pub fn from_requested_code(code: &str) -> Option<Self> {
        Self::from_code(code).filter(|value| value.is_selectable())
    }

    /// Whether a client can pick this type.
    #[must_use]
    pub fn is_selectable(self) -> bool {
        match self {
            Self::Monitored
            | Self::Unmonitored
            | Self::FutureEpisodes
            | Self::MissingAndFutureEpisodes
            | Self::AllEpisodes
            | Self::Advanced
            | Self::Pilot
            | Self::AllSeasonPilots
            | Self::FirstSeason
            | Self::None => true,
            Self::AllEpisodesWithoutMovies
            | Self::MissingAndFutureEpisodesWithoutMovies
            | Self::AdvancedWithoutMovies => false,
        }
    }

    /// The variant a stored bag value acted as. Seasons and episodes compared
    /// the trimmed value with the codes exactly and took anything else as
    /// every episode. Series movies ignored case and also knew `missing`, and
    /// took anything else as no movie.
    #[must_use]
    pub fn from_bag_value(value: &str) -> Self {
        let value = value.trim();
        if let Some(known) = Self::from_code(value) {
            return known;
        }
        match value.to_ascii_lowercase().as_str() {
            "allepisodes" | "monitored" | "missing" | "missingandfutureepisodes" => {
                Self::AllEpisodes
            }
            _ => Self::AllEpisodesWithoutMovies,
        }
    }

    /// The same seasons and episodes, and no series movie.
    #[must_use]
    pub fn without_movies(self) -> Self {
        match self {
            Self::Monitored | Self::AllEpisodes | Self::AllEpisodesWithoutMovies => {
                Self::AllEpisodesWithoutMovies
            }
            Self::MissingAndFutureEpisodes | Self::MissingAndFutureEpisodesWithoutMovies => {
                Self::MissingAndFutureEpisodesWithoutMovies
            }
            Self::Advanced | Self::AdvancedWithoutMovies => Self::AdvancedWithoutMovies,
            Self::Unmonitored
            | Self::FutureEpisodes
            | Self::Pilot
            | Self::AllSeasonPilots
            | Self::FirstSeason
            | Self::None => self,
        }
    }

    /// Whether the title's stored season and movie picks decide what is
    /// monitored.
    #[must_use]
    pub fn uses_selection(self) -> bool {
        match self {
            Self::Advanced | Self::AdvancedWithoutMovies => true,
            Self::Monitored
            | Self::Unmonitored
            | Self::FutureEpisodes
            | Self::MissingAndFutureEpisodes
            | Self::AllEpisodes
            | Self::Pilot
            | Self::AllSeasonPilots
            | Self::FirstSeason
            | Self::None
            | Self::AllEpisodesWithoutMovies
            | Self::MissingAndFutureEpisodesWithoutMovies => false,
        }
    }

    /// The variant a submitted value names. Submitted bags were lowercased
    /// before they were stored, so camel case (`futureEpisodes`) names its
    /// variant here; anything else is read as [`Self::from_bag_value`] reads it.
    #[must_use]
    pub fn from_submitted_value(value: &str) -> Self {
        Self::from_bag_value(&value.trim().to_lowercase())
    }

    /// Whether a season (0 for specials) is monitored under this type.
    #[must_use]
    pub fn monitors_season(
        self,
        season_number: i32,
        monitor_specials: bool,
        monitor_selection: Option<&MonitorSelection>,
    ) -> bool {
        match self {
            // Everything not picked is unmonitored, specials included: under
            // advanced the selection replaces the monitor-specials rule.
            Self::Advanced | Self::AdvancedWithoutMovies => {
                monitor_selection.is_some_and(|selection| selection.monitors_season(season_number))
            }
            _ if season_number == 0 => monitor_specials,
            Self::None | Self::Unmonitored => false,
            // The season reads monitored while only its first episode is:
            // the state hand-monitoring one episode already produces.
            Self::Pilot | Self::FirstSeason => season_number == 1,
            Self::Monitored
            | Self::AllEpisodes
            | Self::AllEpisodesWithoutMovies
            | Self::FutureEpisodes
            | Self::MissingAndFutureEpisodes
            | Self::MissingAndFutureEpisodesWithoutMovies
            | Self::AllSeasonPilots => true,
        }
    }

    /// Whether an episode is monitored under this type when the title is
    /// added or its type changes. `air_date` and `today` are `YYYY-MM-DD`.
    /// Filler and recap policies are applied by the caller.
    #[must_use]
    pub fn monitors_episode(
        self,
        season_number: i32,
        episode_number: i32,
        air_date: Option<&str>,
        today: &str,
        monitor_specials: bool,
        monitor_selection: Option<&MonitorSelection>,
    ) -> bool {
        match self {
            // Every episode of a selected season, whatever its air date.
            Self::Advanced | Self::AdvancedWithoutMovies => {
                monitor_selection.is_some_and(|selection| selection.monitors_season(season_number))
            }
            _ if season_number == 0 => monitor_specials,
            Self::None | Self::Unmonitored => false,
            Self::Monitored | Self::AllEpisodes | Self::AllEpisodesWithoutMovies => true,
            Self::Pilot => season_number == 1 && episode_number == 1,
            Self::AllSeasonPilots => episode_number == 1,
            Self::FirstSeason => season_number == 1,
            // An episode without an air date is assumed to be in the future.
            Self::FutureEpisodes => match air_date {
                Some(date) if !date.is_empty() => date >= today,
                _ => true,
            },
            // At add time nothing is on disk, so every episode is missing.
            Self::MissingAndFutureEpisodes | Self::MissingAndFutureEpisodesWithoutMovies => true,
        }
    }

    /// Whether a canon series movie of an anime title is monitored under
    /// this type. `selected` says whether the advanced selection picks it.
    #[must_use]
    pub fn monitors_series_movie(self, selected: bool) -> bool {
        match self {
            // A movie that shows up only in a later refresh is not in the
            // stored selection and stays unmonitored.
            Self::Advanced => selected,
            Self::AllEpisodes | Self::Monitored | Self::MissingAndFutureEpisodes => true,
            Self::Unmonitored
            | Self::FutureEpisodes
            | Self::Pilot
            | Self::AllSeasonPilots
            | Self::FirstSeason
            | Self::None
            | Self::AllEpisodesWithoutMovies
            | Self::MissingAndFutureEpisodesWithoutMovies
            | Self::AdvancedWithoutMovies => false,
        }
    }

    /// Whether an aired episode that already has a file is left unmonitored.
    #[must_use]
    pub fn skips_aired_episodes_with_files(self) -> bool {
        match self {
            Self::MissingAndFutureEpisodes | Self::MissingAndFutureEpisodesWithoutMovies => true,
            Self::Monitored
            | Self::Unmonitored
            | Self::FutureEpisodes
            | Self::AllEpisodes
            | Self::AllEpisodesWithoutMovies
            | Self::Advanced
            | Self::AdvancedWithoutMovies
            | Self::Pilot
            | Self::AllSeasonPilots
            | Self::FirstSeason
            | Self::None => false,
        }
    }

    /// Whether the type monitors exactly one episode in each season it
    /// monitors (the season's first).
    #[must_use]
    pub fn monitors_first_episode_only(self) -> bool {
        match self {
            Self::Pilot | Self::AllSeasonPilots => true,
            Self::Monitored
            | Self::Unmonitored
            | Self::FutureEpisodes
            | Self::MissingAndFutureEpisodes
            | Self::MissingAndFutureEpisodesWithoutMovies
            | Self::AllEpisodes
            | Self::AllEpisodesWithoutMovies
            | Self::Advanced
            | Self::AdvancedWithoutMovies
            | Self::FirstSeason
            | Self::None => false,
        }
    }
}

/// Whether an anime title downloads its filler episodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FillerPolicy {
    DownloadAll,
    SkipFiller,
}

impl FillerPolicy {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::DownloadAll => "download_all",
            Self::SkipFiller => "skip_filler",
        }
    }

    /// The variant a stored code names; `None` for anything else, which
    /// falls back to the library's setting.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        [Self::DownloadAll, Self::SkipFiller]
            .into_iter()
            .find(|value| value.code() == code)
    }

    #[must_use]
    pub const fn skips(self) -> bool {
        match self {
            Self::DownloadAll => false,
            Self::SkipFiller => true,
        }
    }
}

/// Whether an anime title downloads its recap episodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecapPolicy {
    DownloadAll,
    SkipRecap,
}

impl RecapPolicy {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::DownloadAll => "download_all",
            Self::SkipRecap => "skip_recap",
        }
    }

    /// The variant a stored code names; `None` for anything else, which
    /// falls back to the library's setting.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        [Self::DownloadAll, Self::SkipRecap]
            .into_iter()
            .find(|value| value.code() == code)
    }

    #[must_use]
    pub const fn skips(self) -> bool {
        match self {
            Self::DownloadAll => false,
            Self::SkipRecap => true,
        }
    }
}

/// A title's own settings. `None` (or `false`, or empty) means the title
/// holds no value of its own and inherits or defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleOptions {
    /// The quality profile the title's searches use instead of its library's.
    pub quality_profile_id: Option<String>,
    /// Which numbering the title's releases are read in.
    pub release_numbering: Option<ReleaseNumbering>,
    /// How the title's seasons and episodes are monitored.
    pub monitor_type: Option<MonitorType>,
    pub monitor_specials: Option<bool>,
    pub inter_season_movies: Option<bool>,
    pub filler_policy: Option<FillerPolicy>,
    pub recap_policy: Option<RecapPolicy>,
    /// Languages the title's searches use instead of its library's.
    /// `Some(vec![])` is an explicit override that searches in none.
    pub search_languages: Option<Vec<String>>,
    /// Extra names the title is searched and matched by, case and order kept.
    pub search_aliases: Vec<String>,
    pub use_season_folders: Option<bool>,
    /// How the title's episodes are laid out in the library.
    pub library_numbering: Option<LibraryNumbering>,
    /// The title's files are known to follow its current library layout.
    /// Recorded by the server only.
    pub library_layout_applied: bool,
    /// SMG serves a community layout for the title. Written by hydration.
    pub community_layout_available: bool,
}

impl TitleOptions {
    /// The settings a stored tag bag holds; its labels and anime facts are
    /// left out.
    #[must_use]
    pub fn from_tag_bag(bag: &[String]) -> Self {
        parse_title_tag_bag(bag, TitleTagBagSource::Stored).options
    }

    /// The monitor type the title is monitored by.
    #[must_use]
    pub fn effective_monitor_type(&self) -> MonitorType {
        self.monitor_type.unwrap_or(MonitorType::DEFAULT)
    }

    #[must_use]
    pub fn effective_release_numbering(&self) -> ReleaseNumbering {
        self.release_numbering.unwrap_or_default()
    }

    #[must_use]
    pub fn effective_library_numbering(&self) -> LibraryNumbering {
        self.library_numbering.unwrap_or_default()
    }

    /// Choose `numbering`. Official is the default and is held as no value.
    pub fn set_library_numbering(&mut self, numbering: LibraryNumbering) {
        self.library_numbering = (numbering != LibraryNumbering::Official).then_some(numbering);
    }

    /// The settings as bag entries, in this fixed order: quality profile,
    /// monitor type, season folders, monitor specials, inter-season movies,
    /// filler policy, recap policy, release numbering, library numbering,
    /// community layout, layout applied, search languages, search aliases.
    #[must_use]
    pub fn legacy_tag_entries(&self) -> Vec<String> {
        let mut entries = Vec::new();
        if let Some(profile_id) = &self.quality_profile_id {
            entries.push(format!("{QUALITY_PROFILE_TAG_PREFIX}{profile_id}"));
        }
        if let Some(monitor_type) = self.monitor_type {
            entries.push(format!("{MONITOR_TYPE_TAG_PREFIX}{}", monitor_type.code()));
        }
        if let Some(use_season_folders) = self.use_season_folders {
            entries.push(format!(
                "{SEASON_FOLDER_TAG_PREFIX}{}",
                if use_season_folders {
                    SEASON_FOLDER_ENABLED
                } else {
                    SEASON_FOLDER_DISABLED
                }
            ));
        }
        if let Some(value) = self.monitor_specials {
            entries.push(format!("{MONITOR_SPECIALS_TAG_PREFIX}{value}"));
        }
        if let Some(value) = self.inter_season_movies {
            entries.push(format!("{INTER_SEASON_MOVIES_TAG_PREFIX}{value}"));
        }
        if let Some(policy) = self.filler_policy {
            entries.push(format!("{FILLER_POLICY_TAG_PREFIX}{}", policy.code()));
        }
        if let Some(policy) = self.recap_policy {
            entries.push(format!("{RECAP_POLICY_TAG_PREFIX}{}", policy.code()));
        }
        if let Some(numbering) = self.release_numbering {
            entries.push(format!(
                "{RELEASE_NUMBERING_TAG_PREFIX}{}",
                numbering.as_str()
            ));
        }
        if let Some(numbering) = self.library_numbering {
            entries.push(format!(
                "{LIBRARY_NUMBERING_TAG_PREFIX}{}",
                numbering.as_str()
            ));
        }
        if self.community_layout_available {
            entries.push(format!(
                "{COMMUNITY_LAYOUT_TAG_PREFIX}{COMMUNITY_LAYOUT_AVAILABLE}"
            ));
        }
        if self.library_layout_applied {
            entries.push(LIBRARY_LAYOUT_APPLIED_TAG.to_owned());
        }
        if let Some(languages) = &self.search_languages {
            if languages.is_empty() {
                entries.push(SEARCH_LANGUAGES_TAG_PREFIX.to_owned());
            } else {
                entries.extend(
                    languages
                        .iter()
                        .map(|language| format!("{SEARCH_LANGUAGES_TAG_PREFIX}{language}")),
                );
            }
        }
        entries.extend(
            self.search_aliases
                .iter()
                .map(|alias| format!("{SEARCH_ALIASES_TAG_PREFIX}{alias}")),
        );
        entries
    }

    /// Whether a canon series movie of an anime title is monitored. A title
    /// with no stored monitor type monitors none.
    #[must_use]
    pub fn monitors_series_movie(&self, selected: bool) -> bool {
        self.monitor_type
            .is_some_and(|monitor_type| monitor_type.monitors_series_movie(selected))
    }
}

/// A MyAnimeList word as one form for comparison: lower case, words joined by
/// `_`. The site writes `TV Special`, its API `tv_special`.
fn provider_word(text: &str) -> String {
    text.trim().to_lowercase().replace([' ', '-'], "_")
}

/// The kind of anime MyAnimeList lists a title as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimeMediaType {
    Tv,
    TvSpecial,
    Movie,
    /// Original video animation: released on disc first.
    Ova,
    /// Original net animation: released online first.
    Ona,
    Special,
    Music,
    /// A commercial.
    Cm,
    /// A promotional video.
    Pv,
    /// Metadata named a type this build does not know.
    Unknown,
}

impl AnimeMediaType {
    pub const ALL: [Self; 10] = [
        Self::Tv,
        Self::TvSpecial,
        Self::Movie,
        Self::Ova,
        Self::Ona,
        Self::Special,
        Self::Music,
        Self::Cm,
        Self::Pv,
        Self::Unknown,
    ];

    /// The stored code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Tv => "tv",
            Self::TvSpecial => "tv_special",
            Self::Movie => "movie",
            Self::Ova => "ova",
            Self::Ona => "ona",
            Self::Special => "special",
            Self::Music => "music",
            Self::Cm => "cm",
            Self::Pv => "pv",
            Self::Unknown => "unknown",
        }
    }

    /// The type a stored code names.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|value| value.code() == code)
            .unwrap_or(Self::Unknown)
    }

    /// The type metadata names, in either of MyAnimeList's spellings; `None`
    /// when it names none.
    #[must_use]
    pub fn from_provider(text: &str) -> Option<Self> {
        let word = provider_word(text);
        (!word.is_empty()).then(|| Self::from_code(&word))
    }

    /// MyAnimeList's own spelling, which the tag bag carried; `None` for a
    /// type this build does not know.
    const fn provider_text(self) -> Option<&'static str> {
        Some(match self {
            Self::Tv => "TV",
            Self::TvSpecial => "TV Special",
            Self::Movie => "Movie",
            Self::Ova => "OVA",
            Self::Ona => "ONA",
            Self::Special => "Special",
            Self::Music => "Music",
            Self::Cm => "CM",
            Self::Pv => "PV",
            Self::Unknown => return None,
        })
    }
}

/// Whether an anime has aired, as MyAnimeList reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimeStatus {
    FinishedAiring,
    CurrentlyAiring,
    NotYetAired,
    /// Metadata named a status this build does not know.
    Unknown,
}

impl AnimeStatus {
    pub const ALL: [Self; 4] = [
        Self::FinishedAiring,
        Self::CurrentlyAiring,
        Self::NotYetAired,
        Self::Unknown,
    ];

    /// The stored code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::FinishedAiring => "finished_airing",
            Self::CurrentlyAiring => "currently_airing",
            Self::NotYetAired => "not_yet_aired",
            Self::Unknown => "unknown",
        }
    }

    /// The status a stored code names.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|value| value.code() == code)
            .unwrap_or(Self::Unknown)
    }

    /// The status metadata names, in either of MyAnimeList's spellings;
    /// `None` when it names none.
    #[must_use]
    pub fn from_provider(text: &str) -> Option<Self> {
        let word = provider_word(text);
        (!word.is_empty()).then(|| Self::from_code(&word))
    }

    /// MyAnimeList's own spelling, which the tag bag carried; `None` for a
    /// status this build does not know.
    const fn provider_text(self) -> Option<&'static str> {
        Some(match self {
            Self::FinishedAiring => "Finished Airing",
            Self::CurrentlyAiring => "Currently Airing",
            Self::NotYetAired => "Not yet aired",
            Self::Unknown => return None,
        })
    }
}

/// Facts about an anime title its metadata carries (MyAnimeList's score,
/// media type and airing status). Written by hydration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimeFacts {
    pub mal_score: Option<f64>,
    pub media_type: Option<AnimeMediaType>,
    pub status: Option<AnimeStatus>,
}

impl AnimeFacts {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mal_score.is_none() && self.media_type.is_none() && self.status.is_none()
    }

    /// The facts as the bag entries hydration wrote: score, media type,
    /// status. A type or status this build does not know has no entry.
    #[must_use]
    pub fn legacy_tag_entries(&self) -> Vec<String> {
        let mut entries = Vec::new();
        if let Some(score) = self.mal_score {
            entries.push(format!("{MAL_SCORE_TAG_PREFIX}{score}"));
        }
        if let Some(media_type) = self.media_type.and_then(AnimeMediaType::provider_text) {
            entries.push(format!("{ANIME_MEDIA_TYPE_TAG_PREFIX}{media_type}"));
        }
        if let Some(status) = self.status.and_then(AnimeStatus::provider_text) {
            entries.push(format!("{ANIME_STATUS_TAG_PREFIX}{status}"));
        }
        entries
    }
}

/// A title's labels and own settings, as a write that replaces them carries
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleSettings {
    /// The operator's labels, in order.
    pub labels: Vec<String>,
    pub options: TitleOptions,
}

impl TitleSettings {
    /// The labels and settings a stored tag bag names. Anime facts in the
    /// bag are not settings and are left out.
    #[must_use]
    pub fn from_tag_bag(bag: &[String]) -> Self {
        let parsed = parse_title_tag_bag(bag, TitleTagBagSource::Stored);
        Self {
            labels: parsed.labels,
            options: parsed.options,
        }
    }
}

/// A change to a title's labels and own settings. `None` keeps what is stored,
/// read inside the write; `Some` states the new value, where the inner `None`
/// clears a setting back to what the title inherits. A writer names only what
/// it changes, so it never writes back a value it read earlier.
///
/// The layout facts Scryer records about a title are not settings and have no
/// field here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleSettingsPatch {
    /// The title's whole label list, in order.
    pub labels: Option<Vec<String>>,
    pub quality_profile_id: Option<Option<String>>,
    pub release_numbering: Option<Option<ReleaseNumbering>>,
    pub monitor_type: Option<Option<MonitorType>>,
    pub monitor_specials: Option<Option<bool>>,
    pub inter_season_movies: Option<Option<bool>>,
    pub filler_policy: Option<Option<FillerPolicy>>,
    pub recap_policy: Option<Option<RecapPolicy>>,
    pub search_languages: Option<Option<Vec<String>>>,
    pub search_aliases: Option<Vec<String>>,
    pub use_season_folders: Option<Option<bool>>,
    pub library_numbering: Option<Option<LibraryNumbering>>,
}

impl TitleSettingsPatch {
    /// Apply the settings half to `options`. Choosing the official library
    /// numbering clears the title's own value, as its default.
    pub fn apply_to_options(&self, options: &mut TitleOptions) {
        fn set<T: Clone>(target: &mut T, change: &Option<T>) {
            if let Some(value) = change {
                target.clone_from(value);
            }
        }
        // Every field is named, so a new setting is not left out here.
        let Self {
            labels: _,
            quality_profile_id,
            release_numbering,
            monitor_type,
            monitor_specials,
            inter_season_movies,
            filler_policy,
            recap_policy,
            search_languages,
            search_aliases,
            use_season_folders,
            library_numbering,
        } = self;
        set(&mut options.quality_profile_id, quality_profile_id);
        set(&mut options.release_numbering, release_numbering);
        set(&mut options.monitor_type, monitor_type);
        set(&mut options.monitor_specials, monitor_specials);
        set(&mut options.inter_season_movies, inter_season_movies);
        set(&mut options.filler_policy, filler_policy);
        set(&mut options.recap_policy, recap_policy);
        set(&mut options.search_languages, search_languages);
        set(&mut options.search_aliases, search_aliases);
        set(&mut options.use_season_folders, use_season_folders);
        if let Some(numbering) = library_numbering {
            options.set_library_numbering(numbering.unwrap_or_default());
        }
    }

    /// This change with every value `later` states taking its place.
    #[must_use]
    pub fn overlaid_with(self, later: Self) -> Self {
        Self {
            labels: later.labels.or(self.labels),
            quality_profile_id: later.quality_profile_id.or(self.quality_profile_id),
            release_numbering: later.release_numbering.or(self.release_numbering),
            monitor_type: later.monitor_type.or(self.monitor_type),
            monitor_specials: later.monitor_specials.or(self.monitor_specials),
            inter_season_movies: later.inter_season_movies.or(self.inter_season_movies),
            filler_policy: later.filler_policy.or(self.filler_policy),
            recap_policy: later.recap_policy.or(self.recap_policy),
            search_languages: later.search_languages.or(self.search_languages),
            search_aliases: later.search_aliases.or(self.search_aliases),
            use_season_folders: later.use_season_folders.or(self.use_season_folders),
            library_numbering: later.library_numbering.or(self.library_numbering),
        }
    }
}

/// Replace every label and setting a title can carry.
impl From<TitleSettings> for TitleSettingsPatch {
    fn from(settings: TitleSettings) -> Self {
        let TitleOptions {
            quality_profile_id,
            release_numbering,
            monitor_type,
            monitor_specials,
            inter_season_movies,
            filler_policy,
            recap_policy,
            search_languages,
            search_aliases,
            use_season_folders,
            library_numbering,
            library_layout_applied: _,
            community_layout_available: _,
        } = settings.options;
        Self {
            labels: Some(settings.labels),
            quality_profile_id: Some(quality_profile_id),
            release_numbering: Some(release_numbering),
            monitor_type: Some(monitor_type),
            monitor_specials: Some(monitor_specials),
            inter_season_movies: Some(inter_season_movies),
            filler_policy: Some(filler_policy),
            recap_policy: Some(recap_policy),
            search_languages: Some(search_languages),
            search_aliases: Some(search_aliases),
            use_season_folders: Some(use_season_folders),
            library_numbering: Some(library_numbering),
        }
    }
}

/// One bag, read into its parts. See [`parse_title_tag_bag`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedTitleTagBag {
    /// Operator labels, in bag order, first occurrence kept.
    pub labels: Vec<String>,
    pub options: TitleOptions,
    pub anime_facts: AnimeFacts,
    /// Entries under a `scryer:` prefix no released build reads.
    pub unknown_reserved: Vec<String>,
    /// Legacy `scryer:root-folder:` entries, read by nothing.
    pub legacy_root_folders: usize,
}

/// Which reading a bag gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleTagBagSource {
    /// A bag as stored: values read exactly as the acting code read them.
    Stored,
    /// A bag submitted through the deprecated `tags` inputs: labels and
    /// settings values were lowercased before they were stored (search
    /// aliases kept their case), so they are here too.
    Submitted,
}

/// Reads a tag bag into labels, settings and anime facts.
///
/// Each setting takes the entry, and the reading of its value, that the code
/// acting on it used:
///
/// - quality profile: the first entry; empty or `__inherit__` is no override.
/// - monitor type: seasons and episodes took the first non-empty entry,
///   series movies the first entry even when empty, and an empty one as no
///   movie; see [`MonitorType::from_bag_value`]. Only empty entries read as
///   every episode and no movie, which still counts as a type of its own when
///   a library's default would fill an absent one.
/// - season folders: the first entry; anything but `disabled` (any case) is on.
/// - monitor specials, inter-season movies: the first entry; anything but
///   `false` (any case) is on, an empty value included.
/// - filler, recap policy: the first non-empty entry; an unknown value is no
///   override.
/// - release and library numbering: the first entry, unknown values reading
///   as the default.
/// - search languages, aliases: every non-empty entry in order; a bare
///   languages prefix is an explicit empty override.
/// - layout applied, community layout: present or not.
/// - anime facts: the first non-empty entry each.
///
/// Labels keep bag order, first occurrence. Other `scryer:` entries and
/// legacy `scryer:root-folder:` entries are counted, not carried.
#[must_use]
pub fn parse_title_tag_bag(bag: &[String], source: TitleTagBagSource) -> ParsedTitleTagBag {
    let mut parsed = ParsedTitleTagBag::default();
    let mut seen_labels = std::collections::HashSet::new();
    let mut quality_profile_seen = false;
    let mut monitor_type_read = false;
    let mut first_monitor_type_empty = false;
    let mut season_folder_seen = false;
    let mut monitor_specials_seen = false;
    let mut inter_season_movies_seen = false;
    let mut release_numbering_seen = false;
    let mut library_numbering_seen = false;
    let mut filler_seen = false;
    let mut recap_seen = false;
    let mut languages: Option<Vec<String>> = None;

    for raw in bag {
        let entry: std::borrow::Cow<'_, str> = match source {
            TitleTagBagSource::Stored => std::borrow::Cow::Borrowed(raw.as_str()),
            TitleTagBagSource::Submitted => {
                let trimmed = raw.trim();
                if trimmed.starts_with(SEARCH_ALIASES_TAG_PREFIX) {
                    std::borrow::Cow::Borrowed(trimmed)
                } else {
                    std::borrow::Cow::Owned(trimmed.to_lowercase())
                }
            }
        };
        let entry = entry.as_ref();
        if source == TitleTagBagSource::Submitted && entry.is_empty() {
            continue;
        }
        if entry.starts_with(LEGACY_ROOT_FOLDER_TAG_PREFIX) {
            parsed.legacy_root_folders += 1;
            continue;
        }
        if !is_reserved_title_tag(entry) {
            if seen_labels.insert(entry.to_owned()) {
                parsed.labels.push(entry.to_owned());
            }
            continue;
        }

        let options = &mut parsed.options;
        if let Some(value) = entry.strip_prefix(QUALITY_PROFILE_TAG_PREFIX) {
            if !quality_profile_seen {
                quality_profile_seen = true;
                let value = value.trim();
                options.quality_profile_id = (!value.is_empty()
                    && value != QUALITY_PROFILE_INHERIT_VALUE)
                    .then(|| value.to_owned());
            }
        } else if let Some(value) = entry.strip_prefix(MONITOR_TYPE_TAG_PREFIX) {
            if value.trim().is_empty() {
                if !monitor_type_read {
                    first_monitor_type_empty = true;
                    options.monitor_type = Some(MonitorType::AllEpisodesWithoutMovies);
                }
            } else if !monitor_type_read {
                monitor_type_read = true;
                let monitor_type = MonitorType::from_bag_value(value);
                options.monitor_type = Some(if first_monitor_type_empty {
                    monitor_type.without_movies()
                } else {
                    monitor_type
                });
            }
        } else if let Some(value) = entry.strip_prefix(SEASON_FOLDER_TAG_PREFIX) {
            if !season_folder_seen {
                season_folder_seen = true;
                options.use_season_folders =
                    Some(!value.trim().eq_ignore_ascii_case(SEASON_FOLDER_DISABLED));
            }
        } else if let Some(value) = entry.strip_prefix(MONITOR_SPECIALS_TAG_PREFIX) {
            if !monitor_specials_seen {
                monitor_specials_seen = true;
                options.monitor_specials = Some(!value.trim().eq_ignore_ascii_case("false"));
            }
        } else if let Some(value) = entry.strip_prefix(INTER_SEASON_MOVIES_TAG_PREFIX) {
            if !inter_season_movies_seen {
                inter_season_movies_seen = true;
                options.inter_season_movies = Some(!value.trim().eq_ignore_ascii_case("false"));
            }
        } else if let Some(value) = entry.strip_prefix(FILLER_POLICY_TAG_PREFIX) {
            let value = value.trim();
            if !filler_seen && !value.is_empty() {
                filler_seen = true;
                options.filler_policy = FillerPolicy::from_code(value);
            }
        } else if let Some(value) = entry.strip_prefix(RECAP_POLICY_TAG_PREFIX) {
            let value = value.trim();
            if !recap_seen && !value.is_empty() {
                recap_seen = true;
                options.recap_policy = RecapPolicy::from_code(value);
            }
        } else if let Some(value) = entry.strip_prefix(RELEASE_NUMBERING_TAG_PREFIX) {
            if !release_numbering_seen {
                release_numbering_seen = true;
                options.release_numbering = Some(ReleaseNumbering::from_str_or_default(value));
            }
        } else if let Some(value) = entry.strip_prefix(LIBRARY_NUMBERING_TAG_PREFIX) {
            if !library_numbering_seen {
                library_numbering_seen = true;
                options.library_numbering = Some(LibraryNumbering::from_str_or_default(value));
            }
        } else if let Some(value) = entry.strip_prefix(COMMUNITY_LAYOUT_TAG_PREFIX) {
            if value == COMMUNITY_LAYOUT_AVAILABLE {
                options.community_layout_available = true;
            }
        } else if entry == LIBRARY_LAYOUT_APPLIED_TAG {
            options.library_layout_applied = true;
        } else if let Some(value) = entry.strip_prefix(SEARCH_LANGUAGES_TAG_PREFIX) {
            let values = languages.get_or_insert_with(Vec::new);
            if !value.is_empty() {
                values.push(value.to_owned());
            }
        } else if let Some(value) = entry.strip_prefix(SEARCH_ALIASES_TAG_PREFIX) {
            if !value.is_empty() {
                options.search_aliases.push(value.to_owned());
            }
        } else if let Some(value) = entry.strip_prefix(MAL_SCORE_TAG_PREFIX) {
            let value = value.trim();
            if parsed.anime_facts.mal_score.is_none() && !value.is_empty() {
                parsed.anime_facts.mal_score =
                    value.parse::<f64>().ok().filter(|score| score.is_finite());
            }
        } else if let Some(value) = entry.strip_prefix(ANIME_MEDIA_TYPE_TAG_PREFIX) {
            let facts = &mut parsed.anime_facts;
            facts.media_type = facts
                .media_type
                .or_else(|| AnimeMediaType::from_provider(value));
        } else if let Some(value) = entry.strip_prefix(ANIME_STATUS_TAG_PREFIX) {
            let facts = &mut parsed.anime_facts;
            facts.status = facts.status.or_else(|| AnimeStatus::from_provider(value));
        } else {
            parsed.unknown_reserved.push(entry.to_owned());
        }
    }
    parsed.options.search_languages = languages;
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bag(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn stored(values: &[&str]) -> ParsedTitleTagBag {
        parse_title_tag_bag(&bag(values), TitleTagBagSource::Stored)
    }

    #[test]
    fn a_settings_patch_changes_only_what_it_states() {
        let mut options = TitleOptions {
            quality_profile_id: Some("profile-harbor".into()),
            search_aliases: vec!["Heron Road".into()],
            library_numbering: Some(LibraryNumbering::Community),
            library_layout_applied: true,
            community_layout_available: true,
            ..Default::default()
        };

        TitleSettingsPatch {
            use_season_folders: Some(Some(false)),
            quality_profile_id: Some(None),
            library_numbering: Some(Some(LibraryNumbering::Official)),
            ..Default::default()
        }
        .apply_to_options(&mut options);

        assert_eq!(
            options,
            TitleOptions {
                use_season_folders: Some(false),
                search_aliases: vec!["Heron Road".into()],
                library_layout_applied: true,
                community_layout_available: true,
                ..Default::default()
            }
        );
    }

    #[test]
    fn a_later_settings_patch_wins_where_both_state_a_value() {
        let bag = TitleSettingsPatch {
            labels: Some(vec!["ember".into()]),
            monitor_specials: Some(Some(true)),
            use_season_folders: Some(Some(true)),
            ..Default::default()
        };

        let merged = bag.overlaid_with(TitleSettingsPatch {
            use_season_folders: Some(None),
            ..Default::default()
        });

        assert_eq!(
            merged,
            TitleSettingsPatch {
                labels: Some(vec!["ember".into()]),
                monitor_specials: Some(Some(true)),
                use_season_folders: Some(None),
                ..Default::default()
            }
        );
    }

    #[test]
    fn every_monitor_code_round_trips() {
        for value in MonitorType::ALL {
            assert_eq!(MonitorType::from_code(value.code()), Some(value));
            assert_eq!(MonitorType::from_bag_value(value.code()), value);
        }
    }

    /// What 0.24.0 did with each stored form, written out by hand. Seasons
    /// and episodes took the first non-empty entry and compared it exactly;
    /// series movies took the first entry, empty or not, and ignored case.
    #[test]
    fn stored_monitor_values_keep_what_they_monitored() {
        use MonitorType as M;

        struct Case {
            values: &'static [&'static str],
            stored: Option<MonitorType>,
            /// S1E1 aired, S1E2 aired, S2E1 aired, S2E2 not aired yet.
            episodes: [bool; 4],
            /// An aired episode that already has a file is left alone.
            skips_aired_with_files: bool,
            /// A canon series movie outside, then inside, the selection.
            movies: [bool; 2],
        }
        const EVERY: [bool; 4] = [true; 4];
        const NOTHING: [bool; 4] = [false; 4];
        let case = |values, stored, episodes, skips_aired_with_files, movies| Case {
            values,
            stored,
            episodes,
            skips_aired_with_files,
            movies,
        };
        let cases = [
            // The codes themselves.
            case(
                &["allepisodes"],
                Some(M::AllEpisodes),
                EVERY,
                false,
                [true; 2],
            ),
            case(&["monitored"], Some(M::Monitored), EVERY, false, [true; 2]),
            case(
                &["missingandfutureepisodes"],
                Some(M::MissingAndFutureEpisodes),
                EVERY,
                true,
                [true; 2],
            ),
            case(
                &["futureepisodes"],
                Some(M::FutureEpisodes),
                [false, false, false, true],
                false,
                [false; 2],
            ),
            case(
                &["pilot"],
                Some(M::Pilot),
                [true, false, false, false],
                false,
                [false; 2],
            ),
            case(
                &["  firstseason "],
                Some(M::FirstSeason),
                [true, true, false, false],
                false,
                [false; 2],
            ),
            case(
                &["allseasonpilots"],
                Some(M::AllSeasonPilots),
                [true, false, true, false],
                false,
                [false; 2],
            ),
            case(&["none"], Some(M::None), NOTHING, false, [false; 2]),
            case(
                &["unmonitored"],
                Some(M::Unmonitored),
                NOTHING,
                false,
                [false; 2],
            ),
            // Nothing is picked here, so no season is; a picked movie is.
            case(
                &["advanced"],
                Some(M::Advanced),
                NOTHING,
                false,
                [false, true],
            ),
            // Values episodes did not know: every episode. Series movies knew
            // the first four in any case, and none of the rest.
            case(
                &["AllEpisodes"],
                Some(M::AllEpisodes),
                EVERY,
                false,
                [true; 2],
            ),
            case(
                &["MONITORED"],
                Some(M::AllEpisodes),
                EVERY,
                false,
                [true; 2],
            ),
            case(&["missing"], Some(M::AllEpisodes), EVERY, false, [true; 2]),
            case(
                &["missingAndFutureEpisodes"],
                Some(M::AllEpisodes),
                EVERY,
                false,
                [true; 2],
            ),
            case(
                &["futureEpisodes"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["PILOT"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["NONE"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["firstSeason"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["garbage"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["all"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            // The selection was never loaded for it, so no picked movie is.
            case(
                &["Advanced"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            // An empty first entry: episodes went on to the next one, series
            // movies stopped at it.
            case(
                &["", "allepisodes"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["  ", "monitored"],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            case(
                &["", "missingandfutureepisodes"],
                Some(M::MissingAndFutureEpisodesWithoutMovies),
                EVERY,
                true,
                [false; 2],
            ),
            case(
                &["", "advanced"],
                Some(M::AdvancedWithoutMovies),
                NOTHING,
                false,
                [false; 2],
            ),
            case(
                &["", "pilot"],
                Some(M::Pilot),
                [true, false, false, false],
                false,
                [false; 2],
            ),
            case(&["", "", "none"], Some(M::None), NOTHING, false, [false; 2]),
            // Only empty entries.
            case(
                &["", "  "],
                Some(M::AllEpisodesWithoutMovies),
                EVERY,
                false,
                [false; 2],
            ),
            // Later entries, empty ones included, change nothing.
            case(
                &["none", "pilot"],
                Some(M::None),
                NOTHING,
                false,
                [false; 2],
            ),
            case(
                &["allepisodes", "", "none"],
                Some(M::AllEpisodes),
                EVERY,
                false,
                [true; 2],
            ),
            // No entry at all.
            case(&[], None, EVERY, false, [false; 2]),
        ];
        let today = "2026-06-01";
        let aired = Some("2020-01-01");
        let later = Some("2030-01-01");
        for case in cases {
            let entries: Vec<String> = case
                .values
                .iter()
                .map(|value| format!("scryer:monitor-type:{value}"))
                .collect();
            let options = TitleOptions::from_tag_bag(&entries);
            assert_eq!(options.monitor_type, case.stored, "{entries:?}");
            let acting = options.effective_monitor_type();
            let episodes = [(1, 1, aired), (1, 2, aired), (2, 1, aired), (2, 2, later)].map(
                |(season, episode, air_date)| {
                    acting.monitors_episode(season, episode, air_date, today, false, None)
                },
            );
            assert_eq!(episodes, case.episodes, "{entries:?}");
            assert_eq!(
                acting.skips_aired_episodes_with_files(),
                case.skips_aired_with_files,
                "{entries:?}"
            );
            assert_eq!(
                [false, true].map(|selected| options.monitors_series_movie(selected)),
                case.movies,
                "{entries:?}"
            );
            // Written back as an entry it means the same.
            assert_eq!(
                TitleOptions::from_tag_bag(&options.legacy_tag_entries()),
                options,
                "{entries:?}"
            );
        }
    }

    #[test]
    fn the_types_only_a_bag_produces_cannot_be_requested() {
        for (code, expected) in [
            ("allepisodes", Some(MonitorType::AllEpisodes)),
            ("advanced", Some(MonitorType::Advanced)),
            ("none", Some(MonitorType::None)),
            ("allepisodes_without_movies", None),
            ("missingandfutureepisodes_without_movies", None),
            ("advanced_without_movies", None),
            ("garbage", None),
        ] {
            assert_eq!(MonitorType::from_requested_code(code), expected, "{code}");
        }
    }

    /// Under advanced monitoring that reads no movies, the picked seasons are
    /// still monitored.
    #[test]
    fn advanced_without_movies_still_follows_the_picked_seasons() {
        let selection = MonitorSelection {
            seasons: vec![2],
            ..MonitorSelection::default()
        };
        for monitor_type in [MonitorType::Advanced, MonitorType::AdvancedWithoutMovies] {
            assert!(monitor_type.uses_selection(), "{monitor_type:?}");
            assert!(!monitor_type.monitors_season(1, true, Some(&selection)));
            assert!(monitor_type.monitors_season(2, true, Some(&selection)));
            assert!(monitor_type.monitors_episode(
                2,
                5,
                Some("2020-01-01"),
                "2026-06-01",
                true,
                Some(&selection)
            ));
        }
        assert!(!MonitorType::AllEpisodesWithoutMovies.uses_selection());
    }

    #[test]
    fn submitted_monitor_values_are_lowercased_first() {
        let parsed = parse_title_tag_bag(
            &bag(&["scryer:monitor-type:futureEpisodes", "Keep"]),
            TitleTagBagSource::Submitted,
        );
        assert_eq!(
            parsed.options.monitor_type,
            Some(MonitorType::FutureEpisodes)
        );
        assert_eq!(parsed.labels, vec!["keep"]);
    }

    #[test]
    fn a_label_named_root_folder_is_an_ordinary_label() {
        for source in [TitleTagBagSource::Stored, TitleTagBagSource::Submitted] {
            let parsed = parse_title_tag_bag(
                &bag(&[
                    "ember",
                    "root-folder:north",
                    "scryer:root-folder:/library/north",
                    "root-folder:",
                    "cinder",
                ]),
                source,
            );
            assert_eq!(
                parsed.labels,
                vec!["ember", "root-folder:north", "root-folder:", "cinder"],
                "{source:?}"
            );
            assert_eq!(parsed.legacy_root_folders, 1, "{source:?}");
            assert!(parsed.unknown_reserved.is_empty(), "{source:?}");
        }
    }

    #[test]
    fn quality_profile_takes_the_first_entry_and_drops_inherit() {
        assert_eq!(
            stored(&[
                "scryer:quality-profile: 4k ",
                "scryer:quality-profile:1080p"
            ])
            .options
            .quality_profile_id
            .as_deref(),
            Some("4k")
        );
        assert_eq!(
            stored(&[
                "scryer:quality-profile:__inherit__",
                "scryer:quality-profile:1080p"
            ])
            .options
            .quality_profile_id,
            None
        );
        assert_eq!(
            stored(&["scryer:quality-profile:"])
                .options
                .quality_profile_id,
            None
        );
    }

    #[test]
    fn bools_read_the_first_entry() {
        let parsed = stored(&[
            "scryer:monitor-specials:",
            "scryer:monitor-specials:false",
            "scryer:inter-season-movies:FALSE",
            "scryer:season-folder:DISABLED",
        ]);
        assert_eq!(parsed.options.monitor_specials, Some(true));
        assert_eq!(parsed.options.inter_season_movies, Some(false));
        assert_eq!(parsed.options.use_season_folders, Some(false));
        assert_eq!(
            stored(&["scryer:season-folder:whatever"])
                .options
                .use_season_folders,
            Some(true)
        );
    }

    #[test]
    fn policies_drop_unknown_values() {
        let parsed = stored(&[
            "scryer:filler-policy:",
            "scryer:filler-policy:skip_filler",
            "scryer:recap-policy:sometimes",
            "scryer:recap-policy:skip_recap",
        ]);
        assert_eq!(parsed.options.filler_policy, Some(FillerPolicy::SkipFiller));
        assert_eq!(parsed.options.recap_policy, None);
    }

    #[test]
    fn numbering_reads_the_first_entry_with_defaults() {
        let parsed = stored(&[
            "scryer:release-numbering:DVD",
            "scryer:release-numbering:official",
            "scryer:library-numbering:odd",
        ]);
        assert_eq!(
            parsed.options.release_numbering,
            Some(ReleaseNumbering::Dvd)
        );
        assert_eq!(
            parsed.options.library_numbering,
            Some(LibraryNumbering::Official)
        );
    }

    #[test]
    fn search_options_keep_order_case_and_the_empty_override() {
        let parsed = stored(&[
            "scryer:search-aliases:Över Atlanten",
            "scryer:search-languages:",
            "scryer:search-aliases:B",
            "scryer:search-aliases:",
        ]);
        assert_eq!(parsed.options.search_languages, Some(vec![]));
        assert_eq!(parsed.options.search_aliases, vec!["Över Atlanten", "B"]);
        assert_eq!(
            stored(&["scryer:search-languages:ja", "scryer:search-languages:en"])
                .options
                .search_languages,
            Some(vec!["ja".to_owned(), "en".to_owned()])
        );
        assert_eq!(stored(&["keep"]).options.search_languages, None);
    }

    #[test]
    fn labels_keep_bag_order_and_unread_entries_are_counted() {
        let parsed = stored(&[
            "zeta",
            "scryer:quality-profile:4k",
            "alpha",
            "zeta",
            "scryer:mystery:1",
            "root-folder:/media",
            "scryer:root-folder:/media",
            "scryer:library-layout:applied",
            "scryer:community-layout:available",
            "scryer:mal-score:8.25",
            "scryer:anime-media-type:tv",
            "scryer:anime-status:finished_airing",
        ]);
        assert_eq!(parsed.labels, vec!["zeta", "alpha", "root-folder:/media"]);
        assert_eq!(parsed.unknown_reserved, vec!["scryer:mystery:1"]);
        assert_eq!(parsed.legacy_root_folders, 1);
        assert!(parsed.options.library_layout_applied);
        assert!(parsed.options.community_layout_available);
        assert_eq!(
            parsed.anime_facts,
            AnimeFacts {
                mal_score: Some(8.25),
                media_type: Some(AnimeMediaType::Tv),
                status: Some(AnimeStatus::FinishedAiring),
            }
        );
    }

    #[test]
    fn anime_words_read_in_both_spellings_and_keep_the_sites_own_in_the_bag() {
        for (word, media_type, entry) in [
            ("TV", AnimeMediaType::Tv, Some("TV")),
            ("tv", AnimeMediaType::Tv, Some("TV")),
            ("TV Special", AnimeMediaType::TvSpecial, Some("TV Special")),
            ("tv_special", AnimeMediaType::TvSpecial, Some("TV Special")),
            ("MOVIE", AnimeMediaType::Movie, Some("Movie")),
            ("OVA", AnimeMediaType::Ova, Some("OVA")),
            (" ONA ", AnimeMediaType::Ona, Some("ONA")),
            ("Special", AnimeMediaType::Special, Some("Special")),
            ("Music", AnimeMediaType::Music, Some("Music")),
            ("CM", AnimeMediaType::Cm, Some("CM")),
            ("PV", AnimeMediaType::Pv, Some("PV")),
            ("hologram", AnimeMediaType::Unknown, None),
        ] {
            let facts = stored(&[&format!("scryer:anime-media-type:{word}")]).anime_facts;
            assert_eq!(facts.media_type, Some(media_type), "{word}");
            assert_eq!(
                facts.legacy_tag_entries(),
                entry
                    .map(|entry| format!("scryer:anime-media-type:{entry}"))
                    .into_iter()
                    .collect::<Vec<_>>(),
                "{word}"
            );
        }
        for (word, status, entry) in [
            (
                "Finished Airing",
                AnimeStatus::FinishedAiring,
                Some("Finished Airing"),
            ),
            (
                "currently_airing",
                AnimeStatus::CurrentlyAiring,
                Some("Currently Airing"),
            ),
            (
                "Not yet aired",
                AnimeStatus::NotYetAired,
                Some("Not yet aired"),
            ),
            ("paused", AnimeStatus::Unknown, None),
        ] {
            let facts = stored(&[&format!("scryer:anime-status:{word}")]).anime_facts;
            assert_eq!(facts.status, Some(status), "{word}");
            assert_eq!(
                facts.legacy_tag_entries(),
                entry
                    .map(|entry| format!("scryer:anime-status:{entry}"))
                    .into_iter()
                    .collect::<Vec<_>>(),
                "{word}"
            );
        }
        let empty = stored(&["scryer:anime-media-type:", "scryer:anime-status: "]);
        assert_eq!(empty.anime_facts, AnimeFacts::default());
        assert_eq!(
            AnimeMediaType::ALL.map(AnimeMediaType::code),
            [
                "tv",
                "tv_special",
                "movie",
                "ova",
                "ona",
                "special",
                "music",
                "cm",
                "pv",
                "unknown",
            ]
        );
        assert_eq!(
            AnimeStatus::ALL.map(AnimeStatus::code),
            [
                "finished_airing",
                "currently_airing",
                "not_yet_aired",
                "unknown",
            ]
        );
    }

    #[test]
    fn synthesised_entries_parse_back_to_the_same_settings() {
        let options = TitleOptions {
            quality_profile_id: Some("4k".to_owned()),
            release_numbering: Some(ReleaseNumbering::Alternate),
            monitor_type: Some(MonitorType::FirstSeason),
            monitor_specials: Some(false),
            inter_season_movies: Some(true),
            filler_policy: Some(FillerPolicy::SkipFiller),
            recap_policy: Some(RecapPolicy::DownloadAll),
            search_languages: Some(vec![]),
            search_aliases: vec!["Alias One".to_owned()],
            use_season_folders: Some(false),
            library_numbering: Some(LibraryNumbering::Community),
            library_layout_applied: true,
            community_layout_available: true,
        };
        let entries = options.legacy_tag_entries();
        assert_eq!(
            entries,
            vec![
                "scryer:quality-profile:4k",
                "scryer:monitor-type:firstseason",
                "scryer:season-folder:disabled",
                "scryer:monitor-specials:false",
                "scryer:inter-season-movies:true",
                "scryer:filler-policy:skip_filler",
                "scryer:recap-policy:download_all",
                "scryer:release-numbering:alternate",
                "scryer:library-numbering:community",
                "scryer:community-layout:available",
                "scryer:library-layout:applied",
                "scryer:search-languages:",
                "scryer:search-aliases:Alias One",
            ]
        );
        assert_eq!(
            parse_title_tag_bag(&entries, TitleTagBagSource::Stored).options,
            options
        );
    }

    #[test]
    fn season_and_episode_rules_per_type() {
        let today = "2026-06-01";
        let cases: &[(MonitorType, bool, bool, bool, bool)] = &[
            // type, S1 season, S2 season, S2E1 aired, S1E2 future
            (MonitorType::Monitored, true, true, true, true),
            (MonitorType::AllEpisodes, true, true, true, true),
            (MonitorType::Unmonitored, false, false, false, false),
            (MonitorType::None, false, false, false, false),
            (MonitorType::Pilot, true, false, false, false),
            (MonitorType::FirstSeason, true, false, false, true),
            (MonitorType::AllSeasonPilots, true, true, true, false),
            (MonitorType::FutureEpisodes, true, true, false, true),
            (
                MonitorType::MissingAndFutureEpisodes,
                true,
                true,
                true,
                true,
            ),
            (MonitorType::Advanced, false, false, false, false),
            (
                MonitorType::AllEpisodesWithoutMovies,
                true,
                true,
                true,
                true,
            ),
            (
                MonitorType::MissingAndFutureEpisodesWithoutMovies,
                true,
                true,
                true,
                true,
            ),
            (
                MonitorType::AdvancedWithoutMovies,
                false,
                false,
                false,
                false,
            ),
        ];
        for (monitor_type, s1, s2, s2e1, s1e2) in cases {
            assert_eq!(
                monitor_type.monitors_season(1, false, None),
                *s1,
                "{monitor_type:?}"
            );
            assert_eq!(
                monitor_type.monitors_season(2, false, None),
                *s2,
                "{monitor_type:?}"
            );
            assert_eq!(
                monitor_type.monitors_episode(2, 1, Some("2020-01-01"), today, false, None),
                *s2e1,
                "{monitor_type:?}"
            );
            assert_eq!(
                monitor_type.monitors_episode(1, 2, Some("2030-01-01"), today, false, None),
                *s1e2,
                "{monitor_type:?}"
            );
        }
    }

    #[test]
    fn specials_follow_the_specials_setting_except_under_advanced() {
        for monitor_type in MonitorType::ALL {
            let expected = !matches!(
                monitor_type,
                MonitorType::Advanced | MonitorType::AdvancedWithoutMovies
            );
            assert_eq!(monitor_type.monitors_season(0, true, None), expected);
            assert_eq!(
                monitor_type.monitors_episode(0, 1, None, "2026-01-01", true, None),
                expected
            );
            assert!(!monitor_type.monitors_season(0, false, None));
        }
    }
}
