//! Countdown badges on season posters and episode title cards.
//!
//! A season's deletion date badges that season's poster, and an episode's
//! date badges that episode's title card, on every media server whose poster
//! push switch is on and whose catalog scan mapped the item. Nothing is
//! inherited from the title. The badge is the countdown alone, drawn over the
//! image the server showed before the first badge.
//!
//! That image is the only copy of the user's artwork, so it is read once and
//! written to disk ([`PosterOverlayEngine::store_item_original`]) before
//! anything is uploaded; a failed write means no upload. An image that
//! carries Scryer's marker, or the bytes Scryer last uploaded, is never
//! captured. An item the server shows no image for, cannot take one for, or
//! shows one too large to put back gets no badge and is counted with a
//! reason.
//!
//! A badge whose state key is unchanged needs no work and no remote call.
//! The server's tag is read before every upload or restore: a tag other than
//! the one recorded at upload, with an image that is not Scryer's, means
//! someone changed the image on the server. Scryer then drops its own copy
//! and leaves the image alone.
//!
//! An item with no date any more, on a connection still pushed to, gets its
//! original back; a connection whose push switch is turned off gets every
//! original back. The row and the captured file go only once the original is
//! shown again, or once the server is seen showing an image that is not
//! Scryer's, with the directories the file leaves empty. Deleting a
//! connection removes its whole `item-originals` directory once its images
//! were put back where they could be.
//!
//! Per item, the remote calls are:
//!
//! | Server   | New badge                         | Daily redraw            | Removal                     |
//! |----------|-----------------------------------|-------------------------|-----------------------------|
//! | Plex     | item, image, upload, read, lock   | item, upload, read      | item, upload, read, unlock  |
//! | Jellyfin | tags (batched), image, upload, tags (batched) | tags (batched), upload, tags (batched) | tags (batched), upload |
//! | Silo     | lookup (batched), image, upload   | image, upload           | image, upload               |
//!
//! Plex's upload reads the item back to confirm it shows the upload, and adds
//! a select of the upload and a second item read only when it does not. The
//! lock is sent only when that read shows the image unlocked, so a daily
//! redraw of an item locked by its first badge makes three calls. A Silo episode makes no
//! call: Silo takes no episode images.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_domain::{MediaServerConnection, MediaServerProvider};

use super::fields::{OverlayCountdown, countdown_version, pushed_bytes_digest, source_digest};
use super::item_artwork::{
    ItemArtworkKind, ItemArtworkRead, ItemArtworkState, ItemArtworkUpload, SeenImage,
};
use super::plex::PlexPush;
use super::ports::{ItemBadgeRenderRequest, PlexPosterItem, PosterOverlayInputs};
use super::push::{JellyfinPush, is_format_refusal};
use super::push_format::{PushImageFormat, PushServer, PushShape, image_content_type};
use super::reasons;
use super::service::{AppPosterOverlayServices, OVERLAY_PASS_PAGE, OverlayPass};
use super::silo::{silo_content_ids, silo_season_content_id};
use crate::{AppError, AppResult};

/// `(connection id, kind, entity id)`, the key of an item record.
type ItemKey = (String, ItemArtworkKind, String);

/// One season or episode item that should show a countdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemBadgeTarget {
    pub connection_id: String,
    pub kind: ItemArtworkKind,
    /// The season's collection id or the episode's id.
    pub entity_id: String,
    pub title_id: String,
    /// The server's item. `None` where the server has no item Scryer can
    /// address, such as a Silo episode.
    pub provider_item_id: Option<String>,
    pub countdown: OverlayCountdown,
    /// Changes exactly when what the badge shows changes.
    pub state_key: String,
}

/// One dated season or episode, whether or not a server has an item for it.
/// Silo is reached by content ids rather than mapped items, so its seasons
/// are found from these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemBadgeDate {
    pub title_id: String,
    pub kind: ItemArtworkKind,
    pub entity_id: String,
    pub season_number: Option<i32>,
    pub countdown: OverlayCountdown,
    pub state_key: String,
}

/// The season and episode badges of a set of titles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemBadgePlan {
    /// Items the catalog scan mapped, on every connection.
    pub targets: Vec<ItemBadgeTarget>,
    /// Every dated season and episode, earliest date per subject.
    pub dated: Vec<ItemBadgeDate>,
}

impl ItemBadgePlan {
    /// Portrait badges are drawn with the countdown template in use, so its
    /// `version` joins their state keys: another template badges them again.
    /// Landscape badges always take the built-in landscape countdown.
    pub(super) fn keyed_by_countdown(mut self, version: &str) -> Self {
        let keyed = |kind: ItemArtworkKind, key: &mut String| {
            if kind.shape() == PushShape::Portrait {
                key.push('.');
                key.push_str(version);
            }
        };
        for target in &mut self.targets {
            keyed(target.kind, &mut target.state_key);
        }
        for date in &mut self.dated {
            keyed(date.kind, &mut date.state_key);
        }
        self
    }
}

/// Where season and episode dates come from.
#[async_trait]
pub trait ItemBadgeSource: Send + Sync {
    async fn item_badges(
        &self,
        title_ids: &[String],
        now: DateTime<Utc>,
    ) -> AppResult<ItemBadgePlan>;

    /// [`Self::item_badges`] from the dates the page already read, when
    /// `rows` holds them for at least `title_ids`; reads them otherwise.
    async fn item_badges_from(
        &self,
        title_ids: &[String],
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        now: DateTime<Utc>,
    ) -> AppResult<ItemBadgePlan> {
        let _ = rows;
        self.item_badges(title_ids, now).await
    }
}

/// What a pass does with season and episode badges.
#[derive(Clone, Default)]
pub enum ItemBadges {
    /// Leave them as they are: the pass reads and changes nothing.
    #[default]
    Skip,
    /// Posters show no dates or lifecycle is off: every badge comes off.
    Off,
    /// Badges follow the dates `source` gives.
    On(Arc<dyn ItemBadgeSource>),
}

/// What season and episode badges did across a pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemBadgePassCounts {
    pub badged: usize,
    pub unchanged: usize,
    pub restored: usize,
    /// Images changed on the server, left alone.
    pub changed: usize,
    /// No image, an image too large to put back, or no captured original.
    pub skipped: usize,
    /// The server takes no image for the item, such as a Silo episode.
    pub unsupported: usize,
    pub failed: usize,
    /// Plex work held back by the server's maintenance hours.
    pub deferred: usize,
}

impl ItemBadgePassCounts {
    pub fn merge(&mut self, other: Self) {
        self.badged += other.badged;
        self.unchanged += other.unchanged;
        self.restored += other.restored;
        self.changed += other.changed;
        self.skipped += other.skipped;
        self.unsupported += other.unsupported;
        self.failed += other.failed;
        self.deferred += other.deferred;
    }

    pub fn is_quiet(&self) -> bool {
        self.badged + self.restored + self.changed + self.failed + self.deferred == 0
    }
}

/// One thing to do to an item.
enum Work {
    Badge {
        target: ItemBadgeTarget,
        state: Option<ItemArtworkState>,
    },
    Restore(ItemArtworkState),
}

/// Record changes of one page, written in one transaction, and the captured
/// files to remove once it commits.
#[derive(Default)]
struct ItemWrites {
    saved: Vec<ItemArtworkState>,
    deleted: Vec<ItemKey>,
    /// Captured originals whose row is deleted in the same write, after a
    /// confirmed restore or once the server was seen showing an image that
    /// is not Scryer's.
    files: Vec<ItemKey>,
}

impl ItemWrites {
    fn save(&mut self, state: ItemArtworkState) {
        self.saved.push(state);
    }

    /// Remove the row and keep its file: the item is gone from the server,
    /// so there is nothing to compare the file with.
    fn forget(&mut self, state: &ItemArtworkState) {
        self.deleted.push(state.key());
    }

    /// Remove the row and the original this feature captured for it.
    fn release(&mut self, state: &ItemArtworkState) {
        self.deleted.push(state.key());
        if state.has_original() {
            self.files.push(state.key());
        }
    }

    /// The image was replaced on the server after a badge: keep a row that
    /// says so, with nothing captured, so the item is left alone.
    fn changed(&mut self, state: &ItemArtworkState) {
        if state.has_original() {
            self.files.push(state.key());
        }
        self.saved.push(ItemArtworkState {
            original_tag: None,
            original_digest: None,
            original_format: None,
            pushed_format: None,
            pushed_bytes_digest: None,
            pushed_tag: None,
            skip_reason: None,
            changed_on_server: true,
            last_error: None,
            captured_at: None,
            pushed_at: None,
            ..state.clone()
        });
    }

    /// A row failed as it is stored. It is written only when it does not
    /// already record this failure, so an item failing the same way each
    /// pass writes once.
    fn fail(&mut self, state: ItemArtworkState, error: &AppError) {
        let message = error.to_string();
        if state.last_error.as_deref() != Some(message.as_str()) {
            self.saved.push(ItemArtworkState {
                last_error: Some(message),
                ..state
            });
        }
    }

    /// A row failed after work on it began: written unless it ends up
    /// exactly as `stored`.
    fn fail_after(
        &mut self,
        mut state: ItemArtworkState,
        stored: Option<&ItemArtworkState>,
        error: &AppError,
    ) {
        state.last_error = Some(error.to_string());
        if stored != Some(&state) {
            self.saved.push(state);
        }
    }

    fn is_empty(&self) -> bool {
        self.saved.is_empty() && self.deleted.is_empty()
    }
}

/// How an item is found on its server before a read or an upload.
struct Located {
    /// The tag the server shows the image under; `None` with `tag_known`
    /// when it shows none.
    tag: Option<String>,
    /// Whether `tag` was read. Silo's tag comes with the image itself.
    tag_known: bool,
    /// The Plex item, which reads and uploads go through.
    plex: Option<PlexPosterItem>,
}

/// The server a connection's items are on.
enum ItemServer<'a> {
    Plex(&'a PlexPush),
    /// Jellyfin or Emby, with the tags read for the page's items.
    Jellyfin(&'a JellyfinPush, HashMap<String, Option<String>>),
    Silo(&'a JellyfinPush),
}

impl ItemServer<'_> {
    /// `None` when the server no longer has the item.
    async fn locate(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
    ) -> AppResult<Option<Located>> {
        match self {
            Self::Plex(plex) => {
                Ok(plex
                    .client
                    .item(connection, item_id)
                    .await?
                    .map(|item| Located {
                        tag: item.thumb.clone(),
                        tag_known: true,
                        plex: Some(item),
                    }))
            }
            Self::Jellyfin(_, tags) => Ok(tags.get(item_id).map(|tag| Located {
                tag: tag.clone(),
                tag_known: true,
                plex: None,
            })),
            Self::Silo(_) => Ok(Some(Located {
                tag: None,
                tag_known: false,
                plex: None,
            })),
        }
    }

    async fn read(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item_id: &str,
        located: &Located,
    ) -> AppResult<ItemArtworkRead> {
        match self {
            Self::Plex(plex) => match located.plex.as_ref() {
                Some(item) => plex.client.read_item_artwork(connection, kind, item).await,
                None => Ok(ItemArtworkRead::Missing),
            },
            Self::Jellyfin(jellyfin, _) => match located.tag.as_deref() {
                Some(tag) => {
                    jellyfin
                        .client
                        .read_primary_artwork(connection, item_id, Some(tag))
                        .await
                }
                None => Ok(ItemArtworkRead::Missing),
            },
            Self::Silo(jellyfin) => {
                jellyfin
                    .client
                    .silo_read_item_artwork(connection, kind, item_id)
                    .await
            }
        }
    }

    async fn upload(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item_id: &str,
        located: &Located,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        match self {
            Self::Plex(plex) => match located.plex.as_ref() {
                Some(item) => {
                    plex.client
                        .upload_item_artwork(connection, kind, item, image)
                        .await
                }
                None => Ok(ItemArtworkUpload::NotFound),
            },
            Self::Jellyfin(jellyfin, _) => {
                jellyfin
                    .client
                    .upload_primary_artwork(connection, item_id, image)
                    .await
            }
            Self::Silo(jellyfin) => {
                jellyfin
                    .client
                    .silo_upload_item_artwork(connection, kind, item_id, image)
                    .await
            }
        }
    }

    /// Lock a badged Plex image so metadata refreshes keep it, or unlock a
    /// restored one. Silo locks its own uploads; Jellyfin and Emby have no
    /// lock.
    async fn set_locked(
        &self,
        connection: &MediaServerConnection,
        located: &Located,
        locked: bool,
    ) -> AppResult<()> {
        if let (Self::Plex(plex), Some(item)) = (self, located.plex.as_ref()) {
            plex.client
                .set_poster_locked(connection, item, locked)
                .await?;
        }
        Ok(())
    }
}

/// What badging one item did.
enum Badged {
    /// Uploaded; Jellyfin and Emby tags are read back afterwards.
    Uploaded,
    Unsupported,
    Skipped,
    Changed,
    Gone,
}

/// What restoring one item did.
enum Restored {
    Restored,
    Changed,
    /// Nothing of Scryer's was shown: the row and its copy are released.
    Released,
    Gone,
}

fn new_state(target: &ItemBadgeTarget) -> ItemArtworkState {
    ItemArtworkState {
        connection_id: target.connection_id.clone(),
        entity_kind: target.kind,
        entity_id: target.entity_id.clone(),
        title_id: target.title_id.clone(),
        provider_item_id: target.provider_item_id.clone(),
        ..ItemArtworkState::default()
    }
}

/// Mark the item as taking no badge for `reason` under the target's key.
fn skip(state: &mut ItemArtworkState, target: &ItemBadgeTarget, reason: &str) {
    state.state_key = Some(target.state_key.clone());
    state.skip_reason = Some(reason.to_string());
    state.pushed_format = None;
    state.pushed_bytes_digest = None;
    state.pushed_tag = None;
    state.pushed_at = None;
    state.last_error = None;
}

/// The server shows an image that is neither Scryer's nor the captured
/// original after an upload whose outcome is unknown: the copy is kept and
/// the image is left as it is.
pub(super) fn original_uncertain() -> AppError {
    AppError::validation_refused(
        reasons::ORIGINAL_UNCERTAIN,
        "the server shows an image Scryer cannot tell from its own unconfirmed upload; the captured original is kept",
    )
}

/// Split the wanted items and the stored records of one connection into the
/// work left, counting the ones that need none.
fn plan_work(
    wanted: Vec<ItemBadgeTarget>,
    stored: Vec<ItemArtworkState>,
    counts: &mut ItemBadgePassCounts,
) -> Vec<Work> {
    let mut by_key = stored
        .into_iter()
        .map(|state| (state.key(), state))
        .collect::<BTreeMap<_, _>>();
    let mut work = Vec::new();
    for target in wanted {
        let key = (
            target.connection_id.clone(),
            target.kind,
            target.entity_id.clone(),
        );
        let state = by_key.remove(&key);
        if let Some(state) = state.as_ref() {
            if state.provider_item_id != target.provider_item_id {
                if state.has_original() {
                    // The scan matched another item: the old one gets its
                    // image back first, and the new one a badge next pass.
                    work.push(Work::Restore(state.clone()));
                    continue;
                }
            } else if state.changed_on_server {
                counts.changed += 1;
                continue;
            } else if state.last_error.is_none()
                && state.state_key.as_deref() == Some(target.state_key.as_str())
            {
                match state.skip_reason.as_deref() {
                    Some(reasons::ITEM_ARTWORK_UNSUPPORTED) => counts.unsupported += 1,
                    Some(_) => counts.skipped += 1,
                    None => counts.unchanged += 1,
                }
                continue;
            }
        }
        let state = state.filter(|state| state.provider_item_id == target.provider_item_id);
        work.push(Work::Badge { target, state });
    }
    work.extend(by_key.into_values().map(Work::Restore));
    work
}

impl AppPosterOverlayServices {
    /// Bring the season and episode badges of one page of titles up to date
    /// on every connection whose push switch is on. `inputs` are the page's
    /// title inputs, and `dates` the page's deletion dates when the title
    /// render already read them. One read of the page's records, at most one
    /// of its dates, and no remote call when every badge is current.
    pub(super) async fn item_badge_page(
        &self,
        title_ids: &[String],
        inputs: &HashMap<String, PosterOverlayInputs>,
        dates: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        pass: &OverlayPass,
    ) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let source = match &pass.item_badges {
            ItemBadges::Skip => return counts,
            ItemBadges::Off => None,
            ItemBadges::On(source) => Some(source.clone()),
        };
        if title_ids.is_empty() {
            return counts;
        }
        let connections = match self.push_targets().await {
            Ok(connections) => connections,
            Err(error) => {
                tracing::warn!(%error, "could not read the connections badges are pushed to");
                counts.failed += 1;
                return counts;
            }
        };
        if connections.is_empty() {
            return counts;
        }
        // A facet turned off for the instance is frozen: its badges stay.
        let excluded = |title_id: &str| {
            inputs
                .get(title_id)
                .and_then(|inputs| inputs.facet.as_deref())
                .is_some_and(|facet| pass.excluded_facets.iter().any(|f| f == facet))
        };
        let eligible = title_ids
            .iter()
            // A library with overlays off still shows its countdowns.
            .filter(|id| inputs.contains_key(id.as_str()) && !excluded(id))
            .cloned()
            .collect::<Vec<_>>();
        let states = match self.repository.list_item_states_for_titles(title_ids).await {
            Ok(states) => states,
            Err(error) => {
                tracing::warn!(%error, "could not read season and episode badges");
                counts.failed += 1;
                return counts;
            }
        };
        let plan = match source {
            Some(source) if !eligible.is_empty() => {
                let now = pass.now.unwrap_or_else(Utc::now);
                match source.item_badges_from(&eligible, dates, now).await {
                    Ok(plan) => plan,
                    Err(error) => {
                        // Without the dates nothing is known to come off.
                        tracing::warn!(%error, "could not read season and episode deletion dates");
                        counts.failed += 1;
                        return counts;
                    }
                }
            }
            _ => ItemBadgePlan::default(),
        }
        .keyed_by_countdown(&countdown_version(&self.engine.countdown_template()));
        if states.is_empty() && plan.targets.is_empty() && plan.dated.is_empty() {
            return counts;
        }
        let mut stored: HashMap<String, Vec<ItemArtworkState>> = HashMap::new();
        for state in states {
            if !excluded(&state.title_id) {
                stored
                    .entry(state.connection_id.clone())
                    .or_default()
                    .push(state);
            }
        }
        let mut writes = ItemWrites::default();
        let mut connections = connections;
        for target in &mut connections {
            let connection = target.connection.clone();
            let records = stored.remove(&connection.id).unwrap_or_default();
            let wanted = if connection.is_silo() {
                self.silo_wanted(&connection, &plan, inputs, &records, &mut counts)
                    .await
            } else {
                plan.targets
                    .iter()
                    .filter(|wanted| wanted.connection_id == connection.id)
                    .cloned()
                    .collect()
            };
            if wanted.is_empty() && records.is_empty() {
                continue;
            }
            let work = plan_work(wanted, records, &mut counts);
            if !work.is_empty() {
                counts.merge(
                    self.run_item_work(&connection, &mut target.format, work, &mut writes)
                        .await,
                );
            }
        }
        self.flush_items(writes, &mut counts).await;
        counts
    }

    /// The Silo items of the plan's dated seasons and episodes. A season is
    /// addressed by its content id, built from the series' ids and looked
    /// up once per page for seasons not badged before; an episode has no
    /// item Silo takes an image for.
    async fn silo_wanted(
        &self,
        connection: &MediaServerConnection,
        plan: &ItemBadgePlan,
        inputs: &HashMap<String, PosterOverlayInputs>,
        records: &[ItemArtworkState],
        counts: &mut ItemBadgePassCounts,
    ) -> Vec<ItemBadgeTarget> {
        let known = records
            .iter()
            .filter_map(|state| {
                Some((
                    (state.entity_kind, state.entity_id.as_str()),
                    state.provider_item_id.as_deref()?,
                ))
            })
            .collect::<HashMap<_, _>>();
        let target = |date: &ItemBadgeDate, item: Option<String>| ItemBadgeTarget {
            connection_id: connection.id.clone(),
            kind: date.kind,
            entity_id: date.entity_id.clone(),
            title_id: date.title_id.clone(),
            provider_item_id: item,
            countdown: date.countdown,
            state_key: date.state_key.clone(),
        };
        let mut wanted = Vec::new();
        let mut lookups = Vec::new();
        for date in &plan.dated {
            match date.kind {
                ItemArtworkKind::Episode => wanted.push(target(date, None)),
                ItemArtworkKind::Season => {
                    if let Some(item) = known.get(&(date.kind, date.entity_id.as_str())) {
                        wanted.push(target(date, Some((*item).to_string())));
                        continue;
                    }
                    let (Some(number), Some(title)) = (
                        date.season_number.and_then(|n| u32::try_from(n).ok()),
                        inputs.get(&date.title_id),
                    ) else {
                        continue;
                    };
                    let candidates = silo_content_ids(title)
                        .iter()
                        .filter_map(|series| silo_season_content_id(series, number))
                        .collect::<Vec<_>>();
                    if !candidates.is_empty() {
                        lookups.push((date, candidates));
                    }
                }
            }
        }
        if lookups.is_empty() {
            return wanted;
        }
        let Some(jellyfin) = self.jellyfin.as_ref() else {
            return wanted;
        };
        let ids = lookups
            .iter()
            .flat_map(|(_, candidates)| candidates.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        // Ids this pass already found absent are not asked about again.
        let ids = super::pass_memo::silo_unknown(&connection.id, ids);
        if ids.is_empty() {
            return wanted;
        }
        match jellyfin.client.silo_existing(connection, &ids).await {
            Ok(existing) => {
                super::pass_memo::silo_answered(&connection.id, &ids, &existing);
                for (date, candidates) in lookups {
                    if let Some(id) = candidates.into_iter().find(|id| existing.contains(id)) {
                        wanted.push(target(date, Some(id)));
                    }
                }
            }
            Err(error) => {
                tracing::warn!(connection_id = %connection.id, %error, "could not look seasons up in Silo");
                counts.failed += 1;
            }
        }
        wanted
    }

    /// Badge and restore the items of one connection, one at a time.
    async fn run_item_work(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        work: Vec<Work>,
        writes: &mut ItemWrites,
    ) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let server = match connection.provider {
            MediaServerProvider::Plex => {
                let Some(plex) = self.plex.as_ref() else {
                    return counts;
                };
                // Plex is left alone in its maintenance hours.
                if plex.in_maintenance(connection).await {
                    counts.deferred += work.len();
                    return counts;
                }
                ItemServer::Plex(plex)
            }
            MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                let Some(jellyfin) = self.jellyfin.as_ref() else {
                    return counts;
                };
                if connection.is_silo() {
                    ItemServer::Silo(jellyfin)
                } else {
                    let item_ids = work
                        .iter()
                        .filter_map(|work| match work {
                            Work::Badge { target, .. } => target.provider_item_id.clone(),
                            Work::Restore(state) => state
                                .has_original()
                                .then(|| state.provider_item_id.clone())
                                .flatten(),
                        })
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>();
                    let tags = if item_ids.is_empty() {
                        HashMap::new()
                    } else {
                        match jellyfin.client.primary_tags(connection, &item_ids).await {
                            Ok(tags) => tags,
                            Err(error) => {
                                tracing::warn!(connection_id = %connection.id, %error, "could not read season and episode images");
                                for work in work {
                                    match work {
                                        Work::Badge { target, state } => match state {
                                            Some(state) => writes.fail(state, &error),
                                            None => {
                                                writes.fail_after(new_state(&target), None, &error)
                                            }
                                        },
                                        Work::Restore(state) => writes.fail(state, &error),
                                    }
                                    counts.failed += 1;
                                }
                                return counts;
                            }
                        }
                    };
                    ItemServer::Jellyfin(jellyfin, tags)
                }
            }
        };
        let mut read_back = Vec::new();
        for work in work {
            match work {
                Work::Badge {
                    target,
                    state: stored,
                } => {
                    let mut state = stored.clone().unwrap_or_else(|| new_state(&target));
                    match self
                        .badge_item(&server, connection, remembered, &target, &mut state)
                        .await
                    {
                        Ok(Badged::Uploaded) => {
                            counts.badged += 1;
                            if matches!(server, ItemServer::Jellyfin(..)) {
                                read_back.push(state);
                            } else {
                                writes.save(state);
                            }
                        }
                        Ok(Badged::Unsupported) => {
                            counts.unsupported += 1;
                            writes.save(state);
                        }
                        Ok(Badged::Skipped) => {
                            counts.skipped += 1;
                            writes.save(state);
                        }
                        Ok(Badged::Changed) => {
                            counts.changed += 1;
                            writes.changed(&state);
                        }
                        Ok(Badged::Gone) => writes.forget(&state),
                        Err(error) => {
                            tracing::warn!(
                                connection_id = %connection.id,
                                kind = target.kind.as_str(),
                                entity_id = %target.entity_id,
                                %error,
                                "could not badge a season or episode image"
                            );
                            counts.failed += 1;
                            writes.fail_after(state, stored.as_ref(), &error);
                        }
                    }
                }
                Work::Restore(mut state) => {
                    let stored = state.clone();
                    match self.restore_item(&server, connection, &mut state).await {
                        Ok(Restored::Restored) => {
                            counts.restored += 1;
                            writes.release(&state);
                        }
                        Ok(Restored::Changed) => {
                            counts.changed += 1;
                            writes.release(&state);
                        }
                        Ok(Restored::Released) => writes.release(&state),
                        Ok(Restored::Gone) => writes.forget(&state),
                        Err(error) => {
                            tracing::warn!(
                                connection_id = %connection.id,
                                kind = state.entity_kind.as_str(),
                                entity_id = %state.entity_id,
                                %error,
                                "could not restore a season or episode image"
                            );
                            counts.failed += 1;
                            writes.fail_after(state, Some(&stored), &error);
                        }
                    }
                }
            }
        }
        if !read_back.is_empty()
            && let ItemServer::Jellyfin(jellyfin, _) = &server
        {
            // The upload's answer carries no tag; read the ones the images got.
            let item_ids = read_back
                .iter()
                .filter_map(|state| state.provider_item_id.clone())
                .collect::<Vec<_>>();
            let tags = jellyfin
                .client
                .primary_tags(connection, &item_ids)
                .await
                .unwrap_or_default();
            for mut state in read_back {
                state.pushed_tag = state
                    .provider_item_id
                    .as_ref()
                    .and_then(|id| tags.get(id).cloned().flatten());
                writes.save(state);
            }
        }
        counts
    }

    /// Draw the target's badge over the item's original and upload it.
    /// `state` is updated with what was captured and uploaded, so a failure
    /// still records a captured original.
    async fn badge_item(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        target: &ItemBadgeTarget,
        state: &mut ItemArtworkState,
    ) -> AppResult<Badged> {
        let engine = &self.engine;
        let Some(item_id) = target.provider_item_id.as_deref() else {
            skip(state, target, reasons::ITEM_ARTWORK_UNSUPPORTED);
            return Ok(Badged::Unsupported);
        };
        if target.kind == ItemArtworkKind::Episode && matches!(server, ItemServer::Silo(_)) {
            skip(state, target, reasons::ITEM_ARTWORK_UNSUPPORTED);
            return Ok(Badged::Unsupported);
        }
        let Some(located) = server.locate(connection, item_id).await? else {
            return Ok(Badged::Gone);
        };
        let shows_our_tag = state.is_badged()
            && located.tag_known
            && state.pushed_tag.is_some()
            && located.tag == state.pushed_tag;
        let original = if shows_our_tag {
            None
        } else {
            match server
                .read(connection, target.kind, item_id, &located)
                .await?
            {
                ItemArtworkRead::Found(artwork) => {
                    match state.see(&artwork.bytes, engine.has_marker(&artwork.bytes)) {
                        SeenImage::Ours => None,
                        // After a confirmed upload, anything but Scryer's
                        // image was put there by someone else.
                        SeenImage::Original | SeenImage::Other if state.is_badged() => {
                            return Ok(Badged::Changed);
                        }
                        // The upload never landed: the server still shows
                        // the copy kept.
                        SeenImage::Original => {
                            state.original_tag = artwork.tag;
                            Some(artwork.bytes)
                        }
                        // Bytes went out with no answer: what the server
                        // shows may be them, so the copy kept is not
                        // replaced.
                        SeenImage::Other if state.sent_unconfirmed() && state.has_original() => {
                            return Err(original_uncertain());
                        }
                        SeenImage::Other => {
                            // Captured before anything is uploaded; a failed
                            // write means no upload.
                            engine
                                .store_item_original(
                                    &connection.id,
                                    target.kind,
                                    &target.entity_id,
                                    artwork.bytes.clone(),
                                )
                                .await?;
                            state.original_tag = artwork.tag;
                            state.original_digest = Some(source_digest(&artwork.bytes));
                            state.original_format =
                                image_content_type(&artwork.bytes).map(str::to_string);
                            state.captured_at = Some(Utc::now());
                            Some(artwork.bytes)
                        }
                    }
                }
                ItemArtworkRead::Missing => {
                    skip(state, target, reasons::ITEM_ARTWORK_MISSING);
                    return Ok(Badged::Skipped);
                }
                ItemArtworkRead::Unsupported => {
                    skip(state, target, reasons::ITEM_ARTWORK_UNSUPPORTED);
                    return Ok(Badged::Unsupported);
                }
                ItemArtworkRead::TooLarge => {
                    skip(state, target, reasons::ITEM_ARTWORK_TOO_LARGE);
                    return Ok(Badged::Skipped);
                }
            }
        };
        let original = match original {
            Some(bytes) => bytes,
            // The server shows Scryer's badge: draw on the copy kept.
            None => match engine
                .read_item_original(&connection.id, target.kind, &target.entity_id)
                .await?
                .filter(|bytes| state.has_original() && !engine.has_marker(bytes))
            {
                Some(bytes) => bytes,
                None => {
                    skip(state, target, reasons::ITEM_ORIGINAL_UNAVAILABLE);
                    return Ok(Badged::Skipped);
                }
            },
        };
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(*remembered) {
            let image = engine
                .render_item_badge(
                    ItemBadgeRenderRequest {
                        original: original.clone(),
                        countdown: target.countdown,
                        shape: target.kind.shape(),
                        input_hash: target.state_key.clone(),
                    },
                    format,
                )
                .await?;
            // Recorded before the upload: if its answer is lost, the next
            // read still knows these bytes as Scryer's.
            let previous = state
                .pushed_bytes_digest
                .replace(pushed_bytes_digest(&image));
            match server
                .upload(connection, target.kind, item_id, &located, image)
                .await
            {
                Ok(ItemArtworkUpload::Stored { tag, locked }) => {
                    self.remember_push_format(&connection.id, remembered, format)
                        .await;
                    // Recorded before the lock, so a failed lock still
                    // leaves a record of what the server shows.
                    state.state_key = Some(target.state_key.clone());
                    state.pushed_format = Some(format);
                    state.pushed_tag = tag;
                    state.pushed_at = Some(Utc::now());
                    state.skip_reason = None;
                    state.changed_on_server = false;
                    state.last_error = None;
                    // The read-back already shows a lock from an earlier
                    // badge: locking again would change nothing.
                    if !locked {
                        server.set_locked(connection, &located, true).await?;
                    }
                    return Ok(Badged::Uploaded);
                }
                // The server answered that it kept nothing.
                Ok(ItemArtworkUpload::NotFound) => {
                    state.pushed_bytes_digest = previous;
                    return Ok(Badged::Gone);
                }
                Ok(ItemArtworkUpload::Unsupported) => {
                    skip(state, target, reasons::ITEM_ARTWORK_UNSUPPORTED);
                    return Ok(Badged::Unsupported);
                }
                Ok(ItemArtworkUpload::TooLarge) => {
                    state.pushed_bytes_digest = previous;
                    return Err(AppError::validation_refused(
                        reasons::PUSH_IMAGE_TOO_LARGE,
                        "the server refused the badged image as too large",
                    ));
                }
                Err(error) if is_format_refusal(&error) => {
                    state.pushed_bytes_digest = previous;
                    refusal = Some(error);
                }
                Err(error) => return Err(error),
            }
        }
        Err(refusal.unwrap_or_else(|| {
            AppError::validation_refused(
                reasons::PUSH_FORMAT_UNSUPPORTED,
                "the server takes none of the formats badges are pushed in",
            )
        }))
    }

    /// Put an item's captured original back. Only an image Scryer uploaded
    /// is replaced; anything else is left as the server shows it.
    async fn restore_item(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        state: &mut ItemArtworkState,
    ) -> AppResult<Restored> {
        let engine = &self.engine;
        // A row with nothing captured never changed the server's image.
        let (true, Some(item_id)) = (state.has_original(), state.provider_item_id.clone()) else {
            return Ok(Restored::Released);
        };
        let Some(located) = server.locate(connection, &item_id).await? else {
            return Ok(Restored::Gone);
        };
        let shows_our_tag = state.is_badged()
            && located.tag_known
            && state.pushed_tag.is_some()
            && located.tag == state.pushed_tag;
        let seen = if shows_our_tag {
            SeenImage::Ours
        } else {
            match server
                .read(connection, state.entity_kind, &item_id, &located)
                .await?
            {
                ItemArtworkRead::Found(artwork) => {
                    state.see(&artwork.bytes, engine.has_marker(&artwork.bytes))
                }
                _ => SeenImage::Other,
            }
        };
        match seen {
            SeenImage::Ours => {}
            // The upload never landed, or the original is already back.
            SeenImage::Original if !state.is_badged() => return Ok(Restored::Released),
            // Bytes went out with no answer and the server shows something
            // else: it may be them, so the row and the copy stay.
            SeenImage::Other if state.sent_unconfirmed() => return Err(original_uncertain()),
            // The server shows an image Scryer did not put there: a badge
            // replaced by someone, or a capture never followed by an upload.
            _ => {
                return Ok(if state.is_badged() {
                    Restored::Changed
                } else {
                    Restored::Released
                });
            }
        }
        let original = engine
            .read_item_original(&connection.id, state.entity_kind, &state.entity_id)
            .await?
            .filter(|bytes| !engine.has_marker(bytes))
            .ok_or_else(|| {
                AppError::validation_refused(
                    reasons::ITEM_ORIGINAL_UNAVAILABLE,
                    "the captured original of the image is missing",
                )
            })?;
        match server
            .upload(connection, state.entity_kind, &item_id, &located, original)
            .await?
        {
            ItemArtworkUpload::Stored { .. } => {
                server.set_locked(connection, &located, false).await?;
                Ok(Restored::Restored)
            }
            ItemArtworkUpload::NotFound => Ok(Restored::Gone),
            ItemArtworkUpload::Unsupported => Err(AppError::validation_refused(
                reasons::ITEM_ARTWORK_UNSUPPORTED,
                "the server no longer takes an image for the item",
            )),
            ItemArtworkUpload::TooLarge => Err(AppError::validation_refused(
                reasons::ITEM_ARTWORK_TOO_LARGE,
                "the server refused the original image as too large",
            )),
        }
    }

    async fn flush_items(&self, writes: ItemWrites, counts: &mut ItemBadgePassCounts) {
        if writes.is_empty() {
            return;
        }
        if let Err(error) = self
            .repository
            .write_item_states(&writes.saved, &writes.deleted)
            .await
        {
            // The rows stay, so the captured files stay with them.
            tracing::warn!(%error, "could not record season and episode badges");
            counts.failed += 1;
            return;
        }
        // Deletion: only item-original files this feature captured, each for
        // a row this write just removed or cleared after its original was
        // confirmed back on the server, or after the server was seen showing
        // an image that is not Scryer's. Nothing else is removed.
        for (connection_id, kind, entity_id) in writes.files {
            if let Err(error) = self
                .engine
                .remove_item_original(&connection_id, kind, &entity_id)
                .await
            {
                tracing::warn!(%connection_id, kind = kind.as_str(), %entity_id, %error, "could not remove a captured season or episode image");
            }
        }
    }

    /// Put season and episode originals back where badges should no longer
    /// be: on titles that are gone, on titles whose library has overlays off
    /// and whose date went away, and on connections whose push switch is
    /// off. Dated titles in a library with overlays off keep their badges as
    /// `pass` gives them. Of `library_id` alone when given; the switched-off
    /// connections are then left to a library-wide pass. A connection Scryer
    /// cannot reach keeps its records for a later pass.
    pub(super) async fn restore_item_badges(
        &self,
        pass: &OverlayPass,
        library_id: Option<&str>,
    ) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let inactive_pass = OverlayPass {
            excluded_facets: pass.excluded_facets.clone(),
            item_badges: match &pass.item_badges {
                ItemBadges::On(source) => ItemBadges::On(source.clone()),
                ItemBadges::Skip | ItemBadges::Off => ItemBadges::Off,
            },
            now: pass.now,
            ..OverlayPass::default()
        };
        let mut after: Option<String> = None;
        loop {
            let page = match self
                .repository
                .list_item_state_title_ids(library_id, after.as_deref(), OVERLAY_PASS_PAGE)
                .await
            {
                Ok(page) => page,
                Err(error) => {
                    tracing::warn!(%error, "could not list season and episode badges");
                    counts.failed += 1;
                    return counts;
                }
            };
            let Some(last) = page.last().cloned() else {
                break;
            };
            after = Some(last);
            let inputs = match self.repository.load_badge_inputs_many(&page).await {
                Ok(inputs) => inputs
                    .into_iter()
                    .map(|inputs| (inputs.title_id.clone(), inputs))
                    .collect::<HashMap<_, _>>(),
                Err(error) => {
                    tracing::warn!(%error, "could not read titles with season and episode badges");
                    counts.failed += 1;
                    return counts;
                }
            };
            // Titles a pass badges are left to it.
            let inactive = page
                .into_iter()
                .filter(|id| !inputs.get(id).is_some_and(|inputs| inputs.overlay_enabled))
                .collect::<Vec<_>>();
            if !inactive.is_empty() {
                counts.merge(
                    self.item_badge_page(&inactive, &inputs, None, &inactive_pass)
                        .await,
                );
            }
        }
        if library_id.is_none() {
            counts.merge(self.restore_switched_off_items().await);
        }
        counts
    }

    /// Originals back on every connection whose push switch is off and
    /// that still has records.
    async fn restore_switched_off_items(&self) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let Some(media_servers) = self.media_servers.as_ref() else {
            return counts;
        };
        let with_records = match self.repository.item_badge_counts().await {
            Ok(rows) => rows
                .into_iter()
                .map(|row| row.connection_id)
                .collect::<BTreeSet<_>>(),
            Err(error) => {
                tracing::warn!(%error, "could not count season and episode badges");
                counts.failed += 1;
                return counts;
            }
        };
        if with_records.is_empty() {
            return counts;
        }
        let switched_on = match self.repository.list_push_connections().await {
            Ok(switches) => switches
                .into_iter()
                .filter(|switch| switch.enabled)
                .map(|switch| switch.connection_id)
                .collect::<BTreeSet<_>>(),
            Err(error) => {
                tracing::warn!(%error, "could not read poster push switches");
                counts.failed += 1;
                return counts;
            }
        };
        let switched_off = with_records
            .difference(&switched_on)
            .cloned()
            .collect::<BTreeSet<_>>();
        if switched_off.is_empty() {
            return counts;
        }
        let connections = match media_servers.list(None).await {
            Ok(connections) => connections,
            Err(error) => {
                tracing::warn!(%error, "could not read connections to restore images on");
                counts.failed += 1;
                return counts;
            }
        };
        for connection in connections {
            if switched_off.contains(&connection.id) && self.can_push_to(&connection) {
                counts.merge(self.restore_connection_items(&connection).await.0);
            }
        }
        counts
    }

    /// Before `connection` is deleted, put back every season and episode
    /// original it shows a badge on, where Scryer can reach it. Returns how
    /// many items could not be restored; their captured originals stay on
    /// disk and their records go with the connection.
    pub(crate) async fn restore_items_before_delete(
        &self,
        connection: &MediaServerConnection,
    ) -> usize {
        let left = if self.can_push_to(connection) {
            let (counts, left) = self.restore_connection_items(connection).await;
            if counts.restored > 0 {
                tracing::info!(
                    connection_id = %connection.id,
                    restored = counts.restored,
                    "restored season and episode images before deleting a media server connection"
                );
            }
            left
        } else {
            match self.repository.item_badge_counts().await {
                Ok(rows) => rows
                    .iter()
                    .filter(|row| row.connection_id == connection.id)
                    .map(|row| {
                        usize::try_from(
                            row.badged + row.unsupported + row.skipped + row.changed + row.failed,
                        )
                        .unwrap_or(0)
                    })
                    .sum(),
                Err(error) => {
                    tracing::warn!(connection_id = %connection.id, %error, "could not count season and episode badges");
                    0
                }
            }
        };
        if left > 0 {
            tracing::warn!(
                connection_id = %connection.id,
                connection = %connection.display_name,
                items = left,
                "season and episode images on a deleted media server connection could not be restored; their captured originals are kept"
            );
        }
        left
    }

    /// Put back every season and episode original on `connection`, page by
    /// page. Returns what was done and how many records are left.
    pub(crate) async fn restore_connection_items(
        &self,
        connection: &MediaServerConnection,
    ) -> (ItemBadgePassCounts, usize) {
        let mut counts = ItemBadgePassCounts::default();
        let mut left = 0;
        let mut remembered = None;
        let mut after: Option<(ItemArtworkKind, String)> = None;
        loop {
            let page = match self
                .repository
                .list_item_states_for_connection(
                    &connection.id,
                    after.as_ref().map(|(kind, id)| (*kind, id.as_str())),
                    OVERLAY_PASS_PAGE,
                )
                .await
            {
                Ok(page) => page,
                Err(error) => {
                    tracing::warn!(connection_id = %connection.id, %error, "could not list season and episode badges");
                    counts.failed += 1;
                    return (counts, left + 1);
                }
            };
            let Some(last) = page.last() else {
                break;
            };
            after = Some((last.entity_kind, last.entity_id.clone()));
            let size = page.len();
            let mut writes = ItemWrites::default();
            let done = self
                .run_item_work(
                    connection,
                    &mut remembered,
                    page.into_iter().map(Work::Restore).collect(),
                    &mut writes,
                )
                .await;
            let written = writes.deleted.len();
            let before = counts.failed;
            self.flush_items(writes, &mut counts).await;
            left += if counts.failed > before {
                size
            } else {
                size - written
            };
            counts.merge(done);
        }
        (counts, left)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn target(entity_id: &str, key: &str) -> ItemBadgeTarget {
        ItemBadgeTarget {
            connection_id: "connection-1".into(),
            kind: ItemArtworkKind::Season,
            entity_id: entity_id.into(),
            title_id: "title-1".into(),
            provider_item_id: Some(format!("item-{entity_id}")),
            countdown: OverlayCountdown {
                date: NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(),
                days_left: 3,
            },
            state_key: key.into(),
        }
    }

    fn badged(entity_id: &str, key: &str) -> ItemArtworkState {
        ItemArtworkState {
            connection_id: "connection-1".into(),
            entity_kind: ItemArtworkKind::Season,
            entity_id: entity_id.into(),
            title_id: "title-1".into(),
            provider_item_id: Some(format!("item-{entity_id}")),
            original_digest: Some("original".into()),
            state_key: Some(key.into()),
            pushed_bytes_digest: Some("pushed".into()),
            pushed_tag: Some("tag".into()),
            ..ItemArtworkState::default()
        }
    }

    fn shape(work: &[Work]) -> Vec<String> {
        work.iter()
            .map(|work| match work {
                Work::Badge { target, state } => {
                    format!("badge {} {}", target.entity_id, state.is_some())
                }
                Work::Restore(state) => format!("restore {}", state.entity_id),
            })
            .collect()
    }

    #[test]
    fn an_unchanged_state_key_needs_no_work() {
        let mut counts = ItemBadgePassCounts::default();
        let work = plan_work(
            vec![target("season-1", "key-1")],
            vec![badged("season-1", "key-1")],
            &mut counts,
        );
        assert!(work.is_empty());
        assert_eq!(counts.unchanged, 1);
    }

    #[test]
    fn a_new_day_redraws_and_a_lost_date_restores() {
        let mut counts = ItemBadgePassCounts::default();
        let work = plan_work(
            vec![target("season-1", "key-2"), target("season-3", "key-1")],
            vec![badged("season-1", "key-1"), badged("season-2", "key-1")],
            &mut counts,
        );
        assert_eq!(
            shape(&work),
            [
                "badge season-1 true",
                "badge season-3 false",
                "restore season-2"
            ]
        );
    }

    #[test]
    fn a_changed_image_and_a_failed_badge_are_handled_by_their_rows() {
        let mut counts = ItemBadgePassCounts::default();
        let changed = ItemArtworkState {
            changed_on_server: true,
            original_digest: None,
            pushed_bytes_digest: None,
            ..badged("season-1", "key-1")
        };
        let failed = ItemArtworkState {
            last_error: Some("refused".into()),
            ..badged("season-2", "key-1")
        };
        let work = plan_work(
            vec![target("season-1", "key-2"), target("season-2", "key-1")],
            vec![changed, failed],
            &mut counts,
        );
        assert_eq!(shape(&work), ["badge season-2 true"]);
        assert_eq!(counts.changed, 1);
    }

    #[test]
    fn a_remapped_item_gets_its_image_back_before_the_new_one_is_badged() {
        let mut counts = ItemBadgePassCounts::default();
        let mut moved = target("season-1", "key-1");
        moved.provider_item_id = Some("item-other".into());
        let work = plan_work(vec![moved], vec![badged("season-1", "key-1")], &mut counts);
        assert_eq!(shape(&work), ["restore season-1"]);
    }

    #[test]
    fn skipped_items_count_by_reason() {
        let mut counts = ItemBadgePassCounts::default();
        let unsupported = ItemArtworkState {
            skip_reason: Some(reasons::ITEM_ARTWORK_UNSUPPORTED.into()),
            original_digest: None,
            pushed_bytes_digest: None,
            ..badged("season-1", "key-1")
        };
        let missing = ItemArtworkState {
            skip_reason: Some(reasons::ITEM_ARTWORK_MISSING.into()),
            original_digest: None,
            pushed_bytes_digest: None,
            ..badged("season-2", "key-1")
        };
        let work = plan_work(
            vec![target("season-1", "key-1"), target("season-2", "key-1")],
            vec![unsupported, missing],
            &mut counts,
        );
        assert!(work.is_empty());
        assert_eq!((counts.unsupported, counts.skipped), (1, 1));
    }
}
