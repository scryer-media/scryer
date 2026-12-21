//! The versioned metadata snapshot a media request carries (FR-030).
//!
//! A request is decided against the metadata that was true *when it was submitted*, and the
//! decision has to stay explainable long after SMG has moved on. So enrichment captures every
//! fact the rule surface can read into one document, and that document is persisted verbatim on
//! the request row (`media_requests.metadata_snapshot_json`).
//!
//! The one thing this module refuses to do is lose the difference between "SMG says there is no
//! content rating" and "we could not ask SMG". The first is an answer; the second is
//! [`MediaRequestMetadataSnapshot::partial`] with the unavailable groups named in `missing`, so a
//! fact derived from them reads as *unknown* (⇒ manual review) rather than quietly absent.

use chrono::{DateTime, NaiveDate, Utc};
use scryer_domain::CanonicalMediaTag;
use serde::{Deserialize, Serialize};

use crate::types::{ContentRating, MdblistSummary, TitleAward, TitleRatingSummary};
use crate::{EpisodeMetadata, MovieMetadata, SeriesMetadata};

/// Bump when a stored snapshot's *meaning* changes, not when a field is added — every field is
/// `serde(default)`, so an older document still reads correctly into a newer struct.
pub const MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// `missing` group names. A group is listed when enrichment could not establish it at all.
pub const SNAPSHOT_GROUP_ALL: &str = "all";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaRequestMetadataSnapshot {
    /// `0` only ever appears on a `Default::default()` value or an empty stored document; a
    /// snapshot that was really captured always carries
    /// [`MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION`]. [`MediaRequestMetadataSnapshot::parse`] uses
    /// that to tell "no snapshot" from "a snapshot with nothing in it".
    pub schema_version: u32,
    pub captured_at: Option<DateTime<Utc>>,
    /// Where the facts came from — `smg_titles`, `smg_movie`, `smg_series` — or, when `partial`
    /// is set and nothing could be captured, why they are absent (`enrichment_failed`,
    /// `unparseable`, …). There is no third place to record that, and dropping it would leave an
    /// unexplained empty snapshot, which is exactly what FR-030 forbids.
    pub source: Option<String>,
    /// True when enrichment did not fully succeed; `missing` names the groups that are
    /// unavailable (`content_ratings`, `genres`, `mdblist`, `ratings`, `awards`, `all`).
    pub partial: bool,
    pub missing: Vec<String>,
    pub genres: Vec<String>,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub content_ratings: Vec<ContentRating>,
    pub mdblist: Option<MdblistSummary>,
    pub ratings: TitleRatingSummary,
    pub tmdb_vote_average: Option<f64>,
    pub tmdb_vote_count: Option<i64>,
    pub popularity: Option<f64>,
    pub runtime_minutes: Option<i32>,
    pub original_language: Option<String>,
    pub country: Option<String>,
    pub network: Option<String>,
    pub studio: Option<String>,
    pub content_status: Option<String>,
    /// Movies: `tmdb_release_date`.
    pub release_date: Option<String>,
    /// Series.
    pub first_aired: Option<String>,
    pub awards: Vec<TitleAward>,
    /// True when any canonical tag is flagged adult.
    pub is_adult: bool,
    /// Series and anime: the episode layout SMG reported, as counts. `None`
    /// on a movie, and on any snapshot captured before the group existed,
    /// which the fact builder reads as *unknown*, never as "no episodes".
    pub series_shape: Option<SnapshotSeriesShape>,
    /// Movies: the earliest release date of each kind. `None` on a series, and
    /// on any snapshot captured before the group existed.
    pub release_dates: Option<SnapshotReleaseDates>,
}

/// A series' episode layout at capture, reduced to what the request facts
/// read. The episode list itself is not stored: a long-running series has
/// thousands of rows and no rule reads one.
///
/// Specials (season 0) are left out of every figure. An episode is *aired*
/// when its air day is on or before the day in question; an episode with no
/// readable air date is never aired.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SnapshotSeriesShape {
    /// Seasons with at least one regular episode.
    pub season_count: i64,
    /// Regular episodes.
    pub episode_count: i64,
    /// Regular episodes whose air day is on or before the capture day.
    pub aired_at_capture: i64,
    /// `YYYY-MM-DD` air days of the regular episodes after the capture day,
    /// ascending, one entry per episode. Kept so a later evaluation can move
    /// the aired line forward without the episode list.
    pub upcoming_air_dates: Vec<String>,
}

impl SnapshotSeriesShape {
    /// Built from the hydration's episode list. The series copy a hydration
    /// hands back for the snapshot carries no episodes, so a shape read from it
    /// would report a known zero for every count.
    pub fn from_episodes(episodes: &[EpisodeMetadata], captured_at: DateTime<Utc>) -> Self {
        let capture_day = captured_at.date_naive();
        let mut seasons = std::collections::BTreeSet::new();
        let mut shape = Self::default();
        for episode in episodes.iter().filter(|episode| episode.season_number != 0) {
            seasons.insert(episode.season_number);
            shape.episode_count += 1;
            match parse_metadata_day(&episode.aired) {
                Some(day) if day <= capture_day => shape.aired_at_capture += 1,
                Some(day) => shape
                    .upcoming_air_dates
                    .push(day.format("%Y-%m-%d").to_string()),
                None => {}
            }
        }
        shape.season_count = seasons.len() as i64;
        shape.upcoming_air_dates.sort();
        shape
    }

    /// Regular episodes aired on or before `day`. A day before the capture day
    /// reads the capture-day figure: the snapshot cannot tell which of those
    /// episodes aired in between.
    pub fn aired_on_or_before(&self, day: NaiveDate) -> i64 {
        let since_capture = self
            .upcoming_air_dates
            .iter()
            .filter(|air| parse_metadata_day(air).is_some_and(|air| air <= day))
            .count() as i64;
        self.aired_at_capture + since_capture
    }

    /// The first regular episode air day after `day`, if one is scheduled.
    pub fn next_air_date_after(&self, day: NaiveDate) -> Option<String> {
        self.upcoming_air_dates
            .iter()
            .find(|air| parse_metadata_day(air).is_some_and(|air| air > day))
            .cloned()
    }
}

/// A movie's earliest release date of each kind at capture, as `YYYY-MM-DD`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SnapshotReleaseDates {
    /// False when SMG had not collected release dates for the title; every
    /// date is then unknown rather than missing.
    pub fetched: bool,
    pub theatrical: Option<String>,
    pub digital: Option<String>,
    pub physical: Option<String>,
}

impl SnapshotReleaseDates {
    /// The release market's earliest date of each kind, else the earliest from
    /// any market: the same choice the lifecycle release-date facts make.
    pub fn from_movie(movie: &MovieMetadata) -> Self {
        let Some(dates) = movie.movie_release_dates.as_ref() else {
            return Self::default();
        };
        let earliest = |market: &[String], any_market: &[String]| {
            earliest_day(market).or_else(|| earliest_day(any_market))
        };
        Self {
            fetched: dates.fetched,
            theatrical: earliest(&dates.theatrical_dates, &dates.any_market_theatrical_dates),
            digital: earliest(&dates.digital_dates, &dates.any_market_digital_dates),
            physical: earliest(&dates.physical_dates, &dates.any_market_physical_dates),
        }
    }
}

fn earliest_day(values: &[String]) -> Option<String> {
    values
        .iter()
        .filter_map(|value| parse_metadata_day(value))
        .min()
        .map(|day| day.format("%Y-%m-%d").to_string())
}

/// A metadata date as a calendar day: `YYYY-MM-DD`, or the UTC day of an
/// RFC3339 timestamp.
pub fn parse_metadata_day(value: &str) -> Option<NaiveDate> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Ok(day) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Some(day);
    }
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.with_timezone(&Utc).date_naive())
}

/// The literal a `to_json` failure falls back to. It is a valid, parseable, explicitly partial
/// snapshot, so a serialization problem degrades to "metadata unavailable ⇒ manual review"
/// instead of writing a broken document into a NOT NULL column.
const UNSERIALIZABLE_SNAPSHOT_JSON: &str =
    r#"{"schema_version":1,"partial":true,"missing":["all"],"source":"unserializable"}"#;

fn non_empty(value: String) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn positive_runtime(minutes: i32) -> Option<i32> {
    (minutes > 0).then_some(minutes)
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

impl MediaRequestMetadataSnapshot {
    pub fn from_movie(movie: &MovieMetadata, captured_at: DateTime<Utc>) -> Self {
        Self {
            schema_version: MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION,
            captured_at: Some(captured_at),
            source: Some("smg_movie".to_string()),
            partial: false,
            missing: Vec::new(),
            genres: movie.genres.clone(),
            canonical_tags: movie.canonical_tags.clone(),
            content_ratings: movie.content_ratings.clone(),
            mdblist: movie.mdblist.clone(),
            ratings: movie.ratings.clone(),
            tmdb_vote_average: finite(movie.tmdb_vote_average),
            tmdb_vote_count: movie.tmdb_vote_count,
            popularity: finite(movie.popularity),
            runtime_minutes: positive_runtime(movie.runtime_minutes),
            original_language: movie.original_language.clone().and_then(non_empty),
            // A movie has no broadcast country or network in SMG's shape; leaving these `None`
            // keeps "not applicable to this facet" distinct from "empty string".
            country: None,
            network: None,
            studio: non_empty(movie.studio.clone()),
            content_status: non_empty(movie.content_status.clone()),
            release_date: movie.tmdb_release_date.clone().and_then(non_empty),
            first_aired: None,
            awards: movie.awards.clone(),
            is_adult: movie.canonical_tags.iter().any(|tag| tag.is_adult),
            series_shape: None,
            release_dates: Some(SnapshotReleaseDates::from_movie(movie)),
        }
    }

    pub fn from_series(
        series: &SeriesMetadata,
        episodes: &[EpisodeMetadata],
        captured_at: DateTime<Utc>,
    ) -> Self {
        Self {
            schema_version: MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION,
            captured_at: Some(captured_at),
            source: Some("smg_series".to_string()),
            partial: false,
            missing: Vec::new(),
            genres: series.genres.clone(),
            canonical_tags: series.canonical_tags.clone(),
            content_ratings: series.content_ratings.clone(),
            mdblist: series.mdblist.clone(),
            ratings: series.ratings.clone(),
            // SMG publishes TMDB vote aggregates and popularity on movies only.
            tmdb_vote_average: None,
            tmdb_vote_count: None,
            popularity: None,
            runtime_minutes: positive_runtime(series.runtime_minutes),
            original_language: series.original_language.clone().and_then(non_empty),
            country: non_empty(series.country.clone()),
            network: non_empty(series.network.clone()),
            studio: None,
            content_status: non_empty(series.content_status.clone()),
            release_date: None,
            first_aired: non_empty(series.first_aired.clone()),
            awards: series.awards.clone(),
            is_adult: series.canonical_tags.iter().any(|tag| tag.is_adult),
            series_shape: Some(SnapshotSeriesShape::from_episodes(episodes, captured_at)),
            release_dates: None,
        }
    }

    /// Nothing could be captured. `reason` is recorded on `source` so the trace says *why* the
    /// snapshot is empty rather than leaving an approver guessing.
    pub fn unavailable(reason: &str) -> Self {
        Self {
            schema_version: MEDIA_REQUEST_SNAPSHOT_SCHEMA_VERSION,
            source: Some(reason.to_string()),
            partial: true,
            missing: vec![SNAPSHOT_GROUP_ALL.to_string()],
            ..Self::default()
        }
    }

    /// Whether `group` (or everything) is unavailable in this snapshot.
    pub fn is_missing(&self, group: &str) -> bool {
        self.missing
            .iter()
            .any(|entry| entry == group || entry == SNAPSHOT_GROUP_ALL)
    }

    pub fn to_json(&self) -> String {
        scryer_codec::json::to_string(self).unwrap_or_else(|error| {
            tracing::warn!(
                error = %error,
                "media request metadata snapshot could not be serialized; storing an explicitly \
                 partial snapshot instead"
            );
            UNSERIALIZABLE_SNAPSHOT_JSON.to_string()
        })
    }

    /// Read a stored document. Never fails: an absent, empty, or unreadable snapshot is a real
    /// state of the world for rows written before this feature (or by a build whose document this
    /// one cannot understand), and it must read back as *unavailable*, never as "no facts", which
    /// a rule would happily treat as an answer.
    pub fn parse(json: &str) -> Self {
        let trimmed = json.trim();
        if trimmed.is_empty() {
            return Self::unavailable("absent");
        }
        match scryer_codec::json::from_str::<Self>(trimmed) {
            Ok(snapshot) if snapshot.schema_version > 0 => snapshot,
            Ok(_) => Self::unavailable("absent"),
            Err(_) => Self::unavailable("unparseable"),
        }
    }
}

/// `MediaRequest` is a domain type and the snapshot is an application concern, so the accessor
/// lives here rather than widening the domain with a serde-parsing method.
pub trait MediaRequestMetadataSnapshotExt {
    /// Parse the stored snapshot. Parsing happens on each call; callers that need it more than
    /// once in a hot path should bind it.
    fn metadata_snapshot(&self) -> MediaRequestMetadataSnapshot;
}

impl MediaRequestMetadataSnapshotExt for scryer_domain::MediaRequest {
    fn metadata_snapshot(&self) -> MediaRequestMetadataSnapshot {
        MediaRequestMetadataSnapshot::parse(&self.metadata_snapshot_json)
    }
}
