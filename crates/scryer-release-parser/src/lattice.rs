//! Lattice core: span proposals + exact best-path search.
//!
//! Decides the title boundary, the numbering identity and the family.
//! Every recogniser proposes labelled spans with a score and an evidence code;
//! dynamic programming then finds the exact best non-overlapping path under
//! the zone order `prefix -> title -> [title year] -> identity -> metadata`.
//! The chosen zones are turned back into a `ParseState` and fed through the
//! `apply_context` / `build_candidate` / enrichment code.
//!
//! No pruning or caps take part in the search. Readings are enumerated per
//! identity span (and per title end for identity-less readings), each with its
//! exact best completion, so the margin between the top two distinct readings
//! is a real score difference.

use super::*;

// ---------- features and weights ----------
//
// Every score in the lattice is `fixed + sum(weight[f] * count[f])` over a
// sparse feature vector. `fixed` holds the recognisers' own bonuses and
// the family seed scores; every hand-set lattice weight and every
// structural template below is a weighted feature. Hard constraints (which
// families a facet allows, which spans a recogniser proposes, the vetoed
// shapes that are filtered out) are not features and never change.

macro_rules! base_features {
    ($($name:ident = $hand:expr),* $(,)?) => {
        #[allow(non_camel_case_types, dead_code)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum B { $($name),* }
        pub(crate) const BASE_NAMES: &[&str] = &[$(stringify!($name)),*];
        const BASE_HAND: &[i32] = &[$($hand),*];
    };
}

base_features! {
    // claims
    unclaimed = -5,
    unresolved_anchor = -10,
    prefix_bracket_skip = -2,
    prefix_unbracketed_meta = -2,
    prefix_displaced = -15,
    gap_anchor = -10,
    meta_token = 1,
    leading_group = 4,
    release_group = 4,
    // p2p_tail, scored: a whole trailing hyphen chain as the group
    group_hyphen_chain = -6,
    // p2p_tail, scored: a trailing bracket holding a tag word as the group
    group_tag_word = -6,
    year = 12,
    year_last = 4,
    year_context = 8,
    episode_title_hit = 10,
    trailing_text = -1,
    // title zone
    title_word = 0,
    title_numeric = -1,
    title_meta_word = -8,
    title_identity_marker = -20,
    title_strong_anchor = -20,
    context_title_canonical = 22,
    context_title_alias = 25,
    context_title_miss = -10,
    empty_title = -20,
    // identity
    no_identity = -45,
    identity_context_hit = 20,
    identity_context_miss = -15,
    vetoed_reading = -30,
    identity_in_context_title = -50,
    concat_season_episode = 16,
    concat_anime_facet = -20,
    bare_absolute = 8,
    bare_absolute_after_hyphen = 20,
    bare_absolute_range = 12,
    bare_absolute_uncued = -20,
    // rts_movie_number competitor: a film reading of `Title - Movie 2`
    movie_word_number = 30,
    movie_number_absolute = -60,
    repeated_episode_markers = 36,
    decimal_special = 34,
    fused_short_date = 12,
    alternate_date_order = 26,
    inferred_identity = -12,
    title_identity_overlap = -10,
    hyphen_word_title = 40,
    dash_subtitle_title = 10,
    ru_latin_span_title = 70,
    dotted_title_bridge = 40,
    held_title_in_prefix = -40,
    range_season_scope = 12,
    pack_plus_extras = 4,
    // role debt of a span token against the role its family expects
    debt_primary = ALT_ROLE_PRIMARY_DEBT,
    debt_alt_first = ALT_ROLE_FIRST_DEBT,
    debt_alt_second = ALT_ROLE_SECOND_DEBT,
    debt_title_word = TITLE_WORD_AMBIGUITY_DEBT,
}

/// Recogniser evidence codes with their own weighted offset (hand value 0).
const EVIDENCES: &[&str] = &[
    "family:anime_absolute",
    "family:anime_absolute_label",
    "family:daily",
    "family:numbered_special",
    "family:range_pack",
    "family:range_pack_batch_season",
    "family:range_pack_complete_season_bounded",
    "family:range_pack_context_alias_bounded_replacement",
    "family:range_pack_labeled",
    "family:range_pack_localized_collection",
    "family:range_pack_localized_season",
    "family:range_pack_multi_season_bounded",
    "family:range_pack_parenthetical_season",
    "family:range_pack_protected_title_boundary",
    "family:range_pack_series_qualified",
    "family:range_pack_standard_episode",
    "family:season_pack",
    "family:special",
    "family:standard_episode",
    "family:standard_episode_label",
    "family:standard_episode_range",
    "family:standard_episode_season_dash",
    "family:standard_episode_split",
    "family:standard_episode_with_absolute_prefix",
    "lattice:alternate_date_order",
    "lattice:bare_absolute",
    "lattice:bare_absolute_range",
    "lattice:concat_season_episode",
    "lattice:decimal_special",
    "lattice:fused_short_date",
    "lattice:repeated_episode_markers",
    "lattice:unseasoned_episode_label",
    "context:season_episode_hint",
];

const ROLES: [TokenRole; 22] = [
    TokenRole::Year,
    TokenRole::Quality,
    TokenRole::Source,
    TokenRole::StreamingService,
    TokenRole::VideoCodec,
    TokenRole::AudioCodec,
    TokenRole::AudioChannels,
    TokenRole::Language,
    TokenRole::Edition,
    TokenRole::ReleaseFlag,
    TokenRole::EpisodeMarker,
    TokenRole::SeasonMarker,
    TokenRole::AbsoluteEpisodeMarker,
    TokenRole::DateMarker,
    TokenRole::PackMarker,
    TokenRole::SpecialMarker,
    TokenRole::VersionMarker,
    TokenRole::ExternalId,
    TokenRole::ReleaseGroupCandidate,
    TokenRole::ChecksumOrHash,
    TokenRole::Noise,
    TokenRole::TitleWord,
];
const FAMILIES: [ParseFamily; 8] = [
    ParseFamily::Movie,
    ParseFamily::StandardEpisode,
    ParseFamily::DailyEpisode,
    ParseFamily::AnimeAbsolute,
    ParseFamily::SeasonPack,
    ParseFamily::EpisodeRangePack,
    ParseFamily::Special,
    ParseFamily::Unknown,
];
const FACETS: [ContextFacetHint; 4] = [
    ContextFacetHint::Movie,
    ContextFacetHint::Series,
    ContextFacetHint::Anime,
    ContextFacetHint::Unknown,
];
const SEPS: [SeparatorKind; 13] = [
    SeparatorKind::Boundary,
    SeparatorKind::Dot,
    SeparatorKind::Underscore,
    SeparatorKind::Space,
    SeparatorKind::Hyphen,
    SeparatorKind::Slash,
    SeparatorKind::OpenBracket,
    SeparatorKind::CloseBracket,
    SeparatorKind::OpenParen,
    SeparatorKind::CloseParen,
    SeparatorKind::OpenBrace,
    SeparatorKind::CloseBrace,
    SeparatorKind::Other,
];
const N_ROLE: usize = 22;
const N_FAM: usize = 8;
const N_FACET: usize = 4;
const N_SEP: usize = 13;
const N_GATE: usize = 4;
const N_EV: usize = EVIDENCES.len() + 1;

/// Structural feature templates (all hand value 0).
#[derive(Clone, Copy)]
enum T {
    Evid,         // [evidence]
    Prior,        // [facet][family]
    CtxHit,       // [family]
    CtxMiss,      // [family]
    Prefix,       // [role][bracketed]
    Title,        // [role][bracketed]
    TitleSep,     // [separator before]
    TitleNext,    // [role of next token | end]
    MChoice,      // [choice][role][bracketed]
    IdBr,         // [family][bracketed]
    IdSep,        // [family][separator before]
    IdCue,        // [family] name opens with a bracket group / says ANIME
    IdYearBefore, // [family] a year token right before the span
    IdLen,        // [family][1, 2, 3+ tokens]
    IdConv,       // [family][convention gate open]
    NoidConv,     // [family][convention gate open]
    NoidCue,      // [family]
    GroupBr,      // [bracketed]
    GroupLen,     // [1, 2, 3+ tokens]
}
const N_T: usize = 19;
const TEMPLATE_SIZES: [usize; N_T] = [
    N_EV,
    N_FACET * N_FAM,
    N_FAM,
    N_FAM,
    N_ROLE * 2,
    N_ROLE * 2,
    N_SEP,
    N_ROLE + 1,
    4 * N_ROLE * 2,
    N_FAM * 2,
    N_FAM * N_SEP,
    N_FAM,
    N_FAM,
    N_FAM * 3,
    N_FAM * N_GATE,
    N_FAM * N_GATE,
    N_FAM,
    2,
    3,
];
const fn template_offsets() -> ([usize; N_T], usize) {
    let mut out = [0; N_T];
    let mut acc = BASE_NAMES.len();
    let mut i = 0;
    while i < N_T {
        out[i] = acc;
        acc += TEMPLATE_SIZES[i];
        i += 1;
    }
    (out, acc)
}
const OFFSETS: ([usize; N_T], usize) = template_offsets();
/// Number of weighted features.
pub(crate) const NF: usize = OFFSETS.1;

fn tf(template: T, index: usize) -> u16 {
    debug_assert!(index < TEMPLATE_SIZES[template as usize]);
    (OFFSETS.0[template as usize] + index) as u16
}
fn ri(role: TokenRole) -> usize {
    ROLES.iter().position(|r| *r == role).unwrap_or(N_ROLE - 1)
}
fn fi(family: ParseFamily) -> usize {
    FAMILIES
        .iter()
        .position(|f| *f == family)
        .unwrap_or(N_FAM - 1)
}
fn ci(facet: ContextFacetHint) -> usize {
    FACETS
        .iter()
        .position(|f| *f == facet)
        .unwrap_or(N_FACET - 1)
}
fn si(sep: SeparatorKind) -> usize {
    SEPS.iter().position(|s| *s == sep).unwrap_or(N_SEP - 1)
}
fn ei(evidence: &str) -> usize {
    EVIDENCES
        .iter()
        .position(|e| *e == evidence)
        .unwrap_or(N_EV - 1)
}

/// Sparse feature vector with a fixed (unweighted) part.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fv {
    pub fixed: i32,
    pub f: SmallVec<[(u16, i16); 8]>,
}

impl Fv {
    fn score(&self, w: &[i32]) -> i32 {
        self.fixed
            + self
                .f
                .iter()
                .map(|(i, c)| w[*i as usize] * i32::from(*c))
                .sum::<i32>()
    }
    fn push(&mut self, f: u16) {
        self.f.push((f, 1));
    }
    fn add(&mut self, other: &Fv) {
        self.fixed += other.fixed;
        self.f.extend(other.f.iter().copied());
    }
}

impl std::ops::Add for Fv {
    type Output = Fv;
    fn add(mut self, other: Fv) -> Fv {
        Fv::add(&mut self, &other);
        self
    }
}

/// Evidence for an episode counted from the start of its cour.
const COUR_RELATIVE_EVIDENCE: &str = "lattice:cour_relative_episode";

fn fx(value: i32) -> Fv {
    Fv {
        fixed: value,
        f: SmallVec::new(),
    }
}
fn bf(b: B) -> Fv {
    let mut fv = Fv::default();
    fv.push(b as u16);
    fv
}
fn tfv(template: T, index: usize) -> Fv {
    let mut fv = Fv::default();
    fv.push(tf(template, index));
    fv
}

pub(crate) fn hand_weights() -> &'static [i32] {
    static HAND: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
    HAND.get_or_init(|| {
        let mut w = vec![0; NF];
        w[..BASE_HAND.len()].copy_from_slice(BASE_HAND);
        w
    })
}

const NEG: i32 = i32::MIN / 4;

#[derive(Clone, Debug)]
pub(crate) struct IdSpan {
    pub start: usize,
    pub end: usize,
    pub family: ParseFamily,
    pub identity: ReleaseIdentity,
    pub evidence: &'static str,
    /// recogniser score + role debt + family prior + context term
    pub total: i32,
    pub recogniser: i32,
    pub context: i32,
    /// Features of `total`.
    pub fv: Fv,
    pub rec_fv: Fv,
    /// For a composite span: the token ranges that carry the numbering; the
    /// rest of [start, end) is ordinary metadata/text inside the span.
    pub core: Vec<TokenRange>,
}

#[derive(Clone, Debug)]
struct TitleHit {
    hit: AliasHit,
    score: i32,
    fv: Fv,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MChoice {
    Unclaimed,
    Text,
    Meta,
    Year,
    EpisodeTitle(usize),
    Group(usize),
}

#[derive(Clone, Debug)]
pub(crate) struct Reading {
    pub score: i32,
    title_start: usize,
    title_end: usize,
    title_hit_flag: usize,
    id: Option<usize>,
    family: ParseFamily,
    m_start: usize,
    m_year: usize,
    m_group: usize,
}

pub(crate) struct Lattice<'a> {
    tokens: &'a [Token],
    annotations: &'a [TokenAnnotations],
    context: &'a ContextIndex,
    n: usize,
    w: &'static [i32],
    leading_group: Option<TokenRange>,
    leading_score: i32,
    prefix_fv: Vec<Fv>,
    prefix_score: Vec<i32>,
    /// Title feature of a token: base feature + structural templates.
    title_base: Vec<Option<B>>,
    title_tmpl: Vec<Fv>,
    title_word: Vec<Option<i32>>,
    title_hits: Vec<TitleHit>,
    m_meta: Vec<bool>,
    /// Per token, per in_gap: (choice, score, sets_year, features).
    m_choices: Vec<[Vec<(MChoice, i32, bool, Fv)>; 2]>,
    episode_hits: Vec<TitleHit>,
    group_spans: Vec<TokenRange>,
    group_score: Vec<i32>,
    pub ids: Vec<IdSpan>,
    noid: Vec<(ParseFamily, i32, Fv)>,
    has_context_title: bool,
    context_miss_score: i32,
    empty_title_score: i32,
    /// Tokens every reading must place in the title (`force_title_words`).
    forced: Vec<bool>,
    /// Starts of season scopes whose late batch bounds were crossed by
    /// another explicit identity (`cross_late_batch`).
    crossed_scopes: Vec<usize>,
}

fn wv(w: &[i32], b: B) -> i32 {
    w[b as usize]
}

/// General rule: a catalog series can still be numbered absolutely (fansub
/// `Title - 30` releases of a show the catalog files as a series), so under the
/// series facet the absolute family stays a candidate, at the same -8 penalty
/// the movie facet gives episode families.
fn lattice_seeded_families(context: &ContextIndex) -> Vec<(ParseFamily, i32)> {
    let mut families = seeded_families(context);
    if context.facet_hint == ContextFacetHint::Series
        && !families
            .iter()
            .any(|(family, _)| *family == ParseFamily::AnimeAbsolute)
    {
        families.push((ParseFamily::AnimeAbsolute, -8));
    }
    families
}

/// Seed score and facet adjustment (fixed) plus a weighted
/// facet x family offset. None: the facet does not allow the family (hard).
/// A word that names a film: `MOVIE`, `FILM`, or the CJK film words, which a
/// CJK token may carry glued to the title (`标题剧场版`).
fn film_word(normalized: &str) -> bool {
    matches!(normalized, "MOVIE" | "FILM")
        || ["剧场版", "劇場版", "电影", "電影", "映画"]
            .iter()
            .any(|word| normalized.contains(word))
}

fn family_prior(context: &ContextIndex, family: ParseFamily) -> Option<Fv> {
    lattice_seeded_families(context)
        .into_iter()
        .find(|(candidate, _)| *candidate == family)
        .map(|(family, adjustment)| {
            fx(family_seed_score(family) + adjustment)
                + tfv(T::Prior, ci(context.facet_hint) * N_FAM + fi(family))
        })
}

fn expected_role(family: ParseFamily) -> TokenRole {
    match family {
        ParseFamily::DailyEpisode => TokenRole::DateMarker,
        ParseFamily::SeasonPack => TokenRole::PackMarker,
        ParseFamily::EpisodeRangePack | ParseFamily::AnimeAbsolute => {
            TokenRole::AbsoluteEpisodeMarker
        }
        ParseFamily::Special => TokenRole::SpecialMarker,
        ParseFamily::StandardEpisode => TokenRole::EpisodeMarker,
        ParseFamily::Movie | ParseFamily::Unknown => TokenRole::TitleWord,
    }
}

fn role_debt(annotation: &TokenAnnotations, expected: TokenRole) -> Option<B> {
    if annotation.primary_role == expected {
        Some(B::debt_primary)
    } else if annotation.alternate_roles.first() == Some(&expected) {
        Some(B::debt_alt_first)
    } else if annotation.alternate_roles.get(1) == Some(&expected) {
        Some(B::debt_alt_second)
    } else if annotation.may_be_title_word {
        Some(B::debt_title_word)
    } else {
        None
    }
}

fn is_metadata_role(role: TokenRole) -> bool {
    matches!(
        role,
        TokenRole::Year
            | TokenRole::Quality
            | TokenRole::Source
            | TokenRole::StreamingService
            | TokenRole::VideoCodec
            | TokenRole::AudioCodec
            | TokenRole::AudioChannels
            | TokenRole::Language
            | TokenRole::Edition
            | TokenRole::ReleaseFlag
            | TokenRole::ExternalId
            | TokenRole::ChecksumOrHash
            | TokenRole::VersionMarker
    )
}

fn is_identity_marker_role(role: TokenRole) -> bool {
    matches!(
        role,
        TokenRole::EpisodeMarker
            | TokenRole::SeasonMarker
            | TokenRole::DateMarker
            | TokenRole::PackMarker
            | TokenRole::SpecialMarker
    )
}

fn identity_context_term(
    identity: &ReleaseIdentity,
    context: &ContextIndex,
    family: ParseFamily,
) -> Fv {
    let has_catalog = !context.episodes.is_empty();
    let judge = |hit: bool, catalog: bool| -> Fv {
        if hit {
            bf(B::identity_context_hit) + tfv(T::CtxHit, fi(family))
        } else if catalog {
            bf(B::identity_context_miss) + tfv(T::CtxMiss, fi(family))
        } else {
            Fv::default()
        }
    };
    match identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season,
            episode_numbers,
        } => {
            let has_numbered = context
                .episodes
                .iter()
                .any(|episode| episode.season.is_some() && episode.episode.is_some());
            let hit = episode_numbers.iter().any(|number| {
                context.episodes.iter().any(|episode| {
                    episode.episode == Some(*number)
                        && (season.is_none() || episode.season == *season)
                })
            });
            judge(hit, has_numbered)
        }
        ReleaseIdentity::AbsoluteIdentity {
            absolute_episode_numbers,
            ..
        } => {
            let hit = absolute_episode_numbers
                .iter()
                .any(|number| contains_sorted(&context.absolute_numbers, number));
            judge(hit, !context.absolute_numbers.is_empty())
        }
        ReleaseIdentity::DailyIdentity { air_date, .. } => judge(
            contains_sorted(&context.air_dates, air_date),
            !context.air_dates.is_empty(),
        ),
        ReleaseIdentity::SeasonPackIdentity { seasons, .. } => {
            let known = context
                .episodes
                .iter()
                .filter_map(|episode| episode.season)
                .collect::<Vec<_>>();
            let hit = seasons.iter().any(|season| known.contains(season));
            judge(hit, has_catalog && !known.is_empty())
        }
        ReleaseIdentity::RangePackIdentity {
            season: Some(season),
            range_start,
            range_end,
        } if has_catalog => {
            let hit = context.episodes.iter().any(|episode| {
                episode.season == Some(*season)
                    && episode
                        .episode
                        .is_some_and(|number| (*range_start..=*range_end).contains(&number))
            });
            judge(hit, true)
        }
        ReleaseIdentity::RangePackIdentity {
            season: None,
            range_start,
            range_end,
        } if !context.absolute_numbers.is_empty() => {
            let hit = context
                .absolute_numbers
                .iter()
                .any(|number| (*range_start..=*range_end).contains(number));
            judge(hit, true)
        }
        _ => Fv::default(),
    }
}

/// `Title.2049.2017.2160p`: two years in a row after the title. When the
/// context knows exactly one of them, that one is the year and the other is
/// never read as the year (it stays title text when it comes first, and
/// unclaimed when it comes second). With no such context the name alone does
/// not say which is the year, and the reading is left to the search.
fn year_run_known_year(
    tokens: &[Token],
    context: &ContextIndex,
    mut year_fv: Vec<Option<Fv>>,
) -> (Vec<Option<Fv>>, Option<usize>) {
    if !crate::convention::general_title_rules()
        || !crate::convention::with_input(crate::convention::title_year_run)
    {
        return (year_fv, None);
    }
    let Some(first) = (0..tokens.len().saturating_sub(1)).find(|&index| {
        parse_year(tokens[index].normalized.as_str()).is_some()
            && parse_year(tokens[index + 1].normalized.as_str()).is_some()
            && tokens[index].bracket_depth == 0
            && tokens[index + 1].bracket_depth == 0
            && tokens[index + 1].separator_before != SeparatorKind::Hyphen
    }) else {
        return (year_fv, None);
    };
    let known = |index: usize| {
        parse_year(tokens[index].normalized.as_str())
            .is_some_and(|year| contains_sorted(&context.years, &year))
    };
    match (known(first), known(first + 1)) {
        (true, false) => {
            year_fv[first + 1] = None;
            (year_fv, None)
        }
        (false, true) => {
            year_fv[first] = None;
            (year_fv, Some(first))
        }
        _ => (year_fv, None),
    }
}

fn numeric(tokens: &[Token], index: usize) -> Option<u32> {
    tokens
        .get(index)
        .and_then(|token| parse_numeric_token(token.normalized.as_str()))
}

impl<'a> Lattice<'a> {
    pub(crate) fn build(
        tokens: &'a [Token],
        annotations: &'a [TokenAnnotations],
        cst: &ReleaseCst,
        context: &'a ContextIndex,
    ) -> Self {
        let w = hand_weights();
        let n = tokens.len();
        let leading_group = leading_release_group_token_range(tokens).filter(|range| {
            // `[H.264] [10bit]`: a bracket that is one codec word is that codec.
            !(crate::convention::groups::codec_word_text(&render_lead_bracket_group(tokens, *range)))
                && !(crate::convention::active_branch() == Some(crate::convention::Branch::CjkFansub)
                && crate::convention::cjk::leading_bracket_names_work(tokens))
                // `【Title (2019)】`: a bracket with no words after it is the
                // title, not a group.
                && !(!tokens[range.end_token..]
                        .iter()
                        .any(|token| token.normalized.chars().any(char::is_alphabetic)))
                // `[Title Words].S02E01.1080p`: a bracket of plain spaced words
                // closed straight onto the episode marker is the title.
                && !(range.start_token == 0
                    && range.end_token >= range.start_token + 2
                    && tokens[range.start_token..range.end_token].iter().all(|token| {
                        token.bracket_depth == 1
                            && token.normalized.chars().all(char::is_alphabetic)
                            && !crate::lattice_attrs::words::is_technical_word(&token.normalized)
                            && !matches!(
                                token.normalized.as_str(),
                                "RAWS" | "RAW" | "STUDIO" | "TEAM" | "FANSUB" | "FANSUBS" | "SUB" | "SUBS"
                            )
                    })
                    && tokens[range.start_token + 1..range.end_token]
                        .iter()
                        .all(|token| token.separator_before == SeparatorKind::Space)
                    && tokens.get(range.end_token).is_some_and(|next| {
                        next.bracket_depth == 0
                            && next.separator_before == SeparatorKind::Dot
                            && annotations[range.end_token].primary_role == TokenRole::EpisodeMarker
                    }))
                // `【Title】 第01話.mp4`: a full-width bracket followed only by
                // episode markers and metadata is the title, not a group.
                && !(crate::convention::with_input(|raw| {
                        crate::convention::groups::title_bracket_then_episode(raw)
                    }))
        });
        let in_leading = |index: usize| {
            leading_group.is_some_and(|range| (range.start_token..range.end_token).contains(&index))
        };
        let meta_like = |index: usize| {
            let annotation = &annotations[index];
            is_metadata_role(annotation.primary_role)
                || is_compound_metadata_like_token(tokens[index].normalized.as_str())
        };
        let anchor = |index: usize| {
            let role = annotations[index].primary_role;
            is_strong_anchor(role) || is_identity_marker_role(role)
        };
        let br = |index: usize| usize::from(tokens[index].bracket_depth > 0);
        let role_br = |index: usize| ri(annotations[index].primary_role) * 2 + br(index);

        let neutral = |index: usize| !tokens[index].normalized.chars().any(char::is_alphanumeric);
        let prefix_fv: Vec<Fv> = (0..n)
            .map(|index| {
                let bracketed = tokens[index].bracket_depth > 0;
                // General rule: language tags follow the title, so a language
                // word that opens an unbracketed name and is followed by a
                // plain title word is the title's first word, not a skipped tag.
                let opening_language_word = index == 0
                    && !bracketed
                    && annotations[index].primary_role == TokenRole::Language
                    && tokens.get(1).is_some_and(|next| {
                        next.bracket_depth == 0
                            && annotations[1].primary_role == TokenRole::TitleWord
                            && is_title_like_token(next)
                    });
                if neutral(index) {
                    return Fv::default();
                }
                let base = if opening_language_word {
                    bf(B::prefix_displaced)
                } else if meta_like(index) {
                    if bracketed {
                        bf(B::meta_token)
                    } else {
                        bf(B::prefix_unbracketed_meta)
                    }
                } else if bracketed {
                    bf(B::prefix_bracket_skip)
                } else if anchor(index) {
                    bf(B::unclaimed) + bf(B::unresolved_anchor) + bf(B::gap_anchor)
                } else {
                    bf(B::prefix_displaced)
                };
                base + tfv(T::Prefix, role_br(index))
            })
            .collect();

        let title_base: Vec<Option<B>> = (0..n)
            .map(|index| {
                if in_leading(index) {
                    return None;
                }
                let token = &tokens[index];
                let role = annotations[index].primary_role;
                Some(if is_strong_anchor(role) {
                    B::title_strong_anchor
                } else if is_identity_marker_role(role) {
                    B::title_identity_marker
                } else if is_metadata_role(role) && role != TokenRole::Year {
                    B::title_meta_word
                } else if is_title_like_token(token) {
                    B::title_word
                } else {
                    B::title_numeric
                })
            })
            .collect();
        let title_tmpl: Vec<Fv> = (0..n)
            .map(|index| {
                let next = annotations
                    .get(index + 1)
                    .map_or(N_ROLE, |a| ri(a.primary_role));
                tfv(T::Title, role_br(index))
                    + tfv(T::TitleSep, si(tokens[index].separator_before))
                    + tfv(T::TitleNext, next)
            })
            .collect();

        let is_year = |index: usize| parse_year(tokens[index].normalized.as_str()).is_some();
        let mut last_year = (0..n).rev().find(|index| is_year(*index));
        // `Title.1984.WIDESCREEN.2005.DISC1`: a year past other words after the
        // first run of years dates the disc, not the work. The run right after
        // the title keeps the year.
        if let Some(first) =
            (0..n).find(|index| is_year(*index) && tokens[*index].bracket_depth == 0)
        {
            let run_end = (first..n)
                .take_while(|index| is_year(*index))
                .last()
                .unwrap_or(first);
            // `Title.1978.Live.In.Hyde.Park.2018`: title words between the two
            // years make the first one part of the title, and the last one
            // dates the work. Only release words (`Remastered`, `WIDESCREEN`)
            // between them make the last year the disc's.
            if last_year.is_some_and(|last| {
                last > run_end + 1 && tokens[last].bracket_depth == 0 && {
                    let norms: Vec<&str> = tokens
                        .iter()
                        .map(|token| token.normalized.as_str())
                        .collect();
                    let mut index = run_end + 1;
                    let mut release_words = true;
                    while index < last {
                        let role = annotations[index].primary_role;
                        // Picture-format words (`WIDESCREEN`) describe the disc.
                        if (is_metadata_role(role) && role != TokenRole::Year)
                            || matches!(norms[index], "WIDESCREEN" | "FULLSCREEN")
                        {
                            index += 1;
                        } else if let Some((_, used)) =
                            crate::lattice_attrs::words::edition_at(&norms, index)
                        {
                            index += used;
                        } else {
                            release_words = false;
                            break;
                        }
                    }
                    // `A 2000 + B 1995`, `A 1988 and 1991`: works joined by
                    // `+` or `and` keep each year with its own name, so the
                    // first one stays with the first name.
                    let name_list =
                        (run_end + 1..=last).any(|index| matches!(norms[index], "+" | "&" | "AND"));
                    release_words || name_list
                }
            }) && first > 0
                && tokens[first - 1].bracket_depth == 0
            {
                last_year = Some(run_end);
            }
        }
        let year_fv: Vec<Option<Fv>> = (0..n)
            .map(|index| {
                let year = parse_year(tokens[index].normalized.as_str())?;
                // `[BCXA-1983]`: a catalogue number is no year either.
                if catalogue_number_at(tokens, index) {
                    return None;
                }
                let mut fv = bf(B::year);
                if Some(index) == last_year {
                    fv.push(B::year_last as u16);
                }
                if contains_sorted(&context.years, &year) {
                    fv.push(B::year_context as u16);
                }
                Some(fv)
            })
            .collect();
        let (year_fv, _) = year_run_known_year(tokens, context, year_fv);

        // Context phrase spans: unfiltered window match (no fan-out cap).
        let mut title_hits = Vec::new();
        let mut episode_hits = Vec::new();
        let scope = scope_words(tokens);
        // A context that only carries a title guessed from the name itself (no
        // facet, no other name, no episodes) knows nothing the name does not:
        // its title stops where the name's own numbering or tags begin.
        let name_only_context = context.facet_hint == ContextFacetHint::Unknown
            && !context.aliases.is_empty()
            && context
                .aliases
                .iter()
                .all(|alias| alias.code == "context:title_canonical_hit")
            && context.episode_titles.is_empty()
            && context.episodes.is_empty();
        // `No.1`: a number written straight after `No.` is part of the name.
        let numero = |index: usize| {
            index > 0
                && tokens[index - 1].normalized == "NO"
                && tokens[index].separator_before == SeparatorKind::Dot
                && tokens[index].normalized.chars().all(|c| c.is_ascii_digit())
        };
        // `Whispers in Russian`: a language named after `in` is title text.
        let language_named = |index: usize| {
            index > 0
                && annotations[index].primary_role == TokenRole::Language
                && tokens[index - 1].normalized == "IN"
        };
        let guessed_title_stop = |index: usize| {
            !numero(index)
                && !language_named(index)
                && (matches!(
                annotations[index].primary_role,
                TokenRole::EpisodeMarker
                    | TokenRole::SeasonMarker
                    | TokenRole::AbsoluteEpisodeMarker
                    | TokenRole::SpecialMarker
                    | TokenRole::PackMarker
                    | TokenRole::DateMarker
                    | TokenRole::Language
                    | TokenRole::Source
                    | TokenRole::Quality
            ) || crate::parse::parse_special_kind(tokens[index].normalized.as_str()).is_some()
                // `BD-BOX`, `DVD-BOX`: a disc box set.
                || (matches!(tokens[index].normalized.as_str(), "BD" | "DVD")
                    && tokens.get(index + 1).is_some_and(|next| next.normalized == "BOX")))
        };
        for (pattern_id, alias) in context.aliases.iter().enumerate() {
            let kind = if alias.code == "context:title_canonical_hit" {
                AliasEvidenceKind::CanonicalTitle
            } else {
                AliasEvidenceKind::TitleAlias
            };
            let fv = if kind == AliasEvidenceKind::CanonicalTitle {
                bf(B::context_title_canonical)
            } else {
                bf(B::context_title_alias)
            };
            // A context name that runs into the name's scope (`Title 1 12`,
            // `Title Complete Series`) also matches the part before it: the
            // scope is numbering, never title.
            let windows: Vec<TokenRange> = phrase_windows(tokens, &alias.tokens)
                .into_iter()
                .flat_map(|range| {
                    // A season marker the catalog name itself ends with
                    // (`Known Anime S2`) is part of that name, not its scope.
                    let named_season = |index: usize| {
                        index + 1 == range.end_token
                            && tokens[index]
                                .normalized
                                .strip_prefix('S')
                                .is_some_and(|digits| {
                                    (1..=2).contains(&digits.len())
                                        && digits.bytes().all(|b| b.is_ascii_digit())
                                })
                    };
                    let cut = (range.start_token..range.end_token).find(|&index| {
                        (scope[index] && !named_season(index))
                            || (name_only_context
                                && index > range.start_token
                                && guessed_title_stop(index))
                    });
                    let trimmed =
                        cut.filter(|&end| end > range.start_token)
                            .map(|end| TokenRange {
                                start_token: range.start_token,
                                end_token: end,
                            });
                    // The guessed title's own overlong span is not offered.
                    let whole = (!(name_only_context && cut.is_some())).then_some(range);
                    whole.into_iter().chain(trimmed)
                })
                .collect();
            // A guessed title found past the name's tags (`[Title][BDRIP][720P]
            // [Banner]`) is not where the title sits when title text comes
            // before those tags.
            let technical = |index: usize| {
                matches!(
                    annotations[index].primary_role,
                    TokenRole::Source
                        | TokenRole::Quality
                        | TokenRole::VideoCodec
                        | TokenRole::AudioCodec
                )
            };
            let first_technical = (0..tokens.len()).find(|&index| technical(index));
            let displaced_guess = |range: &TokenRange| {
                name_only_context
                    && first_technical.is_some_and(|first| {
                        range.start_token > first
                            && (0..first)
                                .filter(|&index| {
                                    annotations[index].primary_role == TokenRole::TitleWord
                                        && !leading_group.is_some_and(|g| index < g.end_token)
                                })
                                .count()
                                >= 2
                    })
            };
            for range in windows {
                if displaced_guess(&range) {
                    continue;
                }
                if range.start_token == 0
                    || !leading_group.is_some_and(|g| range.start_token < g.end_token)
                {
                    let hit = AliasHit {
                        token_range: range,
                        pattern_id,
                        evidence: kind,
                        score_weight: kind.score_weight(),
                    };
                    if leading_group.is_some_and(|g| range.start_token < g.end_token) {
                        continue;
                    }
                    if lattice_alias_hit_allowed(&hit, annotations)
                        && !context_hit_ends_in_markers(&hit, tokens, annotations)
                    {
                        title_hits.push(TitleHit {
                            hit,
                            score: fv.score(&w),
                            fv: fv.clone(),
                        });
                    }
                }
            }
        }
        {
            // A context name that only adds a year to a shorter one
            // (`Signal Runner 2049` beside `signal runner`) keeps that year as
            // title text when the context does not know it as a year.
            // A context name that writes the year in parentheses
            // (`Lumen (2020)`) names a release year, not title text.
            let year_in_parens = |pattern: usize| {
                context.aliases.get(pattern).is_some_and(|alias| {
                    alias.raw.contains('(')
                        && alias.raw.contains(')')
                        && alias
                            .raw
                            .split(['(', ')'])
                            .any(|part| parse_year(part.trim()).is_some())
                })
            };
            let spans: Vec<(usize, usize)> = title_hits
                .iter()
                .filter(|h: &&TitleHit| !year_in_parens(h.hit.pattern_id))
                .map(|h: &TitleHit| (h.hit.token_range.start_token, h.hit.token_range.end_token))
                .collect();
            title_hits.retain(|h: &TitleHit| {
                let (start, end) = (h.hit.token_range.start_token, h.hit.token_range.end_token);
                !spans.iter().any(|&(s, e)| {
                    s == start
                        && e > end
                        && (end..e).all(|index| {
                            parse_year(tokens[index].normalized.as_str())
                                .is_some_and(|year| !contains_sorted(&context.years, &year))
                        })
                })
            });
        }
        for (offset, alias) in context.episode_titles.iter().enumerate() {
            for range in phrase_windows(tokens, &alias.tokens) {
                let fv = bf(B::episode_title_hit);
                episode_hits.push(TitleHit {
                    hit: AliasHit {
                        token_range: range,
                        pattern_id: context.aliases.len() + offset,
                        evidence: AliasEvidenceKind::EpisodeTitle,
                        score_weight: AliasEvidenceKind::EpisodeTitle.score_weight(),
                    },
                    score: fv.score(&w),
                    fv,
                });
            }
        }

        // Release-group spans in the metadata zone, from the general unit index.
        let units = build_parse_unit_index(tokens, cst, annotations);
        let mut group_spans = Vec::new();
        let mut group_extra: Vec<Fv> = Vec::new();
        for list in &units {
            for unit in list {
                if unit.token_range.start_token == 0 || in_leading(unit.token_range.start_token) {
                    continue;
                }
                if unit_can_be_release_group(unit, tokens) {
                    let range = release_group_token_range(unit, tokens);
                    let mut cands: Vec<(TokenRange, Fv)> = vec![(range, Fv::default())];
                    // A trailing hyphen chain (`DTS-Qorl-VRT3X`, `Goki-TAoE`) is a tag
                    // plus the terminal group: only a short hyphen-joined
                    // part (`PMi-XDMovies`), or up to three parts under an anime
                    // catalog, stays with it, as the general suffix reader keeps.
                    if range.end_token == n
                        && range.end_token > range.start_token + 1
                        // Only a hyphen chain: a spaced bracket group
                        // (`[Some Group]`) is kept whole.
                        && tokens[range.end_token - 1].separator_before == SeparatorKind::Hyphen
                    {
                        let last = range.end_token - 1;
                        let anime = context.facet_hint == ContextFacetHint::Anime;
                        let max_steps = if anime { 3 } else { 1 };
                        let mut start = last;
                        while start > range.start_token && last - start < max_steps {
                            let previous = &tokens[start - 1];
                            if previous.separator_before != SeparatorKind::Hyphen
                                || tokens[start].separator_before != SeparatorKind::Hyphen
                                || (!anime && previous.raw.len() > 3)
                            {
                                break;
                            }
                            start -= 1;
                        }
                        let trimmed = TokenRange::new(start, range.end_token);
                        if trimmed != range {
                            cands =
                                vec![(trimmed, Fv::default()), (range, bf(B::group_hyphen_chain))];
                        }
                    }
                    for (range, extra) in cands {
                        // English/Generic: a trailing bracket of words that holds a
                        // source, technical, track or volume word (`[DVD5 PAL]`,
                        // `[Subtitle Indonesia]`, `[Vol1-Vol6 Fin]`) is a tag, not
                        // the group; a bracket of plain words (`[Some Group]`) is.
                        // Other branches keep such a bracket as the group.
                        let tag_word = |index: usize| {
                            let w = tokens[index].normalized.as_str();
                            matches!(
                                crate::convention::active_branch(),
                                Some(
                                    crate::convention::Branch::English
                                        | crate::convention::Branch::Generic
                                )
                            ) && range.end_token == n
                                && tokens[range.start_token].bracket_depth > 0
                                && (crate::lattice_attrs::words::is_technical_word(w)
                                    || crate::lattice_attrs::words::marker(w).is_some()
                                    || w.strip_prefix("VOL")
                                        .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit())))
                        };
                        let marker_inside = (range.start_token..range.end_token)
                            .any(|index| meta_like(index) || anchor(index));
                        let tagged = (range.start_token..range.end_token).any(tag_word);
                        if range.end_token > range.start_token
                            && !marker_inside
                            && !group_spans.contains(&range)
                        {
                            group_spans.push(range);
                            group_extra.push(
                                extra
                                    + if tagged {
                                        bf(B::group_tag_word)
                                    } else {
                                        Fv::default()
                                    },
                            );
                        }
                    }
                }
            }
        }
        let group_fv: Vec<Fv> = group_spans
            .iter()
            .zip(group_extra)
            .map(|(range, extra)| {
                bf(B::release_group)
                    + tfv(T::GroupBr, br(range.start_token))
                    + tfv(T::GroupLen, range.len().clamp(1, 3) - 1)
                    + extra
            })
            .collect();
        let group_score = group_fv.iter().map(|fv| fv.score(&w)).collect();
        let leading_fv = bf(B::leading_group);
        let leading_score = leading_fv.score(&w);

        let gates = crate::lattice_attrs::convention_gates(tokens);
        let cued = id_cued(tokens);
        let ids = propose_identities(tokens, annotations, context, &w, &gates, cued);
        let mut noid = Vec::new();
        let noid_entry =
            |family: ParseFamily, fallback: i32, penalty: bool| -> (ParseFamily, i32, Fv) {
                let mut fv = family_prior(context, family).unwrap_or_else(|| fx(fallback));
                if penalty {
                    fv.push(B::no_identity as u16);
                }
                for (g, open) in gates.iter().enumerate() {
                    if *open {
                        fv.push(tf(T::NoidConv, fi(family) * N_GATE + g));
                    }
                }
                if cued {
                    fv.push(tf(T::NoidCue, fi(family)));
                }
                (family, fv.score(&w), fv)
            };
        match context.facet_hint {
            ContextFacetHint::Movie => {
                noid.push(noid_entry(ParseFamily::Movie, 10, false));
            }
            ContextFacetHint::Unknown => {
                noid.push(noid_entry(ParseFamily::Movie, 10, false));
                noid.push(noid_entry(ParseFamily::StandardEpisode, 16, true));
            }
            ContextFacetHint::Series => {
                noid.push(noid_entry(ParseFamily::StandardEpisode, 16, true))
            }
            ContextFacetHint::Anime => noid.push(noid_entry(ParseFamily::AnimeAbsolute, 16, true)),
        }
        if context.facet_hint == ContextFacetHint::Series
            && ids.is_empty()
            // Against a series hint the movie reading needs its own evidence:
            // a year the name can carry (`Title (2019)`) or a film word
            // (`Title Movie`, `剧场版`). Without one the hint stands and the
            // name stays an unnumbered episode reading.
            && (year_fv.iter().any(Option::is_some) || tokens.iter().any(|t| film_word(t.normalized.as_str())))
        {
            noid.push(noid_entry(ParseFamily::Movie, 10, false));
        }

        // `Native 17 / Romaji (2023)`: an anime title the catalog lists no
        // episode for, named as a slash dual title with a year it can carry,
        // whose only number sits inside the first title, is the film.
        let first_slash = (0..n).find(|&index| {
            tokens[index].separator_before == SeparatorKind::Slash
                && tokens[index].bracket_depth == 0
        });
        if context.facet_hint == ContextFacetHint::Anime
            && context.episodes.is_empty()
            && year_fv.iter().any(Option::is_some)
            && let Some(slash) = first_slash
            && ids.iter().all(|span| {
                // The number is written in the first title (or repeats a
                // number the first title writes, `0080 / … 0080`).
                let number = tokens[span.start].normalized.as_str();
                matches!(span.identity, ReleaseIdentity::AbsoluteIdentity { .. })
                    && tokens[span.start].bracket_depth == 0
                    && (0..slash).any(|index| {
                        tokens[index].bracket_depth == 0 && tokens[index].normalized == number
                    })
            })
        {
            noid.retain(|entry| entry.0 != ParseFamily::AnimeAbsolute);
            noid.push(noid_entry(ParseFamily::Movie, 10, false));
        }

        // `Title - Movie 2 Subtitle`: the number after a spaced `Movie` word
        // counts the films. The film reading is offered whatever the hint, so
        // the absolute reading of that number competes with it.
        if (0..n).any(|index| movie_number_at(tokens, index) && tokens[index].bracket_depth == 0) {
            let (family, _, mut fv) = noid_entry(ParseFamily::Movie, 10, false);
            fv.push(B::movie_word_number as u16);
            let score = fv.score(&w);
            noid.retain(|entry| entry.0 != ParseFamily::Movie);
            noid.push((family, score, fv));
        }
        let m_meta: Vec<bool> = (0..n).map(meta_like).collect();
        let season_words = written_season_words(tokens);
        let m_anchor: Vec<bool> = (0..n)
            .map(|index| (anchor(index) || season_words[index]) && !meta_like(index))
            .collect();
        let m_neutral: Vec<bool> = (0..n).map(neutral).collect();
        let m_text: Vec<bool> = (0..n)
            .map(|index| is_title_like_token(&tokens[index]) && !anchor(index) && !meta_like(index))
            .collect();
        let m_choices = (0..n)
            .map(|index| {
                let one = |in_gap: bool| -> Vec<(MChoice, i32, bool, Fv)> {
                    if m_neutral[index] {
                        return vec![(MChoice::Unclaimed, 0, false, Fv::default())];
                    }
                    let tmpl =
                        |choice: usize| tfv(T::MChoice, choice * N_ROLE * 2 + role_br(index));
                    let mut out = Vec::new();
                    let mut unclaimed = bf(B::unclaimed) + tmpl(0);
                    if m_anchor[index] {
                        unclaimed.push(B::unresolved_anchor as u16);
                        if in_gap {
                            unclaimed.push(B::gap_anchor as u16);
                        }
                    }
                    out.push((MChoice::Unclaimed, unclaimed, false));
                    if m_text[index] && !in_gap {
                        out.push((MChoice::Text, bf(B::trailing_text) + tmpl(1), false));
                    }
                    if m_meta[index] {
                        out.push((MChoice::Meta, bf(B::meta_token) + tmpl(2), false));
                    }
                    if let Some(fv) = &year_fv[index] {
                        out.push((MChoice::Year, fv.clone() + tmpl(3), true));
                    }
                    out.into_iter()
                        .map(|(c, fv, y)| (c, fv.score(&w), y, fv))
                        .collect()
                };
                [one(false), one(true)]
            })
            .collect();

        let prefix_score = prefix_fv.iter().map(|fv| fv.score(&w)).collect();
        let context_miss_score = wv(&w, B::context_title_miss);
        let empty_title_score = wv(&w, B::empty_title);
        let mut lattice = Lattice {
            tokens,
            annotations,
            context,
            n,
            w,
            leading_group,
            leading_score,
            prefix_fv,
            prefix_score,
            title_base,
            title_tmpl,
            title_word: Vec::new(),
            title_hits,
            m_meta,
            m_choices,
            episode_hits,
            group_spans,
            group_score,
            ids,
            noid,
            has_context_title: !context.aliases.is_empty(),
            context_miss_score,
            empty_title_score,
            forced: vec![false; n],
            crossed_scopes: Vec::new(),
        };
        lattice.score_movie_number();
        lattice.cross_late_batch();
        lattice.add_composite_identities();
        lattice.apply_title_identity_overlap();
        lattice.title_word = (0..n)
            .map(|index| lattice.title_fv(index).map(|fv| fv.score(&lattice.w)))
            .collect();
        lattice.scope_label_debt();
        lattice.language_after_in();
        lattice.container_tag_bracket();
        lattice.exclude_part_marker_before_episode();
        lattice.exclude_year_span();
        lattice.exclude_dated_phrase_year();
        lattice.exclude_measured_quantity();
        lattice.exclude_split_codec();
        lattice.exclude_label_season_scope();
        lattice.force_title_words();
        lattice.force_ru_latin_span();
        lattice.force_hyphen_word();
        lattice.force_dash_subtitle();
        lattice.movie_part_title();
        lattice.force_web_title_word();
        lattice.bridge_dotted_title();
        lattice.skip_lead_tag_brackets();
        lattice.skip_lead_language_bracket();
        lattice.limited_tag();
        lattice
    }

    /// A scope label (`FINAL SEASON`, `BD-BOX`, `OVA`, `Part 2 Batch`) read
    /// as title text pays a debt, so outside a context hit the title ends
    /// before it; a context title that holds the label still covers it.
    fn scope_label_debt(&mut self) {
        let scope = scope_words(self.tokens);
        let movie = self.context.facet_hint == ContextFacetHint::Movie;
        for (index, label) in scope.into_iter().enumerate() {
            // `Title.S01E04.Plain.Words.1977` on a movie target: the token sits
            // inside a film title dated by that year, not a scope label.
            if movie && film_title_year_follows(self.tokens, index) {
                continue;
            }
            if label && let Some(weight) = self.title_word[index] {
                self.title_word[index] = Some(weight.min(-10));
            }
        }
    }

    /// `Whispers in Russian`: a language named after `in` is title text; a
    /// language tag never follows that word.
    fn language_after_in(&mut self) {
        for index in 1..self.n {
            if self.annotations[index].primary_role == TokenRole::Language
                && self.tokens[index - 1].normalized == "IN"
                && self.tokens[index].bracket_depth == self.tokens[index - 1].bracket_depth
                && self.title_word[index - 1].is_some_and(|w| w >= 0)
                // `English-IN, English`: a code glued to a language is a
                // region of that language, not the word `in`.
                && self.tokens[index - 1].separator_before != SeparatorKind::Hyphen
                && (index < 2
                    || self.annotations[index - 2].primary_role != TokenRole::Language)
            {
                self.title_word[index] = Some(0);
                self.forced[index] = true;
            }
        }
    }

    /// `[MKV]`, `(MP4)`: a container name alone in its bracket is a file
    /// tag, never title text.
    fn container_tag_bracket(&mut self) {
        for index in 0..self.n {
            let token = &self.tokens[index];
            if token.bracket_depth == 0
                || token.group_id.is_none()
                || !matches!(
                    token.normalized.as_str(),
                    "MKV" | "MP4" | "AVI" | "M4V" | "WEBM" | "M2TS"
                )
            {
                continue;
            }
            let alone = self.tokens.iter().enumerate().all(|(other, t)| {
                other == index
                    || t.group_id != token.group_id
                    || !t.normalized.chars().any(char::is_alphanumeric)
            });
            if alone && let Some(weight) = self.title_word[index] {
                self.title_word[index] = Some(weight.min(-20));
            }
        }
    }

    /// `Quiet.Web.2016.1080p.WEB`: a `WEB` written between plain title words
    /// and the year is a title word; the source is written after the year.
    fn force_web_title_word(&mut self) {
        let tokens = self.tokens;
        let n = tokens.len();
        for i in 1..n.saturating_sub(1) {
            let token = &tokens[i];
            let next = &tokens[i + 1];
            let plain_after = |k: usize| {
                tokens[k].bracket_depth == 0
                    && tokens[k].normalized.chars().all(char::is_alphanumeric)
                    && !crate::lattice_attrs::words::is_technical_word(
                        tokens[k].normalized.as_str(),
                    )
                    && matches!(
                        tokens[k].separator_before,
                        SeparatorKind::Dot | SeparatorKind::Space | SeparatorKind::Underscore
                    )
            };
            let mut year = i + 1;
            while year < n
                && year - i <= 3
                && parse_year(tokens[year].normalized.as_str()).is_none()
                && plain_after(year)
            {
                year += 1;
            }
            if token.normalized != "WEB"
                || token.bracket_depth != 0
                || year >= n
                || parse_year(tokens[year].normalized.as_str()).is_none()
                || !plain_after(year)
                || !matches!(
                    next.separator_before,
                    SeparatorKind::Dot | SeparatorKind::Space | SeparatorKind::Underscore
                )
                || !matches!(
                    token.separator_before,
                    SeparatorKind::Dot | SeparatorKind::Space | SeparatorKind::Underscore
                )
                || !(0..i).all(|j| {
                    tokens[j].bracket_depth == 0
                        && tokens[j].normalized.chars().all(char::is_alphanumeric)
                        && tokens[j].normalized.chars().any(char::is_alphabetic)
                        && !crate::lattice_attrs::words::is_technical_word(
                            tokens[j].normalized.as_str(),
                        )
                        && self.title_word[j].is_some_and(|w| w >= 0)
                })
            {
                continue;
            }
            self.forced[i] = true;
            if self.title_word[i].is_none_or(|w| w < 0) {
                self.title_word[i] = Some(0);
            }
            let forced = &self.forced;
            self.ids
                .retain(|id| !(id.start..id.end).any(|index| forced[index]));
            return;
        }
    }

    /// `[Group] Title - Inter Copper Love (2005) [DVD]`: in a name with no
    /// numbering at all, the plain words after a spaced dash up to the first
    /// bracket, year or technical word are the rest of the title.
    fn force_dash_subtitle(&mut self) {
        if !self.ids.is_empty() {
            return;
        }
        let tokens = self.tokens;
        let n = self.n;
        let start_at = self.leading_group.map_or(0, |lead| lead.end_token);
        let Some(dash) = (start_at + 1..n).find(|&i| {
            tokens[i].bracket_depth == 0
                && tokens[i].separator_before == SeparatorKind::Hyphen
                && tokens[i].separator_before_has_space
                && tokens[i - 1].bracket_depth == 0
                && self.title_word[i - 1].is_some_and(|w| w >= 0)
        }) else {
            return;
        };
        let plain = |i: usize| {
            let t = &tokens[i];
            t.bracket_depth == 0
                && t.normalized.chars().any(char::is_alphabetic)
                && !t.normalized.bytes().any(|b| b.is_ascii_digit())
                && !crate::lattice_attrs::words::is_technical_word(t.normalized.as_str())
                && crate::lattice_attrs::words::language_word(t.normalized.as_str()).is_none()
                && crate::lattice_attrs::words::marker(t.normalized.as_str()).is_none()
                && !t.normalized.split('+').any(|part| {
                    matches!(
                        part,
                        "OVA"
                            | "OAD"
                            | "NCOP"
                            | "NCED"
                            | "NCOPS"
                            | "NCEDS"
                            | "SPECIAL"
                            | "SPECIALS"
                            | "EXTRA"
                            | "EXTRAS"
                    )
                })
        };
        let mut end = dash;
        while end < n
            && plain(end)
            && (end == dash
                || !tokens[end].separator_before_has_space
                || tokens[end].separator_before != SeparatorKind::Hyphen)
        {
            end += 1;
        }
        // The run must reach a bracket, a year or the end of the name.
        let stops = end == n
            || tokens[end].bracket_depth > 0
            || parse_year(tokens[end].normalized.as_str()).is_some()
            || crate::lattice_attrs::words::is_technical_word(tokens[end].normalized.as_str());
        if end == dash
            || !stops
            || (0..dash).any(|i| {
                i >= start_at
                    && tokens[i].bracket_depth == 0
                    && !self.title_word[i].is_some_and(|w| w >= 0)
            })
        {
            return;
        }
        for i in dash..end {
            self.hold_title(i, B::dash_subtitle_title);
        }
    }

    /// `[Group] Kawabe no Tokko-chan [BD ...]`, `[Group] Kettle-Zero - [...]`:
    /// with the group in the leading bracket, a word joined by a bare hyphen to
    /// the title word before it is title text, not a trailing group.
    fn force_hyphen_word(&mut self) {
        let Some(lead) = self.leading_group else {
            return;
        };
        let tokens = self.tokens;
        let n = self.n;
        let word = |i: usize| {
            let t = &tokens[i];
            t.bracket_depth == 0
                && !t.normalized.is_empty()
                && t.normalized.chars().all(char::is_alphabetic)
                && !crate::lattice_attrs::words::is_technical_word(t.normalized.as_str())
                && crate::lattice_attrs::words::language_word(t.normalized.as_str()).is_none()
                && crate::lattice_attrs::words::marker(t.normalized.as_str()).is_none()
        };
        // Only before the first technical word or year: the tag region holds
        // joined tags (`WEB-DL`, `x264-Group`).
        let tag_start = (lead.end_token..n)
            .find(|&i| {
                crate::lattice_attrs::words::is_technical_word(tokens[i].normalized.as_str())
                    || parse_year(tokens[i].normalized.as_str()).is_some()
            })
            .unwrap_or(n);
        for i in lead.end_token.max(1)..tag_start {
            let t = &tokens[i];
            if t.separator_before == SeparatorKind::Hyphen
                && !t.separator_before_has_space
                && i - 1 >= lead.end_token
                && word(i)
                && word(i - 1)
                && self.title_word[i - 1].is_some_and(|w| w >= 0)
                && !crate::lattice_attrs::words::is_technical_word(
                    format!("{}{}", tokens[i - 1].normalized, t.normalized).as_str(),
                )
                && (i + 1 == n
                    || tokens[i + 1].separator_before_has_space
                    || tokens[i + 1].bracket_depth > 0)
            {
                self.hold_title(i, B::hyphen_word_title);
            }
        }
    }

    /// Russian tracker names `Кириллица / Latin Title (YYYY) ...`: the Latin
    /// segment after the last top-level ` / ` up to the parenthesised year is
    /// the title, every word of it held in the title.
    fn force_ru_latin_span(&mut self) {
        if crate::convention::active_branch() != Some(crate::convention::Branch::RussianTracker) {
            return;
        }
        let tokens = self.tokens;
        let n = self.n;
        let cyrillic = |i: usize| {
            tokens[i]
                .normalized
                .chars()
                .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
        };
        let Some(year) = (1..n).find(|&i| {
            tokens[i].bracket_depth == 1
                && tokens[i].separator_before == SeparatorKind::OpenParen
                && parse_year(tokens[i].normalized.as_str()).is_some()
                && tokens
                    .get(i + 1)
                    .is_none_or(|next| next.separator_before == SeparatorKind::CloseParen)
        }) else {
            return;
        };
        let Some(start) = (1..year).rev().find(|&i| {
            tokens[i].separator_before == SeparatorKind::Slash && tokens[i].bracket_depth == 0
        }) else {
            return;
        };
        if start + 1 > year
            || !(0..start).any(cyrillic)
            || (start..year).any(|i| {
                tokens[i].bracket_depth != 0
                    || cyrillic(i)
                    || matches!(
                        self.annotations[i].primary_role,
                        TokenRole::EpisodeMarker | TokenRole::SeasonMarker
                    )
            })
            || !(start..year).any(|i| {
                tokens[i]
                    .normalized
                    .chars()
                    .any(|c| c.is_ascii_alphabetic())
            })
        {
            return;
        }
        for i in start..year {
            self.hold_title(i, B::ru_latin_span_title);
        }
    }

    /// Evidence that token `index` is title text, as a scored feature on its
    /// title reading: the readings that put it elsewhere still compete.
    fn hold_title(&mut self, index: usize, feature: B) {
        if self.title_base[index].is_none() {
            return;
        }
        let score = self.title_word[index]
            .or_else(|| self.title_fv(index).map(|fv| fv.score(&self.w)))
            .unwrap_or(0);
        self.title_tmpl[index].push(feature as u16);
        self.title_word[index] = Some(score + bf(feature).score(&self.w));
        // A catalog title phrase over it carries the same evidence.
        for hit in &mut self.title_hits {
            if (hit.hit.token_range.start_token..hit.hit.token_range.end_token).contains(&index) {
                hit.fv.push(feature as u16);
                hit.score = hit.fv.score(&self.w);
            }
        }
        // Skipping it as part of the leading prefix costs as much.
        self.prefix_fv[index].push(B::held_title_in_prefix as u16);
        self.prefix_score[index] = self.prefix_fv[index].score(&self.w);
    }

    /// `Title - Movie 2 Subtitle`: the number after a spaced `Movie` word
    /// counts the films. A one-number absolute reading of it carries
    /// `movie_number_absolute`; the readings without it compete.
    fn score_movie_number(&mut self) {
        let tokens = self.tokens;
        let w = &self.w;
        for id in &mut self.ids {
            if id.end == id.start + 1
                && matches!(&id.identity, ReleaseIdentity::AbsoluteIdentity { absolute_episode_numbers, .. } if absolute_episode_numbers.len() == 1)
                && movie_number_at(tokens, id.start)
                && tokens[id.start].bracket_depth == 0
            {
                id.fv.push(B::movie_number_absolute as u16);
                id.total += bf(B::movie_number_absolute).score(w);
            }
        }
    }

    fn title_fv(&self, index: usize) -> Option<Fv> {
        self.title_base[index].map(|base| bf(base) + self.title_tmpl[index].clone())
    }

    /// Composite spans built from two proposals: a bounded episode range plus
    /// a single-season scope elsewhere in the same name, and a season pack
    /// followed by `+ OVA`-style extras. Interior tokens are scored with the
    /// trailing-zone choices (without year or group), so the span score is
    /// fixed and the search stays exact.
    fn add_composite_identities(&mut self) {
        let tokens = self.tokens;
        let interior_cost = |lattice: &Lattice, from: usize, to: usize| -> Option<Fv> {
            let mut total = Fv::default();
            for index in from..to {
                let annotation = &lattice.annotations[index];
                if is_identity_marker_role(annotation.primary_role)
                    || annotation.primary_role == TokenRole::AbsoluteEpisodeMarker
                {
                    return None;
                }
                // First maximum, as the trailing-zone choice order gives it.
                let mut best: Option<&(MChoice, i32, bool, Fv)> = None;
                for choice in &lattice.m_choices[index][0] {
                    if choice.2 {
                        continue;
                    }
                    if best.is_none_or(|b| choice.1 > b.1) {
                        best = Some(choice);
                    }
                }
                total.add(&best?.3);
            }
            Some(total)
        };
        let mut added = Vec::new();
        let mut shadowed: Vec<(usize, usize)> = Vec::new();
        for range_span in &self.ids {
            let (range_season, range_start, range_end) = match range_span.identity {
                ReleaseIdentity::RangePackIdentity {
                    season,
                    range_start,
                    range_end,
                } => (season, range_start, range_end),
                // Convention path: a bare `[01-24]` run is the same range
                // (`[Title S2][01-24]`), so a season scope numbers it too.
                ReleaseIdentity::AbsoluteIdentity {
                    ref absolute_episode_numbers,
                    version: None,
                    season_hint: None,
                } if (crate::convention::active_branch() == Some(crate::convention::Branch::CjkFansub)
                            // `Title S2 01-12`: unbracketed, right after the season.
                            || (tokens[range_span.start].bracket_depth == 0
                                && range_span.start.checked_sub(1).is_some_and(|previous| {
                                    tokens[previous].bracket_depth == 0
                                        && parse_season_token(tokens[previous].normalized.as_str()).is_some()
                                })))
                        && (range_span.evidence == "lattice:bare_absolute_range"
                            // The same run read beside a catalog name that
                            // ends in the season (`Title S2 [01-24]`).
                            || (range_span.evidence == "family:range_pack_protected_title_boundary"))
                        && absolute_episode_numbers.len() >= 2
                        && !year_like_range(absolute_episode_numbers[0], absolute_episode_numbers[absolute_episode_numbers.len() - 1])
                        // `[48.5-72]`: the run starts inside a decimal.
                        && !(tokens[range_span.start].separator_before == SeparatorKind::Dot
                            && range_span.start.checked_sub(1).is_some_and(|previous| numeric(tokens, previous).is_some())) =>
                {
                    (
                        None,
                        absolute_episode_numbers[0],
                        absolute_episode_numbers[absolute_episode_numbers.len() - 1],
                    )
                }
                _ => continue,
            };
            let bare_run = matches!(
                range_span.identity,
                ReleaseIdentity::AbsoluteIdentity { .. }
            );
            for scope in &self.ids {
                let ReleaseIdentity::SeasonPackIdentity {
                    ref seasons,
                    is_series_pack: false,
                    is_partial,
                    ..
                } = scope.identity
                else {
                    continue;
                };
                let [season] = seasons.as_slice() else {
                    continue;
                };
                // A bare run beside `S02 Part 1` stays the partial pack, and
                // one starting past 12 under a later season may be a running
                // count (`S3[38-59]`), so neither is asserted as the season's
                // episodes.
                if bare_run && (is_partial || (*season > 1 && range_start > 12)) {
                    // `S2 [15-17]`: a run past the first cour written right
                    // after the season is a running count inside that season,
                    // so the bare season is no reading of it.
                    if !is_partial
                        && scope.end == range_span.start
                        && let ReleaseIdentity::AbsoluteIdentity {
                            ref absolute_episode_numbers,
                            ..
                        } = range_span.identity
                    {
                        shadowed.push((scope.start, scope.end));
                        let mut running = range_span.clone();
                        running.start = scope.start;
                        running.identity = ReleaseIdentity::AbsoluteIdentity {
                            absolute_episode_numbers: absolute_episode_numbers.clone(),
                            version: None,
                            season_hint: Some(*season),
                        };
                        running.evidence = "lattice:running_range_in_season";
                        running.core = vec![
                            TokenRange::new(scope.start, scope.end),
                            TokenRange::new(range_span.start, range_span.end),
                        ];
                        added.push(running);
                    }
                    continue;
                }
                // `Title Season 3 / Romaji S3 [01-12]`: the season is stated
                // earlier in Latin as well; the run beside the later
                // statement would pull the first name and its marker into
                // one title, so the earlier season pack reading stands.
                if bare_run
                    && self.ids.iter().any(|other| {
                        other.start < scope.start
                            && other.end <= scope.start
                            && tokens[other.start].normalized.is_ascii()
                            && matches!(&other.identity, ReleaseIdentity::SeasonPackIdentity { seasons: other_seasons, .. }
                                if other_seasons.as_slice() == [*season])
                    })
                {
                    continue;
                }
                // Convention path: a bare `E01-E13` range carries the default
                // season 1, not a stated one, so a season scope elsewhere in
                // the name (`Season 17 (S17) E01-E13`) gives its season.
                let implied_season = range_season == Some(1)
                    && tokens[range_span.start..range_span.end]
                        .iter()
                        .all(|token| {
                            let text = token.normalized.as_str();
                            !text.starts_with('S') && !text.contains('X')
                        })
                    && tokens
                        .get(range_span.start)
                        .is_some_and(|token| token.normalized.starts_with('E'));
                if range_season.is_some_and(|known| known != *season) && !implied_season {
                    continue;
                }
                // `Season 2 [Vol.1-6]`: a volume range is not an episode range
                // of the season.
                if range_span.start.checked_sub(1).is_some_and(|previous| {
                    matches!(
                        tokens[previous].normalized.as_str(),
                        "VOL" | "VOLUME" | "VOLS"
                    )
                }) {
                    continue;
                }
                // `S01 Interlude 01-13 Batch`: late batch bounds after the season
                // take its season only across delimited fields (`| 01-13 |`) or
                // right after a known alias; a loose title word between breaks it.
                if !bare_run && scope.end < range_span.start {
                    let piped = crate::convention::input_slice(
                        tokens,
                        range_span.start - 1,
                        range_span.start,
                    )
                    .contains('|');
                    let words_end = self
                        .context
                        .aliases
                        .iter()
                        .flat_map(|alias| phrase_windows(tokens, &alias.tokens))
                        .filter(|window| {
                            window.end_token == range_span.start && window.start_token >= scope.end
                        })
                        .map(|window| window.start_token)
                        .min()
                        .unwrap_or(range_span.start);
                    let loose_word = (scope.end..words_end).any(|index| {
                        self.annotations[index].primary_role == TokenRole::TitleWord
                            && tokens[index].bracket_depth == 0
                    });
                    if loose_word && !piped {
                        continue;
                    }
                    // A known alias spelled `01-13` is a name, not bounds.
                    if self.context.aliases.iter().any(|alias| {
                        phrase_windows(tokens, &alias.tokens)
                            .into_iter()
                            .any(|window| {
                                window.start_token == range_span.start
                                    && window.end_token == range_span.end
                            })
                    }) {
                        continue;
                    }
                }
                let (first, second) = if scope.end <= range_span.start {
                    (scope, range_span)
                } else if range_span.end <= scope.start {
                    (range_span, scope)
                } else {
                    continue;
                };
                let Some(interior) = interior_cost(self, first.end, second.start) else {
                    continue;
                };
                let Some(prior) = family_prior(self.context, ParseFamily::EpisodeRangePack) else {
                    continue;
                };
                // `Title S2 01-12`: a range written right after the season,
                // with nothing between, numbers that season's episodes; the
                // season alone is no reading of it.
                if scope.end == range_span.start
                    && tokens[scope.start].bracket_depth == tokens[range_span.start].bracket_depth
                    && matches!(
                        tokens[range_span.start].separator_before,
                        SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                    )
                {
                    shadowed.push((scope.start, scope.end));
                }
                let identity = ReleaseIdentity::RangePackIdentity {
                    season: Some(*season),
                    range_start,
                    range_end,
                };
                let rec_fv = range_span.rec_fv.clone() + bf(B::range_season_scope) + interior;
                let ctx_fv =
                    identity_context_term(&identity, self.context, ParseFamily::EpisodeRangePack);
                let fv = prior + rec_fv.clone() + ctx_fv.clone();
                added.push(IdSpan {
                    start: first.start,
                    end: second.end,
                    family: ParseFamily::EpisodeRangePack,
                    identity,
                    evidence: "lattice:range_with_season_scope",
                    total: fv.score(&self.w),
                    recogniser: rec_fv.score(&self.w),
                    context: ctx_fv.score(&self.w),
                    fv,
                    rec_fv,
                    core: vec![
                        TokenRange::new(first.start, first.end),
                        TokenRange::new(second.start, second.end),
                    ],
                });
            }
        }
        // Convention path: `Season 2 Cour 2 - 03` / `S2 Part 2 - 03`. The
        // episode counts within the cour or part, so neither the season pack
        // nor a `2 - 03` range is the claim: keep the number as it stands
        // and carry the season as a hint.

        for scope in &self.ids {
            let ReleaseIdentity::SeasonPackIdentity {
                ref seasons,
                is_series_pack: false,
                ..
            } = scope.identity
            else {
                continue;
            };
            let [season] = seasons.as_slice() else {
                continue;
            };
            // The part marker follows the scope, or ends it (`S2 Part 2`).
            let part = if follows_part_marker(tokens, scope.end + 1)
                && numeric(tokens, scope.end + 1).is_some()
            {
                scope.end
            } else if scope.end >= scope.start + 3
                && follows_part_marker(tokens, scope.end - 1)
                && numeric(tokens, scope.end - 1).is_some()
            {
                scope.end - 2
            } else {
                continue;
            };
            for number in &self.ids {
                let ReleaseIdentity::AbsoluteIdentity {
                    ref absolute_episode_numbers,
                    version,
                    season_hint: None,
                } = number.identity
                else {
                    continue;
                };
                if number.start != part + 2
                    || absolute_episode_numbers.len() != 1
                    || tokens[number.start].separator_before != SeparatorKind::Hyphen
                {
                    continue;
                }
                let Some(prior) = family_prior(self.context, ParseFamily::AnimeAbsolute) else {
                    continue;
                };
                let identity = ReleaseIdentity::AbsoluteIdentity {
                    absolute_episode_numbers: absolute_episode_numbers.clone(),
                    version,
                    season_hint: Some(*season),
                };
                let rec_fv = number.rec_fv.clone() + bf(B::range_season_scope);
                let ctx_fv =
                    identity_context_term(&identity, self.context, ParseFamily::AnimeAbsolute);
                let fv = prior + rec_fv.clone() + ctx_fv.clone();
                added.push(IdSpan {
                    start: scope.start,
                    end: number.end,
                    family: ParseFamily::AnimeAbsolute,
                    identity,
                    evidence: "lattice:part_episode_with_season_scope",
                    total: fv.score(&self.w),
                    recogniser: rec_fv.score(&self.w),
                    context: ctx_fv.score(&self.w),
                    fv,
                    rec_fv,
                    core: vec![TokenRange::new(scope.start, number.end)],
                });
            }
        }
        // Convention path: `1-200 (Seasons 1-5)`. A multi-season scope right
        // after a season-less range names the seasons the absolute range
        // covers; global_range_season_annotations then projects the release
        // as a pack of those seasons.

        for range_span in &self.ids {
            let ReleaseIdentity::RangePackIdentity {
                season: None,
                range_start,
                range_end,
            } = range_span.identity
            else {
                continue;
            };
            if year_like_range(range_start, range_end) {
                continue;
            }
            for scope in &self.ids {
                let ReleaseIdentity::SeasonPackIdentity { ref seasons, .. } = scope.identity else {
                    continue;
                };
                if seasons.len() < 2 || scope.start != range_span.end {
                    continue;
                }
                let identity = range_span.identity.clone();
                let rec_fv = range_span.rec_fv.clone() + scope.rec_fv.clone();
                let Some(prior) = family_prior(self.context, ParseFamily::EpisodeRangePack) else {
                    continue;
                };
                let ctx_fv =
                    identity_context_term(&identity, self.context, ParseFamily::EpisodeRangePack);
                let fv = prior + rec_fv.clone() + ctx_fv.clone();
                added.push(IdSpan {
                    start: range_span.start,
                    end: scope.end,
                    family: ParseFamily::EpisodeRangePack,
                    identity,
                    evidence: "lattice:range_with_multi_season_scope",
                    total: fv.score(&self.w),
                    recogniser: rec_fv.score(&self.w),
                    context: ctx_fv.score(&self.w),
                    fv,
                    rec_fv,
                    core: vec![TokenRange::new(range_span.start, scope.end)],
                });
            }
        }
        for pack in &self.ids {
            if !matches!(pack.identity, ReleaseIdentity::SeasonPackIdentity { .. }) {
                continue;
            }
            let extras = tokens
                .get(pack.end)
                .is_some_and(|token| token.normalized == "+")
                && tokens.get(pack.end + 1).is_some_and(|token| {
                    matches!(
                        token.normalized.as_str(),
                        "OVA"
                            | "OVAS"
                            | "OAD"
                            | "OADS"
                            | "SP"
                            | "SPS"
                            | "SPECIAL"
                            | "SPECIALS"
                            | "MOVIE"
                            | "MOVIES"
                            | "EXTRAS"
                    )
                });
            if extras {
                let mut extended = pack.clone();
                extended.end = pack.end + 2;
                extended.rec_fv.push(B::pack_plus_extras as u16);
                extended.fv.push(B::pack_plus_extras as u16);
                extended.recogniser = extended.rec_fv.score(&self.w);
                extended.total = extended.fv.score(&self.w);
                extended.evidence = "lattice:pack_plus_extras";
                extended.core = vec![TokenRange::new(pack.start, pack.end + 2)];
                added.push(extended);
            }
        }
        if !shadowed.is_empty() {
            self.ids.retain(|span| {
                !(matches!(span.identity, ReleaseIdentity::SeasonPackIdentity { .. })
                    && shadowed.contains(&(span.start, span.end)))
            });
        }
        self.ids.extend(added);
    }

    /// `Part 2 - 08` / `Part.2-07`: the part marker and its number belong to
    /// the numbering, not the title (the general title drops them too).
    fn exclude_part_marker_before_episode(&mut self) {
        let tokens = self.tokens;
        for index in 0..tokens.len().saturating_sub(2) {
            if part_number_then_episode(tokens, index + 1)
                && numeric(tokens, index + 2).is_some()
                && tokens[index + 1].group_id == tokens[index].group_id
            {
                self.title_word[index] = None;
                self.title_word[index + 1] = None;
            }
        }
    }

    /// `Copper.Part.II.BluRay`: in a name with no numbering, `Part` and its
    /// numeral after the title words are the title's own sequel number.
    fn movie_part_title(&mut self) {
        let tokens = self.tokens;
        let numeral = |text: &str| {
            (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
                || (1..=4).contains(&text.len())
                    && text.bytes().all(|b| matches!(b, b'I' | b'V' | b'X'))
                || matches!(text, "ONE" | "TWO" | "THREE" | "FOUR")
        };
        let norms: Vec<&str> = tokens.iter().map(|t| t.normalized.as_str()).collect();
        // The numeral closes the title: what follows is a tag, not more words.
        let closes = |at: usize| {
            at >= self.n
                || tokens[at].bracket_depth > 0
                || self.title_word[at].is_none_or(|w| w < 0)
                || parse_year(norms[at]).is_some()
                || crate::lattice_attrs::words::is_technical_word(norms[at])
                || crate::lattice_attrs::words::edition_at(&norms, at).is_some()
                || crate::lattice_attrs::words::language_word(norms[at]).is_some()
                || crate::lattice_attrs::words::source_word(norms[at]).is_some()
        };
        let parts: Vec<usize> = (1..self.n.saturating_sub(1))
            .filter(|&index| {
                let next = tokens.get(index + 2).map(|t| t.normalized.as_str());
                self.ids.is_empty()
                    && tokens[index].normalized == "PART"
                    && closes(index + 2)
                    && tokens[index].bracket_depth == 0
                    && tokens[index + 1].bracket_depth == 0
                    && tokens[index - 1].bracket_depth == 0
                    && self.title_word[index - 1].is_some_and(|w| w >= 0)
                    && numeral(tokens[index + 1].normalized.as_str())
                    && !next.is_some_and(|t| t == "OF" || t.bytes().all(|b| b.is_ascii_digit()))
            })
            .collect();
        // `Title 0 - 01`: a zero before the episode is no season or episode
        // of its own; it is the title's number.
        let zeros: Vec<usize> = (1..self.n.saturating_sub(1))
            .filter(|&index| {
                norms[index] == "0"
                    && tokens[index].bracket_depth == 0
                    && self.title_word[index - 1].is_some_and(|w| w >= 0)
                    && tokens[index + 1].separator_before == SeparatorKind::Hyphen
                    && norms[index + 1].len() > 1
                    && norms[index + 1].starts_with('0')
                    && norms[index + 1].bytes().all(|b| b.is_ascii_digit())
            })
            .collect();
        for index in zeros {
            self.title_word[index] = Some(0);
            self.forced[index] = true;
        }
        for index in parts {
            for at in [index, index + 1] {
                self.title_word[at] = Some(0);
                self.forced[at] = true;
            }
            // The tag after the numeral ends the title.
            if let Some(Some(weight)) = self.title_word.get(index + 2).copied() {
                self.title_word[index + 2] = Some(weight.min(-10));
            }
        }
    }

    /// A number measured in a unit (`10-bit`) is release metadata: it and its
    /// unit end the title, as they did when the number was (wrongly) read as
    /// an episode.
    fn exclude_measured_quantity(&mut self) {
        let tokens = self.tokens;
        for index in 0..tokens.len().saturating_sub(1) {
            if measured_quantity(tokens, index) {
                self.title_word[index] = None;
                self.title_word[index + 1] = None;
            }
        }
    }

    /// `[H.264]`: a codec split by a dot or a space inside one technical
    /// scope is never title text.
    fn exclude_split_codec(&mut self) {
        let tokens = self.tokens;
        for index in 0..tokens.len().saturating_sub(1) {
            let (token, next) = (&tokens[index], &tokens[index + 1]);
            if matches!(
                next.separator_before,
                SeparatorKind::Dot | SeparatorKind::Space
            ) && token.group_id == next.group_id
                && token.bracket_depth == next.bracket_depth
                && crate::enrichment::parse_split_video_codec(
                    token.normalized.as_str(),
                    Some(next.normalized.as_str()),
                )
                .is_some()
            {
                self.title_word[index] = None;
                self.title_word[index + 1] = None;
            }
        }
    }

    /// `(2021) (Season 1 | Part 01 [EP: 01-13])`: a labeled episode range takes
    /// its season from the `Season N` written before it; those words are the
    /// range's scope, never title text.
    fn exclude_label_season_scope(&mut self) {
        let tokens = self.tokens;
        let mut scope = Vec::new();
        for span in &self.ids {
            if span.evidence != "family:range_pack_labeled"
                || !matches!(
                    span.identity,
                    ReleaseIdentity::RangePackIdentity {
                        season: Some(_),
                        ..
                    }
                )
            {
                continue;
            }
            if let Some(at) = (span.start.saturating_sub(16)..span.start)
                .rev()
                .find(|&at| tokens[at].normalized == "SEASON")
                && tokens[at].bracket_depth > 0
                && tokens[at].bracket_depth <= tokens[span.start].bracket_depth
                && numeric(tokens, at + 1).is_some()
            {
                scope.extend([at, at + 1]);
            }
        }
        for index in scope {
            self.title_word[index] = None;
        }
    }

    /// `S01 (WEB 1080p) | S02 | 01-13 | Batch`: late batch bounds after a
    /// season scope with another explicit identity between them belong to
    /// neither. The scope stays a partial pack of its season, and nothing
    /// from the scope's end through the bounds is read as identity.
    fn cross_late_batch(&mut self) {
        let tokens = self.tokens;
        let explicit = |identity: &ReleaseIdentity| match identity {
            ReleaseIdentity::StandardEpisodeIdentity { .. }
            | ReleaseIdentity::SeasonPackIdentity { .. }
            | ReleaseIdentity::RangePackIdentity { .. } => true,
            ReleaseIdentity::AbsoluteIdentity {
                absolute_episode_numbers,
                ..
            } => absolute_episode_numbers.len() >= 2,
            _ => false,
        };
        let batch = self.ids.iter().find(|span| {
            span.start > 0
                && match &span.identity {
                    ReleaseIdentity::RangePackIdentity { .. } => true,
                    ReleaseIdentity::AbsoluteIdentity {
                        absolute_episode_numbers,
                        ..
                    } => absolute_episode_numbers.len() >= 2,
                    _ => false,
                }
                && tokens[span.end..]
                    .iter()
                    .find(|next| !next.normalized.is_empty())
                    .is_some_and(|next| next.normalized == "BATCH")
                && crate::convention::input_slice(tokens, span.start - 1, span.start).contains('|')
        });
        let Some((batch_start, batch_end)) = batch.map(|span| (span.start, span.end)) else {
            return;
        };
        let scope = self
            .ids
            .iter()
            .filter(|span| {
                span.end <= batch_start
                    && matches!(&span.identity, ReleaseIdentity::SeasonPackIdentity { seasons, .. } if seasons.len() == 1)
            })
            .map(|span| (span.start, span.end))
            .min();
        let Some((scope_start, scope_end)) = scope else {
            return;
        };
        let crossed = self.ids.iter().any(|span| {
            span.start >= scope_end
                && span.end <= batch_start
                && !(span.start == batch_start && span.end == batch_end)
                && explicit(&span.identity)
        });
        if !crossed {
            return;
        }
        self.ids
            .retain(|span| !(span.start < batch_end && span.end > scope_end));
        for span in &mut self.ids {
            if span.start == scope_start
                && span.end == scope_end
                && let ReleaseIdentity::SeasonPackIdentity { is_partial, .. } = &mut span.identity
            {
                *is_partial = true;
            }
        }
        self.crossed_scopes.push(scope_start);
    }

    /// Range guard: a span of two years (`(2021-2022)`, `1981-2008`) is
    /// release metadata. It ends the title, as it did when the span was
    /// (wrongly) read as an episode range. Only its first year can be read
    /// as the release year.
    fn exclude_year_span(&mut self) {
        let tokens = self.tokens;
        for index in 0..tokens.len().saturating_sub(1) {
            let (first, second) = (&tokens[index], &tokens[index + 1]);
            let (Some(start), Some(end)) = (
                parse_year(first.normalized.as_str()),
                parse_year(second.normalized.as_str()),
            ) else {
                continue;
            };
            if second.separator_before != SeparatorKind::Hyphen
                || end <= start
                || !crate::parse::implausible_range(tokens, index, start as u32, end as u32)
            {
                continue;
            }
            self.title_word[index] = None;
            self.title_word[index + 1] = None;
            // The first year may be the release year (the year the show
            // started); the second is claimed as release metadata at a
            // year's weight without setting the year.
            for k in [index + 1] {
                for gap in &mut self.m_choices[k] {
                    if let Some(year) = gap.iter().position(|choice| choice.2) {
                        let (_, score, _, fv) = gap.remove(year);
                        gap.retain(|choice| choice.0 != MChoice::Meta);
                        gap.push((MChoice::Meta, score, false, fv));
                    }
                }
            }
        }
    }

    /// `S03E02.April.26th.1915`: a year written after a month and a day is
    /// the date of an episode title, not the release year.
    fn exclude_dated_phrase_year(&mut self) {
        let tokens = self.tokens;
        let month = |t: &Token| {
            matches!(
                t.normalized.as_str(),
                "JANUARY"
                    | "FEBRUARY"
                    | "MARCH"
                    | "APRIL"
                    | "MAY"
                    | "JUNE"
                    | "JULY"
                    | "AUGUST"
                    | "SEPTEMBER"
                    | "OCTOBER"
                    | "NOVEMBER"
                    | "DECEMBER"
                    | "JAN"
                    | "FEB"
                    | "MAR"
                    | "APR"
                    | "JUN"
                    | "JUL"
                    | "AUG"
                    | "SEP"
                    | "SEPT"
                    | "OCT"
                    | "NOV"
                    | "DEC"
            )
        };
        let day = |t: &Token| {
            let text = t.normalized.as_str();
            let digits = text.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            let suffix = &text[digits.len()..];
            (1..=2).contains(&digits.len())
                && digits.bytes().all(|b| b.is_ascii_digit())
                && digits.parse::<u32>().is_ok_and(|d| (1..=31).contains(&d))
                && matches!(suffix, "" | "ST" | "ND" | "RD" | "TH")
        };
        // `(整理时间：2023.05.02)`: the year of a date under a time label dates
        // the upload or the collection, not the release.
        for index in 1..tokens.len() {
            if parse_year(tokens[index].normalized.as_str()).is_some()
                && labelled_date(tokens, index)
            {
                for gap in &mut self.m_choices[index] {
                    gap.retain(|choice| !choice.2);
                }
            }
        }
        for index in 2..tokens.len() {
            if parse_year(tokens[index].normalized.as_str()).is_none()
                || !((month(&tokens[index - 2]) && day(&tokens[index - 1]))
                    || (day(&tokens[index - 2]) && month(&tokens[index - 1])))
                // Only after an episode's number: at the head of the name
                // (`September.5.2024`) the date is the title and the year
                // the release year.
                || !(0..index - 2).any(|before| {
                    parse_standard_episode_token(tokens[before].normalized.as_str()).is_some()
                })
            {
                continue;
            }
            for gap in &mut self.m_choices[index] {
                gap.retain(|choice| !choice.2);
            }
        }
    }

    /// Title words that a tag or marker table also knows. Before the first
    /// hard marker of the name (`SW_FIX_TITLE_TAGS`) such a word is held in
    /// the title: every reading must place it there, and an identity that
    /// reads it is dropped.
    fn force_title_words(&mut self) {
        if !crate::convention::general_title_rules() {
            return;
        }
        let tokens = self.tokens;
        let n = self.n;
        let role = |i: usize| self.annotations[i].primary_role;
        let text = |i: usize| tokens[i].normalized.as_str();
        let has_digit = |i: usize| text(i).bytes().any(|b| b.is_ascii_digit());
        let has_letter = |i: usize| text(i).chars().any(char::is_alphabetic);
        let all_digits =
            |i: usize| !text(i).is_empty() && text(i).bytes().all(|b| b.is_ascii_digit());
        let leading = |i: usize| {
            self.leading_group
                .is_some_and(|range| (range.start_token..range.end_token).contains(&i))
        };
        let episode_marker = |i: usize| {
            matches!(role(i), TokenRole::EpisodeMarker | TokenRole::SeasonMarker)
                && has_digit(i)
                && has_letter(i)
        };
        let year = |i: usize| parse_year(text(i)).is_some();
        // A hard marker: numbering with its marker, a year (also the year of a
        // date), a resolution, a codec, a source after the first word, or a
        // number after a spaced dash.
        let hard = |i: usize| {
            year(i)
                || episode_marker(i)
                || (role(i) == TokenRole::Quality && has_digit(i) && !all_digits(i))
                || (i > 0 && matches!(role(i), TokenRole::Source | TokenRole::VideoCodec | TokenRole::AudioCodec))
                || (all_digits(i)
                    && tokens[i].separator_before == SeparatorKind::Hyphen
                    && tokens[i].separator_before_has_space)
                // A bare number after the first word (`Title 09 Sub`, `Title 37-50`)
                // may be numbering; nothing after it is held in the title.
                || (i > 0 && all_digits(i))
        };
        let first_hard = (0..n).find(|&i| !leading(i) && hard(i)).unwrap_or(n);
        let free = |i: usize| {
            i < first_hard
                && tokens[i].bracket_depth == 0
                && !leading(i)
                && self.title_word[i].is_some()
        };
        let norms: Vec<&str> = tokens.iter().map(|t| t.normalized.as_str()).collect();
        // Tag-region words (`DL`, `SUBBED`, `DOKU`, `Extended.Cut`) are never the
        // plain word that holds a tag word in the title.
        let tag_region_word = |i: usize| {
            let t = text(i);
            matches!(
                t,
                "DL" | "DUB"
                    | "DUBBED"
                    | "SEASON"
                    | "SERIES"
                    | "SAISON"
                    | "STAFFEL"
                    | "TEMPORADA"
                    | "PART"
                    | "VOL"
                    | "VOLUME"
                    | "EPISODE"
                    | "EP"
                    | "CHAPTER"
            ) || t.ends_with("DUB")
                || t.ends_with("DUBBED")
                || crate::lattice_attrs::words::marker(t).is_some()
                || crate::lattice_attrs::words::is_technical_word(t)
                || crate::lattice_attrs::words::edition_at(&norms, i).is_some()
                || (i > 0
                    && crate::lattice_attrs::words::edition_at(&norms, i - 1)
                        .is_some_and(|(_, used)| used == 2))
        };
        let plain = |i: usize| {
            free(i)
                && role(i) == TokenRole::TitleWord
                && is_title_like_token(&tokens[i])
                && !tag_region_word(i)
        };
        let has_lower = tokens.iter().any(|t| t.raw.chars().any(char::is_lowercase));
        // `GERMAN` in a mixed-case name is a tag, `French` is a word.
        let shouting = |i: usize| {
            let raw = &tokens[i].raw;
            has_lower
                && raw.chars().filter(|c| c.is_alphabetic()).count() >= 3
                && !raw.chars().any(char::is_lowercase)
        };
        let ordinal = |i: usize| {
            let t = text(i);
            let head = t.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            !head.is_empty()
                && head.bytes().all(|b| b.is_ascii_digit())
                && matches!(&t[head.len()..], "ST" | "ND" | "RD" | "TH")
                // `10th.Sep.2024`: an ordinal day before a month name and a
                // year is an air date, not a title word.
                && !(i + 2 < n
                    && month_from_name(text(i + 1)).is_some()
                    && parse_year(text(i + 2)).is_some())
        };
        let mut forced = vec![false; n];
        for i in 0..first_hard {
            if !free(i) {
                continue;
            }
            let next_plain = i + 1 < n && plain(i + 1);
            let after_title = i > 0 && (plain(i - 1) || forced[i - 1]);
            let closes_title_before = |marker: &dyn Fn(usize) -> bool| {
                after_title && i + 1 == first_hard && first_hard < n && marker(first_hard)
            };
            // A full language name right before the numbering is a tag
            // (`Title.Hindi.S01`); a code there is title (`Kettle.Den.CA.S10E01`).
            let language = crate::lattice_attrs::words::language_word(text(i));
            let language_name = language
                .is_some_and(|w| w.strength == crate::lattice_attrs::words::CodeStrength::Name);
            // `VOSTFR` names subtitles; it is never a title word.
            let subtitle_word = language.is_some_and(|w| w.subtitle)
                || matches!(text(i), "VOSTFR" | "SUBFRENCH" | "VOST" | "VOSTA" | "VOSE");
            let tag_word = crate::lattice_attrs::words::edition_at(&norms, i).is_none()
                && crate::lattice_attrs::words::marker(text(i)).is_none()
                && !subtitle_word
                && (matches!(role(i), TokenRole::Language | TokenRole::StreamingService)
                    // `2nd Cour - 21`: the ordinal numbers the cour.
                    || (ordinal(i) && !(i + 1 < n && text(i + 1) == "COUR"))
                    || (i == 0 && role(i) == TokenRole::Source));
            // `101.Kettlemen.1961`, `360.2011.1080p`: a bare number opening the name is its title.
            // `01-04. Title`: a padded ascending pair closed by a dot numbers the
            // file, it is not title text.
            let leading_range = n > 2
                && all_digits(0)
                && all_digits(1)
                && tokens[0].separator_after == SeparatorKind::Hyphen
                && tokens[1].separator_after == SeparatorKind::Dot
                && !tokens[1].separator_before_has_space
                && tokens[0].raw.len() >= 2
                && tokens[0].raw.len() == tokens[1].raw.len()
                && tokens[0].raw.starts_with('0')
                && tokens[0].raw < tokens[1].raw
                && role(2) == TokenRole::TitleWord
                && is_title_like_token(&tokens[2]);
            let leading_number = i == 0 && all_digits(0) && n > 1 && !leading_range;
            forced[i] = if leading_number {
                true
            } else if tag_word {
                (next_plain && !(i > 0 && shouting(i)))
                    || (!language_name && closes_title_before(&episode_marker))
            } else {
                false
            };
        }
        // Every forced token must fit one title run.
        if let (Some(lo), Some(hi)) = (
            forced.iter().position(|f| *f),
            forced.iter().rposition(|f| *f),
        ) && (lo..=hi).all(&free)
        {
            self.forced = forced;
        }
        let forced = &self.forced;
        self.ids
            .retain(|id| !(id.start..id.end).any(|index| forced[index]));
    }

    /// CJK names: tag brackets at the head of the name (`[国漫]`,
    /// `【2026夏季日剧】`, `[搬運]`) and a second group bracket after them
    /// (`[搬運][ANi] Title`, `【…】[MagicStar] Title`) are not title text.
    /// `[Group] (sub español) Title`: a bracket of subtitle and language
    /// words before the title is a tag, never title text.
    fn skip_lead_language_bracket(&mut self) {
        let tokens = self.tokens;
        let mut i = self.leading_group.map_or(0, |range| range.end_token);
        while i < self.n && tokens[i].bracket_depth > 0 && tokens[i].group_id.is_some() {
            let g = tokens[i].group_id;
            let end = (i..self.n)
                .find(|&j| tokens[j].group_id != g)
                .unwrap_or(self.n);
            let tag = |token: &Token| {
                let norm = token.normalized.as_str();
                crate::lattice_attrs::words::language_word(norm).is_some()
                    || matches!(
                        norm,
                        "SUB" | "SUBS" | "SUBBED" | "DUB" | "DUBBED" | "SUBTITULADO" | "LEGENDADO"
                    )
            };
            if end == self.n || !tokens[i..end].iter().all(tag) {
                break;
            }
            for k in i..end {
                self.title_word[k] = None;
            }
            i = end;
        }
    }

    fn skip_lead_tag_brackets(&mut self) {
        if crate::convention::active_branch() != Some(crate::convention::Branch::CjkFansub) {
            return;
        }
        let tokens = self.tokens;
        let n = self.n;
        let mut i = 0;
        let mut brackets_before = 0;
        while i < n && tokens[i].bracket_depth > 0 && tokens[i].group_id.is_some() {
            let g = tokens[i].group_id;
            let end = (i..n).find(|&j| tokens[j].group_id != g).unwrap_or(n);
            let in_leading = self
                .leading_group
                .is_some_and(|r| r.start_token <= i && end <= r.end_token);
            let text: String = tokens[i..end]
                .iter()
                .map(|t| t.raw.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let after_plain = tokens
                .get(end)
                .is_some_and(|t| t.bracket_depth == 0 && t.raw.chars().any(char::is_alphabetic));
            let latin_group = brackets_before > 0
                && end - i <= 2
                && after_plain
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_')
                && text.chars().any(|c| c.is_ascii_alphabetic());
            // `[Kettle字幕社][1月新番][Title]`: an opening group credit the
            // group reading left out still comes before the tag brackets.
            let opening_credit = i == 0 && crate::convention::groups::cjk_group_credit(&text);
            if !in_leading
                && !(crate::convention::cjk::lead_tag_text(&text) || latin_group || opening_credit)
            {
                break;
            }
            if !in_leading {
                for k in i..end {
                    self.title_word[k] = None;
                }
            }
            brackets_before += 1;
            i = end;
        }
    }

    /// Dotted names: a word between the title and its year or `SxxEyy` that
    /// the title holds (`Brass.Born.Chinese.S01E08`, `The.417.2022`,
    /// `Dunmere.Part.Two.2024`): a language name, a short number, or `Part` with
    /// its numeral, right after a title word and right before the anchor. A
    /// language name bridges only before `SxxEyy`.
    fn bridge_dotted_title(&mut self) {
        if !crate::convention::general_title_rules() {
            return;
        }
        let tokens = self.tokens;
        let n = self.n;
        let text = |i: usize| tokens[i].normalized.as_str();
        let dotted = |i: usize| {
            tokens[i].bracket_depth == 0 && tokens[i].separator_before == SeparatorKind::Dot
        };
        let all_digits =
            |i: usize| !text(i).is_empty() && text(i).bytes().all(|b| b.is_ascii_digit());
        let anchor = |i: usize| {
            i < n
                && dotted(i)
                && (parse_year(text(i)).is_some()
                    || parse_standard_episode_token(text(i)).is_some_and(|(s, _)| s.is_some()))
        };
        let title_word = |i: usize| {
            tokens[i].bracket_depth == 0
                && (self.forced[i]
                    || (self.annotations[i].primary_role == TokenRole::TitleWord
                        && is_title_like_token(&tokens[i])
                        && self.title_word[i].is_some_and(|w| w >= 0)))
        };
        let numeral = |i: usize| {
            i < n
                && dotted(i)
                && ((all_digits(i) && text(i).len() <= 2)
                    || matches!(
                        text(i),
                        "I" | "II"
                            | "III"
                            | "IV"
                            | "V"
                            | "VI"
                            | "ONE"
                            | "TWO"
                            | "THREE"
                            | "FOUR"
                            | "FIVE"
                    ))
        };
        let mut add: Vec<usize> = Vec::new();
        for i in 1..n {
            if !dotted(i) || !title_word(i - 1) || !(0..i).all(|j| tokens[j].bracket_depth == 0) {
                continue;
            }
            let language = crate::lattice_attrs::words::language_word(text(i));
            let language_name = language.is_some_and(|w| {
                w.strength == crate::lattice_attrs::words::CodeStrength::Name && !w.subtitle
            }) && !(i + 1..n)
                .any(|j| tokens[j].normalized == tokens[i].normalized);
            let short_number = all_digits(i) && text(i).len() <= 3 && parse_year(text(i)).is_none();
            // A language name before a year is the release's language
            // (`Title.German.2011`); before `SxxEyy` it may be the title's.
            let episode_anchor = i + 1 < n && parse_year(text(i + 1)).is_none();
            if ((language_name && episode_anchor) || short_number) && anchor(i + 1) {
                add.push(i);
                break;
            } else if text(i) == "PART" && numeral(i + 1) && anchor(i + 2) {
                add.extend([i, i + 1]);
                break;
            }
            if anchor(i) {
                break;
            }
        }
        if add.is_empty() {
            return;
        }
        let lo = add[0];
        if (0..lo).any(|j| self.forced[j]) && !self.forced[lo - 1] {
            return;
        }
        for &i in &add {
            self.hold_title(i, B::dotted_title_bridge);
        }
    }

    /// `LIMITED` written as a tag (`LIMITED`, `LiMiTED`) right before another
    /// tag ends the title; `Limited` in a title
    /// (`The Copper Limited Express`) stays a title word.
    fn limited_tag(&mut self) {
        if !crate::convention::general_title_rules() {
            return;
        }
        let tokens = self.tokens;
        for i in 1..self.n {
            let raw = tokens[i].raw.as_str();
            if tokens[i].normalized != "LIMITED"
                || raw == "Limited"
                || raw == "limited"
                || self.forced[i]
            {
                continue;
            }
            let Some(next) = tokens.get(i + 1) else {
                continue;
            };
            let next_tag = parse_year(&next.normalized).is_some()
                || crate::lattice_attrs::words::is_technical_word(&next.normalized)
                || crate::lattice_attrs::words::language_word(&next.normalized).is_some()
                || matches!(
                    self.annotations[i + 1].primary_role,
                    TokenRole::Language
                        | TokenRole::Quality
                        | TokenRole::Source
                        | TokenRole::VideoCodec
                        | TokenRole::AudioCodec
                );
            if next_tag && self.title_word[i].is_some() {
                self.title_word[i] = Some(-20);
            }
        }
    }

    /// A token that a recogniser reads as numbering costs extra when
    /// a reading puts it in the title instead: its plain title feature is
    /// replaced by the overlap feature (anchors keep their own).
    fn apply_title_identity_overlap(&mut self) {
        for span in &self.ids {
            if !span.evidence.starts_with("family:") {
                continue;
            }
            for index in span.start..span.end {
                if let Some(base) = self.title_base[index].as_mut()
                    && matches!(*base, B::title_word | B::title_numeric | B::title_meta_word)
                {
                    *base = B::title_identity_overlap;
                }
            }
        }
    }

    /// Between title and identity only a square-bracketed group may stand
    /// (`(US)` is a title qualifier, `[Group]` is a tag).
    fn gap_group_allowed(&self, k: usize) -> bool {
        self.tokens[self.group_spans[k].start_token].separator_before == SeparatorKind::OpenBracket
    }

    fn group_allowed(&self, k: usize) -> bool {
        let range = self.group_spans[k];
        !(range.start_token..range.end_token).any(|index| self.forced[index])
    }

    /// Alternatives for one metadata-zone token: (choice, score, sets_year).
    fn m_token_choices(
        &self,
        index: usize,
        year_seen: bool,
        in_gap: bool,
    ) -> SmallVec<[(MChoice, i32, bool); 4]> {
        if self.forced[index] {
            return SmallVec::new();
        }
        self.m_choices[index][usize::from(in_gap)]
            .iter()
            .filter(|choice| !choice.2 || !year_seen)
            .map(|choice| (choice.0, choice.1, choice.2))
            .collect()
    }

    // ---------- exact dynamic programming ----------

    pub(crate) fn solve(&self) -> Solved {
        let n = self.n;
        // A: prefix zone covering [0, i).
        let mut a = vec![NEG; n + 1];
        let mut a_back = vec![(usize::MAX, false); n + 1];
        a[0] = 0;
        for i in 0..n {
            if a[i] == NEG {
                continue;
            }
            let value = a[i] + self.prefix_score[i];
            if !self.forced[i] && value > a[i + 1] {
                a[i + 1] = value;
                a_back[i + 1] = (i, false);
            }
            if let Some(group) = self.leading_group
                && group.start_token == i
            {
                let value = a[i] + self.leading_score;
                if value > a[group.end_token] {
                    a[group.end_token] = value;
                    a_back[group.end_token] = (i, true);
                }
            }
        }
        // T[s][e][h]: best title tiling of [s, e), h = a context hit was used.
        let idx = |s: usize, e: usize, h: usize| (s * (n + 1) + e) * 2 + h;
        let mut t = vec![NEG; (n + 1) * (n + 1) * 2];
        let mut t_back: Vec<(usize, usize, Option<usize>)> =
            vec![(usize::MAX, 0, None); (n + 1) * (n + 1) * 2];
        let mut hits_ending: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (hit_index, hit) in self.title_hits.iter().enumerate() {
            hits_ending[hit.hit.token_range.end_token].push(hit_index);
        }
        for s in 0..=n {
            t[idx(s, s, 0)] = 0;
            for e in s + 1..=n {
                for h in 0..2 {
                    let mut best = NEG;
                    let mut back = (usize::MAX, 0, None);
                    if let Some(score) = self.title_word[e - 1]
                        && t[idx(s, e - 1, h)] != NEG
                    {
                        let value = t[idx(s, e - 1, h)] + score;
                        if value > best {
                            best = value;
                            back = (e - 1, h, None);
                        }
                    }
                    if h == 1 {
                        for &hit_index in &hits_ending[e] {
                            let hit = &self.title_hits[hit_index];
                            let start = hit.hit.token_range.start_token;
                            if start < s {
                                continue;
                            }
                            // At most one context phrase counts per title.
                            for prev_h in 0..1 {
                                if t[idx(s, start, prev_h)] == NEG {
                                    continue;
                                }
                                let value = t[idx(s, start, prev_h)] + hit.score;
                                if value > best {
                                    best = value;
                                    back = (start, prev_h, Some(hit_index));
                                }
                            }
                        }
                    }
                    t[idx(s, e, h)] = best;
                    t_back[idx(s, e, h)] = back;
                }
            }
        }
        // BT[e]: best prefix + title ending at e.
        let mut bt = vec![NEG; n + 1];
        let mut bt_arg = vec![(0usize, 0usize); n + 1];
        // The number of a season phrase (`Season 2`) never opens a title.
        let season_number_start: Vec<bool> = {
            (0..=n)
                .map(|index| season_phrase_number(self.tokens, index))
                .collect()
        };
        for e in 0..=n {
            for s in 0..=e {
                if a[s] == NEG || (s < e && season_number_start[s]) {
                    continue;
                }
                for h in 0..2 {
                    if t[idx(s, e, h)] == NEG {
                        continue;
                    }
                    let mut value = a[s] + t[idx(s, e, h)];
                    if h == 0 && self.has_context_title {
                        value += self.context_miss_score;
                    }
                    if s == e {
                        value += self.empty_title_score;
                    }
                    if value > bt[e] {
                        bt[e] = value;
                        bt_arg[e] = (s, h);
                    }
                }
            }
        }
        // B[i][y][g]: best metadata-zone completion of [i, n).
        let bidx = |i: usize, y: usize, g: usize| (i * 2 + y) * 2 + g;
        let mut b = vec![NEG; (n + 1) * 4];
        let mut b_back: Vec<(MChoice, usize, usize, usize)> =
            vec![(MChoice::Unclaimed, 0, 0, 0); (n + 1) * 4];
        let mut ep_starting: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (k, hit) in self.episode_hits.iter().enumerate() {
            let range = hit.hit.token_range;
            if (range.start_token..range.end_token).any(|index| self.forced[index]) {
                continue;
            }
            ep_starting[range.start_token].push(k);
        }
        let mut group_starting: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (k, range) in self.group_spans.iter().enumerate() {
            if self.group_allowed(k) {
                group_starting[range.start_token].push(k);
            }
        }
        for y in 0..2 {
            for g in 0..2 {
                b[bidx(n, y, g)] = 0;
            }
        }
        for i in (0..n).rev() {
            for y in 0..2 {
                for g in 0..2 {
                    let mut best = NEG;
                    let mut back = (MChoice::Unclaimed, i + 1, y, g);
                    for (choice, score, sets_year) in self.m_token_choices(i, y == 1, false) {
                        let ny = if sets_year { 1 } else { y };
                        if b[bidx(i + 1, ny, g)] == NEG {
                            continue;
                        }
                        let value = score + b[bidx(i + 1, ny, g)];
                        if value > best {
                            best = value;
                            back = (choice, i + 1, ny, g);
                        }
                    }
                    for &k in &ep_starting[i] {
                        let end = self.episode_hits[k].hit.token_range.end_token;
                        if b[bidx(end, y, g)] == NEG {
                            continue;
                        }
                        let value = self.episode_hits[k].score + b[bidx(end, y, g)];
                        if value > best {
                            best = value;
                            back = (MChoice::EpisodeTitle(k), end, y, g);
                        }
                    }
                    if g == 0 {
                        for &k in &group_starting[i] {
                            let end = self.group_spans[k].end_token;
                            if b[bidx(end, y, 1)] == NEG {
                                continue;
                            }
                            let value = self.group_score[k] + b[bidx(end, y, 1)];
                            if value > best {
                                best = value;
                                back = (MChoice::Group(k), end, y, 1);
                            }
                        }
                    }
                    b[bidx(i, y, g)] = best;
                    b_back[bidx(i, y, g)] = back;
                }
            }
        }
        // G[e][j][y][g]: best gap zone covering [e, j) between title and identity.
        let gidx = |e: usize, j: usize, y: usize, g: usize| ((e * (n + 1) + j) * 2 + y) * 2 + g;
        let mut gap = vec![NEG; (n + 1) * (n + 1) * 4];
        let mut gap_back: Vec<(MChoice, usize, usize, usize)> =
            vec![(MChoice::Unclaimed, 0, 0, 0); (n + 1) * (n + 1) * 4];
        for e in 0..=n {
            gap[gidx(e, e, 0, 0)] = 0;
            for j in e..n {
                for y in 0..2 {
                    for g in 0..2 {
                        let here = gap[gidx(e, j, y, g)];
                        if here == NEG {
                            continue;
                        }
                        for (choice, score, sets_year) in self.m_token_choices(j, y == 1, true) {
                            let ny = if sets_year { 1 } else { y };
                            let slot = gidx(e, j + 1, ny, g);
                            if here + score > gap[slot] {
                                gap[slot] = here + score;
                                gap_back[slot] = (choice, j, y, g);
                            }
                        }
                        if g == 0 {
                            for &k in &group_starting[j] {
                                if !self.gap_group_allowed(k) {
                                    continue;
                                }
                                let end = self.group_spans[k].end_token;
                                let slot = gidx(e, end, y, 1);
                                if here + self.group_score[k] > gap[slot] {
                                    gap[slot] = here + self.group_score[k];
                                    gap_back[slot] = (MChoice::Group(k), j, y, g);
                                }
                            }
                        }
                    }
                }
            }
        }
        // Readings: one per identity span (its exact best completion),
        // one per (identity-less family, title end).
        let mut readings = Vec::new();
        for (k, id) in self.ids.iter().enumerate() {
            let mut best: Option<Reading> = None;
            for e in 0..=id.start {
                if bt[e] == NEG {
                    continue;
                }
                for y in 0..2 {
                    for g in 0..2 {
                        let gap_score = gap[gidx(e, id.start, y, g)];
                        let tail = b[bidx(id.end, y, g)];
                        if gap_score == NEG || tail == NEG {
                            continue;
                        }
                        let score = bt[e] + gap_score + id.total + tail;
                        if best.as_ref().is_none_or(|reading| score > reading.score) {
                            best = Some(Reading {
                                score,
                                title_start: bt_arg[e].0,
                                title_end: e,
                                title_hit_flag: bt_arg[e].1,
                                id: Some(k),
                                family: id.family,
                                m_start: id.end,
                                m_year: y,
                                m_group: g,
                            });
                        }
                    }
                }
            }
            readings.extend(best);
        }
        for &(family, prior, _) in &self.noid {
            for e in 0..=n {
                if bt[e] == NEG || b[bidx(e, 0, 0)] == NEG {
                    continue;
                }
                readings.push(Reading {
                    score: bt[e] + prior + b[bidx(e, 0, 0)],
                    title_start: bt_arg[e].0,
                    title_end: e,
                    title_hit_flag: bt_arg[e].1,
                    id: None,
                    family,
                    m_start: e,
                    m_year: 0,
                    m_group: 0,
                });
            }
        }
        // Deterministic order: score, then identity present, then earlier title end.
        readings.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then(right.id.is_some().cmp(&left.id.is_some()))
                .then(left.title_start.cmp(&right.title_start))
                .then(right.title_end.cmp(&left.title_end))
        });
        // A title whose catalog name ends in a written season marker
        // (`Title S2`) is dropped when a reading that scores as well leaves
        // that marker to open the numbering, so the marker numbers what
        // follows as it does after any written season.
        {
            let marker_at: Vec<Option<usize>> = readings
                .iter()
                .map(|reading| {
                    let marker = trailing_season_marker_start(
                        self.tokens,
                        self.annotations,
                        TokenRange {
                            start_token: reading.title_start,
                            end_token: reading.title_end,
                        },
                    )?;
                    // Only a catalog name that holds the marker swallows it;
                    // a title read from loose words keeps its own reading.
                    self.title_hits
                        .iter()
                        .any(|hit| {
                            let range = hit.hit.token_range;
                            range.end_token == reading.title_end
                                && range.start_token >= reading.title_start
                                && range.start_token < marker
                        })
                        .then_some(marker)
                })
                .collect();
            let written = |reading: &Reading, marker: usize| {
                reading.title_end == marker
                    && reading.id.is_some_and(|k| self.ids[k].start == marker)
            };
            let keep: Vec<bool> = readings
                .iter()
                .zip(&marker_at)
                .map(|(reading, marker)| match marker {
                    Some(marker) => !readings.iter().any(|other| {
                        other.score >= reading.score
                            && other.title_start == reading.title_start
                            && written(other, *marker)
                    }),
                    None => true,
                })
                .collect();
            let mut keep = keep.into_iter();
            readings.retain(|_| keep.next().unwrap_or(true));
        }
        Solved {
            a_back,
            t_back,
            b_back,
            gap_back,
            readings,
            n,
        }
    }

    // ---------- state construction ----------

    pub(crate) fn reading_to_state(&self, solved: &Solved, reading: &Reading) -> ParseState {
        let n = self.n;
        let tokens = self.tokens;
        let mut state = ParseState::seeded(n, reading.family, reading.score);
        state.phase = ParsePhase::Metadata;
        state.cursor = n;
        let mut metadata_tokens: Vec<usize> = Vec::new();
        // prefix
        let mut cursor = reading.title_start;
        while cursor > 0 {
            let (prev, group) = solved.a_back[cursor];
            if group {
                let range = TokenRange::new(prev, cursor);
                state.release_group = Some(render_lead_bracket_group(tokens, range));
                for index in prev..cursor {
                    state.consumed_tokens.insert(index);
                }
                state
                    .reasons
                    .push(reason("lattice:leading_group", self.leading_score, None));
            } else if self.m_meta[prev] {
                metadata_tokens.push(prev);
            }
            cursor = prev;
        }
        // title
        let mut title: Vec<usize> = Vec::new();
        let mut e = reading.title_end;
        let mut h = reading.title_hit_flag;
        let s = reading.title_start;
        let idx = |s: usize, e: usize, h: usize| (s * (n + 1) + e) * 2 + h;
        while e > s {
            let (prev, prev_h, hit) = solved.t_back[idx(s, e, h)];
            if let Some(hit_index) = hit {
                let hit = &self.title_hits[hit_index];
                title.extend(hit.hit.token_range.start_token..hit.hit.token_range.end_token);
                for index in hit.hit.token_range.start_token..hit.hit.token_range.end_token {
                    state.consumed_tokens.insert(index);
                }
                state.accepted_alias_hits.push(hit.hit.clone());
                state
                    .context_evidence
                    .push(hit.hit.evidence.code().to_string());
                state
                    .reasons
                    .push(reason("lattice:context_title", hit.score, None));
            } else {
                title.push(e - 1);
            }
            e = prev;
            h = prev_h;
        }
        title.sort_unstable();
        let id_start = reading.id.map(|k| self.ids[k].start);
        trim_title_tail(tokens, &mut title, id_start);
        for index in &title {
            state.title_token_indices.push(*index);
            state.title_token_mask.insert(*index);
        }
        // gap zone between title and identity (walked backwards)
        let mut gap_choices: Vec<(MChoice, usize)> = Vec::new();
        if let Some(k) = reading.id {
            let gidx = |e: usize, j: usize, y: usize, g: usize| ((e * (n + 1) + j) * 2 + y) * 2 + g;
            let mut j = self.ids[k].start;
            let mut y = reading.m_year;
            let mut g = reading.m_group;
            while j > reading.title_end {
                let (choice, prev_j, prev_y, prev_g) =
                    solved.gap_back[gidx(reading.title_end, j, y, g)];
                gap_choices.push((choice, prev_j));
                j = prev_j;
                y = prev_y;
                g = prev_g;
            }
            gap_choices.reverse();
        }
        // identity
        if let Some(k) = reading.id {
            let id = &self.ids[k];
            state.identity = id.identity.clone();
            // With no catalog facet, an undashed bare number right
            // after a title word ends the title as its last word; it is not
            // an episode (`Title 07 FHD [tags]`).
            // Three digits read as season and episode (`Title 163`) are the
            // same bare number.
            let bare_split = id.evidence == "lattice:concat_season_episode"
                && tokens[id.start].raw.len() == 3
                // A CRC32 bracket after it marks a fansub episode.
                && !(id.start + 1..tokens.len()).any(|k| crc_token(tokens, k));
            if (id.evidence == "lattice:bare_absolute" || bare_split)
                && id.end == id.start + 1
                && reading.title_end == id.start
                && title_number_at(tokens, self.context, id.start, reading.title_start)
            {
                state.identity = ReleaseIdentity::Unknown;
                state.family = ParseFamily::Movie;
                state.title_token_indices.push(id.start);
                state.title_token_mask.insert(id.start);
            }
            // `(Title Movie 2: Subtitle)`: a film count inside brackets (an
            // alias after the title) is no episode.
            if matches!(&state.identity, ReleaseIdentity::AbsoluteIdentity { absolute_episode_numbers, .. } if absolute_episode_numbers.len() == 1)
                && id.end == id.start + 1
                && movie_number_at(tokens, id.start)
                && tokens[id.start].bracket_depth > 0
            {
                state.identity = ReleaseIdentity::Unknown;
                state.family = ParseFamily::Movie;
                if reading.title_end == id.start {
                    state.title_token_indices.push(id.start);
                    state.title_token_mask.insert(id.start);
                }
            }
            // Convention path: a season a branch could not tie to the number
            // (a running count after a season marker) travels as a hint.
            if let ReleaseIdentity::AbsoluteIdentity {
                season_hint: Some(season),
                ..
            } = state.identity
            {
                state
                    .reasons
                    .push(reason(CONV_SEASON_HINT_REASON, 0, Some(season.to_string())));
            }
            // Convention path: a contiguous run of absolute numbers without a
            // version is a range pack, as the general range readers give it
            // (raw `1-8`, multi-season scope from the global ranges).
            if let ReleaseIdentity::AbsoluteIdentity {
                absolute_episode_numbers: ref numbers,
                version: None,
                ..
            } = state.identity
                && numbers.len() >= 2
                && numbers.windows(2).all(|pair| pair[1] == pair[0] + 1)
            {
                state.identity = ReleaseIdentity::RangePackIdentity {
                    season: None,
                    range_start: numbers[0],
                    range_end: numbers[numbers.len() - 1],
                };
                state.family = ParseFamily::EpisodeRangePack;
            }
            state.raw_evidence.push(id.evidence.to_string());
            state.reasons.push(reason(id.evidence, id.recogniser, None));
            // `S01-S03(E117)`: the seasons are named but the episode scope is
            // partial, so the pack scope stays unresolved.
            if matches!(state.identity, ReleaseIdentity::SeasonPackIdentity { .. })
                && (super::mixed_season_scope_requires_unresolved_hint(tokens, id.start)
                    || self.crossed_scopes.contains(&id.start))
            {
                state
                    .reasons
                    .push(reason("identity:unresolved_mixed_pack_scope", 0, None));
            }
            if id.context != 0 {
                state
                    .reasons
                    .push(reason("lattice:identity_context", id.context, None));
            }
            if INFERRED_IDENTITY_EVIDENCE.contains(&id.evidence) {
                state.reasons.push(reason(
                    INFERRED_IDENTITY_PENALTY_REASON,
                    -INFERRED_IDENTITY_PENALTY,
                    None,
                ));
            }
            let in_core = |index: usize| {
                id.core.is_empty()
                    || id
                        .core
                        .iter()
                        .any(|range| (range.start_token..range.end_token).contains(&index))
            };
            for index in id.start..id.end {
                if !in_core(index) {
                    metadata_tokens.push(index);
                    state.consumed_tokens.insert(index);
                    continue;
                }
                state.consumed_tokens.insert(index);
                state.identity_token_mask.insert(index);
            }
        } else {
            state.reasons.push(reason("lattice:no_identity", 0, None));
        }
        // metadata zone
        let mut i = reading.m_start;
        let mut y = reading.m_year;
        let mut g = reading.m_group;
        let bidx = |i: usize, y: usize, g: usize| (i * 2 + y) * 2 + g;
        let mut chosen_year: Option<usize> = None;
        let mut zone: Vec<(MChoice, usize)> = gap_choices;
        while i < n {
            let (choice, next, ny, ng) = solved.b_back[bidx(i, y, g)];
            zone.push((choice, i));
            i = next;
            y = ny;
            g = ng;
        }
        for (choice, i) in zone {
            match choice {
                MChoice::Unclaimed | MChoice::Text | MChoice::Meta => metadata_tokens.push(i),
                MChoice::Year => chosen_year = Some(i),
                MChoice::EpisodeTitle(k) => {
                    let hit = &self.episode_hits[k];
                    for index in hit.hit.token_range.start_token..hit.hit.token_range.end_token {
                        state.consumed_tokens.insert(index);
                    }
                    if hit.hit.token_range.len() > 1 {
                        state.accepted_alias_hits.push(hit.hit.clone());
                    }
                    state
                        .context_evidence
                        .push(hit.hit.evidence.code().to_string());
                    state
                        .reasons
                        .push(reason(hit.hit.evidence.code(), hit.score, None));
                }
                MChoice::Group(k) => {
                    let range = self.group_spans[k];
                    if state.release_group.is_none() {
                        state.release_group =
                            Some(render_token_range_preserving_separators(tokens, range));
                    }
                    for index in range.start_token..range.end_token {
                        state.consumed_tokens.insert(index);
                    }
                    state
                        .reasons
                        .push(reason("beam:release_group", self.group_score[k], None));
                }
            }
        }
        if let Some(index) = chosen_year {
            state.metadata.year = parse_year(tokens[index].normalized.as_str());
            state.metadata.year_span = Some(TokenRange::new(index, index + 1));
            record_metadata_token(&mut state, index);
            state.reasons.push(reason("metadata:year", 12, None));
        }
        // Fill metadata fields through the general per-unit reader. The year is
        // decided by the search, so other year-shaped tokens are guarded.
        metadata_tokens.sort_unstable();
        metadata_tokens.dedup();
        let year_guard = state.metadata.year.is_none();
        if year_guard {
            state.metadata.year = Some(0);
        }
        let mut position = 0;
        while position < metadata_tokens.len() {
            let index = metadata_tokens[position];
            let pair = metadata_tokens.get(position + 1) == Some(&(index + 1))
                && two_token_bracket_group(tokens, index);
            let unit = if pair {
                build_unit(
                    tokens,
                    self.annotations,
                    TokenRange::new(index, index + 2),
                    UnitKind::BracketGroup(BracketKind::Square),
                )
            } else {
                build_unit(
                    tokens,
                    self.annotations,
                    TokenRange::new(index, index + 1),
                    UnitKind::Token,
                )
            };
            consume_unit_metadata(&mut state, &unit, tokens, self.annotations);
            position += if pair { 2 } else { 1 };
        }
        if year_guard {
            state.metadata.year = None;
        }
        state
    }

    // ---------- exhaustive enumeration (soundness check) ----------
}

pub(crate) struct Solved {
    a_back: Vec<(usize, bool)>,
    t_back: Vec<(usize, usize, Option<usize>)>,
    b_back: Vec<(MChoice, usize, usize, usize)>,
    gap_back: Vec<(MChoice, usize, usize, usize)>,
    pub readings: Vec<Reading>,
    #[allow(dead_code)]
    n: usize,
}

fn two_token_bracket_group(tokens: &[Token], index: usize) -> bool {
    let Some(group) = tokens.get(index).and_then(|token| token.group_id) else {
        return false;
    };
    tokens.get(index + 1).and_then(|token| token.group_id) == Some(group)
        && tokens
            .iter()
            .filter(|token| token.group_id == Some(group))
            .count()
            == 2
}

/// `Final Season - 13`: the number after a spaced hyphen follows a season
/// word that carries no number of its own (no ordinal or number before it).
pub(crate) fn unnumbered_season_dash(tokens: &[Token], index: usize) -> bool {
    index < tokens.len()
        && tokens[index].separator_before == SeparatorKind::Hyphen
        && tokens[index].separator_before_has_space
        // `Season - 17 Episode - 02` states the season.
        && !tokens.get(index + 1).is_some_and(|next| matches!(next.normalized.as_str(), "EPISODE" | "EP" | "EPISODES"))
        // `Season - 2 [1-12]`: a separate episode number follows, so the
        // dash number is the season.
        && !tokens.get(index + 1).is_some_and(|next| {
            numeric(tokens, index + 1).is_some()
                && matches!(next.separator_before, SeparatorKind::OpenBracket | SeparatorKind::OpenParen
                    | SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore)
        })
        && index.checked_sub(1).is_some_and(|season| {
            tokens[season].normalized == "SEASON"
                && season.checked_sub(1).is_none_or(|before| {
                    let text = tokens[before].normalized.as_str();
                    !(text.starts_with(|c: char| c.is_ascii_digit())
                        || matches!(text, "FIRST" | "SECOND" | "THIRD" | "FOURTH" | "FIFTH" | "SIXTH" | "SEVENTH"
                            | "EIGHTH" | "NINTH" | "TENTH" | "II" | "III" | "IV" | "V" | "VI"))
                })
        })
}

/// A season word with its number written before it: a number (`2 сезон`),
/// an ordinal (`2nd Season`, `Second Season`), or a number and its ordinal
/// suffix split by the lexer (`2.ª Temporada`, `2.º`).
/// The token continues the field before it rather than opening a new
/// bracketed one (`S2 - 01 ~ 12`, not `[Title S2][01-24]`).
fn in_same_field(tokens: &[Token], index: usize) -> bool {
    matches!(
        tokens[index].separator_before,
        SeparatorKind::Hyphen
            | SeparatorKind::Space
            | SeparatorKind::Dot
            | SeparatorKind::Underscore
    )
}

/// The tokens right before `start` state a season with its number: a numbered
/// season word (`2nd Season`, `Season 2`) or a season marker (`S2`).
fn numbered_season_before(tokens: &[Token], start: usize) -> bool {
    let Some(previous) = start.checked_sub(1) else {
        return false;
    };
    let text = tokens[previous].normalized.as_str();
    (crate::convention::titles::season_word(text) && season_word_numbered(tokens, previous))
        || crate::parse::parse_season_token(text)
            .is_some_and(|_| text.starts_with('S') && !text.starts_with("SEASON"))
        || (numeric(tokens, previous).is_some()
            && previous.checked_sub(1).is_some_and(|word| {
                crate::convention::titles::season_word(tokens[word].normalized.as_str())
            }))
}

fn season_word_numbered(tokens: &[Token], season: usize) -> bool {
    let Some(before) = season.checked_sub(1) else {
        return false;
    };
    let text = tokens[before].normalized.as_str();
    numeric(tokens, before).is_some()
        || text.starts_with(|c: char| c.is_ascii_digit())
        || matches!(
            text,
            "FIRST"
                | "SECOND"
                | "THIRD"
                | "FOURTH"
                | "FIFTH"
                | "SIXTH"
                | "SEVENTH"
                | "EIGHTH"
                | "NINTH"
                | "TENTH"
        )
        || (matches!(
            text,
            "A" | "O" | "ª" | "º" | "E" | "EME" | "ÈME" | "ND" | "RD" | "TH" | "ST"
        ) && before
            .checked_sub(1)
            .is_some_and(|number| numeric(tokens, number).is_some()))
}

/// `2nd Season - 01 ~ 12`: the season word already carries its number (an
/// ordinal before it), so the number after the spaced hyphen is an episode,
/// never a second season number.
/// `2021-2023`: a span of years, not an episode range.
pub(crate) fn year_like_range(first: u32, last: u32) -> bool {
    (1900..=2100).contains(&first) && (1900..=2100).contains(&last)
}

pub(crate) fn numbered_season_word_dash(tokens: &[Token], index: usize) -> bool {
    index < tokens.len()
        && tokens[index].separator_before == SeparatorKind::Hyphen
        && tokens[index].separator_before_has_space
        && index.checked_sub(1).is_some_and(|season| {
            tokens[season].normalized == "SEASON"
                && season.checked_sub(1).is_some_and(|before| {
                    let text = tokens[before].normalized.as_str();
                    parse_ordinal_season_token(text)
                        .or_else(|| ordinal_season_word(text))
                        .or_else(|| bracketed_season_number(tokens, before))
                        .is_some()
                })
        })
}

/// `(2 season) - 01`: a bare number that opens a bracketed season phrase
/// numbers that season, the same as an ordinal does.
fn bracketed_season_number(tokens: &[Token], index: usize) -> Option<u32> {
    matches!(
        tokens[index].separator_before,
        SeparatorKind::OpenParen | SeparatorKind::OpenBracket
    )
    .then(|| numeric(tokens, index))
    .flatten()
    .filter(|season| (1..=50).contains(season))
}

/// `SECOND` -> 2: an English ordinal word that numbers a season.
pub(crate) fn ordinal_season_word(text: &str) -> Option<u32> {
    Some(match text {
        "FIRST" => 1,
        "SECOND" => 2,
        "THIRD" => 3,
        "FOURTH" => 4,
        "FIFTH" => 5,
        "SIXTH" => 6,
        "SEVENTH" => 7,
        "EIGHTH" => 8,
        "NINTH" => 9,
        "TENTH" => 10,
        _ => return None,
    })
}

/// The number of a season phrase: `2` in `Season 2` / `Saison 2`.
fn season_phrase_number(tokens: &[Token], index: usize) -> bool {
    index > 0
        && index < tokens.len()
        && matches!(
            tokens[index - 1].normalized.as_str(),
            "SEASON" | "SAISON" | "STAFFEL" | "TEMPORADA"
        )
        && (1..=2).contains(&tokens[index].normalized.len())
        && tokens[index].normalized.bytes().all(|b| b.is_ascii_digit())
        && matches!(
            tokens[index].separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
}

/// `3RD` or `THIRD` before `SEASON`: the season that phrase numbers.
pub(crate) fn ordinal_before_season(tokens: &[Token], index: usize) -> Option<u32> {
    let text = tokens.get(index)?.normalized.as_str();
    ordinal_season_word(text).or_else(|| crate::parse::parse_ordinal_season_token(text))
}

/// Convention path, part_range fix on: `H.265` / `x.264`, a codec number
/// after a dot, is never an episode number.
/// `Kettle 8-gou 2nd Season`: a number joined by a bare hyphen to the word
/// after it, with more of the name still to come, is part of that word. An
/// end word (`12-END`), a technical tag, a track marker or language word
/// (`910-subtitle`) or a closing group word is not.
fn hyphen_word_number(tokens: &[Token], index: usize) -> bool {
    let (Some(next), Some(_)) = (tokens.get(index + 1), tokens.get(index + 2)) else {
        return false;
    };
    let word = next.normalized.as_str();
    next.separator_before == SeparatorKind::Hyphen
        && !next.separator_before_has_space
        && tokens[index].separator_before != SeparatorKind::Hyphen
        && next.bracket_depth == tokens[index].bracket_depth
        && word.len() >= 2
        && word.bytes().all(|b| b.is_ascii_alphabetic())
        && !matches!(word, "END" | "FIN" | "FINAL" | "BIT" | "BITS")
        && !crate::lattice_attrs::words::is_technical_word(word)
        && crate::lattice_attrs::words::marker(word).is_none()
        && crate::lattice_attrs::words::language_word(word).is_none()
}

/// `Full Series + Movie 1`: the number of a film added to a pack with `+`
/// numbers the film, not an episode.
pub(crate) fn plus_film_number(tokens: &[Token], index: usize) -> bool {
    index >= 2
        && matches!(
            tokens[index - 1].normalized.as_str(),
            "MOVIE" | "MOVIES" | "FILM" | "FILMS"
        )
        && tokens[index - 2].normalized == "+"
}

fn codec_number(tokens: &[Token], index: usize) -> bool {
    tokens[index].separator_before == SeparatorKind::Dot
        && index
            .checked_sub(1)
            .is_some_and(|previous| matches!(tokens[previous].normalized.as_str(), "H" | "X"))
}

/// `Part 2 - 08` / `Part.2-07`: `index` is the part number and the next
/// token, after a hyphen, is an episode rather than the end of a parts range
/// (`Part 1-2`): the hyphen is spaced, or the episode is zero-padded or
/// larger than a part count runs.
pub(crate) fn part_number_then_episode(tokens: &[Token], index: usize) -> bool {
    follows_part_marker(tokens, index)
        && numeric(tokens, index).is_some()
        && tokens.get(index + 1).is_some_and(|next| {
            next.separator_before == SeparatorKind::Hyphen
                && (next.separator_before_has_space
                    || next.normalized.starts_with('0')
                    || numeric(tokens, index + 1).is_some_and(|n| n > 6))
        })
}

/// The cour a single episode written after `Part p - ` / `Nth Cour - `
/// counts from. Convention path only.
pub(crate) fn cour_part_of_episode(tokens: &[Token], episode_numbers: &[u32]) -> Option<u32> {
    if episode_numbers.len() != 1 {
        return None;
    }
    (0..tokens.len()).find_map(|index| {
        (numeric(tokens, index) == Some(episode_numbers[0]))
            .then(|| cour_part_before(tokens, index).map(|(part, _, _)| part))
            .flatten()
    })
}

/// `Part 2 - 08`, `Cour 2 - 08`, `2nd Cour - 21`: the cour or part (1..=9)
/// written right before the spaced dash in front of `index`, with the season
/// written right before that marker (`S2 Part 2 - 03`, `Season 2 Part 2 - 03`).
/// The number counts from the start of that cour.
fn cour_part_before(tokens: &[Token], index: usize) -> Option<(u32, Option<u32>, usize)> {
    if !(tokens.get(index)?.separator_before == SeparatorKind::Hyphen
        && tokens[index].separator_before_has_space
        && index >= 2)
    {
        return None;
    }
    let digit = |text: &str| {
        text.parse::<u32>()
            .ok()
            .filter(|p| (1..=9).contains(p) && !text.starts_with('0'))
    };
    let ordinal = |text: &str| -> Option<u32> {
        match text {
            "1ST" | "FIRST" => Some(1),
            "2ND" | "SECOND" => Some(2),
            "3RD" | "THIRD" => Some(3),
            _ => text.strip_suffix("TH").and_then(digit).filter(|p| *p >= 4),
        }
    };
    let (a, b) = (&tokens[index - 2], &tokens[index - 1]);
    let same =
        |x: &Token, y: &Token| x.group_id == y.group_id && x.bracket_depth == y.bracket_depth;
    let (part, marker_start) = if matches!(a.normalized.as_str(), "PART" | "COUR")
        && same(a, b)
        && let Some(part) = digit(b.normalized.as_str())
    {
        (part, index - 2)
    } else if b.normalized == "COUR"
        && same(a, b)
        && let Some(part) = ordinal(a.normalized.as_str())
    {
        (part, index - 2)
    } else {
        return None;
    };
    let season = (|| {
        let before = marker_start.checked_sub(1)?;
        let t = &tokens[before];
        if !same(t, a) {
            return None;
        }
        if let Some(n) = t
            .normalized
            .strip_prefix('S')
            .and_then(|n| n.parse::<u32>().ok())
        {
            return (1..=50).contains(&n).then_some((n, before));
        }
        let head_index = before.checked_sub(1)?;
        let head = &tokens[head_index];
        if !same(head, t) {
            return None;
        }
        if head.normalized == "SEASON" {
            return t
                .normalized
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=50).contains(n))
                .map(|n| (n, head_index));
        }
        if t.normalized == "SEASON" {
            return ordinal(head.normalized.as_str()).map(|n| (n, head_index));
        }
        None
    })();
    Some((
        part,
        season.map(|(n, _)| n),
        season.map_or(marker_start, |(_, at)| at),
    ))
}

/// The token before `index` is a part-like marker whose number `index` is
/// (`Part 2`, `Pt 2`, `Cour 2`). Such a number is never an episode on its own
/// (`Title Part 3 [Fin]`).
pub(crate) fn follows_part_marker(tokens: &[Token], index: usize) -> bool {
    index < tokens.len()
        && tokens[index].separator_before != SeparatorKind::Hyphen
        && index.checked_sub(1).is_some_and(|previous| {
            matches!(tokens[previous].normalized.as_str(), "PART" | "PT" | "COUR")
        })
}

/// With no catalog facet, an undashed bare number joined to a title
/// word by one space or underscore (`Title 07`, not `Title_-_07`) is a title word.
/// Not a title word: a number with a `#` (`#01`), zero-padded to three digits
/// (`001`), opening a range (`01-24END`, `01-12+OVA`), after a title that ends in
/// punctuation (`Title!! 17`), after an episode word (`Episode 5`), in another
/// bracket group, or after a spaced dash (`Title - Episode Name 01`).
/// Words that write a season (`2nd Season`, `Season 2`, `Saison 2`). Left
/// unclaimed they cost what an unclaimed season marker costs, so a reading
/// cannot skip a written season for free. Convention path only.
fn written_season_words(tokens: &[Token]) -> Vec<bool> {
    let mut out = vec![false; tokens.len()];
    let number = |norm: &str| {
        !norm.is_empty() && norm.len() <= 2 && norm.bytes().all(|b| b.is_ascii_digit())
    };
    let ordinal = |norm: &str| {
        let digits = norm.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        number(digits) && matches!(&norm[digits.len()..], "ST" | "ND" | "RD" | "TH")
    };
    for index in 0..tokens.len() {
        let norm = tokens[index].normalized.as_str();
        if !crate::convention::titles::season_word(norm) {
            continue;
        }
        if index > 0 && ordinal(tokens[index - 1].normalized.as_str()) {
            out[index - 1] = true;
            out[index] = true;
        }
        if tokens
            .get(index + 1)
            .is_some_and(|next| number(next.normalized.as_str()))
        {
            out[index] = true;
        }
        // `Seasons 1+2`: a season list written as one token.
        if tokens.get(index + 1).is_some_and(|next| {
            let parts: Vec<&str> = next.normalized.split(['+', '&']).collect();
            parts.len() >= 2 && parts.iter().all(|part| number(part))
        }) {
            out[index] = true;
            out[index + 1] = true;
        }
    }
    out
}

/// The start of a run of language or edition words that ends a title span
/// (`Title GERMAN | 2011`, `Title UNCUT German | 2010`,
/// `Title Extended Version German | DTS`, `Title German DL | 1080p`),
/// leaving at least one word before it.
pub(crate) fn metadata_tail_start(tokens: &[Token], start: usize, end: usize) -> Option<usize> {
    if end > tokens.len() || start >= end {
        return None;
    }
    let norms: Vec<&str> = tokens.iter().map(|t| t.normalized.as_str()).collect();
    // `Copper Desk (UK)`: a country code alone in its parenthesis qualifies the
    // title; it is not a language tag.
    let country = |index: usize| {
        matches!(norms[index], "UK" | "US" | "AU" | "NZ")
            && tokens[index].separator_before == SeparatorKind::OpenParen
            && tokens[index].separator_after == SeparatorKind::CloseParen
    };
    let metadata = |index: usize| {
        let norm = norms[index];
        if country(index) {
            return false;
        }
        matches!(norm, "DL" | "DOKU" | "DUBBED")
            || crate::lattice_attrs::words::language_word(norm).is_some()
            || crate::lattice_attrs::words::edition_at(&norms, index).is_some()
            || (index > start
                && matches!(norm, "EDITION" | "CUT" | "VERSION")
                && crate::lattice_attrs::words::edition_at(&norms, index - 1).is_some())
    };
    let mut cut = end;
    while cut > start + 1 && metadata(cut - 1) {
        cut -= 1;
    }
    (cut < end).then_some(cut)
}

/// The last token and season of the longest run of tokens before `limit`
/// that spells a catalog name of one later season (`Title Ember`), when
/// every run of that length agrees on the season.
fn written_season_alias(
    tokens: &[Token],
    context: &ContextIndex,
    limit: usize,
) -> Option<(usize, u32)> {
    let mut best: Option<(usize, usize, u32)> = None;
    let mut tied = false;
    for start in 0..limit {
        let mut key = String::new();
        for end in start..limit {
            key.push_str(&compact_name(tokens[end].normalized.as_str()));
            let Ok(found) = context
                .season_aliases
                .binary_search_by(|(name, _)| name.as_str().cmp(key.as_str()))
            else {
                continue;
            };
            let season = context.season_aliases[found].1;
            match best {
                Some((s, e, _)) if end - start < e - s => {}
                Some((s, e, other)) if end - start == e - s => tied |= other != season,
                _ => {
                    best = Some((start, end, season));
                    tied = false;
                }
            }
        }
    }
    best.filter(|_| !tied).map(|(_, end, season)| (end, season))
}

/// A word that marks a pack as complete (`Complete`, `Batch`, `合集`).
fn completeness_word(norm: &str) -> bool {
    matches!(
        norm,
        "COMPLETE" | "COMPLETA" | "COMPLETO" | "COMPLÈTE" | "KOMPLETT" | "INTEGRALE" | "BATCH"
    ) || ["合集", "全集"].iter().any(|word| norm.contains(word))
}

/// `全12話`, `全24话`, `全50集`: a stated count of every episode.
fn episode_count_word(norm: &str) -> bool {
    let Some(rest) = norm.strip_prefix('全') else {
        return false;
    };
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && matches!(rest[digits..].chars().next(), Some('話' | '话' | '集'))
}

/// Words that state a pack's scope or a season: written season words, a
/// season marker (`S2`, `S02`, `S02E05`) and the two ends of a written range
/// (`1-12`, `01 - 13`, `01 ~ 12`, lower end first). Numbering, never title.
/// Convention path only.
fn scope_words(tokens: &[Token]) -> Vec<bool> {
    let mut out = written_season_words(tokens);
    let number = |token: &Token| {
        let norm = token.normalized.as_str();
        (1..=4).contains(&norm.len()) && norm.bytes().all(|b| b.is_ascii_digit())
    };
    for index in 0..tokens.len() {
        let norm = tokens[index].normalized.as_str();
        if completeness_word(norm) && index > 0 {
            out[index] = true;
            // `Complete Series`, `Complete TV Series`.
            let series = |token: Option<&Token>| {
                token
                    .is_some_and(|t| matches!(t.normalized.as_str(), "SERIES" | "SERIE" | "SEASON"))
            };
            if series(tokens.get(index + 1)) {
                out[index + 1] = true;
            } else if tokens.get(index + 1).is_some_and(|t| t.normalized == "TV")
                && series(tokens.get(index + 2))
            {
                out[index + 1] = true;
                out[index + 2] = true;
            }
        }
        if norm.strip_prefix('S').is_some_and(|rest| {
            let digits = rest.split('E').next().unwrap_or("");
            (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
        }) && parse_standard_episode_token(norm).is_some_and(|(season, _)| season.is_some())
            || norm.strip_prefix('S').is_some_and(|digits| {
                (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
            })
        {
            out[index] = true;
        }
        let (Some(here), Some(next)) = (tokens.get(index), tokens.get(index + 1)) else {
            continue;
        };
        if number(here)
            && number(next)
            && (next.separator_before == SeparatorKind::Hyphen || range_tilde_between(here, next))
            && here.normalized.parse::<u32>().ok() < next.normalized.parse::<u32>().ok()
        {
            out[index] = true;
            out[index + 1] = true;
        }
        // Labels, never title text: a disc box set (`BD-BOX`), a disc before
        // its numbers (`BD 01 a 12`), and a special's kind (`- OVA (AT-X)`).
        let disc = matches!(norm, "BD" | "DVD" | "BLURAY");
        if index > 0 && disc && (next.normalized == "BOX" || number(next)) {
            out[index] = true;
            if next.normalized == "BOX" {
                out[index + 1] = true;
            }
        }
    }
    for index in 1..tokens.len() {
        let norm = tokens[index].normalized.as_str();
        if crate::parse::parse_special_kind(norm).is_some() {
            out[index] = true;
        }
        // `The Final Season`: the last season, named as a season.
        if norm == "FINAL"
            && tokens
                .get(index + 1)
                .is_some_and(|next| crate::convention::titles::season_word(&next.normalized))
        {
            out[index] = true;
            out[index + 1] = true;
            if tokens[index - 1].normalized == "THE" && index > 1 {
                out[index - 1] = true;
            }
        }
        // `Part 2` after a season or before a pack word is a cour, not title.
        if norm == "PART"
            && tokens.get(index + 1).is_some_and(|next| number(next))
            && (out[index - 1]
                || tokens
                    .get(index + 2)
                    .is_some_and(|after| completeness_word(after.normalized.as_str())))
        {
            out[index] = true;
            out[index + 1] = true;
        }
    }
    out
}

/// `Title.S01E04.Plain.Words.1977`: plain words and then a year follow the
/// token, so on a movie target it sits inside a film title dated by that year.
pub(super) fn film_title_year_follows(tokens: &[Token], index: usize) -> bool {
    let mut words = 0;
    for token in tokens.iter().skip(index + 1) {
        let norm = token.normalized.as_str();
        if norm.len() == 4 && norm.bytes().all(|b| b.is_ascii_digit()) {
            return words > 0 && (1900..=2099).contains(&norm.parse::<u32>().unwrap_or(0));
        }
        if norm.is_empty()
            || !norm.chars().all(char::is_alphabetic)
            || crate::lattice_attrs::words::is_technical_word(norm)
        {
            return false;
        }
        words += 1;
    }
    false
}

/// `Movie 2`: a plain number after a `Movie` word that is spaced from the
/// word before it (`Title - Movie 2`, `Title Movie 2`, not `Title-Movie 19`).
fn movie_number_at(tokens: &[Token], index: usize) -> bool {
    let token = &tokens[index];
    index >= 2
        && token.raw.bytes().all(|b| b.is_ascii_digit())
        && token.raw.len() <= 2
        && matches!(
            token.separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
        && tokens[index - 1].normalized == "MOVIE"
        && tokens[index - 1].group_id == token.group_id
        && (tokens[index - 1].separator_before_has_space
            || matches!(
                tokens[index - 1].separator_before,
                SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
            ))
}

/// Shared title rules for the last title words.
///
/// - `label_title`: an episode or special label word (`Episode`, `Ep`, `Eps`, `SP`) right before
///   the identity's number is the label, not a title word (`Title - Episode.01`,
///   `Title Ep 03`).
/// - `label_title`: a creditless opening or ending word (`NCOP`, `NCED+NCOP`)
///   names extras, not the title.
/// - `tag_field`: a word inside a later bracket or parenthesis that also holds
///   a resolution or codec (`(MX 1280x720 x264 AAC)`) is a tag of that field,
///   not a title word.
///
/// The first title word always stays.
fn trim_title_tail(tokens: &[Token], title: &mut Vec<usize>, id_start: Option<usize>) {
    let tag_word = |norm: &str| {
        crate::lattice_attrs::words::is_technical_word(norm)
            || norm.split_once('X').is_some_and(|(w, h)| {
                (3..=4).contains(&w.len())
                    && (3..=4).contains(&h.len())
                    && w.bytes().all(|b| b.is_ascii_digit())
                    && h.bytes().all(|b| b.is_ascii_digit())
            })
    };
    while title.len() > 1 {
        let last = title[title.len() - 1];
        let token = &tokens[last];
        let norm = token.normalized.as_str();
        let first_group = tokens[title[0]].group_id;
        let label_word =
            matches!(norm, "EPISODE" | "EP" | "EPS" | "SP") && id_start == Some(last + 1);
        let extras_word = norm
            .split('+')
            .all(|part| matches!(part, "NCOP" | "NCED" | "NCOPS" | "NCEDS"));
        let in_tag_field = token.bracket_depth > 0
            && token.group_id.is_some()
            && token.group_id != first_group
            && tokens.iter().any(|other| {
                other.group_id == token.group_id && tag_word(other.normalized.as_str())
            });
        // `Title Part 2 Batch`: a cour label at the end of the title, never
        // title text.
        let cour_batch = completeness_word(norm)
            && title.len() > 3
            && tokens[title[title.len() - 2]]
                .normalized
                .bytes()
                .all(|b| b.is_ascii_digit())
            && tokens[title[title.len() - 3]].normalized == "PART";
        if cour_batch {
            title.truncate(title.len() - 3);
        } else if label_word || extras_word || in_tag_field {
            title.pop();
        } else {
            break;
        }
    }
}

fn title_number_at(
    tokens: &[Token],
    context: &ContextIndex,
    index: usize,
    title_start: usize,
) -> bool {
    let token = &tokens[index];
    // A spaced dash ahead of the title (`[Group] - Title 167`) does not end it.
    let from = { (title_start + 1).min(index) };
    context.facet_hint == ContextFacetHint::Unknown
        && matches!(token.separator_before, SeparatorKind::Space | SeparatorKind::Underscore)
        && token.raw.bytes().all(|b| b.is_ascii_digit())
        && !(token.raw.len() >= 3 && token.raw.starts_with('0'))
        // `Title 04 WEB-DL 1080p`: a source or resolution word right after the
        // number, outside any bracket, makes it the numbering.
        && !(token.bracket_depth == 0
            && tokens.get(index + 1).is_some_and(|next| {
                next.bracket_depth == 0
                    && next.separator_before == SeparatorKind::Space
                    && (crate::lattice_attrs::words::is_technical_word(next.normalized.as_str())
                        // `Title 03SD`: the definition label written on the
                        // number (split apart before lexing).
                        || matches!(next.normalized.as_str(), "SD" | "HD"))
            }))
        && !tokens.get(index + 1).is_some_and(|next| {
            matches!(next.separator_before, SeparatorKind::Hyphen | SeparatorKind::Other)
                && !next.separator_before_has_space
        })
        // `Title 09 Sub espanol`: a subtitle word right after the number keeps
        // it the numbering the subtitle line follows.
        && !tokens.get(index + 1).is_some_and(|next| {
            next.bracket_depth == token.bracket_depth
                && matches!(next.normalized.as_str(), "SUB" | "SUBS" | "SUBBED" | "SUBTITLE" | "SUBTITLES")
        })
        // `Title 2 сезон 4 серия`: a number written before a season or episode
        // word is that numbering, not a bare number.
        && !tokens.get(index + 1).is_some_and(|next| {
            matches!(
                next.normalized.as_str(),
                "SEASON" | "SEASONS" | "СЕЗОН" | "СЕЗОНА" | "СЕЗОНИ" | "SAISON" | "TEMPORADA" | "STAGIONE" | "STAFFEL"
                    | "SEZON" | "SEZONA" | "СЕРИЯ" | "СЕРИИ" | "СЕРІЯ" | "СЕРІЇ" | "EPISODE" | "EPISODES"
            )
        })
        && !tokens[from..index].iter().any(|t| {
            t.bracket_depth == 0 && t.separator_before == SeparatorKind::Hyphen && t.separator_before_has_space
        })
        && index.checked_sub(1).is_some_and(|previous| {
            tokens[index].span.start == tokens[previous].span.end + 1
                && tokens[previous].raw.chars().last().is_some_and(char::is_alphanumeric)
                && tokens[previous].group_id == token.group_id
                && !matches!(tokens[previous].normalized.as_str(), "E" | "EP" | "EPS" | "EPISODE" | "EPISODES" | "EPISODIO")
                && is_title_like_token(&tokens[previous])
                && tokens[previous].bracket_depth == tokens[index].bracket_depth
                && !crate::lattice_attrs::words::is_technical_word(tokens[previous].normalized.as_str())
        })
}

fn phrase_windows(tokens: &[Token], phrase: &[String]) -> Vec<TokenRange> {
    if phrase.is_empty() || tokens.len() < phrase.len() {
        return Vec::new();
    }
    (0..=tokens.len() - phrase.len())
        .filter(|start| {
            phrase
                .iter()
                .enumerate()
                .all(|(offset, word)| tokens[start + offset].normalized == *word)
        })
        .map(|start| TokenRange::new(start, start + phrase.len()))
        .collect()
}

/// Season markers in `range` that carry a number (`S01`, the `2` of `Season 2`):
/// `Title Season 2` writes one season, `Title S01 und S02` writes two. A name
/// that writes the same season in each of its halves (`Title A S2 / Title B
/// S2`) writes one.
fn numbered_season_markers(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    range: std::ops::Range<usize>,
) -> usize {
    let numbered = range.filter(|&index| {
        annotations[index].primary_role == TokenRole::SeasonMarker
            && tokens[index].normalized.bytes().any(|b| b.is_ascii_digit())
    });
    let mut seasons: Vec<&str> = numbered
        .map(|index| {
            tokens[index]
                .normalized
                .trim_start_matches(|ch: char| !ch.is_ascii_digit())
                .trim_start_matches('0')
        })
        .collect();
    seasons.sort_unstable();
    seasons.dedup();
    seasons.len()
}

/// A context phrase that ends in `COMPLETE`
/// (`... COMPLETE Series`) or an id tag (`... {imdb-tt...}`) is a naive
/// extraction of the name, not the title: those words stay structure.
/// Where a trailing written season marker starts in `range` (`S2`, or
/// `Season 2`), when the range holds title text before it.
fn trailing_season_marker_start(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    range: TokenRange,
) -> Option<usize> {
    let end = range.end_token;
    if end < range.start_token + 2 || end > tokens.len() {
        return None;
    }
    let last = end - 1;
    let short_number = |text: &str| {
        !text.is_empty() && text.len() <= 2 && text.bytes().all(|b| b.is_ascii_digit())
    };
    if annotations[last].primary_role == TokenRole::SeasonMarker
        && tokens[last]
            .normalized
            .strip_prefix('S')
            .is_some_and(short_number)
    {
        return Some(last);
    }
    (end >= range.start_token + 3
        && tokens[last - 1].normalized == "SEASON"
        && short_number(tokens[last].normalized.as_str()))
    .then_some(last - 1)
}

fn context_hit_ends_in_markers(
    hit: &AliasHit,
    tokens: &[Token],
    annotations: &[TokenAnnotations],
) -> bool {
    let range = hit.token_range;
    if range.end_token == 0 || range.end_token <= range.start_token {
        return false;
    }
    // `Title S01 und S02`: a context name that writes two seasons has taken
    // in the release's season scope; it is not the title.
    if numbered_season_markers(tokens, annotations, range.start_token..range.end_token) >= 2 {
        return true;
    }
    let mut last = range.end_token - 1;
    if matches!(
        tokens[last].normalized.as_str(),
        "SERIES" | "COLLECTION" | "SEASONS"
    ) && last > range.start_token
    {
        last -= 1;
    }
    last > range.start_token
        && (annotations[last].primary_role == TokenRole::ExternalId
            || (annotations[last].primary_role == TokenRole::PackMarker
                && tokens[last].normalized == "COMPLETE"))
}

fn lattice_alias_hit_allowed(hit: &AliasHit, annotations: &[TokenAnnotations]) -> bool {
    let protected = hit.token_range.len() > 1
        || !(hit.token_range.start_token..hit.token_range.end_token)
            .any(|index| annotation_has_source_quality_or_codec_role(&annotations[index]));
    protected
        || !(hit.token_range.start_token..hit.token_range.end_token).any(|index| {
            matches!(
                annotations[index].primary_role,
                TokenRole::Quality
                    | TokenRole::VideoCodec
                    | TokenRole::AudioCodec
                    | TokenRole::AudioChannels
                    | TokenRole::ExternalId
                    | TokenRole::ChecksumOrHash
            )
        })
}

// ---------- identity span proposers ----------

/// Reason code carrying a convention branch's season hint (detail: the season).
pub(crate) const CONV_SEASON_HINT_REASON: &str = "conv:season_hint";

/// The name opens with a bracketed group or says ANIME.
fn id_cued(tokens: &[Token]) -> bool {
    tokens.first().is_some_and(|token| token.group_id.is_some())
        || tokens.iter().any(|token| token.normalized == "ANIME")
}

fn propose_identities(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    context: &ContextIndex,
    w: &[i32],
    gates: &[bool; 4],
    cued: bool,
) -> Vec<IdSpan> {
    let n = tokens.len();
    let families = lattice_seeded_families(context);
    let mut out: Vec<IdSpan> = Vec::new();
    let season_words = scope_words(tokens);
    // A context name that writes two seasons is no title hit (see
    // `context_hit_ends_in_markers`), so it does not cover the identity either.
    let title_phrases: Vec<TokenRange> = context
        .aliases
        .iter()
        .flat_map(|alias| phrase_windows(tokens, &alias.tokens))
        .filter(|range| {
            !(numbered_season_markers(tokens, annotations, range.start_token..range.end_token) >= 2)
        })
        .collect();
    let push = |out: &mut Vec<IdSpan>,
                start: usize,
                last: usize,
                family: ParseFamily,
                identity: ReleaseIdentity,
                evidence: &'static str,
                score: Fv| {
        let Some(prior) = family_prior(context, family) else {
            return;
        };
        if last < start || last >= n {
            return;
        }
        // A CRC32 alone in its bracket (`[E4E14031]`) numbers nothing.
        if (start..=last).any(|i| crc_token(tokens, i)) {
            return;
        }
        // A number measured in a unit (`10-bit`) is a property of the encode:
        // it numbers nothing, whatever the catalog holds.
        if (start..=last).any(|i| measured_quantity(tokens, i)) {
            return;
        }
        // `HDTS.264-GRP`, `H.264`: the codec's number split off after a source,
        // quality or other release tag numbers nothing.
        if (start..=last).any(|i| bare_codec_number(tokens, annotations, i)) {
            return;
        }
        // `Season 2 Vol. 6`, `Vol 1-8`: a disc volume's number counts discs,
        // never episodes, whatever the catalog holds.
        if volume_number(tokens, start) {
            return;
        }
        // `[DVD - 480]`, `[Blu-Ray - 1080]`: a resolution written after the
        // source inside its bracket describes the encode.
        if (start..=last).any(|i| source_resolution(tokens, annotations, i)) {
            return;
        }
        // `H264-20-40`: what is hyphened onto the codec at the end of the name
        // fills the group slot, not the numbering.
        if codec_tail_start(tokens, annotations) <= start {
            return;
        }
        // `(整理时间：2023.05.02)`: a date under a time label dates the upload
        // or the collection, never an episode.
        if family == ParseFamily::DailyEpisode && labelled_date(tokens, start) {
            return;
        }
        let expected = expected_role(family);
        let mut rec_fv = score;
        for index in start..=last {
            let mut role = expected;
            if family == ParseFamily::StandardEpisode && last > start {
                // A cour span (`Part 2 - 08`) ends on its episode; the marker
                // and its number before it scope that episode.
                let split = annotations[start].primary_role == TokenRole::SeasonMarker
                    || evidence == COUR_RELATIVE_EVIDENCE;
                let episode_token = if split { last } else { start };
                role = if index == episode_token {
                    TokenRole::EpisodeMarker
                } else {
                    TokenRole::SeasonMarker
                };
            }
            if let Some(debt) = role_debt(&annotations[index], role) {
                rec_fv.push(debt as u16);
            }
        }
        let f = fi(family);
        rec_fv.push(tf(T::Evid, ei(evidence)));
        rec_fv.push(tf(
            T::IdBr,
            f * 2 + usize::from(tokens[start].bracket_depth > 0),
        ));
        rec_fv.push(tf(T::IdSep, f * N_SEP + si(tokens[start].separator_before)));
        rec_fv.push(tf(T::IdLen, f * 3 + (last - start).min(2)));
        if cued {
            rec_fv.push(tf(T::IdCue, f));
        }
        if start > 0 && parse_year(tokens[start - 1].normalized.as_str()).is_some() {
            rec_fv.push(tf(T::IdYearBefore, f));
        }
        for (g, open) in gates.iter().enumerate() {
            if *open {
                rec_fv.push(tf(T::IdConv, f * N_GATE + g));
            }
        }
        if INFERRED_IDENTITY_EVIDENCE.contains(&evidence) {
            rec_fv.push(B::inferred_identity as u16);
        }
        // Former vetoes, now penalties: a channel-layout digit or split codec
        // number, and numbering read from inside an exact known-title phrase.
        if (start..=last).any(|index| {
            is_audio_channel_layout_digit(tokens, index)
                || is_split_codec_number(tokens, index)
                || (part_number(tokens, index)
                    && !bracketed_range(tokens, start, last)
                    && evidence != COUR_RELATIVE_EVIDENCE)
        }) || (matches!(
            family,
            ParseFamily::StandardEpisode | ParseFamily::EpisodeRangePack
        ) && parse_complete_standard_episode_range_at(tokens, start).is_some())
            || single_number_opening_range(tokens, last, &identity)
            || range_plus_extra(tokens, start, last)
            || range_endpoint_alone(tokens, start)
            || (family == ParseFamily::SeasonPack && scope_after_range(tokens, start))
            || (matches!(family, ParseFamily::EpisodeRangePack | ParseFamily::AnimeAbsolute)
                && start > 0
                && crate::convention::titles::season_word(tokens[start - 1].normalized.as_str())
                && !unnumbered_season_dash(tokens, start)
                // `2 сезон 4 серия`, `2nd Season - 01`, `2.ª Temporada - 01`:
                // the season word already has its number.
                && !season_word_numbered(tokens, start - 1))
            // `Title - OVA 2`: the number written straight after a special's
            // kind counts the specials, not the series' episodes.
            || (matches!(family, ParseFamily::EpisodeRangePack | ParseFamily::AnimeAbsolute)
                && start > 0
                && matches!(
                    tokens[start - 1].normalized.as_str(),
                    "OVA" | "OAD" | "ONA" | "SP" | "SPECIAL"
                )
                && tokens[start].separator_before != crate::lex::SeparatorKind::Hyphen
                // `OVA 01-04`: a run of numbers after the word numbers the
                // OVA series itself.
                && !matches!(&identity, ReleaseIdentity::AbsoluteIdentity { absolute_episode_numbers, .. }
                    if absolute_episode_numbers.len() >= 2))
            // `2nd Season - 01 ~ 12`, `Season 2 - 01 ~ 14`, `S2 - 01-12`: a range
            // written after a numbered season is that season's episodes; only a
            // single episode there may also be counted from the series start.
            || (family == ParseFamily::AnimeAbsolute
                && matches!(&identity, ReleaseIdentity::AbsoluteIdentity { absolute_episode_numbers, .. }
                    if absolute_episode_numbers.len() >= 2)
                && in_same_field(tokens, start)
                && numbered_season_before(tokens, start))
            // The closing number of that range is no episode on its own.
            || (family == ParseFamily::AnimeAbsolute
                && start > 0
                && tokens[start].separator_before == SeparatorKind::Hyphen
                && numeric(tokens, start - 1)
                    .zip(numeric(tokens, start))
                    .is_some_and(|(from, to)| from < to)
                && numbered_season_before(tokens, start - 1))
        {
            rec_fv.push(B::vetoed_reading as u16);
        }
        // A catalog alias that ends with the season the name writes
        // (`Title 4th Season`), or a title guessed from the name that runs
        // into its range (`Title 1 12` for `Title 1-12`), still leaves that
        // numbering to the identity: an overlap of scope words alone costs
        // nothing.
        if title_phrases.iter().any(|phrase| {
            phrase.start_token <= last
                && start < phrase.end_token
                && !(start.max(phrase.start_token)..(last + 1).min(phrase.end_token))
                    .all(|index| season_words[index])
        }) {
            rec_fv.push(B::identity_in_context_title as u16);
        }
        let ctx_fv = identity_context_term(&identity, context, family);
        let fv = prior + rec_fv.clone() + ctx_fv.clone();
        let total = fv.score(w);
        let recogniser = rec_fv.score(w);
        let context_term = ctx_fv.score(w);
        if let Some(existing) = out.iter_mut().find(|span| {
            span.start == start
                && span.end == last + 1
                && span.family == family
                && span.identity == identity
        }) {
            if total > existing.total {
                existing.total = total;
                existing.recogniser = recogniser;
                existing.evidence = evidence;
                existing.fv = fv;
                existing.rec_fv = rec_fv;
            }
            return;
        }
        out.push(IdSpan {
            start,
            end: last + 1,
            family,
            identity,
            evidence,
            total,
            recogniser,
            context: context_term,
            fv,
            rec_fv,
            core: Vec::new(),
        });
    };

    let mut cascade_ends: Vec<(usize, ParseFamily, usize)> = Vec::new();
    for index in 0..n {
        for &(family, _) in &families {
            // The general cascade's reading.
            if let Some((identity, last, bonus, evidence)) =
                parse_identity_at(family, tokens, index, context)
            {
                cascade_ends.push((index, family, last + 1));
                push(&mut out, index, last, family, identity, evidence, fx(bonus));
            }
            match family {
                ParseFamily::StandardEpisode => {
                    // Every standard-episode recogniser, not only the first match.
                    if let Some((season, episode_numbers, last)) =
                        parse_hyphenated_standard_episode_range_at(tokens, index, false)
                    {
                        let score = if episode_numbers.len() > 1 { 32 } else { 28 };
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season,
                                episode_numbers,
                            },
                            "family:standard_episode_range",
                            fx(score),
                        );
                    }
                    if let Some((season, episode_numbers)) =
                        parse_standard_episode_token(tokens[index].normalized.as_str())
                    {
                        let score = if episode_numbers.len() > 1 { 32 } else { 28 };
                        push(
                            &mut out,
                            index,
                            index,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season,
                                episode_numbers: episode_numbers.clone(),
                            },
                            "family:standard_episode",
                            fx(score),
                        );
                        // Repeated markers: S03E01.S03E02 / S03E01E02.S03E03
                        let mut all = episode_numbers;
                        let mut last = index;
                        while let Some((next_season, next_numbers)) = tokens
                            .get(last + 1)
                            .filter(|token| {
                                season.is_some()
                                    && token.group_id == tokens[index].group_id
                                    && matches!(
                                        token.separator_before,
                                        SeparatorKind::Dot
                                            | SeparatorKind::Space
                                            | SeparatorKind::Underscore
                                    )
                            })
                            .and_then(|token| {
                                parse_standard_episode_token(token.normalized.as_str())
                            })
                        {
                            if next_season != season {
                                break;
                            }
                            all.extend(next_numbers);
                            last += 1;
                        }
                        // S06.E1.E2 style: season marker then E tokens handled below.
                        if last > index {
                            all.sort_unstable();
                            all.dedup();
                            push(
                                &mut out,
                                index,
                                last,
                                family,
                                ReleaseIdentity::StandardEpisodeIdentity {
                                    season,
                                    episode_numbers: all,
                                },
                                "lattice:repeated_episode_markers",
                                bf(B::repeated_episode_markers),
                            );
                        }
                    }
                    if let Some(season) = parse_season_token(tokens[index].normalized.as_str()) {
                        // S06.E1.E2 : season token followed by one or more bare E tokens.
                        let mut episodes = Vec::new();
                        let mut last = index;
                        while let Some(token) = tokens.get(last + 1) {
                            if token.separator_before == SeparatorKind::Hyphen {
                                break;
                            }
                            let Some(rest) = token.normalized.strip_prefix('E') else {
                                break;
                            };
                            let Some(number) = parse_numeric_token(rest) else {
                                break;
                            };
                            episodes.push(number);
                            last += 1;
                        }
                        if episodes.len() > 1 {
                            push(
                                &mut out,
                                index,
                                last,
                                family,
                                ReleaseIdentity::StandardEpisodeIdentity {
                                    season: Some(season),
                                    episode_numbers: episodes,
                                },
                                "lattice:repeated_episode_markers",
                                bf(B::repeated_episode_markers),
                            );
                        }
                    }
                    if context.facet_hint == ContextFacetHint::Series
                        && let Some((episode_numbers, last)) =
                            spaced_episode_label_at(tokens, index)
                    {
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season: Some(1),
                                episode_numbers,
                            },
                            "family:standard_episode_label",
                            fx(28),
                        );
                    }
                    if let Some((season, episode_numbers, consumed)) =
                        parse_split_standard_episode_at(tokens, index)
                    {
                        let last = consumed.iter().max().copied().unwrap_or(index);
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season,
                                episode_numbers,
                            },
                            "family:standard_episode_split",
                            fx(30),
                        );
                    }
                    // `(Season 1-2)`: a season range that fills its bracket is
                    // several seasons, never one season's episode.
                    let bracketed_seasons =
                        matches!(tokens[index].normalized.as_str(), "SEASON" | "SEASONS")
                            && tokens[index].group_id.is_some()
                            && tokens.get(index + 2).is_some_and(|last| {
                                last.group_id == tokens[index].group_id
                                    && last.separator_before == SeparatorKind::Hyphen
                            })
                            && tokens
                                .get(index + 3)
                                .is_none_or(|after| after.group_id != tokens[index].group_id)
                            && numeric(tokens, index + 1)
                                .zip(numeric(tokens, index + 2))
                                .is_some_and(|(a, b)| a >= 1 && b > a && b - a < 30);
                    if bracketed_seasons
                        && let Some((a, b)) =
                            numeric(tokens, index + 1).zip(numeric(tokens, index + 2))
                    {
                        push(
                            &mut out,
                            index,
                            index + 2,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons: (a..=b).collect(),
                                is_partial: false,
                                season_part: None,
                                is_series_pack: true,
                            },
                            "lattice:bracketed_season_range",
                            fx(40),
                        );
                    }
                    // `Season 1-3`: an unspaced range after a bare season word,
                    // the end not zero-padded and no ordinal before the word,
                    // also reads as several seasons, scored against the
                    // season-and-episode reading.
                    if !bracketed_seasons
                        && matches!(tokens[index].normalized.as_str(), "SEASON" | "SEASONS")
                        && (index == 0 || {
                            let before = tokens[index - 1].normalized.as_str();
                            parse_ordinal_season_token(before)
                                .or_else(|| ordinal_season_word(before))
                                .is_none()
                        })
                        && tokens.get(index + 1).is_some_and(|start| {
                            start.separator_before != SeparatorKind::Hyphen
                                && !start.raw.starts_with('0')
                        })
                        && let Some(end) = tokens.get(index + 2)
                        && end.separator_before == SeparatorKind::Hyphen
                        && !end.separator_before_has_space
                        && !end.raw.starts_with('0')
                        && let Some((a, b)) = numeric(tokens, index + 1).zip(
                            // `Season 1-16+Movies`: extras glued on the end.
                            end.normalized
                                .split('+')
                                .next()
                                .and_then(crate::parse::parse_numeric_token_pub),
                        )
                        && a >= 1
                        && b > a
                        && b - a < 30
                        // `Seasons 1-2 and 4 Episodes of S3`: the range opens
                        // a mixed scope, read whole by the season pack reader.
                        && !((super::parse_mixed_season_scope_at(tokens, index).is_some()
                                || super::parse_numbered_mixed_season_scope_at(tokens, index).is_some()))
                    {
                        push(
                            &mut out,
                            index,
                            index + 2,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons: (a..=b).collect(),
                                is_partial: false,
                                season_part: None,
                                is_series_pack: true,
                            },
                            "lattice:season_word_range",
                            fx(55),
                        );
                    }
                    // `Complete Series 1-7`, `Series 8 Complete`: the British
                    // `Series` word written with a completeness word numbers
                    // seasons.
                    if tokens[index].normalized == "SERIES"
                        && let Some(a) = numeric(tokens, index + 1)
                        && tokens[index + 1].normalized.len() <= 2
                        && !tokens[index + 1].normalized.starts_with('0')
                        && a >= 1
                        // The number sits with the word (`(Complete Series)
                        // 01-12` and `Series(1-26)` are episode runs) and is
                        // not an episode count (`Series 6 episodes`).
                        && tokens[index + 1].group_id == tokens[index].group_id
                        && tokens[index + 1].bracket_depth == tokens[index].bracket_depth
                        && !tokens.get(index + 2).is_some_and(|t| matches!(t.normalized.as_str(), "EPISODES" | "EPISODE" | "EPS" | "EP"))
                    {
                        let complete_before =
                            index > 0 && tokens[index - 1].normalized == "COMPLETE";
                        let range_end = tokens.get(index + 2).filter(|end| {
                            end.separator_before == SeparatorKind::Hyphen
                                && !end.separator_before_has_space
                        });
                        let b = range_end
                            .and_then(|_| numeric(tokens, index + 2))
                            .filter(|b| *b > a && *b <= 15);
                        let last = if b.is_some() { index + 2 } else { index + 1 };
                        let complete_after = tokens
                            .get(last + 1)
                            .is_some_and(|t| t.normalized == "COMPLETE");
                        if complete_before || complete_after {
                            push(
                                &mut out,
                                if complete_before { index - 1 } else { index },
                                last,
                                ParseFamily::SeasonPack,
                                ReleaseIdentity::SeasonPackIdentity {
                                    seasons: (a..=b.unwrap_or(a)).collect(),
                                    is_partial: false,
                                    season_part: None,
                                    is_series_pack: b.is_some(),
                                },
                                "lattice:series_word_seasons",
                                fx(55),
                            );
                        }
                    }
                    // `S4 01-24`: a season marker followed by an unspaced range
                    // is that run of the season's episodes.
                    if let Some(season) = tokens[index]
                            .normalized
                            .strip_prefix('S')
                            .filter(|d| !d.is_empty() && d.len() <= 2 && d.bytes().all(|c| c.is_ascii_digit()))
                            .and_then(|d| d.parse::<u32>().ok())
                        && let Some(a) = numeric(tokens, index + 1)
                        && tokens[index + 1].separator_before != SeparatorKind::Hyphen
                        // Bracketed runs after a season stay with the
                        // bracket readings (packs and running counts).
                        && tokens[index].bracket_depth == 0
                        && tokens[index + 1].bracket_depth == 0
                        && let Some(end) = tokens.get(index + 2)
                        && end.separator_before == SeparatorKind::Hyphen
                        && !end.separator_before_has_space
                        && let Some(b) = numeric(tokens, index + 2)
                        && b > a
                        && b - a < 500
                        && !crate::parse::implausible_range(tokens, index + 1, a, b)
                    {
                        // `Show.Name.S3.01-02`: dot-joined in a scene name, the
                        // run lists that season's episodes (a multi-episode).
                        let dotted = tokens[index + 1].separator_before == SeparatorKind::Dot;
                        push(
                            &mut out,
                            index,
                            index + 2,
                            if dotted {
                                ParseFamily::StandardEpisode
                            } else {
                                ParseFamily::EpisodeRangePack
                            },
                            if dotted {
                                ReleaseIdentity::StandardEpisodeIdentity {
                                    season: Some(season),
                                    episode_numbers: (a..=b).collect(),
                                }
                            } else {
                                ReleaseIdentity::RangePackIdentity {
                                    season: Some(season),
                                    range_start: a,
                                    range_end: b,
                                }
                            },
                            "lattice:season_marker_then_range",
                            fx(50),
                        );
                    }
                    // `26~37 (S2 01~12)`: a running range restated in a
                    // bracket as a season's run of the same length is that
                    // season's run.
                    if index >= 2
                        && let Some(season) = season_marker_number(&tokens[index].normalized, false)
                        && tokens[index].bracket_depth > 0
                        && tokens[index].group_id.is_some()
                        && let Some(a) = numeric(tokens, index + 1)
                        && let Some(b) = numeric(tokens, index + 2)
                        && tokens[index + 2].separator_before == SeparatorKind::Hyphen
                        && (index + 1..=index + 2)
                            .all(|i| tokens[i].group_id == tokens[index].group_id)
                        && tokens
                            .get(index + 3)
                            .is_none_or(|t| t.group_id != tokens[index].group_id)
                        && index
                            .checked_sub(3)
                            .is_none_or(|i| tokens[i].group_id != tokens[index].group_id)
                        && let Some(x) = numeric(tokens, index - 2)
                        && let Some(y) = numeric(tokens, index - 1)
                        && tokens[index - 1].separator_before == SeparatorKind::Hyphen
                        && tokens[index - 1].bracket_depth + 1 == tokens[index].bracket_depth
                        && tokens[index - 2].bracket_depth == tokens[index - 1].bracket_depth
                        && b > a
                        && y > x
                        && y - x == b - a
                        && x > b
                    {
                        push(
                            &mut out,
                            index - 2,
                            index + 2,
                            ParseFamily::EpisodeRangePack,
                            ReleaseIdentity::RangePackIdentity {
                                season: Some(season),
                                range_start: a,
                                range_end: b,
                            },
                            "lattice:restated_season_run",
                            fx(60),
                        );
                    }
                    // `[1+2季合集]`: seasons joined by `+` before the season word
                    // (written as one word, or with the `1+` apart).
                    let glued_head = (index > 0
                        && tokens[index - 1].normalized.ends_with('+')
                        && tokens[index - 1].group_id.is_some()
                        && tokens[index - 1].group_id == tokens[index].group_id)
                        .then(|| tokens[index - 1].normalized.clone());
                    if let Some((tail, _)) = tokens[index].normalized.split_once('季')
                        && let head = format!("{}{}", glued_head.clone().unwrap_or_default(), tail)
                        && head.contains('+')
                        && let Some(seasons) = head
                            .split('+')
                            .map(|d| {
                                (!d.is_empty()
                                    && d.len() <= 2
                                    && d.bytes().all(|c| c.is_ascii_digit()))
                                .then(|| d.parse::<u32>().ok())
                                .flatten()
                                .filter(|n| *n >= 1)
                            })
                            .collect::<Option<Vec<u32>>>()
                        && seasons.windows(2).all(|w| w[0] < w[1])
                    {
                        push(
                            &mut out,
                            if glued_head.is_some() {
                                index - 1
                            } else {
                                index
                            },
                            index,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons,
                                is_partial: false,
                                season_part: None,
                                is_series_pack: true,
                            },
                            "lattice:season_count_range",
                            fx(55),
                        );
                    }
                    // `03HD`, `12SD`: an episode number with its quality glued on.
                    if index > 0
                        && let Some(number) = ["HD", "SD"]
                            .iter()
                            .find_map(|q| tokens[index].normalized.strip_suffix(q))
                            .filter(|d| {
                                !d.is_empty()
                                    && d.len() <= 3
                                    && d.bytes().all(|b| b.is_ascii_digit())
                            })
                            .and_then(|d| d.parse::<u32>().ok())
                    {
                        push(
                            &mut out,
                            index,
                            index,
                            ParseFamily::AnimeAbsolute,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers: vec![number],
                                version: None,
                                season_hint: None,
                            },
                            "lattice:number_with_quality",
                            fx(35),
                        );
                    }
                    // `EP01-25+SP`, `ep0-1-2-3`: an `EP` number opening a range or
                    // a chain of numbers.
                    if tokens[index]
                        .raw
                        .get(..2)
                        .is_some_and(|p| p.eq_ignore_ascii_case("EP"))
                        && let Some(first) = tokens[index]
                            .normalized
                            .strip_prefix("EP")
                            .or_else(|| tokens[index].normalized.strip_prefix('E'))
                            .filter(|d| {
                                !d.is_empty()
                                    && d.len() <= 3
                                    && d.bytes().all(|b| b.is_ascii_digit())
                            })
                            .and_then(|d| d.parse::<u32>().ok())
                    {
                        let mut numbers = vec![first];
                        let mut last = index;
                        let mut glued_end = false;
                        while let Some(next) = tokens.get(last + 1)
                            && next.separator_before == SeparatorKind::Hyphen
                            && !next.separator_before_has_space
                            && let Some(number) = next
                                .normalized
                                .split('+')
                                .next()
                                .and_then(crate::parse::parse_numeric_token_pub)
                            && number > *numbers.last().unwrap()
                        {
                            numbers.push(number);
                            last += 1;
                            if next.normalized.contains('+') {
                                glued_end = true;
                                break;
                            }
                        }
                        let numbers =
                            if numbers.len() == 2 && (glued_end || numbers[1] - numbers[0] > 1) {
                                (numbers[0]..=numbers[1]).collect()
                            } else {
                                numbers
                            };
                        // On a series target an `EP` run numbers the episodes
                        // of the one season the name implies, not absolute slots.
                        let series = context.facet_hint == ContextFacetHint::Series;
                        if last > index && numbers.len() < 500 {
                            push(
                                &mut out,
                                index,
                                last,
                                if series {
                                    ParseFamily::StandardEpisode
                                } else {
                                    ParseFamily::AnimeAbsolute
                                },
                                if series {
                                    ReleaseIdentity::StandardEpisodeIdentity {
                                        season: Some(1),
                                        episode_numbers: numbers,
                                    }
                                } else {
                                    ReleaseIdentity::AbsoluteIdentity {
                                        absolute_episode_numbers: numbers,
                                        version: None,
                                        season_hint: None,
                                    }
                                },
                                "lattice:ep_marker_run",
                                fx(60),
                            );
                        }
                    }
                    // `S03E07-E08-E09`: a run of `E` markers chained onto one
                    // season-and-episode token lists every episode.
                    if let Some((season, first)) = season_episode_token(&tokens[index].normalized) {
                        let mut episodes = vec![first];
                        let mut last = index;
                        while let Some(next) = tokens.get(last + 1)
                            && next.separator_before == SeparatorKind::Hyphen
                            && !next.separator_before_has_space
                            && let Some(episode) = next
                                .normalized
                                .strip_prefix('E')
                                .filter(|d| {
                                    !d.is_empty()
                                        && d.len() <= 3
                                        && d.bytes().all(|b| b.is_ascii_digit())
                                })
                                .and_then(|d| d.parse::<u32>().ok())
                            && episode > *episodes.last().unwrap()
                        {
                            episodes.push(episode);
                            last += 1;
                        }
                        if episodes.len() >= 3 {
                            push(
                                &mut out,
                                index,
                                last,
                                ParseFamily::StandardEpisode,
                                ReleaseIdentity::StandardEpisodeIdentity {
                                    season: Some(season),
                                    episode_numbers: episodes,
                                },
                                "lattice:chained_episode_markers",
                                fx(55),
                            );
                        }
                    }
                    // `第1~2季`, `1-2季`: a number before a `N季` season count is
                    // the first of a run of seasons.
                    if index > 0
                        && let Some(b) = tokens[index]
                            .normalized
                            .strip_suffix('季')
                            .filter(|d| {
                                !d.is_empty()
                                    && d.len() <= 2
                                    && d.bytes().all(|c| c.is_ascii_digit())
                            })
                            .and_then(|d| d.parse::<u32>().ok())
                        && matches!(tokens[index].separator_before, SeparatorKind::Hyphen)
                        && let Some(a) = {
                            let before = tokens[index - 1].normalized.as_str();
                            let digits = before.strip_prefix('第').unwrap_or(before);
                            (!digits.is_empty()
                                && digits.len() <= 2
                                && digits.bytes().all(|c| c.is_ascii_digit()))
                            .then(|| digits.parse::<u32>().ok())
                            .flatten()
                        }
                        && a < b
                        && b - a < 30
                    {
                        push(
                            &mut out,
                            index - 1,
                            index,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons: (a..=b).collect(),
                                is_partial: false,
                                season_part: None,
                                is_series_pack: true,
                            },
                            "lattice:season_count_range",
                            fx(55),
                        );
                    }
                    // `S01-08+Specials`, `S1-S7+Movie`: a season range whose end
                    // carries extras glued on is that run of seasons.
                    if let Some(a) = season_marker_number(&tokens[index].normalized, false)
                        && let Some(end) = tokens.get(index + 1)
                        && end.separator_before == SeparatorKind::Hyphen
                        && !end.separator_before_has_space
                        && end.normalized.contains('+')
                        && let Some(b) = end
                            .normalized
                            .split('+')
                            .next()
                            .and_then(|part| season_marker_number(part, true))
                        && a < b
                        && b - a < 30
                        // `S01-S02+S999`: a joined season no reading can hold
                        // leaves the run unresolved.
                        && !end.normalized.split('+').skip(1).any(|part| {
                            part.strip_prefix('S').is_some_and(|digits| {
                                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                            }) && season_marker_number(part, false).is_none()
                        })
                    {
                        push(
                            &mut out,
                            index,
                            index + 1,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons: (a..=b).collect(),
                                is_partial: false,
                                season_part: None,
                                is_series_pack: true,
                            },
                            "lattice:season_range_with_extras",
                            fx(55),
                        );
                    }
                    // `S01 + S02`, `S1&S2`, `S01+02`: season markers joined by
                    // `+` or `&` read as one multi-season pack, so the later
                    // seasons are not left over.
                    if let Some((seasons, last)) = season_marker_list(tokens, index) {
                        // `S01+S02+OVAs`, `Seasons 01+04`: a list of seasons is
                        // a multi-season (series) pack, as a season range is.
                        let extras = seasons.len() >= 2;
                        push(
                            &mut out,
                            index,
                            last,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons,
                                is_partial: false,
                                season_part: None,
                                is_series_pack: extras,
                            },
                            "lattice:season_marker_list",
                            fx(55),
                        );
                    }
                    if let Some((seasons, last)) = season_marker_chain(tokens, index) {
                        push(
                            &mut out,
                            index,
                            last,
                            ParseFamily::SeasonPack,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons,
                                is_partial: false,
                                season_part: None,
                                is_series_pack: false,
                            },
                            "lattice:season_marker_chain",
                            fx(60),
                        );
                    }
                    if let Some((season, episode_numbers, consumed)) =
                        parse_season_keyword_episode_at(tokens, index).filter(|_| {
                            !bracketed_seasons
                                && !(tokens[index].normalized == "SEASON"
                                    && (unnumbered_season_dash(tokens, index + 1)
                                        || numbered_season_word_dash(tokens, index + 1)))
                        })
                    {
                        let last = consumed.iter().max().copied().unwrap_or(index);
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season,
                                episode_numbers,
                            },
                            "family:standard_episode_season_dash",
                            fx(40),
                        );
                    }
                    // `Second Season - 16` / `~Second Season~ - 01 ~ 12`: the
                    // ordinal word numbers the season and the dash number is
                    // the episode (`2nd Season - 16` is read by the ordinal
                    // branch of parse_season_keyword_episode_at).
                    if tokens[index].normalized == "SEASON"
                        && numbered_season_word_dash(tokens, index + 1)
                        && let Some(season) =
                            ordinal_season_word(tokens[index - 1].normalized.as_str())
                                .or_else(|| bracketed_season_number(tokens, index - 1))
                        && let Some(episode) = numeric(tokens, index + 1)
                        && !decimal_tail(tokens, index + 2)
                    {
                        let range_end = split_episode_range_end(tokens, index + 2, episode);
                        let last = if range_end.is_some() {
                            index + 2
                        } else {
                            index + 1
                        };
                        push(
                            &mut out,
                            index - 1,
                            last,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season: Some(season),
                                episode_numbers: (episode..=range_end.unwrap_or(episode)).collect(),
                            },
                            "family:standard_episode_season_dash",
                            fx(40),
                        );
                    }
                    // `3rd Season [01-12]` / `2nd Season 1-12`: an ordinal season
                    // phrase followed at once by a range from the first episode
                    // is that season's episodes.
                    if tokens[index].normalized == "SEASON"
                        && let Some(season) = index
                            .checked_sub(1)
                            .and_then(|previous| ordinal_before_season(tokens, previous))
                        && let Some(first) = numeric(tokens, index + 1)
                        && first <= 1
                        && let Some(last) = split_episode_range_end(tokens, index + 2, first)
                        && !decimal_tail(tokens, index + 3)
                    {
                        push(
                            &mut out,
                            index - 1,
                            index + 2,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season: Some(season),
                                episode_numbers: (first..=last).collect(),
                            },
                            "lattice:ordinal_season_range",
                            fx(40),
                        );
                    }
                    // `Second Season Part 2 - 02`: the same with the part (cour)
                    // of the season between the phrase and the dash episode.
                    if tokens[index].normalized == "SEASON"
                        && index > 0
                        && part_number_then_episode(tokens, index + 2)
                        && let Some(season) =
                            ordinal_season_word(tokens[index - 1].normalized.as_str())
                        && let Some(episode) = numeric(tokens, index + 3)
                        && !decimal_tail(tokens, index + 4)
                    {
                        push(
                            &mut out,
                            index - 1,
                            index + 3,
                            family,
                            ReleaseIdentity::StandardEpisodeIdentity {
                                season: Some(season),
                                episode_numbers: vec![episode],
                            },
                            "family:standard_episode_season_dash",
                            fx(40),
                        );
                    }
                    // Concatenated season+episode: 103 -> S01E03, 1012 -> S10E12.
                    // General rule: a number after a spaced hyphen (`Title - 512`)
                    // sits in the episode-number slot and is read whole, never
                    // split into season and episode.
                    let token = &tokens[index];
                    if !(token.separator_before == SeparatorKind::Hyphen && token.separator_before_has_space)
                        && token.normalized.len() >= 3
                        && token.normalized.len() <= 4
                        && token.normalized.bytes().all(|b| b.is_ascii_digit())
                        && parse_year(token.normalized.as_str()).is_none()
                        && !matches!(token.normalized.as_str(), "480" | "576" | "720" | "1080" | "2160")
                    && !codec_number(tokens, index)
                    // A four-digit number is an episode or a count, never SxxEyy.
                    && !(token.normalized.len() == 4)
                    // Russian tracker names never fuse season and episode:
                    // `Name Night 251` is the event's number, not S2E51.
                    && !(crate::convention::active_branch() == Some(crate::convention::Branch::RussianTracker))
                    {
                        let split = token.normalized.len() - 2;
                        let season: u32 = token.normalized[..split].parse().unwrap_or(0);
                        let episode: u32 = token.normalized[split..].parse().unwrap_or(0);
                        if season > 0 && episode > 0 {
                            push(
                                &mut out,
                                index,
                                index,
                                family,
                                ReleaseIdentity::StandardEpisodeIdentity {
                                    season: Some(season),
                                    episode_numbers: vec![episode],
                                },
                                "lattice:concat_season_episode",
                                bf(B::concat_season_episode)
                                    + if context.facet_hint == ContextFacetHint::Anime {
                                        bf(B::concat_anime_facet)
                                    } else {
                                        Fv::default()
                                    },
                            );
                        }
                    }
                }
                ParseFamily::AnimeAbsolute => {
                    if context.facet_hint == ContextFacetHint::Anime
                        && let Some((absolute_episode_numbers, last)) =
                            spaced_episode_label_at(tokens, index)
                    {
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers,
                                version: None,
                                season_hint: None,
                            },
                            "family:anime_absolute_label",
                            fx(30),
                        );
                    }
                    // General rule: with no catalog facet, an episode label
                    // (`EP12`, `EP 12`, `Episode 12`; two or more digits) and no
                    // season anywhere before it numbers the episode within the
                    // whole show, so it is an absolute number, not a movie
                    // title word and not season 1.
                    // Unknown target: the label still ends the
                    // title, but the reading carries no episode (see
                    // `reading_to_state`).
                    if context.facet_hint == ContextFacetHint::Unknown
                        && let Some((absolute_episode_numbers, last)) =
                            unseasoned_episode_label_at(tokens, index)
                    {
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers,
                                version: None,
                                season_hint: None,
                            },
                            "lattice:unseasoned_episode_label",
                            fx(30),
                        );
                    }
                    // Under an anime catalog facet an episode label with no
                    // season before it (`EP05`, `E069`) is absolute.
                    if context.facet_hint == ContextFacetHint::Anime
                        && let Some((absolute_episode_numbers, last)) =
                            unseasoned_episode_label_range_at(tokens, index)
                                .or_else(|| unseasoned_episode_label_at(tokens, index))
                                .or_else(|| unseasoned_e_label_at(tokens, index))
                    {
                        // A labelled range outweighs the season-1 range reading
                        // the same tokens get when no season is written.
                        let weight = if absolute_episode_numbers.len() > 1 {
                            55
                        } else {
                            40
                        };
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers,
                                version: None,
                                season_hint: None,
                            },
                            "lattice:unseasoned_episode_label",
                            fx(weight),
                        );
                    }
                    if let Some((numbers, version)) =
                        parse_anime_absolute_at(tokens, index, context)
                        && !follows_part_marker(tokens, index)
                        && !plus_film_number(tokens, index)
                        && !(index > 0
                            && tokens[index].separator_before == SeparatorKind::Hyphen
                            && crate::parse::written_season_episode_marker(
                                &tokens[index - 1].normalized,
                            ))
                    {
                        push(
                            &mut out,
                            index,
                            index,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers: numbers,
                                version,
                                season_hint: None,
                            },
                            "family:anime_absolute",
                            fx(30),
                        );
                    }
                    // Bare absolute number, every numeric token, scored by cue.
                    // A single digit after a spaced `EP` label is
                    // not an episode off an anime target. The spelled-out
                    // word (`Episode 1`) is not that shape and keeps it.
                    let label_digit = context.facet_hint != ContextFacetHint::Anime
                        && tokens[index].raw.len() < 2
                        && index
                            .checked_sub(1)
                            .is_some_and(|previous| tokens[previous].normalized == "EP");
                    if !label_digit
                        && let Some(number) = numeric(tokens, index)
                        && number > 0
                        && number <= 2000
                        && parse_year(tokens[index].normalized.as_str()).is_none()
                        && !decimal_tail(tokens, index)
                        && !in_numeric_date(tokens, index)
                        && !index.checked_sub(1).is_some_and(|previous| {
                            matches!(
                                tokens[previous].normalized.as_str(),
                                "SEASON" | "SEASONS" | "SAISON" | "STAFFEL" | "PART" | "PT"
                                    | "VOL" | "VOLUME" | "COUR" | "BOOK" | "DISC" | "DISK"
                                    | "CD" | "DVD"
                            ) && !unnumbered_season_dash(tokens, index)
                        })
                        // `10-bit` is a bit depth, `H.265` a codec, and
                        // `(сезон 1; частина 1)` / `(2 сезон)` a season and a
                        // part number (`сезон 4 серия` keeps its episode).
                        && !codec_number(tokens, index)
                        && !hyphen_word_number(tokens, index)
                        && !plus_film_number(tokens, index)
                        && !((tokens.get(index + 1).is_some_and(|next| {
                                (next.normalized == "BIT" && next.separator_before == SeparatorKind::Hyphen)
                                    || next.normalized == "СЕЗОН"
                                    // `10 bits`: a bit depth, spaced as well.
                                    || (matches!(next.normalized.as_str(), "BIT" | "BITS"))
                            }) || (index.checked_sub(1).is_some_and(|previous| {
                                matches!(tokens[previous].normalized.as_str(), "СЕЗОН" | "ЧАСТИНА" | "ЧАСТЬ")
                            }) && !tokens.get(index + 1).is_some_and(|next| {
                                matches!(next.normalized.as_str(), "СЕРИЯ" | "СЕРІЯ" | "СЕРИИ" | "СЕРІЇ" | "ВЫПУСК" | "ЭПИЗОД" | "ЕПІЗОД")
                            }))))
                    {
                        let after_hyphen = tokens[index].separator_before == SeparatorKind::Hyphen
                            && tokens[index].separator_before_has_space;
                        let cued = cued
                            || context.facet_hint == ContextFacetHint::Anime
                            || contains_sorted(&context.absolute_numbers, &number);
                        let score = if after_hyphen { bf(B::bare_absolute_after_hyphen) } else { bf(B::bare_absolute) }
                            + if cued { Fv::default() } else { bf(B::bare_absolute_uncued) };
                        // `x265 5.1`: the head of a channel layout after a technical tag.
                        let channel_head = matches!(tokens[index].normalized.as_str(), "1" | "2" | "5" | "6" | "7")
                            && tokens.get(index + 1).is_some_and(|next| {
                                next.separator_before == SeparatorKind::Dot
                                    && matches!(next.normalized.as_str(), "0" | "1" | "2")
                            })
                            && tokens[..index].iter().any(|t| {
                                crate::lattice_attrs::words::is_technical_word(t.normalized.as_str())
                            });
                        // `01 a 12`: the closing number of a worded range is read with it.
                        let worded_range_end = index >= 2
                            && matches!(tokens[index - 1].normalized.as_str(), "A" | "TO" | "AL" | "AU" | "BIS")
                            && numeric(tokens, index - 2).is_some_and(|first| first < number);
                        // `(3 Seasons)`: a count of seasons, not an episode.
                        let season_count = tokens.get(index + 1).is_some_and(|next| {
                                next.normalized == "SEASONS" || next.normalized.starts_with("SEASONS+")
                            });
                        // `Title Season 3 - 01`: the number after a written
                        // season and a dash counts within that season.
                        let after_written_season = index >= 2
                            && tokens[index].separator_before == SeparatorKind::Hyphen
                            && tokens[index - 2].normalized == "SEASON"
                            && tokens[index - 2].bracket_depth == tokens[index].bracket_depth
                            && numeric(tokens, index - 1).is_some();
                        if !channel_head && !worded_range_end && !season_count && !after_written_season {
                            push(&mut out, index, index, family,
                                ReleaseIdentity::AbsoluteIdentity { absolute_episode_numbers: vec![number], version: None, season_hint: None },
                                "lattice:bare_absolute", score);
                        }
                    }
                    // Bare absolute range a-b.
                    if let (Some(first), Some(second)) =
                        (numeric(tokens, index), numeric(tokens, index + 1))
                        && tokens[index + 1].separator_before == SeparatorKind::Hyphen
                        && !tokens[index + 1].separator_before_has_space
                        && second > first
                        && second - first < 500
                        && !crate::parse::implausible_range(tokens, index, first, second)
                        && !in_numeric_date(tokens, index)
                        && !part_number_then_episode(tokens, index)
                    {
                        push(
                            &mut out,
                            index,
                            index + 1,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers: (first..=second).collect(),
                                version: None,
                                season_hint: None,
                            },
                            "lattice:bare_absolute_range",
                            bf(B::bare_absolute_range),
                        );
                    }
                    // `01-24END`, `01-12Fin`, `01-24END+OVA`, `01-06+Extras`: the
                    // closing number carries the end-of-series word or extras.
                    if let Some(first) = numeric(tokens, index)
                        && let Some(next) = tokens.get(index + 1)
                        && next.separator_before == SeparatorKind::Hyphen
                        && !next.separator_before_has_space
                        && let Some(core) = next.normalized.split('+').next()
                        && let Some(digits) = core
                            .strip_suffix("END")
                            .or_else(|| core.strip_suffix("FIN"))
                            .or_else(|| cjk_end_word_digits(core))
                            .or_else(|| next.normalized.contains('+').then_some(core))
                        && !digits.is_empty()
                        && digits.bytes().all(|b| b.is_ascii_digit())
                        && let Ok(second) = digits.parse::<u32>()
                        && second > first
                        && second - first < 500
                        && !crate::parse::implausible_range(tokens, index, first, second)
                    {
                        // The closing word or the joined extras say the run is
                        // whole; the opening number alone leaves that word
                        // stranded, so the range reads ahead of it.
                        let glued_close =
                            digits.len() < core.len() + usize::from(next.normalized.contains('+'));
                        let (family, identity) = cjk_closed_range(tokens, core, first, second)
                            .unwrap_or((
                                family,
                                ReleaseIdentity::AbsoluteIdentity {
                                    absolute_episode_numbers: (first..=second).collect(),
                                    version: None,
                                    season_hint: None,
                                },
                            ));
                        push(
                            &mut out,
                            index,
                            index + 1,
                            family,
                            identity,
                            "lattice:bare_absolute_range",
                            bf(B::bare_absolute_range)
                                + if glued_close { fx(6) } else { Fv::default() },
                        );
                    }
                    // `[1-12+2OVA+PV]`, `[01-24END]`: the same range filling its
                    // bracket is the bracket's whole statement.
                    if let Some(group) = tokens[index].group_id
                        && let Some(first) = numeric(tokens, index)
                        && let Some(next) = tokens.get(index + 1)
                        && next.group_id == Some(group)
                        && next.separator_before == SeparatorKind::Hyphen
                        && !next.separator_before_has_space
                        && (next.normalized.contains('+')
                            || next.normalized.ends_with("END")
                            || next.normalized.ends_with("FIN")
                            || (cjk_end_word_digits(&next.normalized).is_some()))
                        && let Some(core) = next.normalized.split('+').next()
                        && let Some(digits) = core
                            .strip_suffix("END")
                            .or_else(|| core.strip_suffix("FIN"))
                            .or_else(|| cjk_end_word_digits(core))
                            .or(Some(core))
                        && !digits.is_empty()
                        && digits.len() <= 4
                        && digits.bytes().all(|b| b.is_ascii_digit())
                        && let Ok(second) = digits.parse::<u32>()
                        && second > first
                        && second - first < 500
                        && tokens[..index].iter().all(|t| {
                            t.group_id != Some(group)
                                || !t.normalized.chars().any(char::is_alphanumeric)
                        })
                        && tokens[index + 2..].iter().all(|t| {
                            t.group_id != Some(group)
                                || !t.normalized.chars().any(char::is_alphanumeric)
                        })
                        && !crate::parse::implausible_range(tokens, index, first, second)
                    {
                        let (family, identity) = cjk_closed_range(tokens, core, first, second)
                            .unwrap_or((
                                family,
                                ReleaseIdentity::AbsoluteIdentity {
                                    absolute_episode_numbers: (first..=second).collect(),
                                    version: None,
                                    season_hint: None,
                                },
                            ));
                        push(
                            &mut out,
                            index,
                            index + 1,
                            family,
                            identity,
                            "lattice:bracketed_absolute_range",
                            fx(50),
                        );
                    }
                    // `01 a 12`, `1 to 12`, `1 bis 12`: a range written with a word.
                    if let (Some(first), Some(second)) =
                        (numeric(tokens, index), numeric(tokens, index + 2))
                        && tokens.get(index + 1).is_some_and(|word| {
                            matches!(word.normalized.as_str(), "A" | "TO" | "AL" | "AU" | "BIS")
                        })
                        && second > first
                        && second - first < 500
                        && !crate::parse::implausible_range(tokens, index, first, second)
                    {
                        push(
                            &mut out,
                            index,
                            index + 2,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers: (first..=second).collect(),
                                version: None,
                                season_hint: None,
                            },
                            "lattice:bare_absolute_range",
                            bf(B::bare_absolute_range),
                        );
                    }
                    // `Lanternman Season 2 - 01 ~ 06` where the catalog title is
                    // `Lanternman Season 2`: the season marker belongs to the
                    // title, and the spaced range after it is the episodes
                    // (the general protected-title-boundary reading).
                    if range_directly_follows_season_marker(tokens, index)
                        && let Some(marker) = index
                            .checked_sub(2)
                            .filter(|previous| tokens[*previous].normalized == "SEASON")
                            .or_else(|| index.checked_sub(1))
                        && title_phrases
                            .iter()
                            .any(|phrase| phrase.start_token <= marker && phrase.end_token >= index)
                        && let Some(range) = parse_range_pack_at(tokens, index)
                        && let Some(last) = range.consumed.iter().max().copied()
                    {
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::AbsoluteIdentity {
                                absolute_episode_numbers: (range.range_start..=range.range_end)
                                    .collect(),
                                version: None,
                                season_hint: None,
                            },
                            "family:range_pack_protected_title_boundary",
                            fx(30),
                        );
                    }
                }
                ParseFamily::DailyEpisode => {
                    let token = &tokens[index];
                    // YYMMDD fused short date.
                    if token.normalized.len() == 6
                        && token.raw == token.normalized
                        && token.normalized.bytes().all(|b| b.is_ascii_digit())
                    {
                        let yy: i32 = token.normalized[..2].parse().unwrap_or(0);
                        let mm: u32 = token.normalized[2..4].parse().unwrap_or(0);
                        let dd: u32 = token.normalized[4..6].parse().unwrap_or(0);
                        let year = if yy >= 70 { 1900 + yy } else { 2000 + yy };
                        if let Some(air_date) = NaiveDate::from_ymd_opt(year, mm, dd) {
                            push(
                                &mut out,
                                index,
                                index,
                                family,
                                ReleaseIdentity::DailyIdentity {
                                    air_date,
                                    part: None,
                                },
                                "lattice:fused_short_date",
                                bf(B::fused_short_date),
                            );
                        }
                    }
                    // Alternate order for a three-part numeric date (MM.DD.YYYY).
                    if let (Some(first), Some(second), Some(third)) = (
                        numeric(tokens, index),
                        numeric(tokens, index + 1),
                        tokens
                            .get(index + 2)
                            .and_then(|t| parse_year(t.normalized.as_str())),
                    ) && tokens[index + 1].separator_before == tokens[index + 2].separator_before
                        && matches!(
                            tokens[index + 1].separator_before,
                            SeparatorKind::Dot | SeparatorKind::Hyphen
                        )
                        && let Some(air_date) = NaiveDate::from_ymd_opt(third, first, second)
                    {
                        push(
                            &mut out,
                            index,
                            index + 2,
                            family,
                            ReleaseIdentity::DailyIdentity {
                                air_date,
                                part: None,
                            },
                            "lattice:alternate_date_order",
                            bf(B::alternate_date_order),
                        );
                    }
                }
                ParseFamily::Special => {
                    // `OVA2`, `OAD 03` glued: the special's own count.
                    if let Some((kind, digits)) = [
                        ("OVA", ParsedSpecialKind::Ova),
                        ("OAD", ParsedSpecialKind::Oad),
                    ]
                    .into_iter()
                    .find_map(|(word, kind)| {
                        tokens[index]
                            .normalized
                            .strip_prefix(word)
                            .map(|d| (kind, d))
                    }) && !digits.is_empty()
                        && digits.len() <= 2
                        && digits.bytes().all(|b| b.is_ascii_digit())
                        && let Ok(number) = digits.parse::<u32>()
                    {
                        push(
                            &mut out,
                            index,
                            index,
                            family,
                            ReleaseIdentity::SpecialIdentity {
                                special_kind: kind,
                                season_hint: None,
                                episode_hint: Some(number),
                            },
                            "lattice:glued_special_count",
                            fx(45),
                        );
                    }
                    // Decimal special: `- 12.5`.
                    if let (Some(number), Some(_)) =
                        (numeric(tokens, index), numeric(tokens, index + 1))
                        && decimal_tail(tokens, index + 1)
                        && tokens[index].separator_before == SeparatorKind::Hyphen
                        && tokens[index].separator_before_has_space
                        && !is_audio_channel_layout_digit(tokens, index)
                    {
                        push(
                            &mut out,
                            index,
                            index + 1,
                            family,
                            ReleaseIdentity::SpecialIdentity {
                                special_kind: ParsedSpecialKind::Special,
                                season_hint: None,
                                episode_hint: Some(number),
                            },
                            "lattice:decimal_special",
                            bf(B::decimal_special),
                        );
                    }
                }
                // Convention path: a list of written seasons (`S1 & S2`,
                // `S1 + S2 + S3`, `S01, S02`) is one pack of those seasons.
                ParseFamily::SeasonPack => {
                    if let Some((seasons, last)) = season_list_at(tokens, index) {
                        push(
                            &mut out,
                            index,
                            last,
                            family,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons,
                                is_partial: false,
                                season_part: None,
                                is_series_pack: false,
                            },
                            "family:season_pack",
                            fx(22),
                        );
                    }
                    // A span written with words, commas or spaced joins.
                    else if let Some((seasons, first, last)) =
                        written_season_span_at(tokens, index)
                    {
                        push(
                            &mut out,
                            first,
                            last,
                            family,
                            ReleaseIdentity::SeasonPackIdentity {
                                seasons,
                                is_partial: false,
                                season_part: None,
                                is_series_pack: false,
                            },
                            WRITTEN_SEASON_SPAN,
                            fx(30),
                        );
                    }
                }
                _ => {}
            }
        }
    }
    // The cascade reads the longest form at a start (a range before its first
    // member); an extra recogniser's strictly shorter reading of the same
    // family at the same start is the member, not an alternative.
    out.retain(|span| {
        !cascade_ends.iter().any(|(start, family, end)| {
            *start == span.start && *family == span.family && span.end < *end
        })
    });
    // A written season span owns its tokens: no shorter reading inside it
    // (`Season 1,2 &3` is not season 12 and absolute 3).
    {
        let written: Vec<(usize, usize, Vec<u32>)> = out
            .iter()
            .filter(|span| span.evidence == WRITTEN_SEASON_SPAN)
            .filter_map(|span| match &span.identity {
                ReleaseIdentity::SeasonPackIdentity { seasons, .. } => {
                    Some((span.start, span.end, seasons.clone()))
                }
                _ => None,
            })
            .collect();
        // A season reading that overlaps the span and names only some of its
        // seasons (`Complete Series (Season 01 - 04` read as season 1) is part
        // of it; one that names every season of it stays.
        let part_of = |span: &IdSpan, start: usize, end: usize, listed: &[u32]| {
            let covers = matches!(&span.identity, ReleaseIdentity::SeasonPackIdentity { seasons, .. }
                if listed.iter().all(|s| seasons.contains(s)));
            !covers
                && ((start <= span.start && span.end <= end)
                    || (span.start < end
                        && start < span.end
                        && matches!(&span.identity, ReleaseIdentity::SeasonPackIdentity { seasons, .. }
                            if !seasons.is_empty() && seasons.iter().all(|s| listed.contains(s)))))
        };
        out.retain(|span| {
            span.evidence == WRITTEN_SEASON_SPAN
                || !written
                    .iter()
                    .any(|(start, end, listed)| part_of(span, *start, *end, listed))
        });
    }
    // Convention path: a whole-series pack (`Complete Series`) that also
    // writes a season list (`(S1 & S2)`) is the pack of those seasons.
    {
        let listed = out.iter().find_map(|span| match &span.identity {
            ReleaseIdentity::SeasonPackIdentity {
                seasons,
                is_series_pack: false,
                ..
            } if seasons.len() >= 2 && span.evidence == "family:season_pack" => {
                Some(seasons.clone())
            }
            _ => None,
        });
        if let Some(list) = listed {
            for span in &mut out {
                if let ReleaseIdentity::SeasonPackIdentity {
                    seasons,
                    is_series_pack: true,
                    ..
                } = &mut span.identity
                    && seasons.is_empty()
                {
                    *seasons = list.clone();
                }
            }
        }
    }
    // A number inside a three-part numeric date belongs to the air date.
    out.retain(|span| {
        span.family == ParseFamily::DailyEpisode
            || !(span.start..=span.end).any(|i| in_numeric_date(tokens, i))
    });
    // Branch numbering (Russian tracker, CJK fansub): its layout owns the
    // claimed ranges, so no other recogniser reads numbering inside them.
    if let Some(numbering) =
        crate::convention::numbering(tokens, context.facet_hint != ContextFacetHint::Unknown)
    {
        // `第2期 - 03` under the catalog title `X 第2期`: the season marker is
        // title text, so the branch numbering does not own the number after it.
        // Only a CJK marker, and only when it is the name's one season marker:
        // a Latin `S2`, or a second marker (`X 第二季 / Alias S2 [05]`), writes
        // the season, which stays.
        let title_owned: Vec<(usize, usize)> = if crate::convention::active_branch() == Some(crate::convention::Branch::CjkFansub)
            && numbering.season_marks == 1
            // A whole-season count (`第三季[全14集]`) is that season's pack.
            && !numbering
                .proposals
                .iter()
                .any(|p| matches!(p.identity, ReleaseIdentity::SeasonPackIdentity { .. }))
        {
            numbering
                .claimed
                .iter()
                .copied()
                .filter(|claim| !numbering.latin_seasons.contains(claim))
                .filter(|(first, _)| {
                    context.aliases.iter().any(|alias| {
                        phrase_windows(tokens, &alias.tokens).iter().any(|range| {
                            range.start_token < *first && *first + 1 == range.end_token
                        })
                    })
                })
                // The catalog numbers that season and episode (`铜壶党 第二季 - 02`
                // with the alias `铜壶党 第二季` and a season 2 episode 2): the
                // marker still writes the season.
                .filter(|(first, last)| {
                    !numbering.proposals.iter().any(|p| {
                        p.start <= *last
                            && *first <= p.last
                            && matches!(&p.identity, ReleaseIdentity::StandardEpisodeIdentity {
                                season: Some(season),
                                episode_numbers,
                            } if episode_numbers.iter().any(|number| context.episodes.iter().any(|episode| {
                                episode.season == Some(*season) && episode.episode == Some(*number)
                            })))
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        // A proposal that reads the title's marker is dropped with every claim
        // inside it, so the shared readers see the number after the title.
        let dropped: Vec<(usize, usize)> = numbering
            .proposals
            .iter()
            .filter(|p| {
                title_owned
                    .iter()
                    .any(|(first, last)| p.start <= *last && *first <= p.last)
            })
            .map(|p| (p.start, p.last))
            .collect();
        let released = |(first, last): (usize, usize)| {
            title_owned.contains(&(first, last))
                || dropped
                    .iter()
                    .any(|(start, end)| *start <= first && last <= *end)
        };
        // A season run (`1-2季`) covers the season count the convention
        // claims and reads more of the name.
        out.retain(|span| {
            span.evidence == "lattice:season_count_range"
                || !numbering
                    .claimed
                    .iter()
                    .filter(|claimed| !released(**claimed))
                    .any(|(first, last)| span.start <= *last && *first < span.end)
        });
        // `[01-08 из 08]` with no season written, on a title of one season, is
        // that season: a series facet with no catalog, or a catalog whose
        // numbered episodes all sit in season 1.
        let catalog_seasons: Vec<u32> = {
            let mut seasons: Vec<u32> = context
                .episodes
                .iter()
                .filter_map(|episode| episode.season)
                .filter(|season| *season > 0)
                .collect();
            seasons.sort_unstable();
            seasons.dedup();
            seasons
        };
        let one_season_title = if catalog_seasons.is_empty() {
            context.facet_hint == ContextFacetHint::Series
        } else {
            catalog_seasons == [1]
                && matches!(
                    context.facet_hint,
                    ContextFacetHint::Series | ContextFacetHint::Anime
                )
        };
        for mut p in numbering.proposals {
            if dropped.contains(&(p.start, p.last)) {
                continue;
            }
            if one_season_title
                && p.evidence == "conv:ru_bracket"
                && (p.start..=p.last.min(tokens.len().saturating_sub(1)))
                    .any(|i| matches!(tokens[i].normalized.as_str(), "ИЗ" | "ІЗ" | "OF"))
                && let ReleaseIdentity::AbsoluteIdentity {
                    absolute_episode_numbers,
                    ..
                } = &p.identity
            {
                p.identity = ReleaseIdentity::StandardEpisodeIdentity {
                    season: Some(1),
                    episode_numbers: absolute_episode_numbers.clone(),
                };
                p.family = ParseFamily::StandardEpisode;
            }
            push(
                &mut out,
                p.start,
                p.last,
                p.family,
                p.identity,
                p.evidence,
                fx(p.bonus),
            );
        }
    }
    // `Title Complete`, `Title (Batch)`, `BD-BOX`, `全集`, `Serie Completa`,
    // `Intégrale`, `Full Series`, `全12話`: a pack word, on a title whose
    // catalog holds one season, is that season whole, unless some numbering
    // in the name is one the catalog knows. Numbering the catalog does not
    // know (a group tag's digits) does not outweigh the word; a season the
    // name writes (`S03 (Batch)`) always does.
    // A written whole-series pack (`Complete Series`) stays the series pack.
    let series_pack = out.iter().any(|span| {
        matches!(
            span.identity,
            ReleaseIdentity::SeasonPackIdentity {
                is_series_pack: true,
                ..
            }
        )
    });
    if !series_pack
        && (out.is_empty() || (!context.written_season && out.iter().all(|span| span.context < 0)))
    {
        let mut seasons: Vec<u32> = context
            .episodes
            .iter()
            .filter_map(|episode| episode.season)
            .filter(|s| *s > 0)
            .collect();
        seasons.sort_unstable();
        seasons.dedup();
        let pack_word = (0..n).find(|&i| {
            let word = tokens[i].normalized.as_str();
            completeness_word(word)
                || word == "INTÉGRALE"
                || word == "BDBOX"
                || (word == "BOX" && i > 0 && tokens[i - 1].normalized == "BD")
                || (word == "SERIES"
                    && i > 0
                    && matches!(tokens[i - 1].normalized.as_str(), "FULL" | "MINI"))
                || word == "MINISERIES"
                || episode_count_word(word)
        });
        if let ([season], Some(at)) = (seasons.as_slice(), pack_word) {
            push(
                &mut out,
                at,
                at,
                ParseFamily::SeasonPack,
                ReleaseIdentity::SeasonPackIdentity {
                    seasons: vec![*season],
                    is_partial: false,
                    season_part: None,
                    is_series_pack: false,
                },
                "lattice:pack_word_one_season",
                fx(40),
            );
        }
    }
    // `Title Ember [合集]`, `Title Part 6 - Ember Tide (Part 3) [Batch]`: a
    // pack word on a name that writes the catalog name of one later season,
    // with no other numbering, is that season's pack; `Part N` right after
    // the name is that part of it.
    if !context.written_season
        && !context.season_aliases.is_empty()
        && out.iter().all(|span| {
            span.context < 0
                && !matches!(
                    span.identity,
                    ReleaseIdentity::SeasonPackIdentity {
                        is_series_pack: true,
                        ..
                    }
                )
        })
        && let Some(at) = (0..n).find(|&i| completeness_word(tokens[i].normalized.as_str()))
        // `Title 2nd GIG Complete Series` is the whole series.
        && !tokens
            .get(at + 1)
            .is_some_and(|next| matches!(next.normalized.as_str(), "SERIES" | "SERIE"))
        && let Some((last, season)) = written_season_alias(tokens, context, at)
    {
        let part = (tokens.get(last + 1).is_some_and(|t| t.normalized == "PART"))
            .then(|| numeric(tokens, last + 2))
            .flatten()
            .filter(|part| (1..=9).contains(part));
        let (start, end) = if part.is_some() {
            (last + 1, last + 2)
        } else {
            (at, at)
        };
        push(
            &mut out,
            start,
            end,
            ParseFamily::SeasonPack,
            ReleaseIdentity::SeasonPackIdentity {
                seasons: vec![season],
                is_partial: part.is_some(),
                season_part: part,
                is_series_pack: false,
            },
            "lattice:season_alias_pack",
            fx(40),
        );
    }
    // On a title whose catalog holds one season, a reading that names no
    // season is that season: a whole-series pack is its season pack, and a
    // range on a series is that season's range. Bare dashed numbers stay
    // absolute; a bracketed run of them is the season's episodes.
    if !context.written_season {
        let mut seasons: Vec<u32> = context
            .episodes
            .iter()
            .filter_map(|episode| episode.season)
            .filter(|s| *s > 0)
            .collect();
        seasons.sort_unstable();
        seasons.dedup();
        if let [season] = seasons.as_slice() {
            let season = *season;
            let in_season = |number: u32| {
                context.episodes.iter().any(|episode| {
                    episode.season == Some(season) && episode.episode == Some(number)
                })
            };
            for span in &mut out {
                match &span.identity {
                    ReleaseIdentity::SeasonPackIdentity {
                        seasons,
                        is_series_pack: true,
                        is_partial: false,
                        ..
                    } if seasons.is_empty() => {
                        // Still a whole-series pack: the series-pack thresholds
                        // keep applying to it.
                        span.identity = ReleaseIdentity::SeasonPackIdentity {
                            seasons: vec![season],
                            is_partial: false,
                            season_part: None,
                            is_series_pack: true,
                        };
                    }
                    // `Title [01-52]`: a bracketed run of numbers on a series
                    // is that season's episodes; `Title - 01-26` stays absolute.
                    ReleaseIdentity::AbsoluteIdentity {
                        absolute_episode_numbers,
                        ..
                    } if context.facet_hint == ContextFacetHint::Series
                        && absolute_episode_numbers.len() >= 2
                        && tokens[span.start].bracket_depth > 0
                        && absolute_episode_numbers.iter().all(|n| in_season(*n)) =>
                    {
                        span.identity = ReleaseIdentity::StandardEpisodeIdentity {
                            season: Some(season),
                            episode_numbers: absolute_episode_numbers.clone(),
                        };
                        span.family = ParseFamily::StandardEpisode;
                    }
                    ReleaseIdentity::RangePackIdentity {
                        season: None,
                        range_start,
                        range_end,
                    } if context.facet_hint == ContextFacetHint::Series
                        && range_start <= range_end
                        && (*range_start..=*range_end).all(in_season) =>
                    {
                        span.identity = ReleaseIdentity::RangePackIdentity {
                            season: Some(season),
                            range_start: *range_start,
                            range_end: *range_end,
                        };
                    }
                    _ => {}
                }
            }
        }
    }
    // `Title OVA - 01~06`: a special word followed by a run of numbers, on a
    // title written with that word, is the title's last word and the run its
    // episodes.
    {
        let runs: Vec<usize> = out
            .iter()
            .filter(|span| match &span.identity {
                ReleaseIdentity::AbsoluteIdentity {
                    absolute_episode_numbers,
                    ..
                } => absolute_episode_numbers.len() >= 2,
                ReleaseIdentity::RangePackIdentity {
                    range_start,
                    range_end,
                    ..
                } => range_end > range_start,
                _ => false,
            })
            .map(|span| span.start)
            .collect();
        // Only when the title being sought itself ends in that word
        // (`Title OVA` is its own title); otherwise the word marks specials.
        out.retain(|span| {
            !(matches!(
                span.identity,
                ReleaseIdentity::SpecialIdentity {
                    episode_hint: None,
                    ..
                }
            ) && span.end == span.start + 1
                && runs.contains(&span.end)
                && title_phrases
                    .iter()
                    .any(|phrase| phrase.start_token < span.start && phrase.end_token == span.end))
        });
    }
    // `Show.S01+S02.S02E05`: an explicit episode of one of the listed seasons
    // written outside the list is the release; the season list is its scope.
    {
        let episodes: Vec<(usize, u32)> = (0..tokens.len())
            .filter_map(|index| {
                let (season, numbers) = parse_standard_episode_token(&tokens[index].normalized)?;
                (!numbers.is_empty()).then_some((index, season?))
            })
            .collect();
        out.retain(|span| {
            let ReleaseIdentity::SeasonPackIdentity { seasons, .. } = &span.identity else {
                return true;
            };
            seasons.len() < 2
                || !episodes.iter().any(|(index, season)| {
                    (*index < span.start || *index >= span.end) && seasons.contains(season)
                })
        });
    }
    // `S01+SP, S02, S03`: a joined list of season markers is read whole;
    // its tail alone is never the list.
    {
        let lists: Vec<(usize, usize, Vec<u32>)> = out
            .iter()
            .filter(|span| span.evidence == "lattice:season_marker_list")
            .filter_map(|span| match &span.identity {
                ReleaseIdentity::SeasonPackIdentity { seasons, .. } => {
                    Some((span.start, span.end, seasons.clone()))
                }
                _ => None,
            })
            .collect();
        out.retain(|span| {
            let ReleaseIdentity::SeasonPackIdentity { seasons, .. } = &span.identity else {
                return true;
            };
            !lists.iter().any(|(start, end, whole)| {
                *start < span.start
                    && *end == span.end
                    && whole.len() > seasons.len()
                    && seasons.iter().all(|s| whole.contains(s))
            })
        });
    }
    // `[Group] Special Police Title`: a bare special word that opens the
    // name and runs straight into title words is the title's first word.

    out.retain(|span| {
        !(matches!(
            span.identity,
            ReleaseIdentity::SpecialIdentity {
                episode_hint: None,
                ..
            }
        ) && span.end == span.start + 1
            && tokens[..span.start]
                .iter()
                .all(|token| token.bracket_depth > 0)
            && tokens[span.start].bracket_depth == 0
            && tokens.get(span.end).is_some_and(|next| {
                next.bracket_depth == 0
                    && next.separator_before != SeparatorKind::Hyphen
                    && annotations[span.end].primary_role == TokenRole::TitleWord
            }))
    });
    // `Part 2 - 08`, `2nd Cour - 21`: an episode counted from the start of
    // that cour, not an absolute number. The season is the one
    // written before the marker, if any; otherwise it is the catalog's.
    {
        for index in 0..n {
            if let Some(number) = numeric(tokens, index)
                && tokens[index].normalized.len() <= 3
                && let Some((_, season, start)) = cour_part_before(tokens, index)
            {
                push(
                    &mut out,
                    start,
                    index,
                    ParseFamily::StandardEpisode,
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers: vec![number],
                    },
                    COUR_RELATIVE_EVIDENCE,
                    fx(60),
                );
            }
        }
        // The same number read as absolute (`S2 Part 2 - 03` as absolute 3 in
        // season 2) is ruled out.
        let cour_ends: Vec<usize> = out
            .iter()
            .filter(|span| span.evidence == COUR_RELATIVE_EVIDENCE)
            .map(|span| span.end)
            .collect();
        if !cour_ends.is_empty() {
            out.retain(|span| {
                !(matches!(span.identity, ReleaseIdentity::AbsoluteIdentity { .. })
                    && cour_ends.contains(&span.end))
            });
        }
    }
    // `(Season 1-2)`: the bracket-filling season range is the only reading
    // of those tokens.
    let season_ranges: Vec<(usize, usize)> = out
        .iter()
        .filter(|span| span.evidence == "lattice:bracketed_season_range")
        .map(|span| (span.start, span.end))
        .collect();
    if !season_ranges.is_empty() {
        out.retain(|span| {
            span.evidence == "lattice:bracketed_season_range"
                || !season_ranges.contains(&(span.start, span.end))
        });
    }
    // `Title Season 2 S02E20`: a season word written before an episode of
    // that same season names the episode's season; the name is the episode,
    // not the season's pack.

    season_word_names_episode(tokens, &mut out);
    // `[BDMV][GDBB-1301]`: a product code alone in its bracket is a
    // catalogue number, never an absolute episode.

    out.retain(|span| {
        !(span.end == span.start + 1
            && matches!(span.identity, ReleaseIdentity::AbsoluteIdentity { .. })
            && catalogue_number_at(tokens, span.start))
    });
    // `Name 0080 / Known Title 0080: Subtitle`: a bare number the known
    // title itself carries, written in the name's other title, is that
    // title's number, not an episode.
    if !title_phrases.is_empty() {
        let phrase_numbers: Vec<&str> = title_phrases
            .iter()
            .flat_map(|range| range.start_token..range.end_token)
            .filter_map(|index| tokens.get(index))
            .map(|token| token.normalized.as_str())
            .filter(|text| text.bytes().all(|b| b.is_ascii_digit()))
            .collect();
        out.retain(|span| {
            !(span.end == span.start + 1
                && matches!(span.identity, ReleaseIdentity::AbsoluteIdentity { .. })
                && span.evidence == "lattice:bare_absolute"
                && phrase_numbers.contains(&tokens[span.start].normalized.as_str())
                && !title_phrases
                    .iter()
                    .any(|range| (range.start_token..range.end_token).contains(&span.start)))
        });
    }
    out
}

fn catalogue_number_at(tokens: &[Token], index: usize) -> bool {
    let Some(number) = tokens.get(index) else {
        return false;
    };
    let Some(code) = index.checked_sub(1).and_then(|i| tokens.get(i)) else {
        return false;
    };
    let alone = |other: Option<&Token>| other.is_none_or(|o| o.group_id != number.group_id);
    number.bracket_depth > 0
        && number.group_id.is_some()
        && code.group_id == number.group_id
        && (3..=6).contains(&number.normalized.len())
        && number.normalized.bytes().all(|b| b.is_ascii_digit())
        && (2..=5).contains(&code.raw.len())
        && code.raw.bytes().all(|b| b.is_ascii_uppercase())
        && number.separator_before == SeparatorKind::Hyphen
        && !number.separator_before_has_space
        && alone(tokens.get(index + 1))
        && alone(index.checked_sub(2).and_then(|i| tokens.get(i)))
}

fn season_word_names_episode(tokens: &[Token], out: &mut Vec<IdSpan>) {
    let single_season = |span: &IdSpan| match &span.identity {
        ReleaseIdentity::SeasonPackIdentity {
            seasons,
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        } if seasons.len() == 1 => Some(seasons[0]),
        _ => None,
    };
    // An episode marker (`S02E20`, `Cap.201`) names the episode; a bare season
    // mark with a loose number after it (`Season 1 S01 - 2021`) stays the
    // season pack it writes twice.
    let written_marker = |span: &IdSpan| {
        let word = tokens[span.start].normalized.as_bytes();
        let season_only =
            word.len() > 1 && word[0] == b'S' && word[1..].iter().all(|b| b.is_ascii_digit());
        !season_only
    };
    let episode_season = |span: &IdSpan| match &span.identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season: Some(season),
            episode_numbers,
        } if !episode_numbers.is_empty() && written_marker(span) => Some(*season),
        _ => None,
    };
    let word_packs: Vec<(usize, usize, u32)> = out
        .iter()
        .filter(|span| {
            span.end == span.start + 2
                && matches!(
                    tokens[span.start].normalized.as_str(),
                    "SEASON" | "SAISON" | "TEMPORADA" | "STAFFEL" | "STAGIONE" | "SEZON"
                )
        })
        .filter_map(|span| single_season(span).map(|season| (span.start, span.end, season)))
        .collect();
    let mut merged = Vec::new();
    let mut dropped = Vec::new();
    for (start, end, season) in word_packs {
        // `Title.S01E42.Season.17.Episode.42`: a season word after a written
        // episode marker is the episode's own title text, not a pack.
        if out.iter().any(|span| {
            span.end <= start && episode_season(span).is_some() && {
                let word = tokens[span.start].normalized.as_str();
                word.strip_prefix('S')
                    .and_then(|rest| rest.split_once('E'))
                    .is_some_and(|(season, episode)| {
                        !season.is_empty()
                            && !episode.is_empty()
                            && season.bytes().all(|b| b.is_ascii_digit())
                            && episode.bytes().all(|b| b.is_ascii_digit())
                    })
            }
        }) {
            dropped.push((start, end));
            continue;
        }
        let mut later = out
            .iter()
            .filter(|span| span.start >= end && episode_season(span) == Some(season))
            .peekable();
        if later.peek().is_none() {
            continue;
        }
        dropped.push((start, end));
        for episode in later {
            if episode.start == end {
                let mut span = episode.clone();
                if span.core.is_empty() {
                    span.core = vec![TokenRange::new(episode.start, episode.end)];
                }
                span.start = start;
                merged.push(span);
            }
        }
    }
    if dropped.is_empty() {
        return;
    }
    out.retain(|span| {
        !(dropped.contains(&(span.start, span.end))
            && matches!(span.identity, ReleaseIdentity::SeasonPackIdentity { .. }))
    });
    out.extend(merged);
}

/// `264`/`265` written straight after a release tag (`HDTS.264`, `720p.265`)
/// or after a split codec letter (`H.264`, `x.265`): the video codec's number.
fn bare_codec_number(tokens: &[Token], annotations: &[TokenAnnotations], index: usize) -> bool {
    if index == 0 || !matches!(tokens[index].normalized.as_str(), "264" | "265") {
        return false;
    }
    let previous = index - 1;
    tokens[previous].bracket_depth == tokens[index].bracket_depth
        && (matches!(tokens[previous].normalized.as_str(), "H" | "X")
            || matches!(
                annotations[previous].primary_role,
                TokenRole::Source
                    | TokenRole::Quality
                    | TokenRole::StreamingService
                    | TokenRole::VideoCodec
                    | TokenRole::AudioCodec
                    | TokenRole::AudioChannels
                    | TokenRole::Language
                    | TokenRole::Edition
                    | TokenRole::ReleaseFlag
            )
            || (codec_number_after_tag_part(tokens, annotations, previous)))
        || (fused_resolution(&tokens[previous].normalized))
}

/// `1920×1080` lexes as one fused digit run; nothing else writes seven or more
/// digits straight before a codec number, so it may close its own bracket first.
fn fused_resolution(norm: &str) -> bool {
    (7..=9).contains(&norm.len()) && norm.bytes().all(|b| b.is_ascii_digit())
}

/// `WEB-DL.264`, `DD.2.0.264`: the token before the codec
/// number closes a release tag that is written in parts — the second half of a
/// hyphened source or the second digit of an audio channel layout.
fn codec_number_after_tag_part(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    previous: usize,
) -> bool {
    let norm = tokens[previous].normalized.as_str();
    if matches!(norm, "DL" | "RIP")
        && previous > 0
        && matches!(
            tokens[previous - 1].normalized.as_str(),
            "WEB" | "BD" | "DVD" | "HDTV" | "BLURAY" | "TV"
        )
    {
        return true;
    }
    norm.len() == 1
        && matches!(norm, "0" | "1")
        && previous >= 2
        && tokens[previous].separator_before == SeparatorKind::Dot
        && matches!(
            tokens[previous - 1].normalized.as_str(),
            "1" | "2" | "5" | "6" | "7"
        )
        && matches!(
            annotations[previous - 2].primary_role,
            TokenRole::AudioCodec
                | TokenRole::Language
                | TokenRole::Source
                | TokenRole::StreamingService
        )
}

/// `E069`, `E02`: a fused `E` label of two to four digits with no season
/// marker earlier in the name.
/// Eight hex digits with letters and digits, alone in a bracket: a CRC32.
/// A number measured in a technical unit (`10-bit`, `10 bits`): a property of
/// the encode, never numbering.
fn measured_quantity(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    !token.normalized.is_empty()
        && token.normalized.bytes().all(|b| b.is_ascii_digit())
        && tokens.get(index + 1).is_some_and(|unit| {
            unit.group_id == token.group_id
                && matches!(
                    unit.separator_before,
                    SeparatorKind::Hyphen | SeparatorKind::Space
                )
                && matches!(unit.normalized.as_str(), "BIT" | "BITS")
        })
        || tokens.get(index + 1).is_some_and(|fraction| {
            // `1.92G`, `4.7GB`: a file size split at its decimal point.
            let digits = fraction
                .normalized
                .trim_end_matches(|c: char| c.is_ascii_alphabetic());
            let unit = &fraction.normalized[digits.len()..];
            fraction.group_id == token.group_id
                && fraction.separator_before == SeparatorKind::Dot
                && !fraction.separator_before_has_space
                && !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit())
                && matches!(unit, "G" | "GB" | "GIB" | "M" | "MB" | "MIB" | "T" | "TB")
        })
}

/// A resolution in the same bracket as a source word before it (`[DVD - 480]`).
fn source_resolution(tokens: &[Token], annotations: &[TokenAnnotations], index: usize) -> bool {
    let token = &tokens[index];
    token.group_id.is_some()
        && annotations[index].primary_role == TokenRole::Quality
        && !token.normalized.is_empty()
        && token.normalized.bytes().all(|b| b.is_ascii_digit())
        && (0..index).any(|before| {
            tokens[before].group_id == token.group_id
                && annotations[before].primary_role == TokenRole::Source
        })
}

/// Where the group slot after the codec starts when it is all digits
/// (`H264-20-40`), or the name's length when there is none.
fn codec_tail_start(tokens: &[Token], annotations: &[TokenAnnotations]) -> usize {
    let n = tokens.len();
    let digits = |i: usize| {
        !tokens[i].normalized.is_empty() && tokens[i].normalized.bytes().all(|b| b.is_ascii_digit())
    };
    let mut start = n;
    while start > 0
        && digits(start - 1)
        && tokens[start - 1].separator_before == SeparatorKind::Hyphen
    {
        start -= 1;
    }
    if start < n && start > 0 && annotations[start - 1].primary_role == TokenRole::VideoCodec {
        start
    } else {
        n
    }
}

/// The number written straight after a volume word (`Vol. 6`, `Volume 2`).
fn volume_number(tokens: &[Token], index: usize) -> bool {
    index > 0
        && !tokens[index].normalized.is_empty()
        && tokens[index].normalized.bytes().all(|b| b.is_ascii_digit())
        && matches!(
            tokens[index - 1].normalized.as_str(),
            "VOL" | "VOLUME" | "VOLUMEN" | "VOLS"
        )
}

/// A date written straight after a time label (`整理时间：`, `更新日期`,
/// `投稿日時`): it records when the upload or collection was made.
pub(crate) fn labelled_date(tokens: &[Token], index: usize) -> bool {
    index > 0 && {
        let label = tokens[index - 1].normalized.as_str();
        ["时间", "時間", "日期", "日付", "日時"]
            .iter()
            .any(|word| label.ends_with(word))
    }
}

/// The number of a part or volume (`Part 2`, `Part 01+Part 02`, `Vol. 6`): it
/// names a cour, a split of the season or a disc set, never an episode.
fn part_number(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    index > 0
        && !token.normalized.is_empty()
        && token.normalized.bytes().all(|b| b.is_ascii_digit())
        && matches!(
            token.separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
        && {
            let previous = tokens[index - 1].normalized.as_str();
            matches!(
                previous,
                "PART" | "PT" | "VOL" | "VOLUME" | "VOLUMEN" | "VOLS"
            ) || previous.ends_with("+PART")
        }
}

/// A range read whole inside one bracket (`[Part 1-2]`): the bracket states the
/// range, so a part word in front of it does not veto it.
fn bracketed_range(tokens: &[Token], start: usize, last: usize) -> bool {
    last > start
        && tokens[start].group_id.is_some()
        && tokens[start].group_id == tokens[last].group_id
}

/// A single number that opens a written range (`01-12`, `01 ~ 52`, `Episode 1 -
/// 12`): the range reading covers it, so the number alone does not number the
/// release.
fn single_number_opening_range(tokens: &[Token], last: usize, identity: &ReleaseIdentity) -> bool {
    let number = match identity {
        ReleaseIdentity::AbsoluteIdentity {
            absolute_episode_numbers,
            ..
        } if absolute_episode_numbers.len() == 1 => absolute_episode_numbers[0],
        ReleaseIdentity::StandardEpisodeIdentity {
            episode_numbers, ..
        } if episode_numbers.len() == 1 => episode_numbers[0],
        _ => return false,
    };
    let (Some(here), Some(next)) = (tokens.get(last), tokens.get(last + 1)) else {
        return false;
    };
    let lead = next
        .normalized
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    here.normalized
        .bytes()
        .last()
        .is_some_and(|b| b.is_ascii_digit())
        && next.group_id == here.group_id
        && (next.separator_before == SeparatorKind::Hyphen
            || next.raw.starts_with('~')
            || range_tilde_between(here, next))
        && (1..=4).contains(&lead)
        && next.normalized[..lead]
            .parse::<u32>()
            .is_ok_and(|end| end > number)
        // `S02E05 - 29`: a spaced dash after a season-and-episode marker
        // writes the running number, not the end of a range.
        && !(next.separator_before_has_space
            && parse_standard_episode_token(here.normalized.as_str())
                .is_some_and(|(season, _)| season.is_some()))
}

/// The kind of add-on written after `+` on a range end (`1-12+OVA`,
/// `1-12+OVA+NCOP&ED`): its first word names extra material.
pub(crate) fn range_extra_word(extra: &str) -> bool {
    matches!(
        extra.split('+').next().unwrap_or(""),
        "OVA"
            | "OVAS"
            | "OAD"
            | "OADS"
            | "SP"
            | "SPS"
            | "SPECIAL"
            | "SPECIALS"
            | "NCOP"
            | "NCED"
            | "NCOPED"
            | "MOVIE"
            | "EXTRA"
            | "EXTRAS"
            | "BONUS"
    )
}

/// The add-on after a written range (`01-24 + 25 Special`, `[1-24] + OVA`): a
/// span that crosses the `+` or opens right after it reads the extra, never
/// the range it is appended to.
/// The `E21` of `S02E20-E21`: a bare episode marker hyphenated to a written
/// season-and-episode marker ends that range and is not an episode of its own.
/// `S1 & S2`, `S1+S2+S3`, `S01, S02`: two or more bare season tokens joined
/// by `&`, `and`, `+` or a comma, in rising order. Returns the seasons and the
/// last token.
fn season_list_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let season = |i: usize| -> Option<u32> {
        let norm = tokens.get(i)?.normalized.as_str();
        let digits = norm.strip_prefix('S')?;
        ((1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
            .filter(|s| *s > 0)
    };
    let mut seasons = vec![season(index)?];
    let mut last = index;
    loop {
        let joined = |i: usize| {
            tokens
                .get(i)
                .is_some_and(|t| matches!(t.normalized.as_str(), "AND" | "&" | "+"))
        };
        let next = if joined(last + 1) {
            last + 2
        } else if tokens.get(last + 1).is_some_and(|next| {
            crate::convention::with_input(|input| {
                input
                    .get(tokens[last].span.end..next.span.start)
                    .is_some_and(|gap| gap.trim() == ",")
            })
        }) {
            last + 1
        } else {
            break;
        };
        match season(next) {
            Some(s) if s > *seasons.last()? => {
                seasons.push(s);
                last = next;
            }
            _ => break,
        }
    }
    (seasons.len() > 1).then_some((seasons, last))
}

/// Evidence for a season span written with words, commas or spaced joins.
const WRITTEN_SEASON_SPAN: &str = "lattice:written_season_span";

/// A season span written with words, commas or spaced joins, read from the
/// text at `tokens[index]`: `Season 1,2 &3`, `Seasons 0-4`, `(Season 01 - 04`,
/// `Сезоны 13–17`, `Season 01+Season 02`, `S01 > S04`, `S01.und.S02`,
/// `S2-S4 + OADs Rev + S1`, `SE1+SE2`, `All 3 Seasons`; inside the token, a
/// counted span `1+2季`, `1、3季`, `1~5部`, `三部合集`. At least
/// two distinct seasons. Returns the seasons and the first and last token
/// used; a span that opens inside a title token (`铜壶科1-2部`) starts at the
/// next token, so the title keeps its text.
fn written_season_span_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize, usize)> {
    let token = tokens.get(index)?;
    let end = crate::convention::with_input(|input| {
        let text = input.get(token.span.start..)?;
        let opened = input
            .get(..token.span.start)?
            .trim_end()
            .ends_with(['(', '[', '{', '【', '（']);
        let inside = token.span.end.checked_sub(token.span.start)?;
        let mut found = latin_season_span(text, true, opened);
        // A marker glued after other text in one token (`真人版【S1+S2】`).
        let mut offset = 0;
        for (at, c) in text[..inside.min(text.len())].char_indices().skip(1) {
            if found.is_some() {
                break;
            }
            let before = text[..at].chars().next_back();
            if matches!(c, 'S' | 's')
                && before.is_some_and(|b| !b.is_ascii_alphanumeric() && !b.is_ascii())
            {
                found = latin_season_span(&text[at..], false, false);
                if found.is_some() {
                    offset = at;
                }
            }
        }
        if found.is_none() {
            found = counted_season_span(text, inside).map(|(seasons, from, used)| {
                offset = from;
                (seasons, used - from)
            });
        }
        found.map(|(seasons, used)| (seasons, offset, token.span.start + offset + used))
    })?;
    let (mut seasons, offset, stop) = end;
    seasons.sort_unstable();
    seasons.dedup();
    if seasons.len() < 2 || seasons.iter().any(|s| *s > 99) {
        return None;
    }
    let last = (index..tokens.len())
        .take_while(|&i| tokens[i].span.start < stop)
        .last()?;
    let first = if offset > 0 && last > index {
        index + 1
    } else {
        index
    };
    Some((seasons, first, last))
}

/// A small case-blind scanner over a name's text.
struct SpanScan<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> SpanScan<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }
    /// One of `words`, case-blind, ending at a non-letter.
    fn word(&mut self, words: &[&str]) -> bool {
        for word in words {
            let mut used = 0;
            let mut chars = self.rest().chars();
            let matched = word.chars().all(|w| {
                chars.next().is_some_and(|c| {
                    used += c.len_utf8();
                    c.to_lowercase().eq(std::iter::once(w))
                })
            });
            if matched && !self.rest()[used..].starts_with(char::is_alphabetic) {
                self.pos += used;
                return true;
            }
        }
        false
    }
    /// Spaces, dots and underscores.
    fn gap(&mut self) -> bool {
        let skip = self.rest().len() - self.rest().trim_start_matches([' ', '.', '_']).len();
        self.pos += skip;
        skip > 0
    }
    /// A season marker `S` or `SE` right before its digits.
    fn marker(&mut self) -> bool {
        let rest = self.rest().as_bytes();
        let len = match rest {
            [b'S' | b's', b'E' | b'e', d, ..] if d.is_ascii_digit() => 2,
            [b'S' | b's', d, ..] if d.is_ascii_digit() => 1,
            _ => return false,
        };
        self.pos += len;
        true
    }
    /// An episodes word follows (`4 Episodes`): the number just read counts
    /// episodes. The position is left unchanged.
    fn counts_episodes(&self) -> bool {
        let mut peek = SpanScan {
            text: self.text,
            pos: self.pos,
        };
        peek.gap();
        peek.word(&["episodes", "episode", "eps"])
    }
    /// One or two digits ending at a non-alphanumeric.
    fn number(&mut self) -> Option<u32> {
        let rest = self.rest();
        let len = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=2).contains(&len) || rest[len..].starts_with(char::is_alphanumeric) {
            return None;
        }
        self.pos += len;
        rest[..len].parse().ok()
    }
}

const SEASON_WORDS: &[&str] = &[
    "seasons",
    "season",
    "saisons",
    "saison",
    "staffeln",
    "staffel",
    "temporadas",
    "temporada",
    "stagioni",
    "stagione",
    "сезоны",
    "сезон",
];
const PLURAL_SEASON_WORDS: &[&str] = &[
    "seasons",
    "saisons",
    "staffeln",
    "temporadas",
    "stagioni",
    "сезоны",
];
/// Extras a season list carries between its seasons (`S1, S2, Movie, S3`).
const SPAN_EXTRAS: &[&str] = &[
    "ovas", "ova", "oads", "oad", "movies", "movie", "films", "film", "specials", "special", "sps",
    "sp",
];
/// Edition words after a listed season (`S1 Reseed`, `S4 Fin`).
const SPAN_TRAIL: &[&str] = &["reseed", "rev", "fin"];

/// `Season 1,2 &3`, `S01 > S04` and the rest at the start of `text`; with
/// `words` false only the `S` marker form. A range after a singular season
/// word (`Season 2 - 05` numbers an episode) counts only inside a bracket.
fn latin_season_span(text: &str, words: bool, opened: bool) -> Option<(Vec<u32>, usize)> {
    let mut scan = SpanScan { text, pos: 0 };
    if words && scan.word(&["all"]) {
        // `All 3 Seasons` counts seasons without naming them.
        return None;
    }
    let plural = words && scan.word(PLURAL_SEASON_WORDS);
    let marker = if plural || (words && scan.word(SEASON_WORDS)) {
        scan.gap();
        false
    } else if scan.marker() {
        true
    } else {
        return None;
    };
    let ranges = marker || plural || opened;
    let mut seasons = vec![scan.number()?];
    let mut end = scan.pos;
    'items: loop {
        if marker {
            // `S1 Reseed`, `S4 Fin`.
            let save = scan.pos;
            while scan.gap() && scan.word(SPAN_TRAIL) {}
            if scan.pos != save && !scan.rest().starts_with(char::is_alphanumeric) {
                end = scan.pos;
            } else {
                scan.pos = end;
            }
        }
        scan.gap();
        let rest = scan.rest();
        let range = if let Some(join) = ["-", "–", "—", "~", ">"]
            .into_iter()
            .find(|j| rest.starts_with(j))
        {
            scan.pos += join.len();
            true
        } else if let Some(join) = [",", "&", "+", "、"]
            .into_iter()
            .find(|j| rest.starts_with(j))
        {
            scan.pos += join.len();
            false
        } else if scan.word(&["to", "à"]) {
            true
        } else if scan.word(&["and", "und", "et", "y", "e", "и", "і"]) {
            false
        } else {
            break;
        };
        if range && !ranges {
            break;
        }
        scan.gap();
        // `S1, S2, Movie, OVA, S3`: extras between listed seasons.
        if !range {
            loop {
                if !scan.word(SPAN_EXTRAS) {
                    break;
                }
                while scan.gap() && scan.word(SPAN_TRAIL) {}
                scan.gap();
                let rest = scan.rest();
                if let Some(join) = [",", "&", "+"].into_iter().find(|j| rest.starts_with(j)) {
                    scan.pos += join.len();
                    scan.gap();
                } else {
                    break 'items;
                }
            }
            if !marker && scan.word(SEASON_WORDS) {
                scan.gap();
            }
        }
        if marker && !scan.marker() {
            break;
        }
        let Some(number) = scan.number() else {
            break;
        };
        // `Seasons 1-2 and 4 Episodes of S3`.
        if scan.counts_episodes() {
            return None;
        }
        let last = *seasons.last()?;
        if range {
            if number <= last || number - last >= 50 {
                break;
            }
            seasons.extend(last + 1..=number);
        } else {
            seasons.push(number);
        }
        end = scan.pos;
    }
    (seasons.len() >= 2).then_some((seasons, end))
}

/// A counted season span starting inside one token (`inside` bytes): `1+2季`, `1、3季`,
/// `1~5部`, `1-2部`, `三部合集`. Never `季度` (a cour) or `部分` (a part).
fn counted_season_span(token: &str, inside: usize) -> Option<(Vec<u32>, usize, usize)> {
    let suffix_ok = |rest: &str| {
        let mut chars = rest.chars();
        matches!(chars.next(), Some('季' | '部' | '期'))
            && !matches!(chars.next(), Some('度' | '分'))
    };
    for (at, c) in token.char_indices().take_while(|(at, _)| *at < inside) {
        // `三部合集`, `三季合集`: every season up to the count.
        if let Some(count) = "两兩二三四五六七八九".chars().position(|d| d == c) {
            let count = match count {
                0 | 1 => 2,
                n => n as u32,
            };
            let rest = &token[at + c.len_utf8()..];
            // The sanitizer may set `合集` apart (`三部 合集`).
            let glued = rest.strip_prefix(['部', '季']).is_some_and(|after| {
                ["合集", "全集"]
                    .iter()
                    .any(|w| after.trim_start().starts_with(w))
            });
            if glued {
                return Some(((1..=count).collect(), at, at + c.len_utf8() + "部".len()));
            }
            continue;
        }
        let before = token[..at].chars().next_back();
        let start = if c == '第' {
            at + c.len_utf8()
        } else if c.is_ascii_digit() && !before.is_some_and(|b| b.is_ascii_alphanumeric()) {
            at
        } else {
            continue;
        };
        let mut scan = SpanScan {
            text: token,
            pos: start,
        };
        let Some(first) = scan.number_glued() else {
            continue;
        };
        let mut seasons = vec![first];
        let mut ranged = false;
        loop {
            let rest = scan.rest();
            let Some(join) = ["+", "、", "~", "～", "-", "&", ",", "，"]
                .into_iter()
                .find(|j| rest.starts_with(j))
            else {
                break;
            };
            scan.pos += join.len();
            let Some(number) = scan.number_glued() else {
                break;
            };
            let last = *seasons.last()?;
            // A counted range of seasons (`第1~4季`, `1-6季`) is the CJK
            // branch's own reading; only a range of parts (`1~5部`) is read here.
            if matches!(join, "~" | "～" | "-") {
                ranged = true;
                if number <= last || number - last >= 50 {
                    break;
                }
                seasons.extend(last + 1..=number);
            } else if number > last {
                seasons.push(number);
            } else {
                break;
            }
        }
        if seasons.len() >= 2
            && suffix_ok(scan.rest())
            && (!ranged || scan.rest().starts_with('部'))
        {
            return Some((seasons, at, scan.pos + '季'.len_utf8()));
        }
    }
    None
}

impl SpanScan<'_> {
    /// One or two digits followed by anything but another digit.
    fn number_glued(&mut self) -> Option<u32> {
        let rest = self.rest();
        let len = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=2).contains(&len) {
            return None;
        }
        self.pos += len;
        rest[..len].parse().ok()
    }
}

/// A season list right after a written number range (`01-44 (S1+S2)`,
/// `001-203 (S01-S09)`) is that range's scope, not a reading of its own.
fn scope_after_range(tokens: &[Token], start: usize) -> bool {
    let digits = |index: usize| {
        tokens.get(index).is_some_and(|token| {
            (1..=4).contains(&token.normalized.len())
                && token.normalized.bytes().all(|b| b.is_ascii_digit())
        })
    };
    start >= 2
        && digits(start - 1)
        && digits(start - 2)
        && (tokens[start - 1].separator_before == SeparatorKind::Hyphen
            || range_tilde_between(&tokens[start - 2], &tokens[start - 1]))
}

fn range_endpoint_alone(tokens: &[Token], start: usize) -> bool {
    let Some(here) = tokens.get(start) else {
        return false;
    };
    if start == 0 || here.separator_before != SeparatorKind::Hyphen {
        return false;
    }
    let before = tokens[start - 1].normalized.as_str();
    let Some((Some(season), from)) = before
        .starts_with('S')
        .then(|| parse_standard_episode_token(before))
        .flatten()
    else {
        return false;
    };
    // `S01E20-E21`: the bare episode closes the range.
    let bare_end = !here.separator_before_has_space
        && here
            .normalized
            .strip_prefix('E')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    // `S01E20-S01E36`: a later episode of the same season closes it.
    let full_end = here.normalized.starts_with('S')
        && parse_standard_episode_token(here.normalized.as_str()).is_some_and(|(s, to)| {
            s == Some(season)
                && to
                    .first()
                    .zip(from.last())
                    .is_some_and(|(to, from)| to > from)
        });
    bare_end || full_end
}

fn range_plus_extra(tokens: &[Token], start: usize, last: usize) -> bool {
    let digits = |i: usize| {
        tokens.get(i).and_then(|t| {
            (!t.normalized.is_empty() && t.normalized.bytes().all(|b| b.is_ascii_digit()))
                .then(|| t.normalized.parse::<u32>().ok())
                .flatten()
        })
    };
    let joint = |plus: usize| {
        plus >= 2
            && tokens.get(plus).is_some_and(|t| t.normalized == "+")
            && tokens[plus - 1].separator_before == SeparatorKind::Hyphen
            && digits(plus - 2)
                .zip(digits(plus - 1))
                .is_some_and(|(from, to)| to > from)
    };
    (start..=last).any(joint) || (start > 0 && joint(start - 1))
}

/// A `~` written between two tokens (`01 ~ 52`), which the lexer keeps as
/// other text between them.
fn range_tilde_between(here: &Token, next: &Token) -> bool {
    crate::convention::with_input(|input| {
        input
            .get(here.span.end..next.span.start)
            .is_some_and(|gap| gap.trim() == "~")
    })
}

fn crc_token(tokens: &[Token], index: usize) -> bool {
    let token = &tokens[index];
    let text = token.normalized.as_str();
    let alone = |other: Option<&Token>| other.is_none_or(|o| o.group_id != token.group_id);
    token.bracket_depth > 0
        && text.len() == 8
        && text.bytes().all(|b| b.is_ascii_hexdigit())
        && text.bytes().any(|b| b.is_ascii_digit())
        && text.bytes().any(|b| b.is_ascii_alphabetic())
        && alone(index.checked_sub(1).and_then(|i| tokens.get(i)))
        && alone(tokens.get(index + 1))
}

fn unseasoned_e_label_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let digits = tokens.get(index)?.normalized.strip_prefix('E')?;
    if !(2..=4).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if preceding_season_hint(tokens, index).is_some() {
        return None;
    }
    let number: u32 = digits.parse().ok()?;
    (number > 0).then(|| (vec![number], index))
}

/// `EP12`, `EP 12`, `EP.12`, `Episode 12` with no season marker earlier in
/// the name; the number has at least two digits; a hyphenated continuation is
/// a batch that the range rules own.
fn unseasoned_episode_label_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let token = tokens.get(index)?;
    if preceding_season_hint(tokens, index).is_some() {
        return None;
    }
    // `Episode 1`, `Episodio 6`: the whole word takes a one-digit number too,
    // unless an `SxxEyy` earlier in the name already numbers the episode
    // (`Title.S02E58.Name-Episode.1`, where the word is episode-title text).
    if matches!(token.normalized.as_str(), "EPISODE" | "EPISODIO")
        && !tokens[..index].iter().any(|t| {
            t.normalized
                .strip_prefix('S')
                .and_then(|r| r.split_once('E'))
                .is_some_and(|(s, e)| {
                    !s.is_empty()
                        && !e.is_empty()
                        && s.bytes().all(|b| b.is_ascii_digit())
                        && e.bytes().all(|b| b.is_ascii_digit())
                })
        })
        && let Some(number) = tokens.get(index + 1)
        && (1..=3).contains(&number.raw.len())
        && number.raw.bytes().all(|b| b.is_ascii_digit())
        && matches!(
            number.separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
        && !tokens.get(index + 2).is_some_and(|next| {
            next.separator_before == SeparatorKind::Hyphen
                && !next.separator_before_has_space
                && next.normalized.bytes().all(|b| b.is_ascii_digit())
        })
    {
        return Some((vec![number.raw.parse().ok()?], index + 1));
    }
    let digits = ["EPISODE", "EP"]
        .iter()
        .find_map(|m| token.normalized.strip_prefix(m))?;
    if digits.is_empty() {
        let number = tokens.get(index + 1)?;
        if number.raw.len() < 2
            || !number.raw.bytes().all(|b| b.is_ascii_digit())
            || !matches!(
                number.separator_before,
                SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
            )
        {
            return None;
        }
    } else if digits.len() < 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    episode_marker_at(tokens, index)
}

/// `EP41-44`, `Ep 05-08`: an episode label with no season anywhere before it,
/// joined by an unspaced hyphen to a larger number, numbers a run of episodes
/// within the whole show, the same as the bare range `41-44` (K-10).
fn unseasoned_episode_label_range_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let token = tokens.get(index)?;
    if preceding_season_hint(tokens, index).is_some()
        || !token
            .raw
            .get(..2)
            .is_some_and(|p| p.eq_ignore_ascii_case("EP"))
    {
        return None;
    }
    let (start, number_at) = match token.raw[2..].trim_start_matches('.') {
        "" => {
            let next = tokens.get(index + 1)?;
            (next.raw.parse::<u32>().ok()?, index + 1)
        }
        digits if digits.bytes().all(|b| b.is_ascii_digit()) => {
            (digits.parse::<u32>().ok()?, index)
        }
        _ => return None,
    };
    let end_token = tokens.get(number_at + 1)?;
    if end_token.separator_before != SeparatorKind::Hyphen
        || end_token.separator_before_has_space
        || !end_token.raw.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let end: u32 = end_token.raw.parse().ok()?;
    (end > start && end - start < 400).then(|| ((start..=end).collect(), number_at + 1))
}

/// General date rule: a number that is the month or day of a three-part
/// numeric date (`YYYY-MM-DD` or `DD-MM-YYYY`, the parts joined by one
/// unspaced dot or hyphen, the year in 1900..=2099 and the date valid) is part
/// of that air date, never an absolute episode number or range.
fn in_numeric_date(tokens: &[Token], index: usize) -> bool {
    let joined = |i: usize, sep: SeparatorKind| {
        tokens
            .get(i)
            .is_some_and(|t| t.separator_before == sep && !t.separator_before_has_space)
    };
    let year = |i: usize| {
        tokens
            .get(i)
            .and_then(|t| t.normalized.parse::<i32>().ok())
            .filter(|y| (1900..=2099).contains(y) && tokens[i].normalized.len() == 4)
    };
    let small = |i: usize| {
        tokens
            .get(i)
            .filter(|t| (1..=2).contains(&t.normalized.len()))
            .and_then(|t| t.normalized.parse::<u32>().ok())
    };
    (index.saturating_sub(2)..=index).any(|start| {
        [SeparatorKind::Dot, SeparatorKind::Hyphen]
            .into_iter()
            .any(|sep| {
                if !(joined(start + 1, sep) && joined(start + 2, sep)) {
                    return false;
                }
                if let (Some(y), Some(m), Some(d)) =
                    (year(start), small(start + 1), small(start + 2))
                    && index > start
                    && NaiveDate::from_ymd_opt(y, m, d).is_some()
                {
                    return true;
                }
                if let (Some(d), Some(m), Some(y)) =
                    (small(start), small(start + 1), year(start + 2))
                    && index < start + 2
                    && NaiveDate::from_ymd_opt(y, m, d).is_some()
                {
                    return true;
                }
                false
            })
    })
}

/// `12.5`: a one-digit numeric tail fused to a number by a dot.
fn decimal_tail(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    index > 0
        && token.separator_before == SeparatorKind::Dot
        && token.normalized.len() == 1
        && token.normalized.bytes().all(|b| b.is_ascii_digit())
        && tokens[index - 1]
            .normalized
            .bytes()
            .all(|b| b.is_ascii_digit())
        && !tokens[index - 1].normalized.is_empty()
        && tokens[index - 1].normalized.len() <= 3
}

// ---------- entry point ----------

pub(crate) fn lattice_candidates(
    lexed: &LexedRelease,
    annotations: &[TokenAnnotations],
    context_index: &ContextIndex,
    alias_oracle: &AliasOracle,
    raw_input: &str,
    parser_version: &'static str,
) -> Vec<ReleaseParseCandidate> {
    let tokens = lexed.tokens.as_slice();
    let lattice = Lattice::build(tokens, annotations, &lexed.cst, context_index);
    let solved = lattice.solve();
    let Some(best) = solved.readings.first() else {
        return Vec::new();
    };
    let best_score = best.score;
    let mut candidates: Vec<ReleaseParseCandidate> = Vec::new();
    let mut signatures: Vec<String> = Vec::new();
    for reading in &solved.readings {
        // Stop once a distinct runner-up is known and every remaining reading is
        // outside the ambiguity window: later readings cannot change the
        // winner, the margin, or the ambiguous-title union.
        if signatures.len() >= 2 && reading.score < best_score - 8 {
            break;
        }
        let mut state = lattice.reading_to_state(&solved, reading);
        apply_context(&mut state, tokens, context_index, alias_oracle);
        let mut candidate = build_candidate(
            state,
            tokens,
            annotations,
            raw_input,
            parser_version,
            context_index,
            alias_oracle,
        );
        candidate.raw_score = reading.score;
        candidate.projected.parse_confidence =
            (reading.score.max(0) as f32 / 100.0).clamp(0.0, 1.0);

        season_span_with_range(&mut candidate, tokens);

        season_with_range(&mut candidate, tokens);
        let signature = candidate_ambiguity_signature(&candidate);
        if !signatures.contains(&signature) {
            signatures.push(signature);
        }
        candidates.push(candidate);
    }
    candidates
}

/// Digits closing a run with a CJK word glued on (`12全`, `13修正`, `366铜壶篇`):
/// the digits, when the rest of the token is CJK ideographs.
/// `[第二季][01-12全]`: a range from the first episode, closed by a CJK end word
/// in a name that writes one season, is that season's run, as `[01-12TV全集]`
/// reads. A later range (`第二季 [13-24修正合集]`) may be a running count, so it
/// stays absolute, as does a range with no written season (or two).
fn cjk_closed_range(
    tokens: &[Token],
    core: &str,
    first: u32,
    second: u32,
) -> Option<(ParseFamily, ReleaseIdentity)> {
    if first > 1 {
        return None;
    }
    if cjk_end_word_digits(core)?.len() == core.len() {
        return None;
    }
    let season = written_single_season(tokens)?;
    Some((
        ParseFamily::EpisodeRangePack,
        ReleaseIdentity::RangePackIdentity {
            season: Some(season),
            range_start: first,
            range_end: second,
        },
    ))
}

fn cjk_end_word_digits(text: &str) -> Option<&str> {
    let end = text.bytes().position(|b| !b.is_ascii_digit())?;
    let (digits, word) = text.split_at(end);
    (!digits.is_empty()
        && digits.len() <= 4
        && word.chars().all(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)))
    .then_some(digits)
}

/// The one season a name writes as a marker of its own: `S2`, `Season 4`,
/// `2nd Season`, `Second Season`, `第二季`. None when it writes none, or
/// more than one different season.
pub(crate) fn written_single_season(tokens: &[Token]) -> Option<u32> {
    let ordinal = |text: &str| {
        ordinal_season_word(text).or_else(|| {
            ["ST", "ND", "RD", "TH"]
                .iter()
                .find_map(|suffix| text.strip_suffix(suffix))
                .filter(|d| (1..=2).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|d| d.parse().ok())
        })
    };
    let mut found: Option<u32> = None;
    for (index, token) in tokens.iter().enumerate() {
        let text = token.normalized.as_str();
        let next = tokens.get(index + 1).map(|t| t.normalized.as_str());
        let season = if text.starts_with('S') && !text.starts_with("SEASON") {
            season_marker_number(text, false)
        } else if matches!(text, "SEASON" | "SAISON" | "TEMPORADA" | "STAFFEL") {
            // `Season 2`, not `Season - 01` (that number is the episode).
            numeric(tokens, index + 1).filter(|n| {
                let next = &tokens[index + 1];
                (1..=2).contains(&next.normalized.len())
                    && *n < 100
                    && matches!(
                        next.separator_before,
                        SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                    )
            })
        } else if next == Some("SEASON") {
            ordinal(text)
        } else if text.starts_with('第') && text.ends_with('季') {
            cjk_season_marker(text)
        } else {
            None
        };
        match (season.filter(|s| *s > 0), found) {
            (Some(s), Some(f)) if s != f => return None,
            (Some(s), _) => found = Some(s),
            _ => {}
        }
    }
    found
}

/// A CJK season or part marker: `第1期`, `第一季`, `第2季`, `第貳期`.
fn cjk_season_marker(text: &str) -> Option<u32> {
    let rest = text.strip_prefix('第')?;
    let body = rest
        .strip_suffix('季')
        .or_else(|| rest.strip_suffix('期'))?;
    if !body.is_empty() && body.len() <= 2 && body.bytes().all(|b| b.is_ascii_digit()) {
        return body.parse().ok().filter(|n| *n > 0);
    }
    let mut chars = body.chars();
    let digit = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    "一二三四五六七八九"
        .chars()
        .position(|c| c == digit)
        .or_else(|| "壹贰叁肆伍陆柒捌玖".chars().position(|c| c == digit))
        .or_else(|| "壹貳參肆伍陸柒捌玖".chars().position(|c| c == digit))
        .map(|p| p as u32 + 1)
}

/// The seasons a name lists and the tokens they use: `S2+S3`, `S1 + S2`,
/// `S01-S03`, `(S1-S4)`, `Seasons 1-10`, `season 1-8`, `第一季+第二季`,
/// `第1期+第2期`. At least two distinct seasons, written once.
fn listed_season_span(tokens: &[Token]) -> Option<(Vec<u32>, Vec<usize>)> {
    let mut found: Option<(Vec<u32>, Vec<usize>)> = None;
    // The same list written twice (`第一季+第二季/... S1+S2`, one per title)
    // is one list; two different lists are not one span.
    let mut keep = |seasons: Vec<u32>, used: Vec<usize>| -> bool {
        match found.as_mut() {
            Some((known, known_used)) if *known == seasons => {
                known_used.extend(used);
                true
            }
            Some(_) => false,
            None => {
                found = Some((seasons, used));
                true
            }
        }
    };
    let mut index = 0;
    while index < tokens.len() {
        let text = tokens[index].normalized.as_str();
        let next = tokens.get(index + 1);
        let hyphen_next = next.is_some_and(|n| {
            n.separator_before == SeparatorKind::Hyphen && !n.separator_before_has_space
        });
        // `S01-S03`, `S1-S4`.
        if let Some(first) = season_marker_number(text, false)
            && text.starts_with('S')
            && hyphen_next
            && let Some(second) = next.and_then(|n| season_marker_number(&n.normalized, false))
            && next.is_some_and(|n| n.normalized.starts_with('S'))
            && second > first
            && second - first < 50
        {
            if !keep((first..=second).collect(), vec![index, index + 1]) {
                return None;
            }
            index += 2;
            continue;
        }
        // `Seasons 1-10`, `season 1-8`.
        if matches!(text, "SEASON" | "SEASONS")
            && let (Some(first), Some(second)) =
                (numeric(tokens, index + 1), numeric(tokens, index + 2))
            && tokens[index + 2].separator_before == SeparatorKind::Hyphen
            && !tokens[index + 2].separator_before_has_space
            && second > first
            && second - first < 50
        {
            if !keep(
                (first..=second).collect(),
                vec![index, index + 1, index + 2],
            ) {
                return None;
            }
            index += 3;
            continue;
        }
        // `第一季+第二季` glued in one token.
        if text.contains('+')
            && let Some(seasons) = text
                .split('+')
                .map(cjk_season_marker)
                .collect::<Option<Vec<u32>>>()
            && seasons.len() >= 2
            && seasons.windows(2).all(|pair| pair[0] < pair[1])
        {
            if !keep(seasons, vec![index]) {
                return None;
            }
            index += 1;
            continue;
        }
        // `第一季+第二季`, `第1期 + 第2期`.
        if let Some(first) = cjk_season_marker(text)
            && next.is_some_and(|n| n.normalized == "+")
            && let Some(second) = tokens
                .get(index + 2)
                .and_then(|n| cjk_season_marker(&n.normalized))
            && second > first
        {
            if !keep(vec![first, second], vec![index, index + 1, index + 2]) {
                return None;
            }
            index += 3;
            continue;
        }
        // `S2+S3`, `S1 + S2`.
        if text.starts_with('S')
            && !text.starts_with("SEASON")
            && let Some((seasons, last)) = season_marker_list(tokens, index)
        {
            if !keep(seasons, (index..=last).collect()) {
                return None;
            }
            index = last + 1;
            continue;
        }
        index += 1;
    }
    found
}

/// The one bare episode range a name carries outside its season list:
/// `01-12`, `001-367`, `(01-24)`, `00-52`, `1-44话`, `E001-E316`. A range
/// joined by `+` to another range (`01-13+01-26`) numbers each season and is
/// not one run; a range after a specials word (`specials (1-6)`) is the
/// specials'.
fn single_bare_range(tokens: &[Token], skip: &[usize]) -> Option<(u32, u32)> {
    fn number(text: &str, first: bool) -> Option<(u32, bool)> {
        let text = text.strip_prefix('E').unwrap_or(text);
        let digits_end = text
            .bytes()
            .position(|b| !b.is_ascii_digit())
            .unwrap_or(text.len());
        let (digits, tail) = text.split_at(digits_end);
        if digits.is_empty() || digits.len() > 4 {
            return None;
        }
        if tail.is_empty() {
            return digits.parse().ok().map(|n| (n, false));
        }
        if first {
            return None;
        }
        // The closing number may carry its end word (`26FIN`, `44话`,
        // `24TV全集`, `13修正合集`) and extras joined by `+` (`24+OVA`); a
        // `+` followed by a number starts another range (`13+01`).
        let (word, extras) = tail.split_once('+').unwrap_or((tail, ""));
        let word = word.strip_prefix("TV").unwrap_or(word);
        let end_word = word.is_empty()
            || matches!(word, "FIN" | "END")
            || word.chars().all(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c));
        if !end_word {
            return None;
        }
        let glued = extras.starts_with(|c: char| c.is_ascii_digit());
        digits.parse().ok().map(|n| (n, glued))
    }
    let mut found = None;
    for index in 0..tokens.len().saturating_sub(1) {
        if skip.contains(&index) || skip.contains(&(index + 1)) {
            continue;
        }
        let next = &tokens[index + 1];
        if next.separator_before != SeparatorKind::Hyphen || next.separator_before_has_space {
            continue;
        }
        let both_e = tokens[index].normalized.starts_with('E') == next.normalized.starts_with('E');
        let (Some((first, _)), Some((second, glued))) = (
            number(&tokens[index].normalized, true),
            number(&next.normalized, false),
        ) else {
            continue;
        };
        if !both_e || second <= first || second - first >= 2000 || (1900..=2099).contains(&first) {
            continue;
        }
        let after_specials = index.checked_sub(1).is_some_and(|previous| {
            matches!(
                tokens[previous].normalized.as_str(),
                "SPECIALS" | "SPECIAL" | "SP" | "OVA" | "OVAS" | "OAD" | "MOVIE" | "MOVIES"
            )
        });
        if after_specials {
            continue;
        }
        let joined = glued
            || tokens.get(index + 2).is_some_and(|after| {
                after.normalized == "+"
                    && tokens.get(index + 3).is_some_and(|n| {
                        numeric(tokens, index + 3).is_some()
                            && n.separator_before != SeparatorKind::Hyphen
                    })
            });
        if joined || found.is_some() {
            return None;
        }
        found = Some((first, second));
    }
    found
}

/// `[S2+S3 01-12 Fin]`, `01-63(S1-S4)`, `S1 + S2 (01-24)`, `001-367 (Seasons 1-10)`:
/// a listed season span written with one bare episode range numbers the run
/// across those seasons. The reading keeps the range as absolute episodes and
/// the span as its seasons; neither half is a whole-season claim.
fn season_span_with_range(candidate: &mut ReleaseParseCandidate, tokens: &[Token]) {
    let Some(episode) = candidate.projected.episode.as_mut() else {
        return;
    };
    let Some((seasons, used)) = listed_season_span(tokens) else {
        return;
    };
    let Some((first, last)) = single_bare_range(tokens, &used) else {
        return;
    };
    let range: Vec<u32> = (first..=last).collect();
    let span_read = episode.season_numbers == seasons
        && episode.absolute_episode_numbers.is_empty()
        && episode.episode_numbers.is_empty();
    let range_read = episode.absolute_episode_numbers == range
        && episode.season_numbers.is_empty()
        && episode.episode_numbers.is_empty();
    if !(span_read || range_read) {
        return;
    }
    episode.season = None;
    episode.season_numbers = seasons;
    episode.absolute_episode = Some(first);
    episode.absolute_episode_numbers = range;
    episode.full_season = false;
    episode.is_multi_season = true;
    episode.is_partial_season = false;
}

/// `Season 2 [1-12]`, `[Season 1] [01-24]`, `S1 [1-25]`, `第3季 [08-11]`: one
/// season read as a whole-season pack, with one bare episode range written
/// beside it, is those episodes of that season. The name writes the range, so
/// the reading keeps it rather than claiming the whole season.
fn season_with_range(candidate: &mut ReleaseParseCandidate, tokens: &[Token]) {
    let Some(episode) = candidate.projected.episode.as_mut() else {
        return;
    };
    let season = match (episode.season, episode.season_numbers.as_slice()) {
        (Some(season), []) => season,
        (Some(season), [only]) if *only == season => season,
        (None, [only]) => *only,
        _ => return,
    };
    if !episode.full_season
        || episode.is_multi_season
        || episode.is_series_pack
        || !episode.episode_numbers.is_empty()
        || !episode.absolute_episode_numbers.is_empty()
    {
        return;
    }
    let Some((first, last)) = single_bare_range(tokens, &[]) else {
        return;
    };
    // The range fills its own bracket (`[1-12]`, `(01-24)`); a trailing
    // `H264-20-40` is not a statement of episodes.
    let bracketed = (0..tokens.len().saturating_sub(1)).any(|index| {
        let next = &tokens[index + 1];
        matches!(
            tokens[index].separator_before,
            SeparatorKind::OpenBracket | SeparatorKind::OpenParen
        ) && next.separator_before == SeparatorKind::Hyphen
            && matches!(
                next.separator_after,
                SeparatorKind::CloseBracket | SeparatorKind::CloseParen
            )
            && numeric(tokens, index) == Some(first)
    });
    if !bracketed {
        return;
    }
    episode.season = Some(season);
    episode.season_numbers = vec![season];
    episode.episode_numbers = (first..=last).collect();
    episode.full_season = false;
    episode.is_partial_season = false;
}

/// One `S<n>` marker: `S01`, `S1`; with `bare`, a plain number too (`S01+02`).
fn season_marker_number(text: &str, bare: bool) -> Option<u32> {
    let digits = match text.strip_prefix('S') {
        Some(rest) => rest,
        None if bare => text,
        None => return None,
    };
    (!digits.is_empty() && digits.len() <= 2 && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

/// Season markers joined by `+` or `&` from `index` (`S01 + S02`, `S1&S2`,
/// `S01+S02` glued in one token, `S01+02`, `Season 1 & 2`, `Seasons 1 and 2`,
/// `Season 1+2+3`): the distinct seasons in order and the last token used. At
/// least two seasons; the joins never stand alone.
fn season_marker_list(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    fn glued(text: &str, first_bare: bool) -> Option<Vec<u32>> {
        // The first part is a marker; extras between markers are skipped:
        // `1+2+3+MOVIE` keeps 1, 2 and 3, `S1+SP+S2` keeps 1 and 2.
        let mut parts = text.split('+');
        let mut numbers = vec![season_marker_number(parts.next()?, first_bare)?];
        numbers.extend(parts.filter_map(|part| season_marker_number(part, true)));
        Some(numbers)
    }
    let first = tokens[index].normalized.as_str();
    let mut last = index;
    let mut seasons = if matches!(first, "SEASON" | "SEASONS") {
        last += 1;
        glued(&tokens.get(last)?.normalized, true)?
    } else if let Some(rest) = first
        .strip_prefix("SEASON")
        .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
    {
        glued(rest, true)?
    } else {
        glued(first, false)?
    };
    loop {
        // `S01+SP, S02, S03`: a comma written after a marker joins the next
        // `S` marker.
        if tokens[last].raw.trim_end().ends_with(',')
            && let Some(next) = tokens.get(last + 1)
            && next.normalized.starts_with('S')
            && let Some(season) = glued(&next.normalized, false).and_then(|n| n.first().copied())
        {
            seasons.push(season);
            last += 1;
            continue;
        }
        let (Some(join), Some(next)) = (tokens.get(last + 1), tokens.get(last + 2)) else {
            break;
        };
        if !matches!(join.normalized.as_str(), "+" | "AND") {
            break;
        }
        if matches!(next.normalized.as_str(), "SEASON" | "SEASONS")
            && let Some(season) = tokens
                .get(last + 3)
                .and_then(|n| season_marker_number(&n.normalized, true))
        {
            seasons.push(season);
            last += 3;
            continue;
        }
        let Some(season) = season_marker_number(&next.normalized, true) else {
            break;
        };
        seasons.push(season);
        last += 2;
    }
    let mut seen = std::collections::HashSet::new();
    // One `S` marker glued to extras (`S01+Specials`, `S01+OVA`) is that
    // season's pack.
    let glued_extras = seasons.len() == 1
        && last == index
        && first.starts_with('S')
        && !first.starts_with("SEASON")
        && first.contains('+')
        && tokens[index].separator_before != SeparatorKind::Hyphen;
    if (seasons.len() < 2 && !glued_extras)
        || !seasons.iter().all(|s| seen.insert(*s))
        || seasons.iter().any(|s| *s > 50)
    {
        return None;
    }
    seasons.sort_unstable();
    Some((seasons, last))
}

/// Season markers joined by `+` across what is written between them: a
/// bracketed note (`S01+S02+S03 (BDRip FLAC) + S04`, `S1 (20/20) + S2`), one
/// or two plain words (`S1 Reseed + S2-S3`), or an extras word joined by its
/// own `+` (`S1 + OAD + S2`). A marker may be a hyphenated range (`S2-S3`).
/// The seasons in order and the last token used; at least two seasons, rising,
/// and at least one gap crossed (a list with no gap is `season_marker_list`).
fn season_marker_chain(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let marker = |token: &Token| -> Option<Vec<u32>> {
        let mut numbers = Vec::new();
        for part in token.normalized.split('+') {
            numbers.push(season_marker_number(part, !numbers.is_empty())?);
        }
        Some(numbers)
    };
    let first = &tokens[index];
    if !first.normalized.starts_with('S') || first.normalized.starts_with("SEASON") {
        return None;
    }
    let depth = first.bracket_depth;
    let mut seasons = marker(first)?;
    let mut last = index;
    let mut crossed = false;
    // A marker followed by a hyphenated `S` marker is a range.
    let take_range = |seasons: &mut Vec<u32>, last: &mut usize| {
        if let Some(next) = tokens.get(*last + 1)
            && next.separator_before == SeparatorKind::Hyphen
            && next.bracket_depth == depth
            && let Some(end) = season_marker_number(&next.normalized, false)
            && let Some(&start) = seasons.last()
            && end > start
            && end - start <= 20
        {
            seasons.extend(start + 1..=end);
            *last += 1;
        }
    };
    take_range(&mut seasons, &mut last);
    loop {
        let mut pos = last + 1;
        let mut words = 0;
        let mut gap = false;
        // Skip a bracketed note or up to two plain words to the `+`.
        while let Some(token) = tokens.get(pos) {
            if token.bracket_depth > depth {
                gap = true;
            } else if token.bracket_depth == depth
                && token.normalized != "+"
                && words < 2
                && token.normalized.chars().all(|c| c.is_alphabetic())
                && token.separator_before != SeparatorKind::Hyphen
            {
                words += 1;
                gap = true;
            } else {
                break;
            }
            pos += 1;
        }
        if tokens
            .get(pos)
            .is_none_or(|t| t.normalized != "+" || t.bracket_depth != depth)
        {
            break;
        }
        pos += 1;
        // `+ OAD +`: an extras word with its own join is skipped.
        while let (Some(word), Some(join)) = (tokens.get(pos), tokens.get(pos + 1))
            && matches!(
                word.normalized.as_str(),
                "OVA" | "OVAS" | "OAD" | "SP" | "SPECIAL" | "SPECIALS" | "MOVIE"
            )
            && join.normalized == "+"
        {
            gap = true;
            pos += 2;
        }
        let Some(next) = tokens.get(pos).filter(|t| t.bracket_depth == depth) else {
            break;
        };
        if !next.normalized.starts_with('S') {
            break;
        }
        let Some(numbers) = marker(next) else { break };
        seasons.extend(numbers);
        last = pos;
        crossed |= gap;
        take_range(&mut seasons, &mut last);
    }
    (crossed
        && seasons.len() >= 2
        && seasons.windows(2).all(|w| w[0] < w[1])
        && seasons.iter().all(|s| *s <= 50))
    .then_some((seasons, last))
}

/// `S03E07`: one token with a season and an episode.
fn season_episode_token(text: &str) -> Option<(u32, u32)> {
    let rest = text.strip_prefix('S')?;
    let (season, episode) = rest.split_once('E')?;
    let ok = |d: &str, max: usize| {
        !d.is_empty() && d.len() <= max && d.bytes().all(|b| b.is_ascii_digit())
    };
    (ok(season, 2) && ok(episode, 3))
        .then(|| Some((season.parse().ok()?, episode.parse().ok()?)))
        .flatten()
}
