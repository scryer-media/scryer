//! Mirroring public lists into Plex as collections.
//!
//! A list switched on here becomes a Plex collection named after the list.
//! Its items are the Plex items of the titles still on the list: the item a
//! catalog scan matched, or every version of a movie Plex splits by edition.
//!
//! Only collections Scryer manages are changed. Each item Scryer adds is
//! recorded, and an item is taken out of a collection only by removing that
//! one collection name from it, so collections made in Plex are never
//! touched. Nothing is deleted on the server; Plex drops a collection once
//! its last item leaves.
//!
//! Personal lists are never mirrored: a Plex collection would show what a
//! member follows to everyone who uses the server.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::Utc;
use scryer_domain::{
    AppPermission, ListScope, ListSubscription, MediaFacet, MediaServerConnection,
    MediaServerPlaybackEntityKind, User,
};

use super::collection_order::{
    MAX_LISTS_PER_PROVIDER, assign_slot, move_list, move_provider, ordered, sort_title,
};
use super::fields::source_digest;
use super::plex::PlexPush;
use super::ports::{
    CollectionPosterRequest, PlexCollectionMember, PlexCollectionRef, PlexCollectionTitle,
    PlexPosterItem, PosterOverlayInputs,
};
use super::push::{is_format_refusal, may_have_plex_versions, plex_upload_thumb};
use super::push_format::{PushImageFormat, PushServer};
use super::record_writes::{PushRecord, RecordWrites};
use super::service::{AppPosterOverlayServices, OVERLAY_PASS_PAGE};
use crate::helpers::{HashDomain, blake3_identity_hex};
use crate::lists::ListSubscriptionQuery;
use crate::{AppError, AppResult, AppUseCase};

/// One list to mirror: its collection name and the titles on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexCollectionSource {
    pub subscription_id: String,
    pub name: String,
    pub title_ids: Vec<String>,
    /// The sort title Plex should sort the collection by, such as
    /// `!1010_IMDB Top 250 Movies`; `None` leaves it to Plex.
    pub sort_title: Option<String>,
    /// The poster Scryer draws for the collection; `None` leaves it to Plex.
    pub poster: Option<CollectionPosterRequest>,
}

#[derive(Default)]
struct LookCounts {
    sorted: usize,
    posters: usize,
    failed: usize,
}

/// Bumped when the poster layout changes, so every poster is drawn again.
const COLLECTION_POSTER_REVISION: &str = "1";

/// Identity of a poster design: what is drawn, and how. Every field is
/// length-prefixed, so free text cannot run into the next field.
fn collection_poster_hash(poster: &CollectionPosterRequest) -> String {
    let background = format!(
        "{:02x}{:02x}{:02x}",
        poster.background[0], poster.background[1], poster.background[2]
    );
    let custom_logo = poster
        .custom_logo
        .as_deref()
        .map(source_digest)
        .unwrap_or_default();
    let mut input = String::new();
    for field in [
        COLLECTION_POSTER_REVISION,
        background.as_str(),
        poster.logo.as_deref().unwrap_or(""),
        custom_logo.as_str(),
        poster.text.as_str(),
    ] {
        input.push_str(&field.len().to_string());
        input.push(':');
        input.push_str(field);
    }
    blake3_identity_hex(HashDomain::PosterOverlayCollectionPoster, input)
}

/// The provider's bundled logo, when there is one.
pub fn provider_poster_logo(provider: &str) -> Option<&'static str> {
    [
        "imdb",
        "tmdb",
        "tvdb",
        "anilist",
        "trakt",
        "mal",
        "simkl",
        "letterboxd",
        "mdblist",
    ]
    .into_iter()
    .find(|logo| *logo == provider)
}

/// The provider's poster colour: a dark brand tone that white text reads on.
pub fn provider_poster_colour(provider: &str) -> &'static str {
    match provider {
        "imdb" => "#7A6200",
        "tmdb" => "#0D253F",
        "tvdb" => "#1B3A2A",
        "anilist" => "#1F2A44",
        "trakt" => "#6B1414",
        "mal" => "#2E51A2",
        "simkl" => "#1A1A1A",
        "letterboxd" => "#202830",
        "mdblist" => "#1D2D44",
        _ => "#333A45",
    }
}

/// `#rrggbb` as bytes.
pub fn parse_poster_colour(value: &str) -> Option<[u8; 3]> {
    let hex = value.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// Which logo a collection poster draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogoChoice {
    Provider,
    /// The image uploaded for the list; nothing when none was uploaded.
    Custom,
    None,
}

impl LogoChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Custom => "custom",
            Self::None => "none",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "provider" => Some(Self::Provider),
            "custom" => Some(Self::Custom),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Labels longer than this are refused.
pub const MAX_COLLECTION_POSTER_TEXT: usize = 60;

/// Uploaded collection logos larger than this many bytes are refused.
pub const MAX_COLLECTION_LOGO_BYTES: usize = 2 * 1024 * 1024;

/// The poster a list's settings describe.
fn poster_request(
    provider: &str,
    name: &str,
    background: Option<&str>,
    text: Option<&str>,
    logo: LogoChoice,
    custom_logo: Option<Vec<u8>>,
) -> CollectionPosterRequest {
    CollectionPosterRequest {
        background: background
            .and_then(parse_poster_colour)
            .or_else(|| parse_poster_colour(provider_poster_colour(provider)))
            .unwrap_or([0x33, 0x3a, 0x45]),
        logo: (logo == LogoChoice::Provider)
            .then(|| provider_poster_logo(provider).map(str::to_string))
            .flatten(),
        custom_logo: custom_logo.filter(|_| logo == LogoChoice::Custom),
        text: text
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .unwrap_or(name)
            .to_string(),
    }
}

/// What a collection sync did across every Plex server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlexCollectionCounts {
    /// Items put in a collection.
    pub added: usize,
    /// Items taken out of a collection.
    pub removed: usize,
    pub unchanged: usize,
    /// Collections given a new sort title.
    pub sorted: usize,
    /// Collection posters uploaded or unlocked.
    pub posters: usize,
    /// Servers skipped because they were in their maintenance hours.
    pub deferred: usize,
    pub failed: usize,
}

/// A public list as the Lists page shows its Plex collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexCollectionListStatus {
    pub subscription_id: String,
    /// The list's name, which is also the collection's.
    pub name: String,
    pub enabled: bool,
    /// Titles on the list that are in the library.
    pub titles: usize,
    /// Plex items currently in the collection.
    pub pushed_items: usize,
    /// Plex items whose last change failed.
    pub failed_items: usize,
    pub last_error: Option<String>,
    /// The list's provider, whose block of sort numbers it sits in.
    pub provider: String,
    /// The provider's block (1 is `!1000_`), once it has one.
    pub slot: Option<i64>,
    /// Place inside the provider's block, from 0, while mirrored.
    pub position: Option<i64>,
    /// The collection's sort title in Plex, while mirrored.
    pub sort_title: Option<String>,
    /// Whether Scryer draws the collection's poster.
    pub poster_enabled: bool,
    /// The poster's colour as `#rrggbb`: the chosen one, else the
    /// provider's.
    pub poster_background: String,
    /// The poster's label when shortened; `None` shows the list's name.
    pub poster_text: Option<String>,
    /// Whether Scryer has a logo for the provider.
    pub poster_logo_available: bool,
    /// Which logo is drawn: the provider's, the uploaded image or none.
    pub poster_logo_source: LogoChoice,
    /// Whether an image has been uploaded for the list.
    pub poster_custom_logo: bool,
}

type MemberKey = (String, String);

/// Member row changes, written in one transaction per server.
type MemberWrites = RecordWrites<PlexCollectionMember>;

impl PushRecord for PlexCollectionMember {
    /// `(connection id, subscription id, provider item id)`.
    type Key = (String, String, String);

    fn record_key(&self) -> Self::Key {
        (
            self.connection_id.clone(),
            self.subscription_id.clone(),
            self.provider_item_id.clone(),
        )
    }

    fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    fn set_last_error(&mut self, error: Option<String>) {
        self.last_error = error;
    }
}

impl AppPosterOverlayServices {
    /// Bring every Plex server's list collections in line with `sources`.
    /// A managed item whose list is not among `sources` leaves its
    /// collection. Titles of `excluded_facets` are frozen in the lists that
    /// are still mirrored: they join no collection and leave none. Failures
    /// are recorded on the member rows and retried on the next sync.
    pub async fn sync_plex_collections(
        &self,
        sources: &[PlexCollectionSource],
        excluded_facets: &[MediaFacet],
    ) -> PlexCollectionCounts {
        super::pass_memo::in_pass(self.sync_plex_collections_pass(sources, excluded_facets)).await
    }

    async fn sync_plex_collections_pass(
        &self,
        sources: &[PlexCollectionSource],
        excluded_facets: &[MediaFacet],
    ) -> PlexCollectionCounts {
        let mut counts = PlexCollectionCounts::default();
        let Some(plex) = self.plex.as_ref() else {
            return counts;
        };
        let connections = match plex.connections().await {
            Ok(connections) => connections,
            Err(error) => {
                tracing::warn!(%error, "could not read Plex connections for collections");
                counts.failed += 1;
                return counts;
            }
        };
        if connections.is_empty() {
            return counts;
        }
        let connection_ids = connections
            .iter()
            .map(|connection| connection.id.clone())
            .collect::<Vec<_>>();
        let members = match self
            .repository
            .list_plex_collection_members_for_connections(&connection_ids)
            .await
        {
            Ok(members) => members,
            Err(error) => {
                tracing::warn!(%error, "could not read Plex collection members");
                counts.failed += 1;
                return counts;
            }
        };
        let mut members_by_connection: HashMap<&str, Vec<PlexCollectionMember>> = HashMap::new();
        for member in &members {
            members_by_connection
                .entry(member.connection_id.as_str())
                .or_default()
                .push(member.clone());
        }
        let titles = self
            .repository
            .list_plex_collection_titles()
            .await
            .unwrap_or_default();
        // The format each server last took a poster in, title or collection.
        let push_formats = self
            .repository
            .list_push_connections()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|switch| (switch.connection_id, switch.format))
            .collect::<HashMap<_, _>>();
        let mirrored = sources
            .iter()
            .map(|source| source.subscription_id.as_str())
            .collect::<HashSet<_>>();
        let frozen = match self
            .frozen_titles(sources, &members, &mirrored, excluded_facets)
            .await
        {
            Ok(frozen) => frozen,
            Err(error) => {
                tracing::warn!(%error, "could not read the facets of collection titles");
                counts.failed += 1;
                return counts;
            }
        };
        let source_titles = sources
            .iter()
            .flat_map(|source| source.title_ids.iter().cloned())
            .filter(|title_id| !frozen.contains(title_id))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mapped = match self.catalog_items(plex, &source_titles).await {
            Ok(mapped) => mapped,
            Err(error) => {
                tracing::warn!(%error, "could not read the Plex items titles are matched to");
                counts.failed += 1;
                return counts;
            }
        };
        // Titles read for a version lookup, across servers.
        let mut checked: HashSet<String> = HashSet::new();
        let mut candidates: HashMap<String, PosterOverlayInputs> = HashMap::new();
        for connection in &connections {
            let mut existing = members_by_connection
                .remove(connection.id.as_str())
                .unwrap_or_default();
            if sources.is_empty() && existing.is_empty() {
                continue;
            }
            if plex.in_maintenance(connection).await {
                counts.deferred += 1;
                continue;
            }
            // A frozen title's rows in a mirrored list are left as they are,
            // and its collection keeps the look it has while it holds one.
            let mut populated: HashSet<String> = HashSet::new();
            existing.retain(|member| {
                let kept = frozen.contains(&member.title_id)
                    && mirrored.contains(member.subscription_id.as_str());
                if kept && member.pushed_at.is_some() {
                    populated.insert(member.subscription_id.clone());
                }
                !kept
            });
            // Items a title was put in a collection with before stand for it
            // until the catalog scan matches it.
            let mut recorded: HashMap<&str, BTreeSet<String>> = HashMap::new();
            for member in existing.iter().filter(|member| member.pushed_at.is_some()) {
                recorded
                    .entry(member.title_id.as_str())
                    .or_default()
                    .insert(member.provider_item_id.clone());
            }
            let mut items_by_title: HashMap<&str, Vec<String>> = HashMap::new();
            let mut unmatched = Vec::new();
            for title_id in &source_titles {
                if let Some(items) = mapped.get(&(connection.id.clone(), title_id.clone())) {
                    items_by_title.insert(title_id, items.clone());
                } else if let Some(items) = recorded.get(title_id.as_str()) {
                    items_by_title.insert(title_id, items.iter().cloned().collect());
                } else {
                    unmatched.push(title_id.clone());
                }
            }
            if !unmatched.is_empty() {
                let unread = unmatched
                    .iter()
                    .filter(|title_id| checked.insert((*title_id).clone()))
                    .cloned()
                    .collect::<Vec<_>>();
                candidates.extend(self.version_candidates(&unread).await);
                for title_id in &unmatched {
                    let Some(inputs) = candidates.get(title_id) else {
                        continue;
                    };
                    let (Some(name), Some(tmdb_id)) =
                        (inputs.title_name.as_deref(), inputs.tmdb_id.as_deref())
                    else {
                        continue;
                    };
                    match super::pass_memo::plex_versions(
                        &connection.id,
                        name,
                        tmdb_id,
                        plex.client.find_movie_versions(connection, name, tmdb_id),
                    )
                    .await
                    {
                        Ok(versions) => {
                            items_by_title.insert(
                                title_id,
                                versions
                                    .into_iter()
                                    .map(|version| version.item.rating_key)
                                    .collect(),
                            );
                        }
                        Err(error) => tracing::debug!(
                            title_id,
                            connection_id = %connection.id,
                            %error,
                            "could not find a movie's versions in Plex for a collection"
                        ),
                    }
                }
            }
            let mut desired: BTreeMap<MemberKey, (String, String)> = BTreeMap::new();
            for source in sources {
                for title_id in &source.title_ids {
                    for key in items_by_title.get(title_id.as_str()).into_iter().flatten() {
                        desired.insert(
                            (source.subscription_id.clone(), key.clone()),
                            (title_id.clone(), source.name.clone()),
                        );
                    }
                }
            }
            let result = self
                .apply_collections(plex, connection, &desired, &existing)
                .await;
            counts.added += result.added;
            counts.removed += result.removed;
            counts.unchanged += result.unchanged;
            counts.failed += result.failed;
            // A collection exists only once an item is in it.
            populated.extend(
                desired
                    .keys()
                    .map(|(subscription_id, _)| subscription_id.clone()),
            );
            let mut remembered = push_formats.get(&connection.id).copied().flatten();
            let looks = self
                .apply_collection_looks(
                    plex,
                    connection,
                    sources,
                    &populated,
                    &titles,
                    &mut remembered,
                )
                .await;
            counts.sorted += looks.sorted;
            counts.posters += looks.posters;
            counts.failed += looks.failed;
        }
        if counts.added
            + counts.removed
            + counts.sorted
            + counts.posters
            + counts.failed
            + counts.deferred
            > 0
        {
            tracing::info!(
                added = counts.added,
                removed = counts.removed,
                sorted = counts.sorted,
                posters = counts.posters,
                deferred_for_maintenance = counts.deferred,
                failed = counts.failed,
                "Plex list collections synced"
            );
        }
        counts
    }

    /// The Plex items the catalog scan matched each title to, by connection
    /// and title, read in one statement for the whole list.
    async fn catalog_items(
        &self,
        plex: &PlexPush,
        title_ids: &[String],
    ) -> AppResult<HashMap<(String, String), Vec<String>>> {
        let mut mapped: HashMap<(String, String), Vec<String>> = HashMap::new();
        if title_ids.is_empty() {
            return Ok(mapped);
        }
        let entities = title_ids
            .iter()
            .map(|id| (MediaServerPlaybackEntityKind::Title, id.clone()))
            .collect::<Vec<_>>();
        for item in plex
            .connections
            .list_playback_items_for_entities(&entities)
            .await?
        {
            mapped
                .entry((item.connection_id, item.entity_id))
                .or_default()
                .push(item.provider_item_id);
        }
        Ok(mapped)
    }

    /// The titles of `excluded_facets`, and those whose facet cannot be read,
    /// among those on the mirrored lists or recorded in one of their
    /// collections. Only one bounded read is made while no facet is turned
    /// off and every one can be read.
    async fn frozen_titles(
        &self,
        sources: &[PlexCollectionSource],
        members: &[PlexCollectionMember],
        mirrored: &HashSet<&str>,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<HashSet<String>> {
        let mut frozen = HashSet::new();
        if excluded_facets.is_empty() && !self.repository.has_unreadable_facets().await? {
            return Ok(frozen);
        }
        let title_ids = sources
            .iter()
            .flat_map(|source| source.title_ids.iter())
            .chain(
                members
                    .iter()
                    .filter(|member| mirrored.contains(member.subscription_id.as_str()))
                    .map(|member| &member.title_id),
            )
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        for page in title_ids.chunks(OVERLAY_PASS_PAGE) {
            frozen.extend(
                self.repository
                    .load_inputs_many(page)
                    .await?
                    .into_iter()
                    .filter(|inputs| {
                        inputs.facet_unreadable
                            || inputs
                                .facet
                                .as_ref()
                                .is_some_and(|facet| excluded_facets.contains(facet))
                    })
                    .map(|inputs| inputs.title_id),
            );
        }
        Ok(frozen)
    }

    /// Of titles a server has not matched, those Plex may show as several
    /// versions of a movie, which the catalog scan does not match; only
    /// those are looked up in Plex by title and TMDB id.
    async fn version_candidates(
        &self,
        title_ids: &[String],
    ) -> HashMap<String, PosterOverlayInputs> {
        let mut candidates = HashMap::new();
        for page in title_ids.chunks(OVERLAY_PASS_PAGE) {
            match self.repository.load_inputs_many(page).await {
                Ok(inputs) => candidates.extend(
                    inputs
                        .into_iter()
                        .filter(may_have_plex_versions)
                        .map(|inputs| (inputs.title_id.clone(), inputs)),
                ),
                Err(error) => {
                    tracing::warn!(%error, "could not read titles to look up in Plex");
                }
            }
        }
        candidates
    }

    /// Give each list's collection on `connection` its sort title and, when
    /// switched on, its poster, in every section it exists in. Plex is asked
    /// only when Scryer's side changed since the last push or Plex made the
    /// collection anew; edits made in Plex are not read back, so a poster
    /// changed there stays until the design changes here.
    async fn apply_collection_looks(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        sources: &[PlexCollectionSource],
        populated: &HashSet<String>,
        titles: &[PlexCollectionTitle],
        remembered: &mut Option<PushImageFormat>,
    ) -> LookCounts {
        let mut counts = LookCounts::default();
        let sorted_lists = sources
            .iter()
            .filter(|source| source.sort_title.is_some())
            .map(|source| source.subscription_id.as_str())
            .collect::<HashSet<_>>();
        // Records of lists no longer sorted are dropped, and changed ones
        // saved, in one write once every collection has been visited.
        let mut deleted = Vec::new();
        let mut saved = Vec::new();
        let mut recorded: HashMap<(&str, &str), &PlexCollectionTitle> = HashMap::new();
        for title in titles
            .iter()
            .filter(|title| title.connection_id == connection.id)
        {
            if sorted_lists.contains(title.subscription_id.as_str()) {
                recorded.insert(
                    (title.subscription_id.as_str(), title.section_id.as_str()),
                    title,
                );
            } else {
                deleted.push((
                    title.connection_id.clone(),
                    title.subscription_id.clone(),
                    title.section_id.clone(),
                ));
            }
        }
        for source in sources {
            let Some(sort_title) = source.sort_title.as_deref() else {
                continue;
            };
            if !populated.contains(source.subscription_id.as_str()) {
                continue;
            }
            let collections = match plex.client.find_collections(connection, &source.name).await {
                Ok(collections) => collections,
                Err(error) => {
                    tracing::warn!(
                        connection_id = %connection.id,
                        collection = %source.name,
                        %error,
                        "could not find a Plex collection"
                    );
                    counts.failed += 1;
                    continue;
                }
            };
            for collection in collections {
                let previous = recorded
                    .get(&(
                        source.subscription_id.as_str(),
                        collection.section_id.as_str(),
                    ))
                    .copied();
                let same_collection =
                    previous.is_some_and(|title| title.collection_key == collection.rating_key);
                let mut next = PlexCollectionTitle {
                    connection_id: connection.id.clone(),
                    subscription_id: source.subscription_id.clone(),
                    section_id: collection.section_id.clone(),
                    collection_key: collection.rating_key.clone(),
                    sort_title: previous
                        .filter(|_| same_collection)
                        .map(|title| title.sort_title.clone())
                        .unwrap_or_default(),
                    poster_hash: previous
                        .filter(|_| same_collection)
                        .and_then(|title| title.poster_hash.clone()),
                    poster_thumb: previous
                        .filter(|_| same_collection)
                        .and_then(|title| title.poster_thumb.clone()),
                };
                let before = next.clone();
                if next.sort_title != sort_title {
                    match plex
                        .client
                        .set_collection_sort_title(connection, &collection, sort_title)
                        .await
                    {
                        Ok(()) => {
                            counts.sorted += 1;
                            next.sort_title = sort_title.to_string();
                        }
                        Err(error) => {
                            tracing::warn!(
                                connection_id = %connection.id,
                                collection = %source.name,
                                %error,
                                "could not set a Plex collection's sort title"
                            );
                            counts.failed += 1;
                        }
                    }
                }
                match self
                    .apply_collection_poster(
                        plex,
                        connection,
                        &collection,
                        source,
                        &mut next,
                        remembered,
                    )
                    .await
                {
                    Ok(true) => counts.posters += 1,
                    Ok(false) => {}
                    Err(error) => {
                        tracing::warn!(
                            connection_id = %connection.id,
                            collection = %source.name,
                            %error,
                            "could not update a Plex collection's poster"
                        );
                        counts.failed += 1;
                    }
                }
                if next != before || !same_collection {
                    saved.push(next);
                }
            }
        }
        if let Err(error) = self
            .repository
            .write_plex_collection_titles(&saved, &deleted)
            .await
        {
            tracing::warn!(
                connection_id = %connection.id,
                %error,
                "could not record Plex collection sort titles and posters"
            );
        }
        counts
    }

    /// Upload and lock the source's poster when its design differs from the
    /// one last uploaded to this collection; unlock it when the poster was
    /// switched off. Returns whether Plex was changed.
    async fn apply_collection_poster(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        collection: &PlexCollectionRef,
        source: &PlexCollectionSource,
        next: &mut PlexCollectionTitle,
        remembered: &mut Option<PushImageFormat>,
    ) -> AppResult<bool> {
        let item = PlexPosterItem {
            rating_key: collection.rating_key.clone(),
            item_type: "collection".into(),
            section_id: collection.section_id.clone(),
            thumb: None,
            thumb_locked: false,
        };
        let Some(poster) = source.poster.as_ref() else {
            if next.poster_hash.is_none() {
                return Ok(false);
            }
            // Switched off: Plex keeps whatever it shows, unlocked.
            plex.client
                .set_poster_locked(connection, &item, false)
                .await?;
            next.poster_hash = None;
            next.poster_thumb = None;
            return Ok(true);
        };
        let hash = collection_poster_hash(poster);
        if next.poster_hash.as_deref() == Some(hash.as_str()) {
            return Ok(false);
        }
        // Encoded in the first format of Plex's row the server takes, as
        // title posters are.
        let mut refusal = None;
        let mut thumb = None;
        let mut locked = false;
        for &format in PushServer::Plex.formats_from(*remembered) {
            let image = self
                .engine
                .render_collection_poster(poster.clone(), format)
                .await?;
            match plex
                .client
                .upload_poster(connection, &item, image)
                .await
                .and_then(plex_upload_thumb)
            {
                Ok((shown, shown_locked)) => {
                    self.remember_push_format(&connection.id, remembered, format)
                        .await;
                    refusal = None;
                    thumb = shown;
                    locked = shown_locked;
                    break;
                }
                Err(error) if is_format_refusal(&error) => refusal = Some(error),
                Err(error) => return Err(error),
            }
        }
        if let Some(error) = refusal {
            return Err(error);
        }
        // A poster the read-back shows locked is not locked again.
        if !locked {
            plex.client
                .set_poster_locked(connection, &item, true)
                .await?;
        }
        // The upload read the collection back: its thumb is the one shown.
        next.poster_thumb = thumb;
        next.poster_hash = Some(hash);
        Ok(true)
    }

    /// Change each Plex item on `connection` whose managed collections
    /// differ from `desired`, and record what each item now carries, in one
    /// write for the server.
    async fn apply_collections(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        desired: &BTreeMap<MemberKey, (String, String)>,
        existing: &[PlexCollectionMember],
    ) -> PlexCollectionCounts {
        let mut counts = PlexCollectionCounts::default();
        let existing_by_key = existing
            .iter()
            .map(|member| {
                (
                    (
                        member.subscription_id.clone(),
                        member.provider_item_id.clone(),
                    ),
                    member,
                )
            })
            .collect::<HashMap<_, _>>();
        // What each item should carry, and the rows recorded for it.
        type Wanted<'a> = (&'a MemberKey, &'a (String, String));
        let mut wanted_by_item: BTreeMap<&str, Vec<Wanted<'_>>> = BTreeMap::new();
        for entry in desired {
            wanted_by_item
                .entry(entry.0.1.as_str())
                .or_default()
                .push(entry);
        }
        let mut rows_by_item: BTreeMap<&str, Vec<&PlexCollectionMember>> = BTreeMap::new();
        for member in existing {
            rows_by_item
                .entry(member.provider_item_id.as_str())
                .or_default()
                .push(member);
        }
        let item_keys = wanted_by_item
            .keys()
            .chain(rows_by_item.keys())
            .copied()
            .collect::<BTreeSet<_>>();
        let no_rows = Vec::new();
        let no_wanted = Vec::new();
        let mut writes = MemberWrites::default();

        for item_key in item_keys {
            let wanted = wanted_by_item.get(item_key).unwrap_or(&no_wanted);
            let rows = rows_by_item.get(item_key).unwrap_or(&no_rows);
            let wanted_names = wanted
                .iter()
                .map(|(_, (_, name))| name.clone())
                .collect::<BTreeSet<_>>();
            let in_place = rows
                .iter()
                .filter(|member| member.pushed_at.is_some())
                .map(|member| member.collection_name.clone())
                .collect::<BTreeSet<_>>();
            let to_remove = in_place
                .difference(&wanted_names)
                .cloned()
                .collect::<Vec<_>>();
            let to_add = wanted
                .iter()
                .filter(|((subscription_id, _), (_, name))| {
                    existing_by_key
                        .get(&(subscription_id.clone(), item_key.to_string()))
                        .is_none_or(|member| {
                            member.pushed_at.is_none()
                                || member.last_error.is_some()
                                || &member.collection_name != name
                        })
                })
                .map(|(_, (_, name))| name.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let unwanted_rows = rows.iter().filter(|member| {
                !desired.contains_key(&(
                    member.subscription_id.clone(),
                    member.provider_item_id.clone(),
                ))
            });
            if to_remove.is_empty() && to_add.is_empty() {
                counts.unchanged += wanted.len();
                // Rows of lists no longer mirrored whose name another list
                // still uses: the item keeps the name, the row goes.
                for member in unwanted_rows {
                    writes.forget(member);
                }
                continue;
            }

            let outcome = self
                .change_item(plex, connection, item_key, &to_remove, &to_add)
                .await;
            match outcome {
                Ok(true) => {
                    counts.added += to_add.len();
                    counts.removed += to_remove.len();
                    for ((subscription_id, _), (title_id, name)) in wanted {
                        writes.save(PlexCollectionMember {
                            connection_id: connection.id.clone(),
                            subscription_id: subscription_id.clone(),
                            provider_item_id: item_key.to_string(),
                            title_id: title_id.clone(),
                            collection_name: name.clone(),
                            pushed_at: Some(Utc::now()),
                            last_error: None,
                        });
                    }
                    for member in unwanted_rows {
                        writes.forget(member);
                    }
                }
                // The item is gone from Plex: nothing left to change there.
                Ok(false) => {
                    for member in rows {
                        writes.forget(member);
                    }
                }
                Err(error) => {
                    let message = error.to_string();
                    tracing::warn!(
                        connection_id = %connection.id,
                        item = %item_key,
                        error = %message,
                        "could not update a Plex item's collections"
                    );
                    counts.failed += 1;
                    for ((subscription_id, _), (title_id, name)) in wanted {
                        let previous = existing_by_key
                            .get(&(subscription_id.clone(), item_key.to_string()))
                            .copied();
                        writes.save(PlexCollectionMember {
                            connection_id: connection.id.clone(),
                            subscription_id: subscription_id.clone(),
                            provider_item_id: item_key.to_string(),
                            title_id: title_id.clone(),
                            // Keep the name the item still carries so a
                            // retried rename removes the right one.
                            collection_name: previous
                                .filter(|member| member.pushed_at.is_some())
                                .map_or_else(
                                    || name.clone(),
                                    |member| member.collection_name.clone(),
                                ),
                            pushed_at: previous.and_then(|member| member.pushed_at),
                            last_error: Some(message.clone()),
                        });
                    }
                    for member in unwanted_rows {
                        writes.save(PlexCollectionMember {
                            last_error: Some(message.clone()),
                            ..(*member).clone()
                        });
                    }
                }
            }
        }
        if !writes.is_empty()
            && let Err(error) = self
                .repository
                .write_plex_collection_members(&writes.saved, &writes.deleted)
                .await
        {
            tracing::warn!(
                connection_id = %connection.id,
                %error,
                "could not record Plex collection members"
            );
            counts.failed += 1;
        }
        counts
    }

    /// Remove `to_remove` and add `to_add` on one item. `Ok(false)` when the
    /// item no longer exists in Plex.
    async fn change_item(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        item_key: &str,
        to_remove: &[String],
        to_add: &[String],
    ) -> AppResult<bool> {
        let Some(item): Option<PlexPosterItem> = plex.client.item(connection, item_key).await?
        else {
            return Ok(false);
        };
        if !to_remove.is_empty() {
            plex.client
                .remove_item_collections(connection, &item, to_remove)
                .await?;
        }
        if !to_add.is_empty() {
            plex.client
                .add_item_collections(connection, &item, to_add)
                .await?;
        }
        Ok(true)
    }

    /// Ask the worker to sync list collections now.
    pub fn request_collection_sync(&self) {
        self.collections_wake.notify_one();
    }
}

/// Where each mirrored list sorts: its provider's block and its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CollectionPlace {
    slot: i64,
    position: i64,
}

impl AppUseCase {
    fn require_collections(&self) -> AppResult<&AppPosterOverlayServices> {
        self.poster_overlays().ok_or_else(|| {
            AppError::validation_refused(
                super::reasons::OverlayReason::PlexCollectionsUnavailable,
                "Plex collections are not available",
            )
        })
    }

    async fn collection_subscriptions(&self) -> AppResult<Vec<ListSubscription>> {
        Ok(self
            .services
            .lists
            .subscriptions
            .list(ListSubscriptionQuery::public())
            .await?
            .into_iter()
            .filter(|subscription| subscription.scope == ListScope::Public)
            .collect())
    }

    /// The block and place of every mirrored public list. Providers without
    /// a block are given one and lists without a place go to the end of
    /// their provider's block; positions are kept gap-free. Anything
    /// changed is stored.
    async fn plex_collection_places(
        &self,
        overlays: &AppPosterOverlayServices,
        subscriptions: &[ListSubscription],
    ) -> AppResult<HashMap<String, CollectionPlace>> {
        let repository = &overlays.repository;
        let lists = repository.list_plex_collection_lists().await?;
        let provider_of = subscriptions
            .iter()
            .map(|subscription| {
                (
                    subscription.id.as_str(),
                    subscription.source.provider.as_str(),
                )
            })
            .collect::<HashMap<_, _>>();
        let mut by_provider: BTreeMap<String, Vec<(String, Option<i64>)>> = BTreeMap::new();
        for list in lists.iter().filter(|list| list.enabled) {
            if let Some(provider) = provider_of.get(list.subscription_id.as_str()) {
                by_provider
                    .entry((*provider).to_string())
                    .or_default()
                    .push((list.subscription_id.clone(), list.position));
            }
        }
        let stored_slots = repository
            .list_plex_collection_slots()
            .await?
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        let mut slots = stored_slots.clone();
        let in_use = by_provider.keys().cloned().collect::<BTreeSet<_>>();
        for provider in &in_use {
            match assign_slot(&slots, provider, &in_use) {
                Ok((slot, reclaimed)) => {
                    if let Some(holder) = reclaimed {
                        slots.remove(&holder);
                    }
                    slots.insert(provider.clone(), slot);
                }
                Err(error) => tracing::warn!(provider, %error, "a list provider has no Plex block"),
            }
        }
        if slots != stored_slots {
            let entries = slots.clone().into_iter().collect::<Vec<_>>();
            repository.replace_plex_collection_slots(&entries).await?;
        }
        let mut places = HashMap::new();
        let mut moved_positions = Vec::new();
        for (provider, provider_lists) in &by_provider {
            let Some(slot) = slots.get(provider).copied() else {
                continue;
            };
            let stored = provider_lists
                .iter()
                .cloned()
                .collect::<HashMap<String, Option<i64>>>();
            for (index, subscription_id) in ordered(provider_lists).into_iter().enumerate() {
                let position = i64::try_from(index).unwrap_or(i64::MAX);
                if position >= MAX_LISTS_PER_PROVIDER {
                    tracing::warn!(provider, "too many lists to number in one Plex block");
                    break;
                }
                if stored.get(&subscription_id).copied().flatten() != Some(position) {
                    moved_positions.push((subscription_id.clone(), position));
                }
                places.insert(subscription_id, CollectionPlace { slot, position });
            }
        }
        if !moved_positions.is_empty() {
            repository
                .set_plex_collection_list_positions(&moved_positions)
                .await?;
        }
        Ok(places)
    }

    /// The public lists that are switched on, with the titles still on each.
    async fn plex_collection_sources(&self) -> AppResult<Vec<PlexCollectionSource>> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(Vec::new());
        };
        let subscriptions = self.collection_subscriptions().await?;
        let places = self
            .plex_collection_places(overlays, &subscriptions)
            .await?;
        let enabled = overlays
            .repository
            .list_plex_collection_lists()
            .await?
            .into_iter()
            .filter(|list| list.enabled)
            .map(|list| (list.subscription_id.clone(), list))
            .collect::<HashMap<_, _>>();
        let mirrored = subscriptions
            .iter()
            .filter(|subscription| {
                enabled.contains_key(&subscription.id) && !subscription.name.trim().is_empty()
            })
            .map(|subscription| subscription.id.clone())
            .collect::<Vec<_>>();
        // The titles still on every mirrored list, in one read.
        let members = self
            .services
            .lists
            .memberships
            .list_active_title_ids_by_subscriptions(&mirrored)
            .await?;
        let mut sources = Vec::new();
        for subscription in subscriptions {
            let Some(list) = enabled.get(&subscription.id) else {
                continue;
            };
            let name = subscription.name.trim().to_string();
            if name.is_empty() {
                continue;
            }
            let title_ids = members.get(&subscription.id).cloned().unwrap_or_default();
            sources.push(PlexCollectionSource {
                sort_title: places
                    .get(&subscription.id)
                    .map(|place| sort_title(place.slot, place.position, &name)),
                poster: if list.poster_enabled {
                    let choice = list.poster_logo_source;
                    let custom_logo = if choice == LogoChoice::Custom {
                        overlays
                            .engine
                            .read_collection_logo(&subscription.id)
                            .await?
                    } else {
                        None
                    };
                    Some(poster_request(
                        &subscription.source.provider,
                        &name,
                        list.poster_background.as_deref(),
                        list.poster_text.as_deref(),
                        choice,
                        custom_logo,
                    ))
                } else {
                    None
                },
                subscription_id: subscription.id,
                name,
                title_ids,
            });
        }
        Ok(sources)
    }

    /// Sync every switched-on public list into its Plex collection.
    pub async fn sync_plex_list_collections(&self) -> AppResult<PlexCollectionCounts> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(PlexCollectionCounts::default());
        };
        let sources = self.plex_collection_sources().await?;
        let excluded_facets = self.overlay_excluded_facets().await?;
        Ok(overlays
            .sync_plex_collections(&sources, &excluded_facets)
            .await)
    }

    /// Public lists with their Plex collection setting, order and progress.
    pub async fn plex_collection_lists(
        &self,
        actor: &User,
    ) -> AppResult<Vec<PlexCollectionListStatus>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let Some(overlays) = self.poster_overlays() else {
            return Ok(Vec::new());
        };
        let subscriptions = self.collection_subscriptions().await?;
        let places = self
            .plex_collection_places(overlays, &subscriptions)
            .await?;
        let enabled = overlays
            .repository
            .list_plex_collection_lists()
            .await?
            .into_iter()
            .map(|list| (list.subscription_id.clone(), list))
            .collect::<HashMap<_, _>>();
        let slots = overlays
            .repository
            .list_plex_collection_slots()
            .await?
            .into_iter()
            .collect::<HashMap<_, _>>();
        let subscription_ids = subscriptions
            .iter()
            .map(|subscription| subscription.id.clone())
            .collect::<Vec<_>>();
        let summaries = overlays
            .repository
            .plex_collection_member_summaries(&subscription_ids)
            .await?;
        let title_counts = self
            .services
            .lists
            .memberships
            .count_active_titles_by_subscriptions(&subscription_ids)
            .await?;
        let custom_logos = overlays.engine.collection_logo_ids().await?;
        let mut statuses = Vec::with_capacity(subscriptions.len());
        for subscription in subscriptions {
            let summary = summaries.get(&subscription.id).cloned().unwrap_or_default();
            let place = places.get(&subscription.id).copied();
            let list = enabled.get(&subscription.id);
            let poster_custom_logo = custom_logos.contains(&subscription.id);
            statuses.push(PlexCollectionListStatus {
                poster_logo_source: list
                    .map_or(LogoChoice::Provider, |list| list.poster_logo_source),
                poster_custom_logo,
                enabled: list.is_some_and(|list| list.enabled),
                poster_enabled: list.is_some_and(|list| list.poster_enabled),
                poster_background: list
                    .and_then(|list| list.poster_background.clone())
                    .unwrap_or_else(|| {
                        provider_poster_colour(&subscription.source.provider).to_string()
                    }),
                poster_text: list.and_then(|list| list.poster_text.clone()),
                poster_logo_available: provider_poster_logo(&subscription.source.provider)
                    .is_some(),
                titles: title_counts
                    .get(&subscription.id)
                    .copied()
                    .unwrap_or_default(),
                pushed_items: summary.pushed_items,
                failed_items: summary.failed_items,
                last_error: summary.last_error,
                slot: place
                    .map(|place| place.slot)
                    .or_else(|| slots.get(&subscription.source.provider).copied()),
                position: place.map(|place| place.position),
                sort_title: place
                    .map(|place| sort_title(place.slot, place.position, subscription.name.trim())),
                provider: subscription.source.provider,
                subscription_id: subscription.id,
                name: subscription.name,
            });
        }
        Ok(statuses)
    }

    async fn collection_subscription(&self, subscription_id: &str) -> AppResult<ListSubscription> {
        let subscription = self
            .services
            .lists
            .subscriptions
            .get_by_id(subscription_id)
            .await?
            .ok_or_else(|| AppError::NotFoundReason {
                message: "list".into(),
                reason: super::reasons::OverlayReason::CollectionListNotFound.code(),
            })?;
        if subscription.scope != ListScope::Public {
            return Err(AppError::validation_refused(
                super::reasons::OverlayReason::CollectionListNotPublic,
                "only public lists can be mirrored into Plex",
            ));
        }
        Ok(subscription)
    }

    /// Switch a public list's Plex collection on or off, then sync. A list
    /// switched on goes to the end of its provider's block.
    pub async fn set_plex_collection_list(
        &self,
        actor: &User,
        subscription_id: &str,
        enabled: bool,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        let subscription = self.collection_subscription(subscription_id).await?;
        let repository = &overlays.repository;
        if enabled {
            // Refuse before switching on when the provider cannot get a block.
            let subscriptions = self.collection_subscriptions().await?;
            let provider_of = subscriptions
                .iter()
                .map(|entry| (entry.id.as_str(), entry.source.provider.as_str()))
                .collect::<HashMap<_, _>>();
            let in_use = repository
                .list_plex_collection_lists()
                .await?
                .into_iter()
                .filter(|list| list.enabled)
                .filter_map(|list| {
                    provider_of
                        .get(list.subscription_id.as_str())
                        .map(|provider| (*provider).to_string())
                })
                .chain(std::iter::once(subscription.source.provider.clone()))
                .collect::<BTreeSet<_>>();
            let slots = repository
                .list_plex_collection_slots()
                .await?
                .into_iter()
                .collect::<BTreeMap<_, _>>();
            assign_slot(&slots, &subscription.source.provider, &in_use)
                .map_err(AppError::Validation)?;
        }
        repository
            .set_plex_collection_list(subscription_id, enabled)
            .await?;
        if !enabled {
            repository
                .set_plex_collection_list_position(subscription_id, None)
                .await?;
        }
        let subscriptions = self.collection_subscriptions().await?;
        self.plex_collection_places(overlays, &subscriptions)
            .await?;
        overlays.request_collection_sync();
        Ok(())
    }

    /// Move a mirrored list one place up or down inside its provider's
    /// block, then sync so Plex sorts it there.
    pub async fn move_plex_collection_list(
        &self,
        actor: &User,
        subscription_id: &str,
        up: bool,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        let subscription = self.collection_subscription(subscription_id).await?;
        let subscriptions = self.collection_subscriptions().await?;
        let places = self
            .plex_collection_places(overlays, &subscriptions)
            .await?;
        let Some(place) = places.get(subscription_id).copied() else {
            return Err(AppError::validation_refused(
                super::reasons::OverlayReason::CollectionNotShown,
                "the list is not shown in Plex as a collection",
            ));
        };
        let provider_lists = subscriptions
            .iter()
            .filter(|entry| entry.source.provider == subscription.source.provider)
            .filter_map(|entry| {
                places
                    .get(&entry.id)
                    .filter(|other| other.slot == place.slot)
                    .map(|other| (entry.id.clone(), Some(other.position)))
            })
            .collect::<Vec<_>>();
        let positions = move_list(&ordered(&provider_lists), subscription_id, up)
            .into_iter()
            .enumerate()
            .map(|(index, id)| (id, i64::try_from(index).unwrap_or(0)))
            .collect::<Vec<_>>();
        overlays
            .repository
            .set_plex_collection_list_positions(&positions)
            .await?;
        overlays.request_collection_sync();
        Ok(())
    }

    /// Move a provider's whole block of collections one block up or down,
    /// trading places with the provider there, then sync.
    pub async fn move_plex_collection_provider(
        &self,
        actor: &User,
        provider: &str,
        up: bool,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        let slots = overlays
            .repository
            .list_plex_collection_slots()
            .await?
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        if !slots.contains_key(provider) {
            return Err(AppError::validation_refused(
                super::reasons::OverlayReason::CollectionProviderNotShown,
                "the provider has no lists shown in Plex",
            ));
        }
        let moved = move_provider(&slots, provider, up);
        if moved != slots {
            let entries = moved.into_iter().collect::<Vec<_>>();
            overlays
                .repository
                .replace_plex_collection_slots(&entries)
                .await?;
            overlays.request_collection_sync();
        }
        Ok(())
    }

    /// Check a poster design and resolve it into what is drawn.
    fn checked_poster(
        subscription: &ListSubscription,
        background: Option<&str>,
        text: Option<&str>,
        logo: LogoChoice,
        custom_logo: Option<Vec<u8>>,
    ) -> AppResult<(Option<String>, Option<String>, CollectionPosterRequest)> {
        let background = background
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                parse_poster_colour(value)
                    .map(|_| value.to_ascii_uppercase())
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            super::reasons::OverlayReason::CollectionColourInvalid,
                            format!("\"{value}\" is not a colour; use #rrggbb"),
                        )
                    })
            })
            .transpose()?;
        let text = text
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        if text
            .as_ref()
            .is_some_and(|text| text.chars().count() > MAX_COLLECTION_POSTER_TEXT)
        {
            return Err(AppError::validation_refused(
                super::reasons::OverlayReason::CollectionTextTooLong,
                format!("the label may be at most {MAX_COLLECTION_POSTER_TEXT} characters"),
            ));
        }
        let request = poster_request(
            &subscription.source.provider,
            subscription.name.trim(),
            background.as_deref(),
            text.as_deref(),
            logo,
            custom_logo,
        );
        Ok((background, text, request))
    }

    /// Choose a mirrored list's poster: whether Scryer draws one, its
    /// colour (`None` for the provider's), its label (`None` for the list's
    /// name) and which logo shows. Then sync.
    pub async fn set_plex_collection_poster(
        &self,
        actor: &User,
        subscription_id: &str,
        enabled: bool,
        background: Option<&str>,
        text: Option<&str>,
        logo: LogoChoice,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        let subscription = self
            .mirrored_subscription(overlays, subscription_id)
            .await?;
        let (background, text, _) =
            Self::checked_poster(&subscription, background, text, logo, None)?;
        overlays
            .repository
            .set_plex_collection_poster(
                subscription_id,
                enabled,
                background.as_deref(),
                text.as_deref(),
                logo,
            )
            .await?;
        overlays.request_collection_sync();
        Ok(())
    }

    /// Draw a poster design for the editor without saving or pushing it.
    pub async fn preview_plex_collection_poster(
        &self,
        actor: &User,
        subscription_id: &str,
        background: Option<&str>,
        text: Option<&str>,
        logo: LogoChoice,
    ) -> AppResult<Vec<u8>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        let subscription = self.collection_subscription(subscription_id).await?;
        let custom_logo = if logo == LogoChoice::Custom {
            overlays
                .engine
                .read_collection_logo(subscription_id)
                .await?
        } else {
            None
        };
        let (_, _, request) =
            Self::checked_poster(&subscription, background, text, logo, custom_logo)?;
        // The editor shows a lossy WebP; the format pushed depends on the
        // server.
        overlays
            .engine
            .render_collection_poster(request, PushImageFormat::Webp)
            .await
    }

    /// Store an image (PNG, JPEG or WebP) as a mirrored list's custom
    /// poster logo, replacing any earlier one, then sync.
    pub async fn upload_plex_collection_logo(
        &self,
        actor: &User,
        subscription_id: &str,
        bytes: Vec<u8>,
    ) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let overlays = self.require_collections()?;
        self.mirrored_subscription(overlays, subscription_id)
            .await?;
        overlays
            .engine
            .store_collection_logo(subscription_id, bytes)
            .await?;
        overlays.request_collection_sync();
        Ok(())
    }

    /// A public list that is shown in Plex as a collection.
    async fn mirrored_subscription(
        &self,
        overlays: &AppPosterOverlayServices,
        subscription_id: &str,
    ) -> AppResult<ListSubscription> {
        let subscription = self.collection_subscription(subscription_id).await?;
        let mirrored = overlays
            .repository
            .list_plex_collection_lists()
            .await?
            .iter()
            .any(|list| list.subscription_id == subscription_id && list.enabled);
        if !mirrored {
            return Err(AppError::validation_refused(
                super::reasons::OverlayReason::CollectionNotShown,
                "show the list in Plex as a collection first",
            ));
        }
        Ok(subscription)
    }

    /// Ask for a collection sync now.
    pub async fn request_plex_collection_sync(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        self.require_collections()?.request_collection_sync();
        Ok(())
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use crate::lists::ListMembershipRepository;
    use scryer_domain::ListMembership;

    /// Membership rows held in memory, read only through the trait's
    /// default batched reads.
    struct Rows(Vec<ListMembership>);

    #[async_trait::async_trait]
    impl ListMembershipRepository for Rows {
        async fn upsert_many(&self, _: &[ListMembership]) -> AppResult<u64> {
            unimplemented!("not read in this test")
        }

        async fn list_by_subscription(
            &self,
            subscription_id: &str,
        ) -> AppResult<Vec<ListMembership>> {
            Ok(self
                .0
                .iter()
                .filter(|row| row.subscription_id == subscription_id)
                .cloned()
                .collect())
        }

        async fn list_by_title(&self, _: &str) -> AppResult<Vec<ListMembership>> {
            unimplemented!("not read in this test")
        }

        async fn list_by_titles(&self, _: &[String]) -> AppResult<Vec<ListMembership>> {
            unimplemented!("not read in this test")
        }

        async fn list_by_request(&self, _: &str) -> AppResult<Vec<ListMembership>> {
            unimplemented!("not read in this test")
        }

        async fn mark_left(
            &self,
            _: &str,
            _: chrono::DateTime<Utc>,
            _: chrono::DateTime<Utc>,
        ) -> AppResult<Vec<ListMembership>> {
            unimplemented!("not read in this test")
        }

        async fn set_left_handled(&self, _: &str, _: &[String]) -> AppResult<u64> {
            unimplemented!("not read in this test")
        }
    }

    #[tokio::test]
    async fn members_are_titles_still_on_the_list_once_each() {
        let row = |subscription: &str, title: Option<&str>, left: bool| ListMembership {
            series_movie: None,
            subscription_id: subscription.into(),
            item_key: title.unwrap_or("none").into(),
            rank: None,
            season: None,
            display_title: None,
            year: None,
            external_ids: Vec::new(),
            smg_title_id: None,
            is_adult: None,
            title_id: title.map(str::to_string),
            request_id: None,
            kind: scryer_domain::MediaFacet::Movie,
            state: scryer_domain::ListMembershipState::InLibrary,
            state_reason: None,
            added_by_list: true,
            first_seen_at: Utc::now(),
            last_seen_at: Utc::now(),
            left_at: left.then(Utc::now),
            left_handled: false,
        };
        let rows = Rows(vec![
            row("list", Some("b"), false),
            row("list", Some("a"), false),
            row("list", Some("a"), false),
            row("list", Some("gone"), true),
            row("list", None, false),
            row("other", Some("c"), false),
            // Only departed or untitled rows: the list is absent.
            row("emptied", Some("d"), true),
            row("emptied", None, false),
        ]);
        let ids = ["list", "other", "emptied", "missing"].map(str::to_string);
        assert_eq!(
            rows.list_active_title_ids_by_subscriptions(&ids)
                .await
                .expect("members"),
            HashMap::from([
                ("list".to_string(), vec!["a".to_string(), "b".to_string()]),
                ("other".to_string(), vec!["c".to_string()]),
            ])
        );
    }
}
