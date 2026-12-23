use scryer_codec::json::{self, JsonError};
use serde::de::IgnoredAny;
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
pub struct StoredFacets {
    entries: Vec<StoredFacet>,
    /// The stored text, held only when it is not a list of names and so cannot
    /// be written back from `entries`.
    malformed: Option<String>,
}

/// One entry of a stored list, whatever it holds.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredEntry {
    Name(String),
    Other(IgnoredAny),
}

impl StoredFacets {
    /// Read entries in any letter case.
    pub fn read<T: Into<String>>(values: impl IntoIterator<Item = T>) -> Self {
        values.into_iter().map(StoredFacet::read).collect()
    }

    /// Read entries that count only in their canonical spelling.
    pub fn read_exact<T: Into<String>>(values: impl IntoIterator<Item = T>) -> Self {
        values.into_iter().map(StoredFacet::read_exact).collect()
    }

    /// Read a stored document entry by entry, in any letter case. An entry
    /// that is not a name counts as one this build cannot read, and so does a
    /// document that is not a list.
    pub fn from_json(text: &str) -> Self {
        let Ok(stored) = json::from_str::<Vec<StoredEntry>>(text) else {
            return Self::malformed(text);
        };
        let mut malformed = false;
        let entries = stored
            .into_iter()
            .map(|entry| match entry {
                StoredEntry::Name(name) => StoredFacet::read(name),
                StoredEntry::Other(_) => {
                    malformed = true;
                    StoredFacet::Unreadable(String::new())
                }
            })
            .collect();
        Self {
            entries,
            malformed: malformed.then(|| text.to_string()),
        }
    }

    /// Read a stored document whose entries count only in their canonical
    /// spelling. Anything but a list of names cannot be read at all.
    pub fn from_json_exact(text: &str) -> Self {
        json::from_str::<Vec<String>>(text).map_or_else(|_| Self::malformed(text), Self::read_exact)
    }

    fn malformed(text: &str) -> Self {
        Self {
            entries: vec![StoredFacet::Unreadable(String::new())],
            malformed: Some(text.to_string()),
        }
    }

    /// The document to store: the text it was read from when that cannot be
    /// written from the entries.
    pub fn to_json(&self) -> Result<String, JsonError> {
        match &self.malformed {
            Some(text) => Ok(text.clone()),
            None => json::to_string(self),
        }
    }

    /// Whether the stored document is something other than a list of names.
    pub fn is_malformed(&self) -> bool {
        self.malformed.is_some()
    }

    /// The list to store once a client submitted `submitted` for this one. A
    /// client is shown only the facets this build knows, so a submission that
    /// names the same ones says nothing about the entries it was not shown and
    /// this list stays as it is. Any other submission replaces it.
    pub fn updated_with(&self, submitted: Self) -> Self {
        let same_known = self.known().all(|facet| submitted.names(facet))
            && submitted.known().all(|facet| self.names(facet));
        if self.has_unreadable() && same_known {
            self.clone()
        } else {
            submitted
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, StoredFacet> {
        self.entries.iter()
    }

    pub fn push(&mut self, entry: StoredFacet) {
        self.entries.push(entry);
    }

    /// The facets this build knows.
    pub fn known(&self) -> impl Iterator<Item = &MediaFacet> {
        self.entries.iter().filter_map(StoredFacet::known)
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
        self.entries.iter().any(|entry| entry.known().is_none())
    }

    /// The stored form of the list.
    pub fn to_strings(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.as_str().to_string())
            .collect()
    }
}

impl IntoIterator for StoredFacets {
    type Item = StoredFacet;
    type IntoIter = std::vec::IntoIter<StoredFacet>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl FromIterator<StoredFacet> for StoredFacets {
    fn from_iter<I: IntoIterator<Item = StoredFacet>>(entries: I) -> Self {
        Self {
            entries: entries.into_iter().collect(),
            malformed: None,
        }
    }
}

impl FromIterator<MediaFacet> for StoredFacets {
    fn from_iter<I: IntoIterator<Item = MediaFacet>>(facets: I) -> Self {
        facets.into_iter().map(StoredFacet::Known).collect()
    }
}

impl Serialize for StoredFacets {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.entries.iter().map(StoredFacet::as_str))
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
    fn a_document_that_is_not_a_list_of_names_is_written_back_as_it_was_read() {
        for text in ["null", "x", "{\"a\":1}", "[\"movie\"", "[7]", "[null]"] {
            let facets = StoredFacets::from_json(text);
            assert!(facets.unreadable(), "{text}");
            assert_eq!(facets.to_json().unwrap(), text);
        }
        let mixed = StoredFacets::from_json("[\"movie\", 7]");
        assert!(mixed.names(&MediaFacet::Movie) && !mixed.unreadable());
        assert_eq!(mixed.to_json().unwrap(), "[\"movie\", 7]");
        let exact = StoredFacets::from_json_exact("[\"movie\", 7]");
        assert!(exact.unreadable() && exact.is_malformed());
        assert_eq!(exact.to_json().unwrap(), "[\"movie\", 7]");

        for text in ["[]", "[\"unknown\",\"movie\"]"] {
            let facets = StoredFacets::from_json(text);
            assert!(!facets.is_malformed());
            assert_eq!(facets.to_json().unwrap(), text);
        }
    }

    #[test]
    fn a_submission_replaces_the_list_only_when_it_names_other_facets() {
        let stored = StoredFacets::read(["unknown", "movie", "series"]);
        let same = StoredFacets::from_iter([MediaFacet::Series, MediaFacet::Movie]);
        assert_eq!(stored.updated_with(same), stored);
        for replacement in [
            StoredFacets::from_iter([MediaFacet::Movie]),
            StoredFacets::default(),
        ] {
            assert_eq!(stored.updated_with(replacement.clone()), replacement);
        }
        // An empty submission is no answer to a list nothing was shown of.
        let unreadable = StoredFacets::from_json("null");
        assert_eq!(unreadable.updated_with(StoredFacets::default()), unreadable);
        // A list this build reads whole takes the submission as it is.
        let known = StoredFacets::from_iter([MediaFacet::Movie, MediaFacet::Series]);
        let reordered = StoredFacets::from_iter([MediaFacet::Series, MediaFacet::Movie]);
        assert_eq!(known.updated_with(reordered.clone()), reordered);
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
