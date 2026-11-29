//! Original language is a taste the library states by what it owns.
//!
//! A library of English and French films has said nothing in favour of Korean
//! dramas, however well rated they are. The profile counts owned titles per
//! original language, separately for movies, series and anime, and a pool item
//! in a language the library holds little or none of loses its standing:
//! popularity and ratings alone no longer carry it into a personalized rail,
//! and on a public chart rail it moves to the end. It is never removed for its
//! language, and a real relation edge to something the library owns always
//! outranks the profile.
//!
//! Anime is judged on its own. An anime film in a movie library counts toward
//! the anime profile, not the movie one, so a library of Japanese anime does
//! not vouch for Japanese live action, and the reverse.

use super::*;
use crate::audio_requirements::known_original_language;
use std::collections::BTreeMap;

/// Fewest owned titles with a known original language a bucket needs before
/// its languages count. Below it the bucket has no profile and nothing judged
/// in it is demoted, so a small or new library is never steered by a handful
/// of titles.
pub(super) const DISCOVERY_LANGUAGE_PROFILE_MIN_TITLES: usize = 20;

/// Share of a bucket's known-language owned titles that a language needs for
/// the library to count as holding it.
pub(super) const DISCOVERY_LANGUAGE_HELD_MIN_SHARE: f64 = 0.05;

/// Fewest owned titles in a language for the library to count as holding it,
/// whatever its share. One stray title is not a taste.
pub(super) const DISCOVERY_LANGUAGE_HELD_MIN_TITLES: usize = 2;

/// What a title's language is judged against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum DiscoveryLanguageBucket {
    Movie,
    Series,
    Anime,
}

/// Owned titles per original language in one bucket.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DiscoveryLanguageCounts {
    /// Owned titles whose original language is known.
    known: usize,
    by_language: BTreeMap<String, usize>,
}

/// Owned titles per original language, per bucket. Built once per pass with
/// the rest of the affinity profile; it holds one counter per language, never
/// a row per title.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DiscoveryLibraryLanguageProfile {
    buckets: BTreeMap<DiscoveryLanguageBucket, DiscoveryLanguageCounts>,
}

impl DiscoveryLibraryLanguageProfile {
    pub(super) fn from_affinity_titles(titles: &[crate::DiscoveryAffinityTitle]) -> Self {
        let mut profile = Self::default();
        for title in titles {
            let medium = discovery_medium_from_genres(
                &title.facet,
                title
                    .canonical_tags
                    .iter()
                    .filter(|tag| tag.category.eq_ignore_ascii_case("genre"))
                    .map(|tag| tag.name.as_str()),
            );
            profile.add(
                discovery_owned_language_bucket(&title.facet, medium),
                known_original_language(title.language.as_deref(), title.country.as_deref()),
            );
        }
        profile
    }

    pub(super) fn add(&mut self, bucket: DiscoveryLanguageBucket, language: Option<String>) {
        let Some(language) = language else {
            return;
        };
        let counts = self.buckets.entry(bucket).or_default();
        counts.known += 1;
        *counts.by_language.entry(language).or_default() += 1;
    }

    /// Whether the library holds `language` in `bucket`, or `None` when the
    /// bucket has too few known-language titles to have a profile.
    pub(super) fn holds(&self, bucket: DiscoveryLanguageBucket, language: &str) -> Option<bool> {
        let counts = self.buckets.get(&bucket)?;
        if counts.known < DISCOVERY_LANGUAGE_PROFILE_MIN_TITLES {
            return None;
        }
        let owned = counts
            .by_language
            .get(language)
            .copied()
            .unwrap_or_default();
        Some(
            owned >= DISCOVERY_LANGUAGE_HELD_MIN_TITLES
                && owned as f64 / counts.known as f64 >= DISCOVERY_LANGUAGE_HELD_MIN_SHARE,
        )
    }

    /// Whether the item is in a language its bucket's profile does not hold.
    /// An item of unknown language or kind, or judged in a bucket with no
    /// profile, is never out of profile.
    pub(super) fn item_is_out_of_profile(&self, item: &DiscoveryItemRecord) -> bool {
        let Some(bucket) = discovery_item_language_bucket(item) else {
            return false;
        };
        let Some(language) = discovery_item_original_language(item) else {
            return false;
        };
        self.holds(bucket, &language) == Some(false)
    }
}

/// The bucket an owned title counts toward: anime by medium first, so an anime
/// film in a movie library counts as anime, then the title's facet.
pub(super) fn discovery_owned_language_bucket(
    facet: &MediaFacet,
    medium: DiscoveryMedium,
) -> DiscoveryLanguageBucket {
    if medium == DiscoveryMedium::Anime {
        return DiscoveryLanguageBucket::Anime;
    }
    match facet {
        MediaFacet::Series => DiscoveryLanguageBucket::Series,
        MediaFacet::Anime => DiscoveryLanguageBucket::Anime,
        _ => DiscoveryLanguageBucket::Movie,
    }
}

/// The bucket a pool item is judged in: anime by the medium classifier first,
/// then the item's media kind. `None` for an item of unknown kind.
pub(super) fn discovery_item_language_bucket(
    item: &DiscoveryItemRecord,
) -> Option<DiscoveryLanguageBucket> {
    if discovery_item_medium(item) == DiscoveryMedium::Anime {
        return Some(DiscoveryLanguageBucket::Anime);
    }
    match discovery_item_media_kind(item)? {
        "movie" => Some(DiscoveryLanguageBucket::Movie),
        "series" => Some(DiscoveryLanguageBucket::Series),
        "anime" => Some(DiscoveryLanguageBucket::Anime),
        _ => None,
    }
}

/// The item's original language as SMG reported it, else the one its origin
/// country implies.
pub(super) fn discovery_item_original_language(item: &DiscoveryItemRecord) -> Option<String> {
    known_original_language(
        item.original_language.as_deref(),
        item.origin_country.as_deref(),
    )
}

/// Whether the library's language profile takes the item's standing away: it
/// is out of profile and no real relation edge vouches for it.
pub(super) fn discovery_item_loses_language_standing(
    item: &DiscoveryItemRecord,
    profile: &DiscoveryLibraryLanguageProfile,
) -> bool {
    !discovery_item_has_edge_evidence(item) && profile.item_is_out_of_profile(item)
}

/// Moves items that lose their language standing to the end of a public rail,
/// keeping the order within each group. Nothing is removed.
pub(super) fn demote_out_of_profile_items(
    items: &mut Vec<DiscoveryItemRecord>,
    profile: &DiscoveryLibraryLanguageProfile,
) {
    if profile.buckets.is_empty()
        || !items
            .iter()
            .any(|item| discovery_item_loses_language_standing(item, profile))
    {
        return;
    }
    let (kept, demoted): (Vec<_>, Vec<_>) = std::mem::take(items)
        .into_iter()
        .partition(|item| !discovery_item_loses_language_standing(item, profile));
    items.extend(kept);
    items.extend(demoted);
}
