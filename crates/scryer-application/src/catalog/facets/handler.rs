use async_trait::async_trait;
use chrono::Utc;
use scryer_domain::{ExternalId, MediaFacet};

use crate::catalog::facets::definition::{FacetDefinition, facet_definition};
use crate::{
    AnimeMapping, AnimeMovie, AppResult, DiscoveryTitle, EpisodeMetadata, MetadataFieldUpdate,
    MetadataGateway, MovieMetadata, SeasonMetadata, SeriesMetadata, TitleMetadataUpdate,
};

/// Result of hydrating a title's metadata from a metadata gateway.
/// Movies return empty seasons/episodes. Series include full season/episode data.
#[derive(Default)]
pub struct HydrationResult {
    pub metadata_update: TitleMetadataUpdate,
    pub seasons: Vec<SeasonMetadata>,
    pub episodes: Vec<EpisodeMetadata>,
    pub anime_mappings: Vec<AnimeMapping>,
    pub anime_movies: Vec<AnimeMovie>,
    /// Community season layout for an anime series; `None` for every other
    /// facet and for anime SMG has no bridge for.
    pub anime_numbering_bridge: Option<scryer_domain::AnimeNumberingBridge>,
    /// TVDB's published episode orders, when this hydration asked for them.
    /// Empty for movies and for bulk hydration, which cannot request them.
    pub episode_orders: Vec<scryer_domain::EpisodeOrderSet>,
    pub movie_metadata: std::collections::HashMap<i64, MovieMetadata>,
    pub more_like_this: Vec<DiscoveryTitle>,
    /// The series-level facts [`TitleMetadataUpdate`] does not carry (genres, content ratings,
    /// MDBList, awards), kept so a caller that needs them — the media-request metadata snapshot —
    /// does not have to call the gateway a second time.
    ///
    /// The season/episode/anime vectors on this copy are intentionally left empty: they are
    /// already on the `HydrationResult` itself, and duplicating a long-running show's episode
    /// list on every hydration would double a library scan's peak allocation for one caller.
    pub raw_series: Option<SeriesMetadata>,
}

pub(crate) fn external_ids_from_hydration_metadata(
    mut external_ids: Vec<ExternalId>,
    metadata_update: &TitleMetadataUpdate,
) -> Vec<ExternalId> {
    if let Some(imdb_id) = metadata_update
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
    {
        external_ids.push(ExternalId::new("imdb".to_string(), imdb_id));
    }
    external_ids.extend(metadata_update.extra_external_ids.iter().cloned());
    external_ids
}

#[derive(Clone, Copy)]
pub struct RenameFacetSettings {
    pub scope_id: &'static str,
    pub collision_policy_key: &'static str,
    pub missing_metadata_policy_key: &'static str,
}

pub fn rename_facet_settings(facet: &MediaFacet) -> RenameFacetSettings {
    let definition = facet_definition(facet);
    RenameFacetSettings {
        scope_id: definition.id,
        collision_policy_key: definition.settings.rename_collision_policy_key,
        missing_metadata_policy_key: definition.settings.rename_missing_metadata_policy_key,
    }
}

fn non_empty(s: String) -> Option<String> {
    if s.trim().is_empty() { None } else { Some(s) }
}

fn original_language_update(language: Option<&str>) -> MetadataFieldUpdate<String> {
    language
        .and_then(crate::normalize_detected_audio_language_code)
        .map_or(MetadataFieldUpdate::Unchanged, MetadataFieldUpdate::Set)
}

/// Pick the mapping that describes the title itself.
///
/// AniBridge hands us one mapping per TVDB season, ordered by season, so the
/// season-0 entry (specials, and for some series a prequel movie carrying its
/// own AniDB/MAL ids) can be listed first. Stamping those ids onto the series
/// mints an identity that belongs to a different title, so prefer the lowest
/// *positive* season — season 1 is the series proper — and fall back to a
/// season-0/unknown-season mapping only when there is no positive-season one.
pub(crate) fn primary_anime_mapping(anime_mappings: &[AnimeMapping]) -> Option<&AnimeMapping> {
    let lowest_positive_season = |skip_specials: bool| {
        anime_mappings
            .iter()
            .filter(|mapping| mapping.thetvdb_season.is_some_and(|season| season > 0))
            .filter(|mapping| !skip_specials || mapping.mapping_type != "S")
            .min_by_key(|mapping| mapping.thetvdb_season.unwrap_or(i32::MAX))
    };

    lowest_positive_season(true)
        .or_else(|| lowest_positive_season(false))
        .or_else(|| {
            anime_mappings
                .iter()
                .find(|mapping| mapping.mapping_type != "S")
        })
        .or(anime_mappings.first())
}

fn primary_anime_mapping_extra_external_ids(anime_mappings: &[AnimeMapping]) -> Vec<ExternalId> {
    let Some(mapping) = primary_anime_mapping(anime_mappings) else {
        return Vec::new();
    };

    let mut external_ids = Vec::new();
    // AniDB/MAL/AniList/Kitsu/Simkl ids always name an anime entry.
    push_positive_kinded_external_id(&mut external_ids, "mal", ANIME_KIND, mapping.mal_id);
    push_positive_kinded_external_id(&mut external_ids, "anilist", ANIME_KIND, mapping.anilist_id);
    push_positive_kinded_external_id(&mut external_ids, "anidb", ANIME_KIND, mapping.anidb_id);
    push_positive_kinded_external_id(&mut external_ids, "kitsu", ANIME_KIND, mapping.kitsu_id);
    push_positive_kinded_external_id(&mut external_ids, "simkl", ANIME_KIND, mapping.simkl_id);

    // The shared sources are ambiguous on their own -- a mapping's TVDB id may
    // name a movie or a series -- so they are only stamped when the mapping
    // says which. The SMG title already carries these ids with kinds, so
    // dropping an undecidable one loses nothing.
    if let Some(kind) = anime_mapping_entity_kind(mapping) {
        push_positive_kinded_external_id(&mut external_ids, "tvdb", kind, mapping.thetvdb_id);
        push_positive_kinded_external_id(&mut external_ids, "tmdb", kind, mapping.themoviedb_id);
        push_positive_imdb_external_id(&mut external_ids, kind, mapping.imdb_id);
        push_positive_kinded_external_id(&mut external_ids, "trakt", kind, mapping.trakt_id);
    }
    external_ids
}

const ANIME_KIND: &str = "anime";

/// The entity kind an anime mapping's shared (TVDB/TMDB/IMDb/Trakt) ids name,
/// or `None` when the mapping does not say.
fn anime_mapping_entity_kind(mapping: &AnimeMapping) -> Option<&'static str> {
    match mapping
        .global_media_type
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "show" | "shows" | "series" | "tv" | "tvshow" | "tv_show" => Some("series"),
        "movie" | "movies" | "film" => Some("movie"),
        _ => None,
    }
}

fn push_positive_kinded_external_id(
    external_ids: &mut Vec<ExternalId>,
    source: &str,
    kind: &str,
    value: Option<i64>,
) {
    if let Some(value) = value.filter(|value| *value > 0) {
        external_ids.push(ExternalId::with_kind(source, kind, value.to_string()));
    }
}

fn push_positive_imdb_external_id(
    external_ids: &mut Vec<ExternalId>,
    kind: &str,
    value: Option<i64>,
) {
    let Some(imdb_id) = value
        .filter(|value| *value > 0)
        .and_then(|value| crate::normalize::normalize_imdb_id(&value.to_string()))
    else {
        return;
    };
    external_ids.push(ExternalId::with_kind("imdb", kind, imdb_id));
}

/// Build a [`HydrationResult`] from an already-fetched [`MovieMetadata`].
///
/// Shared by the single-title facet handler path and the bulk hydration loop.
pub fn movie_to_hydration_result(movie: MovieMetadata, language: &str) -> HydrationResult {
    // Preserve gateway identities, then supplement the typed movie fields:
    // SMG's own id names a title, the provider ids name a movie, and the AniDB
    // id names an anime entry.
    let mut extra_external_ids = movie.external_ids;
    if let Some(smg_id) = movie.smg_id {
        extra_external_ids.push(scryer_domain::ExternalId::with_kind(
            "smg",
            "title",
            smg_id.to_string(),
        ));
    }
    push_positive_kinded_external_id(&mut extra_external_ids, "tvdb", "movie", movie.tvdb_id);
    if let Some(imdb_id) = crate::normalize::normalize_imdb_id(movie.imdb_id.as_str()) {
        extra_external_ids.push(scryer_domain::ExternalId::with_kind(
            "imdb", "movie", imdb_id,
        ));
    }
    if let Some(anidb_id) = movie.anidb_id {
        extra_external_ids.push(scryer_domain::ExternalId::with_kind(
            "anidb",
            ANIME_KIND,
            anidb_id.to_string(),
        ));
    }
    if let Some(tmdb_id) = movie.tmdb_id {
        extra_external_ids.push(scryer_domain::ExternalId::with_kind(
            "tmdb",
            "movie",
            tmdb_id.to_string(),
        ));
    }

    let update = TitleMetadataUpdate {
        name: non_empty(movie.name),
        year: movie.year.filter(|&y| y > 0),
        overview: non_empty(movie.overview),
        poster_url: non_empty(movie.poster_url),
        background_url: movie.background_url.and_then(non_empty),
        sort_title: non_empty(movie.sort_title),
        slug: non_empty(movie.slug),
        imdb_id: non_empty(movie.imdb_id),
        runtime_minutes: if movie.runtime_minutes > 0 {
            Some(movie.runtime_minutes)
        } else {
            None
        },
        popularity: movie.popularity.filter(|value| value.is_finite()),
        canonical_tags: movie.canonical_tags,
        content_status: non_empty(movie.content_status),
        language: original_language_update(movie.original_language.as_deref()),
        first_aired: None,
        network: None,
        studio: non_empty(movie.studio),
        country: None,
        aliases: vec![],
        metadata_language: Some(language.to_string()),
        metadata_fetched_at: Some(Utc::now().to_rfc3339()),
        digital_release_date: movie.tmdb_release_date,
        movie_release_dates: movie.movie_release_dates,
        ratings: Some(movie.ratings),
        content_ratings: Some(movie.content_ratings),
        production_companies: Some(movie.production_companies),
        awards: Some(movie.awards),
        credits: Some(movie.credits),
        artworks: Some(movie.artworks),
        extra_external_ids,
        ..Default::default()
    };
    HydrationResult {
        metadata_update: update,
        seasons: vec![],
        episodes: vec![],
        anime_mappings: vec![],
        anime_movies: vec![],
        anime_numbering_bridge: None,
        episode_orders: Vec::new(),
        movie_metadata: std::collections::HashMap::new(),
        more_like_this: vec![],
        raw_series: None,
    }
}

pub(crate) async fn hydrate_referenced_movie_metadata(
    gateway: &dyn MetadataGateway,
    series_items: &[&SeriesMetadata],
    language: &str,
) -> AppResult<std::collections::HashMap<i64, MovieMetadata>> {
    let movie_tvdb_ids = series_items
        .iter()
        .flat_map(|series| series.anime_movies.iter())
        .filter_map(|movie| movie.movie_tvdb_id)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if movie_tvdb_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }

    Ok(gateway
        .get_metadata_bulk(&movie_tvdb_ids, &[], language)
        .await?
        .movies)
}

/// The identity a series fetched through SMG's title surface adds to the title.
///
/// Keep both provider identities regardless of which provider is primary.
/// SMG's title id addresses subsequent hydration and redirects.
fn series_title_extra_external_ids(
    series: &SeriesMetadata,
    existing: &[ExternalId],
) -> Vec<ExternalId> {
    let mut external_ids = Vec::new();
    if let Some(smg_id) = series.smg_id.filter(|id| *id > 0) {
        external_ids.push(ExternalId::with_kind("smg", "title", smg_id.to_string()));
    }
    push_positive_kinded_external_id(&mut external_ids, "tvdb", "series", Some(series.tvdb_id));
    if let Some(tmdb_id) = series.tmdb_id.filter(|id| *id > 0) {
        let value = tmdb_id.to_string();
        // Only an id that can stand for the series counts: an anime mapping
        // for a film carries `tmdb:movie:N`, which TMDB numbers apart from
        // series `N`.
        let already_present = existing.iter().any(|external_id| {
            external_id.source.eq_ignore_ascii_case("tmdb")
                && external_id.value.trim() == value
                && crate::normalize::external_id_kind_fits_facet(external_id, &MediaFacet::Series)
        });
        if !already_present {
            external_ids.push(ExternalId::with_kind("tmdb", "series", value));
        }
    }
    external_ids
}

/// Build a [`HydrationResult`] from an already-fetched [`SeriesMetadata`].
pub fn series_to_hydration_result(series: SeriesMetadata, language: &str) -> HydrationResult {
    let mut extra_external_ids = primary_anime_mapping_extra_external_ids(&series.anime_mappings);
    extra_external_ids.extend(series.external_ids.iter().cloned());
    for external_id in series_title_extra_external_ids(&series, &extra_external_ids) {
        if !extra_external_ids.contains(&external_id) {
            extra_external_ids.push(external_id);
        }
    }
    // Carry the series-level facts `TitleMetadataUpdate` has no home for. Only the cheap fields
    // are copied; see `HydrationResult::raw_series`.
    let raw_series = SeriesMetadata {
        external_ids: series.external_ids.clone(),
        target_key: series.target_key.clone(),
        smg_id: series.smg_id,
        primary_source: series.primary_source.clone(),
        tvdb_id: series.tvdb_id,
        tmdb_id: series.tmdb_id,
        name: series.name.clone(),
        sort_name: series.sort_name.clone(),
        slug: series.slug.clone(),
        year: series.year,
        content_status: series.content_status.clone(),
        first_aired: series.first_aired.clone(),
        overview: series.overview.clone(),
        network: series.network.clone(),
        runtime_minutes: series.runtime_minutes,
        poster_url: series.poster_url.clone(),
        background_url: series.background_url.clone(),
        original_language: series.original_language.clone(),
        country: series.country.clone(),
        canonical_tags: series.canonical_tags.clone(),
        ratings: series.ratings.clone(),
        genres: series.genres.clone(),
        content_ratings: series.content_ratings.clone(),
        mdblist: series.mdblist.clone(),
        awards: series.awards.clone(),
        ..Default::default()
    };
    let update = TitleMetadataUpdate {
        name: non_empty(series.name),
        year: series.year.filter(|&y| y > 0),
        overview: non_empty(series.overview),
        poster_url: non_empty(series.poster_url),
        background_url: series.background_url.and_then(non_empty),
        sort_title: non_empty(series.sort_name),
        slug: non_empty(series.slug),
        imdb_id: None,
        runtime_minutes: if series.runtime_minutes > 0 {
            Some(series.runtime_minutes)
        } else {
            None
        },
        canonical_tags: series.canonical_tags,
        content_status: non_empty(series.content_status),
        language: original_language_update(series.original_language.as_deref()),
        first_aired: non_empty(series.first_aired),
        network: non_empty(series.network),
        studio: None,
        country: non_empty(series.country),
        aliases: series.aliases,
        tagged_aliases: series.tagged_aliases,
        metadata_language: Some(language.to_string()),
        metadata_fetched_at: Some(Utc::now().to_rfc3339()),
        ratings: Some(series.ratings),
        content_ratings: Some(series.content_ratings),
        awards: Some(series.awards),
        credits: Some(series.credits),
        artworks: Some(series.artworks),
        extra_external_ids,
        ..Default::default()
    };
    HydrationResult {
        metadata_update: update,
        seasons: series.seasons,
        episodes: series.episodes,
        anime_mappings: series.anime_mappings,
        anime_movies: series.anime_movies,
        anime_numbering_bridge: series.anime_numbering_bridge,
        episode_orders: series.episode_orders,
        movie_metadata: std::collections::HashMap::new(),
        more_like_this: vec![],
        raw_series: Some(raw_series),
    }
}

/// Configuration and strategies for a specific media facet.
/// Each facet (movie, series, anime) implements this trait to define
/// its metadata hydration, rename strategy, import routing, and
/// acquisition behavior.
#[async_trait]
pub trait FacetHandler: Send + Sync {
    /// The domain enum variant this handler covers.
    fn facet(&self) -> MediaFacet;

    /// What the facet is and what it supports.
    fn definition(&self) -> &'static FacetDefinition {
        facet_definition(&self.facet())
    }

    /// String ID used in settings keys, database columns, audit logs.
    /// e.g. "movie", "series", "anime"
    fn facet_id(&self) -> &str {
        self.definition().id
    }

    /// Download client category string.
    fn download_category(&self) -> &str {
        self.definition().download_category
    }

    /// Settings key for the library root path (e.g. "movies.path").
    fn library_path_key(&self) -> &str {
        self.definition().settings.library_path_key
    }

    /// Settings key for the root folders JSON array (e.g. "movies.root_folders").
    fn root_folders_key(&self) -> &str {
        self.definition().settings.root_folders_key
    }

    /// Default library root path.
    fn default_library_path(&self) -> &str {
        self.definition().settings.default_library_path
    }

    /// Whether this facet has episode-level structure.
    fn has_episodes(&self) -> bool {
        self.definition().has_episodes
    }

    /// Indexer search category (e.g. "movie", "series", "anime").
    fn search_category(&self) -> &str {
        self.definition().search_category
    }

    /// Hydrate a title's metadata by calling the metadata gateway.
    async fn hydrate_metadata(
        &self,
        gateway: &dyn MetadataGateway,
        tvdb_id: i64,
        language: &str,
    ) -> AppResult<HydrationResult>;

    /// Hydrate a series (or anime) by whichever identity the caller holds,
    /// so a series with no TVDB id can be hydrated by its SMG title id.
    /// Facets without series metadata reject it.
    async fn hydrate_series_metadata(
        &self,
        gateway: &dyn MetadataGateway,
        series_ref: &crate::SeriesTitleRef,
        language: &str,
    ) -> AppResult<HydrationResult> {
        let _ = (gateway, series_ref, language);
        Err(crate::AppError::validation_refused(
            crate::error_reasons::catalog::TITLES_NO_SERIES_METADATA,
            format!("{} titles have no series metadata", self.facet_id()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TitleCredit, TitleRatingSummary};

    fn anime_mapping(mapping_type: &str, anidb_id: Option<i64>) -> AnimeMapping {
        AnimeMapping {
            mal_id: None,
            mal_dub_id: None,
            anilist_id: None,
            anidb_id,
            kitsu_id: None,
            simkl_id: None,
            thetvdb_id: None,
            themoviedb_id: None,
            imdb_id: None,
            trakt_id: None,
            alt_tvdb_id: None,
            thetvdb_season: Some(1),
            thetvdb_part: None,
            score: None,
            anime_media_type: String::new(),
            global_media_type: String::new(),
            status: String::new(),
            mapping_type: mapping_type.to_string(),
            episode_mappings: vec![],
        }
    }

    fn test_series(anime_mappings: Vec<AnimeMapping>) -> SeriesMetadata {
        SeriesMetadata {
            target_key: None,
            tvdb_id: 12345,
            name: "Sword Art Online".to_string(),
            sort_name: "Sword Art Online".to_string(),
            slug: "sword-art-online".to_string(),
            year: Some(2012),
            content_status: String::new(),
            first_aired: String::new(),
            overview: String::new(),
            network: String::new(),
            runtime_minutes: 24,
            poster_url: String::new(),
            background_url: None,
            original_language: Some("jpn".to_string()),
            country: String::new(),
            canonical_tags: vec![],
            aliases: vec![],
            tagged_aliases: vec![],
            seasons: vec![],
            episodes: vec![],
            anime_mappings,
            anime_movies: vec![],
            anime_numbering_bridge: None,
            ratings: Default::default(),
            credits: Vec::new(),
            ..Default::default()
        }
    }

    #[test]
    fn series_hydration_uses_primary_anime_mapping_for_title_level_external_ids() {
        let mut secondary_mapping = anime_mapping("S", Some(9999));
        secondary_mapping.mal_id = Some(999);
        let mut primary_mapping = anime_mapping("R", Some(15146));
        primary_mapping.global_media_type = "show".to_string();
        primary_mapping.mal_id = Some(111_001);
        primary_mapping.anilist_id = Some(222_002);
        primary_mapping.kitsu_id = Some(444_004);
        primary_mapping.simkl_id = Some(555_005);
        primary_mapping.thetvdb_id = Some(12345);
        primary_mapping.themoviedb_id = Some(666_006);
        primary_mapping.imdb_id = Some(777_007);
        primary_mapping.trakt_id = Some(888_008);

        let result = series_to_hydration_result(
            test_series(vec![secondary_mapping, primary_mapping]),
            "eng",
        );

        // The anime-only sources are always `anime`; the shared sources are
        // stamped as `series` because this mapping says it describes a show.
        assert_eq!(
            result.metadata_update.extra_external_ids,
            vec![
                ExternalId::with_kind("mal", "anime", "111001"),
                ExternalId::with_kind("anilist", "anime", "222002"),
                ExternalId::with_kind("anidb", "anime", "15146"),
                ExternalId::with_kind("kitsu", "anime", "444004"),
                ExternalId::with_kind("simkl", "anime", "555005"),
                ExternalId::with_kind("tvdb", "series", "12345"),
                ExternalId::with_kind("tmdb", "series", "666006"),
                ExternalId::with_kind("imdb", "series", "tt777007"),
                ExternalId::with_kind("trakt", "series", "888008"),
            ]
        );
    }

    #[test]
    fn primary_anime_mapping_prefers_the_lowest_positive_tvdb_season() {
        // Shaped like SMG's AniBridge payload for Berserk (2016), tvdb 307111:
        // the season-0 mapping (the Golden Age Arc I movie, anidb 7991) is
        // listed first, ahead of the two broadcast seasons.
        let mut season_zero = anime_mapping("M", Some(7991));
        season_zero.thetvdb_season = Some(0);
        let mut season_one = anime_mapping("TV", Some(11851));
        season_one.thetvdb_season = Some(1);
        let mut season_two = anime_mapping("TV", Some(12414));
        season_two.thetvdb_season = Some(2);

        let mappings = vec![season_zero, season_one, season_two];

        assert_eq!(
            primary_anime_mapping(&mappings).and_then(|mapping| mapping.anidb_id),
            Some(11851)
        );
        assert!(
            primary_anime_mapping_extra_external_ids(&mappings)
                .contains(&ExternalId::with_kind("anidb", "anime", "11851"))
        );
    }

    #[test]
    fn anime_mapping_shared_source_ids_are_dropped_without_a_definite_kind() {
        // The mapping does not say what its TVDB/TMDB/IMDb/Trakt ids name, so
        // stamping them would mint an ambiguous identity. The SMG title
        // already carries those ids with kinds.
        let mut mapping = anime_mapping("R", Some(15146));
        mapping.global_media_type = String::new();
        mapping.thetvdb_id = Some(12345);
        mapping.themoviedb_id = Some(666_006);
        mapping.imdb_id = Some(777_007);
        mapping.trakt_id = Some(888_008);

        let external_ids = primary_anime_mapping_extra_external_ids(&[mapping]);

        assert_eq!(
            external_ids,
            vec![ExternalId::with_kind("anidb", "anime", "15146")]
        );
    }

    #[test]
    fn anime_mapping_movie_media_type_stamps_movie_kinds() {
        let mut mapping = anime_mapping("M", Some(7991));
        mapping.global_media_type = "movie".to_string();
        mapping.thetvdb_id = Some(7373);

        let external_ids = primary_anime_mapping_extra_external_ids(&[mapping]);

        assert_eq!(
            external_ids,
            vec![
                ExternalId::with_kind("anidb", "anime", "7991"),
                ExternalId::with_kind("tvdb", "movie", "7373"),
            ]
        );
    }

    #[test]
    fn primary_anime_mapping_skips_specials_within_positive_seasons() {
        let mut special = anime_mapping("S", Some(100));
        special.thetvdb_season = Some(1);
        let mut regular = anime_mapping("TV", Some(200));
        regular.thetvdb_season = Some(2);

        assert_eq!(
            primary_anime_mapping(&[special, regular]).and_then(|mapping| mapping.anidb_id),
            Some(200)
        );
    }

    #[test]
    fn primary_anime_mapping_falls_back_when_no_positive_season_exists() {
        let mut special = anime_mapping("S", Some(100));
        special.thetvdb_season = Some(0);
        let mut regular = anime_mapping("M", Some(200));
        regular.thetvdb_season = None;

        assert_eq!(
            primary_anime_mapping(&[special, regular]).and_then(|mapping| mapping.anidb_id),
            Some(200)
        );

        let mut only_special = anime_mapping("S", Some(300));
        only_special.thetvdb_season = Some(0);
        assert_eq!(
            primary_anime_mapping(&[only_special]).and_then(|mapping| mapping.anidb_id),
            Some(300)
        );
        assert!(primary_anime_mapping(&[]).is_none());
    }

    fn tmdb_primary_series_with_mapping(global_media_type: &str) -> SeriesMetadata {
        let mut mapping = anime_mapping("R", Some(15_003));
        mapping.global_media_type = global_media_type.to_string();
        mapping.themoviedb_id = Some(515_003);
        let mut series = test_series(vec![mapping]);
        series.name = "Fixture Tmdb Series".to_string();
        series.tvdb_id = 0;
        series.tmdb_id = Some(515_003);
        series
    }

    fn tmdb_ids(result: &HydrationResult) -> Vec<ExternalId> {
        result
            .metadata_update
            .extra_external_ids
            .iter()
            .filter(|external_id| external_id.source == "tmdb")
            .cloned()
            .collect()
    }

    #[test]
    fn hydration_preserves_all_gateway_external_ids() {
        let external_ids = vec![
            ExternalId::with_kind("imdb", "series", "tt1234567"),
            ExternalId::with_kind("tmdb", "series", "136315"),
            ExternalId::with_kind("tmdb", "movie", "9001"),
            ExternalId::with_kind("trakt", "series", "123"),
            ExternalId::new("custom-provider", "opaque-id"),
        ];
        let mut series = test_series(vec![]);
        series.external_ids = external_ids.clone();
        let result = series_to_hydration_result(series, "eng");
        for id in &external_ids {
            assert!(
                result.metadata_update.extra_external_ids.contains(id),
                "{id:?}"
            );
        }
        assert_eq!(result.raw_series.unwrap().external_ids, external_ids);

        let movie = MovieMetadata {
            external_ids: external_ids.clone(),
            ..Default::default()
        };
        assert_eq!(
            movie_to_hydration_result(movie, "eng")
                .metadata_update
                .extra_external_ids,
            external_ids
        );
    }

    #[test]
    fn tvdb_backed_series_hydration_preserves_tmdb_id() {
        let mut series = test_series(vec![]);
        assert!(series.tvdb_id > 0);
        series.tmdb_id = Some(136315);

        let result = series_to_hydration_result(series, "eng");

        assert_eq!(
            tmdb_ids(&result),
            vec![ExternalId::with_kind("tmdb", "series", "136315")]
        );
    }

    #[test]
    fn a_movie_kinded_tmdb_id_does_not_stand_in_for_the_series_id() {
        let result = series_to_hydration_result(tmdb_primary_series_with_mapping("movie"), "eng");

        assert_eq!(
            tmdb_ids(&result),
            vec![
                ExternalId::with_kind("tmdb", "movie", "515003"),
                ExternalId::with_kind("tmdb", "series", "515003"),
            ]
        );
    }

    #[test]
    fn a_series_kinded_tmdb_id_is_not_added_twice() {
        let result = series_to_hydration_result(tmdb_primary_series_with_mapping("show"), "eng");

        assert_eq!(
            tmdb_ids(&result),
            vec![ExternalId::with_kind("tmdb", "series", "515003")]
        );
    }

    #[test]
    fn series_hydration_sets_original_language_independently_of_display_locale() {
        let mut series = test_series(vec![]);
        series.original_language = Some("JA".to_string());

        let result = series_to_hydration_result(series, "eng");

        assert_eq!(
            result.metadata_update.language,
            MetadataFieldUpdate::Set("jpn".to_string())
        );
        assert_eq!(
            result.metadata_update.metadata_language.as_deref(),
            Some("eng")
        );
    }

    #[test]
    fn series_hydration_preserves_language_when_original_language_is_missing() {
        let mut series = test_series(vec![]);
        series.original_language = None;

        let result = series_to_hydration_result(series, "eng");

        assert_eq!(
            result.metadata_update.language,
            MetadataFieldUpdate::Unchanged
        );
    }

    #[test]
    fn series_hydration_preserves_language_when_original_language_is_invalid() {
        let mut series = test_series(vec![]);
        series.original_language = Some("und".to_string());

        let result = series_to_hydration_result(series, "eng");

        assert_eq!(
            result.metadata_update.language,
            MetadataFieldUpdate::Unchanged
        );
    }

    #[test]
    fn rename_facet_settings_for_anime_use_anime_scope_and_keys() {
        let settings = rename_facet_settings(&MediaFacet::Anime);
        assert_eq!(settings.scope_id, "anime");
        assert_eq!(
            settings.collision_policy_key,
            "rename.collision_policy.anime.global"
        );
        assert_eq!(
            settings.missing_metadata_policy_key,
            "rename.missing_metadata_policy.anime.global"
        );
    }

    fn test_movie(credits: Vec<TitleCredit>) -> MovieMetadata {
        MovieMetadata {
            target_key: None,
            smg_id: None,
            primary_source: "tvdb".to_string(),
            tvdb_id: Some(909),
            name: "Fixture Movie".to_string(),
            slug: "fixture-movie".to_string(),
            year: Some(2026),
            content_status: String::new(),
            overview: String::new(),
            poster_url: String::new(),
            background_url: None,
            language: "eng".to_string(),
            original_language: Some("eng".to_string()),
            runtime_minutes: 90,
            sort_title: "fixture movie".to_string(),
            imdb_id: String::new(),
            tmdb_id: None,
            popularity: None,
            anidb_id: None,
            canonical_tags: vec![],
            studio: String::new(),
            production_companies: Vec::new(),
            tmdb_release_date: None,
            ratings: Default::default(),
            credits,
            ..Default::default()
        }
    }

    fn test_credits() -> Vec<TitleCredit> {
        vec![
            TitleCredit {
                kind: "actor".to_string(),
                person_id: "p1".to_string(),
                person_name: "Lead Actor".to_string(),
                person_original_name: "主演".to_string(),
                person_image_url: "https://example.test/p1.jpg".to_string(),
                person_source: "tmdb".to_string(),
                person_external_id: "tmdb-1".to_string(),
                character_name: "Hero".to_string(),
                language: "eng".to_string(),
                billing_order: 0,
                episode_count: Some(12),
            },
            TitleCredit {
                kind: "director".to_string(),
                person_id: "p2".to_string(),
                person_name: "The Director".to_string(),
                billing_order: 1,
                ..Default::default()
            },
        ]
    }

    struct CreditsMetadataGateway;

    #[async_trait]
    impl MetadataGateway for CreditsMetadataGateway {
        async fn search_tvdb(
            &self,
            _query: &str,
            _type_hint: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<crate::MetadataSearchItem>> {
            unimplemented!("credits fixture gateway only serves title metadata")
        }

        async fn search_tvdb_batch(
            &self,
            _queries: &[crate::MetadataSearchQuery],
            _language: &str,
        ) -> AppResult<
            std::collections::HashMap<crate::MetadataSearchQuery, Vec<crate::MetadataSearchItem>>,
        > {
            unimplemented!("credits fixture gateway only serves title metadata")
        }

        async fn search_tvdb_rich(
            &self,
            _query: &str,
            _type_hint: &str,
            _limit: i32,
            _language: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<crate::RichMetadataSearchItem>> {
            unimplemented!("credits fixture gateway only serves title metadata")
        }

        async fn search_tvdb_multi(
            &self,
            _query: &str,
            _limit: i32,
            _language: &str,
        ) -> AppResult<crate::MultiMetadataSearchResult> {
            unimplemented!("credits fixture gateway only serves title metadata")
        }

        async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
            Ok(test_movie(test_credits()))
        }

        async fn get_series_titles(
            &self,
            refs: &[crate::SeriesTitleRef],
            _language: &str,
            _include_episodes: bool,
            _include_episode_orders: bool,
        ) -> AppResult<crate::SeriesTitleBulkResult> {
            let by_ref_index = (0..refs.len())
                .map(|index| {
                    let mut series = test_series(vec![]);
                    series.credits = test_credits();
                    (index, series)
                })
                .collect();
            Ok(crate::SeriesTitleBulkResult {
                by_ref_index,
                ..Default::default()
            })
        }

        async fn get_metadata_bulk(
            &self,
            movie_tvdb_ids: &[i64],
            series_tvdb_ids: &[i64],
            language: &str,
        ) -> AppResult<crate::BulkMetadataResult> {
            assert_eq!(movie_tvdb_ids, &[808, 909]);
            assert!(series_tvdb_ids.is_empty());
            assert_eq!(language, "eng");
            let mut movie = test_movie(test_credits());
            movie.ratings = TitleRatingSummary {
                rating: Some(8.4),
                rating_sources: vec!["tmdb".to_string()],
                external_ratings: vec![],
            };
            Ok(crate::BulkMetadataResult {
                movies: std::collections::HashMap::from([(909, movie)]),
                series: std::collections::HashMap::new(),
            })
        }
    }

    fn test_anime_movie(tvdb_id: Option<i64>) -> AnimeMovie {
        AnimeMovie {
            movie_tvdb_id: tvdb_id,
            movie_tmdb_id: None,
            movie_imdb_id: None,
            movie_mal_id: None,
            movie_anidb_id: None,
            name: "Fixture Movie".to_string(),
            slug: "fixture-movie".to_string(),
            year: Some(2026),
            content_status: "released".to_string(),
            overview: String::new(),
            poster_url: String::new(),
            language: "eng".to_string(),
            runtime_minutes: 90,
            sort_title: "fixture movie".to_string(),
            imdb_id: String::new(),
            studio: String::new(),
            digital_release_date: None,
            association_confidence: "high".to_string(),
            continuity_status: "canon".to_string(),
            movie_form: "movie".to_string(),
            placement: "ordered".to_string(),
            confidence: "high".to_string(),
            signal_summary: String::new(),
        }
    }

    #[test]
    fn movie_hydration_carries_the_complete_credit_list() {
        let result = movie_to_hydration_result(test_movie(test_credits()), "eng");

        assert_eq!(result.metadata_update.credits, Some(test_credits()));
    }

    #[test]
    fn movie_hydration_carries_the_smg_external_id() {
        let mut movie = test_movie(vec![]);
        movie.smg_id = Some(42_001);

        let result = movie_to_hydration_result(movie, "eng");

        assert!(
            result
                .metadata_update
                .extra_external_ids
                .contains(&ExternalId::with_kind("smg", "title", "42001"))
        );
    }

    #[test]
    fn series_hydration_carries_the_complete_credit_list() {
        let mut series = test_series(vec![]);
        series.credits = test_credits();

        let result = series_to_hydration_result(series, "eng");

        assert_eq!(result.metadata_update.credits, Some(test_credits()));
    }

    #[test]
    fn hydration_reports_an_empty_credit_list_as_a_clearing_replacement() {
        let movie = movie_to_hydration_result(test_movie(vec![]), "eng");
        let series = series_to_hydration_result(test_series(vec![]), "eng");

        assert_eq!(movie.metadata_update.credits, Some(vec![]));
        assert_eq!(series.metadata_update.credits, Some(vec![]));
    }

    #[tokio::test]
    async fn every_facet_handler_hydrates_credits() {
        let gateway = CreditsMetadataGateway;
        let handlers: Vec<Box<dyn FacetHandler>> = vec![
            Box::new(crate::catalog::facets::movie::MovieFacetHandler),
            Box::new(crate::catalog::facets::series::SeriesFacetHandler::new(
                MediaFacet::Series,
            )),
            Box::new(crate::catalog::facets::series::SeriesFacetHandler::new(
                MediaFacet::Anime,
            )),
        ];

        for handler in handlers {
            let result = handler
                .hydrate_metadata(&gateway, 12345, "eng")
                .await
                .expect("facet hydration should succeed");
            assert_eq!(
                result.metadata_update.credits,
                Some(test_credits()),
                "{} hydration must persist credits",
                handler.facet_id()
            );
        }
    }

    #[tokio::test]
    async fn referenced_movie_hydration_deduplicates_ids() {
        let mut first = test_series(vec![]);
        first.anime_movies = vec![test_anime_movie(Some(909)), test_anime_movie(Some(909))];
        let mut second = test_series(vec![]);
        second.anime_movies = vec![test_anime_movie(Some(808)), test_anime_movie(None)];

        let hydrated =
            hydrate_referenced_movie_metadata(&CreditsMetadataGateway, &[&first, &second], "eng")
                .await
                .expect("linked movie metadata hydration");

        assert_eq!(hydrated.len(), 1);
        assert_eq!(hydrated[&909].ratings.rating, Some(8.4));
        assert_eq!(hydrated[&909].credits, test_credits());
        assert!(!hydrated.contains_key(&808));
    }

    #[test]
    fn rename_facet_settings_for_series_remain_series_owned() {
        let settings = rename_facet_settings(&MediaFacet::Series);
        assert_eq!(settings.scope_id, "series");
        assert_eq!(
            settings.collision_policy_key,
            "rename.collision_policy.series.global"
        );
        assert_eq!(
            settings.missing_metadata_policy_key,
            "rename.missing_metadata_policy.series.global"
        );
    }
}
