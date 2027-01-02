//! Word search over the operation catalog and the schema's root fields.
//!
//! A [`TermIndex`] maps each word of a document's text to the documents that
//! hold it, with the weight of the best place it appears. Each index is built
//! once per process, the catalog's at startup and the schema's with the
//! schema index, and never per call. Its size follows the catalog and the
//! schema, both fixed for the life of the binary; nothing is added after it
//! is built.

use std::collections::{BTreeMap, HashMap};

/// Characters of a search query.
pub(crate) const QUERY_MAX_CHARS: usize = 200;

/// Distinct words of a query that are searched; later ones are ignored.
const QUERY_MAX_TERMS: usize = 12;

/// Rows one search returns at most.
pub(crate) const RESULT_LIMIT: usize = 10;

/// The shortest query word also matched as a prefix of longer words.
const PREFIX_MIN_CHARS: usize = 3;

/// Words that say nothing about which operation is meant.
const STOP_WORDS: &[&str] = &[
    "a", "all", "an", "and", "are", "by", "do", "for", "from", "get", "how", "in", "is", "it",
    "me", "my", "of", "on", "or", "the", "to", "what", "which", "with",
];

/// Where a word appears in a document, from most to least telling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// The operation or root field name.
    Name,
    /// A root field the operation selects.
    RootField,
    /// A variable or argument name.
    Variable,
    /// The one-line purpose or the field's description.
    Purpose,
    /// The rest of the operation's comment.
    Note,
}

impl Place {
    fn weight(self) -> u16 {
        match self {
            Self::Name => 6,
            Self::RootField => 5,
            Self::Variable => 3,
            Self::Purpose => 3,
            Self::Note => 1,
        }
    }
}

#[derive(Clone, Copy)]
struct Posting {
    document: u32,
    weight: u16,
}

#[derive(Default)]
pub(crate) struct TermIndex {
    postings: BTreeMap<String, Vec<Posting>>,
    /// The last document added; documents are added in increasing order.
    last: Option<u32>,
}

impl TermIndex {
    /// Adds the words of `text` to `document`. Documents are added in
    /// increasing order, each one whole before the next.
    pub(crate) fn add(&mut self, document: u32, text: &str, place: Place) {
        debug_assert!(self.last.is_none_or(|last| last <= document));
        self.last = Some(document);
        let weight = place.weight();
        for term in terms(text) {
            let list = self.postings.entry(term).or_default();
            match list.last_mut() {
                Some(last) if last.document == document => last.weight = last.weight.max(weight),
                _ => list.push(Posting { document, weight }),
            }
        }
    }

    /// The documents matching `query`, best first: those matching more of
    /// its words, then those with the heavier matches, then in document
    /// order. A whole word counts double a prefix of a longer one.
    pub(crate) fn search(&self, query: &Query) -> Vec<u32> {
        // (words matched, score) per document; at most one entry per
        // document in the index.
        let mut scores = HashMap::<u32, (u16, u32)>::new();
        for term in &query.terms {
            let mut best = HashMap::<u32, u16>::new();
            let mut note = |posting: &Posting, weight: u16| {
                let entry = best.entry(posting.document).or_default();
                *entry = (*entry).max(weight);
            };
            if let Some(list) = self.postings.get(term) {
                for posting in list {
                    note(posting, posting.weight.saturating_mul(2));
                }
            }
            if term.chars().count() >= PREFIX_MIN_CHARS {
                for (_, list) in self
                    .postings
                    .range::<str, _>((
                        std::ops::Bound::Excluded(term.as_str()),
                        std::ops::Bound::Unbounded,
                    ))
                    .take_while(|(key, _)| key.starts_with(term.as_str()))
                {
                    for posting in list {
                        note(posting, posting.weight);
                    }
                }
            }
            for (document, weight) in best {
                let entry = scores.entry(document).or_default();
                entry.0 = entry.0.saturating_add(1);
                entry.1 = entry.1.saturating_add(u32::from(weight));
            }
        }
        let mut ranked = scores.into_iter().collect::<Vec<_>>();
        ranked.sort_unstable_by(|(a, (a_matched, a_score)), (b, (b_matched, b_score))| {
            b_matched
                .cmp(a_matched)
                .then(b_score.cmp(a_score))
                .then(a.cmp(b))
        });
        ranked.into_iter().map(|(document, _)| document).collect()
    }
}

/// A search query's words.
pub(crate) struct Query {
    terms: Vec<String>,
}

impl Query {
    /// The query's distinct words, at most [`QUERY_MAX_TERMS`]; `None` when
    /// none is left to search for.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut words = Vec::new();
        for term in terms(text) {
            if words.len() == QUERY_MAX_TERMS {
                break;
            }
            if !words.contains(&term) {
                words.push(term);
            }
        }
        (!words.is_empty()).then_some(Self { terms: words })
    }
}

/// The words of `text`: split at anything not a letter or digit and at
/// camel-case humps, lower-cased, with a plural `s` dropped, leaving out
/// single characters and stop words.
fn terms(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric())
        .flat_map(humps)
        .filter_map(|word| {
            let mut word = word.to_lowercase();
            if word.chars().count() > 3 && word.ends_with('s') && !word.ends_with("ss") {
                word.pop();
            }
            (word.chars().count() > 1 && !STOP_WORDS.contains(&word.as_str())).then_some(word)
        })
}

/// `word` split before each upper-case letter that follows a lower-case
/// letter, and before the last capital of a capital run followed by
/// a lower-case letter: `updateTitleTags` is `update`, `Title`, `Tags`;
/// `HTTPServer` is `HTTP`, `Server`.
fn humps(word: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let chars = word.char_indices().collect::<Vec<_>>();
    for (position, window) in chars.windows(2).enumerate() {
        let [(_, previous), (index, current)] = window else {
            continue;
        };
        let next_lower = chars
            .get(position + 2)
            .is_some_and(|(_, next)| next.is_lowercase());
        let split = current.is_uppercase()
            && (previous.is_lowercase() || (previous.is_uppercase() && next_lower));
        if split {
            parts.push(&word[start..*index]);
            start = *index;
        }
    }
    parts.push(&word[start..]);
    parts.retain(|part| !part.is_empty());
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_at_humps_and_punctuation_and_drop_plurals_and_stop_words() {
        assert_eq!(
            terms("updateTitleTags HTTPServer, the media_files of 4K").collect::<Vec<_>>(),
            [
                "update", "title", "tag", "http", "server", "media", "file", "4k"
            ]
        );
        assert_eq!(
            terms("status class").collect::<Vec<_>>(),
            ["statu", "class"]
        );
        assert!(Query::parse("the of a").is_none());
        let long = (0..40).map(|n| format!("word{n}")).collect::<Vec<_>>();
        assert_eq!(
            Query::parse(&long.join(" ")).expect("query").terms.len(),
            QUERY_MAX_TERMS
        );
    }

    #[test]
    fn more_words_matched_rank_first_then_weight_then_order() {
        let mut index = TermIndex::default();
        index.add(0, "Indexer errors", Place::Note);
        index.add(1, "IndexerStatus", Place::Name);
        index.add(2, "indexer status for one download", Place::Note);
        index.add(3, "downloads", Place::Name);
        let ranked = |text: &str| index.search(&Query::parse(text).expect("query"));
        // Both words beat one heavy word; then the heavier place wins.
        assert_eq!(ranked("indexer status"), [1, 2, 0]);
        // A whole word beats a prefix; a short word is never a prefix.
        assert_eq!(ranked("download"), [3, 2]);
        assert_eq!(ranked("downl"), [3, 2]);
        assert!(ranked("st").is_empty());
        assert!(ranked("absent").is_empty());
    }
}
