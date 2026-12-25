//! The other films of the movie collection one film belongs to.

use super::*;
use crate::catalog_workflow::{
    TITLE_MORE_LIKE_THIS_BACKGROUND_REFRESH_HOURS, TITLE_MORE_LIKE_THIS_HYDRATION_LIMIT,
};
use crate::ports::{DiscoveryNeighborCacheRecord, DiscoveryNeighborItemRecord};

use super::neighbors::discovery_neighbor_subject;

/// Films served when the caller names no limit; also the most ever served.
pub const DISCOVERY_COLLECTION_MEMBERS_DEFAULT_LIMIT: i64 = 24;

/// Results asked of the gateway, its own maximum: it may mix in titles outside
/// the collection, and those must not crowd members out.
const COLLECTION_GATEWAY_RESULT_LIMIT: i32 = 100;

/// One film whose collection is wanted.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryCollectionMembersQuery {
    /// The film's discovery target key, such as `tmdb:movie:<id>`.
    pub target_key: String,
    pub facet: MediaFacet,
    /// Most films to return, clamped to 0 through
    /// [`DISCOVERY_COLLECTION_MEMBERS_DEFAULT_LIMIT`].
    pub limit: i64,
}

impl AppUseCase {
    /// The other films of the collection `query` names a film of, by release
    /// year with undated films last. A film in a library the viewer can read
    /// is marked owned and carries its title id. What the viewer dismissed is
    /// left out, and adult films unless the viewer shows them.
    ///
    /// Gated like [`Self::discovery_neighbors`], and cached beside its answers
    /// on the same schedule.
    pub async fn discovery_collection_members(
        &self,
        actor: &User,
        query: DiscoveryCollectionMembersQuery,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        if !self.discovery_anchor_is_open(actor, &query.facet).await? {
            return Ok(Vec::new());
        }
        let (target_key, subject) = discovery_neighbor_subject(&query.target_key, &query.facet)?;
        let limit = query
            .limit
            .clamp(0, DISCOVERY_COLLECTION_MEMBERS_DEFAULT_LIMIT) as usize;
        if limit == 0 {
            return Ok(Vec::new());
        }

        let mut members = self
            .cached_discovery_collection_members(&target_key, subject)
            .await?;
        let exclusions = self.discovery_viewer_exclusions(actor).await?;
        let presentation = self.viewer_adult_presentation(actor).await?;
        members.retain(|item| {
            presentation.adult_setting_shows(item) && !exclusions.item_is_dismissed(item)
        });
        members.sort_by(|left, right| {
            (left.year.is_none(), left.year)
                .cmp(&(right.year.is_none(), right.year))
                .then_with(|| left.display_title.cmp(&right.display_title))
                .then_with(|| left.target_key.cmp(&right.target_key))
        });
        members.truncate(limit);
        let title_ids = self
            .discovery_items_readable_title_ids(actor, &members)
            .await?;
        for (item, title_id) in members.iter_mut().zip(title_ids) {
            item.owned_in_input = title_id.is_some();
            item.resolved_title_id = title_id;
        }
        Ok(members)
    }

    /// The collection's films from the neighbour cache while they are fresh,
    /// else from the gateway. The cache key carries a prefix no target key
    /// has, so it never meets the same film's related titles.
    async fn cached_discovery_collection_members(
        &self,
        target_key: &str,
        subject: DiscoverySubjectInput,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        let cache_key = format!("collection:{target_key}");
        let language = self.metadata_language().await;
        let now = self.runtime.environment.now();
        let ttl = chrono::Duration::hours(TITLE_MORE_LIKE_THIS_BACKGROUND_REFRESH_HOURS);
        let cached = self
            .services
            .library
            .discovery
            .get_discovery_neighbor_cache(&cache_key, &language)
            .await?
            .filter(|cached| now.signed_duration_since(cached.fetched_at) < ttl);
        let record = match cached {
            Some(cached) => cached,
            None => {
                let answer = self
                    .services
                    .library
                    .metadata_gateway
                    .title_recommendations(&crate::TitleRecommendationsInput {
                        subject,
                        query: String::new(),
                        limit: COLLECTION_GATEWAY_RESULT_LIMIT,
                        language: language.clone(),
                        include_unresolved: true,
                        relation: Some(crate::TitleRecommendationRelation::Collection),
                    })
                    .await?;
                let members = answer
                    .results
                    .into_iter()
                    .filter(|title| {
                        title.relation_subtypes.iter().any(|value| {
                            DiscoveryRelationSubtype::tmdb_collection_id(value).is_some()
                        })
                    })
                    .collect::<Vec<_>>();
                let items = title_more_like_this_item_records(
                    target_key,
                    &[target_key.to_string()],
                    &members,
                    TITLE_MORE_LIKE_THIS_HYDRATION_LIMIT,
                    now,
                )?
                .into_iter()
                .map(|mut item| {
                    item.id = format!("{cache_key}:{}", item.target_key);
                    item.run_id = cache_key.clone();
                    DiscoveryNeighborItemRecord {
                        item,
                        group_id: None,
                    }
                })
                .collect();
                self.cache_discovery_neighbors(
                    DiscoveryNeighborCacheRecord {
                        target_key: cache_key,
                        language,
                        items,
                        groups: Vec::new(),
                        fetched_at: now,
                        // Never grouped, so there is nothing to ask again for.
                        regroup_attempted: true,
                    },
                    now - ttl,
                )
                .await?
            }
        };
        Ok(record
            .items
            .into_iter()
            .map(|neighbor| neighbor.item)
            .collect())
    }
}
