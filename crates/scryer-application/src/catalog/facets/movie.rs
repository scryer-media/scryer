use async_trait::async_trait;
use scryer_domain::MediaFacet;

use crate::facet_handler::{FacetHandler, HydrationResult, movie_to_hydration_result};
use crate::{AppResult, MetadataGateway};

pub struct MovieFacetHandler;

#[async_trait]
impl FacetHandler for MovieFacetHandler {
    fn facet(&self) -> MediaFacet {
        MediaFacet::Movie
    }

    async fn hydrate_metadata(
        &self,
        gateway: &dyn MetadataGateway,
        tvdb_id: i64,
        language: &str,
    ) -> AppResult<HydrationResult> {
        let movie = gateway.get_movie(tvdb_id, language).await?;
        Ok(movie_to_hydration_result(movie, language))
    }
}
