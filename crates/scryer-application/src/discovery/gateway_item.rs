//! One title discovery stores no item for, read from the metadata gateway so
//! it can still be opened by its target key.

use super::*;
use crate::transcoding::content::{ContentSignals, ContentType, classify};
use crate::types::ContentRating;
use crate::{
    ExternalIdProvider, MetadataEntity, MovieMetadata, MovieTitleRef, SeriesMetadata,
    SeriesTitleRef, TitleExternalRef, TitleRatingSummary,
};

/// `source_run_kind` of an item built from a gateway title rather than read
/// from storage.
const DISCOVERY_GATEWAY_ITEM_RUN_KIND: &str = "gateway_title";

/// The middle part of a target key: what its id counts.
enum TargetKeyKind {
    Entity(MetadataEntity),
    /// An anime catalogue's id, which films and series share.
    Anime,
    /// An IMDb id, which films and series share.
    Title,
}

impl TargetKeyKind {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "anime" => Some(Self::Anime),
            "title" => Some(Self::Title),
            kind => entity_of_id_kind(kind).map(Self::Entity),
        }
    }
}

/// The entity an external id's normalized kind names, `None` for a kind both
/// movies and series use.
fn entity_of_id_kind(kind: &str) -> Option<MetadataEntity> {
    [MetadataEntity::Movie, MetadataEntity::Series]
        .into_iter()
        .find(|entity| entity.as_str() == kind)
}

/// The facet whose target keys are spelled with `entity`'s kind.
fn keyed_facet(entity: MetadataEntity) -> MediaFacet {
    match entity {
        MetadataEntity::Movie => MediaFacet::Movie,
        MetadataEntity::Series => MediaFacet::Series,
    }
}

/// The id a target key names its title by.
#[derive(Debug, PartialEq, Eq)]
enum AskedId {
    Tvdb(i64),
    Tmdb(i64),
    Imdb(String),
    /// An id of MAL, AniDB or AniList. The gateway's title read takes none.
    AnimeCatalogue(ExternalId),
}

/// A title asked for by target key.
#[derive(Debug, PartialEq, Eq)]
struct GatewayTitleAsk {
    id: AskedId,
    entity: MetadataEntity,
    /// The key in the form discovery stores.
    target_key: String,
}

impl GatewayTitleAsk {
    /// `None` for a key outside the vocabulary discovery keys targets on. A
    /// key that names a movie or a series is that; only another takes the
    /// entity of `facet`.
    fn parse(target_key: &str, facet: &MediaFacet) -> Option<Self> {
        let mut parts = target_key.split(':');
        let (Some(source), Some(kind), Some(value), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return None;
        };
        let provider = ExternalIdProvider::parse(source)?;
        let kind = TargetKeyKind::parse(kind)?;
        let numeric = || parse_positive_i32(value).map(i64::from);
        let facet_entity = crate::facet_definition(facet).metadata_entity;
        let (id, entity, value) = match provider {
            ExternalIdProvider::Tvdb | ExternalIdProvider::Tmdb => {
                let TargetKeyKind::Entity(entity) = kind else {
                    return None;
                };
                let id = numeric()?;
                let asked = if provider == ExternalIdProvider::Tvdb {
                    AskedId::Tvdb(id)
                } else {
                    AskedId::Tmdb(id)
                };
                (asked, entity, id.to_string())
            }
            ExternalIdProvider::Mal | ExternalIdProvider::AniDb | ExternalIdProvider::AniList => {
                let TargetKeyKind::Anime = kind else {
                    return None;
                };
                let id = numeric()?.to_string();
                let asked = AskedId::AnimeCatalogue(ExternalId::new(provider.as_str(), id.clone()));
                (asked, facet_entity, id)
            }
            ExternalIdProvider::Imdb => {
                let TargetKeyKind::Title = kind else {
                    return None;
                };
                let id = crate::normalize::normalize_imdb_id(value)?;
                (AskedId::Imdb(id.clone()), facet_entity, id)
            }
            // Discovery keys no title by these.
            ExternalIdProvider::Trakt
            | ExternalIdProvider::Simkl
            | ExternalIdProvider::Kitsu
            | ExternalIdProvider::Smg
            | ExternalIdProvider::TvMaze
            | ExternalIdProvider::TvRage
            | ExternalIdProvider::Douban => return None,
        };
        let target_key =
            discovery_target_key_for_external_id(provider.as_str(), &value, &keyed_facet(entity))?;
        Some(Self {
            id,
            entity,
            target_key,
        })
    }

    /// Whether a title of the asked entity could be one the viewer may
    /// discover, as itself or as anime.
    fn may_be_allowed(&self, visibility: &DiscoveryVisibility) -> bool {
        visibility.allows_facet(&keyed_facet(self.entity))
            || visibility.allows_facet(&MediaFacet::Anime)
    }
}

/// The ids a title is read by, for either entity.
#[derive(Default)]
struct GatewayTitleIds {
    smg_id: Option<i64>,
    tvdb_id: Option<i64>,
    tmdb_id: Option<i64>,
    imdb_id: Option<String>,
}

/// What a discovery card shows of a movie or a series.
struct GatewayTitle {
    smg_id: Option<i64>,
    tvdb_id: Option<i64>,
    tmdb_id: Option<i64>,
    imdb_id: Option<String>,
    external_ids: Vec<ExternalId>,
    name: String,
    sort_title: String,
    original_language: Option<String>,
    year: Option<i32>,
    overview: String,
    poster_url: String,
    background_url: Option<String>,
    is_adult: bool,
    canonical_tags: Vec<CanonicalMediaTag>,
    ratings: TitleRatingSummary,
    content_ratings: Vec<ContentRating>,
}

impl From<MovieMetadata> for GatewayTitle {
    fn from(movie: MovieMetadata) -> Self {
        Self {
            smg_id: movie.smg_id,
            tvdb_id: movie.tvdb_id,
            tmdb_id: movie.tmdb_id,
            imdb_id: non_empty_string(&movie.imdb_id),
            external_ids: movie.external_ids,
            name: movie.name,
            sort_title: movie.sort_title,
            original_language: movie.original_language,
            year: movie.year,
            overview: movie.overview,
            poster_url: movie.poster_url,
            background_url: movie.background_url,
            is_adult: movie.is_adult,
            canonical_tags: movie.canonical_tags,
            ratings: movie.ratings,
            content_ratings: movie.content_ratings,
        }
    }
}

impl From<SeriesMetadata> for GatewayTitle {
    fn from(series: SeriesMetadata) -> Self {
        Self {
            smg_id: series.smg_id,
            tvdb_id: Some(series.tvdb_id),
            tmdb_id: series.tmdb_id,
            // A series carries its IMDb id among its external ids only.
            imdb_id: None,
            external_ids: series.external_ids,
            name: series.name,
            sort_title: series.sort_name,
            original_language: series.original_language,
            year: series.year,
            overview: series.overview,
            poster_url: series.poster_url,
            background_url: series.background_url,
            is_adult: series.is_adult,
            canonical_tags: series.canonical_tags,
            ratings: series.ratings,
            content_ratings: series.content_ratings,
        }
    }
}

impl GatewayTitle {
    /// The title's own ids, TVDB, TMDB and IMDb first. An id that names the
    /// other entity belongs to a related title and is left out: an anime
    /// series lists its films' ids.
    fn own_external_ids(&self, entity: MetadataEntity) -> Vec<DiscoveryExternalIdRecord> {
        let numeric = |provider: ExternalIdProvider, id: Option<i64>| {
            id.filter(|id| *id > 0)
                .map(|id| ExternalId::new(provider.as_str(), id.to_string()))
        };
        let lead = [
            numeric(ExternalIdProvider::Tvdb, self.tvdb_id),
            numeric(ExternalIdProvider::Tmdb, self.tmdb_id),
            self.imdb_id
                .as_ref()
                .map(|id| ExternalId::new(ExternalIdProvider::Imdb.as_str(), id.clone())),
        ];
        let facet = keyed_facet(entity);
        let mut seen = HashSet::new();
        let mut records = Vec::new();
        for external_id in lead.iter().flatten().chain(&self.external_ids) {
            if external_id
                .normalized_kind()
                .and_then(|kind| entity_of_id_kind(&kind))
                .is_some_and(|named| named != entity)
            {
                continue;
            }
            let Some((source, id)) = normalized_discovery_external_id(external_id) else {
                continue;
            };
            let Some(key) = discovery_target_key_for_external_id(&source, &id, &facet) else {
                continue;
            };
            if seen.insert(key.clone()) {
                records.push(DiscoveryExternalIdRecord {
                    source,
                    kind: entity.as_str().to_string(),
                    id,
                    key,
                });
            }
        }
        if let Some(smg_id) = self.smg_id.filter(|id| *id > 0) {
            let source = ExternalIdProvider::Smg.as_str();
            let kind = entity.as_str();
            records.push(DiscoveryExternalIdRecord {
                source: source.to_string(),
                kind: kind.to_string(),
                id: smg_id.to_string(),
                key: format!("{source}:{kind}:{smg_id}"),
            });
        }
        records
    }

    /// The title as an unresolved discovery item, or `None` without a name to
    /// show.
    fn into_item(self, ask: &GatewayTitleAsk, at: DateTime<Utc>) -> Option<DiscoveryItemRecord> {
        let display_title = non_empty_string(&self.name)?;
        let external_ids = self.own_external_ids(ask.entity);
        let classified = classify(ContentSignals {
            facet: keyed_facet(ask.entity),
            tags: &[],
            external_ids: &self.external_ids,
            canonical_tags: &self.canonical_tags,
        });
        let mut item = DiscoveryItemRecord {
            sort_title: non_empty_string(&self.sort_title).or_else(|| Some(display_title.clone())),
            original_language: self.original_language,
            year: self.year,
            poster_url: non_empty_string(&self.poster_url),
            background_url: self.background_url.as_deref().and_then(non_empty_string),
            overview: non_empty_string(&self.overview),
            is_adult: self.is_adult,
            canonical_tags: self.canonical_tags,
            content_ratings: self.content_ratings,
            rating: self.ratings.rating,
            rating_sources: self.ratings.rating_sources,
            external_ratings: self.ratings.external_ratings,
            external_ids,
            ..bare_discovery_item_record(
                DISCOVERY_GATEWAY_ITEM_RUN_KIND,
                &ask.target_key,
                ask.entity,
                ask.entity.as_str(),
                display_title,
                at,
            )
        };
        if classified.content_type == ContentType::Anime || discovery_item_is_anime(&item) {
            item.content_type = Some(discovery_media_kind_for_facet(MediaFacet::Anime).to_string());
        }
        // Discovery keys a title by TVDB or TMDB when it can, so a title asked
        // for by another id opens under the key its other views use.
        if matches!(ask.id, AskedId::Imdb(_) | AskedId::AnimeCatalogue(_))
            && let Some(key) = item
                .external_ids
                .iter()
                .find(|id| {
                    matches!(
                        ExternalIdProvider::parse(&id.source),
                        Some(ExternalIdProvider::Tvdb | ExternalIdProvider::Tmdb)
                    )
                })
                .map(|id| id.key.clone())
        {
            item.id = format!("{DISCOVERY_GATEWAY_ITEM_RUN_KIND}:{key}");
            item.target_key = key;
        }
        Some(item)
    }
}

impl AppUseCase {
    /// The item for a title discovery does not store, read from the metadata
    /// gateway and shown under the gates a stored item passes. `None` for a
    /// key that names no title, a title the gateway does not know, and one the
    /// viewer may not discover. Only the asked id is sent, and nothing read is
    /// kept; a gateway failure is the caller's error.
    pub(super) async fn discovery_gateway_item(
        &self,
        visibility: &DiscoveryVisibility,
        target_key: &str,
        facet: &MediaFacet,
    ) -> AppResult<Option<DiscoveryItemRecord>> {
        let Some(ask) = GatewayTitleAsk::parse(target_key, facet) else {
            return Ok(None);
        };
        if !ask.may_be_allowed(visibility) {
            return Ok(None);
        }
        let Some(title) = self.read_gateway_title(&ask).await? else {
            return Ok(None);
        };
        let Some(mut item) = title.into_item(&ask, self.runtime.environment.now()) else {
            return Ok(None);
        };
        if !visibility
            .presentation
            .item_facet(&item)
            .is_some_and(|facet| visibility.allows_facet(&facet))
        {
            return Ok(None);
        }

        // Any of the title's leading ids may be the one the library holds. Ids
        // from the anime catalogues are left to the asked key: a series lists
        // those of its films too.
        let mut target_keys = vec![ask.target_key.as_str()];
        for external_id in &item.external_ids {
            if matches!(
                ExternalIdProvider::parse(&external_id.source),
                Some(
                    ExternalIdProvider::Tvdb | ExternalIdProvider::Tmdb | ExternalIdProvider::Imdb
                )
            ) && !target_keys.contains(&external_id.key.as_str())
            {
                target_keys.push(&external_id.key);
            }
        }
        let ownership = self
            .discovery_target_keys_readable_ownership(&target_keys, &visibility.owned_library_ids)
            .await?;
        item.owned_in_input = ownership.iter().any(DiscoveryItemOwnership::is_owned);
        item.resolved_title_id = ownership
            .into_iter()
            .find_map(|owned| owned.readable_title_id);
        item.resolved = item.resolved_title_id.is_some();
        // A title in the viewer's own library opens whatever they are shown.
        if !item.owned_in_input && !visibility.presentation.adult_setting_shows(&item) {
            return Ok(None);
        }
        Ok(Some(item))
    }

    async fn read_gateway_title(&self, ask: &GatewayTitleAsk) -> AppResult<Option<GatewayTitle>> {
        let Some(ids) = self.gateway_title_ids(ask).await? else {
            return Ok(None);
        };
        let language = self.metadata_language().await;
        Ok(match ask.entity {
            MetadataEntity::Movie => self
                .get_movie_titles_for_current_release_market(
                    &[MovieTitleRef {
                        smg_id: ids.smg_id,
                        tvdb_id: ids.tvdb_id,
                        tmdb_id: ids.tmdb_id,
                        imdb_id: ids.imdb_id,
                    }],
                    &language,
                )
                .await?
                .by_ref_index
                .remove(&0)
                .map(GatewayTitle::from),
            MetadataEntity::Series => self
                .services
                .library
                .metadata_gateway
                .get_series_titles(
                    &[SeriesTitleRef {
                        smg_id: ids.smg_id,
                        tvdb_id: ids.tvdb_id,
                        tmdb_id: ids.tmdb_id,
                        imdb_id: ids.imdb_id,
                        ..Default::default()
                    }],
                    &language,
                    false,
                    false,
                )
                .await?
                .by_ref_index
                .remove(&0)
                .map(GatewayTitle::from),
        })
    }

    /// The ids to read the asked title by. The title read takes no id of an
    /// anime catalogue, so the gateway first says which title one names.
    async fn gateway_title_ids(&self, ask: &GatewayTitleAsk) -> AppResult<Option<GatewayTitleIds>> {
        let ids = match &ask.id {
            AskedId::Tvdb(id) => GatewayTitleIds {
                tvdb_id: Some(*id),
                ..Default::default()
            },
            AskedId::Tmdb(id) => GatewayTitleIds {
                tmdb_id: Some(*id),
                ..Default::default()
            },
            AskedId::Imdb(id) => GatewayTitleIds {
                imdb_id: Some(id.clone()),
                ..Default::default()
            },
            AskedId::AnimeCatalogue(id) => {
                let smg_id = self
                    .services
                    .library
                    .metadata_gateway
                    .resolve_titles(
                        &[TitleExternalRef {
                            smg_id: None,
                            external_ids: vec![id.clone()],
                        }],
                        ask.entity.as_str(),
                        false,
                    )
                    .await?
                    .into_iter()
                    .find(|resolution| resolution.ref_index == 0 && resolution.resolved)
                    .and_then(|resolution| resolution.smg_id);
                let Some(smg_id) = smg_id else {
                    return Ok(None);
                };
                GatewayTitleIds {
                    smg_id: Some(smg_id),
                    ..Default::default()
                }
            }
        };
        Ok(Some(ids))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(target_key: &str, facet: MediaFacet) -> Option<(String, MetadataEntity)> {
        GatewayTitleAsk::parse(target_key, &facet).map(|ask| (ask.target_key, ask.entity))
    }

    #[test]
    fn a_key_that_names_its_kind_ignores_the_facet() {
        assert_eq!(
            key(" TMDB:Movie:0042 ", MediaFacet::Series),
            Some(("tmdb:movie:42".to_string(), MetadataEntity::Movie))
        );
        assert_eq!(
            key("tvdb:series:219", MediaFacet::Movie),
            Some(("tvdb:series:219".to_string(), MetadataEntity::Series))
        );
    }

    #[test]
    fn a_key_without_a_kind_takes_the_facets() {
        assert_eq!(
            key("imdb:title:tt0000219", MediaFacet::Movie),
            Some(("imdb:title:tt0000219".to_string(), MetadataEntity::Movie))
        );
        assert_eq!(
            key("mal:anime:7", MediaFacet::Anime),
            Some(("mal:anime:7".to_string(), MetadataEntity::Series))
        );
    }

    #[test]
    fn a_key_outside_the_vocabulary_names_nothing() {
        for target_key in [
            "",
            "tmdb:42",
            "tmdb:movie:42:extra",
            "tmdb:movie:0",
            "tmdb:movie:forty",
            "tmdb:anime:42",
            "mal:series:7",
            "imdb:title:nm0000001",
            "smg:movie:9",
            "elsewhere:movie:9",
        ] {
            assert_eq!(key(target_key, MediaFacet::Movie), None, "{target_key}");
        }
    }
}
