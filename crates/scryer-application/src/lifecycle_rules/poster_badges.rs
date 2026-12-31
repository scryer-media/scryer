//! Where a lifecycle deletion countdown goes on each media server, and when
//! it must be redrawn.
//!
//! A subject's badge shows the whole calendar days left until the earliest
//! date a rule will delete it (see [`super::poster_dates`]). Days are counted
//! in the host's local time zone, the same zone daily, weekly and cron script
//! schedules fire in, and the count moves on at local midnight.
//!
//! Badges do not inherit: a title's date badges the title's poster only, a
//! season's date badges that season's poster only, and an episode's date
//! badges that episode's card only. A title date is never fanned out to the
//! title's seasons or episodes, nor a season date to its episodes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};
use scryer_domain::{
    DomainEventPayload, LifecycleDeletionDatesChangedEventData, MediaServerPlaybackEntityKind,
};
use tracing::warn;

use crate::helpers::{HashDomain, blake3_identity_hex};
use crate::lifecycle_rules::poster_dates::{
    LifecycleDeletionDate, LifecycleDeletionSubject, deletion_dates_from_rows,
};
use crate::overlays::{
    ItemArtworkKind, ItemBadgeDate, ItemBadgePlan, ItemBadgeSource, ItemBadgeTarget,
    OverlayCountdown,
};
use crate::scripts::schedule::resolve_scheduled_time_in;
use crate::{AppResult, AppUseCase, MediaServerConnectionRepository};

/// One media-server item that shows a deletion countdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecyclePosterBadgeTarget {
    pub connection_id: String,
    /// The server's own id of the title, season or episode item.
    pub provider_item_id: String,
    pub title_id: String,
    pub subject: LifecycleDeletionSubject,
    /// The earliest date a rule will delete the subject.
    pub due_at: DateTime<Utc>,
    /// Whole local calendar days until `due_at`; 0 on the day itself and
    /// after it.
    pub days_left: u32,
    /// Changes exactly when what the badge shows changes: the subject, its
    /// date or the days left. A renderer redraws an item whose key differs
    /// from the one it last drew.
    pub state_key: String,
}

/// The badges for a set of titles, and how many dated subjects have no item
/// on any media server to put a badge on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LifecyclePosterBadgeTargets {
    /// Ordered by connection, then title, then subject.
    pub targets: Vec<LifecyclePosterBadgeTarget>,
    /// Dated subjects of any kind with no mapped item.
    pub unmapped_subjects: usize,
    /// Of those, the seasons: a server whose scan recorded no season item.
    pub unmapped_seasons: usize,
}

/// Whole calendar days from `now` until `due_at`, counted in the host's
/// local time zone. 0 means today; a date already past is 0 too.
pub fn lifecycle_badge_days_left(due_at: DateTime<Utc>, now: DateTime<Utc>) -> u32 {
    lifecycle_badge_days_left_in(&Local, due_at, now)
}

/// [`lifecycle_badge_days_left`] in `tz`.
pub fn lifecycle_badge_days_left_in<Tz: TimeZone>(
    tz: &Tz,
    due_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> u32 {
    let due = due_at.with_timezone(tz).date_naive();
    let today = now.with_timezone(tz).date_naive();
    u32::try_from((due - today).num_days().max(0)).unwrap_or(u32::MAX)
}

/// The first local midnight after `now`, when every countdown moves on.
pub fn next_lifecycle_badge_rollover(now: DateTime<Utc>) -> DateTime<Utc> {
    next_lifecycle_badge_rollover_in(&Local, now)
}

/// [`next_lifecycle_badge_rollover`] in `tz`. A midnight that a
/// daylight-saving change skips becomes the first time that exists after it.
pub fn next_lifecycle_badge_rollover_in<Tz: TimeZone>(
    tz: &Tz,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let today: NaiveDate = now.with_timezone(tz).date_naive();
    today
        .succ_opt()
        .and_then(|tomorrow| resolve_scheduled_time_in(tz, tomorrow, 0, 0))
        .map(|midnight| midnight.with_timezone(&Utc))
        .filter(|midnight| *midnight > now)
        .unwrap_or_else(|| now + chrono::Duration::days(1))
}

/// The state key of a badge: its subject, date and days left.
pub fn lifecycle_badge_state_key(date: &LifecycleDeletionDate, days_left: u32) -> String {
    let (kind, subject_id) = subject_entity(date);
    let input = [
        date.title_id.as_str(),
        kind_label(kind),
        subject_id,
        &date.due_at.timestamp().to_string(),
        &days_left.to_string(),
    ]
    .join("\0");
    blake3_identity_hex(HashDomain::LifecyclePosterBadgeState, input)
}

fn subject_entity(date: &LifecycleDeletionDate) -> (MediaServerPlaybackEntityKind, &str) {
    match &date.subject {
        LifecycleDeletionSubject::Title => (MediaServerPlaybackEntityKind::Title, &date.title_id),
        LifecycleDeletionSubject::Season { collection_id, .. } => {
            (MediaServerPlaybackEntityKind::Season, collection_id)
        }
        LifecycleDeletionSubject::Episode { episode_id } => {
            (MediaServerPlaybackEntityKind::Episode, episode_id)
        }
    }
}

fn kind_label(kind: MediaServerPlaybackEntityKind) -> &'static str {
    match kind {
        MediaServerPlaybackEntityKind::Title => "title",
        MediaServerPlaybackEntityKind::Season => "season",
        MediaServerPlaybackEntityKind::Episode => "episode",
    }
}

/// Keep the earliest date of each subject.
fn earliest_per_subject(
    dates: Vec<LifecycleDeletionDate>,
) -> HashMap<(MediaServerPlaybackEntityKind, String), LifecycleDeletionDate> {
    let mut earliest: HashMap<_, LifecycleDeletionDate> = HashMap::new();
    for date in dates {
        let (kind, id) = subject_entity(&date);
        let key = (kind, id.to_string());
        match earliest.get(&key) {
            Some(kept) if kept.due_at <= date.due_at => {}
            _ => {
                earliest.insert(key, date);
            }
        }
    }
    earliest
}

impl AppUseCase {
    /// The media-server items that show a deletion countdown for
    /// `title_ids`, on `connection_id` alone or on every connection, as of
    /// `now`. Badges do not inherit; see the module documentation.
    ///
    /// Two reads whatever the number of titles: the dates, then the items
    /// for every dated subject at once.
    pub async fn lifecycle_poster_badge_targets_for_titles(
        &self,
        title_ids: &[String],
        connection_id: Option<&str>,
        now: DateTime<Utc>,
    ) -> AppResult<LifecyclePosterBadgeTargets> {
        self.lifecycle_poster_badge_targets_for_titles_in(&Local, title_ids, connection_id, now)
            .await
    }

    pub(crate) async fn lifecycle_poster_badge_targets_for_titles_in<Tz: TimeZone + Sync>(
        &self,
        tz: &Tz,
        title_ids: &[String],
        connection_id: Option<&str>,
        now: DateTime<Utc>,
    ) -> AppResult<LifecyclePosterBadgeTargets> {
        let dates = self.lifecycle_deletion_dates_for_titles(title_ids).await?;
        badge_targets_in(
            tz,
            dates,
            self.services.integrations.media_server_connections.as_ref(),
            connection_id,
            now,
        )
        .await
    }
}

/// The badges for `dates` on `connection_id` alone or on every connection:
/// one read of the items mapped to every dated subject at once.
async fn badge_targets_in<Tz: TimeZone + Sync>(
    tz: &Tz,
    dates: Vec<LifecycleDeletionDate>,
    media_servers: &dyn MediaServerConnectionRepository,
    connection_id: Option<&str>,
    now: DateTime<Utc>,
) -> AppResult<LifecyclePosterBadgeTargets> {
    if dates.is_empty() {
        return Ok(LifecyclePosterBadgeTargets::default());
    }
    let dates = earliest_per_subject(dates);
    let entities: Vec<(MediaServerPlaybackEntityKind, String)> = dates.keys().cloned().collect();
    let items = media_servers
        .list_playback_items_for_entities_on_connection(connection_id, &entities)
        .await?;

    let mut items_by_entity: HashMap<(MediaServerPlaybackEntityKind, &str), Vec<_>> =
        HashMap::new();
    for item in &items {
        if item.provider_item_id.trim().is_empty() {
            continue;
        }
        items_by_entity
            .entry((item.entity_kind, item.entity_id.as_str()))
            .or_default()
            .push(item);
    }

    let mut badges = LifecyclePosterBadgeTargets::default();
    for ((kind, entity_id), date) in &dates {
        let Some(mapped) = items_by_entity.get(&(*kind, entity_id.as_str())) else {
            badges.unmapped_subjects += 1;
            if *kind == MediaServerPlaybackEntityKind::Season {
                badges.unmapped_seasons += 1;
            }
            continue;
        };
        let days_left = lifecycle_badge_days_left_in(tz, date.due_at, now);
        let state_key = lifecycle_badge_state_key(date, days_left);
        for item in mapped {
            badges.targets.push(LifecyclePosterBadgeTarget {
                connection_id: item.connection_id.clone(),
                provider_item_id: item.provider_item_id.clone(),
                title_id: date.title_id.clone(),
                subject: date.subject.clone(),
                due_at: date.due_at,
                days_left,
                state_key: state_key.clone(),
            });
        }
    }
    badges.targets.sort_by(|a, b| {
        a.connection_id
            .cmp(&b.connection_id)
            .then_with(|| a.title_id.cmp(&b.title_id))
            .then_with(|| subject_order(&a.subject).cmp(&subject_order(&b.subject)))
            .then_with(|| a.provider_item_id.cmp(&b.provider_item_id))
    });
    Ok(badges)
}

/// Season and episode badges for overlay passes, read the way
/// [`AppUseCase::lifecycle_poster_badge_targets_for_titles`] reads them once
/// the pass has checked that posters show dates and lifecycle is on.
pub(crate) struct LifecycleItemBadges {
    pub(crate) candidates: Arc<dyn crate::ports::LifecycleEvaluationRepository>,
    pub(crate) media_servers: Arc<dyn MediaServerConnectionRepository>,
}

#[async_trait::async_trait]
impl ItemBadgeSource for LifecycleItemBadges {
    async fn item_badges(
        &self,
        title_ids: &[String],
        now: DateTime<Utc>,
    ) -> AppResult<ItemBadgePlan> {
        item_badges_in(
            &Local,
            self.candidates.as_ref(),
            self.media_servers.as_ref(),
            title_ids,
            None,
            now,
        )
        .await
    }

    async fn item_badges_from(
        &self,
        title_ids: &[String],
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        now: DateTime<Utc>,
    ) -> AppResult<ItemBadgePlan> {
        item_badges_in(
            &Local,
            self.candidates.as_ref(),
            self.media_servers.as_ref(),
            title_ids,
            rows,
            now,
        )
        .await
    }

    async fn item_dates(
        &self,
        title_ids: &[String],
        rows: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
        now: DateTime<Utc>,
    ) -> AppResult<Vec<ItemBadgeDate>> {
        item_dates_in(&Local, self.candidates.as_ref(), title_ids, rows, now).await
    }
}

/// [`LifecycleItemBadges::item_dates`] in `tz`: one read whatever the number
/// of titles, or none when `read` holds the dates of at least `title_ids`.
/// No server item is read.
pub(crate) async fn item_dates_in<Tz: TimeZone + Sync>(
    tz: &Tz,
    candidates: &dyn crate::ports::LifecycleEvaluationRepository,
    title_ids: &[String],
    read: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
    now: DateTime<Utc>,
) -> AppResult<Vec<ItemBadgeDate>> {
    if title_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = item_rows(candidates, title_ids, read).await?;
    let dates = deletion_dates_from_rows(rows);
    Ok(item_badge_dates_in(tz, &dates, now))
}

/// The season and episode date rows of `title_ids`: taken from `read` when
/// given, read otherwise.
async fn item_rows(
    candidates: &dyn crate::ports::LifecycleEvaluationRepository,
    title_ids: &[String],
    read: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
) -> AppResult<Vec<crate::ports::LifecyclePosterDeletionDateRow>> {
    Ok(match read {
        Some(read) => {
            let wanted = title_ids.iter().map(String::as_str).collect::<HashSet<_>>();
            read.iter()
                .filter(|row| row.subject_kind != "title" && wanted.contains(row.title_id.as_str()))
                .cloned()
                .collect()
        }
        None => candidates.list_poster_deletion_dates(title_ids).await?,
    })
}

/// [`LifecycleItemBadges::item_badges`] in `tz`: two reads whatever the
/// number of titles, or one when `read` holds the dates of at least
/// `title_ids` already. Title dates are left out; they badge title posters.
pub(crate) async fn item_badges_in<Tz: TimeZone + Sync>(
    tz: &Tz,
    candidates: &dyn crate::ports::LifecycleEvaluationRepository,
    media_servers: &dyn MediaServerConnectionRepository,
    title_ids: &[String],
    read: Option<&[crate::ports::LifecyclePosterDeletionDateRow]>,
    now: DateTime<Utc>,
) -> AppResult<ItemBadgePlan> {
    if title_ids.is_empty() {
        return Ok(ItemBadgePlan::default());
    }
    let rows = item_rows(candidates, title_ids, read).await?;
    let dates = deletion_dates_from_rows(rows)
        .into_iter()
        .filter(|date| date.subject != LifecycleDeletionSubject::Title)
        .collect::<Vec<_>>();
    if dates.is_empty() {
        return Ok(ItemBadgePlan::default());
    }
    let mut plan = ItemBadgePlan {
        dated: item_badge_dates_in(tz, &dates, now),
        ..ItemBadgePlan::default()
    };
    let targets = badge_targets_in(tz, dates, media_servers, None, now).await?;
    for target in targets.targets {
        let (kind, entity_id) = match &target.subject {
            LifecycleDeletionSubject::Title => continue,
            LifecycleDeletionSubject::Season { collection_id, .. } => {
                (ItemArtworkKind::Season, collection_id.clone())
            }
            LifecycleDeletionSubject::Episode { episode_id } => {
                (ItemArtworkKind::Episode, episode_id.clone())
            }
        };
        plan.targets.push(ItemBadgeTarget {
            connection_id: target.connection_id,
            kind,
            entity_id,
            title_id: target.title_id,
            provider_item_id: Some(target.provider_item_id),
            countdown: Some(OverlayCountdown::until_in(tz, target.due_at, now)),
            state_key: target.state_key,
            master: None,
        });
    }
    Ok(plan)
}

/// What each season poster and episode card of `dates` shows, counted in
/// `tz` at `now`: the earliest date of each subject. Title dates are left
/// out. Ordered by title, kind and subject. Pushed badges and the countdowns
/// on Scryer's stored episode images both come from here, so they agree.
pub(crate) fn item_badge_dates_in<Tz: TimeZone>(
    tz: &Tz,
    dates: &[LifecycleDeletionDate],
    now: DateTime<Utc>,
) -> Vec<ItemBadgeDate> {
    let items = dates
        .iter()
        .filter(|date| date.subject != LifecycleDeletionSubject::Title)
        .cloned()
        .collect::<Vec<_>>();
    let mut dated = Vec::new();
    for date in earliest_per_subject(items).into_values() {
        let (kind, entity_id) = subject_entity(&date);
        let Some(kind) = ItemArtworkKind::of(kind) else {
            continue;
        };
        let days_left = lifecycle_badge_days_left_in(tz, date.due_at, now);
        dated.push(ItemBadgeDate {
            title_id: date.title_id.clone(),
            kind,
            entity_id: entity_id.to_string(),
            season_number: match &date.subject {
                LifecycleDeletionSubject::Season { season_number, .. } => *season_number,
                _ => None,
            },
            countdown: OverlayCountdown::until_in(tz, date.due_at, now),
            state_key: lifecycle_badge_state_key(&date, days_left),
        });
    }
    dated.sort_by(|a, b| {
        (a.title_id.as_str(), a.kind, a.entity_id.as_str()).cmp(&(
            b.title_id.as_str(),
            b.kind,
            b.entity_id.as_str(),
        ))
    });
    dated
}

impl AppUseCase {
    /// At local midnight every countdown moves on a day. Announce it for
    /// each library that has a dated subject, and say nothing when no rule
    /// shows dates, lifecycle is off, or nothing is dated.
    pub(crate) async fn announce_lifecycle_badge_rollover(&self) {
        match self.poster_settings_show_deletion_dates().await {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                warn!(error = %error, "could not read whether lifecycle rules show deletion dates");
                return;
            }
        }
        match self.load_lifecycle_gates().await {
            Ok(gates) if gates.enabled() => {}
            Ok(_) => return,
            Err(error) => {
                warn!(error = %error, "could not read the lifecycle gates");
                return;
            }
        }
        // The day moves every copy that shows a countdown: Scryer's own
        // stored posters as well as the copies and badges pushed to a media
        // server, so the announcement does not wait on a push target. The
        // read below is the dated-subject check: with nothing dated it
        // returns no library and nothing is announced or written. A facet
        // turned off shows no countdown, so its titles do not count.
        let disabled_facets = match self.disabled_facets().await {
            Ok(facets) => facets,
            Err(error) => {
                warn!(error = %error, "could not read the facets turned off");
                return;
            }
        };
        let libraries = match self
            .services
            .customization
            .lifecycle_evaluation
            .list_poster_deletion_date_libraries(&disabled_facets)
            .await
        {
            Ok(libraries) => libraries,
            Err(error) => {
                warn!(error = %error, "could not read the libraries with lifecycle deletion dates");
                return;
            }
        };
        let actor = crate::identity::scryer_caller();
        for library_id in libraries {
            self.append_lifecycle_deletion_dates_event(
                &actor,
                DomainEventPayload::LifecycleDeletionDatesChanged(
                    LifecycleDeletionDatesChangedEventData {
                        library_id: Some(library_id),
                        title_ids: Vec::new(),
                    },
                ),
            )
            .await;
        }
    }
}

fn subject_order(subject: &LifecycleDeletionSubject) -> (u8, &str) {
    match subject {
        LifecycleDeletionSubject::Title => (0, ""),
        LifecycleDeletionSubject::Season { collection_id, .. } => (1, collection_id),
        LifecycleDeletionSubject::Episode { episode_id } => (2, episode_id),
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use chrono_tz::America::New_York;

    fn utc(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn date(subject: LifecycleDeletionSubject, due_at: &str) -> LifecycleDeletionDate {
        LifecycleDeletionDate {
            title_id: "title-1".to_string(),
            subject,
            due_at: utc(due_at),
        }
    }

    #[test]
    fn days_left_counts_local_calendar_days() {
        // 23:30 and 00:30 New York time on either side of one midnight.
        let late = utc("2026-03-02T04:30:00Z");
        let early = utc("2026-03-02T05:30:00Z");
        let due = utc("2026-03-04T15:00:00Z");
        assert_eq!(lifecycle_badge_days_left_in(&New_York, due, late), 3);
        assert_eq!(lifecycle_badge_days_left_in(&New_York, due, early), 2);
        // Due later the same local day is today.
        assert_eq!(
            lifecycle_badge_days_left_in(&New_York, utc("2026-03-02T23:00:00Z"), early),
            0
        );
        // Overdue clamps to today.
        assert_eq!(
            lifecycle_badge_days_left_in(&New_York, utc("2026-02-20T12:00:00Z"), early),
            0
        );
        // A UTC day boundary that is not a local one changes nothing.
        assert_eq!(
            lifecycle_badge_days_left_in(&New_York, due, utc("2026-03-02T23:59:00Z")),
            lifecycle_badge_days_left_in(&New_York, due, utc("2026-03-03T00:01:00Z"))
        );
    }

    #[test]
    fn days_left_is_whole_days_across_daylight_saving_changes() {
        // 2026-03-08 is 23 hours long in New York, 2026-11-01 is 25.
        let spring_now = utc("2026-03-07T17:00:00Z");
        let spring_due = utc("2026-03-09T16:00:00Z");
        assert_eq!(
            lifecycle_badge_days_left_in(&New_York, spring_due, spring_now),
            2
        );
        let fall_now = utc("2026-10-31T16:00:00Z");
        let fall_due = utc("2026-11-02T17:00:00Z");
        assert_eq!(
            lifecycle_badge_days_left_in(&New_York, fall_due, fall_now),
            2
        );
    }

    #[test]
    fn the_rollover_is_the_next_local_midnight() {
        assert_eq!(
            next_lifecycle_badge_rollover_in(&New_York, utc("2026-03-02T15:00:00Z")),
            utc("2026-03-03T05:00:00Z")
        );
        // At midnight itself the next rollover is a day later.
        assert_eq!(
            next_lifecycle_badge_rollover_in(&New_York, utc("2026-03-03T05:00:00Z")),
            utc("2026-03-04T05:00:00Z")
        );
        // Midnights either side of a daylight-saving change.
        assert_eq!(
            next_lifecycle_badge_rollover_in(&New_York, utc("2026-03-08T12:00:00Z")),
            utc("2026-03-09T04:00:00Z")
        );
        assert_eq!(
            next_lifecycle_badge_rollover_in(&New_York, utc("2026-11-01T12:00:00Z")),
            utc("2026-11-02T05:00:00Z")
        );
    }

    #[test]
    fn a_skipped_midnight_rolls_over_at_the_first_time_after_it() {
        // Santiago springs forward at local midnight: 2026-09-06 00:00 does
        // not exist and the day starts at 01:00 (04:00 UTC).
        let santiago = chrono_tz::America::Santiago;
        assert_eq!(
            next_lifecycle_badge_rollover_in(&santiago, utc("2026-09-05T15:00:00Z")),
            utc("2026-09-06T04:00:00Z")
        );
    }

    #[test]
    fn the_state_key_changes_across_a_day_and_not_within_one() {
        let dated = date(
            LifecycleDeletionSubject::Season {
                collection_id: "collection-1".to_string(),
                season_number: Some(1),
            },
            "2026-03-05T15:00:00Z",
        );
        let key_at = |now: &str| {
            lifecycle_badge_state_key(
                &dated,
                lifecycle_badge_days_left_in(&New_York, dated.due_at, utc(now)),
            )
        };
        let morning = key_at("2026-03-02T13:00:00Z");
        let evening = key_at("2026-03-03T04:59:00Z");
        let next_day = key_at("2026-03-03T05:00:00Z");
        assert_eq!(morning, evening);
        assert_ne!(evening, next_day);
        assert_eq!(morning.len(), 64);

        // A different date or subject is a different badge.
        let mut moved = dated.clone();
        moved.due_at = utc("2026-03-05T16:00:00Z");
        assert_ne!(
            lifecycle_badge_state_key(&dated, 2),
            lifecycle_badge_state_key(&moved, 2)
        );
        let title = date(LifecycleDeletionSubject::Title, "2026-03-05T15:00:00Z");
        assert_ne!(
            lifecycle_badge_state_key(&dated, 2),
            lifecycle_badge_state_key(&title, 2)
        );
    }

    #[test]
    fn the_earliest_date_of_a_subject_wins() {
        let later = date(LifecycleDeletionSubject::Title, "2026-03-09T00:00:00Z");
        let earlier = date(LifecycleDeletionSubject::Title, "2026-03-05T00:00:00Z");
        let kept = earliest_per_subject(vec![later.clone(), earlier.clone(), later]);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept.values().next(), Some(&earlier));
    }
}
