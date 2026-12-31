use std::sync::Mutex;

use async_trait::async_trait;

use super::*;
use crate::library_scan::NullMetadataGateway;
use crate::optical::suggestions::tests::catalog_episode;
use crate::{
    AppError, AppResult, BulkMetadataResult, MetadataGateway, MetadataSearchItem,
    MetadataSearchQuery, MovieMetadata, MultiMetadataSearchResult, RichMetadataSearchItem,
    SeriesMetadata, SeriesTitleBulkResult,
};

/// SMG's episode for the catalog's `season` and `number`, holding the same
/// TVDB and TMDB ids.
pub(in crate::optical) fn served(season: i32, number: i32, name: &str) -> EpisodeMetadata {
    EpisodeMetadata {
        tvdb_id: format!("70{season}{number}").parse().unwrap(),
        tmdb_id: Some(format!("90{season}{number}").parse().unwrap()),
        episode_number: number,
        name: name.into(),
        aired: String::new(),
        runtime_minutes: 0,
        is_filler: false,
        is_recap: false,
        overview: String::new(),
        absolute_number: String::new(),
        contiguous_absolute_number: None,
        season_number: season,
        image_url: String::new(),
    }
}

/// Serves one series' episodes, or an outage while it has none, and keeps
/// the languages it was asked for.
#[derive(Default)]
pub(in crate::optical) struct Names {
    pub(in crate::optical) episodes: Mutex<Option<Vec<EpisodeMetadata>>>,
    pub(in crate::optical) asked: Mutex<Vec<String>>,
}

#[async_trait]
impl MetadataGateway for Names {
    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        language: &str,
        include_episodes: bool,
        _: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        assert!(include_episodes && refs.len() == 1);
        self.asked.lock().unwrap().push(language.into());
        // Let another caller in while this one is answered.
        tokio::task::yield_now().await;
        let episodes = self.episodes.lock().unwrap().clone();
        let episodes = episodes.ok_or_else(|| AppError::Repository("no answer".into()))?;
        Ok(SeriesTitleBulkResult {
            by_ref_index: HashMap::from([(
                0,
                SeriesMetadata {
                    episodes,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        })
    }

    async fn search_tvdb(
        &self,
        query: &str,
        kind: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        NullMetadataGateway.search_tvdb(query, kind, year).await
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        NullMetadataGateway
            .search_tvdb_batch(queries, language)
            .await
    }

    async fn search_tvdb_rich(
        &self,
        query: &str,
        kind: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        NullMetadataGateway
            .search_tvdb_rich(query, kind, limit, language, year)
            .await
    }

    async fn search_tvdb_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        NullMetadataGateway
            .search_tvdb_multi(query, limit, language)
            .await
    }

    async fn get_movie(&self, id: i64, language: &str) -> AppResult<MovieMetadata> {
        NullMetadataGateway.get_movie(id, language).await
    }

    async fn get_metadata_bulk(
        &self,
        movies: &[i64],
        series: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        NullMetadataGateway
            .get_metadata_bulk(movies, series, language)
            .await
    }
}

pub(in crate::optical) fn name(
    ids: (i64, i64),
    season: i32,
    number: i32,
    text: &str,
) -> EpisodeName {
    EpisodeName::of(EpisodeMetadata {
        tvdb_id: ids.0,
        tmdb_id: Some(ids.1),
        ..served(season, number, text)
    })
    .unwrap()
}

#[cfg_attr(unit_test_group = "8", test)]
fn every_menu_language_is_one_the_metadata_picker_offers() {
    for code in crate::media::language::METADATA_LANGUAGE_CODES {
        let two = crate::media::language::two_letter_language_code(code).unwrap();
        assert_eq!(
            metadata_language_of(MenuLanguage::from_code(two)),
            Some(code)
        );
    }
    assert_eq!(metadata_language_of(MenuLanguage::from_code("xx")), None);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_name_goes_to_the_episode_that_holds_its_id_and_else_by_its_numbers() {
    let mut unknown = catalog_episode(1, 3, None);
    unknown.tvdb_id = None;
    unknown.tmdb_id = None;
    let episodes = [
        catalog_episode(1, 1, None),
        catalog_episode(1, 2, None),
        unknown,
    ];
    // By TVDB id though numbered otherwise, by TMDB id alone, by numbers.
    let names = [
        name((7011, 0), 4, 9, "a"),
        name((0, 9012), 4, 8, "b"),
        name((55, 66), 1, 3, "c"),
    ];
    let mut found: Vec<_> = names_of(&episodes, &names).into_iter().collect();
    found.sort();
    assert_eq!(found, [(0, "a"), (1, "b"), (2, "c")]);
    // The numbers are another episode's by its ids.
    assert!(names_of(&episodes, &[name((55, 66), 1, 1, "a")]).is_empty());
    // Two names for one episode.
    let twice = [name((7011, 0), 1, 1, "a"), name((0, 9011), 1, 1, "b")];
    assert!(names_of(&episodes, &twice).is_empty());
    // Two episodes with the same numbers, neither of which holds the id.
    let mut shared = [catalog_episode(1, 1, None), catalog_episode(1, 1, None)];
    for episode in &mut shared {
        episode.tvdb_id = None;
        episode.tmdb_id = None;
    }
    assert!(names_of(&shared, &[name((55, 66), 1, 1, "a")]).is_empty());
}
