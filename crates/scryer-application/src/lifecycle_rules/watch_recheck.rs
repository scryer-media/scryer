//! The live watch re-check an action makes before it acts on a watch fact.
//!
//! A rule that reads a watch fact decided on what the last sweep stored, which
//! can be hours old. Before such an action runs, every item the stored facts
//! name for the subject is read from its server again, for every account the
//! gate counts on that connection, and on Plex the server's own history for
//! the item is read too. Anything the stored facts do not account for holds
//! the action; a clean re-check only lets it proceed. Nothing read here is
//! stored: the next sweep remains the one writer of watch facts.
//!
//! A subject nobody had played at the sweep has no stored rows to name its
//! items, so its items are found through the media-server library mapping
//! (the playback mapping each connection keeps from title and episode to the
//! server's item) and read the same way. A subject with files that some
//! observed connection has no mapped item for cannot be re-checked there, and
//! holds with its own reason, apart from a read that failed.
//!
//! Times are compared to the whole second. The servers report finer than the
//! stores keep (.NET ticks are 100 ns; Postgres keeps microseconds), so an
//! exact compare would read every round-tripped time as a newer play.

use std::collections::{BTreeMap, HashMap, HashSet};

use scryer_domain::{
    LifecycleRuleSubjectKind, MediaFacet, MediaServerPlaybackEntityKind, UserMediaSignal,
};

use super::action_execution::execution_reason;
use super::facts::{LifecycleWatchContext, WatchSignalFreshness};
use crate::AppUseCase;
use crate::ports::{AudienceFavorite, AudiencePlay, ProviderItemRecheck};

/// What a live re-check found, as the hold it causes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WatchRecheck {
    /// Every item read back as the stored facts describe it.
    Clear,
    /// A counted account played an item since the stored facts were read.
    NewerPlay,
    /// The server's history names a play the stored facts credit to no one.
    UncreditedPlay,
    /// An item or account could not be read back.
    Unavailable,
    /// An observed connection has no mapped item for the subject, or holds it
    /// as several items, so no read was attempted there.
    Unmapped,
    /// A counted account made an item a favourite since the stored
    /// favourites were read.
    NewerFavorite,
}

impl WatchRecheck {
    /// The `hold_reason` this outcome writes, or `None` for a clean read.
    pub(crate) fn hold_reason(self) -> Option<execution_reason::ExecutionReason> {
        match self {
            Self::Clear => None,
            Self::NewerPlay => Some(execution_reason::ExecutionReason::WatchRecheckNewerPlay),
            Self::UncreditedPlay => {
                Some(execution_reason::ExecutionReason::WatchRecheckUncreditedPlay)
            }
            Self::Unavailable => Some(execution_reason::ExecutionReason::WatchRecheckUnavailable),
            Self::Unmapped => Some(execution_reason::ExecutionReason::WatchRecheckUnmapped),
            Self::NewerFavorite => {
                Some(execution_reason::ExecutionReason::WatchRecheckNewerFavorite)
            }
        }
    }
}

/// Compare one item's live favourite flags with the favourites stored for it
/// on its connection. `stored_favorites` holds this item's stored favourite
/// rows there. A counted account that has the item as a favourite now, with
/// no stored favourite row for it, is a newer favourite. A favourite removed
/// since the sweep never holds: that is the next sweep's to record.
///
/// Only the item itself is compared. A favourite on the item's series or
/// season is on another server item, compared by [`fold_parent_favorites`].
pub(crate) fn fold_item_favorites(
    stored_favorites: &[&AudienceFavorite],
    recheck: &ProviderItemRecheck,
) -> WatchRecheck {
    let newer = recheck.participants.iter().any(|live| {
        live.is_favorite
            && !stored_favorites
                .iter()
                .any(|row| row.external_account_id == live.external_user_id)
    });
    if newer {
        WatchRecheck::NewerFavorite
    } else {
        WatchRecheck::Clear
    }
}

/// Whether a matcher reads any watch fact. A source whose facts cannot be
/// listed counts as reading one, so it is re-checked rather than waved through.
pub(crate) fn rule_reads_watch_facts(rego_source: &str, rule_set_id: &str) -> bool {
    match scryer_rules::validation::lifecycle_referenced_facts(rego_source, rule_set_id) {
        Ok(facts) => scryer_rules::lifecycle::WATCH_LIFECYCLE_FACTS
            .iter()
            .any(|fact| facts.contains(*fact)),
        Err(_) => true,
    }
}

/// Whether a matcher reads any favourite fact. A source whose facts cannot be
/// listed counts as reading one, as for [`rule_reads_watch_facts`].
pub(crate) fn rule_reads_favorite_facts(rego_source: &str, rule_set_id: &str) -> bool {
    match scryer_rules::validation::lifecycle_referenced_facts(rego_source, rule_set_id) {
        Ok(facts) => scryer_rules::lifecycle::FAVORITE_LIFECYCLE_FACTS
            .iter()
            .any(|fact| facts.contains(*fact)),
        Err(_) => true,
    }
}

/// A play time to the whole second, the precision every store keeps.
fn whole_seconds(at: Option<chrono::DateTime<chrono::Utc>>) -> Option<i64> {
    at.map(|at| at.timestamp())
}

/// The catalog entities whose server items a re-check must read: the movie,
/// or each of the subject's episodes one of its files is linked to. `None`
/// when a file cannot be placed on an entity the mapping knows (a series file
/// the episode inventory does not link to any episode), so the subject's items
/// cannot all be found.
///
/// A subject with no files has nothing on any server to play, so nothing
/// needs finding; its stored rows are still re-checked.
pub(crate) fn recheck_entities(
    facet: &MediaFacet,
    title_id: &str,
    subject: &super::subjects::LifecycleSubject,
) -> Option<Vec<(MediaServerPlaybackEntityKind, String)>> {
    if subject.files.is_empty() {
        return Some(Vec::new());
    }
    if !crate::facet_definition(facet).has_episodes
        && subject.kind == LifecycleRuleSubjectKind::Title
    {
        return Some(vec![(
            MediaServerPlaybackEntityKind::Title,
            title_id.to_string(),
        )]);
    }
    // Episode links come from the inventory: a file row read for a season or
    // episode scope carries no episode id of its own.
    let inventory = subject.inventory.as_ref()?;
    let in_subject: HashSet<&str> = subject
        .episodes
        .iter()
        .map(|episode| episode.id.as_str())
        .collect();
    let mut entities = Vec::new();
    for file in &subject.files {
        let linked = inventory.file_episode_ids(&file.id)?;
        if linked.is_empty() {
            return None;
        }
        for episode_id in linked.iter().filter(|id| in_subject.contains(id.as_str())) {
            let entity = (MediaServerPlaybackEntityKind::Episode, episode_id.clone());
            if !entities.contains(&entity) {
                entities.push(entity);
            }
        }
    }
    Some(entities)
}

/// Compare one item's live state with what is stored for it on its connection.
///
/// `stored` holds this item's rows on this connection, one per account that
/// had played it at the sweep. `audience` holds the item's audience rows, one
/// per account of any kind; a history play one of them already covers is
/// credited. `participants` are the accounts that were asked about; each must
/// be in the answer.
pub(crate) fn fold_item_recheck(
    stored: &[&UserMediaSignal],
    audience: &[&AudiencePlay],
    participants: &[String],
    recheck: &ProviderItemRecheck,
) -> WatchRecheck {
    let stored_for = |account: &str| {
        stored
            .iter()
            .find(|signal| signal.external_user_id == account)
            .copied()
    };
    for participant in participants {
        let Some(live) = recheck
            .participants
            .iter()
            .find(|state| state.external_user_id == *participant)
        else {
            return WatchRecheck::Unavailable;
        };
        if !live.played {
            // Unplayed now. If the sweep stored a play, the stored facts say
            // more than the server; that is the next sweep's to correct, and
            // never a reason to act sooner.
            continue;
        }
        match stored_for(participant).filter(|signal| signal.played) {
            None => return WatchRecheck::NewerPlay,
            Some(signal)
                if whole_seconds(live.last_played_at) > whole_seconds(signal.last_played_at) =>
            {
                return WatchRecheck::NewerPlay;
            }
            Some(_) => {}
        }
    }
    let covers = |stored_at: Option<chrono::DateTime<chrono::Utc>>,
                  played_at: Option<chrono::DateTime<chrono::Utc>>| {
        match (stored_at, played_at) {
            (Some(stored_at), Some(played_at)) => stored_at.timestamp() >= played_at.timestamp(),
            (_, None) => true,
            (None, Some(_)) => false,
        }
    };
    for play in &recheck.history {
        let credited = stored_for(&play.external_user_id).is_some_and(|signal| {
            signal.played && covers(signal.last_played_at, play.last_played_at)
        }) || audience.iter().any(|row| {
            row.external_account_id == play.external_user_id
                && covers(row.last_played_at, play.last_played_at)
        });
        if credited {
            continue;
        }
        return if participants.contains(&play.external_user_id) {
            WatchRecheck::NewerPlay
        } else {
            WatchRecheck::UncreditedPlay
        };
    }
    WatchRecheck::Clear
}

impl AppUseCase {
    /// Read the subject's items back from their servers.
    ///
    /// `signals` are the title's stored rows and `audience` its audience
    /// rows; `episode_ids`, when given, narrows both to a season or episode
    /// subject. Every item either names is read, and so is every item the
    /// library mapping holds for `entities` (see [`recheck_entities`]; `None`
    /// is a subject whose items cannot all be found). Each connection's items
    /// are read together, for every account the gate counts there.
    ///
    /// Any read that cannot be made, any item with no id to read it by, and
    /// a gate that is not open are [`WatchRecheck::Unavailable`]. An entity
    /// an observed connection has no mapped item for is
    /// [`WatchRecheck::Unmapped`], decided before any read. So is a movie the
    /// connection holds as several items: a mapping left from when it had one
    /// would miss a play of another.
    ///
    /// `favorites`, given only for a rule that reads a favourite fact, are
    /// the title's stored favourite rows. The same answers then also carry
    /// each counted account's favourite flag for every item read, and an item
    /// favourited since those rows were stored is
    /// [`WatchRecheck::NewerFavorite`]. The series and seasons those answers
    /// name are then read once more on each connection, per counted account
    /// in batches (see [`fold_parent_favorites`]); a rule that reads no
    /// favourite fact makes no such request.
    pub(crate) async fn lifecycle_watch_recheck(
        &self,
        context: &LifecycleWatchContext,
        signals: &[UserMediaSignal],
        audience: &[AudiencePlay],
        episode_ids: Option<&HashSet<String>>,
        entities: Option<&[(MediaServerPlaybackEntityKind, String)]>,
        favorites: Option<&[AudienceFavorite]>,
    ) -> WatchRecheck {
        // The anonymous facts can be open while the per-user ones are not
        // (no linked user yet); either open gate is a picture to re-check.
        if context.freshness != WatchSignalFreshness::Fresh
            && context.audience_unavailable_reason().is_some()
        {
            return WatchRecheck::Unavailable;
        }
        let Some(entities) = entities else {
            return WatchRecheck::Unavailable;
        };
        let in_scope = |episode_id: Option<&String>| {
            episode_ids.is_none_or(|ids| episode_id.is_some_and(|id| ids.contains(id)))
        };
        let relevant: Vec<&UserMediaSignal> = signals
            .iter()
            .filter(|signal| {
                context
                    .enabled_connection_ids
                    .contains(&signal.connection_id)
            })
            .filter(|signal| in_scope(signal.scryer_episode_id.as_ref()))
            .collect();
        let relevant_audience: Vec<&AudiencePlay> = audience
            .iter()
            .filter(|play| context.enabled_connection_ids.contains(&play.connection_id))
            .filter(|play| in_scope(play.scryer_episode_id.as_ref()))
            .collect();
        if relevant
            .iter()
            .any(|signal| signal.provider_item_id.trim().is_empty())
        {
            return WatchRecheck::Unavailable;
        }

        // The subject's items on every observed connection, from the library
        // mapping: a title nobody played at the sweep has no stored row to
        // name them.
        let mapped = if entities.is_empty() {
            Vec::new()
        } else {
            match self
                .services
                .integrations
                .media_server_connections
                .list_playback_items_for_entities(entities)
                .await
            {
                Ok(mapped) => mapped,
                Err(_) => return WatchRecheck::Unavailable,
            }
        };
        let editions = &self.services.integrations.media_server_edition_items;
        let resolved = context.enabled_connection_ids.iter().all(|connection_id| {
            entities.iter().all(|(kind, id)| {
                let has_editions = *kind == MediaServerPlaybackEntityKind::Title
                    && editions.lists(connection_id, id);
                !has_editions
                    && mapped.iter().any(|item| {
                        item.connection_id == *connection_id
                            && item.entity_kind == *kind
                            && item.entity_id == *id
                            && !item.provider_item_id.trim().is_empty()
                    })
            })
        });
        if !resolved {
            return WatchRecheck::Unmapped;
        }

        let roster = match self
            .services
            .integrations
            .media_server_signals
            .signal_roster()
            .await
        {
            Ok(roster) => roster,
            Err(_) => return WatchRecheck::Unavailable,
        };
        let mut participants_by_connection: HashMap<&str, Vec<String>> = HashMap::new();
        for entry in &roster {
            if context.linked_user_ids.contains(&entry.link.scryer_user_id) {
                let accounts = participants_by_connection
                    .entry(entry.connection_id.as_str())
                    .or_default();
                if !accounts.contains(&entry.external_user_id) {
                    accounts.push(entry.external_user_id.clone());
                }
            }
        }

        // Connection → item → that item's stored and audience rows.
        type ItemRows<'a> = (Vec<&'a UserMediaSignal>, Vec<&'a AudiencePlay>);
        let mut items: BTreeMap<&str, BTreeMap<&str, ItemRows<'_>>> = BTreeMap::new();
        for signal in relevant {
            items
                .entry(signal.connection_id.as_str())
                .or_default()
                .entry(signal.provider_item_id.as_str())
                .or_default()
                .0
                .push(signal);
        }
        for play in relevant_audience {
            items
                .entry(play.connection_id.as_str())
                .or_default()
                .entry(play.provider_item_id.as_str())
                .or_default()
                .1
                .push(play);
        }
        for item in &mapped {
            if context.enabled_connection_ids.contains(&item.connection_id) {
                items
                    .entry(item.connection_id.as_str())
                    .or_default()
                    .entry(item.provider_item_id.trim())
                    .or_default();
            }
        }

        // Connection and item → that item's stored favourite rows, built once.
        let favorites_by_item = favorites.map(|favorites| {
            let mut by_item: HashMap<(&str, &str), Vec<&AudienceFavorite>> = HashMap::new();
            for row in favorites {
                by_item
                    .entry((row.connection_id.as_str(), row.provider_item_id.trim()))
                    .or_default()
                    .push(row);
            }
            by_item
        });

        for (connection_id, connection_items) in items {
            let connection = match self
                .services
                .integrations
                .media_server_connections
                .get_by_id(connection_id)
                .await
            {
                Ok(Some(connection)) if connection.enabled => connection,
                _ => return WatchRecheck::Unavailable,
            };
            let reader = match self
                .services
                .integrations
                .media_server_signal_source
                .open(&connection)
                .await
            {
                Ok(reader) => reader,
                Err(_) => return WatchRecheck::Unavailable,
            };
            let participants = participants_by_connection
                .get(connection_id)
                .cloned()
                .unwrap_or_default();
            let item_ids: Vec<String> = connection_items.keys().map(|id| id.to_string()).collect();
            let answers = match reader.recheck_items(&item_ids, &participants).await {
                Ok(answers) => answers,
                Err(_) => return WatchRecheck::Unavailable,
            };
            // The series and seasons the items are filed under, which the
            // item read names but does not return. Read once more for them,
            // per participant, only for a rule that reads a favourite fact.
            let parent_ids: Vec<String> = if favorites_by_item.is_some() {
                let mut parents: Vec<String> = Vec::new();
                for parent in answers
                    .values()
                    .flat_map(|recheck| recheck.parent_item_ids.iter())
                {
                    let parent = parent.trim();
                    if !parent.is_empty()
                        && !connection_items.contains_key(parent)
                        && !parents.iter().any(|seen| seen == parent)
                    {
                        parents.push(parent.to_string());
                    }
                }
                parents
            } else {
                Vec::new()
            };
            for (item_id, (stored, audience)) in connection_items {
                let Some(recheck) = answers.get(item_id) else {
                    return WatchRecheck::Unavailable;
                };
                let outcome = fold_item_recheck(&stored, &audience, &participants, recheck);
                if outcome != WatchRecheck::Clear {
                    return outcome;
                }
                if let Some(favorites_by_item) = &favorites_by_item {
                    let stored_favorites = favorites_by_item
                        .get(&(connection_id, item_id))
                        .map_or_default(Vec::as_slice);
                    let outcome = fold_item_favorites(stored_favorites, recheck);
                    if outcome != WatchRecheck::Clear {
                        return outcome;
                    }
                }
            }
            if let Some(favorites_by_item) = &favorites_by_item
                && !parent_ids.is_empty()
                && !participants.is_empty()
            {
                let live = match reader.recheck_favorites(&parent_ids, &participants).await {
                    Ok(live) => live,
                    Err(_) => return WatchRecheck::Unavailable,
                };
                let outcome = fold_parent_favorites(connection_id, favorites_by_item, &live);
                if outcome != WatchRecheck::Clear {
                    return outcome;
                }
            }
        }
        WatchRecheck::Clear
    }
}

/// Compare the live favourites of the items' series and seasons with the
/// favourites stored for them on `connection_id`. `live` holds, per parent
/// item, the counted accounts that have it as a favourite now. One with no
/// stored favourite row for that account is a newer favourite; one removed
/// since the sweep never holds.
pub(crate) fn fold_parent_favorites(
    connection_id: &str,
    stored: &HashMap<(&str, &str), Vec<&AudienceFavorite>>,
    live: &BTreeMap<String, Vec<String>>,
) -> WatchRecheck {
    let newer = live.iter().any(|(item_id, accounts)| {
        let rows = stored
            .get(&(connection_id, item_id.trim()))
            .map_or_default(Vec::as_slice);
        accounts
            .iter()
            .any(|account| !rows.iter().any(|row| row.external_account_id == *account))
    });
    if newer {
        WatchRecheck::NewerFavorite
    } else {
        WatchRecheck::Clear
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use crate::ports::ProviderItemPlay;
    use chrono::{DateTime, Duration, Utc};
    use scryer_domain::{MediaServerProvider, MediaServerSignalKind};

    fn at(hours_ago: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_900_000_000, 0).expect("fixed instant")
            - Duration::hours(hours_ago)
    }

    fn stored(account: &str, last_played_at: Option<DateTime<Utc>>) -> UserMediaSignal {
        UserMediaSignal {
            id: format!("signal-{account}"),
            connection_id: "conn-example".to_string(),
            provider: MediaServerProvider::Plex,
            external_user_id: account.to_string(),
            scryer_user_id: Some(format!("user-{account}")),
            provider_item_id: "item-1".to_string(),
            kind: MediaServerSignalKind::Movie,
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: None,
            season_number: None,
            played: true,
            play_count: 1,
            last_played_at,
            is_favorite: false,
            observed_at: at(0),
            sync_generation: 1,
            created_at: at(0),
            updated_at: at(0),
        }
    }

    fn live(
        account: &str,
        played: bool,
        last_played_at: Option<DateTime<Utc>>,
    ) -> ProviderItemPlay {
        ProviderItemPlay {
            is_favorite: false,
            external_user_id: account.to_string(),
            played,
            last_played_at,
        }
    }

    fn accounts(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn favourite(account: &str, item: &str, kind: MediaServerSignalKind) -> AudienceFavorite {
        AudienceFavorite {
            connection_id: "conn-example".to_string(),
            external_account_id: account.to_string(),
            provider_item_id: item.to_string(),
            kind,
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: None,
            season_number: None,
        }
    }

    fn favourited(account: &str) -> ProviderItemPlay {
        ProviderItemPlay {
            is_favorite: true,
            ..live(account, false, None)
        }
    }

    #[test]
    fn a_favourite_set_since_the_sweep_is_a_newer_favourite() {
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![favourited("100"), live("200", false, None)],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_favorites(&[], &recheck),
            WatchRecheck::NewerFavorite
        );
        // A stored favourite by someone else does not account for it.
        let other = favourite("200", "item-1", MediaServerSignalKind::Movie);
        assert_eq!(
            fold_item_favorites(&[&other], &recheck),
            WatchRecheck::NewerFavorite
        );
    }

    #[test]
    fn a_parent_favourite_is_newer_only_without_a_stored_row_for_that_account() {
        let series = favourite("100", "series-1", MediaServerSignalKind::Series);
        let mut by_item: HashMap<(&str, &str), Vec<&AudienceFavorite>> = HashMap::new();
        by_item
            .entry(("conn-example", "series-1"))
            .or_default()
            .push(&series);
        let live = |item: &str, accounts: &[&str]| {
            BTreeMap::from([(
                item.to_string(),
                accounts.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
            )])
        };

        assert_eq!(
            fold_parent_favorites("conn-example", &by_item, &live("series-1", &["100"])),
            WatchRecheck::Clear
        );
        assert_eq!(
            fold_parent_favorites("conn-example", &by_item, &live("series-1", &["200"])),
            WatchRecheck::NewerFavorite
        );
        assert_eq!(
            fold_parent_favorites("conn-example", &by_item, &live("season-2", &["100"])),
            WatchRecheck::NewerFavorite
        );
        // Stored on another connection is not stored here.
        assert_eq!(
            fold_parent_favorites("conn-other", &by_item, &live("series-1", &["100"])),
            WatchRecheck::NewerFavorite
        );
        // Removed since the sweep never holds.
        assert_eq!(
            fold_parent_favorites("conn-example", &by_item, &BTreeMap::new()),
            WatchRecheck::Clear
        );
    }

    #[test]
    fn a_stored_favourite_or_one_removed_since_the_sweep_is_clear() {
        let row = favourite("100", "item-1", MediaServerSignalKind::Movie);
        let still = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![favourited("100")],
            history: Vec::new(),
        };
        assert_eq!(fold_item_favorites(&[&row], &still), WatchRecheck::Clear);
        let removed = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", false, None)],
            history: Vec::new(),
        };
        assert_eq!(fold_item_favorites(&[&row], &removed), WatchRecheck::Clear);
    }

    #[test]
    fn a_rule_reads_favourite_facts_only_through_a_favourite_fact() {
        let favourite = "package whatever\nimport rego.v1\n\nmatch if {\n\tnot input.facts.favorited_by_any_requester\n}\n";
        let watch = "package whatever\nimport rego.v1\n\nmatch if {\n\tcount(input.facts.watched_by_user_ids) == 0\n}\n";
        assert!(rule_reads_favorite_facts(favourite, "rule-a"));
        assert!(!rule_reads_favorite_facts(watch, "rule-a"));
    }

    #[test]
    fn a_live_state_matching_the_stored_facts_is_clear() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(at(48))), live("200", false, None)],
            history: vec![live("100", true, Some(at(48)))],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100", "200"]), &recheck),
            WatchRecheck::Clear
        );
    }

    /// Jellyfin and Emby report seven fractional digits (.NET ticks); the
    /// store keeps microseconds. The same play read back must not look newer.
    #[test]
    fn a_play_read_back_finer_than_the_store_keeps_is_the_same_play() {
        let server_time = DateTime::parse_from_rfc3339("2026-10-30T08:15:42.1234567Z")
            .expect("seven fractional digits parse")
            .with_timezone(&Utc);
        let stored_time = DateTime::parse_from_rfc3339("2026-10-30T08:15:42.123456Z")
            .expect("microseconds parse")
            .with_timezone(&Utc);
        assert!(
            server_time > stored_time,
            "the fixture must differ below a second"
        );
        let row = stored("100", Some(stored_time));
        let audience_row = AudiencePlay {
            connection_id: "conn-example".to_string(),
            external_account_id: "900".to_string(),
            provider_item_id: "item-1".to_string(),
            kind: MediaServerSignalKind::Movie,
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: None,
            play_count: 1,
            last_played_at: Some(stored_time),
        };
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(server_time))],
            history: vec![
                live("100", true, Some(server_time)),
                live("900", true, Some(server_time)),
            ],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[&audience_row], &accounts(&["100"]), &recheck),
            WatchRecheck::Clear
        );

        // A play one second later is a newer play.
        let later = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(server_time + Duration::seconds(1)))],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100"]), &later),
            WatchRecheck::NewerPlay
        );
    }

    #[test]
    fn a_first_play_since_the_sweep_is_a_newer_play() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![
                live("100", true, Some(at(48))),
                live("200", true, Some(at(1))),
            ],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100", "200"]), &recheck),
            WatchRecheck::NewerPlay
        );
    }

    #[test]
    fn a_rewatch_since_the_sweep_is_a_newer_play() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(at(1)))],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100"]), &recheck),
            WatchRecheck::NewerPlay
        );
    }

    #[test]
    fn an_item_unplayed_since_the_sweep_does_not_hold() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", false, None)],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100"]), &recheck),
            WatchRecheck::Clear
        );
    }

    #[test]
    fn a_participant_missing_from_the_answer_is_unavailable() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(at(48)))],
            history: Vec::new(),
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100", "200"]), &recheck),
            WatchRecheck::Unavailable
        );
    }

    #[test]
    fn a_history_play_by_an_account_no_fact_credits_is_uncredited() {
        let row = stored("100", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(at(48)))],
            history: vec![
                live("100", true, Some(at(48))),
                live("900", true, Some(at(200))),
            ],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100"]), &recheck),
            WatchRecheck::UncreditedPlay
        );
    }

    #[test]
    fn a_history_play_newer_than_a_counted_accounts_stored_play_is_a_newer_play() {
        // A user read from history: their own state comes from the same rows,
        // and a row past the stored time is a play the sweep did not see.
        let row = stored("300", Some(at(48)));
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("300", true, Some(at(48)))],
            history: vec![
                live("300", true, Some(at(2))),
                live("300", true, Some(at(48))),
            ],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["300"]), &recheck),
            WatchRecheck::NewerPlay
        );
    }

    #[test]
    fn a_stored_play_without_a_time_does_not_credit_a_timed_history_play() {
        let row = stored("100", None);
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, None)],
            history: vec![live("100", true, Some(at(5)))],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[], &accounts(&["100"]), &recheck),
            WatchRecheck::NewerPlay
        );
    }

    #[test]
    fn a_history_play_an_audience_row_covers_is_credited() {
        let row = stored("100", Some(at(48)));
        let audience_row = AudiencePlay {
            connection_id: "conn-example".to_string(),
            external_account_id: "900".to_string(),
            provider_item_id: "item-1".to_string(),
            kind: MediaServerSignalKind::Movie,
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: None,
            play_count: 1,
            last_played_at: Some(at(200)),
        };
        let recheck = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            participants: vec![live("100", true, Some(at(48)))],
            history: vec![
                live("100", true, Some(at(48))),
                live("900", true, Some(at(200))),
            ],
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[&audience_row], &accounts(&["100"]), &recheck),
            WatchRecheck::Clear
        );
        // A play by that account after the audience read is still uncredited.
        let newer = ProviderItemRecheck {
            parent_item_ids: Vec::new(),
            history: vec![live("900", true, Some(at(3)))],
            ..recheck
        };
        assert_eq!(
            fold_item_recheck(&[&row], &[&audience_row], &accounts(&["100"]), &newer),
            WatchRecheck::UncreditedPlay
        );
    }

    #[test]
    fn every_hold_names_a_distinct_execution_reason() {
        let reasons = [
            WatchRecheck::NewerPlay,
            WatchRecheck::UncreditedPlay,
            WatchRecheck::Unavailable,
            WatchRecheck::Unmapped,
            WatchRecheck::NewerFavorite,
        ]
        .map(|outcome| outcome.hold_reason().expect("a hold has a reason"));
        let distinct = reasons.iter().collect::<HashSet<_>>();
        assert_eq!(distinct.len(), reasons.len());
        assert_eq!(WatchRecheck::Clear.hold_reason(), None);
    }

    #[test]
    fn a_rule_reads_watch_facts_only_through_a_watch_fact() {
        let watch = "package whatever\nimport rego.v1\n\nmatch if {\n\tcount(input.facts.watched_by_user_ids) == 0\n}\n";
        let media = "package whatever\nimport rego.v1\n\nmatch if {\n\tinput.facts.monitored\n}\n";
        assert!(rule_reads_watch_facts(watch, "rule-a"));
        assert!(!rule_reads_watch_facts(media, "rule-a"));
    }

    #[test]
    fn a_season_or_episode_watch_fact_is_a_watch_fact() {
        for level in ["season", "episode"] {
            let source = format!(
                "package whatever\nimport rego.v1\n\nunmonitor_{level} if {{\n\tcount(input.{level}.facts.watched_by_user_ids) == 0\n}}\n"
            );
            assert!(rule_reads_watch_facts(&source, "rule-a"), "{level}");
        }
    }
}
