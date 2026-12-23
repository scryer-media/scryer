use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::MediaFacet;

/// One entry of a stored facet list.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StoredFacet {
    Known(MediaFacet),
    /// An entry this build cannot read, exactly as it is stored. It matches no
    /// title. Keeping it lets a build that knows the facet read it again.
    Unreadable(String),
}

impl StoredFacet {
    /// Read an entry in any letter case.
    pub fn read(value: impl Into<String>) -> Self {
        let value = value.into();
        match MediaFacet::parse(&value) {
            Some(facet) => Self::Known(facet),
            None => Self::Unreadable(value),
        }
    }

    /// Read an entry that counts only in its canonical spelling.
    pub fn read_exact(value: impl Into<String>) -> Self {
        let value = value.into();
        match MediaFacet::parse(&value).filter(|facet| facet.as_str() == value) {
            Some(facet) => Self::Known(facet),
            None => Self::Unreadable(value),
        }
    }

    /// The stored form of the entry.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(facet) => facet.as_str(),
            Self::Unreadable(value) => value,
        }
    }

    pub fn known(&self) -> Option<&MediaFacet> {
        match self {
            Self::Known(facet) => Some(facet),
            Self::Unreadable(_) => None,
        }
    }
}

/// The facets a setting is limited to, in the order they are stored. Entries
/// this build cannot read are kept and never widen the list: a list that holds
/// only such entries is not empty and covers no facet.
///
/// What an empty list means is up to its owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredFacets(Vec<StoredFacet>);

impl StoredFacets {
    /// Read entries in any letter case.
    pub fn read<T: Into<String>>(values: impl IntoIterator<Item = T>) -> Self {
        values.into_iter().map(StoredFacet::read).collect()
    }

    /// Read entries that count only in their canonical spelling.
    pub fn read_exact<T: Into<String>>(values: impl IntoIterator<Item = T>) -> Self {
        values.into_iter().map(StoredFacet::read_exact).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, StoredFacet> {
        self.0.iter()
    }

    pub fn push(&mut self, entry: StoredFacet) {
        self.0.push(entry);
    }

    /// The facets this build knows.
    pub fn known(&self) -> impl Iterator<Item = &MediaFacet> {
        self.0.iter().filter_map(StoredFacet::known)
    }

    /// Whether the list names `facet`.
    pub fn names(&self, facet: &MediaFacet) -> bool {
        self.known().any(|known| known == facet)
    }

    /// Whether the list names `facet` or is empty, for an owner whose empty
    /// list means every facet.
    pub fn is_empty_or_names(&self, facet: &MediaFacet) -> bool {
        self.is_empty() || self.names(facet)
    }

    /// Whether the list has entries and none of them can be read.
    pub fn unreadable(&self) -> bool {
        !self.is_empty() && self.known().next().is_none()
    }

    /// Whether any entry cannot be read.
    pub fn has_unreadable(&self) -> bool {
        self.0.iter().any(|entry| entry.known().is_none())
    }

    /// The stored form of the list.
    pub fn to_strings(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|entry| entry.as_str().to_string())
            .collect()
    }
}

impl IntoIterator for StoredFacets {
    type Item = StoredFacet;
    type IntoIter = std::vec::IntoIter<StoredFacet>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl FromIterator<StoredFacet> for StoredFacets {
    fn from_iter<I: IntoIterator<Item = StoredFacet>>(entries: I) -> Self {
        Self(entries.into_iter().collect())
    }
}

impl FromIterator<MediaFacet> for StoredFacets {
    fn from_iter<I: IntoIterator<Item = MediaFacet>>(facets: I) -> Self {
        facets.into_iter().map(StoredFacet::Known).collect()
    }
}

impl Serialize for StoredFacets {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(StoredFacet::as_str))
    }
}

impl<'de> Deserialize<'de> for StoredFacets {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<String>::deserialize(deserializer).map(Self::read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_list_round_trips_with_entries_this_build_does_not_know() {
        let stored = ["unknown", "movie", " Series", "anime"];
        let facets = StoredFacets::read(stored);
        assert_eq!(facets.to_strings(), stored);
        assert_eq!(StoredFacets::read(facets.to_strings()), facets);
        assert_eq!(
            facets.known().collect::<Vec<_>>(),
            [&MediaFacet::Movie, &MediaFacet::Anime]
        );
        assert!(facets.has_unreadable());
        assert!(!facets.unreadable());
        assert!(facets.names(&MediaFacet::Movie));
        assert!(!facets.names(&MediaFacet::Series));
    }

    #[test]
    fn a_list_without_a_readable_entry_covers_nothing() {
        let unreadable = StoredFacets::read(["unknown"]);
        assert!(unreadable.unreadable());
        let empty = StoredFacets::default();
        assert!(!empty.unreadable());
        for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
            assert!(!unreadable.is_empty_or_names(&facet));
            assert!(empty.is_empty_or_names(&facet));
            assert!(!empty.names(&facet));
        }
    }

    #[test]
    fn letter_case_is_read_only_where_the_owner_allows_it() {
        assert_eq!(
            StoredFacets::read(["Movie"]),
            StoredFacets::from_iter([MediaFacet::Movie])
        );
        let exact = StoredFacets::read_exact(["Movie", "anime"]);
        assert_eq!(exact.to_strings(), ["Movie", "anime"]);
        assert!(!exact.names(&MediaFacet::Movie));
        assert!(exact.names(&MediaFacet::Anime));
    }
}
