//! When lifecycle rules will delete a title, a season or an episode, for
//! posters that show it, and the announcement that those dates may have
//! moved.
//!
//! Dates are shown while the poster overlay setting asks for them and
//! lifecycle is on; see [`AppUseCase::posters_show_lifecycle_deletion_dates`].
//! Which candidates count is decided by the store's read: see
//! [`crate::LifecycleCandidateRepository::list_poster_deletion_dates`].

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use scryer_domain::{
    DomainEventPayload, LifecycleDeletionDatesChangedEventData, LifecycleRuleState, User,
};
use tracing::warn;

use crate::events::domain_events::new_global_domain_event;
use crate::lifecycle_rules::service::LifecycleRuleSetDetail;
use crate::{AppResult, AppUseCase};

/// Titles one announcement names at most. A unit of work that touched more
/// in one library announces the whole library instead.
pub const LIFECYCLE_DELETION_DATES_EVENT_TITLE_LIMIT: usize = 5_000;

/// What a deletion date belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifecycleDeletionSubject {
    Title,
    Season {
        collection_id: String,
        /// The season's number; `None` when its collection is gone or its
        /// index is not a number.
        season_number: Option<i32>,
    },
    Episode {
        episode_id: String,
    },
}

/// The earliest date a lifecycle rule will delete one subject of a title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecycleDeletionDate {
    pub title_id: String,
    pub subject: LifecycleDeletionSubject,
    pub due_at: DateTime<Utc>,
}

/// A title's deletion countdown as its poster shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlePosterCountdown {
    /// The deletion date in the host's local calendar.
    pub due_date: chrono::NaiveDate,
    /// Days from the host's local today to `due_date`.
    pub days_left: u32,
    /// The host's next local midnight, when `days_left` drops by one.
    pub rollover_at: DateTime<Utc>,
}

/// The deletion countdowns one title's season posters and episode title
/// cards show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemPosterCountdowns {
    /// Season posters, by the season's collection id.
    pub seasons: HashMap<String, TitlePosterCountdown>,
    /// Episode title cards, by episode id.
    pub episodes: HashMap<String, TitlePosterCountdown>,
}

/// The titles a unit of work moved candidates of, by library, collected
/// while it runs and announced once when it ends.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifecycleDeletionDateChanges {
    titles: BTreeMap<String, BTreeSet<String>>,
}

impl LifecycleDeletionDateChanges {
    pub(crate) fn record(&mut self, library_id: &str, title_id: &str) {
        if let Some(titles) = self.titles.get_mut(library_id) {
            titles.insert(title_id.to_string());
        } else {
            self.titles.insert(
                library_id.to_string(),
                BTreeSet::from([title_id.to_string()]),
            );
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.titles.is_empty()
    }

    /// One event per library, naming its titles, or naming none when there
    /// are more than one event carries.
    fn into_payloads(self) -> Vec<DomainEventPayload> {
        self.titles
            .into_iter()
            .map(|(library_id, titles)| {
                let title_ids = if titles.len() > LIFECYCLE_DELETION_DATES_EVENT_TITLE_LIMIT {
                    Vec::new()
                } else {
                    titles.into_iter().collect()
                };
                DomainEventPayload::LifecycleDeletionDatesChanged(
                    LifecycleDeletionDatesChangedEventData {
                        library_id: Some(library_id),
                        title_ids,
                    },
                )
            })
            .collect()
    }
}

/// The dates the store read, as subjects. A kind this build does not know
/// was written by a newer one and has no poster to show here.
pub(crate) fn deletion_dates_from_rows(
    rows: Vec<crate::ports::LifecyclePosterDeletionDateRow>,
) -> Vec<LifecycleDeletionDate> {
    rows.into_iter()
        .filter_map(|row| {
            let subject = match row.subject_kind.as_str() {
                "title" => LifecycleDeletionSubject::Title,
                "season" => LifecycleDeletionSubject::Season {
                    season_number: row
                        .season_index
                        .as_deref()
                        .and_then(|index| index.trim().parse().ok()),
                    collection_id: row.subject_id,
                },
                "episode" => LifecycleDeletionSubject::Episode {
                    episode_id: row.subject_id,
                },
                _ => return None,
            };
            Some(LifecycleDeletionDate {
                title_id: row.title_id,
                subject,
                due_at: row.due_at,
            })
        })
        .collect()
}

impl AppUseCase {
    /// For each subject of `title_ids` some rule will delete, the earliest
    /// date one will. A subject no counting candidate covers is absent.
    ///
    /// Callers decide who may see these titles; this read answers only for
    /// the ids it is given and names no rule.
    pub async fn lifecycle_deletion_dates_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<LifecycleDeletionDate>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        if !self.posters_show_lifecycle_deletion_dates().await? {
            return Ok(Vec::new());
        }
        let rows = self
            .services
            .customization
            .lifecycle_evaluation
            .list_poster_deletion_dates(title_ids)
            .await?;
        Ok(deletion_dates_from_rows(rows))
    }

    /// The earliest date a lifecycle rule will delete each of `title_ids`
    /// whole, for the countdown drawn over a title's poster. Titles with no
    /// such date are absent. While posters show no deletion dates the answer
    /// is empty and no candidate is read; otherwise one read of whole-title
    /// dates answers for every title.
    ///
    /// Callers decide who may see these titles; this read answers only for
    /// the ids it is given.
    pub async fn title_poster_deletion_dates(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, DateTime<Utc>>> {
        if title_ids.is_empty() || !self.posters_show_lifecycle_deletion_dates().await? {
            return Ok(HashMap::new());
        }
        self.services
            .customization
            .lifecycle_evaluation
            .list_poster_title_deletion_dates(title_ids)
            .await
    }

    /// [`Self::title_poster_deletion_dates`] as countdowns from now, counted
    /// by the host's local calendar the way pushed posters count them.
    pub async fn title_poster_countdowns(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, TitlePosterCountdown>> {
        self.title_poster_countdowns_in(&chrono::Local, title_ids, Utc::now())
            .await
    }

    /// [`Self::title_poster_countdowns`] at `now`.
    #[cfg(test)]
    pub(crate) async fn title_poster_countdowns_at(
        &self,
        title_ids: &[String],
        now: DateTime<Utc>,
    ) -> AppResult<HashMap<String, TitlePosterCountdown>> {
        self.title_poster_countdowns_in(&chrono::Local, title_ids, now)
            .await
    }

    /// [`Self::title_poster_countdowns`] in `tz` at `now`.
    pub(crate) async fn title_poster_countdowns_in<Tz: chrono::TimeZone + Sync>(
        &self,
        tz: &Tz,
        title_ids: &[String],
        now: DateTime<Utc>,
    ) -> AppResult<HashMap<String, TitlePosterCountdown>> {
        let dates = self.title_poster_deletion_dates(title_ids).await?;
        if dates.is_empty() {
            return Ok(HashMap::new());
        }
        let rollover_at = super::poster_badges::next_lifecycle_badge_rollover_in(tz, now);
        Ok(dates
            .into_iter()
            .map(|(title_id, due_at)| {
                let countdown = crate::overlays::OverlayCountdown::until_in(tz, due_at, now);
                (
                    title_id,
                    TitlePosterCountdown {
                        due_date: countdown.date,
                        days_left: countdown.days_left,
                        rollover_at,
                    },
                )
            })
            .collect())
    }

    /// The deletion countdowns each season poster and episode title card of
    /// `title_ids` shows, as of now, counted by the host's local calendar:
    /// what each one's pushed badge shows. Titles with no dated season or
    /// episode are absent. While posters show no deletion dates the answer
    /// is empty and no candidate is read; otherwise one read answers for
    /// every title.
    ///
    /// Callers decide who may see these titles; this read answers only for
    /// the ids it is given.
    pub async fn item_poster_countdowns(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, ItemPosterCountdowns>> {
        self.item_poster_countdowns_in(&chrono::Local, title_ids, Utc::now())
            .await
    }

    /// [`Self::item_poster_countdowns`] in `tz` at `now`.
    pub(crate) async fn item_poster_countdowns_in<Tz: chrono::TimeZone + Sync>(
        &self,
        tz: &Tz,
        title_ids: &[String],
        now: DateTime<Utc>,
    ) -> AppResult<HashMap<String, ItemPosterCountdowns>> {
        if title_ids.is_empty() || !self.posters_show_lifecycle_deletion_dates().await? {
            return Ok(HashMap::new());
        }
        let rows = self
            .services
            .customization
            .lifecycle_evaluation
            .list_poster_deletion_dates(title_ids)
            .await?;
        let rollover_at = super::poster_badges::next_lifecycle_badge_rollover_in(tz, now);
        let mut countdowns: HashMap<String, ItemPosterCountdowns> = HashMap::new();
        let dates = deletion_dates_from_rows(rows);
        for item in super::poster_badges::item_badge_dates_in(tz, &dates, now) {
            let entry = countdowns.entry(item.title_id).or_default();
            let shown = TitlePosterCountdown {
                due_date: item.countdown.date,
                days_left: item.countdown.days_left,
                rollover_at,
            };
            match item.kind {
                crate::overlays::ItemArtworkKind::Season => {
                    entry.seasons.insert(item.entity_id, shown);
                }
                crate::overlays::ItemArtworkKind::Episode => {
                    entry.episodes.insert(item.entity_id, shown);
                }
            }
        }
        Ok(countdowns)
    }

    /// Whether posters show lifecycle deletion dates: the poster overlay
    /// setting asks for them and lifecycle is on. While lifecycle is off its
    /// candidates are neither kept current nor shown, so they promise
    /// nothing. Read once per pass or request; when it is false no date is
    /// read.
    pub(crate) async fn posters_show_lifecycle_deletion_dates(&self) -> AppResult<bool> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(false);
        };
        let settings = overlays.repository.get_settings().await?;
        self.settings_show_lifecycle_deletion_dates(&settings).await
    }

    /// [`Self::posters_show_lifecycle_deletion_dates`] for overlay settings
    /// the caller has already read.
    pub(crate) async fn settings_show_lifecycle_deletion_dates(
        &self,
        settings: &crate::overlays::PosterOverlaySettings,
    ) -> AppResult<bool> {
        if !settings.show_deletion_dates {
            return Ok(false);
        }
        Ok(self.load_lifecycle_gates().await?.enabled())
    }

    /// Whether the poster overlay setting asks for deletion dates, whatever
    /// lifecycle's own switches say. Announcements follow this alone, so a
    /// change made while lifecycle is off is still said once it comes on.
    pub(crate) async fn poster_settings_show_deletion_dates(&self) -> AppResult<bool> {
        let Some(overlays) = self.poster_overlays() else {
            return Ok(false);
        };
        Ok(overlays
            .repository
            .get_settings()
            .await?
            .show_deletion_dates)
    }

    /// Announce that a pass of a rule moved the candidates of `changes`.
    /// Says nothing when nothing moved, for a rule whose candidates no
    /// poster counts (one that does not delete, or is not enabled with its
    /// deletion confirmed for the revision in force), or while posters show
    /// no dates.
    pub(crate) async fn announce_lifecycle_deletion_date_changes(
        &self,
        detail: &LifecycleRuleSetDetail,
        changes: LifecycleDeletionDateChanges,
    ) {
        let rule_set = &detail.rule_set;
        let counted = detail.declared_actions.destructive
            && rule_set.state == LifecycleRuleState::Enabled
            && rule_set.destructive_confirmed_revision == Some(rule_set.current_revision_number);
        if !counted || changes.is_empty() {
            return;
        }
        // Saying so once too often is harmless; missing it is not.
        if !self
            .poster_settings_show_deletion_dates()
            .await
            .unwrap_or(true)
        {
            return;
        }
        let actor = User::system_execution_actor();
        for payload in changes.into_payloads() {
            self.append_lifecycle_deletion_dates_event(&actor, payload)
                .await;
        }
    }

    /// Announce that a rule's own settings changed in a way that can move
    /// the date of any title it tracks. Said only while posters show dates.
    pub(crate) async fn announce_lifecycle_rule_deletion_dates_changed(&self, actor: &User) {
        // Saying so once too often is harmless; missing it is not.
        if self
            .poster_settings_show_deletion_dates()
            .await
            .unwrap_or(true)
        {
            self.announce_every_lifecycle_deletion_date_changed(actor)
                .await;
        }
    }

    /// Announce that every title's deletion dates may have moved, or
    /// appeared or gone away.
    pub(crate) async fn announce_every_lifecycle_deletion_date_changed(&self, actor: &User) {
        self.append_lifecycle_deletion_dates_event(
            actor,
            DomainEventPayload::LifecycleDeletionDatesChanged(
                LifecycleDeletionDatesChangedEventData {
                    library_id: None,
                    title_ids: Vec::new(),
                },
            ),
        )
        .await;
    }

    /// Announce that an exclusion on one title was added or removed.
    pub(crate) async fn announce_lifecycle_exclusion_changed(
        &self,
        actor: &User,
        library_id: &str,
        title_id: &str,
    ) {
        let mut changes = LifecycleDeletionDateChanges::default();
        changes.record(library_id, title_id);
        for payload in changes.into_payloads() {
            self.append_lifecycle_deletion_dates_event(actor, payload)
                .await;
        }
    }

    /// The change is already stored; a failed announcement never fails it.
    pub(super) async fn append_lifecycle_deletion_dates_event(
        &self,
        actor: &User,
        payload: DomainEventPayload,
    ) {
        if let Err(error) = self
            .append_domain_event(new_global_domain_event(actor, payload))
            .await
        {
            warn!(error = %error, "could not announce changed lifecycle deletion dates");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_group_titles_by_library_once_each() {
        let mut changes = LifecycleDeletionDateChanges::default();
        changes.record("library-b", "title-2");
        changes.record("library-a", "title-1");
        changes.record("library-b", "title-1");
        changes.record("library-b", "title-2");

        let payloads = changes.into_payloads();
        assert_eq!(
            payloads,
            vec![
                DomainEventPayload::LifecycleDeletionDatesChanged(
                    LifecycleDeletionDatesChangedEventData {
                        library_id: Some("library-a".to_string()),
                        title_ids: vec!["title-1".to_string()],
                    }
                ),
                DomainEventPayload::LifecycleDeletionDatesChanged(
                    LifecycleDeletionDatesChangedEventData {
                        library_id: Some("library-b".to_string()),
                        title_ids: vec!["title-1".to_string(), "title-2".to_string()],
                    }
                ),
            ]
        );
    }

    #[test]
    fn a_library_past_the_limit_is_announced_whole() {
        let mut changes = LifecycleDeletionDateChanges::default();
        for index in 0..=LIFECYCLE_DELETION_DATES_EVENT_TITLE_LIMIT {
            changes.record("library-a", &format!("title-{index}"));
        }
        assert_eq!(
            changes.into_payloads(),
            vec![DomainEventPayload::LifecycleDeletionDatesChanged(
                LifecycleDeletionDatesChangedEventData {
                    library_id: Some("library-a".to_string()),
                    title_ids: Vec::new(),
                }
            )]
        );
    }
}
