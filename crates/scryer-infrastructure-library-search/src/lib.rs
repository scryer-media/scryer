pub mod fuzzy;

pub use fuzzy::{TitleFuzzyIndex, UiFuzzyHit};

use std::collections::{HashMap, HashSet};

use scryer_application::{AppError, AppResult};
use scryer_domain::{MediaFacet, TaggedAlias, Title, title_spelling};
use scryer_infrastructure_sql::json::decode_stored_json;
use sqlx::{Postgres, QueryBuilder, Row, Sqlite, SqlitePool, Transaction};

const TERM_KIND_NAME: &str = "name";
const TERM_KIND_ALIAS: &str = "alias";
const TERM_KIND_TAGGED_ALIAS: &str = "tagged_alias";
const TERM_KIND_SORT_TITLE: &str = "sort_title";
const TERM_KIND_SLUG: &str = "slug";
const TERM_KIND_NAME_TOKEN: &str = "name_token";
const TERM_KIND_ALIAS_TOKEN: &str = "alias_token";
const TERM_KIND_TAGGED_ALIAS_TOKEN: &str = "tagged_alias_token";
const TERM_KIND_SORT_TITLE_TOKEN: &str = "sort_title_token";
const TERM_KIND_SLUG_TOKEN: &str = "slug_token";

const TERM_WEIGHT_NAME: i64 = 0;
const TERM_WEIGHT_ALIAS: i64 = 100;
const TERM_WEIGHT_TAGGED_ALIAS: i64 = 200;
const TERM_WEIGHT_SORT_TITLE: i64 = 300;
const TERM_WEIGHT_SLUG: i64 = 400;

const DIRECT_EXACT_BASE_RANK: i64 = 0;
const DIRECT_PREFIX_BASE_RANK: i64 = 1_000;
const DIRECT_CONTAINS_BASE_RANK: i64 = 2_000;
const TYPO_BASE_RANK: i64 = 3_000;
const TYPO_TOP_LIMIT: i64 = 50;
const MAX_NORMALIZED_QUERY_CHARS: usize = 512;
const MAX_TYPO_QUERY_TOKENS: usize = 16;

/// A search resolved once and shared by page and aggregate queries.
pub struct ResolvedTitleSearch {
    ranks: Vec<(String, i64)>,
    dialect: fuzzy::TermSourceDialect,
}

impl ResolvedTitleSearch {
    pub async fn resolve(
        index: Option<&TitleFuzzyIndex>,
        facet: Option<MediaFacet>,
        query: Option<&str>,
    ) -> AppResult<Option<Self>> {
        let Some(query) = query.map(str::trim).filter(|query| !query.is_empty()) else {
            return Ok(None);
        };
        let Some(plan) = build_title_search_plan(facet, query) else {
            return Ok(Some(Self {
                ranks: Vec::new(),
                dialect: fuzzy::TermSourceDialect::Sqlite,
            }));
        };
        let ranks = resolve_title_match_ranks(index, &plan).await?;
        Ok(Some(Self {
            ranks,
            dialect: index
                .map(TitleFuzzyIndex::dialect)
                .unwrap_or(fuzzy::TermSourceDialect::Sqlite),
        }))
    }

    /// `title_id_column` is a caller-owned SQL identifier, never user input.
    /// Bind markers use the infrastructure SQL runtime's `{}` convention. The
    /// matched titles travel as one array argument, however many there are.
    pub fn predicate(&self, title_id_column: &str) -> (String, Vec<String>) {
        if self.ranks.is_empty() {
            return ("1 = 0".into(), Vec::new());
        }
        let (sql, ids) = self.membership_sql(
            title_id_column,
            self.ranks.iter().map(|(id, _)| id.as_str()),
        );
        (sql, vec![ids])
    }

    /// An `ORDER BY` term that lists the titles whose own name is exactly the
    /// query before the rest, with its one argument. `None` when no title is
    /// named so, which leaves the caller's order as it is.
    ///
    /// The lanes already hold every match, so this needs no second read.
    /// `title_id_column` is a caller-owned SQL identifier, never user input.
    pub fn exact_name_first_order(&self, title_id_column: &str) -> Option<(String, String)> {
        let exact = self
            .ranks
            .iter()
            .filter(|(_, rank)| *rank == DIRECT_EXACT_BASE_RANK + TERM_WEIGHT_NAME)
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>();
        if exact.is_empty() {
            return None;
        }
        let (named, ids) = self.membership_sql(title_id_column, exact);
        Some((format!("CASE WHEN {named} THEN 0 ELSE 1 END"), ids))
    }

    /// A test that the column names one of `ids`, which travel as one array
    /// argument.
    fn membership_sql<'a>(
        &self,
        title_id_column: &str,
        ids: impl IntoIterator<Item = &'a str>,
    ) -> (String, String) {
        let listed = match self.dialect {
            fuzzy::TermSourceDialect::Postgres => {
                "SELECT matched.value \
                 FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS matched(value)"
            }
            fuzzy::TermSourceDialect::Sqlite => "SELECT value FROM json_each({})",
        };
        let ids = ids.into_iter().collect::<Vec<_>>();
        // A list of strings always encodes.
        let ids = scryer_codec::json::to_string(&ids).unwrap_or_else(|_| "[]".into());
        (format!("{title_id_column} IN ({listed})"), ids)
    }
}

/// Every title the search matches and its rank: the direct lanes and the typo
/// lane together, the lower rank winning where both name a title.
///
/// A missing or unavailable index is an error: both lanes read it.
pub async fn resolve_title_match_ranks(
    index: Option<&fuzzy::TitleFuzzyIndex>,
    plan: &TitleSearchPlan,
) -> AppResult<Vec<(String, i64)>> {
    let index =
        index.ok_or_else(|| AppError::Repository("title fuzzy index is not attached".into()))?;
    let mut best = index
        .ui_contains_ranks(
            &plan.normalized_query,
            &plan.facet_names(),
            fuzzy::ContainsLaneRanks {
                exact: DIRECT_EXACT_BASE_RANK,
                prefix: DIRECT_PREFIX_BASE_RANK,
                contains: DIRECT_CONTAINS_BASE_RANK,
            },
        )
        .await?
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();
    for (title_id, rank) in typo_title_ranks(plan, &fuzzy_typo_hits(index, plan).await?) {
        best.entry(title_id)
            .and_modify(|current| *current = (*current).min(rank))
            .or_insert(rank);
    }
    let mut ranks = best.into_iter().collect::<Vec<_>>();
    ranks.sort();
    Ok(ranks)
}

/// [`resolve_title_match_ranks`]'s answer as one argument: an array of
/// `[title_id, rank]` pairs.
pub fn title_match_ranks_json(ranks: &[(String, i64)]) -> String {
    // Each pair encodes as a two-element array; strings and integers always
    // encode.
    scryer_codec::json::to_string(ranks).unwrap_or_else(|_| "[]".into())
}

/// A `SELECT` of `title_id, rank` rows over one [`title_match_ranks_json`]
/// argument, in the infrastructure SQL runtime's `{}` convention.
pub fn title_match_ranks_rows_sql(postgres: bool) -> &'static str {
    if postgres {
        "SELECT pair.value->>0 AS title_id, CAST(pair.value->>1 AS BIGINT) AS rank \
         FROM jsonb_array_elements(CAST({} AS JSONB)) AS pair(value)"
    } else {
        "SELECT json_extract(value, '$[0]') AS title_id, json_extract(value, '$[1]') AS rank \
         FROM json_each({})"
    }
}

/// The ranking CTE for the UI library search on SQLite: `ranked_title_matches`
/// holds `ranks`, bound as one argument.
pub fn push_title_match_ranks_cte(builder: &mut QueryBuilder<Sqlite>, ranks: &[(String, i64)]) {
    builder.push(
        "WITH ranked_title_matches(title_id, rank) AS (
             SELECT json_extract(value, '$[0]'), json_extract(value, '$[1]')
             FROM json_each(",
    );
    builder.push_bind(title_match_ranks_json(ranks));
    builder.push(")) ");
}

#[derive(Clone, Debug)]
pub struct TitleSearchPlan {
    normalized_query: String,
    query_tokens: Vec<String>,
    facets: Vec<MediaFacet>,
}

impl TitleSearchPlan {
    /// The tokens the typo lane asks the fuzzy index about.
    pub fn query_tokens(&self) -> &[String] {
        &self.query_tokens
    }

    pub fn facet_names(&self) -> Vec<&'static str> {
        self.facets.iter().map(MediaFacet::as_str).collect()
    }
}

/// One projected name. `normalized_term` is the lenient (diacritic-folded)
/// form the UI query builder matches against; `literal_term` is the
/// diacritic-preserving lookup form release and import resolution key on.
/// Everything else is what the in-memory resolver index used to compute per
/// process: the bucket key (facet is on the row, script and numbers here), the
/// length band, and the equality keys that are not bounded edit distances.
#[derive(Clone, Debug)]
pub struct TitleSearchTerm {
    pub term_kind: &'static str,
    pub raw_term: String,
    pub normalized_term: String,
    pub literal_term: String,
    /// `literal_term` with a trailing `19xx`/`20xx` removed. Collision
    /// counting groups on this, so `Tide Chart` and `Tide Chart 2023` are one
    /// identity shape.
    pub stripped_year_key: String,
    /// The form the spelling lane compares: the lookup form without a name's
    /// own trailing year. `match_year` is the year that name then asserts,
    /// falling back to the title's.
    pub match_term: String,
    pub match_year: Option<i32>,
    pub script: &'static str,
    pub numbers_key: String,
    pub char_length: i64,
    /// Romanization variance is not a bounded edit distance, so a
    /// Levenshtein-shaped filter can miss it; it needs its own equality key.
    pub romanization_key: Option<String>,
    pub language_tag: Option<String>,
    /// ICU sort keys, one per collation profile the name qualifies for. Only
    /// comparable against keys written by the same collation-data version,
    /// which `title_search_meta.collation_version` records.
    pub collation_keys: Vec<(&'static str, Vec<u8>)>,
    pub weight: i64,
    pub title_year: Option<i32>,
    /// A name the projection derived for the title rather than one the title
    /// holds. Another title's derived names never count as holding a name.
    pub derived: bool,
}

/// The facet a title's names are filed under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectedFacet {
    Known(MediaFacet),
    /// A facet this build cannot read, exactly as the title stores it. Its
    /// names are kept, so a release that could be this title stays ambiguous,
    /// but the search index leaves them out.
    Unreadable(String),
}

impl ProjectedFacet {
    fn from_stored(stored: String) -> Self {
        match MediaFacet::from_stored(&stored) {
            Ok(facet) => Self::Known(facet),
            Err(_) => Self::Unreadable(stored),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(facet) => facet.as_str(),
            Self::Unreadable(stored) => stored,
        }
    }

    /// Whether the reference bundle's scene names are for this title.
    fn has_scene_names(&self) -> bool {
        matches!(self, Self::Known(facet) if scryer_application::facet_definition(facet).has_episodes)
    }

    /// The facet whose written forms the title's names take. An unreadable one
    /// takes a film's, the widest set, so every name it might answer to counts.
    fn written_as(&self) -> &MediaFacet {
        match self {
            Self::Known(facet) => facet,
            Self::Unreadable(_) => &MediaFacet::Movie,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TitleSearchProjectionSource {
    pub title_id: String,
    pub facet: ProjectedFacet,
    pub name: String,
    pub sort_title: Option<String>,
    pub slug: Option<String>,
    pub aliases: Vec<String>,
    pub tagged_aliases: Vec<TaggedAlias>,
    /// The language the untagged names are in. Tagged aliases carry their own,
    /// and the collation profile and the romanization key both depend on it.
    pub metadata_language: Option<String>,
    pub year: Option<i32>,
    /// The series' TVDB id, which is what the reference bundle's scene names
    /// are keyed on.
    pub tvdb_id: Option<i64>,
}

fn tvdb_id_of(external_ids: &[scryer_domain::ExternalId]) -> Option<i64> {
    external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("tvdb"))
        .and_then(|id| id.value.trim().parse().ok())
}

impl From<&Title> for TitleSearchProjectionSource {
    fn from(title: &Title) -> Self {
        let title = title.with_custom_search_aliases();
        Self {
            title_id: title.id.clone(),
            facet: ProjectedFacet::Known(title.facet.clone()),
            name: title.name.clone(),
            sort_title: title.sort_title.clone(),
            slug: title.slug.clone(),
            aliases: title.aliases.clone(),
            tagged_aliases: title.tagged_aliases.clone(),
            metadata_language: title.metadata_language.clone(),
            year: title.year,
            tvdb_id: tvdb_id_of(&title.external_ids),
        }
    }
}

impl TitleSearchProjectionSource {
    /// The same source with more tagged aliases — the cour names a numbering
    /// bridge carries. `build_title_search_terms` deduplicates, so a cour name
    /// the title already answers to costs nothing here.
    fn with_tagged_aliases(&self, extra: Vec<TaggedAlias>) -> Self {
        let mut source = self.clone();
        source.tagged_aliases.extend(extra);
        source
    }
}

/// The UI's lenient form. One normalizer: this is
/// [`scryer_domain::title_spelling::title_search_lenient_form`], which is
/// `normalize_title_spelling` with diacritics folded away, `&` spelled out,
/// stray symbols treated as separators and initialisms joined. The projection
/// stores it beside the diacritic-preserving literal that release and import
/// resolution key on, so both consumers see one normalization of a name.
pub fn normalize_title_search_text(raw: &str) -> String {
    scryer_domain::title_spelling::title_search_lenient_form(raw)
}

fn truncate_chars(value: String, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value;
    }
    value.chars().take(max_chars).collect()
}

/// How many edits the typo lane tolerates for a token of this length, on the
/// hundredths-of-an-edit scale the rank arithmetic multiplies.
fn max_typo_distance(query_char_count: usize) -> i64 {
    match query_char_count {
        0..=5 => 100,
        6..=10 => 150,
        _ => 200,
    }
}

/// The automaton the fuzzy index runs counts whole edits, so the band above
/// rounds *down*: it is asked for exactly the number of whole edits
/// [`typo_title_ranks`] will accept, never more. Asking for the rounded-up
/// distance is not free tolerance — the extra edit admits hits the precision
/// check then throws away, and because the index ranks these hits by a
/// constant score they can displace real ones out of the per-token limit.
/// A band below one whole edit still asks for one: a typo lane that tolerates
/// nothing is not a typo lane.
pub fn fuzzy_typo_distance(query_char_count: usize) -> u8 {
    max_typo_distance(query_char_count).div_euclid(100).max(1) as u8
}

fn max_typo_length_delta(query_char_count: usize) -> i64 {
    match query_char_count {
        0..=5 => 1,
        6..=10 => 2,
        _ => 3,
    }
}

/// The first character of a short token, and its last, have to survive the
/// typo: without this a four-character query reaches every four-character
/// name in the library. This was a SQL predicate on the projected token and
/// is now applied to the token the index returned; the rule is unchanged.
fn typo_boundary_chars(query_token: &str) -> Option<(String, String)> {
    let mut chars = query_token.chars();
    let first = chars.next()?;
    let last = query_token.chars().last()?;
    Some((first.to_string(), last.to_string()))
}

/// Levenshtein distance with transpositions, given up on once it exceeds
/// `bound`. Only ever run against the handful of candidates the index
/// returned, never across the projection.
fn bounded_edit_distance(left: &str, right: &str, bound: usize) -> Option<usize> {
    let left = left.chars().collect::<Vec<_>>();
    let right = right.chars().collect::<Vec<_>>();
    if left.len().abs_diff(right.len()) > bound {
        return None;
    }
    let mut previous_previous: Vec<usize> = Vec::new();
    let mut previous = (0..=right.len()).collect::<Vec<_>>();
    let mut current = vec![0usize; right.len() + 1];
    for (i, left_char) in left.iter().enumerate() {
        current[0] = i + 1;
        for (j, right_char) in right.iter().enumerate() {
            let substitution = previous[j] + usize::from(left_char != right_char);
            let mut best = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
            if i > 0 && j > 0 && left[i] == right[j - 1] && left[i - 1] == *right_char {
                best = best.min(previous_previous[j - 1] + 1);
            }
            current[j + 1] = best;
        }
        if current.iter().min().copied().unwrap_or(usize::MAX) > bound {
            return None;
        }
        previous_previous = std::mem::replace(&mut previous, current.clone());
    }
    Some(previous[right.len()]).filter(|distance| *distance <= bound)
}

pub fn build_title_search_plan(facet: Option<MediaFacet>, query: &str) -> Option<TitleSearchPlan> {
    let normalized_query = truncate_chars(
        normalize_title_search_text(query),
        MAX_NORMALIZED_QUERY_CHARS,
    );
    if normalized_query.is_empty() {
        return None;
    }

    let query_tokens = normalized_query
        .split_whitespace()
        .filter(|token| token.chars().count() >= 4)
        .take(MAX_TYPO_QUERY_TOKENS)
        .map(str::to_string)
        .collect::<Vec<_>>();
    let facets = facet.map(|facet| vec![facet]).unwrap_or_else(|| {
        scryer_application::facet_definitions()
            .iter()
            .map(|definition| definition.facet.clone())
            .collect()
    });

    Some(TitleSearchPlan {
        normalized_query,
        query_tokens,
        facets,
    })
}

fn required_typo_token_matches(token_count: usize) -> i64 {
    if token_count <= 1 { 1 } else { 2 }
}

/// Turn raw fuzzy hits into one rank per title.
///
/// This is the precision half of the typo lane, and it is deliberately the
/// same arithmetic and the same guards the SQL lane applied: the index only
/// replaced candidate generation. A hit has to survive the length band, the
/// boundary characters and an exact bounded edit distance before it counts,
/// and a multi-token query still needs two distinct tokens to match.
pub fn typo_title_ranks(plan: &TitleSearchPlan, hits: &[UiFuzzyHit]) -> Vec<(String, i64)> {
    if plan.query_tokens.is_empty() || plan.normalized_query.chars().count() < 4 {
        return Vec::new();
    }
    // (title, token) -> (best weight, best distance)
    let mut best: std::collections::HashMap<(String, String), (i64, i64)> =
        std::collections::HashMap::new();
    for hit in hits {
        let token_chars = hit.token_key.chars().count();
        let matched_chars = hit.matched_term.chars().count();
        if (matched_chars as i64 - token_chars as i64).abs() > max_typo_length_delta(token_chars) {
            continue;
        }
        if let Some((first_char, last_char)) = typo_boundary_chars(&hit.token_key) {
            if !hit.matched_term.starts_with(&first_char) {
                continue;
            }
            if (token_chars <= 5 || plan.query_tokens.len() == 1)
                && !hit.matched_term.ends_with(&last_char)
            {
                continue;
            }
        }
        let bound = max_typo_distance(token_chars);
        let Some(distance) = bounded_edit_distance(
            &hit.matched_term,
            &hit.token_key,
            bound.div_euclid(100) as usize,
        ) else {
            continue;
        };
        let distance = (distance as i64) * 100;
        if distance > bound {
            continue;
        }
        let key = (hit.title_id.clone(), hit.token_key.clone());
        let entry = best.entry(key).or_insert((hit.weight, distance));
        entry.0 = entry.0.min(hit.weight);
        entry.1 = entry.1.min(distance);
    }

    let mut per_title: std::collections::HashMap<String, (i64, i64, i64)> =
        std::collections::HashMap::new();
    for ((title_id, _token), (weight, distance)) in best {
        let entry = per_title.entry(title_id).or_insert((0, 0, i64::MAX));
        entry.0 += 1;
        entry.1 += distance;
        entry.2 = entry.2.min(weight);
    }

    let required = required_typo_token_matches(plan.query_tokens.len());
    let token_count = plan.query_tokens.len() as i64;
    let mut ranks = per_title
        .into_iter()
        .filter(|(_title, (matched, _sum, _weight))| *matched >= required)
        .map(|(title_id, (matched, distance_sum, weight))| {
            (
                title_id,
                TYPO_BASE_RANK + (token_count - matched) * 50 + distance_sum * 100 + weight,
            )
        })
        .collect::<Vec<_>>();
    ranks.sort();
    ranks
}

/// Ask the fuzzy index for this plan's typo candidates.
pub async fn fuzzy_typo_hits(
    index: &fuzzy::TitleFuzzyIndex,
    plan: &TitleSearchPlan,
) -> AppResult<Vec<UiFuzzyHit>> {
    if plan.query_tokens.is_empty() || plan.normalized_query.chars().count() < 4 {
        return Ok(Vec::new());
    }
    index
        .ui_candidates(
            &plan.query_tokens,
            &plan.facet_names(),
            fuzzy_typo_distance,
            TYPO_TOP_LIMIT as usize,
        )
        .await
}

/// One row's spelling facts, computed once from the raw name and shared by
/// the full-name row and its token rows.
struct SpellingFacts {
    literal: String,
    stripped_year_key: String,
    script: &'static str,
    numbers_key: String,
    romanization_key: Option<String>,
    collation_keys: Vec<(&'static str, Vec<u8>)>,
}

/// `match_term` is the form the spelling lane compares (see
/// [`title_spelling::title_match_form`]); the equality keys are computed from
/// it, not from the literal, because a name that dates itself is compared
/// without its year.
///
/// The locale keys are built from the name's own letters, the same text the
/// in-memory matcher keys: the match form folds accents away, and a locale
/// profile has to see them (`ü` equals `ue` under the German phonebook order).
fn spelling_facts(raw_term: &str, language: Option<&str>, match_term: &str) -> SpellingFacts {
    let literal = title_spelling::title_lookup_form(raw_term);
    let written = title_spelling::title_spelling_text(raw_term, match_term);
    let collation_keys = title_spelling::title_spelling_profiles(&written, language)
        .into_iter()
        .filter_map(|profile| {
            title_spelling::title_spelling_key(&written, profile).map(|key| (profile, key))
        })
        .collect();
    SpellingFacts {
        stripped_year_key: title_spelling::strip_trailing_year(&literal).to_string(),
        script: title_spelling::title_script(match_term).as_str(),
        // From the term as written, not the lowercased literal: the
        // Roman-numeral rule reads letter case.
        numbers_key: title_spelling::title_numbers_key(raw_term),
        romanization_key: scryer_domain::title_normalization::romanization_key(
            match_term, language,
        ),
        collation_keys,
        literal,
    }
}

#[allow(clippy::too_many_arguments)]
fn push_term_with_tokens(
    terms: &mut Vec<TitleSearchTerm>,
    seen: &mut HashSet<(&'static str, String, String)>,
    term_kind: &'static str,
    token_term_kind: &'static str,
    weight: i64,
    raw_term: &str,
    language: Option<&str>,
    title_name: &str,
    year: Option<i32>,
) {
    let raw_term = raw_term.trim();
    if raw_term.is_empty() {
        return;
    }

    let normalized_term = normalize_title_search_text(raw_term);
    if normalized_term.is_empty() {
        return;
    }

    let (match_term, match_year) = title_spelling::title_match_form(raw_term, title_name, year);
    let facts = spelling_facts(raw_term, language, &match_term);

    if seen.insert((
        term_kind,
        facts.literal.clone(),
        language.unwrap_or_default().to_string(),
    )) {
        terms.push(TitleSearchTerm {
            term_kind,
            raw_term: raw_term.to_string(),
            normalized_term: normalized_term.clone(),
            literal_term: facts.literal.clone(),
            match_term: match_term.clone(),
            match_year,
            stripped_year_key: facts.stripped_year_key.clone(),
            script: facts.script,
            numbers_key: facts.numbers_key.clone(),
            char_length: match_term.chars().count() as i64,
            romanization_key: facts.romanization_key.clone(),
            language_tag: language.map(str::to_string),
            collation_keys: facts.collation_keys.clone(),
            weight,
            title_year: year,
            derived: false,
        });
    }

    // Token rows exist for the UI's per-word typo lane. They are words, not
    // identities, so they carry the token's own spelling facts and never a
    // year: a word inside a name does not date the name.
    for token in normalized_term
        .split_whitespace()
        .filter(|token| token.chars().count() >= 4)
    {
        let token = token.to_string();
        let token_facts = spelling_facts(&token, language, &token);
        // Keyed exactly like the unique index (kind, literal, language) so a
        // projection can never insert a row the index rejects.
        if !seen.insert((
            token_term_kind,
            token_facts.literal.clone(),
            language.unwrap_or_default().to_string(),
        )) {
            continue;
        }
        terms.push(TitleSearchTerm {
            term_kind: token_term_kind,
            raw_term: token.clone(),
            literal_term: token_facts.literal.clone(),
            match_term: token_facts.literal.clone(),
            match_year: None,
            stripped_year_key: token_facts.stripped_year_key,
            script: token_facts.script,
            numbers_key: token_facts.numbers_key,
            char_length: token_facts.literal.chars().count() as i64,
            romanization_key: token_facts.romanization_key,
            language_tag: language.map(str::to_string),
            collation_keys: token_facts.collation_keys,
            normalized_term: token,
            weight,
            title_year: None,
            derived: false,
        });
    }
}

pub fn build_title_search_terms(source: &TitleSearchProjectionSource) -> Vec<TitleSearchTerm> {
    let mut seen = HashSet::<(&'static str, String, String)>::new();
    let mut terms = Vec::new();
    let language = source.metadata_language.as_deref();

    push_term_with_tokens(
        &mut terms,
        &mut seen,
        TERM_KIND_NAME,
        TERM_KIND_NAME_TOKEN,
        TERM_WEIGHT_NAME,
        &source.name,
        language,
        &source.name,
        source.year,
    );

    if let Some(sort_title) = source.sort_title.as_deref() {
        push_term_with_tokens(
            &mut terms,
            &mut seen,
            TERM_KIND_SORT_TITLE,
            TERM_KIND_SORT_TITLE_TOKEN,
            TERM_WEIGHT_SORT_TITLE,
            sort_title,
            language,
            &source.name,
            source.year,
        );
    }

    if let Some(slug) = source.slug.as_deref() {
        push_term_with_tokens(
            &mut terms,
            &mut seen,
            TERM_KIND_SLUG,
            TERM_KIND_SLUG_TOKEN,
            TERM_WEIGHT_SLUG,
            slug,
            language,
            &source.name,
            source.year,
        );
    }

    for alias in &source.aliases {
        push_term_with_tokens(
            &mut terms,
            &mut seen,
            TERM_KIND_ALIAS,
            TERM_KIND_ALIAS_TOKEN,
            TERM_WEIGHT_ALIAS,
            alias,
            language,
            &source.name,
            source.year,
        );
    }

    // A tagged alias carries its own language, which is the whole point of the
    // tag: `x-jat` is what makes a Latin-script name a Japanese romanization.
    for tagged_alias in &source.tagged_aliases {
        push_term_with_tokens(
            &mut terms,
            &mut seen,
            TERM_KIND_TAGGED_ALIAS,
            TERM_KIND_TAGGED_ALIAS_TOKEN,
            TERM_WEIGHT_TAGGED_ALIAS,
            &tagged_alias.name,
            Some(tagged_alias.language.as_str()),
            &source.name,
            source.year,
        );
    }

    terms
}

/// How many titles one rebuild page reads. The catalog is never loaded whole:
/// a rebuild on a large library used to materialize every title row at once.
const REBUILD_PAGE_SIZE: i64 = 500;

pub async fn delete_title_search_projection_tx(
    tx: &mut Transaction<'_, Sqlite>,
    title_id: &str,
) -> AppResult<()> {
    delete_title_search_projection_on_connection(tx, title_id).await
}

async fn delete_title_search_projection_on_connection(
    connection: &mut sqlx::SqliteConnection,
    title_id: &str,
) -> AppResult<()> {
    enqueue_title_for_fuzzy_index(&mut *connection, title_id).await?;

    // The collation keys cascade from the term rows, but SQLite only enforces
    // that when foreign keys are on for this connection, which is not
    // guaranteed for every caller. Deleting them by hand costs one statement.
    sqlx::query(
        "DELETE FROM title_search_collation_keys
         WHERE term_id IN (
             SELECT term_id
             FROM title_search_terms
             WHERE title_id = ?
         )",
    )
    .bind(title_id)
    .execute(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;

    sqlx::query("DELETE FROM title_search_terms WHERE title_id = ?")
        .bind(title_id)
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    Ok(())
}

/// Cour names the title's numbering bridge carries, as tagged aliases.
///
/// A release or an import can be named after a cour rather than after the
/// title, so those names have to be in the projection: it is the one place the
/// resolver looks. The matcher used to fold them in per process, which cost a
/// bridge read per anime title on every rebuild of a catalog-sized index.
///
/// A bridge whose payload no longer parses is treated as absent, matching
/// `get_anime_numbering_bridge`: the bridge is a cache, and refusing to project
/// a title because a stored blob went stale would be worse than projecting it
/// without its cour names.
fn bridge_cour_aliases_from_json(title_id: &str, seasons_json: Option<String>) -> Vec<TaggedAlias> {
    let Some(seasons_json) = seasons_json else {
        return Vec::new();
    };
    match decode_stored_json::<Vec<scryer_domain::AnimeCommunitySeason>>(&seasons_json) {
        Ok(seasons) => scryer_domain::AnimeNumberingBridge {
            seasons,
            ..Default::default()
        }
        .cour_title_aliases(),
        Err(error) => {
            tracing::warn!(
                title_id,
                error = %error,
                "stored anime numbering bridge is unreadable; projecting without its cour names"
            );
            Vec::new()
        }
    }
}

async fn bridge_cour_aliases(
    connection: &mut sqlx::SqliteConnection,
    title_id: &str,
) -> AppResult<Vec<TaggedAlias>> {
    let seasons_json: Option<String> = sqlx::query_scalar(
        "SELECT seasons_json FROM title_anime_numbering_bridges WHERE title_id = ?",
    )
    .bind(title_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(bridge_cour_aliases_from_json(title_id, seasons_json))
}

async fn bridge_cour_aliases_pg(
    connection: &mut sqlx::PgConnection,
    title_id: &str,
) -> AppResult<Vec<TaggedAlias>> {
    let seasons_json: Option<String> = sqlx::query_scalar(
        "SELECT seasons_json FROM title_anime_numbering_bridges WHERE title_id = $1",
    )
    .bind(title_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(bridge_cour_aliases_from_json(title_id, seasons_json))
}

/// The names a release writes for a title that its catalog record does not
/// hold, derived by the same two functions the matcher's fixed sets use
/// ([`scryer_application::scene_aliases_for_title`] and
/// [`scryer_application::written_forms_for_title`]):
///
/// - the scene names the reference bundle gives the title's series;
/// - each name's apostrophe-free and `and` spellings, and a name without its
///   trailing aside when no other title holds that head.
///
/// What the catalog-wide rules ask about other titles is answered from the
/// projection: one indexed read of the scene names, at most one of the
/// compact forms, and at most one of the aside heads.
async fn derived_names(
    connection: &mut sqlx::SqliteConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<Vec<String>> {
    let own = own_names(source);
    let own_refs = own.iter().map(String::as_str).collect::<Vec<_>>();
    let mut added = Vec::new();
    if let Some(tvdb_id) = source.tvdb_id.filter(|_| source.facet.has_scene_names()) {
        let rows = sqlx::query(
            "SELECT name, scene_season FROM scene_numbering_names
              WHERE tvdb_id = ? ORDER BY ordinal",
        )
        .bind(tvdb_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
        let named = rows
            .iter()
            .map(|row| {
                Ok((
                    row.try_get::<String, _>("name")
                        .map_err(|err| AppError::Repository(err.to_string()))?,
                    row.try_get::<Option<i32>, _>("scene_season")
                        .unwrap_or(None),
                ))
            })
            .collect::<AppResult<Vec<_>>>()?;
        let show = scene_show(tvdb_id, named.into_iter());
        if !show.names.is_empty() {
            let probes = compact_probes(&show);
            let owned =
                held_elsewhere(&mut *connection, &source.title_id, "compact_term", &probes).await?;
            added = scryer_application::scene_aliases_for_title(&own_refs, &show, |compact| {
                owned.contains(compact)
            });
        }
    }
    let mut names = own.clone();
    names.extend(added.iter().cloned());
    let names = names.iter().map(String::as_str).collect::<Vec<_>>();
    let heads = scryer_application::aside_heads(&names);
    let held = held_elsewhere(&mut *connection, &source.title_id, "literal_term", &heads).await?;
    added.extend(scryer_application::written_forms_for_title(
        source.facet.written_as(),
        &names,
        &own_name_languages(source),
        |head| held.contains(head),
    ));
    Ok(added)
}

/// PostgreSQL half of [`derived_names`].
async fn derived_names_pg(
    connection: &mut sqlx::PgConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<Vec<String>> {
    let own = own_names(source);
    let own_refs = own.iter().map(String::as_str).collect::<Vec<_>>();
    let mut added = Vec::new();
    if let Some(tvdb_id) = source.tvdb_id.filter(|_| source.facet.has_scene_names()) {
        let rows = sqlx::query(
            "SELECT name, scene_season FROM scene_numbering_names
              WHERE tvdb_id = $1 ORDER BY ordinal",
        )
        .bind(tvdb_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
        let named = rows
            .iter()
            .map(|row| {
                Ok((
                    row.try_get::<String, _>("name")
                        .map_err(|err| AppError::Repository(err.to_string()))?,
                    row.try_get::<Option<i32>, _>("scene_season")
                        .unwrap_or(None),
                ))
            })
            .collect::<AppResult<Vec<_>>>()?;
        let show = scene_show(tvdb_id, named.into_iter());
        if !show.names.is_empty() {
            let probes = compact_probes(&show);
            let owned =
                held_elsewhere_pg(&mut *connection, &source.title_id, "compact_term", &probes)
                    .await?;
            added = scryer_application::scene_aliases_for_title(&own_refs, &show, |compact| {
                owned.contains(compact)
            });
        }
    }
    let mut names = own.clone();
    names.extend(added.iter().cloned());
    let names = names.iter().map(String::as_str).collect::<Vec<_>>();
    let heads = scryer_application::aside_heads(&names);
    let held =
        held_elsewhere_pg(&mut *connection, &source.title_id, "literal_term", &heads).await?;
    added.extend(scryer_application::written_forms_for_title(
        source.facet.written_as(),
        &names,
        &own_name_languages(source),
        |head| held.contains(head),
    ));
    Ok(added)
}

/// The language of each of [`own_names`], in the same order: untagged names
/// are in the title's metadata language, tagged aliases in their own.
fn own_name_languages(source: &TitleSearchProjectionSource) -> Vec<Option<&str>> {
    std::iter::repeat_n(
        source.metadata_language.as_deref(),
        1 + source.aliases.len(),
    )
    .chain(
        source
            .tagged_aliases
            .iter()
            .map(|alias| Some(alias.language.as_str())),
    )
    .collect()
}

fn own_names(source: &TitleSearchProjectionSource) -> Vec<String> {
    std::iter::once(source.name.clone())
        .chain(source.aliases.iter().cloned())
        .chain(source.tagged_aliases.iter().map(|alias| alias.name.clone()))
        .collect()
}

fn scene_show(
    tvdb_id: i64,
    names: impl Iterator<Item = (String, Option<i32>)>,
) -> scryer_application::reference_bundle::SceneNumberingShow {
    scryer_application::reference_bundle::SceneNumberingShow {
        tvdb_id,
        follows_tvdb: false,
        names: names
            .filter(|(name, _)| !name.is_empty())
            .map(
                |(name, scene_season)| scryer_application::reference_bundle::SceneName {
                    name,
                    scene_season,
                },
            )
            .collect(),
        ranges: Vec::new(),
    }
}

/// For each name the series gives only for one season: its lookup key with
/// everything but letters and digits taken out.
fn compact_probes(show: &scryer_application::reference_bundle::SceneNumberingShow) -> Vec<String> {
    let mut free = HashSet::new();
    let mut scoped = Vec::new();
    for name in &show.names {
        let key = title_spelling::title_lookup_form(&name.name);
        if name.scene_season.is_none() {
            free.insert(key);
        } else {
            scoped.push(key);
        }
    }
    let mut probes = Vec::new();
    for key in scoped.into_iter().filter(|key| !free.contains(key)) {
        probes.push(compact_term(&key));
    }
    probes.sort();
    probes.dedup();
    probes.retain(|probe| !probe.is_empty());
    probes
}

/// A lookup form with everything but its letters and digits taken out.
fn compact_term(literal_term: &str) -> String {
    literal_term
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

/// Which of `keys` another title's name lane holds in `column`
/// (`literal_term` or `compact_term`). The key list is one title's names, far
/// below either engine's bind limit.
async fn held_elsewhere(
    connection: &mut sqlx::SqliteConnection,
    title_id: &str,
    column: &'static str,
    keys: &[String],
) -> AppResult<HashSet<String>> {
    if keys.is_empty() {
        return Ok(HashSet::new());
    }
    let mut query = QueryBuilder::<Sqlite>::new(if column == "compact_term" {
        "SELECT DISTINCT compact_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND derived = 0 AND title_id <> "
    } else {
        "SELECT DISTINCT literal_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND derived = 0 AND title_id <> "
    });
    query.push_bind(title_id).push(if column == "compact_term" {
        " AND compact_term IN ("
    } else {
        " AND literal_term IN ("
    });
    let mut separated = query.separated(", ");
    for key in keys {
        separated.push_bind(key);
    }
    separated.push_unseparated(")");
    query
        .build_query_scalar::<String>()
        .fetch_all(&mut *connection)
        .await
        .map(|rows| rows.into_iter().collect())
        .map_err(|err| AppError::Repository(err.to_string()))
}

/// PostgreSQL half of [`held_elsewhere`].
async fn held_elsewhere_pg(
    connection: &mut sqlx::PgConnection,
    title_id: &str,
    column: &'static str,
    keys: &[String],
) -> AppResult<HashSet<String>> {
    if keys.is_empty() {
        return Ok(HashSet::new());
    }
    sqlx::query_scalar::<_, String>(if column == "compact_term" {
        "SELECT DISTINCT compact_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND NOT derived AND title_id <> $1
            AND compact_term = ANY($2)"
    } else {
        "SELECT DISTINCT literal_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND NOT derived AND title_id <> $1
            AND literal_term = ANY($2)"
    })
    .bind(title_id)
    .bind(keys)
    .fetch_all(&mut *connection)
    .await
    .map(|rows| rows.into_iter().collect())
    .map_err(|err| AppError::Repository(err.to_string()))
}

/// The SQLite bind budget one owner probe spends on keys, far below the
/// engine's limit of 32,766.
const OWNER_PROBE_CHUNK: usize = 1_000;

/// Which titles' name lanes hold each key, so a page's titles can each ask
/// whether a key is held by a title other than itself.
type TermOwners = HashMap<String, HashSet<String>>;

fn held_by_other(owners: &TermOwners, title_id: &str, key: &str) -> bool {
    owners
        .get(key)
        .is_some_and(|titles| titles.iter().any(|owner| owner != title_id))
}

/// A rebuild page's derived names, worked out in three steps so every
/// catalog-wide question is asked once for the page: the scene names a
/// page's series carry, which of their compact forms other titles hold, and
/// which aside heads other titles hold. The answers are the same as
/// [`derived_names`] gives one title against the same projection.
struct PageDerivation<'a> {
    sources: &'a [TitleSearchProjectionSource],
    shows: Vec<Option<scryer_application::reference_bundle::SceneNumberingShow>>,
    added: Vec<Vec<String>>,
}

impl<'a> PageDerivation<'a> {
    fn new(
        sources: &'a [TitleSearchProjectionSource],
        mut scene_rows: HashMap<i64, Vec<(String, Option<i32>)>>,
    ) -> Self {
        let shows = sources
            .iter()
            .map(|source| {
                let tvdb_id = source.tvdb_id.filter(|_| source.facet.has_scene_names())?;
                let rows = scene_rows.get(&tvdb_id).cloned().unwrap_or_default();
                let show = scene_show(tvdb_id, rows.into_iter());
                (!show.names.is_empty()).then_some(show)
            })
            .collect();
        scene_rows.clear();
        Self {
            sources,
            shows,
            added: vec![Vec::new(); sources.len()],
        }
    }

    fn tvdb_ids(sources: &[TitleSearchProjectionSource]) -> Vec<i64> {
        let mut ids = sources
            .iter()
            .filter(|source| source.facet.has_scene_names())
            .filter_map(|source| source.tvdb_id)
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    fn compact_probes(&self) -> Vec<String> {
        let mut probes = self
            .shows
            .iter()
            .flatten()
            .flat_map(compact_probes)
            .collect::<Vec<_>>();
        probes.sort();
        probes.dedup();
        probes
    }

    /// Add each title's scene names, and return the aside heads to probe.
    fn add_scene_names(&mut self, compact_owners: &TermOwners) -> Vec<String> {
        let mut heads = Vec::new();
        for (index, source) in self.sources.iter().enumerate() {
            let own = own_names(source);
            if let Some(show) = &self.shows[index] {
                let own_refs = own.iter().map(String::as_str).collect::<Vec<_>>();
                self.added[index] =
                    scryer_application::scene_aliases_for_title(&own_refs, show, |compact| {
                        held_by_other(compact_owners, &source.title_id, compact)
                    });
            }
            let names = self.names(index, own);
            let refs = names.iter().map(String::as_str).collect::<Vec<_>>();
            heads.extend(scryer_application::aside_heads(&refs));
        }
        heads.sort();
        heads.dedup();
        heads
    }

    fn names(&self, index: usize, own: Vec<String>) -> Vec<String> {
        let mut names = own;
        names.extend(self.added[index].iter().cloned());
        names
    }

    /// Add each title's written forms and hand back every title's names.
    fn finish(mut self, literal_owners: &TermOwners) -> Vec<Vec<String>> {
        for (index, source) in self.sources.iter().enumerate() {
            let names = self.names(index, own_names(source));
            let refs = names.iter().map(String::as_str).collect::<Vec<_>>();
            let forms = scryer_application::written_forms_for_title(
                source.facet.written_as(),
                &refs,
                &own_name_languages(source),
                |head| held_by_other(literal_owners, &source.title_id, head),
            );
            self.added[index].extend(forms);
        }
        self.added
    }
}

async fn page_scene_rows(
    connection: &mut sqlx::SqliteConnection,
    tvdb_ids: &[i64],
) -> AppResult<HashMap<i64, Vec<(String, Option<i32>)>>> {
    let mut by_show = HashMap::<i64, Vec<(String, Option<i32>)>>::new();
    if tvdb_ids.is_empty() {
        return Ok(by_show);
    }
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT tvdb_id, name, scene_season FROM scene_numbering_names WHERE tvdb_id IN (",
    );
    let mut separated = query.separated(", ");
    for id in tvdb_ids {
        separated.push_bind(*id);
    }
    separated.push_unseparated(") ORDER BY tvdb_id, ordinal");
    let rows = query
        .build()
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    for row in &rows {
        let tvdb_id: i64 = row
            .try_get("tvdb_id")
            .map_err(|err| AppError::Repository(err.to_string()))?;
        by_show.entry(tvdb_id).or_default().push((
            row.try_get::<String, _>("name")
                .map_err(|err| AppError::Repository(err.to_string()))?,
            row.try_get::<Option<i32>, _>("scene_season")
                .unwrap_or(None),
        ));
    }
    Ok(by_show)
}

async fn page_scene_rows_pg(
    connection: &mut sqlx::PgConnection,
    tvdb_ids: &[i64],
) -> AppResult<HashMap<i64, Vec<(String, Option<i32>)>>> {
    let mut by_show = HashMap::<i64, Vec<(String, Option<i32>)>>::new();
    if tvdb_ids.is_empty() {
        return Ok(by_show);
    }
    let rows = sqlx::query(
        "SELECT tvdb_id, name, scene_season FROM scene_numbering_names
          WHERE tvdb_id = ANY($1) ORDER BY tvdb_id, ordinal",
    )
    .bind(tvdb_ids)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    for row in &rows {
        let tvdb_id: i64 = row
            .try_get("tvdb_id")
            .map_err(|err| AppError::Repository(err.to_string()))?;
        by_show.entry(tvdb_id).or_default().push((
            row.try_get::<String, _>("name")
                .map_err(|err| AppError::Repository(err.to_string()))?,
            row.try_get::<Option<i32>, _>("scene_season")
                .unwrap_or(None),
        ));
    }
    Ok(by_show)
}

/// Which titles' name lanes hold each of `keys` in `column`
/// (`literal_term` or `compact_term`).
async fn term_owners(
    connection: &mut sqlx::SqliteConnection,
    column: &'static str,
    keys: &[String],
) -> AppResult<TermOwners> {
    let mut owners = TermOwners::new();
    for chunk in keys.chunks(OWNER_PROBE_CHUNK) {
        let mut query = QueryBuilder::<Sqlite>::new(if column == "compact_term" {
            "SELECT DISTINCT title_id, compact_term AS term FROM title_search_terms
              WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND derived = 0
                AND compact_term IN ("
        } else {
            "SELECT DISTINCT title_id, literal_term AS term FROM title_search_terms
              WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND derived = 0
                AND literal_term IN ("
        });
        let mut separated = query.separated(", ");
        for key in chunk {
            separated.push_bind(key);
        }
        separated.push_unseparated(")");
        let rows: Vec<(String, String)> = query
            .build_query_as()
            .fetch_all(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        for (title_id, term) in rows {
            owners.entry(term).or_default().insert(title_id);
        }
    }
    Ok(owners)
}

/// PostgreSQL half of [`term_owners`].
async fn term_owners_pg(
    connection: &mut sqlx::PgConnection,
    column: &'static str,
    keys: &[String],
) -> AppResult<TermOwners> {
    let mut owners = TermOwners::new();
    if keys.is_empty() {
        return Ok(owners);
    }
    let rows: Vec<(String, String)> = sqlx::query_as(if column == "compact_term" {
        "SELECT DISTINCT title_id, compact_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND NOT derived
            AND compact_term = ANY($1)"
    } else {
        "SELECT DISTINCT title_id, literal_term FROM title_search_terms
          WHERE term_kind IN ('name', 'alias', 'tagged_alias') AND NOT derived
            AND literal_term = ANY($1)"
    })
    .bind(keys)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    for (title_id, term) in rows {
        owners.entry(term).or_default().insert(title_id);
    }
    Ok(owners)
}

/// One page's derived names, in the page's order. With `pending`, the names
/// a rebuild has set aside count as held too.
async fn page_derived_names(
    connection: &mut sqlx::SqliteConnection,
    sources: &[TitleSearchProjectionSource],
    pending: bool,
) -> AppResult<Vec<Vec<String>>> {
    let scene_rows = page_scene_rows(&mut *connection, &PageDerivation::tvdb_ids(sources)).await?;
    let mut derivation = PageDerivation::new(sources, scene_rows);
    let probes = derivation.compact_probes();
    let mut compact = term_owners(&mut *connection, "compact_term", &probes).await?;
    if pending {
        add_pending_term_owners(&mut *connection, "compact_term", &probes, &mut compact).await?;
    }
    let heads = derivation.add_scene_names(&compact);
    let mut literal = term_owners(&mut *connection, "literal_term", &heads).await?;
    if pending {
        add_pending_term_owners(&mut *connection, "literal_term", &heads, &mut literal).await?;
    }
    Ok(derivation.finish(&literal))
}

/// Add the owners of `keys` among the names a rebuild has set aside.
async fn add_pending_term_owners(
    connection: &mut sqlx::SqliteConnection,
    column: &'static str,
    keys: &[String],
    owners: &mut TermOwners,
) -> AppResult<()> {
    for chunk in keys.chunks(OWNER_PROBE_CHUNK) {
        let mut query = QueryBuilder::<Sqlite>::new(if column == "compact_term" {
            "SELECT DISTINCT title_id, compact_term AS term FROM rebuild_pending_names
              WHERE compact_term IN ("
        } else {
            "SELECT DISTINCT title_id, literal_term AS term FROM rebuild_pending_names
              WHERE literal_term IN ("
        });
        let mut separated = query.separated(", ");
        for key in chunk {
            separated.push_bind(key);
        }
        separated.push_unseparated(")");
        let rows: Vec<(String, String)> = query
            .build_query_as()
            .fetch_all(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        for (title_id, term) in rows {
            owners.entry(term).or_default().insert(title_id);
        }
    }
    Ok(())
}

/// PostgreSQL half of [`add_pending_term_owners`].
async fn add_pending_term_owners_pg(
    connection: &mut sqlx::PgConnection,
    column: &'static str,
    keys: &[String],
    owners: &mut TermOwners,
) -> AppResult<()> {
    if keys.is_empty() {
        return Ok(());
    }
    let rows: Vec<(String, String)> = sqlx::query_as(if column == "compact_term" {
        "SELECT DISTINCT title_id, compact_term FROM rebuild_pending_names
          WHERE compact_term = ANY($1)"
    } else {
        "SELECT DISTINCT title_id, literal_term FROM rebuild_pending_names
          WHERE literal_term = ANY($1)"
    })
    .bind(keys)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    for (title_id, term) in rows {
        owners.entry(term).or_default().insert(title_id);
    }
    Ok(())
}

/// PostgreSQL half of [`page_derived_names`].
async fn page_derived_names_pg(
    connection: &mut sqlx::PgConnection,
    sources: &[TitleSearchProjectionSource],
    pending: bool,
) -> AppResult<Vec<Vec<String>>> {
    let scene_rows =
        page_scene_rows_pg(&mut *connection, &PageDerivation::tvdb_ids(sources)).await?;
    let mut derivation = PageDerivation::new(sources, scene_rows);
    let probes = derivation.compact_probes();
    let mut compact = term_owners_pg(&mut *connection, "compact_term", &probes).await?;
    if pending {
        add_pending_term_owners_pg(&mut *connection, "compact_term", &probes, &mut compact).await?;
    }
    let heads = derivation.add_scene_names(&compact);
    let mut literal = term_owners_pg(&mut *connection, "literal_term", &heads).await?;
    if pending {
        add_pending_term_owners_pg(&mut *connection, "literal_term", &heads, &mut literal).await?;
    }
    Ok(derivation.finish(&literal))
}

/// Each page title's bridge cour names, from one read.
async fn page_bridge_cour_aliases(
    connection: &mut sqlx::SqliteConnection,
    sources: &[TitleSearchProjectionSource],
) -> AppResult<HashMap<String, Vec<TaggedAlias>>> {
    let mut by_title = HashMap::new();
    if sources.is_empty() {
        return Ok(by_title);
    }
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT title_id, seasons_json FROM title_anime_numbering_bridges WHERE title_id IN (",
    );
    let mut separated = query.separated(", ");
    for source in sources {
        separated.push_bind(&source.title_id);
    }
    separated.push_unseparated(")");
    let rows: Vec<(String, Option<String>)> = query
        .build_query_as()
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    for (title_id, seasons_json) in rows {
        let aliases = bridge_cour_aliases_from_json(&title_id, seasons_json);
        by_title.insert(title_id, aliases);
    }
    Ok(by_title)
}

/// PostgreSQL half of [`page_bridge_cour_aliases`].
async fn page_bridge_cour_aliases_pg(
    connection: &mut sqlx::PgConnection,
    sources: &[TitleSearchProjectionSource],
) -> AppResult<HashMap<String, Vec<TaggedAlias>>> {
    let mut by_title = HashMap::new();
    if sources.is_empty() {
        return Ok(by_title);
    }
    let ids = sources
        .iter()
        .map(|source| source.title_id.clone())
        .collect::<Vec<_>>();
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT title_id, seasons_json FROM title_anime_numbering_bridges
          WHERE title_id = ANY($1)",
    )
    .bind(&ids)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    for (title_id, seasons_json) in rows {
        let aliases = bridge_cour_aliases_from_json(&title_id, seasons_json);
        by_title.insert(title_id, aliases);
    }
    Ok(by_title)
}

/// The terms a rebuild writes for `source`: its own names, its bridge cour
/// names and the `derived` names.
fn rebuild_terms(
    source: &TitleSearchProjectionSource,
    cours: &mut HashMap<String, Vec<TaggedAlias>>,
    derived: Vec<String>,
) -> Vec<TitleSearchTerm> {
    let bridged = source.with_tagged_aliases(cours.remove(&source.title_id).unwrap_or_default());
    terms_with_derived(bridged, derived)
}

/// The terms of `source` with the `derived` names added as aliases, each
/// derived alias row marked. A derived name the title already holds stays a
/// held name.
fn terms_with_derived(
    mut source: TitleSearchProjectionSource,
    derived: Vec<String>,
) -> Vec<TitleSearchTerm> {
    let own = own_names(&source)
        .into_iter()
        .map(|name| name.trim().to_string())
        .collect::<HashSet<_>>();
    let marked = derived
        .iter()
        .map(|name| name.trim().to_string())
        .filter(|name| !own.contains(name))
        .collect::<HashSet<_>>();
    source.aliases.extend(derived);
    let mut terms = build_title_search_terms(&source);
    for term in &mut terms {
        term.derived = term.term_kind == TERM_KIND_ALIAS && marked.contains(&term.raw_term);
    }
    terms
}

pub async fn replace_title_search_projection_tx(
    tx: &mut Transaction<'_, Sqlite>,
    title: &Title,
) -> AppResult<()> {
    replace_title_search_projection_source_tx(tx, &TitleSearchProjectionSource::from(title)).await
}

pub async fn replace_title_search_projection_pg_tx(
    tx: &mut Transaction<'_, Postgres>,
    title: &Title,
) -> AppResult<()> {
    replace_title_search_projection_pg_source_tx(tx, &TitleSearchProjectionSource::from(title))
        .await
}

pub async fn replace_title_search_projection_pg_source_tx(
    tx: &mut Transaction<'_, Postgres>,
    source: &TitleSearchProjectionSource,
) -> AppResult<()> {
    replace_title_search_projection_pg_on_connection(&mut *tx, source).await
}

/// One projection row as the comparison sees it: every column a projection
/// write sets, plus the row's collation keys ordered by profile. `term_id` is
/// deliberately absent; it is assigned by the insert, and keeping it is the
/// point of not rewriting an unchanged projection.
#[derive(Debug, PartialEq, Eq)]
struct ProjectedRow {
    facet: String,
    term_kind: String,
    raw_term: String,
    normalized_term: String,
    weight: i64,
    literal_term: String,
    match_term: String,
    match_year: Option<i64>,
    stripped_year_key: String,
    script: String,
    numbers_key: String,
    char_length: i64,
    romanization_key: Option<String>,
    language_tag: Option<String>,
    title_year: Option<i64>,
    derived: bool,
    collation_keys: Vec<(String, Vec<u8>)>,
}

/// The rows a write of `terms` would leave behind, in insert order. Collation
/// keys are keyed by profile with the last one winning, which is what the
/// upserting insert does with a repeated profile.
fn projected_rows(facet: &str, terms: &[TitleSearchTerm]) -> Vec<ProjectedRow> {
    terms
        .iter()
        .map(|term| ProjectedRow {
            facet: facet.to_string(),
            term_kind: term.term_kind.to_string(),
            raw_term: term.raw_term.clone(),
            normalized_term: term.normalized_term.clone(),
            weight: term.weight,
            literal_term: term.literal_term.clone(),
            match_term: term.match_term.clone(),
            match_year: term.match_year.map(i64::from),
            stripped_year_key: term.stripped_year_key.clone(),
            script: term.script.to_string(),
            numbers_key: term.numbers_key.clone(),
            char_length: term.char_length,
            romanization_key: term.romanization_key.clone(),
            language_tag: term.language_tag.clone(),
            title_year: term.title_year.map(i64::from),
            derived: term.derived,
            collation_keys: term
                .collation_keys
                .iter()
                .map(|(profile, key)| (profile.to_string(), key.clone()))
                .collect::<std::collections::BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        })
        .collect()
}

/// The stored rows of one title, in insert order. `$placeholder` is the
/// dialect's first bind marker.
macro_rules! stored_projection_select {
    ($placeholder:literal) => {
        concat!(
            stored_projection_columns!(),
            "FROM title_search_terms WHERE title_id = ",
            $placeholder,
            " ORDER BY term_id"
        )
    };
}

/// The columns [`stored_projected_row`] decodes, with the owning title.
macro_rules! stored_projection_columns {
    () => {
        concat!(
            "SELECT term_id, title_id, facet, term_kind, raw_term, normalized_term, weight, ",
            "literal_term, match_term, match_year, stripped_year_key, script, numbers_key, ",
            "char_length, romanization_key, language_tag, title_year, derived "
        )
    };
}

/// Decode one stored row into `(term_id, row)`, with its keys still empty.
/// A macro rather than a function because the two dialects' row types share
/// no trait that spells these decodes without a wall of bounds.
macro_rules! stored_projected_row {
    ($row:expr) => {{
        let row = $row;
        let get = |error: sqlx::Error| AppError::Repository(error.to_string());
        let term_id: i64 = row.try_get("term_id").map_err(get)?;
        (
            term_id,
            ProjectedRow {
                facet: row.try_get("facet").map_err(get)?,
                term_kind: row.try_get("term_kind").map_err(get)?,
                raw_term: row.try_get("raw_term").map_err(get)?,
                normalized_term: row.try_get("normalized_term").map_err(get)?,
                weight: row.try_get("weight").map_err(get)?,
                literal_term: row.try_get("literal_term").map_err(get)?,
                match_term: row.try_get("match_term").map_err(get)?,
                match_year: row.try_get("match_year").map_err(get)?,
                stripped_year_key: row.try_get("stripped_year_key").map_err(get)?,
                script: row.try_get("script").map_err(get)?,
                numbers_key: row.try_get("numbers_key").map_err(get)?,
                char_length: row.try_get("char_length").map_err(get)?,
                romanization_key: row.try_get("romanization_key").map_err(get)?,
                language_tag: row.try_get("language_tag").map_err(get)?,
                title_year: row.try_get("title_year").map_err(get)?,
                derived: row.try_get("derived").map_err(get)?,
                collation_keys: Vec::new(),
            },
        )
    }};
}

/// Attach `(term_id, profile, key)` triples to the rows they belong to.
///
/// Each row's keys are sorted by profile here, in byte order, to match
/// [`projected_rows`]. The SQL `ORDER BY` cannot be trusted for that: a text
/// column under a locale collation orders profiles differently, and identical
/// rows would then compare unequal on every write.
fn attach_collation_keys(
    rows: Vec<(i64, ProjectedRow)>,
    keys: Vec<(i64, String, Vec<u8>)>,
) -> Vec<ProjectedRow> {
    let mut by_term = std::collections::HashMap::<i64, Vec<(String, Vec<u8>)>>::new();
    for (term_id, profile, key) in keys {
        by_term.entry(term_id).or_default().push((profile, key));
    }
    rows.into_iter()
        .map(|(term_id, mut row)| {
            let mut keys = by_term.remove(&term_id).unwrap_or_default();
            keys.sort_by(|left, right| left.0.cmp(&right.0));
            row.collation_keys = keys;
            row
        })
        .collect()
}

async fn stored_projected_rows(
    connection: &mut sqlx::SqliteConnection,
    title_id: &str,
) -> AppResult<Vec<ProjectedRow>> {
    let rows = sqlx::query(stored_projection_select!("?"))
        .bind(title_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    let mut decoded = Vec::with_capacity(rows.len());
    for row in &rows {
        decoded.push(stored_projected_row!(row));
    }
    let keys: Vec<(i64, String, Vec<u8>)> = sqlx::query_as(
        "SELECT keys.term_id, keys.profile, keys.collation_key
         FROM title_search_collation_keys keys
         JOIN title_search_terms terms ON terms.term_id = keys.term_id
         WHERE terms.title_id = ?
         ORDER BY keys.term_id",
    )
    .bind(title_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(attach_collation_keys(decoded, keys))
}

/// PostgreSQL half of [`stored_projected_rows`].
async fn stored_projected_rows_pg(
    connection: &mut sqlx::PgConnection,
    title_id: &str,
) -> AppResult<Vec<ProjectedRow>> {
    let rows = sqlx::query(stored_projection_select!("$1"))
        .bind(title_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    let mut decoded = Vec::with_capacity(rows.len());
    for row in &rows {
        decoded.push(stored_projected_row!(row));
    }
    let keys: Vec<(i64, String, Vec<u8>)> = sqlx::query_as(
        "SELECT keys.term_id, keys.profile, keys.collation_key
         FROM title_search_collation_keys keys
         JOIN title_search_terms terms ON terms.term_id = keys.term_id
         WHERE terms.title_id = $1
         ORDER BY keys.term_id",
    )
    .bind(title_id)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(attach_collation_keys(decoded, keys))
}

/// Restate one title's projection, but only when it would come out different.
///
/// Most title writes — a hydration refresh, a scan re-persisting what it
/// found, a bridge replace that names the same cours — leave every searchable
/// field as it was. Rewriting the rows anyway would hand out new term ids and
/// claim the title for the fuzzy index, which then commits a segment for a
/// title whose documents it already holds. Comparing first, inside the same
/// transaction, keeps the rows, their ids and the queue untouched in that case.
async fn replace_title_search_projection_pg_on_connection(
    connection: &mut sqlx::PgConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<()> {
    let terms = projected_terms_pg(&mut *connection, source).await?;
    let wanted = projected_rows(source.facet.as_str(), &terms);
    if stored_projected_rows_pg(&mut *connection, &source.title_id).await? == wanted {
        return Ok(());
    }
    write_title_search_projection_pg(connection, source, &terms).await
}

async fn projected_terms_pg(
    connection: &mut sqlx::PgConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<Vec<TitleSearchTerm>> {
    let derived = derived_names_pg(&mut *connection, source).await?;
    let bridged = source
        .with_tagged_aliases(bridge_cour_aliases_pg(&mut *connection, &source.title_id).await?);
    Ok(terms_with_derived(bridged, derived))
}

/// Replace the title's rows with `terms` and claim it for the fuzzy index,
/// unconditionally.
async fn write_title_search_projection_pg(
    connection: &mut sqlx::PgConnection,
    source: &TitleSearchProjectionSource,
    terms: &[TitleSearchTerm],
) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM title_search_collation_keys
         WHERE term_id IN (SELECT term_id FROM title_search_terms WHERE title_id = $1)",
    )
    .bind(&source.title_id)
    .execute(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;

    sqlx::query("DELETE FROM title_search_terms WHERE title_id = $1")
        .bind(&source.title_id)
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    enqueue_title_for_fuzzy_index_pg(&mut *connection, &source.title_id).await?;
    insert_title_search_terms_pg(connection, source, terms).await
}

/// PostgreSQL half of [`insert_title_search_terms`].
async fn insert_title_search_terms_pg(
    connection: &mut sqlx::PgConnection,
    source: &TitleSearchProjectionSource,
    terms: &[TitleSearchTerm],
) -> AppResult<()> {
    let facet = source.facet.as_str();
    for term in terms {
        let term_id: i64 = sqlx::query_scalar(
            "INSERT INTO title_search_terms
             (title_id, facet, term_kind, raw_term, normalized_term, weight,
              literal_term, match_term, match_year, stripped_year_key, script,
              numbers_key, char_length, romanization_key, language_tag, title_year,
              compact_term, derived)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                     $15, $16, $17, $18)
             RETURNING term_id",
        )
        .bind(&source.title_id)
        .bind(facet)
        .bind(term.term_kind)
        .bind(&term.raw_term)
        .bind(&term.normalized_term)
        .bind(term.weight)
        .bind(&term.literal_term)
        .bind(&term.match_term)
        .bind(term.match_year.map(i64::from))
        .bind(&term.stripped_year_key)
        .bind(term.script)
        .bind(&term.numbers_key)
        .bind(term.char_length)
        .bind(&term.romanization_key)
        .bind(&term.language_tag)
        .bind(term.title_year.map(i64::from))
        .bind(compact_term(&term.literal_term))
        .bind(term.derived)
        .fetch_one(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

        for (profile, key) in &term.collation_keys {
            sqlx::query(
                "INSERT INTO title_search_collation_keys (term_id, profile, collation_key)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (term_id, profile) DO UPDATE SET
                    collation_key = EXCLUDED.collation_key",
            )
            .bind(term_id)
            .bind(*profile)
            .bind(key.as_slice())
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        }
    }

    Ok(())
}

/// SQLite half of [`replace_title_search_projection_pg_on_connection`]:
/// restate the projection only when it would come out different.
async fn replace_title_search_projection_source_tx(
    connection: &mut sqlx::SqliteConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<()> {
    let terms = projected_terms(&mut *connection, source).await?;
    let wanted = projected_rows(source.facet.as_str(), &terms);
    if stored_projected_rows(&mut *connection, &source.title_id).await? == wanted {
        return Ok(());
    }
    write_title_search_projection(connection, source, &terms).await
}

async fn projected_terms(
    connection: &mut sqlx::SqliteConnection,
    source: &TitleSearchProjectionSource,
) -> AppResult<Vec<TitleSearchTerm>> {
    let derived = derived_names(&mut *connection, source).await?;
    let bridged =
        source.with_tagged_aliases(bridge_cour_aliases(&mut *connection, &source.title_id).await?);
    Ok(terms_with_derived(bridged, derived))
}

/// Replace the title's rows with `terms` and claim it for the fuzzy index,
/// unconditionally.
async fn write_title_search_projection(
    connection: &mut sqlx::SqliteConnection,
    source: &TitleSearchProjectionSource,
    terms: &[TitleSearchTerm],
) -> AppResult<()> {
    delete_title_search_projection_on_connection(connection, &source.title_id).await?;
    insert_title_search_terms(connection, source, terms).await
}

/// Insert `terms` for a title that holds no rows: nothing is deleted and the
/// title is not claimed for the fuzzy index.
async fn insert_title_search_terms(
    connection: &mut sqlx::SqliteConnection,
    source: &TitleSearchProjectionSource,
    terms: &[TitleSearchTerm],
) -> AppResult<()> {
    let facet = source.facet.as_str();

    for term in terms {
        let term_id: i64 = sqlx::query_scalar(
            "INSERT INTO title_search_terms
             (title_id, facet, term_kind, raw_term, normalized_term, weight,
              literal_term, match_term, match_year, stripped_year_key, script,
              numbers_key, char_length, romanization_key, language_tag, title_year,
              compact_term, derived)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING term_id",
        )
        .bind(&source.title_id)
        .bind(facet)
        .bind(term.term_kind)
        .bind(&term.raw_term)
        .bind(&term.normalized_term)
        .bind(term.weight)
        .bind(&term.literal_term)
        .bind(&term.match_term)
        .bind(term.match_year.map(i64::from))
        .bind(&term.stripped_year_key)
        .bind(term.script)
        .bind(&term.numbers_key)
        .bind(term.char_length)
        .bind(&term.romanization_key)
        .bind(&term.language_tag)
        .bind(term.title_year.map(i64::from))
        .bind(compact_term(&term.literal_term))
        .bind(term.derived)
        .fetch_one(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

        for (profile, key) in &term.collation_keys {
            sqlx::query(
                "INSERT OR REPLACE INTO title_search_collation_keys
                 (term_id, profile, collation_key)
                 VALUES (?, ?, ?)",
            )
            .bind(term_id)
            .bind(*profile)
            .bind(key.as_slice())
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        }
    }

    Ok(())
}

/// Rebuild when the projection is empty, or when it was written with different
/// collation data than this build produces.
///
/// The second case is what lets the projection persist ICU sort keys at all: a
/// key written by one collation-data version is not comparable against a key
/// computed by another, and the mismatch is silent — the lookup simply stops
/// finding rows. Stamping the version and rebuilding on a difference turns
/// that into a one-off cost at start instead of a matching outage.
pub async fn seed_title_search_projection_if_stale(pool: &SqlitePool) -> AppResult<()> {
    let stored_version: Option<String> =
        sqlx::query_scalar("SELECT collation_version FROM title_search_meta WHERE id = 1")
            .fetch_optional(pool)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    let existing_term_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_search_terms")
        .fetch_one(pool)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    if existing_term_count != 0
        && stored_version.as_deref() == Some(title_spelling::title_collation_data_version())
    {
        return Ok(());
    }

    rebuild_title_search_projection(pool).await
}

/// PostgreSQL half of [`seed_title_search_projection_if_stale`].
pub async fn seed_title_search_projection_if_stale_pg(pool: &sqlx::PgPool) -> AppResult<()> {
    let stored_version: Option<String> =
        sqlx::query_scalar("SELECT collation_version FROM title_search_meta WHERE id = 1")
            .fetch_optional(pool)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    let existing_term_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_search_terms")
        .fetch_one(pool)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    if existing_term_count != 0
        && stored_version.as_deref() == Some(title_spelling::title_collation_data_version())
    {
        return Ok(());
    }

    rebuild_title_search_projection_pg(pool).await
}

pub async fn rebuild_title_search_projection(pool: &SqlitePool) -> AppResult<()> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    rebuild_title_search_projection_on_connection(&mut tx).await?;
    tx.commit()
        .await
        .map_err(|err| AppError::Repository(err.to_string()))
}

pub async fn rebuild_title_search_projection_pg(pool: &sqlx::PgPool) -> AppResult<()> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    rebuild_title_search_projection_pg_on_connection(&mut tx).await?;
    tx.commit()
        .await
        .map_err(|err| AppError::Repository(err.to_string()))
}

/// The catalog columns a projection source is read from.
macro_rules! rebuild_title_select {
    ($where:literal) => {
        concat!(
            "SELECT id, name, facet, sort_title, slug, aliases, tagged_aliases_json, ",
            "(SELECT aliases FROM title_search_alias_lists WHERE title_id = titles.id) AS search_aliases, ",
            "metadata_language, year, external_ids FROM titles ",
            $where
        )
    };
}

/// Rows of the rebuild's pending-name table one insert writes: three binds
/// each, far below either engine's limit.
const PENDING_INSERT_CHUNK: usize = 1_000;

/// A title's own name-lane keys, as `(literal_term, compact_term)`: the rows
/// other titles' derived names are judged against.
fn name_lane_keys(terms: &[TitleSearchTerm]) -> impl Iterator<Item = (&str, String)> {
    terms
        .iter()
        .filter(|term| {
            matches!(
                term.term_kind,
                TERM_KIND_NAME | TERM_KIND_ALIAS | TERM_KIND_TAGGED_ALIAS
            )
        })
        .map(|term| (term.literal_term.as_str(), compact_term(&term.literal_term)))
}

/// Which of a page's titles could gain a derived name, whatever names other
/// titles hold: the names each would gain if no other title held anything.
/// Another title holding a name only ever takes a derived name away, so a
/// title that gains nothing here gains nothing against the real catalog.
fn page_may_gain_names(
    sources: &[TitleSearchProjectionSource],
    scene_rows: HashMap<i64, Vec<(String, Option<i32>)>>,
) -> Vec<bool> {
    let unowned = TermOwners::new();
    let mut derivation = PageDerivation::new(sources, scene_rows);
    derivation.add_scene_names(&unowned);
    derivation
        .finish(&unowned)
        .into_iter()
        .map(|names| !names.is_empty())
        .collect()
}

/// Rebuild on the caller's active transaction, including the catalog read.
/// The caller must commit or roll back this connection; restore uses its
/// existing BEGIN IMMEDIATE transaction so the catalog and index stay atomic.
///
/// The catalog is read in pages of [`REBUILD_PAGE_SIZE`] keyed on the last id
/// seen, never with one `fetch_all` of every title.
///
/// The derived names (scene names, written forms) depend on which names other
/// titles hold, so the rebuild runs in two passes to give the same names
/// whatever order the titles come in, and writes each title once:
///
/// 1. every title that cannot gain a derived name is written. A title that
///    might is set aside, with its own name-lane keys kept in a temporary
///    table so that other titles can still be judged against them;
/// 2. each title set aside is written with the derived names it gains against
///    every title's own names, written or set aside.
pub async fn rebuild_title_search_projection_on_connection(
    connection: &mut sqlx::SqliteConnection,
) -> AppResult<()> {
    sqlx::query("DELETE FROM title_search_collation_keys")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    sqlx::query("DELETE FROM title_search_terms")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    for statement in [
        "DROP TABLE IF EXISTS temp.rebuild_pending_names",
        "DROP TABLE IF EXISTS temp.rebuild_pending_titles",
        "CREATE TEMP TABLE rebuild_pending_titles (title_id TEXT NOT NULL PRIMARY KEY)",
        "CREATE TEMP TABLE rebuild_pending_names (
            title_id TEXT NOT NULL,
            literal_term TEXT NOT NULL,
            compact_term TEXT NOT NULL
         )",
        "CREATE INDEX temp.rebuild_pending_names_literal
             ON rebuild_pending_names (literal_term)",
        "CREATE INDEX temp.rebuild_pending_names_compact
             ON rebuild_pending_names (compact_term)",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    }

    // Pass 1. Every row was deleted above, so there is nothing to compare
    // against or delete: insert straight through.
    let mut after_id = String::new();
    loop {
        let sources = rebuild_page(&mut *connection, &after_id, false).await?;
        let Some(last) = sources.last() else {
            break;
        };
        after_id = last.title_id.clone();
        let mut cours = page_bridge_cour_aliases(&mut *connection, &sources).await?;
        let scene_rows =
            page_scene_rows(&mut *connection, &PageDerivation::tvdb_ids(&sources)).await?;
        let may_gain = page_may_gain_names(&sources, scene_rows);
        let mut pending_titles = Vec::new();
        let mut pending_names = Vec::new();
        for (source, may_gain) in sources.iter().zip(may_gain) {
            let terms = rebuild_terms(source, &mut cours, Vec::new());
            if may_gain {
                pending_titles.push(source.title_id.as_str());
                pending_names
                    .extend(name_lane_keys(&terms).map(|(literal, compact)| {
                        (&source.title_id, literal.to_string(), compact)
                    }));
            } else {
                insert_title_search_terms(connection, source, &terms).await?;
            }
        }
        if !pending_titles.is_empty() {
            let mut query =
                QueryBuilder::<Sqlite>::new("INSERT INTO rebuild_pending_titles (title_id) ");
            query.push_values(&pending_titles, |mut row, title_id| {
                row.push_bind(*title_id);
            });
            query
                .build()
                .execute(&mut *connection)
                .await
                .map_err(|err| AppError::Repository(err.to_string()))?;
        }
        for chunk in pending_names.chunks(PENDING_INSERT_CHUNK) {
            let mut query = QueryBuilder::<Sqlite>::new(
                "INSERT INTO rebuild_pending_names (title_id, literal_term, compact_term) ",
            );
            query.push_values(chunk, |mut row, (title_id, literal, compact)| {
                row.push_bind(*title_id)
                    .push_bind(literal)
                    .push_bind(compact);
            });
            query
                .build()
                .execute(&mut *connection)
                .await
                .map_err(|err| AppError::Repository(err.to_string()))?;
        }
    }

    // Pass 2: the titles set aside, each with its derived names.
    let mut after_id = String::new();
    loop {
        let sources = rebuild_page(&mut *connection, &after_id, true).await?;
        let Some(last) = sources.last() else {
            break;
        };
        after_id = last.title_id.clone();
        let mut cours = page_bridge_cour_aliases(&mut *connection, &sources).await?;
        let derived = page_derived_names(&mut *connection, &sources, true).await?;
        for (source, names) in sources.iter().zip(derived) {
            let terms = rebuild_terms(source, &mut cours, names);
            insert_title_search_terms(connection, source, &terms).await?;
        }
    }

    for statement in [
        "DROP TABLE temp.rebuild_pending_names",
        "DROP TABLE temp.rebuild_pending_titles",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    }

    // The stamp bump below invalidates the fuzzy index wholesale, and it
    // rebuilds from the projection this transaction just wrote.
    clear_fuzzy_index_queue_sqlite(connection).await?;
    stamp_collation_version_sqlite(connection).await
}

/// One page of the catalog after `after_id`; with `derived_only`, only the
/// titles the rebuild set derived names aside for.
async fn rebuild_page(
    connection: &mut sqlx::SqliteConnection,
    after_id: &str,
    derived_only: bool,
) -> AppResult<Vec<TitleSearchProjectionSource>> {
    let rows = sqlx::query(if derived_only {
        rebuild_title_select!(
            "WHERE id > ? AND id IN (SELECT title_id FROM rebuild_pending_titles)
             ORDER BY id ASC LIMIT ?"
        )
    } else {
        rebuild_title_select!("WHERE id > ? ORDER BY id ASC LIMIT ?")
    })
    .bind(after_id)
    .bind(REBUILD_PAGE_SIZE)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    rows.iter().map(projection_source_from_row).collect()
}

/// PostgreSQL half of [`rebuild_page`].
async fn rebuild_page_pg(
    connection: &mut sqlx::PgConnection,
    after_id: &str,
    derived_only: bool,
) -> AppResult<Vec<TitleSearchProjectionSource>> {
    let rows = sqlx::query(if derived_only {
        rebuild_title_select!(
            "WHERE id > $1 AND id IN (SELECT title_id FROM rebuild_pending_titles)
             ORDER BY id ASC LIMIT $2"
        )
    } else {
        rebuild_title_select!("WHERE id > $1 ORDER BY id ASC LIMIT $2")
    })
    .bind(after_id)
    .bind(REBUILD_PAGE_SIZE)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    rows.iter().map(projection_source_from_pg_row).collect()
}

/// PostgreSQL half of [`rebuild_title_search_projection_on_connection`].
pub async fn rebuild_title_search_projection_pg_on_connection(
    connection: &mut sqlx::PgConnection,
) -> AppResult<()> {
    sqlx::query("DELETE FROM title_search_collation_keys")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    sqlx::query("DELETE FROM title_search_terms")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;

    for statement in [
        "DROP TABLE IF EXISTS pg_temp.rebuild_pending_names",
        "DROP TABLE IF EXISTS pg_temp.rebuild_pending_titles",
        "CREATE TEMP TABLE rebuild_pending_titles (title_id TEXT NOT NULL PRIMARY KEY)",
        "CREATE TEMP TABLE rebuild_pending_names (
            title_id TEXT NOT NULL,
            literal_term TEXT NOT NULL,
            compact_term TEXT NOT NULL
         )",
        "CREATE INDEX rebuild_pending_names_literal ON rebuild_pending_names (literal_term)",
        "CREATE INDEX rebuild_pending_names_compact ON rebuild_pending_names (compact_term)",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    }

    let mut after_id = String::new();
    loop {
        let sources = rebuild_page_pg(&mut *connection, &after_id, false).await?;
        let Some(last) = sources.last() else {
            break;
        };
        after_id = last.title_id.clone();
        let mut cours = page_bridge_cour_aliases_pg(&mut *connection, &sources).await?;
        let scene_rows =
            page_scene_rows_pg(&mut *connection, &PageDerivation::tvdb_ids(&sources)).await?;
        let may_gain = page_may_gain_names(&sources, scene_rows);
        let mut pending_titles = Vec::new();
        let mut title_ids = Vec::new();
        let mut literals = Vec::new();
        let mut compacts = Vec::new();
        for (source, may_gain) in sources.iter().zip(may_gain) {
            let terms = rebuild_terms(source, &mut cours, Vec::new());
            if may_gain {
                pending_titles.push(source.title_id.clone());
                for (literal, compact) in name_lane_keys(&terms) {
                    title_ids.push(source.title_id.clone());
                    literals.push(literal.to_string());
                    compacts.push(compact);
                }
            } else {
                insert_title_search_terms_pg(connection, source, &terms).await?;
            }
        }
        if !pending_titles.is_empty() {
            sqlx::query(
                "INSERT INTO rebuild_pending_titles (title_id) SELECT * FROM UNNEST($1::text[])",
            )
            .bind(&pending_titles)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        }
        if !title_ids.is_empty() {
            sqlx::query(
                "INSERT INTO rebuild_pending_names (title_id, literal_term, compact_term)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[])",
            )
            .bind(&title_ids)
            .bind(&literals)
            .bind(&compacts)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        }
    }

    let mut after_id = String::new();
    loop {
        let sources = rebuild_page_pg(&mut *connection, &after_id, true).await?;
        let Some(last) = sources.last() else {
            break;
        };
        after_id = last.title_id.clone();
        let mut cours = page_bridge_cour_aliases_pg(&mut *connection, &sources).await?;
        let derived = page_derived_names_pg(&mut *connection, &sources, true).await?;
        for (source, names) in sources.iter().zip(derived) {
            let terms = rebuild_terms(source, &mut cours, names);
            insert_title_search_terms_pg(connection, source, &terms).await?;
        }
    }

    for statement in [
        "DROP TABLE pg_temp.rebuild_pending_names",
        "DROP TABLE pg_temp.rebuild_pending_titles",
    ] {
        sqlx::query(statement)
            .execute(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
    }

    clear_fuzzy_index_queue_pg(connection).await?;
    stamp_collation_version_pg(connection).await
}

/// The stored rows of each title on a page, grouped by title, from two reads.
fn group_stored_rows(
    rows: Vec<(String, i64, ProjectedRow)>,
    keys: Vec<(i64, String, Vec<u8>)>,
) -> HashMap<String, Vec<ProjectedRow>> {
    let mut by_title = HashMap::<String, Vec<(i64, ProjectedRow)>>::new();
    for (title_id, term_id, row) in rows {
        by_title.entry(title_id).or_default().push((term_id, row));
    }
    let mut keys_by_term = HashMap::<i64, Vec<(i64, String, Vec<u8>)>>::new();
    for key in keys {
        keys_by_term.entry(key.0).or_default().push(key);
    }
    by_title
        .into_iter()
        .map(|(title_id, rows)| {
            let keys = rows
                .iter()
                .filter_map(|(term_id, _)| keys_by_term.remove(term_id))
                .flatten()
                .collect();
            (title_id, attach_collation_keys(rows, keys))
        })
        .collect()
}

async fn page_stored_projected_rows(
    connection: &mut sqlx::SqliteConnection,
    sources: &[TitleSearchProjectionSource],
) -> AppResult<HashMap<String, Vec<ProjectedRow>>> {
    if sources.is_empty() {
        return Ok(HashMap::new());
    }
    let mut query = QueryBuilder::<Sqlite>::new(concat!(
        stored_projection_columns!(),
        "FROM title_search_terms WHERE title_id IN ("
    ));
    let mut separated = query.separated(", ");
    for source in sources {
        separated.push_bind(&source.title_id);
    }
    separated.push_unseparated(") ORDER BY term_id");
    let rows = query
        .build()
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    let mut decoded = Vec::with_capacity(rows.len());
    for row in &rows {
        let title_id: String = row
            .try_get("title_id")
            .map_err(|err| AppError::Repository(err.to_string()))?;
        let (term_id, stored) = stored_projected_row!(row);
        decoded.push((title_id, term_id, stored));
    }
    let mut query = QueryBuilder::<Sqlite>::new(
        "SELECT keys.term_id, keys.profile, keys.collation_key
         FROM title_search_collation_keys keys
         JOIN title_search_terms terms ON terms.term_id = keys.term_id
         WHERE terms.title_id IN (",
    );
    let mut separated = query.separated(", ");
    for source in sources {
        separated.push_bind(&source.title_id);
    }
    separated.push_unseparated(") ORDER BY keys.term_id");
    let keys: Vec<(i64, String, Vec<u8>)> = query
        .build_query_as()
        .fetch_all(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(group_stored_rows(decoded, keys))
}

/// PostgreSQL half of [`page_stored_projected_rows`].
async fn page_stored_projected_rows_pg(
    connection: &mut sqlx::PgConnection,
    sources: &[TitleSearchProjectionSource],
) -> AppResult<HashMap<String, Vec<ProjectedRow>>> {
    if sources.is_empty() {
        return Ok(HashMap::new());
    }
    let ids = sources
        .iter()
        .map(|source| source.title_id.clone())
        .collect::<Vec<_>>();
    let rows = sqlx::query(concat!(
        stored_projection_columns!(),
        "FROM title_search_terms WHERE title_id = ANY($1) ORDER BY term_id"
    ))
    .bind(&ids)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    let mut decoded = Vec::with_capacity(rows.len());
    for row in &rows {
        let title_id: String = row
            .try_get("title_id")
            .map_err(|err| AppError::Repository(err.to_string()))?;
        let (term_id, stored) = stored_projected_row!(row);
        decoded.push((title_id, term_id, stored));
    }
    let keys: Vec<(i64, String, Vec<u8>)> = sqlx::query_as(
        "SELECT keys.term_id, keys.profile, keys.collation_key
         FROM title_search_collation_keys keys
         JOIN title_search_terms terms ON terms.term_id = keys.term_id
         WHERE terms.title_id = ANY($1)
         ORDER BY keys.term_id",
    )
    .bind(&ids)
    .fetch_all(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(group_stored_rows(decoded, keys))
}

/// Restate the projection of each of `title_ids`, asking every catalog-wide
/// question once per page of titles instead of once per title.
///
/// Each title ends with the rows [`replace_title_search_projection_tx`] would
/// give it, and a title whose rows would come out the same keeps its rows,
/// their ids and its place out of the fuzzy queue.
///
/// This is for a change to what names are derived from (the scene names), not
/// to the titles' own names: a title's derived rows are never what another
/// title's names are judged against, so while every title's own names are
/// already projected, restating a page together gives the same answer as one
/// title after another.
pub async fn replace_title_search_projections_tx(
    tx: &mut Transaction<'_, Sqlite>,
    title_ids: &[String],
) -> AppResult<()> {
    let connection: &mut sqlx::SqliteConnection = &mut *tx;
    for chunk in title_ids.chunks(REBUILD_PAGE_SIZE as usize) {
        let mut query = QueryBuilder::<Sqlite>::new(rebuild_title_select!("WHERE id IN ("));
        let mut separated = query.separated(", ");
        for title_id in chunk {
            separated.push_bind(title_id);
        }
        separated.push_unseparated(") ORDER BY id ASC");
        let rows = query
            .build()
            .fetch_all(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        let sources = rows
            .iter()
            .map(projection_source_from_row)
            .collect::<AppResult<Vec<_>>>()?;
        let mut cours = page_bridge_cour_aliases(&mut *connection, &sources).await?;
        let derived = page_derived_names(&mut *connection, &sources, false).await?;
        let mut stored = page_stored_projected_rows(&mut *connection, &sources).await?;
        for (source, names) in sources.iter().zip(derived) {
            let terms = rebuild_terms(source, &mut cours, names);
            let wanted = projected_rows(source.facet.as_str(), &terms);
            if stored.remove(&source.title_id).unwrap_or_default() == wanted {
                continue;
            }
            write_title_search_projection(connection, source, &terms).await?;
        }
    }
    Ok(())
}

/// PostgreSQL half of [`replace_title_search_projections_tx`].
pub async fn replace_title_search_projections_pg_tx(
    tx: &mut Transaction<'_, Postgres>,
    title_ids: &[String],
) -> AppResult<()> {
    let connection: &mut sqlx::PgConnection = &mut *tx;
    for chunk in title_ids.chunks(REBUILD_PAGE_SIZE as usize) {
        let rows = sqlx::query(rebuild_title_select!("WHERE id = ANY($1) ORDER BY id ASC"))
            .bind(chunk)
            .fetch_all(&mut *connection)
            .await
            .map_err(|err| AppError::Repository(err.to_string()))?;
        let sources = rows
            .iter()
            .map(projection_source_from_pg_row)
            .collect::<AppResult<Vec<_>>>()?;
        let mut cours = page_bridge_cour_aliases_pg(&mut *connection, &sources).await?;
        let derived = page_derived_names_pg(&mut *connection, &sources, false).await?;
        let mut stored = page_stored_projected_rows_pg(&mut *connection, &sources).await?;
        for (source, names) in sources.iter().zip(derived) {
            let terms = rebuild_terms(source, &mut cours, names);
            let wanted = projected_rows(source.facet.as_str(), &terms);
            if stored.remove(&source.title_id).unwrap_or_default() == wanted {
                continue;
            }
            write_title_search_projection_pg(connection, source, &terms).await?;
        }
    }
    Ok(())
}

/// Claim a title for the fuzzy index, inside the caller's transaction.
///
/// The queue row and the projection rows commit or roll back together, which
/// is the whole point: the index can then be brought up to date from the
/// queue alone, and a write that never landed never claims anything.
async fn enqueue_title_for_fuzzy_index(
    connection: &mut sqlx::SqliteConnection,
    title_id: &str,
) -> AppResult<()> {
    sqlx::query("INSERT INTO title_search_index_queue (title_id) VALUES (?)")
        .bind(title_id)
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

/// PostgreSQL half of [`enqueue_title_for_fuzzy_index`].
async fn enqueue_title_for_fuzzy_index_pg(
    connection: &mut sqlx::PgConnection,
    title_id: &str,
) -> AppResult<()> {
    sqlx::query("INSERT INTO title_search_index_queue (title_id) VALUES ($1)")
        .bind(title_id)
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

async fn clear_fuzzy_index_queue_sqlite(connection: &mut sqlx::SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM title_search_index_queue")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

async fn clear_fuzzy_index_queue_pg(connection: &mut sqlx::PgConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM title_search_index_queue")
        .execute(&mut *connection)
        .await
        .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

async fn stamp_collation_version_sqlite(connection: &mut sqlx::SqliteConnection) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO title_search_meta (id, collation_version, projection_generation)
         VALUES (1, ?, 1)
         ON CONFLICT(id) DO UPDATE SET
            collation_version = excluded.collation_version,
            projection_generation = title_search_meta.projection_generation + 1",
    )
    .bind(title_spelling::title_collation_data_version())
    .execute(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

async fn stamp_collation_version_pg(connection: &mut sqlx::PgConnection) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO title_search_meta (id, collation_version, projection_generation)
         VALUES (1, $1, 1)
         ON CONFLICT (id) DO UPDATE SET
            collation_version = EXCLUDED.collation_version,
            projection_generation = title_search_meta.projection_generation + 1",
    )
    .bind(title_spelling::title_collation_data_version())
    .execute(&mut *connection)
    .await
    .map_err(|err| AppError::Repository(err.to_string()))?;
    Ok(())
}

/// The catalog's aliases followed by the operator's own search aliases.
fn aliases_with_search_aliases(
    mut aliases: Vec<String>,
    search_aliases: Vec<String>,
) -> Vec<String> {
    aliases.extend(search_aliases.into_iter().filter(|alias| !alias.is_empty()));
    aliases
}

fn projection_source_from_row(
    row: &sqlx::sqlite::SqliteRow,
) -> AppResult<TitleSearchProjectionSource> {
    let facet_raw: String = row
        .try_get("facet")
        .map_err(|err| AppError::Repository(err.to_string()))?;
    let aliases_json: String = row.try_get("aliases").unwrap_or_else(|_| "[]".to_string());
    let tagged_aliases_json: String = row
        .try_get("tagged_aliases_json")
        .unwrap_or_else(|_| "[]".to_string());

    Ok(TitleSearchProjectionSource {
        title_id: row
            .try_get("id")
            .map_err(|err| AppError::Repository(err.to_string()))?,
        facet: ProjectedFacet::from_stored(facet_raw),
        name: row
            .try_get("name")
            .map_err(|err| AppError::Repository(err.to_string()))?,
        sort_title: row.try_get("sort_title").unwrap_or(None),
        slug: row.try_get("slug").unwrap_or(None),
        aliases: aliases_with_search_aliases(
            decode_stored_json(&aliases_json)?,
            decode_stored_json(
                // SQLite reads NULL as "" unless the read allows for it.
                row.try_get::<Option<String>, _>("search_aliases")
                    .map_err(|err| AppError::Repository(err.to_string()))?
                    .as_deref()
                    .unwrap_or("[]"),
            )?,
        ),
        tagged_aliases: decode_stored_json(&tagged_aliases_json)?,
        metadata_language: row.try_get("metadata_language").unwrap_or(None),
        year: row.try_get("year").unwrap_or(None),
        tvdb_id: tvdb_id_of(
            &decode_stored_json::<Vec<scryer_domain::ExternalId>>(
                &row.try_get::<String, _>("external_ids")
                    .unwrap_or_else(|_| "[]".into()),
            )
            .unwrap_or_default(),
        ),
    })
}

/// PostgreSQL keeps `aliases` and `tagged_aliases_json` as `jsonb`, so they
/// are read as the column's JSON text and decoded straight to `T`.
fn pg_json_column<T: serde::de::DeserializeOwned + Default>(
    row: &sqlx::postgres::PgRow,
    column: &str,
) -> AppResult<T> {
    let Ok(raw) = row.try_get::<scryer_infrastructure_sql::json::JsonbRaw<'_>, _>(column) else {
        return Ok(T::default());
    };
    scryer_codec::json::from_slice_bounded(
        raw.0,
        scryer_infrastructure_sql::json::STORED_JSON_LIMITS,
    )
    .map_err(|err| AppError::Repository(err.to_string()))
}

fn projection_source_from_pg_row(
    row: &sqlx::postgres::PgRow,
) -> AppResult<TitleSearchProjectionSource> {
    let facet_raw: String = row
        .try_get("facet")
        .map_err(|err| AppError::Repository(err.to_string()))?;

    Ok(TitleSearchProjectionSource {
        title_id: row
            .try_get("id")
            .map_err(|err| AppError::Repository(err.to_string()))?,
        facet: ProjectedFacet::from_stored(facet_raw),
        name: row
            .try_get("name")
            .map_err(|err| AppError::Repository(err.to_string()))?,
        sort_title: row.try_get("sort_title").unwrap_or(None),
        slug: row.try_get("slug").unwrap_or(None),
        aliases: aliases_with_search_aliases(
            pg_json_column(row, "aliases")?,
            pg_json_column(row, "search_aliases")?,
        ),
        tagged_aliases: pg_json_column(row, "tagged_aliases_json")?,
        metadata_language: row.try_get("metadata_language").unwrap_or(None),
        year: row.try_get("year").unwrap_or(None),
        tvdb_id: tvdb_id_of(
            &pg_json_column::<Vec<scryer_domain::ExternalId>>(row, "external_ids")
                .unwrap_or_default(),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linguistic_projection_preserves_spelling_and_language_provenance() {
        let source = TitleSearchProjectionSource {
            title_id: "local-show".into(),
            facet: ProjectedFacet::Known(MediaFacet::Series),
            name: "Over the Atlantic".into(),
            sort_title: None,
            slug: None,
            aliases: vec![],
            tagged_aliases: vec![
                TaggedAlias {
                    name: "Över Atlanten".into(),
                    language: "swe".into(),
                    country: None,
                },
                TaggedAlias {
                    name: "Over Atlanten".into(),
                    language: "swe".into(),
                    country: None,
                },
                TaggedAlias {
                    name: "Över Atlanten".into(),
                    language: "dan".into(),
                    country: None,
                },
            ],
            metadata_language: Some("eng".into()),
            year: Some(2019),
            tvdb_id: None,
        };
        let terms = build_title_search_terms(&source);
        let aliases: Vec<_> = terms
            .iter()
            .filter(|term| term.term_kind == TERM_KIND_TAGGED_ALIAS)
            .collect();
        // `Över` and `Over` share one lookup form; the Danish alias keeps its
        // own language.
        assert_eq!(
            aliases.len(),
            2,
            "aliases differing only by a Latin diacritic share one term per language"
        );
    }

    /// The index must be asked for exactly the whole-edit distance the
    /// precision check accepts. These are the two halves of one decision in
    /// two functions, so they are pinned together: a band edited in
    /// [`max_typo_distance`] moves both, and a rounding change in either one
    /// breaks this.
    #[test]
    fn the_typo_lane_asks_for_the_distance_it_will_accept() {
        for query_char_count in 0..40usize {
            let accepted = max_typo_distance(query_char_count).div_euclid(100) as u8;
            let requested = fuzzy_typo_distance(query_char_count);
            assert_eq!(
                requested,
                accepted.max(1),
                "token of {query_char_count} characters: the index is asked for \
                 {requested} edits but the rank check bounds at {accepted}"
            );
        }
        // One sample per band, so the bands themselves are visible here.
        assert_eq!(fuzzy_typo_distance(3), 1);
        assert_eq!(fuzzy_typo_distance(8), 1);
        assert_eq!(fuzzy_typo_distance(14), 2);
    }
}
