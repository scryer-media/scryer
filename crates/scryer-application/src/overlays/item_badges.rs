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
//! anything is uploaded; a failed write means no upload. The rows of a
//! page's captures, with the digest of the image about to be sent for each,
//! are written in one transaction before any upload of that page, so a stop
//! between the uploads and the page's last write leaves a row that knows
//! the badge and the kept original. A failed write means no upload of the
//! page. An image that
//! carries Scryer's marker, or the bytes Scryer last uploaded, is never
//! captured. An item the server shows no image for, cannot take one for, or
//! shows one too large to put back gets no badge and is counted with a
//! reason.
//!
//! A badge whose state key is unchanged needs no work and no remote call.
//! The server's tag is read before every upload: a tag other than the one
//! recorded at upload, with an image that is not Scryer's, means someone
//! changed the image on the server while the date holds. Scryer then drops
//! its own copy and leaves the image alone.
//!
//! An item with no date any more, on a connection still pushed to, gets its
//! original back; a connection whose push switch is turned off gets every
//! original back. The captured original is uploaded whatever the server
//! shows, without reading it first. The row and the captured file go only
//! once that upload and, on Plex, the unlock are confirmed, with the
//! directories the file leaves empty. Deleting a
//! connection removes its whole `item-originals` directory once its images
//! were put back where they could be.
//!
//! Per item, the remote calls are:
//!
//! | Server   | New badge                         | Daily redraw            | Removal                     |
//! |----------|-----------------------------------|-------------------------|-----------------------------|
//! | Plex     | item, image, upload, read, lock   | item, upload, read      | item, upload, read, unlock  |
//! | Jellyfin | tags (batched), image, upload, tags (batched) | tags (batched), upload, tags (batched) | tags (batched), upload |
//! | Silo     | lookup (batched), image, upload   | image, upload           | upload                      |
//!
//! Episodes in a library with episode overlays on are drawn on Scryer's own
//! episode master instead. Such an episode is pushed on every connection
//! whose push switch is on and whose catalog scan mapped it, dated or not,
//! once its overlay is drawn. An episode image goes through at most two
//! lossy encodes, the master and the overlay, so nothing pushed is a third:
//! an undated episode sent as WebP is the stored overlay file as it is, and
//! the plain master put back is the stored master file as it is. A dated
//! episode is drawn from the plain master in one pass, the episode template
//! with its badge fields and then the countdown, and encoded once. A format
//! other than WebP is lossless PNG, decoded from the stored file. Nothing is
//! read from the server or kept before the first upload, and restoring the
//! item uploads the plain master, never what the server showed before. The
//! items of a page are mapped in one read, and the badge fields of its dated
//! episodes are read in one more. A master is kept by housekeeping while an
//! item on a connection with push on still shows an image drawn on it, so
//! the restore always has the master to send.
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
use scryer_domain::{
    MediaServerConnection, MediaServerPlaybackEntityKind, MediaServerPlaybackItem,
    MediaServerProvider,
};

use super::dated::{Countdown, Countdowns};
use super::episode_masters::{EpisodeMasterVariant, EpisodeOverlayCandidate, EpisodeTemplates};
use super::fields::{OverlayCountdown, OverlayFields, pushed_bytes_digest, source_digest};
use super::item_artwork::{
    ItemArtworkKind, ItemArtworkRead, ItemArtworkState, ItemArtworkUpload, SeenImage,
};
use super::plex::PlexPush;
use super::ports::{
    ItemBadgeCountdown, ItemBadgeRenderRequest, ItemBadgeTemplate, PlexPosterItem,
    PosterOverlayInputs,
};
use super::push::{JellyfinPush, is_format_refusal};
use super::push_format::{
    MAX_PUSH_BYTES, PushImageFormat, PushServer, PushShape, image_content_type,
};
use super::reasons;
use super::record_writes::{PushRecord, RecordWrites};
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
    /// `None` for an undated episode pushed for its overlay alone.
    pub countdown: Option<OverlayCountdown>,
    /// Changes exactly when what the badge shows changes.
    pub state_key: String,
    /// The stored episode image the badge is drawn on; `None` draws on the
    /// image the server shows.
    pub master: Option<EpisodeMasterBase>,
}

/// The stored image of an episode master an item is drawn on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeMasterBase {
    pub variant: EpisodeMasterVariant,
    /// BLAKE3 digest of that image.
    pub digest: String,
    /// The episode template and its badge fields, drawn on the plain master
    /// under the countdown of a dated episode, so the pushed image is
    /// encoded once from the master rather than again from the overlay.
    /// `None` where no badge applies or no countdown is drawn.
    pub template: Option<ItemBadgeTemplate>,
}

/// What `with_episode_masters` draws a page's episode items from: the
/// ready masters by episode id, the items mapped to those with an overlay,
/// the episode templates with their versions, and the badge fields of the
/// dated episodes drawn on a master, by episode id.
#[derive(Default)]
struct EpisodeBases {
    masters: HashMap<String, EpisodeOverlayCandidate>,
    items: Vec<MediaServerPlaybackItem>,
    templates: EpisodeTemplates,
    fields: HashMap<String, OverlayFields>,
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
    /// Badges are drawn with their title's countdown, the poster template's
    /// on a portrait image and the episode template's on a landscape one,
    /// so its version joins their state keys: another countdown badges them
    /// again.
    pub(super) fn keyed_by_countdown(mut self, countdowns: &TitleCountdowns) -> Self {
        let keyed = |kind: ItemArtworkKind, title_id: &str, key: &mut String| {
            if let Some(countdown) = countdowns.get(title_id, kind.shape()) {
                key.push('.');
                key.push_str(&countdown.version);
            }
        };
        for target in &mut self.targets {
            keyed(target.kind, &target.title_id, &mut target.state_key);
        }
        for date in &mut self.dated {
            keyed(date.kind, &date.title_id, &mut date.state_key);
        }
        self
    }
}

/// The countdowns each title of a page draws: the one of the poster
/// template its library uses on its season posters, and the landscape one
/// of its library's episode template on its episode title cards.
#[derive(Debug, Default)]
pub(super) struct TitleCountdowns(HashMap<String, (Countdown, Countdown)>);

impl TitleCountdowns {
    pub(super) fn of(
        countdowns: &Countdowns,
        title_ids: &[String],
        inputs: &HashMap<String, PosterOverlayInputs>,
    ) -> Self {
        Self(
            title_ids
                .iter()
                .map(|title_id| {
                    let inputs = inputs.get(title_id.as_str());
                    let portrait = countdowns.for_inputs(inputs).clone();
                    let landscape = countdowns.for_episode_inputs(inputs).clone();
                    (title_id.clone(), (portrait, landscape))
                })
                .collect(),
        )
    }

    fn get(&self, title_id: &str, shape: PushShape) -> Option<&Countdown> {
        self.0
            .get(title_id)
            .map(|(portrait, landscape)| match shape {
                PushShape::Portrait => portrait,
                PushShape::Landscape => landscape,
            })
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

    /// The dated seasons and episodes of `title_ids` alone, from `rows` when
    /// they hold the dates of at least `title_ids`: what Scryer's own
    /// episode images are drawn with, without the server items badges go to.
    async fn item_dates(
        &self,
        title_ids: &[String],
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        now: DateTime<Utc>,
    ) -> AppResult<Vec<ItemBadgeDate>> {
        Ok(self.item_badges_from(title_ids, rows, now).await?.dated)
    }
}

/// What a pass does with season and episode badges.
#[derive(Clone)]
pub enum ItemBadges {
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
#[allow(clippy::large_enum_variant)]
enum Work {
    Badge {
        target: ItemBadgeTarget,
        state: Option<ItemArtworkState>,
    },
    Restore(ItemArtworkState),
}

impl PushRecord for ItemArtworkState {
    type Key = ItemKey;

    fn record_key(&self) -> Self::Key {
        self.key()
    }

    fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    fn set_last_error(&mut self, error: Option<String>) {
        self.last_error = error;
    }
}

/// Record changes of one page, written in one transaction, and the captured
/// files to remove once it commits. A row removed with [`RecordWrites::forget`]
/// keeps its file: the item is gone from the server, so there is nothing to
/// compare the file with.
#[derive(Default)]
struct ItemWrites {
    records: RecordWrites<ItemArtworkState>,
    /// Captured originals whose row is deleted or cleared in the same write,
    /// after a confirmed restore, or once a badge pass saw the server showing
    /// an image someone else put there after a confirmed badge.
    files: Vec<ItemKey>,
}

impl std::ops::Deref for ItemWrites {
    type Target = RecordWrites<ItemArtworkState>;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl std::ops::DerefMut for ItemWrites {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.records
    }
}

impl ItemWrites {
    /// Remove the row and the original this feature captured for it.
    fn release(&mut self, state: &ItemArtworkState) {
        self.records.forget(state);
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
        self.records.save(ItemArtworkState {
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
#[allow(clippy::enum_variant_names)]
enum Restored {
    Restored,
    /// An item drawn on an episode master shows an image someone else put
    /// there; nothing was captured for it.
    Changed,
    /// Nothing of Scryer's was shown: the row and its copy are released.
    Released,
    Gone,
}

/// What a badge is drawn on.
enum Base {
    /// Bytes in hand: the stored episode image, or the image the server
    /// shows.
    Bytes(Vec<u8>),
    /// The original kept on disk.
    Kept,
}

/// An item found and read, before its badge is drawn and uploaded.
enum Prepared {
    Done(Badged),
    Draw {
        item_id: String,
        located: Located,
        base: Base,
        /// The server's image was captured just now.
        captured: bool,
    },
}

/// A badge drawn on the original kept on disk, held until the page's
/// captures are recorded.
struct Held {
    target: ItemBadgeTarget,
    /// The row as it is stored.
    stored: Option<ItemArtworkState>,
    state: ItemArtworkState,
    item_id: String,
    located: Located,
    /// The original was captured by this pass: the row, with the digest of
    /// the image about to be sent, is written before any upload.
    captured: bool,
}

/// One connection's items between the capture of a page's originals and
/// its uploads.
struct Pending<'a> {
    server: ItemServer<'a>,
    /// Badges whose item shows a badge Scryer uploaded or is drawn on an
    /// episode master, which capture nothing, and restores.
    work: Vec<Work>,
    held: Vec<Held>,
}

/// Record what badging one item did.
#[allow(clippy::too_many_arguments)]
fn record_badge(
    server: &ItemServer<'_>,
    connection: &MediaServerConnection,
    target: &ItemBadgeTarget,
    result: AppResult<Badged>,
    state: ItemArtworkState,
    stored: Option<&ItemArtworkState>,
    counts: &mut ItemBadgePassCounts,
    writes: &mut ItemWrites,
    read_back: &mut Vec<ItemArtworkState>,
) {
    match result {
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
            writes.fail_after(state, stored, &error);
        }
    }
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
fn skip(state: &mut ItemArtworkState, target: &ItemBadgeTarget, reason: reasons::OverlayReason) {
    state.state_key = Some(target.state_key.clone());
    state.skip_reason = Some(reason.code().to_string());
    state.pushed_format = None;
    state.pushed_bytes_digest = None;
    state.pushed_tag = None;
    state.pushed_at = None;
    state.last_error = None;
}

/// The server shows the image recorded right after Scryer's confirmed
/// upload, by its tag.
fn shows_pushed_tag(state: &ItemArtworkState, located: &Located) -> bool {
    state.is_badged()
        && located.tag_known
        && state.pushed_tag.is_some()
        && located.tag == state.pushed_tag
}

/// The stored episode image an item is drawn on is missing; the item is
/// tried again on a later pass.
fn episode_master_unavailable() -> AppError {
    AppError::validation_refused(
        reasons::OverlayReason::EpisodeMasterUnavailable,
        "the stored episode image to draw on is missing",
    )
}

/// A badge pass finds the server showing an image that is neither Scryer's
/// nor the captured original after an upload whose outcome is unknown: the
/// copy is kept and the image is left as it is.
pub(super) fn original_uncertain() -> AppError {
    AppError::validation_refused(
        reasons::OverlayReason::OriginalUncertain,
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
        let on_master = target.master.is_some();
        if let Some(state) = state.as_ref() {
            if state.provider_item_id != target.provider_item_id {
                if state.needs_restore() {
                    // The scan matched another item: the old one gets its
                    // image back first, and the new one a badge next pass.
                    work.push(Work::Restore(state.clone()));
                    continue;
                }
            } else if state.changed_on_server {
                counts.changed += 1;
                continue;
            } else if state.master_base != on_master {
                if state.needs_restore() {
                    // Drawn on the other base: the item gets the image that
                    // base restores first, and the new badge next pass.
                    work.push(Work::Restore(state.clone()));
                    continue;
                }
            } else if state.last_error.is_none()
                && state.state_key.as_deref() == Some(target.state_key.as_str())
            {
                match state.skip_reason.as_deref() {
                    Some(code)
                        if reasons::OverlayReason::parse(code)
                            == Some(reasons::OverlayReason::ItemArtworkUnsupported) =>
                    {
                        counts.unsupported += 1
                    }
                    Some(_) => counts.skipped += 1,
                    None => counts.unchanged += 1,
                }
                continue;
            }
        }
        let state = state.filter(|state| {
            state.provider_item_id == target.provider_item_id && state.master_base == on_master
        });
        work.push(Work::Badge { target, state });
    }
    work.extend(by_key.into_values().map(Work::Restore));
    work
}

/// A stored episode image sent to a server as it is, with no decode or
/// encode, held to the size a pushed image may have.
fn stored_push_bytes(stored: &[u8]) -> AppResult<Vec<u8>> {
    if stored.len() > MAX_PUSH_BYTES {
        return Err(AppError::validation_refused(
            reasons::OverlayReason::PushImageTooLarge,
            "the stored episode image is larger than a pushed image may be",
        ));
    }
    Ok(stored.to_vec())
}

/// Draw the episode targets on their stored masters, where `bases.masters`
/// (the page's ready masters in libraries with episode overlays on, by
/// episode id) has one, and add a target for each item in `bases.items` (the
/// items mapped to episodes with an overlay drawn) that no countdown already
/// targets. A dated episode is drawn from its plain master with the episode
/// template and its fields under the countdown, and its key follows the
/// master, the template and the fields; an undated one sends the stored
/// image it is keyed by.
fn with_episode_masters(targets: &mut Vec<ItemBadgeTarget>, bases: EpisodeBases) {
    let EpisodeBases {
        masters,
        items,
        templates,
        fields,
    } = bases;
    let mut targeted = BTreeSet::new();
    for target in targets.iter_mut() {
        if target.kind != ItemArtworkKind::Episode {
            continue;
        }
        let Some(base) = masters.get(&target.entity_id) else {
            continue;
        };
        target.master = Some(if target.countdown.is_some() {
            let master_digest = base.master_digest.clone();
            match templates.for_candidate(base) {
                Some(template) => {
                    let fields = fields
                        .get(&target.entity_id)
                        .cloned()
                        .unwrap_or_default()
                        .for_template(&template.svg);
                    let hash = super::input_hash(&master_digest, &template.version, &fields);
                    target.state_key = format!("{}.{hash}", target.state_key);
                    EpisodeMasterBase {
                        variant: EpisodeMasterVariant::Master,
                        digest: master_digest,
                        template: (!fields.is_empty()).then(|| ItemBadgeTemplate {
                            svg: template.svg.clone(),
                            fields,
                        }),
                    }
                }
                None => {
                    target.state_key = format!("{}.{master_digest}", target.state_key);
                    EpisodeMasterBase {
                        variant: EpisodeMasterVariant::Master,
                        digest: master_digest,
                        template: None,
                    }
                }
            }
        } else {
            let (variant, digest) = base.pushed_variant();
            target.state_key = format!("{}.{digest}", target.state_key);
            EpisodeMasterBase {
                variant,
                digest: digest.to_string(),
                template: None,
            }
        });
        targeted.insert((target.connection_id.clone(), target.entity_id.clone()));
    }
    for item in items {
        if item.entity_kind != MediaServerPlaybackEntityKind::Episode
            || item.provider_item_id.trim().is_empty()
        {
            continue;
        }
        let Some(base) = masters.get(&item.entity_id) else {
            continue;
        };
        let Some(digest) = base.render_output_digest.clone() else {
            continue;
        };
        if !targeted.insert((item.connection_id.clone(), item.entity_id.clone())) {
            continue;
        }
        targets.push(ItemBadgeTarget {
            connection_id: item.connection_id,
            kind: ItemArtworkKind::Episode,
            entity_id: item.entity_id,
            title_id: base.title_id.clone(),
            provider_item_id: Some(item.provider_item_id),
            countdown: None,
            state_key: format!("overlay.{digest}"),
            master: Some(EpisodeMasterBase {
                variant: EpisodeMasterVariant::Overlay,
                digest,
                template: None,
            }),
        });
    }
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
            ItemBadges::Off => None,
            ItemBadges::On(source) => Some(source.clone()),
        };
        // Nothing goes to or comes off a title whose facet cannot be read.
        let title_ids = title_ids
            .iter()
            .filter(|id| {
                !inputs
                    .get(id.as_str())
                    .is_some_and(|inputs| inputs.facet_unreadable)
            })
            .cloned()
            .collect::<Vec<_>>();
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
        // A facet turned off for the instance is badged nothing: its
        // titles are left out of the plan, so their records are restored.
        let excluded = |title_id: &str| {
            inputs
                .get(title_id)
                .and_then(|inputs| inputs.facet.as_ref())
                .is_some_and(|facet| pass.excluded_facets.contains(facet))
        };
        let eligible = title_ids
            .iter()
            // A library with overlays off still shows its countdowns.
            .filter(|id| inputs.contains_key(id.as_str()) && !excluded(id))
            .cloned()
            .collect::<Vec<_>>();
        let states = match self
            .repository
            .list_item_states_for_titles(&title_ids)
            .await
        {
            Ok(states) => states,
            Err(error) => {
                tracing::warn!(%error, "could not read season and episode badges");
                counts.failed += 1;
                return counts;
            }
        };
        let countdowns = TitleCountdowns::of(&pass.countdowns, &eligible, inputs);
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
        .keyed_by_countdown(&countdowns);
        let mut plan = plan;
        match self
            .episode_master_bases(&eligible, &plan.targets, pass)
            .await
        {
            Ok(bases) => with_episode_masters(&mut plan.targets, bases),
            Err(error) => {
                // Without them, items drawn on a master would be restored.
                tracing::warn!(%error, "could not read the episode masters items are drawn on");
                counts.failed += 1;
                return counts;
            }
        }
        if states.is_empty() && plan.targets.is_empty() && plan.dated.is_empty() {
            return counts;
        }
        let mut stored: HashMap<String, Vec<ItemArtworkState>> = HashMap::new();
        for state in states {
            stored
                .entry(state.connection_id.clone())
                .or_default()
                .push(state);
        }
        let mut writes = ItemWrites::default();
        let mut connections = connections;
        let mut pending = Vec::new();
        for (index, target) in connections.iter_mut().enumerate() {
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
            if work.is_empty() {
                continue;
            }
            if let Some(open) = self
                .capture_items(
                    &connection,
                    target.format,
                    Some(&countdowns),
                    work,
                    &mut writes,
                    &mut counts,
                )
                .await
            {
                pending.push((index, open));
            }
        }
        // Every capture of the page is recorded before any of its uploads.
        if self
            .write_captures(&mut pending, &mut writes, &mut counts)
            .await
        {
            for (index, open) in pending {
                let target = &mut connections[index];
                let connection = target.connection.clone();
                counts.merge(
                    self.upload_items(
                        &connection,
                        &mut target.format,
                        Some(&countdowns),
                        open,
                        &mut writes,
                    )
                    .await,
                );
            }
        }
        self.flush_items(writes, &mut counts).await;
        counts
    }

    /// The ready masters of the episodes of `title_ids` in libraries with
    /// episode overlays on, by episode id, the items mapped to those with an
    /// overlay drawn, and the badge fields of the episodes `targets` dates
    /// that have a master: at most three reads, or none where episode
    /// masters are not kept.
    async fn episode_master_bases(
        &self,
        title_ids: &[String],
        targets: &[ItemBadgeTarget],
        pass: &OverlayPass,
    ) -> AppResult<EpisodeBases> {
        let Some(files) = self.episode_masters.as_ref() else {
            return Ok(EpisodeBases::default());
        };
        if title_ids.is_empty() {
            return Ok(EpisodeBases::default());
        }
        let bases = self
            .repository
            .list_episode_overlay_candidates(title_ids, &pass.excluded_facets)
            .await?
            .into_iter()
            .map(|base| (base.episode_id.clone(), base))
            .collect::<HashMap<_, _>>();
        let entities = bases
            .values()
            .filter(|base| base.render_output_digest.is_some())
            .map(|base| {
                (
                    MediaServerPlaybackEntityKind::Episode,
                    base.episode_id.clone(),
                )
            })
            .collect::<Vec<_>>();
        let items = match self.media_servers.as_ref() {
            Some(media_servers) if !entities.is_empty() => {
                media_servers
                    .list_playback_items_for_entities(&entities)
                    .await?
            }
            _ => Vec::new(),
        };
        // The dated episodes are drawn from the master with their library's
        // template and their fields, each read in one statement for the
        // page.
        let dated = targets
            .iter()
            .filter(|target| target.kind == ItemArtworkKind::Episode && target.countdown.is_some())
            .filter_map(|target| bases.get(&target.entity_id))
            .collect::<Vec<_>>();
        let dated_titles = dated
            .iter()
            .map(|base| base.title_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let templates = if dated.is_empty() {
            EpisodeTemplates::default()
        } else {
            EpisodeTemplates::for_candidates(
                self.repository.as_ref(),
                files.as_ref(),
                self.engine.as_ref(),
                dated.iter().copied(),
            )
            .await?
        };
        let fields = if templates.default.is_some() && !dated_titles.is_empty() {
            self.repository
                .load_episode_media_facts_for_titles(&dated_titles)
                .await?
                .into_iter()
                .map(|(episode_id, files)| (episode_id, OverlayFields::aggregate(&files)))
                .collect()
        } else {
            HashMap::new()
        };
        Ok(EpisodeBases {
            masters: bases,
            items,
            templates,
            fields,
        })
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
            countdown: Some(date.countdown),
            state_key: date.state_key.clone(),
            master: None,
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

    /// Badge and restore the items of one connection, one at a time, with
    /// the items' captures recorded before any upload.
    /// `countdowns` holds the countdowns the page's titles draw; work that
    /// only restores has none.
    async fn run_item_work(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        work: Vec<Work>,
        writes: &mut ItemWrites,
    ) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let Some(open) = self
            .capture_items(
                connection,
                *remembered,
                countdowns,
                work,
                writes,
                &mut counts,
            )
            .await
        else {
            return counts;
        };
        let mut pending = vec![(0, open)];
        if self.write_captures(&mut pending, writes, &mut counts).await {
            for (_, open) in pending {
                counts.merge(
                    self.upload_items(connection, remembered, countdowns, open, writes)
                        .await,
                );
            }
        }
        counts
    }

    /// The server a connection's work runs against, or `None` when none
    /// of it can run now: the server is in its maintenance hours, Scryer has
    /// no client for it, or the page's tags could not be read.
    async fn open_items(
        &self,
        connection: &MediaServerConnection,
        work: Vec<Work>,
        writes: &mut ItemWrites,
        counts: &mut ItemBadgePassCounts,
    ) -> Option<(ItemServer<'_>, Vec<Work>)> {
        let server = match connection.provider {
            MediaServerProvider::Plex => {
                let plex = self.plex.as_ref()?;
                // Plex is left alone in its maintenance hours.
                if plex.in_maintenance(connection).await {
                    counts.deferred += work.len();
                    return None;
                }
                ItemServer::Plex(plex)
            }
            MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                let jellyfin = self.jellyfin.as_ref()?;
                if connection.is_silo() {
                    ItemServer::Silo(jellyfin)
                } else {
                    let item_ids = work
                        .iter()
                        .filter_map(|work| match work {
                            Work::Badge { target, .. } => target.provider_item_id.clone(),
                            Work::Restore(state) => state
                                .needs_restore()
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
                                return None;
                            }
                        }
                    };
                    ItemServer::Jellyfin(jellyfin, tags)
                }
            }
        };
        Some((server, work))
    }

    /// Find and read the items of one connection that may capture an
    /// original: badges not drawn on an episode master whose row records
    /// no confirmed upload. A capture is written to disk here; nothing is
    /// uploaded. Items that need no upload are recorded at once, and the
    /// rest are held for [`Self::upload_items`].
    async fn capture_items(
        &self,
        connection: &MediaServerConnection,
        remembered: Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        work: Vec<Work>,
        writes: &mut ItemWrites,
        counts: &mut ItemBadgePassCounts,
    ) -> Option<Pending<'_>> {
        let (server, work) = self.open_items(connection, work, writes, counts).await?;
        let mut rest = Vec::new();
        let mut held = Vec::new();
        // Nothing is uploaded in this phase, so nothing is read back.
        let mut no_read_back = Vec::new();
        for work in work {
            let (target, stored) = match work {
                Work::Badge { target, state }
                    if target.master.is_none()
                        && !state.as_ref().is_some_and(ItemArtworkState::is_badged) =>
                {
                    (target, state)
                }
                work => {
                    rest.push(work);
                    continue;
                }
            };
            let mut state = stored.clone().unwrap_or_else(|| new_state(&target));
            let result = match self
                .prepare_badge(&server, connection, &target, &mut state)
                .await
            {
                Ok(Prepared::Draw {
                    item_id,
                    located,
                    base,
                    captured,
                }) => {
                    let digest = match (&base, captured) {
                        (Base::Bytes(original), true) => self
                            .first_image_digest(
                                connection, remembered, countdowns, &target, original,
                            )
                            .await
                            .map(Some),
                        _ => Ok(None),
                    };
                    match digest {
                        Ok(digest) => {
                            if digest.is_some() {
                                state.pushed_bytes_digest = digest;
                            }
                            // Drawn on the copy kept on disk once the
                            // captures are recorded, so no image is held
                            // in memory across the page.
                            held.push(Held {
                                target,
                                stored,
                                state,
                                item_id,
                                located,
                                captured,
                            });
                            continue;
                        }
                        Err(error) => Err(error),
                    }
                }
                Ok(Prepared::Done(outcome)) => Ok(outcome),
                Err(error) => Err(error),
            };
            record_badge(
                &server,
                connection,
                &target,
                result,
                state,
                stored.as_ref(),
                counts,
                writes,
                &mut no_read_back,
            );
        }
        Some(Pending {
            server,
            work: rest,
            held,
        })
    }

    /// Record every original the page captured, with the digest of the
    /// image about to be sent for it, in one write before any upload.
    /// Returns whether the uploads may go ahead: with nothing captured
    /// nothing is written, and when the write fails nothing of the page is
    /// uploaded.
    async fn write_captures(
        &self,
        pending: &mut [(usize, Pending<'_>)],
        writes: &mut ItemWrites,
        counts: &mut ItemBadgePassCounts,
    ) -> bool {
        let captured = pending
            .iter()
            .flat_map(|(_, open)| open.held.iter())
            .filter(|held| held.captured)
            .map(|held| held.state.clone())
            .collect::<Vec<_>>();
        if captured.is_empty() {
            return true;
        }
        match self.repository.write_item_states(&captured, &[]).await {
            Ok(()) => {
                for held in pending
                    .iter_mut()
                    .flat_map(|(_, open)| open.held.iter_mut())
                    .filter(|held| held.captured)
                {
                    // The upload starts from the row as it was, so a refusal
                    // records what was sent as before; the row written now
                    // is what a failure compares with.
                    let before = held
                        .stored
                        .as_ref()
                        .and_then(|stored| stored.pushed_bytes_digest.clone());
                    held.stored = Some(held.state.clone());
                    held.state.pushed_bytes_digest = before;
                }
                true
            }
            Err(error) => {
                tracing::warn!(%error, "could not record captured season and episode images; nothing of the page is uploaded");
                counts.failed += 1;
                for (_, open) in pending.iter_mut() {
                    for held in std::mem::take(&mut open.held) {
                        if !held.captured {
                            continue;
                        }
                        // Nothing was sent: the row keeps the capture alone.
                        let mut state = held.state;
                        state.pushed_bytes_digest = held
                            .stored
                            .as_ref()
                            .and_then(|stored| stored.pushed_bytes_digest.clone());
                        counts.failed += 1;
                        writes.fail_after(state, held.stored.as_ref(), &error);
                    }
                }
                false
            }
        }
    }

    /// Draw and upload the held badges of one connection, then run its other
    /// badges and its restores, one at a time.
    async fn upload_items(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        pending: Pending<'_>,
        writes: &mut ItemWrites,
    ) -> ItemBadgePassCounts {
        let mut counts = ItemBadgePassCounts::default();
        let Pending { server, work, held } = pending;
        let mut read_back = Vec::new();
        for held in held {
            let Held {
                target,
                stored,
                mut state,
                item_id,
                located,
                ..
            } = held;
            let result = self
                .draw_and_upload(
                    &server,
                    connection,
                    remembered,
                    countdowns,
                    &target,
                    &item_id,
                    &located,
                    Base::Kept,
                    &mut state,
                )
                .await;
            record_badge(
                &server,
                connection,
                &target,
                result,
                state,
                stored.as_ref(),
                &mut counts,
                writes,
                &mut read_back,
            );
        }
        for work in work {
            match work {
                Work::Badge {
                    target,
                    state: stored,
                } => {
                    let mut state = stored.clone().unwrap_or_else(|| new_state(&target));
                    let result = self
                        .badge_item(
                            &server, connection, remembered, countdowns, &target, &mut state,
                        )
                        .await;
                    record_badge(
                        &server,
                        connection,
                        &target,
                        result,
                        state,
                        stored.as_ref(),
                        &mut counts,
                        writes,
                        &mut read_back,
                    );
                }
                Work::Restore(mut state) => {
                    let stored = state.clone();
                    match self
                        .restore_item(&server, connection, remembered, &mut state)
                        .await
                    {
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

    /// Draw the target's badge over the item's original, or over the stored
    /// episode image the target names, and upload it. `state` is updated
    /// with what was captured and uploaded, so a failure still records a
    /// captured original. Only for items that capture nothing: a badge
    /// whose item shows a confirmed upload, or one drawn on an episode
    /// master.
    async fn badge_item(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        target: &ItemBadgeTarget,
        state: &mut ItemArtworkState,
    ) -> AppResult<Badged> {
        match self
            .prepare_badge(server, connection, target, state)
            .await?
        {
            Prepared::Done(outcome) => Ok(outcome),
            Prepared::Draw {
                item_id,
                located,
                base,
                captured,
            } => {
                debug_assert!(!captured, "a capture is recorded before its upload");
                self.draw_and_upload(
                    server, connection, remembered, countdowns, target, &item_id, &located, base,
                    state,
                )
                .await
            }
        }
    }

    /// Find the target's item and settle what its badge is drawn on: the
    /// stored episode image the target names, the original the server
    /// shows, or the copy kept on disk. An original seen for the first time
    /// is written to disk here; a failed write means no upload.
    async fn prepare_badge(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        target: &ItemBadgeTarget,
        state: &mut ItemArtworkState,
    ) -> AppResult<Prepared> {
        let engine = &self.engine;
        let Some(item_id) = target.provider_item_id.clone() else {
            skip(
                state,
                target,
                reasons::OverlayReason::ItemArtworkUnsupported,
            );
            return Ok(Prepared::Done(Badged::Unsupported));
        };
        if target.kind == ItemArtworkKind::Episode && matches!(server, ItemServer::Silo(_)) {
            skip(
                state,
                target,
                reasons::OverlayReason::ItemArtworkUnsupported,
            );
            return Ok(Prepared::Done(Badged::Unsupported));
        }
        // Read before any remote call: a missing image makes none.
        let master_bytes = match &target.master {
            Some(master) => Some(
                self.read_episode_image(&target.title_id, &target.entity_id, master.variant)
                    .await?
                    .ok_or_else(episode_master_unavailable)?,
            ),
            None => None,
        };
        let Some(located) = server.locate(connection, &item_id).await? else {
            return Ok(Prepared::Done(Badged::Gone));
        };
        let mut captured = false;
        let base = if let Some(bytes) = master_bytes {
            if let Some(outcome) = self
                .check_master_item(server, connection, target, &item_id, &located, state)
                .await?
            {
                return Ok(Prepared::Done(outcome));
            }
            state.master_base = true;
            Base::Bytes(bytes)
        } else if shows_pushed_tag(state, &located) {
            // The server shows Scryer's badge: draw on the copy kept.
            Base::Kept
        } else {
            match server
                .read(connection, target.kind, &item_id, &located)
                .await?
            {
                ItemArtworkRead::Found(artwork) => {
                    match state.see(&artwork.bytes, engine.has_marker(&artwork.bytes)) {
                        SeenImage::Ours => Base::Kept,
                        // After a confirmed upload, anything but Scryer's
                        // image was put there by someone else.
                        SeenImage::Original | SeenImage::Other if state.is_badged() => {
                            return Ok(Prepared::Done(Badged::Changed));
                        }
                        // The upload never landed: the server still shows
                        // the copy kept.
                        SeenImage::Original => {
                            state.original_tag = artwork.tag;
                            Base::Bytes(artwork.bytes)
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
                            captured = true;
                            Base::Bytes(artwork.bytes)
                        }
                    }
                }
                ItemArtworkRead::Missing => {
                    skip(state, target, reasons::OverlayReason::ItemArtworkMissing);
                    return Ok(Prepared::Done(Badged::Skipped));
                }
                ItemArtworkRead::Unsupported => {
                    skip(
                        state,
                        target,
                        reasons::OverlayReason::ItemArtworkUnsupported,
                    );
                    return Ok(Prepared::Done(Badged::Unsupported));
                }
                ItemArtworkRead::TooLarge => {
                    skip(state, target, reasons::OverlayReason::ItemArtworkTooLarge);
                    return Ok(Prepared::Done(Badged::Skipped));
                }
            }
        };
        Ok(Prepared::Draw {
            item_id,
            located,
            base,
            captured,
        })
    }

    /// The countdown a target's badge draws, with its template.
    fn badge_countdown(
        &self,
        target: &ItemBadgeTarget,
        countdowns: Option<&TitleCountdowns>,
    ) -> AppResult<Option<ItemBadgeCountdown>> {
        let Some(value) = target.countdown else {
            return Ok(None);
        };
        Ok(Some(ItemBadgeCountdown {
            countdown: value,
            template: countdowns
                .and_then(|countdowns| countdowns.get(&target.title_id, target.kind.shape()))
                .map(|countdown| countdown.svg.clone())
                .ok_or_else(|| {
                    AppError::Repository("a dated badge has no countdown template".into())
                })?,
        }))
    }

    /// The image sent for a target in `format`, drawn on `original`. An
    /// undated episode shows the stored overlay or plain master as it is;
    /// a dated one is drawn from the plain master, template first.
    async fn badge_image(
        &self,
        target: &ItemBadgeTarget,
        original: &[u8],
        countdown: Option<&ItemBadgeCountdown>,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        let verbatim = target.master.is_some() && target.countdown.is_none();
        if verbatim && format == PushImageFormat::Webp {
            return stored_push_bytes(original);
        }
        self.engine
            .render_item_badge(
                ItemBadgeRenderRequest {
                    original: original.to_vec(),
                    countdown: countdown.cloned(),
                    template: target
                        .master
                        .as_ref()
                        .and_then(|master| master.template.clone()),
                    shape: target.kind.shape(),
                    input_hash: Some(target.state_key.clone()),
                },
                format,
            )
            .await
    }

    /// The digest of the image the upload will send first for a target,
    /// recorded with its capture before the upload goes out. The image
    /// itself is drawn again for the upload rather than held across the
    /// page.
    async fn first_image_digest(
        &self,
        connection: &MediaServerConnection,
        remembered: Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        target: &ItemBadgeTarget,
        original: &[u8],
    ) -> AppResult<String> {
        let format = PushServer::of(connection)
            .formats_from(remembered)
            .first()
            .copied()
            .ok_or_else(|| {
                AppError::validation_refused(
                    reasons::OverlayReason::PushFormatUnsupported,
                    "the server takes none of the formats badges are pushed in",
                )
            })?;
        let countdown = self.badge_countdown(target, countdowns)?;
        let image = self
            .badge_image(target, original, countdown.as_ref(), format)
            .await?;
        Ok(pushed_bytes_digest(&image))
    }

    /// Draw the target's badge on `base` and upload it, in the first format
    /// the server takes.
    #[allow(clippy::too_many_arguments)]
    async fn draw_and_upload(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        countdowns: Option<&TitleCountdowns>,
        target: &ItemBadgeTarget,
        item_id: &str,
        located: &Located,
        base: Base,
        state: &mut ItemArtworkState,
    ) -> AppResult<Badged> {
        let engine = &self.engine;
        let original = match base {
            Base::Bytes(bytes) => bytes,
            Base::Kept => match engine
                .read_item_original(&connection.id, target.kind, &target.entity_id)
                .await?
                .filter(|bytes| state.has_original() && !engine.has_marker(bytes))
            {
                Some(bytes) => bytes,
                None => {
                    skip(
                        state,
                        target,
                        reasons::OverlayReason::ItemOriginalUnavailable,
                    );
                    return Ok(Badged::Skipped);
                }
            },
        };
        let countdown = self.badge_countdown(target, countdowns)?;
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(*remembered) {
            let image = self
                .badge_image(target, &original, countdown.as_ref(), format)
                .await?;
            // Recorded before the upload: if its answer is lost, the next
            // read still knows these bytes as Scryer's.
            let previous = state
                .pushed_bytes_digest
                .replace(pushed_bytes_digest(&image));
            match server
                .upload(connection, target.kind, item_id, located, image)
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
                        server.set_locked(connection, located, true).await?;
                    }
                    return Ok(Badged::Uploaded);
                }
                // The server answered that it kept nothing.
                Ok(ItemArtworkUpload::NotFound) => {
                    state.pushed_bytes_digest = previous;
                    return Ok(Badged::Gone);
                }
                Ok(ItemArtworkUpload::Unsupported) => {
                    skip(
                        state,
                        target,
                        reasons::OverlayReason::ItemArtworkUnsupported,
                    );
                    return Ok(Badged::Unsupported);
                }
                Ok(ItemArtworkUpload::TooLarge) => {
                    state.pushed_bytes_digest = previous;
                    return Err(AppError::validation_refused(
                        reasons::OverlayReason::PushImageTooLarge,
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
                reasons::OverlayReason::PushFormatUnsupported,
                "the server takes none of the formats badges are pushed in",
            )
        }))
    }

    /// Put an item's captured original back once a badge was sent, whatever
    /// the server shows. A failed upload or unlock keeps the row and the
    /// captured file.
    async fn restore_item(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        state: &mut ItemArtworkState,
    ) -> AppResult<Restored> {
        if state.master_base {
            return self
                .restore_master(server, connection, remembered, state)
                .await;
        }
        let engine = &self.engine;
        // A row with nothing captured never changed the server's image.
        let (true, Some(item_id)) = (state.has_original(), state.provider_item_id.clone()) else {
            return Ok(Restored::Released);
        };
        // Captured, but no badge ever went out: the digest is recorded before
        // an upload and kept unless the server refused it, so the server
        // still shows its own image. Only the row and the capture go.
        if state.pushed_bytes_digest.is_none() && !state.is_badged() {
            return Ok(Restored::Released);
        }
        let Some(located) = server.locate(connection, &item_id).await? else {
            return Ok(Restored::Gone);
        };
        // The original goes back whatever the server shows now, without
        // reading it first. That also finishes a restore whose unlock
        // failed: the original is sent again and the unlock retried.
        let original = engine
            .read_item_original(&connection.id, state.entity_kind, &state.entity_id)
            .await?
            .filter(|bytes| !engine.has_marker(bytes))
            .ok_or_else(|| {
                AppError::validation_refused(
                    reasons::OverlayReason::ItemOriginalUnavailable,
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
                reasons::OverlayReason::ItemArtworkUnsupported,
                "the server no longer takes an image for the item",
            )),
            ItemArtworkUpload::TooLarge => Err(AppError::validation_refused(
                reasons::OverlayReason::ItemArtworkTooLarge,
                "the server refused the original image as too large",
            )),
        }
    }

    /// The stored bytes of one image of an episode's master, if present.
    async fn read_episode_image(
        &self,
        title_id: &str,
        episode_id: &str,
        variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        match self.episode_masters.as_ref() {
            Some(files) => files.read_master(title_id, episode_id, variant).await,
            None => Ok(None),
        }
    }

    /// Before drawing on an episode master: nothing on the server is read
    /// or kept before the first upload. After a confirmed upload, an image
    /// that is not Scryer's was put there by someone else and is left alone.
    /// `None` lets the upload go ahead.
    async fn check_master_item(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        target: &ItemBadgeTarget,
        item_id: &str,
        located: &Located,
        state: &mut ItemArtworkState,
    ) -> AppResult<Option<Badged>> {
        if !state.is_badged() || shows_pushed_tag(state, located) {
            return Ok(None);
        }
        Ok(
            match server
                .read(connection, target.kind, item_id, located)
                .await?
            {
                ItemArtworkRead::Found(artwork) => {
                    let marked = self.engine.has_marker(&artwork.bytes);
                    (state.see(&artwork.bytes, marked) != SeenImage::Ours)
                        .then_some(Badged::Changed)
                }
                ItemArtworkRead::Unsupported => {
                    skip(
                        state,
                        target,
                        reasons::OverlayReason::ItemArtworkUnsupported,
                    );
                    Some(Badged::Unsupported)
                }
                ItemArtworkRead::Missing | ItemArtworkRead::TooLarge => Some(Badged::Changed),
            },
        )
    }

    /// Put the plain episode master back on an item drawn on it: the stored
    /// file as it is, or decoded once into lossless PNG for a server that
    /// takes no WebP, and in both cases without Scryer's marker. Only an image Scryer
    /// uploaded is replaced; what the server showed before the first upload
    /// is never put back. When the master is gone with its episode or title,
    /// nothing can be put back and the row is released.
    async fn restore_master(
        &self,
        server: &ItemServer<'_>,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        state: &mut ItemArtworkState,
    ) -> AppResult<Restored> {
        // Nothing was sent, so nothing of Scryer's is shown.
        let (true, Some(item_id)) = (
            state.pushed_bytes_digest.is_some(),
            state.provider_item_id.clone(),
        ) else {
            return Ok(Restored::Released);
        };
        let Some(master) = self
            .read_episode_image(
                &state.title_id,
                &state.entity_id,
                EpisodeMasterVariant::Master,
            )
            .await?
        else {
            tracing::warn!(
                connection_id = %connection.id,
                episode_id = %state.entity_id,
                "the episode master is gone, so the episode image Scryer pushed stays on the server"
            );
            return Ok(Restored::Released);
        };
        let Some(located) = server.locate(connection, &item_id).await? else {
            return Ok(Restored::Gone);
        };
        let ours = shows_pushed_tag(state, &located)
            || match server
                .read(connection, state.entity_kind, &item_id, &located)
                .await?
            {
                ItemArtworkRead::Found(artwork) => {
                    let marked = self.engine.has_marker(&artwork.bytes);
                    state.see(&artwork.bytes, marked) == SeenImage::Ours
                }
                _ => false,
            };
        if !ours {
            // A badge replaced by someone, or an upload that never landed.
            return Ok(if state.is_badged() {
                Restored::Changed
            } else {
                Restored::Released
            });
        }
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(*remembered) {
            // The stored master as it is, or decoded once into PNG.
            let image = if format == PushImageFormat::Webp {
                stored_push_bytes(&master)?
            } else {
                self.engine
                    .render_item_badge(
                        ItemBadgeRenderRequest {
                            original: master.clone(),
                            countdown: None,
                            template: None,
                            shape: state.entity_kind.shape(),
                            input_hash: None,
                        },
                        format,
                    )
                    .await?
            };
            match server
                .upload(connection, state.entity_kind, &item_id, &located, image)
                .await
            {
                Ok(ItemArtworkUpload::Stored { .. }) => {
                    self.remember_push_format(&connection.id, remembered, format)
                        .await;
                    server.set_locked(connection, &located, false).await?;
                    return Ok(Restored::Restored);
                }
                Ok(ItemArtworkUpload::NotFound) => return Ok(Restored::Gone),
                Ok(ItemArtworkUpload::Unsupported) => {
                    return Err(AppError::validation_refused(
                        reasons::OverlayReason::ItemArtworkUnsupported,
                        "the server no longer takes an image for the item",
                    ));
                }
                Ok(ItemArtworkUpload::TooLarge) => {
                    return Err(AppError::validation_refused(
                        reasons::OverlayReason::PushImageTooLarge,
                        "the server refused the episode master as too large",
                    ));
                }
                Err(error) if is_format_refusal(&error) => refusal = Some(error),
                Err(error) => return Err(error),
            }
        }
        Err(refusal.unwrap_or_else(|| {
            AppError::validation_refused(
                reasons::OverlayReason::PushFormatUnsupported,
                "the server takes none of the formats images are pushed in",
            )
        }))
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
        // a row this write just removed or cleared: after a restore's upload
        // of the original and unlock were confirmed, or when a badge pass saw
        // the server showing an image put there by someone else after a
        // confirmed badge. Nothing else is removed.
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
    /// and whose date went away, on titles of a facet turned off for the
    /// instance, and on connections whose push switch is off. Dated titles in a library with overlays off keep their badges as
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
            item_badges: pass.item_badges.clone(),
            now: pass.now,
            deletion_dates: None,
            countdowns: pass.countdowns.clone(),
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
            // Titles a pass badges are left to it; a pass leaves out the
            // facets turned off, whose badges come off here.
            let frozen = |inputs: &PosterOverlayInputs| {
                inputs
                    .facet
                    .as_ref()
                    .is_some_and(|facet| pass.excluded_facets.contains(facet))
            };
            let inactive = page
                .into_iter()
                .filter(|id| {
                    !inputs
                        .get(id)
                        .is_some_and(|inputs| inputs.overlay_enabled && !frozen(inputs))
                })
                .collect::<Vec<_>>();
            if !inactive.is_empty() {
                // Held like a pass page, so housekeeping never removes a
                // master between its upload and the record of it.
                let _file_work = self.purge_gate.file_work().await;
                counts.merge(
                    self.item_badge_page(&inactive, &inputs, None, &inactive_pass)
                        .await,
                );
            }
        }
        // Episode overlays of libraries with the poster switch off, which no
        // poster pass reaches, are pushed here. A title already visited
        // above finds its items current and makes no remote call.
        if self.episode_masters.is_some() {
            let mut after: Option<String> = None;
            loop {
                let page = match self
                    .repository
                    .list_episode_overlay_title_ids(library_id, after.as_deref(), OVERLAY_PASS_PAGE)
                    .await
                {
                    Ok(page) => page,
                    Err(error) => {
                        tracing::warn!(%error, "could not list titles with episode overlays");
                        counts.failed += 1;
                        break;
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
                        tracing::warn!(%error, "could not read titles with episode overlays");
                        counts.failed += 1;
                        break;
                    }
                };
                let _file_work = self.purge_gate.file_work().await;
                counts.merge(
                    self.item_badge_page(&page, &inputs, None, &inactive_pass)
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
                    None,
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

#[cfg(all(test, unit_test_group = "6"))]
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
            countdown: Some(OverlayCountdown {
                date: NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(),
                days_left: 3,
            }),
            state_key: key.into(),
            master: None,
        }
    }

    fn episode_target(connection_id: &str, entity_id: &str, key: &str) -> ItemBadgeTarget {
        ItemBadgeTarget {
            connection_id: connection_id.into(),
            kind: ItemArtworkKind::Episode,
            provider_item_id: Some(format!("{connection_id}-{entity_id}")),
            ..target(entity_id, key)
        }
    }

    fn base(episode_id: &str, overlay: Option<&str>) -> (String, EpisodeOverlayCandidate) {
        (
            episode_id.to_string(),
            EpisodeOverlayCandidate {
                episode_id: episode_id.into(),
                title_id: "title-1".into(),
                master_digest: format!("master-{episode_id}"),
                render_input_hash: overlay.map(|_| "inputs".to_string()),
                render_output_digest: overlay.map(str::to_string),
                template_id: None,
            },
        )
    }

    fn playback_item(connection_id: &str, episode_id: &str) -> MediaServerPlaybackItem {
        MediaServerPlaybackItem {
            connection_id: connection_id.into(),
            entity_kind: MediaServerPlaybackEntityKind::Episode,
            entity_id: episode_id.into(),
            provider_item_id: format!("{connection_id}-{episode_id}"),
            last_seen_at: chrono::Utc::now(),
        }
    }

    fn uhd() -> OverlayFields {
        OverlayFields {
            resolution: Some(super::super::OverlayResolution::Uhd2160),
            ..OverlayFields::default()
        }
    }

    #[test]
    fn episode_targets_draw_on_the_stored_master_and_overlays_add_their_items() {
        let masters = HashMap::from([
            base("episode-1", Some("overlay-1")),
            base("episode-2", None),
            base("episode-3", Some("overlay-3")),
            base("episode-4", Some("overlay-4")),
        ]);
        let mut targets = vec![
            episode_target("connection-1", "episode-1", "key-1"),
            episode_target("connection-1", "episode-2", "key-2"),
            episode_target("connection-1", "episode-9", "key-9"),
            target("season-1", "key-s"),
            ItemBadgeTarget {
                countdown: None,
                ..episode_target("connection-1", "episode-4", "undated")
            },
        ];
        let svg = Arc::<str>::from("<svg/>");
        with_episode_masters(
            &mut targets,
            EpisodeBases {
                masters,
                items: vec![
                    // Already targeted by its countdown: not added twice.
                    playback_item("connection-1", "episode-1"),
                    // Overlay drawn, no countdown: added on both connections.
                    playback_item("connection-1", "episode-3"),
                    playback_item("connection-2", "episode-3"),
                    // No overlay drawn: nothing to push.
                    playback_item("connection-2", "episode-2"),
                    // No ready master.
                    playback_item("connection-2", "episode-8"),
                ],
                templates: EpisodeTemplates {
                    default: Some(super::super::episode_masters::EpisodeTemplate {
                        svg: svg.clone(),
                        version: "v1".into(),
                        countdown: super::super::Countdown::new("<svg/>"),
                    }),
                    custom: HashMap::new(),
                },
                fields: HashMap::from([("episode-1".to_string(), uhd())]),
            },
        );
        let shown = targets
            .iter()
            .map(|t| {
                (
                    t.connection_id.as_str(),
                    t.entity_id.as_str(),
                    t.state_key.clone(),
                    t.countdown.is_some(),
                    t.master.clone().map(|m| (m.variant, m.digest, m.template)),
                )
            })
            .collect::<Vec<_>>();
        let master = |episode: &str| {
            Some((
                EpisodeMasterVariant::Master,
                format!("master-{episode}"),
                None,
            ))
        };
        let overlay =
            |digest: &str| Some((EpisodeMasterVariant::Overlay, digest.to_string(), None));
        assert_eq!(
            shown,
            [
                // Dated: drawn from the plain master with its fields under
                // the countdown, keyed by master, template and fields.
                (
                    "connection-1",
                    "episode-1",
                    format!(
                        "key-1.{}",
                        super::super::input_hash("master-episode-1", "v1", &uhd())
                    ),
                    true,
                    Some((
                        EpisodeMasterVariant::Master,
                        "master-episode-1".to_string(),
                        Some(ItemBadgeTemplate {
                            svg: svg.clone(),
                            fields: uhd(),
                        })
                    ))
                ),
                // Dated, no badge applies: the plain master and the countdown.
                (
                    "connection-1",
                    "episode-2",
                    format!(
                        "key-2.{}",
                        super::super::input_hash(
                            "master-episode-2",
                            "v1",
                            &OverlayFields::default()
                        )
                    ),
                    true,
                    master("episode-2")
                ),
                ("connection-1", "episode-9", "key-9".into(), true, None),
                ("connection-1", "season-1", "key-s".into(), true, None),
                // Undated: the stored overlay as it is.
                (
                    "connection-1",
                    "episode-4",
                    "undated.overlay-4".into(),
                    false,
                    overlay("overlay-4")
                ),
                (
                    "connection-1",
                    "episode-3",
                    "overlay.overlay-3".into(),
                    false,
                    overlay("overlay-3")
                ),
                (
                    "connection-2",
                    "episode-3",
                    "overlay.overlay-3".into(),
                    false,
                    overlay("overlay-3")
                ),
            ]
        );
    }

    #[test]
    fn a_dated_key_follows_the_master_the_template_and_the_fields() {
        let key = |master: &str, version: Option<&str>, fields: Option<OverlayFields>| {
            let mut targets = vec![episode_target("connection-1", "episode-1", "key")];
            let mut masters = HashMap::from([base("episode-1", Some("overlay-1"))]);
            masters.get_mut("episode-1").unwrap().master_digest = master.into();
            with_episode_masters(
                &mut targets,
                EpisodeBases {
                    masters,
                    templates: EpisodeTemplates {
                        default: version.map(|v| super::super::episode_masters::EpisodeTemplate {
                            svg: Arc::<str>::from("<svg/>"),
                            version: v.to_string(),
                            countdown: super::super::Countdown::new("<svg/>"),
                        }),
                        custom: HashMap::new(),
                    },
                    fields: fields
                        .map(|f| HashMap::from([("episode-1".to_string(), f)]))
                        .unwrap_or_default(),
                    ..EpisodeBases::default()
                },
            );
            targets.remove(0).state_key
        };
        let current = key("m1", Some("v1"), Some(uhd()));
        assert_ne!(current, key("m2", Some("v1"), Some(uhd())));
        assert_ne!(current, key("m1", Some("v2"), Some(uhd())));
        assert_ne!(current, key("m1", Some("v1"), None));
        assert_eq!(current, key("m1", Some("v1"), Some(uhd())));
        // Without a template no badge is drawn: the master alone keys it.
        assert_eq!(key("m1", None, Some(uhd())), "key.m1");
    }

    #[test]
    fn a_change_of_base_restores_first_and_a_lost_overlay_restores_the_master() {
        let mut counts = ItemBadgePassCounts::default();
        let mut on_master = episode_target("connection-1", "episode-1", "key-1");
        on_master.master = Some(EpisodeMasterBase {
            variant: EpisodeMasterVariant::Overlay,
            digest: "overlay-1".into(),
            template: None,
        });
        let captured = ItemArtworkState {
            entity_kind: ItemArtworkKind::Episode,
            provider_item_id: on_master.provider_item_id.clone(),
            ..badged("episode-1", "key-1")
        };
        let master_pushed = ItemArtworkState {
            entity_kind: ItemArtworkKind::Episode,
            entity_id: "episode-2".into(),
            provider_item_id: Some("connection-1-episode-2".into()),
            original_digest: None,
            master_base: true,
            ..badged("episode-2", "overlay.old")
        };
        let work = plan_work(vec![on_master], vec![captured, master_pushed], &mut counts);
        assert_eq!(shape(&work), ["restore episode-1", "restore episode-2"]);
        let Work::Restore(state) = &work[1] else {
            unreachable!()
        };
        assert!(state.master_base && state.needs_restore());
    }

    #[test]
    fn a_record_with_nothing_on_the_server_takes_the_new_base_at_once() {
        let mut counts = ItemBadgePassCounts::default();
        let mut on_master = episode_target("connection-1", "episode-1", "key-1");
        on_master.master = Some(EpisodeMasterBase {
            variant: EpisodeMasterVariant::Master,
            digest: "master-episode-1".into(),
            template: None,
        });
        let skipped = ItemArtworkState {
            entity_kind: ItemArtworkKind::Episode,
            provider_item_id: on_master.provider_item_id.clone(),
            original_digest: None,
            pushed_bytes_digest: None,
            skip_reason: Some(reasons::OverlayReason::ItemArtworkMissing.code().into()),
            ..badged("episode-1", "key-1")
        };
        let work = plan_work(vec![on_master], vec![skipped], &mut counts);
        assert_eq!(shape(&work), ["badge episode-1 false"]);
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
            skip_reason: Some(reasons::OverlayReason::ItemArtworkUnsupported.code().into()),
            original_digest: None,
            pushed_bytes_digest: None,
            ..badged("season-1", "key-1")
        };
        let missing = ItemArtworkState {
            skip_reason: Some(reasons::OverlayReason::ItemArtworkMissing.code().into()),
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
