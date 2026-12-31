//! The listing facts about a release that user rules read, frozen at the
//! moment Scryer evaluated the release for grab.
//!
//! Scoring a release in any lane (grab, import, upgrade) must see the same
//! listing inputs, and a live listing can change or vanish after the grab. So
//! the values are captured once from the search result, persisted with the
//! submission, copied to the media row, and read back from this snapshot; they
//! are never re-read from an indexer.
//!
//! A snapshot never holds a secret. The indexer `extra` map can carry an
//! archive password, magnet and comment links with a tracker passkey, and
//! other key- or token-bearing values; those entries are dropped both when a
//! snapshot is captured and when a stored one is read, because the snapshot
//! is persisted on several rows and shown to anyone who can view the library.
//! The `password_protected` flag stays: it is a boolean fact, not a secret.
//!
//! Everything here is pure: capture, bounding and age computation take the
//! current time as an argument and never read the clock.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::tracker_torrent::listed_tracker_torrent;

/// Serialization format version written into every persisted snapshot.
const SNAPSHOT_FORMAT_VERSION: u64 = 1;

/// Most keys a snapshot keeps from the indexer's `extra` map.
const MAX_EXTRA_KEYS: usize = 64;

/// Largest compact-JSON size, in bytes, of the kept `extra` map.
const MAX_EXTRA_SERIALIZED_BYTES: usize = 8 * 1024;

/// Most entries a snapshot keeps from the indexer's language list.
const MAX_INDEXER_LANGUAGES: usize = 32;

/// Longest single indexer language entry, in bytes after trimming.
const MAX_INDEXER_LANGUAGE_BYTES: usize = 64;

/// Listing facts about a release as the indexer reported them at the moment
/// Scryer evaluated it for grab. Frozen: captured once, persisted with the
/// submission, copied to the media row, never re-read from a live listing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ReleaseListingSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grab_scoring: Option<scryer_domain::GrabScoringSnapshot>,
    /// Normalized download protocol at capture; never inferred from a media file.
    #[serde(default)]
    pub protocol: Option<scryer_rules::ReleaseProtocol>,
    /// Publish time as the indexer gave it (trimmed). Only kept when it parses.
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub thumbs_up: Option<i32>,
    #[serde(default)]
    pub thumbs_down: Option<i32>,
    #[serde(default)]
    pub is_password_protected: Option<bool>,
    /// Empty when the indexer reported none. Bounded by
    /// [`bounded_indexer_languages`].
    #[serde(default, deserialize_with = "null_as_default")]
    pub indexer_languages: Vec<String>,
    /// BitTorrent v1 info hash as 40 lowercase hex digits, see
    /// [`v1_info_hash`]. Taken at capture because the magnet link that may be
    /// its only source is dropped from `extra` as a secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
    /// The torrent the listing's links name on a known tracker. Taken at
    /// capture because the links themselves can carry a passkey and are never
    /// kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker_torrent: Option<scryer_rules::TrackerTorrent>,
    /// Indexer-specific scalars, bounded by [`bounded_extra`].
    #[serde(default, deserialize_with = "null_as_default")]
    pub extra: BTreeMap<String, Value>,
    pub captured_at: DateTime<Utc>,
}

/// Reads JSON `null` as the type's default, so one null collection does not
/// make the whole stored snapshot unreadable.
fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// On-the-wire shape: the format version first, then the snapshot's fields in
/// declaration order.
#[derive(Serialize)]
struct VersionedSnapshotRef<'a> {
    v: u64,
    #[serde(flatten)]
    snapshot: &'a ReleaseListingSnapshot,
}

impl ReleaseListingSnapshot {
    /// Capture the listing facts from a search result.
    pub(crate) fn capture_from_search_result(
        result: &crate::IndexerSearchResult,
        now: DateTime<Utc>,
    ) -> Self {
        let is_password_protected = result
            .extra
            .get("password_protected")
            .and_then(Value::as_bool)
            .or_else(|| password_protection_hint(result.password_hint.as_deref()));
        Self {
            published_at: parseable_published_at(result.published_at.as_deref()),
            protocol: result
                .source_kind
                .and_then(|kind| scryer_rules::ReleaseProtocol::parse(kind.protocol_family())),
            grab_scoring: None,
            thumbs_up: result.thumbs_up,
            thumbs_down: result.thumbs_down,
            is_password_protected,
            indexer_languages: bounded_indexer_languages(result.indexer_languages.iter().flatten()),
            info_hash: listed_info_hash(result),
            tracker_torrent: listed_tracker_torrent([
                result.info_url.as_deref(),
                result.guid.as_deref(),
            ]),
            extra: bounded_extra(&result.extra),
            captured_at: now,
        }
    }

    /// The persisted form of [`Self::capture_from_search_result`], shaped for
    /// the `release_listing_json` column of a submission or pending row.
    pub(crate) fn capture_json_from_search_result(
        result: &crate::IndexerSearchResult,
        now: DateTime<Utc>,
    ) -> Option<String> {
        Some(Self::capture_from_search_result(result, now).to_json_string())
    }

    /// The snapshot a search or RSS candidate is scored with, at the lane's
    /// `now`. A candidate that already carries a snapshot (a replayed pending
    /// row, or a result scored before) keeps those frozen facts; a fresh
    /// listing is captured. Either way `captured_at` is `now`, the instant its
    /// age was measured at, so a grab that persists this snapshot anchors
    /// every later read on the same instant the grab scored.
    pub(crate) fn for_scoring(result: &crate::IndexerSearchResult, now: DateTime<Utc>) -> Self {
        match result
            .release_listing_json
            .as_deref()
            .and_then(Self::from_json_str)
        {
            Some(frozen) => frozen.stamped_at(now),
            None => Self::capture_from_search_result(result, now),
        }
    }

    /// The persisted snapshot a grab or park of a search or RSS candidate
    /// carries: the one its scoring pass attached, so what is stored is what
    /// was scored. A candidate no scoring pass has seen is captured at `now`.
    pub(crate) fn json_for_candidate(
        result: &crate::IndexerSearchResult,
        now: DateTime<Utc>,
    ) -> Option<String> {
        result
            .release_listing_json
            .clone()
            .or_else(|| Self::capture_json_from_search_result(result, now))
    }

    /// The snapshot a grab from a persisted pending row carries. A grab is the
    /// instant age is anchored at from then on, so the row's frozen facts are
    /// re-stamped with `captured_at = now`. A row without a readable snapshot
    /// (written before snapshots were stored) gets a best-effort capture.
    pub(crate) fn json_for_pending_release(
        release: &crate::PendingRelease,
        now: DateTime<Utc>,
    ) -> Option<String> {
        let snapshot = release
            .release_listing_json
            .as_deref()
            .and_then(Self::from_json_str)
            .map(|frozen| frozen.stamped_at(now))
            .unwrap_or_else(|| Self::capture_from_pending_release(release, now));
        Some(snapshot.to_json_string())
    }

    /// The same listing facts, captured at `at`.
    fn stamped_at(self, at: DateTime<Utc>) -> Self {
        Self {
            captured_at: at,
            ..self
        }
    }

    /// Best-effort snapshot for a pending release that has no persisted one.
    /// A pending row keeps only its publish time, its info hash, its guid and
    /// its normalized `source_password`. The password is a literal secret; indexer protection flags
    /// have already been handled at the provider boundary. A nonblank value
    /// implies protection, including values such as `1` and `false`.
    pub(crate) fn capture_from_pending_release(
        release: &crate::PendingRelease,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            published_at: parseable_published_at(release.published_at.as_deref()),
            protocol: release
                .source_kind
                .and_then(|kind| scryer_rules::ReleaseProtocol::parse(kind.protocol_family())),
            grab_scoring: None,
            thumbs_up: None,
            thumbs_down: None,
            is_password_protected: password_protection_hint(release.source_password.as_deref()),
            indexer_languages: Vec::new(),
            info_hash: release.info_hash.as_deref().and_then(v1_info_hash),
            tracker_torrent: listed_tracker_torrent([release.release_guid.as_deref()]),
            extra: BTreeMap::new(),
            captured_at: now,
        }
    }

    /// Whole days from publish to `anchor`, clamped at zero. `None` when the
    /// publish time is unknown. The caller chooses the anchor; this never reads
    /// the clock.
    pub(crate) fn age_days(&self, anchor: DateTime<Utc>) -> Option<i64> {
        let published = crate::quality_profile::parse_published_at(self.published_at.as_deref()?)?;
        Some((anchor - published).num_days().max(0))
    }

    /// Compact JSON carrying a `"v"` format tag.
    pub(crate) fn to_json_string(&self) -> String {
        scryer_codec::json::to_string(&VersionedSnapshotRef {
            v: SNAPSHOT_FORMAT_VERSION,
            snapshot: self,
        })
        .expect("a release listing snapshot always serializes")
    }

    /// Read a snapshot written by [`Self::to_json_string`]. Unknown fields are
    /// ignored, a missing `"v"` is read as the current version, and a `null`
    /// `indexer_languages` or `extra` reads as empty. The stored `extra` and
    /// `indexer_languages` are bounded again with [`bounded_extra`] and
    /// [`bounded_indexer_languages`], so a row from any writer cannot carry
    /// nested values or an oversized map or list into rule input. Anything
    /// unreadable — malformed JSON, a missing `captured_at`, a mistyped field or
    /// a version this build does not know — yields `None`.
    pub(crate) fn from_json_str(raw: &str) -> Option<Self> {
        let stored = scryer_codec::json::from_str::<StoredSnapshot>(raw).ok()?;
        if let Some(StoredVersion::Other) = stored.v {
            return None;
        }
        // Only snapshots without the dedicated field may use retained metadata.
        // An explicit null is a frozen unknown, even if extras disagree.
        let protocol = match stored.protocol {
            Some(explicit) => explicit,
            None => stored
                .extra
                .get("protocol")
                .and_then(Value::as_str)
                .and_then(scryer_rules::ReleaseProtocol::parse),
        };
        let extra = bound_extra_entries(stored.extra);
        // Snapshots written before the dedicated field kept an announced hash
        // only among the indexer's own attributes.
        let info_hash = stored
            .info_hash
            .as_deref()
            .or_else(|| extra.get("info_hash").and_then(Value::as_str))
            .and_then(v1_info_hash);
        Some(Self {
            grab_scoring: stored.grab_scoring,
            protocol,
            published_at: stored.published_at,
            thumbs_up: stored.thumbs_up,
            thumbs_down: stored.thumbs_down,
            is_password_protected: stored.is_password_protected,
            indexer_languages: bounded_indexer_languages(&stored.indexer_languages),
            info_hash,
            tracker_torrent: stored.tracker_torrent.and_then(StoredTorrent::known),
            extra,
            captured_at: stored.captured_at,
        })
    }
}

/// A persisted snapshot as stored: the snapshot's fields beside the format
/// tag, with the protocol read leniently (see [`ReleaseListingSnapshot::from_json_str`]).
#[derive(Deserialize)]
struct StoredSnapshot {
    /// `None` when absent.
    #[serde(default, deserialize_with = "present_version")]
    v: Option<StoredVersion>,
    #[serde(default)]
    grab_scoring: Option<scryer_domain::GrabScoringSnapshot>,
    /// `None` when absent; `Some(None)` when present but not a known
    /// protocol name (`null` included).
    #[serde(default, deserialize_with = "present_protocol")]
    protocol: Option<Option<scryer_rules::ReleaseProtocol>>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    thumbs_up: Option<i32>,
    #[serde(default)]
    thumbs_down: Option<i32>,
    #[serde(default)]
    is_password_protected: Option<bool>,
    #[serde(default, deserialize_with = "null_as_default")]
    indexer_languages: Vec<String>,
    #[serde(default)]
    info_hash: Option<String>,
    #[serde(default)]
    tracker_torrent: Option<StoredTorrent>,
    // `Value` on purpose: indexer-specific scalars of any JSON type, bounded
    // after the read by `bound_extra_entries`.
    #[serde(default, deserialize_with = "null_as_default")]
    extra: BTreeMap<String, Value>,
    captured_at: DateTime<Utc>,
}

/// The torrent a stored snapshot names. A tracker this build does not know
/// leaves the torrent unknown and the rest of the snapshot readable.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredTorrent {
    Known(scryer_rules::TrackerTorrent),
    Other(serde::de::IgnoredAny),
}

impl StoredTorrent {
    fn known(self) -> Option<scryer_rules::TrackerTorrent> {
        match self {
            Self::Known(torrent) => Some(torrent),
            Self::Other(_) => None,
        }
    }
}

/// The `"v"` format tag of a stored snapshot.
enum StoredVersion {
    /// [`SNAPSHOT_FORMAT_VERSION`].
    Current,
    /// Any other value, `null` and non-integers included.
    Other,
}

fn present_version<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<StoredVersion>, D::Error> {
    struct VersionVisitor;

    impl<'de> serde::de::Visitor<'de> for VersionVisitor {
        type Value = StoredVersion;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a snapshot format version")
        }

        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<StoredVersion, E> {
            Ok(if value == SNAPSHOT_FORMAT_VERSION {
                StoredVersion::Current
            } else {
                StoredVersion::Other
            })
        }

        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<StoredVersion, E> {
            match u64::try_from(value) {
                Ok(value) => self.visit_u64(value),
                Err(_) => Ok(StoredVersion::Other),
            }
        }

        fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<StoredVersion, E> {
            Ok(StoredVersion::Other)
        }

        fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<StoredVersion, E> {
            Ok(StoredVersion::Other)
        }

        fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<StoredVersion, E> {
            Ok(StoredVersion::Other)
        }

        fn visit_unit<E: serde::de::Error>(self) -> Result<StoredVersion, E> {
            Ok(StoredVersion::Other)
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<StoredVersion, A::Error> {
            while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
            Ok(StoredVersion::Other)
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<StoredVersion, A::Error> {
            while map
                .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                .is_some()
            {}
            Ok(StoredVersion::Other)
        }
    }

    deserializer.deserialize_any(VersionVisitor).map(Some)
}

fn present_protocol<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<scryer_rules::ReleaseProtocol>>, D::Error> {
    struct ProtocolVisitor;

    impl<'de> serde::de::Visitor<'de> for ProtocolVisitor {
        type Value = Option<scryer_rules::ReleaseProtocol>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a download protocol")
        }

        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
            Ok(scryer_rules::ReleaseProtocol::parse(value))
        }

        fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
            Ok(None)
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            while map
                .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                .is_some()
            {}
            Ok(None)
        }
    }

    deserializer.deserialize_any(ProtocolVisitor).map(Some)
}

/// The read-only display form of a persisted listing snapshot, for surfaces
/// that show what a grab saw.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseListingView {
    /// Publish time the indexer reported, or `None` when it was unknown.
    pub published_at: Option<DateTime<Utc>>,
    /// Whole days from publish to capture, clamped at zero; `None` when the
    /// publish time was unknown.
    pub age_days_at_grab: Option<i64>,
    pub thumbs_up: Option<i32>,
    pub thumbs_down: Option<i32>,
    pub is_password_protected: Option<bool>,
    pub indexer_languages: Vec<String>,
    /// Bounded indexer-specific scalars, keyed in ascending order.
    pub extra: BTreeMap<String, Value>,
    pub captured_at: DateTime<Utc>,
}

/// Read a persisted listing snapshot for display. Anything
/// [`ReleaseListingSnapshot::from_json_str`] cannot read yields `None`.
/// The listing facts of a search result in their stored form, for a store that
/// replays the result later in place of a new indexer query. Secret-bearing
/// extras are already dropped, as in every snapshot.
pub fn search_result_listing_json(
    result: &crate::IndexerSearchResult,
    now: DateTime<Utc>,
) -> Option<String> {
    ReleaseListingSnapshot::json_for_candidate(result, now)
}

pub fn release_listing_view(raw: &str) -> Option<ReleaseListingView> {
    let snapshot = ReleaseListingSnapshot::from_json_str(raw)?;
    Some(ReleaseListingView {
        published_at: snapshot
            .published_at
            .as_deref()
            .and_then(crate::quality_profile::parse_published_at),
        age_days_at_grab: snapshot.age_days(snapshot.captured_at),
        thumbs_up: snapshot.thumbs_up,
        thumbs_down: snapshot.thumbs_down,
        is_password_protected: snapshot.is_password_protected,
        indexer_languages: snapshot.indexer_languages,
        extra: snapshot.extra,
        captured_at: snapshot.captured_at,
    })
}

/// When a persisted snapshot was captured, for tests that compare it with a
/// fresh capture at the lane's own timestamp.
#[cfg(test)]
pub(crate) fn captured_at_of(json: Option<&str>) -> DateTime<Utc> {
    ReleaseListingSnapshot::from_json_str(json.expect("a listing snapshot was persisted"))
        .expect("the persisted listing snapshot is readable")
        .captured_at
}

/// Password hints carry literal secrets. Boolean protection flags live in
/// their own explicitly typed indexer field.
fn password_protection_hint(raw: Option<&str>) -> Option<bool> {
    raw.filter(|value| !value.trim().is_empty()).map(|_| true)
}

/// The v1 info hash a listing carries: the one the indexer announced, else the
/// one in the magnet link the release would be grabbed from. Never fetched.
fn listed_info_hash(result: &crate::IndexerSearchResult) -> Option<String> {
    result.info_hash().and_then(v1_info_hash).or_else(|| {
        let (source, kind) = result.canonical_download_source()?;
        (kind == crate::DownloadSourceKind::MagnetUri)
            .then(|| crate::extract_magnet_info_hash(&source))
            .flatten()
            .as_deref()
            .and_then(v1_info_hash)
    })
}

/// Bytes in a BitTorrent v1 info hash.
const V1_INFO_HASH_BYTES: usize = 20;

/// Normalize a BitTorrent v1 info hash to 40 lowercase hex digits. Accepts the
/// hex form and the 32-character base32 form magnet links may use, each with
/// an optional `urn:btih:` prefix. Anything else, a v2 hash included, is
/// unknown.
pub(crate) fn v1_info_hash(raw: &str) -> Option<String> {
    const URN_PREFIX: &str = "urn:btih:";
    let lowered = raw.trim().to_ascii_lowercase();
    let value = lowered.strip_prefix(URN_PREFIX).unwrap_or(&lowered);
    if value.len() == V1_INFO_HASH_BYTES * 2 && value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(value.to_string());
    }
    base32_info_hash(value)
}

fn base32_info_hash(value: &str) -> Option<String> {
    if value.len() != 32 {
        return None;
    }
    let mut hex = String::with_capacity(V1_INFO_HASH_BYTES * 2);
    // Four base32 characters carry 20 bits, exactly five hex digits.
    for chunk in value.as_bytes().chunks(4) {
        let mut bits = 0_u32;
        for byte in chunk {
            let digit = match byte {
                b'a'..=b'z' => byte - b'a',
                b'2'..=b'7' => byte - b'2' + 26,
                _ => return None,
            };
            bits = (bits << 5) | u32::from(digit);
        }
        hex.push_str(&format!("{bits:05x}"));
    }
    Some(hex)
}

fn parseable_published_at(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    crate::quality_profile::parse_published_at(trimmed).map(|_| trimmed.to_string())
}

fn is_scalar(value: &Value) -> bool {
    matches!(
        value,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)
    )
}

fn is_bounded_value(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.iter().all(is_scalar),
        other => is_scalar(other),
    }
}

/// Compact-JSON length of one `"key":value` map entry.
fn serialized_entry_len(key: &str, value: &Value) -> usize {
    let key_len = scryer_codec::json::to_string(key).map_or_default(|encoded| encoded.len());
    let value_len = scryer_codec::json::to_string(value).map_or_default(|encoded| encoded.len());
    key_len + 1 + value_len
}

/// Compact-JSON length of a map whose entries have the given lengths.
fn serialized_map_len(entry_lens_total: usize, entries: usize) -> usize {
    2 + entry_lens_total + entries.saturating_sub(1)
}

/// Drop every entry that could carry a credential or a credential-bearing
/// link (see [`is_secret_extra_entry`]: the exact keys in
/// [`SECRET_EXACT_KEYS`], any key containing a [`SECRET_KEY_FRAGMENTS`]
/// fragment, a URL-valued `guid`, and a `password_protected` that is not a
/// boolean), keep only scalars and all-scalar arrays from the rest, then
/// apply two caps:
///
/// - at most [`MAX_EXTRA_KEYS`] keys: over it, the lexicographically last keys
///   are dropped first. Key order carries no meaning about value size, so the
///   short scalar arrays rules read (tags, flags) are not singled out;
/// - at most [`MAX_EXTRA_SERIALIZED_BYTES`] of compact JSON: over it, the
///   entries with the longest serialized `"key":value` are dropped first, ties
///   by ascending key.
///
/// Scryer's own RSS replay markers (`_rss_` keys) are not indexer facts and
/// never enter a snapshot.
///
/// The secret rule also runs when a stored snapshot is read back, so a row
/// written before it existed never serves a secret either.
///
/// Deterministic regardless of the input map's iteration order, and
/// idempotent: a bounded map is returned unchanged.
pub(crate) fn bounded_extra(raw: &HashMap<String, Value>) -> BTreeMap<String, Value> {
    bound_extra_entries(
        raw.iter()
            .filter(|(key, _)| !key.starts_with(RSS_REPLAY_MARKER_PREFIX))
            .map(|(key, value)| (key.clone(), value.clone())),
    )
}

const RSS_REPLAY_MARKER_PREFIX: &str = "_rss_";

/// Bound an indexer language list: each entry trimmed, blanks and entries
/// longer than [`MAX_INDEXER_LANGUAGE_BYTES`] dropped, repeats dropped after
/// the first, original order kept, at most [`MAX_INDEXER_LANGUAGES`] entries.
/// Idempotent: a bounded list is returned unchanged.
pub(crate) fn bounded_indexer_languages<S: AsRef<str>>(
    languages: impl IntoIterator<Item = S>,
) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for language in languages {
        if kept.len() >= MAX_INDEXER_LANGUAGES {
            break;
        }
        let trimmed = language.as_ref().trim();
        if trimmed.is_empty()
            || trimmed.len() > MAX_INDEXER_LANGUAGE_BYTES
            || kept.iter().any(|existing| existing == trimmed)
        {
            continue;
        }
        kept.push(trimmed.to_string());
    }
    kept
}

/// Keys dropped by exact name because the value is, or can be, a credential
/// or a link that embeds one:
///
/// - `password`: the newznab plugins store the real archive password here;
/// - `magnet_url`, `magnet_uri`: a private tracker's magnet carries its
///   passkey in the `tr=` announce URL;
/// - `comment_url`, `download_url`, `link`: indexer links that can carry an
///   API key or passkey in the query string.
///
/// Most of these are also caught by [`SECRET_KEY_FRAGMENTS`]; they are named
/// here so the known offenders stay dropped whatever the fragment list says.
const SECRET_EXACT_KEYS: &[&str] = &[
    "password",
    "magnet_url",
    "magnet_uri",
    "comment_url",
    "download_url",
    "link",
];

/// A key whose lowercased form contains any of these is dropped: it names a
/// link or a credential, and a rule has no business reading either. Matching
/// is by substring, so it fails closed on unrelated keys that happen to
/// contain a fragment (an `author` key, for instance).
const SECRET_KEY_FRAGMENTS: &[&str] = &[
    "url", "uri", "apikey", "api_key", "passkey", "token", "secret", "password", "cookie", "auth",
];

/// The one password-named key that is a fact, not a secret: the indexer's
/// protected flag. Kept only while its value is a boolean.
const PASSWORD_PROTECTED_FLAG_KEY: &str = "password_protected";

/// Whether an `extra` entry could carry a credential or a credential-bearing
/// link, and so must never be stored in, or read back from, a snapshot. The
/// snapshot is persisted on several rows and served to every viewer of the
/// library, so a secret in it would leak far past the indexer settings.
fn is_secret_extra_entry(key: &str, value: &Value) -> bool {
    let lowered = key.to_ascii_lowercase();
    if lowered == PASSWORD_PROTECTED_FLAG_KEY {
        return !value.is_boolean();
    }
    if SECRET_EXACT_KEYS.contains(&lowered.as_str()) {
        return true;
    }
    if SECRET_KEY_FRAGMENTS
        .iter()
        .any(|fragment| lowered.contains(fragment))
    {
        return true;
    }
    // A `guid` is usually an opaque id, but some indexers use the item's
    // download or details URL, which can embed a key.
    lowered == "guid" && value.as_str().is_some_and(is_url_like)
}

fn is_url_like(raw: &str) -> bool {
    let lowered = raw.trim().to_ascii_lowercase();
    lowered.contains("://") || lowered.starts_with("magnet:")
}

fn bound_extra_entries(
    entries: impl IntoIterator<Item = (String, Value)>,
) -> BTreeMap<String, Value> {
    let mut seen = 0usize;
    let mut dropped_secret = 0usize;
    let mut kept: BTreeMap<String, Value> = entries
        .into_iter()
        .inspect(|_| seen += 1)
        .filter(|(key, value)| {
            let secret = is_secret_extra_entry(key, value);
            dropped_secret += usize::from(secret);
            !secret
        })
        .filter(|(_, value)| is_bounded_value(value))
        .collect();
    let dropped_unsupported = seen - dropped_secret - kept.len();

    let mut dropped_for_count = 0usize;
    while kept.len() > MAX_EXTRA_KEYS {
        kept.pop_last();
        dropped_for_count += 1;
    }

    let mut entry_lens: Vec<(usize, String)> = kept
        .iter()
        .map(|(key, value)| (serialized_entry_len(key, value), key.clone()))
        .collect();
    let mut total: usize = entry_lens.iter().map(|(len, _)| len).sum();
    // Drop order: longest entry first, then key ascending.
    entry_lens.sort_by(|left, right| (Reverse(left.0), &left.1).cmp(&(Reverse(right.0), &right.1)));

    let mut dropped_for_size = 0usize;
    for (len, key) in entry_lens {
        if serialized_map_len(total, kept.len()) <= MAX_EXTRA_SERIALIZED_BYTES {
            break;
        }
        kept.remove(&key);
        total -= len;
        dropped_for_size += 1;
    }

    if dropped_secret > 0
        || dropped_unsupported > 0
        || dropped_for_count > 0
        || dropped_for_size > 0
    {
        tracing::debug!(
            dropped_secret,
            dropped_unsupported,
            dropped_for_count,
            dropped_for_size,
            kept = kept.len(),
            "bounded release listing extra map"
        );
    }
    kept
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use serde_json::json;

    fn at(year: i32, month: u32, day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, 12, 0, 0).unwrap()
    }

    fn search_result() -> crate::IndexerSearchResult {
        crate::IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "synthetic-indexer".to_string(),
            title: "Synthetic.Release.2020.1080p.WEB-DL-GRP".to_string(),
            link: None,
            download_url: None,
            source_kind: None,
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
            extra: HashMap::new(),
            response_attributes: Default::default(),
            guid: None,
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
        }
    }

    fn full_snapshot() -> ReleaseListingSnapshot {
        let mut extra = BTreeMap::new();
        extra.insert("zeta".to_string(), json!(3));
        extra.insert("alpha".to_string(), json!("x"));
        extra.insert("list".to_string(), json!([1, "two", null, true]));
        ReleaseListingSnapshot {
            published_at: Some("2024-01-02T03:04:05Z".to_string()),
            protocol: None,
            grab_scoring: None,
            thumbs_up: Some(7),
            thumbs_down: Some(-2),
            is_password_protected: Some(false),
            indexer_languages: vec!["en".to_string(), "fr".to_string()],
            extra,
            captured_at: at(2024, 2, 1),
            info_hash: None,
            tracker_torrent: None,
        }
    }

    fn entries_of(value: &BTreeMap<String, Value>) -> usize {
        serde_json::to_string(value).unwrap().len()
    }

    #[test]
    fn bounding_keeps_scalars_and_scalar_arrays_only() {
        let raw: HashMap<String, Value> = [
            ("string", json!("s")),
            ("number", json!(1.5)),
            ("bool", json!(true)),
            ("null", Value::Null),
            ("scalars", json!([1, "a", false, null])),
            ("empty_array", json!([])),
            ("nested_object", json!({"a": 1})),
            ("mixed_array", json!([1, {"a": 1}])),
            ("nested_array", json!([[1]])),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect();

        let bounded = bounded_extra(&raw);
        let keys: Vec<&str> = bounded.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            vec!["bool", "empty_array", "null", "number", "scalars", "string"]
        );
    }

    #[test]
    fn bounding_caps_key_count() {
        let raw: HashMap<String, Value> = (0..65)
            .map(|index| (format!("k{index:02}"), json!(index)))
            .collect();
        let bounded = bounded_extra(&raw);
        assert_eq!(bounded.len(), MAX_EXTRA_KEYS);
        // The key cap drops the lexicographically last key.
        assert!(!bounded.contains_key("k64"));
        assert!(bounded.contains_key("k63"));
        assert!(bounded.contains_key("k00"));
    }

    #[test]
    fn key_cap_keeps_scalar_arrays_rules_read() {
        let mut raw: HashMap<String, Value> = (0..65)
            .map(|index| (format!("k{index:02}"), json!(index)))
            .collect();
        raw.insert(
            "indexer_flags".to_string(),
            json!(["freeleech", "internal", "scene", "double_upload"]),
        );
        let bounded = bounded_extra(&raw);
        assert_eq!(bounded.len(), MAX_EXTRA_KEYS);
        assert_eq!(
            bounded["indexer_flags"],
            json!(["freeleech", "internal", "scene", "double_upload"])
        );
        assert!(!bounded.contains_key("k64"));
        assert!(!bounded.contains_key("k63"));
    }

    #[test]
    fn bounding_caps_serialized_size_by_dropping_longest_first() {
        let mut raw: HashMap<String, Value> = HashMap::new();
        raw.insert("longest".to_string(), json!("x".repeat(5000)));
        raw.insert("medium".to_string(), json!("y".repeat(3000)));
        raw.insert("short".to_string(), json!("z".repeat(500)));
        raw.insert("tiny".to_string(), json!(1));
        let bounded = bounded_extra(&raw);
        assert!(!bounded.contains_key("longest"));
        assert!(bounded.contains_key("medium"));
        assert!(bounded.contains_key("short"));
        assert!(bounded.contains_key("tiny"));
        assert!(entries_of(&bounded) <= MAX_EXTRA_SERIALIZED_BYTES);
    }

    #[test]
    fn bounding_accounts_for_exact_serialized_size() {
        // Fill to exactly the cap, then one byte over.
        let overhead = r#"{"a":""}"#.len();
        let mut raw: HashMap<String, Value> = HashMap::new();
        raw.insert(
            "a".to_string(),
            json!("x".repeat(MAX_EXTRA_SERIALIZED_BYTES - overhead)),
        );
        let bounded = bounded_extra(&raw);
        assert_eq!(entries_of(&bounded), MAX_EXTRA_SERIALIZED_BYTES);
        assert_eq!(bounded.len(), 1);

        raw.insert(
            "a".to_string(),
            json!("x".repeat(MAX_EXTRA_SERIALIZED_BYTES - overhead + 1)),
        );
        assert!(bounded_extra(&raw).is_empty());
    }

    #[test]
    fn rss_replay_markers_never_enter_a_snapshot() {
        let mut result = search_result();
        result
            .extra
            .insert("_rss_reconstructed_pending".to_string(), json!(true));
        result
            .extra
            .insert("_rss_reconstructed_pending_id".to_string(), json!("row-1"));
        result
            .extra
            .insert("synthetic_attribute".to_string(), json!("kept"));

        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2026, 1, 1));
        assert_eq!(
            snapshot.extra.keys().collect::<Vec<_>>(),
            ["synthetic_attribute"]
        );
    }

    #[test]
    fn secret_bearing_keys_never_enter_a_snapshot() {
        let mut result = search_result();
        for (key, value) in [
            (
                "magnet_uri",
                json!(
                    "magnet:?xt=urn:btih:0000&tr=https%3A%2F%2Ftracker.example%2Fsynthetic-passkey%2Fannounce"
                ),
            ),
            ("password", json!("synthetic-archive-password")),
            (
                "comment_url",
                json!("https://indexer.example/details/1?apikey=synthetic"),
            ),
            ("tracker_passkey", json!("synthetic-passkey")),
            ("api_token", json!("synthetic-token")),
            (
                "guid",
                json!("https://indexer.example/details/1?apikey=synthetic"),
            ),
            ("tags", json!(["synthetic-tag"])),
            ("freeleech", json!(true)),
        ] {
            result.extra.insert(key.to_string(), value);
        }

        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2026, 1, 1));
        assert_eq!(
            snapshot.extra.keys().collect::<Vec<_>>(),
            ["freeleech", "tags"]
        );
    }

    #[test]
    fn opaque_guid_is_kept() {
        let mut raw = HashMap::new();
        raw.insert("guid".to_string(), json!("synthetic-guid-0001"));
        assert_eq!(
            bounded_extra(&raw).get("guid"),
            Some(&json!("synthetic-guid-0001"))
        );
    }

    #[test]
    fn password_protected_flag_survives_only_as_a_boolean() {
        let mut raw = HashMap::new();
        raw.insert("password_protected".to_string(), json!(true));
        assert_eq!(
            bounded_extra(&raw).get("password_protected"),
            Some(&json!(true))
        );

        raw.insert(
            "password_protected".to_string(),
            json!("synthetic-archive-password"),
        );
        assert!(bounded_extra(&raw).is_empty());
    }

    #[test]
    fn from_json_str_scrubs_secrets_from_a_stored_snapshot() {
        let raw = r#"{"v":1,"captured_at":"2024-02-01T12:00:00Z","extra":{"password":"synthetic-archive-password","magnet_url":"magnet:?xt=urn:btih:0000","password_protected":true,"freeleech":true}}"#;
        let parsed = ReleaseListingSnapshot::from_json_str(raw).unwrap();
        assert_eq!(
            parsed.extra.keys().collect::<Vec<_>>(),
            ["freeleech", "password_protected"]
        );
        assert_eq!(parsed.extra["password_protected"], json!(true));
    }

    #[test]
    fn bounding_is_idempotent() {
        let mut raw: HashMap<String, Value> = (0..80)
            .map(|index| (format!("key{index}"), json!("v".repeat(index * 10))))
            .collect();
        raw.insert("object".to_string(), json!({"a": 1}));
        let once = bounded_extra(&raw);
        let again = bounded_extra(&once.clone().into_iter().collect());
        assert_eq!(once, again);

        // Bound, persist, read back, bound again: nothing changes.
        let snapshot = ReleaseListingSnapshot {
            extra: once.clone(),
            ..full_snapshot()
        };
        let parsed = ReleaseListingSnapshot::from_json_str(&snapshot.to_json_string()).unwrap();
        assert_eq!(parsed.extra, once);
        assert_eq!(
            bounded_extra(&parsed.extra.clone().into_iter().collect()),
            once
        );
        assert!(once.len() <= MAX_EXTRA_KEYS);
        assert!(entries_of(&once) <= MAX_EXTRA_SERIALIZED_BYTES);
    }

    #[test]
    fn bounding_is_deterministic_across_insertion_orders() {
        let pairs: Vec<(String, Value)> = Vec::from_fn(90, |index| {
            (format!("key{index}"), json!("v".repeat((index % 7) * 60)))
        });
        let mut forward = HashMap::new();
        for (key, value) in pairs.iter().cloned() {
            forward.insert(key, value);
        }
        let mut backward = HashMap::with_capacity(1);
        for (key, value) in pairs.iter().rev().cloned() {
            backward.insert(key, value);
        }
        let left = bounded_extra(&forward);
        let right = bounded_extra(&backward);
        assert_eq!(left, right);
        assert_eq!(
            serde_json::to_string(&left).unwrap(),
            serde_json::to_string(&right).unwrap()
        );
    }

    #[test]
    fn language_bounding_caps_entry_count_in_original_order() {
        let raw: Vec<String> = Vec::from_fn(50, |index| format!("lang{index}"));
        let bounded = bounded_indexer_languages(&raw);
        assert_eq!(bounded.len(), MAX_INDEXER_LANGUAGES);
        assert_eq!(bounded, raw[..MAX_INDEXER_LANGUAGES].to_vec());
    }

    #[test]
    fn language_bounding_drops_over_length_entries() {
        let at_limit = "a".repeat(MAX_INDEXER_LANGUAGE_BYTES);
        let over_limit = "b".repeat(MAX_INDEXER_LANGUAGE_BYTES + 1);
        // Multi-byte characters count by bytes, not chars.
        let over_limit_multibyte = "é".repeat(MAX_INDEXER_LANGUAGE_BYTES / 2 + 1);
        let raw = vec![
            over_limit,
            at_limit.clone(),
            over_limit_multibyte,
            format!("  {at_limit}x  "),
            "en".to_string(),
        ];
        assert_eq!(
            bounded_indexer_languages(&raw),
            vec![at_limit, "en".to_string()]
        );
    }

    #[test]
    fn language_bounding_trims_drops_blanks_and_repeats() {
        let raw = ["  en ", "", "   ", "fr", "en", "\tfr\n", "de"];
        assert_eq!(bounded_indexer_languages(raw), vec!["en", "fr", "de"]);
    }

    #[test]
    fn language_bounding_counts_only_kept_entries_toward_the_cap() {
        let mut raw: Vec<String> = vec![" ".to_string(); 40];
        raw.extend((0..40).map(|index| format!("lang{index}")));
        let bounded = bounded_indexer_languages(&raw);
        assert_eq!(bounded.len(), MAX_INDEXER_LANGUAGES);
        assert_eq!(bounded.first().map(String::as_str), Some("lang0"));
    }

    #[test]
    fn language_bounding_is_idempotent_through_capture_and_read() {
        let mut raw: Vec<String> = Vec::from_fn(40, |index| format!(" lang{index} "));
        raw.push("x".repeat(MAX_INDEXER_LANGUAGE_BYTES + 5));
        raw.push("lang3".to_string());
        let once = bounded_indexer_languages(&raw);
        assert_eq!(bounded_indexer_languages(&once), once);

        let mut result = search_result();
        result.indexer_languages = Some(raw);
        let captured = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(captured.indexer_languages, once);
        let parsed = ReleaseListingSnapshot::from_json_str(&captured.to_json_string()).unwrap();
        assert_eq!(parsed.indexer_languages, once);
    }

    #[test]
    fn from_json_str_rebounds_stored_languages() {
        let languages: Vec<String> = (0..40)
            .map(|index| format!(" lang{index} "))
            .chain(["".to_string(), "lang1".to_string()])
            .collect();
        let stored = serde_json::to_string(&json!({
            "v": 1,
            "indexer_languages": languages,
            "captured_at": "2024-02-01T12:00:00Z",
        }))
        .unwrap();
        let parsed = ReleaseListingSnapshot::from_json_str(&stored).unwrap();
        assert_eq!(parsed.indexer_languages.len(), MAX_INDEXER_LANGUAGES);
        assert_eq!(parsed.indexer_languages[0], "lang0");
        assert_eq!(
            parsed.indexer_languages,
            bounded_indexer_languages(&languages)
        );
    }

    #[test]
    fn serialization_round_trips_every_field() {
        let snapshot = full_snapshot();
        let encoded = snapshot.to_json_string();
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&encoded),
            Some(snapshot)
        );
    }

    #[test]
    fn serialization_has_version_tag_and_stable_key_order() {
        let encoded = full_snapshot().to_json_string();
        assert_eq!(
            encoded,
            concat!(
                r#"{"v":1,"protocol":null,"published_at":"2024-01-02T03:04:05Z","thumbs_up":7,"#,
                r#""thumbs_down":-2,"is_password_protected":false,"#,
                r#""indexer_languages":["en","fr"],"#,
                r#""extra":{"alpha":"x","list":[1,"two",null,true],"zeta":3},"#,
                r#""captured_at":"2024-02-01T12:00:00Z"}"#
            )
        );
    }

    #[test]
    fn from_json_str_tolerates_missing_version_and_unknown_fields() {
        let snapshot = full_snapshot();
        let mut value: Value = scryer_codec::json::from_str(&snapshot.to_json_string()).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("v");
        object.insert("added_later".to_string(), json!({"anything": [1, 2]}));
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&value.to_string()),
            Some(snapshot)
        );
    }

    #[test]
    fn from_json_str_defaults_missing_optional_fields() {
        let parsed = ReleaseListingSnapshot::from_json_str(
            r#"{"v":1,"captured_at":"2024-02-01T12:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(
            parsed,
            ReleaseListingSnapshot {
                published_at: None,
                protocol: None,
                grab_scoring: None,
                thumbs_up: None,
                thumbs_down: None,
                is_password_protected: None,
                indexer_languages: Vec::new(),
                extra: BTreeMap::new(),
                captured_at: at(2024, 2, 1),
                info_hash: None,
                tracker_torrent: None,
            }
        );
    }

    #[test]
    fn from_json_str_rejects_unreadable_input() {
        for raw in [
            "",
            "not json",
            "[]",
            "null",
            "42",
            r#"{"v":1}"#,
            r#"{"v":2,"captured_at":"2024-02-01T12:00:00Z"}"#,
            r#"{"v":"1","captured_at":"2024-02-01T12:00:00Z"}"#,
            r#"{"v":null,"captured_at":"2024-02-01T12:00:00Z"}"#,
            r#"{"v":1.0,"captured_at":"2024-02-01T12:00:00Z"}"#,
            r#"{"v":-1,"captured_at":"2024-02-01T12:00:00Z"}"#,
            r#"{"captured_at":"not a time"}"#,
            r#"{"captured_at":"2024-02-01T12:00:00Z","thumbs_up":"many"}"#,
            r#"{"captured_at":"2024-02-01T12:00:00Z""#,
        ] {
            assert_eq!(ReleaseListingSnapshot::from_json_str(raw), None, "{raw}");
        }
    }

    #[test]
    fn age_days_anchors_on_the_argument() {
        let snapshot = ReleaseListingSnapshot {
            published_at: Some("2023-01-01T12:00:00Z".to_string()),
            ..full_snapshot()
        };
        assert_eq!(snapshot.age_days(at(2023, 1, 11)), Some(10));
        assert_eq!(snapshot.age_days(at(2024, 1, 11)), Some(375));
    }

    #[test]
    fn age_days_clamps_future_publish_to_zero() {
        let snapshot = ReleaseListingSnapshot {
            published_at: Some("2025-06-01T00:00:00Z".to_string()),
            ..full_snapshot()
        };
        assert_eq!(snapshot.age_days(at(2025, 1, 1)), Some(0));
    }

    #[test]
    fn age_days_unknown_without_publish_time() {
        let snapshot = ReleaseListingSnapshot {
            published_at: None,
            ..full_snapshot()
        };
        assert_eq!(snapshot.age_days(at(2025, 1, 1)), None);
    }

    #[test]
    fn protocol_is_frozen_from_every_normalized_source_kind() {
        use crate::DownloadSourceKind::*;
        use scryer_rules::ReleaseProtocol::*;
        for (kind, expected) in [
            (Some(NzbFile), Some(Usenet)),
            (Some(NzbUrl), Some(Usenet)),
            (Some(TorrentFile), Some(Torrent)),
            (Some(MagnetUri), Some(Torrent)),
            (Some(HttpResource), Some(Http)),
            (None, None),
        ] {
            let mut result = search_result();
            result.source_kind = kind;
            result
                .extra
                .insert("protocol".into(), json!("conflicting-plugin-value"));
            let snapshot = ReleaseListingSnapshot::for_scoring(&result, at(2024, 3, 1));
            assert_eq!(snapshot.protocol, expected);
            let raw = snapshot.to_json_string();
            assert_eq!(ReleaseListingSnapshot::from_json_str(&raw), Some(snapshot));
            result.release_listing_json = Some(raw);
            result.source_kind = Some(HttpResource);
            let frozen = ReleaseListingSnapshot::for_scoring(&result, at(2025, 3, 1));
            assert_eq!(
                frozen.protocol, expected,
                "rescoring must not infer a new protocol"
            );
            let facts = crate::canonical_scoring::ListingFacts {
                anchor: frozen.captured_at,
                snapshot: frozen,
            };
            assert_eq!(
                crate::user_rule_input::ReleaseRuntimeInfo::from_listing(None, Some(&facts))
                    .protocol,
                expected
            );

            let mut pending = pending_release(None);
            pending.source_kind = kind;
            assert_eq!(
                ReleaseListingSnapshot::capture_from_pending_release(&pending, at(2024, 3, 1))
                    .protocol,
                expected
            );
        }
        assert_eq!(
            crate::user_rule_input::ReleaseRuntimeInfo::from_listing(None, None).protocol,
            None
        );
    }

    #[test]
    fn historical_protocol_fallback_uses_only_retained_metadata() {
        for (extra, expected) in [
            (json!("usenet"), Some(scryer_rules::ReleaseProtocol::Usenet)),
            (
                json!(" TORRENT "),
                Some(scryer_rules::ReleaseProtocol::Torrent),
            ),
            (json!("http"), Some(scryer_rules::ReleaseProtocol::Http)),
            (json!("ftp"), None),
            (json!(null), None),
            (json!(42), None),
        ] {
            let mut raw =
                json!({"v":1,"captured_at":"2024-02-01T12:00:00Z","extra":{"protocol":extra}});
            let snapshot = ReleaseListingSnapshot::from_json_str(&raw.to_string()).unwrap();
            assert_eq!(snapshot.protocol, expected);
            assert_eq!(
                ReleaseListingSnapshot::from_json_str(&snapshot.to_json_string()),
                Some(snapshot)
            );
            for explicit in [
                json!(null),
                json!("unknown"),
                json!(false),
                json!(7),
                json!(["usenet"]),
                json!({"name": "usenet"}),
            ] {
                raw["protocol"] = explicit;
                assert_eq!(
                    ReleaseListingSnapshot::from_json_str(&raw.to_string())
                        .unwrap()
                        .protocol,
                    None
                );
            }
            raw["protocol"] = json!("http");
            assert_eq!(
                ReleaseListingSnapshot::from_json_str(&raw.to_string())
                    .unwrap()
                    .protocol,
                Some(scryer_rules::ReleaseProtocol::Http)
            );
        }
    }

    #[test]
    fn capture_copies_listing_fields() {
        let mut result = search_result();
        result.published_at = Some("  Tue, 02 Jan 2024 03:04:05 +0000  ".to_string());
        result.thumbs_up = Some(4);
        result.thumbs_down = Some(1);
        result.indexer_languages = Some(vec!["de".to_string()]);
        result.extra.insert("freeleech".to_string(), json!(true));
        result.extra.insert("nested".to_string(), json!({"a": 1}));

        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(
            snapshot.published_at.as_deref(),
            Some("Tue, 02 Jan 2024 03:04:05 +0000")
        );
        assert_eq!(snapshot.thumbs_up, Some(4));
        assert_eq!(snapshot.thumbs_down, Some(1));
        assert_eq!(snapshot.is_password_protected, None);
        assert_eq!(snapshot.indexer_languages, vec!["de".to_string()]);
        assert_eq!(snapshot.extra.keys().collect::<Vec<_>>(), vec!["freeleech"]);
        assert_eq!(snapshot.captured_at, at(2024, 3, 1));
        assert_eq!(snapshot.age_days(at(2024, 1, 12)), Some(10));
    }

    #[test]
    fn capture_drops_unparseable_published_at() {
        let mut result = search_result();
        result.published_at = Some("sometime last week".to_string());
        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(snapshot.published_at, None);

        result.published_at = Some("   ".to_string());
        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(snapshot.published_at, None);
    }

    #[test]
    fn password_flag_in_extra_wins_over_hint() {
        let mut result = search_result();
        result
            .extra
            .insert("password_protected".to_string(), json!(false));
        result.password_hint = Some("synthetic-secret".to_string());
        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(snapshot.is_password_protected, Some(false));
    }

    #[test]
    fn password_hint_decides_without_extra_flag() {
        let mut result = search_result();
        let now = at(2024, 3, 1);

        result.password_hint = Some("synthetic-secret".to_string());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, now).is_password_protected,
            Some(true)
        );

        result.password_hint = Some("passworded".to_string());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, now).is_password_protected,
            Some(true)
        );

        result.password_hint = Some("0".to_string());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, now).is_password_protected,
            Some(true)
        );

        result.password_hint = None;
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, now).is_password_protected,
            None
        );
    }

    #[test]
    fn non_bool_extra_password_flag_falls_back_to_hint() {
        let mut result = search_result();
        result
            .extra
            .insert("password_protected".to_string(), json!("yes"));
        result.password_hint = None;
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1))
                .is_password_protected,
            None
        );
    }

    fn pending_release(source_password: Option<&str>) -> crate::PendingRelease {
        crate::PendingRelease {
            http_release: None,
            id: "pending-1".to_string(),
            wanted_item_id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            release_title: "Synthetic.Release.S01E01.1080p.WEB-DL-GRP".to_string(),
            release_url: None,
            source_kind: None,
            release_size_bytes: None,
            release_score: 0,
            scoring_log_json: None,
            indexer_source: None,
            indexer_id: None,
            release_guid: None,
            added_at: "2024-01-01T00:00:00Z".to_string(),
            last_observed_at: "2024-01-01T00:00:00Z".to_string(),
            delay_until: "2024-01-01T00:00:00Z".to_string(),
            status: crate::PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: source_password.map(str::to_string),
            published_at: Some("2023-12-22T12:00:00Z".to_string()),
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: String::new(),
            coverage_identity: String::new(),
            role: crate::PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn pending_grab_keeps_the_rows_facts_stamped_at_the_grab() {
        let mut release = pending_release(None);
        release.release_listing_json = Some(full_snapshot().to_json_string());
        let grabbed = ReleaseListingSnapshot::json_for_pending_release(&release, at(2024, 6, 1))
            .expect("a pending grab always carries a snapshot");
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&grabbed),
            Some(ReleaseListingSnapshot {
                captured_at: at(2024, 6, 1),
                ..full_snapshot()
            })
        );
    }

    #[test]
    fn pending_grab_with_an_unreadable_snapshot_captures_from_the_row() {
        let mut release = pending_release(Some("synthetic-secret"));
        release.release_listing_json = Some("not json".to_string());
        assert_eq!(
            ReleaseListingSnapshot::json_for_pending_release(&release, at(2024, 6, 1)),
            Some(
                ReleaseListingSnapshot::capture_from_pending_release(&release, at(2024, 6, 1))
                    .to_json_string()
            )
        );
    }

    #[test]
    fn scoring_captures_a_fresh_listing_at_the_lane_now() {
        let mut result = search_result();
        result.thumbs_up = Some(3);
        let scored = ReleaseListingSnapshot::for_scoring(&result, at(2024, 3, 1));
        assert_eq!(
            scored,
            ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1))
        );
    }

    #[test]
    fn scoring_keeps_a_carried_snapshot_and_stamps_it_at_the_lane_now() {
        let mut result = search_result();
        // The synthetic listing a replay is rebuilt from must not leak in.
        result.thumbs_up = Some(99);
        result.release_listing_json = Some(full_snapshot().to_json_string());
        assert_eq!(
            ReleaseListingSnapshot::for_scoring(&result, at(2024, 3, 1)),
            ReleaseListingSnapshot {
                captured_at: at(2024, 3, 1),
                ..full_snapshot()
            }
        );
    }

    #[test]
    fn a_candidate_persists_the_snapshot_it_was_scored_with() {
        let mut result = search_result();
        let scored = ReleaseListingSnapshot::for_scoring(&result, at(2024, 3, 1)).to_json_string();
        result.release_listing_json = Some(scored.clone());
        assert_eq!(
            ReleaseListingSnapshot::json_for_candidate(&result, at(2024, 9, 1)),
            Some(scored)
        );
        result.release_listing_json = None;
        assert_eq!(
            ReleaseListingSnapshot::json_for_candidate(&result, at(2024, 9, 1)),
            ReleaseListingSnapshot::capture_json_from_search_result(&result, at(2024, 9, 1))
        );
    }

    #[test]
    fn pending_grab_without_a_snapshot_captures_from_the_row() {
        let release = pending_release(Some("synthetic-secret"));
        assert_eq!(
            ReleaseListingSnapshot::json_for_pending_release(&release, at(2024, 6, 1)),
            Some(
                ReleaseListingSnapshot::capture_from_pending_release(&release, at(2024, 6, 1))
                    .to_json_string()
            )
        );
    }

    #[test]
    fn capture_from_pending_release_fills_what_the_row_has() {
        let release = pending_release(Some("synthetic-secret"));
        let snapshot =
            ReleaseListingSnapshot::capture_from_pending_release(&release, at(2024, 1, 1));
        assert_eq!(
            snapshot,
            ReleaseListingSnapshot {
                published_at: Some("2023-12-22T12:00:00Z".to_string()),
                protocol: None,
                grab_scoring: None,
                thumbs_up: None,
                thumbs_down: None,
                is_password_protected: Some(true),
                indexer_languages: Vec::new(),
                extra: BTreeMap::new(),
                captured_at: at(2024, 1, 1),
                info_hash: None,
                tracker_torrent: None,
            }
        );
        assert_eq!(snapshot.age_days(at(2024, 1, 1)), Some(10));
    }

    const INFO_HASH: &str = "0123456789abcdef0123456789abcdef01234567";
    /// `INFO_HASH` in the base32 form a magnet link may use.
    const INFO_HASH_BASE32: &str = "AERUKZ4JVPG66AJDIVTYTK6N54ASGRLH";

    #[test]
    fn info_hashes_normalize_to_lowercase_hex() {
        for raw in [
            INFO_HASH.to_string(),
            INFO_HASH.to_uppercase(),
            format!(" urn:btih:{INFO_HASH} "),
            INFO_HASH_BASE32.to_string(),
            INFO_HASH_BASE32.to_lowercase(),
        ] {
            assert_eq!(v1_info_hash(&raw).as_deref(), Some(INFO_HASH), "{raw}");
        }
        for raw in [
            String::new(),
            "<redacted>".to_string(),
            "a".repeat(39),
            "g".repeat(40),
            // A v2 hash is 64 digits, or 68 as the multihash a magnet carries.
            "a".repeat(64),
            format!("1220{}", "a".repeat(64)),
            // 0, 1, 8 and 9 are not base32 digits.
            "1".repeat(32),
            "é".repeat(20),
        ] {
            assert_eq!(v1_info_hash(&raw), None, "{raw}");
        }
    }

    #[test]
    fn capture_takes_the_info_hash_the_listing_carries() {
        let capture = |result: &crate::IndexerSearchResult| {
            ReleaseListingSnapshot::capture_from_search_result(result, at(2024, 3, 1)).info_hash
        };
        let magnet = |hash: &str| json!(format!("magnet:?xt=urn:btih:{hash}&dn=Synthetic"));

        assert_eq!(capture(&search_result()), None);

        let mut announced = search_result();
        announced
            .extra
            .insert("info_hash".into(), json!(INFO_HASH.to_uppercase()));
        assert_eq!(capture(&announced).as_deref(), Some(INFO_HASH));

        for hash in [INFO_HASH, INFO_HASH_BASE32] {
            let mut linked = search_result();
            linked.extra.insert("magnet_uri".into(), magnet(hash));
            assert_eq!(capture(&linked).as_deref(), Some(INFO_HASH), "{hash}");
        }

        // An announced value that is not a v1 hash does not hide the magnet's.
        let mut unusable = search_result();
        unusable
            .extra
            .insert("info_hash".into(), json!("a".repeat(64)));
        assert_eq!(capture(&unusable), None);
        unusable
            .extra
            .insert("magnet_uri".into(), magnet(INFO_HASH));
        assert_eq!(capture(&unusable).as_deref(), Some(INFO_HASH));

        let mut pending = pending_release(None);
        pending.info_hash = Some(INFO_HASH.to_uppercase());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_pending_release(&pending, at(2024, 3, 1))
                .info_hash
                .as_deref(),
            Some(INFO_HASH)
        );
    }

    #[test]
    fn stored_snapshots_keep_the_info_hash_and_read_the_older_form() {
        let snapshot = ReleaseListingSnapshot {
            info_hash: Some(INFO_HASH.to_string()),
            ..full_snapshot()
        };
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&snapshot.to_json_string()),
            Some(snapshot)
        );
        assert!(!full_snapshot().to_json_string().contains("info_hash"));

        let older = json!({
            "v": 1,
            "captured_at": "2024-02-01T12:00:00Z",
            "extra": { "info_hash": INFO_HASH.to_uppercase() },
        });
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&older.to_string())
                .unwrap()
                .info_hash
                .as_deref(),
            Some(INFO_HASH)
        );
    }

    const LISTED_TORRENT: scryer_rules::TrackerTorrent = scryer_rules::TrackerTorrent {
        tracker: scryer_rules::TorrentTracker::AnimeBytes,
        id: 123456,
    };

    #[test]
    fn capture_takes_the_tracker_torrent_and_never_its_links() {
        let page = "https://animebytes.tv/torrent/123456/group";
        let mut result = search_result();
        result.info_url = Some(page.to_string());
        result.guid = Some(format!("{page}?nh=synthetic-passkey"));
        let snapshot = ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1));
        assert_eq!(snapshot.tracker_torrent, Some(LISTED_TORRENT));
        let stored = snapshot.to_json_string();
        assert!(!stored.contains("synthetic-passkey"), "{stored}");
        assert!(!stored.contains("://"), "{stored}");

        result.guid = Some("https://animebytes.tv/torrent/654321/group".to_string());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_search_result(&result, at(2024, 3, 1))
                .tracker_torrent,
            None,
            "links naming different torrents name none"
        );

        let mut pending = pending_release(None);
        pending.release_guid = Some(page.to_string());
        assert_eq!(
            ReleaseListingSnapshot::capture_from_pending_release(&pending, at(2024, 3, 1))
                .tracker_torrent,
            Some(LISTED_TORRENT)
        );
    }

    #[test]
    fn stored_snapshots_keep_the_tracker_torrent_and_survive_an_unknown_one() {
        let snapshot = ReleaseListingSnapshot {
            tracker_torrent: Some(LISTED_TORRENT),
            ..full_snapshot()
        };
        let stored = snapshot.to_json_string();
        assert!(
            stored.contains(r#""tracker_torrent":{"tracker":"animebytes","id":123456}"#),
            "{stored}"
        );
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(&stored),
            Some(snapshot)
        );
        assert!(!full_snapshot().to_json_string().contains("tracker_torrent"));

        for unknown in [
            json!(null),
            json!("animebytes"),
            json!({"tracker": "added_later", "id": 1}),
            json!({"tracker": "nyaa", "id": -1}),
        ] {
            let raw = json!({
                "v": 1,
                "captured_at": "2024-02-01T12:00:00Z",
                "thumbs_up": 3,
                "tracker_torrent": unknown,
            });
            let read = ReleaseListingSnapshot::from_json_str(&raw.to_string())
                .unwrap_or_else(|| panic!("readable: {raw}"));
            assert_eq!(read.tracker_torrent, None, "{raw}");
            assert_eq!(read.thumbs_up, Some(3), "{raw}");
        }
    }

    #[test]
    fn pending_release_literal_passwords_imply_protection() {
        for flag in ["1", "true", "protected", "0", "no"] {
            let release = pending_release(Some(flag));
            let snapshot =
                ReleaseListingSnapshot::capture_from_pending_release(&release, at(2024, 1, 1));
            assert_eq!(snapshot.is_password_protected, Some(true), "{flag}");
        }
        let snapshot = ReleaseListingSnapshot::capture_from_pending_release(
            &pending_release(None),
            at(2024, 1, 1),
        );
        assert_eq!(snapshot.is_password_protected, None);
    }

    #[test]
    fn floats_survive_serialization_exactly() {
        let mut snapshot = full_snapshot();
        snapshot
            .extra
            .insert("ratio_a".to_string(), json!(9.533333333333333));
        snapshot
            .extra
            .insert("ratio_b".to_string(), json!(1.8333333333333335));
        snapshot
            .extra
            .insert("ratio_c".to_string(), json!(11.366666666666669));
        let parsed = ReleaseListingSnapshot::from_json_str(&snapshot.to_json_string()).unwrap();
        assert_eq!(parsed, snapshot);
        let rebounded = bounded_extra(&parsed.extra.clone().into_iter().collect());
        assert_eq!(rebounded, parsed.extra);
    }

    #[test]
    fn from_json_str_rebounds_stored_extra() {
        let raw = r#"{"v":1,"captured_at":"2024-02-01T12:00:00Z","extra":{"flat":1,"nested":{"a":1},"mixed":[1,[2]]}}"#;
        let parsed = ReleaseListingSnapshot::from_json_str(raw).unwrap();
        assert_eq!(parsed.extra.keys().collect::<Vec<_>>(), vec!["flat"]);
        assert_eq!(parsed.extra["flat"], json!(1));
    }

    #[test]
    fn from_json_str_reads_null_collections_as_empty() {
        let raw = r#"{"v":1,"published_at":"2024-01-02T03:04:05Z","thumbs_up":3,"indexer_languages":null,"extra":null,"captured_at":"2024-02-01T12:00:00Z"}"#;
        let parsed = ReleaseListingSnapshot::from_json_str(raw).unwrap();
        assert!(parsed.indexer_languages.is_empty());
        assert!(parsed.extra.is_empty());
        assert_eq!(parsed.thumbs_up, Some(3));
        assert_eq!(parsed.published_at.as_deref(), Some("2024-01-02T03:04:05Z"));

        let missing_captured_at = r#"{"v":1,"extra":null,"indexer_languages":null}"#;
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(missing_captured_at),
            None
        );
        let null_captured_at = r#"{"v":1,"captured_at":null}"#;
        assert_eq!(
            ReleaseListingSnapshot::from_json_str(null_captured_at),
            None
        );
    }

    #[test]
    fn age_days_respects_non_utc_offset() {
        let snapshot = ReleaseListingSnapshot {
            published_at: Some("2024-01-01T20:00:00-05:00".to_string()),
            ..full_snapshot()
        };
        // 2024-01-02T01:00Z to 2024-01-02T12:00Z is under a day.
        assert_eq!(
            snapshot.age_days(Utc.with_ymd_and_hms(2024, 1, 2, 12, 0, 0).unwrap()),
            Some(0)
        );
    }

    #[test]
    fn release_listing_view_maps_every_field_and_ages_to_the_capture() {
        let snapshot = ReleaseListingSnapshot {
            published_at: Some("2024-03-01T12:00:00Z".to_string()),
            protocol: None,
            grab_scoring: None,
            thumbs_up: Some(7),
            thumbs_down: Some(2),
            is_password_protected: Some(true),
            indexer_languages: vec!["en".to_string(), "fr".to_string()],
            extra: BTreeMap::from([
                ("grabs".to_string(), json!(40)),
                ("tags".to_string(), json!(["internal"])),
            ]),
            captured_at: at(2024, 3, 15),
            info_hash: None,
            tracker_torrent: None,
        };

        let view = release_listing_view(&snapshot.to_json_string()).expect("view reads");

        assert_eq!(view.published_at, Some(at(2024, 3, 1)));
        assert_eq!(view.age_days_at_grab, Some(14));
        assert_eq!(view.thumbs_up, Some(7));
        assert_eq!(view.thumbs_down, Some(2));
        assert_eq!(view.is_password_protected, Some(true));
        assert_eq!(view.indexer_languages, vec!["en", "fr"]);
        assert_eq!(view.extra, snapshot.extra);
        assert_eq!(view.captured_at, at(2024, 3, 15));
    }

    #[test]
    fn release_listing_view_is_none_for_garbage() {
        assert_eq!(release_listing_view("{not a snapshot"), None);
        assert_eq!(release_listing_view("[]"), None);
    }
}
