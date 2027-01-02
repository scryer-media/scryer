//! What a discovery section shows, read from its stored type.

/// The kinds of section the metadata gateway sends or Scryer composes, retired
/// ones included because a stored section may still carry them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoverySectionKind {
    /// Trending across the metadata sources.
    TrendingNow,
    /// Popular at the moment.
    PopularRightNow,
    /// Popular titles close to the library.
    PopularForYou,
    /// Popular movies.
    PopularMovies,
    /// Popular series.
    PopularSeries,
    /// Movies that are not out yet.
    UpcomingMovies,
    /// Series that are not out yet.
    UpcomingSeries,
    /// Anime of the next season.
    UpcomingNextSeason,
    /// Talked-about titles close to the library.
    HypeFromYourLibrary,
    /// Titles that are not out yet and are close to the library.
    UpcomingYouMayLike,
    /// Titles related to the library.
    BecauseOfYourLibrary,
    /// Titles missing from collections the library has begun.
    CompleteTheCollection,
    /// Popular with anime viewers.
    PopularWithAnimeFans,
    /// Anime popular this week.
    AnimeThisWeek,
    /// The current season's leading anime.
    AnimeSeasonStandouts,
    /// The most awaited anime.
    MostAnticipatedAnime,
    /// Popular over the years.
    EvergreenPopular,
    /// Highly rated titles close to the library.
    TopRatedForYou,
    /// Recently released on streaming services.
    NewOnStreaming,
    /// Recently released on disc.
    NewOnPhysical,
    /// Picked by editors.
    Curated,
    /// The viewer's own watchlist.
    FromYourWatchlist,
    /// Titles close to one the viewer watched.
    BecauseYouWatched,
    /// Titles sharing a theme the library favours.
    BecauseYouLikeTag,
    /// Titles sharing a genre the library favours.
    BecauseYouLikeGenre,
    /// The week's leading movies.
    TopMoviesThisWeek,
    /// The week's leading series.
    TopSeriesThisWeek,
    /// The week's leading anime.
    TopAnimeThisWeek,
    /// Highly rated titles.
    TopRated,
    /// Recommendations without a more specific reason.
    ForYou,
    /// Every title of one genre.
    BrowseGenre,
    /// Every title of one theme.
    BrowseTheme,
    /// Every title.
    BrowseAll,
    /// Retired: titles related to one library title.
    BecauseYouHave,
    /// Retired: recommended movies.
    MoviesForYou,
    /// Retired: recommended series.
    SeriesForYou,
    /// Retired: recommended anime.
    AnimeForYou,
}

impl DiscoverySectionKind {
    pub const ALL: [Self; 37] = [
        Self::TrendingNow,
        Self::PopularRightNow,
        Self::PopularForYou,
        Self::PopularMovies,
        Self::PopularSeries,
        Self::UpcomingMovies,
        Self::UpcomingSeries,
        Self::UpcomingNextSeason,
        Self::HypeFromYourLibrary,
        Self::UpcomingYouMayLike,
        Self::BecauseOfYourLibrary,
        Self::CompleteTheCollection,
        Self::PopularWithAnimeFans,
        Self::AnimeThisWeek,
        Self::AnimeSeasonStandouts,
        Self::MostAnticipatedAnime,
        Self::EvergreenPopular,
        Self::TopRatedForYou,
        Self::NewOnStreaming,
        Self::NewOnPhysical,
        Self::Curated,
        Self::FromYourWatchlist,
        Self::BecauseYouWatched,
        Self::BecauseYouLikeTag,
        Self::BecauseYouLikeGenre,
        Self::TopMoviesThisWeek,
        Self::TopSeriesThisWeek,
        Self::TopAnimeThisWeek,
        Self::TopRated,
        Self::ForYou,
        Self::BrowseGenre,
        Self::BrowseTheme,
        Self::BrowseAll,
        Self::BecauseYouHave,
        Self::MoviesForYou,
        Self::SeriesForYou,
        Self::AnimeForYou,
    ];

    /// The type as stored and sent.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TrendingNow => "TRENDING_NOW",
            Self::PopularRightNow => "POPULAR_RIGHT_NOW",
            Self::PopularForYou => "POPULAR_FOR_YOU",
            Self::PopularMovies => "POPULAR_MOVIES",
            Self::PopularSeries => "POPULAR_SERIES",
            Self::UpcomingMovies => "UPCOMING_MOVIES",
            Self::UpcomingSeries => "UPCOMING_SERIES",
            Self::UpcomingNextSeason => "UPCOMING_NEXT_SEASON",
            Self::HypeFromYourLibrary => "HYPE_FROM_YOUR_LIBRARY",
            Self::UpcomingYouMayLike => "UPCOMING_YOU_MAY_LIKE",
            Self::BecauseOfYourLibrary => "BECAUSE_OF_YOUR_LIBRARY",
            Self::CompleteTheCollection => "COMPLETE_THE_COLLECTION",
            Self::PopularWithAnimeFans => "POPULAR_WITH_ANIME_FANS",
            Self::AnimeThisWeek => "ANIME_THIS_WEEK",
            Self::AnimeSeasonStandouts => "ANIME_SEASON_STANDOUTS",
            Self::MostAnticipatedAnime => "MOST_ANTICIPATED_ANIME",
            Self::EvergreenPopular => "EVERGREEN_POPULAR",
            Self::TopRatedForYou => "TOP_RATED_FOR_YOU",
            Self::NewOnStreaming => "NEW_ON_STREAMING",
            Self::NewOnPhysical => "NEW_ON_PHYSICAL",
            Self::Curated => "CURATED",
            Self::FromYourWatchlist => "FROM_YOUR_WATCHLIST",
            Self::BecauseYouWatched => "BECAUSE_YOU_WATCHED",
            Self::BecauseYouLikeTag => "BECAUSE_YOU_LIKE_TAG",
            Self::BecauseYouLikeGenre => "BECAUSE_YOU_LIKE_GENRE",
            Self::TopMoviesThisWeek => "TOP_MOVIES_THIS_WEEK",
            Self::TopSeriesThisWeek => "TOP_SERIES_THIS_WEEK",
            Self::TopAnimeThisWeek => "TOP_ANIME_THIS_WEEK",
            Self::TopRated => "TOP_RATED",
            Self::ForYou => "FOR_YOU",
            Self::BrowseGenre => "BROWSE_GENRE",
            Self::BrowseTheme => "BROWSE_THEME",
            Self::BrowseAll => "BROWSE_ALL",
            Self::BecauseYouHave => "BECAUSE_YOU_HAVE",
            Self::MoviesForYou => "MOVIES_FOR_YOU",
            Self::SeriesForYou => "SERIES_FOR_YOU",
            Self::AnimeForYou => "ANIME_FOR_YOU",
        }
    }

    /// The kind a section type names, spaces and case ignored as everywhere
    /// else a section type is read. `None` for a type this build does not know.
    pub fn parse(section_type: &str) -> Option<Self> {
        let section_type = section_type.trim();
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str().eq_ignore_ascii_case(section_type))
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::DiscoverySectionKind;

    #[test]
    fn every_kind_reads_back_from_its_type() {
        for kind in DiscoverySectionKind::ALL {
            assert_eq!(DiscoverySectionKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(
            DiscoverySectionKind::parse(" trending_now "),
            Some(DiscoverySectionKind::TrendingNow)
        );
        for unknown in ["", "TRENDING", "TRENDING_NOW_2"] {
            assert_eq!(DiscoverySectionKind::parse(unknown), None, "{unknown}");
        }
    }

    /// The dashboard orders its rails by kind, so every type in the shared
    /// order has to have one.
    #[test]
    fn every_type_in_the_reading_order_is_a_kind() {
        use super::super::section::*;
        let folded = DISCOVERY_PUBLIC_FOLDED_SECTION_TYPES
            .iter()
            .flat_map(|(source, target)| [source, target]);
        for section_type in [
            DISCOVERY_PERSONALIZED_SHELF_ORDER,
            DISCOVERY_GENERIC_FOR_YOU_FALLBACK_TYPES,
            DISCOVERY_NON_LIBRARY_PERSONALIZED_TYPES,
            DISCOVERY_PUBLIC_PROMOTION_TYPES,
            DISCOVERY_WORLD_SHELF_ORDER,
            DISCOVERY_CURATED_TYPES,
            DISCOVERY_SUPPRESSED_LEGACY_TYPES,
            DISCOVERY_PUBLIC_ANIME_ONLY_SECTION_TYPES,
            DISCOVERY_PUBLIC_ANIME_EXCLUDING_SECTION_TYPES,
        ]
        .into_iter()
        .flatten()
        .chain(folded)
        {
            assert!(
                DiscoverySectionKind::parse(section_type).is_some(),
                "{section_type}"
            );
        }
    }
}
