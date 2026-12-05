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
//! or from the overlay the same pass drew for Scryer, fitted within
//! [`super::PushShape`]'s bounds, with the lifecycle countdown drawn on it
//! when the title is dated, and encoded in the first format of
//! the server's row in [`PushServer::formats`] that it takes, carrying the
//! overlay marker. It is made in memory when an upload needs it and never
//! written to disk; a few are held while a chunk of titles is pushed to
//! every connection, so two servers taking the same format share one encode.
//!
//! A poster is uploaded again only when what it shows changed. A pass that
//! finds every push current reads its records and makes no remote call. The
//! server's image tag is read only before an upload or a restore. When it is
//! not the tag recorded at upload, the poster itself is read: Scryer's copy
//! is known by the digest of the bytes last sent, recorded before each
//! upload, or by its marker. Any other poster after a confirmed upload was
//! changed on the server, and Scryer leaves it alone from then on.
//!
//! Nothing the server shows is read or kept before the first upload to an
//! item: the copy is uploaded over it.
//!
//! No server is asked to delete anything. When a connection's switch is
//! turned off, a title's library no longer has overlays, the title is gone
//! or the connection is deleted, an item that still shows Scryer's poster
//! gets Scryer's stored source poster back, not the poster it showed before
//! the first upload, and on Plex the poster field is unlocked.
//!
//! Deletion: a record written by an earlier build may name a poster kept
//! from the server under `overlays/server-posters`. That poster is put back
//! instead of the source poster, once, and its file is removed, one at a
//! time, after it is back on the server, or once the server shows a poster
//! that is not Scryer's, and only once the record change is written, with
//! the directories it leaves empty. A record whose item left the server is
//! dropped and its file stays until the connection is deleted. Deleting a
//! connection removes its whole `server-posters` and `item-originals`
//! directories after its posters and images were restored where they could
//! be.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use scryer_domain::{MediaServerConnection, MediaServerPlaybackEntityKind, MediaServerProvider};

use super::fields::{
    OverlayMediaFacts, change_key_countdown, countdown_version, edition_token, input_hash,
    push_change_key, pushed_bytes_digest, source_digest, template_version,
};
use super::item_artwork::{ItemArtwork, ItemArtworkRead, PlexPosterUpload, SeenImage};
use super::item_badges::original_uncertain;
use super::plex::{PlexPush, is_pushable};
use super::ports::{
    PlexPosterItem, PosterOverlayInputs, PosterOverlayJellyfinClient, PosterPushState,
    PushComposeRequest, PushComposeSource, PushPixels,
};
use super::push_format::{PushImageFormat, PushServer};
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

/// Composed posters held at once, before encoding. Each is a fitted RGBA
/// image of about 6 MB.
const MAX_HELD_COMPOSITES: usize = 4;

/// Copies encoded for the current chunk of titles, by change key and
/// format, oldest dropped first once [`MAX_HELD_COPIES`] are held, and the
/// composed posters they are encoded from, so another format or another
/// server does not decode and compose the poster again.
#[derive(Default)]
struct PushCopies {
    held: VecDeque<((String, PushImageFormat), Arc<Vec<u8>>)>,
    composed: VecDeque<(String, PushPixels)>,
}

impl PushCopies {
    fn composed(&self, change_key: &str) -> Option<PushPixels> {
        self.composed
            .iter()
            .find(|(key, _)| key == change_key)
            .map(|(_, pixels)| pixels.clone())
    }

    fn put_composed(&mut self, change_key: &str, pixels: PushPixels) {
        if self.composed.len() == MAX_HELD_COMPOSITES {
            self.composed.pop_front();
        }
        self.composed.push_back((change_key.to_string(), pixels));
    }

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

/// The `thumb` Plex shows an upload under, and whether the item read back
/// after it has its poster locked; an item gone or an image refused as too
/// large is an error.
pub(super) fn plex_upload_thumb(upload: PlexPosterUpload) -> AppResult<(Option<String>, bool)> {
    match upload {
        PlexPosterUpload::Shown(item) => Ok((item.thumb, item.thumb_locked)),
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
    /// The pushed copy's change key: a push is current while it matches.
    pub change_key: &'a str,
    /// The overlay was drawn again in this pass: a movie's versions in Plex
    /// are looked up again.
    pub rerendered: bool,
    /// The template the title's library draws with.
    pub template_svg: &'a str,
    /// The overlay drawn for Scryer in this pass, fitted for a push, when
    /// it was kept.
    pub base: Option<&'a PushPixels>,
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
    /// input hash of what it shows, with its countdown's day.
    change_key: String,
    template_svg: &'a str,
    values: PosterValues<'a>,
    /// The title's overlay already drawn in this pass, for a
    /// [`PosterValues::Title`] target.
    base: Option<&'a PushPixels>,
    state: Option<PosterPushState>,
}

/// The server a title's poster is read from and uploaded to.
#[derive(Clone, Copy)]
enum Server<'a> {
    Plex(&'a PlexPush, &'a PlexPosterItem),
    Jellyfin(&'a JellyfinPush),
    Silo(&'a JellyfinPush),
}

/// What a title's item shows, as a push or a restore sees it.
enum Shows {
    /// Scryer's poster: the tag recorded at upload, the bytes last sent, or
    /// a copy carrying Scryer's marker. `exact` when it is the tag recorded
    /// or the bytes last sent.
    Ours { exact: bool },
    /// The poster an earlier build kept from the server before its first
    /// upload.
    Original,
    /// Another poster.
    Other,
    /// No poster.
    Nothing,
}

/// What a push did to one item.
enum Pushed {
    /// `locked`: the item read back after the upload has its poster locked
    /// already. Only Plex reports it.
    Uploaded { locked: bool },
    /// The poster was changed on the server and is left alone.
    Changed,
    /// The server already shows the copy last sent; only its tag was taken.
    Current,
}

/// Push record changes, written in one transaction per page, and the kept
/// posters to remove once they are.
#[derive(Default)]
struct Writes {
    saved: Vec<PosterPushState>,
    deleted: Vec<(String, String, String)>,
    files: Vec<(String, String, String)>,
}

fn record_key(state: &PosterPushState) -> (String, String, String) {
    (
        state.connection_id.clone(),
        state.title_id.clone(),
        state.provider_item_id.clone(),
    )
}

impl Writes {
    /// Drop a record whose item left the server. Its kept poster, if any,
    /// stays on disk.
    fn forget(&mut self, state: &PosterPushState) {
        self.deleted.push(record_key(state));
    }

    /// Drop a record whose poster is back on the server, or whose item
    /// shows a poster that is not Scryer's, with its kept poster.
    fn done(&mut self, mut state: PosterPushState) {
        self.release(&mut state);
        self.deleted.push(record_key(&state));
    }

    /// The server shows a poster Scryer did not put there after a confirmed
    /// upload: the record stays so it is left alone, and the poster kept
    /// from before is no longer needed.
    fn changed(&mut self, mut state: PosterPushState) {
        state.changed_on_server = true;
        state.last_error = None;
        self.release(&mut state);
        self.saved.push(state);
    }

    fn release(&mut self, state: &mut PosterPushState) {
        if state.original_digest.take().is_some() {
            state.original_tag = None;
            state.captured_at = None;
            self.files.push(record_key(state));
        }
    }

    /// A record failed as it is stored. It is written only when it does not
    /// already record this failure, so a title failing the same way each
    /// pass writes once.
    fn fail(&mut self, state: PosterPushState, error: &AppError) {
        let message = error.to_string();
        if state.last_error.as_deref() != Some(message.as_str()) {
            self.saved.push(PosterPushState {
                last_error: Some(message),
                ..state
            });
        }
    }

    /// A record failed after work on it began: written unless it ends up
    /// exactly as `stored`.
    fn fail_after(
        &mut self,
        mut state: PosterPushState,
        stored: Option<&PosterPushState>,
        error: &AppError,
    ) {
        state.last_error = Some(error.to_string());
        if stored != Some(&state) {
            self.saved.push(state);
        }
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

/// Whether a movie's versions in Plex are to be looked up again: none were
/// found yet, or one was pushed for another day of the title's countdown
/// than its change key now carries. Plex is asked once per day change, not
/// once per pass; a poster changed in Plex is left out, since nothing is
/// pushed over it.
fn versions_behind_countdown(states: Option<&Vec<PosterPushState>>, change_key: &str) -> bool {
    let Some(states) = states.filter(|states| !states.is_empty()) else {
        return true;
    };
    let current = change_key_countdown(change_key);
    states.iter().any(|state| {
        !state.changed_on_server
            && state
                .pushed_input_hash
                .as_deref()
                .is_some_and(|pushed| change_key_countdown(pushed) != current)
    })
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

    /// Whether any connection is pushed to: the targets of title posters and
    /// of season and episode badges alike.
    pub(crate) async fn has_push_targets(&self) -> AppResult<bool> {
        Ok(!self.push_targets().await?.is_empty())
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
            // The records stay, so the kept posters stay with them.
            tracing::warn!(%error, "could not record poster pushes");
            counts.failed += 1;
            return;
        }
        // Deletion: only posters this feature kept from a server, each for a
        // record this write just removed or cleared after the poster was put
        // back, or after the server was seen showing a poster that is not
        // Scryer's. Nothing else is removed.
        for (connection_id, title_id, item_id) in writes.files {
            if let Err(error) = self
                .engine
                .remove_server_poster(&connection_id, &title_id, &item_id)
                .await
            {
                tracing::warn!(%connection_id, %title_id, %item_id, %error, "could not remove a poster kept from a media server");
            }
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
        let pixels = match copies.composed(&target.change_key) {
            Some(pixels) => pixels,
            None => {
                let pixels = self.compose_copy(target).await?;
                copies.put_composed(&target.change_key, pixels.clone());
                pixels
            }
        };
        let bytes = Arc::new(
            self.engine
                .encode_push(pixels, format, &target.change_key)
                .await?,
        );
        copies.put(&target.change_key, format, bytes.clone());
        Ok(bytes)
    }

    /// The target's poster composed for a push: from the overlay just drawn
    /// for Scryer when the pass kept it, otherwise from the stored original.
    async fn compose_copy(&self, target: &Target<'_>) -> AppResult<PushPixels> {
        let values = match &target.values {
            PosterValues::Title(inputs) => inputs.fields().template_values(),
            PosterValues::Version(values) => values.clone(),
        };
        let source = match (&target.values, target.base) {
            (PosterValues::Title(_), Some(base)) => PushComposeSource::Overlay(base.clone()),
            _ => PushComposeSource::Original(
                self.engine
                    .read_original(&target.title_id)
                    .await?
                    .filter(|bytes| !self.engine.has_marker(bytes))
                    .ok_or_else(|| {
                        AppError::Repository("the stored original poster is missing".into())
                    })?,
            ),
        };
        self.engine
            .compose_push(PushComposeRequest {
                source,
                template_svg: target.template_svg.to_string(),
                values,
            })
            .await
    }

    /// Upload the target's copy in the first format the server takes,
    /// starting from the one it last took. A server that refuses a format as
    /// unsupported gets the next one in its row, each at most once, and the
    /// format it takes is remembered. The digest of each copy is recorded on
    /// `state` before it is sent, so a copy whose answer is lost is still
    /// known as Scryer's; a copy the server answered it did not keep is
    /// forgotten. On success `state` records the upload, with Plex's thumb
    /// or Silo's thumbhash for the stored image. Returns whether the item
    /// read back after the upload has its poster locked (Plex only).
    async fn send_poster(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        server: Server<'_>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        state: &mut PosterPushState,
    ) -> AppResult<bool> {
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(*remembered) {
            let bytes = self.push_copy(copies, target, format).await?;
            let image = bytes.as_ref().clone();
            let previous = state.pushed_bytes_hash.replace(pushed_bytes_digest(&bytes));
            let sent = match server {
                Server::Plex(plex, item) => plex
                    .client
                    .upload_poster(connection, item, image)
                    .await
                    .and_then(plex_upload_thumb),
                Server::Jellyfin(jellyfin) => jellyfin
                    .client
                    .upload_primary(connection, &target.item_id, image)
                    .await
                    .map(|()| (None, false)),
                Server::Silo(jellyfin) => jellyfin
                    .client
                    .silo_upload_poster(connection, &target.item_id, image)
                    .await
                    .map(|thumb| (thumb, false)),
            };
            match sent {
                Ok((thumb, locked)) => {
                    self.remember_push_format(&connection.id, remembered, format)
                        .await;
                    state.pushed_input_hash = Some(target.change_key.clone());
                    state.pushed_format = Some(format);
                    state.pushed_thumb = thumb;
                    state.pushed_at = Some(Utc::now());
                    state.changed_on_server = false;
                    state.last_error = None;
                    return Ok(locked);
                }
                Err(error) if is_format_refusal(&error) => {
                    state.pushed_bytes_hash = previous;
                    tracing::info!(
                        connection_id = %connection.id,
                        format = format.as_str(),
                        "the server does not take posters in this format; trying the next"
                    );
                    refusal = Some(error);
                }
                Err(error) => {
                    if error.validation_reason() == Some(reasons::PUSH_IMAGE_TOO_LARGE) {
                        state.pushed_bytes_hash = previous;
                    }
                    return Err(error);
                }
            }
        }
        Err(refusal.unwrap_or_else(|| {
            AppError::validation_refused(
                reasons::PUSH_FORMAT_UNSUPPORTED,
                "the server takes none of the formats posters are pushed in",
            )
        }))
    }

    fn base_state(connection: &MediaServerConnection, target: &Target<'_>) -> PosterPushState {
        target.state.clone().unwrap_or_else(|| PosterPushState {
            connection_id: connection.id.clone(),
            title_id: target.title_id.clone(),
            provider_item_id: target.item_id.clone(),
            ..PosterPushState::default()
        })
    }

    /// The poster `item_id` shows, read as shown under `tag`.
    async fn read_poster(
        &self,
        connection: &MediaServerConnection,
        server: Server<'_>,
        item_id: &str,
        tag: Option<&str>,
    ) -> AppResult<ItemArtworkRead> {
        match server {
            Server::Plex(plex, item) => {
                Ok(match plex.client.current_poster(connection, item).await? {
                    Some(bytes) => ItemArtworkRead::Found(ItemArtwork {
                        bytes,
                        tag: item.thumb.clone(),
                    }),
                    None => ItemArtworkRead::Missing,
                })
            }
            Server::Jellyfin(jellyfin) => {
                jellyfin
                    .client
                    .read_primary_artwork(connection, item_id, tag)
                    .await
            }
            Server::Silo(jellyfin) => {
                jellyfin
                    .client
                    .silo_read_poster_artwork(connection, item_id)
                    .await
            }
        }
    }

    /// What the record's item shows. `tag` is the server's tag for it now;
    /// the poster is read only when that is not the tag recorded at a
    /// confirmed upload.
    async fn shows(
        &self,
        connection: &MediaServerConnection,
        server: Server<'_>,
        state: &PosterPushState,
        tag: Option<&str>,
    ) -> AppResult<Shows> {
        if state.pushed_input_hash.is_some()
            && state.pushed_thumb.is_some()
            && tag == state.pushed_thumb.as_deref()
        {
            return Ok(Shows::Ours { exact: true });
        }
        match self
            .read_poster(connection, server, &state.provider_item_id, tag)
            .await?
        {
            ItemArtworkRead::Found(artwork) => Ok(
                match state.see(&artwork.bytes, self.engine.has_marker(&artwork.bytes)) {
                    SeenImage::Ours => Shows::Ours {
                        exact: state.pushed_bytes_hash.as_deref()
                            == Some(pushed_bytes_digest(&artwork.bytes).as_str()),
                    },
                    SeenImage::Original => Shows::Original,
                    SeenImage::Other => Shows::Other,
                },
            ),
            ItemArtworkRead::Missing => Ok(Shows::Nothing),
            // Scryer's copies are never larger than the server takes back.
            ItemArtworkRead::TooLarge => Ok(Shows::Other),
            ItemArtworkRead::Unsupported => Err(AppError::validation_refused(
                reasons::SERVER_POSTER_UNREADABLE,
                "Scryer cannot read the poster the server shows",
            )),
        }
    }

    /// Bring one item's poster up to date. The poster is read only after a
    /// confirmed upload, to tell whether someone changed it since; before
    /// one, nothing is read or kept and the copy is uploaded. `state`
    /// carries everything learned, so a failure is recorded with it.
    #[allow(clippy::too_many_arguments)]
    async fn push_poster(
        &self,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        server: Server<'_>,
        tag: Option<&str>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        state: &mut PosterPushState,
    ) -> AppResult<Pushed> {
        if state.pushed_input_hash.is_some() {
            match self.shows(connection, server, state, tag).await? {
                // An upload whose tag was not read back: the server shows the
                // copy last sent for what the title shows now, so its tag, if it
                // reports one, is taken instead of uploading again. Plex reads
                // its thumb back with each upload and is locked after it, so it
                // uploads again.
                Shows::Ours { exact: true }
                    if !matches!(server, Server::Plex(..))
                        && state.pushed_input_hash.as_deref()
                            == Some(target.change_key.as_str()) =>
                {
                    state.pushed_thumb = tag.map(str::to_string);
                    state.last_error = None;
                    return Ok(Pushed::Current);
                }
                Shows::Ours { .. } => {}
                // After a confirmed upload, anything but Scryer's poster was
                // put there by someone else.
                Shows::Original | Shows::Other | Shows::Nothing => {
                    return Ok(Pushed::Changed);
                }
            }
        }
        let locked = self
            .send_poster(connection, remembered, server, target, copies, state)
            .await?;
        Ok(Pushed::Uploaded { locked })
    }

    /// Put Scryer's stored source poster back on one item, only when the
    /// item shows Scryer's, or nothing when that is gone. Returns whether a
    /// poster was put back; on Plex the poster field is unlocked as well.
    async fn restore_poster(
        &self,
        connection: &MediaServerConnection,
        server: Server<'_>,
        tag: Option<&str>,
        state: &PosterPushState,
    ) -> AppResult<bool> {
        match self.shows(connection, server, state, tag).await? {
            Shows::Ours { .. } => {}
            // Bytes went out with no answer and the server shows something
            // else: it may be them, so the record and the poster kept stay.
            Shows::Other
                if state.pushed_input_hash.is_none()
                    && state.pushed_bytes_hash.is_some()
                    && state.has_original() =>
            {
                return Err(original_uncertain());
            }
            _ => return Ok(false),
        }
        // A poster an earlier build kept from the server is put back once;
        // the record's removal then takes the file. Otherwise, and when that
        // file is gone, Scryer's stored source poster goes back.
        let kept = if state.has_original() {
            match self
                .engine
                .read_server_poster(&connection.id, &state.title_id, &state.provider_item_id)
                .await
            {
                Ok(kept) => kept,
                Err(error) => {
                    tracing::warn!(connection_id = %connection.id, title_id = %state.title_id, %error, "could not read a poster kept from a media server");
                    None
                }
            }
        } else {
            None
        };
        let put_back = match kept.filter(|bytes| !self.engine.has_marker(bytes)) {
            Some(kept) => {
                self.upload_plain(connection, server, &state.provider_item_id, kept)
                    .await?;
                true
            }
            None => match self
                .engine
                .read_original(&state.title_id)
                .await?
                .filter(|bytes| !self.engine.has_marker(bytes))
            {
                Some(master) => {
                    self.upload_master(connection, server, state, master)
                        .await?;
                    true
                }
                None => false,
            },
        };
        match server {
            Server::Plex(plex, item) => {
                plex.client
                    .set_poster_locked(connection, item, false)
                    .await?;
                Ok(true)
            }
            Server::Jellyfin(_) | Server::Silo(_) => Ok(put_back),
        }
    }

    /// Upload a poster that carries no marker as the item's poster.
    async fn upload_plain(
        &self,
        connection: &MediaServerConnection,
        server: Server<'_>,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()> {
        match server {
            Server::Plex(plex, item) => {
                plex_upload_thumb(plex.client.upload_poster(connection, item, image).await?)?;
            }
            Server::Jellyfin(jellyfin) => {
                jellyfin
                    .client
                    .upload_primary(connection, item_id, image)
                    .await?;
            }
            Server::Silo(jellyfin) => {
                jellyfin
                    .client
                    .silo_upload_poster(connection, item_id, image)
                    .await?;
            }
        }
        Ok(())
    }

    /// Put the title's master back on the item as a plain poster, encoded
    /// in the first format the server takes, starting from the one it last
    /// took for this item. A format the server refuses as unsupported moves
    /// on to the next in its row, each at most once.
    async fn upload_master(
        &self,
        connection: &MediaServerConnection,
        server: Server<'_>,
        state: &PosterPushState,
        master: Vec<u8>,
    ) -> AppResult<()> {
        let mut refusal = None;
        for &format in PushServer::of(connection).formats_from(state.pushed_format) {
            let image = self.engine.encode_original(master.clone(), format).await?;
            match self
                .upload_plain(connection, server, &state.provider_item_id, image)
                .await
            {
                Ok(()) => return Ok(()),
                Err(error) if is_format_refusal(&error) => refusal = Some(error),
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
                            title.change_key.to_string(),
                            PosterValues::Title(title.inputs),
                        )
                    })
                    .collect::<Vec<_>>(),
                None if may_have_plex_versions(title.inputs)
                    && (title.rerendered
                        || versions_behind_countdown(states.get(&key), title.change_key)) =>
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
                // the overlay is drawn again or its countdown moves on.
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
                    base: title
                        .base
                        .filter(|_| matches!(values, PosterValues::Title(_))),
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
            let mut state = Self::base_state(connection, &target);
            match self
                .push_plex_one(
                    plex, connection, remembered, &target, copies, writes, &mut state,
                )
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
                    writes.fail_after(state, target.state.as_ref(), &error);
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
    #[allow(clippy::too_many_arguments)]
    async fn push_plex_one(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        writes: &mut Writes,
        state: &mut PosterPushState,
    ) -> AppResult<Option<bool>> {
        let Some(item) = plex.client.item(connection, &target.item_id).await? else {
            // The next catalog scan or version lookup finds its replacement.
            if let Some(state) = target.state.as_ref() {
                writes.forget(state);
            }
            return Ok(None);
        };
        // The upload confirms Plex shows the copy and reads its thumb back.
        let locked = match self
            .push_poster(
                connection,
                remembered,
                Server::Plex(plex, &item),
                item.thumb.as_deref(),
                target,
                copies,
                state,
            )
            .await?
        {
            Pushed::Changed => {
                writes.changed(state.clone());
                return Ok(Some(false));
            }
            Pushed::Uploaded { locked } => locked,
            Pushed::Current => false,
        };
        // `state` already records the upload, so a failed lock leaves the
        // record of what Plex shows, kept pending to lock again. A poster
        // the read-back shows locked is not locked again.
        if !locked {
            plex.client
                .set_poster_locked(connection, &item, true)
                .await?;
        }
        writes.saved.push(state.clone());
        Ok(Some(true))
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
        let versions = super::pass_memo::plex_versions(
            &connection.id,
            name,
            tmdb_id,
            plex.client.find_movie_versions(connection, name, tmdb_id),
        )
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
        let countdown_key = countdown_version(&self.engine.countdown_template());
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
            let input = push_change_key(
                &input_hash(&original_hash, &version_tag, &fields.without_countdown()),
                inputs.countdown,
                &countdown_key,
            );
            items.push((
                version.item.rating_key,
                input,
                PosterValues::Version(fields.template_values()),
            ));
        }
        Ok(items)
    }

    /// Put the poster kept from Plex back on each item and unlock it; a
    /// poster changed in Plex is left as it is, unless Scryer's overlay was
    /// selected there again. Records are removed once done.
    async fn restore_plex(
        &self,
        plex: &PlexPush,
        connection: &MediaServerConnection,
        states: Vec<PosterPushState>,
        writes: &mut Writes,
    ) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        for state in states {
            if !state.may_show_ours() && !state.has_original() {
                writes.done(state);
                continue;
            }
            let restored = async {
                let Some(item) = plex
                    .client
                    .item(connection, &state.provider_item_id)
                    .await?
                else {
                    return Ok(None);
                };
                self.restore_poster(
                    connection,
                    Server::Plex(plex, &item),
                    item.thumb.as_deref(),
                    &state,
                )
                .await
                .map(Some)
            }
            .await;
            match restored {
                Ok(Some(changed)) => {
                    counts.restored += usize::from(changed);
                    writes.done(state);
                }
                // The item left Plex.
                Ok(None) => writes.forget(&state),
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
                    change_key: title.change_key.to_string(),
                    template_svg: title.template_svg,
                    values: PosterValues::Title(title.inputs),
                    base: title.base,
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
                    writes.fail_after(
                        Self::base_state(connection, target),
                        target.state.as_ref(),
                        &error,
                    );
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
                    writes.forget(state);
                }
                continue;
            };
            let mut state = Self::base_state(connection, &target);
            match self
                .push_poster(
                    connection,
                    remembered,
                    Server::Jellyfin(jellyfin),
                    tag.as_deref(),
                    &target,
                    copies,
                    &mut state,
                )
                .await
            {
                Ok(Pushed::Uploaded { .. }) => uploaded.push(state),
                Ok(Pushed::Current) => {
                    writes.saved.push(state);
                    counts.unchanged += 1;
                }
                Ok(Pushed::Changed) => {
                    writes.changed(state);
                    counts.changed_on_server += 1;
                }
                Err(error) => {
                    tracing::warn!(
                        title_id = %target.title_id,
                        connection_id = %connection.id,
                        %error,
                        "poster overlay push failed"
                    );
                    writes.fail_after(state, target.state.as_ref(), &error);
                    counts.failed += 1;
                }
            }
        }
        if uploaded.is_empty() {
            return counts;
        }
        // The upload's answer carries no tag; read the ones the images got.
        // A tag not read keeps the record pending, so the next pass reads
        // the poster and takes its tag.
        let item_ids = uploaded
            .iter()
            .map(|state| state.provider_item_id.clone())
            .collect::<Vec<_>>();
        let tags = jellyfin.client.primary_tags(connection, &item_ids).await;
        for mut state in uploaded {
            match &tags {
                Ok(tags) => match tags.get(&state.provider_item_id).cloned().flatten() {
                    Some(tag) => state.pushed_thumb = Some(tag),
                    None => {
                        state.last_error =
                            Some("the server did not report a tag for the uploaded poster".into());
                    }
                },
                Err(error) => state.last_error = Some(error.to_string()),
            }
            writes.saved.push(state);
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
        // A poster changed on the server is left alone, and a record that
        // never sent anything changed nothing.
        let (live, done): (Vec<_>, Vec<_>) = states.into_iter().partition(|state| {
            !state.changed_on_server && (state.may_show_ours() || state.has_original())
        });
        for state in done {
            writes.done(state);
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
            let Some(tag) = tags.get(&state.provider_item_id) else {
                // The item left the server.
                writes.forget(&state);
                continue;
            };
            let result = self
                .restore_poster(
                    connection,
                    Server::Jellyfin(jellyfin),
                    tag.as_deref(),
                    &state,
                )
                .await;
            match result {
                Ok(changed) => {
                    counts.restored += usize::from(changed);
                    writes.done(state);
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
        // Ids this pass already found absent are not asked about again.
        let candidates = super::pass_memo::silo_unknown(&connection.id, candidates);
        if candidates.is_empty() {
            return resolved;
        }
        match jellyfin.client.silo_existing(connection, &candidates).await {
            Ok(existing) => {
                super::pass_memo::silo_answered(&connection.id, &candidates, &existing);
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
                change_key: title.change_key.to_string(),
                template_svg: title.template_svg,
                values: PosterValues::Title(title.inputs),
                base: title.base,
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
            let mut state = Self::base_state(connection, &target);
            match self
                .push_silo_one(
                    jellyfin, connection, remembered, &target, copies, writes, &mut state,
                )
                .await
            {
                Ok(Some(Pushed::Uploaded { .. })) => counts.pushed += 1,
                Ok(Some(Pushed::Current)) => counts.unchanged += 1,
                Ok(Some(Pushed::Changed)) => counts.changed_on_server += 1,
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(
                        title_id = %target.title_id,
                        connection_id = %connection.id,
                        %error,
                        "poster overlay push to Silo failed"
                    );
                    writes.fail_after(state, target.state.as_ref(), &error);
                    counts.failed += 1;
                }
            }
        }
        counts
    }

    /// `None` when the title is no longer in Silo.
    #[allow(clippy::too_many_arguments)]
    async fn push_silo_one(
        &self,
        jellyfin: &JellyfinPush,
        connection: &MediaServerConnection,
        remembered: &mut Option<PushImageFormat>,
        target: &Target<'_>,
        copies: &mut PushCopies,
        writes: &mut Writes,
        state: &mut PosterPushState,
    ) -> AppResult<Option<Pushed>> {
        let Some(thumbhash) = jellyfin
            .client
            .silo_poster_thumbhash(connection, &target.item_id)
            .await?
        else {
            if let Some(state) = target.state.as_ref() {
                writes.forget(state);
            }
            return Ok(None);
        };
        let pushed = self
            .push_poster(
                connection,
                remembered,
                Server::Silo(jellyfin),
                thumbhash.as_deref(),
                target,
                copies,
                state,
            )
            .await?;
        match pushed {
            Pushed::Changed => writes.changed(state.clone()),
            // A thumbhash not read back keeps the record pending, so the
            // next pass reads the poster and takes its thumbhash.
            Pushed::Uploaded { .. } if state.pushed_thumb.is_none() => {
                state.last_error =
                    Some("Silo did not report a thumbhash for the uploaded poster".into());
                writes.saved.push(state.clone());
            }
            Pushed::Uploaded { .. } | Pushed::Current => writes.saved.push(state.clone()),
        }
        Ok(Some(pushed))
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
            // A poster changed on the server is left alone, and a record
            // that never sent anything changed nothing.
            if state.changed_on_server || (!state.may_show_ours() && !state.has_original()) {
                writes.done(state);
                continue;
            }
            let result = async {
                let Some(shown) = jellyfin
                    .client
                    .silo_poster_thumbhash(connection, &state.provider_item_id)
                    .await?
                else {
                    return Ok(None);
                };
                self.restore_poster(connection, Server::Silo(jellyfin), shown.as_deref(), &state)
                    .await
                    .map(Some)
            }
            .await;
            match result {
                Ok(Some(changed)) => {
                    counts.restored += usize::from(changed);
                    writes.done(state);
                }
                // The title left Silo.
                Ok(None) => writes.forget(&state),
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
            self.restore_on(reachable, page, &mut counts).await;
        }
        counts
    }

    /// Put originals back on every item pushed for `title_ids`, on every
    /// connection Scryer can reach, whatever its push switch. Each record is
    /// removed once restored.
    pub(super) async fn restore_titles(&self, title_ids: &[String]) -> PosterPushCounts {
        let mut counts = PosterPushCounts::default();
        let Some(media_servers) = self.media_servers.as_ref() else {
            return counts;
        };
        let states = match self.repository.list_push_states_for_titles(title_ids).await {
            Ok(states) => states,
            Err(error) => {
                tracing::warn!(%error, "could not read poster pushes to restore");
                counts.failed += 1;
                return counts;
            }
        };
        if states.is_empty() {
            return counts;
        }
        let reachable = match media_servers.list(None).await {
            Ok(list) => list
                .into_iter()
                .filter(|connection| self.can_push_to(connection))
                .map(|connection| (connection.id.clone(), connection))
                .collect::<HashMap<_, _>>(),
            Err(error) => {
                tracing::warn!(%error, "could not read connections to restore posters on");
                counts.failed += 1;
                return counts;
            }
        };
        self.restore_on(&reachable, states, &mut counts).await;
        counts
    }

    /// Restore `states` on the `reachable` connections they belong to and
    /// record the outcome; records of other connections are left.
    async fn restore_on(
        &self,
        reachable: &HashMap<String, MediaServerConnection>,
        states: Vec<PosterPushState>,
        counts: &mut PosterPushCounts,
    ) {
        let mut by_connection: HashMap<String, Vec<PosterPushState>> = HashMap::new();
        for state in states {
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
        self.flush(writes, counts).await;
    }

    /// Before `connection` is deleted, put back every title poster Scryer
    /// pushed to it, where Scryer can reach it. Returns how many records
    /// could not be restored; their kept posters stay on disk and their
    /// records go with the connection.
    pub async fn restore_posters_before_delete(&self, connection: &MediaServerConnection) -> usize {
        let reachable = self.can_push_to(connection);
        let mut counts = PosterPushCounts::default();
        let mut left = 0;
        let mut after: Option<(String, String)> = None;
        loop {
            let page = match self
                .repository
                .list_push_states_for_connection(
                    &connection.id,
                    after.as_ref().map(|(t, i)| (t.as_str(), i.as_str())),
                    OVERLAY_PASS_PAGE,
                )
                .await
            {
                Ok(page) => page,
                Err(error) => {
                    tracing::warn!(connection_id = %connection.id, %error, "could not list poster pushes to restore");
                    left += 1;
                    break;
                }
            };
            let Some(last) = page.last() else {
                break;
            };
            after = Some((last.title_id.clone(), last.provider_item_id.clone()));
            let size = page.len();
            if !reachable {
                left += size;
                continue;
            }
            let mut writes = Writes::default();
            counts.merge(self.restore_states(connection, page, &mut writes).await);
            let written = writes.deleted.len();
            let before = counts.failed;
            self.flush(writes, &mut counts).await;
            left += if counts.failed > before {
                size
            } else {
                size - written
            };
        }
        if counts.restored > 0 {
            tracing::info!(
                connection_id = %connection.id,
                restored = counts.restored,
                "restored posters before deleting a media server connection"
            );
        }
        if left > 0 {
            tracing::warn!(
                connection_id = %connection.id,
                connection = %connection.display_name,
                posters = left,
                "posters on a deleted media server connection could not be restored"
            );
        }
        left
    }

    /// After `connection` is deleted and its posters and images were put
    /// back where they could be, remove every image kept from its server.
    /// A failure is logged and never fails the delete.
    pub async fn remove_captures_after_delete(&self, connection: &MediaServerConnection) {
        if let Err(error) = self.engine.remove_connection_captures(&connection.id).await {
            tracing::warn!(connection_id = %connection.id, %error, "could not remove the images kept from a deleted media server connection");
        }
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
