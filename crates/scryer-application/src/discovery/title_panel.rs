//! What the title panel shows of a title beyond its discovery card, read from
//! the metadata gateway in one answer and kept for a while, so that opening a
//! title, opening it again and the parts of one panel share that answer.

use super::gateway_item::{GatewayTitleAsk, entity_of_id_kind};
use super::*;
use crate::types::ContentRating;
use crate::{
    ExternalIdProvider, MetadataEntity, TitleCredit, TitleExternalRef, TitleRatingSummary,
    TitleTrailer, TitleWatchProvider,
};
use scryer_domain::User;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::OnceCell;

/// What one title panel read asks the metadata gateway for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlePanelRequest<'a> {
    pub smg_title_id: i64,
    pub entity: MetadataEntity,
    pub language: &'a str,
    /// The country watch offers are read for, as an ISO 3166-1 alpha-2 code.
    pub watch_region: &'a str,
    /// Whether the title's card is asked for too; a title discovery stores
    /// has one already.
    pub include_card: bool,
}

/// The gateway's answer for one title.
#[derive(Clone, Debug, PartialEq)]
pub struct TitlePanel {
    /// What a discovery card shows of the title, when it was asked for.
    pub card: Option<TitlePanelCard>,
    pub media: DiscoveryTitleMedia,
}

/// What a discovery card shows of a movie or a series.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitlePanelCard {
    pub smg_id: Option<i64>,
    pub tvdb_id: Option<i64>,
    pub tmdb_id: Option<i64>,
    /// A series carries its IMDb id among its external ids only.
    pub imdb_id: Option<String>,
    pub external_ids: Vec<ExternalId>,
    pub name: String,
    pub sort_title: String,
    pub original_language: Option<String>,
    pub year: Option<i32>,
    pub overview: String,
    pub poster_url: String,
    pub background_url: Option<String>,
    pub is_adult: bool,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub ratings: TitleRatingSummary,
    pub content_ratings: Vec<ContentRating>,
}

/// What a title panel shows beyond the title's discovery item.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryTitleMedia {
    pub entity: MetadataEntity,
    /// The title's id at the gateway; `None` when the gateway knows no such
    /// title, and every other field is then empty.
    pub smg_title_id: Option<i64>,
    /// The title's name in TVDB addresses.
    pub slug: Option<String>,
    /// The provider's own status text.
    pub status: Option<String>,
    pub runtime_minutes: Option<i32>,
    /// A movie's studio or a series' network.
    pub studio: Option<String>,
    /// Numbered seasons, specials left out; `None` for a movie.
    pub season_count: Option<i32>,
    /// The US certification among the item's own content ratings. The gateway
    /// read leaves it out: a stored item has its ratings already.
    pub certification_label: Option<String>,
    pub credits: Vec<TitleCredit>,
    pub trailers: Vec<TitleTrailer>,
    pub watch_providers: Vec<TitleWatchProvider>,
}

impl DiscoveryTitleMedia {
    fn unknown(entity: MetadataEntity) -> Self {
        Self {
            entity,
            smg_title_id: None,
            slug: None,
            status: None,
            runtime_minutes: None,
            studio: None,
            season_count: None,
            certification_label: None,
            credits: Vec::new(),
            trailers: Vec::new(),
            watch_providers: Vec::new(),
        }
    }
}

/// Answers kept, and how long one is. Watch offers change daily at most. An
/// answer is one title's cast, trailers and offers.
const TITLE_PANEL_CACHE_ENTRIES: usize = 64;
const TITLE_PANEL_CACHE_TTL: Duration = Duration::from_mins(15);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TitlePanelKey {
    target_key: String,
    entity: MetadataEntity,
    include_card: bool,
    language: String,
    watch_region: String,
}

/// One title's answer, `None` inside when the gateway knows no such title.
/// Empty until the read lands, and again empty after one that failed.
type TitlePanelSlot = Arc<OnceCell<Option<Arc<TitlePanel>>>>;

/// The gateway's latest title panel answers. Callers asking for one title at
/// once share a slot, and with it one read. Entries expire, and the oldest is
/// evicted first.
#[derive(Default)]
pub(crate) struct DiscoveryTitlePanelCache {
    entries: Mutex<HashMap<TitlePanelKey, (Instant, TitlePanelSlot)>>,
}

impl DiscoveryTitlePanelCache {
    /// The slot kept for `key`, or `slot` once it has been put there.
    fn slot_or_insert(
        &self,
        key: TitlePanelKey,
        slot: TitlePanelSlot,
        now: Instant,
    ) -> TitlePanelSlot {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|_, (stored_at, _)| {
            now.saturating_duration_since(*stored_at) < TITLE_PANEL_CACHE_TTL
        });
        if let Some((_, kept)) = entries.get(&key) {
            return kept.clone();
        }
        if entries.len() >= TITLE_PANEL_CACHE_ENTRIES
            && let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, (stored_at, _))| *stored_at)
                .map(|(key, _)| key.clone())
        {
            entries.remove(&oldest);
        }
        entries.insert(key, (now, slot.clone()));
        slot
    }
}

/// The ids a title is looked up at the gateway by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TitlePanelRefs {
    pub(super) target_key: String,
    pub(super) entity: MetadataEntity,
    pub(super) reference: TitleExternalRef,
}

impl TitlePanelRefs {
    /// The ids a discovery item names itself by: TVDB, TMDB and IMDb, and an
    /// anime catalogue's only when it has none of those, since a series lists
    /// the catalogue ids of its films too. An id that names the other entity
    /// belongs to a related title and is left out.
    fn of_item(item: &DiscoveryItemRecord, facet: &MediaFacet) -> Self {
        let asked = GatewayTitleAsk::parse(&item.target_key, facet);
        let entity = entity_of_id_kind(&item.target_kind.trim().to_ascii_lowercase())
            .or_else(|| asked.as_ref().map(|asked| asked.entity))
            .unwrap_or(crate::facet_definition(facet).metadata_entity);
        let named = |provider: ExternalIdProvider| {
            item.external_ids.iter().find(|id| {
                ExternalIdProvider::parse(&id.source) == Some(provider)
                    && entity_of_id_kind(&id.kind.trim().to_ascii_lowercase())
                        .is_none_or(|named| named == entity)
            })
        };
        let smg_id = named(ExternalIdProvider::Smg)
            .and_then(|id| id.id.trim().parse::<i64>().ok())
            .filter(|id| *id > 0);
        let asked = asked.filter(|asked| asked.entity == entity);
        // The key's own id leads; the item's others follow it.
        let mut external_ids = asked
            .as_ref()
            .filter(|asked| !asked.names_anime_catalogue())
            .map(GatewayTitleAsk::external_id)
            .into_iter()
            .collect::<Vec<_>>();
        for provider in [
            ExternalIdProvider::Tvdb,
            ExternalIdProvider::Tmdb,
            ExternalIdProvider::Imdb,
        ] {
            if external_ids
                .iter()
                .all(|id| ExternalIdProvider::parse(&id.source) != Some(provider))
                && let Some(id) = named(provider)
            {
                external_ids.push(ExternalId::with_kind(
                    provider.as_str(),
                    entity.as_str(),
                    id.id.trim(),
                ));
            }
        }
        if external_ids.is_empty() {
            external_ids.extend(
                asked
                    .as_ref()
                    .map(GatewayTitleAsk::external_id)
                    .or_else(|| {
                        [
                            ExternalIdProvider::Mal,
                            ExternalIdProvider::AniDb,
                            ExternalIdProvider::AniList,
                        ]
                        .into_iter()
                        .find_map(|provider| {
                            named(provider)
                                .map(|id| ExternalId::new(provider.as_str(), id.id.trim()))
                        })
                    }),
            );
        }
        Self {
            target_key: item.target_key.clone(),
            entity,
            reference: TitleExternalRef {
                smg_id,
                external_ids,
            },
        }
    }
}

/// A discovery item opened for a viewer.
pub(super) struct OpenedDiscoveryItem {
    pub(super) item: DiscoveryItemRecord,
    /// The gateway's answer the item was read from, when this instance held
    /// none.
    pub(super) panel: Option<Arc<TitlePanel>>,
}

impl OpenedDiscoveryItem {
    /// An item this instance holds.
    pub(super) fn held(item: DiscoveryItemRecord) -> Self {
        Self { item, panel: None }
    }
}

/// A title panel answer and where it is kept.
pub(super) struct TitlePanelAnswer {
    pub(super) panel: Arc<TitlePanel>,
    key: TitlePanelKey,
    slot: TitlePanelSlot,
}

impl AppUseCase {
    /// What a title panel shows beyond the title's discovery item. `None`
    /// exactly when [`Self::discovery_item_detail`] gives no item for the same
    /// query, and nothing is then read for the title.
    pub async fn discovery_title_media(
        &self,
        actor: &User,
        query: DiscoveryItemDetailQuery,
    ) -> AppResult<Option<DiscoveryTitleMedia>> {
        let Some(opened) = self.open_discovery_item(actor, query).await? else {
            return Ok(None);
        };
        let media = if let Some(panel) = &opened.panel {
            // A title read from the gateway came with its media.
            panel.media.clone()
        } else {
            let facet = discovery_item_media_kind(&opened.item)
                .and_then(discovery_facet_for_media_kind)
                .unwrap_or(MediaFacet::Series);
            let refs = TitlePanelRefs::of_item(&opened.item, &facet);
            match self.title_panel(&refs, false).await? {
                Some(answer) => answer.panel.media.clone(),
                None => DiscoveryTitleMedia::unknown(refs.entity),
            }
        };
        Ok(Some(DiscoveryTitleMedia {
            certification_label: crate::request_rules::content_ratings_us_certification_label(
                &opened.item.content_ratings,
            ),
            ..media
        }))
    }

    /// The gateway's answer for one title, read at most once for callers
    /// asking together and again only after it expires. `None` when the
    /// gateway knows no such title. A failure is the caller's error and is not
    /// kept.
    pub(super) async fn title_panel(
        &self,
        refs: &TitlePanelRefs,
        include_card: bool,
    ) -> AppResult<Option<TitlePanelAnswer>> {
        let key = TitlePanelKey {
            target_key: refs.target_key.clone(),
            entity: refs.entity,
            include_card,
            language: self.metadata_language().await,
            watch_region: self.discovery_country().await?.as_str().to_string(),
        };
        let slot = self
            .runtime
            .library
            .discovery_title_panel_cache
            .slot_or_insert(key.clone(), TitlePanelSlot::default(), Instant::now());
        let panel = slot
            .get_or_try_init(|| async {
                self.read_title_panel(&refs.reference, &key)
                    .await
                    .map(|panel| panel.map(Arc::new))
            })
            .await?
            .clone();
        Ok(panel.map(|panel| TitlePanelAnswer { panel, key, slot }))
    }

    /// Keeps an answer under another of the title's target keys too.
    pub(super) fn keep_title_panel_as(&self, answer: &TitlePanelAnswer, target_key: &str) {
        if answer.key.target_key == target_key {
            return;
        }
        let key = TitlePanelKey {
            target_key: target_key.to_string(),
            ..answer.key.clone()
        };
        self.runtime
            .library
            .discovery_title_panel_cache
            .slot_or_insert(key, answer.slot.clone(), Instant::now());
    }

    async fn read_title_panel(
        &self,
        reference: &TitleExternalRef,
        key: &TitlePanelKey,
    ) -> AppResult<Option<TitlePanel>> {
        let gateway = &self.services.library.metadata_gateway;
        let read = |smg_title_id| {
            let request = TitlePanelRequest {
                smg_title_id,
                entity: key.entity,
                language: &key.language,
                watch_region: &key.watch_region,
                include_card: key.include_card,
            };
            async move { gateway.title_panel(&request).await }
        };
        if let Some(smg_title_id) = reference.smg_id
            && let Some(panel) = read(smg_title_id).await?
        {
            return Ok(Some(panel));
        }
        if reference.external_ids.is_empty() {
            return Ok(None);
        }
        // Without a gateway id, or with one the gateway dropped, the gateway
        // first says which title the other ids name. It is not to add one.
        let smg_title_id = gateway
            .resolve_titles(
                &[TitleExternalRef {
                    smg_id: None,
                    external_ids: reference.external_ids.clone(),
                }],
                key.entity.as_str(),
                false,
            )
            .await?
            .into_iter()
            .find(|resolution| resolution.ref_index == 0 && resolution.resolved)
            .and_then(|resolution| resolution.smg_id);
        match smg_title_id {
            Some(smg_title_id) => read(smg_title_id).await,
            None => Ok(None),
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    fn key(target_key: &str) -> TitlePanelKey {
        TitlePanelKey {
            target_key: target_key.to_string(),
            entity: MetadataEntity::Movie,
            include_card: false,
            language: "eng".to_string(),
            watch_region: "US".to_string(),
        }
    }

    fn external_id(source: &str, kind: &str, id: &str) -> DiscoveryExternalIdRecord {
        DiscoveryExternalIdRecord {
            source: source.to_string(),
            kind: kind.to_string(),
            id: id.to_string(),
            key: format!("{source}:{kind}:{id}"),
        }
    }

    fn item(
        target_key: &str,
        entity: MetadataEntity,
        external_ids: Vec<DiscoveryExternalIdRecord>,
    ) -> DiscoveryItemRecord {
        DiscoveryItemRecord {
            external_ids,
            ..bare_discovery_item_record(
                DiscoveryItemRunKind::GatewayTitle,
                target_key,
                entity,
                entity.as_str(),
                "Harbor Lights".to_string(),
                DateTime::<Utc>::UNIX_EPOCH,
            )
        }
    }

    #[test]
    fn one_key_has_one_slot_until_it_expires() {
        let cache = DiscoveryTitlePanelCache::default();
        let start = Instant::now();
        let first = cache.slot_or_insert(key("tmdb:movie:1"), TitlePanelSlot::default(), start);
        let again = cache.slot_or_insert(
            key("tmdb:movie:1"),
            TitlePanelSlot::default(),
            start + TITLE_PANEL_CACHE_TTL - Duration::from_secs(1),
        );
        assert!(Arc::ptr_eq(&first, &again));
        let other = cache.slot_or_insert(key("tmdb:movie:2"), TitlePanelSlot::default(), start);
        assert!(!Arc::ptr_eq(&first, &other));
        let later = cache.slot_or_insert(
            key("tmdb:movie:1"),
            TitlePanelSlot::default(),
            start + TITLE_PANEL_CACHE_TTL,
        );
        assert!(!Arc::ptr_eq(&first, &later));
    }

    #[test]
    fn a_full_cache_drops_its_oldest_entry() {
        let cache = DiscoveryTitlePanelCache::default();
        let start = Instant::now();
        let slots = (0..=TITLE_PANEL_CACHE_ENTRIES as u64)
            .map(|index| {
                cache.slot_or_insert(
                    key(&format!("tmdb:movie:{index}")),
                    TitlePanelSlot::default(),
                    start + Duration::from_secs(index),
                )
            })
            .collect::<Vec<_>>();
        let entries = cache.entries.lock().expect("no holder panics");
        assert_eq!(entries.len(), TITLE_PANEL_CACHE_ENTRIES);
        assert!(!entries.contains_key(&key("tmdb:movie:0")));
        assert!(Arc::ptr_eq(&entries[&key("tmdb:movie:1")].1, &slots[1]));
    }

    #[test]
    fn a_title_is_looked_up_by_its_own_leading_ids() {
        let film = item(
            "tmdb:movie:42",
            MetadataEntity::Movie,
            vec![
                external_id("tvdb", "series", "9"),
                external_id("tvdb", "movie", "7"),
                external_id("imdb", "title", "tt0000042"),
                external_id("mal", "anime", "5"),
            ],
        );
        let refs = TitlePanelRefs::of_item(&film, &MediaFacet::Movie);
        assert_eq!(refs.entity, MetadataEntity::Movie);
        assert_eq!(
            refs.reference,
            TitleExternalRef {
                smg_id: None,
                external_ids: vec![
                    ExternalId::with_kind("tmdb", "movie", "42"),
                    ExternalId::with_kind("tvdb", "movie", "7"),
                    ExternalId::with_kind("imdb", "movie", "tt0000042"),
                ],
            }
        );
    }

    #[test]
    fn an_anime_catalogue_id_names_a_title_with_no_other() {
        let anime = item(
            "anilist:anime:77",
            MetadataEntity::Series,
            vec![external_id("mal", "anime", "5")],
        );
        let refs = TitlePanelRefs::of_item(&anime, &MediaFacet::Anime);
        assert_eq!(refs.entity, MetadataEntity::Series);
        assert_eq!(
            refs.reference.external_ids,
            [ExternalId::new("anilist", "77")]
        );
    }
}
