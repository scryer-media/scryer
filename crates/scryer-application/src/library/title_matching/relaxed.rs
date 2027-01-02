//! Guarded spelling recovery shared by acquisition and import. The index
//! contains every library identity, including titles that are not monitored.

use super::{bounded_levenshtein_distance, canonical_lookup_key};
use scryer_domain::{
    Title,
    title_normalization::{
        release_romanization_keys, release_romanization_scripts, romanization_key,
    },
    title_spelling::{
        SpellingEquivalence, TitleScript, ampersand_lookup_words,
        compare_title_spelling_for_resolution as compare_title_spelling, is_ampersand_word,
        title_lookup_form, title_script, title_spelling_key, title_spelling_profiles,
        title_spelling_text,
    },
};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug)]
pub(crate) struct SpellingName {
    pub key: String,
    pub text: String,
    /// `text` with the name's own letters kept (`päpste`, not `papste`):
    /// what a locale comparison reads, so a fold never makes two spellings
    /// one that the name's language keeps apart.
    pub spelling: String,
    /// The name as the catalog wrote it. Only the numbers guard reads this:
    /// `title_numbers` decides `Rocky II` from letter case, which `key` and
    /// `text` have already lowercased away.
    pub raw: String,
    pub language: Option<String>,
    pub year: Option<i32>,
}

#[derive(Clone, Debug)]
pub(crate) struct SpellingIdentity {
    pub id: String,
    pub facet: String,
    pub names: Vec<SpellingName>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub anidb_id: Option<String>,
}

impl SpellingIdentity {
    pub fn new(title: &Title) -> Self {
        let title = title.with_custom_search_aliases();
        let mut seen = HashSet::new();
        let names = title
            .tagged_aliases
            .iter()
            .map(|alias| (alias.name.as_str(), Some(alias.language.as_str())))
            .chain(std::iter::once((
                title.name.as_str(),
                title.metadata_language.as_deref(),
            )))
            .chain(
                title
                    .aliases
                    .iter()
                    .map(|name| (name.as_str(), title.metadata_language.as_deref())),
            )
            .map(|(name, language)| {
                let (text, year) =
                    scryer_domain::title_spelling::title_match_form(name, &title.name, title.year);
                SpellingName {
                    spelling: scryer_domain::title_spelling::title_spelling_text(name, &text),
                    text,
                    raw: name.to_string(),
                    key: canonical_lookup_key(name),
                    language: language.map(str::to_string),
                    year,
                }
            })
            .filter(|name| {
                !name.text.is_empty() && seen.insert((name.key.clone(), name.language.clone()))
            })
            .collect();
        Self {
            id: title.id.clone(),
            facet: title.facet.as_str().to_string(),
            names,
            tvdb_id: crate::acquisition_search_queries::tvdb_id_from_external_ids(
                &title.external_ids,
            ),
            tmdb_id: crate::acquisition_search_queries::tmdb_id_from_external_ids(
                &title.external_ids,
            ),
            imdb_id: crate::acquisition_search_queries::imdb_id_from_title(&title),
            anidb_id: crate::acquisition_search_queries::anidb_id_from_external_ids(
                &title.external_ids,
            ),
        }
    }

    pub fn parsed_ids(&self, parsed: &crate::ParsedReleaseMetadata) -> Option<bool> {
        let mut agreement = None;
        for (observed, expected) in [
            (parsed.tvdb_id.as_deref(), self.tvdb_id.as_deref()),
            (parsed.tmdb_id.as_deref(), self.tmdb_id.as_deref()),
            (parsed.imdb_id.as_deref(), self.imdb_id.as_deref()),
        ] {
            if let (Some(observed), Some(expected)) = (observed, expected) {
                if !observed.eq_ignore_ascii_case(expected) {
                    return Some(false);
                }
                agreement = Some(true);
            }
        }
        agreement
    }
}

#[derive(Clone, Debug)]
struct IndexedName {
    identity: String,
    name: SpellingName,
}

// (trigram, title length) -> (name index, occurrence count).
type TrigramIndex = HashMap<([char; 3], usize), Vec<(usize, usize)>>;

#[derive(Clone, Debug, Default)]
struct SpellingBucket {
    names: Vec<IndexedName>,
    exact: HashMap<String, Vec<usize>>,
    /// Romanization variance is not a bounded edit distance, so the trigram
    /// filter below can miss it. Keying the folded form keeps both discovery
    /// and the collision check exhaustive for romanized names.
    romanized: HashMap<String, Vec<usize>>,
    locales: HashMap<&'static str, HashMap<Vec<u8>, Vec<usize>>>,
    by_length: BTreeMap<usize, Vec<usize>>,
    grams: TrigramIndex,
    /// Names keyed with spaces removed.
    compact: HashMap<String, Vec<usize>>,
}

/// A name with every space removed, and every word its language writes for
/// `&` (catalog keys drop `&`, names write the word).
fn spaceless_key(value: &str, language: Option<&str>) -> String {
    value
        .split_whitespace()
        .filter(|word| !is_ampersand_word(word, language))
        .collect()
}

/// The spaceless keys an observed name could meet a catalog name under. The
/// observed name carries no language, so it is keyed once as an untagged name
/// and once for each language whose own `&` word it contains.
fn observed_spaceless_keys(observed: &str) -> Vec<String> {
    let mut keys = vec![spaceless_key(observed, None)];
    for (language, word) in ampersand_lookup_words() {
        if observed.split_whitespace().any(|part| part == word) {
            let key = spaceless_key(observed, Some(language));
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    keys
}

fn trigrams(value: &str) -> HashMap<[char; 3], usize> {
    let chars = value.chars().collect::<Vec<_>>();
    let mut counts = HashMap::new();
    for window in chars.array_windows::<3>() {
        *counts.entry([window[0], window[1], window[2]]).or_default() += 1;
    }
    counts
}

impl SpellingBucket {
    fn insert(&mut self, entry: IndexedName) {
        let index = self.names.len();
        let length = entry.name.text.chars().count();
        self.exact
            .entry(entry.name.text.clone())
            .or_default()
            .push(index);
        self.by_length.entry(length).or_default().push(index);
        self.compact
            .entry(spaceless_key(
                &entry.name.text,
                entry.name.language.as_deref(),
            ))
            .or_default()
            .push(index);
        if let Some(key) = romanization_key(&entry.name.text, entry.name.language.as_deref()) {
            self.romanized.entry(key).or_default().push(index);
        }
        for profile in title_spelling_profiles(&entry.name.spelling, entry.name.language.as_deref())
        {
            if let Some(key) = title_spelling_key(&entry.name.spelling, profile) {
                self.locales
                    .entry(profile)
                    .or_default()
                    .entry(key)
                    .or_default()
                    .push(index);
            }
        }
        for (gram, count) in trigrams(&entry.name.text) {
            self.grams
                .entry((gram, length))
                .or_default()
                .push((index, count));
        }
        self.names.push(entry);
    }

    /// Exact and locale equality use direct keys. A Levenshtein edit destroys
    /// at most three trigrams, so length and multiset overlap give a lossless
    /// candidate filter before ICU/DP proof. Short collision checks with no
    /// positive overlap bound inspect only the relevant short-length buckets.
    fn possible_matches(
        &self,
        observed: &str,
        written: Option<&str>,
        rival_bound: Option<usize>,
    ) -> HashSet<usize> {
        let mut possible = self
            .exact
            .get(observed)
            .into_iter()
            .flatten()
            .copied()
            .collect::<HashSet<_>>();
        for key in observed_spaceless_keys(observed) {
            if let Some(indexes) = self.compact.get(&key) {
                possible.extend(indexes);
            }
        }
        // Only catalog names tagged with a romanized language are keyed here,
        // so folding the observed spelling under every registered rule set
        // can only reach names the catalog itself marked as romanizations.
        for key in release_romanization_keys(observed) {
            if let Some(indexes) = self.romanized.get(&key) {
                possible.extend(indexes);
            }
        }
        for (&profile, keys) in &self.locales {
            for spelling in [Some(observed), written].into_iter().flatten() {
                if let Some(key) = title_spelling_key(spelling, profile)
                    && let Some(indexes) = keys.get(&key)
                {
                    possible.extend(indexes);
                }
            }
        }
        let nonspace_length = observed.chars().filter(|ch| !ch.is_whitespace()).count();
        if nonspace_length < 10 && rival_bound.is_none() {
            return possible;
        }
        let bound = rival_bound.unwrap_or_else(|| {
            if title_script(observed) == TitleScript::Cjk {
                (nonspace_length / 20).clamp(1, 2)
            } else {
                (nonspace_length / 10).min(3)
            }
        });
        let length = observed.chars().count();
        let grams = trigrams(observed);
        for (&other_length, indexes) in self
            .by_length
            .range(length.saturating_sub(bound)..=length.saturating_add(bound))
        {
            let required = length
                .max(other_length)
                .saturating_sub(2)
                .saturating_sub(3 * bound);
            if required == 0 {
                possible.extend(indexes);
                continue;
            }
            let mut overlaps = HashMap::<usize, usize>::new();
            for (&gram, &count) in &grams {
                if let Some(postings) = self.grams.get(&(gram, other_length)) {
                    for &(index, other_count) in postings {
                        *overlaps.entry(index).or_default() += count.min(other_count);
                    }
                }
            }
            possible.extend(
                overlaps
                    .into_iter()
                    .filter_map(|(index, overlap)| (overlap >= required).then_some(index)),
            );
        }
        possible
    }
}

type Bucket = (String, TitleScript, String);

/// The scripts of the catalog names an observed name can answer to: its own,
/// then those a romanization rule set reads it against (a Latin release name
/// can be the transliteration of a Cyrillic catalog name).
fn catalog_scripts(observed: &str) -> Vec<TitleScript> {
    let mut scripts = vec![title_script(observed)];
    for script in release_romanization_scripts(observed) {
        if !scripts.contains(&script) {
            scripts.push(script);
        }
    }
    scripts
}

/// The slice of the persisted name index one release's anchors touch.
///
/// This used to be `SpellingIndex`: every name in the library, bucketed in
/// memory and rebuilt whenever the catalog changed. It now holds only the
/// buckets a single matching operation asked for, fetched from
/// `title_search_terms`. The comparison below is unchanged — what changed is
/// where the names come from and how many of them are ever resident.
#[derive(Clone, Debug, Default)]
pub(crate) struct SpellingCandidates {
    buckets: HashMap<Bucket, SpellingBucket>,
    /// `(facet, anchor, numbers key)` of every anchor the projection has
    /// answered for, empty answers included. A bucket is keyed coarser than a
    /// fetch — each fetch is the names near one anchor — so a present bucket
    /// says nothing about whether *this* anchor's neighbours are in it.
    fetched: HashSet<(String, String, String)>,
    /// Set once a caller fetched only the anchors that can reach the
    /// collision check ([`Self::extend_for_collision_checks`]). From then on
    /// a collision check for an anchor nobody fetched is refused instead of
    /// answered from whatever the bucket happens to hold.
    selective: bool,
}

/// How many names one bucket's typo lane may fetch. A common bucket in a large
/// library is unbounded, and the typo lane is a length band, not a key: the cap
/// is what keeps a single release from reading the catalog. The equality lanes
/// are never capped.
const BUCKET_FETCH_LIMIT: i64 = 2_000;

/// The widest edit distance any comparison below admits, plus the one extra
/// edit a competitor check allows itself.
///
/// [`spelling_distance`] never admits more than three edits, and
/// [`SpellingCandidates::has_competitor`] asks for one more than the winning
/// distance, so nothing this module compares can be further than this from
/// the anchor. It is the ceiling on [`anchor_fetch_distance`], not the
/// distance any single anchor is fetched at: a short name cannot consume
/// anywhere near four edits, and asking the index for edits the comparison
/// will throw away is what turns a bucket read into a catalog read.
const MAX_SPELLING_DISTANCE: u8 = 4;

/// The numbers guard, owned by the domain so the persisted projection can key
/// a column on exactly what this compares. Volume II must not become Volume I
/// through a typo allowance.
///
/// Takes the spelling as written on both sides — the catalog name's `raw` and
/// the release's observed segment — because the Roman-numeral rule reads
/// letter case.
pub(crate) fn numbers(value: &str) -> Vec<String> {
    scryer_domain::title_spelling::title_numbers_folded(value)
}

/// The same guard as [`numbers`], in the single-string form the projection
/// stores and buckets on.
fn numbers_key(value: &str) -> String {
    scryer_domain::title_spelling::title_numbers_key(value)
}

impl SpellingCandidates {
    /// Every name of an explicitly supplied set of titles.
    ///
    /// The set is the caller's, never the catalog: one title under test, or a
    /// fixture. Repository-backed callers use [`Self::load`], which reads the
    /// same names out of the projection.
    pub fn from_titles(titles: &[Title]) -> Self {
        let mut index = Self::default();
        for title in titles {
            let identity = SpellingIdentity::new(title);
            for name in identity.names {
                index.insert(&identity.facet, &identity.id, name);
            }
        }
        index
    }

    /// Fetch the buckets `anchors` touch from the persisted projection.
    ///
    /// One bucket per (anchor, facet): the same key the in-memory index
    /// bucketed on. `facet` narrows to a single one when the release names it.
    pub async fn load(
        titles: &dyn crate::ports::TitleRepository,
        anchors: &[(String, String)],
        facet: Option<&str>,
    ) -> crate::AppResult<Self> {
        Self::load_anchored(titles, anchors, facet).await
    }

    /// The buckets a *subject's own names* touch.
    ///
    /// Evidence built from a subject — the acquisition lane's search subject,
    /// the identity gate's linked title — starts here and is then widened per
    /// release by [`Self::extend_for_anchors`], so the observed spelling gets
    /// a fetch of its own at the same distance every other anchor gets. There
    /// is no wider band and no approximation: the subject's names and the
    /// release's name are both anchors.
    pub async fn load_for_title(
        titles: &dyn crate::ports::TitleRepository,
        title: &Title,
    ) -> crate::AppResult<Self> {
        let identity = SpellingIdentity::new(title);
        let anchors = identity
            .names
            .iter()
            .map(|name| (name.text.clone(), name.raw.clone()))
            .collect::<Vec<_>>();
        Self::load_anchored(titles, &anchors, Some(identity.facet.as_str())).await
    }

    /// Fold the buckets `anchors` touch into an index that already holds
    /// some. Cheap and idempotent: a name already present is inserted into
    /// the same bucket and deduplicated there.
    pub async fn extend_for_anchors(
        &mut self,
        titles: &dyn crate::ports::TitleRepository,
        anchors: &[(String, String)],
        facet: Option<&str>,
    ) -> crate::AppResult<()> {
        let fetched = Self::load_anchored(titles, anchors, facet).await?;
        for (key, bucket) in fetched.buckets {
            let target = self.buckets.entry(key).or_default();
            for indexed in bucket.names {
                target.insert(indexed);
            }
        }
        self.fetched.extend(fetched.fetched);
        Ok(())
    }

    /// Fold in only the anchors whose comparison with `identity` can reach
    /// [`Self::has_competitor`], and only in `identity`'s facet — the one
    /// bucket that check reads.
    ///
    /// A release that names the subject exactly, or names nothing near it,
    /// never consults the collision index, and fetching its neighbours was
    /// most of what a search paid for. Skipping them is only sound while the
    /// filter and the matcher agree, so the index turns selective: a
    /// collision check for an anchor this skipped is refused, never waved
    /// through on an absent bucket.
    pub async fn extend_for_collision_checks(
        &mut self,
        titles: &dyn crate::ports::TitleRepository,
        anchors: &[(String, String)],
        identity: &SpellingIdentity,
    ) -> crate::AppResult<()> {
        let reachable = anchors
            .iter()
            .filter(|(observed, observed_raw)| {
                anchor_reaches_collision_check(observed, observed_raw, identity)
            })
            .cloned()
            .collect::<Vec<_>>();
        self.selective = true;
        self.extend_for_anchors(titles, &reachable, Some(identity.facet.as_str()))
            .await
    }

    async fn load_anchored(
        titles: &dyn crate::ports::TitleRepository,
        anchors: &[(String, String)],
        facet: Option<&str>,
    ) -> crate::AppResult<Self> {
        Ok(Self::load_many(titles, &[anchors], facet)
            .await?
            .pop()
            .unwrap_or_default())
    }

    /// [`Self::load`] for several independent anchor sets in one repository
    /// call: entry `n` holds exactly what `load` would hold for
    /// `anchor_sets[n]`, and nothing fetched for another set.
    ///
    /// Sets are kept apart on purpose. A set's collision guard must see the
    /// names its own anchors reached and no others, or a feed item matched in
    /// a batch could be judged against a neighbour's competitors and answer
    /// differently than it does alone. Only the reads are shared: a bucket
    /// asked for by several sets is fetched once and handed to each of them.
    pub async fn load_many(
        titles: &dyn crate::ports::TitleRepository,
        anchor_sets: &[&[(String, String)]],
        facet: Option<&str>,
    ) -> crate::AppResult<Vec<Self>> {
        struct AnchorKeys<'a> {
            anchor: &'a String,
            script: TitleScript,
            numbers_key: String,
            romanization_keys: Vec<String>,
            romanization_scripts: Vec<&'static str>,
            collation_keys: Vec<(&'static str, Vec<u8>)>,
        }
        // Every key a bucket query carries derives from the anchor, its
        // numbers key and the spelling as written, so (facet, anchor, numbers
        // key, written spelling) names the query.
        let mut keys = Vec::<AnchorKeys<'_>>::new();
        let mut query_of = HashMap::<(&'static str, &str, String, Option<String>), usize>::new();
        let mut query_keys = Vec::<(&'static str, usize)>::new();
        let mut set_buckets = Vec::with_capacity(anchor_sets.len());
        for anchors in anchor_sets {
            let mut buckets = Vec::new();
            for (anchor, observed_raw) in anchors.iter().filter(|(anchor, _)| !anchor.is_empty()) {
                let numbers_key = numbers_key(observed_raw);
                let written = written_spelling(anchor, observed_raw);
                for definition in crate::facet_definitions() {
                    let candidate_facet = definition.id;
                    if facet.is_some_and(|facet| facet != candidate_facet) {
                        continue;
                    }
                    let position = *query_of
                        .entry((
                            candidate_facet,
                            anchor.as_str(),
                            numbers_key.clone(),
                            written.clone(),
                        ))
                        .or_insert_with(|| {
                            keys.push(AnchorKeys {
                                anchor,
                                script: title_script(anchor),
                                numbers_key: numbers_key.clone(),
                                romanization_keys: release_romanization_keys(anchor),
                                romanization_scripts: release_romanization_scripts(anchor)
                                    .into_iter()
                                    .map(TitleScript::as_str)
                                    .collect(),
                                collation_keys: lookup_collation_keys(anchor, written.as_deref()),
                            });
                            query_keys.push((candidate_facet, keys.len() - 1));
                            query_keys.len() - 1
                        });
                    buckets.push(position);
                }
            }
            set_buckets.push(buckets);
        }
        let queries = query_keys
            .iter()
            .map(|&(candidate_facet, key)| {
                let anchor = &keys[key];
                crate::ports::TitleNameBucketQuery {
                    facet: Some(candidate_facet),
                    script: anchor.script.as_str(),
                    numbers_key: &anchor.numbers_key,
                    typo_distance: Some(anchor_fetch_distance(anchor.anchor)),
                    match_term: anchor.anchor,
                    romanization_keys: &anchor.romanization_keys,
                    romanization_scripts: &anchor.romanization_scripts,
                    collation_keys: &anchor.collation_keys,
                    limit: BUCKET_FETCH_LIMIT,
                }
            })
            .collect::<Vec<_>>();
        // One call for the whole batch: a store backed by the fuzzy index
        // checks its freshness once, not once per anchor and facet.
        let fetched = if queries.is_empty() {
            Vec::new()
        } else {
            titles.find_title_name_candidates_batch(&queries).await?
        };

        Ok(set_buckets
            .into_iter()
            .map(|buckets| {
                let mut index = Self::default();
                for position in buckets {
                    let (candidate_facet, key) = query_keys[position];
                    let anchor = &keys[key];
                    for row in fetched.get(position).into_iter().flatten() {
                        // Each query names one readable facet, and only those
                        // buckets are ever read.
                        let Ok(facet) = &row.facet else {
                            continue;
                        };
                        index.insert(
                            facet.as_str(),
                            &row.title_id,
                            SpellingName {
                                key: row.literal_term.clone(),
                                text: row.match_term.clone(),
                                spelling: scryer_domain::title_spelling::title_spelling_text(
                                    &row.raw_term,
                                    &row.match_term,
                                ),
                                raw: row.raw_term.clone(),
                                language: row.language_tag.clone(),
                                year: row.match_year,
                            },
                        );
                    }
                    index.fetched.insert((
                        candidate_facet.to_string(),
                        anchor.anchor.clone(),
                        anchor.numbers_key.clone(),
                    ));
                }
                index
            })
            .collect())
    }

    fn insert(&mut self, facet: &str, title_id: &str, name: SpellingName) {
        self.buckets
            .entry((
                facet.to_string(),
                title_script(&name.text),
                numbers_key(&name.raw),
            ))
            .or_default()
            .insert(IndexedName {
                identity: title_id.to_string(),
                name,
            });
    }

    /// Discovery only. Full-title matching, corroboration and collisions are
    /// still checked before any returned identity can be selected.
    ///
    /// Anchors are `(lookup key, observed spelling)`: the key drives every
    /// equality and distance test, the observed spelling only the numbers
    /// guard, which reads letter case.
    pub fn candidates(&self, anchors: &[(String, String)], facet: Option<&str>) -> HashSet<String> {
        let mut ids = HashSet::new();
        for (anchor, observed_raw) in anchors {
            let written = written_spelling(anchor, observed_raw);
            let written = written.as_deref();
            for definition in crate::facet_definitions() {
                let kind = definition.id;
                if facet.is_some_and(|facet| facet != kind) {
                    continue;
                }
                for script in catalog_scripts(anchor) {
                    let Some(bucket) =
                        self.buckets
                            .get(&(kind.to_string(), script, numbers_key(observed_raw)))
                    else {
                        continue;
                    };
                    for index in bucket.possible_matches(anchor, written, None) {
                        let entry = &bucket.names[index];
                        if spelling_distance(anchor, observed_raw, written, &entry.name, None)
                            .is_some()
                        {
                            ids.insert(entry.identity.clone());
                        }
                    }
                }
            }
        }
        ids
    }

    /// How many `(facet, anchor, numbers key)` fetches this index holds.
    #[cfg(test)]
    pub fn fetched_anchor_count(&self) -> usize {
        self.fetched.len()
    }

    pub fn has_competitor(
        &self,
        identity: &SpellingIdentity,
        observed: &str,
        observed_raw: &str,
        year: Option<i32>,
        distance: usize,
    ) -> bool {
        if self.selective
            && !self.fetched.contains(&(
                identity.facet.clone(),
                observed.to_string(),
                numbers_key(observed_raw),
            ))
        {
            tracing::debug!(
                title_id = identity.id,
                observed,
                "title spelling collision check refused: anchor was never fetched"
            );
            return true;
        }
        let bound = if distance == 0 {
            0
        } else {
            distance.saturating_add(1)
        };
        let written = written_spelling(observed, observed_raw);
        let written = written.as_deref();
        // A rival may claim the spelling from another script: a Cyrillic name
        // whose transliteration is the observed Latin name.
        catalog_scripts(observed).into_iter().any(|script| {
            let Some(bucket) =
                self.buckets
                    .get(&(identity.facet.clone(), script, numbers_key(observed_raw)))
            else {
                return false;
            };
            bucket
                .possible_matches(observed, written, Some(bound))
                .into_iter()
                .any(|index| {
                    let entry = &bucket.names[index];
                    entry.identity != identity.id
                        && !year
                            .zip(entry.name.year)
                            .is_some_and(|(left, right)| left != right)
                        && spelling_distance(
                            observed,
                            observed_raw,
                            written,
                            &entry.name,
                            Some(bound),
                        )
                        .is_some()
                })
        })
    }

    /// Whether another identity holds `written`, the release's spelling with
    /// its marks kept, as one of its names letter for letter. A rival that
    /// only shares the folded key does not count: it is reached by the same
    /// dropped marks as the title it would displace.
    pub fn has_literal_holder(
        &self,
        identity: &SpellingIdentity,
        observed: &str,
        observed_raw: &str,
        written: &str,
        year: Option<i32>,
    ) -> bool {
        if self.selective
            && !self.fetched.contains(&(
                identity.facet.clone(),
                observed.to_string(),
                numbers_key(observed_raw),
            ))
        {
            tracing::debug!(
                title_id = identity.id,
                observed,
                "title spelling collision check refused: anchor was never fetched"
            );
            return true;
        }
        catalog_scripts(observed).into_iter().any(|script| {
            let Some(bucket) =
                self.buckets
                    .get(&(identity.facet.clone(), script, numbers_key(observed_raw)))
            else {
                return false;
            };
            bucket
                .possible_matches(observed, None, Some(0))
                .into_iter()
                .any(|index| {
                    let entry = &bucket.names[index];
                    entry.identity != identity.id
                        && entry.name.spelling == written
                        && !year
                            .zip(entry.name.year)
                            .is_some_and(|(left, right)| left != right)
                })
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SpellingMatch {
    pub key: String,
    pub observed: String,
    pub distance: usize,
    pub locale: Option<&'static str>,
    pub exact: bool,
}

/// The number of edits a comparison over names of `length` non-whitespace
/// characters admits. The one source of truth for that arithmetic:
/// [`spelling_distance`] applies it to a pair of names, and
/// [`anchor_fetch_distance`] applies it to the anchor alone to decide what to
/// ask the index for. Nothing else may restate it.
fn spelling_bound(length: usize, cjk: bool) -> usize {
    if cjk {
        (length / 20).clamp(1, 2)
    } else {
        (length / 10).min(3)
    }
}

/// The widest distance the name index has to answer for one anchor.
///
/// [`spelling_distance`] bounds a comparison by the *shorter* of the two
/// names, so the anchor's own length is an upper bound on every comparison it
/// can take part in, and [`SpellingCandidates::has_competitor`] adds exactly
/// one edit on top of a winning distance. Fetching at that number rather than
/// at [`MAX_SPELLING_DISTANCE`] keeps the bucket read proportional to what the
/// comparison can actually consume; the ceiling still applies so no caller can
/// ask the index for a distance this module would never honour.
pub(crate) fn anchor_fetch_distance(anchor: &str) -> u8 {
    let length = anchor.chars().filter(|ch| !ch.is_whitespace()).count();
    let cjk = title_script(anchor) == TitleScript::Cjk;
    let bound = spelling_bound(length, cjk).saturating_add(1);
    u8::try_from(bound)
        .unwrap_or(MAX_SPELLING_DISTANCE)
        .min(MAX_SPELLING_DISTANCE)
}

/// The one gate between a name comparison and the collision index: the
/// distance and locale when `observed` is within reach of `name`, plus
/// whether it *is* `name`. [`find_spelling_match`] consults
/// [`SpellingCandidates::has_competitor`] only for a comparison that is not
/// literally exact, and [`anchor_reaches_collision_check`] asks the same
/// question to decide what to prefetch, so the two cannot drift apart.
fn spelling_comparison(
    observed: &str,
    observed_raw: &str,
    written: Option<&str>,
    name: &SpellingName,
) -> Option<(usize, Option<&'static str>, bool)> {
    let (distance, locale) = spelling_distance(observed, observed_raw, written, name, None)?;
    // Letter for letter, on the key or on the spelling as written: a name
    // written with its marks is the catalog name that carries them.
    let literally_exact = observed == name.spelling || written == Some(name.spelling.as_str());
    Some((distance, locale, literally_exact))
}

/// Whether any comparison of `observed` with `identity`'s names can reach the
/// collision check. Year and corroboration filters come later in
/// [`find_spelling_match`] and only remove comparisons, so this is a superset
/// of the anchors that check is ever asked about.
pub(crate) fn anchor_reaches_collision_check(
    observed: &str,
    observed_raw: &str,
    identity: &SpellingIdentity,
) -> bool {
    let written = written_spelling(observed, observed_raw);
    identity.names.iter().any(|name| {
        spelling_comparison(observed, observed_raw, written.as_deref(), name)
            .is_some_and(|(_, _, literally_exact)| !literally_exact)
    })
}

/// The release's spelling with its own letters kept, when the lookup key
/// dropped any: `die höhle` for the key `die hohle`. `None` when the two are
/// the same text, which every ASCII name is.
///
/// A locale rule reads letters the key no longer has: German phonebook order
/// equates `ö` with `oe`, and `o` with neither. Comparing this form beside the
/// key lets a name written with the mark meet the catalog name that spells it
/// out.
fn written_spelling(observed: &str, observed_raw: &str) -> Option<String> {
    if observed_raw.is_ascii() {
        return None;
    }
    let written = title_spelling_text(observed_raw, observed);
    (written != observed && title_lookup_form(&written) == observed).then_some(written)
}

/// The locale keys a lookup asks the index for: the anchor's, and those of
/// its written spelling where they differ.
fn lookup_collation_keys(anchor: &str, written: Option<&str>) -> Vec<(&'static str, Vec<u8>)> {
    let mut keys = Vec::new();
    for spelling in [Some(anchor), written].into_iter().flatten() {
        for profile in scryer_domain::title_spelling::COLLATION_PROFILES {
            if let Some(key) = title_spelling_key(spelling, profile)
                && !keys.contains(&(*profile, key.clone()))
            {
                keys.push((*profile, key));
            }
        }
    }
    keys
}

fn spelling_distance(
    observed: &str,
    observed_raw: &str,
    written: Option<&str>,
    name: &SpellingName,
    rival_bound: Option<usize>,
) -> Option<(usize, Option<&'static str>)> {
    if numbers(observed_raw) != numbers(&name.raw) {
        return None;
    }
    match compare_title_spelling(observed, &name.spelling, name.language.as_deref())? {
        SpellingEquivalence::Exact => return Some((0, None)),
        SpellingEquivalence::Locale(locale) => return Some((0, Some(locale))),
        SpellingEquivalence::Different => {}
    }
    // The same question of the spelling as written, for an equality the
    // folded key cannot show.
    if let Some(written) = written {
        match compare_title_spelling(written, &name.spelling, name.language.as_deref()) {
            Some(SpellingEquivalence::Exact) => return Some((0, None)),
            Some(SpellingEquivalence::Locale(locale)) => return Some((0, Some(locale))),
            Some(SpellingEquivalence::Different) | None => {}
        }
    }
    // Equal once the word the name's language joins with is dropped. Joining
    // or splitting words is a romanization rule, licensed only by the name's
    // tag above.
    let language = name.language.as_deref();
    let words = |value: &'_ str| {
        value
            .split_whitespace()
            .filter(|word| !is_ampersand_word(word, language))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    if words(observed) == words(&name.text) {
        return Some((0, Some("compact")));
    }
    let cjk = title_script(observed) == TitleScript::Cjk;
    if !cjk && observed.split_whitespace().count() != name.text.split_whitespace().count() {
        return None;
    }
    let length = observed
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .count()
        .min(name.text.chars().filter(|ch| !ch.is_whitespace()).count());
    if length < 10 && rival_bound.is_none() {
        return None;
    }
    let bound = rival_bound.unwrap_or_else(|| spelling_bound(length, cjk));
    bounded_levenshtein_distance(observed, &name.text, bound).map(|distance| (distance, None))
}

/// `anchors` are `(lookup key, observed spelling)` pairs, as
/// [`neutral_spelling_forms`] returns them. The key drives every equality and
/// distance test; the observed spelling feeds the numbers guard, which reads
/// letter case and so cannot work from the lowercased key.
pub(crate) fn find_spelling_match(
    anchors: &[(String, String)],
    identity: &SpellingIdentity,
    index: Option<&SpellingCandidates>,
    year: Option<i32>,
    ids: Option<bool>,
    episode_years: &HashSet<i32>,
) -> Option<SpellingMatch> {
    if ids == Some(false) {
        return None;
    }
    let mut best = None;
    let episode_year_matches = year.is_some_and(|year| episode_years.contains(&year));
    for (observed, observed_raw) in anchors {
        let written = written_spelling(observed, observed_raw);
        for name in &identity.names {
            if year
                .zip(name.year)
                .is_some_and(|(left, right)| left != right)
                && !episode_year_matches
            {
                continue;
            }
            let Some((distance, locale, literally_exact)) =
                spelling_comparison(observed, observed_raw, written.as_deref(), name)
            else {
                continue;
            };
            // Established spelling equivalents can prove a unique local
            // identity without a year or ID. Actual typos still require
            // corroboration. Every non-literal match checks local competitors.
            let exact = literally_exact || (distance == 0 && locale.is_some());
            if !literally_exact {
                let native_typo = distance > 0 && title_script(observed) == TitleScript::Cjk;
                let year_matches = (year.is_some() && year == name.year) || episode_year_matches;
                if ids != Some(true) && distance > 0 && (native_typo || !year_matches) {
                    tracing::debug!(
                        title_id = identity.id,
                        observed,
                        alias = name.key,
                        native_typo,
                        "title spelling rejected: missing corroboration"
                    );
                    continue;
                }
                let Some(index) = index else {
                    tracing::debug!(
                        title_id = identity.id,
                        "title spelling rejected: collision index unavailable"
                    );
                    continue;
                };
                // An episode air year cannot eliminate a competing series
                // merely because that series started in another year.
                let collision_year = if episode_year_matches { None } else { year };
                if index.has_competitor(identity, observed, observed_raw, collision_year, distance)
                {
                    tracing::debug!(
                        title_id = identity.id,
                        observed,
                        alias = name.key,
                        distance,
                        "title spelling rejected: competing library identity"
                    );
                    continue;
                }
            }
            if best.as_ref().is_none_or(|previous: &SpellingMatch| {
                (usize::from(!exact), distance) < (usize::from(!previous.exact), previous.distance)
            }) {
                best = Some(SpellingMatch {
                    key: name.key.clone(),
                    observed: observed.clone(),
                    distance,
                    locale,
                    exact,
                });
            }
        }
    }
    best
}

/// Recover the complete observed title before any library target is supplied.
/// The widest observed segment prevents a synthesized short context from
/// projecting a small prefix out of a longer release name.
pub(crate) fn neutral_spelling_anchors(raw: &str) -> (Vec<String>, crate::ParsedReleaseMetadata) {
    let (forms, parsed) = neutral_spelling_forms(raw);
    (forms.into_iter().map(|(key, _)| key).collect(), parsed)
}

/// The distinct anchors a batch of release names asks the index for: one per
/// `(key, numbers key)`, which is what a fetch is recorded under. The numbers
/// guard reads letter case, so `MIX` and `Mix` share a key but not a fetch,
/// and deduplicating on the key alone would leave the second one unfetched.
pub(crate) fn release_batch_anchors<'a>(
    raw_titles: impl IntoIterator<Item = &'a str>,
) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    raw_titles
        .into_iter()
        .flat_map(|raw| neutral_spelling_forms(raw).0)
        .filter(|(key, raw)| {
            seen.insert((key.clone(), numbers_key(raw), written_spelling(key, raw)))
        })
        .collect()
}

/// Keep the observed punctuation for the later contextual parser check.
pub(crate) fn neutral_spelling_forms(
    raw: &str,
) -> (Vec<(String, String)>, crate::ParsedReleaseMetadata) {
    neutral_spelling_forms_from_analysis(
        raw,
        &crate::quality::release_parser::neutral_release_analysis(raw),
    )
}

/// [`neutral_spelling_forms`] from the neutral analysis of `raw` already in
/// hand.
pub(crate) fn neutral_spelling_forms_from_analysis(
    raw: &str,
    analysis: &crate::release_parser::ReleaseParseAnalysis,
) -> (Vec<(String, String)>, crate::ParsedReleaseMetadata) {
    let Some(candidate) = analysis.best_candidate() else {
        return (Vec::new(), crate::ParsedReleaseMetadata::default());
    };
    let mut anchors: Vec<(String, String)> = Vec::new();
    // Every held title segment anchors, longest first (ties keep parser
    // order), each key once.
    let mut segments: Vec<_> = candidate.title_segments.iter().collect();
    segments.sort_by_key(|segment| std::cmp::Reverse(segment.token_end - segment.token_start));
    for segment in segments {
        let key = canonical_lookup_key(&segment.raw);
        if !key.is_empty() {
            if key.contains(" aka ") {
                for part in key.split(" aka ") {
                    if !anchors.iter().any(|(existing, _)| existing == part) {
                        anchors.push((part.to_string(), part.to_string()));
                    }
                }
            }
            if !anchors.iter().any(|(existing, _)| existing == &key) {
                anchors.push((key, segment.raw.clone()));
            }
        }
    }
    // A parenthesised aside never hides
    // the title (`Copper Kiss (Douiro na Kiss) - Love in Portmere`).
    for form in paren_forms(raw) {
        if !anchors.iter().any(|(existing, _)| existing == &form.0) {
            anchors.push(form);
        }
    }
    (anchors, candidate.projected.clone())
}

/// The name with each mid-name `(…)` / `（…）` aside removed anchors too, and
/// so does each aside's own text (split on `;`, `,`, `/`, `、`:
/// `(kettlesand animation; Kettlesand)`), unless the aside follows an episode or
/// season mark or the parser reads a piece as release words.
pub(crate) fn paren_forms(raw: &str) -> Vec<(String, String)> {
    if !raw.contains(['(', '（']) {
        return Vec::new();
    }
    let mut stripped = String::new();
    let mut asides = Vec::<String>::new();
    let mut marks = Vec::<usize>::new();
    let mut depth = 0usize;
    let mut current = String::new();
    for ch in raw.chars() {
        match ch {
            '(' | '（' => {
                if depth == 0 {
                    current.clear();
                    stripped.push(' ');
                } else {
                    current.push(ch);
                }
                depth += 1;
            }
            ')' | '）' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    let aside = std::mem::take(&mut current);
                    // A year aside stays as the year (`Title (2017) DVB`).
                    if aside
                        .trim()
                        .chars()
                        .all(|ch| ch.is_ascii_digit() || ch == '-' || ch == ' ')
                    {
                        stripped.push_str(&aside);
                        stripped.push(' ');
                    } else if aside_stays_in_place(&aside) {
                        // Release facts (`BD 1920x1080 x265`) stay in place.
                        stripped.push('(');
                        stripped.push_str(&aside);
                        stripped.push(')');
                    } else {
                        asides.push(aside);
                        marks.push(stripped.len());
                    }
                } else {
                    current.push(ch);
                }
            }
            _ if depth > 0 => current.push(ch),
            _ => stripped.push(ch),
        }
    }
    if depth > 0 {
        return Vec::new();
    }
    // Only an aside with more of the name after it is set aside; a trailing
    // one (`Ember Ledger 2 (WOWOW 1280x720 …)`) is left to the parser.
    let rest_after = |at: usize| !stripped[at..].trim().is_empty();
    let kept: Vec<usize> = marks
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, at)| rest_after(*at))
        .map(|(i, _)| i)
        .collect();
    if kept.is_empty() {
        return Vec::new();
    }
    // An aside after an episode or season mark is release facts (a dub
    // language list), not a name; its pieces do not anchor.
    let before_mark: Vec<bool> = marks
        .iter()
        .map(|at| !has_episode_mark(&stripped[..*at]))
        .collect();
    let before_mark: Vec<bool> = kept.iter().map(|i| before_mark[*i]).collect();
    if kept.len() != asides.len() {
        // Rebuild with only the mid-name asides removed.
        let mut rebuilt = String::new();
        let mut depth = 0usize;
        let mut index = 0usize;
        let mut current = String::new();
        for ch in raw.chars() {
            match ch {
                '(' | '（' => {
                    if depth > 0 {
                        current.push(ch);
                    }
                    depth += 1;
                }
                ')' | '）' if depth > 0 => {
                    depth -= 1;
                    if depth == 0 {
                        let aside = std::mem::take(&mut current);
                        if aside
                            .trim()
                            .chars()
                            .all(|ch| ch.is_ascii_digit() || ch == '-' || ch == ' ')
                        {
                            rebuilt.push(' ');
                            rebuilt.push_str(&aside);
                        } else if aside_stays_in_place(&aside) {
                            rebuilt.push('(');
                            rebuilt.push_str(&aside);
                            rebuilt.push(')');
                        } else {
                            if !kept.contains(&index) {
                                rebuilt.push('(');
                                rebuilt.push_str(&aside);
                                rebuilt.push(')');
                            }
                            index += 1;
                        }
                        rebuilt.push(' ');
                    } else {
                        current.push(ch);
                    }
                }
                _ if depth > 0 => current.push(ch),
                _ => rebuilt.push(ch),
            }
        }
        stripped = rebuilt;
        asides = kept.iter().map(|i| asides[*i].clone()).collect();
    }
    let mut forms = neutral_spelling_forms(&stripped).0;
    {
        for (n, aside) in asides.into_iter().enumerate() {
            if !before_mark[n] {
                continue;
            }
            for piece in aside.split([';', ',', '/', '、']) {
                let piece = piece.trim();
                let key = canonical_lookup_key(piece);
                if key.is_empty() || key.chars().all(|ch| ch.is_ascii_digit() || ch == ' ') {
                    continue;
                }
                // A piece the parser reads as release words after a name
                // (`Complete`, `REMASTERED`, `Sub Only`) is not a name.
                if canonical_lookup_key(
                    &crate::parse_release_metadata(&format!("Zqxv Wkjy {piece}")).normalized_title,
                ) == "zqxv wkjy"
                {
                    continue;
                }
                if !forms.iter().any(|(existing, _)| existing == &key) {
                    forms.push((key, piece.to_string()));
                }
            }
        }
    }
    forms
}

/// An aside that is not set apart from the name: release facts with a digit
/// (`BD 1920x1080 x265`), a one- or two-letter tag (`(MV)`, `(TV)`), and an
/// aside that carries the name on (`(ft. Second Name)`, `(and the Rest)`).
/// Without the last, dropping the aside would leave a shorter name that can
/// anchor a different title.
fn aside_stays_in_place(aside: &str) -> bool {
    const CONTINUES_THE_NAME: &[&str] = &[
        "ft",
        "feat",
        "featuring",
        "with",
        "and",
        "or",
        "of",
        "vs",
        "versus",
        "x",
        "&",
        "+",
    ];
    let trimmed = aside.trim();
    aside.chars().any(|ch| ch.is_ascii_digit())
        || (trimmed.chars().all(|ch| ch.is_ascii_alphabetic()) && trimmed.len() <= 2)
        || trimmed
            .split(|ch: char| ch.is_whitespace() || ch == '.')
            .next()
            .is_some_and(|word| CONTINUES_THE_NAME.contains(&word.to_lowercase().as_str()))
}

/// Whether `text` holds an episode or season mark
/// (`S01E03`, `S01`, `E03`, `EP3`, or ` - 06`).
fn has_episode_mark(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let token_mark = lower
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .any(|token| {
            let digits_after = |prefix: &str| {
                token.strip_prefix(prefix).is_some_and(|rest| {
                    !rest.is_empty()
                        && rest.len() <= 4
                        && rest.chars().all(|ch| ch.is_ascii_digit())
                })
            };
            if let Some(rest) = token.strip_prefix('s')
                && let Some((season, episode)) = rest.split_once('e')
            {
                return !season.is_empty()
                    && season.len() <= 4
                    && season.chars().all(|ch| ch.is_ascii_digit())
                    && !episode.is_empty()
                    && episode.chars().all(|ch| ch.is_ascii_digit());
            }
            digits_after("s") || digits_after("e") || digits_after("ep")
        });
    token_mark
        || lower.split(" - ").skip(1).any(|rest| {
            let head: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
            !head.is_empty() && head.len() <= 4
        })
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    fn entry(text: &str, language: &str) -> IndexedName {
        let key = canonical_lookup_key(text);
        IndexedName {
            identity: text.to_string(),
            name: SpellingName {
                spelling: scryer_domain::title_spelling::title_spelling_text(text, &key),
                text: key.clone(),
                key,
                raw: text.to_string(),
                language: Some(language.into()),
                year: Some(2019),
            },
        }
    }

    /// What the index is asked for must cover every bound the comparison can
    /// apply to that anchor, and nothing wider. The two are one decision, so
    /// they are pinned against each other rather than restated.
    #[test]
    fn the_fetch_distance_covers_every_bound_the_comparison_can_apply() {
        for anchor in [
            "Vex",
            "Zolar",
            "Quorrel Vane",
            "Quorrel Vane of the Pale Meridian",
            "Quorrel Vane of the Pale Meridian and the Long Quiet Harbour",
            "蒼雲",
            "蒼雲の記録",
            "蒼雲の記録と遠い灯りの物語について語られたこと",
        ] {
            let fetch = anchor_fetch_distance(anchor) as usize;
            assert!(
                (1..=MAX_SPELLING_DISTANCE as usize).contains(&fetch),
                "{anchor}: fetch distance {fetch} is outside the module's own ceiling"
            );
            let cjk = title_script(anchor) == TitleScript::Cjk;
            let anchor_length = anchor.chars().filter(|ch| !ch.is_whitespace()).count();
            for rival_length in 1..=120usize {
                // `spelling_distance` bounds on the shorter of the two names,
                // and `has_competitor` adds one edit to the winning distance.
                let needed = (spelling_bound(anchor_length.min(rival_length), cjk) + 1)
                    .min(MAX_SPELLING_DISTANCE as usize);
                assert!(
                    needed <= fetch,
                    "{anchor} against a {rival_length}-character name needs {needed} \
                     edits but the index is only asked for {fetch}"
                );
            }
        }
        // A short name cannot consume the blanket distance this used to send.
        assert_eq!(anchor_fetch_distance("Zolar"), 1);
        assert_eq!(anchor_fetch_distance("Quorrel Vane"), 2);
        assert_eq!(anchor_fetch_distance("蒼雲"), 2);
    }

    #[test]
    fn indexed_spelling_filter_preserves_exhaustive_matches() {
        let mut bucket = SpellingBucket::default();
        for (language, text) in [
            ("eng", "The Silver Harbour"),
            ("eng", "aaaaaaaaaaaa"),
            ("eng", "Up"),
            ("deu", "Götter über der Straße"),
            ("deu", "ÄÖÜ ÄÖÜ ÄÖÜ"),
            ("fra", "Le cœur de Chloé"),
            ("spa", "El último día"),
            ("ita", "L’amore nella città"),
            ("por", "Coração de açúcar"),
            ("rus", "Майский тихий вечер"),
            ("zho", "我们一起走过漫长而安静的夜晚"),
            ("jpn", "静かな夜に遠い空を見上げる物語"),
            ("kor", "우리가함께걸었던아름다운밤의이야기"),
        ] {
            bucket.insert(entry(text, language));
        }
        let mut queries = vec![
            canonical_lookup_key("Goetter ueber der Strasse"),
            canonical_lookup_key("AEOEUE AEOEUE AEOEUE"),
        ];
        for entry in &bucket.names {
            queries.push(entry.name.text.clone());
            let chars = entry.name.text.chars().collect::<Vec<_>>();
            for position in (0..chars.len()).step_by(3) {
                let mut substitution = chars.clone();
                substitution[position] = 'x';
                let mut insertion = chars.clone();
                insertion.insert(position, 'x');
                let mut deletion = chars.clone();
                deletion.remove(position);
                queries.extend(
                    [substitution, insertion, deletion]
                        .map(|chars| chars.into_iter().collect::<String>()),
                );
            }
            for edits in 2..=4 {
                let mut changed = chars.clone();
                for position in (0..changed.len()).step_by(3).take(edits) {
                    changed[position] = 'x';
                }
                queries.push(changed.into_iter().collect());
            }
        }
        for observed in queries {
            for bound in [None, Some(1), Some(2), Some(3), Some(4)] {
                let possible = bucket.possible_matches(&observed, None, bound);
                for (index, entry) in bucket.names.iter().enumerate() {
                    if spelling_distance(&observed, &observed, None, &entry.name, bound).is_some() {
                        assert!(
                            possible.contains(&index),
                            "lost {observed:?} / {:?}, bound {bound:?}",
                            entry.name.text
                        );
                    }
                }
            }
        }
    }

    /// German phonebook order equates `ö` with `oe`. The lookup key has
    /// dropped the umlaut, so only the spelling as written finds a catalog
    /// name that spells it out, as a match and as a rival.
    #[test]
    fn a_marked_spelling_meets_the_name_that_spells_the_mark_out() {
        let raw = "Die Höhle der Löwen";
        let observed = canonical_lookup_key(raw);
        let written = written_spelling(&observed, raw);
        assert_eq!(written.as_deref(), Some("die höhle der löwen"));
        assert_eq!(
            written_spelling("die hohle der lowen", "Die Hohle der Lowen"),
            None
        );

        let mut bucket = SpellingBucket::default();
        bucket.insert(entry("Die Hoehle der Loewen", "deu"));
        let name = &bucket.names[0].name;

        assert_eq!(
            bucket.possible_matches(&observed, written.as_deref(), Some(0)),
            HashSet::from([0])
        );
        assert_eq!(
            spelling_distance(&observed, raw, written.as_deref(), name, Some(0)),
            Some((0, Some("de-u-co-phonebk")))
        );
        // The key alone reads `hohle`, which German keeps apart from `hoehle`.
        assert!(bucket.possible_matches(&observed, None, Some(0)).is_empty());
        assert_eq!(spelling_distance(&observed, raw, None, name, Some(0)), None);

        // The marks dropped by the release itself stay the fold's business.
        let dropped = "Die Hohle der Lowen";
        let key = canonical_lookup_key(dropped);
        assert_eq!(
            spelling_distance(
                &key,
                dropped,
                written_spelling(&key, dropped).as_deref(),
                name,
                Some(0)
            ),
            None
        );
    }

    #[test]
    fn a_joining_word_is_dropped_only_in_the_names_own_language() {
        let mut bucket = SpellingBucket::default();
        bucket.insert(entry("Copper & Slate", "deu"));
        bucket.insert(entry("Reed & Fen", "eng"));
        for (raw, index, expected) in [
            ("Copper und Slate", 0, true),
            ("Copper and Slate", 0, true),
            ("Copper et Slate", 0, false),
            ("Reed and Fen", 1, true),
            // An English name's `&` is not German `und`.
            ("Reed und Fen", 1, false),
        ] {
            let observed = canonical_lookup_key(raw);
            let name = &bucket.names[index].name;
            // The candidate filter may over-select; the comparison decides.
            if expected {
                assert!(
                    bucket
                        .possible_matches(&observed, None, Some(0))
                        .contains(&index),
                    "{raw}"
                );
            }
            assert_eq!(
                spelling_distance(&observed, raw, None, name, Some(0)),
                expected.then_some((0, Some("compact"))),
                "{raw}"
            );
        }
    }

    #[test]
    fn indexed_spelling_discovery_prunes_a_large_common_bucket() {
        let mut bucket = SpellingBucket::default();
        for mut n in 0..10_000 {
            let suffix = (0..6)
                .map(|_| {
                    let ch = char::from(b'a' + (n % 26) as u8);
                    n /= 26;
                    ch
                })
                .collect::<String>();
            bucket.insert(entry(&format!("amber meadow autumn {suffix}"), "eng"));
        }
        let target = bucket.names.len();
        bucket.insert(entry("the distant violet harbour", "eng"));
        let candidates = bucket.possible_matches("the distant violet harbor", None, None);
        assert_eq!(candidates, HashSet::from([target]));
        assert!(
            bucket
                .possible_matches("the distant violet planet", None, None)
                .is_empty()
        );
    }
}
