use crate::{
    AcquisitionScopeState, AnimeSearchNumberingContext, FacetRegistry,
    IndexerSearchNumberingContext,
};
use scryer_domain::{AbsoluteScale, AnimeNumberingBridge, Episode, EpisodeType, ExternalId, Title};

pub(crate) struct SearchQueryResult {
    pub(crate) queries: Vec<String>,
    pub(crate) imdb_id: Option<String>,
    pub(crate) tmdb_id: Option<String>,
    pub(crate) tvdb_id: Option<String>,
    pub(crate) anidb_id: Option<String>,
    pub(crate) mal_id: Option<String>,
    pub(crate) category: String,
    pub(crate) season: Option<u32>,
    pub(crate) episode: Option<u32>,
    pub(crate) numbering_context: IndexerSearchNumberingContext,
}

/// Build the text queries and id parameters for one wanted item.
///
/// `anime_numbering_bridge` is the title's community (per-cour) season layout
/// when the catalog stores one. It only ever *adds* queries, after the ones
/// this function already produced, so a title without a bridge searches
/// exactly as it does today.
///
/// `absolute_scale` is the title's absolute scale; every absolute number a
/// query carries is read on it.
///
/// `catalog_episodes` is the title's episode list when the caller has it; the
/// community forms never name one of those other episodes. See
/// [`crate::anime_numbering::community_coordinates_for_tvdb_episode`].
pub(crate) fn build_search_queries(
    title: &Title,
    item: &AcquisitionScopeState,
    episode: Option<&Episode>,
    facet_registry: &FacetRegistry,
    anime_numbering_bridge: Option<&AnimeNumberingBridge>,
    absolute_scale: AbsoluteScale,
    catalog_episodes: Option<&[Episode]>,
) -> SearchQueryResult {
    let imdb_id = imdb_id_from_title(title);
    let tmdb_id = tmdb_id_from_external_ids(&title.external_ids);
    let tvdb_id = tvdb_id_from_external_ids(&title.external_ids);
    let anidb_id = anidb_id_from_external_ids(&title.external_ids);
    let mal_id = mal_id_from_external_ids(&title.external_ids);
    let query_title = indexer_search_title(&title.name);

    let category = facet_registry
        .get(&title.facet)
        .map(|handler| handler.search_category().to_string())
        .unwrap_or_else(|| "series".to_string());

    match item.media_type.as_str() {
        "movie" | "series_movie" => build_movie_search_queries(title, &item.media_type, category),
        "episode" => {
            let mut queries = Vec::new();
            let mut season_param: Option<u32> = None;
            let mut episode_param: Option<u32> = None;
            let mut numbering_context = IndexerSearchNumberingContext::default();

            if let Some(episode) = episode {
                // Season 0 is a real season — the specials season — so it is
                // reported as `Some(0)` rather than folded into "no season".
                // The acceptance layer needs that distinction: with no expected
                // season, a release parsed as S01E02 satisfies the wanted
                // S00E02 special on the episode number alone. Season 0 is still
                // not a searchable Newznab parameter, and the request builder
                // and the season-pack lane drop it before it reaches an
                // indexer.
                let parsed_season = episode
                    .season_number
                    .as_deref()
                    .and_then(|value| value.trim().parse::<u32>().ok());
                let season_num: usize = parsed_season.unwrap_or(0) as usize;
                let episode_num: usize = episode
                    .episode_number
                    .as_deref()
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0);

                season_param = parsed_season;
                if episode_num > 0 {
                    episode_param = Some(episode_num as u32);
                }

                if season_num > 0 && episode_num > 0 {
                    queries.push(format!(
                        "{} S{:0>2}E{:0>2}",
                        query_title, season_num, episode_num
                    ));
                    queries.push(format!("{} S{:0>2}", query_title, season_num));
                }

                if season_num == 0 && crate::facet_definition(&title.facet).uses_absolute_numbering
                {
                    if let Some(label) = episode
                        .episode_label
                        .as_deref()
                        .filter(|label| !label.is_empty())
                    {
                        queries.push(format!("{} {}", query_title, label));
                    }
                    if episode_num > 0 {
                        match episode.episode_type {
                            EpisodeType::Ova => {
                                queries.push(format!("{} OVA {:0>2}", query_title, episode_num));
                            }
                            EpisodeType::Standard
                            | EpisodeType::Special
                            | EpisodeType::Official
                            | EpisodeType::Ona
                            | EpisodeType::Alternate => {
                                queries
                                    .push(format!("{} Special {:0>2}", query_title, episode_num));
                            }
                            EpisodeType::Unknown => {}
                        }
                    }
                }

                if crate::facet_definition(&title.facet).uses_absolute_numbering
                    && let Some(absolute) = absolute_scale
                        .episode_absolute(episode)
                        .map(|value| value as usize)
                        .filter(|&value| value > 0 && value != episode_num)
                {
                    queries.insert(0, format!("{} {:0>3}", query_title, absolute));
                }

                if crate::facet_definition(&title.facet).uses_absolute_numbering
                    && !title.name.is_empty()
                {
                    queries.push(query_title.clone());
                }

                // Release groups number many anime per cour, not per TVDB
                // season, so a wanted episode of a long official season is
                // posted under a season and episode number the queries above
                // never mention. These extra forms ask for it the way the
                // groups actually name it.
                queries.extend(community_numbering_queries(
                    title,
                    Some(episode),
                    season_num as i32,
                    episode_num as i32,
                    anime_numbering_bridge,
                    absolute_scale,
                    catalog_episodes,
                ));
                numbering_context = community_numbering_context(
                    title,
                    season_num as i32,
                    episode_num as i32,
                    anime_numbering_bridge,
                    catalog_episodes,
                );

                if !queries.is_empty() {
                    let mut seen = std::collections::HashSet::new();
                    queries.retain(|query| seen.insert(query.to_ascii_lowercase()));
                }
            }

            if queries.is_empty() {
                queries.push(query_title.clone());
            }

            SearchQueryResult {
                queries,
                imdb_id,
                tmdb_id,
                tvdb_id,
                anidb_id,
                mal_id,
                category,
                season: season_param,
                episode: episode_param,
                numbering_context,
            }
        }
        _ => SearchQueryResult {
            queries: vec![],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category,
            season: None,
            episode: None,
            numbering_context: IndexerSearchNumberingContext::default(),
        },
    }
}

/// The community-numbered forms of one wanted TVDB episode: the community
/// `SxxEyy` pair, the cour's own title with a bare episode number (how a cour
/// with a distinct name is usually posted), and the absolute number in the
/// dashed form some groups prefer.
///
/// Returns nothing for a title with no bridge and for an episode no bridge
/// season covers. Season-level and pack queries are out of scope: the bridge
/// speaks about episodes.
///
/// `episode` is optional because the interactive lane searches from the season
/// and episode numbers a user typed and may have no catalog row to read an
/// absolute number from; the bridge's own `absolute_start` covers that case.
/// Where a wanted TVDB episode sits in the bridge's numbering, or `None` when
/// the title, the bridge or the episode puts it out of scope. The stored
/// bridge, not the title's facet, is the gate: bridges are stored for ordinary
/// series built from TVDB's alternate and DVD orders too.
///
/// The queries the search dispatches and the numberings the indexer-side guard
/// admits have to agree about that scope exactly: a community form asked for
/// but not admitted is the gap the admissible set exists to close, and it fails
/// silently. So both read it from here rather than each testing its own way in.
fn community_numbering_scope(
    title: &Title,
    season_num: i32,
    episode_num: i32,
    bridge: Option<&AnimeNumberingBridge>,
    catalog_episodes: Option<&[Episode]>,
) -> Option<crate::anime_numbering::CommunityCoordinates> {
    if title.name.trim().is_empty() {
        return None;
    }
    let bridge = bridge.filter(|bridge| {
        !bridge.is_empty() && crate::anime_numbering::title_admits_bridge(title, bridge)
    })?;
    // A TVDB alternate/DVD order widens the search only for a title the
    // operator pinned to it. Release groups numbering by a published alternate
    // order is the exception for an ordinary series, while a differing dvd
    // order is very common, so emitting these forms unconditionally would spend
    // an indexer hit per wanted episode across most of the library for a rare
    // payoff. An anime community bridge is the opposite case — the groups
    // really do post per cour — and keeps widening unconditionally.
    if bridge.source.is_tvdb_alternate_order()
        && !crate::anime_numbering::title_forces_alternate_numbering(title)
    {
        return None;
    }
    if season_num <= 0 || episode_num <= 0 {
        return None;
    }
    crate::anime_numbering::community_coordinates_for_tvdb_episode(
        bridge,
        season_num,
        episode_num,
        catalog_episodes,
    )
}

/// The AniDB entry of the bridge cour a wanted TVDB episode sits in, read from
/// the same scope the community query forms are, so the id an episode search
/// sends and the queries it asks agree about which cour the episode is in.
pub(crate) fn community_cour_anidb_id(
    title: &Title,
    season_num: i32,
    episode_num: i32,
    bridge: Option<&AnimeNumberingBridge>,
) -> Option<String> {
    community_numbering_scope(title, season_num, episode_num, bridge, None)?
        .anidb_id
        .map(|id| id.to_string())
}

pub(crate) fn community_numbering_queries(
    title: &Title,
    episode: Option<&Episode>,
    season_num: i32,
    episode_num: i32,
    bridge: Option<&AnimeNumberingBridge>,
    absolute_scale: AbsoluteScale,
    catalog_episodes: Option<&[Episode]>,
) -> Vec<String> {
    let Some(coordinates) =
        community_numbering_scope(title, season_num, episode_num, bridge, catalog_episodes)
    else {
        return Vec::new();
    };
    let query_title = indexer_search_title(&title.name);

    let mut queries = Vec::new();
    // Only a season number the bridge settles, and one that names no other
    // real episode of the title; the cour-title and absolute forms below do
    // not depend on it.
    if let Some(season) = coordinates.season.filter(|&season| season > 0)
        && coordinates.episode > 0
    {
        queries.push(format!(
            "{} S{:0>2}E{:0>2}",
            query_title, season, coordinates.episode
        ));
    }
    // A cour with its own name is posted under that name with a bare episode
    // number; using the series name there would find nothing.
    if let Some(season_title) =
        coordinates
            .season_title
            .as_deref()
            .map(str::trim)
            .filter(|season_title| {
                !season_title.is_empty() && !season_title.eq_ignore_ascii_case(title.name.trim())
            })
        && coordinates.episode > 0
    {
        queries.push(format!(
            "{} - {:0>2}",
            without_trailing_year(season_title),
            coordinates.episode
        ));
    }
    // The absolute number the catalog carries, or the one the bridge's season
    // start implies when the catalog has none — both on the title's scale.
    if let Some(absolute) = episode
        .and_then(|episode| absolute_scale.episode_absolute(episode))
        .and_then(|value| i32::try_from(value).ok())
        .filter(|&value| value > 0)
        .or_else(|| {
            bridge
                .and_then(|bridge| bridge.season(coordinates.entry_index))
                .and_then(|season| absolute_scale.season_absolute_start(season))
                .map(|start| start + coordinates.episode - 1)
                .filter(|&value| value > 0)
        })
    {
        let absolute_query = format!("{} - {:0>2}", query_title, absolute);
        // A cour named for the series plus a year asks the same thing here
        // when its episode number is also the absolute one.
        if !queries
            .iter()
            .any(|query| query.eq_ignore_ascii_case(&absolute_query))
        {
            queries.push(absolute_query);
        }
    }
    queries
}

/// `name` without the bracketed year that ends it, as in `Name (2026)` or
/// `Name [2026]`. The metadata adds the year to tell entries apart; release
/// names rarely carry it, and an indexer matches every word it is asked for.
///
/// Only a year that ends the name goes. One followed by more words, as in
/// `Name (2026) Part 2`, is part of the name, and a name that is nothing but
/// a year stays whole.
fn without_trailing_year(name: &str) -> &str {
    let name = name.trim();
    let Some((stem, year)) = name
        .strip_suffix(')')
        .and_then(|name| name.rsplit_once('('))
        .or_else(|| {
            name.strip_suffix(']')
                .and_then(|name| name.rsplit_once('['))
        })
    else {
        return name;
    };
    let is_year = year.len() == 4
        && year.bytes().all(|byte| byte.is_ascii_digit())
        && year
            .parse::<u16>()
            .is_ok_and(|year| (1888..=2100).contains(&year));
    let stem = stem.trim_end();
    if is_year && !stem.is_empty() {
        stem
    } else {
        name
    }
}

/// The `(season, episode)` numberings that all denote one wanted TVDB episode:
/// the official pair the search dispatches under, plus the community pair the
/// bridge projects onto it.
///
/// The indexer-side search guard drops a result whose parsed numbering
/// contradicts what was asked for, and it only knows the one official pair the
/// dispatch carries. For a long official anime season that is not enough: the
/// community forms `community_numbering_queries` just asked for come back
/// labelled with a season the official pair never mentions, and the guard
/// discards them before the numbering translator can read them. Handing it
/// every numbering that means the same episode keeps them.
///
/// Empty for a title with no bridge, for an episode no bridge season covers,
/// and for one whose community season the bridge does not settle or whose
/// community pair is another real episode of the title — the guard then keeps
/// its single-pair behaviour.
/// The application-only search-guard context for one official anime episode.
/// Both automatic and interactive search call this constructor so neither can
/// widen the accepted numbering forms without the bridge snapshot and exact
/// cour-title evidence the infrastructure guard requires.
pub(crate) fn community_numbering_context(
    title: &Title,
    season_num: i32,
    episode_num: i32,
    bridge: Option<&AnimeNumberingBridge>,
    catalog_episodes: Option<&[Episode]>,
) -> IndexerSearchNumberingContext {
    let admissible_episode_numberings = community_numbering_admissible_pairs(
        title,
        season_num,
        episode_num,
        bridge,
        catalog_episodes,
    );
    if community_numbering_scope(title, season_num, episode_num, bridge, catalog_episodes).is_none()
    {
        return IndexerSearchNumberingContext::default();
    }

    IndexerSearchNumberingContext {
        admissible_episode_numberings,
        anime: bridge.cloned().map(|bridge| AnimeSearchNumberingContext {
            canonical_title: title.name.clone(),
            bridge,
            official_season: season_num as u32,
            official_episode: episode_num as u32,
        }),
    }
}

pub(crate) fn community_numbering_admissible_pairs(
    title: &Title,
    season_num: i32,
    episode_num: i32,
    bridge: Option<&AnimeNumberingBridge>,
    catalog_episodes: Option<&[Episode]>,
) -> Vec<(u32, u32)> {
    let Some(coordinates) =
        community_numbering_scope(title, season_num, episode_num, bridge, catalog_episodes)
    else {
        return Vec::new();
    };
    // No settled community season, or one that names another real episode:
    // there is no second numbering to admit, only the dispatched one.
    let Some(community_season) = coordinates.season else {
        return Vec::new();
    };

    let (Ok(official_season), Ok(official_episode)) =
        (u32::try_from(season_num), u32::try_from(episode_num))
    else {
        return Vec::new();
    };
    let (Ok(community_season), Ok(community_episode)) = (
        u32::try_from(community_season),
        u32::try_from(coordinates.episode),
    ) else {
        return Vec::new();
    };
    if community_season == 0 || community_episode == 0 {
        return Vec::new();
    }

    let official = (official_season, official_episode);
    let community = (community_season, community_episode);
    if community == official {
        // The community layout agrees with the official one; the guard's own
        // pair already covers it.
        return Vec::new();
    }
    vec![official, community]
}

pub(crate) fn build_movie_search_queries(
    title: &Title,
    _media_type: &str,
    category: String,
) -> SearchQueryResult {
    let imdb_id = imdb_id_from_title(title);
    let tmdb_id = tmdb_id_from_external_ids(&title.external_ids);
    let tvdb_id = tvdb_id_from_external_ids(&title.external_ids);
    let anidb_id = anidb_id_from_external_ids(&title.external_ids);
    let mal_id = mal_id_from_external_ids(&title.external_ids);
    let mut queries = Vec::new();
    let query = movie_text_search_query(&title.name, title.year);
    if !query.is_empty() {
        queries.push(query);
    }
    let mut seen = std::collections::HashSet::new();
    queries.retain(|query| seen.insert(query.to_ascii_lowercase()));
    if queries.is_empty() && (imdb_id.is_some() || tmdb_id.is_some()) {
        queries.push(String::new());
    }
    SearchQueryResult {
        queries,
        imdb_id,
        tmdb_id,
        tvdb_id,
        anidb_id,
        mal_id,
        category,
        season: None,
        episode: None,
        numbering_context: IndexerSearchNumberingContext::default(),
    }
}

pub(crate) fn movie_text_search_query(title: &str, year: Option<i32>) -> String {
    let title = indexer_search_title(title.trim());
    if title.is_empty() {
        return String::new();
    }

    year.map_or_else(|| title.to_string(), |year| format!("{title} {year}"))
}

fn indexer_search_title(title: &str) -> String {
    let mut normalized = String::with_capacity(title.len());
    let mut at_word_start = true;
    let mut characters = title.chars().peekable();
    while let Some(character) = characters.next() {
        if at_word_start
            && character == '-'
            && characters.peek().is_some_and(|next| !next.is_whitespace())
        {
            continue;
        }
        normalized.push(character);
        at_word_start = character.is_whitespace();
    }
    normalized
}

pub(crate) fn tmdb_id_from_external_ids(external_ids: &[ExternalId]) -> Option<String> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("tmdb"))
        .map(|id| id.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn tvdb_id_from_external_ids(external_ids: &[ExternalId]) -> Option<String> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("tvdb"))
        .map(|id| id.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn anidb_id_from_external_ids(external_ids: &[ExternalId]) -> Option<String> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("anidb"))
        .map(|id| id.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn mal_id_from_external_ids(external_ids: &[ExternalId]) -> Option<String> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("mal"))
        .map(|id| id.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn imdb_id_from_external_ids(external_ids: &[ExternalId]) -> Option<String> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("imdb"))
        .and_then(|id| crate::normalize::normalize_imdb_id(&id.value))
}

pub(crate) fn imdb_id_from_title(title: &Title) -> Option<String> {
    title
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
        .or_else(|| imdb_id_from_external_ids(&title.external_ids))
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    #[test]
    fn movie_text_search_query_includes_year_only_for_named_movies() {
        assert_eq!(
            movie_text_search_query(" Amber Circuit ", Some(2026)),
            "Amber Circuit 2026"
        );
        assert_eq!(
            movie_text_search_query("Amber Circuit", None),
            "Amber Circuit"
        );
        assert_eq!(movie_text_search_query("  ", Some(2026)), "");
    }

    #[test]
    fn leading_hyphens_in_title_words_are_not_sent_as_exclusion_operators() {
        assert_eq!(
            movie_text_search_query("Show C -Foo Bar Baz-", Some(2026)),
            "Show C Foo Bar Baz- 2026"
        );
        assert_eq!(indexer_search_title("Spider-Man -Foo"), "Spider-Man Foo");
        assert_eq!(indexer_search_title("Title - 02"), "Title - 02");
    }

    #[test]
    fn episode_queries_keep_title_hyphens_out_of_indexer_exclusions() {
        let mut title = anime_title();
        title.name = "Show C -Foo Bar Baz-".to_string();
        let episode = official_episode(1, None);
        let result = build_search_queries(
            &title,
            &wanted_episode_item(&episode),
            Some(&episode),
            &FacetRegistry::new(),
            None,
            AbsoluteScale::Raw,
            None,
        );

        assert!(
            result
                .queries
                .contains(&"Show C Foo Bar Baz- S01E01".to_string())
        );
        assert!(
            result
                .queries
                .contains(&"Show C Foo Bar Baz- S01".to_string())
        );
        assert!(!result.queries.iter().any(|query| query.contains(" -Foo")));
    }

    #[test]
    fn provider_id_helpers_trim_values_and_drop_empty_ones() {
        let external_id = |source: &str, value: &str| ExternalId {
            source: source.to_string(),
            kind: None,
            value: value.to_string(),
        };
        type IdHelper = fn(&[ExternalId]) -> Option<String>;
        let helpers: [(&str, IdHelper); 4] = [
            ("tvdb", tvdb_id_from_external_ids),
            ("anidb", anidb_id_from_external_ids),
            ("tmdb", tmdb_id_from_external_ids),
            ("mal", mal_id_from_external_ids),
        ];

        for (source, helper) in helpers {
            assert_eq!(
                helper(&[external_id(source, " 81234 ")]),
                Some("81234".to_string()),
                "{source}"
            );
            assert_eq!(helper(&[external_id(source, "")]), None, "{source}");
            assert_eq!(helper(&[external_id(source, "   ")]), None, "{source}");
            assert_eq!(helper(&[]), None, "{source}");
        }
    }

    // ── community-numbered anime queries ──────────────────────────────────
    //
    // Synthetic four-cour layout: TVDB carries one official season of 60
    // episodes; the community carries four seasons of 14 / 12 / 10 / 24.

    const SERIES_NAME: &str = "Lantern Verge";
    const COUR_TITLES: [&str; 4] = [
        "Lantern Verge",
        "Lantern Verge: Ember Circuit",
        "Lantern Verge: Glass Meridian",
        "Lantern Verge: Final Chorus",
    ];
    const COUR_LENGTHS: [i32; 4] = [14, 12, 10, 24];

    fn anime_title() -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: SERIES_NAME.to_string(),
            facet: scryer_domain::MediaFacet::Anime,
            library_id: scryer_domain::default_library_id_for_facet(
                &scryer_domain::MediaFacet::Anime,
            ),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: Vec::new(),
            canonical_tags: Vec::new(),
            external_ids: Vec::new(),
            created_by: None,
            created_at: chrono::Utc::now(),
            year: Some(2025),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: Vec::new(),
            tagged_aliases: Vec::new(),
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn official_episode(number: u32, absolute: Option<u32>) -> Episode {
        Episode {
            layout: None,
            id: format!("ep-{number}"),
            title_id: "title-1".to_string(),
            collection_id: Some("season-1".to_string()),
            episode_type: EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds: Some(1_440),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: absolute.map(|value| value.to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        }
    }

    fn bridge() -> AnimeNumberingBridge {
        let mut seasons = Vec::new();
        let mut tvdb_start = 1;
        for (offset, length) in COUR_LENGTHS.iter().enumerate() {
            let index = i32::try_from(offset).expect("small index") + 1;
            seasons.push(scryer_domain::AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index,
                anidb_id: Some(90_000 + i64::from(index)),
                anilist_id: None,
                mal_id: None,
                titles: vec![COUR_TITLES[offset].to_string()],
                ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                    community_episode_start: 1,
                    community_episode_end: Some(*length),
                    tvdb_season: 1,
                    tvdb_episode_start: tvdb_start,
                    tvdb_episode_end: Some(tvdb_start + length - 1),
                }],
                absolute_start: Some(tvdb_start),
                contiguous_absolute_start: None,
                episode_count: Some(*length),
            });
            tvdb_start += length;
        }
        AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-08-30".to_string(),
            corroborating_order: Some("dvd".to_string()),
            seasons,
        }
    }

    fn wanted_episode_item(episode: &Episode) -> AcquisitionScopeState {
        AcquisitionScopeState {
            id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            title_name: Some(SERIES_NAME.to_string()),
            title_slug: None,
            title_facet: Some("anime".to_string()),
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: episode.season_number.clone(),
            episode_number: episode.episode_number.clone(),
            media_type: "episode".to_string(),
            last_search_at: None,
            status: crate::AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn queries_for(episode: &Episode, bridge: Option<&AnimeNumberingBridge>) -> Vec<String> {
        let title = anime_title();
        let item = wanted_episode_item(episode);
        build_search_queries(
            &title,
            &item,
            Some(episode),
            &FacetRegistry::new(),
            bridge,
            AbsoluteScale::for_catalog([episode]),
            None,
        )
        .queries
    }

    #[test]
    fn a_season_zero_episode_of_an_unknown_type_is_not_searched_as_a_special() {
        let special = |episode_type| {
            let mut episode = official_episode(2, None);
            episode.season_number = Some("0".to_string());
            episode.episode_type = episode_type;
            queries_for(&episode, None)
                .iter()
                .any(|query| query.contains(" Special ") || query.contains(" OVA "))
        };
        assert!(special(EpisodeType::Special));
        assert!(special(EpisodeType::Ova));
        assert!(!special(EpisodeType::Unknown));
    }

    #[test]
    fn a_wanted_episode_inside_a_later_cour_is_also_searched_in_community_numbering() {
        // Official S01E56 is community S04E20 (cour 4 starts at official 37).
        let episode = official_episode(56, Some(56));
        let queries = queries_for(&episode, Some(&bridge()));

        assert!(queries.contains(&"Lantern Verge S01E56".to_string()));
        assert!(queries.contains(&"Lantern Verge S04E20".to_string()));
        assert!(queries.contains(&"Lantern Verge: Final Chorus - 20".to_string()));
        assert!(queries.contains(&"Lantern Verge - 56".to_string()));
        // The community forms come after the ones the search already used.
        let official = queries
            .iter()
            .position(|query| query == "Lantern Verge S01E56")
            .expect("official query");
        let community = queries
            .iter()
            .position(|query| query == "Lantern Verge S04E20")
            .expect("community query");
        assert!(official < community);
    }

    /// The interactive lane searches from the season and episode a user typed
    /// and may hold no catalog row, so the community forms have to come out of
    /// the bridge alone. The absolute number falls back to the cour's own
    /// `absolute_start`, which is what the catalog row would have said.
    #[test]
    fn community_queries_are_built_without_a_catalog_episode() {
        let queries = community_numbering_queries(
            &anime_title(),
            None,
            1,
            56,
            Some(&bridge()),
            AbsoluteScale::Raw,
            None,
        );

        assert_eq!(
            queries,
            vec![
                "Lantern Verge S04E20".to_string(),
                "Lantern Verge: Final Chorus - 20".to_string(),
                "Lantern Verge - 56".to_string(),
            ]
        );
    }

    #[test]
    fn the_first_cour_adds_no_cour_title_query_when_it_shares_the_series_name() {
        // Official S01E03 is community S01E03 of a cour named for the series.
        let episode = official_episode(3, Some(3));
        let queries = queries_for(&episode, Some(&bridge()));

        assert!(queries.contains(&"Lantern Verge S01E03".to_string()));
        assert!(
            !queries.iter().any(
                |query| query.starts_with("Lantern Verge - 0") && query != "Lantern Verge - 03"
            )
        );
        // The cour's name is the series name, so no bare-numbered form for it.
        assert!(!queries.iter().any(|query| query == "Lantern Verge - 3"));
        // The dashed absolute form is still offered.
        assert!(queries.contains(&"Lantern Verge - 03".to_string()));
    }

    #[test]
    fn an_absolute_number_is_derived_from_the_bridge_when_the_catalog_has_none() {
        let episode = official_episode(30, None);
        let queries = queries_for(&episode, Some(&bridge()));

        // Official 30 is community S03E04; cour 3 starts at absolute 27.
        assert!(queries.contains(&"Lantern Verge S03E04".to_string()));
        assert!(queries.contains(&"Lantern Verge - 30".to_string()));
    }

    #[test]
    fn a_title_without_a_bridge_searches_exactly_as_before() {
        let episode = official_episode(56, Some(56));
        let without = queries_for(&episode, None);
        let empty = AnimeNumberingBridge::default();
        let with_empty = queries_for(&episode, Some(&empty));

        assert_eq!(without, with_empty);
        assert!(!without.iter().any(|query| query == "Lantern Verge S04E20"));
    }

    #[test]
    fn a_tmdb_primary_series_searches_by_tmdb_and_imdb_without_a_tvdb_id() {
        let mut title = anime_title();
        title.facet = scryer_domain::MediaFacet::Series;
        title.imdb_id = Some("tt7700303".to_string());
        title.external_ids = vec![
            ExternalId::with_kind("smg", "title", "303"),
            ExternalId::with_kind("tmdb", "series", "880303"),
        ];
        let episode = official_episode(2, None);
        let item = wanted_episode_item(&episode);

        let result = build_search_queries(
            &title,
            &item,
            Some(&episode),
            &FacetRegistry::new(),
            None,
            AbsoluteScale::for_catalog([&episode]),
            None,
        );

        assert_eq!(result.tvdb_id, None);
        assert_eq!(result.tmdb_id.as_deref(), Some("880303"));
        assert_eq!(result.imdb_id.as_deref(), Some("tt7700303"));
        assert_eq!(result.season, Some(1));
        assert_eq!(result.episode, Some(2));
        assert!(result.queries.contains(&"Lantern Verge S01E02".to_string()));
    }

    #[test]
    fn an_anidb_only_series_searches_by_its_anidb_id() {
        let mut title = anime_title();
        title.imdb_id = None;
        title.external_ids = vec![
            ExternalId::with_kind("smg", "title", "404"),
            ExternalId::with_kind("anidb", "anime", "70001"),
        ];
        let episode = official_episode(2, None);
        let item = wanted_episode_item(&episode);

        let result = build_search_queries(
            &title,
            &item,
            Some(&episode),
            &FacetRegistry::new(),
            None,
            AbsoluteScale::for_catalog([&episode]),
            None,
        );

        assert_eq!(result.anidb_id.as_deref(), Some("70001"));
        assert_eq!(result.tvdb_id, None);
        assert_eq!(result.tmdb_id, None);
        assert_eq!(result.imdb_id, None);
        assert_eq!((result.season, result.episode), (Some(1), Some(2)));
    }

    #[test]
    fn an_episode_no_community_season_covers_adds_nothing() {
        // Official season 2 is outside every bridge range.
        let mut episode = official_episode(1, None);
        episode.season_number = Some("2".to_string());
        let queries = queries_for(&episode, Some(&bridge()));

        assert!(queries.contains(&"Lantern Verge S02E01".to_string()));
        assert_eq!(
            queries.iter().filter(|query| query.contains('-')).count(),
            0
        );
    }

    /// The guard downstream has to accept both numberings of one wanted
    /// episode, so it is handed both.
    #[test]
    fn admissible_pairs_carry_the_official_and_the_community_numbering() {
        // Official S01E56 is community S04E20 (cour 4 starts at official 37).
        let pairs =
            community_numbering_admissible_pairs(&anime_title(), 1, 56, Some(&bridge()), None);

        assert_eq!(pairs, vec![(1, 56), (4, 20)]);

        let context = community_numbering_context(&anime_title(), 1, 56, Some(&bridge()), None);
        assert_eq!(context.admissible_episode_numberings, pairs);
        let anime = context
            .anime
            .expect("community pairs carry their guard context");
        assert_eq!(anime.canonical_title, SERIES_NAME);
        assert_eq!((anime.official_season, anime.official_episode), (1, 56));
        assert_eq!(anime.bridge, bridge());
    }

    #[test]
    fn matching_official_and_community_pairs_still_carry_cour_title_context() {
        let mut bridge = bridge();
        let cour = &mut bridge.seasons[2];
        cour.ranges[0].tvdb_season = 3;
        cour.ranges[0].tvdb_episode_start = 1;
        cour.ranges[0].tvdb_episode_end = Some(10);
        let context = community_numbering_context(&anime_title(), 3, 8, Some(&bridge), None);
        assert!(context.admissible_episode_numberings.is_empty());
        let anime = context
            .anime
            .expect("local S01 still needs exact cour evidence");
        assert_eq!((anime.official_season, anime.official_episode), (3, 8));
        assert_eq!(anime.bridge, bridge);
    }

    /// Nothing to widen: the wanted episode has exactly one numbering, so the
    /// guard keeps testing the dispatched pair on its own.
    #[test]
    fn admissible_pairs_are_empty_when_there_is_only_one_numbering() {
        let title = anime_title();
        let bridge = bridge();

        // No bridge at all, and an empty one.
        assert!(community_numbering_admissible_pairs(&title, 1, 56, None, None).is_empty());
        assert!(
            community_numbering_admissible_pairs(
                &title,
                1,
                56,
                Some(&AnimeNumberingBridge::default()),
                None,
            )
            .is_empty()
        );
        // An official season no community season covers.
        assert!(community_numbering_admissible_pairs(&title, 2, 1, Some(&bridge), None).is_empty());
        // Cour 1 shares TVDB's numbering, so its official pair is the only one.
        assert!(community_numbering_admissible_pairs(&title, 1, 3, Some(&bridge), None).is_empty());
    }

    /// The stored bridge, not the title's facet, is the gate: an ordinary
    /// series carrying an *anime community* bridge widens exactly as anime
    /// does, and one without a bridge still never widens.
    #[test]
    fn a_plain_series_widens_through_its_bridge_and_not_without_one() {
        let bridge = bridge();
        let mut series = anime_title();
        series.facet = scryer_domain::MediaFacet::Series;

        assert_eq!(
            community_numbering_admissible_pairs(&series, 1, 56, Some(&bridge), None),
            community_numbering_admissible_pairs(&anime_title(), 1, 56, Some(&bridge), None),
        );
        assert!(community_numbering_admissible_pairs(&series, 1, 56, None, None).is_empty());
    }

    /// A bridge Scryer derived from a TVDB alternate/DVD order widens the
    /// search only for a title pinned to that order. Emitting these forms for
    /// every series whose dvd order happens to differ would spend an indexer
    /// hit per wanted episode for a rare payoff.
    #[test]
    fn a_tvdb_sourced_bridge_widens_the_search_only_when_the_title_is_pinned() {
        let mut tvdb_bridge = bridge();
        tvdb_bridge.source = scryer_domain::NumberingBridgeSource::TvdbAlternate;
        let mut unpinned = anime_title();
        unpinned.facet = scryer_domain::MediaFacet::Series;

        assert!(
            community_numbering_queries(
                &unpinned,
                None,
                1,
                56,
                Some(&tvdb_bridge),
                AbsoluteScale::Raw,
                None
            )
            .is_empty(),
            "an unpinned series must not ask for alternate-numbered forms"
        );
        assert!(
            community_numbering_admissible_pairs(&unpinned, 1, 56, Some(&tvdb_bridge), None)
                .is_empty(),
            "an unpinned series must not widen the search guard either"
        );

        let mut pinned = unpinned.clone();
        pinned.options.release_numbering = Some(scryer_domain::ReleaseNumbering::Alternate);
        assert_eq!(
            community_numbering_queries(
                &pinned,
                None,
                1,
                56,
                Some(&tvdb_bridge),
                AbsoluteScale::Raw,
                None
            ),
            community_numbering_queries(
                &anime_title(),
                None,
                1,
                56,
                Some(&bridge()),
                AbsoluteScale::Raw,
                None
            ),
            "a pinned title asks for exactly the forms an anime bridge would"
        );
        assert_eq!(
            community_numbering_admissible_pairs(&pinned, 1, 56, Some(&tvdb_bridge), None),
            community_numbering_admissible_pairs(&anime_title(), 1, 56, Some(&bridge()), None),
        );
    }

    /// The anime community layout is untouched by the pin gate.
    #[test]
    fn an_anime_community_bridge_still_widens_without_a_pin() {
        assert!(
            !community_numbering_queries(
                &anime_title(),
                None,
                1,
                56,
                Some(&bridge()),
                AbsoluteScale::Raw,
                None
            )
            .is_empty()
        );
    }

    // ── community season numbers that are not bridge positions ────────────
    //
    // Synthetic split-season layout: three TVDB seasons of 23 / 24 / 14
    // episodes, the first two each split into two community entries, so the
    // bridge carries five entries for three seasons.

    const SPLIT_SERIES_NAME: &str = "Ashen Ledger";

    fn titled(name: &str) -> Title {
        let mut title = anime_title();
        title.name = name.to_string();
        title
    }

    fn episode_in(season: u32, number: u32) -> Episode {
        let mut episode = official_episode(number, None);
        episode.id = format!("ep-{season}-{number}");
        episode.season_number = Some(season.to_string());
        episode
    }

    fn catalog_of(seasons: &[(u32, u32)]) -> Vec<Episode> {
        seasons
            .iter()
            .flat_map(|&(season, count)| (1..=count).map(move |number| episode_in(season, number)))
            .collect()
    }

    fn entry(
        index: i32,
        titles: &[&str],
        tvdb_season: i32,
        tvdb_start: i32,
        tvdb_end: i32,
    ) -> scryer_domain::AnimeCommunitySeason {
        scryer_domain::AnimeCommunitySeason {
            season_number: None,
            display_title: None,
            index,
            anidb_id: None,
            anilist_id: None,
            mal_id: None,
            titles: titles.iter().map(|title| (*title).to_string()).collect(),
            ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                community_episode_start: 1,
                community_episode_end: Some(tvdb_end - tvdb_start + 1),
                tvdb_season,
                tvdb_episode_start: tvdb_start,
                tvdb_episode_end: Some(tvdb_end),
            }],
            absolute_start: None,
            contiguous_absolute_start: None,
            episode_count: Some(tvdb_end - tvdb_start + 1),
        }
    }

    fn bridge_of(seasons: Vec<scryer_domain::AnimeCommunitySeason>) -> AnimeNumberingBridge {
        AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-10-01".to_string(),
            corroborating_order: None,
            seasons,
        }
    }

    fn split_season_bridge() -> AnimeNumberingBridge {
        bridge_of(vec![
            entry(1, &["Ashen Ledger"], 1, 1, 11),
            entry(2, &["Ashen Ledger Part 2"], 1, 12, 23),
            entry(3, &["Ashen Ledger II"], 2, 1, 12),
            entry(4, &["Ashen Ledger Season 2 Part 2"], 2, 13, 24),
            entry(5, &["Ashen Ledger III"], 3, 1, 14),
        ])
    }

    fn split_season_catalog() -> Vec<Episode> {
        catalog_of(&[(1, 23), (2, 24), (3, 14)])
    }

    fn search_for(
        title: &Title,
        episode: &Episode,
        bridge: &AnimeNumberingBridge,
        catalog: Option<&[Episode]>,
    ) -> SearchQueryResult {
        let mut item = wanted_episode_item(episode);
        item.title_name = Some(title.name.clone());
        build_search_queries(
            title,
            &item,
            Some(episode),
            &FacetRegistry::new(),
            Some(bridge),
            AbsoluteScale::Raw,
            catalog,
        )
    }

    fn season_episode_queries(result: &SearchQueryResult) -> Vec<String> {
        let pattern = regex::Regex::new(r" S\d{2}E\d{2}$").expect("valid pattern");
        result
            .queries
            .iter()
            .filter(|query| pattern.is_match(query))
            .cloned()
            .collect()
    }

    #[test]
    fn a_later_season_is_searched_under_the_season_its_entry_name_states() {
        let title = titled(SPLIT_SERIES_NAME);
        let catalog = split_season_catalog();
        let wanted = episode_in(3, 1);

        for catalog in [Some(catalog.as_slice()), None] {
            let result = search_for(&title, &wanted, &split_season_bridge(), catalog);
            // The fifth entry is the third season: only the official pair,
            // never the entry's position.
            assert_eq!(
                season_episode_queries(&result),
                vec!["Ashen Ledger S03E01".to_string()]
            );
            assert!(
                result
                    .queries
                    .contains(&"Ashen Ledger III - 01".to_string())
            );
            assert!(
                result
                    .numbering_context
                    .admissible_episode_numberings
                    .is_empty()
            );
        }

        // The interactive lane, with no catalog row and no catalog list,
        // reaches the same answer.
        let queries = community_numbering_queries(
            &title,
            None,
            3,
            1,
            Some(&split_season_bridge()),
            AbsoluteScale::Raw,
            None,
        );
        assert!(!queries.iter().any(|query| query.contains("S05E01")));
    }

    /// The queries for official S01E20 of a series whose second entry, from
    /// official episode 13, carries `cour_title`.
    fn queries_for_cour_titled(cour_title: &str) -> Vec<String> {
        let bridge = bridge_of(vec![
            entry(1, &["Ashen Ledger"], 1, 1, 12),
            entry(2, &[cour_title], 1, 13, 24),
        ]);
        community_numbering_queries(
            &titled(SPLIT_SERIES_NAME),
            Some(&episode_in(1, 20)),
            1,
            20,
            Some(&bridge),
            AbsoluteScale::Raw,
            None,
        )
    }

    #[test]
    fn a_cour_title_is_searched_without_the_year_that_ends_it() {
        let plain = queries_for_cour_titled("Ashen Ledger: Cinder Court");
        assert!(plain.contains(&"Ashen Ledger: Cinder Court - 08".to_string()));

        for dated in [
            "Ashen Ledger: Cinder Court (2031)",
            "Ashen Ledger: Cinder Court [2031]",
            " Ashen Ledger: Cinder Court (2031) ",
        ] {
            assert_eq!(queries_for_cour_titled(dated), plain, "{dated}");
        }

        // The entry may be the series name and a year alone.
        let named_for_the_series = queries_for_cour_titled("Ashen Ledger (2031)");
        assert!(named_for_the_series.contains(&"Ashen Ledger - 08".to_string()));
        assert!(
            !named_for_the_series
                .iter()
                .any(|query| query.contains("2031")),
            "{named_for_the_series:?}"
        );
    }

    #[test]
    fn only_a_bracketed_year_that_ends_the_name_is_dropped() {
        for (name, expected) in [
            ("Ashen Ledger (2031)", "Ashen Ledger"),
            ("Ashen Ledger [2031]", "Ashen Ledger"),
            ("Ashen Ledger (2031) Part 2", "Ashen Ledger (2031) Part 2"),
            ("Ashen Ledger 2031", "Ashen Ledger 2031"),
            ("Ashen Ledger (Part 2)", "Ashen Ledger (Part 2)"),
            ("Ashen Ledger (0042)", "Ashen Ledger (0042)"),
            ("Ashen Ledger (20311)", "Ashen Ledger (20311)"),
            ("(2031)", "(2031)"),
            ("Ashen Ledger (2031]", "Ashen Ledger (2031]"),
            ("灰の帳簿 (2031)", "灰の帳簿"),
            ("", ""),
        ] {
            assert_eq!(without_trailing_year(name), expected, "{name}");
        }
    }

    #[test]
    fn a_dated_cour_whose_episode_is_the_absolute_one_is_asked_for_once() {
        // The dated entry opens the series, so its episode 8 is absolute 8.
        let mut opening = entry(1, &["Ashen Ledger (2031)"], 1, 1, 12);
        opening.absolute_start = Some(1);
        let queries = community_numbering_queries(
            &titled(SPLIT_SERIES_NAME),
            None,
            1,
            8,
            Some(&bridge_of(vec![opening])),
            AbsoluteScale::Raw,
            None,
        );
        assert_eq!(
            queries
                .iter()
                .filter(|query| query.as_str() == "Ashen Ledger - 08")
                .count(),
            1,
            "{queries:?}"
        );
    }

    #[test]
    fn a_later_season_entry_without_an_ordinal_is_numbered_by_the_tvdb_season_it_starts() {
        let title = titled(SPLIT_SERIES_NAME);
        let mut bridge = split_season_bridge();
        bridge.seasons[4].titles = vec!["Ashen Ledger: Cinder Accord".to_string()];

        let result = search_for(&title, &episode_in(3, 1), &bridge, None);
        assert_eq!(
            season_episode_queries(&result),
            vec!["Ashen Ledger S03E01".to_string()]
        );
        assert!(
            result
                .queries
                .contains(&"Ashen Ledger: Cinder Accord - 01".to_string())
        );
    }

    #[test]
    fn a_second_part_whose_community_pair_is_another_real_episode_adds_no_season_form() {
        let title = titled(SPLIT_SERIES_NAME);
        let catalog = split_season_catalog();

        // Official S02E13 opens the entry named `Season 2 Part 2`: community
        // S02E01, which is the real official S02E01.
        for catalog in [Some(catalog.as_slice()), None] {
            let result = search_for(&title, &episode_in(2, 13), &split_season_bridge(), catalog);
            assert_eq!(
                season_episode_queries(&result),
                vec!["Ashen Ledger S02E13".to_string()]
            );
            assert!(
                result
                    .queries
                    .contains(&"Ashen Ledger Season 2 Part 2 - 01".to_string())
            );
            assert!(
                result
                    .numbering_context
                    .admissible_episode_numberings
                    .is_empty()
            );
            assert!(
                result.numbering_context.anime.is_some(),
                "the cour-title evidence still reaches the guard"
            );
        }
    }

    #[test]
    fn a_wanted_episode_never_admits_another_real_episode_of_the_title() {
        let title = titled(SPLIT_SERIES_NAME);
        let catalog = split_season_catalog();
        let bridge = split_season_bridge();

        // Wanted S02E01 sits in the third entry; its position must not turn
        // the real S03E01 into an admissible numbering.
        for catalog in [Some(catalog.as_slice()), None] {
            let pairs = community_numbering_admissible_pairs(&title, 2, 1, Some(&bridge), catalog);
            assert!(!pairs.contains(&(3, 1)), "{pairs:?}");
            assert!(pairs.is_empty(), "{pairs:?}");
        }

        // Official S01E12 opens the second entry, the second part of TVDB
        // season 1. Its place in that season says community S02E01, which is
        // the real official S02E01: neither asked for nor admitted.
        for catalog in [Some(catalog.as_slice()), None] {
            let result = search_for(&title, &episode_in(1, 12), &bridge, catalog);
            assert_eq!(
                season_episode_queries(&result),
                vec!["Ashen Ledger S01E12".to_string()]
            );
            assert!(
                result
                    .numbering_context
                    .admissible_episode_numberings
                    .is_empty()
            );
        }
    }

    /// The catalog is the oracle when the caller has it: a real episode the
    /// bridge's ranges do not span still blocks the community pair.
    #[test]
    fn a_catalog_episode_outside_the_bridge_blocks_the_community_pair() {
        let catalog = {
            let mut catalog = catalog_of(&[(1, 60)]);
            catalog.push(episode_in(4, 20));
            catalog
        };

        let with_catalog = community_numbering_admissible_pairs(
            &anime_title(),
            1,
            56,
            Some(&bridge()),
            Some(&catalog),
        );
        assert!(with_catalog.is_empty(), "{with_catalog:?}");
        let queries = community_numbering_queries(
            &anime_title(),
            None,
            1,
            56,
            Some(&bridge()),
            AbsoluteScale::Raw,
            Some(&catalog),
        );
        assert!(!queries.contains(&"Lantern Verge S04E20".to_string()));
        assert!(queries.contains(&"Lantern Verge: Final Chorus - 20".to_string()));

        // Without the catalog, the bridge alone knows no S04E20.
        assert_eq!(
            community_numbering_admissible_pairs(&anime_title(), 1, 56, Some(&bridge()), None),
            vec![(1, 56), (4, 20)]
        );
    }

    #[test]
    fn a_nameless_stub_entry_is_searched_under_the_tvdb_season_it_starts() {
        let title = titled("Bramble Hollow (2031)");
        let mut recap = entry(3, &["Bramble Hollow (2031) Recap"], 0, 0, 0);
        recap.ranges.clear();
        let bridge = bridge_of(vec![
            entry(1, &["Bramble Hollow (2031)"], 1, 1, 12),
            entry(2, &["Bramble Hollow (2031) 2nd Season"], 2, 1, 12),
            recap,
            // A placeholder entry with no names, fourth in the bridge, holding
            // TVDB season 3.
            entry(4, &[], 3, 1, 12),
        ]);
        let catalog = catalog_of(&[(1, 12), (2, 12), (3, 12)]);

        for catalog in [Some(catalog.as_slice()), None] {
            let result = search_for(&title, &episode_in(3, 2), &bridge, catalog);
            assert_eq!(
                season_episode_queries(&result),
                vec!["Bramble Hollow (2031) S03E02".to_string()]
            );
            assert!(!result.queries.iter().any(|query| query.contains("S04E02")));
            assert!(
                result
                    .numbering_context
                    .admissible_episode_numberings
                    .is_empty()
            );
        }
    }

    #[test]
    fn an_entry_whose_season_nothing_settles_keeps_only_the_cour_title_and_absolute_forms() {
        let mut lone = entry(1, &["Lantern Verge: Ember Circuit"], 2, 13, 24);
        lone.absolute_start = Some(27);
        let bridge = bridge_of(vec![lone]);

        let queries = community_numbering_queries(
            &anime_title(),
            None,
            2,
            15,
            Some(&bridge),
            AbsoluteScale::Raw,
            None,
        );
        assert_eq!(
            queries,
            vec![
                "Lantern Verge: Ember Circuit - 03".to_string(),
                "Lantern Verge - 29".to_string(),
            ]
        );
        let context = community_numbering_context(&anime_title(), 2, 15, Some(&bridge), None);
        assert!(context.admissible_episode_numberings.is_empty());
        assert!(context.anime.is_some());
    }
}
