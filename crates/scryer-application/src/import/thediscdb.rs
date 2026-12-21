//! TheDiscDB lookup: which title of a Blu-ray is the film.
//!
//! The answer is evidence for the title choice only. It never names a path,
//! and a record for a different movie is ignored rather than trusted. A
//! failure of any kind leaves the import where it would be with the lookup
//! off.

use crate::ports::{
    DiscDbItemKind, DiscDbLookup, DiscDbMediaKind, DiscDbOutage, DiscDbRecord, DiscDbTitle,
};
use async_trait::async_trait;
use scryer_outbound_http::{
    HostRpsProfile, OutboundHttpClient, RateLimitRegistry, RequestPolicy, RetryMode,
    no_redirect_reqwest_client,
};
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// Production base URL of TheDiscDB.
pub const THEDISCDB_BASE_URL: &str = "https://thediscdb.com";

/// Whole-call ceiling. The lookup is a best-effort side question; an import
/// must never wait on it.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

/// A record lists every title of a disc with its chapters and tracks.
const BODY_CAP_BYTES: usize = 1024 * 1024;

/// More titles than any disc has; a longer list is not a disc record.
const MAX_TITLES: usize = 4096;

/// The longest item name kept; a longer one is not a title's name.
const MAX_NAME_CHARS: usize = 256;

static RATE_LIMITS: LazyLock<RateLimitRegistry> = LazyLock::new(RateLimitRegistry::new);

/// TheDiscDB's key for a Blu-ray: MD5 over the sizes of the `.m2ts` files
/// directly under `BDMV/STREAM`, ordered by name, each as eight little-endian
/// bytes, written as 32 upper-case hex digits.
///
/// The service defines this key, so it is MD5 and not the content hash Scryer
/// uses for its own purposes. `clips` is each clip's file name and size.
#[cfg(any(feature = "runtime-media-analysis", test))]
// External contract: TheDiscDB keys its records by this MD5.
#[allow(clippy::disallowed_types)]
pub(crate) fn content_hash(clips: &[(String, u64)]) -> String {
    let mut clips: Vec<&(String, u64)> = clips
        .iter()
        .filter(|(name, _)| {
            name.rsplit_once('.')
                .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("m2ts"))
        })
        .collect();
    clips.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    use md5::Digest as _;
    let mut digest = md5::Md5::new();
    for (_, size) in clips {
        digest.update(size.to_le_bytes());
    }
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

/// The film's title in `record`, for a movie known by `tmdb_id` or `imdb_id`.
///
/// `None` unless the record is for that movie, names exactly one main movie
/// title, and that title's playlist, clips and length can all be read.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) fn main_title(
    record: &DiscDbRecord,
    tmdb_id: Option<&str>,
    imdb_id: Option<&str>,
) -> Option<crate::media::disc_selection::LookedUpTitle> {
    if !record_is_for(record, tmdb_id, imdb_id) {
        return None;
    }
    let mut main = record
        .titles
        .iter()
        .filter(|title| title.item_kind == Some(DiscDbItemKind::MainMovie));
    let title = main.next()?;
    if main.next().is_some() {
        return None;
    }
    let (playlist, extension) = title.source_file.as_deref()?.trim().rsplit_once('.')?;
    if !extension.eq_ignore_ascii_case("mpls") {
        return None;
    }
    let number = |text: &str| digits(text, 5);
    let clips = clip_list(title.segment_map.as_deref()?)?;
    let mut seconds = 0_u32;
    let mut parts = 0;
    for part in title.duration.as_deref()?.split(':') {
        parts += 1;
        seconds = seconds.checked_mul(60)?.checked_add(number(part)?)?;
    }
    if parts != 3 {
        return None;
    }
    Some(crate::media::disc_selection::LookedUpTitle {
        title_id: format!("{:05}", number(playlist)?),
        clips,
        duration_seconds: f64::from(seconds),
    })
}

/// Whether `record` is for the film or series Scryer knows by `tmdb_id` or
/// `imdb_id`: either id, when both sides have it, matches.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn record_is_for(record: &DiscDbRecord, tmdb_id: Option<&str>, imdb_id: Option<&str>) -> bool {
    let same = |known: Option<&str>, found: &Option<String>| {
        known
            .map(str::trim)
            .filter(|known| !known.is_empty())
            .zip(found.as_deref().map(str::trim))
            .is_some_and(|(known, found)| known.eq_ignore_ascii_case(found))
    };
    same(tmdb_id, &record.tmdb_id) || same(imdb_id, &record.imdb_id)
}

/// `text` as a number of at most `width` decimal digits.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn digits(text: &str, width: usize) -> Option<u32> {
    let text = text.trim();
    (!text.is_empty() && text.len() <= width && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse::<u32>().ok())
        .flatten()
}

/// A segment map, `10,11`, as its clip numbers.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn clip_list(map: &str) -> Option<Vec<u32>> {
    map.split(',')
        .map(|clip| digits(clip, 5))
        .collect::<Option<Vec<u32>>>()
}

/// The playlist number a record title was read from: `00101.mpls`, or
/// `00101.mpls(3)` for a title the database's reader split from it.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn source_playlist(source_file: &str) -> Option<u32> {
    let source = source_file.trim();
    let source = match source.strip_suffix(')') {
        Some(split) => {
            let (source, split) = split.rsplit_once('(')?;
            digits(split, 3)?;
            source
        }
        None => source,
    };
    let (playlist, extension) = source.rsplit_once('.')?;
    if !extension.eq_ignore_ascii_case("mpls") {
        return None;
    }
    digits(playlist, 5)
}

/// The clip numbers a disc title plays, from its segments' clip files.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn title_clips(title: &scryer_media_types::DiscTitle) -> Option<Vec<u32>> {
    title
        .segments
        .iter()
        .map(|segment| {
            let name = segment.path.rsplit(['/', '\\']).next()?;
            let (clip, extension) = name.rsplit_once('.')?;
            extension
                .eq_ignore_ascii_case("m2ts")
                .then(|| digits(clip, 5))
                .flatten()
        })
        .collect()
}

/// The disc title a record title names. The record's playlist picks the
/// family: the disc title that is that playlist (by id or alias) and the
/// titles the disc reader made of its items. The one member playing exactly
/// the record's clips, in order, is the answer; none or several is `None`.
/// A split number in the source file is never read as a part number.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn disc_title_of<'a>(
    disc: &'a scryer_media_types::DiscMetadata,
    title: &DiscDbTitle,
) -> Option<&'a scryer_media_types::DiscTitle> {
    let playlist = format!("{:05}", source_playlist(title.source_file.as_deref()?)?);
    let clips = clip_list(title.segment_map.as_deref()?)?;
    let head = disc
        .titles
        .iter()
        .find(|each| each.id == playlist || each.aliases.iter().any(|alias| *alias == playlist))?;
    let members = disc.titles.iter().filter(|each| {
        each.id == head.id
            || each
                .part_of
                .as_ref()
                .is_some_and(|part| part.title_id == head.id)
    });
    let mut found = None;
    for member in members {
        if title_clips(member).is_some_and(|played| played == clips) {
            if found.is_some() {
                return None;
            }
            found = Some(member);
        }
    }
    found
}

/// One episode a record suggests for a disc title.
#[cfg(any(feature = "runtime-media-analysis", test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EpisodeSuggestion {
    pub(crate) title_id: String,
    pub(crate) season: u32,
    pub(crate) episode: u32,
    /// The record's name for the episode; `None` when it gives none, or
    /// gives the disc title two different names.
    pub(crate) name: Option<String>,
}

/// The episodes `record` suggests for the titles of `disc`, in disc title
/// order, for a series known by `tmdb_id` or `imdb_id`.
///
/// `None` unless the record is a series record for that series. Only episode
/// titles with a season and an episode number count, each placed on the
/// disc title [`disc_title_of`] confirms. Conflicts are dropped, never
/// settled: an episode suggested for two disc titles, and a disc title
/// given two different episodes, get no suggestion.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) fn episode_suggestions(
    record: &DiscDbRecord,
    disc: &scryer_media_types::DiscMetadata,
    tmdb_id: Option<&str>,
    imdb_id: Option<&str>,
) -> Option<Vec<EpisodeSuggestion>> {
    use std::collections::{HashMap, HashSet};
    if record.media_kind != DiscDbMediaKind::Series || !record_is_for(record, tmdb_id, imdb_id) {
        return None;
    }
    // Disc title id -> its episode and the record's name for it, or `None`
    // once two episodes disagree. Two different names leave no name.
    type Numbered<'a> = Option<((u32, u32), Option<&'a str>)>;
    let mut by_title: HashMap<&str, Numbered<'_>> = HashMap::new();
    for title in &record.titles {
        if title.item_kind != Some(DiscDbItemKind::Episode) {
            continue;
        }
        let (Some(season), Some(episode)) = (title.season, title.episode) else {
            continue;
        };
        let Some(found) = disc_title_of(disc, title) else {
            continue;
        };
        let name = title
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty());
        by_title
            .entry(found.id.as_str())
            .and_modify(|known| match known {
                Some((pair, known_name)) if *pair == (season, episode) => {
                    if *known_name != name {
                        *known_name = None;
                    }
                }
                _ => *known = None,
            })
            .or_insert(Some(((season, episode), name)));
    }
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    let mut twice: HashSet<(u32, u32)> = HashSet::new();
    for (pair, _) in by_title.values().flatten() {
        if !seen.insert(*pair) {
            twice.insert(*pair);
        }
    }
    Some(
        disc.titles
            .iter()
            .filter_map(|title| {
                let ((season, episode), name) = (*by_title.get(title.id.as_str())?)?;
                (!twice.contains(&(season, episode))).then(|| EpisodeSuggestion {
                    title_id: title.id.clone(),
                    season,
                    episode,
                    name: name.map(str::to_owned),
                })
            })
            .collect(),
    )
}

/// The ids TheDiscDB records are matched on, as Scryer holds them for
/// `title`: its TMDB id of the title's own kind (an anime series can also
/// hold a film's `tmdb:movie` id, numbered apart) and its IMDb id.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) fn lookup_ids(title: &scryer_domain::Title) -> (Option<&str>, Option<&str>) {
    let external = |source: &str| {
        title
            .external_ids
            .iter()
            .find(|id| {
                id.source.eq_ignore_ascii_case(source)
                    && crate::normalize::external_id_kind_fits_facet(id, &title.facet)
            })
            .map(|id| id.value.as_str())
    };
    (
        external("tmdb"),
        external("imdb").or(title.imdb_id.as_deref()),
    )
}

/// The database's class of a title, as text, converted once.
fn item_kind(text: &str) -> DiscDbItemKind {
    match text.trim() {
        "MainMovie" => DiscDbItemKind::MainMovie,
        "Episode" => DiscDbItemKind::Episode,
        "Extra" => DiscDbItemKind::Extra,
        "Trailer" => DiscDbItemKind::Trailer,
        "DeletedScene" => DiscDbItemKind::DeletedScene,
        _ => DiscDbItemKind::Unknown,
    }
}

/// The database's kind of record, as text, converted once.
fn media_kind(text: &str) -> DiscDbMediaKind {
    match text.trim() {
        "Movie" => DiscDbMediaKind::Movie,
        "Series" => DiscDbMediaKind::Series,
        _ => DiscDbMediaKind::Unknown,
    }
}

/// A season or episode number, written as text or as a number.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ResponseNumber {
    Text(String),
    Number(u64),
}

impl ResponseNumber {
    fn value(&self) -> Option<u32> {
        match self {
            Self::Text(text) => {
                let text = text.trim();
                (!text.is_empty() && text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| text.parse().ok())
                    .flatten()
            }
            Self::Number(number) => u32::try_from(*number).ok().filter(|n| *n <= 9999),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(default)]
    content_hash: Option<String>,
    #[serde(default)]
    media: Option<ResponseMedia>,
    #[serde(default)]
    titles: Vec<ResponseTitle>,
}

#[derive(Debug, Deserialize)]
struct ResponseMedia {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    external_ids: Option<ResponseExternalIds>,
}

#[derive(Debug, Deserialize)]
struct ResponseExternalIds {
    #[serde(default)]
    tmdb: Option<String>,
    #[serde(default)]
    imdb: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ResponseTitle {
    #[serde(default)]
    source_file: Option<String>,
    #[serde(default)]
    segment_map: Option<String>,
    #[serde(default)]
    duration: Option<String>,
    #[serde(default)]
    item: Option<ResponseItem>,
}

#[derive(Debug, Deserialize)]
struct ResponseItem {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    season: Option<ResponseNumber>,
    #[serde(default)]
    episode: Option<ResponseNumber>,
}

/// TheDiscDB adapter for [`DiscDbLookup`]: a no-redirect client, its own
/// rate-limit registry, no retry, one 1 rps lane for the host and a hard
/// whole-call timeout.
pub struct TheDiscDbHttpLookup {
    base_url: reqwest::Url,
    client: OutboundHttpClient,
}

impl TheDiscDbHttpLookup {
    pub fn new(base_url: reqwest::Url) -> Self {
        Self::with_rate_limits(base_url, RATE_LIMITS.clone())
    }

    /// A lookup with its own rate-limit registry, for tests: on the shared
    /// one, parallel cases contend for a single one-request bucket and the
    /// losers fail as outages.
    pub fn with_rate_limits(base_url: reqwest::Url, rate_limits: RateLimitRegistry) -> Self {
        Self {
            base_url,
            client: OutboundHttpClient::new(no_redirect_reqwest_client(), rate_limits),
        }
    }
}

#[async_trait]
impl DiscDbLookup for TheDiscDbHttpLookup {
    async fn lookup(&self, content_hash: &str) -> Result<Option<DiscDbRecord>, DiscDbOutage> {
        if content_hash.len() != 32 || !content_hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Ok(None);
        }
        let mut url = self.base_url.clone();
        {
            let Ok(mut segments) = url.path_segments_mut() else {
                tracing::debug!("TheDiscDB base URL cannot carry path segments");
                return Ok(None);
            };
            segments.pop_if_empty();
            segments.extend(["api", "dischash", content_hash]);
        }
        let deadline = tokio::time::Instant::now() + REQUEST_TIMEOUT;
        let policy = RequestPolicy::new("thediscdb", "thediscdb-dischash", RetryMode::NoRetry)
            .without_redirects()
            .with_host_rps_limit("thediscdb", HostRpsProfile::limited(1.0, 1));
        let request_url = url.clone();
        let send = self
            .client
            .send(policy, || self.client.client().get(request_url.clone()));
        let response = match tokio::time::timeout_at(deadline, send).await {
            Err(_) => {
                tracing::debug!(%url, "TheDiscDB lookup timed out");
                return Err(DiscDbOutage);
            }
            Ok(Err(error)) => {
                tracing::debug!(%url, %error, "TheDiscDB lookup transport failure");
                return Err(DiscDbOutage);
            }
            Ok(Ok(response)) => response,
        };
        let status = response.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
            tracing::debug!(%url, %status, "TheDiscDB lookup outage status");
            return Err(DiscDbOutage);
        }
        if !status.is_success() {
            // 404 is the service's answer for a disc it does not know.
            tracing::debug!(%url, %status, "TheDiscDB has no record for this disc");
            return Ok(None);
        }

        let mut body: Vec<u8> = Vec::new();
        let mut stream = response.bytes_stream();
        loop {
            let chunk = match tokio::time::timeout_at(deadline, {
                use futures_util::StreamExt;
                stream.next()
            })
            .await
            {
                Err(_) => {
                    tracing::debug!(%url, "TheDiscDB body read timed out");
                    return Err(DiscDbOutage);
                }
                Ok(None) => break,
                Ok(Some(Err(error))) => {
                    tracing::debug!(%url, %error, "TheDiscDB body read failed");
                    return Err(DiscDbOutage);
                }
                Ok(Some(Ok(chunk))) => chunk,
            };
            if body.len().saturating_add(chunk.len()) > BODY_CAP_BYTES {
                tracing::debug!(%url, "TheDiscDB response exceeded the body cap");
                return Ok(None);
            }
            body.extend_from_slice(&chunk);
        }
        let parsed = match serde_json::from_slice::<Response>(&body) {
            Ok(parsed) => parsed,
            Err(error) => {
                tracing::debug!(%url, %error, "TheDiscDB response was not the expected JSON");
                return Ok(None);
            }
        };
        // The record must be the one asked for.
        let echoed = parsed
            .content_hash
            .as_deref()
            .is_some_and(|echoed| echoed.trim().eq_ignore_ascii_case(content_hash));
        if !echoed || parsed.titles.len() > MAX_TITLES {
            tracing::debug!(%url, "TheDiscDB answered for a different disc");
            return Ok(None);
        }
        let kind = parsed
            .media
            .as_ref()
            .and_then(|media| media.kind.as_deref())
            .map_or(DiscDbMediaKind::Unknown, media_kind);
        let ids = parsed.media.and_then(|media| media.external_ids);
        Ok(Some(DiscDbRecord {
            tmdb_id: ids.as_ref().and_then(|ids| ids.tmdb.clone()),
            imdb_id: ids.and_then(|ids| ids.imdb),
            media_kind: kind,
            titles: parsed
                .titles
                .into_iter()
                .map(|title| {
                    let item = title.item;
                    DiscDbTitle {
                        item_kind: item
                            .as_ref()
                            .and_then(|item| item.kind.as_deref())
                            .map(item_kind),
                        season: item.as_ref().and_then(|item| item.season.as_ref()?.value()),
                        episode: item
                            .as_ref()
                            .and_then(|item| item.episode.as_ref()?.value()),
                        name: item
                            .and_then(|item| item.title)
                            .filter(|name| name.chars().count() <= MAX_NAME_CHARS),
                        source_file: title.source_file,
                        segment_map: title.segment_map,
                        duration: title.duration,
                    }
                })
                .collect(),
        }))
    }
}

/// How long an answer is reused. A record changes rarely; a disc the service
/// did not know may be added later.
const ANSWER_TTL: Duration = Duration::from_secs(6 * 60 * 60);

/// The most answers kept. Records are small, and a download holds few discs.
const ANSWER_CAPACITY: usize = 64;

/// A [`DiscDbLookup`] that keeps each answer for [`ANSWER_TTL`] and asks once
/// for concurrent lookups of one disc. An outage is never kept: the next
/// lookup asks again.
pub(crate) struct CachedDiscDbLookup {
    inner: std::sync::Arc<dyn DiscDbLookup>,
    answers: std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<CachedAnswer>>>,
}

#[derive(Default)]
struct CachedAnswer {
    answer: tokio::sync::OnceCell<(tokio::time::Instant, Option<DiscDbRecord>)>,
}

impl CachedAnswer {
    fn expired(&self, now: tokio::time::Instant) -> bool {
        self.answer
            .get()
            .is_some_and(|(at, _)| now.duration_since(*at) >= ANSWER_TTL)
    }
}

impl CachedDiscDbLookup {
    pub(crate) fn new(inner: std::sync::Arc<dyn DiscDbLookup>) -> Self {
        Self {
            inner,
            answers: Default::default(),
        }
    }

    fn entry(&self, key: &str) -> std::sync::Arc<CachedAnswer> {
        let now = tokio::time::Instant::now();
        let mut answers = self
            .answers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if answers.get(key).is_some_and(|entry| entry.expired(now)) {
            answers.remove(key);
        }
        if !answers.contains_key(key) && answers.len() >= ANSWER_CAPACITY {
            answers.retain(|_, entry| !entry.expired(now));
            if answers.len() >= ANSWER_CAPACITY {
                // The oldest answer goes; a lookup still in flight stays.
                let oldest = answers
                    .iter()
                    .filter_map(|(key, entry)| entry.answer.get().map(|(at, _)| (*at, key)))
                    .min()
                    .map(|(_, key)| key.clone());
                if let Some(oldest) = oldest {
                    answers.remove(&oldest);
                }
            }
        }
        answers.entry(key.to_owned()).or_default().clone()
    }
}

#[async_trait]
impl DiscDbLookup for CachedDiscDbLookup {
    async fn lookup(&self, content_hash: &str) -> Result<Option<DiscDbRecord>, DiscDbOutage> {
        let entry = self.entry(&content_hash.to_ascii_uppercase());
        entry
            .answer
            .get_or_try_init(|| async {
                let record = self.inner.lookup(content_hash).await?;
                Ok((tokio::time::Instant::now(), record))
            })
            .await
            .map(|(_, record)| record.clone())
    }
}

#[cfg(test)]
#[path = "thediscdb_tests.rs"]
mod tests;
