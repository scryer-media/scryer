//! "Because you watched": what the titles the signed-in viewer finished most
//! recently lead to.
//!
//! The rail is the viewer's own. Its seeds are the viewer's own plays, read
//! from the stored watch signals, and only titles this discovery context was
//! built from, in libraries the viewer may read, can become one. Its cards are
//! the recommendations the context already stores for that title. Nothing is
//! asked of the metadata gateway, and no watch data is ever sent to it.

use super::*;
use crate::ports::{DiscoverySectionSeed, ViewerTitleHistory};

const DISCOVERY_WATCHED_SECTION_ID_PREFIX: &str = "because_you_watched_";
const DISCOVERY_WATCHED_SECTION_TYPE: &str = "BECAUSE_YOU_WATCHED";

/// Rails one home may hold, each for a different watched title.
const DISCOVERY_WATCHED_RAIL_MAX: usize = 2;
/// Recently watched titles looked through for ones that can fill a rail.
const DISCOVERY_WATCHED_SEED_LOOKBACK: usize = 30;
/// A title last played longer ago than this no longer names a rail.
const DISCOVERY_WATCHED_SEED_MAX_AGE_DAYS: i64 = 90;
/// How far back the viewer's history is read.
const DISCOVERY_VIEWER_HISTORY_DAYS: i64 = 365;
/// Most played titles one history holds, the latest played kept.
const DISCOVERY_VIEWER_HISTORY_TITLES: usize = 200;

/// One rail of the personalized shelf that is composed from the context pool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum DiscoveryPersonalizedRail {
    /// The generic rail: anything no more specific rail claimed.
    ForYou,
    /// Named after a genre or theme the library leans towards.
    Label(DiscoveryRailLabelFamily),
    /// Named after one title the viewer watched.
    Watched { title_id: String },
}

impl DiscoveryPersonalizedRail {
    /// The watched rail a section id names, if it has a watched rail's form.
    pub(super) fn watched_from_section_id(section_id: &str) -> Option<Self> {
        section_id
            .strip_prefix(DISCOVERY_WATCHED_SECTION_ID_PREFIX)
            .filter(|title_id| !title_id.is_empty())
            .map(|title_id| Self::Watched {
                title_id: title_id.to_string(),
            })
    }

    /// This rail ready to compose, unless it is named after a title that is
    /// not one of `seeds`.
    pub(super) fn resolve<'a>(
        &self,
        seeds: &'a [DiscoveryWatchedSeed],
    ) -> Option<DiscoveryRail<'a>> {
        match self {
            Self::ForYou => Some(DiscoveryRail::ForYou),
            Self::Label(family) => Some(DiscoveryRail::Label(*family)),
            Self::Watched { title_id } => seeds
                .iter()
                .find(|seed| seed.title_id == *title_id)
                .map(DiscoveryRail::Watched),
        }
    }
}

/// A [`DiscoveryPersonalizedRail`] with everything composing it needs. How it
/// is ordered and capped follows from which rail it is, and from nothing else.
#[derive(Clone, Copy, Debug)]
pub(super) enum DiscoveryRail<'a> {
    ForYou,
    Label(DiscoveryRailLabelFamily),
    Watched(&'a DiscoveryWatchedSeed),
}

impl<'a> DiscoveryRail<'a> {
    pub(super) fn medium_policy(self) -> DiscoveryRailMediumPolicy {
        match self {
            Self::ForYou | Self::Label(_) => DiscoveryRailMediumPolicy::ShareCapped,
            Self::Watched(_) => DiscoveryRailMediumPolicy::AdmittedOnly,
        }
    }

    pub(super) fn lead(self) -> DiscoveryRailLead<'a> {
        match self {
            Self::ForYou | Self::Label(_) => DiscoveryRailLead::MostRelevant,
            Self::Watched(seed) => DiscoveryRailLead::ClosestToTitle(seed),
        }
    }

    /// What a log line may call this rail. A watched rail's section id names
    /// a title the viewer watched, so only its type is ever logged.
    pub(super) fn log_name(self, section_id: &str) -> &str {
        match self {
            Self::ForYou | Self::Label(_) => section_id,
            Self::Watched(_) => DISCOVERY_WATCHED_SECTION_TYPE,
        }
    }
}

/// Which of a rail's items come first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiscoveryRailLead<'a> {
    /// The most relevant to the library and the viewer.
    MostRelevant,
    /// The closest to the title the rail is named after, the most relevant
    /// first among equals. See [`DiscoveryWatchedSeed::closest_first`].
    ClosestToTitle(&'a DiscoveryWatchedSeed),
}

/// Where an item stands in a rail named after one title.
#[derive(Clone, Copy, Debug)]
enum DiscoveryTitleProximity {
    /// How close the gateway measured the item to be to the title.
    Measured(f64),
    /// Not measured. An item most of the library leads to is merely popular
    /// and says little about any one title, so fewer matches stand in for
    /// closer.
    Unmeasured { matched_titles: usize },
}

impl DiscoveryTitleProximity {
    /// Closest first, everything measured before anything that is not.
    fn compare_closest_first(self, other: Self) -> Ordering {
        match (self, other) {
            (Self::Measured(left), Self::Measured(right)) => right.total_cmp(&left),
            (Self::Measured(_), Self::Unmeasured { .. }) => Ordering::Less,
            (Self::Unmeasured { .. }, Self::Measured(_)) => Ordering::Greater,
            (
                Self::Unmeasured {
                    matched_titles: left,
                },
                Self::Unmeasured {
                    matched_titles: right,
                },
            ) => left.cmp(&right),
        }
    }
}

/// How a rail treats a medium the library holds little of. Every rail leaves
/// out a medium the library holds none of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiscoveryRailMediumPolicy {
    /// Each medium keeps to its share of the rail's slots.
    ShareCapped,
    /// No share applies: the title the rail is named after already says which
    /// medium the viewer is after.
    AdmittedOnly,
}

/// A title the viewer watched that the current context can recommend from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiscoveryWatchedSeed {
    pub(super) title_id: String,
    pub(super) title: String,
    pub(super) facet: MediaFacet,
    /// The keys the context submitted the title under.
    pub(super) subject_keys: HashSet<String>,
}

impl DiscoveryWatchedSeed {
    pub(super) fn matches(&self, item: &DiscoveryItemRecord) -> bool {
        item.matched_subjects
            .iter()
            .any(|subject| self.subject_keys.contains(&subject.key))
    }

    /// How close `item` is to this title. A title submitted under several keys
    /// counts by the one the item is closest to.
    fn proximity(&self, item: &DiscoveryItemRecord) -> DiscoveryTitleProximity {
        item.matched_subjects
            .iter()
            .filter(|subject| self.subject_keys.contains(&subject.key))
            .filter_map(|subject| subject.closeness)
            .max_by(f64::total_cmp)
            .map_or_else(
                || DiscoveryTitleProximity::Unmeasured {
                    matched_titles: discovery_item_matched_title_count(item),
                },
                DiscoveryTitleProximity::Measured,
            )
    }

    /// `items`, each under its identity key, with the closest to this title
    /// first. Equals keep the order they came in.
    pub(super) fn closest_first(
        &self,
        items: Vec<(String, DiscoveryItemRecord)>,
    ) -> Vec<(String, DiscoveryItemRecord)> {
        let mut ranked = items
            .into_iter()
            .map(|entry| (self.proximity(&entry.1), entry))
            .collect::<Vec<_>>();
        ranked.sort_by(|(left, _), (right, _)| left.compare_closest_first(*right));
        ranked.into_iter().map(|(_, entry)| entry).collect()
    }

    /// The `items` found through this title.
    pub(super) fn members(&self, items: &[DiscoveryItemRecord]) -> Vec<DiscoveryItemRecord> {
        items
            .iter()
            .filter(|item| self.matches(item))
            .cloned()
            .collect()
    }

    fn section_id(&self) -> String {
        format!("{DISCOVERY_WATCHED_SECTION_ID_PREFIX}{}", self.title_id)
    }

    fn compose(
        &self,
        items: &[DiscoveryItemRecord],
        context: &DiscoveryRailContext<'_>,
        emitted_item_keys: &mut HashSet<String>,
    ) -> Option<DiscoverySectionResult> {
        let members = self.members(items);
        let mut section = compose_personalized_section(
            self.section_id(),
            DISCOVERY_WATCHED_SECTION_TYPE.to_string(),
            format!("Because you watched {}", self.title),
            members,
            DiscoveryRail::Watched(self),
            context,
            emitted_item_keys,
        )?;
        section.seed = Some(DiscoverySectionSeed {
            title_id: self.title_id.clone(),
            title: self.title.clone(),
            facet: self.facet.clone(),
        });
        Some(section)
    }
}

/// How many library titles led to `item`.
fn discovery_item_matched_title_count(item: &DiscoveryItemRecord) -> usize {
    usize::try_from(item.matched_subject_count)
        .unwrap_or(0)
        .max(item.matched_subjects.len())
}

/// The watched rails of a home, latest play first. A seed whose titles do not
/// fill a rail claims nothing and the next one is tried.
pub(super) fn watched_section_results(
    items: &[DiscoveryItemRecord],
    seeds: &[DiscoveryWatchedSeed],
    context: &DiscoveryRailContext<'_>,
    emitted_item_keys: &mut HashSet<String>,
) -> Vec<DiscoverySectionResult> {
    let mut sections = Vec::new();
    for seed in seeds {
        if sections.len() >= DISCOVERY_WATCHED_RAIL_MAX {
            break;
        }
        sections.extend(seed.compose(items, context, emitted_item_keys));
    }
    sections
}

/// The shelf a watched rail's own page is read from: the home's watched rails
/// or, once newer plays have pushed this seed off the home, its rail alone, so
/// a page opened before the last play still lists what it did.
pub(super) fn watched_section_page_shelf(
    seed: &DiscoveryWatchedSeed,
    items: &[DiscoveryItemRecord],
    seeds: &[DiscoveryWatchedSeed],
    context: &DiscoveryRailContext<'_>,
    claimed_item_keys: &HashSet<String>,
) -> Vec<DiscoverySectionResult> {
    let shelf = watched_section_results(items, seeds, context, &mut claimed_item_keys.clone());
    let section_id = seed.section_id();
    if shelf.iter().any(|section| section.section_id == section_id) {
        return shelf;
    }
    seed.compose(items, context, &mut claimed_item_keys.clone())
        .into_iter()
        .collect()
}

/// The subjects the context submitted for each library title.
pub(super) fn submitted_subjects_by_title_id(
    submitted_subjects: &[DiscoverySubmittedSubjectRecord],
) -> HashMap<&str, Vec<&DiscoverySubmittedSubjectRecord>> {
    let mut subjects_by_title_id = HashMap::<&str, Vec<_>>::new();
    for subject in submitted_subjects {
        if let Some(title_id) = subject.title_id.as_deref() {
            subjects_by_title_id
                .entry(title_id)
                .or_default()
                .push(subject);
        }
    }
    subjects_by_title_id
}

fn submitted_title_name<'a>(subjects: &[&'a DiscoverySubmittedSubjectRecord]) -> Option<&'a str> {
    subjects.iter().find_map(|subject| {
        subject
            .display_title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
    })
}

/// The `seeds` that name one of the `sections` a home shows.
pub(super) fn shown_watched_seeds<'a>(
    seeds: &'a [DiscoveryWatchedSeed],
    sections: &[DiscoverySectionResult],
) -> Vec<&'a DiscoveryWatchedSeed> {
    seeds
        .iter()
        .filter(|seed| {
            sections
                .iter()
                .filter_map(|section| section.seed.as_ref())
                .any(|shown| shown.title_id == seed.title_id)
        })
        .collect()
}

/// The seeds in `history` (latest play first): titles played lately enough
/// that the context submitted from a library the viewer may read, with a
/// name, in a facet the answer shows.
pub(super) fn watched_seeds_from_history(
    history: &[ViewerTitleHistory],
    submitted_subjects: &[DiscoverySubmittedSubjectRecord],
    presentation: &DiscoveryPresentation,
    now: DateTime<Utc>,
) -> Vec<DiscoveryWatchedSeed> {
    let Some(since) =
        now.checked_sub_signed(chrono::Duration::days(DISCOVERY_WATCHED_SEED_MAX_AGE_DAYS))
    else {
        return Vec::new();
    };
    let subjects_by_title_id = submitted_subjects_by_title_id(submitted_subjects);
    history
        .iter()
        .filter(|title| title.last_played_at.is_some_and(|played| played >= since))
        .take(DISCOVERY_WATCHED_SEED_LOOKBACK)
        .filter_map(|play| {
            let subjects = subjects_by_title_id.get(play.title_id.as_str())?;
            let title = submitted_title_name(subjects)?;
            let facet = subjects
                .iter()
                .find_map(|subject| MediaFacet::parse(subject.library_facet.as_deref()?))
                .filter(|facet| presentation.shows_facet(facet))?;
            Some(DiscoveryWatchedSeed {
                title: title.to_string(),
                facet,
                subject_keys: subjects
                    .iter()
                    .map(|subject| subject.subject_key.clone())
                    .collect(),
                title_id: play.title_id.clone(),
            })
        })
        .collect()
}

impl AppUseCase {
    /// What `actor` watched over the last year and marked as a favourite,
    /// latest play first. One read serves everything the shelf derives from
    /// the viewer's own history. It is skipped when the context submitted
    /// nothing the viewer may read, since no title could then be matched.
    ///
    /// The history only improves the shelf, so an unreadable one counts as
    /// empty and never fails the page around it.
    pub(super) async fn discovery_viewer_history(
        &self,
        actor: &User,
        submitted_subjects: &[DiscoverySubmittedSubjectRecord],
        now: DateTime<Utc>,
    ) -> Vec<ViewerTitleHistory> {
        let Some(since) =
            now.checked_sub_signed(chrono::Duration::days(DISCOVERY_VIEWER_HISTORY_DAYS))
        else {
            return Vec::new();
        };
        if submitted_subjects.is_empty() {
            return Vec::new();
        }
        match self
            .services
            .integrations
            .media_server_signals
            .viewer_title_history(&actor.id, since, DISCOVERY_VIEWER_HISTORY_TITLES)
            .await
        {
            Ok(history) => history,
            Err(error) => {
                warn!(%error, "watch history unreadable, discovery is composed without it");
                Vec::new()
            }
        }
    }

    /// The titles in the viewer's `history` that the context can recommend
    /// from, latest play first. `submitted_subjects` must already be limited
    /// to the libraries the viewer may read.
    pub(super) fn discovery_watched_seeds(
        &self,
        history: &[ViewerTitleHistory],
        submitted_subjects: &[DiscoverySubmittedSubjectRecord],
        presentation: &DiscoveryPresentation,
        now: DateTime<Utc>,
    ) -> Vec<DiscoveryWatchedSeed> {
        watched_seeds_from_history(history, submitted_subjects, presentation, now)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "watched_tests.rs"]
mod tests;
