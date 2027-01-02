//! What the signed-in viewer's own watching says about each card: how strongly
//! it follows from titles they finished, and so how far their rails lift it.
//!
//! Everything here is a ranking signal. It scales the relevance score the
//! gateway gave a card, inside fixed bounds, and never reserves a place, never
//! removes a card and never brings one past the evidence floor. The inputs are
//! one viewer's, are read per request and are kept nowhere. They are never
//! sent to the metadata gateway and never logged.

use super::*;
use crate::ports::ViewerTitleHistory;

/// A play this recent, in days, counts in full.
const DISCOVERY_TASTE_RECENT_DAYS: i64 = 30;
/// A play this old, in days, or older counts [`DISCOVERY_TASTE_OLDEST_WEIGHT`].
const DISCOVERY_TASTE_OLDEST_DAYS: i64 = 365;
const DISCOVERY_TASTE_OLDEST_WEIGHT: f64 = 0.25;
/// A favourite, or a series finished to at least
/// [`DISCOVERY_TASTE_FINISHED_SHARE`] of its aired episodes.
const DISCOVERY_TASTE_LOVED_MULTIPLIER: f64 = 1.5;
const DISCOVERY_TASTE_FINISHED_SHARE: f64 = 0.9;
/// A movie watched more than once.
const DISCOVERY_TASTE_REWATCHED_MULTIPLIER: f64 = 1.25;
/// A series left before [`DISCOVERY_TASTE_ABANDONED_SHARE`] of its aired
/// episodes, and not played for [`DISCOVERY_TASTE_ABANDONED_DAYS`]. Leaving a
/// series is inferred, never stated, so it only makes the lift smaller.
const DISCOVERY_TASTE_ABANDONED_MULTIPLIER: f64 = 0.4;
const DISCOVERY_TASTE_ABANDONED_SHARE: f64 = 0.5;
const DISCOVERY_TASTE_ABANDONED_DAYS: i64 = 90;

/// What the watched titles behind a card's strongest one add: this share of
/// their weights, up to the cap, so matching many titles is not a win by
/// count alone.
const DISCOVERY_TASTE_OTHER_TITLES_SHARE: f64 = 0.1;
const DISCOVERY_TASTE_OTHER_TITLES_CAP: f64 = 0.25;

/// The strength that earns the whole watched lift: a favourite played lately.
const DISCOVERY_TASTE_FULL_STRENGTH: f64 = 1.5;
const DISCOVERY_TASTE_WATCHED_LIFT: f64 = 0.25;

/// An unowned series the viewer has already seen part of.
const DISCOVERY_TASTE_PARTLY_WATCHED_DROP: f64 = 0.15;
/// A card of the same collection as a title the viewer dismissed.
const DISCOVERY_TASTE_DISMISSED_COLLECTION_DROP: f64 = 0.25;
/// A card sharing a theme, or only a genre, that at least
/// [`DISCOVERY_TASTE_REPEATED_TERM_TITLES`] dismissed titles share.
const DISCOVERY_TASTE_DISMISSED_THEME_DROP: f64 = 0.1;
const DISCOVERY_TASTE_DISMISSED_GENRE_DROP: f64 = 0.05;
const DISCOVERY_TASTE_REPEATED_TERM_TITLES: usize = 2;

/// A card that continues a title the viewer played, on top of the watched
/// lift. The stored relation does not say which matched title it belongs to,
/// so it is certain only when a card matched that one title and nothing else.
const DISCOVERY_TASTE_CONTINUES_LIFT: f64 = 0.25;
const DISCOVERY_TASTE_MAY_CONTINUE_LIFT: f64 = 0.1;

/// The bounds of every factor. Only a continuation may pass the first upper
/// bound, and only up to the second.
const DISCOVERY_TASTE_FACTOR_MIN: f64 = 0.75;
const DISCOVERY_TASTE_FACTOR_MAX: f64 = 1.25;
const DISCOVERY_TASTE_CONTINUES_FACTOR_MAX: f64 = 1.4;

/// Series whose aired episodes are counted, the latest played first.
const DISCOVERY_TASTE_SERIES_LOOKBACK: usize = 60;

/// One title of the viewer's history as the context knows it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DiscoveryWatchedTitle {
    /// The keys the context submitted the title under.
    pub(super) subject_keys: HashSet<String>,
    pub(super) weight: f64,
    /// Played inside the window, rather than only marked a favourite.
    pub(super) was_played: bool,
}

/// A title the viewer said they are not interested in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DiscoveryDismissedTitle {
    pub(super) facet: MediaFacet,
    pub(super) collection_id: Option<String>,
    pub(super) themes: Vec<String>,
    pub(super) genres: Vec<String>,
}

/// Everything about one viewer that moves a card. Each part is empty until
/// something is known, and an empty part moves nothing.
#[derive(Clone, Debug, Default)]
pub(super) struct DiscoveryViewerTasteInputs {
    pub(super) watched: Vec<DiscoveryWatchedTitle>,
    /// Lower-case identity keys of series outside the library the viewer
    /// partly watched.
    pub(super) partly_watched_series: HashSet<String>,
    pub(super) dismissed: Vec<DiscoveryDismissedTitle>,
}

impl DiscoveryViewerTasteInputs {
    fn is_empty(&self) -> bool {
        self.watched.is_empty()
            && self.partly_watched_series.is_empty()
            && self.dismissed.is_empty()
    }
}

/// The viewer's taste applied to one pool of cards, worked out once per card.
/// The default moves nothing.
#[derive(Clone, Debug, Default)]
pub(super) struct DiscoveryViewerTaste {
    /// By item id. A card nothing is known about has no entry.
    cards: HashMap<String, DiscoveryCardTaste>,
}

#[derive(Clone, Debug, PartialEq)]
struct DiscoveryCardTaste {
    factor: f64,
    /// Strength of the watched titles the card matched, 0 for none.
    watched_strength: f64,
}

impl DiscoveryViewerTaste {
    pub(super) fn for_items<'a>(
        items: impl IntoIterator<Item = &'a DiscoveryItemRecord>,
        candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
        inputs: &DiscoveryViewerTasteInputs,
    ) -> Self {
        if inputs.is_empty() {
            return Self::default();
        }
        let mut watched_by_subject_key = HashMap::<&str, Vec<usize>>::new();
        for (index, title) in inputs.watched.iter().enumerate() {
            for key in &title.subject_keys {
                watched_by_subject_key
                    .entry(key.as_str())
                    .or_default()
                    .push(index);
            }
        }
        let dismissed = DiscoveryDismissedAffinity::from_titles(&inputs.dismissed);
        let cards = items
            .into_iter()
            .filter_map(|item| {
                let matched = item
                    .matched_subjects
                    .iter()
                    .filter_map(|subject| watched_by_subject_key.get(subject.key.as_str()))
                    .flatten()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .filter_map(|index| inputs.watched.get(index))
                    .collect::<Vec<_>>();
                let strength = watched_strength(matched.iter().map(|title| title.weight));
                let continues = continuation_lift(
                    item,
                    candidates_by_id
                        .get(&item.id)
                        .map_or(&[], |candidate| candidate.relation_kinds.as_slice()),
                    &matched,
                );
                let mut drop = dismissed.drop_for(item);
                if !inputs.partly_watched_series.is_empty()
                    && inputs.partly_watched_series.contains(
                        &discovery_item_identity_key(item)
                            .trim()
                            .to_ascii_lowercase(),
                    )
                {
                    drop += DISCOVERY_TASTE_PARTLY_WATCHED_DROP;
                }
                let card = DiscoveryCardTaste {
                    factor: viewer_factor(strength, continues, drop),
                    watched_strength: strength,
                };
                (card.factor != 1.0 || card.watched_strength > 0.0).then(|| (item.id.clone(), card))
            })
            .collect();
        Self { cards }
    }

    fn factor(&self, item: &DiscoveryItemRecord) -> f64 {
        self.cards.get(&item.id).map_or(1.0, |card| card.factor)
    }

    /// How strongly the titles the viewer watched lead to the card, 0 when
    /// none does.
    pub(super) fn watched_strength(&self, item: &DiscoveryItemRecord) -> f64 {
        self.cards
            .get(&item.id)
            .map_or(0.0, |card| card.watched_strength)
    }

    /// The relevance score the viewer's rails order by. A card without a
    /// positive score has no relevance to scale and keeps what it has.
    pub(super) fn weighted_score(&self, item: &DiscoveryItemRecord) -> Option<f64> {
        item.recommendation_score.map(|score| {
            if score.is_finite() && score > 0.0 {
                score * self.factor(item)
            } else {
                score
            }
        })
    }
}

/// How much one title of the viewer's history counts. `aired_episodes` is
/// known only for the series the shelf asked about.
fn watched_title_weight(
    title: &ViewerTitleHistory,
    aired_episodes: Option<i64>,
    now: DateTime<Utc>,
) -> f64 {
    let days_since_play = title
        .last_played_at
        .map(|played| now.signed_duration_since(played).num_days().max(0));
    let mut weight = recency_weight(days_since_play);
    let finished_share = aired_episodes
        .filter(|aired| *aired > 0 && title.finished_episodes > 0)
        .map(|aired| title.finished_episodes as f64 / aired as f64);
    if title.is_favorite
        || finished_share.is_some_and(|share| share >= DISCOVERY_TASTE_FINISHED_SHARE)
    {
        weight *= DISCOVERY_TASTE_LOVED_MULTIPLIER;
    }
    if title.movie_play_count > 1 {
        weight *= DISCOVERY_TASTE_REWATCHED_MULTIPLIER;
    }
    // With no play inside the window the last one is older than the window.
    let is_stale = days_since_play.is_none_or(|days| days > DISCOVERY_TASTE_ABANDONED_DAYS);
    if is_stale && finished_share.is_some_and(|share| share < DISCOVERY_TASTE_ABANDONED_SHARE) {
        weight *= DISCOVERY_TASTE_ABANDONED_MULTIPLIER;
    }
    weight
}

/// Full weight for a recent play, falling evenly to the oldest weight.
pub(super) fn recency_weight(days_since_play: Option<i64>) -> f64 {
    let Some(days) = days_since_play else {
        return DISCOVERY_TASTE_OLDEST_WEIGHT;
    };
    if days <= DISCOVERY_TASTE_RECENT_DAYS {
        return 1.0;
    }
    if days >= DISCOVERY_TASTE_OLDEST_DAYS {
        return DISCOVERY_TASTE_OLDEST_WEIGHT;
    }
    let elapsed = (days - DISCOVERY_TASTE_RECENT_DAYS) as f64
        / (DISCOVERY_TASTE_OLDEST_DAYS - DISCOVERY_TASTE_RECENT_DAYS) as f64;
    1.0 - elapsed * (1.0 - DISCOVERY_TASTE_OLDEST_WEIGHT)
}

/// The strength of a card matched to watched titles of these weights: the
/// strongest one, plus a small, capped share of the rest.
fn watched_strength(weights: impl Iterator<Item = f64>) -> f64 {
    let (strongest, total) = weights.fold((0.0_f64, 0.0_f64), |(strongest, total), weight| {
        (strongest.max(weight), total + weight)
    });
    strongest
        + ((total - strongest).max(0.0) * DISCOVERY_TASTE_OTHER_TITLES_SHARE)
            .min(DISCOVERY_TASTE_OTHER_TITLES_CAP)
}

/// What a card gains for continuing one of the watched titles it `matched`:
/// the next film of a collection, or a sequel. A card that is also a prequel
/// of something it matched may come before the watched title, so it gains
/// nothing. Sharing a collection id alone proves no link to a matched title.
fn continuation_lift(
    item: &DiscoveryItemRecord,
    relation_kinds: &[DiscoveryRelationKind],
    matched: &[&DiscoveryWatchedTitle],
) -> f64 {
    let has = |kind| relation_kinds.contains(&kind);
    let in_collection = has(DiscoveryRelationKind::Collection)
        && item
            .tmdb_collection_id
            .as_deref()
            .is_some_and(|id| !id.trim().is_empty());
    if has(DiscoveryRelationKind::Prequel) || !(in_collection || has(DiscoveryRelationKind::Sequel))
    {
        return 0.0;
    }
    matched
        .iter()
        .filter(|title| title.was_played)
        .map(|title| {
            let is_only_match = item
                .matched_subjects
                .iter()
                .all(|subject| title.subject_keys.contains(&subject.key));
            let lift = if is_only_match {
                DISCOVERY_TASTE_CONTINUES_LIFT
            } else {
                DISCOVERY_TASTE_MAY_CONTINUE_LIFT
            };
            lift * title.weight.min(1.0)
        })
        .fold(0.0, f64::max)
}

/// What a card's relevance is multiplied by: exactly 1.0 when nothing is
/// known about it, and never outside the bounds.
fn viewer_factor(watched_strength: f64, continues: f64, drop: f64) -> f64 {
    let lift =
        DISCOVERY_TASTE_WATCHED_LIFT * (watched_strength / DISCOVERY_TASTE_FULL_STRENGTH).min(1.0);
    let max = if continues > 0.0 {
        DISCOVERY_TASTE_CONTINUES_FACTOR_MAX
    } else {
        DISCOVERY_TASTE_FACTOR_MAX
    };
    (1.0 + lift + continues - drop).clamp(DISCOVERY_TASTE_FACTOR_MIN, max)
}

/// A theme or genre inside one facet: affinity tags mean different things in
/// different facets, so the same words in another facet are another term.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DiscoveryTasteTerm {
    facet: MediaFacet,
    family: DiscoveryRailLabelFamily,
    key: String,
}

impl DiscoveryTasteTerm {
    fn new(facet: &MediaFacet, family: DiscoveryRailLabelFamily, label: &str) -> Option<Self> {
        let key = normalize_discovery_affinity_key(label);
        (!key.is_empty()).then(|| Self {
            facet: facet.clone(),
            family,
            key,
        })
    }
}

/// What the dismissed titles have in common with other cards. One dismissed
/// drama says nothing about dramas, so a term counts only once it repeats.
#[derive(Debug, Default)]
struct DiscoveryDismissedAffinity {
    collection_ids: HashSet<String>,
    repeated_terms: HashSet<DiscoveryTasteTerm>,
}

impl DiscoveryDismissedAffinity {
    fn from_titles(titles: &[DiscoveryDismissedTitle]) -> Self {
        let mut titles_by_term = HashMap::<DiscoveryTasteTerm, usize>::new();
        for title in titles {
            let labelled = |family, labels: &[String]| {
                labels
                    .iter()
                    .filter_map(|label| DiscoveryTasteTerm::new(&title.facet, family, label))
                    .collect::<Vec<_>>()
            };
            let terms = labelled(DiscoveryRailLabelFamily::Theme, &title.themes)
                .into_iter()
                .chain(labelled(DiscoveryRailLabelFamily::Genre, &title.genres))
                .collect::<HashSet<_>>();
            for term in terms {
                *titles_by_term.entry(term).or_default() += 1;
            }
        }
        Self {
            collection_ids: titles
                .iter()
                .filter_map(|title| title.collection_id.as_deref())
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_string)
                .collect(),
            repeated_terms: titles_by_term
                .into_iter()
                .filter(|(_, count)| *count >= DISCOVERY_TASTE_REPEATED_TERM_TITLES)
                .map(|(term, _)| term)
                .collect(),
        }
    }

    /// How far a card drops for resembling the dismissed titles: once, for the
    /// closest resemblance.
    fn drop_for(&self, item: &DiscoveryItemRecord) -> f64 {
        if item
            .tmdb_collection_id
            .as_deref()
            .is_some_and(|id| self.collection_ids.contains(id.trim()))
        {
            return DISCOVERY_TASTE_DISMISSED_COLLECTION_DROP;
        }
        if self.repeated_terms.is_empty() {
            return 0.0;
        }
        let Some(facet) = discovery_item_media_kind(item).and_then(MediaFacet::parse) else {
            return 0.0;
        };
        let shares = |family, kind| {
            discovery_item_canonical_facet_labels(item, kind)
                .iter()
                .filter_map(|label| DiscoveryTasteTerm::new(&facet, family, label))
                .any(|term| self.repeated_terms.contains(&term))
        };
        if shares(DiscoveryRailLabelFamily::Theme, "theme") {
            DISCOVERY_TASTE_DISMISSED_THEME_DROP
        } else if shares(DiscoveryRailLabelFamily::Genre, "genre") {
            DISCOVERY_TASTE_DISMISSED_GENRE_DROP
        } else {
            0.0
        }
    }
}

/// The titles in `history` that the context submitted from a library the
/// viewer may read, weighted as of `now`.
fn weighted_watched_titles(
    history: &[ViewerTitleHistory],
    aired_episodes: &HashMap<String, i64>,
    submitted_subjects: &[DiscoverySubmittedSubjectRecord],
    now: DateTime<Utc>,
) -> Vec<DiscoveryWatchedTitle> {
    let subjects_by_title_id = submitted_subjects_by_title_id(submitted_subjects);
    history
        .iter()
        .filter_map(|title| {
            let subjects = subjects_by_title_id.get(title.title_id.as_str())?;
            Some(DiscoveryWatchedTitle {
                subject_keys: subjects
                    .iter()
                    .map(|subject| subject.subject_key.clone())
                    .collect(),
                weight: watched_title_weight(
                    title,
                    aired_episodes.get(&title.title_id).copied(),
                    now,
                ),
                was_played: title.last_played_at.is_some(),
            })
        })
        .collect()
}

impl AppUseCase {
    /// What the viewer's `history`, the series in `exclusions` they partly
    /// watched and the titles they `dismissed` contribute to their taste, or
    /// nothing while the weighting is switched off. `submitted_subjects` must
    /// already be limited to the libraries the viewer may read.
    pub(super) async fn discovery_viewer_taste_inputs(
        &self,
        history: &[ViewerTitleHistory],
        submitted_subjects: &[DiscoverySubmittedSubjectRecord],
        exclusions: &DiscoveryViewerExclusions,
        dismissed: Vec<DiscoveryDismissedTitle>,
        settings: DiscoveryRailCompositionSettings,
        now: DateTime<Utc>,
    ) -> DiscoveryViewerTasteInputs {
        if !settings.viewer_weighting {
            return DiscoveryViewerTasteInputs::default();
        }
        DiscoveryViewerTasteInputs {
            watched: self
                .discovery_weighted_watched_titles(history, submitted_subjects, now)
                .await,
            partly_watched_series: exclusions.partly_watched_series(),
            dismissed,
        }
    }

    /// The titles in `history` weighted as of `now`: by recency, and for a
    /// series by how much of what aired the viewer finished.
    async fn discovery_weighted_watched_titles(
        &self,
        history: &[ViewerTitleHistory],
        submitted_subjects: &[DiscoverySubmittedSubjectRecord],
        now: DateTime<Utc>,
    ) -> Vec<DiscoveryWatchedTitle> {
        if history.is_empty() {
            return Vec::new();
        }
        // Chosen before anything about the pool is known, so the home and a
        // section page, whose pools differ in depth, ask about the same series.
        let series_ids = history
            .iter()
            .filter(|title| title.finished_episodes > 0)
            .take(DISCOVERY_TASTE_SERIES_LOOKBACK)
            .map(|title| title.title_id.clone())
            .collect::<Vec<_>>();
        let aired_episodes = if series_ids.is_empty() {
            HashMap::new()
        } else {
            match self
                .services
                .catalog
                .titles
                .list_title_aired_episode_counts(&series_ids, now.date_naive())
                .await
            {
                Ok(counts) => counts.into_iter().collect(),
                Err(error) => {
                    warn!(
                        %error,
                        "aired episode counts unreadable, discovery weighs watched series by recency alone"
                    );
                    HashMap::new()
                }
            }
        };
        weighted_watched_titles(history, &aired_episodes, submitted_subjects, now)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "viewer_taste_tests.rs"]
mod tests;
