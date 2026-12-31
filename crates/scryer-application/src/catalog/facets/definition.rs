//! What each facet is, as data: one definition per facet, answering every
//! question the rest of Scryer asks about a facet.
//!
//! Code that needs to know something about a facet reads the answer from
//! [`facet_definition`] instead of comparing the facet with a variant. Each
//! definition names every field, so a new facet does not compile until every
//! question is answered for it, and neither does a new question until it is
//! answered for every facet.
//!
//! The definitions are constants. They need no registered handler, allocate
//! nothing and do not grow.

use scryer_domain::MediaFacet;
use scryer_plugin_sdk::ListMediaKind;

use crate::indexer_category::IndexerCategoryFamily;
use crate::settings::keys;

/// What kind of file holds a facet's media.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaClass {
    Video,
    Audio,
    Document,
}

/// How many primary files a complete title of the facet has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleFiles {
    /// One primary file; every other file is kept beside it as an additional.
    OnePrimary,
    /// Many primary files, each covering one or more episodes.
    OnePerEpisode,
}

/// Which naming tokens the facet's files take besides the common ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NamingFamily {
    /// Editions.
    Edition,
    /// Seasons, episodes and episode numbers.
    Episode,
}

/// The kind of entity a metadata provider files the facet's titles under.
/// Providers number each kind separately, so one number can name an entity of
/// both kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MetadataEntity {
    Movie,
    Series,
}

impl MetadataEntity {
    /// The kind as external ids and the metadata gateway spell it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
        }
    }
}

/// The provider whose id anchors the identity of the facet's titles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrimaryIdSource {
    Tmdb,
    Tvdb,
}

impl PrimaryIdSource {
    /// The source as external ids spell it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tmdb => "tmdb",
            Self::Tvdb => "tvdb",
        }
    }
}

/// How the samples among a finished download's videos are told apart. When the
/// videos are listed, both rules drop one only for its name; a small one stays.
/// They differ in what the gate after the download checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SampleRule {
    /// The gate never weighs the size. A small film is still a film.
    Name,
    /// The gate also judges a short episode by its runtime, and a video with
    /// no known runtime to compare with by its bitrate.
    NameOrSize,
}

/// The settings a facet reads, and what it uses while they are unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacetSettings {
    /// The library root path.
    pub library_path_key: &'static str,
    /// The root folders, as a JSON array.
    pub root_folders_key: &'static str,
    pub default_library_path: &'static str,
    pub rename_template_key: &'static str,
    pub default_rename_template: &'static str,
    /// The title folder template used while none is saved.
    pub default_folder_template: &'static str,
    pub rename_collision_policy_key: &'static str,
    pub rename_missing_metadata_policy_key: &'static str,
    pub nfo_write_on_import_key: &'static str,
    /// `None` when the facet writes no `.plexmatch` file.
    pub plexmatch_write_on_import_key: Option<&'static str>,
    /// `None` when the facet has no specials to monitor.
    pub monitor_specials_key: Option<&'static str>,
}

/// Everything Scryer asks about a facet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacetDefinition {
    pub facet: MediaFacet,
    /// The facet as stored in columns, settings scopes and rule input.
    pub id: &'static str,
    /// The facet's name as a heading, in English. Also the name of the
    /// library created for it.
    pub label: &'static str,
    /// The word the web's sections use for the facet, and the settings a user
    /// keeps for a section.
    pub section: &'static str,
    /// What one title of the facet is called inside an English sentence.
    pub title_noun: &'static str,
    pub media_class: MediaClass,
    /// Whether a title has seasons and episodes under it. Everything that
    /// exists only for episodes follows this: season folders, monitor
    /// selections, release and library numbering, specials.
    pub has_episodes: bool,
    /// Whether releases number episodes across the whole title as well as
    /// within a season.
    pub uses_absolute_numbering: bool,
    /// Whether episodes are marked as filler or recap, and films between
    /// seasons belong to the title, each with a policy of its own.
    pub has_filler_policies: bool,
    /// Whether a title has cinema, digital and physical release dates, and so
    /// a minimum availability to wait for.
    pub has_release_windows: bool,
    pub title_files: TitleFiles,
    pub naming: NamingFamily,
    pub sample_rule: SampleRule,
    pub metadata_entity: MetadataEntity,
    pub primary_id_source: PrimaryIdSource,
    /// Whether a file said to hold many episodes is refused when it runs much
    /// shorter than they do together.
    pub checks_episode_runtime_coverage: bool,
    /// Whether releases may number episodes by the community's own seasons, so
    /// that a season in a file name can be trusted only with a numbering
    /// bridge to the catalog's.
    pub has_community_numbering: bool,
    /// Whether the `title` naming token leaves out a year the title's name
    /// ends in, because the facet's templates write the year themselves.
    pub title_token_drops_year: bool,
    /// The kind list plugins file the facet's titles under.
    pub list_media_kind: ListMediaKind,
    /// The word the metadata gateway's lists and discovery use for the facet.
    /// Narrower than [`Self::metadata_entity`]: anime has a word of its own.
    pub gateway_kind: &'static str,
    /// The other facets a title may become when it moves to their library.
    pub converts_to: &'static [MediaFacet],
    /// The category a download client files the facet's downloads under.
    pub download_category: &'static str,
    /// The category word a release search is made with.
    pub search_category: &'static str,
    /// The family of indexer categories the facet's releases belong to.
    pub indexer_category_family: IndexerCategoryFamily,
    /// The Newznab categories an indexer is routed to while none are saved.
    pub default_indexer_categories: &'static [&'static str],
    /// Words that, in brackets after a title's name, only say what kind of
    /// title it is and so belong to no other title: `(film)`, `(live-action)`.
    /// Lower case.
    pub own_kind_asides: &'static [&'static str],
    /// Whether anime databases file the facet's titles, in entries narrower
    /// than the title: one per season, cour or film. Such entries give seasons
    /// and episodes ids and types of their own.
    pub has_anime_entries: bool,
    pub settings: FacetSettings,
}

impl FacetDefinition {
    /// Whether a title of this facet becomes a title of `other` when it moves
    /// to a library of `other`. A facet does not convert to itself.
    pub fn converts_to(&self, other: &MediaFacet) -> bool {
        self.converts_to.contains(other)
    }
}

static MOVIE: FacetDefinition = FacetDefinition {
    facet: MediaFacet::Movie,
    id: "movie",
    label: "Movies",
    section: "movies",
    title_noun: "movie",
    media_class: MediaClass::Video,
    has_episodes: false,
    uses_absolute_numbering: false,
    has_filler_policies: false,
    has_release_windows: true,
    title_files: TitleFiles::OnePrimary,
    naming: NamingFamily::Edition,
    sample_rule: SampleRule::Name,
    metadata_entity: MetadataEntity::Movie,
    primary_id_source: PrimaryIdSource::Tmdb,
    checks_episode_runtime_coverage: true,
    has_community_numbering: false,
    title_token_drops_year: true,
    list_media_kind: ListMediaKind::Movie,
    gateway_kind: "movie",
    converts_to: &[],
    download_category: "movie",
    search_category: "movie",
    indexer_category_family: IndexerCategoryFamily::Movies,
    default_indexer_categories: keys::INDEXER_ROUTING_MOVIE_DEFAULT_CATEGORIES,
    own_kind_asides: &[
        "live-action",
        "live action",
        "drama",
        "movie",
        "film",
        "the movie",
    ],
    has_anime_entries: false,
    settings: FacetSettings {
        library_path_key: keys::MOVIES_PATH_KEY,
        root_folders_key: keys::MOVIES_ROOT_FOLDERS_KEY,
        default_library_path: keys::DEFAULT_MOVIE_LIBRARY_PATH,
        rename_template_key: keys::RENAME_TEMPLATE_MOVIE_GLOBAL_KEY,
        default_rename_template: keys::DEFAULT_RENAME_TEMPLATE_MOVIE,
        default_folder_template: keys::DEFAULT_FOLDER_TEMPLATE_MOVIE,
        rename_collision_policy_key: keys::RENAME_COLLISION_POLICY_MOVIE_GLOBAL_KEY,
        rename_missing_metadata_policy_key: keys::RENAME_MISSING_METADATA_POLICY_MOVIE_GLOBAL_KEY,
        nfo_write_on_import_key: keys::NFO_WRITE_ON_IMPORT_MOVIE_KEY,
        plexmatch_write_on_import_key: None,
        monitor_specials_key: None,
    },
};

static SERIES: FacetDefinition = FacetDefinition {
    facet: MediaFacet::Series,
    id: "series",
    label: "Series",
    section: "series",
    title_noun: "series",
    media_class: MediaClass::Video,
    has_episodes: true,
    uses_absolute_numbering: false,
    has_filler_policies: false,
    has_release_windows: false,
    title_files: TitleFiles::OnePerEpisode,
    naming: NamingFamily::Episode,
    sample_rule: SampleRule::NameOrSize,
    metadata_entity: MetadataEntity::Series,
    primary_id_source: PrimaryIdSource::Tvdb,
    checks_episode_runtime_coverage: true,
    has_community_numbering: false,
    title_token_drops_year: false,
    list_media_kind: ListMediaKind::Series,
    gateway_kind: "series",
    converts_to: &[MediaFacet::Anime],
    download_category: "series",
    search_category: "series",
    indexer_category_family: IndexerCategoryFamily::Tv,
    default_indexer_categories: keys::INDEXER_ROUTING_SERIES_DEFAULT_CATEGORIES,
    own_kind_asides: &["live-action", "live action", "drama"],
    has_anime_entries: false,
    settings: FacetSettings {
        library_path_key: keys::SERIES_PATH_KEY,
        root_folders_key: keys::SERIES_ROOT_FOLDERS_KEY,
        default_library_path: keys::DEFAULT_SERIES_LIBRARY_PATH,
        rename_template_key: keys::RENAME_TEMPLATE_SERIES_GLOBAL_KEY,
        default_rename_template: keys::DEFAULT_RENAME_TEMPLATE_SERIES,
        default_folder_template: keys::DEFAULT_FOLDER_TEMPLATE_SERIES,
        rename_collision_policy_key: keys::RENAME_COLLISION_POLICY_SERIES_GLOBAL_KEY,
        rename_missing_metadata_policy_key: keys::RENAME_MISSING_METADATA_POLICY_SERIES_GLOBAL_KEY,
        nfo_write_on_import_key: keys::NFO_WRITE_ON_IMPORT_SERIES_KEY,
        plexmatch_write_on_import_key: Some(keys::PLEXMATCH_WRITE_ON_IMPORT_SERIES_KEY),
        monitor_specials_key: Some(keys::SERIES_MONITOR_SPECIALS_KEY),
    },
};

static ANIME: FacetDefinition = FacetDefinition {
    facet: MediaFacet::Anime,
    id: "anime",
    label: "Anime",
    section: "anime",
    title_noun: "anime",
    media_class: MediaClass::Video,
    has_episodes: true,
    uses_absolute_numbering: true,
    has_filler_policies: true,
    has_release_windows: false,
    title_files: TitleFiles::OnePerEpisode,
    naming: NamingFamily::Episode,
    sample_rule: SampleRule::NameOrSize,
    metadata_entity: MetadataEntity::Series,
    primary_id_source: PrimaryIdSource::Tvdb,
    checks_episode_runtime_coverage: false,
    has_community_numbering: true,
    title_token_drops_year: false,
    list_media_kind: ListMediaKind::Anime,
    gateway_kind: "anime",
    converts_to: &[MediaFacet::Series],
    download_category: "anime",
    search_category: "anime",
    indexer_category_family: IndexerCategoryFamily::Anime,
    default_indexer_categories: keys::INDEXER_ROUTING_ANIME_DEFAULT_CATEGORIES,
    own_kind_asides: &[],
    has_anime_entries: true,
    settings: FacetSettings {
        library_path_key: keys::ANIME_PATH_KEY,
        root_folders_key: keys::ANIME_ROOT_FOLDERS_KEY,
        default_library_path: keys::DEFAULT_ANIME_LIBRARY_PATH,
        rename_template_key: keys::RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
        default_rename_template: keys::DEFAULT_RENAME_TEMPLATE_ANIME,
        default_folder_template: keys::DEFAULT_FOLDER_TEMPLATE_ANIME,
        rename_collision_policy_key: keys::RENAME_COLLISION_POLICY_ANIME_GLOBAL_KEY,
        rename_missing_metadata_policy_key: keys::RENAME_MISSING_METADATA_POLICY_ANIME_GLOBAL_KEY,
        nfo_write_on_import_key: keys::NFO_WRITE_ON_IMPORT_ANIME_KEY,
        plexmatch_write_on_import_key: Some(keys::PLEXMATCH_WRITE_ON_IMPORT_ANIME_KEY),
        monitor_specials_key: Some(keys::ANIME_MONITOR_SPECIALS_KEY),
    },
};

/// The definition of a facet.
pub fn facet_definition(facet: &MediaFacet) -> &'static FacetDefinition {
    match facet {
        MediaFacet::Movie => &MOVIE,
        MediaFacet::Series => &SERIES,
        MediaFacet::Anime => &ANIME,
    }
}

/// The definition of the facet stored as `id`, or `None` when no facet is
/// stored that way. The spelling must match exactly.
pub fn facet_definition_by_id(id: &str) -> Option<&'static FacetDefinition> {
    facet_definitions()
        .iter()
        .find(|definition| definition.id == id)
        .copied()
}

/// Every definition, in the order facets are listed.
pub fn facet_definitions() -> &'static [&'static FacetDefinition] {
    static DEFINITIONS: [&FacetDefinition; 3] = [&MOVIE, &SERIES, &ANIME];
    &DEFINITIONS
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    /// The answers for the facet, as (movie, series, anime).
    fn answers<T>(read: impl Fn(&'static FacetDefinition) -> T) -> [T; 3] {
        [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
            .map(|facet| read(facet_definition(&facet)))
    }

    #[test]
    fn a_definition_describes_the_facet_it_is_asked_for() {
        for definition in facet_definitions() {
            assert_eq!(facet_definition(&definition.facet), *definition);
            assert_eq!(definition.id, definition.facet.as_str());
            assert_eq!(
                MediaFacet::parse(definition.id),
                Some(definition.facet.clone())
            );
        }
        assert_eq!(answers(|d| d.id), ["movie", "series", "anime"]);
        assert_eq!(
            facet_definitions().iter().map(|d| d.id).collect::<Vec<_>>(),
            ["movie", "series", "anime"]
        );
    }

    #[test]
    fn a_definition_is_found_only_by_the_exact_stored_name() {
        for definition in facet_definitions() {
            assert_eq!(facet_definition_by_id(definition.id), Some(*definition));
        }
        for other in ["", "Movie", " movie", "movies", "tv", "special"] {
            assert_eq!(facet_definition_by_id(other), None);
        }
    }

    #[test]
    fn each_question_has_its_answer_for_every_facet() {
        assert_eq!(answers(|d| d.label), ["Movies", "Series", "Anime"]);
        assert_eq!(answers(|d| d.section), ["movies", "series", "anime"]);
        assert_eq!(answers(|d| d.title_noun), ["movie", "series", "anime"]);
        assert_eq!(answers(|d| d.media_class), [MediaClass::Video; 3]);
        assert_eq!(answers(|d| d.has_episodes), [false, true, true]);
        assert_eq!(answers(|d| d.uses_absolute_numbering), [false, false, true]);
        assert_eq!(answers(|d| d.has_filler_policies), [false, false, true]);
        assert_eq!(answers(|d| d.has_release_windows), [true, false, false]);
        assert_eq!(
            answers(|d| d.title_files),
            [
                TitleFiles::OnePrimary,
                TitleFiles::OnePerEpisode,
                TitleFiles::OnePerEpisode
            ]
        );
        assert_eq!(
            answers(|d| d.naming),
            [
                NamingFamily::Edition,
                NamingFamily::Episode,
                NamingFamily::Episode
            ]
        );
        assert_eq!(
            answers(|d| d.sample_rule),
            [
                SampleRule::Name,
                SampleRule::NameOrSize,
                SampleRule::NameOrSize
            ]
        );
        assert_eq!(
            answers(|d| d.metadata_entity.as_str()),
            ["movie", "series", "series"]
        );
        assert_eq!(
            answers(|d| d.primary_id_source.as_str()),
            ["tmdb", "tvdb", "tvdb"]
        );
        assert_eq!(
            answers(|d| d.list_media_kind),
            [
                ListMediaKind::Movie,
                ListMediaKind::Series,
                ListMediaKind::Anime
            ]
        );
        assert_eq!(
            answers(|d| d.checks_episode_runtime_coverage),
            [true, true, false]
        );
        assert_eq!(answers(|d| d.has_community_numbering), [false, false, true]);
        assert_eq!(answers(|d| d.title_token_drops_year), [true, false, false]);
        assert_eq!(answers(|d| d.gateway_kind), ["movie", "series", "anime"]);
        assert_eq!(
            answers(|d| d.indexer_category_family),
            [
                IndexerCategoryFamily::Movies,
                IndexerCategoryFamily::Tv,
                IndexerCategoryFamily::Anime
            ]
        );
        assert_eq!(
            answers(|d| d.default_indexer_categories),
            [&["2000"], &["5000"], &["5070"]]
        );
        assert_eq!(
            answers(|d| d.download_category),
            ["movie", "series", "anime"]
        );
        assert_eq!(answers(|d| d.search_category), ["movie", "series", "anime"]);
        assert_eq!(answers(|d| d.has_anime_entries), [false, false, true]);
    }

    #[test]
    fn only_a_word_for_the_facets_own_kind_is_an_aside() {
        for (aside, own_kind) in [
            ("live-action", [true, true, false]),
            ("live action", [true, true, false]),
            ("drama", [true, true, false]),
            ("movie", [true, false, false]),
            ("film", [true, false, false]),
            ("the movie", [true, false, false]),
            ("Film", [false; 3]),
            ("anime", [false; 3]),
            ("", [false; 3]),
        ] {
            assert_eq!(
                answers(|d| d.own_kind_asides.contains(&aside)),
                own_kind,
                "{aside}"
            );
        }
    }

    #[test]
    fn only_series_and_anime_convert_and_only_into_each_other() {
        let facets = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime];
        assert_eq!(
            answers(|d| facets.clone().map(|other| d.converts_to(&other))),
            [
                [false, false, false],
                [false, false, true],
                [false, true, false]
            ]
        );
    }

    #[test]
    fn settings_keep_the_stored_keys_and_defaults() {
        assert_eq!(
            answers(|d| d.settings.library_path_key),
            ["movies.path", "series.path", "anime.path"]
        );
        assert_eq!(
            answers(|d| d.settings.root_folders_key),
            [
                "movies.root_folders",
                "series.root_folders",
                "anime.root_folders"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.default_library_path),
            ["/data/movies", "/data/series", "/data/anime"]
        );
        assert_eq!(
            answers(|d| d.settings.rename_template_key),
            [
                "rename.template.movie.global",
                "rename.template.series.global",
                "rename.template.anime.global"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.default_rename_template),
            [
                "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}",
                "{title} - S{season:2}E{episode:2} - {quality}{?quality_profile: - {quality_profile}}.{ext}",
                "{title} - S{season_order:2}E{episode:2}{?absolute_episode: ({absolute_episode})}{?episode_title: - {episode_title|truncate:64}} - {quality}{?quality_profile: - {quality_profile}}.{ext}"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.default_folder_template),
            ["{title} ({year})"; 3]
        );
        assert_eq!(
            answers(|d| d.settings.rename_collision_policy_key),
            [
                "rename.collision_policy.movie.global",
                "rename.collision_policy.series.global",
                "rename.collision_policy.anime.global"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.rename_missing_metadata_policy_key),
            [
                "rename.missing_metadata_policy.movie.global",
                "rename.missing_metadata_policy.series.global",
                "rename.missing_metadata_policy.anime.global"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.nfo_write_on_import_key),
            [
                "nfo.write_on_import.movie",
                "nfo.write_on_import.series",
                "nfo.write_on_import.anime"
            ]
        );
        assert_eq!(
            answers(|d| d.settings.plexmatch_write_on_import_key),
            [
                None,
                Some("plexmatch.write_on_import.series"),
                Some("plexmatch.write_on_import.anime")
            ]
        );
        assert_eq!(
            answers(|d| d.settings.monitor_specials_key),
            [
                None,
                Some("series.monitor_specials"),
                Some("anime.monitor_specials")
            ]
        );
    }

    #[test]
    fn a_registered_handler_answers_from_its_definition() {
        use crate::{FacetHandler, MovieFacetHandler, SeriesFacetHandler};

        let handlers: [Box<dyn FacetHandler>; 3] = [
            Box::new(MovieFacetHandler),
            Box::new(SeriesFacetHandler::new(MediaFacet::Series)),
            Box::new(SeriesFacetHandler::new(MediaFacet::Anime)),
        ];
        for (handler, definition) in handlers.iter().zip(facet_definitions()) {
            assert_eq!(handler.definition(), *definition);
            assert_eq!(handler.facet_id(), definition.id);
            assert_eq!(handler.has_episodes(), definition.has_episodes);
            assert_eq!(
                handler.library_path_key(),
                definition.settings.library_path_key
            );
        }
    }
}
