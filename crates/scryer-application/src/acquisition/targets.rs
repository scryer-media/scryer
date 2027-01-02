//! Derived acquisition targets. A scope is a target iff it is
//! monitored and its current primary file does not satisfy the effective
//! requirements — computed from library state, never persisted. The
//! background walk keeps its copy in memory and patches it on change (see
//! [`crate::acquisition::target_cache`]).
//! `missing` targets have no primary file; `cutoff_upgrade` targets have a file
//! strictly below the profile cutoff. The background acquisition cursor and the
//! wanted views read this same derivation, so the searcher and the UI agree on
//! the target set by construction. A scope whose file satisfies requirements is
//! never in this set and is therefore never actively searched.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use scryer_domain::{MediaFacet, MovieReleaseDates};

use super::*;
use crate::acquisition::convergence::convergence_scope_key;
use crate::acquisition_policy::{episode_search_window_is_open, parse_schedule_baseline_date};
use crate::contracts::SubmissionScope;
use crate::types::{MovieAvailabilityDecision, MovieAvailabilityStatus};

/// An aired episode stays **hot** (converges promptly, high candidate value to
/// the upstream scheduler) this long after air; beyond it the scope drains via
/// the paced cold lane.
const HOT_EPISODE_AIR_WINDOW_DAYS: i64 = 14;

/// A movie is hot this long after its release date, and this long before a
/// future one.
const HOT_MOVIE_RELEASE_WINDOW_DAYS: i64 = 30;

/// A freshly added title's scopes are hot this long after the add, regardless
/// of air/release age — the user just asked for it, so it converges promptly
/// (still paced per-host by the scheduler).
const HOT_RECENTLY_ADDED_WINDOW_DAYS: i64 = 3;

/// The soonest instant, per title, at which the passage of time alone could
/// change that title's derived targets: an episode's search window opening, a
/// movie reaching its availability date, or a scope leaving the hot lane.
///
/// Derivation reads `now` in exactly these places and nowhere else, so a
/// target set derived at `now` stays exact until the earliest instant noted
/// here, unless the library itself changes.
#[derive(Debug, Default)]
pub(crate) struct TargetTransitions {
    by_title: HashMap<String, DateTime<Utc>>,
}

impl TargetTransitions {
    fn note(&mut self, title_id: &str, at: Option<DateTime<Utc>>, now: &DateTime<Utc>) {
        let Some(at) = at.filter(|at| at > now) else {
            return;
        };
        self.by_title
            .entry(title_id.to_string())
            .and_modify(|soonest| *soonest = (*soonest).min(at))
            .or_insert(at);
    }

    /// When the recent-add window for `created_at` closes, if it is open.
    fn note_recent_add(&mut self, title_id: &str, created_at: &str, now: &DateTime<Utc>) {
        self.note(
            title_id,
            parse_schedule_baseline_date(Some(created_at))
                .map(|created| created + Duration::days(HOT_RECENTLY_ADDED_WINDOW_DAYS)),
            now,
        );
    }

    /// The next edge of a movie's hot release window.
    fn note_movie_release_window(
        &mut self,
        title_id: &str,
        release: Option<&str>,
        now: &DateTime<Utc>,
    ) {
        let window = Duration::days(HOT_MOVIE_RELEASE_WINDOW_DAYS);
        if let Some(release) = parse_schedule_baseline_date(release) {
            let opens = release - window;
            self.note(
                title_id,
                Some(if *now < opens {
                    opens
                } else {
                    release + window
                }),
                now,
            );
        }
    }

    pub(crate) fn soonest_for(&self, title_id: &str) -> Option<DateTime<Utc>> {
        self.by_title.get(title_id).copied()
    }

    pub(crate) fn into_soonest(self) -> impl Iterator<Item = (String, DateTime<Utc>)> {
        self.by_title.into_iter()
    }
}

/// One derived acquisition target: a monitored scope whose current files do not
/// satisfy requirements, plus the coordinates the acquisition cursor and the
/// search pipeline need to act on it.
#[derive(Clone, Debug)]
pub struct AcquisitionTarget {
    /// Stable coverage key (`convergence_scope_key`) shared by cursor rotation
    /// and the convergence ledger.
    pub scope_key: String,
    pub title_id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    /// "movie" | "episode" | "series_movie" — drives query building downstream.
    pub media_type: String,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    /// Recent air/release/add → hot lane (high candidate value); long-tail and
    /// upgrades → cold lane (low value, drained under scheduler backpressure).
    pub is_hot: bool,
    /// Whether this scope is hot because *its own* air/release date is recent,
    /// rather than only because its title was added in the last few days.
    ///
    /// Both halves are hot, but they are not equally urgent. A freshly added
    /// series contributes its whole back catalog to the hot lane at once, and a
    /// newly aired episode of a show that is already in the library must not
    /// queue behind that block. The batch selector therefore orders air-date
    /// heat ahead of recently-added heat.
    pub hot_by_air_date: bool,
    /// Whether a primary file already occupies this scope.
    ///
    /// The two derivations differ by exactly this: `derive_missing_targets_with_transitions`
    /// yields scopes with nothing on disk, `derive_cutoff_targets` yields scopes
    /// that have a file but sit below cutoff. Recording it here replaces reading
    /// `wanted_items.current_score.is_some()` as a proxy for "something landed",
    /// which was true in only one of that column's five lifecycle states.
    pub occupied: bool,
    /// The quality profile this target acquires for; main unless the title
    /// keeps files under an added quality profile too.
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// A monitored movie with no file that automatic search is waiting on: its
/// availability gate has not opened. The Waiting view lists it with the reason
/// it is held, but it is not a target, so no search acts on it.
#[derive(Clone, Debug)]
pub struct HeldMovie {
    pub scope_key: String,
    pub title_id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    pub availability: crate::types::MovieAvailabilityProjection,
}

/// Which side of the availability gate one missing derivation builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MissingScopeSet {
    /// The scopes search acts on: the walk, RSS and the Missing view.
    Targets,
    /// The movies held behind their availability gate, for the Waiting view.
    HeldMovies,
}

/// The missing scopes of one derivation: the targets search acts on, or the
/// movies it is waiting on, as its [`MissingScopeSet`] asks.
#[derive(Clone, Debug, Default)]
struct MissingScopes {
    targets: Vec<AcquisitionTarget>,
    held_movies: Vec<HeldMovie>,
}

/// Whether `date` (RFC3339 or `YYYY-MM-DD`) falls within the trailing
/// `window_days` before `now`. Future dates count as recent: an episode inside
/// its pre-air window is the hottest target there is.
fn date_is_recent(date: Option<&str>, now: &DateTime<Utc>, window_days: i64) -> bool {
    parse_schedule_baseline_date(date)
        .is_some_and(|baseline| *now - baseline < Duration::days(window_days))
}

/// Whether a movie's release `date` puts it in the hot lane: within the
/// trailing `HOT_MOVIE_RELEASE_WINDOW_DAYS` after the date, or within the same
/// number of days before a future date. A movie announced for a date years
/// away is not hot just because the date has not passed.
fn movie_release_is_hot(date: Option<&str>, now: &DateTime<Utc>) -> bool {
    let window = Duration::days(HOT_MOVIE_RELEASE_WINDOW_DAYS);
    parse_schedule_baseline_date(date).is_some_and(|release| {
        if release > *now {
            release - *now <= window
        } else {
            *now - release < window
        }
    })
}

/// Whether a movie has reached its configured availability threshold and may be
/// acquired, judged from the legacy title dates only. `announced` is always
/// available; `in_cinemas` opens on the theatrical date and `released` on the
/// estimated theatrical-plus-90-days date (see `movie_availability_decision`).
pub(crate) fn movie_is_available_for_acquisition(
    first_aired: Option<&str>,
    digital_release_date: Option<&str>,
    availability: &str,
    now: &DateTime<Utc>,
) -> bool {
    movie_availability_decision(
        None,
        true,
        first_aired,
        digital_release_date,
        MovieAvailabilityPolicy {
            minimum_availability: Some(availability),
            default_minimum_availability: availability,
            release_market: "US",
            delay_days: 0,
        },
        now,
    )
    .status
        == MovieAvailabilityStatus::Available
}

#[derive(Clone, Copy)]
pub(crate) struct MovieAvailabilityPolicy<'a> {
    pub minimum_availability: Option<&'a str>,
    /// The instance default, read when the title has no threshold of its own.
    pub default_minimum_availability: &'a str,
    pub release_market: &'a str,
    pub delay_days: i32,
}

pub(crate) fn movie_availability_decision(
    release_dates: Option<&MovieReleaseDates>,
    legacy_metadata_fetched: bool,
    legacy_theatrical_date: Option<&str>,
    legacy_digital_date: Option<&str>,
    policy: MovieAvailabilityPolicy<'_>,
    now: &DateTime<Utc>,
) -> MovieAvailabilityDecision {
    let availability = policy
        .minimum_availability
        .unwrap_or(policy.default_minimum_availability);
    if !matches!(availability, "in_cinemas" | "released") {
        return movie_availability_result(
            MovieAvailabilityStatus::Available,
            None,
            false,
            "announced",
        );
    }

    // A worldwide rung names itself in the reason, whatever the status, so the
    // operator can see the date was not read from the selected market.
    let mut rung_reason: Option<&'static str> = None;
    let (base_date, estimated) = if let Some(release_dates) = release_dates {
        if !release_dates.fetched {
            return movie_availability_result(
                MovieAvailabilityStatus::Unknown,
                None,
                false,
                "release_dates_unknown",
            );
        }
        if !release_dates
            .market
            .eq_ignore_ascii_case(policy.release_market)
        {
            return movie_availability_result(
                MovieAvailabilityStatus::Unknown,
                None,
                false,
                "release_market_refresh_pending",
            );
        }

        match availability {
            "in_cinemas" => {
                if let Some(date) = earliest_movie_release_date(&release_dates.theatrical_dates) {
                    (date, false)
                } else {
                    match worldwide_theatrical_rung(release_dates) {
                        Some(rung) => {
                            rung_reason = Some(rung.reason);
                            (rung.date, true)
                        }
                        None => {
                            return movie_availability_result(
                                MovieAvailabilityStatus::Unknown,
                                None,
                                false,
                                "theatrical_release_date_unknown",
                            );
                        }
                    }
                }
            }
            "released" => {
                let home_dates_present = !release_dates.digital_dates.is_empty()
                    || !release_dates.physical_dates.is_empty();
                let earliest_home_date = earliest_movie_release_date(&release_dates.digital_dates)
                    .into_iter()
                    .chain(earliest_movie_release_date(&release_dates.physical_dates))
                    .min();
                if let Some(date) = earliest_home_date {
                    (date, false)
                } else if home_dates_present {
                    return movie_availability_result(
                        MovieAvailabilityStatus::Unknown,
                        None,
                        false,
                        "home_release_date_unusable",
                    );
                } else if let Some(theatrical) =
                    earliest_movie_release_date(&release_dates.theatrical_dates)
                {
                    {
                        let Some(estimated) = theatrical
                            .checked_add_signed(Duration::days(THEATRICAL_TO_HOME_ESTIMATE_DAYS))
                        else {
                            return movie_availability_result(
                                MovieAvailabilityStatus::Unknown,
                                None,
                                true,
                                "effective_release_date_out_of_range",
                            );
                        };
                        (estimated, true)
                    }
                } else {
                    match worldwide_home_rung(release_dates) {
                        WorldwideHomeRung::Dated(rung) => {
                            rung_reason = Some(rung.reason);
                            (rung.date, true)
                        }
                        WorldwideHomeRung::Unusable => {
                            return movie_availability_result(
                                MovieAvailabilityStatus::Unknown,
                                None,
                                false,
                                "home_release_date_unusable",
                            );
                        }
                        WorldwideHomeRung::OutOfRange => {
                            return movie_availability_result(
                                MovieAvailabilityStatus::Unknown,
                                None,
                                true,
                                "effective_release_date_out_of_range",
                            );
                        }
                        WorldwideHomeRung::Unknown => {
                            return movie_availability_result(
                                MovieAvailabilityStatus::Unknown,
                                None,
                                false,
                                "home_release_date_unknown",
                            );
                        }
                    }
                }
            }
            _ => unreachable!("availability was checked above"),
        }
    } else {
        // Before release-date metadata existed, Scryer treated the legacy
        // first-aired/digital pair as the US market. Preserve that behavior for
        // hydrated titles; never infer dates for newly added, unhydrated titles.
        if !legacy_metadata_fetched || !policy.release_market.eq_ignore_ascii_case("US") {
            return movie_availability_result(
                MovieAvailabilityStatus::Unknown,
                None,
                false,
                "release_dates_unknown",
            );
        }
        // `digital_release_date` is filled from the metadata gateway's TMDB
        // primary release date, which is the theatrical date, not a digital
        // one. Both legacy columns therefore describe the theatrical release:
        // `in_cinemas` opens on the earliest of them and `released` opens an
        // estimated 90 days later. Neither is ever read as a home release.
        let legacy_theatrical = legacy_theatrical_date
            .into_iter()
            .chain(legacy_digital_date)
            .filter_map(parse_movie_release_date)
            .min();
        match availability {
            "in_cinemas" => {
                let Some(date) = legacy_theatrical else {
                    return movie_availability_result(
                        MovieAvailabilityStatus::Unknown,
                        None,
                        false,
                        "theatrical_release_date_unknown",
                    );
                };
                (date, false)
            }
            "released" => {
                let Some(theatrical) = legacy_theatrical else {
                    return movie_availability_result(
                        MovieAvailabilityStatus::Unknown,
                        None,
                        false,
                        "home_release_date_unknown",
                    );
                };
                let Some(estimated) =
                    theatrical.checked_add_signed(Duration::days(THEATRICAL_TO_HOME_ESTIMATE_DAYS))
                else {
                    return movie_availability_result(
                        MovieAvailabilityStatus::Unknown,
                        None,
                        true,
                        "effective_release_date_out_of_range",
                    );
                };
                (estimated, true)
            }
            _ => unreachable!("availability was checked above"),
        }
    };

    let Some(effective_date) =
        base_date.checked_add_signed(Duration::days(i64::from(policy.delay_days)))
    else {
        return movie_availability_result(
            MovieAvailabilityStatus::Unknown,
            None,
            estimated,
            "effective_release_date_out_of_range",
        );
    };
    let status = if effective_date <= now.date_naive() {
        MovieAvailabilityStatus::Available
    } else {
        MovieAvailabilityStatus::Waiting
    };
    let reason = rung_reason.unwrap_or(if status == MovieAvailabilityStatus::Waiting {
        "waiting_for_release_date"
    } else {
        "available"
    });
    movie_availability_result(status, Some(effective_date), estimated, reason)
}

/// The typical gap between a US theatrical release and its home release
/// (measured median: 88 days). It is the only amount a decision adds to a
/// stored date before the policy delay, which is what lets the calendar bound
/// the stored dates that can land a movie inside its range.
pub(crate) const THEATRICAL_TO_HOME_ESTIMATE_DAYS: i64 = 90;

struct WorldwideRung {
    date: NaiveDate,
    reason: &'static str,
}

enum WorldwideHomeRung {
    Dated(WorldwideRung),
    Unusable,
    OutOfRange,
    Unknown,
}

fn earliest_worldwide_home_date(release_dates: &MovieReleaseDates) -> Option<NaiveDate> {
    earliest_movie_release_date(&release_dates.any_market_digital_dates)
        .into_iter()
        .chain(earliest_movie_release_date(
            &release_dates.any_market_physical_dates,
        ))
        .min()
}

/// `released` when the selected market has no home or theatrical date: the
/// earliest home release in any country, else (when no country's home date is
/// unreadable) the earliest theatrical release anywhere plus the estimate. A
/// movie with only premiere or TV events stays unknown.
fn worldwide_home_rung(release_dates: &MovieReleaseDates) -> WorldwideHomeRung {
    if let Some(date) = earliest_worldwide_home_date(release_dates) {
        return WorldwideHomeRung::Dated(WorldwideRung {
            date,
            reason: "home_release_date_estimated_worldwide",
        });
    }
    if release_dates.any_market_home_dates_unusable {
        return WorldwideHomeRung::Unusable;
    }
    let Some(theatrical) = earliest_movie_release_date(&release_dates.any_market_theatrical_dates)
    else {
        return WorldwideHomeRung::Unknown;
    };
    match theatrical.checked_add_signed(Duration::days(THEATRICAL_TO_HOME_ESTIMATE_DAYS)) {
        Some(date) => WorldwideHomeRung::Dated(WorldwideRung {
            date,
            reason: "home_release_date_estimated_from_worldwide_theatrical",
        }),
        None => WorldwideHomeRung::OutOfRange,
    }
}

/// `in_cinemas` when the selected market has no theatrical date: the earliest
/// theatrical release in any country, else the earliest home release anywhere.
fn worldwide_theatrical_rung(release_dates: &MovieReleaseDates) -> Option<WorldwideRung> {
    if let Some(date) = earliest_movie_release_date(&release_dates.any_market_theatrical_dates) {
        return Some(WorldwideRung {
            date,
            reason: "theatrical_release_date_estimated_worldwide",
        });
    }
    earliest_worldwide_home_date(release_dates).map(|date| WorldwideRung {
        date,
        reason: "theatrical_release_date_estimated_from_worldwide_home",
    })
}

fn earliest_movie_release_date(dates: &[String]) -> Option<NaiveDate> {
    dates
        .iter()
        .filter_map(|date| parse_movie_release_date(date))
        .min()
}

fn parse_movie_release_date(value: &str) -> Option<NaiveDate> {
    let value = value.trim();
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .or_else(|| {
            chrono::DateTime::parse_from_rfc3339(value)
                .ok()
                .map(|date| date.with_timezone(&Utc).date_naive())
        })
}

fn movie_availability_result(
    status: MovieAvailabilityStatus,
    effective_date: Option<NaiveDate>,
    estimated: bool,
    reason: &str,
) -> MovieAvailabilityDecision {
    MovieAvailabilityDecision {
        status,
        effective_date: effective_date.map(|date| date.format("%Y-%m-%d").to_string()),
        estimated,
        reason: reason.to_string(),
    }
}

/// The gate decision for one title under the title, library, facet
/// precedence `policies` resolves.
pub(crate) fn movie_availability_decision_for_title(
    title: &scryer_domain::Title,
    policies: &crate::settings::runtime::MovieAvailabilityPolicies,
    now: &DateTime<Utc>,
) -> MovieAvailabilityDecision {
    movie_availability_decision(
        title.movie_release_dates.as_ref(),
        title.metadata_fetched_at.is_some(),
        title.first_aired.as_deref(),
        title.digital_release_date.as_deref(),
        policies
            .for_library(&title.library_id)
            .policy(title.min_availability.as_deref()),
        now,
    )
}

/// The batch to evaluate this cycle plus the new per-lane resume positions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CursorSelection {
    /// Indices into the input targets, in evaluation order (hot first — air-date
    /// heat before recently-added heat — then cold in rotation order).
    pub indices: Vec<usize>,
    /// The cold scope_key to resume *after* next cycle (rotating cursor),
    /// carried forward unchanged when the cold lane did not advance.
    pub resume_after: Option<String>,
    /// The hot scope_key to resume *after* next cycle. The hot lane rotates for
    /// the same reason the cold one does: a hot set larger than `max_scopes`
    /// would otherwise re-evaluate its head every cycle and never reach its
    /// tail. Carried forward unchanged when the hot lane did not advance.
    pub hot_resume_after: Option<String>,
}

/// Numeric `(season, episode)` walk order for a target's scope work.
///
/// Derived order is the datastore's row order — `list_missing_scope_candidates`
/// orders by episode id, which is a random UUID — so a title's episodes arrive
/// shuffled. Sorting on this key makes a title's walk predictable: S01E01
/// first, unnumbered scopes last, and a stable sort keeps the derived order
/// among equals.
pub(crate) fn scope_walk_order_key(target: &AcquisitionTarget) -> (u32, u32) {
    fn parse(value: Option<&String>) -> u32 {
        value
            .map(|value| value.trim())
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(u32::MAX)
    }

    (
        parse(target.season_number.as_ref()),
        parse(target.episode_number.as_ref()),
    )
}

/// Select the background acquisition batch for one cycle. Scheduler backpressure is
/// the pace; this only bounds how many scopes get *evaluated* (coverage lookup,
/// routing resolve, fingerprint compute) per tick:
/// - **hot targets first** (recent = high candidate value), rotating after
///   `hot_resume_after` so a hot set larger than `max_scopes` cannot starve its
///   tail, and ordered air-date heat before recently-added heat;
/// - then **cold targets rotating** after `resume_after` (wrapping once), so
///   every cold scope gets a turn and a stuck head never starves the tail;
/// - stop once `max_scopes` are selected — the evaluation cost ceiling, sized
///   above the scheduler's per-tick admission capacity so it never becomes the
///   effective rate limiter.
///
/// Rotation decides *which* hot targets get a turn; the priority sort decides
/// the order they are walked in. Keeping those separate is what lets the hot
/// lane both drain fairly and still put a newly aired episode ahead of a
/// freshly added title's back catalog on every cycle, wherever the cursor
/// happens to sit.
///
/// Host availability is checked during evaluation (after routing resolves),
/// not here — the enumeration stays cheap. Returns the new resume positions:
/// the last scope_key each lane *considered*, so both cursors always advance.
///
/// `already_walked` holds the scopes this cycle has selected before. A cycle
/// that tops its batch up selects again from where the cursors stopped; a
/// scope it already walked is considered, so the cursor passes it, but is not
/// selected twice.
pub(crate) fn select_background_acquisition_batch(
    targets: &[AcquisitionTarget],
    hot_resume_after: Option<&str>,
    resume_after: Option<&str>,
    max_scopes: usize,
    already_walked: &HashSet<usize>,
) -> CursorSelection {
    let mut selection = CursorSelection {
        indices: Vec::new(),
        resume_after: resume_after.map(str::to_string),
        hot_resume_after: hot_resume_after.map(str::to_string),
    };
    if max_scopes == 0 {
        return selection;
    }

    // Hot targets: always considered first, rotating after `hot_resume_after`
    // and wrapping once. They do not move the cold rotation cursor.
    let hot: Vec<usize> = targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.is_hot)
        .map(|(index, _)| index)
        .collect();
    if !hot.is_empty() {
        let start = hot_resume_after
            .and_then(|after| {
                hot.iter()
                    .position(|index| targets[*index].scope_key == after)
            })
            .map_or_default(|position| position + 1);
        let mut selected_hot = Vec::new();
        for offset in 0..hot.len() {
            if selected_hot.len() >= max_scopes {
                break;
            }
            let index = hot[(start + offset) % hot.len()];
            selection.hot_resume_after = Some(targets[index].scope_key.clone());
            if !already_walked.contains(&index) {
                selected_hot.push(index);
            }
        }
        // Air-date heat leads, then recently-added heat, each in derived order.
        // `sort_by_key` is stable, and the index tie-break makes the order total
        // so a wrap never leaves the batch ordered by where the cursor sat.
        selected_hot.sort_by_key(|index| (!targets[*index].hot_by_air_date, *index));
        selection.indices = selected_hot;
        if selection.indices.len() >= max_scopes {
            return selection;
        }
    }

    // Cold targets: rotate starting after `resume_after`, wrapping once.
    let cold: Vec<usize> = targets
        .iter()
        .enumerate()
        .filter(|(_, target)| !target.is_hot)
        .map(|(index, _)| index)
        .collect();
    if cold.is_empty() {
        return selection;
    }
    let start = resume_after
        .and_then(|after| {
            cold.iter()
                .position(|index| targets[*index].scope_key == after)
        })
        .map_or_default(|position| position + 1);
    for offset in 0..cold.len() {
        if selection.indices.len() >= max_scopes {
            break;
        }
        let index = cold[(start + offset) % cold.len()];
        selection.resume_after = Some(targets[index].scope_key.clone());
        if !already_walked.contains(&index) {
            selection.indices.push(index);
        }
    }
    selection
}

impl AppUseCase {
    /// The acquisition-state row for a scope, if any. Dispatch mirrors the
    /// state row's uniqueness shapes: episode first (an episode target may also
    /// carry its collection id), then series-movie link, then collection, then
    /// the bare title.
    pub(crate) async fn find_wanted_state_for_scope(
        &self,
        title_id: &str,
        episode_id: Option<&str>,
        collection_id: Option<&str>,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        self.find_wanted_state_for_scope_in_slot(
            title_id,
            episode_id,
            collection_id,
            series_movie_link_id,
            &scryer_domain::ProfileSlot::main(),
        )
        .await
    }

    /// [`Self::find_wanted_state_for_scope`] under one of the title's quality
    /// profiles.
    pub(crate) async fn find_wanted_state_for_scope_in_slot(
        &self,
        title_id: &str,
        episode_id: Option<&str>,
        collection_id: Option<&str>,
        series_movie_link_id: Option<&str>,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        // Episode rows carry their owning collection id too; the collection
        // key only matches a row that is not an episode's.
        let scope = if let Some(episode_id) = episode_id {
            AcquisitionScopeKey::Episode(episode_id)
        } else if let Some(link_id) = series_movie_link_id {
            AcquisitionScopeKey::SeriesMovieLink(link_id)
        } else if let Some(collection_id) = collection_id {
            AcquisitionScopeKey::Collection(collection_id)
        } else {
            AcquisitionScopeKey::Title
        };
        self.services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_for_scope_in_slot(title_id, scope, profile_slot)
            .await
    }

    /// The monitored, fileless movies held behind their availability gate,
    /// across every library. They are not targets: the walk and RSS never
    /// build them, and only the Waiting view asks for them.
    pub(crate) async fn derive_held_movies(
        &self,
        now: &DateTime<Utc>,
    ) -> AppResult<Vec<HeldMovie>> {
        Ok(self
            .derive_missing_scopes_with_transitions(
                now,
                None,
                true,
                &mut TargetTransitions::default(),
                MissingScopeSet::HeldMovies,
            )
            .await?
            .held_movies)
    }

    /// The derived missing-target set: monitored scopes with no primary
    /// file that have crossed their availability gate — episodes inside the
    /// pre-air window, movies past `min_availability`, series-movie links with
    /// the filler opt-in honored.
    pub(crate) async fn derive_missing_targets_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let started = std::time::Instant::now();
        let targets = self
            .derive_missing_targets_with_transitions(
                now,
                title_id,
                respect_title_monitoring,
                &mut TargetTransitions::default(),
            )
            .await;
        if title_id.is_none() {
            crate::acquisition::walk_metrics::record_derivation(
                crate::acquisition::walk_metrics::DerivationPass::Missing,
                started.elapsed(),
            );
        }
        targets
    }

    /// The library-wide missing targets with their time transitions, timed as
    /// the missing sub-pass.
    pub(crate) async fn derive_missing_targets_timed(
        &self,
        now: &DateTime<Utc>,
        transitions: &mut TargetTransitions,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let started = std::time::Instant::now();
        let targets = self
            .derive_missing_targets_with_transitions(now, None, true, transitions)
            .await;
        crate::acquisition::walk_metrics::record_derivation(
            crate::acquisition::walk_metrics::DerivationPass::Missing,
            started.elapsed(),
        );
        targets
    }

    /// The missing targets, noting in `transitions` when each title's targets
    /// next change with time alone.
    pub(crate) async fn derive_missing_targets_with_transitions(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        transitions: &mut TargetTransitions,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        Ok(self
            .derive_missing_scopes_with_transitions(
                now,
                title_id,
                respect_title_monitoring,
                transitions,
                MissingScopeSet::Targets,
            )
            .await?
            .targets)
    }

    /// One pass over the fileless monitored scopes, building the side of the
    /// availability gate `scope_set` names. The walk, RSS and the Missing view
    /// build the targets and no held movie; the Waiting view builds the held
    /// movies and no target.
    async fn derive_missing_scopes_with_transitions(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        transitions: &mut TargetTransitions,
        scope_set: MissingScopeSet,
    ) -> AppResult<MissingScopes> {
        let movie_availability = self.movie_availability_policies().await?;
        // Read once per derivation: while the Movie facet is off, its titles
        // are frozen and a series movie paired with one searches for itself.
        let follow_linked_movies = !self.disabled_facets().await?.contains(&MediaFacet::Movie);
        let mut candidates = self
            .services
            .library
            .media_files
            .list_missing_scope_candidates_for_search(
                title_id,
                respect_title_monitoring,
                follow_linked_movies,
            )
            .await?;
        if scope_set == MissingScopeSet::HeldMovies {
            // Only a movie is held behind its availability gate.
            candidates.episodes.clear();
            candidates.series_movie_links.clear();
        }
        if scope_set == MissingScopeSet::HeldMovies {
            // A held movie waits on its availability gate, which no quality
            // profile changes, so the main profile's candidates list each once.
            return Ok(MissingScopes {
                targets: Vec::new(),
                held_movies: self.held_movies(candidates, now, &movie_availability),
            });
        }
        let mut targets = Vec::new();
        let main = scryer_domain::ProfileSlot::main();
        self.push_missing_targets(
            candidates,
            now,
            &movie_availability,
            transitions,
            &main,
            &mut targets,
        )
        .await;

        // Each added quality profile is acquired on its own: a title keeps
        // wanting it while its main profile is satisfied, and the other way
        // round. One candidate read per added key, and one batched read of
        // which titles keep which keys; a pass with no added profile reads
        // nothing more.
        // A failed read of the added keys never costs main its targets: the
        // pass goes on with main alone and tries the added keys next time.
        let added_keys = match self.added_profile_keys().await {
            Ok(keys) => keys,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "added quality profiles could not be read; this pass searches main profiles only"
                );
                Vec::new()
            }
        };
        if !added_keys.is_empty() {
            let mut per_key = Vec::with_capacity(added_keys.len());
            for key in added_keys {
                let candidates = self
                    .services
                    .library
                    .media_files
                    .list_missing_scope_candidates_for_slot(
                        title_id,
                        respect_title_monitoring,
                        follow_linked_movies,
                        &key,
                    )
                    .await?;
                per_key.push((key, candidates));
            }
            let mut title_ids = per_key
                .iter()
                .flat_map(|(_, candidates)| {
                    candidates
                        .episodes
                        .iter()
                        .map(|episode| episode.title_id.clone())
                        .chain(candidates.titles.iter().map(|title| title.title_id.clone()))
                        .chain(
                            candidates
                                .series_movie_links
                                .iter()
                                .map(|link| link.title_id.clone()),
                        )
                })
                .collect::<Vec<_>>();
            title_ids.sort();
            title_ids.dedup();
            let effective = self
                .services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(&title_ids)
                .await?;
            let keeps = |title_id: &str, key: &scryer_domain::ProfileSlot| {
                effective
                    .get(title_id)
                    .is_some_and(|slots| slots.iter().any(|slot| &slot.profile_slot() == key))
            };
            for (key, mut candidates) in per_key {
                candidates
                    .episodes
                    .retain(|episode| keeps(&episode.title_id, &key));
                candidates
                    .titles
                    .retain(|title| keeps(&title.title_id, &key));
                candidates
                    .series_movie_links
                    .retain(|link| keeps(&link.title_id, &key));
                self.push_missing_targets(
                    candidates,
                    now,
                    &movie_availability,
                    transitions,
                    &key,
                    &mut targets,
                )
                .await;
            }
        }

        Ok(MissingScopes {
            targets,
            held_movies: Vec::new(),
        })
    }

    /// The movies among `candidates` held behind their availability gate,
    /// each with why it waits.
    fn held_movies(
        &self,
        candidates: crate::MissingScopeCandidates,
        now: &DateTime<Utc>,
        movie_availability: &crate::settings::runtime::MovieAvailabilityPolicies,
    ) -> Vec<HeldMovie> {
        let mut held_movies = Vec::new();
        for title in candidates.titles {
            let Some(facet) = MediaFacet::parse(&title.title_facet) else {
                continue;
            };
            if self
                .facet_registry
                .get(&facet)
                .is_some_and(|handler| handler.has_episodes())
            {
                continue;
            }
            let settings = movie_availability.for_library(&title.library_id);
            let availability = movie_availability_decision(
                title.movie_release_dates.as_ref(),
                title.metadata_fetched,
                title.first_aired.as_deref(),
                title.digital_release_date.as_deref(),
                settings.policy(title.min_availability.as_deref()),
                now,
            );
            if availability.status == MovieAvailabilityStatus::Available {
                continue;
            }
            let Some(scope_key) = convergence_scope_key(&SubmissionScope::Title, &title.title_id)
            else {
                continue;
            };
            held_movies.push(HeldMovie {
                scope_key,
                title_id: title.title_id,
                library_id: title.library_id,
                facet,
                availability: crate::types::MovieAvailabilityProjection {
                    status: availability.status.as_str().to_string(),
                    effective_date: availability.effective_date,
                    estimated: availability.estimated,
                    reason: availability.reason,
                    release_market: settings.release_market.clone(),
                    minimum_availability: title
                        .min_availability
                        .unwrap_or_else(|| settings.default_availability.clone()),
                },
            });
        }
        held_movies
    }

    /// Every added quality profile key any library holds, each once. Read
    /// from the store only when the kept answer is missing or was invalidated
    /// by a change to a library's added profiles.
    pub(crate) async fn added_profile_keys(&self) -> AppResult<Vec<scryer_domain::ProfileSlot>> {
        let cache = &self.runtime.acquisition.added_profile_keys;
        let generation = cache.generation();
        if let Some(keys) = cache.get() {
            return Ok(keys);
        }
        let mut keys = self
            .services
            .library
            .quality_profile_slots
            .list_all_library_profile_slots()
            .await?
            .into_iter()
            .map(|slot| slot.profile_slot)
            .filter(|key| !key.is_main())
            .collect::<Vec<_>>();
        keys.sort();
        keys.dedup();
        cache.store(generation, keys.clone());
        Ok(keys)
    }

    /// Each title's added quality profiles with the profile each one names,
    /// by title id. Reads nothing more when no library adds a profile; else
    /// one read of the titles' profiles and one of the profile catalog. An
    /// added profile naming a profile that no longer exists is left out. A
    /// failed read never costs main its targets: the pass goes on with main
    /// alone.
    async fn added_profiles_for_titles(
        &self,
        titles: &[(scryer_domain::Title, std::sync::Arc<QualityProfile>)],
    ) -> HashMap<String, Vec<(scryer_domain::ProfileSlot, QualityProfile)>> {
        match self.read_added_profiles_for_titles(titles).await {
            Ok(added) => added,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "added quality profiles could not be read; this pass judges main profiles only"
                );
                HashMap::new()
            }
        }
    }

    async fn read_added_profiles_for_titles(
        &self,
        titles: &[(scryer_domain::Title, std::sync::Arc<QualityProfile>)],
    ) -> AppResult<HashMap<String, Vec<(scryer_domain::ProfileSlot, QualityProfile)>>> {
        if titles.is_empty() || self.added_profile_keys().await?.is_empty() {
            return Ok(HashMap::new());
        }
        let title_ids: Vec<String> = titles.iter().map(|(title, _)| title.id.clone()).collect();
        let slots_by_title = self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(&title_ids)
            .await?;
        let catalog = self.load_quality_profiles().await?;
        let mut added: HashMap<String, Vec<(scryer_domain::ProfileSlot, QualityProfile)>> =
            HashMap::new();
        for (title_id, slots) in slots_by_title {
            for slot in slots {
                let scryer_domain::EffectiveProfileSlot::Added {
                    profile_slot,
                    quality_profile_id,
                    ..
                } = slot
                else {
                    continue;
                };
                if let Some(profile) =
                    crate::settings::runtime::quality_profile_by_id(&catalog, &quality_profile_id)?
                {
                    added
                        .entry(title_id.clone())
                        .or_default()
                        .push((profile_slot, profile.clone()));
                }
            }
        }
        Ok(added)
    }

    /// The missing targets `candidates` yield under one quality profile key.
    async fn push_missing_targets(
        &self,
        candidates: crate::MissingScopeCandidates,
        now: &DateTime<Utc>,
        movie_availability: &crate::settings::runtime::MovieAvailabilityPolicies,
        transitions: &mut TargetTransitions,
        profile_slot: &scryer_domain::ProfileSlot,
        targets: &mut Vec<AcquisitionTarget>,
    ) {
        for episode in candidates.episodes {
            let Some(facet) = MediaFacet::parse(&episode.title_facet) else {
                continue;
            };
            if !self
                .facet_registry
                .get(&facet)
                .is_some_and(|handler| handler.has_episodes())
            {
                continue;
            }
            // Active search requires a schedule. RSS can accept an undated
            // posting, but shares the pre-air window when the date is known.
            if !episode_search_window_is_open(episode.air_date.as_deref(), now) {
                transitions.note(
                    &episode.title_id,
                    parse_schedule_baseline_date(episode.air_date.as_deref()).map(|baseline| {
                        baseline
                            - Duration::hours(
                                crate::acquisition::policy::EPISODE_PRE_AIR_WINDOW_HOURS,
                            )
                    }),
                    now,
                );
                continue;
            }
            let scope = SubmissionScope::Episode {
                episode_id: episode.episode_id.clone(),
            };
            let Some(scope_key) = convergence_scope_key(&scope, &episode.title_id) else {
                continue;
            };
            let scope_key = profile_slot.scope_key(&scope_key);
            let hot_by_air_date = date_is_recent(
                episode.air_date.as_deref(),
                now,
                HOT_EPISODE_AIR_WINDOW_DAYS,
            );
            if hot_by_air_date {
                transitions.note(
                    &episode.title_id,
                    parse_schedule_baseline_date(episode.air_date.as_deref())
                        .map(|baseline| baseline + Duration::days(HOT_EPISODE_AIR_WINDOW_DAYS)),
                    now,
                );
            }
            transitions.note_recent_add(&episode.title_id, &episode.title_created_at, now);
            let is_hot = hot_by_air_date
                || date_is_recent(
                    Some(episode.title_created_at.as_str()),
                    now,
                    HOT_RECENTLY_ADDED_WINDOW_DAYS,
                );
            targets.push(AcquisitionTarget {
                occupied: false,
                profile_slot: profile_slot.clone(),
                scope_key,
                title_id: episode.title_id,
                library_id: episode.library_id,
                facet,
                media_type: "episode".to_string(),
                episode_id: Some(episode.episode_id),
                collection_id: episode.collection_id,
                series_movie_link_id: None,
                season_number: episode.season_number,
                episode_number: episode.episode_number,
                is_hot,
                hot_by_air_date,
            });
        }

        for title in candidates.titles {
            let Some(facet) = MediaFacet::parse(&title.title_facet) else {
                continue;
            };
            // Episodic facets acquire per episode/link; a fileless series title
            // is not itself a target.
            if self
                .facet_registry
                .get(&facet)
                .is_some_and(|handler| handler.has_episodes())
            {
                continue;
            }
            let settings = movie_availability.for_library(&title.library_id);
            let availability = movie_availability_decision(
                title.movie_release_dates.as_ref(),
                title.metadata_fetched,
                title.first_aired.as_deref(),
                title.digital_release_date.as_deref(),
                settings.policy(title.min_availability.as_deref()),
                now,
            );
            if availability.status != MovieAvailabilityStatus::Available {
                // A dated decision opens on its date; an undated one only
                // changes when the title's metadata does.
                transitions.note(
                    &title.title_id,
                    parse_schedule_baseline_date(availability.effective_date.as_deref()),
                    now,
                );
                continue;
            }
            let Some(scope_key) = convergence_scope_key(&SubmissionScope::Title, &title.title_id)
            else {
                continue;
            };
            let scope_key = profile_slot.scope_key(&scope_key);
            let release_date = availability
                .effective_date
                .as_deref()
                .or(title.digital_release_date.as_deref())
                .or(title.first_aired.as_deref());
            let hot_by_air_date = movie_release_is_hot(release_date, now);
            transitions.note_movie_release_window(&title.title_id, release_date, now);
            transitions.note_recent_add(&title.title_id, &title.created_at, now);
            let is_hot = hot_by_air_date
                || date_is_recent(
                    Some(title.created_at.as_str()),
                    now,
                    HOT_RECENTLY_ADDED_WINDOW_DAYS,
                );
            targets.push(AcquisitionTarget {
                occupied: false,
                profile_slot: profile_slot.clone(),
                scope_key,
                title_id: title.title_id,
                library_id: title.library_id,
                facet,
                media_type: "movie".to_string(),
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                season_number: None,
                episode_number: None,
                is_hot,
                hot_by_air_date,
            });
        }

        // Filler links are opt-in per library; resolve the setting once per
        // library instead of per link.
        let mut filler_allowed_by_library: HashMap<String, bool> = HashMap::new();
        for link in candidates.series_movie_links {
            if link.continuity_status.as_deref() == Some("filler") {
                let allowed = match filler_allowed_by_library.get(&link.library_id) {
                    Some(allowed) => *allowed,
                    None => {
                        let allowed = self
                            .resolve_library_bool_setting(
                                "anime.monitor_filler_movies",
                                Some(&link.library_id),
                                Some(MediaFacet::Anime.as_str()),
                                false,
                            )
                            .await
                            .unwrap_or(false);
                        filler_allowed_by_library.insert(link.library_id.clone(), allowed);
                        allowed
                    }
                };
                if !allowed {
                    continue;
                }
            }
            let Some(facet) = MediaFacet::parse(&link.title_facet) else {
                continue;
            };
            let scope = SubmissionScope::SeriesMovie {
                series_movie_link_id: link.series_movie_link_id.clone(),
            };
            let Some(scope_key) = convergence_scope_key(&scope, &link.title_id) else {
                continue;
            };
            let scope_key = profile_slot.scope_key(&scope_key);
            let hot_by_air_date =
                movie_release_is_hot(link.movie_digital_release_date.as_deref(), now);
            transitions.note_movie_release_window(
                &link.title_id,
                link.movie_digital_release_date.as_deref(),
                now,
            );
            transitions.note_recent_add(&link.title_id, &link.link_created_at, now);
            let is_hot = hot_by_air_date
                || date_is_recent(
                    Some(link.link_created_at.as_str()),
                    now,
                    HOT_RECENTLY_ADDED_WINDOW_DAYS,
                );
            targets.push(AcquisitionTarget {
                occupied: false,
                profile_slot: profile_slot.clone(),
                scope_key,
                title_id: link.title_id,
                library_id: link.library_id,
                facet,
                media_type: "series_movie".to_string(),
                episode_id: None,
                collection_id: None,
                series_movie_link_id: Some(link.series_movie_link_id),
                season_number: Some("0".to_string()),
                episode_number: None,
                is_hot,
                hot_by_air_date,
            });
        }
    }

    /// Cutoff-upgrade targets across every library: scopes whose primary
    /// file sits strictly below the effective profile cutoff. Always cold — the
    /// file already plays, so upgrades drain at scheduler leisure.
    async fn derive_cutoff_targets_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let mut targets = self
            .derive_cutoff_quality_targets_for_search(now, title_id, respect_title_monitoring)
            .await?;
        let format_targets = self
            .derive_format_cutoff_targets_for_search(
                now,
                title_id,
                respect_title_monitoring,
                &targets,
            )
            .await?;
        targets.extend(format_targets);
        Ok(targets)
    }

    /// The quality-tier half of the cutoff targets: scopes whose primary
    /// file's tier sits strictly below the profile's cutoff tier.
    pub(crate) async fn derive_cutoff_quality_targets_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let started = std::time::Instant::now();
        let movie_availability = self.movie_availability_policies().await?;
        let items = self
            .compute_cutoff_unmet_items_for_search(
                None,
                None,
                title_id,
                respect_title_monitoring,
                true,
            )
            .await?;
        let targets: Vec<AcquisitionTarget> = items
            .into_iter()
            .filter_map(|item| {
                if item.episode_id.is_none()
                    && movie_availability_decision(
                        item.movie_release_dates.as_ref(),
                        item.metadata_fetched,
                        item.first_aired.as_deref(),
                        item.digital_release_date.as_deref(),
                        movie_availability
                            .for_library(&item.library_id)
                            .policy(item.min_availability.as_deref()),
                        now,
                    )
                    .status
                        != MovieAvailabilityStatus::Available
                {
                    return None;
                }
                let scope = SubmissionScope::from_persisted(
                    &item.title_id,
                    item.episode_id.clone(),
                    None,
                    None,
                    None,
                );
                let scope_key = item
                    .profile_slot
                    .scope_key(&convergence_scope_key(&scope, &item.title_id)?);
                let media_type = if item.episode_id.is_some() {
                    "episode"
                } else {
                    "movie"
                };
                Some(AcquisitionTarget {
                    occupied: true,
                    scope_key,
                    title_id: item.title_id,
                    library_id: item.library_id,
                    facet: item.title_facet,
                    media_type: media_type.to_string(),
                    episode_id: item.episode_id,
                    collection_id: None,
                    series_movie_link_id: None,
                    season_number: item.season_number,
                    episode_number: item.episode_number,
                    is_hot: false,
                    hot_by_air_date: false,
                    profile_slot: item.profile_slot,
                })
            })
            .collect();
        if title_id.is_none() {
            crate::acquisition::walk_metrics::record_derivation(
                crate::acquisition::walk_metrics::DerivationPass::CutoffQuality,
                started.elapsed(),
            );
        }
        Ok(targets)
    }

    /// The format-score half of the cutoff targets, for scopes the quality
    /// sweep did not already nominate. Returns only the new targets.
    pub(crate) async fn derive_format_cutoff_targets_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        quality_targets: &[AcquisitionTarget],
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let started = std::time::Instant::now();
        let movie_availability = self.movie_availability_policies().await?;
        // D19's second half: a scope whose *quality* is at cutoff but whose
        // score is below the profile's `cutoff_score` is still an upgrade
        // target. Appended rather than folded into `compute_cutoff_unmet_items`
        // — that function also backs the operator-facing "cutoff unmet" listing,
        // which is about quality tiers and would start reporting scopes whose
        // tier is fine.
        //
        // Scopes the quality sweep already nominated are handed down so the
        // score pass never scores them: their target exists whatever the
        // score says, and scoring them only to discard the result was pure
        // cost on every cycle.
        let mut seen: HashSet<String> = quality_targets
            .iter()
            .map(|target| target.scope_key.clone())
            .collect();
        let mut targets = Vec::new();
        for target in self
            .derive_format_cutoff_targets(
                now,
                title_id,
                respect_title_monitoring,
                &seen,
                &movie_availability,
            )
            .await?
        {
            if seen.insert(target.scope_key.clone()) {
                targets.push(target);
            }
        }
        if title_id.is_none() {
            crate::acquisition::walk_metrics::record_derivation(
                crate::acquisition::walk_metrics::DerivationPass::FormatScoring,
                started.elapsed(),
            );
        }
        Ok(targets)
    }

    /// Occupied scopes whose re-derived bar sits below their profile's
    /// `cutoff_score` (D19).
    ///
    /// **The one library-wide re-scoring pass in the design**, so it is gated:
    /// unless some profile actually sets `cutoff_score` it does no work at all,
    /// which is the state every existing install is in. When it does run it
    /// reuses `landed_bars_for_scopes` — the same batched derivation the Wanted
    /// page uses and, since MA4, the same number the grab gate compares against
    /// — in pages, so a large library re-scores in bounded chunks rather than
    /// all at once.
    ///
    /// `already_targeted` holds scope keys that are targets regardless of
    /// their score (the quality sweep's nominations). They are dropped before
    /// scoring, so the pass never pays for a number nobody reads.
    async fn derive_format_cutoff_targets(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        already_targeted: &HashSet<String>,
        movie_availability: &crate::settings::runtime::MovieAvailabilityPolicies,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        /// How many scopes are re-scored per batch. Each page is one media-file
        /// query plus one scoring context per distinct title on it.
        const PAGE: usize = 200;

        // A library-wide pass visits every memoised scope, so when it completes
        // the memo can drop whatever it did not touch. A title-scoped pass
        // reads and fills the memo but sweeps nothing.
        let memo = &self.runtime.acquisition.landed_bar_memo;
        let full_pass = title_id.is_none().then(|| memo.begin_pass());

        // No profile asks the score question and no title, library or facet
        // sets audio language preferences: nothing to load or score. This is
        // every install that has set none of them.
        let profile_settings = self.load_quality_profile_settings().await?;
        let default_profile = crate::builtin_default_quality_profile();
        let any_cutoff_score = profile_settings
            .profiles
            .iter()
            .chain(std::iter::once(&default_profile))
            .any(|profile| {
                profile.criteria.allow_upgrades && profile.criteria.cutoff_score.is_some()
            });
        let libraries = self.services.catalog.libraries.list(None).await?;
        let library_ids: Vec<String> = libraries.iter().map(|library| library.id.clone()).collect();
        // Every title's own preferred languages, from one listing; `None` when
        // the store cannot list them.
        let listed_title_preferences = if self.any_title_preferred_audio_override().await? {
            self.list_title_preferred_audio_overrides().await?
        } else {
            Some(HashMap::new())
        };
        // Without a cutoff score and without library or facet preferences,
        // only titles holding their own preferred languages can be targets:
        // load just those. An override left by a deleted title names no title
        // and costs nothing.
        let mut only_overridden_titles = false;
        if !any_cutoff_score && let Some(overrides) = &listed_title_preferences {
            let mut scopes: Vec<&str> = libraries
                .iter()
                .flat_map(|library| [library.id.as_str(), library.facet.as_str()])
                .collect();
            scopes.sort_unstable();
            scopes.dedup();
            if self
                .scopes_with_audio_language_preferences(&scopes)
                .await?
                .is_empty()
            {
                if overrides.is_empty() {
                    if let Some(pass) = full_pass {
                        memo.finish_pass(pass);
                    }
                    return Ok(Vec::new());
                }
                only_overridden_titles = true;
            }
        }

        let titles = match &listed_title_preferences {
            Some(overrides) if only_overridden_titles && title_id.is_none() => {
                let ids: Vec<String> = overrides.keys().cloned().collect();
                self.titles_with_profiles_for_ids(&ids, &library_ids)
                    .await?
            }
            _ => {
                self.titles_with_profiles_for_search(
                    None,
                    &library_ids,
                    title_id,
                    respect_title_monitoring,
                )
                .await?
            }
        };
        // Titles whose library or facet sets audio language preferences can be
        // language targets without any `cutoff_score`: a file missing the
        // preferred language still lets a better-language release past its
        // cutoff (see `cutoff_refusal`), so it stays a search target.
        let mut preference_scopes: Vec<&str> = titles
            .iter()
            .flat_map(|(title, _)| [title.library_id.as_str(), title.facet.as_str()])
            .collect();
        preference_scopes.sort_unstable();
        preference_scopes.dedup();
        let language_scopes = self
            .scopes_with_audio_language_preferences(&preference_scopes)
            .await?;
        // A title's own preferred languages make it a language target even
        // when its library and facet set none. One read for every title.
        let titles_with_preferences = match listed_title_preferences {
            Some(overrides) => overrides,
            None => {
                let ids: Vec<String> = titles.iter().map(|(title, _)| title.id.clone()).collect();
                self.load_title_preferred_audio_overrides(&ids).await?
            }
        };
        // A profile without a quality-tier gate ignores the tier cutoff, so
        // `cutoff_score` alone decides whether its files are done; without one
        // the first file satisfies the scope.
        // Each added quality profile asks the question with its own profile.
        // A pass where no library adds a profile reads nothing more.
        let added_profiles = self.added_profiles_for_titles(&titles).await;
        let mut cutoff_by_scope: HashMap<
            (String, scryer_domain::ProfileSlot),
            (Option<i32>, crate::DecisionPipeline),
        > = HashMap::new();
        let mut scored: Vec<scryer_domain::Title> = Vec::new();
        for (title, profile) in titles {
            let language = titles_with_preferences.contains_key(&title.id)
                || language_scopes.contains(title.library_id.as_str())
                || language_scopes.contains(title.facet.as_str());
            let main = scryer_domain::ProfileSlot::main();
            let mut asks = false;
            for (profile_slot, profile) in std::iter::once((&main, profile.as_ref())).chain(
                added_profiles
                    .get(&title.id)
                    .into_iter()
                    .flatten()
                    .map(|(profile_slot, profile)| (profile_slot, profile)),
            ) {
                let cutoff_score = profile.criteria.cutoff_score;
                if profile.criteria.allow_upgrades && (language || cutoff_score.is_some()) {
                    cutoff_by_scope.insert(
                        (title.id.clone(), profile_slot.clone()),
                        (cutoff_score, profile.criteria.decision_pipeline),
                    );
                    asks = true;
                }
            }
            if asks {
                scored.push(title);
            }
        }
        if scored.is_empty() {
            if let Some(pass) = full_pass {
                memo.finish_pass(pass);
            }
            return Ok(Vec::new());
        }

        let title_by_id: HashMap<&str, &scryer_domain::Title> = scored
            .iter()
            .map(|title| (title.id.as_str(), title))
            .collect();
        let title_ids: Vec<String> = scored.iter().map(|title| title.id.clone()).collect();

        // The same enumeration the quality sweep uses: one row per occupied
        // scope, already narrowed to titles whose profile asks the question.
        let summaries = self
            .services
            .library
            .media_files
            .list_cutoff_unmet_quality_summaries(&title_ids)
            .await?;

        // Resolve each scope's key before scoring so scopes that can never
        // become a *new* target here are not scored at all: a series row with
        // no episode is not a scope, and an already-targeted scope would be
        // discarded by the caller's dedup.
        let candidates: Vec<(&_, String)> = summaries
            .iter()
            .filter_map(|summary| {
                let title = title_by_id.get(summary.title_id.as_str())?;
                // Only a quality profile that asks the question is scored.
                if !cutoff_by_scope
                    .contains_key(&(summary.title_id.clone(), summary.profile_slot.clone()))
                {
                    return None;
                }
                if summary.episode_id.is_none()
                    && crate::facet_definition(&title.facet).has_episodes
                {
                    return None;
                }
                if summary.episode_id.is_none()
                    && movie_availability_decision_for_title(title, movie_availability, now).status
                        != MovieAvailabilityStatus::Available
                {
                    return None;
                }
                let scope = SubmissionScope::from_persisted(
                    &title.id,
                    summary.episode_id.clone(),
                    None,
                    None,
                    None,
                );
                let scope_key = summary
                    .profile_slot
                    .scope_key(&convergence_scope_key(&scope, &title.id)?);
                (!already_targeted.contains(&scope_key)).then_some((summary, scope_key))
            })
            .collect();

        let mut targets = Vec::new();
        for page in candidates.chunks(PAGE) {
            let scopes: Vec<crate::acquisition_workflow::LandedBarScope> = page
                .iter()
                .map(|(summary, _)| crate::acquisition_workflow::LandedBarScope {
                    title_id: summary.title_id.clone(),
                    episode_id: summary.episode_id.clone(),
                    collection_id: None,
                    series_movie_link_id: None,
                    profile_slot: summary.profile_slot.clone(),
                })
                .collect();
            let bars = self.landed_bars_for_scopes_memoized(&scopes).await;
            for ((summary, scope_key), bar) in page.iter().zip(bars) {
                // No bar means nothing scored for this scope; a scope with no
                // number is not evidence that the number is low.
                let Some(bar) = bar else { continue };
                let Some((cutoff_score, pipeline)) = cutoff_by_scope
                    .get(&(summary.title_id.clone(), summary.profile_slot.clone()))
                    .copied()
                else {
                    continue;
                };
                let below_cutoff = cutoff_score.is_some_and(|cutoff| bar.score < cutoff);
                if !below_cutoff && !pipeline.still_wants(&bar.side()) {
                    continue;
                }
                let Some(title) = title_by_id.get(summary.title_id.as_str()) else {
                    continue;
                };
                targets.push(AcquisitionTarget {
                    occupied: true,
                    scope_key: scope_key.clone(),
                    title_id: title.id.clone(),
                    library_id: title.library_id.clone(),
                    facet: title.facet.clone(),
                    media_type: if summary.episode_id.is_some() {
                        "episode".to_string()
                    } else {
                        "movie".to_string()
                    },
                    episode_id: summary.episode_id.clone(),
                    collection_id: None,
                    series_movie_link_id: None,
                    season_number: summary.season_number.clone(),
                    episode_number: summary.episode_number.clone(),
                    is_hot: false,
                    hot_by_air_date: false,
                    profile_slot: summary.profile_slot.clone(),
                });
            }
        }
        if let Some(pass) = full_pass {
            let stats = memo.finish_pass(pass);
            tracing::debug!(
                scopes = candidates.len(),
                targets = targets.len(),
                memo_hits = stats.hits,
                memo_fills = stats.fills,
                memo_entries = stats.entries,
                "background cutoff pass: score-cutoff scopes derived"
            );
        }
        Ok(targets)
    }

    /// The full derived target set the background acquisition cursor rotates over:
    /// missing ∪ cutoff-upgrade, minus scopes the user paused. Grab-blocking
    /// (active/completed submissions) is checked per selected scope during
    /// processing, where the download-client snapshot is available. The walk
    /// itself reads its copy from [`crate::acquisition::target_cache`]; this
    /// is the from-scratch derivation that copy must agree with.
    #[cfg(test)]
    pub(crate) async fn derive_acquisition_targets(
        &self,
        now: &DateTime<Utc>,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        self.derive_acquisition_targets_for_title(now, None).await
    }

    #[cfg(test)]
    pub(crate) async fn derive_acquisition_targets_for_title(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        self.derive_acquisition_targets_for_search(now, title_id, true)
            .await
    }

    pub(crate) async fn derive_acquisition_candidates_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let mut targets = self
            .derive_missing_targets_for_search(now, title_id, respect_title_monitoring)
            .await?;
        targets.extend(
            self.derive_cutoff_targets_for_search(now, title_id, respect_title_monitoring)
                .await?,
        );
        let mut seen = HashSet::new();
        targets.retain(|target| seen.insert(target.scope_key.clone()));
        Ok(targets)
    }

    pub(crate) async fn derive_acquisition_targets_for_search(
        &self,
        now: &DateTime<Utc>,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
    ) -> AppResult<Vec<AcquisitionTarget>> {
        let mut targets = self
            .derive_acquisition_candidates_for_search(now, title_id, respect_title_monitoring)
            .await?;
        let started = std::time::Instant::now();
        self.retain_unlocked_unpaused_targets(&mut targets, title_id)
            .await?;
        if title_id.is_none() {
            crate::acquisition::walk_metrics::record_derivation(
                crate::acquisition::walk_metrics::DerivationPass::Filters,
                started.elapsed(),
            );
        }
        Ok(targets)
    }

    /// Drops targets whose title a location operation owns and scopes the
    /// operator paused. Both reads return only the locked and paused rows,
    /// never the catalog.
    pub(crate) async fn retain_unlocked_unpaused_targets(
        &self,
        targets: &mut Vec<AcquisitionTarget>,
        title_id: Option<&str>,
    ) -> AppResult<()> {
        let locked_titles = self.location_owned_title_ids().await?;
        targets.retain(|target| !locked_titles.contains(&target.title_id));
        let paused_keys = self.paused_scope_keys(title_id).await?;
        if !paused_keys.is_empty() {
            targets.retain(|target| !paused_keys.contains(&target.scope_key));
        }
        Ok(())
    }

    /// Scope keys the operator paused, optionally for one title. The read
    /// returns only paused rows.
    pub(crate) async fn paused_scope_keys(
        &self,
        title_id: Option<&str>,
    ) -> AppResult<HashSet<String>> {
        let paused = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                statuses: vec![AcquisitionScopeStatus::Paused.as_str().to_string()],
                title_id: title_id.map(str::to_string),
                limit: i64::MAX,
                ..AcquisitionScopeStatesQuery::default()
            })
            .await?;
        Ok(paused
            .iter()
            .filter_map(|item| {
                let scope = SubmissionScope::from_persisted(
                    &item.title_id,
                    item.episode_id.clone(),
                    item.collection_id.clone(),
                    item.series_movie_link_id.clone(),
                    None,
                );
                convergence_scope_key(&scope, &item.title_id)
            })
            .collect())
    }
}

/// What one full derivation of the acquisition target set cost, sub-pass by
/// sub-pass, and how large the result is. Built for the walk benchmark.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct AcquisitionDerivationProfile {
    pub missing: std::time::Duration,
    pub cutoff_quality: std::time::Duration,
    pub format_scoring: std::time::Duration,
    pub filters: std::time::Duration,
    pub targets: usize,
    pub hot_targets: usize,
    /// Estimated heap and inline bytes of the derived `Vec<AcquisitionTarget>`.
    pub target_vec_bytes: usize,
}

impl AcquisitionTarget {
    /// Estimated bytes this target holds, inline plus its string allocations.
    pub(crate) fn estimated_bytes(&self) -> usize {
        fn heap(value: &str) -> usize {
            value.len()
        }
        fn opt(value: Option<&String>) -> usize {
            value.map_or_default(|value| value.len())
        }
        std::mem::size_of::<Self>()
            + heap(&self.scope_key)
            + heap(&self.title_id)
            + heap(&self.library_id)
            + heap(&self.media_type)
            + opt(self.episode_id.as_ref())
            + opt(self.collection_id.as_ref())
            + opt(self.series_movie_link_id.as_ref())
            + opt(self.season_number.as_ref())
            + opt(self.episode_number.as_ref())
    }
}

impl AppUseCase {
    /// Runs one full derivation of the background walk's target set and
    /// reports what each sub-pass cost. Benchmark support; the walk itself
    /// does not call this.
    #[doc(hidden)]
    pub async fn profile_acquisition_target_derivation(
        &self,
    ) -> AppResult<AcquisitionDerivationProfile> {
        let now = Utc::now();
        let mut profile = AcquisitionDerivationProfile::default();
        let started = std::time::Instant::now();
        let mut targets = self
            .derive_missing_targets_for_search(&now, None, true)
            .await?;
        profile.missing = started.elapsed();
        let started = std::time::Instant::now();
        let quality = self
            .derive_cutoff_quality_targets_for_search(&now, None, true)
            .await?;
        profile.cutoff_quality = started.elapsed();
        let started = std::time::Instant::now();
        let format = self
            .derive_format_cutoff_targets_for_search(&now, None, true, &quality)
            .await?;
        profile.format_scoring = started.elapsed();
        targets.extend(quality);
        targets.extend(format);
        let mut seen = HashSet::new();
        targets.retain(|target| seen.insert(target.scope_key.clone()));
        let started = std::time::Instant::now();
        self.retain_unlocked_unpaused_targets(&mut targets, None)
            .await?;
        profile.filters = started.elapsed();
        profile.targets = targets.len();
        profile.hot_targets = targets.iter().filter(|target| target.is_hot).count();
        profile.target_vec_bytes = targets
            .iter()
            .map(AcquisitionTarget::estimated_bytes)
            .sum::<usize>()
            + (targets.capacity() - targets.len()) * std::mem::size_of::<AcquisitionTarget>();
        Ok(profile)
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    fn cursor_target(scope_key: &str, is_hot: bool) -> AcquisitionTarget {
        AcquisitionTarget {
            occupied: false,
            scope_key: scope_key.to_string(),
            title_id: "t1".to_string(),
            library_id: "lib".to_string(),
            facet: MediaFacet::Movie,
            media_type: "movie".to_string(),
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            is_hot,
            hot_by_air_date: is_hot,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// A hot target whose heat comes only from its title having just been added.
    fn recently_added_target(scope_key: &str) -> AcquisitionTarget {
        AcquisitionTarget {
            hot_by_air_date: false,
            ..cursor_target(scope_key, true)
        }
    }

    /// A cycle's first selection: nothing walked yet.
    fn select(
        targets: &[AcquisitionTarget],
        hot_resume_after: Option<&str>,
        resume_after: Option<&str>,
        max_scopes: usize,
    ) -> CursorSelection {
        select_background_acquisition_batch(
            targets,
            hot_resume_after,
            resume_after,
            max_scopes,
            &HashSet::new(),
        )
    }

    #[test]
    fn a_top_up_carries_on_from_the_cursors_and_selects_no_scope_twice() {
        let targets = vec![
            cursor_target("hot-1", true),
            cursor_target("hot-2", true),
            cursor_target("a", false),
            cursor_target("b", false),
            cursor_target("c", false),
        ];
        let first = select(&targets, None, None, 3);
        assert_eq!(selected_keys(&targets, &first), vec!["hot-1", "hot-2", "a"]);
        let walked = first.indices.iter().copied().collect::<HashSet<_>>();

        let top_up = select_background_acquisition_batch(
            &targets,
            first.hot_resume_after.as_deref(),
            first.resume_after.as_deref(),
            3,
            &walked,
        );
        assert_eq!(
            selected_keys(&targets, &top_up),
            vec!["b", "c"],
            "the hot lane and `a` were walked already"
        );
        assert_eq!(
            top_up.hot_resume_after.as_deref(),
            Some("hot-2"),
            "a lane passed over in full ends where it started"
        );
        assert_eq!(
            top_up.resume_after.as_deref(),
            Some("a"),
            "the cold lane wrapped round to the scope it started after"
        );
    }

    #[test]
    fn a_top_up_over_a_fully_walked_library_selects_nothing() {
        let targets = vec![cursor_target("hot-1", true), cursor_target("a", false)];
        let walked = HashSet::from([0, 1]);
        let top_up =
            select_background_acquisition_batch(&targets, Some("hot-1"), Some("a"), 4, &walked);
        assert!(top_up.indices.is_empty());
        assert_eq!(top_up.hot_resume_after.as_deref(), Some("hot-1"));
        assert_eq!(top_up.resume_after.as_deref(), Some("a"));
    }

    fn selected_keys(targets: &[AcquisitionTarget], selection: &CursorSelection) -> Vec<String> {
        selection
            .indices
            .iter()
            .map(|index| targets[*index].scope_key.clone())
            .collect()
    }

    #[test]
    fn cursor_takes_hot_targets_first_then_cold() {
        let targets = vec![
            cursor_target("cold-1", false),
            cursor_target("hot-1", true),
            cursor_target("cold-2", false),
            cursor_target("hot-2", true),
        ];
        let selection = select(&targets, None, None, 10);
        assert_eq!(
            selected_keys(&targets, &selection),
            vec!["hot-1", "hot-2", "cold-1", "cold-2"],
            "hot targets are evaluated first, then cold in order"
        );
    }

    #[test]
    fn cursor_work_cap_bounds_the_batch_and_advances() {
        let targets = vec![
            cursor_target("a", false),
            cursor_target("b", false),
            cursor_target("c", false),
        ];
        let selection = select(&targets, None, None, 2);
        assert_eq!(selected_keys(&targets, &selection), vec!["a", "b"]);
        assert_eq!(
            selection.resume_after.as_deref(),
            Some("b"),
            "the cursor advances to the last cold scope it considered"
        );
    }

    #[test]
    fn cursor_rotates_and_wraps_across_cycles() {
        let targets = vec![
            cursor_target("a", false),
            cursor_target("b", false),
            cursor_target("c", false),
        ];
        let first = select(&targets, None, None, 2);
        assert_eq!(selected_keys(&targets, &first), vec!["a", "b"]);
        // Next cycle resumes after "b" → c, then wraps to a.
        let second = select(&targets, None, first.resume_after.as_deref(), 2);
        assert_eq!(selected_keys(&targets, &second), vec!["c", "a"]);
    }

    #[test]
    fn cursor_hot_targets_respect_the_cap_and_leave_the_cold_cursor() {
        let targets = vec![
            cursor_target("hot-1", true),
            cursor_target("hot-2", true),
            cursor_target("cold-1", false),
        ];
        // The cap is filled by hot targets, so the cold lane is not reached and
        // its rotation cursor is carried forward unchanged.
        let selection = select(&targets, None, Some("cold-1"), 2);
        assert_eq!(selected_keys(&targets, &selection), vec!["hot-1", "hot-2"]);
        assert_eq!(selection.resume_after.as_deref(), Some("cold-1"));
    }

    #[test]
    fn cursor_walks_air_date_heat_before_recently_added_heat() {
        // Derived order interleaves the two: a freshly added series' back
        // catalog must not push the newly aired episode down the batch.
        let targets = vec![
            recently_added_target("added-1"),
            cursor_target("aired-1", true),
            recently_added_target("added-2"),
            cursor_target("aired-2", true),
            cursor_target("cold-1", false),
        ];
        let selection = select(&targets, None, None, 10);
        assert_eq!(
            selected_keys(&targets, &selection),
            vec!["aired-1", "aired-2", "added-1", "added-2", "cold-1"],
            "air-date heat leads the hot lane, then recently-added heat, then cold"
        );
    }

    #[test]
    fn cursor_rotates_hot_targets_so_a_large_hot_set_cannot_starve_its_tail() {
        let targets = vec![
            cursor_target("hot-a", true),
            cursor_target("hot-b", true),
            cursor_target("hot-c", true),
        ];
        let first = select(&targets, None, None, 2);
        assert_eq!(selected_keys(&targets, &first), vec!["hot-a", "hot-b"]);
        assert_eq!(
            first.hot_resume_after.as_deref(),
            Some("hot-b"),
            "the hot cursor advances to the last hot scope it considered"
        );
        // Without rotation "hot-c" would never be reached: the cap is filled by
        // the head of the hot lane on every cycle.
        let second = select(&targets, first.hot_resume_after.as_deref(), None, 2);
        assert_eq!(selected_keys(&targets, &second), vec!["hot-a", "hot-c"]);
        assert_eq!(second.hot_resume_after.as_deref(), Some("hot-a"));
    }

    #[test]
    fn a_hot_rotation_still_walks_air_date_heat_first() {
        let targets = vec![
            recently_added_target("added-1"),
            recently_added_target("added-2"),
            cursor_target("aired-1", true),
        ];
        // Resuming after "added-1" takes "added-2" and "aired-1"; the batch is
        // still ordered by heat rather than by where the cursor sat.
        let selection = select(&targets, Some("added-1"), None, 2);
        assert_eq!(
            selected_keys(&targets, &selection),
            vec!["aired-1", "added-2"]
        );
    }

    #[test]
    fn cursor_hot_lane_carries_its_position_when_it_did_not_advance() {
        let targets = vec![cursor_target("cold-1", false)];
        let selection = select(&targets, Some("hot-1"), None, 4);
        assert_eq!(selected_keys(&targets, &selection), vec!["cold-1"]);
        assert_eq!(selection.hot_resume_after.as_deref(), Some("hot-1"));
    }

    #[test]
    fn scope_walk_order_sorts_by_season_then_episode_with_unparsable_last() {
        let mut target = cursor_target("scope", false);
        target.season_number = Some(" 2 ".to_string());
        target.episode_number = Some("10".to_string());
        assert_eq!(scope_walk_order_key(&target), (2, 10));

        target.episode_number = Some("special".to_string());
        assert_eq!(
            scope_walk_order_key(&target),
            (2, u32::MAX),
            "an unparsable episode number sorts last within its season"
        );

        target.season_number = None;
        target.episode_number = None;
        assert_eq!(scope_walk_order_key(&target), (u32::MAX, u32::MAX));
    }

    #[test]
    fn recent_dates_include_future_and_trailing_window() {
        let now = Utc::now();
        let yesterday = (now - Duration::days(1)).to_rfc3339();
        let last_month = (now - Duration::days(31)).to_rfc3339();
        let tomorrow = (now + Duration::days(1)).to_rfc3339();
        assert!(date_is_recent(Some(&yesterday), &now, 14));
        assert!(!date_is_recent(Some(&last_month), &now, 14));
        assert!(
            date_is_recent(Some(&tomorrow), &now, 14),
            "a pre-air/pre-release date is the hottest target there is"
        );
        assert!(!date_is_recent(None, &now, 14));
    }

    #[test]
    fn movie_hot_lane_opens_only_inside_the_window_around_the_release_date() {
        let now = DateTime::parse_from_rfc3339("2028-03-01T12:00:00Z")
            .expect("fixed instant")
            .with_timezone(&Utc);
        let date = |offset: i64| (now + Duration::days(offset)).date_naive().to_string();
        assert!(movie_release_is_hot(Some(&date(-5)), &now));
        assert!(!movie_release_is_hot(Some(&date(-31)), &now));
        assert!(
            movie_release_is_hot(Some(&date(10)), &now),
            "the run-up to a near release date is hot"
        );
        assert!(movie_release_is_hot(Some(&date(29)), &now));
        assert!(
            !movie_release_is_hot(Some(&date(31)), &now),
            "a release more than the window away is not hot yet"
        );
        assert!(
            !movie_release_is_hot(Some(&date(3 * 365)), &now),
            "a date years away is not hot"
        );
        assert!(!movie_release_is_hot(None, &now));
        assert!(!movie_release_is_hot(Some("not-a-date"), &now));
    }

    #[test]
    fn movie_availability_gates_match_thresholds() {
        let now = Utc::now();
        let past = (now - Duration::days(10)).date_naive().to_string();
        let future = (now + Duration::days(10)).date_naive().to_string();

        // announced: always available
        assert!(movie_is_available_for_acquisition(
            None,
            None,
            "announced",
            &now
        ));
        // in_cinemas: needs a past theatrical date
        assert!(movie_is_available_for_acquisition(
            Some(&past),
            None,
            "in_cinemas",
            &now
        ));
        assert!(!movie_is_available_for_acquisition(
            Some(&future),
            None,
            "in_cinemas",
            &now
        ));
        assert!(!movie_is_available_for_acquisition(
            None,
            None,
            "in_cinemas",
            &now
        ));
        // released: the legacy TMDB date is theatrical, so it opens 90 days on
        assert!(!movie_is_available_for_acquisition(
            None,
            Some(&past),
            "released",
            &now
        ));
        assert!(!movie_is_available_for_acquisition(
            None,
            Some(&future),
            "released",
            &now
        ));
        let old_theatrical = (now - Duration::days(120)).date_naive().to_string();
        assert!(movie_is_available_for_acquisition(
            Some(&old_theatrical),
            None,
            "released",
            &now
        ));
        assert!(movie_is_available_for_acquisition(
            None,
            Some(&old_theatrical),
            "released",
            &now
        ));
        assert!(!movie_is_available_for_acquisition(
            Some(&past),
            None,
            "released",
            &now
        ));
    }
}

/// The added quality profile keys every library holds, kept between passes.
///
/// A store that raced an invalidation is discarded, so a change made while
/// the keys were being read is never hidden by the older answer.
#[derive(Debug, Default)]
pub(crate) struct AddedProfileKeysCache {
    generation: std::sync::atomic::AtomicU64,
    keys: std::sync::Mutex<Option<(u64, Vec<scryer_domain::ProfileSlot>)>>,
}

impl AddedProfileKeysCache {
    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(std::sync::atomic::Ordering::Acquire)
    }

    pub(crate) fn get(&self) -> Option<Vec<scryer_domain::ProfileSlot>> {
        let current = self.generation();
        let guard = self
            .keys
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .as_ref()
            .filter(|(generation, _)| *generation == current)
            .map(|(_, keys)| keys.clone())
    }

    pub(crate) fn store(&self, read_at_generation: u64, keys: Vec<scryer_domain::ProfileSlot>) {
        let mut guard = self
            .keys
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if read_at_generation == self.generation() {
            *guard = Some((read_at_generation, keys));
        }
    }

    pub(crate) fn invalidate(&self) {
        self.generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod added_profile_keys_cache_tests {
    use super::AddedProfileKeysCache;
    use scryer_domain::ProfileSlot;

    fn key() -> ProfileSlot {
        ProfileSlot::parse_added("q00000000000000a1").expect("generated form")
    }

    #[test]
    fn a_kept_answer_is_served_until_invalidated() {
        let cache = AddedProfileKeysCache::default();
        assert_eq!(cache.get(), None);
        let generation = cache.generation();
        cache.store(generation, vec![key()]);
        assert_eq!(cache.get(), Some(vec![key()]));
        cache.invalidate();
        assert_eq!(cache.get(), None);
    }

    #[test]
    fn an_answer_read_before_an_invalidation_is_not_kept() {
        let cache = AddedProfileKeysCache::default();
        let generation = cache.generation();
        cache.invalidate();
        cache.store(generation, vec![key()]);
        assert_eq!(cache.get(), None);
    }
}
