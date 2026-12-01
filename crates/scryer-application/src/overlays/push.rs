//! Pushing rendered overlays to media servers.
//!
//! Each media-server connection has its own push switch. A title in an
//! overlay-enabled library is uploaded as the poster of the item the catalog
//! scan matched it to (`media_server_playback_items`) on every connection
//! whose switch is on:
//!
//! - Plex: the item's poster is uploaded and locked. A movie Plex shows as
//!   several versions, which the catalog scan does not match, gets one
//!   poster per version, each drawn from that version's files.
//! - Jellyfin and Emby: the item's primary image is replaced.
//! - Silo, which Scryer reaches as a Jellyfin connection: Silo's
//!   Jellyfin-compatible API cannot store images, so the poster goes through
//!   Silo's own v2 API, which locks it. Silo's compatible item ids are one-way
//!   hashes, so the title is found by its content ids instead
//!   ([`super::silo_content_ids`]).
//!
//! The copy pushed is composed from the stored original at its own size,
//! fitted within [`PushShape`]'s bounds, and encoded in the first format of
//! the server's row in [`PushServer::formats`] that it takes, carrying the
//! overlay marker. It is made in memory when an upload needs it and never
//! written to disk; a few are held while a chunk of titles is pushed to
//! every connection, so two servers taking the same format share one encode.
//!
//! A poster is uploaded again only when what it shows changed. A pass that
//! finds every push current reads its records and makes no remote call. The
//! server's image tag is read only before an upload or a restore: a tag other
//! than the one recorded at upload means someone changed the poster on the
//! server, and Scryer leaves it alone from then on.
//!
//! No server is asked to delete anything. When a connection's switch is
//! turned off, or a title's library no longer has overlays, the stored
//! original is uploaded back, and on Plex the poster field is unlocked.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use scryer_domain::{MediaServerConnection, MediaServerPlaybackEntityKind, MediaServerProvider};

use super::fields::{
    OverlayMediaFacts, edition_token, input_hash, pushed_bytes_digest, source_digest,
    template_version,
};
use super::item_artwork::PlexPosterUpload;
use super::plex::{PlexPush, is_pushable};
use super::ports::{
    PlexPosterItem, PosterOverlayInputs, PosterOverlayJellyfinClient, PosterOverlayRenderRequest,
    PosterPushState,
};
use super::push_format::{PushImageFormat, PushServer, PushShape};
use super::reasons;
use super::service::{AppPosterOverlayServices, OVERLAY_PASS_PAGE};
use super::silo::silo_content_ids;
use crate::{AppError, AppResult, MediaServerConnectionRepository};

/// How long the connections a pass pushes to are reused.
const PUSH_TARGET_CACHE_TTL: Duration = Duration::from_secs(60);
/// Titles pushed to every connection before the next ones, so the copies
/// made for them can be shared between servers.
const PUSH_CHUNK_TITLES: usize = 8;
/// Encoded copies held in memory at once. A copy is at most
/// [`super::MAX_PUSH_BYTES`], so this bounds the memory they take.
pub(super) const MAX_HELD_COPIES: usize = 16;

/// A connection posters are pushed to, with the format its server last
/// took.
#[derive(Clone, Debug)]
pub(crate) struct PushConnection {
    pub connection: MediaServerConnection,
    pub format: Option<PushImageFormat>,
}

/// Copies encoded for the current chunk of titles, by change key and
/// format, oldest dropped first once [`MAX_HELD_COPIES`] are held.
#[derive(Default)]
struct PushCopies {
    held: VecDeque<((String, PushImageFormat), Arc<Vec<u8>>)>,
}

impl PushCopies {
    fn get(&self, change_key: &str, format: PushImageFormat) -> Option<Arc<Vec<u8>>> {
        self.held
            .iter()
            .find(|((key, held), _)| key == change_key && *held == format)
            .map(|(_, bytes)| bytes.clone())
    }

    fn put(&mut self, change_key: &str, format: PushImageFormat, bytes: Arc<Vec<u8>>) {
        if self.held.len() == MAX_HELD_COPIES {
            self.held.pop_front();
        }
        self.held
            .push_back(((change_key.to_string(), format), bytes));
    }
}

/// Whether an upload failed only because the server does not take the
/// image's format.
pub(super) fn is_format_refusal(error: &AppError) -> bool {
    error.validation_reason() == Some(reasons::PUSH_FORMAT_UNSUPPORTED)
}

/// The `thumb` Plex shows an upload under; an item gone or an image refused
/// as too large is an error.
pub(super) fn plex_upload_thumb(upload: PlexPosterUpload) -> AppResult<Option<String>> {
    match upload {
        PlexPosterUpload::Shown(item) => Ok(item.thumb),
        PlexPosterUpload::NotFound => Err(AppError::Repository(
            "Plex no longer has the item the poster was uploaded to".into(),
        )),
        PlexPosterUpload::TooLarge => Err(AppError::validation_refused(
            reasons::PUSH_IMAGE_TOO_LARGE,
            "Plex refused the poster as too large",
        )),
    }
}

/// Pushes to Jellyfin, Emby and Silo.
#[derive(Clone)]
pub(crate) struct JellyfinPush {
    pub(super) client: Arc<dyn PosterOverlayJellyfinClient>,
}

/// What poster pushes did across a pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PosterPushCounts {
    pub pushed: usize,
    pub unchanged: usize,
    /// Posters changed on the server after a push, left alone.
    pub changed_on_server: usize,
    /// Originals put back.
    pub restored: usize,
    /// Plex changes held back by the server's maintenance hours.
    pub deferred: usize,
    pub failed: usize,
}

impl PosterPushCounts {
    pub fn merge(&mut self, other: Self) {
        self.pushed += other.pushed;
        self.unchanged += other.unchanged;
        self.changed_on_server += other.changed_on_server;
        self.restored += other.restored;
        self.deferred += other.deferred;
        self.failed += other.failed;
    }

    pub fn is_quiet(&self) -> bool {
        self.pushed + self.changed_on_server + self.restored + self.deferred + self.failed == 0
    }
}

/// A title whose overlay is current, as a push reads it.
pub(super) struct PushTitle<'a> {
    pub inputs: &'a PosterOverlayInputs,
    /// The overlay's input hash: a push is current while it matches.
    pub input_hash: &'a str,
    /// The overlay was drawn again in this pass: a movie's versions in Plex
    /// are looked up again.
    pub rerendered: bool,
    /// The template the title's library draws with.
    pub template_svg: &'a str,
}

/// What a pushed copy shows.
enum PosterValues<'a> {
    /// The title's overlay, from all its files.
    Title(&'a PosterOverlayInputs),
    /// One version of a movie, from that version's files.
    Version(BTreeMap<&'static str, String>),
}

/// One server item a title's poster goes to.
struct Target<'a> {
    title_id: String,
    item_id: String,
    /// Identity of the poster, compared with what was last uploaded: the
    /// input hash of what it shows.
    change_key: String,
    template_svg: &'a str,
    values: PosterValues<'a>,
    state: Option<PosterPushState>,
}

/// What an upload sent.
struct Sent {
    format: PushImageFormat,
    bytes_hash: String,
}

/// Where an upload goes.
enum Upload<'a> {
    Plex(&'a PlexPush, &'a PlexPosterItem),
    Jellyfin(&'a JellyfinPush),
    Silo(&'a JellyfinPush),
}

/// Push record changes, written in one transaction per page.
#[derive(Default)]
struct Writes {
    saved: Vec<PosterPushState>,
    deleted: Vec<(String, String, String)>,
}

impl Writes {
    fn delete(&mut self, state: &PosterPushState) {
        self.deleted.push((
            state.connection_id.clone(),
            state.title_id.clone(),
            state.provider_item_id.clone(),
        ));
    }

    fn fail(&mut self, base: PosterPushState, error: &AppError) {
        self.saved.push(PosterPushState {
            last_error: Some(error.to_string()),
            ..base
        });
    }
}

/// The file name in a path, whichever separator it uses.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The edition token of each file; a file without an edition is a version
/// of its own, since Plex splits `Movie {edition-IMAX}` and plain `Movie`.
fn edition_tokens(files: &[OverlayMediaFacts]) -> HashSet<String> {
    files
        .iter()
        .map(|facts| {
            facts
                .edition_name()
                .map(|edition| edition_token(&edition))
                .unwrap_or_default()
        })
        .collect()
}

/// Whether Plex may show the title as several versions: a movie with files
/// in two or more editions, counting "no edition" as one.
pub(super) fn may_have_plex_versions(inputs: &PosterOverlayInputs) -> bool {
    inputs.facet.as_deref() == Some("movie")
        && inputs.title_name.is_some()
        && inputs.tmdb_id.is_some()
        && edition_tokens(&inputs.files).len() >= 2
}

fn state_key(connection_id: &str, title_id: &str) -> (String, String) {
    (connection_id.to_string(), title_id.to_string())
}

impl AppPosterOverlayServices {
    /// Connections whose push switch is on and that can take a poster,
    /// reused for a minute so a pass reads them once.
    pub(super) async fn push_targets(&self) -> AppResult<Vec<PushConnection>> {
        if let Ok(cache) = self.push_targets.lock()
            && let Some((at, targets)) = cache.as_ref()
            && at.elapsed() < PUSH_TARGET_CACHE_TTL
        {
            return Ok(targets.clone());
        }
        let targets = self.read_push_targets().await?;
        if let Ok(mut cache) = self.push_targets.lock() {
            *cache = Some((Instant::now(), targets.clone()));
        }
        Ok(targets)
    }

    async fn read_push_targets(&self) -> AppResult<Vec<PushConnection>> {
        let Some(media_servers) = self.media_servers.as_ref() else {
            return Ok(Vec::new());
        };
        let switched_on = self
            .repository
            .list_push_connections()
            .await?
            .into_iter()
            .filter(|switch| switch.enabled)
            .map(|switch| (switch.connection_id, switch.format))
            .collect::<HashMap<_, _>>();
        if switched_on.is_empty() {
            return Ok(Vec::new());
        }
        Ok(media_servers
            .list(None)
            .await?
            .into_iter()
            .filter(|connection| self.can_push_to(connection))
            .filter_map(|connection| {
                let format = *switched_on.get(&connection.id)?;
                Some(PushConnection { connection, format })
            })
            .collect())
    }

    /// Remember, for this pass and on the connection, the format its server
    /// took. A failure to store it only costs a refused upload next time.
    pub(super) async fn remember_push_format(
        &self,
        connection_id: &str,
        remembered: &mut Option<PushImageFormat>,
        format: PushImageFormat,
    ) {
        if *remembered == Some(format) {
            return;
        }
        *remembered = Some(format);
        if let Ok(mut cache) = self.push_targets.lock()
            && let Some((_, targets)) = cache.as_mut()
        {
            for target in targets.iter_mut() {
                if target.connection.id == connection_id {
                    target.format = Some(format);
                }
            }
        }
        if let Err(error) = self.repository.set_push_format(connection_id, format).await {
            tracing::warn!(connection_id, %error, "could not record a server's poster format");
        }
    }

    /// Whether Scryer has a client for the connection and can reach it with
    /// a stored credential.
    pub(super) fn can_push_to(&self, connection: &MediaServerConnection) -> bool {
        match connection.provider {
            MediaServerProvider::Plex => self.plex.is_some() && is_pushable(connection),
            MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                self.jellyfin.is_some()
                    && connection.enabled
                    && connection
                        .api_key
                        .as_deref()
                        .is_some_and(|key| !key.trim().is_empty())
            }
        }
    }

    /// Bring the posters of `titles` up to date on every connection whose
    /// push switch is on. Failures are recorded on the push records and
    /// never fail the render.
    pub(super) async fn push_page(&self, titles: &[PushTitle<'_>]) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        if titles.is_empty() {
            return counts;
        }
        let targets = match self.push_targets().await {
            Ok(targets) => targets,
            Err(error) => {
                tracing::warn!(%error, "could not read the connections posters are pushed to");
                counts.failed += 1;
                return counts;
            }
        };
        if targets.is_empty() {
            return counts;
        }
        let Some(media_servers) = self.media_servers.clone() else {
            return counts;
        };
        let title_ids = titles
            .iter()
            .map(|title| title.inputs.title_id.clone())
            .collect::<Vec<_>>();
        let (states, mapped) = match self.push_records(media_servers, &title_ids).await {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(%error, "could not read poster push records");
                counts.failed += 1;
                return counts;
            }
        };
        let mut writes = Writes::default();
        let mut targets = targets;
        // Silo titles never pushed before are looked up once per page.
        let mut silo_items = HashMap::new();
        for target in &targets {
            if target.connection.is_silo() {
                let items = self
                    .resolve_silo(&target.connection, titles, &states, &mut counts)
                    .await;
                silo_items.insert(target.connection.id.clone(), items);
            }
        }
        for chunk in titles.chunks(PUSH_CHUNK_TITLES) {
            let mut copies = PushCopies::default();
            for target in &mut targets {
                let connection = &target.connection;
                let remembered = &mut target.format;
                let result = match connection.provider {
                    MediaServerProvider::Plex => {
                        self.push_plex(
                            connection,
                            remembered,
                            chunk,
                            &states,
                            &mapped,
                            &mut copies,
                            &mut writes,
                        )
                        .await
                    }
                    MediaServerProvider::Jellyfin if connection.is_silo() => {
                        let resolved = silo_items.get(&connection.id);
                        self.push_silo(
                            connection,
                            remembered,
                            chunk,
                            &states,
                            resolved,
                            &mut copies,
                            &mut writes,
                        )
                        .await
                    }
                    MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                        self.push_jellyfin(
                            connection,
                            remembered,
                            chunk,
                            &states,
                            &mapped,
                            &mut copies,
                            &mut writes,
                        )
                        .await
                    }
                };
                counts.merge(result);
            }
        }
        self.flush(writes, &mut counts).await;
        counts
    }

    /// Push records of the titles, by connection and title, and the server
    /// items the catalog scan matched them to, the same way.
    async fn push_records(
        &self,
        media_servers: Arc<dyn MediaServerConnectionRepository>,
        title_ids: &[String],
    ) -> AppResult<(
        HashMap<(String, String), Vec<PosterPushState>>,
        HashMap<(String, String), Vec<String>>,
    )> {
        let mut states: HashMap<(String, String), Vec<PosterPushState>> = HashMap::new();
        for state in self
            .repository
            .list_push_states_for_titles(title_ids)
            .await?
        {
            states
                .entry(state_key(&state.connection_id, &state.title_id))
                .or_default()
                .push(state);
        }
        let entities = title_ids
            .iter()
            .map(|id| (MediaServerPlaybackEntityKind::Title, id.clone()))
            .collect::<Vec<_>>();
        let mut mapped: HashMap<(String, String), Vec<String>> = HashMap::new();
        for item in media_servers
            .list_playback_items_for_entities(&entities)
            .await?
        {
            mapped
                .entry(state_key(&item.connection_id, &item.entity_id))
                .or_default()
                .push(item.provider_item_id);
        }
        Ok((states, mapped))
    }

    async fn flush(&self, writes: Writes, counts: &mut PosterPushCounts) {
        if writes.saved.is_empty() && writes.deleted.is_empty() {
            return;
        }
        if let Err(error) = self
            .repository
            .write_push_states(&writes.saved, &writes.deleted)
            .await
        {
            tracing::warn!(%error, "could not record poster pushes");
            counts.failed += 1;
        }
    }

    /// Split the wanted targets into the ones with work left, counting the
    /// current ones and the ones changed on the server.
    fn pending<'a>(targets: Vec<Target<'a>>, counts: &mut PosterPushCounts) -> Vec<Target<'a>> {
        targets
            .into_iter()
            .filter(|target| match target.state.as_ref() {
                Some(state) if state.is_current(&target.change_key) => {
                    counts.unchanged += 1;
                    false
                }
                Some(state) if state.changed_on_server => {
                    counts.changed_on_server += 1;
                    false
                }
                _ => true,
            })
            .collect()
    }

    /// Records of `title_id` on `connection` for items other than `current`.
    fn superseded(
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        connection: &MediaServerConnection,
        title_id: &str,
        current: &HashSet<&str>,
    ) -> Vec<PosterPushState> {
        states
            .get(&state_key(&connection.id, title_id))
            .into_iter()
            .flatten()
            .filter(|state| !current.contains(state.provider_item_id.as_str()))
            .cloned()
            .collect()
    }

    fn record_for(
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        connection: &MediaServerConnection,
        title_id: &str,
        item_id: &str,
    ) -> Option<PosterPushState> {
        states
            .get(&state_key(&connection.id, title_id))?
            .iter()
            .find(|state| state.provider_item_id == item_id)
            .cloned()
    }

    /// The copy a target uploads in `format`, made once per chunk.
    async fn push_copy(
        &self,
        copies: &mut PushCopies,
        target: &Target<'_>,
        format: PushImageFormat,
    ) -> AppResult<Arc<Vec<u8>>> {
        if let Some(bytes) = copies.get(&target.change_key, format) {
            return Ok(bytes);
        }
        let original = self
            .engine
            .read_original(&target.title_id)
            .await?
            .filter(|bytes| !self.engine.has_marker(bytes))
            .ok_or_else(|| AppError::Repository("the stored original poster is missing".into()))?;
        let values = match &target.values {
            PosterValues::Title(inputs) => inputs.fields().template_values(),
            PosterValues::Version(values) => values.clone(),
        };
        let bytes = Arc::new(
            self.engine
                .render_push(
                    PosterOverlayRenderRequest {
                        original,
                        template_svg: target.template_svg.to_string(),
                        values,
                        input_hash: target.change_key.clone(),
                    },
                    PushShape::Portrait,
                    format,
                )
                .await?,
        );
        copies.put(&target.change_key, format, bytes.clone());
        Ok(bytes)
    }

    /// Upload the target's copy in the first format the server takes,
    /// starting from the one it last took. A server that refuses a format as
    /// unsupported gets the next one in its row, each at most once, and the
    /// format it takes is remembered. Returns what was sent, with Silo's
    /// thumbhash for the stored image.
    async fn send_poster(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        upload: Upload<'_>,
        target: &Target<'_>,
        copies: &mut PushCopies,
    ) -> AppResult<(Sent, Option<String>)> {
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(*remembered) {
            let bytes = self.push_copy(copies, target, format).await?;
            let image = bytes.as_ref().clone();
            let sent = match upload {
                Upload::Plex(plex, item) => plex
                    .client
                    .upload_poster(connection, item, image)
                    .await
                    .and_then(plex_upload_thumb),
                Upload::Jellyfin(jellyfin) => jellyfin
                    .client
                    .upload_primary(connection, &target.item_id, image)
                    .await
                    .map(|()| None),
                Upload::Silo(jellyfin) => {
                    jellyfin
                        .client
                        .silo_upload_poster(connection, &target.item_id, image)
                        .await
                }
            };
            match sent {
                Ok(thumb) => {
                    self.remember_push_format(&connection.id, remembered, format)
                        .await;
                    let sent = Sent {
                        format,
                        bytes_hash: pushed_bytes_digest(&bytes),
                    };
                    return Ok((sent, thumb));
                }
                Err(error) if is_format_refusal(&error) => {
                    tracing::info!(
                        connection_id = %connection.id,
                        format = format.as_str(),
                        "the server does not take posters in this format; trying the next"
                    );
                    refusal = Some(error);
                }
                Err(error) => return Err(error),
            }
        }
        Err(refusal.unwrap_or_else(|| {
            AppError::validation_refused(
                reasons::PUSH_FORMAT_UNSUPPORTED,
                "the server takes none of the formats posters are pushed in",
            )
        }))
    }

    fn pushed_state(
        connection: &MediaServerConnection,
        target: &Target<'_>,
        sent: Sent,
        thumb: Option<String>,
    ) -> PosterPushState {
        PosterPushState {
            connection_id: connection.id.clone(),
            title_id: target.title_id.clone(),
            provider_item_id: target.item_id.clone(),
            pushed_input_hash: Some(target.change_key.clone()),
            pushed_format: Some(sent.format),
            pushed_bytes_hash: Some(sent.bytes_hash),
            pushed_thumb: thumb,
            pushed_at: Some(Utc::now()),
            changed_on_server: false,
            last_error: None,
        }
    }

    fn base_state(connection: &MediaServerConnection, target: &Target<'_>) -> PosterPushState {
        target.state.clone().unwrap_or_else(|| PosterPushState {
            connection_id: connection.id.clone(),
            title_id: target.title_id.clone(),
            provider_item_id: target.item_id.clone(),
            ..PosterPushState::default()
        })
    }

    fn changed_state(state: &PosterPushState) -> PosterPushState {
        PosterPushState {
            changed_on_server: true,
            last_error: None,
            ..state.clone()
        }
    }

    // ── Plex ───────────────────────────────────────────────────────────────

    #[allow(clippy::too_many_arguments)]
    async fn push_plex(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        titles: &[PushTitle<'_>],
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        mapped: &HashMap<(String, String), Vec<String>>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let Some(plex) = self.plex.as_ref() else {
            return counts;
        };
        let mut targets = Vec::new();
        let mut superseded = Vec::new();
        let mut maintenance_checked = false;
        for title in titles {
            let title_id = title.inputs.title_id.as_str();
            let key = state_key(&connection.id, title_id);
            let items = match mapped.get(&key) {
                Some(items) => items
                    .iter()
                    .map(|item| {
                        (
                            item.clone(),
                            title.input_hash.to_string(),
                            PosterValues::Title(title.inputs),
                        )
                    })
                    .collect::<Vec<_>>(),
                None if may_have_plex_versions(title.inputs)
                    && (title.rerendered || !states.contains_key(&key)) =>
                {
                    // Version lookups ask Plex; none happen in its maintenance hours.
                    if !maintenance_checked {
                        maintenance_checked = true;
                        if plex.in_maintenance(connection).await {
                            counts.deferred += 1;
                            return counts;
                        }
                    }
                    match self.version_targets(plex, connection, title).await {
                        Ok(items) => items,
                        Err(error) => {
                            tracing::warn!(
                                title_id,
                                connection_id = %connection.id,
                                %error,
                                "could not find a movie's versions in Plex"
                            );
                            counts.failed += 1;
                            continue;
                        }
                    }
                }
                // A movie's versions found before keep their posters until
                // the overlay is drawn again.
                None => {
                    for state in states.get(&key).into_iter().flatten() {
                        if state.changed_on_server {
                            counts.changed_on_server += 1;
                        } else {
                            counts.unchanged += 1;
                        }
                    }
                    continue;
                }
            };
            let current = items
                .iter()
                .map(|(item, _, _)| item.as_str())
                .collect::<HashSet<_>>();
            superseded.extend(Self::superseded(states, connection, title_id, &current));
            for (item_id, change_key, values) in items {
                targets.push(Target {
                    state: Self::record_for(states, connection, title_id, &item_id),
                    title_id: title_id.to_string(),
                    item_id,
                    change_key,
                    template_svg: title.template_svg,
                    values,
                });
            }
        }
        let pending = Self::pending(targets, &mut counts);
        if pending.is_empty() && superseded.is_empty() {
            return counts;
        }
        if !maintenance_checked && plex.in_maintenance(connection).await {
            counts.deferred += pending.len() + superseded.len();
            return counts;
        }
        for target in pending {
            match self
                .push_plex_one(plex, connection, remembered, &target, copies, writes)
                .await
            {
                Ok(Some(true)) => counts.pushed += 1,
                Ok(Some(false)) => counts.changed_on_server += 1,
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        title_id = %target.title_id,
                        connection_id = %connection.id,
                        %error,
                        "poster overlay push to Plex failed"
                    );
                    writes.fail(Self::base_state(connection, &target), &error);
                    counts.failed += 1;
                }
            }
        }
        counts.merge(
            self.restore_plex(plex, connection, superseded, writes)
                .await,
        );
        counts
    }

    /// `Some(true)` when uploaded, `Some(false)` when the poster was changed
    /// in Plex, `None` when the item is gone.
    async fn push_plex_one(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> AppResult<Option<bool>> {
        let Some(item) = plex.client.item(connection, &target.item_id).await? else {
            // The next catalog scan or version lookup finds its replacement.
            if let Some(state) = target.state.as_ref() {
                writes.delete(state);
            }
            return Ok(None);
        };
        if let Some(state) = target.state.as_ref()
            && state.pushed_thumb.is_some()
            && item.thumb != state.pushed_thumb
            && !self
                .plex_shows_our_poster(plex, connection, &item, state)
                .await?
        {
            writes.saved.push(Self::changed_state(state));
            return Ok(Some(false));
        }
        // The upload confirms Plex shows the copy and reads its thumb back.
        let (sent, thumb) = self
            .send_poster(
                connection,
                remembered,
                Upload::Plex(plex, &item),
                target,
                copies,
            )
            .await?;
        plex.client
            .set_poster_locked(connection, &item, true)
            .await?;
        writes
            .saved
            .push(Self::pushed_state(connection, target, sent, thumb));
        Ok(Some(true))
    }

    /// Whether the poster Plex shows now is one Scryer pushed: the bytes
    /// uploaded for this record, or any copy carrying Scryer's marker.
    async fn plex_shows_our_poster(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        state: &PosterPushState,
    ) -> AppResult<bool> {
        Ok(plex
            .client
            .current_poster(connection, item)
            .await?
            .is_some_and(|bytes| {
                state.pushed_bytes_hash.as_deref() == Some(pushed_bytes_digest(&bytes).as_str())
                    || self.engine.has_marker(&bytes)
            }))
    }

    /// One item per version of the movie on this connection, each with its
    /// own change key and render request built from that version's files. A
    /// version is matched to Scryer's files by file name, else by edition.
    async fn version_targets<'a>(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        title: &PushTitle<'a>,
    ) -> AppResult<Vec<(String, String, PosterValues<'a>)>> {
        let inputs = title.inputs;
        let (Some(name), Some(tmdb_id)) = (inputs.title_name.as_deref(), inputs.tmdb_id.as_deref())
        else {
            return Ok(Vec::new());
        };
        let versions = plex
            .client
            .find_movie_versions(connection, name, tmdb_id)
            .await?;
        // A single item is the catalog scan's to match.
        if versions.len() < 2 {
            return Ok(Vec::new());
        }
        let Some(original) = self
            .engine
            .read_original(&inputs.title_id)
            .await?
            .filter(|bytes| !self.engine.has_marker(bytes))
        else {
            return Ok(Vec::new());
        };
        let original_hash = source_digest(&original);
        let version_tag = template_version(title.template_svg);
        let mut items = Vec::new();
        for version in versions {
            let names = version
                .files
                .iter()
                .map(|path| file_name(path))
                .collect::<HashSet<_>>();
            let mut files = inputs
                .files
                .iter()
                .filter(|facts| {
                    facts
                        .file_path
                        .as_deref()
                        .is_some_and(|path| names.contains(file_name(path)))
                })
                .cloned()
                .collect::<Vec<_>>();
            if files.is_empty() {
                // A version Plex shows with no edition takes the files that
                // have none.
                let wanted = version
                    .edition_title
                    .as_deref()
                    .map(edition_token)
                    .unwrap_or_default();
                files = inputs
                    .files
                    .iter()
                    .filter(|facts| {
                        facts
                            .edition_name()
                            .map(|name| edition_token(&name))
                            .unwrap_or_default()
                            == wanted
                    })
                    .cloned()
                    .collect();
            }
            if files.is_empty() {
                continue;
            }
            for facts in &mut files {
                facts.additional = false;
            }
            let fields = inputs.fields_for(&files);
            let input = input_hash(&original_hash, &version_tag, &fields);
            items.push((
                version.item.rating_key,
                input,
                PosterValues::Version(fields.template_values()),
            ));
        }
        Ok(items)
    }

    /// Put the original back on each item and unlock its poster; a poster
    /// changed in Plex is left as it is, unless Scryer's overlay was selected
    /// there again. Records are removed once done.
    async fn restore_plex(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        states: Vec<PosterPushState>,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        for state in states {
            if state.pushed_input_hash.is_none() {
                writes.delete(&state);
                continue;
            }
            let restored = async {
                let Some(item) = plex
                    .client
                    .item(connection, &state.provider_item_id)
                    .await?
                else {
                    return Ok(false);
                };
                let ours = item.thumb.is_some() && item.thumb == state.pushed_thumb
                    || self
                        .plex_shows_our_poster(plex, connection, &item, &state)
                        .await?;
                if !ours {
                    return Ok(false);
                }
                // The original goes back exactly as it was fetched.
                if let Some(original) = self
                    .engine
                    .read_original(&state.title_id)
                    .await?
                    .filter(|bytes| !self.engine.has_marker(bytes))
                {
                    plex_upload_thumb(
                        plex.client
                            .upload_poster(connection, &item, original)
                            .await?,
                    )?;
                }
                plex.client
                    .set_poster_locked(connection, &item, false)
                    .await?;
                AppResult::Ok(true)
            }
            .await;
            match restored {
                Ok(changed) => {
                    counts.restored += usize::from(changed);
                    writes.delete(&state);
                }
                Err(error) => {
                    tracing::warn!(
                        title_id = %state.title_id,
                        connection_id = %connection.id,
                        %error,
                        "could not restore a Plex poster"
                    );
                    writes.fail(state, &error);
                    counts.failed += 1;
                }
            }
        }
        counts
    }

    // ── Jellyfin and Emby ──────────────────────────────────────────────────

    #[allow(clippy::too_many_arguments)]
    async fn push_jellyfin(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        titles: &[PushTitle<'_>],
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        mapped: &HashMap<(String, String), Vec<String>>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let Some(jellyfin) = self.jellyfin.as_ref() else {
            return counts;
        };
        let mut targets = Vec::new();
        let mut superseded = Vec::new();
        for title in titles {
            let title_id = title.inputs.title_id.as_str();
            let items = mapped
                .get(&state_key(&connection.id, title_id))
                .cloned()
                .unwrap_or_default();
            let current = items.iter().map(String::as_str).collect::<HashSet<_>>();
            superseded.extend(Self::superseded(states, connection, title_id, &current));
            for item_id in items {
                targets.push(Target {
                    state: Self::record_for(states, connection, title_id, &item_id),
                    title_id: title_id.to_string(),
                    item_id,
                    change_key: title.input_hash.to_string(),
                    template_svg: title.template_svg,
                    values: PosterValues::Title(title.inputs),
                });
            }
        }
        let pending = Self::pending(targets, &mut counts);
        if !pending.is_empty() {
            counts.merge(
                self.upload_jellyfin(jellyfin, connection, remembered, pending, copies, writes)
                    .await,
            );
        }
        counts.merge(
            self.restore_jellyfin(jellyfin, connection, superseded, writes)
                .await,
        );
        counts
    }

    async fn upload_jellyfin(
        &self,
        jellyfin: &JellyfinPush,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        pending: Vec<Target<'_>>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let item_ids = pending
            .iter()
            .map(|target| target.item_id.clone())
            .collect::<Vec<_>>();
        let tags = match jellyfin.client.primary_tags(connection, &item_ids).await {
            Ok(tags) => tags,
            Err(error) => {
                tracing::warn!(connection_id = %connection.id, %error, "could not read posters to push to");
                for target in &pending {
                    writes.fail(Self::base_state(connection, target), &error);
                }
                counts.failed += pending.len();
                return counts;
            }
        };
        let mut uploaded = Vec::new();
        for target in pending {
            let Some(tag) = tags.get(&target.item_id) else {
                // The item left the server; the next catalog scan finds its
                // replacement.
                if let Some(state) = target.state.as_ref() {
                    writes.delete(state);
                }
                continue;
            };
            if let Some(state) = target.state.as_ref()
                && state.pushed_thumb.is_some()
                && *tag != state.pushed_thumb
            {
                writes.saved.push(Self::changed_state(state));
                counts.changed_on_server += 1;
                continue;
            }
            match self
                .send_poster(
                    connection,
                    remembered,
                    Upload::Jellyfin(jellyfin),
                    &target,
                    copies,
                )
                .await
            {
                Ok((sent, _)) => uploaded.push((target, sent)),
                Err(error) => {
                    tracing::warn!(
                        title_id = %target.title_id,
                        connection_id = %connection.id,
                        %error,
                        "poster overlay push failed"
                    );
                    writes.fail(Self::base_state(connection, &target), &error);
                    counts.failed += 1;
                }
            }
        }
        if uploaded.is_empty() {
            return counts;
        }
        // The upload's answer carries no tag; read the ones the images got.
        let item_ids = uploaded
            .iter()
            .map(|(target, _)| target.item_id.clone())
            .collect::<Vec<_>>();
        let tags = jellyfin
            .client
            .primary_tags(connection, &item_ids)
            .await
            .unwrap_or_default();
        for (target, sent) in uploaded {
            let tag = tags.get(&target.item_id).cloned().flatten();
            writes
                .saved
                .push(Self::pushed_state(connection, &target, sent, tag));
            counts.pushed += 1;
        }
        counts
    }

    async fn restore_jellyfin(
        &self,
        jellyfin: &JellyfinPush,
        connection: &MediaServerConnection,
        states: Vec<PosterPushState>,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let (live, done): (Vec<_>, Vec<_>) = states.into_iter().partition(|state| {
            state.pushed_input_hash.is_some()
                && state.pushed_thumb.is_some()
                && !state.changed_on_server
        });
        for state in &done {
            writes.delete(state);
        }
        if live.is_empty() {
            return counts;
        }
        let item_ids = live
            .iter()
            .map(|state| state.provider_item_id.clone())
            .collect::<Vec<_>>();
        let tags = match jellyfin.client.primary_tags(connection, &item_ids).await {
            Ok(tags) => tags,
            Err(error) => {
                tracing::warn!(connection_id = %connection.id, %error, "could not read posters to restore");
                counts.failed += live.len();
                for state in live {
                    writes.fail(state, &error);
                }
                return counts;
            }
        };
        for state in live {
            // A poster changed on the server, or an item gone, is left alone.
            if tags.get(&state.provider_item_id) != Some(&state.pushed_thumb) {
                writes.delete(&state);
                continue;
            }
            let result = async {
                match self.engine.read_original(&state.title_id).await? {
                    Some(original) if !self.engine.has_marker(&original) => {
                        jellyfin
                            .client
                            .upload_primary(connection, &state.provider_item_id, original)
                            .await?;
                        AppResult::Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            .await;
            match result {
                Ok(changed) => {
                    counts.restored += usize::from(changed);
                    writes.delete(&state);
                }
                Err(error) => {
                    tracing::warn!(title_id = %state.title_id, %error, "could not restore a poster");
                    writes.fail(state, &error);
                    counts.failed += 1;
                }
            }
        }
        counts
    }

    // ── Silo ───────────────────────────────────────────────────────────────

    /// The Silo content id of each title in `titles` never pushed to this
    /// server, looked up together. A title with nothing downloaded is not in
    /// Silo's libraries and is not looked up.
    async fn resolve_silo(
        &self,
        connection: &MediaServerConnection,
        titles: &[PushTitle<'_>],
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        counts: &mut PosterPushCounts,
    ) -> HashMap<String, String> {
        let mut resolved = HashMap::new();
        let Some(jellyfin) = self.jellyfin.as_ref() else {
            return resolved;
        };
        let unresolved = titles
            .iter()
            .filter(|title| {
                !states.contains_key(&state_key(&connection.id, &title.inputs.title_id))
                    && !title.inputs.files.is_empty()
            })
            .collect::<Vec<_>>();
        if unresolved.is_empty() {
            return resolved;
        }
        let candidates = unresolved
            .iter()
            .flat_map(|title| silo_content_ids(title.inputs))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        match jellyfin.client.silo_existing(connection, &candidates).await {
            Ok(existing) => {
                for title in unresolved {
                    if let Some(content_id) = silo_content_ids(title.inputs)
                        .into_iter()
                        .find(|id| existing.contains(id))
                    {
                        resolved.insert(title.inputs.title_id.clone(), content_id);
                    }
                }
            }
            Err(error) => {
                tracing::warn!(connection_id = %connection.id, %error, "could not look titles up in Silo");
                counts.failed += 1;
            }
        }
        resolved
    }

    #[allow(clippy::too_many_arguments)]
    async fn push_silo(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        titles: &[PushTitle<'_>],
        states: &HashMap<(String, String), Vec<PosterPushState>>,
        resolved: Option<&HashMap<String, String>>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let Some(jellyfin) = self.jellyfin.as_ref() else {
            return counts;
        };
        let mut targets = Vec::new();
        for title in titles {
            let title_id = title.inputs.title_id.as_str();
            let target = |item_id: String, state: Option<PosterPushState>| Target {
                title_id: title_id.to_string(),
                item_id,
                change_key: title.input_hash.to_string(),
                template_svg: title.template_svg,
                values: PosterValues::Title(title.inputs),
                state,
            };
            match states.get(&state_key(&connection.id, title_id)) {
                Some(records) => {
                    for state in records {
                        targets.push(target(state.provider_item_id.clone(), Some(state.clone())));
                    }
                }
                None => {
                    if let Some(content_id) = resolved.and_then(|resolved| resolved.get(title_id)) {
                        targets.push(target(content_id.clone(), None));
                    }
                }
            }
        }
        for target in Self::pending(targets, &mut counts) {
            match self
                .push_silo_one(jellyfin, connection, remembered, &target, copies, writes)
                .await
            {
                Ok(Some(true)) => counts.pushed += 1,
                Ok(Some(false)) => counts.changed_on_server += 1,
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        title_id = %target.title_id,
                        connection_id = %connection.id,
                        %error,
                        "poster overlay push to Silo failed"
                    );
                    writes.fail(Self::base_state(connection, &target), &error);
                    counts.failed += 1;
                }
            }
        }
        counts
    }

    async fn push_silo_one(
        &self,
        jellyfin: &JellyfinPush,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        writes: &mut Writes,
    ) -> AppResult<Option<bool>> {
        let Some(thumbhash) = jellyfin
            .client
            .silo_poster_thumbhash(connection, &target.item_id)
            .await?
        else {
            if let Some(state) = target.state.as_ref() {
                writes.delete(state);
            }
            return Ok(None);
        };
        if let Some(state) = target.state.as_ref()
            && state.pushed_thumb.is_some()
            && thumbhash != state.pushed_thumb
        {
            writes.saved.push(Self::changed_state(state));
            return Ok(Some(false));
        }
        let (sent, thumb) = self
            .send_poster(
                connection,
                remembered,
                Upload::Silo(jellyfin),
                target,
                copies,
            )
            .await?;
        writes
            .saved
            .push(Self::pushed_state(connection, target, sent, thumb));
        Ok(Some(true))
    }

    async fn restore_silo(
        &self,
        jellyfin: &JellyfinPush,
        connection: &MediaServerConnection,
        states: Vec<PosterPushState>,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        for state in states {
            if state.pushed_input_hash.is_none()
                || state.pushed_thumb.is_none()
                || state.changed_on_server
            {
                writes.delete(&state);
                continue;
            }
            let result = async {
                let shown = jellyfin
                    .client
                    .silo_poster_thumbhash(connection, &state.provider_item_id)
                    .await?;
                if shown != Some(state.pushed_thumb.clone()) {
                    return Ok(false);
                }
                match self.engine.read_original(&state.title_id).await? {
                    Some(original) if !self.engine.has_marker(&original) => {
                        jellyfin
                            .client
                            .silo_upload_poster(connection, &state.provider_item_id, original)
                            .await?;
                        AppResult::Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            .await;
            match result {
                Ok(changed) => {
                    counts.restored += usize::from(changed);
                    writes.delete(&state);
                }
                Err(error) => {
                    tracing::warn!(title_id = %state.title_id, %error, "could not restore a Silo poster");
                    writes.fail(state, &error);
                    counts.failed += 1;
                }
            }
        }
        counts
    }

    // ── Restoring ──────────────────────────────────────────────────────────

    /// Put originals back on every item whose poster should no longer be an
    /// overlay: the connection's push switch is off, or the title's library
    /// no longer has overlays. A connection Scryer cannot reach keeps its
    /// records for a later pass. Each record is removed once restored.
    pub(crate) async fn restore_inactive_posters(&self) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let Some(media_servers) = self.media_servers.as_ref() else {
            return counts;
        };
        let mut connections: Option<HashMap<String, MediaServerConnection>> = None;
        let mut after: Option<(String, String, String)> = None;
        loop {
            let page = match self
                .repository
                .list_inactive_push_states(
                    after
                        .as_ref()
                        .map(|(c, t, i)| (c.as_str(), t.as_str(), i.as_str())),
                    OVERLAY_PASS_PAGE,
                )
                .await
            {
                Ok(page) => page,
                Err(error) => {
                    tracing::warn!(%error, "could not list poster pushes to restore");
                    counts.failed += 1;
                    return counts;
                }
            };
            let Some(last) = page.last() else {
                break;
            };
            after = Some((
                last.connection_id.clone(),
                last.title_id.clone(),
                last.provider_item_id.clone(),
            ));
            if connections.is_none() {
                connections = match media_servers.list(None).await {
                    Ok(list) => Some(
                        list.into_iter()
                            .filter(|connection| self.can_push_to(connection))
                            .map(|connection| (connection.id.clone(), connection))
                            .collect(),
                    ),
                    Err(error) => {
                        tracing::warn!(%error, "could not read connections to restore posters on");
                        counts.failed += 1;
                        return counts;
                    }
                };
            }
            let reachable = connections.as_ref().expect("connections were just read");
            let mut by_connection: HashMap<String, Vec<PosterPushState>> = HashMap::new();
            for state in page {
                by_connection
                    .entry(state.connection_id.clone())
                    .or_default()
                    .push(state);
            }
            let mut writes = Writes::default();
            for (connection_id, states) in by_connection {
                let Some(connection) = reachable.get(&connection_id) else {
                    continue;
                };
                counts.merge(self.restore_states(connection, states, &mut writes).await);
            }
            self.flush(writes, &mut counts).await;
        }
        counts
    }

    async fn restore_states(
        &self,
        connection: &MediaServerConnection,
        states: Vec<PosterPushState>,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        match connection.provider {
            MediaServerProvider::Plex => {
                let Some(plex) = self.plex.as_ref() else {
                    return PosterPushCounts::default();
                };
                if plex.in_maintenance(connection).await {
                    return PosterPushCounts {
                        deferred: states.len(),
                        ..PosterPushCounts::default()
                    };
                }
                self.restore_plex(plex, connection, states, writes).await
            }
            MediaServerProvider::Jellyfin | MediaServerProvider::Emby => {
                let Some(jellyfin) = self.jellyfin.as_ref() else {
                    return PosterPushCounts::default();
                };
                if connection.is_silo() {
                    self.restore_silo(jellyfin, connection, states, writes)
                        .await
                } else {
                    self.restore_jellyfin(jellyfin, connection, states, writes)
                        .await
                }
            }
        }
    }
}
