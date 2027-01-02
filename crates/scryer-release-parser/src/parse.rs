use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, AhoCorasickKind, MatchKind};
use chrono::NaiveDate;
use fixedbitset::FixedBitSet;
use smallvec::SmallVec;

use crate::context::{ContextAlias, ContextEpisode, ContextFacetHint, ReleaseParseContext};
use crate::enrichment::{
    collect_missing_fields, enrich_candidate, parse_split_video_codec, project_final_metadata,
};
use crate::lex::{
    BracketKind, CstNode, LexedRelease, ReleaseCst, SeparatorKind, Token, lex_lossless,
    normalize_token,
};
use crate::model::{
    AudioCodec, CandidateZones, ContextTitleMatch, ContextTitleMatchKind, ExternalIdSource,
    MetadataAst, ParseDisposition, ParseFamily, ParseReason, ParsedEpisodeMetadata,
    ParsedEpisodeReleaseType, ParsedExternalId, ParsedReleaseMetadata, ParsedSpecialKind,
    ReleaseIdentity, ReleaseParseAnalysis, ReleaseParseCandidate, ReleaseSource, StreamingService,
    TitleSegment, TitleSegmentKind, TokenAnnotations, TokenRange, TokenRole, VideoCodec,
};

const ALT_ROLE_PRIMARY_DEBT: i32 = 0;
const ALT_ROLE_FIRST_DEBT: i32 = -3;
const ALT_ROLE_SECOND_DEBT: i32 = -6;
const TITLE_WORD_AMBIGUITY_DEBT: i32 = -8;
const MAX_ALIAS_BRANCH_FANOUT: usize = 3;
const ALIAS_AUTOMATON_CACHE_CAPACITY: usize = 64;
/// Version of the parser's score-bearing projection.
///
/// Consumers that persist a score derived from a parse fold this into their
/// provenance, so a parser change invalidates those stored scores instead of
/// letting them be compared against freshly-parsed ones.
pub const SCORING_MODEL_VERSION: u16 = 1;

#[derive(Clone, Copy)]
pub(crate) struct AnalysisInputs<'a> {
    pub(crate) raw_input: &'a str,
    pub(crate) sanitized_input: &'a str,
    pub(crate) sanitize_hints: &'a [String],
    pub(crate) parser_version: &'static str,
    pub(crate) target: &'a ReleaseParseContext,
}

#[path = "lattice.rs"]
pub(crate) mod lattice;

pub(crate) fn analyze_inputs(inputs: AnalysisInputs<'_>) -> ReleaseParseAnalysis {
    let mut lexed = lex_lossless(inputs.sanitized_input);
    crate::convention::rewrite_tokens(&mut lexed.tokens);
    // A fused episode label (`EP01`, `S01EP01`, `EPISODE07`) is rewritten to the
    // canonical `E01` / `S01E01` shape before annotation so that every downstream
    // rule sees one uniform token. Only `Token::normalized` is touched; `raw` and
    // `span` keep pointing at the original text. Gated on the caller declaring a
    // series-ish facet: on movie and unknown targets `EP##` is far more often an
    // installment shorthand than an episode label. The rewrite is also held back
    // unless the canonical shape actually resolves to a standard episode, so a
    // trailing-garbage label (`EP01oops`) is left exactly as the lexer produced it
    // rather than reaching the title as `E01oops`.
    let mut rewrote_fused_label = false;
    if fused_episode_labels_enabled(inputs.target.facet_hint) {
        for token in &mut lexed.tokens {
            if let Some(rewritten) = defused_episode_label(&token.normalized)
                && parse_standard_episode_token(&rewritten).is_some()
            {
                token.normalized = rewritten;
                rewrote_fused_label = true;
            }
        }
    }
    // A standalone `[4K]` tag reads as the `2160P` it stands for when the name
    // carries no other resolution. Only `normalized` changes.
    let bracketed_4k_tag = bracketed_4k_resolution_tag(&lexed.tokens);
    if let Some(index) = bracketed_4k_tag {
        lexed.tokens[index].normalized = "2160P".to_string();
    }
    let mut context_index = build_context_index(inputs.target);
    context_index.written_season = name_writes_season(&lexed.tokens);
    let annotations = annotate_tokens(&lexed.tokens, &context_index);
    let alias_oracle = build_alias_oracle(&lexed.tokens, &context_index);
    let mut parse_hints = inputs.sanitize_hints.to_vec();
    parse_hints.extend(lexed.hints.clone());
    if rewrote_fused_label {
        parse_hints.push("lex:fused_episode_label".to_string());
    }
    if bracketed_4k_tag.is_some() {
        parse_hints.push("lex:bracketed_4k_resolution".to_string());
    }
    parse_hints.extend(alias_oracle.parse_hints.iter().cloned());
    if annotations.iter().any(|annotation| annotation.role_pruned) {
        parse_hints.push("annotation:role_pruned".to_string());
    }

    let mut candidates = {
        lattice::lattice_candidates(
            &lexed,
            &annotations,
            &context_index,
            &alias_oracle,
            inputs.raw_input,
            inputs.parser_version,
        )
    };
    for candidate in &mut candidates {
        if unknown_target_has_episodic_identity(candidate) {
            candidate.projected.disposition = ParseDisposition::Unparseable;
            candidate.projected.parse_confidence = 0.0;
            candidate.projected.ambiguity_margin = 0;
            candidate.projected.is_ambiguous = false;
        }
    }
    let best_candidate_index = {
        // Lattice candidates arrive sorted by exact path score; first maximum wins.
        (!candidates.is_empty()).then_some(0)
    };
    let mut ambiguity_margin = best_candidate_index.map_or_default(|best_index| {
        semantic_ambiguity_margin(&candidates, best_index, true.then_some(&lexed.tokens[..]))
    });
    let mut disposition = if candidates.is_empty() {
        ParseDisposition::Unparseable
    } else if ambiguity_margin < 8 {
        ParseDisposition::Ambiguous
    } else {
        ParseDisposition::Parsed
    };
    if best_candidate_index
        .and_then(|index| candidates.get(index))
        .is_some_and(unknown_target_has_episodic_identity)
    {
        disposition = ParseDisposition::Unparseable;
        ambiguity_margin = 0;
    }
    if matches!(disposition, ParseDisposition::Parsed)
        && best_candidate_index
            .and_then(|index| candidates.get(index))
            .is_some_and(|candidate| {
                single_episode_may_end_spaced_range(
                    &candidate.identity,
                    &lexed.tokens,
                    &annotations,
                )
            })
    {
        disposition = ParseDisposition::Ambiguous;
        ambiguity_margin = 0;
    }
    let is_ambiguous = matches!(disposition, ParseDisposition::Ambiguous);
    // Zones an ambiguous winner may safely treat as title text: the union over
    // every contender close enough to have caused the ambiguity. Tokens outside
    // this union are release metadata under *every* competing interpretation,
    // so extracting structure-independent facts from them cannot leak a title
    // word (issue #170).
    let ambiguous_title_zone_union =
        (ambiguity_margin < 8 && best_candidate_index.is_some()).then(|| {
            let best_score = best_candidate_index
                .and_then(|index| candidates.get(index))
                .map_or_default(|candidate| candidate.raw_score);
            candidates
                .iter()
                .filter(|candidate| candidate.raw_score >= best_score.saturating_sub(8))
                .flat_map(|candidate| {
                    candidate.zones.title_zones.iter().copied().chain(
                        candidate
                            .context_title_matches
                            .iter()
                            .map(|match_| match_.token_range),
                    )
                })
                .collect::<Vec<_>>()
        });

    if let Some(best_index) = best_candidate_index
        && let Some(best_candidate) = candidates.get_mut(best_index)
    {
        match disposition {
            ParseDisposition::Parsed => {
                let enrichment = enrich_candidate(&lexed.tokens, best_candidate, inputs.raw_input);
                best_candidate.projected =
                    project_final_metadata(best_candidate.projected.clone(), &enrichment);
                best_candidate.enrichment = Some(enrichment);
            }
            ParseDisposition::Ambiguous => {
                // Title, season and episode assignment stay unresolved on an
                // ambiguous winner, but the token-derived facts — languages,
                // codecs, HDR, proper/repack — read the same under every
                // competing interpretation. Enrich over the tokens outside the
                // contenders' combined title zones so a required-language rule
                // can still see `iTALiAN` on a parse whose numbering is
                // ambiguous (issue #170).
                if let Some(title_zone_union) = ambiguous_title_zone_union.as_ref() {
                    let mut scoped = best_candidate.clone();
                    scoped.zones.title_zones = title_zone_union.clone();
                    let enrichment = enrich_candidate(&lexed.tokens, &scoped, inputs.raw_input);
                    best_candidate.projected =
                        project_final_metadata(best_candidate.projected.clone(), &enrichment);
                    best_candidate.enrichment = Some(enrichment);
                }
                best_candidate.projected.missing_fields =
                    collect_missing_fields(&best_candidate.projected);
                best_candidate
                    .projected
                    .parse_hints
                    .push("enrichment:ambiguous_structure_independent".to_string());
            }
            ParseDisposition::Unparseable => {
                // A forced unresolved identity still has a deterministic token
                // scope. Keep the structure-independent facts that were safe
                // before disposition was tightened, while leaving identity,
                // score, and coverage unresolved.
                if let Some(title_zone_union) = ambiguous_title_zone_union.as_ref() {
                    let mut scoped = best_candidate.clone();
                    scoped.zones.title_zones = title_zone_union.clone();
                    let enrichment = enrich_candidate(&lexed.tokens, &scoped, inputs.raw_input);
                    best_candidate.projected =
                        project_final_metadata(best_candidate.projected.clone(), &enrichment);
                    best_candidate.enrichment = Some(enrichment);
                }
                best_candidate.projected.missing_fields =
                    collect_missing_fields(&best_candidate.projected);
                best_candidate
                    .projected
                    .parse_hints
                    .push("enrichment:unparseable_structure_independent".to_string());
            }
        }

        let mut technical_candidate = best_candidate.clone();
        if let Some(title_zone_union) = ambiguous_title_zone_union.as_ref() {
            technical_candidate.zones.title_zones = title_zone_union.clone();
        }
        let technical_recovery =
            recover_independent_technical_metadata(&lexed.tokens, &technical_candidate);
        apply_independent_technical_metadata(&mut best_candidate.projected, technical_recovery);
        // Resolve stereo claims once more against the same conservative title
        // union used for independent recovery, including conflicting evidence.
        let mut stereo_candidate = technical_candidate.clone();
        // A known alias can follow technical metadata without being selected by
        // the identity decode. It still cannot supply stereo claims.
        stereo_candidate.zones.title_zones.extend(
            alias_oracle
                .hits_at
                .iter()
                .flatten()
                .map(|hit| hit.token_range),
        );
        stereo_candidate
            .zones
            .title_zones
            .extend(stereo_interleaved_title_ranges(
                &lexed.tokens,
                &context_index,
                &alias_oracle,
            ));
        let stereo = crate::stereoscopy::analyze_candidate(&lexed.tokens, &stereo_candidate);
        best_candidate.projected.stereoscopy = stereo.metadata;
        best_candidate.metadata.stereoscopy = stereo.metadata;
        best_candidate.metadata.stereo_evidence = stereo.evidence.clone();
        best_candidate
            .projected
            .parse_hints
            .retain(|hint| !hint.starts_with("stereo:"));
        if let Some(enrichment) = best_candidate.enrichment.as_mut() {
            enrichment.stereoscopy = stereo.metadata;
            enrichment.stereo_evidence = stereo.evidence;
            enrichment
                .parse_hints
                .retain(|hint| !hint.starts_with("stereo:"));
            enrichment.parse_hints.extend(stereo.hints.iter().cloned());
        }
        for hint in stereo.hints {
            push_parse_hint(&mut best_candidate.projected.parse_hints, &hint);
        }
        if has_unresolved_pack_scope(&lexed.tokens, best_candidate, &alias_oracle) {
            push_parse_hint(
                &mut best_candidate.projected.parse_hints,
                "identity:unresolved_pack_scope",
            );
            push_parse_hint(&mut parse_hints, "identity:unresolved_pack_scope");
        }
        if matches!(disposition, ParseDisposition::Unparseable) {
            best_candidate.projected.parse_confidence = 0.0;
        }
        if let Some(season) = best_candidate
            .reasons
            .iter()
            .find(|reason| reason.code == lattice::CONV_SEASON_HINT_REASON)
            .and_then(|reason| reason.detail.clone())
        {
            // Convention branch: a season marker that may not number this
            // episode (a running count) stays in the title and travels here.
            let hint = format!("identity:season_hint:{season}");
            push_parse_hint(&mut best_candidate.projected.parse_hints, &hint);
            push_parse_hint(&mut parse_hints, &hint);
            if let Ok(number) = season.parse::<u32>()
                && let Some(episode) = best_candidate.projected.episode.as_mut()
                && episode.season_numbers.is_empty()
                && !episode.absolute_episode_numbers.is_empty()
            {
                episode.season_numbers = vec![number];
            }
        }
        // A running number with no season keeps the one season the name
        // writes elsewhere (`Title - 39~42 | Alias S2`).
        if let Some(episode) = best_candidate.projected.episode.as_mut()
            && episode.season.is_none()
            && episode.season_numbers.is_empty()
            && episode.episode_numbers.is_empty()
            && !episode.absolute_episode_numbers.is_empty()
            && let Some(season) = lattice::written_single_season(&lexed.tokens)
        {
            episode.season_numbers = vec![season];
        }
        // An episode range read with the default season 1 takes the one
        // season the name writes elsewhere (`S02.Volume.1.E28-33`).
        if let Some(episode) = best_candidate.projected.episode.as_mut()
            && episode.season == Some(1)
            && matches!(episode.season_numbers.as_slice(), [] | [1])
            && !episode.episode_numbers.is_empty()
            // `S01E42` writes its season 1; only a defaulted one is replaced.
            && !lexed.tokens.iter().any(|token| {
                token
                    .normalized
                    .strip_prefix('S')
                    .and_then(|rest| rest.split_once('E'))
                    .is_some_and(|(season, episode)| {
                        !episode.is_empty()
                            && episode.bytes().all(|b| b.is_ascii_digit())
                            && season.parse::<u32>().is_ok_and(|season| season == 1)
                    })
            })
            && let Some(season) = lattice::written_single_season(&lexed.tokens)
            && season != 1
        {
            episode.season = Some(season);
            if !episode.season_numbers.is_empty() {
                episode.season_numbers = vec![season];
            }
        }
        // `[Title S2][01-13]`: a run under one written season, read the way
        // the catalog's episode table fits it.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            catalog_season_run(episode, &context_index);
        }
        // `EP 01_51`, `01.~.64`, `1 to 51`: the run's last number.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            number_run_end(episode, &lexed.tokens, &context_index);
        }
        // `OVA 01-03`: a numbered special written as a range is those specials.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            special_range(episode, &lexed.tokens);
        }
        // `Title OVA 01-03`, `Title - 13 [OVA]`: the OVA's own number, on the absolute track.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            ova_number_absolute(episode, &lexed.tokens);
        }
        // `Title Vol. 1-8 Batch`, `[全1-51]`: a complete name's stray number.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            complete_stray_number(
                episode,
                &lexed.tokens,
                &context_index,
                inputs.sanitized_input,
            );
        }
        // `3rd season 01 a 12`: the ordinal season's episodes.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            ordinal_season_run(episode, &lexed.tokens, &context_index);
        }
        // `壹+贰 全50话`: seasons in CJK numerals with their stated episode count.
        // A read with no numbers at all has no episode yet; one is kept only when the rule reads.
        {
            let mut episode = best_candidate.projected.episode.clone().unwrap_or_default();
            cjk_numeral_season_list(&mut episode, &lexed.tokens, &context_index);
            if !episode.season_numbers.is_empty() {
                best_candidate.projected.episode = Some(episode);
            }
        }
        // `S1 + S2-S3`, `Seasons 1 - 16`, `[1、3季]`: every listed season.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            season_marker_list(episode, &lexed.tokens, &context_index);
        }
        // `Seizoen 07`, `4.ª Temporada`: the season number, not an episode.
        if let Some(episode) = best_candidate.projected.episode.as_mut() {
            season_word_number(episode, &lexed.tokens, &context_index);
        }
        // Convention path: a title that runs into language or edition words
        // written just before the year (`Title.GERMAN.2011`,
        // `Title.UNCUT.German.2010`) is also offered without them.
        if let Some(primary) = best_candidate.title_segments.first()
            && let Some(cut) =
                lattice::metadata_tail_start(&lexed.tokens, primary.token_start, primary.token_end)
        {
            let variant = lexed.tokens[primary.token_start..cut]
                .iter()
                .map(|token| token.normalized.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let variants = &mut best_candidate.projected.normalized_title_variants;
            if !variant.is_empty() && !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                variants.push(variant);
            }
        }
        // Convention path: `[Group] A1 (A2) (Season 01)`: a parenthesis of
        // plain words right after the title is a second name; it is offered on
        // its own and joined to the title.
        if let Some(primary) = best_candidate.title_segments.first() {
            let tokens = &lexed.tokens;
            let start = primary.token_end;
            let plain = |t: &Token| {
                t.normalized.chars().all(char::is_alphanumeric)
                    && t.normalized.chars().any(char::is_alphabetic)
                    && !crate::lattice_attrs::words::is_technical_word(t.normalized.as_str())
                    && crate::lattice_attrs::words::language_word(t.normalized.as_str()).is_none()
                    && !crate::convention::titles::season_word(t.normalized.as_str())
                    && crate::lattice_attrs::words::marker(t.normalized.as_str()).is_none()
                    && !matches!(
                        t.normalized.as_str(),
                        "TV" | "OVA"
                            | "ONA"
                            | "OAD"
                            | "MOVIE"
                            | "SPECIAL"
                            | "SPECIALS"
                            | "BATCH"
                            | "WEEKLY"
                            | "COMPLETE"
                            | "UNCUT"
                            | "UNCENSORED"
                            | "REMAKE"
                    )
            };
            let mut end = start;
            if tokens
                .get(start)
                .is_some_and(|t| t.separator_before == SeparatorKind::OpenParen)
            {
                while end < tokens.len() && end - start < 6 && plain(&tokens[end]) {
                    end += 1;
                    if tokens[end - 1].separator_after == SeparatorKind::CloseParen {
                        break;
                    }
                }
            }
            let closed = end > start
                && tokens[end - 1].separator_after == SeparatorKind::CloseParen
                && tokens[start + 1..end]
                    .iter()
                    .all(|t| t.separator_before != SeparatorKind::OpenParen);
            if closed {
                let join = |range: std::ops::Range<usize>| {
                    tokens[range]
                        .iter()
                        .map(|token| token.normalized.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let variants = &mut best_candidate.projected.normalized_title_variants;
                for variant in [join(start..end), join(primary.token_start..end)] {
                    if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                        variants.push(variant);
                    }
                }
            }
        }
        // Convention path: a name with no numbering whose title runs into a
        // spaced ` - Subtitle` of plain words up to the tags (`[Group] Title
        // - Subtitle [720p]`) is also offered with the subtitle.
        if best_candidate.projected.episode.is_none()
            && let Some(primary) = best_candidate.title_segments.first()
        {
            let tokens = &lexed.tokens;
            let mut end = primary.token_end;
            let mut dashes = 0;
            while end < tokens.len()
                && tokens[end].bracket_depth == 0
                && tokens[end].normalized.chars().all(char::is_alphanumeric)
                && tokens[end].normalized.chars().any(char::is_alphabetic)
                && !crate::lattice_attrs::words::is_technical_word(tokens[end].normalized.as_str())
            {
                if tokens[end].separator_before == SeparatorKind::Hyphen {
                    if !tokens[end].separator_before_has_space {
                        break;
                    }
                    dashes += 1;
                    if dashes > 1 {
                        break;
                    }
                }
                end += 1;
            }
            let closed = dashes == 1
                && end - primary.token_end <= 6
                && tokens.get(end).is_none_or(|next| next.bracket_depth > 0);
            if closed {
                let variant = tokens[primary.token_start..end]
                    .iter()
                    .map(|token| token.normalized.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                let variants = &mut best_candidate.projected.normalized_title_variants;
                if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                    variants.push(variant);
                }
            }
        }
        // Convention path: a held title span that runs across a slash
        // (`-piece-/Copperline Piece`) or a lone symbol (`Title ❄️ ネイティブ`)
        // names two titles; each side is also held on its own.
        {
            let tokens = &lexed.tokens;
            let symbol = |t: &Token| !t.normalized.chars().any(char::is_alphanumeric);
            let mut pieces: Vec<(usize, usize)> = Vec::new();
            // `Copper★Stars`: words glued by a symbol with no space are one
            // word run, so a held span cut inside it is also held whole.
            let glued = |k: usize| {
                k < tokens.len()
                    && tokens[k].separator_before == SeparatorKind::Other
                    && !tokens[k].separator_before_has_space
                    && k > 0
                    && tokens[k].bracket_depth == tokens[k - 1].bracket_depth
                    && tokens[k].normalized.chars().any(char::is_alphanumeric)
                    && tokens[k - 1].normalized.chars().any(char::is_alphanumeric)
            };
            for segment in &best_candidate.title_segments {
                let (mut start, mut end) = (segment.token_start, segment.token_end);
                while glued(end) {
                    end += 1;
                }
                while start > 0 && glued(start) {
                    start -= 1;
                }
                if (start, end) != (segment.token_start, segment.token_end) {
                    pieces.push((start, end));
                }
            }
            for segment in &best_candidate.title_segments {
                #[allow(clippy::needless_range_loop)]
                for cut in segment.token_start + 1..segment.token_end {
                    if tokens[cut].separator_before == SeparatorKind::Slash {
                        pieces.push((cut, segment.token_end));
                    } else if symbol(&tokens[cut]) && cut + 1 < segment.token_end {
                        pieces.push((segment.token_start, cut));
                        pieces.push((cut + 1, segment.token_end));
                    }
                }
            }
            for (start, end) in pieces {
                let indices: Vec<usize> = (start..end).filter(|i| !symbol(&tokens[*i])).collect();
                if indices.is_empty()
                    || !indices
                        .iter()
                        .any(|i| tokens[*i].normalized.chars().any(char::is_alphabetic))
                {
                    continue;
                }
                let variant = indices
                    .iter()
                    .map(|i| tokens[*i].normalized.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                if !best_candidate
                    .title_segments
                    .iter()
                    .any(|segment| segment.normalized.eq_ignore_ascii_case(&variant))
                {
                    best_candidate.title_segments.push(TitleSegment {
                        kind: TitleSegmentKind::ObservedAlternate,
                        token_start: start,
                        token_end: end,
                        raw: render_token_indices(tokens, &indices),
                        normalized: variant.clone(),
                    });
                }
                let variants = &mut best_candidate.projected.normalized_title_variants;
                if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                    variants.push(variant);
                }
            }
        }
        // Convention path: a held title that ends in a part count and a pack
        // word (`Title Part 2 Batch`, `Название Часть 2`) is also held without
        // them: the part is numbering, the pack word a release word.
        {
            let tokens = &lexed.tokens;
            let mut cuts: Vec<(usize, usize)> = Vec::new();
            for segment in &best_candidate.title_segments {
                let mut end = segment.token_end;
                if end > segment.token_start
                    && matches!(tokens[end - 1].normalized.as_str(), "BATCH" | "COMPLETE")
                {
                    end -= 1;
                }
                if end >= segment.token_start + 3
                    && tokens[end - 1].normalized.len() <= 2
                    && tokens[end - 1]
                        .normalized
                        .bytes()
                        .all(|b| b.is_ascii_digit())
                    && matches!(
                        tokens[end - 2].normalized.as_str(),
                        "PART" | "ЧАСТЬ" | "COUR"
                    )
                {
                    cuts.push((segment.token_start, end - 2));
                }
            }
            for (start, end) in cuts {
                let indices: Vec<usize> = (start..end).collect();
                let variant = tokens[start..end]
                    .iter()
                    .map(|token| token.normalized.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                if !best_candidate
                    .title_segments
                    .iter()
                    .any(|segment| segment.normalized.eq_ignore_ascii_case(&variant))
                {
                    best_candidate.title_segments.push(TitleSegment {
                        kind: TitleSegmentKind::ObservedAlternate,
                        token_start: start,
                        token_end: end,
                        raw: render_token_indices(tokens, &indices),
                        normalized: variant.clone(),
                    });
                }
                let variants = &mut best_candidate.projected.normalized_title_variants;
                if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                    variants.push(variant);
                }
            }
        }
        // Convention path: a title followed by a special word (`Title OVA -
        // 01~02`) is also offered with it, for a catalog that holds the
        // specials as a title of their own.
        if let Some(primary) = best_candidate.title_segments.first()
            && let Some(word) = lexed.tokens.get(primary.token_end)
            && matches!(word.normalized.as_str(), "OVA" | "OAD" | "ONA" | "OVAS")
            && word.bracket_depth == lexed.tokens[primary.token_end - 1].bracket_depth
        {
            let tokens = &lexed.tokens;
            let (start, end) = (primary.token_start, primary.token_end + 1);
            let indices: Vec<usize> = (start..end).collect();
            let variant = tokens[start..end]
                .iter()
                .map(|token| token.normalized.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            if !best_candidate
                .title_segments
                .iter()
                .any(|segment| segment.normalized.eq_ignore_ascii_case(&variant))
            {
                best_candidate.title_segments.push(TitleSegment {
                    kind: TitleSegmentKind::ObservedAlternate,
                    token_start: start,
                    token_end: end,
                    raw: render_token_indices(tokens, &indices),
                    normalized: variant.clone(),
                });
            }
            let variants = &mut best_candidate.projected.normalized_title_variants;
            if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                variants.push(variant);
            }
        }
        // Convention path: `[Native 第二季/Latin Title II]`: the title written
        // after the slash that follows a season word is the same title in
        // another script, so it is held as an alternate without its count.
        if let Some(primary) = best_candidate.title_segments.first()
            && let Some(season) = lexed.tokens.get(primary.token_end)
            && season.normalized.starts_with('第')
            && (season.normalized.ends_with('季')
                || season.normalized.ends_with('期')
                || season.normalized.ends_with('部'))
            && let Some(first) = lexed.tokens.get(primary.token_end + 1)
            && first.separator_before == SeparatorKind::Slash
            && first.group_id.is_some()
            && first.group_id == season.group_id
        {
            let tokens = &lexed.tokens;
            let start = primary.token_end + 1;
            let mut end = start;
            while end < tokens.len()
                && tokens[end].group_id == first.group_id
                && tokens[end]
                    .normalized
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric())
                && (end == start
                    || matches!(
                        tokens[end].separator_before,
                        SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                    ))
            {
                end += 1;
            }
            let group_closed = tokens
                .get(end)
                .is_none_or(|next| next.group_id != first.group_id);
            let roman = |text: &str| {
                matches!(
                    text,
                    "II" | "III" | "IV" | "V" | "VI" | "VII" | "VIII" | "IX" | "X"
                )
            };
            let mut cut = end;
            if cut > start + 1
                && (roman(tokens[cut - 1].normalized.as_str())
                    || tokens[cut - 1]
                        .normalized
                        .bytes()
                        .all(|b| b.is_ascii_digit()))
            {
                cut -= 1;
            }
            if group_closed
                && cut > start
                && tokens[start..cut]
                    .iter()
                    .all(|t| t.normalized.chars().any(|c| c.is_ascii_alphabetic()))
            {
                let indices: Vec<usize> = (start..cut).collect();
                let variant = tokens[start..cut]
                    .iter()
                    .map(|token| token.normalized.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                if !best_candidate
                    .title_segments
                    .iter()
                    .any(|segment| segment.normalized.eq_ignore_ascii_case(&variant))
                {
                    best_candidate.title_segments.push(TitleSegment {
                        kind: TitleSegmentKind::ObservedAlternate,
                        token_start: start,
                        token_end: cut,
                        raw: render_token_indices(tokens, &indices),
                        normalized: variant.clone(),
                    });
                }
                let variants = &mut best_candidate.projected.normalized_title_variants;
                if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                    variants.push(variant);
                }
            }
        }
        // Convention path: one language word between the title and the year
        // (`Title.English.2003`) may be the title's own last word, so the title
        // is also offered with it.
        if best_candidate.projected.year.is_some()
            && let Some(primary) = best_candidate.title_segments.first()
            && let Some(word) = lexed.tokens.get(primary.token_end)
            && crate::lattice_attrs::words::language_word(word.normalized.as_str()).is_some()
            && lexed
                .tokens
                .get(primary.token_end + 1)
                .and_then(|t| t.normalized.parse::<i32>().ok())
                .is_some_and(|year| Some(year) == best_candidate.projected.year)
        {
            let variant = lexed.tokens[primary.token_start..=primary.token_end]
                .iter()
                .map(|token| token.normalized.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let variants = &mut best_candidate.projected.normalized_title_variants;
            if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                variants.push(variant);
            }
        }
        // Convention path: a title that ends in a season label (`Title Final
        // Season`, `Title The Final Season`) is also offered without it, so
        // the catalog decides between a title of that name and a season of
        // the shorter one.
        {
            let shortened: Vec<(usize, usize)> = best_candidate
                .title_segments
                .iter()
                .filter(|segment| {
                    segment.token_end > segment.token_start + 1
                        && lexed.tokens[segment.token_end - 1].normalized == "FINAL"
                        && lexed
                            .tokens
                            .get(segment.token_end)
                            .is_some_and(|t| matches!(t.normalized.as_str(), "SEASON" | "SEASONS"))
                })
                .map(|segment| {
                    let mut end = segment.token_end - 1;
                    if end > segment.token_start + 1 && lexed.tokens[end - 1].normalized == "THE" {
                        end -= 1;
                    }
                    (segment.token_start, end)
                })
                .collect();
            for (start, end) in shortened {
                let indices: Vec<usize> = (start..end).collect();
                let variant = lexed.tokens[start..end]
                    .iter()
                    .map(|token| token.normalized.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                if variant.is_empty() {
                    continue;
                }
                // The shorter form is also held as an alternate title
                // segment, so a reader that keys on segments sees it too.
                if !best_candidate
                    .title_segments
                    .iter()
                    .any(|segment| segment.normalized.eq_ignore_ascii_case(&variant))
                {
                    best_candidate.title_segments.push(TitleSegment {
                        kind: TitleSegmentKind::ObservedAlternate,
                        token_start: start,
                        token_end: end,
                        raw: render_token_indices(&lexed.tokens, &indices),
                        normalized: variant.clone(),
                    });
                }
                let variants = &mut best_candidate.projected.normalized_title_variants;
                if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                    variants.push(variant);
                }
            }
        }
        if crate::convention::active_branch() == Some(crate::convention::Branch::CjkFansub)
            && best_candidate
                .raw_evidence
                .iter()
                .any(|e| e.starts_with("conv:cjk_numbering"))
            && let Some(marker) = crate::convention::cjk::season_marker()
            && let Some(primary) = best_candidate.title_segments.first()
            && primary.token_end == marker
            && let Some(marker_token) = lexed.tokens.get(marker)
        {
            // Convention branch: the season marker the reading took from right
            // after the title stays available for title matching
            // (`Title 第二季`), as the general title keeps it.
            let variant = format!("{} {}", primary.normalized, marker_token.normalized);
            let variants = &mut best_candidate.projected.normalized_title_variants;
            if !variants.iter().any(|v| v.eq_ignore_ascii_case(&variant)) {
                variants.push(variant);
            }
        }
        if crate::convention::active_branch() == Some(crate::convention::Branch::CjkFansub)
            && best_candidate
                .raw_evidence
                .iter()
                .any(|e| e.starts_with("conv:cjk_numbering"))
        {
            // Convention branch: the year the season-and-episode reading spanned
            // over, and the running total its one episode field carried.
            if best_candidate.projected.year.is_none()
                && let Some(index) = crate::convention::cjk::span_year()
                && let Some(token) = lexed.tokens.get(index)
                && let Ok(year) = token.normalized.parse::<i32>()
            {
                best_candidate.projected.year = Some(year);
            }
        }
        {
            // Experimental lattice attribute pass (source, languages, edition,
            // revision) over the same conservative title zones.
            let zones = best_candidate.zones.clone();
            let matches = best_candidate.context_title_matches.clone();
            crate::lattice_attrs::refine(
                &lexed.tokens,
                &zones,
                &matches,
                &mut best_candidate.projected,
            );
        }
        best_candidate.projected.missing_fields = collect_missing_fields(&best_candidate.projected);
        best_candidate.projected.ambiguity_margin = ambiguity_margin;
        best_candidate.projected.is_ambiguous = is_ambiguous;
        best_candidate.projected.disposition = disposition;
        best_candidate.projected.scoring_model_version = SCORING_MODEL_VERSION;
    }

    ReleaseParseAnalysis {
        raw_input: inputs.raw_input.to_string(),
        sanitized_input: inputs.sanitized_input.to_string(),
        parse_hints,
        tokens: lexed.tokens,
        annotations,
        cst: lexed.cst,
        candidates,
        best_candidate_index,
        parser_version: inputs.parser_version,
        scoring_model_version: SCORING_MODEL_VERSION,
        ambiguity_margin,
        is_ambiguous,
        disposition,
    }
}

#[derive(Default)]
struct IndependentTechnicalMetadata {
    quality: Option<String>,
    quality_conflicts: bool,
    source: Option<ReleaseSource>,
    source_conflicts: bool,
    video_codec: Option<VideoCodec>,
    video_codec_conflicts: bool,
    is_10bit: bool,
    bit_depth_conflicts: bool,
}

/// A single standard episode read from `S01E01 - 12 [Batch]`, where the spaced
/// bare number could also end a range. The strict reading keeps the single
/// episode, but the parse cannot tell the two apart, so it is ambiguous.
///
/// Only a forward endpoint that ends its segment counts: one followed by
/// nothing, a bracket, technical metadata, or only a file extension. A following word or
/// hyphenated segment (`S01E05 - 12 Angry Men`, `S02E01 - 083 - Title`) reads
/// as an episode title or an absolute slot, not a range end.
fn single_episode_may_end_spaced_range(
    identity: &ReleaseIdentity,
    tokens: &[Token],
    annotations: &[TokenAnnotations],
) -> bool {
    let ReleaseIdentity::StandardEpisodeIdentity {
        season,
        episode_numbers,
    } = identity
    else {
        return false;
    };
    let [start] = episode_numbers.as_slice() else {
        return false;
    };
    tokens.iter().enumerate().any(|(index, token)| {
        parse_standard_episode_token(&token.normalized).is_some_and(|(token_season, episodes)| {
            token_season == *season && episodes.as_slice() == [*start]
        }) && spaced_bare_range_end_at(tokens, annotations, index + 1, *start)
    })
}

fn spaced_bare_range_end_at(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    index: usize,
    start: u32,
) -> bool {
    let Some(next) = tokens.get(index) else {
        return false;
    };
    if next.separator_before != SeparatorKind::Hyphen || !next.separator_before_has_space {
        return false;
    }
    let endpoint = split_episode_revision(&next.normalized)
        .map_or(next.normalized.as_str(), |(episode, _)| episode);
    if endpoint.is_empty() || !endpoint.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Ok(end) = endpoint.parse::<u32>() else {
        return false;
    };
    let year_like = start < 1000 && endpoint.len() == 4 && (1900..=2099).contains(&end);
    if end <= start || end - start > 999 || year_like {
        return false;
    }
    let Some(after) = tokens.get(index + 1) else {
        return true;
    };
    matches!(
        next.separator_after,
        SeparatorKind::CloseBracket | SeparatorKind::CloseParen | SeparatorKind::CloseBrace
    ) || matches!(
        after.separator_before,
        SeparatorKind::OpenBracket | SeparatorKind::OpenParen | SeparatorKind::OpenBrace
    ) || annotations
        .get(index + 1)
        .is_some_and(|annotation| is_strong_anchor(annotation.primary_role))
        || (index + 2 == tokens.len()
            && after.separator_before == SeparatorKind::Dot
            && matches!(
                after.normalized.as_str(),
                "MKV" | "MP4" | "AVI" | "M4V" | "WEBM"
            ))
}

fn unknown_target_has_episodic_identity(candidate: &ReleaseParseCandidate) -> bool {
    if !matches!(candidate.identity, ReleaseIdentity::Unknown) {
        return false;
    }
    matches!(
        candidate.family,
        ParseFamily::StandardEpisode
            | ParseFamily::DailyEpisode
            | ParseFamily::AnimeAbsolute
            | ParseFamily::SeasonPack
            | ParseFamily::EpisodeRangePack
            | ParseFamily::Special
    )
}

fn recover_independent_technical_metadata(
    tokens: &[Token],
    candidate: &ReleaseParseCandidate,
) -> IndependentTechnicalMetadata {
    let mut qualities = Vec::new();
    let mut sources = Vec::new();
    let mut codecs = Vec::new();
    let mut is_10bit = false;
    let mut has_explicit_8bit = false;
    let last_protected_title = protected_title_end(candidate);

    for (index, token) in tokens.iter().enumerate() {
        if !technical_recovery_token(candidate, index, token, last_protected_title) {
            continue;
        }
        let normalized = token.normalized.as_str();
        let compound = detect_compound_metadata(normalized);
        let bd_resolution = normalized
            .strip_prefix("BD")
            .and_then(parse_resolution_quality_token);
        if let Some(quality) = parse_resolution_quality_token(normalized)
            .or_else(|| bd_resolution.clone())
            .or_else(|| {
                (compound.source.is_some() || compound.video_codec.is_some())
                    .then(|| compound.quality.clone())
                    .flatten()
            })
        {
            push_distinct(&mut qualities, quality);
        }
        // `WEB-Rip` lexes as two tokens; bare `WEB` alone would read as WEB-DL.
        let web_rip = normalized == "WEB"
            && tokens.get(index + 1).is_some_and(|next| {
                next.separator_before == SeparatorKind::Hyphen && next.normalized == "RIP"
            });
        if let Some(source) = normalize_source_token(if web_rip { "WEBRIP" } else { normalized })
            .or_else(|| {
                bd_resolution
                    .as_ref()
                    .and_then(|_| normalize_source_token("BD"))
            })
            .or_else(|| {
                (compound.quality.is_some() || compound.video_codec.is_some())
                    .then_some(compound.source)
                    .flatten()
            })
        {
            push_distinct(&mut sources, source.to_string());
        }
        let split_codec = tokens.get(index + 1).and_then(|next| {
            (same_technical_scope(token, next)
                && technical_recovery_token(candidate, index + 1, next, last_protected_title))
            .then(|| parse_split_video_codec(normalized, Some(next.normalized.as_str())))
            .flatten()
            .and_then(VideoCodec::parse)
        });
        if let Some(codec) = compound
            .video_codec
            .and_then(VideoCodec::parse)
            .or(split_codec)
            && !codecs.contains(&codec)
        {
            codecs.push(codec);
        }
        is_10bit |= matches!(token.normalized.as_str(), "10BIT" | "10BITS")
            || (token.normalized == "10"
                && tokens.get(index + 1).is_some_and(|next| {
                    matches!(next.normalized.as_str(), "BIT" | "BITS")
                        && same_technical_scope(token, next)
                        && technical_recovery_token(
                            candidate,
                            index + 1,
                            next,
                            last_protected_title,
                        )
                }));
        has_explicit_8bit |= matches!(token.normalized.as_str(), "8BIT" | "8BITS")
            || (token.normalized == "8"
                && tokens.get(index + 1).is_some_and(|next| {
                    matches!(next.normalized.as_str(), "BIT" | "BITS")
                        && same_technical_scope(token, next)
                        && technical_recovery_token(
                            candidate,
                            index + 1,
                            next,
                            last_protected_title,
                        )
                }));
    }

    IndependentTechnicalMetadata {
        quality_conflicts: qualities.len() > 1,
        quality: (qualities.len() == 1).then(|| qualities.remove(0)),
        source_conflicts: sources.len() > 1,
        source: (sources.len() == 1)
            .then(|| ReleaseSource::parse(&sources[0]))
            .flatten(),
        video_codec_conflicts: codecs.len() > 1,
        video_codec: (codecs.len() == 1).then(|| codecs.remove(0)),
        is_10bit: is_10bit && !has_explicit_8bit,
        bit_depth_conflicts: is_10bit && has_explicit_8bit,
    }
}

#[cfg(test)]
mod independent_technical_metadata_tests {
    use super::*;
    use crate::{ContextFacetHint, ContextTitle, ReleaseParseContext, analyze_release_for_target};

    #[test]
    fn byte_part_search_agrees_with_str_search() {
        let tokens = [
            "",
            "D",
            "DD+",
            "AC-3",
            "XVID",
            "1080P",
            "720P+1080P",
            "2160",
            "HÉVC",
            "全系列",
        ];
        let needles = [
            "", "D", "DD+", "AC-3", "XVID", "1080", "720", "HEVC", "É", "系列", "8640",
        ];
        for token in tokens {
            for needle in needles {
                assert_eq!(
                    has_part(token, needle),
                    token.contains(needle),
                    "{token} {needle}"
                );
                assert_eq!(
                    find_part(token, needle),
                    token.find(needle),
                    "{token} {needle}"
                );
            }
        }
        for ((text, resolution), expected) in COMPOUND_RESOLUTION_TEXT
            .into_iter()
            .zip(COMPOUND_RESOLUTIONS)
        {
            assert_eq!(resolution, expected);
            assert_eq!(text, expected.to_string());
        }
    }

    #[test]
    fn ukrainian_language_tokens_are_language_metadata_but_uk_is_not() {
        for token in ["UKR", "UKRAINIAN", "UKRDUB", "DUBUKR", "UKRSUB"] {
            assert!(is_explicit_language_metadata_token(token), "{token}");
        }
        for token in ["UK", "UKDUB", "UKSUB"] {
            assert!(!is_explicit_language_metadata_token(token), "{token}");
        }
    }

    #[test]
    fn protected_title_span_blocks_fused_bd_resolution_recovery() {
        // `detect_compound_quality` intentionally predates independent recovery
        // and classifies embedded resolution substrings in beam parsing. Test
        // the new recovery contract directly so that legacy beam behavior is
        // not broadened or rewritten for this edge case.
        let input = "Known Anime [BD720p]";
        let context = ReleaseParseContext {
            facet_hint: ContextFacetHint::Anime,
            title: ContextTitle {
                name: "Known Anime".to_string(),
            },
            aliases: Vec::new(),
            known_years: Vec::new(),
            imdb_ids: Vec::new(),
            episodes: Vec::new(),
        };
        let lexed = lex_lossless(input);
        let technical_index = lexed
            .tokens
            .iter()
            .position(|token| token.normalized == "BD720P")
            .expect("BD720p token");
        let mut candidate = analyze_release_for_target(input, &context)
            .best_candidate()
            .expect("candidate")
            .clone();
        candidate.zones.title_zones = vec![TokenRange {
            start_token: technical_index,
            end_token: technical_index + 1,
        }];

        let recovered = recover_independent_technical_metadata(&lexed.tokens, &candidate);
        assert!(recovered.quality.is_none());
        assert!(recovered.source.is_none());
        assert!(recovered.video_codec.is_none());
        assert!(!recovered.is_10bit);
    }
}

fn apply_independent_technical_metadata(
    projected: &mut ParsedReleaseMetadata,
    recovered: IndependentTechnicalMetadata,
) {
    if recovered.quality_conflicts {
        projected.quality = None;
    } else if projected.quality.is_none() {
        projected.quality = recovered.quality;
    }
    if recovered.source_conflicts {
        projected.source = None;
    } else if projected.source.is_none() {
        projected.source = recovered.source;
    }
    if recovered.video_codec_conflicts {
        projected.video_codec = None;
    } else if projected.video_codec.is_none() {
        projected.video_codec = recovered.video_codec;
    }
    if recovered.bit_depth_conflicts {
        projected.is_10bit = false;
    } else {
        projected.is_10bit |= recovered.is_10bit;
    }
}

fn has_unresolved_pack_scope(
    tokens: &[Token],
    candidate: &ReleaseParseCandidate,
    alias_oracle: &AliasOracle,
) -> bool {
    let contradictory_whole_series_extras = candidate
        .projected
        .parse_hints
        .iter()
        .any(|hint| hint == "identity:contradictory_whole_series_extras_scope");
    if !contradictory_whole_series_extras
        && matches!(
            candidate.identity,
            ReleaseIdentity::SpecialIdentity {
                special_kind: ParsedSpecialKind::Ova,
                season_hint: None,
                episode_hint: None,
            }
        )
    {
        return false;
    }
    let visible = tokens
        .iter()
        .enumerate()
        .filter(|(index, _)| !protected_title_token(candidate, *index))
        .map(|(index, token)| (index, token.normalized.as_str()))
        .collect::<Vec<_>>();
    let complete_pack = visible.array_windows::<2>().any(|pair| {
        pair[1].0 == pair[0].0 + 1
            && pair[0].1 == "COMPLETE"
            && matches!(
                pair[1].1,
                "BATCH" | "COLLECTION" | "PACK" | "SERIES" | "SEASONS"
            )
    });
    let counted_seasons = visible.array_windows::<2>().any(|pair| {
        pair[1].0 == pair[0].0 + 1
            && pair[0]
                .1
                .chars()
                .all(|character| character.is_ascii_digit())
            && (pair[1].1 == "SEASONS" || pair[1].1.starts_with("SEASONS+"))
    });
    let bare_unknown_pack = unknown_target_has_episodic_identity(candidate)
        && visible
            .iter()
            .any(|(_, token)| matches!(*token, "BATCH" | "COLLECTION" | "PACK"));
    let oversized_season_range = candidate
        .projected
        .parse_hints
        .iter()
        .any(|hint| hint == "identity:oversized_season_range_scope");
    let mixed_season_scope = candidate
        .projected
        .parse_hints
        .iter()
        .any(|hint| hint == "identity:unresolved_mixed_pack_scope");
    // Explicit scope that could not be attached is not an unrestricted range.
    // Keep its bounds for diagnostics, but require manual coverage resolution.
    let unattached_season_scope =
        matches!(
            candidate.identity,
            ReleaseIdentity::RangePackIdentity { season: None, .. }
        ) && candidate.projected.episode.as_ref().is_some_and(|episode| {
            episode.season_numbers.is_empty()
                || candidate
                    .projected
                    .parse_hints
                    .iter()
                    .any(|hint| hint == "lattice:range_with_multi_season_scope")
        }) && visible.iter().any(|(index, token)| {
            if *token != "SEASONS" {
                return false;
            }
            let Some(scope) = parse_numbered_season_scope_at(tokens, *index) else {
                return false;
            };
            let Some(start) = index.checked_sub(2) else {
                return false;
            };
            let Some(range) = parse_direct_bounded_global_range_at(tokens, start) else {
                return false;
            };
            if candidate.identity
                != (ReleaseIdentity::RangePackIdentity {
                    season: None,
                    range_start: range.range_start,
                    range_end: range.range_end,
                })
            {
                return false;
            }
            let end = scope.consumed.iter().max().copied().unwrap_or(*index) + 1;
            !alias_oracle
                .hits_at
                .iter()
                .take(index + 1)
                .flatten()
                .any(|hit| {
                    hit.token_range.start_token <= *index
                        && hit.token_range.end_token >= end
                        && matches!(
                            hit.evidence,
                            AliasEvidenceKind::CanonicalTitle | AliasEvidenceKind::TitleAlias
                        )
                })
        });
    if !(complete_pack
        || counted_seasons
        || bare_unknown_pack
        || oversized_season_range
        || mixed_season_scope
        || unattached_season_scope
        || contradictory_whole_series_extras)
    {
        return false;
    }
    let has_supported_coverage = match &candidate.identity {
        ReleaseIdentity::StandardEpisodeIdentity { .. }
        | ReleaseIdentity::DailyIdentity { .. }
        | ReleaseIdentity::AbsoluteIdentity { .. } => true,
        ReleaseIdentity::SeasonPackIdentity {
            seasons,
            is_series_pack,
            ..
        } => !seasons.is_empty() || *is_series_pack,
        ReleaseIdentity::RangePackIdentity { .. } => true,
        _ => false,
    };
    contradictory_whole_series_extras
        || oversized_season_range
        || mixed_season_scope
        || unattached_season_scope
        || !has_supported_coverage
}

fn stereo_interleaved_title_ranges(
    tokens: &[Token],
    context: &ContextIndex,
    oracle: &AliasOracle,
) -> Vec<TokenRange> {
    let mut ranges = Vec::new();
    // A display name may insert one complete parenthesized known alias inside
    // the canonical title: `Title (Alias) 3D`. Only exact title words with that
    // bounded, known insertion receive protection; arbitrary gaps do not.
    for alias in &context.aliases {
        if !alias
            .tokens
            .iter()
            .any(|token| matches!(token.as_str(), "3D" | "2D"))
        {
            continue;
        }
        for start in 0..tokens.len() {
            let mut cursor = start;
            let mut matched = 0;
            let mut skipped = false;
            while matched < alias.tokens.len() && cursor < tokens.len() {
                if tokens[cursor].normalized == alias.tokens[matched] {
                    matched += 1;
                    cursor += 1;
                } else if matched > 0 && !skipped && tokens[cursor].bracket_depth > 0 {
                    let hit = oracle
                        .hits_at
                        .get(cursor)
                        .into_iter()
                        .flatten()
                        .find(|hit| {
                            hit.evidence == AliasEvidenceKind::TitleAlias
                                && !range_is_embedded_in_larger_group(tokens, hit.token_range)
                        });
                    let Some(hit) = hit else {
                        break;
                    };
                    cursor = hit.token_range.end_token;
                    skipped = true;
                } else {
                    break;
                }
            }
            if skipped && matched == alias.tokens.len() {
                ranges.push(TokenRange::new(start, cursor));
            }
        }
    }
    ranges
}

pub(crate) fn protected_title_end(candidate: &ReleaseParseCandidate) -> Option<usize> {
    candidate
        .zones
        .title_zones
        .iter()
        .map(|range| range.end_token)
        .chain(
            candidate
                .context_title_matches
                .iter()
                .map(|match_| match_.token_range.end_token),
        )
        .chain(
            candidate
                .title_segments
                .iter()
                .filter(|segment| {
                    segment.kind == TitleSegmentKind::ContextMatchedAlias
                        && segment.token_end.saturating_sub(segment.token_start) > 1
                })
                .map(|segment| segment.token_end),
        )
        .max()
}

pub(crate) fn technical_recovery_token(
    candidate: &ReleaseParseCandidate,
    index: usize,
    token: &Token,
    last_protected_title: Option<usize>,
) -> bool {
    !protected_title_token(candidate, index)
        && (token.bracket_depth > 0 || last_protected_title.is_some_and(|end| index >= end))
}

fn protected_title_token(candidate: &ReleaseParseCandidate, index: usize) -> bool {
    candidate
        .zones
        .title_zones
        .iter()
        .any(|range| index >= range.start_token && index < range.end_token)
        || candidate.context_title_matches.iter().any(|match_| {
            index >= match_.token_range.start_token && index < match_.token_range.end_token
        })
        || candidate.title_segments.iter().any(|segment| {
            segment.kind == TitleSegmentKind::ContextMatchedAlias
                && segment.token_end.saturating_sub(segment.token_start) > 1
                && index >= segment.token_start
                && index < segment.token_end
        })
        || candidate
            .zones
            .release_group_span
            .is_some_and(|range| index >= range.start_token && index < range.end_token)
}

fn same_technical_scope(left: &Token, right: &Token) -> bool {
    left.group_id == right.group_id && left.bracket_depth == right.bracket_depth
}

fn push_distinct(values: &mut Vec<String>, value: String) {
    if !values.iter().any(|existing| existing == &value) {
        values.push(value);
    }
}

fn push_parse_hint(hints: &mut Vec<String>, hint: &str) {
    if !hints.iter().any(|existing| existing == hint) {
        hints.push(hint.to_string());
    }
}

#[derive(Clone, Debug)]
struct AliasEntry {
    tokens: Vec<String>,
    raw: String,
    code: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum AliasEvidenceKind {
    CanonicalTitle,
    TitleAlias,
    EpisodeTitle,
}

impl AliasEvidenceKind {
    fn code(self) -> &'static str {
        match self {
            Self::CanonicalTitle => "context:title_canonical_hit",
            Self::TitleAlias => "context:title_alias_hit",
            Self::EpisodeTitle => "context:episode_title_hit",
        }
    }

    fn score_weight(self) -> i32 {
        match self {
            Self::CanonicalTitle => 12,
            Self::TitleAlias => 15,
            Self::EpisodeTitle => 10,
        }
    }

    fn precedence(self) -> u8 {
        match self {
            Self::CanonicalTitle => 0,
            Self::TitleAlias => 1,
            Self::EpisodeTitle => 2,
        }
    }
}

#[derive(Clone, Debug)]
struct AliasPattern {
    text: String,
    kind: AliasEvidenceKind,
    raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AliasHit {
    token_range: TokenRange,
    pattern_id: usize,
    evidence: AliasEvidenceKind,
    score_weight: i32,
}

type AliasHitList = SmallVec<[AliasHit; MAX_ALIAS_BRANCH_FANOUT]>;

#[derive(Clone, Debug, Default)]
pub(crate) struct AliasOracle {
    patterns: Vec<AliasPattern>,
    hits_at: Vec<AliasHitList>,
    parse_hints: Vec<String>,
}

struct AliasAutomatonCacheEntry {
    key: Vec<String>,
    automaton: Arc<AhoCorasick>,
}

#[derive(Clone, Debug, Default)]
struct TokenByteMap {
    start_to_token: Vec<(usize, usize)>,
    end_to_token: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ContextIndex {
    facet_hint: ContextFacetHint,
    aliases: Vec<AliasEntry>,
    episode_titles: Vec<AliasEntry>,
    years: Vec<i32>,
    air_dates: Vec<NaiveDate>,
    absolute_numbers: Vec<u32>,
    episodes: Vec<EpisodeContextHint>,
    /// The name itself writes a season (`S02E05`, `S2 - 11`, `Season 2`,
    /// `2nd Season`, `S02`). Set only on the convention path.
    written_season: bool,
    /// Catalog names that stand for one later season (`Title Ember` for
    /// season 2), keyed by their letters and digits run together. A name the
    /// catalog gives two seasons is left out, and so is a first-season name:
    /// a bare range under it reads the same either way.
    season_aliases: Vec<(String, u32)>,
}

#[derive(Clone, Copy, Debug, Default)]
struct EpisodeContextHint {
    season: Option<u32>,
    episode: Option<u32>,
    absolute: Option<u32>,
    /// The year the episode aired.
    aired: Option<i32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum ParsePhase {
    #[default]
    Prefix,
    Metadata,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnitKind {
    Token,
    BracketGroup(BracketKind),
    HyphenGroup,
    SlashGroup,
    DelimitedRun(SeparatorKind),
}

#[derive(Clone, Debug)]
struct ParseUnit {
    token_range: TokenRange,
    kind: UnitKind,
    normalized_tokens: Vec<String>,
    has_strong_anchor: bool,
    has_metadata_role: bool,
}

type ParseUnitList = SmallVec<[ParseUnit; 6]>;
type ParseUnitIndex = Vec<ParseUnitList>;
type TitleTokenIndices = SmallVec<[usize; 16]>;
type EvidenceList = SmallVec<[String; 4]>;
type AcceptedAliasHits = SmallVec<[AliasHit; 4]>;

#[derive(Clone, Debug, Default)]
struct RoleCandidate {
    role: TokenRole,
    confidence: u8,
    strong_anchor: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct ParseState {
    cursor: usize,
    phase: ParsePhase,
    family: ParseFamily,
    title_token_indices: TitleTokenIndices,
    title_token_mask: FixedBitSet,
    identity: ReleaseIdentity,
    identity_token_mask: FixedBitSet,
    metadata: MetadataAst,
    metadata_token_mask: FixedBitSet,
    release_group: Option<String>,
    consumed_tokens: FixedBitSet,
    score: i32,
    reasons: Vec<ParseReason>,
    raw_evidence: EvidenceList,
    context_evidence: EvidenceList,
    accepted_alias_hits: AcceptedAliasHits,
}

impl ParseState {
    fn seeded(token_count: usize, family: ParseFamily, score: i32) -> Self {
        Self {
            cursor: 0,
            phase: ParsePhase::Prefix,
            family,
            title_token_indices: SmallVec::new(),
            title_token_mask: FixedBitSet::with_capacity(token_count),
            identity: ReleaseIdentity::Unknown,
            identity_token_mask: FixedBitSet::with_capacity(token_count),
            metadata: MetadataAst::default(),
            metadata_token_mask: FixedBitSet::with_capacity(token_count),
            release_group: None,
            consumed_tokens: FixedBitSet::with_capacity(token_count),
            score,
            reasons: Vec::new(),
            raw_evidence: SmallVec::new(),
            context_evidence: SmallVec::new(),
            accepted_alias_hits: SmallVec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct CompoundMetadata {
    quality: Option<String>,
    source: Option<&'static str>,
    video_codec: Option<&'static str>,
    audio_codec: Option<&'static str>,
    audio_channels: Option<&'static str>,
}

fn annotate_tokens(tokens: &[Token], context: &ContextIndex) -> Vec<TokenAnnotations> {
    let episode_roles_allowed = episode_families_seedable(context);
    let stereo_roles = crate::stereoscopy::marker_roles(tokens);
    tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let mut roles = classify_token(token, tokens.get(index + 1), episode_roles_allowed);
            // Convention path: a bare number reads as audio channels only with
            // an audio codec nearby (`K-20`, `Title.200` keep their number).
            if token.normalized.bytes().all(|b| b.is_ascii_digit())
                && !audio_channel_has_audio_context(tokens, index)
            {
                roles.retain(|role| role.role != TokenRole::AudioChannels);
            }
            if stereo_roles[index] {
                roles.push(RoleCandidate {
                    role: TokenRole::ReleaseFlag,
                    confidence: 86,
                    strong_anchor: false,
                });
            }
            roles.sort_by(|left, right| {
                right
                    .confidence
                    .cmp(&left.confidence)
                    .then(left.role.cmp(&right.role))
            });
            let role_pruned = roles.len() > 3;
            roles.truncate(3);
            let primary_role = roles
                .first()
                .map(|role| role.role)
                .unwrap_or(TokenRole::TitleWord);
            let alternate_roles = roles
                .iter()
                .skip(1)
                .map(|role| role.role)
                .collect::<smallvec::SmallVec<[TokenRole; 2]>>();
            let strong_anchor = roles.first().is_some_and(|role| role.strong_anchor);
            let may_be_title_word = !strong_anchor && is_title_like_token(token);
            TokenAnnotations {
                primary_role,
                alternate_roles,
                may_be_title_word,
                role_confidence: roles.first().map_or_default(|role| role.confidence),
                role_pruned,
            }
        })
        .collect()
}

fn classify_token(
    token: &Token,
    next: Option<&Token>,
    episode_roles_allowed: bool,
) -> Vec<RoleCandidate> {
    let mut roles = Vec::new();
    let normalized = token.normalized.as_str();
    let compound = detect_compound_metadata(normalized);

    if parse_year(normalized).is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::Year,
            confidence: 95,
            strong_anchor: false,
        });
    }

    if parse_resolution_quality_token(normalized).is_some() || compound.quality.is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::Quality,
            confidence: 100,
            strong_anchor: true,
        });
    }
    if matches!(
        normalized,
        "WEB"
            | "WEBDL"
            | "WEBRIP"
            | "BDMV"
            | "BDISO"
            | "BRDISK"
            | "BLURAY"
            | "BD"
            | "BDRIP"
            | "BDRIO"
            | "BRRIP"
            | "BDREMUX"
            | "BLU"
            | "DVD"
            | "HDTV"
            | "CAM"
            | "HQCAM"
            | "CAMRIP"
            | "HDCAM"
            | "TELESYNC"
            | "TELECINE"
            | "DVDSCR"
            | "WORKPRINT"
            | "DVDRIP"
    ) || compound.source.is_some()
    {
        roles.push(RoleCandidate {
            role: TokenRole::Source,
            confidence: 98,
            strong_anchor: true,
        });
    }
    // Detection is the distilled TRaSH table plus the curated supplement, not a
    // hand-maintained list: the generated table is the source of
    // truth. WEB-adjacent aliases need the neighbor, which is why this site --
    // and only this site -- resolves them with context.
    if normalize_streaming_service_with_neighbor(normalized, next).is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::StreamingService,
            confidence: 96,
            strong_anchor: false,
        });
    }
    if matches!(
        normalized,
        "H264"
            | "H265"
            | "H266"
            | "X264"
            | "X265"
            | "AVC"
            | "AVC1"
            | "HEVC"
            | "AV1"
            | "VP9"
            | "VVC"
            | "VC1"
            | "MPEG2"
            | "XVID"
            | "DIVX"
    ) || compound.video_codec.is_some()
    {
        roles.push(RoleCandidate {
            role: TokenRole::VideoCodec,
            confidence: 100,
            strong_anchor: true,
        });
    }
    if matches!(
        normalized,
        "AAC"
            | "DDP"
            | "DD"
            | "AC3"
            | "EAC3"
            | "EC3"
            | "TRUEHD"
            | "FLAC"
            | "DTS"
            | "DTSHD"
            | "DTSMA"
            | "DTSX"
            | "ATMOS"
            | "OPUS"
            | "VORBIS"
            | "MP3"
            | "PCM"
            | "LPCM"
    ) || compound.audio_codec.is_some()
    {
        roles.push(RoleCandidate {
            role: TokenRole::AudioCodec,
            confidence: 95,
            strong_anchor: true,
        });
    }
    // Convention path: an ordinal (`20TH`, `51ST`) is a word, never channels.
    let ordinal = {
        let head = normalized.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        !head.is_empty()
            && head.bytes().all(|b| b.is_ascii_digit())
            && matches!(&normalized[head.len()..], "ST" | "ND" | "RD" | "TH")
    };
    if !ordinal
        && (matches!(normalized, "20" | "51" | "71" | "2CH")
            || matches!(normalized, "5.1" | "7.1" | "2.0")
            || compound.audio_channels.is_some())
    {
        roles.push(RoleCandidate {
            role: TokenRole::AudioChannels,
            confidence: 88,
            strong_anchor: false,
        });
    }
    if matches!(
        normalized,
        "MULTI" | "MULTISUB" | "MULTISUBS" | "SUB" | "SUBS" | "DUB" | "DUAL"
    ) || is_explicit_language_metadata_token(normalized)
        // Convention path: `AUDIO`, `DUBLADO`, `LEGENDADO`, and `PT-BR`/`PT_br`
        // (the language pair written as two joined words).
        || (matches!(normalized, "AUDIO" | "DUBLADO" | "LEGENDADO")
                || (normalized == "PT"
                    && next.is_some_and(|n| n.normalized == "BR" && !n.separator_before_has_space)))
    {
        roles.push(RoleCandidate {
            role: TokenRole::Language,
            confidence: 80,
            strong_anchor: false,
        });
    }
    if matches!(
        normalized,
        "PROPER" | "REPACK" | "REMUX" | "UNCENSORED" | "UNCUT" | "EXTENDED" | "DIRECTORS"
    ) {
        roles.push(RoleCandidate {
            role: TokenRole::Edition,
            confidence: 87,
            strong_anchor: false,
        });
    }
    if is_release_flag_metadata_token(normalized)
        || crate::enrichment::parse_revision_token(normalized).is_some()
    {
        roles.push(RoleCandidate {
            role: TokenRole::ReleaseFlag,
            confidence: 86,
            strong_anchor: false,
        });
    }
    if matches!(
        normalized,
        "OVA" | "OAD" | "NCOP" | "NCED" | "SPECIAL" | "EXTRA"
    ) {
        roles.push(RoleCandidate {
            role: TokenRole::SpecialMarker,
            confidence: 96,
            strong_anchor: false,
        });
    }
    if matches!(split_episode_revision(normalized), Some(("", _))) {
        roles.push(RoleCandidate {
            role: TokenRole::VersionMarker,
            confidence: 92,
            strong_anchor: false,
        });
    }
    if parse_external_id_token(normalized).is_some() || is_external_id_label(normalized) {
        roles.push(RoleCandidate {
            role: TokenRole::ExternalId,
            confidence: if is_external_id_label(normalized) {
                88
            } else {
                100
            },
            strong_anchor: !is_external_id_label(normalized),
        });
    }
    // Bracketed 8-char tokens are hashes by scene convention; fused air dates
    // ("20260105") only appear unbracketed, so an all-decimal valid date in
    // brackets stays a checksum.
    let fused_date = token.bracket_depth == 0 && parse_fused_daily_date(normalized).is_some();
    if is_checksum(normalized) && !fused_date {
        roles.push(RoleCandidate {
            role: TokenRole::ChecksumOrHash,
            confidence: 100,
            strong_anchor: true,
        });
    }
    if fused_date {
        roles.push(RoleCandidate {
            role: TokenRole::DateMarker,
            confidence: 96,
            strong_anchor: false,
        });
    }
    if episode_roles_allowed && parse_standard_episode_token(normalized).is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::EpisodeMarker,
            confidence: 100,
            strong_anchor: false,
        });
    }
    if episode_roles_allowed && parse_season_token(normalized).is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::SeasonMarker,
            confidence: 94,
            strong_anchor: false,
        });
    }
    if parse_numeric_token(normalized).is_some() {
        roles.push(RoleCandidate {
            role: TokenRole::AbsoluteEpisodeMarker,
            confidence: 55,
            strong_anchor: false,
        });
    }
    // `Title Vol 2 (BD)`: a written volume after the title marks a pack; a
    // dotted film name (`Title.Vol.2.2017`) or a bracket tag is not one.
    let volume_word = matches!(normalized, "VOL" | "VOLUME")
        && token.bracket_depth == 0
        && token.separator_before != SeparatorKind::Dot;
    if matches!(normalized, "COMPLETE" | "PACK" | "BATCH" | "PART") || volume_word {
        roles.push(RoleCandidate {
            role: TokenRole::PackMarker,
            confidence: 88,
            strong_anchor: false,
        });
    }
    if matches!(normalized, "READNFO" | "RARBG" | "WWW") {
        roles.push(RoleCandidate {
            role: TokenRole::Noise,
            confidence: 85,
            strong_anchor: false,
        });
    }
    // `Title 2011 - 010`: a zero-padded number is numbering, not a group name.
    let padded_number = normalized.len() >= 2
        && normalized.starts_with('0')
        && normalized.bytes().all(|b| b.is_ascii_digit());
    if token.separator_before == SeparatorKind::Hyphen && token.raw.len() <= 16 && !padded_number {
        roles.push(RoleCandidate {
            role: TokenRole::ReleaseGroupCandidate,
            confidence: 72,
            strong_anchor: false,
        });
    }
    if roles.is_empty() {
        roles.push(RoleCandidate {
            role: TokenRole::TitleWord,
            confidence: 40,
            strong_anchor: false,
        });
    }
    roles
}

fn is_explicit_language_metadata_token(token: &str) -> bool {
    if is_language_metadata_atom(token) {
        return true;
    }

    const AFFIXES: &[&str] = &[
        "AUDIO",
        "CC",
        "DUB",
        "DUBBED",
        "DUBS",
        "FORCED",
        "SUB",
        "SUBBED",
        "SUBS",
        "SUBTITLE",
        "SUBTITLES",
    ];
    for affix in AFFIXES {
        if let Some(head) = token.strip_suffix(affix)
            && !head.is_empty()
            && is_language_metadata_atom(head)
        {
            return true;
        }
        if let Some(tail) = token.strip_prefix(affix)
            && !tail.is_empty()
            && is_language_metadata_atom(tail)
        {
            return true;
        }
    }

    false
}

fn is_language_metadata_atom(token: &str) -> bool {
    // Convention words in this table count only under their own branch.
    crate::convention::foreign_language_atom_allowed(token)
        && (is_language_metadata_atom_word(token)
            // Convention-path vocabulary rows; the general table stays as it was.
            || (matches!(token, "VIETSUB" | "VIETSUBS" | "LATINO" | "CASTELLANO" | "ESPANOL" | "NL"))
            || (matches!(token, "TAMIL" | "TELUGU")))
}

fn is_language_metadata_atom_word(token: &str) -> bool {
    matches!(
        token,
        "AR" | "ARA"
            | "BG"
            | "BUL"
            | "BULGARIAN"
            | "CA"
            | "CAT"
            | "CATALAN"
            | "CES"
            | "CZECH"
            | "DAN"
            | "DANISH"
            | "DEU"
            | "DUTCH"
            | "EN"
            | "ENG"
            | "ENGLISH"
            | "ESP"
            | "FRA"
            | "FRE"
            | "FRENCH"
            | "FR"
            | "GER"
            | "GERMAN"
            | "HEB"
            | "HEBREW"
            | "HIN"
            | "HINDI"
            | "HUN"
            | "HUNGARIAN"
            | "ICELANDIC"
            | "ISL"
            | "ITA"
            | "ITALIAN"
            | "JAP"
            | "JAPANESE"
            | "JP"
            | "JPN"
            | "KAT"
            | "KOR"
            | "KOREAN"
            | "KORSUB"
            | "KORSUBS"
            | "LAV"
            | "LATVIAN"
            | "LIT"
            | "LITHUANIAN"
            | "NLD"
            | "NOR"
            | "NORWEGIAN"
            | "POL"
            | "POLISH"
            | "POR"
            | "PORTUGUESE"
            | "PTBR"
            | "RON"
            | "ROMANIAN"
            | "RUM"
            | "RUS"
            | "RUSSIAN"
            | "SPA"
            | "SPANISH"
            | "SWE"
            | "SWEDISH"
            | "THA"
            | "THAI"
            | "TR"
            | "TRUEFRENCH"
            | "TUR"
            | "TURKISH"
            | "UKR"
            | "UKRAINIAN"
            | "VFF"
            | "VFQ"
            | "VOSTFR"
            | "ZHO"
            | "CHINESE"
    )
}

fn is_release_flag_metadata_token(token: &str) -> bool {
    matches!(
        token,
        "10BIT"
            | "10BITS"
            | "DOVI"
            | "DV"
            | "HDR"
            | "HDR10"
            | "HDR10+"
            | "HDR10P"
            | "HDR10PLUS"
            | "HLG"
            | "HI10"
            | "HI10P"
    ) || token.ends_with("10BIT")
        || token.ends_with("10BITS")
}

/// Identity evidence codes whose season/episode numbering came from the search
/// context rather than the release name. Extend this list when a new identity
/// family starts inferring; every entry is penalized by
/// [`INFERRED_IDENTITY_PENALTY`] and excluded from manufacturing ambiguity
/// against an explicitly parsed rival.
const INFERRED_IDENTITY_EVIDENCE: &[&str] = &["context:season_episode_hint"];
const INFERRED_IDENTITY_PENALTY: i32 = 12;
const INFERRED_IDENTITY_PENALTY_REASON: &str = "identity:inferred_from_context";

fn candidate_identity_is_inferred(candidate: &ReleaseParseCandidate) -> bool {
    candidate
        .reasons
        .iter()
        .any(|reason| reason.code == INFERRED_IDENTITY_PENALTY_REASON)
}

fn semantic_ambiguity_margin(
    candidates: &[ReleaseParseCandidate],
    best_index: usize,
    tail_tokens: Option<&[Token]>,
) -> i32 {
    let Some(best_candidate) = candidates.get(best_index) else {
        return 0;
    };
    let best_signature = candidate_ambiguity_signature(best_candidate);
    let best_is_inferred = candidate_identity_is_inferred(best_candidate);
    let second_best = candidates
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != best_index)
        // A context-inferred candidate is a fallback reading, not a competing
        // interpretation of the name; it never renders an explicit winner
        // ambiguous (issue #170). An inferred winner still contends with
        // everything.
        .filter(|(_, candidate)| best_is_inferred || !candidate_identity_is_inferred(candidate))
        .filter(|(_, candidate)| candidate_ambiguity_signature(candidate) != best_signature)
        // `Title.E031`: season 1 episode 31 and absolute 31 are the same
        // episode, so the two readings are one answer, not rivals.
        .filter(|(_, candidate)| !(same_first_season_episodes(best_candidate, candidate)))
        .filter(|(_, candidate)| {
            tail_tokens.is_none_or(|tokens| {
                !drops_only_title_tail(best_candidate, candidate, tokens)
                    && !(drops_only_title_tail(candidate, best_candidate, tokens))
            })
        })
        .map(|(_, candidate)| candidate.raw_score)
        .max();

    second_best.map_or(i32::MAX, |score| {
        best_candidate.raw_score.saturating_sub(score)
    })
}

/// Two readings with the same title, one numbering the episodes absolutely and
/// the other as season 1 episodes with the same numbers: season 1 episode n is
/// absolute episode n, so both name the same episodes.
fn same_first_season_episodes(a: &ReleaseParseCandidate, b: &ReleaseParseCandidate) -> bool {
    let (Some(x), Some(y)) = (a.projected.episode.as_ref(), b.projected.episode.as_ref()) else {
        return false;
    };
    let plain = |e: &crate::ParsedEpisodeMetadata| {
        !e.full_season
            && !e.is_multi_season
            && e.special_kind.is_none()
            && e.special_absolute_episode_numbers.is_empty()
            && e.air_date.is_none()
    };
    let absolute_only = |e: &crate::ParsedEpisodeMetadata| {
        plain(e)
            && e.season.is_none()
            && e.episode_numbers.is_empty()
            && !e.absolute_episode_numbers.is_empty()
    };
    let first_season = |e: &crate::ParsedEpisodeMetadata| {
        plain(e) && e.season == Some(1) && !e.episode_numbers.is_empty()
    };
    let same = |abs: &crate::ParsedEpisodeMetadata, seasonal: &crate::ParsedEpisodeMetadata| {
        absolute_only(abs)
            && first_season(seasonal)
            && abs.absolute_episode_numbers == seasonal.episode_numbers
            && (seasonal.absolute_episode_numbers.is_empty()
                || seasonal.absolute_episode_numbers == seasonal.episode_numbers)
    };
    a.projected.normalized_title == b.projected.normalized_title
        && a.projected.year == b.projected.year
        && (same(x, y) || same(y, x))
}

/// The contender reads the winner's title minus trailing words it leaves unclaimed,
/// and agrees on every other signature field: a cheaper title cut, not a rival reading.
fn drops_only_title_tail(
    best: &ReleaseParseCandidate,
    contender: &ReleaseParseCandidate,
    tokens: &[Token],
) -> bool {
    let (Some(best_first), Some(best_last)) = (
        best.zones.title_zones.first(),
        best.zones.title_zones.last(),
    ) else {
        return false;
    };
    let (Some(first), Some(last)) = (
        contender.zones.title_zones.first(),
        contender.zones.title_zones.last(),
    ) else {
        return false;
    };
    if first.start_token != best_first.start_token || last.end_token >= best_last.end_token {
        return false;
    }
    let dropped = last.end_token..best_last.end_token;
    if dropped.clone().any(|index| {
        tokens
            .get(index)
            .is_none_or(|token| !contender.unconsumed_tokens.contains(&token.span))
    }) {
        return false;
    }
    let rest = |candidate: &ReleaseParseCandidate| {
        let signature = candidate_ambiguity_signature(candidate);
        signature
            .split_once('|')
            .map(|(_, rest)| rest.to_string())
            .unwrap_or_default()
    };
    rest(best) == rest(contender)
}

fn candidate_ambiguity_signature(candidate: &ReleaseParseCandidate) -> String {
    let episode_signature = candidate
        .projected
        .episode
        .as_ref()
        .map(|episode| {
            format!(
                "{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{:?}:{:?}",
                episode.season,
                episode.episode_numbers,
                episode.absolute_episode,
                episode.absolute_episode_numbers,
                episode.special_absolute_episode_numbers,
                episode.air_date,
                episode.full_season,
                episode.is_partial_season,
                episode.is_multi_season,
                episode.release_type
            )
        })
        .unwrap_or_else(|| "none".to_string());

    format!(
        "{}|{:?}|{:?}|{:?}|{:?}|{}",
        candidate.projected.normalized_title,
        candidate.projected.year,
        candidate.projected.quality,
        candidate.projected.source,
        candidate.projected.video_codec,
        episode_signature
    )
}

fn build_parse_unit_index(
    tokens: &[Token],
    cst: &ReleaseCst,
    annotations: &[TokenAnnotations],
) -> ParseUnitIndex {
    let mut units_by_start = vec![ParseUnitList::new(); tokens.len()];
    for index in 0..tokens.len() {
        push_unit(
            &mut units_by_start,
            build_unit(
                tokens,
                annotations,
                TokenRange::new(index, index + 1),
                UnitKind::Token,
            ),
        );
    }

    for node in &cst.nodes {
        match node {
            CstNode::BracketGroup {
                bracket_kind,
                token_indices,
                ..
            } => {
                if let Some(token_range) = node_span(token_indices) {
                    push_unit(
                        &mut units_by_start,
                        build_unit(
                            tokens,
                            annotations,
                            token_range,
                            UnitKind::BracketGroup(*bracket_kind),
                        ),
                    );
                }
            }
            CstNode::HyphenGroup { token_indices } => {
                if let Some(token_range) = node_span(token_indices)
                    && token_indices.len() <= 4
                {
                    push_unit(
                        &mut units_by_start,
                        build_unit(tokens, annotations, token_range, UnitKind::HyphenGroup),
                    );
                }
            }
            CstNode::SlashGroup { token_indices } => {
                if let Some(token_range) = node_span(token_indices)
                    && token_indices.len() <= 4
                {
                    push_unit(
                        &mut units_by_start,
                        build_unit(tokens, annotations, token_range, UnitKind::SlashGroup),
                    );
                }
            }
            CstNode::DelimitedRun {
                separator,
                token_indices,
            } => {
                if let Some(token_range) = node_span(token_indices)
                    && token_indices.len() <= 5
                    && matches!(
                        separator,
                        SeparatorKind::Dot
                            | SeparatorKind::Underscore
                            | SeparatorKind::Space
                            | SeparatorKind::Hyphen
                            | SeparatorKind::Slash
                    )
                {
                    push_unit(
                        &mut units_by_start,
                        build_unit(
                            tokens,
                            annotations,
                            token_range,
                            UnitKind::DelimitedRun(*separator),
                        ),
                    );
                }
            }
            CstNode::Token { .. } => {}
        }
    }

    for units in &mut units_by_start {
        units.sort_by(|left, right| {
            let left_len = left.token_range.len();
            let right_len = right.token_range.len();
            right_len
                .cmp(&left_len)
                .then(unit_priority(left.kind).cmp(&unit_priority(right.kind)))
        });
        units.dedup_by(|left, right| {
            left.token_range == right.token_range && left.kind == right.kind
        });
    }

    units_by_start
}

fn push_unit(units_by_start: &mut ParseUnitIndex, unit: ParseUnit) {
    if let Some(units) = units_by_start.get_mut(unit.token_range.start_token) {
        units.push(unit);
    }
}

fn node_span(token_indices: &[usize]) -> Option<TokenRange> {
    let start_token = token_indices.iter().min().copied()?;
    let end_token = token_indices.iter().max().map(|value| value + 1)?;
    Some(TokenRange::new(start_token, end_token))
}

fn unit_priority(kind: UnitKind) -> u8 {
    match kind {
        UnitKind::BracketGroup(_) => 0,
        UnitKind::HyphenGroup => 1,
        UnitKind::SlashGroup => 2,
        UnitKind::DelimitedRun(_) => 3,
        UnitKind::Token => 4,
    }
}

fn build_unit(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    token_range: TokenRange,
    kind: UnitKind,
) -> ParseUnit {
    let normalized_tokens = token_range
        .indices()
        .into_iter()
        .filter_map(|index| tokens.get(index))
        .map(|token| token.normalized.clone())
        .collect::<Vec<_>>();
    let has_strong_anchor = token_range.indices().into_iter().any(|index| {
        annotations
            .get(index)
            .is_some_and(|annotation| is_strong_anchor(annotation.primary_role))
    });
    let has_metadata_role = token_range.indices().into_iter().any(|index| {
        annotations.get(index).is_some_and(|annotation| {
            matches!(
                annotation.primary_role,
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
            )
        })
    });
    ParseUnit {
        token_range,
        kind,
        normalized_tokens,
        has_strong_anchor,
        has_metadata_role,
    }
}

/// Whether an episode-bearing family can be seeded for this target at all.
///
/// A movie target only reaches the episode families when its own context
/// carries episode evidence; every other facet always can. Token annotation
/// shares this predicate so that a target which can never produce an episode
/// candidate does not mint episode/season role candidates either — those roles
/// still steer the title boundary and identity-unit rules even when no episode
/// family survives scoring.
fn episode_families_seedable(context: &ContextIndex) -> bool {
    context.facet_hint != ContextFacetHint::Movie
        || context.written_season
        || !context.episodes.is_empty()
        || !context.air_dates.is_empty()
        || !context.absolute_numbers.is_empty()
}

/// A season the name writes for itself: `S02E05`, a bare `S2`/`S02`, a season
/// word and its number (`Season 2`, `Saison 2`) or an ordinal season
/// (`2nd Season`). What the name writes survives whatever facet the target
/// has, so a movie target still reaches the episode families for it. A season
/// token followed by plain words and a year (`Title.S01E04.Words.1977`) sits
/// inside a film title and does not count. Convention path only.
fn name_writes_season(tokens: &[Token]) -> bool {
    let bare_season = |norm: &str| {
        norm.strip_prefix('S').is_some_and(|digits| {
            (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
        })
    };
    let number = |norm: &str| {
        !norm.is_empty() && norm.len() <= 2 && norm.bytes().all(|b| b.is_ascii_digit())
    };
    let ordinal = |norm: &str| {
        let digits = norm.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        number(digits) && matches!(&norm[digits.len()..], "ST" | "ND" | "RD" | "TH")
    };
    let words: Vec<(usize, &str)> = tokens
        .iter()
        .enumerate()
        .map(|(index, token)| (index, token.normalized.as_str()))
        .filter(|(_, norm)| norm.chars().any(char::is_alphanumeric))
        .collect();
    words.iter().enumerate().any(|(at, &(index, norm))| {
        let next = words.get(at + 1).map(|(_, norm)| *norm);
        let written = bare_season(norm)
            || (norm.starts_with('S')
                && parse_standard_episode_token(norm).is_some_and(|(season, _)| season.is_some()))
            || (crate::convention::titles::season_word(norm) && next.is_some_and(number))
            || (ordinal(norm) && next.is_some_and(crate::convention::titles::season_word));
        written && !lattice::film_title_year_follows(tokens, index)
    })
}

fn seeded_families(context: &ContextIndex) -> Vec<(ParseFamily, i32)> {
    match context.facet_hint {
        ContextFacetHint::Movie => {
            let mut families = vec![(ParseFamily::Movie, 0)];
            if episode_families_seedable(context) {
                families.extend([
                    (ParseFamily::AnimeAbsolute, -8),
                    (ParseFamily::DailyEpisode, -8),
                    (ParseFamily::StandardEpisode, -10),
                    (ParseFamily::EpisodeRangePack, -12),
                    (ParseFamily::Special, -12),
                ]);
            }
            // A season the name writes (`S02`, `Season 2 [Batch]`) can be the
            // whole season, whatever the target is.
            if context.written_season {
                families.push((ParseFamily::SeasonPack, -12));
            }
            families
        }
        ContextFacetHint::Series => {
            let mut families = vec![
                (ParseFamily::StandardEpisode, 0),
                (ParseFamily::DailyEpisode, 0),
                (ParseFamily::SeasonPack, 0),
                (ParseFamily::EpisodeRangePack, 0),
                (ParseFamily::Special, 0),
            ];
            if !context.absolute_numbers.is_empty() {
                families.push((ParseFamily::AnimeAbsolute, 0));
            }
            families
        }
        ContextFacetHint::Anime => vec![
            (ParseFamily::AnimeAbsolute, 0),
            (ParseFamily::StandardEpisode, 0),
            (ParseFamily::EpisodeRangePack, 0),
            (ParseFamily::SeasonPack, 0),
            (ParseFamily::Special, 0),
        ],
        ContextFacetHint::Unknown => vec![
            (ParseFamily::Movie, 0),
            (ParseFamily::StandardEpisode, 0),
            (ParseFamily::DailyEpisode, 0),
            (ParseFamily::AnimeAbsolute, 0),
            (ParseFamily::SeasonPack, 0),
            (ParseFamily::EpisodeRangePack, 0),
            (ParseFamily::Special, 0),
        ],
    }
}

fn family_seed_score(family: ParseFamily) -> i32 {
    match family {
        ParseFamily::Movie => 10,
        ParseFamily::DailyEpisode => 16,
        ParseFamily::StandardEpisode => 16,
        ParseFamily::AnimeAbsolute => 16,
        ParseFamily::SeasonPack => 14,
        ParseFamily::EpisodeRangePack => 14,
        ParseFamily::Special => 12,
        ParseFamily::Unknown => 0,
    }
}

fn annotation_has_source_quality_or_codec_role(annotation: &TokenAnnotations) -> bool {
    source_quality_or_codec_role(annotation.primary_role)
        || annotation
            .alternate_roles
            .iter()
            .any(|role| source_quality_or_codec_role(*role))
}

fn source_quality_or_codec_role(role: TokenRole) -> bool {
    matches!(
        role,
        TokenRole::Quality
            | TokenRole::Source
            | TokenRole::VideoCodec
            | TokenRole::AudioCodec
            | TokenRole::AudioChannels
    )
}

fn mixed_season_scope_requires_unresolved_hint(tokens: &[Token], index: usize) -> bool {
    if parse_mixed_season_scope_at(tokens, index).is_none()
        && parse_numbered_mixed_season_scope_at(tokens, index).is_none()
    {
        return false;
    }
    !(tokens
        .get(index + 2)
        .is_some_and(|token| token.separator_before == SeparatorKind::OpenParen)
        && tokens
            .get(index + 3)
            .is_some_and(|token| matches!(token.normalized.as_str(), "SEASON" | "SEASONS")))
}

fn unit_is_metadata_like(unit: &ParseUnit) -> bool {
    unit.has_strong_anchor
        || unit.has_metadata_role
        || (matches!(unit.kind, UnitKind::BracketGroup(_))
            && unit.normalized_tokens.len() == 2
            && (parse_split_video_codec(
                unit.normalized_tokens[0].as_str(),
                Some(unit.normalized_tokens[1].as_str()),
            )
            .is_some()
                || is_dual_audio_pair(
                    unit.normalized_tokens[0].as_str(),
                    unit.normalized_tokens[1].as_str(),
                )))
        || unit
            .normalized_tokens
            .iter()
            .any(|token| is_compound_metadata_like_token(token.as_str()))
}

fn is_dual_audio_pair(first: &str, second: &str) -> bool {
    matches!((first, second), ("DUAL", "AUDIO"))
}

fn is_compound_metadata_like_token(token: &str) -> bool {
    let compound = detect_compound_metadata(token);
    (token.len() >= 6 || token.chars().any(|ch| ch.is_ascii_digit()))
        && (compound.quality.is_some()
            || compound.source.is_some()
            || compound.video_codec.is_some()
            || compound.audio_codec.is_some()
            || compound.audio_channels.is_some())
}

fn unit_can_be_release_group(unit: &ParseUnit, tokens: &[Token]) -> bool {
    if matches!(unit.kind, UnitKind::BracketGroup(_)) && unit_is_metadata_like(unit) {
        return false;
    }
    if matches!(unit.kind, UnitKind::BracketGroup(_))
        && leading_release_group_token_range(tokens) == Some(unit.token_range)
    {
        return true;
    }
    match unit.kind {
        UnitKind::Token => tokens
            .get(unit.token_range.start_token)
            .is_some_and(|token| {
                token.separator_before == SeparatorKind::Hyphen
                    && token.raw.len() <= 24
                    && (release_group_part_is_valid(token, false)
                        || (numeric_release_group_suffix(token)
                            && numeric_release_group_suffix_has_technical_prefix(
                                tokens,
                                unit.token_range.start_token,
                            )))
                    && !is_compound_metadata_suffix(tokens, unit.token_range.start_token)
            }),
        UnitKind::HyphenGroup => {
            let span_len = unit
                .token_range
                .end_token
                .saturating_sub(unit.token_range.start_token);
            span_len > 0
                && span_len <= 3
                && tokens
                    .get(unit.token_range.start_token)
                    .is_some_and(|token| token.separator_before == SeparatorKind::Hyphen)
                && (unit.token_range.start_token..unit.token_range.end_token).all(|index| {
                    tokens.get(index).is_some_and(|token| {
                        release_group_part_is_valid(token, index > unit.token_range.start_token)
                    })
                })
        }
        UnitKind::BracketGroup(_) => {
            let span_len = unit
                .token_range
                .end_token
                .saturating_sub(unit.token_range.start_token);
            span_len > 0
                && span_len <= 3
                && (unit.token_range.start_token..unit.token_range.end_token).all(|index| {
                    tokens.get(index).is_some_and(|token| {
                        !token.normalized.is_empty()
                            && parse_year(token.normalized.as_str()).is_none()
                            && parse_numeric_token(token.normalized.as_str()).is_none()
                            && !matches!(
                                token.normalized.as_str(),
                                "WEB"
                                    | "WEBDL"
                                    | "WEBRIP"
                                    | "BLURAY"
                                    | "BDRIP"
                                    | "BRRIP"
                                    | "BDREMUX"
                                    | "HDTV"
                                    | "DVDRIP"
                                    | "AAC"
                                    | "DDP"
                                    | "EAC3"
                                    | "EC3"
                                    | "AC3"
                                    | "AVC"
                                    | "HEVC"
                                    | "H264"
                                    | "H265"
                                    | "H266"
                                    | "VVC"
                                    | "10BIT"
                                    | "10BITS"
                            )
                    })
                })
        }
        _ => false,
    }
}

/// `.sample`, `.nfo`, `.pt1`: a dotted marker naming the file or the part, not
/// a word of the group before it.
fn group_file_tail(token: &Token) -> bool {
    let n = token.normalized.as_str();
    token.separator_before == SeparatorKind::Dot
        && (matches!(n, "SAMPLE" | "NFO" | "SFV" | "PROOF")
            || ["PT", "PART"].iter().any(|p| {
                n.strip_prefix(p)
                    .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
            }))
}

fn numeric_release_group_suffix(token: &Token) -> bool {
    let normalized = token.normalized.as_str();
    (1..=3).contains(&normalized.len())
        && normalized.bytes().all(|byte| byte.is_ascii_digit())
        && parse_year(normalized).is_none()
}

fn release_group_token_range(unit: &ParseUnit, tokens: &[Token]) -> TokenRange {
    let mut range = unit.token_range;

    if unit.kind != UnitKind::Token {
        return range;
    }

    while range.end_token < tokens.len()
        && range.end_token.saturating_sub(range.start_token) < 4
        && tokens.get(range.end_token).is_some_and(|token| {
            matches!(
                token.separator_before,
                SeparatorKind::Dot | SeparatorKind::Hyphen | SeparatorKind::Underscore
            ) && release_group_part_is_valid(token, true)
        })
    {
        range.end_token += 1;
    }

    range
}

fn release_group_part_is_valid(token: &Token, continuation: bool) -> bool {
    release_group_part_is_valid_in_script(token, continuation, false)
}

/// A leading `[...]` tag is the group in any script (`[<CJK>&Latin] Title - 26`);
/// trailing `-GROUP` suffixes stay Latin-only, where non-Latin text is far more
/// often a title or a subtitle note than a group.
fn leading_release_group_part_is_valid(token: &Token, continuation: bool) -> bool {
    release_group_part_is_valid_in_script(token, continuation, true)
}

fn release_group_part_is_valid_in_script(
    token: &Token,
    continuation: bool,
    any_script: bool,
) -> bool {
    let normalized = token.normalized.as_str();
    let length = if any_script {
        token.raw.chars().count()
    } else {
        token.raw.len()
    };
    // `-DivergentHairyKoalaOfCorrection`: joined-word Latin groups run longer.
    let limit = if !any_script && token.raw.bytes().all(|b| b.is_ascii_alphanumeric()) {
        32
    } else {
        24
    };
    if normalized.is_empty() || length > limit {
        return false;
    }
    let is_letter = |character: char| {
        if any_script {
            character.is_alphabetic()
        } else {
            character.is_ascii_alphabetic()
        }
    };
    let is_letter_or_digit = |character: char| {
        if any_script {
            character.is_alphanumeric()
        } else {
            character.is_ascii_alphanumeric()
        }
    };
    if !continuation && !normalized.chars().any(is_letter) {
        return false;
    }
    if continuation && !normalized.chars().any(is_letter_or_digit) {
        return false;
    }
    if parse_year(normalized).is_some() && !continuation {
        return false;
    }
    if is_repost_tag(normalized) {
        return false;
    }
    !matches!(
        normalized,
        "WEB"
            | "DL"
            | "RIP"
            | "WEBDL"
            | "WEBRIP"
            | "BDISO"
            | "BDMV"
            | "BD25"
            | "BD50"
            | "BD66"
            | "BD100"
            | "BRDISK"
            | "BLURAY"
            | "BD"
            | "BDRIP"
            | "BRRIP"
            | "BDREMUX"
            | "HDTV"
            | "DVDRIP"
            | "DVD"
            | "AAC"
            | "DD"
            | "DDP"
            | "EAC3"
            | "AC3"
            | "DTS"
            | "DTSHD"
            | "DTSMA"
            | "DTSX"
            | "TRUEHD"
            | "OPUS"
            | "VORBIS"
            | "MP3"
            | "PCM"
            | "LPCM"
            | "AVC"
            | "HEVC"
            | "H264"
            | "H265"
            | "H266"
            | "X264"
            | "X265"
            | "XVID"
            | "VVC"
            | "VC1"
            | "MPEG2"
            | "MKV"
            | "MP4"
            | "AVI"
            | "SUB"
            | "SUBS"
            | "AUDIO"
            | "DUAL"
            | "DUALAUDIO"
            | "MULTI"
            | "MULTIAUDIO"
            | "MULTISUB"
            | "MULTISUBS"
            | "ENGLISH"
            | "FRENCH"
            | "GERMAN"
            | "ITALIAN"
            | "SPANISH"
            | "TURKCE"
            | "TURKISH"
            | "UNCUT"
            | "UNCENSORED"
            | "HQ"
            | "SET"
            | "BOX"
            | "BATCH"
            | "COMPLETE"
            | "SEASON"
            | "EP"
            | "EPS"
            | "EPISODE"
            | "EPISODES"
            | "PROPER"
            | "REPACK"
            | "REMUX"
    )
}

/// Tags that reposters and obfuscators append after the real release group
/// (`-LEGi0N-AsRequested`). They name the repost, never the group.
fn is_repost_tag(normalized: &str) -> bool {
    normalized.starts_with("RAKUV")
        || matches!(
            normalized,
            "ASREQUESTED"
                | "ALTERNATIVETOREQUESTED"
                | "OBFUSCATED"
                | "SCRAMBLED"
                | "NZBGEEK"
                | "POSTBOT"
                | "XPOST"
                | "REPACKPOST"
                | "WHITEREV"
                | "BUYMORE"
                | "GEROV"
                | "Z0IDS3N"
                | "CHAMELE0N"
                | "4PLANET"
                | "ALTEZACHEN"
        )
}

fn is_compound_metadata_suffix(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    let Some(previous) = index
        .checked_sub(1)
        .and_then(|previous| tokens.get(previous))
    else {
        return false;
    };
    token.separator_before == SeparatorKind::Hyphen
        && (matches!(
            (previous.normalized.as_str(), token.normalized.as_str()),
            ("WEB", "DL") | ("WEB", "RIP") | ("E", "AC") | ("DUAL", "AUDIO") | ("HD", "MA")
        ) || (previous.normalized == "DTS"
            && (token.normalized == "X" || token.normalized.starts_with("HD"))))
}

/// `10-Bit`, `8-bits`: the word of a bit-depth tag, hyphen-joined to its
/// number, is no group.
fn bit_depth_suffix(tokens: &[Token], index: usize) -> bool {
    index > 0
        && matches!(tokens[index - 1].normalized.as_str(), "8" | "10" | "12")
        && matches!(tokens[index].normalized.as_str(), "BIT" | "BITS")
}

/// The token span of a leading bracketed release-group tag — `[Lumen-scribe]`
/// in `[Lumen-scribe] Title - 20 [1080p]`.
///
/// A pure function of token shape, so it can be answered before the lattice search
/// runs. The search uses it to keep the tag out of the title zone; projection
/// uses it to render the group's name.
pub(crate) fn leading_release_group_token_range(tokens: &[Token]) -> Option<TokenRange> {
    let first = tokens.first()?;
    let group_id = first.group_id?;
    if first.bracket_depth == 0 {
        return None;
    }

    let group_indices = tokens
        .iter()
        .enumerate()
        .take_while(|(_, token)| token.group_id == Some(group_id))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if group_indices.is_empty() {
        return None;
    }

    let start_token = *group_indices.first()?;
    let end_token = group_indices.last().map(|index| index + 1)?;
    if tokens[start_token..end_token].iter().any(|token| {
        matches!(
            token.normalized.as_str(),
            "3D" | "2D" | "2D+3D" | "STEREOSCOPIC"
        )
    }) {
        return None;
    }
    let standard_group = (group_indices.len() == 1
        && tokens
            .get(start_token)
            .is_some_and(numeric_release_group_suffix))
        || (group_indices.len() <= 3
            && (start_token..end_token).all(|index| {
                tokens.get(index).is_some_and(|token| {
                    leading_release_group_part_is_valid(token, index > start_token)
                })
            }));
    let compound_group = leading_compound_release_group(tokens, start_token, end_token);
    if !standard_group && !compound_group {
        return None;
    }

    Some(TokenRange {
        start_token,
        end_token,
    })
}

/// Leading tags sometimes join several credited groups with `_`, `-`, and
/// ampersands. Sanitization represents an ampersand as `and`, so accept that
/// narrow tag grammar without broadening ordinary bracketed title phrases.
fn leading_compound_release_group(tokens: &[Token], start_token: usize, end_token: usize) -> bool {
    let mut parts = 0usize;
    let mut connectors = 0usize;
    let mut previous_was_connector = true;
    // Words of the current credit and of the longest one.
    let mut credit = 0usize;
    let mut longest = 0usize;
    // Convention path: `[A + B C + D]` joins credits with `+` as `&` does.

    for index in start_token..end_token {
        let Some(token) = tokens.get(index) else {
            return false;
        };
        if token.normalized == "AND" || (token.normalized == "+") {
            if previous_was_connector {
                return false;
            }
            connectors += 1;
            previous_was_connector = true;
            credit = 0;
            continue;
        }
        if !leading_release_group_part_is_valid(token, parts > 0) {
            return false;
        }
        parts += 1;
        credit += 1;
        longest = longest.max(credit);
        previous_was_connector = false;
    }
    // Up to five words in all, or (convention path) up to four credits of
    // at most three words each, as a lone group may have.
    !previous_was_connector && connectors > 0 && (parts <= 5 || (connectors <= 3 && longest <= 3))
}

fn infer_leading_release_group(tokens: &[Token], raw_input: &str) -> Option<String> {
    use crate::convention::groups;
    let range = leading_release_group_token_range(tokens)?;
    let group = original_compound_leading_group(raw_input, tokens, range)
        .unwrap_or_else(|| render_lead_bracket_group(tokens, range));
    // Convention path: the bracket's own spelling where the reading changed
    // only `&` (rendered ` and `).
    Some(groups::lead_raw_spelling(raw_input, &group).unwrap_or(group))
}

/// A group that fills the name's leading bracket is spelled as the bracket
/// writes it (`[I.S.S.]`, `[Mr. Yosha]`), when the bracket's words are the
/// group's words; otherwise the tokens' own rendering.
pub(crate) fn render_lead_bracket_group(tokens: &[Token], range: TokenRange) -> String {
    let rendered = render_token_range_preserving_separators(tokens, range);
    if range.start_token != 0 || tokens.first().is_none_or(|t| t.bracket_depth == 0) {
        return rendered;
    }
    crate::convention::with_input(|input| {
        let raw_group = input
            .trim_start()
            .strip_prefix('[')?
            .split_once(']')?
            .0
            .trim();
        let sanitized = crate::sanitize::sanitize_input(raw_group).value;
        let raw_tokens = normalized_phrase(sanitized.as_str())?;
        let lexed: Vec<String> = tokens[range.start_token..range.end_token]
            .iter()
            .map(|t| t.normalized.clone())
            .collect();
        (raw_tokens == lexed).then(|| raw_group.to_string())
    })
    .unwrap_or(rendered)
}

fn original_compound_leading_group(
    raw_input: &str,
    tokens: &[Token],
    range: TokenRange,
) -> Option<String> {
    let raw_group = raw_input.trim_start().strip_prefix('[')?.split_once(']')?.0;
    let preserves_sanitized_ampersand = raw_group.contains('&')
        && tokens[range.start_token..range.end_token]
            .iter()
            .any(|token| {
                token.normalized == "AND"
                    && matches!(
                        token.separator_before,
                        SeparatorKind::Underscore | SeparatorKind::Hyphen
                    )
            });
    let preserves_terminal_period = raw_group.ends_with('.')
        && range.len() == 1
        && tokens
            .get(range.start_token)
            .is_some_and(|token| token.separator_after == SeparatorKind::Dot);
    if !preserves_sanitized_ampersand && !preserves_terminal_period {
        return None;
    }
    let sanitized_group = crate::sanitize::sanitize_input(raw_group).value;
    let raw_group_tokens = normalized_phrase(sanitized_group.as_str())?;
    let lexed_group_tokens = tokens[range.start_token..range.end_token]
        .iter()
        .map(|token| token.normalized.clone())
        .collect::<Vec<_>>();
    (raw_group_tokens == lexed_group_tokens).then(|| raw_group.to_string())
}

fn infer_release_group_for_candidate(
    state: &ParseState,
    tokens: &[Token],
    raw_input: &str,
    facet_hint: ContextFacetHint,
) -> Option<String> {
    use crate::convention::groups;
    let group = infer_release_group_from_sources(state, tokens, raw_input, facet_hint);
    // Convention path: `NoTag` / `NoGroup` / `NOGRP` say there is no group.
    if group.as_deref().is_some_and(groups::is_no_group) {
        return None;
    }
    // Convention path: a leading `[Latin]` bracket no other source used.
    let group = group.or_else(|| {
        groups::lead_bracket_group(
            tokens,
            raw_input,
            state.title_token_indices.as_slice(),
            true,
        )
    });
    // Convention path: the known-group list (external data) is evidence
    // beside the general pick; a listed slot replaces it only when it scores
    // higher (see `groups::pick_known_group`).
    let title: String = state
        .title_token_indices
        .iter()
        .filter_map(|&i| tokens.get(i))
        .map(|t| t.normalized.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let group =
        groups::pick_known_group(raw_input, group.as_deref(), &title, &groups::known_groups())
            .or(group);
    // `[Group] Title - Part-Word [1080p]`, `[Group] Title (Note) (1080p)`:
    // a name that opens with a group bracket credits that group; a later
    // word not hyphen-joined to a technical tag is part of the title.
    let group = match group {
        Some(g) if !pick_joined_to_tech(tokens, &g) => groups::lead_bracket_group(
            tokens,
            raw_input,
            state.title_token_indices.as_slice(),
            false,
        )
        .filter(|lead| {
            fold_known_key_eq(lead, &g)
                || (lead.split_whitespace().count() <= 3 && group_word_allowed(raw_input, lead))
        })
        .or(Some(g)),
        other => other,
    };
    // `Show.S06E20.Die.Word`, `Show 5x20 Word`: in a name with no technical
    // tag, a last word set off only by a dot or space is the episode title;
    // so is a closing `(word)` in such a name. A Japanese note around the
    // title is no group either (see `groups::cjk_note_group`).
    group
        .filter(|g| {
            !bare_last_word_without_tags(tokens, g)
                && !tokens.iter().enumerate().any(|(index, token)| {
                    token.raw == g.as_str()
                        && token.separator_before == SeparatorKind::Hyphen
                        && bit_depth_suffix(tokens, index)
                })
                && !closing_paren_word_without_tags(tokens, g)
                && !closing_paren_of_untagged_episode_title(state, tokens, g)
                && !groups::cjk_note_group(raw_input, g)
        })
        // `[X & Y]` reads `&` as ` and `; the group keeps single spaces.
        .map(|g| g.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn fold_known_key_eq(a: &str, b: &str) -> bool {
    crate::convention::groups::fold_known_key(a) == crate::convention::groups::fold_known_key(b)
}

/// Any token reads as a quality, source or codec tag.
fn name_has_technical_tag(tokens: &[Token]) -> bool {
    tokens.iter().enumerate().any(|(index, token)| {
        let compound = detect_compound_metadata(token.normalized.as_str());
        video_codec_token(tokens, index)
            || compound.quality.is_some()
            || compound.source.is_some()
            || compound.video_codec.is_some()
            || compound.audio_codec.is_some()
    })
}

/// The pick's first word is hyphen-joined to a technical tag before it
/// (`x264-Group`, `1080p-Group`), or it is the name's first token.
fn pick_joined_to_tech(tokens: &[Token], group: &str) -> bool {
    let first = group
        .split(|c: char| !c.is_alphanumeric())
        .find(|w| !w.is_empty())
        .unwrap_or_default();
    let Some(index) = tokens.iter().rposition(|t| t.raw == first) else {
        return true;
    };
    if index == 0 {
        return true;
    }
    let previous = &tokens[index - 1];
    let compound = detect_compound_metadata(previous.normalized.as_str());
    tokens[index].separator_before == SeparatorKind::Hyphen
        && (video_codec_token(tokens, index - 1)
            || compound.quality.is_some()
            || compound.source.is_some()
            || compound.video_codec.is_some()
            || compound.audio_codec.is_some()
            || compound.audio_channels.is_some()
            || normalize_source_token(previous.normalized.as_str()).is_some())
}

/// `Show - 20210530 Talk (r8kyXZG5l7s)`, `Show ep1(extra1)`: a one-word
/// parenthesis closing a name with no technical tag, whose word carries a
/// digit or a lower-to-upper case change, is a video id or note, not a group.
fn closing_paren_word_without_tags(tokens: &[Token], group: &str) -> bool {
    let Some(last) = tokens.last() else {
        return false;
    };
    let single = tokens.len() >= 2 && tokens[tokens.len() - 2].group_id != last.group_id;
    let id_like = group.chars().any(|c| c.is_ascii_digit())
        || group
            .chars()
            .zip(group.chars().skip(1))
            .any(|(a, b)| a.is_lowercase() && b.is_uppercase());
    id_like
        && last.raw == group
        && last.bracket_depth == 1
        && single
        && crate::convention::with_input(|input| {
            Some(crate::convention::groups::strip_media_extension(input.trim()).ends_with(')'))
        })
        .unwrap_or(false)
        && !name_has_technical_tag(tokens)
}

/// `Show (2000) S01E04 Original Name (Translated Name)`: in a
/// single-episode name, a parenthesis closing the name, after episode-title
/// words that follow the episode marker, with no tag (quality, source,
/// codec, language, edition and the like) after the marker, is part of the
/// episode title, not a group. A parenthesis straight after the marker
/// (`Show - 01 (Group)`) or after a tag stays a group, and so does a known
/// release group, and so does one after a name that already holds a
/// bracketed part (`Title (Part 1) (Group)`). Season packs and movies are
/// never read this way.
fn closing_paren_of_untagged_episode_title(
    state: &ParseState,
    tokens: &[Token],
    group: &str,
) -> bool {
    let single_episode = match &state.identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            episode_numbers, ..
        } => episode_numbers.len() == 1,
        ReleaseIdentity::AbsoluteIdentity {
            absolute_episode_numbers,
            ..
        } => absolute_episode_numbers.len() == 1,
        _ => false,
    };
    if !single_episode
        || crate::convention::groups::known_groups()
            .contains_key(&crate::convention::groups::fold_known_key(group))
    {
        return false;
    }
    // A file name's extension follows the parenthesis as its own token.
    let tokens = match tokens.split_last() {
        Some((ext, head))
            if ext.bracket_depth == 0
                && crate::convention::groups::strip_media_extension(&format!("x.{}", ext.raw))
                    == "x" =>
        {
            head
        }
        _ => tokens,
    };
    let Some(last) = tokens.last() else {
        return false;
    };
    if last.bracket_depth != 1 || last.group_id.is_none() {
        return false;
    }
    let Some(marker) = state.identity_token_mask.ones().next_back() else {
        return false;
    };
    // The closing parenthesis's own tokens, and the pick must be exactly them.
    let paren_start = tokens
        .iter()
        .rposition(|token| token.group_id != last.group_id)
        .map_or(0, |index| index + 1);
    // Compared on letters and digits alone, so `(Part-One)` and `(Pt. 1)`
    // match their tokens however the parenthesis was split.
    let fold = |text: &str| {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let paren_text = tokens[paren_start..]
        .iter()
        .map(|token| fold(&token.raw))
        .collect::<String>();
    if paren_start <= marker || paren_text.is_empty() || fold(group) != paren_text {
        return false;
    }
    let between = marker + 1..paren_start;
    if between
        .clone()
        .any(|index| state.metadata_token_mask.contains(index))
    {
        return false;
    }
    // A bracketed part already between the marker and the closing
    // parenthesis (`Title (Part 1) (Group)`) carries the title's own
    // parenthesis, so the closing one stays a group.
    if tokens[between.clone()]
        .iter()
        .any(|token| token.bracket_depth > 0)
    {
        return false;
    }
    let titled = tokens[between].iter().any(|token| token.bracket_depth == 0);
    titled
        && crate::convention::with_input(|input| {
            Some(crate::convention::groups::strip_media_extension(input.trim()).ends_with(')'))
        })
        .unwrap_or(false)
        && !name_has_technical_tag(&tokens[marker + 1..])
}

fn bare_last_word_without_tags(tokens: &[Token], group: &str) -> bool {
    let credit = tokens.len() >= 2
        && matches!(
            tokens[tokens.len() - 2].normalized.as_str(),
            "ОТ" | "BY" | "FROM"
        );
    !credit
        && tokens.last().is_some_and(|last| {
            last.raw == group
                && last.bracket_depth == 0
                && matches!(
                    last.separator_before,
                    SeparatorKind::Dot | SeparatorKind::Space | SeparatorKind::Underscore
                )
        })
        && !tokens.iter().enumerate().any(|(index, token)| {
            let compound = detect_compound_metadata(token.normalized.as_str());
            video_codec_token(tokens, index)
                || compound.quality.is_some()
                || compound.source.is_some()
                || compound.video_codec.is_some()
                || compound.audio_codec.is_some()
        })
}

/// Convention path: a group source whose pick is a tag, site, network or
/// content word yields nothing, so the next source is asked.
fn group_word_allowed(raw_input: &str, group: &str) -> bool {
    // Convention path: a dotted run of three or more words
    // (`Show-S10E15-Un.petit.pas.vers.la-.VFQ`) is an episode title, not a group.
    if crate::convention::groups::dotted_phrase(group) {
        return false;
    }
    // `…x264.AAC2.0-SHOWTiME`: the word hyphen-joined to the end of a dotted
    // scene name is its group even when it spells a network or service.
    // `…1080p.x264-AR`: so is a short capital code joined to the video codec.
    let short_code =
        (2..=3).contains(&group.len()) && group.bytes().all(|b| b.is_ascii_uppercase());
    if crate::convention::groups::network_word(group) || short_code {
        let name = crate::convention::groups::strip_media_extension(raw_input.trim());
        if name
            .strip_suffix(group)
            .and_then(|rest| rest.strip_suffix('-'))
            .is_some_and(|rest| {
                !rest.contains(' ')
                    && rest.ends_with(|c: char| c.is_ascii_alphanumeric())
                    && (!short_code || {
                        let last = rest.rsplit(['.', '-', '_']).next().unwrap_or_default();
                        VIDEO_CODEC_WORDS.contains(&last.to_ascii_uppercase().as_str())
                    })
            })
        {
            return true;
        }
    }
    if crate::convention::groups::bracketed_language_code(raw_input, group) {
        return false;
    }
    let trimmed = raw_input.trim_start();
    let lead = trimmed
        .strip_prefix('[')
        .or_else(|| trimmed.strip_prefix('【'))
        .is_some_and(|rest| rest.starts_with(group));
    crate::convention::groups::not_group_class(group, lead).is_none()
}

fn infer_release_group_from_sources(
    state: &ParseState,
    tokens: &[Token],
    raw_input: &str,
    facet_hint: ContextFacetHint,
) -> Option<String> {
    let allowed = |group: &String| group_word_allowed(raw_input, group);
    let title_zones = contiguous_token_ranges(state.title_token_indices.as_slice());
    // Russian tracker layout (spaced, not a dotted scene name): a resolution
    // or a trailing `| D` voice tag is not a group; only a leading `[Group]`,
    // an `от Group` credit or a `by Group` names one.
    if crate::convention::active_branch() == Some(crate::convention::Branch::RussianTracker)
        && raw_input.contains(' ')
    {
        return infer_leading_release_group(tokens, raw_input)
            .filter(allowed)
            .or_else(|| crate::convention::groups::ot_credit(raw_input).filter(allowed))
            .or_else(|| {
                crate::convention::russian::by_release_group(tokens, raw_input)
                    .and_then(|group| crate::convention::groups::cut_at_pipe(&group))
                    .filter(allowed)
            });
    }
    // Convention path: the leading bracket the reading took as the title
    // (`[Title 第三部][第01-24话]`, `[Show Name].S02E01`) is not also the group.
    let leading_is_title = crate::convention::active_branch()
        == Some(crate::convention::Branch::CjkFansub)
        && leading_release_group_token_range(tokens).is_some_and(|range| {
            state
                .title_token_indices
                .iter()
                .any(|index| (range.start_token..range.end_token).contains(index))
        });
    use crate::convention::groups;
    // Convention path: a file extension (`2B1C.m4v`) is not part of the group.
    let unfragment = |group: String| {
        let kept = groups::strip_media_extension(group.trim());
        (!kept.is_empty()).then(|| kept.to_string())
    };
    (!leading_is_title)
        .then(|| infer_leading_release_group(tokens, raw_input))
        .flatten()
        .filter(allowed)
        .or_else(|| {
            infer_release_group_from_token_suffix(state, tokens, facet_hint)
                .and_then(unfragment)
                .filter(allowed)
        })
        .or_else(|| {
            infer_state_release_group(state, tokens, title_zones.as_slice())
                .and_then(unfragment)
                .filter(allowed)
        })
}

/// A video codec token: `x264`, `HEVC`, `AV1`, or the number of a dotted
/// `H.264`.
pub(crate) fn video_codec_token(tokens: &[Token], index: usize) -> bool {
    let text = tokens[index].normalized.as_str();
    matches!(
        text,
        "X264"
            | "X265"
            | "H264"
            | "H265"
            | "H266"
            | "HEVC"
            | "AVC"
            | "AV1"
            | "VP9"
            | "XVID"
            | "DIVX"
    ) || (matches!(text, "264" | "265" | "266")
        && index > 0
        && tokens[index - 1].normalized == "H"
        && tokens[index].separator_before == SeparatorKind::Dot)
}

fn infer_release_group_from_token_suffix(
    state: &ParseState,
    tokens: &[Token],
    facet_hint: ContextFacetHint,
) -> Option<String> {
    let title_zones = contiguous_token_ranges(state.title_token_indices.as_slice());
    for index in (0..tokens.len()).rev() {
        let Some(token) = tokens.get(index) else {
            continue;
        };
        if token.separator_before != SeparatorKind::Hyphen
            || !(release_group_part_is_valid(token, false) || numeric_release_group_suffix(token))
            || (is_compound_metadata_suffix(tokens, index) && !numeric_release_group_suffix(token))
            || (numeric_release_group_suffix(token)
                && !numeric_release_group_suffix_has_technical_prefix(tokens, index))
        {
            continue;
        }
        let range = if numeric_release_group_suffix(token) {
            TokenRange {
                start_token: index,
                end_token: index + 1,
            }
        } else {
            let mut range = release_group_suffix_range(state, tokens, index, facet_hint);
            // `-jAh.NLsub`: a language tag after the group is not part of it,
            // nor is a file or part marker (`-Group.sample`, `-Group.nfo`,
            // `-Group.pt1`).
            while range.end_token > range.start_token + 1
                && (is_explicit_language_metadata_token(
                    tokens[range.end_token - 1].normalized.as_str(),
                ) || group_file_tail(&tokens[range.end_token - 1]))
            {
                range.end_token -= 1;
            }
            range
        };
        if !release_group_suffix_range_allowed(state, tokens, range, title_zones.as_slice()) {
            continue;
        }
        return Some(render_token_range_preserving_separators(tokens, range));
    }

    infer_terminal_release_group(state, tokens, title_zones.as_slice())
}

fn numeric_release_group_suffix_has_technical_prefix(tokens: &[Token], index: usize) -> bool {
    let Some(previous) = index
        .checked_sub(1)
        .and_then(|previous| tokens.get(previous))
    else {
        return false;
    };
    if previous.separator_before == SeparatorKind::Hyphen
        && parse_numeric_token(previous.normalized.as_str()).is_some()
    {
        return false;
    }
    let compound = detect_compound_metadata(previous.normalized.as_str());
    compound.quality.is_some()
        || compound.source.is_some()
        || compound.video_codec.is_some()
        || compound.audio_codec.is_some()
        || compound.audio_channels.is_some()
        || normalize_source_token(previous.normalized.as_str()).is_some()
        || VideoCodec::parse(previous.normalized.as_str()).is_some()
}

fn release_group_suffix_range_allowed(
    state: &ParseState,
    tokens: &[Token],
    range: TokenRange,
    title_zones: &[TokenRange],
) -> bool {
    if range.start_token >= range.end_token
        || range_follows_episode_title_separator(state, tokens, range)
    {
        return false;
    }
    if (range.start_token..range.end_token).any(|index| state.identity_token_mask.contains(index)) {
        return false;
    }
    if title_zones
        .iter()
        .any(|title_range| overlaps_range(*title_range, Some(range)))
    {
        return false;
    }
    if range_is_embedded_in_larger_group(tokens, range) && !bracketed_tag_run_group(tokens, range) {
        return false;
    }
    if range_is_metadata_marker(tokens, range) {
        return false;
    }
    // A suffix group closes the name's tag run: a source or resolution tag
    // after it, outside brackets (`-S05E07-Word Word-BD-Remux.1080p`), means
    // the hyphen opened running text instead.
    if tokens[range.start_token].bracket_depth == 0
        && tokens[range.end_token.min(tokens.len())..]
            .iter()
            .any(|token| {
                token.bracket_depth == 0 && {
                    let compound = detect_compound_metadata(token.normalized.as_str());
                    compound.quality.is_some() || compound.source.is_some()
                }
            })
    {
        return false;
    }
    // ` - Word Word`: a spaced dash followed by more words outside brackets
    // opens a title, not a suffix group.
    if tokens[range.start_token].bracket_depth == 0
        && tokens[range.start_token].separator_before_has_space
        && tokens
            .get(range.end_token)
            .is_some_and(|token| token.bracket_depth == 0)
    {
        return false;
    }
    if range_is_standalone_short_group(tokens, range) {
        return true;
    }
    has_release_group_suffix_context(state, tokens, range.start_token)
}

fn infer_state_release_group(
    state: &ParseState,
    tokens: &[Token],
    title_zones: &[TokenRange],
) -> Option<String> {
    let release_group = state.release_group.as_deref()?;
    let range = find_phrase_span(tokens, release_group)?;
    if range_follows_episode_title_separator(state, tokens, range) {
        return None;
    }
    if (range.start_token..range.end_token).any(|index| state.identity_token_mask.contains(index)) {
        return None;
    }
    if title_zones
        .iter()
        .any(|title_range| overlaps_range(*title_range, Some(range)))
    {
        return None;
    }
    if range_is_metadata_marker(tokens, range) || range_is_embedded_in_larger_group(tokens, range) {
        return None;
    }
    Some(release_group.to_string())
}

fn range_is_standalone_short_group(tokens: &[Token], range: TokenRange) -> bool {
    let Some(group_id) = tokens
        .get(range.start_token)
        .and_then(|token| token.group_id)
    else {
        return false;
    };
    let group_indices = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| (token.group_id == Some(group_id)).then_some(index))
        .collect::<Vec<_>>();
    let Some(group_start) = group_indices.first().copied() else {
        return false;
    };
    let Some(group_end) = group_indices.last().map(|index| index + 1) else {
        return false;
    };
    group_start == range.start_token
        && group_end == range.end_token
        && range.end_token.saturating_sub(range.start_token) <= 3
}

/// `[2160p.WEB-DL.H265.AAC.2.0.English-Group]`: a bracket holding a dotted tag
/// run ends with its group, hyphen-joined to the last tag.
fn bracketed_tag_run_group(tokens: &[Token], range: TokenRange) -> bool {
    if range.end_token != range.start_token + 1 {
        return false;
    }
    let first = &tokens[range.start_token];
    let Some(group_id) = first.group_id else {
        return false;
    };
    let members = || {
        tokens
            .iter()
            .enumerate()
            .filter(move |(_, token)| token.group_id == Some(group_id))
    };
    let Some(start) = members().map(|(index, _)| index).next() else {
        return false;
    };
    first.separator_before == SeparatorKind::Hyphen
        && !first.separator_before_has_space
        && start < range.start_token
        && members().all(|(index, _)| index <= range.start_token)
        // The bracket closes the name (a file extension may follow).
        && tokens[range.end_token..].iter().all(|token| {
            token.separator_before == SeparatorKind::Dot
                && matches!(token.normalized.as_str(), "MKV" | "MP4" | "AVI" | "TS" | "M4V")
        })
        && members().all(|(index, token)| index == start || !token.separator_before_has_space)
        && members().any(|(index, token)| {
            index < range.start_token && {
                let compound = detect_compound_metadata(token.normalized.as_str());
                compound.quality.is_some() || compound.source.is_some()
            }
        })
}

fn range_is_embedded_in_larger_group(tokens: &[Token], range: TokenRange) -> bool {
    let Some(group_id) = tokens
        .get(range.start_token)
        .and_then(|token| token.group_id)
    else {
        return false;
    };
    let group_indices = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| (token.group_id == Some(group_id)).then_some(index))
        .collect::<Vec<_>>();
    let Some(group_start) = group_indices.first().copied() else {
        return false;
    };
    let Some(group_end) = group_indices.last().map(|index| index + 1) else {
        return false;
    };
    group_start != range.start_token || group_end != range.end_token
}

fn range_follows_episode_title_separator(
    state: &ParseState,
    tokens: &[Token],
    range: TokenRange,
) -> bool {
    let Some(previous_index) = range.start_token.checked_sub(1) else {
        return false;
    };
    let previous = &tokens[previous_index];
    let first = &tokens[range.start_token];
    // A spaced separator after the episode identity introduces the episode
    // title; it is not the attached suffix used for a release group.
    state.identity_token_mask.contains(previous_index)
        && first.group_id.is_none()
        && first.separator_before == SeparatorKind::Hyphen
        && first.span.start.saturating_sub(previous.span.end) > 1
}

fn range_is_metadata_marker(tokens: &[Token], range: TokenRange) -> bool {
    let range_len = range.end_token.saturating_sub(range.start_token);
    (range.start_token..range.end_token).any(|index| {
        tokens.get(index).is_some_and(|token| {
            let normalized = token.normalized.as_str();
            (token.group_id.is_some() && matches!(normalized, "CAST" | "EDITION"))
                || !(release_group_part_is_valid(token, index > range.start_token)
                    || (range_len == 1 && numeric_release_group_suffix(token)))
                || (is_explicit_language_metadata_token(normalized)
                    && !(range_len == 1 && short_code_after_codec(tokens, index)))
                || is_release_flag_metadata_token(normalized)
                || (range_len == 1
                    && normalize_standalone_streaming_service(normalized).is_some()
                    && !(terminal_word_after_tech(tokens, index)))
                || parse_special_kind(normalized).is_some()
        })
    })
}

/// Video codec words a scene name ends its tag run with.
const VIDEO_CODEC_WORDS: &[&str] = &[
    "X264", "X265", "H264", "H265", "264", "265", "HEVC", "AVC", "AV1", "XVID", "DIVX",
];

/// `…1080p.x264-AR`: a two- or three-letter capital code hyphen-joined to the
/// video codec that ends the name is the group, not a language.
fn short_code_after_codec(tokens: &[Token], index: usize) -> bool {
    let raw = tokens[index].raw.as_str();
    (2..=3).contains(&raw.len())
        && raw.bytes().all(|b| b.is_ascii_uppercase())
        && terminal_word_after_tech(tokens, index)
        && video_codec_token(tokens, index - 1)
}

/// `…x264.AAC2.0-SHOWTiME`, `…x264-HBO`: the last word of the name, joined by a
/// hyphen to a codec or audio tag, is the group whatever it spells.
fn terminal_word_after_tech(tokens: &[Token], index: usize) -> bool {
    let token = &tokens[index];
    index + 1 == tokens.len()
        && index > 0
        && token.bracket_depth == 0
        && token.separator_before == SeparatorKind::Hyphen
        && !token.separator_before_has_space
        && {
            let before = tokens[index - 1].normalized.as_str();
            let compound = detect_compound_metadata(before);
            video_codec_token(tokens, index - 1)
                || compound.video_codec.is_some()
                || compound.audio_codec.is_some()
                || compound.audio_channels.is_some()
                || (before.len() == 1
                    && before.bytes().all(|b| b.is_ascii_digit())
                    && index >= 2
                    && {
                        // `DD5.1-…`: Dolby Digital with its channel count.
                        let codec = tokens[index - 2].normalized.as_str();
                        detect_compound_metadata(codec).audio_codec.is_some()
                            || codec.strip_prefix("DD").is_some_and(|rest| {
                                !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())
                            })
                    })
        }
}

fn has_release_group_suffix_context(state: &ParseState, tokens: &[Token], index: usize) -> bool {
    let metadata_before = state
        .metadata
        .token_indices
        .iter()
        .any(|metadata_index| *metadata_index < index);
    if metadata_before {
        return true;
    }

    let start = index.saturating_sub(8);
    tokens[start..index].iter().any(|token| {
        let normalized = token.normalized.as_str();
        let compound = detect_compound_metadata(normalized);
        compound.quality.is_some()
            || compound.source.is_some()
            || compound.video_codec.is_some()
            || compound.audio_codec.is_some()
            || compound.audio_channels.is_some()
            || parse_standard_episode_token(normalized).is_some()
            || parse_season_token(normalized).is_some()
    })
}

fn release_group_suffix_range(
    state: &ParseState,
    tokens: &[Token],
    index: usize,
    facet_hint: ContextFacetHint,
) -> TokenRange {
    let mut start_token = index;
    // Walk back across the contiguous hyphen run so a multi-part anime group
    // (`Group-Raws`, `Erai-raws`) is not truncated to its final element. Series
    // and movie releases keep the previous single-token rule, where a suffix
    // like `-Goki-TAoE` or `-Qorl-VRT3X` is read as tag plus terminal group.
    // The run stops at anything that is not a valid group part (`x265`,
    // `WEB-DL`) and at a token the beam already read as the episode identity,
    // so `S02E01 - Group` cannot become the group `S02E01-Group`.
    let anime = facet_hint == ContextFacetHint::Anime;
    let max_steps = if anime { 3 } else { 1 };
    while start_token > 0 && index - start_token < max_steps {
        let previous_index = start_token - 1;
        let Some(previous) = tokens.get(previous_index) else {
            break;
        };
        let hyphen_joined = previous.separator_before == SeparatorKind::Hyphen;
        // A single-letter suffix can continue a dot-delimited group (`.Files-x`).
        // Otherwise preserve the terminal-group convention (`.Tag-GROUP`).
        let dot_delimited_compound = previous.separator_before == SeparatorKind::Dot
            && tokens[start_token].separator_before == SeparatorKind::Hyphen
            && tokens[start_token].raw.len() == 1;
        let current_depth = tokens
            .get(start_token)
            .map_or_default(|token| token.bracket_depth);
        let same_group = previous.group_id.is_some()
            && previous.group_id == tokens.get(start_token).and_then(|token| token.group_id)
            && previous.bracket_depth == current_depth;
        if state.identity_token_mask.contains(previous_index)
            || previous.bracket_depth != current_depth
            || (!hyphen_joined && !same_group && !dot_delimited_compound)
            || !release_group_part_is_valid(previous, false)
            || (!anime && previous.raw.len() > 3 && !dot_delimited_compound)
        {
            break;
        }
        start_token = previous_index;
    }
    // `H.264-Group-Raws`, `XviD-Sweet-Star`: a hyphen chain written straight
    // after a video codec is the group whole, however long its parts.
    {
        let joined = |at: usize| {
            at > 0
                && tokens[at].separator_before == SeparatorKind::Hyphen
                && !tokens[at].separator_before_has_space
                && tokens[at - 1].bracket_depth == tokens[at].bracket_depth
                && !state.identity_token_mask.contains(at - 1)
        };
        let mut first = index;
        while index - first < 2
            && joined(first)
            && !video_codec_token(tokens, first - 1)
            && joined(first - 1)
            && release_group_part_is_valid(&tokens[first - 1], false)
        {
            first -= 1;
        }
        if first < start_token && joined(first) && video_codec_token(tokens, first - 1) {
            start_token = first;
        }
    }

    let unit = ParseUnit {
        token_range: TokenRange::new(start_token, index + 1),
        kind: UnitKind::Token,
        normalized_tokens: tokens
            .get(start_token)
            .map_or_default(|token| vec![token.normalized.clone()]),
        has_strong_anchor: false,
        has_metadata_role: false,
    };
    release_group_token_range(&unit, tokens)
}

fn infer_terminal_release_group(
    state: &ParseState,
    tokens: &[Token],
    title_zones: &[TokenRange],
) -> Option<String> {
    let index = tokens.len().checked_sub(1)?;
    let token = tokens.get(index)?;
    if !matches!(
        token.separator_before,
        SeparatorKind::Dot | SeparatorKind::Space | SeparatorKind::Underscore
    ) || !release_group_part_is_valid(token, false)
        || !terminal_release_group_context(tokens, index)
    {
        return None;
    }
    let range = TokenRange {
        start_token: index,
        end_token: index + 1,
    };
    if !release_group_suffix_range_allowed(state, tokens, range, title_zones) {
        return None;
    }

    Some(render_token_range_preserving_separators(tokens, range))
}

fn terminal_release_group_context(tokens: &[Token], index: usize) -> bool {
    let start = index.saturating_sub(4);
    tokens[start..index].iter().any(|token| {
        let normalized = token.normalized.as_str();
        let compound = detect_compound_metadata(normalized);
        compound.source.is_some()
            || compound.audio_codec.is_some()
            || compound.audio_channels.is_some()
            || matches!(
                normalized,
                "TURKCE" | "TURKISH" | "ENGLISH" | "FRENCH" | "GERMAN" | "ITALIAN" | "DUAL"
            )
    })
}

fn parse_identity_at(
    family: ParseFamily,
    tokens: &[Token],
    index: usize,
    context: &ContextIndex,
) -> Option<(ReleaseIdentity, usize, i32, &'static str)> {
    // A channel layout beside an audio codec (`[EAC3 2.0]`, `AAC2.0`) is the
    // audio track, whatever the catalog holds. Letting its digit open an
    // identity reads `2` as an episode, and a catalog that happens to carry
    // absolute 2 would then reward that reading over the release's own
    // `SxxEyy`.
    if family != ParseFamily::Movie && is_audio_channel_layout_digit(tokens, index) {
        return None;
    }
    // Likewise the number of a split video codec (`MPEG-2`, `H-264`) names the
    // video track, never an episode.
    if family != ParseFamily::Movie && is_split_codec_number(tokens, index) {
        return None;
    }
    // An episode-shaped revision inside an exact known title remains title text.
    if split_episode_revision(&tokens.get(index)?.normalized).is_some()
        && context.aliases.iter().any(|alias| {
            !alias.tokens.is_empty()
                && tokens
                    .windows(alias.tokens.len())
                    .enumerate()
                    .any(|(start, window)| {
                        (start..start + window.len()).contains(&index)
                            && window
                                .iter()
                                .zip(&alias.tokens)
                                .all(|(token, expected)| token.normalized == *expected)
                    })
        })
    {
        return None;
    }
    // `Title / S1E1-16 of 16 (...)` describes the whole season, not sixteen
    // split episodes. Do not retain competing range identities for the same
    // coordinates: automatic acquisition routes these by pack type.
    if matches!(
        family,
        ParseFamily::StandardEpisode | ParseFamily::EpisodeRangePack
    ) && parse_complete_standard_episode_range_at(tokens, index).is_some()
    {
        return None;
    }
    match family {
        ParseFamily::Movie => None,
        ParseFamily::StandardEpisode => {
            if let Some((season, episode_numbers, consumed)) =
                parse_parenthetical_standard_after_absolute_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    42,
                    "family:standard_episode_with_absolute_prefix",
                ));
            }
            if parse_mixed_season_scope_at(tokens, index).is_some() {
                return None;
            }
            if let Some((season, episode_numbers, last_token)) =
                parse_hyphenated_standard_episode_range_at(tokens, index, false)
            {
                let score = if episode_numbers.len() > 1 { 32 } else { 28 };
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers,
                    },
                    last_token,
                    score,
                    "family:standard_episode_range",
                ));
            }
            if let Some((season, episode_numbers)) =
                parse_standard_episode_token(tokens.get(index)?.normalized.as_str())
            {
                let score = if episode_numbers.len() > 1 { 32 } else { 28 };
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers,
                    },
                    index,
                    score,
                    "family:standard_episode",
                ));
            }
            if context.facet_hint == ContextFacetHint::Series
                && let Some((episode_numbers, last_token)) = spaced_episode_label_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season: Some(1),
                        episode_numbers,
                    },
                    last_token,
                    28,
                    "family:standard_episode_label",
                ));
            }
            if let Some((season, episode_numbers, consumed)) =
                parse_split_standard_episode_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    30,
                    "family:standard_episode_split",
                ));
            }
            if let Some((season, episode_numbers, consumed)) =
                parse_season_keyword_episode_at(tokens, index).filter(|(season, episodes, _)| {
                    !(tokens[index].normalized == "SEASON"
                        && (lattice::unnumbered_season_dash(tokens, index + 1)
                            || lattice::numbered_season_word_dash(tokens, index + 1)))
                        // `Season (1993-1994)`: a span of years dates the
                        // season; it numbers neither season nor episode.
                        && !(matches!(
                                (season, episodes.as_slice()),
                                (Some(s), [e]) if (1900..=2099).contains(s)
                                    && (1900..=2099).contains(e)
                                    && e > s
                            ))
                })
            {
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season,
                        episode_numbers,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    40,
                    "family:standard_episode_season_dash",
                ));
            }
            if let Some(season) = parse_season_token(tokens.get(index)?.normalized.as_str())
                && let Some(episode_number) = context_episode_for_season(context, season)
            {
                return Some((
                    ReleaseIdentity::StandardEpisodeIdentity {
                        season: Some(season),
                        episode_numbers: vec![episode_number],
                    },
                    index,
                    30,
                    "context:season_episode_hint",
                ));
            }
            None
        }
        ParseFamily::DailyEpisode => {
            // A date with its dots stripped is a series reading only: a movie
            // or anime name with a year and two numbers is not a daily show.
            let stripped_dates = !matches!(
                context.facet_hint,
                ContextFacetHint::Movie | ContextFacetHint::Anime
            );
            parse_daily_at(tokens, index, stripped_dates).map(|(air_date, consumed, part)| {
                (
                    ReleaseIdentity::DailyIdentity { air_date, part },
                    consumed.iter().max().copied().unwrap_or(index),
                    34,
                    "family:daily",
                )
            })
        }
        ParseFamily::AnimeAbsolute => {
            if context.facet_hint == ContextFacetHint::Anime
                && let Some((absolute_episode_numbers, last_token)) =
                    spaced_episode_label_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::AbsoluteIdentity {
                        absolute_episode_numbers,
                        version: None,
                        season_hint: None,
                    },
                    last_token,
                    30,
                    "family:anime_absolute_label",
                ));
            }
            // Convention path: `Part 3` numbers a part, not an episode.
            parse_anime_absolute_at(tokens, index, context)
                .filter(|_| !lattice::follows_part_marker(tokens, index))
                .filter(|_| !lattice::plus_film_number(tokens, index))
                // `S03E24-25`: see `written_season_episode_marker`.
                .filter(|_| {
                    !(index > 0
                        && tokens[index].separator_before == SeparatorKind::Hyphen
                        && written_season_episode_marker(&tokens[index - 1].normalized))
                })
                .map(|(absolute_episode_numbers, version)| {
                    (
                        ReleaseIdentity::AbsoluteIdentity {
                            absolute_episode_numbers,
                            version,
                            season_hint: None,
                        },
                        index,
                        30,
                        "family:anime_absolute",
                    )
                })
        }
        ParseFamily::SeasonPack => {
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_multi_season_bounded_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    54,
                    "family:range_pack_multi_season_bounded",
                ));
            }
            if tokens[index].normalized == "SEASON"
                && tokens
                    .get(index + 1)
                    .is_some_and(|next| parse_numeric_token(next.normalized.as_str()).is_some())
                && (lattice::unnumbered_season_dash(tokens, index + 1)
                    || lattice::numbered_season_word_dash(tokens, index + 1))
            {
                return None;
            }
            parse_season_pack_at(tokens, index).map(
                |SeasonPackParse {
                     seasons,
                     consumed,
                     is_partial,
                     season_part,
                     is_series_pack,
                 }| {
                    let explicit = tokens
                        .get(index)
                        .is_some_and(|token| token.normalized == "SEASON");
                    (
                        ReleaseIdentity::SeasonPackIdentity {
                            seasons,
                            is_partial,
                            season_part,
                            is_series_pack,
                        },
                        consumed.iter().max().copied().unwrap_or(index),
                        if is_series_pack && is_partial {
                            54
                        } else if is_series_pack {
                            50
                        } else if explicit {
                            38
                        } else {
                            30
                        },
                        "family:season_pack",
                    )
                },
            )
        }
        ParseFamily::EpisodeRangePack => {
            if let Some(range) = season_scoped_range_after(tokens, index).filter(|range| {
                range
                    .consumed
                    .iter()
                    .any(|token| parse_localized_collection_range_at(tokens, *token).is_some())
            }) {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season: range.season,
                        range_start: range.range_start,
                        range_end: range.range_end,
                    },
                    range.consumed.iter().max().copied().unwrap_or(index),
                    44,
                    "family:range_pack_localized_season",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_series_qualified_bounded_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    56,
                    "family:range_pack_series_qualified",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_complete_season_bounded_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    46,
                    "family:range_pack_complete_season_bounded",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_multi_season_bounded_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    54,
                    "family:range_pack_multi_season_bounded",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_standard_episode_range_pack_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    44,
                    "family:range_pack_standard_episode",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_parenthetical_season_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    42,
                    "family:range_pack_parenthetical_season",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_batch_season_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    40,
                    "family:range_pack_batch_season",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_labeled_range_pack_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    if season.is_some() { 42 } else { 36 },
                    "family:range_pack_labeled",
                ));
            }
            if let Some(RangePackParse {
                season,
                range_start,
                range_end,
                consumed,
            }) = parse_localized_collection_range_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::RangePackIdentity {
                        season,
                        range_start,
                        range_end,
                    },
                    consumed.iter().max().copied().unwrap_or(index),
                    if season.is_some() { 42 } else { 36 },
                    "family:range_pack_localized_collection",
                ));
            }
            // A bare range directly after a season marker ("Season 1 - 001-020")
            // is the same claim as the season-scoped episode span; emitting a
            // season-less duplicate here only manufactures ambiguity against
            // the standard-episode interpretation.
            if range_directly_follows_season_marker(tokens, index)
                && !lattice::unnumbered_season_dash(tokens, index)
            {
                return None;
            }
            if lattice::part_number_then_episode(tokens, index) {
                return None;
            }
            parse_range_pack_at(tokens, index).map(|range| {
                (
                    ReleaseIdentity::RangePackIdentity {
                        season: range.season,
                        range_start: range.range_start,
                        range_end: range.range_end,
                    },
                    range.consumed.iter().max().copied().unwrap_or(index),
                    30,
                    "family:range_pack",
                )
            })
        }
        ParseFamily::Special => {
            if let Some((special_kind, episode_hint, last_token)) =
                parse_numbered_special_at(tokens, index)
            {
                return Some((
                    ReleaseIdentity::SpecialIdentity {
                        special_kind,
                        season_hint: None,
                        episode_hint: Some(episode_hint),
                    },
                    last_token,
                    44,
                    "family:numbered_special",
                ));
            }
            parse_special_kind(tokens.get(index)?.normalized.as_str()).map(|special_kind| {
                let episode_hint = special_episode_hint_around(tokens, index);
                (
                    ReleaseIdentity::SpecialIdentity {
                        special_kind,
                        season_hint: None,
                        episode_hint,
                    },
                    index,
                    if episode_hint.is_some() { 34 } else { 24 },
                    "family:special",
                )
            })
        }
        ParseFamily::Unknown => None,
    }
}

fn parse_numbered_special_at(
    tokens: &[Token],
    index: usize,
) -> Option<(ParsedSpecialKind, u32, usize)> {
    if is_parenthesized_title_year(tokens, index) {
        // `Doraemon (2005) (2005) - S04E11 - 121 - Special Effects ...`: the
        // premiere year is a name qualifier, not the number of a special.
        return None;
    }
    let episode_hint = parse_numeric_token(tokens.get(index)?.normalized.as_str())?;
    for candidate_index in index + 1..=(index + 3).min(tokens.len().saturating_sub(1)) {
        let candidate = tokens.get(candidate_index)?;
        if !matches!(
            candidate.separator_before,
            SeparatorKind::Hyphen
                | SeparatorKind::Space
                | SeparatorKind::Dot
                | SeparatorKind::OpenBracket
                | SeparatorKind::OpenParen
        ) {
            continue;
        }
        if let Some(special_kind) = parse_special_kind(candidate.normalized.as_str()) {
            return Some((special_kind, episode_hint, candidate_index));
        }
    }
    None
}

fn special_episode_hint_around(tokens: &[Token], index: usize) -> Option<u32> {
    index
        .checked_sub(1)
        .and_then(|previous_index| tokens.get(previous_index))
        .filter(|token| {
            matches!(
                token.separator_after,
                SeparatorKind::Hyphen
                    | SeparatorKind::Space
                    | SeparatorKind::Dot
                    | SeparatorKind::CloseBracket
                    | SeparatorKind::CloseParen
                    | SeparatorKind::Boundary
            ) || tokens
                .get(index)
                .is_some_and(|special| special.separator_before == SeparatorKind::Hyphen)
        })
        .and_then(|token| parse_numeric_token(token.normalized.as_str()))
        .or_else(|| {
            tokens
                .get(index + 1)
                .filter(|token| {
                    matches!(
                        token.separator_before,
                        SeparatorKind::Hyphen | SeparatorKind::Space | SeparatorKind::Dot
                    )
                })
                .and_then(|token| parse_numeric_token(token.normalized.as_str()))
        })
}

fn consume_unit_metadata(
    state: &mut ParseState,
    unit: &ParseUnit,
    tokens: &[Token],
    annotations: &[TokenAnnotations],
) {
    if matches!(unit.kind, UnitKind::BracketGroup(_))
        && unit.token_range.end_token == unit.token_range.start_token + 2
        && is_dual_audio_pair(
            tokens
                .get(unit.token_range.start_token)
                .map_or_default(|token| token.normalized.as_str()),
            tokens
                .get(unit.token_range.start_token + 1)
                .map_or_default(|token| token.normalized.as_str()),
        )
    {
        state.score += 6;
        state.reasons.push(reason("metadata:dual_audio", 6, None));
        for index in unit.token_range.start_token..unit.token_range.end_token {
            state.consumed_tokens.insert(index);
            record_metadata_token(state, index);
        }
        return;
    }
    if matches!(unit.kind, UnitKind::BracketGroup(_))
        && unit.token_range.end_token == unit.token_range.start_token + 2
        && state.metadata.video_codec.is_none()
        && let Some(codec) = parse_split_video_codec(
            tokens
                .get(unit.token_range.start_token)
                .map_or_default(|token| token.normalized.as_str()),
            tokens
                .get(unit.token_range.start_token + 1)
                .map(|token| token.normalized.as_str()),
        )
    {
        state.metadata.video_codec = Some(codec.to_string());
        state.metadata.video_codec_span = Some(unit.token_range);
        state.score += 8;
        state.reasons.push(reason("metadata:video_codec", 8, None));
        for index in unit.token_range.start_token..unit.token_range.end_token {
            state.consumed_tokens.insert(index);
            record_metadata_token(state, index);
        }
        return;
    }
    for index in unit.token_range.start_token..unit.token_range.end_token {
        let Some(token) = tokens.get(index) else {
            continue;
        };
        let Some(annotation) = annotations.get(index) else {
            continue;
        };
        let compound = detect_compound_metadata(token.normalized.as_str());

        if state.metadata.year.is_none()
            && let Some(year) = parse_year(token.normalized.as_str())
        {
            state.metadata.year = Some(year);
            state.metadata.year_span = Some(TokenRange {
                start_token: index,
                end_token: index + 1,
            });
            state.score += 12;
            state.reasons.push(reason("metadata:year", 12, None));
            state.consumed_tokens.insert(index);
            record_metadata_token(state, index);
            continue;
        }
        if state.metadata.quality.is_none()
            && let Some(quality) = compound.quality.as_deref()
        {
            state.metadata.quality = Some(quality.to_string());
            state.metadata.quality_span = Some(TokenRange {
                start_token: index,
                end_token: index + 1,
            });
            state.score += 10;
            state.reasons.push(reason("metadata:quality", 10, None));
            state.consumed_tokens.insert(index);
            record_metadata_token(state, index);
        }
        if state.metadata.source.is_none()
            && let Some(source) = compound.source
        {
            // Bare `WEB` may open a hyphenated `WEB-Rip`; read it with its neighbor.
            state.metadata.source = Some(if token.normalized == "WEB" {
                coalesce_source(tokens, index)
            } else {
                source.to_string()
            });
            state.metadata.source_span = Some(source_span_for_token(tokens, index));
            state.score += 10;
            state.reasons.push(reason("metadata:source", 10, None));
            mark_metadata_span(
                state,
                state.metadata.source_span.unwrap_or(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                }),
            );
        }
        match annotation.primary_role {
            TokenRole::Quality if state.metadata.quality.is_none() => {
                state.metadata.quality = Some(token.raw.clone());
                state.metadata.quality_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 10;
                state.reasons.push(reason("metadata:quality", 10, None));
                record_metadata_token(state, index);
            }
            TokenRole::Source if state.metadata.source.is_none() => {
                state.metadata.source = Some(coalesce_source(tokens, index));
                state.metadata.source_span = Some(source_span_for_token(tokens, index));
                state.score += 10;
                state.reasons.push(reason("metadata:source", 10, None));
                mark_metadata_span(
                    state,
                    state.metadata.source_span.unwrap_or(TokenRange {
                        start_token: index,
                        end_token: index + 1,
                    }),
                );
            }
            TokenRole::VideoCodec if state.metadata.video_codec.is_none() => {
                state.metadata.video_codec = Some(
                    compound
                        .video_codec
                        .map(str::to_string)
                        .unwrap_or_else(|| token.raw.clone()),
                );
                state.metadata.video_codec_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 8;
                state.reasons.push(reason("metadata:video_codec", 8, None));
                record_metadata_token(state, index);
            }
            TokenRole::AudioCodec if state.metadata.audio_codec.is_none() => {
                state.metadata.audio_codec = Some(
                    compound
                        .audio_codec
                        .map(str::to_string)
                        .unwrap_or_else(|| token.raw.clone()),
                );
                state.metadata.audio_codec_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 8;
                state.reasons.push(reason("metadata:audio_codec", 8, None));
                record_metadata_token(state, index);
            }
            TokenRole::AudioChannels
                if state.metadata.audio_channels.is_none()
                    && audio_channel_has_audio_context(tokens, index) =>
            {
                state.metadata.audio_channels = Some(
                    compound
                        .audio_channels
                        .map(str::to_string)
                        .unwrap_or_else(|| normalize_channels(token.raw.as_str())),
                );
                state.metadata.audio_channels_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 6;
                state
                    .reasons
                    .push(reason("metadata:audio_channels", 6, None));
                record_metadata_token(state, index);
            }
            TokenRole::StreamingService if state.metadata.streaming_service.is_none() => {
                state.metadata.streaming_service = Some(
                    normalize_streaming_service(token.normalized.as_str())
                        .unwrap_or(token.raw.as_str())
                        .to_string(),
                );
                state.metadata.streaming_service_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 4;
                state.reasons.push(reason("metadata:service", 4, None));
                record_metadata_token(state, index);
            }
            TokenRole::Language => {
                state.reasons.push(reason("metadata:language", 1, None));
                record_metadata_token(state, index);
            }
            TokenRole::ReleaseFlag => {
                state.reasons.push(reason("metadata:release_flag", 1, None));
                record_metadata_token(state, index);
            }
            TokenRole::Edition if matches!(token.normalized.as_str(), "PROPER" | "REPACK") => {
                // Revision flags, not editions; enrichment owns the
                // is_proper_upload/is_repack projection. Scores +4 like the
                // edition arm so the flag itself ranks identically (a later
                // real edition may now also be consumed, which is the intent).
                state.score += 4;
                state.reasons.push(reason("metadata:release_flag", 4, None));
                record_metadata_token(state, index);
            }
            TokenRole::Edition
                if state.metadata.edition.is_none()
                    || token.normalized.eq_ignore_ascii_case("REMUX") =>
            {
                state.metadata.edition = Some(token.raw.clone());
                state.metadata.edition_span = Some(TokenRange {
                    start_token: index,
                    end_token: index + 1,
                });
                state.score += 4;
                state.reasons.push(reason("metadata:edition", 4, None));
                record_metadata_token(state, index);
            }
            TokenRole::ExternalId => {
                if let Some((external_id, span)) = parse_external_id_at(tokens, index) {
                    push_unique_external_id(&mut state.metadata.external_ids, external_id);
                    state.metadata.external_id_spans.push(TokenRange {
                        start_token: span.start_token,
                        end_token: span.end_token,
                    });
                    state.score += 8;
                    state.reasons.push(reason("metadata:external_id", 8, None));
                    mark_metadata_span(state, span);
                }
            }
            _ => {}
        }
    }
}

fn record_metadata_token(state: &mut ParseState, index: usize) {
    state.consumed_tokens.insert(index);
    if !state.metadata_token_mask.contains(index) {
        state.metadata_token_mask.insert(index);
        state.metadata.token_indices.push(index);
    }
}

fn mark_metadata_span(state: &mut ParseState, span: TokenRange) {
    for index in span.start_token..span.end_token {
        record_metadata_token(state, index);
    }
}

fn audio_channel_has_audio_context(tokens: &[Token], index: usize) -> bool {
    let start = index.saturating_sub(3);
    let end = (index + 3).min(tokens.len().saturating_sub(1));
    tokens[start..=end]
        .iter()
        .enumerate()
        .any(|(offset, token)| {
            let token_index = start + offset;
            token_index != index && token_has_audio_codec(token.normalized.as_str())
        })
}

/// Whether the token is one digit of a dotted channel layout (`2.0`, `5.1`,
/// `7.1`) with an audio codec nearby in the same bracket or group. The lexer
/// splits `2.0` into `2` and `0` joined by a dot; either half qualifies. The
/// codec may sit a few tokens away (`DTS-HD MA 5.1`, `TrueHD Atmos 7.1`,
/// `AAC LC 2.0`), the same reach [`audio_channel_has_audio_context`] allows,
/// and a codec glued to the head digit (`AAC2.0` lexes as `AAC2`, `0`) counts
/// too.
fn is_audio_channel_layout_digit(tokens: &[Token], index: usize) -> bool {
    let is_digit = |token: &Token| {
        token.normalized.len() == 1 && token.normalized.as_bytes()[0].is_ascii_digit()
    };
    let joined = |head: &Token, tail: &Token| {
        tail.separator_before == SeparatorKind::Dot && same_technical_scope(head, tail)
    };
    let Some(token) = tokens.get(index) else {
        return false;
    };
    if !is_digit(token) {
        return false;
    }
    if let Some(next) = tokens.get(index + 1)
        && is_digit(next)
        && joined(token, next)
    {
        return audio_codec_near_in_scope(tokens, index, index + 1);
    }
    let Some(previous) = index.checked_sub(1).and_then(|before| tokens.get(before)) else {
        return false;
    };
    if !joined(previous, token) {
        return false;
    }
    if is_digit(previous) {
        return audio_codec_near_in_scope(tokens, index - 1, index);
    }
    previous
        .normalized
        .as_bytes()
        .last()
        .is_some_and(u8::is_ascii_digit)
        && token_has_audio_codec(previous.normalized.as_str())
}

/// Whether the token is the number of a codec the lexer split from its name at
/// a hyphen or a dot: a video codec (`MPEG-2`, `MPEG-4`, `H-264`, `X.265`,
/// `VC-1`) or an audio codec (`AC-3`, `E-AC-3`, `EAC.3`).
fn is_split_codec_number(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    let Some(previous) = index.checked_sub(1).and_then(|before| tokens.get(before)) else {
        return false;
    };
    matches!(
        token.separator_before,
        SeparatorKind::Hyphen | SeparatorKind::Dot
    ) && same_technical_scope(previous, token)
        && (parse_split_video_codec(
            previous.normalized.as_str(),
            Some(token.normalized.as_str()),
        )
        .is_some()
            || matches!(
                (previous.normalized.as_str(), token.normalized.as_str()),
                ("AC" | "EAC" | "EC", "3")
            ))
}

/// [`audio_channel_has_audio_context`] for a two-token layout, confined to the
/// layout's own bracket or group so a codec in a neighbouring bracket cannot
/// claim an episode number.
fn audio_codec_near_in_scope(tokens: &[Token], head: usize, tail: usize) -> bool {
    let start = head.saturating_sub(3);
    let end = (tail + 3).min(tokens.len().saturating_sub(1));
    (start..=end)
        .filter(|position| *position != head && *position != tail)
        .filter_map(|position| tokens.get(position))
        .any(|candidate| {
            same_technical_scope(candidate, &tokens[head])
                && token_has_audio_codec(candidate.normalized.as_str())
        })
}

fn token_has_audio_codec(token: &str) -> bool {
    matches!(
        token,
        "AAC"
            | "DD"
            | "DDP"
            | "AC3"
            | "EAC3"
            | "TRUEHD"
            | "DTS"
            | "DTSHD"
            | "DTSMA"
            | "DTSX"
            | "FLAC"
            | "OPUS"
            | "MP3"
            | "PCM"
            | "LPCM"
            | "EC3"
            | "ATMOS"
            | "VORBIS"
    ) || detect_compound_metadata(token).audio_codec.is_some()
}

fn source_span_for_token(tokens: &[Token], index: usize) -> TokenRange {
    let Some(token) = tokens.get(index) else {
        return TokenRange {
            start_token: index,
            end_token: index + 1,
        };
    };
    if token.normalized == "WEB"
        && tokens.get(index + 1).is_some_and(|candidate| {
            candidate.separator_before == SeparatorKind::Hyphen
                && matches!(candidate.normalized.as_str(), "DL" | "RIP")
        })
    {
        return TokenRange {
            start_token: index,
            end_token: index + 2,
        };
    }
    if token.normalized == "DVD"
        && tokens
            .get(index + 1)
            .is_some_and(|candidate| candidate.normalized == "RIP")
    {
        return TokenRange {
            start_token: index,
            end_token: index + 2,
        };
    }
    TokenRange {
        start_token: index,
        end_token: index + 1,
    }
}

fn build_candidate(
    mut state: ParseState,
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    raw_input: &str,
    parser_version: &'static str,
    context_index: &ContextIndex,
    alias_oracle: &AliasOracle,
) -> ReleaseParseCandidate {
    let title_segments = title_segments_for_state(
        tokens,
        state.title_token_indices.as_slice(),
        state.accepted_alias_hits.as_slice(),
        alias_oracle,
    );
    // Convention path: every observed title key comes from the title region
    // only (numbering, season markers, track words and tags stay out).
    let key_indices =
        { crate::convention::titles::title_region(tokens, &state.title_token_indices) };
    let title_segments = {
        with_script_split_segments(segments_within_region(
            title_segments,
            tokens,
            &state.title_token_indices,
            &key_indices,
        ))
    };
    let mut context_title_matches = context_title_matches_for_state(
        tokens,
        state.title_token_indices.as_slice(),
        state.accepted_alias_hits.as_slice(),
        alias_oracle,
    );
    let canonical_context_title = canonical_context_title(context_index);
    let title_context_matched = state.context_evidence.iter().any(|code| {
        matches!(
            code.as_str(),
            "context:title_alias_hit" | "context:title_canonical_hit"
        )
    });
    let fallback_title = fallback_title_from_context(tokens, annotations, context_index);
    // A context name cut short at the name's scope (`Title 1-167`) names only
    // the observed part: the cut-off rest is numbering, never title text.
    let cut_alias_hit = state.accepted_alias_hits.iter().any(|hit| {
        alias_oracle
            .patterns
            .get(hit.pattern_id)
            .is_some_and(|pattern| alias_hit_is_cut(hit, pattern))
    });
    let written_title = canonical_title_has_symbol_in_word(context_index);
    let normalized_title = if title_context_matched && !cut_alias_hit {
        canonical_context_title
            .clone()
            .filter(|_| !written_title)
            .or(fallback_title.clone().filter(|_| !written_title))
            .unwrap_or_else(|| {
                title_segments
                    .iter()
                    .find(|segment| segment.kind == TitleSegmentKind::ObservedPrimary)
                    .map(|segment| segment.normalized.clone())
                    .unwrap_or_else(|| {
                        state
                            .title_token_indices
                            .iter()
                            .filter_map(|index| tokens.get(*index))
                            .map(|token| token.normalized.clone())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
            })
    } else {
        fallback_title
            .clone()
            .filter(|_| !cut_alias_hit)
            .unwrap_or_else(|| {
                title_segments
                    .iter()
                    .find(|segment| segment.kind == TitleSegmentKind::ObservedPrimary)
                    .map(|segment| segment.normalized.clone())
                    .unwrap_or_else(|| {
                        state
                            .title_token_indices
                            .iter()
                            .filter_map(|index| tokens.get(*index))
                            .map(|token| token.normalized.clone())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
            })
    };
    if !matches!(
        &state.identity,
        ReleaseIdentity::StandardEpisodeIdentity { .. }
            | ReleaseIdentity::DailyIdentity { .. }
            | ReleaseIdentity::AbsoluteIdentity { .. }
    ) && tokens.iter().enumerate().any(|(index, _)| {
        !context_title_matches.iter().any(|title_match| {
            (title_match.token_range.start_token..title_match.token_range.end_token)
                .contains(&index)
        }) && !leading_release_group_token_range(tokens)
            .is_some_and(|group| (group.start_token..group.end_token).contains(&index))
            && oversized_season_range_scope_at(tokens, index)
    }) && !state
        .reasons
        .iter()
        .any(|reason| reason.code == "identity:oversized_season_range_scope")
    {
        state
            .reasons
            .push(reason("identity:oversized_season_range_scope", 0, None));
    }
    if !matches!(
        &state.identity,
        ReleaseIdentity::StandardEpisodeIdentity { .. }
            | ReleaseIdentity::DailyIdentity { .. }
            | ReleaseIdentity::AbsoluteIdentity { .. }
            | ReleaseIdentity::MovieIdentity
    ) && tokens.iter().enumerate().any(|(index, _)| {
        !context_title_matches.iter().any(|title_match| {
            (title_match.token_range.start_token..title_match.token_range.end_token)
                .contains(&index)
        }) && !leading_release_group_token_range(tokens)
            .is_some_and(|group| (group.start_token..group.end_token).contains(&index))
            && contradictory_whole_series_extras_scope_at(tokens, index)
    }) && !state
        .reasons
        .iter()
        .any(|reason| reason.code == "identity:contradictory_whole_series_extras_scope")
    {
        state.reasons.push(reason(
            "identity:contradictory_whole_series_extras_scope",
            0,
            None,
        ));
    }
    let mut normalized_title_variants = title_segments
        .iter()
        .map(|segment| {
            // `Name.A.K.A.Other`: the segment spelled the joining word out
            // letter by letter; the title already reads it as one word.
            let collapsed = collapse_aka_tokens(
                segment
                    .normalized
                    .split_whitespace()
                    .map(str::to_string)
                    .collect(),
            )
            .join(" ");
            if collapsed != segment.normalized && collapsed == normalized_title {
                collapsed
            } else {
                segment.normalized.clone()
            }
        })
        .filter(|title| !title.trim().is_empty())
        .fold(Vec::<String>::new(), |mut acc, title| {
            if !acc
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&title))
            {
                acc.push(title);
            }
            acc
        });
    // A title written with `&`, an apostrophe or `×` is also offered in its
    // written form, which keys the way catalog titles key (`&` and an
    // apostrophe separate words; `×` reads as `x`).

    for segment in &title_segments {
        if segment.raw.contains(['&', '\'', '\u{2019}', '×']) {
            let written = segment.raw.replace('×', " x ");
            if !normalized_title_variants
                .iter()
                .any(|title| title.eq_ignore_ascii_case(&written))
            {
                normalized_title_variants.push(written);
            }
        }
    }
    if title_context_matched
        && !cut_alias_hit
        && let Some(canonical) = canonical_context_title.clone()
        && !normalized_title_variants
            .iter()
            .any(|title| title.eq_ignore_ascii_case(&canonical))
    {
        normalized_title_variants.insert(0, canonical);
    }
    if let Some(fallback) = fallback_title
        && !cut_alias_hit
        && !normalized_title_variants
            .iter()
            .any(|title| title.eq_ignore_ascii_case(&fallback))
    {
        normalized_title_variants.push(fallback);
    }
    extend_title_connector_variants(&mut normalized_title_variants, tokens, &key_indices);
    if let Some((season, episode)) = alias_written_season_episode(
        tokens,
        &state.identity,
        &context_title_matches,
        context_index,
    ) {
        state.identity = ReleaseIdentity::StandardEpisodeIdentity {
            season: Some(season),
            episode_numbers: vec![episode],
        };
        state.family = ParseFamily::StandardEpisode;
    }
    if let Some(season) = alias_written_season(tokens, &context_title_matches) {
        let in_catalog = |episode: u32| {
            context_index
                .episodes
                .iter()
                .any(|hint| hint.season == Some(season) && hint.episode == Some(episode))
        };
        // The catalog lists that season: it decides which numbers are the
        // season's. A catalog that lists no season at all leaves a range
        // from the season's first episode to the season.
        let season_listed = context_index
            .episodes
            .iter()
            .any(|hint| hint.season == Some(season));
        let seasonless_catalog = context_index
            .episodes
            .iter()
            .all(|hint| hint.season.is_none());
        let in_scope = |start: u32, end: u32| {
            if season_listed {
                in_catalog(start) && in_catalog(end)
            } else {
                seasonless_catalog && start == 1 && end > start && end <= 52
            }
        };
        match &state.identity {
            // `[Title S2][13-24]` where the catalog name is `Title S2`: the
            // season it writes still numbers the range, when that season has
            // those episodes.
            ReleaseIdentity::RangePackIdentity {
                season: None,
                range_start,
                range_end,
            } if in_scope(*range_start, *range_end) => {
                state.identity = ReleaseIdentity::RangePackIdentity {
                    season: Some(season),
                    range_start: *range_start,
                    range_end: *range_end,
                };
            }
            _ => {}
        }
    }
    // `Title Ember 01-13`, where the catalog gives `Title Ember` as the
    // name of season 2: a bare range under that name numbers in that season,
    // when the season has both ends.
    if let ReleaseIdentity::RangePackIdentity {
        season: None,
        range_start,
        range_end,
    } = state.identity
        && let Some(season) = catalog_alias_season(tokens, &context_title_matches, context_index)
        && [range_start, range_end].iter().all(|number| {
            context_index
                .episodes
                .iter()
                .any(|hint| hint.season == Some(season) && hint.episode == Some(*number))
        })
    {
        state.identity = ReleaseIdentity::RangePackIdentity {
            season: Some(season),
            range_start,
            range_end,
        };
    }
    // `Title [09-10] (2016)`, on a title whose catalog numbers its seasons by
    // year: the one written year that is a catalog season, holding both ends
    // of the range, is the range's season.
    if let ReleaseIdentity::RangePackIdentity {
        season: None,
        range_start,
        range_end,
    } = state.identity
        && context_index
            .episodes
            .iter()
            .any(|hint| hint.season.is_some())
        && context_index.episodes.iter().all(|hint| {
            hint.season
                .is_none_or(|season| season == 0 || (1900..=2100).contains(&season))
        })
    {
        let holds = |season: u32, number: u32| {
            context_index
                .episodes
                .iter()
                .any(|hint| hint.season == Some(season) && hint.episode == Some(number))
        };
        let mut years: Vec<u32> = tokens
            .iter()
            .filter_map(|token| parse_year(token.normalized.as_str()))
            .filter_map(|year| u32::try_from(year).ok())
            .filter(|year| holds(*year, range_start) && holds(*year, range_end))
            .collect();
        years.sort_unstable();
        years.dedup();
        if let [season] = years.as_slice() {
            state.identity = ReleaseIdentity::RangePackIdentity {
                season: Some(*season),
                range_start,
                range_end,
            };
        }
    }
    // `[01-08 из 08]`: the total a bare range is counted against names the
    // season when exactly one catalog season holds that many episodes and
    // the range fits in it. Anime numbers a bare range as written (a cour or
    // volume total is not a season).
    if context_index.facet_hint != ContextFacetHint::Anime
        && let ReleaseIdentity::RangePackIdentity {
            season: None,
            range_start,
            range_end,
        } = state.identity
        && let Some(total) = written_episode_total(tokens, range_end)
    {
        let mut counts: BTreeMap<u32, u32> = BTreeMap::new();
        for hint in &context_index.episodes {
            if let (Some(season), Some(_)) = (hint.season, hint.episode)
                && season > 0
            {
                *counts.entry(season).or_default() += 1;
            }
        }
        let matching: Vec<u32> = counts
            .iter()
            .filter(|(_, count)| **count == total)
            .map(|(season, _)| *season)
            .collect();
        if counts.len() > 1
            && let [season] = matching.as_slice()
            && range_start >= 1
            && range_end <= total
        {
            state.identity = ReleaseIdentity::RangePackIdentity {
                season: Some(*season),
                range_start,
                range_end,
            };
        }
    }
    // `Title II 01-12`, `标题2[01~13]`: a sequel numeral closing the title
    // numbers a bare range as that season, when the catalog's season has
    // both ends.
    if let ReleaseIdentity::RangePackIdentity {
        season: None,
        range_start,
        range_end,
    } = state.identity
        && let Some(last_title) = state
            .title_token_mask
            .ones()
            .filter(|i| *i < tokens.len())
            .max()
        && let Some(season) = [Some(last_title), Some(last_title + 1)]
            .into_iter()
            .flatten()
            .filter(|index| {
                *index == last_title
                    || matches!(
                        tokens.get(*index).map(|t| t.separator_before),
                        Some(SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore)
                    )
            })
            .filter_map(|index| tokens.get(index))
            .find_map(|token| sequel_numeral(&token.normalized))
        && [range_start, range_end].iter().all(|number| {
            context_index
                .episodes
                .iter()
                .any(|hint| hint.season == Some(season) && hint.episode == Some(*number))
        })
    {
        state.identity = ReleaseIdentity::RangePackIdentity {
            season: Some(season),
            range_start,
            range_end,
        };
    }
    // `Title 2 / Title Season 2`: a bare number straight after the title that
    // restates a season the name writes elsewhere is the sequel number, not an
    // episode, when the catalog has that season.
    if let ReleaseIdentity::AbsoluteIdentity {
        absolute_episode_numbers,
        ..
    } = &state.identity
        && let [number] = absolute_episode_numbers.as_slice()
        && written_seasons(tokens).as_slice() == [*number]
        && context_index
            .episodes
            .iter()
            .any(|hint| hint.season == Some(*number))
        && ((1..tokens.len()).any(|index| {
            tokens[index].normalized == number.to_string()
                && state.title_token_mask.contains(index - 1)
                && !state.title_token_mask.contains(index)
                && matches!(
                    tokens[index].separator_before,
                    SeparatorKind::Space | SeparatorKind::Dot
                )
                && tokens[index].bracket_depth == tokens[index - 1].bracket_depth
        }) || (0..tokens.len()).any(|index| {
            // `(2 сезон)`: the number is the season marker's own number.
            tokens[index].normalized == number.to_string()
                && [index.checked_sub(1), Some(index + 1)]
                    .into_iter()
                    .flatten()
                    .filter_map(|near| tokens.get(near))
                    .any(|near| season_word(&near.normalized))
        }))
    {
        let season = *number;
        state.identity = ReleaseIdentity::SeasonPackIdentity {
            seasons: vec![season],
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        };
        state.family = ParseFamily::SeasonPack;
    }
    let global_range_seasons = global_range_season_annotations(&state, tokens);
    let mut episode = project_episode(
        &state.identity,
        tokens,
        &state.title_token_mask,
        context_index,
        global_range_seasons.as_slice(),
    );
    // `[Title S2][13-24]`: one season written beside a range the reading left
    // unseasoned numbers it, when the catalog's season has both ends.
    if let ReleaseIdentity::RangePackIdentity {
        season: None,
        range_start,
        range_end,
    } = state.identity
        && let Some([season]) = episode.as_ref().map(|e| e.season_numbers.as_slice())
        && [range_start, range_end].iter().all(|number| {
            context_index
                .episodes
                .iter()
                .any(|hint| hint.season == Some(*season) && hint.episode == Some(*number))
        })
    {
        state.identity = ReleaseIdentity::RangePackIdentity {
            season: Some(*season),
            range_start,
            range_end,
        };
        episode = project_episode(
            &state.identity,
            tokens,
            &state.title_token_mask,
            context_index,
            global_range_seasons.as_slice(),
        );
    }
    let external_ids = state.metadata.external_ids.clone();
    let imdb_id = external_ids
        .iter()
        .find(|value| value.source == ExternalIdSource::Imdb)
        .map(|value| value.value.clone());
    let tmdb_id = external_ids
        .iter()
        .find(|value| value.source == ExternalIdSource::Tmdb)
        .map(|value| value.value.clone());
    let tvdb_id = external_ids
        .iter()
        .find(|value| value.source == ExternalIdSource::Tvdb)
        .map(|value| value.value.clone());
    // `Name 2 - S01E01` where the catalog only knows `Name`: the sequel numeral
    // left over between the matched name and an explicit season names another
    // title, so the name read is the written one, never the catalog's.
    let sequel_after_match = match &state.identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season: Some(season),
            ..
        } => context_title_matches.iter().find_map(|matched| {
            if matched.kind == ContextTitleMatchKind::EpisodeTitle {
                return None;
            }
            let end = matched.token_range.end_token;
            let token = tokens.get(end)?;
            let last = tokens.get(end.checked_sub(1)?)?;
            let numeral = sequel_numeral(&token.normalized)?;
            (numeral != *season
                && token.bracket_depth == last.bracket_depth
                && !token
                    .normalized
                    .contains(|c: char| !c.is_ascii_alphanumeric())
                && matches!(
                    token.separator_before,
                    SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                )
                && !state.consumed_tokens.contains(end))
            .then(|| format!("{} {}", matched.normalized, token.normalized))
        }),
        _ => None,
    };
    let (normalized_title, normalized_title_variants) = match sequel_after_match {
        Some(written) => (written.clone(), vec![written]),
        None => (normalized_title, normalized_title_variants),
    };
    let unconsumed_tokens = tokens
        .iter()
        .enumerate()
        .filter(|(index, _)| !state.consumed_tokens.contains(*index))
        .map(|(_, token)| token.span)
        .collect::<Vec<_>>();
    let release_group =
        infer_release_group_for_candidate(&state, tokens, raw_input, context_index.facet_hint);
    let raw_score = finalize_score(&state, tokens, annotations);
    let zones = build_candidate_zones(&state, tokens, release_group.as_deref());
    let is_remux = state
        .metadata
        .edition
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("remux"));
    let mut projected = ParsedReleaseMetadata {
        raw_title: raw_input.to_string(),
        normalized_tokens: tokens
            .iter()
            .map(|token| token.normalized.clone())
            .collect(),
        normalized_title,
        normalized_title_variants,
        release_group: release_group.clone(),
        languages_audio: Vec::new(),
        languages_subtitles: Vec::new(),
        external_ids,
        imdb_id,
        tmdb_id,
        tvdb_id,
        year: state.metadata.year,
        quality: state.metadata.quality.clone(),
        source: state
            .metadata
            .source
            .as_deref()
            .and_then(ReleaseSource::parse),
        video_codec: state
            .metadata
            .video_codec
            .as_deref()
            .and_then(VideoCodec::parse),
        video_encoding: None,
        stereoscopy: None,
        audio: state
            .metadata
            .audio_codec
            .as_deref()
            .and_then(AudioCodec::parse),
        audio_codecs: state
            .metadata
            .audio_codec
            .as_deref()
            .and_then(AudioCodec::parse)
            .into_iter()
            .collect::<Vec<_>>(),
        audio_channels: state.metadata.audio_channels.clone(),
        is_dual_audio: false,
        is_multi_audio: false,
        is_atmos: false,
        is_dolby_vision: false,
        detected_hdr: false,
        has_hdr_fallback: false,
        is_hdr10plus: false,
        is_hlg: false,
        is_10bit: false,
        fps: None,
        is_proper_upload: false,
        is_repack: false,
        revision: 0,
        is_remux,
        is_bd_disk: false,
        is_ai_enhanced: false,
        is_hardcoded_subs: false,
        is_uncensored: false,
        is_dubs_only: false,
        streaming_service: state
            .metadata
            .streaming_service
            .as_deref()
            .and_then(StreamingService::parse),
        edition: (!is_remux)
            .then(|| state.metadata.edition.as_deref().map(canonical_edition))
            .flatten(),
        anime_version: anime_version_from_identity(&state.identity).or_else(|| {
            state
                .identity_token_mask
                .ones()
                .next_back()
                .and_then(|index| split_episode_revision(&tokens[index].normalized))
                .map(|(_, version)| version)
        }),
        episode,
        parser_version,
        scoring_model_version: SCORING_MODEL_VERSION,
        parse_confidence: (raw_score.max(0) as f32 / 100.0).clamp(0.0, 1.0),
        ambiguity_margin: 0,
        is_ambiguous: false,
        disposition: ParseDisposition::Parsed,
        parse_family: state.family,
        missing_fields: Vec::new(),
        parse_hints: state
            .reasons
            .iter()
            .map(|reason| reason.code.clone())
            .collect(),
    };

    let mut zones = zones;
    let before = context_title_matches.len();
    // Convention path only: the general reader neither extends a title zone
    // over a catalog year nor reports season aliases.
    let absorbed = {
        extend_title_zones_over_year_alias(
            tokens,
            alias_oracle,
            &mut zones,
            &mut context_title_matches,
        )
    };
    // The catalog name with its year is a title variant, as the
    // target-biased title keeps it (`Title 2025`).
    for matched in &context_title_matches[before..] {
        let indices =
            (matched.token_range.start_token..matched.token_range.end_token).collect::<Vec<_>>();
        let variant = crate::convention::titles::normalized_title(tokens, &indices);
        if !variant.trim().is_empty()
            && !projected
                .normalized_title_variants
                .iter()
                .any(|v| v.eq_ignore_ascii_case(&variant))
        {
            projected.normalized_title_variants.push(variant);
        }
    }

    report_season_alias_matches(tokens, alias_oracle, &mut zones, &mut context_title_matches);
    if report_slash_half_after_season_aside(
        tokens,
        alias_oracle,
        &state.identity_token_mask,
        &mut zones,
        &mut context_title_matches,
    ) && !title_context_matched
        && let Some(canonical) = canonical_context_title.clone()
    {
        // The slash half is a matched catalog name: the title is the
        // catalog's, as for any matched title zone.
        projected.normalized_title = canonical;
    }
    // The year a catalog name carries is title text when the context
    // does not know it as a year: the year-hit rule, applied to the
    // extended name.
    if let Some(year) = absorbed
        && projected.year == Some(year)
        && !contains_sorted(&context_index.years, &year)
    {
        projected.year = None;
    }
    ReleaseParseCandidate {
        family: state.family,
        title_segments,
        context_title_matches,
        identity: state.identity,
        metadata: state.metadata,
        zones,
        release_group,
        unconsumed_tokens,
        reasons: state.reasons,
        raw_evidence: state.raw_evidence.into_vec(),
        context_evidence: state.context_evidence.into_vec(),
        raw_score,
        enrichment: None,
        projected,
    }
}

/// A season token right after a title zone (`Kettleka S2 - 12`) that a catalog
/// name also ends in (`Kettleka S2`): that name is reported as matched and its
/// title zone runs over the season, while the season still numbers the episode.
fn report_season_alias_matches(
    tokens: &[Token],
    alias_oracle: &AliasOracle,
    zones: &mut CandidateZones,
    matches: &mut Vec<ContextTitleMatch>,
) {
    for zone in &mut zones.title_zones {
        let at = zone.end_token;
        let Some(token) = tokens.get(at) else {
            continue;
        };
        let end = match token.normalized.strip_prefix('S') {
            Some(d) if !d.is_empty() && d.len() <= 2 && d.chars().all(|c| c.is_ascii_digit()) => {
                at + 1
            }
            _ if token.normalized == "SEASON"
                && tokens.get(at + 1).is_some_and(|n| {
                    n.normalized.len() <= 2 && n.normalized.chars().all(|c| c.is_ascii_digit())
                }) =>
            {
                at + 2
            }
            _ => continue,
        };
        // The name may start inside the zone (`漢字題 S4 / Latin Title S4 - 23`).
        let Some(hit) = (zone.start_token..at).find_map(|start| {
            alias_oracle.hits_at.get(start).and_then(|hits| {
                hits.iter().find(|hit| {
                    hit.evidence != AliasEvidenceKind::EpisodeTitle
                        && hit.token_range.start_token == start
                        && hit.token_range.end_token == end
                })
            })
        }) else {
            continue;
        };
        zone.end_token = end;
        if matches.iter().any(|m| m.token_range == hit.token_range) {
            continue;
        }
        let Some(pattern) = alias_oracle.patterns.get(hit.pattern_id) else {
            continue;
        };
        matches.push(ContextTitleMatch {
            kind: match hit.evidence {
                AliasEvidenceKind::CanonicalTitle => ContextTitleMatchKind::CanonicalTitle,
                _ => ContextTitleMatchKind::TitleAlias,
            },
            token_range: hit.token_range,
            raw: render_token_indices(
                tokens,
                &(hit.token_range.start_token..hit.token_range.end_token).collect::<Vec<_>>(),
            ),
            normalized: pattern.text.clone(),
        });
    }
}

/// Convention path: a bilingual name whose season is a bracketed aside between
/// its halves (`Title (season 1, part 2) / Other Title (2022)`) keeps the half
/// after the slash as a title: when the aside right after a title zone is read
/// whole as the identity and a catalog name starts the slash half, that name
/// is a second title zone and its match is reported.
fn report_slash_half_after_season_aside(
    tokens: &[Token],
    alias_oracle: &AliasOracle,
    identity: &FixedBitSet,
    zones: &mut CandidateZones,
    matches: &mut Vec<ContextTitleMatch>,
) -> bool {
    let mut added = Vec::new();
    for zone in &zones.title_zones {
        let open = zone.end_token;
        let Some(depth) = tokens.get(open).map(|token| token.bracket_depth) else {
            continue;
        };
        if depth == 0 || zone.end_token == zone.start_token {
            continue;
        }
        let close = (open..tokens.len())
            .find(|&index| tokens[index].bracket_depth < depth)
            .unwrap_or(tokens.len());
        if close >= tokens.len()
            || !(open..close).all(|index| identity.contains(index))
            || tokens[close].bracket_depth != 0
            || tokens[close].separator_before != crate::lex::SeparatorKind::Slash
        {
            continue;
        }
        // The slash half's name is its unbracketed run: a longer catalog name
        // that reaches into the half's own aside (`Title (Season 2; part 1)`
        // against `Title Season 2`) is cut back to that run, and kept only
        // when the run is itself a catalog name.
        let plain = |index: usize| tokens[index].bracket_depth == 0 && !identity.contains(index);
        let Some((range, evidence, pattern_id)) =
            alias_oracle.hits_at.get(close).and_then(|hits| {
                hits.iter()
                    .filter(|hit| {
                        hit.evidence != AliasEvidenceKind::EpisodeTitle
                            && hit.token_range.start_token == close
                    })
                    .find_map(|hit| {
                        let end = (close..hit.token_range.end_token)
                            .find(|&index| !plain(index))
                            .unwrap_or(hit.token_range.end_token);
                        if end == hit.token_range.end_token {
                            return Some((hit.token_range, hit.evidence, hit.pattern_id));
                        }
                        if end == close {
                            return None;
                        }
                        let text = tokens[close..end]
                            .iter()
                            .map(|token| token.normalized.as_str())
                            .collect::<Vec<_>>()
                            .join(" ");
                        alias_oracle
                            .patterns
                            .iter()
                            .position(|pattern| {
                                pattern.kind != AliasEvidenceKind::EpisodeTitle
                                    && pattern.text == text
                            })
                            .map(|id| {
                                (
                                    TokenRange {
                                        start_token: close,
                                        end_token: end,
                                    },
                                    alias_oracle.patterns[id].kind,
                                    id,
                                )
                            })
                    })
            })
        else {
            continue;
        };
        if matches.iter().any(|m| m.token_range == range) {
            continue;
        }
        let Some(pattern) = alias_oracle.patterns.get(pattern_id) else {
            continue;
        };
        added.push(range);
        matches.push(ContextTitleMatch {
            kind: match evidence {
                AliasEvidenceKind::CanonicalTitle => ContextTitleMatchKind::CanonicalTitle,
                _ => ContextTitleMatchKind::TitleAlias,
            },
            token_range: range,
            raw: render_token_indices(
                tokens,
                &(range.start_token..range.end_token).collect::<Vec<_>>(),
            ),
            normalized: pattern.text.clone(),
        });
    }
    let reported = !added.is_empty();
    zones.title_zones.extend(added);
    reported
}

/// Convention path: a catalog name written with its year (`Title (2025)`)
/// that the release writes the same way is matched as a whole: the title zone
/// reaches over that year and the match is reported. The year is then part of
/// the matched name, as the application reads a target-biased parse (`Signal
/// Runner 2049`): the year it returns is no longer the release year.
fn extend_title_zones_over_year_alias(
    tokens: &[Token],
    alias_oracle: &AliasOracle,
    zones: &mut CandidateZones,
    matches: &mut Vec<ContextTitleMatch>,
) -> Option<i32> {
    let mut absorbed = None;
    for zone in &mut zones.title_zones {
        let year_at = zone.end_token;
        if tokens
            .get(year_at)
            .is_none_or(|token| parse_year(token.normalized.as_str()).is_none())
        {
            continue;
        }
        let Some(hit) = alias_oracle.hits_at.get(zone.start_token).and_then(|hits| {
            hits.iter().find(|hit| {
                hit.evidence != AliasEvidenceKind::EpisodeTitle
                    && hit.token_range.start_token == zone.start_token
                    && hit.token_range.end_token == year_at + 1
            })
        }) else {
            continue;
        };
        let Some(pattern) = alias_oracle.patterns.get(hit.pattern_id) else {
            continue;
        };
        matches.push(ContextTitleMatch {
            kind: match hit.evidence {
                AliasEvidenceKind::CanonicalTitle => ContextTitleMatchKind::CanonicalTitle,
                _ => ContextTitleMatchKind::TitleAlias,
            },
            token_range: hit.token_range,
            raw: render_token_indices(
                tokens,
                &(hit.token_range.start_token..hit.token_range.end_token).collect::<Vec<_>>(),
            ),
            normalized: pattern.text.clone(),
        });
        zone.end_token = year_at + 1;
        absorbed = parse_year(tokens[year_at].normalized.as_str());
    }
    absorbed
}

fn build_candidate_zones(
    state: &ParseState,
    tokens: &[Token],
    release_group: Option<&str>,
) -> CandidateZones {
    let title_zones = contiguous_token_ranges(state.title_token_indices.as_slice());
    let max_metadata_token = state.metadata.token_indices.iter().max().copied();
    let metadata_zone = state
        .metadata
        .token_indices
        .iter()
        .min()
        .copied()
        .map(|start_token| TokenRange {
            start_token,
            end_token: tokens.len(),
        });
    let release_group_span = release_group
        .or(state.release_group.as_deref())
        .and_then(|release_group| find_phrase_span(tokens, release_group))
        .or_else(|| leading_release_group_token_range(tokens))
        .filter(|span| {
            max_metadata_token.is_none_or(|max_token| span.start_token > max_token)
                && !overlaps_range(*span, state.metadata.source_span)
                && !overlaps_range(*span, state.metadata.streaming_service_span)
                && !overlaps_range(*span, state.metadata.video_codec_span)
                && !overlaps_range(*span, state.metadata.audio_codec_span)
                && !overlaps_range(*span, state.metadata.audio_channels_span)
                // `[H.264]` opening the name is a codec, not a group.
                && !(span.end_token == span.start_token + 2
                    && parse_split_video_codec(
                        tokens[span.start_token].normalized.as_str(),
                        Some(tokens[span.start_token + 1].normalized.as_str()),
                    )
                    .is_some())
        })
        .or_else(|| trailing_bit_depth_slot(state, tokens));
    let metadata_zone = metadata_zone.map(|range| {
        if let Some(group_span) = release_group_span
            && group_span.start_token >= range.start_token
        {
            return TokenRange {
                start_token: range.start_token,
                end_token: group_span.start_token,
            };
        }
        range
    });
    let trailing_zone = release_group_span.and_then(|group_span| {
        (group_span.end_token < tokens.len()).then_some(TokenRange {
            start_token: group_span.end_token,
            end_token: tokens.len(),
        })
    });

    CandidateZones {
        title_zones,
        metadata_zone,
        trailing_zone,
        source_span: state.metadata.source_span,
        service_span: state.metadata.streaming_service_span,
        video_span: state.metadata.video_codec_span,
        audio_span: state
            .metadata
            .audio_codec_span
            .or(state.metadata.audio_channels_span),
        language_span: None,
        edition_span: state.metadata.edition_span,
        release_group_span,
    }
}

/// `Title S01E01 - 10bit`: a bit-depth word alone after a spaced hyphen
/// right behind the identity stands where a release group goes. It is
/// not read as a group, and it does not state a bit depth either.
fn trailing_bit_depth_slot(state: &ParseState, tokens: &[Token]) -> Option<TokenRange> {
    let index = tokens
        .iter()
        .rposition(|token| !token.normalized.is_empty())?;
    let token = &tokens[index];
    (index > 0
        && matches!(
            token.normalized.as_str(),
            "10BIT" | "10BITS" | "8BIT" | "8BITS"
        )
        && token.bracket_depth == 0
        && token.separator_before == SeparatorKind::Hyphen
        && token.separator_before_has_space
        && state.identity_token_mask.contains(index - 1))
    .then_some(TokenRange {
        start_token: index,
        end_token: index + 1,
    })
}

fn overlaps_range(left: TokenRange, right: Option<TokenRange>) -> bool {
    let Some(right) = right else {
        return false;
    };
    left.start_token < right.end_token && right.start_token < left.end_token
}

fn contiguous_token_ranges(indices: &[usize]) -> Vec<TokenRange> {
    if indices.is_empty() {
        return Vec::new();
    }
    let mut sorted = indices.to_vec();
    sorted.sort_unstable();
    sorted.dedup();

    let mut ranges = Vec::new();
    let mut start = sorted[0];
    let mut end = start + 1;

    for index in sorted.into_iter().skip(1) {
        if index == end {
            end += 1;
            continue;
        }
        ranges.push(TokenRange {
            start_token: start,
            end_token: end,
        });
        start = index;
        end = index + 1;
    }
    ranges.push(TokenRange {
        start_token: start,
        end_token: end,
    });
    ranges
}

fn find_phrase_span(tokens: &[Token], phrase: &str) -> Option<TokenRange> {
    let phrase_tokens = normalized_phrase(phrase)?;
    if phrase_tokens.is_empty() || tokens.len() < phrase_tokens.len() {
        return None;
    }
    for start in 0..=tokens.len() - phrase_tokens.len() {
        let matches = phrase_tokens.iter().enumerate().all(|(offset, token)| {
            tokens
                .get(start + offset)
                .is_some_and(|candidate| &candidate.normalized == token)
        });
        if matches {
            return Some(TokenRange {
                start_token: start,
                end_token: start + phrase_tokens.len(),
            });
        }
    }
    None
}

fn apply_context(
    state: &mut ParseState,
    tokens: &[Token],
    context: &ContextIndex,
    alias_oracle: &AliasOracle,
) {
    for hit in contextual_hits_within_title_zone(
        tokens,
        state.title_token_indices.as_slice(),
        state.accepted_alias_hits.as_slice(),
        alias_oracle,
    ) {
        let Some(pattern) = alias_oracle.patterns.get(hit.pattern_id) else {
            continue;
        };
        state.score += hit.score_weight;
        state.context_evidence.push(hit.evidence.code().to_string());
        state.reasons.push(reason(
            hit.evidence.code(),
            hit.score_weight,
            Some(pattern.raw.clone()),
        ));
    }
    if state.metadata.year.is_none()
        && let Some(year) = tokens
            .iter()
            .enumerate()
            .rev()
            // A date under a time label (`整理时间：2023.05.02`) dates the upload.
            .filter(|(index, _)| !(lattice::labelled_date(tokens, *index)))
            .filter_map(|(_, token)| parse_year(token.normalized.as_str()))
            .find(|year| contains_sorted(&context.years, year))
    {
        state.metadata.year = Some(year);
        state
            .context_evidence
            .push("context:year_token_hit".to_string());
        state
            .reasons
            .push(reason("context:year_token_hit", 8, Some(year.to_string())));
    }
    if let Some(year) = state.metadata.year
        && contains_sorted(&context.years, &year)
    {
        state.score += 8;
        state
            .context_evidence
            .push("context:year_match".to_string());
        state
            .reasons
            .push(reason("context:year_match", 8, Some(year.to_string())));
    }
    if let ReleaseIdentity::DailyIdentity { air_date, .. } = state.identity
        && contains_sorted(&context.air_dates, &air_date)
    {
        state.score += 8;
        state
            .context_evidence
            .push("context:air_date_hit".to_string());
        state.reasons.push(reason(
            "context:air_date_hit",
            8,
            Some(air_date.to_string()),
        ));
    }
    if let ReleaseIdentity::AbsoluteIdentity {
        absolute_episode_numbers,
        ..
    } = &state.identity
        && absolute_episode_numbers
            .iter()
            .any(|number| contains_sorted(&context.absolute_numbers, number))
    {
        state.score += 10;
        state
            .context_evidence
            .push("context:absolute_mapping_hit".to_string());
        state
            .reasons
            .push(reason("context:absolute_mapping_hit", 10, None));
    }
}

/// `铜色果园Copper Garden`: a change of script written with no separator is a
/// segment boundary, so each script's run is also its own alternate segment.
fn with_script_split_segments(mut segments: Vec<TitleSegment>) -> Vec<TitleSegment> {
    fn cjk(c: char) -> bool {
        matches!(c as u32,
            0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xAC00..=0xD7AF)
    }
    fn split(text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let mut pieces = vec![String::new()];
        for (i, &c) in chars.iter().enumerate() {
            if i > 0 {
                let before = chars[i - 1];
                // Digits belong to neither script: `铜壶宝贝02` is one run.
                let latin = |x: char| x.is_alphabetic() && !cjk(x);
                if (cjk(before) && latin(c)) || (latin(before) && cjk(c)) {
                    pieces.push(String::new());
                }
            }
            pieces.last_mut().expect("one piece").push(c);
        }
        pieces.into_iter().map(|p| p.trim().to_string()).collect()
    }
    let mut added = Vec::new();
    for segment in &segments {
        if segment.kind == TitleSegmentKind::ContextMatchedAlias {
            continue;
        }
        let normalized = split(&segment.normalized);
        if normalized.len() < 2 {
            continue;
        }
        // A piece is part of its segment, never as long: the segment stays
        // the longest reading of that span.
        let (start, end) = (segment.token_start, segment.token_end);
        if end < start + 2 {
            continue;
        }
        // Only a change written with nothing between: `Brass Live!銅庭` has
        // punctuation there, which cleaning dropped from the normalized text.
        let raw = split(&segment.raw);
        if raw.len() != normalized.len() {
            continue;
        }
        let last = normalized.len() - 1;
        for (n, piece) in normalized.iter().enumerate() {
            if !piece.chars().any(char::is_alphabetic) {
                continue;
            }
            let (token_start, token_end) = match n {
                0 => (start, end - 1),
                n if n == last => (start + 1, end),
                _ if end >= start + 3 => (start + 1, end - 1),
                _ => (start, end - 1),
            };
            added.push(TitleSegment {
                kind: TitleSegmentKind::ObservedAlternate,
                token_start,
                token_end,
                raw: raw[n].clone(),
                normalized: piece.clone(),
            });
        }
    }
    for segment in added {
        if !segments.iter().any(|existing| {
            existing
                .normalized
                .eq_ignore_ascii_case(&segment.normalized)
        }) {
            segments.push(segment);
        }
    }
    segments
}

/// A native run and the Latin run after it, split as two stated titles, are
/// also offered as written. The whole takes the span of its longer part and
/// sits just before it, so it is tried first among the longest and never
/// displaces that part as the single longest segment.
fn with_script_wholes(
    mut segments: Vec<TitleSegment>,
    tokens: &[Token],
    parts: &[Vec<usize>],
) -> Vec<TitleSegment> {
    for (joined, longer) in crate::convention::titles::script_split_wholes(tokens, parts) {
        let longer_part = &parts[longer];
        let whole = TitleSegment {
            kind: TitleSegmentKind::ObservedAlternate,
            token_start: longer_part[0],
            token_end: longer_part[longer_part.len() - 1] + 1,
            raw: render_token_indices(tokens, &joined),
            normalized: crate::convention::titles::normalized_title(tokens, &joined),
        };
        if segments
            .iter()
            .any(|s| s.normalized.eq_ignore_ascii_case(&whole.normalized))
        {
            continue;
        }
        let at = segments
            .iter()
            .position(|s| s.token_start == whole.token_start && s.token_end == whole.token_end)
            .map_or(segments.len(), |at| at.max(1));
        segments.insert(at, whole);
    }
    segments
}

fn title_segments_for_state(
    tokens: &[Token],
    title_indices: &[usize],
    accepted_alias_hits: &[AliasHit],
    alias_oracle: &AliasOracle,
) -> Vec<TitleSegment> {
    if title_indices.is_empty() {
        return Vec::new();
    }
    let default_normalized = normalized_title_from_indices(tokens, title_indices);
    let default_segment = TitleSegment {
        kind: TitleSegmentKind::ObservedPrimary,
        token_start: *title_indices.first().unwrap_or(&0),
        token_end: title_indices.last().copied().unwrap_or(0) + 1,
        raw: render_token_indices(tokens, title_indices),
        normalized: default_normalized,
    };
    let contextual_hits =
        contextual_hits_within_title_zone(tokens, title_indices, accepted_alias_hits, alias_oracle);
    let all_hits: Vec<AliasHit> = accepted_alias_hits
        .iter()
        .chain(contextual_hits.iter())
        .cloned()
        .collect();
    let mut matches = all_hits
        .iter()
        .filter_map(|hit| {
            let pattern = alias_oracle.patterns.get(hit.pattern_id)?;
            Some(TitleSegment {
                kind: TitleSegmentKind::ContextMatchedAlias,
                token_start: hit.token_range.start_token,
                token_end: hit.token_range.end_token,
                raw: render_token_indices(
                    tokens,
                    &(hit.token_range.start_token..hit.token_range.end_token).collect::<Vec<_>>(),
                ),
                normalized: alias_hit_normalized(tokens, hit, pattern),
            })
        })
        .collect::<Vec<_>>();

    // `Name 2`: a name matched short of the sequel numeral that closes the
    // title is a different title, not an alternate reading of this one.
    let title_end = default_segment.token_end;
    matches.retain(|segment| {
        !(segment.token_end + 1 == title_end
            && title_indices.contains(&segment.token_end)
            && tokens
                .get(segment.token_end)
                .is_some_and(|token| sequel_numeral(&token.normalized).is_some()))
    });
    // A match that spans two of the stated titles glues them into one key.
    let parts = crate::convention::titles::title_parts(tokens, title_indices);
    if parts.len() > 1 {
        let part_of = |index: usize| parts.iter().position(|part| part.contains(&index));
        matches.retain(|segment| {
            let mut seen = (segment.token_start..segment.token_end).filter_map(part_of);
            let first = seen.next();
            seen.all(|part| Some(part) == first)
        });
    }
    if matches.is_empty() {
        // Russian tracker and CJK fansub: one of several stated titles is the
        // primary, the others are alternates.
        if let Some((primary, others)) =
            crate::convention::titles::split_title_alternates(tokens, title_indices)
                .or_else(|| crate::convention::titles::split_paren_alternate(tokens, title_indices))
        {
            let segment = |kind, indices: &[usize]| TitleSegment {
                kind,
                token_start: *indices.first().unwrap_or(&0),
                token_end: indices.last().copied().unwrap_or(0) + 1,
                raw: render_token_indices(tokens, indices),
                normalized: crate::convention::titles::normalized_title(tokens, indices),
            };
            let mut segments = vec![segment(TitleSegmentKind::ObservedPrimary, &primary)];
            for other in &others {
                segments.push(segment(TitleSegmentKind::ObservedAlternate, other));
            }
            let stated: Vec<Vec<usize>> = std::iter::once(primary.clone())
                .chain(others.iter().cloned())
                .collect();
            return with_script_wholes(
                with_stated_titles(segments, tokens, &parts),
                tokens,
                &stated,
            );
        }
        if parts.is_empty() {
            return vec![default_segment];
        }
        let segments = parts
            .iter()
            .enumerate()
            .map(|(n, part)| {
                part_segment(
                    tokens,
                    part,
                    if n == 0 {
                        TitleSegmentKind::ObservedPrimary
                    } else {
                        TitleSegmentKind::ObservedAlternate
                    },
                )
            })
            .collect();
        return with_script_wholes(segments, tokens, &parts);
    }

    matches.sort_by(|left, right| {
        let left_len = left.token_end.saturating_sub(left.token_start);
        let right_len = right.token_end.saturating_sub(right.token_start);
        right_len
            .cmp(&left_len)
            .then(left.token_start.cmp(&right.token_start))
    });
    let mut segments = Vec::new();
    let primary = matches.first().cloned().unwrap_or(default_segment.clone());
    segments.push(TitleSegment {
        kind: TitleSegmentKind::ObservedPrimary,
        ..primary
    });
    // Each complete title the name states is its own alternate, never the
    // title tokens glued together.
    let observed = if parts.is_empty() {
        vec![default_segment.clone()]
    } else {
        parts
            .iter()
            .map(|part| part_segment(tokens, part, TitleSegmentKind::ObservedAlternate))
            .collect()
    };
    for observed in observed {
        if !observed.normalized.trim().is_empty()
            && !segments.iter().any(|existing| {
                existing
                    .normalized
                    .eq_ignore_ascii_case(&observed.normalized)
            })
        {
            segments.push(TitleSegment {
                kind: TitleSegmentKind::ObservedAlternate,
                ..observed
            });
        }
    }
    for segment in matches.into_iter().skip(1) {
        if !segments.iter().any(|existing| {
            existing
                .normalized
                .eq_ignore_ascii_case(&segment.normalized)
        }) {
            segments.push(TitleSegment {
                kind: TitleSegmentKind::ObservedAlternate,
                ..segment
            });
        }
    }
    segments
}

/// Each observed segment cut to the title region: its title tokens up to the
/// first one outside the region. A segment left empty is dropped; the first
/// segment stays primary. Context-matched aliases are kept as matched.
fn segments_within_region(
    segments: Vec<TitleSegment>,
    tokens: &[Token],
    title_indices: &[usize],
    region: &[usize],
) -> Vec<TitleSegment> {
    if region.len() == title_indices.len() {
        return segments;
    }
    let mut kept: Vec<TitleSegment> = Vec::new();
    for segment in &segments {
        let cut = if segment.kind == TitleSegmentKind::ContextMatchedAlias {
            segment.clone()
        } else {
            let inside: Vec<usize> = title_indices
                .iter()
                .copied()
                .filter(|index| (segment.token_start..segment.token_end).contains(index))
                .skip_while(|index| region.binary_search(index).is_err())
                .take_while(|index| region.binary_search(index).is_ok())
                .collect();
            if inside.is_empty() {
                continue;
            }
            if inside.len()
                == title_indices
                    .iter()
                    .filter(|index| (segment.token_start..segment.token_end).contains(*index))
                    .count()
            {
                segment.clone()
            } else {
                part_segment(tokens, &inside, segment.kind)
            }
        };
        if !cut.normalized.trim().is_empty()
            && !kept
                .iter()
                .any(|existing| existing.normalized.eq_ignore_ascii_case(&cut.normalized))
        {
            kept.push(cut);
        }
    }
    if kept.is_empty() {
        return segments;
    }
    if kept[0].kind == TitleSegmentKind::ObservedAlternate {
        kept[0].kind = TitleSegmentKind::ObservedPrimary;
    }
    for segment in kept.iter_mut().skip(1) {
        if segment.kind == TitleSegmentKind::ObservedPrimary {
            segment.kind = TitleSegmentKind::ObservedAlternate;
        }
    }
    kept
}

/// The segments with every stated title among them, and without a segment
/// that glues two stated titles into one key. The first segment stays primary.
fn with_stated_titles(
    segments: Vec<TitleSegment>,
    tokens: &[Token],
    parts: &[Vec<usize>],
) -> Vec<TitleSegment> {
    if parts.len() < 2 {
        return segments;
    }
    // A title offered without its channel prefix lies inside its full form.
    let nested = |part: &Vec<usize>| {
        parts
            .iter()
            .any(|other| other.len() > part.len() && part.iter().all(|index| other.contains(index)))
    };
    let whole: Vec<&Vec<usize>> = parts.iter().filter(|part| !nested(part)).collect();
    let glued = |segment: &TitleSegment| {
        whole
            .iter()
            .filter(|part| {
                part.iter()
                    .any(|index| (segment.token_start..segment.token_end).contains(index))
            })
            .count()
            > 1
    };
    let mut kept: Vec<TitleSegment> = segments
        .iter()
        .filter(|segment| !glued(segment))
        .cloned()
        .collect();
    // A stated title the segments do not hold yet joins them; one that only
    // overlaps a segment is a different cut of the same text and does not.
    for part in parts {
        let stated = part_segment(tokens, part, TitleSegmentKind::ObservedAlternate);
        let overlaps = kept.iter().any(|existing| {
            part.iter()
                .any(|index| (existing.token_start..existing.token_end).contains(index))
        });
        if !stated.normalized.trim().is_empty()
            && (!overlaps || nested(part))
            && !kept
                .iter()
                .any(|existing| existing.normalized.eq_ignore_ascii_case(&stated.normalized))
        {
            kept.push(stated);
        }
    }
    if kept.is_empty() {
        return segments;
    }
    kept[0].kind = TitleSegmentKind::ObservedPrimary;
    for segment in kept.iter_mut().skip(1) {
        if segment.kind == TitleSegmentKind::ObservedPrimary {
            segment.kind = TitleSegmentKind::ObservedAlternate;
        }
    }
    kept
}

/// One stated title as a segment.
fn part_segment(tokens: &[Token], part: &[usize], kind: TitleSegmentKind) -> TitleSegment {
    TitleSegment {
        kind,
        token_start: *part.first().unwrap_or(&0),
        token_end: part.last().copied().unwrap_or(0) + 1,
        raw: render_token_indices(tokens, part),
        normalized: crate::convention::titles::normalized_title(tokens, part),
    }
}

fn context_title_matches_for_state(
    tokens: &[Token],
    title_indices: &[usize],
    accepted_alias_hits: &[AliasHit],
    alias_oracle: &AliasOracle,
) -> Vec<ContextTitleMatch> {
    let contextual_hits =
        contextual_hits_within_title_zone(tokens, title_indices, accepted_alias_hits, alias_oracle);
    let all_hits: Vec<AliasHit> = accepted_alias_hits
        .iter()
        .chain(contextual_hits.iter())
        .cloned()
        .collect();
    let mut matches = all_hits
        .iter()
        .filter_map(|hit| {
            let pattern = alias_oracle.patterns.get(hit.pattern_id)?;
            let kind = match hit.evidence {
                AliasEvidenceKind::CanonicalTitle => ContextTitleMatchKind::CanonicalTitle,
                AliasEvidenceKind::TitleAlias => ContextTitleMatchKind::TitleAlias,
                AliasEvidenceKind::EpisodeTitle => ContextTitleMatchKind::EpisodeTitle,
            };
            Some(ContextTitleMatch {
                kind,
                token_range: hit.token_range,
                raw: render_token_indices(
                    tokens,
                    &(hit.token_range.start_token..hit.token_range.end_token).collect::<Vec<_>>(),
                ),
                normalized: alias_hit_normalized(tokens, hit, pattern),
            })
        })
        .collect::<Vec<_>>();
    matches.sort_by(|left, right| {
        left.token_range
            .start_token
            .cmp(&right.token_range.start_token)
            .then(right.token_range.len().cmp(&left.token_range.len()))
            .then(left.kind.cmp(&right.kind))
    });
    matches.dedup_by(|left, right| {
        left.kind == right.kind
            && left.token_range == right.token_range
            && left.normalized == right.normalized
    });
    matches
}

/// `Title S3 - 13` where the catalog name the reading matched ends in the
/// season (`Title S3`): the written season still numbers the episode,
/// so a lone absolute number right after ` - ` is that season's episode,
/// up to two cours.
fn alias_written_season_episode(
    tokens: &[Token],
    identity: &ReleaseIdentity,
    matches: &[ContextTitleMatch],
    index: &ContextIndex,
) -> Option<(u32, u32)> {
    let ReleaseIdentity::AbsoluteIdentity {
        absolute_episode_numbers,
        ..
    } = identity
    else {
        return None;
    };
    let [episode] = absolute_episode_numbers.as_slice() else {
        return None;
    };
    matches.iter().find_map(|matched| {
        let end = matched.token_range.end_token;
        if end <= matched.token_range.start_token + 1 {
            return None;
        }
        let number = tokens.get(end)?;
        let hyphen = number.separator_before == crate::lex::SeparatorKind::Hyphen;
        if !(hyphen
            || (matches!(
                number.separator_before,
                crate::lex::SeparatorKind::Space
                    | crate::lex::SeparatorKind::Dot
                    | crate::lex::SeparatorKind::Underscore
            ) && number.bracket_depth == tokens[end - 1].bracket_depth))
            || number.normalized.parse::<u32>().ok()? != *episode
        {
            return None;
        }
        let last = tokens[end - 1].normalized.as_str();
        let season = match last.strip_prefix('S') {
            Some(digits)
                if !digits.is_empty()
                    && digits.len() <= 2
                    && digits.chars().all(|c| c.is_ascii_digit()) =>
            {
                digits.parse::<u32>().ok()?
            }
            _ if end >= matched.token_range.start_token + 3
                && tokens[end - 2].normalized == "SEASON"
                && last.len() <= 2
                && last.chars().all(|c| c.is_ascii_digit()) =>
            {
                last.parse::<u32>().ok()?
            }
            _ => return None,
        };
        // Past two cours the number is more often the running count
        // (`Title S3 - 54`); that stays absolute with the catalog to place it.
        // `Title S3 13`, without the dash, is the season's episode only when
        // a catalog that lists the season has it.
        let listed = |wanted: Option<u32>| {
            index.episodes.iter().any(|hint| {
                hint.season == Some(season) && wanted.is_none_or(|e| hint.episode == Some(e))
            })
        };
        let scoped = hyphen || !listed(None) || listed(Some(*episode));
        (season > 0 && *episode <= 24 && scoped).then_some((season, *episode))
    })
}

/// The season a matched catalog name ends in (`Title S2`, `Title Season 2`,
/// `Title 2nd Season`, `标题 第二季`), when every such name agrees.
/// A sequel numeral: `2`..`9`, `II`..`X`, or a digit closing CJK text (`标题2`).
fn sequel_numeral(text: &str) -> Option<u32> {
    let roman = ["II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    if let Some(position) = roman.iter().position(|numeral| *numeral == text) {
        return Some(position as u32 + 2);
    }
    let mut chars = text.chars().rev();
    let last = chars.next()?;
    let digit = last.to_digit(10).filter(|digit| (2..=9).contains(digit))?;
    match chars.next() {
        None => Some(digit),
        Some(before) if !before.is_ascii() && before.is_alphabetic() => Some(digit),
        _ => None,
    }
}

/// A word that names a season: `SEASON`, `СЕЗОН`, `SEZON`, `SAISON`, `TEMPORADA`.
fn season_word(text: &str) -> bool {
    matches!(text, "SEASON" | "СЕЗОН" | "SEZON" | "SAISON" | "TEMPORADA")
}

/// Seasons the name writes as a marker anywhere: `Season 2`, `Season2`, `S02`,
/// `2nd Season`, `第二季`, `2 сезон`, `сезон 2`. Distinct, in order.
fn written_seasons(tokens: &[Token]) -> Vec<u32> {
    let numeric = |text: &str| {
        (!text.is_empty() && text.len() <= 2 && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<u32>().ok())
            .flatten()
    };
    let word = season_word;
    let mut out = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let text = token.normalized.as_str();
        let next = tokens.get(index + 1).map(|t| t.normalized.as_str());
        let season = if word(text) {
            next.and_then(numeric).or_else(|| {
                index.checked_sub(1).and_then(|before| {
                    let before = tokens[before].normalized.as_str();
                    numeric(before).or_else(|| parse_ordinal_season_token(before))
                })
            })
        } else if let Some(digits) = text.strip_prefix("SEASON") {
            numeric(digits)
        } else if let Some(digits) = text.strip_prefix('S') {
            numeric(digits)
        } else {
            crate::convention::cjk::token_season(text)
        };
        if let Some(season) = season.filter(|season| (1..=50).contains(season))
            && !out.contains(&season)
        {
            out.push(season);
        }
    }
    out
}

/// `[01-08 из 08]`, `[01-26 of 51]`: the total written right after the
/// bracketed range that ends with `range_end`.
fn written_episode_total(tokens: &[Token], range_end: u32) -> Option<u32> {
    tokens.windows(3).find_map(|window| {
        let [end, word, total] = window else {
            return None;
        };
        (end.bracket_depth > 0
            && word.bracket_depth == end.bracket_depth
            && total.bracket_depth == end.bracket_depth
            && end.normalized.parse::<u32>().ok() == Some(range_end)
            && matches!(word.normalized.as_str(), "ИЗ" | "ІЗ" | "З" | "OF"))
        .then(|| total.normalized.parse::<u32>().ok())
        .flatten()
        .filter(|total| (1..=2000).contains(total))
    })
}

/// Letters and digits of a name, uppercased and run together, so the
/// catalog's spelling and the release's tokens compare the same.
fn compact_name(raw: &str) -> String {
    raw.chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

/// The season a matched catalog name stands for, when every such name the
/// release matches agrees on one.
fn catalog_alias_season(
    tokens: &[Token],
    matches: &[ContextTitleMatch],
    index: &ContextIndex,
) -> Option<u32> {
    if index.season_aliases.is_empty() {
        return None;
    }
    let mut found = None;
    for matched in matches {
        if matched.kind != ContextTitleMatchKind::TitleAlias {
            continue;
        }
        let (start, end) = (
            matched.token_range.start_token,
            matched.token_range.end_token,
        );
        if end <= start || end > tokens.len() {
            continue;
        }
        let written: String = tokens[start..end]
            .iter()
            .map(|token| compact_name(token.normalized.as_str()))
            .collect();
        let Some(season) = index
            .season_aliases
            .iter()
            .find(|(key, _)| *key == written)
            .map(|(_, season)| *season)
        else {
            continue;
        };
        match found {
            Some(existing) if existing != season => return None,
            _ => found = Some(season),
        }
    }
    found
}

fn alias_written_season(tokens: &[Token], matches: &[ContextTitleMatch]) -> Option<u32> {
    let mut found = None;
    for matched in matches {
        // The title's own name ending in a season (`Known Anime S2`) names the
        // work; only an alias of one season numbers that season.
        if matches!(
            matched.kind,
            ContextTitleMatchKind::EpisodeTitle | ContextTitleMatchKind::CanonicalTitle
        ) {
            continue;
        }
        let (start, end) = (
            matched.token_range.start_token,
            matched.token_range.end_token,
        );
        if end <= start + 1 || end > tokens.len() {
            continue;
        }
        let last = tokens[end - 1].normalized.as_str();
        let before = (end >= start + 3).then(|| tokens[end - 2].normalized.as_str());
        let numeric = |text: &str| {
            (!text.is_empty() && text.len() <= 2 && text.bytes().all(|b| b.is_ascii_digit()))
                .then(|| text.parse::<u32>().ok())
                .flatten()
        };
        let season = if let Some(digits) = last.strip_prefix("SEASON") {
            numeric(digits).or_else(|| {
                (digits.is_empty())
                    .then_some(())
                    .and_then(|_| before.and_then(parse_ordinal_season_token))
            })
        } else if let Some(digits) = last.strip_prefix('S') {
            numeric(digits)
        } else if before == Some("SEASON") {
            numeric(last)
        } else {
            crate::convention::cjk::token_season(last)
        };
        let Some(season) = season.filter(|season| (1..=50).contains(season)) else {
            continue;
        };
        match found {
            Some(existing) if existing != season => return None,
            _ => found = Some(season),
        }
    }
    found
}

fn extend_title_connector_variants(
    variants: &mut Vec<String>,
    tokens: &[Token],
    title_indices: &[usize],
) {
    let Some(full_title) = (!title_indices.is_empty())
        .then(|| normalized_title_from_indices(tokens, title_indices))
        .filter(|title| !title.trim().is_empty())
    else {
        return;
    };
    push_unique_title_variant(variants, full_title.clone());

    for (left, right) in aka_split_positions(tokens, title_indices) {
        push_side_title_variant(variants, tokens, left);
        push_side_title_variant(variants, tokens, right);
    }

    for split_index in slash_split_positions(tokens, title_indices) {
        let left = &title_indices[..split_index];
        let right = &title_indices[split_index..];
        push_side_title_variant(variants, tokens, left);
        push_side_title_variant(variants, tokens, right);
    }

    if let Some(split_index) = parenthetical_title_split(tokens, title_indices) {
        push_side_title_variant(variants, tokens, &title_indices[..split_index]);
        push_side_title_variant(variants, tokens, &title_indices[split_index..]);
    }

    for split_index in subtitle_split_positions(tokens, title_indices) {
        let left = &title_indices[..split_index];
        let right = &title_indices[split_index..];
        push_side_title_variant(variants, tokens, left);
        push_side_title_variant(variants, tokens, right);
        if let Some(prefix) = leading_connector_segment(tokens, left)
            && prefix.len() < left.len()
        {
            push_combined_title_variant(variants, tokens, prefix, right);
        }
    }

    if let Some(without_part) = remove_part_connector_variant(tokens, title_indices) {
        push_unique_title_variant(variants, without_part);
    }
}

fn parenthetical_title_split(tokens: &[Token], indices: &[usize]) -> Option<usize> {
    let split = indices
        .iter()
        .position(|index| tokens[*index].separator_before == SeparatorKind::OpenParen)?;
    let (primary, alternate) = indices.split_at(split);
    let first = tokens.get(*alternate.first()?)?;
    let last = tokens.get(*alternate.last()?)?;
    let group = first.group_id?;
    // A regional disambiguator or a dependent "featuring" phrase belongs
    // to the primary title; it is not another name for the same work.
    let regional_qualifier = alternate.len() == 1
        && matches!(
            first.normalized.as_str(),
            "US" | "UK" | "GB" | "AU" | "CA" | "NZ"
        );
    let dependent_phrase = matches!(first.normalized.as_str(), "FT" | "FEAT" | "FEATURING");
    if primary.is_empty()
        || regional_qualifier
        || dependent_phrase
        || primary
            .iter()
            .any(|index| tokens[*index].group_id.is_some())
        || first.bracket_depth != 1
        || last.separator_after != SeparatorKind::CloseParen
        || alternate.iter().any(|index| {
            tokens[*index].group_id != Some(group) || tokens[*index].bracket_depth != 1
        })
        || !alternate
            .array_windows::<2>()
            .all(|pair| pair[1] == pair[0] + 1)
        || tokens
            .iter()
            .enumerate()
            .any(|(index, token)| token.group_id == Some(group) && !alternate.contains(&index))
        || !alternate
            .iter()
            .any(|index| tokens[*index].normalized.chars().any(char::is_alphabetic))
    {
        return None;
    }
    Some(split)
}

fn push_side_title_variant(variants: &mut Vec<String>, tokens: &[Token], side: &[usize]) {
    let Some(title) = (!side.is_empty())
        .then(|| normalized_title_from_indices(tokens, side))
        .filter(|title| !title.trim().is_empty())
    else {
        return;
    };
    push_unique_title_variant(variants, title);
}

fn push_combined_title_variant(
    variants: &mut Vec<String>,
    tokens: &[Token],
    left: &[usize],
    right: &[usize],
) {
    if left.is_empty() || right.is_empty() {
        return;
    }
    let combined = left.iter().chain(right.iter()).copied().collect::<Vec<_>>();
    push_side_title_variant(variants, tokens, &combined);
}

fn leading_connector_segment<'a>(tokens: &[Token], indices: &'a [usize]) -> Option<&'a [usize]> {
    let split_offset = indices
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(offset, token_index)| {
            tokens
                .get(*token_index)
                .is_some_and(|token| {
                    matches!(
                        token.separator_before,
                        SeparatorKind::Other | SeparatorKind::Slash
                    )
                })
                .then_some(offset)
        })?;
    Some(&indices[..split_offset]).filter(|segment| !segment.is_empty())
}

fn push_unique_title_variant(variants: &mut Vec<String>, title: String) {
    if !variants
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&title))
    {
        variants.push(title);
    }
}

/// A hit that covers fewer tokens than its context name: the window was cut at
/// the name's scope (convention path only).
fn alias_hit_is_cut(hit: &AliasHit, pattern: &AliasPattern) -> bool {
    hit.token_range.end_token - hit.token_range.start_token
        < pattern.text.split_whitespace().count()
}

fn alias_hit_normalized(tokens: &[Token], hit: &AliasHit, pattern: &AliasPattern) -> String {
    if alias_hit_is_cut(hit, pattern) {
        let indices: Vec<usize> =
            (hit.token_range.start_token..hit.token_range.end_token).collect();
        normalized_title_from_indices(tokens, &indices)
    } else {
        pattern.text.clone()
    }
}

fn normalized_title_from_indices(tokens: &[Token], indices: &[usize]) -> String {
    let mut words = Vec::new();
    let mut index = 0usize;
    while index < indices.len() {
        if is_aka_sequence(tokens, indices, index) {
            words.push("AKA".to_string());
            index += 3;
            continue;
        }
        if let Some(token) = indices
            .get(index)
            .and_then(|token_index| tokens.get(*token_index))
            .filter(|token| !token.normalized.is_empty())
        {
            words.push(token.normalized.clone());
        }
        index += 1;
    }
    words.join(" ")
}

fn is_aka_sequence(tokens: &[Token], indices: &[usize], index: usize) -> bool {
    let Some(a) = indices
        .get(index)
        .and_then(|token_index| tokens.get(*token_index))
    else {
        return false;
    };
    if a.normalized == "AKA" {
        return false;
    }
    let Some(k) = indices
        .get(index + 1)
        .and_then(|token_index| tokens.get(*token_index))
    else {
        return false;
    };
    let Some(second_a) = indices
        .get(index + 2)
        .and_then(|token_index| tokens.get(*token_index))
    else {
        return false;
    };
    a.normalized == "A" && k.normalized == "K" && second_a.normalized == "A"
}

fn aka_split_positions<'a>(
    tokens: &[Token],
    indices: &'a [usize],
) -> Vec<(&'a [usize], &'a [usize])> {
    let mut splits = Vec::new();
    let mut index = 0usize;
    while index < indices.len() {
        if is_aka_sequence(tokens, indices, index) {
            splits.push((&indices[..index], &indices[index + 3..]));
            index += 3;
            continue;
        }
        if indices
            .get(index)
            .and_then(|token_index| tokens.get(*token_index))
            .is_some_and(|token| token.normalized == "AKA")
        {
            splits.push((&indices[..index], &indices[index + 1..]));
        }
        index += 1;
    }
    splits
}

fn slash_split_positions(tokens: &[Token], indices: &[usize]) -> Vec<usize> {
    indices
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(offset, token_index)| {
            tokens
                .get(*token_index)
                .is_some_and(|token| token.separator_before == SeparatorKind::Slash)
                .then_some(offset)
        })
        .collect()
}

fn subtitle_split_positions(tokens: &[Token], indices: &[usize]) -> Vec<usize> {
    indices
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(offset, token_index)| {
            tokens
                .get(*token_index)
                .is_some_and(|token| token.separator_before == SeparatorKind::Other)
                .then_some(offset)
        })
        .collect()
}

fn remove_part_connector_variant(tokens: &[Token], indices: &[usize]) -> Option<String> {
    let filtered = indices
        .iter()
        .copied()
        .filter(|index| {
            tokens
                .get(*index)
                .is_none_or(|token| token.normalized != "PART")
        })
        .collect::<Vec<_>>();
    (filtered.len() < indices.len() && !filtered.is_empty())
        .then(|| normalized_title_from_indices(tokens, &filtered))
}

fn canonical_edition(raw: &str) -> String {
    match raw.to_ascii_uppercase().as_str() {
        "UNCUT" => "Uncut".to_string(),
        "UNCENSORED" => "Uncensored".to_string(),
        "EXTENDED" => "Extended".to_string(),
        "DIRECTORS" | "DIRECTOR" => "Directors".to_string(),
        _ => raw.to_string(),
    }
}

fn anime_version_from_identity(identity: &ReleaseIdentity) -> Option<u32> {
    match identity {
        ReleaseIdentity::AbsoluteIdentity { version, .. } => *version,
        _ => None,
    }
}

fn contextual_hits_within_title_zone(
    tokens: &[Token],
    title_indices: &[usize],
    accepted_alias_hits: &[AliasHit],
    alias_oracle: &AliasOracle,
) -> Vec<AliasHit> {
    if title_indices.is_empty() {
        return Vec::new();
    }
    let mut title_indices_sorted = title_indices.to_vec();
    title_indices_sorted.sort_unstable();
    title_indices_sorted.dedup();

    let mut ordered_hits = title_indices_sorted
        .iter()
        .filter_map(|token_start| alias_oracle.hits_at.get(*token_start))
        .flat_map(|hits| hits.iter())
        .filter(|hit| {
            (hit.token_range.start_token..hit.token_range.end_token)
                .all(|index| title_indices_sorted.binary_search(&index).is_ok())
                && !accepted_alias_hits.iter().any(|accepted| {
                    accepted.token_range.start_token == hit.token_range.start_token
                        && accepted.token_range.end_token == hit.token_range.end_token
                        && accepted.pattern_id == hit.pattern_id
                })
        })
        .cloned()
        .collect::<Vec<_>>();
    // The oracle keeps only the outermost hit at each start. When that hit runs
    // past the title (`Title Part 2` where `Part 2` reads as the cour), the
    // catalog name that the title itself spells (`Title`) is still a hit.
    let in_title = |index: usize| title_indices_sorted.binary_search(&index).is_ok();
    for hit in title_indices_sorted
        .iter()
        .filter_map(|token_start| alias_oracle.hits_at.get(*token_start))
        .flat_map(|hits| hits.iter())
    {
        let start = hit.token_range.start_token;
        let inside = (start..hit.token_range.end_token)
            .take_while(|index| in_title(*index))
            .count();
        if inside == 0 || start + inside >= hit.token_range.end_token {
            continue;
        }
        let trimmed = (1..=inside).rev().find_map(|len| {
            let text = tokens
                .get(start..start + len)?
                .iter()
                .map(|token| token.normalized.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            alias_oracle
                .patterns
                .iter()
                .position(|pattern| pattern.kind == hit.evidence && pattern.text == text)
                .map(|pattern_id| (len, pattern_id))
        });
        let Some((len, pattern_id)) = trimmed else {
            continue;
        };
        let token_range = TokenRange {
            start_token: start,
            end_token: start + len,
        };
        if accepted_alias_hits.iter().any(|accepted| {
            accepted.token_range == token_range && accepted.pattern_id == pattern_id
        }) {
            continue;
        }
        ordered_hits.push(AliasHit {
            token_range,
            pattern_id,
            evidence: hit.evidence,
            score_weight: hit.evidence.score_weight(),
        });
    }
    ordered_hits.sort_by(|left, right| {
        left.token_range
            .start_token
            .cmp(&right.token_range.start_token)
            .then(left.evidence.precedence().cmp(&right.evidence.precedence()))
            .then(right.token_range.len().cmp(&left.token_range.len()))
            .then(left.pattern_id.cmp(&right.pattern_id))
    });
    let mut selected = Vec::new();
    for hit in ordered_hits {
        if selected.iter().any(|accepted_hit: &AliasHit| {
            accepted_hit.token_range.start_token <= hit.token_range.start_token
                && accepted_hit.token_range.end_token >= hit.token_range.end_token
        }) {
            continue;
        }
        selected.push(hit);
    }
    selected
}

fn global_range_season_annotations(state: &ParseState, tokens: &[Token]) -> Vec<u32> {
    let ReleaseIdentity::RangePackIdentity {
        season: None,
        range_start,
        range_end,
    } = state.identity
    else {
        return Vec::new();
    };

    (0..tokens.len())
        .find_map(|index| {
            let range = parse_multi_season_bounded_range_at(tokens, index)?;
            let scope = explicit_season_scope_after(tokens, index)?;
            (range.range_start == range_start
                && range.range_end == range_end
                && range.consumed.iter().all(|token_index| {
                    state.consumed_tokens.contains(*token_index)
                        && !state.title_token_mask.contains(*token_index)
                }))
            .then_some(scope.seasons)
        })
        .unwrap_or_default()
}

/// A contiguous run of numbers under one written season, read as absolute,
/// is read the way the catalog's episode table fits it. `S2 [01-13]` on a
/// title whose second season holds absolute numbers 14-25 is that season's
/// episodes 1-13, since absolute 1-13 would be another season. A first-season
/// run that fits the season is that season's episodes. A run both readings
/// fit on a later season, or one neither fits, is left as read, and so is
/// everything without a catalog episode table. A run read as the season's
/// episodes stays so: a written season and episode outweigh the catalog.
fn catalog_season_run(episode: &mut ParsedEpisodeMetadata, context: &ContextIndex) {
    let run = |numbers: &[u32]| -> Option<(u32, u32)> {
        let (first, last) = (*numbers.first()?, *numbers.last()?);
        (numbers.len() >= 2 && numbers.windows(2).all(|pair| pair[1] == pair[0] + 1))
            .then_some((first, last))
    };
    let [season] = episode.season_numbers.as_slice() else {
        return;
    };
    let season = *season;
    if season == 0 || episode.full_season || episode.is_multi_season || episode.is_series_pack {
        return;
    }
    if !episode.episode_numbers.is_empty() {
        return;
    }
    let Some((start, end)) = run(&episode.absolute_episode_numbers) else {
        return;
    };
    let in_season = context.episodes.iter().filter(|hint| {
        hint.season == Some(season) && hint.episode.is_some_and(|number| number >= 1)
    });
    let Some(season_last) = in_season.clone().filter_map(|hint| hint.episode).max() else {
        return;
    };
    let season_absolute = in_season.filter_map(|hint| hint.absolute);
    let span = season_absolute.clone().min().zip(season_absolute.max());
    let catalog_last = context.absolute_numbers.last().copied();
    let fits_season = end <= season_last;
    let fits_absolute = span.is_some_and(|(low, high)| (low..=high).contains(&start))
        && catalog_last.is_some_and(|last| end <= last);
    let to_relative = (season == 1 && fits_season && span.is_none_or(|(low, _)| low == 1))
        || (season >= 2 && span.is_some() && !fits_absolute && (fits_season || start <= 1));
    if to_relative {
        episode.season = Some(season);
        episode.episode_numbers = (start..=end).collect();
        episode.absolute_episode = None;
        episode.absolute_episode_numbers = Vec::new();
    }
}

fn project_episode(
    identity: &ReleaseIdentity,
    tokens: &[Token],
    title_token_mask: &FixedBitSet,
    context: &ContextIndex,
    global_range_seasons: &[u32],
) -> Option<ParsedEpisodeMetadata> {
    match identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season,
            episode_numbers,
        } => Some(ParsedEpisodeMetadata {
            season: *season,
            season_numbers: season.iter().copied().collect(),
            episode_numbers: episode_numbers.clone(),
            absolute_episode: contextual_absolute_companion(
                identity,
                tokens,
                title_token_mask,
                context,
            )
            .first()
            .copied(),
            absolute_episode_numbers: contextual_absolute_companion(
                identity,
                tokens,
                title_token_mask,
                context,
            ),
            special_absolute_episode_numbers: Vec::new(),
            air_date: None,
            daily_part: None,
            full_season: false,
            is_partial_season: false,
            is_multi_season: false,
            is_series_pack: false,
            // `Part 2 - 08`: the cour the episode counts from.
            season_part: lattice::cour_part_of_episode(tokens, episode_numbers),
            is_season_extra: false,
            is_split_episode: episode_numbers.len() > 1,
            // A cour's `Part 2` numbers a season's half, not a mini-series.
            is_mini_series: lattice::cour_part_of_episode(tokens, episode_numbers).is_none()
                && detect_mini_series_tokens(tokens),
            special_kind: None,
            release_type: if episode_numbers.len() > 1 {
                ParsedEpisodeReleaseType::MultiEpisode
            } else {
                ParsedEpisodeReleaseType::SingleEpisode
            },
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::DailyIdentity { air_date, part } => Some(ParsedEpisodeMetadata {
            season: None,
            season_numbers: Vec::new(),
            episode_numbers: Vec::new(),
            absolute_episode: contextual_absolute_companion(
                identity,
                tokens,
                title_token_mask,
                context,
            )
            .first()
            .copied(),
            absolute_episode_numbers: contextual_absolute_companion(
                identity,
                tokens,
                title_token_mask,
                context,
            ),
            special_absolute_episode_numbers: Vec::new(),
            air_date: Some(*air_date),
            daily_part: *part,
            full_season: false,
            is_partial_season: false,
            is_multi_season: false,
            is_series_pack: false,
            season_part: None,
            is_season_extra: false,
            is_split_episode: false,
            is_mini_series: false,
            special_kind: None,
            release_type: ParsedEpisodeReleaseType::Daily,
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::AbsoluteIdentity {
            absolute_episode_numbers,
            ..
        } => Some(ParsedEpisodeMetadata {
            season: None,
            season_numbers: Vec::new(),
            episode_numbers: Vec::new(),
            absolute_episode: absolute_episode_numbers.first().copied(),
            absolute_episode_numbers: absolute_episode_numbers.clone(),
            special_absolute_episode_numbers: Vec::new(),
            air_date: None,
            daily_part: None,
            full_season: false,
            is_partial_season: false,
            is_multi_season: false,
            is_series_pack: false,
            season_part: None,
            is_season_extra: false,
            is_split_episode: false,
            is_mini_series: detect_mini_series_tokens(tokens),
            special_kind: None,
            release_type: if absolute_episode_numbers.len() > 1 {
                ParsedEpisodeReleaseType::RangePack
            } else {
                ParsedEpisodeReleaseType::SingleEpisode
            },
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::SeasonPackIdentity {
            seasons,
            is_partial,
            season_part,
            is_series_pack,
            ..
        } => Some(ParsedEpisodeMetadata {
            season: (seasons.len() == 1).then(|| seasons[0]),
            season_numbers: seasons.clone(),
            // `[01-04x01-67 из 92]`: a part of several seasons keeps the
            // episodes it writes.
            episode_numbers: if seasons.len() > 1 && *is_partial {
                crate::convention::russian::multi_season_episodes(tokens).unwrap_or_default()
            } else {
                Vec::new()
            },
            absolute_episode: None,
            absolute_episode_numbers: Vec::new(),
            special_absolute_episode_numbers: Vec::new(),
            air_date: None,
            daily_part: None,
            full_season: !is_partial,
            is_partial_season: *is_partial,
            is_multi_season: seasons.len() > 1,
            is_series_pack: *is_series_pack,
            season_part: *season_part,
            is_season_extra: detect_season_extra_tokens(tokens),
            is_split_episode: false,
            is_mini_series: false,
            special_kind: None,
            release_type: ParsedEpisodeReleaseType::SeasonPack,
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::RangePackIdentity {
            season,
            range_start,
            range_end,
        } => Some(ParsedEpisodeMetadata {
            season: *season,
            season_numbers: if season.is_some() {
                season.iter().copied().collect()
            } else {
                global_range_seasons.to_vec()
            },
            episode_numbers: if season.is_some() {
                (*range_start..=*range_end).collect()
            } else {
                Vec::new()
            },
            absolute_episode: season.is_none().then_some(*range_start),
            absolute_episode_numbers: if season.is_none() {
                (*range_start..=*range_end).collect()
            } else {
                Vec::new()
            },
            special_absolute_episode_numbers: Vec::new(),
            air_date: None,
            daily_part: None,
            full_season: false,
            is_partial_season: false,
            is_multi_season: season.is_none() && global_range_seasons.len() > 1,
            is_series_pack: false,
            season_part: None,
            is_season_extra: false,
            is_split_episode: false,
            is_mini_series: false,
            special_kind: None,
            release_type: ParsedEpisodeReleaseType::RangePack,
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::SpecialIdentity {
            special_kind,
            episode_hint,
            ..
        } => Some(ParsedEpisodeMetadata {
            season: None,
            season_numbers: Vec::new(),
            episode_numbers: Vec::new(),
            absolute_episode: None,
            absolute_episode_numbers: Vec::new(),
            special_absolute_episode_numbers: episode_hint.iter().copied().collect(),
            air_date: None,
            daily_part: None,
            full_season: false,
            is_partial_season: false,
            is_multi_season: false,
            is_series_pack: false,
            season_part: None,
            is_season_extra: false,
            is_split_episode: false,
            is_mini_series: false,
            special_kind: Some(*special_kind),
            release_type: ParsedEpisodeReleaseType::SingleEpisode,
            raw: Some(render_identity_raw(identity, tokens)),
        }),
        ReleaseIdentity::MovieIdentity | ReleaseIdentity::Unknown => None,
    }
}

fn detect_season_extra_tokens(tokens: &[Token]) -> bool {
    tokens
        .iter()
        .any(|token| matches!(token.normalized.as_str(), "EXTRAS" | "SUBPACK"))
}

/// `Complete 3 Part Mini Series`, `Complete Mini Series`: the start of the
/// completeness word that writes the mini-series word at `index` as the
/// release's scope, with an optional part count between them.
fn complete_part_count_before(tokens: &[Token], index: usize) -> Option<usize> {
    let word = |i: usize| tokens[i].normalized.as_str();
    if index >= 1 && completeness_word_before(word(index - 1)) {
        return Some(index - 1);
    }
    if index >= 3
        && matches!(word(index - 1), "PART" | "PARTS")
        && word(index - 2).bytes().all(|b| b.is_ascii_digit())
        && !word(index - 2).is_empty()
        && completeness_word_before(word(index - 3))
    {
        return Some(index - 3);
    }
    None
}

fn completeness_word_before(word: &str) -> bool {
    matches!(word, "COMPLETE" | "FULL")
}

fn detect_mini_series_tokens(tokens: &[Token]) -> bool {
    tokens.iter().enumerate().any(|(index, token)| {
        matches!(token.normalized.as_str(), "PART" | "PT" | "VOL" | "VOLUME")
            && tokens.get(index + 1).is_some_and(|candidate| {
                parse_numeric_token(candidate.normalized.as_str()).is_some()
            })
    })
}

fn contextual_absolute_companion(
    identity: &ReleaseIdentity,
    tokens: &[Token],
    title_token_mask: &FixedBitSet,
    context: &ContextIndex,
) -> Vec<u32> {
    if context.absolute_numbers.is_empty() {
        return written_absolute_beside_episode(identity, tokens);
    }
    if !matches!(
        identity,
        ReleaseIdentity::StandardEpisodeIdentity { .. } | ReleaseIdentity::DailyIdentity { .. }
    ) {
        return Vec::new();
    }

    // Numbers written with the season-and-episode marker (`[01x01-05 из 10]`,
    // `S02E20-21`) are that marker's range and total, never an absolute.
    let marker =
        |index: usize| parse_standard_episode_token(tokens[index].normalized.as_str()).is_some();
    // A name that writes its season as a marker (`S04 - 18`, `05x01`, or a
    // `(S03E26)` beside `3rd Season - 02`) numbers its episodes within that
    // season: the episode it reads is not also offered as counted from the
    // series start, except in a first season, where the two counts agree.
    // A number written apart from it (`Final Season-60 ... S4E01`) still is.
    let season_marked = tokens
        .iter()
        .enumerate()
        .any(|(index, token)| marker(index) || compact_season_marker(token.normalized.as_str()));
    let in_season_episode = |value: u32| match identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season,
            episode_numbers,
        } => season_marked && *season != Some(1) && episode_numbers.contains(&value),
        _ => false,
    };
    // `1_2`: a number joined to another by an underscore is a written
    // fraction, not an episode.
    let joined_fraction = |index: usize| {
        (tokens[index].separator_before == SeparatorKind::Underscore
            && index.checked_sub(1).is_some_and(|previous| {
                parse_numeric_token(tokens[previous].normalized.as_str()).is_some()
            }))
            || tokens.get(index + 1).is_some_and(|next| {
                next.separator_before == SeparatorKind::Underscore
                    && parse_numeric_token(next.normalized.as_str()).is_some()
            })
    };
    let with_marker = |index: usize| {
        let token = &tokens[index];
        (index > 0
            && token.separator_before == SeparatorKind::Hyphen
            && !token.separator_before_has_space
            && marker(index - 1))
            || token.group_id.is_some_and(|group| {
                tokens
                    .iter()
                    .enumerate()
                    .any(|(other, t)| other != index && t.group_id == Some(group) && marker(other))
            })
    };
    let read_as_episode = |value: u32| match identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            episode_numbers, ..
        } => {
            episode_numbers.contains(&value)
                && !tokens.iter().any(|token| {
                    parse_standard_episode_token(token.normalized.as_str())
                        .is_some_and(|(_, episodes)| episodes.contains(&value))
                })
        }
        _ => false,
    };
    let candidates = tokens
        .iter()
        .enumerate()
        // A number in the series name is never an episode number.
        .filter(|(index, _)| !title_token_mask.contains(*index))
        .filter(|(index, _)| !with_marker(*index))
        // `Part 3`, `Vol 2`: the number counts parts of a work, not episodes.
        .filter(|(index, _)| {
            !index.checked_sub(1).is_some_and(|previous| {
                matches!(
                    tokens[previous].normalized.as_str(),
                    "PART" | "PT" | "VOL" | "VOLUME"
                )
            })
        })
        .filter(|(index, _)| !joined_fraction(*index))
        .filter_map(|(index, token)| {
            parse_numeric_token(token.normalized.as_str()).map(|value| (index, value))
        })
        .filter(|(_, value)| contains_sorted(&context.absolute_numbers, value))
        .filter(|(_, value)| !in_season_episode(*value))
        .collect::<Vec<_>>();
    // `Title 2nd Season - 20(44)`: when another number is written beside it,
    // the one the reading takes as the season's episode is not also an
    // absolute. Alone (`Title S2 - 03`) it stays the absolute alternative,
    // since a season's episode may be counted from the series start.
    let another_written = |value: u32| candidates.iter().any(|(_, other)| *other != value);
    let candidates = candidates
        .iter()
        .copied()
        .filter(|(_, value)| !(read_as_episode(*value) && another_written(*value)))
        .filter(|(index, value)| absolute_companion_allowed(tokens, *index, *value, context))
        .map(|(_, value)| value)
        .collect::<Vec<_>>();

    let mut candidates = candidates;
    sort_and_dedup(&mut candidates);

    if candidates.len() == 1 {
        candidates
    } else {
        Vec::new()
    }
}

/// `4th Season - 20(92)`, `2nd Season - 02 (172)`: a larger number in
/// parentheses right after the season's episode is the same episode counted
/// from the series start.
fn written_absolute_beside_episode(identity: &ReleaseIdentity, tokens: &[Token]) -> Vec<u32> {
    let ReleaseIdentity::StandardEpisodeIdentity {
        season: Some(season),
        episode_numbers,
    } = identity
    else {
        return Vec::new();
    };
    let [episode] = episode_numbers.as_slice() else {
        return Vec::new();
    };
    if *season < 2 {
        return Vec::new();
    }
    let found = (1..tokens.len()).filter_map(|index| {
        let (number, total) = (&tokens[index - 1], &tokens[index]);
        let digits = |t: &Token| t.normalized.bytes().all(|b| b.is_ascii_digit());
        // The count closes the episode: a tag or nothing follows, not more of
        // an episode phrase (`3 (15) серия`).
        let closes = tokens
            .get(index + 1)
            .is_none_or(|next| next.bracket_depth > 0 && next.group_id != total.group_id);
        (closes
            && digits(number)
            && digits(total)
            && parse_numeric_token(number.normalized.as_str()) == Some(*episode)
            && total.separator_before == SeparatorKind::OpenParen
            && total.separator_after == SeparatorKind::CloseParen
            && (2..=4).contains(&total.normalized.len()))
        .then(|| parse_numeric_token(total.normalized.as_str()))
        .flatten()
        .filter(|value| *value > *episode && *value < 2_000 && !(1900..=2100).contains(value))
    });
    let mut found: Vec<u32> = found.collect();
    sort_and_dedup(&mut found);
    if found.len() == 1 { found } else { Vec::new() }
}

/// `S04`, `S2`: a season written as a marker, not as a word.
fn compact_season_marker(token: &str) -> bool {
    token.strip_prefix('S').is_some_and(|digits| {
        (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
    })
}

fn absolute_companion_allowed(
    tokens: &[Token],
    index: usize,
    value: u32,
    context: &ContextIndex,
) -> bool {
    if value > 2000 || is_split_codec_number(tokens, index) {
        return false;
    }
    let Some(token) = tokens.get(index) else {
        return false;
    };
    let previous = index.checked_sub(1).and_then(|prev| tokens.get(prev));
    let next = tokens.get(index + 1);
    let title_sandwiched = previous.is_some_and(is_title_like_token)
        && next.is_some_and(is_title_like_token)
        && token.separator_before != SeparatorKind::Hyphen
        && next.is_none_or(|candidate| candidate.separator_before != SeparatorKind::Hyphen);
    let technical_group_anchor = bare_absolute_before_technical_group(tokens, index, context);

    if title_sandwiched && !technical_group_anchor {
        return false;
    }

    token.separator_before == SeparatorKind::Hyphen
        || previous.is_some_and(|candidate| is_episode_label_marker(candidate.normalized.as_str()))
        || next.is_some_and(|candidate| is_episode_label_marker(candidate.normalized.as_str()))
        || tokens
            .iter()
            .skip(index + 1)
            .take(2)
            .any(|candidate| parse_standard_episode_token(candidate.normalized.as_str()).is_some())
        || technical_group_anchor
}

fn bare_absolute_before_technical_group(
    tokens: &[Token],
    index: usize,
    context: &ContextIndex,
) -> bool {
    let Some(first_technical_token) = tokens.get(index + 1) else {
        return false;
    };
    if !matches!(
        first_technical_token.separator_before,
        SeparatorKind::OpenBracket | SeparatorKind::OpenParen
    ) {
        return false;
    }
    let Some(group_id) = first_technical_token.group_id else {
        return false;
    };
    let title_ends_before_absolute = context.aliases.iter().any(|alias| {
        !alias.tokens.is_empty()
            && alias.tokens.len() <= index
            && tokens[index - alias.tokens.len()..index]
                .iter()
                .map(|token| token.normalized.as_str())
                .eq(alias.tokens.iter().map(String::as_str))
    });
    title_ends_before_absolute
        && tokens
            .iter()
            .skip(index + 1)
            .take_while(|token| token.group_id == Some(group_id))
            .any(|token| {
                let compound = detect_compound_metadata(token.normalized.as_str());
                parse_resolution_quality_token(token.normalized.as_str()).is_some()
                    || normalize_source_token(token.normalized.as_str()).is_some()
                    || compound.video_codec.is_some()
            })
}

fn is_episode_label_marker(token: &str) -> bool {
    matches!(
        token,
        "EP" | "EPS" | "EPISODE" | "EPISODES" | "BOL" | "BLM" | "PART" | "PT"
    )
}

fn finalize_score(state: &ParseState, tokens: &[Token], annotations: &[TokenAnnotations]) -> i32 {
    let mut score = state.score;
    if matches!(state.family, ParseFamily::Movie) && state.title_token_indices.is_empty() {
        score -= 25;
    }
    if matches!(
        state.family,
        ParseFamily::StandardEpisode
            | ParseFamily::DailyEpisode
            | ParseFamily::AnimeAbsolute
            | ParseFamily::SeasonPack
            | ParseFamily::EpisodeRangePack
            | ParseFamily::Special
    ) && matches!(state.identity, ReleaseIdentity::Unknown)
    {
        score -= 45;
    }
    for index in &state.title_token_indices {
        if let Some(annotation) = annotations.get(*index)
            && is_strong_anchor(annotation.primary_role)
        {
            score -= 20;
        }
    }
    let unresolved_strong_anchors = annotations
        .iter()
        .enumerate()
        .filter(|(index, annotation)| {
            is_strong_anchor(annotation.primary_role)
                && !state.consumed_tokens.contains(*index)
                && !state.title_token_mask.contains(*index)
        })
        .count();
    score -= (unresolved_strong_anchors.min(6) as i32) * 10;
    score -= tokens
        .iter()
        .enumerate()
        .filter(|(index, token)| {
            !state.consumed_tokens.contains(*index)
                && !state.title_token_mask.contains(*index)
                && !token.raw.trim().is_empty()
        })
        .count() as i32
        * 5;
    score
}

fn contains_sorted<T: Ord>(values: &[T], needle: &T) -> bool {
    values.binary_search(needle).is_ok()
}

fn sort_and_dedup<T: Ord>(values: &mut Vec<T>) {
    values.sort_unstable();
    values.dedup();
}

fn build_context_index(context: &ReleaseParseContext) -> ContextIndex {
    let mut index = ContextIndex {
        facet_hint: context.facet_hint,
        years: context.known_years.to_vec(),
        ..Default::default()
    };

    if let Some(tokens) = normalized_phrase(context.title.name.as_str()) {
        push_alias_tokens(
            &mut index.aliases,
            context.title.name.as_str(),
            tokens,
            "context:title_canonical_hit",
        );
    }

    for alias in &context.aliases {
        push_alias_entry(&mut index.aliases, alias);
    }
    let canonical = compact_name(context.title.name.as_str());
    // A name that only differs from a season-free catalog name by a sign
    // that carries meaning (`Title!+!` beside `Title!`) cannot be told apart
    // from it in a release; spacing and punctuation do not count.
    let fold = |raw: &str| {
        raw.chars()
            .filter(|ch| {
                ch.is_alphanumeric()
                    || !(ch.is_whitespace()
                        || matches!(
                            ch,
                            '-' | '–'
                                | '—'
                                | ':'
                                | '.'
                                | ','
                                | '!'
                                | '?'
                                | '\''
                                | '"'
                                | '~'
                                | '～'
                                | '('
                                | ')'
                                | '['
                                | ']'
                                | '/'
                                | '_'
                                | '·'
                                | '・'
                                | '’'
                                | '‘'
                                | '：'
                                | '！'
                                | '？'
                                | '，'
                                | '。'
                        ))
            })
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let unseasoned: Vec<(String, String)> = context
        .aliases
        .iter()
        .filter(|alias| alias.season.is_none())
        .map(|alias| (compact_name(alias.name.as_str()), fold(alias.name.as_str())))
        .collect();
    let mut seasoned: Vec<(String, u32)> = context
        .aliases
        .iter()
        .filter_map(|alias| {
            let season = alias.season?;
            let key = compact_name(alias.name.as_str());
            let folded = fold(alias.name.as_str());
            let marked_twin = unseasoned
                .iter()
                .any(|(other, other_folded)| *other == key && *other_folded != folded);
            (!marked_twin).then_some((key, season))
        })
        .filter(|(key, season)| !key.is_empty() && *key != canonical && (1..=99).contains(season))
        .collect();
    seasoned.sort();
    seasoned.dedup();
    let twice: std::collections::HashSet<String> = seasoned
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .map(|pair| pair[0].0.clone())
        .collect();
    seasoned.retain(|(key, season)| *season >= 2 && !twice.contains(key));
    index.season_aliases = seasoned;
    for imdb_id in &context.imdb_ids {
        if let Some(value) = parse_imdb_id(imdb_id.as_str()) {
            index.aliases.push(AliasEntry {
                raw: value.clone(),
                tokens: vec![value],
                code: "context:title_alias_hit",
            });
        }
    }
    for episode in &context.episodes {
        push_episode_entries(&mut index, episode);
    }

    sort_and_dedup(&mut index.years);
    sort_and_dedup(&mut index.air_dates);
    sort_and_dedup(&mut index.absolute_numbers);

    index
}

fn push_alias_entry(entries: &mut Vec<AliasEntry>, alias: &ContextAlias) {
    if let Some(tokens) = normalized_phrase(alias.name.as_str()) {
        push_alias_tokens(
            entries,
            alias.name.as_str(),
            tokens,
            "context:title_alias_hit",
        );
    }
}

fn push_episode_entries(index: &mut ContextIndex, episode: &ContextEpisode) {
    index.episodes.push(EpisodeContextHint {
        season: episode.season,
        episode: episode.episode,
        absolute: episode.absolute_number,
        aired: episode.air_date.map(|date| chrono::Datelike::year(&date)),
    });
    if let Some(title) = episode.title.as_deref()
        && let Some(tokens) = normalized_phrase(title)
    {
        index.episode_titles.push(AliasEntry {
            raw: title.to_string(),
            tokens,
            code: "context:episode_title_hit",
        });
    }
    for alias in &episode.title_aliases {
        if let Some(tokens) = normalized_phrase(alias) {
            index.episode_titles.push(AliasEntry {
                raw: alias.clone(),
                tokens,
                code: "context:episode_title_hit",
            });
        }
    }
    if let Some(air_date) = episode.air_date {
        index.air_dates.push(air_date);
    }
    if let Some(absolute_number) = episode.absolute_number {
        index.absolute_numbers.push(absolute_number);
    }
}

fn push_alias_tokens(
    entries: &mut Vec<AliasEntry>,
    raw: &str,
    tokens: Vec<String>,
    code: &'static str,
) {
    push_unique_alias_entry(entries, raw, tokens.clone(), code);
    for variant in merged_alias_token_variants(tokens.as_slice()) {
        push_unique_alias_entry(entries, raw, variant, code);
    }
}

fn push_unique_alias_entry(
    entries: &mut Vec<AliasEntry>,
    raw: &str,
    tokens: Vec<String>,
    code: &'static str,
) {
    if tokens.is_empty() {
        return;
    }
    if entries
        .iter()
        .any(|entry| entry.code == code && entry.tokens == tokens)
    {
        return;
    }
    entries.push(AliasEntry {
        raw: raw.to_string(),
        tokens,
        code,
    });
}

fn merged_alias_token_variants(tokens: &[String]) -> Vec<Vec<String>> {
    let mut variants = Vec::new();
    for index in 0..tokens.len().saturating_sub(1) {
        if tokens[index].len() > 2 && tokens[index + 1].len() > 2 {
            continue;
        }
        let mut variant = Vec::with_capacity(tokens.len().saturating_sub(1));
        variant.extend(tokens[..index].iter().cloned());
        variant.push(format!("{}{}", tokens[index], tokens[index + 1]));
        variant.extend(tokens[index + 2..].iter().cloned());
        variants.push(variant);
    }
    variants
}

/// `D@bbe`, `Ke$ha`: the catalogue name writes `@` or `$` for a letter inside
/// one word, so its normalized form loses a letter the name writes (`M*A*S*H`
/// separates letters and is not one).
fn canonical_title_has_symbol_in_word(context: &ContextIndex) -> bool {
    context
        .aliases
        .iter()
        .filter(|alias| alias.code == "context:title_canonical_hit")
        .any(|alias| {
            let chars: Vec<char> = alias.raw.chars().collect();
            chars
                .windows(3)
                .any(|w| w[0].is_alphabetic() && w[2].is_alphabetic() && matches!(w[1], '@' | '$'))
        })
}

fn canonical_context_title(context: &ContextIndex) -> Option<String> {
    context
        .aliases
        .iter()
        .find(|alias| alias.code == "context:title_canonical_hit")
        .map(|alias| alias.tokens.join(" "))
}

fn fallback_title_from_context(
    tokens: &[Token],
    annotations: &[TokenAnnotations],
    context: &ContextIndex,
) -> Option<String> {
    let boundary = tokens
        .iter()
        .enumerate()
        .find(|(index, _)| {
            annotations.get(*index).is_some_and(|annotation| {
                matches!(
                    annotation.primary_role,
                    TokenRole::Year
                        | TokenRole::Quality
                        | TokenRole::Source
                        | TokenRole::StreamingService
                        | TokenRole::VideoCodec
                        | TokenRole::AudioCodec
                        | TokenRole::AudioChannels
                        | TokenRole::EpisodeMarker
                        | TokenRole::SeasonMarker
                        | TokenRole::DateMarker
                        | TokenRole::PackMarker
                        | TokenRole::SpecialMarker
                        | TokenRole::ExternalId
                        | TokenRole::ChecksumOrHash
                )
            })
        })
        .map(|(index, _)| index)
        .unwrap_or(tokens.len());
    let mut seen_ungrouped_prefix = false;
    let window = collapse_aka_tokens(
        tokens
            .iter()
            .take(boundary)
            .filter(|token| {
                if !seen_ungrouped_prefix && token.group_id.is_some() {
                    return false;
                }
                if token.group_id.is_none() {
                    seen_ungrouped_prefix = true;
                }
                !(token.group_id.is_some()
                    && token
                        .raw
                        .chars()
                        .any(|ch| !ch.is_ascii() && ch.is_alphabetic()))
            })
            .map(|token| token.normalized.clone())
            .collect::<Vec<_>>(),
    );
    let mut aliases = context.aliases.iter().collect::<Vec<_>>();
    aliases.sort_by_key(|alias| std::cmp::Reverse(alias.tokens.len()));
    aliases
        .into_iter()
        .find(|alias| {
            !alias.tokens.is_empty()
                && alias.tokens.len() <= window.len()
                && window
                    .windows(alias.tokens.len())
                    .any(|candidate| candidate == alias.tokens)
        })
        .map(|alias| alias.tokens.join(" "))
}

fn context_episode_for_season(context: &ContextIndex, season: u32) -> Option<u32> {
    let mut matched = None;
    for episode in &context.episodes {
        if episode.season != Some(season) {
            continue;
        }
        let Some(candidate) = episode.episode else {
            continue;
        };
        match matched {
            Some(existing) if existing != candidate => return None,
            Some(_) => {}
            None => matched = Some(candidate),
        }
    }
    matched
}

fn alias_automaton_for_patterns(
    patterns: &[AliasPattern],
) -> Result<Arc<AhoCorasick>, aho_corasick::BuildError> {
    let key = patterns
        .iter()
        .map(|pattern| pattern.text.clone())
        .collect::<Vec<_>>();
    if let Some(automaton) = cached_alias_automaton(key.as_slice()) {
        return Ok(automaton);
    }

    // Most pattern sets are a single name's own context and are searched
    // once over a short name, so the cheap-to-build contiguous NFA is chosen
    // over the DFA the builder would pick for a small set. Every kind reports
    // the same matches.
    let automaton = Arc::new(
        AhoCorasickBuilder::new()
            .kind(Some(AhoCorasickKind::ContiguousNFA))
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build(key.iter().map(String::as_str))?,
    );
    remember_alias_automaton(key, Arc::clone(&automaton));
    Ok(automaton)
}

fn alias_automaton_cache() -> &'static Mutex<VecDeque<AliasAutomatonCacheEntry>> {
    static CACHE: OnceLock<Mutex<VecDeque<AliasAutomatonCacheEntry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn cached_alias_automaton(key: &[String]) -> Option<Arc<AhoCorasick>> {
    let mut cache = alias_automaton_cache().lock().ok()?;
    let position = cache.iter().position(|entry| entry.key == key)?;
    let entry = cache.remove(position)?;
    let automaton = Arc::clone(&entry.automaton);
    cache.push_front(entry);
    Some(automaton)
}

fn remember_alias_automaton(key: Vec<String>, automaton: Arc<AhoCorasick>) {
    let Ok(mut cache) = alias_automaton_cache().lock() else {
        return;
    };
    if let Some(position) = cache.iter().position(|entry| entry.key == key) {
        if let Some(entry) = cache.remove(position) {
            cache.push_front(entry);
        }
        return;
    }
    while cache.len() >= ALIAS_AUTOMATON_CACHE_CAPACITY {
        cache.pop_back();
    }
    cache.push_front(AliasAutomatonCacheEntry { key, automaton });
}

fn build_alias_oracle(tokens: &[Token], context: &ContextIndex) -> AliasOracle {
    let mut patterns = Vec::<AliasPattern>::new();
    for alias in &context.aliases {
        if alias.tokens.is_empty() {
            continue;
        }
        let kind = if alias.code == "context:title_canonical_hit" {
            AliasEvidenceKind::CanonicalTitle
        } else {
            AliasEvidenceKind::TitleAlias
        };
        patterns.push(AliasPattern {
            text: alias.tokens.join(" "),
            kind,
            raw: alias.raw.clone(),
        });
    }
    for alias in &context.episode_titles {
        if alias.tokens.is_empty() {
            continue;
        }
        patterns.push(AliasPattern {
            text: alias.tokens.join(" "),
            kind: AliasEvidenceKind::EpisodeTitle,
            raw: alias.raw.clone(),
        });
    }
    if patterns.is_empty() {
        return AliasOracle::default();
    }

    // Standard + overlapping is intentional here: the beam wants every viable
    // alias span and applies its own precedence and nesting filters afterward.
    let automaton = match alias_automaton_for_patterns(&patterns) {
        Ok(automaton) => automaton,
        Err(_) => {
            return AliasOracle {
                patterns,
                hits_at: vec![AliasHitList::new(); tokens.len()],
                parse_hints: vec!["alias_oracle_construction_failed".to_string()],
            };
        }
    };
    let (haystack, token_byte_map) = join_tokens_with_map(tokens);
    let mut hits_at = vec![AliasHitList::new(); tokens.len()];

    for mat in automaton.find_overlapping_iter(&haystack) {
        let Some(token_range) = byte_range_to_token_range(mat.start(), mat.end(), &token_byte_map)
        else {
            continue;
        };
        let pattern_id = mat.pattern().as_usize();
        let pattern = &patterns[pattern_id];
        if let Some(bucket) = hits_at.get_mut(token_range.start_token) {
            bucket.push(AliasHit {
                token_range,
                pattern_id,
                evidence: pattern.kind,
                score_weight: pattern.kind.score_weight(),
            });
        }
    }

    for hits in hits_at.iter_mut().filter(|hits| !hits.is_empty()) {
        hits.sort_by(|left, right| {
            left.evidence
                .precedence()
                .cmp(&right.evidence.precedence())
                .then(right.token_range.len().cmp(&left.token_range.len()))
                .then(left.pattern_id.cmp(&right.pattern_id))
        });
        let mut filtered = AliasHitList::new();
        for hit in hits.iter() {
            if filtered.iter().any(|accepted| {
                accepted.token_range.start_token <= hit.token_range.start_token
                    && accepted.token_range.end_token >= hit.token_range.end_token
            }) {
                continue;
            }
            filtered.push(hit.clone());
            if filtered.len() == MAX_ALIAS_BRANCH_FANOUT {
                break;
            }
        }
        *hits = filtered;
    }

    AliasOracle {
        patterns,
        hits_at,
        parse_hints: Vec::new(),
    }
}

fn join_tokens_with_map(tokens: &[Token]) -> (String, TokenByteMap) {
    let mut haystack = String::new();
    let mut token_byte_map = TokenByteMap::default();
    token_byte_map.start_to_token.reserve(tokens.len());
    token_byte_map.end_to_token.reserve(tokens.len());
    for (token_index, token) in tokens.iter().enumerate() {
        if !haystack.is_empty() {
            haystack.push(' ');
        }
        let start = haystack.len();
        haystack.push_str(token.normalized.as_str());
        let end = haystack.len();
        token_byte_map.start_to_token.push((start, token_index));
        token_byte_map.end_to_token.push((end, token_index));
    }
    (haystack, token_byte_map)
}

fn byte_range_to_token_range(
    start: usize,
    end: usize,
    token_byte_map: &TokenByteMap,
) -> Option<TokenRange> {
    let token_start = token_byte_map
        .start_to_token
        .binary_search_by_key(&start, |(offset, _)| *offset)
        .ok()
        .and_then(|index| token_byte_map.start_to_token.get(index))
        .map(|(_, token_index)| *token_index)?;
    let token_end = token_byte_map
        .end_to_token
        .binary_search_by_key(&end, |(offset, _)| *offset)
        .ok()
        .and_then(|index| token_byte_map.end_to_token.get(index))
        .map(|(_, token_index)| *token_index + 1)?;
    Some(TokenRange::new(token_start, token_end))
}

fn normalized_phrase(raw: &str) -> Option<Vec<String>> {
    let tokens = collapse_aka_tokens(
        raw.split(|ch: char| {
            matches!(
                ch,
                '.' | '_' | ' ' | '-' | '/' | ':' | '[' | ']' | '(' | ')' | '{' | '}'
            )
        })
        .map(normalize_token)
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>(),
    );
    (!tokens.is_empty()).then_some(tokens)
}

fn collapse_aka_tokens(tokens: Vec<String>) -> Vec<String> {
    let mut collapsed = Vec::with_capacity(tokens.len());
    let mut index = 0usize;
    while index < tokens.len() {
        if tokens.get(index).is_some_and(|token| token == "A")
            && tokens.get(index + 1).is_some_and(|token| token == "K")
            && tokens.get(index + 2).is_some_and(|token| token == "A")
        {
            collapsed.push("AKA".to_string());
            index += 3;
            continue;
        }
        if let Some(token) = tokens.get(index) {
            collapsed.push(token.clone());
        }
        index += 1;
    }
    collapsed
}

fn render_token_indices(tokens: &[Token], indices: &[usize]) -> String {
    indices
        .iter()
        .filter_map(|index| tokens.get(*index))
        .map(|token| token.raw.clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_token_range_preserving_separators(tokens: &[Token], range: TokenRange) -> String {
    let mut rendered = String::new();
    for index in range.start_token..range.end_token {
        let Some(token) = tokens.get(index) else {
            continue;
        };
        if index > range.start_token {
            rendered.push_str(separator_text(token.separator_before));
        }
        rendered.push_str(token.raw.as_str());
    }
    rendered
}

fn separator_text(separator: SeparatorKind) -> &'static str {
    match separator {
        SeparatorKind::Dot => ".",
        SeparatorKind::Underscore => "_",
        SeparatorKind::Hyphen => "-",
        SeparatorKind::Slash => "/",
        SeparatorKind::Space => " ",
        _ => "",
    }
}

fn render_identity_raw(identity: &ReleaseIdentity, tokens: &[Token]) -> String {
    match identity {
        ReleaseIdentity::StandardEpisodeIdentity {
            season,
            episode_numbers,
        } => format!(
            "S{:02}E{}",
            season.unwrap_or_default(),
            episode_numbers
                .iter()
                .map(|value| format!("{value:02}"))
                .collect::<Vec<_>>()
                .join("E")
        ),
        ReleaseIdentity::DailyIdentity { air_date, part } => match part {
            Some(part) => format!("{air_date} Part {part}"),
            None => air_date.to_string(),
        },
        ReleaseIdentity::AbsoluteIdentity {
            absolute_episode_numbers,
            version,
            ..
        } => {
            let numbers = absolute_episode_numbers
                .iter()
                .map(|value| format!("{value:02}"))
                .collect::<Vec<_>>()
                .join("-");
            match version {
                Some(version) => format!("{numbers}v{version}"),
                None => numbers,
            }
        }
        ReleaseIdentity::SeasonPackIdentity { seasons, .. } => {
            match (seasons.first(), seasons.last()) {
                (Some(first), Some(last)) if first != last => {
                    format!("S{first:02}-S{last:02}")
                }
                (Some(first), _) => format!("S{first:02}"),
                _ => String::new(),
            }
        }
        ReleaseIdentity::RangePackIdentity {
            season,
            range_start,
            range_end,
        } => season.map_or_else(
            || format!("{range_start}-{range_end}"),
            |season| format!("S{season:02}E{range_start:02}-E{range_end:02}"),
        ),
        ReleaseIdentity::SpecialIdentity { special_kind, .. } => match special_kind {
            ParsedSpecialKind::Special => "SPECIAL".to_string(),
            ParsedSpecialKind::Ova => "OVA".to_string(),
            ParsedSpecialKind::Oad => "OAD".to_string(),
            ParsedSpecialKind::Ncop => "NCOP".to_string(),
            ParsedSpecialKind::Nced => "NCED".to_string(),
            ParsedSpecialKind::Extra => "EXTRA".to_string(),
        },
        ReleaseIdentity::MovieIdentity | ReleaseIdentity::Unknown => {
            render_token_indices(tokens, &[])
        }
    }
}

fn reason(code: &str, delta: i32, detail: Option<String>) -> ParseReason {
    ParseReason {
        code: code.to_string(),
        delta,
        detail,
    }
}

fn is_title_like_token(token: &Token) -> bool {
    token.raw.chars().any(|ch| ch.is_alphabetic()) && !token.normalized.is_empty()
}

fn is_strong_anchor(role: TokenRole) -> bool {
    matches!(
        role,
        TokenRole::Quality
            | TokenRole::Source
            | TokenRole::VideoCodec
            | TokenRole::AudioCodec
            | TokenRole::ExternalId
            | TokenRole::ChecksumOrHash
    )
}

/// Whether fused episode labels (`EP01`) may be rewritten for this target.
///
/// Series and anime targets ask for episode identity, so a fused label is read as
/// one. Movie targets use `EP4`/`EP04` as installment shorthand, and an unknown
/// target has not told us which of the two it is, so both leave the token alone.
fn fused_episode_labels_enabled(facet: ContextFacetHint) -> bool {
    matches!(facet, ContextFacetHint::Series | ContextFacetHint::Anime)
}

/// The index of a standalone `[4K]` tag: a square-bracket group holding only
/// `4K`, in any case, anywhere in the name and for any target. That tag is the
/// release's resolution, 2160p, unless the name already names a resolution, in
/// which case that resolution stands and the tag is left as written. A bare
/// `4K` outside such a tag is never read on its own.
fn bracketed_4k_resolution_tag(tokens: &[Token]) -> Option<usize> {
    let index = tokens.iter().position(|tag| {
        tag.normalized == "4K"
            && tag.bracket_depth == 1
            && tag.separator_before == SeparatorKind::OpenBracket
            && tag.group_id.is_some_and(|group_id| {
                tokens
                    .iter()
                    .filter(|token| token.group_id == Some(group_id))
                    .count()
                    == 1
            })
    })?;
    let names_resolution = tokens.iter().any(|token| {
        let normalized = token.normalized.as_str();
        let compound = detect_compound_metadata(normalized);
        parse_resolution_quality_token(normalized).is_some()
            || dimension_resolution_quality(normalized).is_some()
            // A resolution number fused into a token names a resolution only
            // beside a source or codec in that token (`WEB1080`), as in
            // technical recovery; a checksum or episode number never does.
            || (compound.quality.is_some()
                && (compound.source.is_some() || compound.video_codec.is_some()))
            || normalized
                .strip_prefix("BD")
                .and_then(parse_resolution_quality_token)
                .is_some()
            || trailing_quality_suffix(normalized).is_some()
    });
    (!names_resolution).then_some(index)
}

/// Rewrite a fused episode label into the canonical `E`-prefixed shape.
///
/// `EP01` -> `E01`, `EPISODE07` -> `E07`, `S01EP04` -> `S01E04`, `EPS01-04` ->
/// `E01-04`. At least two leading ASCII digits are required after the label, so
/// the single-digit installment shorthand (`EP4`) is deliberately not a label.
/// Already-canonical tokens (`E01`, `S01E01`) return `None` — no self-rewrite.
fn defused_episode_label(token: &str) -> Option<String> {
    let (prefix, rest) = if let Some(rest) = token.strip_prefix('S') {
        let split = rest.find(|ch: char| !ch.is_ascii_digit())?;
        if split == 0 {
            return None;
        }
        (&token[..1 + split], &rest[split..])
    } else {
        ("", token)
    };
    for label in ["EPISODES", "EPISODE", "EPS", "EP"] {
        if let Some(tail) = rest.strip_prefix(label)
            && tail.chars().take(2).filter(char::is_ascii_digit).count() == 2
        {
            return Some(format!("{prefix}E{tail}"));
        }
    }
    None
}

/// The one splitter for a `vN` revision suffix: an episode token ("S01E02V2",
/// "02V2"), or a standalone marker ("V2", empty episode part). The revision
/// must be all digits and at least 1; "V0" is malformed everywhere.
fn split_episode_revision(token: &str) -> Option<(&str, u32)> {
    let (episode, version) = token.rsplit_once('V')?;
    if version.is_empty() || !version.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let version = version.parse::<u32>().ok().filter(|version| *version > 0)?;
    Some((episode, version))
}

fn parse_standard_episode_token(token: &str) -> Option<(Option<u32>, Vec<u32>)> {
    let revision = split_episode_revision(token);
    let token = revision.map_or(token, |(episode, _)| episode);
    // `1920x1080` is display geometry, with or without a revision suffix.
    if is_resolution_dimension(token) {
        return None;
    }
    if token.starts_with('S') && token.contains('E') {
        let e_index = token.find('E')?;
        let season = token.get(1..e_index)?.parse::<u32>().ok();
        let suffix = token.get(e_index + 1..)?;
        let episode_numbers = parse_standard_episode_suffix(suffix)
            .or_else(|| parse_fused_standard_episode_suffix(suffix))?;
        return (!episode_numbers.is_empty()).then_some((season, episode_numbers));
    }
    if let Some(suffix) = token.strip_prefix('E') {
        let episode_numbers = parse_standard_episode_suffix(suffix)
            .or_else(|| parse_fused_standard_episode_suffix(suffix))?;
        return (!episode_numbers.is_empty()).then_some((Some(1), episode_numbers));
    }
    if let Some((season, suffix)) = token.split_once('X') {
        if season.is_empty() || suffix.is_empty() {
            return None;
        }
        let season = season.parse::<u32>().ok()?;
        // `2x04x05`: each further `x` adds the next episode.
        if suffix.contains('X') {
            let episode_numbers = suffix
                .split('X')
                .map(|part| {
                    (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
                        .then(|| part.parse::<u32>().ok())
                        .flatten()
                })
                .collect::<Option<Vec<_>>>()?;
            return episode_numbers
                .is_sorted_by(|left, right| left < right)
                .then_some((Some(season), episode_numbers));
        }
        let episode_numbers = parse_standard_episode_suffix(suffix)
            .or_else(|| parse_fused_standard_episode_suffix(suffix))?;
        return (!episode_numbers.is_empty()).then_some((Some(season), episode_numbers));
    }
    None
}

fn has_explicit_single_standard_episode_marker(tokens: &[Token]) -> bool {
    tokens.iter().enumerate().any(|(index, token)| {
        matches!(
            parse_standard_episode_token(&token.normalized),
            Some((Some(_), episode_numbers))
                if !is_resolution_dimension(&token.normalized)
                    && episode_numbers.len() == 1
                    && !is_standard_episode_range_endpoint_at(tokens, index)
        )
    })
}

fn is_resolution_dimension(token: &str) -> bool {
    let Some((width, height)) = token.split_once('X') else {
        return false;
    };
    let (Ok(width), Ok(height)) = (width.parse::<u32>(), height.parse::<u32>()) else {
        return false;
    };
    width >= 640 && height >= 360
}

fn is_standard_episode_range_endpoint_at(tokens: &[Token], index: usize) -> bool {
    let Some((_, episode_numbers, _)) =
        parse_hyphenated_standard_episode_range_at(tokens, index, false)
    else {
        return false;
    };
    episode_numbers.len() > 1
}

fn parse_season_keyword_episode_at(
    tokens: &[Token],
    index: usize,
) -> Option<(Option<u32>, Vec<u32>, Vec<usize>)> {
    let token = tokens.get(index)?.normalized.as_str();
    let (season, episode_index, mut consumed) = if token == "SEASON" {
        if season_range_after(tokens, index + 1, true).is_some() {
            return None;
        }
        // `3rd Season 01-12`: the ordinal numbers the season, so the number
        // after the phrase is an episode, not the season.
        if index
            .checked_sub(1)
            .and_then(|previous| lattice::ordinal_before_season(tokens, previous))
            .is_some()
        {
            return None;
        }
        (
            tokens.get(index + 1)?.normalized.parse::<u32>().ok()?,
            index + 2,
            vec![index, index + 1],
        )
    } else {
        let season = parse_ordinal_season_token(token)?;
        if tokens.get(index + 1)?.normalized != "SEASON" {
            return None;
        }
        // `3rd Season S3E05` restates the ordinal's season, so the phrase is
        // season information exactly as it is before `- 05`. A marker naming
        // another season leaves the phrase to the title.
        if let Some((Some(marker_season), episodes, last)) =
            parse_hyphenated_standard_episode_range_at(tokens, index + 2, false)
            && marker_season == season
        {
            let mut consumed = vec![index, index + 1];
            consumed.extend(index + 2..=last);
            return Some((Some(season), episodes, consumed));
        }
        // `2nd Season Part 2 - 01`: the part (cour) of the season sits between
        // the season phrase and the dash episode, which still counts within
        // the season.
        if lattice::part_number_then_episode(tokens, index + 3) {
            (
                season,
                index + 4,
                vec![index, index + 1, index + 2, index + 3],
            )
        } else {
            (season, index + 2, vec![index, index + 1])
        }
    };
    if let Some((episodes, last)) = episode_marker_at(tokens, episode_index) {
        consumed.extend(episode_index..=last);
        return Some((Some(season), episodes, consumed));
    }
    let episode_token = tokens.get(episode_index)?;
    let episode = if episode_token.separator_before == SeparatorKind::Hyphen {
        let normalized = episode_token.normalized.as_str();
        parse_numeric_token(
            split_episode_revision(normalized).map_or(normalized, |(episode, _)| episode),
        )?
    } else {
        dot_split_episode_after_season(tokens, episode_index)?
    };
    consumed.push(episode_index);
    if let Some(range_end) = split_episode_range_end(tokens, episode_index + 1, episode) {
        consumed.push(episode_index + 1);
        return Some((Some(season), (episode..=range_end).collect(), consumed));
    }
    Some((Some(season), vec![episode], consumed))
}

pub(crate) fn parse_ordinal_season_token(token: &str) -> Option<u32> {
    let digits_end = token.find(|character: char| !character.is_ascii_digit())?;
    let season = token.get(..digits_end)?.parse::<u32>().ok()?;
    let suffix = token.get(digits_end..)?;
    let expected_suffix = match season % 100 {
        11..=13 => "TH",
        _ => match season % 10 {
            1 => "ST",
            2 => "ND",
            3 => "RD",
            _ => "TH",
        },
    };
    (suffix == expected_suffix && valid_explicit_season(season)).then_some(season)
}

fn parse_standard_episode_suffix(suffix: &str) -> Option<Vec<u32>> {
    if let Some((start, end)) = suffix.split_once('-') {
        let range_start = parse_episode_component(start)?;
        let range_end = parse_episode_component(end)?;
        if range_end < range_start {
            return None;
        }
        return Some((range_start..=range_end).collect());
    }

    let mut episode_numbers = Vec::new();
    for part in suffix.split('E') {
        let parsed = parse_episode_component(part)?;
        episode_numbers.push(parsed);
    }
    (!episode_numbers.is_empty()).then_some(episode_numbers)
}

fn parse_episode_component(component: &str) -> Option<u32> {
    component.trim_prefix('E').parse::<u32>().ok()
}

fn parse_fused_standard_episode_suffix(suffix: &str) -> Option<Vec<u32>> {
    let stripped = strip_trailing_quality_suffix(suffix)?;
    parse_standard_episode_suffix(stripped)
}

pub(crate) fn strip_trailing_quality_suffix(value: &str) -> Option<&str> {
    trailing_quality_suffix_start(value).and_then(|split_at| value.get(..split_at))
}

pub(crate) fn trailing_quality_suffix(value: &str) -> Option<String> {
    let split_at = trailing_quality_suffix_start(value)?;
    parse_resolution_quality_token(value.get(split_at..)?)
}

fn trailing_quality_suffix_start(value: &str) -> Option<usize> {
    for suffix_len in [5usize, 4usize] {
        if value.len() <= suffix_len {
            continue;
        }
        let split_at = value.len() - suffix_len;
        let suffix = value.get(split_at..)?;
        if parse_resolution_quality_token(suffix).is_some() {
            return Some(split_at);
        }
    }
    None
}

fn parse_split_standard_episode_at(
    tokens: &[Token],
    index: usize,
) -> Option<(Option<u32>, Vec<u32>, Vec<usize>)> {
    let season = parse_season_token(tokens.get(index)?.normalized.as_str())?;
    if season_range_after(tokens, index, false).is_some() {
        return None;
    }
    if let Some((episodes, last)) = episode_marker_at(tokens, index + 1) {
        return Some((Some(season), episodes, (index..=last).collect()));
    }
    let episode_token = tokens.get(index + 1)?;
    let episode = if episode_token.separator_before == SeparatorKind::Hyphen {
        let token = episode_token.normalized.as_str();
        parse_numeric_token(token).or_else(|| {
            // Anime revisions such as `17v2` still identify one episode.
            let (number, version) = token.split_once('V')?;
            parse_numeric_token(version)?;
            parse_numeric_token(number)
        })?
    } else {
        dot_split_episode_after_season(tokens, index + 1)?
    };
    if let Some(range_end) = split_episode_range_end(tokens, index + 2, episode) {
        return Some((
            Some(season),
            (episode..=range_end).collect(),
            vec![index, index + 1, index + 2],
        ));
    }
    Some((Some(season), vec![episode], vec![index, index + 1]))
}

/// A separate episode marker after a season (`S01.E05`, `S01 Ep06`,
/// `S01.E.01`, `Season 1 - Episode 01`). Returns the episode and the last
/// token it consumes.
fn episode_marker_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    let token = tokens.get(index)?.normalized.as_str();
    let digits = ["EPISODE", "EP", "E"]
        .iter()
        .find_map(|marker| token.strip_prefix(marker))?;
    let (episodes, last) = if digits.is_empty() {
        let next = index + 1;
        (
            vec![parse_numeric_token(&tokens.get(next)?.normalized)?],
            next,
        )
    } else {
        (parse_standard_episode_suffix(digits)?, index)
    };
    // A hyphenated continuation (`E01-E26`, `Ep 01-13`) is a batch, which the
    // range rules own.
    let continues_as_range = tokens.get(last + 1).is_some_and(|next| {
        next.separator_before == SeparatorKind::Hyphen
            && ["EP", "E"]
                .iter()
                .find_map(|marker| next.normalized.strip_prefix(marker))
                .is_some_and(|digits| parse_numeric_token(digits).is_some())
    }) || split_episode_range_end(tokens, last + 1, *episodes.last()?)
        .is_some();
    (!continues_as_range).then_some((episodes, last))
}

/// A spaced episode label with no season before it (`EP 04`, `Ep. 04`,
/// `ep_04`), returning the episode number and the last token it consumes.
///
/// Series targets read it as season 1, like the fused `EP04`; anime targets
/// read it as an absolute number, like `Episode 04` and `Ep 01-12` already
/// are. Like the fused rewrite, the number needs at least two digits. A season
/// earlier in the name makes the label that season's episode, which the split
/// marker rules own; a hyphenated continuation is a batch, which the range
/// rules own; and a comma-joined list (`EP 04,05`) is not one number.
fn spaced_episode_label_at(tokens: &[Token], index: usize) -> Option<(Vec<u32>, usize)> {
    if tokens.get(index)?.normalized != "EP" {
        return None;
    }
    let number = tokens.get(index + 1)?;
    if number.raw.len() < 2
        || !number.raw.bytes().all(|byte| byte.is_ascii_digit())
        || !matches!(
            number.separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
        || preceding_season_hint(tokens, index).is_some()
    {
        return None;
    }
    episode_marker_at(tokens, index)
}

/// Hyphen continuation after a split episode (`S3.01-02`, `Season 1 - 001-020`):
/// a 1-3 digit numeric strictly above the range start extends it to a
/// multi-episode span.
fn split_episode_range_end(tokens: &[Token], index: usize, range_start: u32) -> Option<u32> {
    let token = tokens.get(index)?;
    if token.separator_before != SeparatorKind::Hyphen {
        return None;
    }
    let digits = token.normalized.as_str();
    if digits.is_empty() || digits.len() > 3 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits
        .parse::<u32>()
        .ok()
        .filter(|range_end| *range_end > range_start)
}

/// Accept `S<N>.<EE>` (including `S<N>.-.<EE>`, whose separator chain merges
/// to `Dot`) only for zero-padded episode tokens: two digits, or three digits
/// with a leading zero. That shape excludes bare resolutions (`S02.720`),
/// years (`S02.2024`), and dotted numeric chains, so true season packs like
/// `S02.1080p` keep parsing as packs.
fn dot_split_episode_after_season(tokens: &[Token], episode_index: usize) -> Option<u32> {
    let episode_token = tokens.get(episode_index)?;
    // `Title S2 17 [720p]`: a spaced, padded number right after the season
    // marker, inside the same brackets and not opening a range, is the
    // season's episode.
    let spaced = episode_token.separator_before == SeparatorKind::Space
        && episode_index.checked_sub(1).is_some_and(|marker| {
            tokens[marker].bracket_depth == episode_token.bracket_depth
                && parse_season_token(tokens[marker].normalized.as_str()).is_some()
        })
        && !tokens.get(episode_index + 1).is_some_and(|next| {
            matches!(
                next.separator_before,
                SeparatorKind::Hyphen | SeparatorKind::Space
            ) && (parse_numeric_token(next.normalized.as_str()).is_some()
                || matches!(next.normalized.as_str(), "TO" | "A" | "AND" | "&" | "~"))
        });
    if episode_token.separator_before != SeparatorKind::Dot && !spaced {
        return None;
    }
    let digits = episode_token.normalized.as_str();
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let zero_padded = digits.len() == 2 || (digits.len() == 3 && digits.starts_with('0'));
    if !zero_padded {
        return None;
    }
    if tokens.get(episode_index + 1).is_some_and(|next| {
        next.separator_before == SeparatorKind::Dot
            && !next.normalized.is_empty()
            && next.normalized.bytes().all(|byte| byte.is_ascii_digit())
    }) {
        return None;
    }
    // Split color-depth markers ("S02.10.bit.x265") are metadata, not episodes.
    if tokens
        .get(episode_index + 1)
        .is_some_and(|next| matches!(next.normalized.as_str(), "BIT" | "BITS"))
    {
        return None;
    }
    digits.parse::<u32>().ok().filter(|episode| *episode > 0)
}

fn parse_parenthetical_standard_after_absolute_at(
    tokens: &[Token],
    index: usize,
) -> Option<(Option<u32>, Vec<u32>, Vec<usize>)> {
    let absolute_token = tokens.get(index)?;
    parse_numeric_token(absolute_token.normalized.as_str())?;

    for candidate_index in (index + 1)..(index + 4).min(tokens.len()) {
        let candidate = tokens.get(candidate_index)?;
        if candidate.bracket_depth == 0 && candidate.separator_before != SeparatorKind::OpenParen {
            continue;
        }
        if let Some((season, episode_numbers)) =
            parse_standard_episode_token(candidate.normalized.as_str())
        {
            return Some((season, episode_numbers, vec![index, candidate_index]));
        }
    }

    None
}

/// `spaced_bare_end` lets the first endpoint be a spaced bare number. Only a
/// caller whose scope rules out a numeric episode title may pass it.
fn parse_hyphenated_standard_episode_range_at(
    tokens: &[Token],
    index: usize,
    spaced_bare_end: bool,
) -> Option<(Option<u32>, Vec<u32>, usize)> {
    let (season, episode_numbers) =
        parse_standard_episode_token(tokens.get(index)?.normalized.as_str())?;
    if episode_numbers.len() != 1 {
        return Some((season, episode_numbers, index));
    }
    let range_start = *episode_numbers.first()?;
    let mut range_end = range_start;
    let mut last_token = index;
    // `2x01-x02`: the end repeats the start's `x` before its episode.
    let x_form = {
        let start = tokens[index].normalized.as_str();
        !start.starts_with('S') && start.contains('X')
    };
    let space_delimited = punctuation_stripped_name(tokens);
    while let Some(next) = tokens.get(last_token + 1) {
        // `S02E09 E10` in a name written with spaces for its separators: the
        // indexer took out the hyphen of `S02E09-E10`. Only an explicit `E`
        // endpoint reads this way; a spaced bare number stays title.
        let stripped_hyphen = space_delimited
            && next.separator_before == SeparatorKind::Space
            && next.normalized.strip_prefix('E').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
            });
        if next.separator_before != SeparatorKind::Hyphen && !stripped_hyphen {
            break;
        }
        let endpoint = split_episode_revision(&next.normalized)
            .map_or(next.normalized.as_str(), |(episode, _)| episode);
        let endpoint = if x_form {
            endpoint
                .strip_prefix('X')
                .filter(|digits| {
                    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
                })
                .unwrap_or(endpoint)
        } else {
            endpoint
        };
        let bare_number = endpoint.bytes().all(|byte| byte.is_ascii_digit());
        // A spaced bare number is an episode title or an anime absolute slot.
        // Unambiguous ranges use a fused hyphen or an explicit E/SxxE endpoint.
        if bare_number
            && next.separator_before_has_space
            && !(spaced_bare_end && last_token == index)
        {
            break;
        }
        let endpoint = parse_episode_component(endpoint)
            .filter(|end| {
                !(range_start < 1000
                    && bare_number
                    && endpoint.len() == 4
                    && (1900..=2099).contains(end))
            })
            .or_else(|| {
                let (end_season, end_episodes) =
                    parse_standard_episode_token(next.normalized.as_str())?;
                let end = *end_episodes.first()?;
                (end_season == season && end_episodes.len() == 1).then_some(end)
            });
        let Some(end) = endpoint else {
            break;
        };
        if end < range_end || end - range_start > 999 {
            break;
        }
        range_end = end;
        last_token += 1;
    }
    Some((season, (range_start..=range_end).collect(), last_token))
}

/// A name whose words are mostly separated by spaces, not dots or
/// underscores: the shape an indexer leaves after taking a release name's
/// punctuation out. The few dots inside tags (`DD5.1`, `H.264`) do not count
/// against it.
fn punctuation_stripped_name(tokens: &[Token]) -> bool {
    let (mut spaces, mut marks) = (0usize, 0usize);
    for token in tokens.iter().skip(1) {
        match token.separator_before {
            SeparatorKind::Space => spaces += 1,
            SeparatorKind::Dot | SeparatorKind::Underscore => marks += 1,
            _ => {}
        }
    }
    spaces >= 2 && spaces > 2 * marks
}

pub(crate) fn parse_season_token(token: &str) -> Option<u32> {
    // "SEASON" must be tried before 'S': every SEASON-prefixed token also
    // starts with 'S', so the reverse order leaves fused `Season1` unparsed.
    if let Some(value) = token.strip_prefix("SEASON") {
        return value
            .parse::<u32>()
            .ok()
            .filter(|season| (1..=100).contains(season));
    }
    let value = token.strip_prefix('S')?;
    // A release revision written on the season (`S01v2`) still names season 1.
    let value = match value.split_once('V') {
        Some((season, revision))
            if !season.is_empty()
                && (1..=2).contains(&revision.len())
                && revision.bytes().all(|b| b.is_ascii_digit()) =>
        {
            season
        }
        _ => value,
    };
    value.parse::<u32>().ok()
}

struct SeasonPackParse {
    seasons: Vec<u32>,
    consumed: Vec<usize>,
    is_partial: bool,
    season_part: Option<u32>,
    is_series_pack: bool,
}

fn series_pack(seasons: Vec<u32>, consumed: Vec<usize>) -> Option<SeasonPackParse> {
    let mut seasons = seasons;
    seasons.sort_unstable();
    seasons.dedup();
    (seasons.len() > 1).then_some(SeasonPackParse {
        seasons,
        consumed,
        is_partial: false,
        season_part: None,
        is_series_pack: true,
    })
}

/// Parse the compact no-whitespace season forms that the lexer keeps inside one
/// token, such as `S01+S02+OVAs`.
const MAX_EXPLICIT_SEASON: u32 = 100;

fn valid_explicit_season(season: u32) -> bool {
    season <= MAX_EXPLICIT_SEASON
}

/// `S01-05`, `Season 01-07`, `Season 01 - Season 07`: a season range. A bare
/// end must be fused by a hyphen to a zero-padded start, so `S4-07` and
/// `S01 - 05` keep reading as episodes. `season_index` is the season digits'
/// token: the `S01` token itself, or the number after `SEASON`. A keyword that
/// already has its season before it (`4th Season 01-19`, `Final Season 01-12`)
/// is followed by episodes, not seasons.
fn season_range_after(tokens: &[Token], season_index: usize, keyword: bool) -> Option<Vec<u32>> {
    if keyword
        && season_index
            .checked_sub(2)
            .and_then(|before| tokens.get(before))
            .is_some_and(|before| {
                let before = before.normalized.as_str();
                before == "FINAL"
                    || parse_numeric_token(before).is_some()
                    || parse_ordinal_season_token(before).is_some()
                    || (lattice::ordinal_season_word(before).is_some())
            })
    {
        return None;
    }
    let start_token = tokens.get(season_index)?.normalized.as_str();
    let start_digits = if keyword {
        start_token
    } else {
        start_token.strip_prefix('S')?
    };
    let start = parse_numeric_token(start_digits)?;
    let next = tokens.get(season_index + 1)?;
    if next.separator_before != SeparatorKind::Hyphen {
        return None;
    }
    if keyword && next.normalized == "SEASON" {
        let end = parse_numeric_token(&tokens.get(season_index + 2)?.normalized)?;
        return (end > start)
            .then(|| bounded_season_range(start, end))
            .flatten();
    }
    let end = parse_numeric_token(&next.normalized)?;
    let fused_padded = !next.separator_before_has_space
        && start_digits.len() == 2
        && start_digits.starts_with('0')
        && next.normalized.len() == 2;
    (fused_padded && end > start)
        .then(|| bounded_season_range(start, end))
        .flatten()
}

fn bounded_season_range(start: u32, end: u32) -> Option<Vec<u32>> {
    (start <= end && valid_explicit_season(start) && valid_explicit_season(end))
        .then(|| (start..=end).collect())
}

fn season_compound_exceeds_bound(token: &str) -> bool {
    token.split('+').any(|component| {
        lexical_season_exceeds_bound(component)
            || component.split_once('-').is_some_and(|(start, end)| {
                [start, end].into_iter().any(lexical_season_exceeds_bound)
            })
    })
}

fn lexical_season_exceeds_bound(token: &str) -> bool {
    let Some(value) = token
        .strip_prefix("SEASON")
        .or_else(|| token.strip_prefix('S'))
    else {
        return false;
    };
    !value.is_empty()
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value
            .parse::<u32>()
            .map_or(true, |season| !valid_explicit_season(season))
}

fn oversized_season_range_scope_at(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    if season_compound_exceeds_bound(token.normalized.as_str()) {
        return true;
    }
    parse_season_token(token.normalized.as_str()).is_some_and(valid_explicit_season)
        && tokens.get(index + 1).is_some_and(|next| {
            next.separator_before == SeparatorKind::Hyphen
                && season_compound_exceeds_bound(next.normalized.as_str())
        })
}

fn parse_compact_series_seasons(token: &str) -> Option<Vec<u32>> {
    let mut seasons = Vec::new();

    for component in token.split('+') {
        let component_seasons = if let Some(season) = parse_season_token(component) {
            valid_explicit_season(season).then_some(vec![season])?
        } else if let Some((start, end)) = component.split_once('-') {
            match (parse_season_token(start), parse_season_token(end)) {
                (Some(start), Some(end)) if end > start => bounded_season_range(start, end)?,
                (Some(_), Some(_)) | (Some(_), None) | (None, Some(_)) => return None,
                (None, None) => break,
            }
        } else {
            break;
        };
        seasons.extend(component_seasons);
    }

    series_pack(seasons, vec![0]).map(|pack| pack.seasons)
}

fn scoped_season_pack(seasons: Vec<u32>, consumed: Vec<usize>) -> Option<SeasonPackParse> {
    let mut seasons = seasons;
    seasons.sort_unstable();
    seasons.dedup();
    (!seasons.is_empty()).then_some(SeasonPackParse {
        is_series_pack: seasons.len() > 1,
        seasons,
        consumed,
        is_partial: false,
        season_part: None,
    })
}

/// Parse `Seasons 1-2` and fused `Seasons1-2` forms without treating an
/// unlabeled number of seasons as a coverage claim.
fn parse_numbered_season_scope_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    let token = tokens.get(index)?.normalized.as_str();
    if token == "SEASONS"
        && let Some(suffix) = tokens.get(index + 1).map(|token| token.normalized.as_str())
        && suffix.contains('+')
    {
        let seasons = suffix
            .split('+')
            .map(parse_numeric_token)
            .collect::<Option<Vec<_>>>()?;
        if seasons.len() > 1
            && seasons
                .iter()
                .all(|season| (1..=MAX_EXPLICIT_SEASON).contains(season))
        {
            return scoped_season_pack(seasons, vec![index, index + 1]);
        }
        return None;
    }
    if let Some(suffix) = token.strip_prefix("SEASONS")
        && suffix.contains('+')
    {
        let seasons = suffix
            .split('+')
            .map(parse_numeric_token)
            .collect::<Option<Vec<_>>>()?;
        if seasons.len() > 1
            && seasons
                .iter()
                .all(|season| (1..=MAX_EXPLICIT_SEASON).contains(season))
        {
            return scoped_season_pack(seasons, vec![index]);
        }
        return None;
    }
    let (first, mut consumed) = if token == "SEASONS" {
        (
            parse_numeric_token(tokens.get(index + 1)?.normalized.as_str())?,
            vec![index, index + 1],
        )
    } else {
        (
            token.strip_prefix("SEASONS")?.parse::<u32>().ok()?,
            vec![index],
        )
    };
    if !(1..=MAX_EXPLICIT_SEASON).contains(&first) {
        return None;
    }
    let next_index = *consumed.last()? + 1;
    let Some(next) = tokens.get(next_index) else {
        return scoped_season_pack(vec![first], consumed);
    };
    // `Seasons 1 to 7`: a range word between the two numbers, as the season
    // range readers take it (`1 a 12`, `1 bis 4`).
    if matches!(
        next.normalized.as_str(),
        "TO" | "A" | "AL" | "AU" | "BIS" | "THRU"
    ) && let Some(second) = tokens
        .get(next_index + 1)
        .and_then(|token| parse_numeric_token(token.normalized.as_str()))
        && second > first
        && second <= MAX_EXPLICIT_SEASON
    {
        consumed.extend([next_index, next_index + 1]);
        return bounded_season_range(first, second)
            .and_then(|seasons| scoped_season_pack(seasons, consumed));
    }
    let Some(second) = parse_numeric_token(next.normalized.as_str()) else {
        return scoped_season_pack(vec![first], consumed);
    };
    if !(1..=MAX_EXPLICIT_SEASON).contains(&second) {
        return scoped_season_pack(vec![first], consumed);
    }
    consumed.push(next_index);
    match next.separator_before {
        SeparatorKind::Hyphen if second > first => bounded_season_range(first, second)
            .and_then(|seasons| scoped_season_pack(seasons, consumed)),
        SeparatorKind::Other if second != first => {
            scoped_season_pack(vec![first, second], consumed)
        }
        _ => scoped_season_pack(vec![first], consumed),
    }
}

/// Read the token immediately following a high-signal whole-series qualifier.
/// Keeping this adjacent prevents a title word or a distant season reference
/// from becoming an invented coverage restriction.
fn explicit_season_scope_after(tokens: &[Token], start: usize) -> Option<SeasonPackParse> {
    let candidate = start;
    if let Some(scope) = parse_numbered_season_scope_at(tokens, candidate) {
        return Some(scope);
    }
    let token = tokens.get(candidate)?.normalized.as_str();
    if let Some(seasons) = parse_compact_series_seasons(token) {
        return scoped_season_pack(seasons, vec![candidate]);
    }
    if token == "SEASON" {
        let season = parse_numeric_token(tokens.get(candidate + 1)?.normalized.as_str())?;
        return valid_explicit_season(season)
            .then(|| scoped_season_pack(vec![season], vec![candidate, candidate + 1]))
            .flatten();
    }
    if let Some(first) = parse_season_token(token).filter(|season| valid_explicit_season(*season)) {
        let mut seasons = vec![first];
        let mut consumed = vec![candidate];
        let mut cursor = candidate + 1;
        while let Some(next) = tokens.get(cursor) {
            if season_compound_exceeds_bound(next.normalized.as_str()) {
                return None;
            }
            let Some(season) = parse_season_token_with_extras(next.normalized.as_str()) else {
                break;
            };
            if !valid_explicit_season(season) {
                return None;
            }
            let last = *seasons.last()?;
            match next.separator_before {
                SeparatorKind::Hyphen if season > last => {
                    let range = bounded_season_range(last, season)?;
                    seasons.extend(range.into_iter().skip(1));
                }
                SeparatorKind::Other if season != last => seasons.push(season),
                SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                    if season == last + 1 =>
                {
                    seasons.push(season)
                }
                _ => break,
            }
            consumed.push(cursor);
            cursor += 1;
        }
        return scoped_season_pack(seasons, consumed);
    }
    None
}

fn explicit_season_scope_before(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    let candidate = index.checked_sub(1)?;
    let token = tokens.get(candidate)?.normalized.as_str();
    if let Some(seasons) = parse_compact_series_seasons(token) {
        return scoped_season_pack(seasons, vec![candidate]);
    }
    parse_numbered_season_scope_at(tokens, candidate).or_else(|| {
        (tokens.get(candidate)?.normalized == "SEASON")
            .then(|| parse_numeric_token(tokens.get(candidate + 1)?.normalized.as_str()))
            .flatten()
            .filter(|season| valid_explicit_season(*season))
            .and_then(|season| scoped_season_pack(vec![season], vec![candidate, candidate + 1]))
    })
}

fn explicit_season_scope_introduced(tokens: &[Token], index: usize) -> bool {
    tokens.get(index).is_some_and(|token| {
        token.normalized.starts_with("SEASONS")
            || token.normalized == "SEASON"
            || parse_season_token(token.normalized.as_str()).is_some()
    })
}

fn parse_season_token_with_extras(token: &str) -> Option<u32> {
    parse_season_token(token.split('+').next()?)
}

/// A whole-series word: `Complete Animated Series`, `Complete Collection`,
/// `Complete Anthology`, `Complete (1997-2009)`, `Series Complete`,
/// `Series Batch`, `Full Series`, `Intégrale`, `全系列`, `All Season+Movie`.
/// Read only when the name writes no season and no episode range, and no
/// `Movie Only` restriction follows. A bare `Complete` is not enough.
fn whole_series_words_at(tokens: &[Token], index: usize) -> Option<Vec<usize>> {
    // `Title The Complete Series`: the article opens the phrase, so it is no
    // part of the title.
    if index > 0
        && tokens.get(index).is_some_and(|t| t.normalized == "THE")
        && tokens
            .get(index + 1)
            .is_some_and(|t| t.normalized == "COMPLETE")
    {
        let mut consumed = whole_series_words_at(tokens, index + 1)?;
        consumed.insert(0, index);
        return Some(consumed);
    }
    let word = |i: usize| tokens.get(i).map(|t| t.normalized.as_str());
    let head = |i: usize| word(i).and_then(|w| w.split('+').next());
    let token = word(index)?;
    let consumed: Vec<usize> = match token {
        "COMPLETE" => {
            let mut next = index + 1;
            while next < index + 3
                && matches!(word(next), Some("TV" | "ANIMATED" | "ANIME" | "CARTOON"))
            {
                next += 1;
            }
            if matches!(head(next), Some("SERIES" | "SERIE")) {
                (index..=next).collect()
            } else if matches!(head(index + 1), Some("COLLECTION" | "ANTHOLOGY")) {
                vec![index, index + 1]
            } else if let (Some(a), Some(b)) = (
                word(index + 1).and_then(parse_year),
                word(index + 2).and_then(parse_year),
            ) && a < b
                && tokens[index + 2].separator_before == SeparatorKind::Hyphen
            {
                vec![index, index + 1, index + 2]
            } else {
                return None;
            }
        }
        "SERIES" | "SERIE" if matches!(word(index + 1), Some("COMPLETE" | "BATCH")) => {
            vec![index, index + 1]
        }
        "FULL" if matches!(head(index + 1), Some("SERIES" | "SERIE")) => vec![index, index + 1],
        "INTEGRALE" | "INTÉGRALE" => vec![index],
        "ALL" if head(index + 1) == Some("SEASON") && word(index + 1)?.contains('+') => {
            vec![index, index + 1]
        }
        _ if token.contains("全系列") => vec![index],
        _ => return None,
    };
    let after = consumed[consumed.len() - 1] + 1;
    if extras_only_restriction_after(tokens, after) {
        return None;
    }
    let season_written = tokens.iter().any(|t| {
        let w = t.normalized.as_str();
        matches!(
            w,
            "SEASON"
                | "SEASONS"
                | "SAISON"
                | "SAISONS"
                | "STAFFEL"
                | "STAFFELN"
                | "TEMPORADA"
                | "TEMPORADAS"
                | "STAGIONE"
                | "СЕЗОН"
                | "СЕЗОНЫ"
        ) || w.contains('季')
            || parse_season_token(w.split('+').next().unwrap_or(w)).is_some()
            || parse_compact_series_seasons(w).is_some()
    });
    if season_written || (0..tokens.len()).any(|i| parse_range_pack_at(tokens, i).is_some()) {
        return None;
    }
    Some(consumed)
}

fn all_seasons_marker(token: &str) -> bool {
    token.split('+').next() == Some("SEASONS")
}

/// Recognize only the empirically observed high-signal series-pack markers.
/// Bare episode batches and a bare `COMPLETE` are deliberately not enough.
fn parse_series_pack_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    // An explicit `SxxEyy` names one episode, even when its episode title
    // happens to contain a whole-series marker. Keep batches and ranges out of
    // this guard: those still deliberately describe pack-shaped releases.
    if has_explicit_single_standard_episode_marker(tokens) {
        return None;
    }
    if invalid_all_seasons_restriction_at(tokens, index) {
        return None;
    }
    let token = tokens.get(index)?.normalized.as_str();

    if let Some(consumed) = whole_series_words_at(tokens, index) {
        return Some(SeasonPackParse {
            seasons: Vec::new(),
            consumed,
            is_partial: false,
            season_part: None,
            is_series_pack: true,
        });
    }

    // `Title.2014.Mini-series.480p`: a mini-series written as the release's
    // scope is the whole series.
    {
        let mini = match token {
            "MINISERIES" => Some(vec![index]),
            "MINI"
                if tokens
                    .get(index + 1)
                    .is_some_and(|next| next.normalized.split('+').next() == Some("SERIES")) =>
            {
                Some(vec![index, index + 1])
            }
            _ => None,
        };
        if let Some(mut consumed) = mini {
            let after = consumed[consumed.len() - 1] + 1;
            // `Complete.3.Part.Mini.Series`: a completeness word, with an
            // optional part count, writes the word as the release's scope, so
            // the phrase is the pack whatever follows it.
            let phrase_start = complete_part_count_before(tokens, index);
            // `Mini.Series 2019.S01`: a season written later in the name is
            // the release's scope.
            // `Title.Miniseries.2003`: a year after the word closes the
            // name, so the word is part of it.
            if extras_only_restriction_after(tokens, after)
                || (after..tokens.len())
                    .any(|later| explicit_season_scope_introduced(tokens, later))
                || (phrase_start.is_none()
                    && tokens[after..].iter().any(|later| {
                        later.bracket_depth == 0 && parse_year(later.normalized.as_str()).is_some()
                    }))
            {
                return None;
            }
            if let Some(start) = phrase_start {
                consumed = (start..after).collect();
            }
            return Some(SeasonPackParse {
                seasons: Vec::new(),
                consumed,
                is_partial: false,
                season_part: None,
                is_series_pack: true,
            });
        }
    }

    if token == "COMPLETE" {
        let marker = tokens.get(index + 1).map(|token| token.normalized.as_str());
        let complete_series =
            marker.is_some_and(|value| matches!(value.split('+').next(), Some("SERIES" | "SERIE")));
        let complete_tv_series = marker == Some("TV")
            && tokens
                .get(index + 2)
                .is_some_and(|token| token.normalized.split('+').next() == Some("SERIES"));
        if complete_series || complete_tv_series {
            let end = if complete_tv_series { 2 } else { 1 };
            if extras_only_restriction_after(tokens, index + end + 1) {
                return None;
            }
            if parse_series_qualified_bounded_range_at(tokens, index).is_some() {
                return None;
            }
            if let Some(scope) = explicit_season_scope_after(tokens, index + end + 1) {
                return Some(scope);
            }
            if let Some(scope) = explicit_season_scope_before(tokens, index) {
                return Some(scope);
            }
            if explicit_season_scope_introduced(tokens, index + end + 1) {
                return None;
            }
            return Some(SeasonPackParse {
                seasons: Vec::new(),
                consumed: (index..=index + end).collect(),
                is_partial: false,
                season_part: None,
                is_series_pack: true,
            });
        }
        if marker == Some("SEASON") {
            if parse_parenthetical_season_range_at(tokens, index + 1).is_some()
                || season_scoped_range_after(tokens, index + 1).is_some()
            {
                return None;
            }
            let season = parse_numeric_token(tokens.get(index + 2)?.normalized.as_str())?;
            return scoped_season_pack(vec![season], vec![index, index + 1, index + 2]);
        }
    }

    if let Some(season) = token
        .strip_prefix("COMPLETESEASON")
        .and_then(|value| value.parse::<u32>().ok())
    {
        return scoped_season_pack(vec![season], vec![index]);
    }

    if token == "ALL"
        && tokens
            .get(index + 1)
            .is_some_and(|next| all_seasons_marker(next.normalized.as_str()))
    {
        if extras_only_restriction_after(tokens, index + 2) {
            return None;
        }
        if preceding_bounded_range_in_same_group(tokens, index) {
            return None;
        }
        if parse_series_qualified_bounded_range_at(tokens, index).is_some() {
            return None;
        }
        if let Some(scope) = explicit_season_scope_after(tokens, index + 2) {
            return Some(scope);
        }
        if let Some(scope) = explicit_season_scope_before(tokens, index) {
            return Some(scope);
        }
        if explicit_season_scope_introduced(tokens, index + 2) {
            return None;
        }
        return Some(SeasonPackParse {
            seasons: Vec::new(),
            consumed: vec![index, index + 1],
            is_partial: false,
            season_part: None,
            is_series_pack: true,
        });
    }

    if let Some(seasons) = parse_compact_series_seasons(token) {
        return series_pack(seasons, vec![index]);
    }

    if token == "SEASONS" {
        return parse_numbered_season_scope_at(tokens, index).filter(|scope| scope.is_series_pack);
    }

    // A run of season tokens declares every season it names. A hyphen (or a
    // `+`/`~`-style joiner) spans a range (`S01-S03`) and may chain
    // (`S01-S02-S03`, `S01~S02~S03`). A bare space or dot joins only strictly
    // consecutive seasons (`S01 S02`, `S01.S02`): that is what an indexer that
    // strips hyphens hands back for `S01-S02`, while `S01 S03` stays two
    // unrelated markers.
    let first = parse_season_token(token).filter(|season| valid_explicit_season(*season))?;
    let mut seasons = vec![first];
    let mut consumed = vec![index];
    let mut cursor = index + 1;
    while let Some(next) = tokens.get(cursor) {
        if season_compound_exceeds_bound(next.normalized.as_str()) {
            return None;
        }
        let Some(season) = parse_season_token_with_extras(&next.normalized) else {
            break;
        };
        if !valid_explicit_season(season) {
            return None;
        }
        let last = *seasons.last().expect("seasons start non-empty");
        match next.separator_before {
            SeparatorKind::Hyphen if season > last => {
                let range = bounded_season_range(last, season)?;
                seasons.extend(range.into_iter().skip(1));
            }
            SeparatorKind::Other if season != last => seasons.push(season),
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
                if season == last + 1 =>
            {
                seasons.push(season)
            }
            _ => break,
        }
        consumed.push(cursor);
        cursor += 1;
    }
    series_pack(seasons, consumed)
}

fn preceding_bounded_range_in_same_group(tokens: &[Token], index: usize) -> bool {
    let Some(start_index) = index.checked_sub(2) else {
        return false;
    };
    let (Some(start), Some(end), Some(all)) = (
        tokens.get(start_index),
        tokens.get(start_index + 1),
        tokens.get(index),
    ) else {
        return false;
    };
    start.group_id.is_some()
        && start.group_id == end.group_id
        && end.group_id == all.group_id
        && end.separator_before == SeparatorKind::Hyphen
        && parse_numeric_token(start.normalized.as_str()).is_some()
        && parse_numeric_token(end.normalized.as_str()).is_some()
}

fn parse_series_qualified_bounded_range_at(
    tokens: &[Token],
    index: usize,
) -> Option<RangePackParse> {
    let token = tokens.get(index)?.normalized.as_str();
    let scope_start = if token == "COMPLETE" {
        let marker = tokens.get(index + 1)?.normalized.as_str();
        if matches!(marker.split('+').next(), Some("SERIES" | "SERIE")) {
            index + 2
        } else if marker == "TV"
            && tokens
                .get(index + 2)
                .is_some_and(|next| next.normalized.split('+').next() == Some("SERIES"))
        {
            index + 3
        } else {
            return None;
        }
    } else if token == "ALL"
        && tokens
            .get(index + 1)
            .is_some_and(|next| all_seasons_marker(next.normalized.as_str()))
    {
        index + 2
    } else {
        return None;
    };

    let (range_index, mut consumed, season, has_scope): (usize, Vec<usize>, Option<u32>, bool) =
        if let Some(scope) = explicit_season_scope_after(tokens, scope_start) {
            let last_scope_token = scope.consumed.iter().max().copied()?;
            (
                last_scope_token + 1,
                (index..=last_scope_token).collect(),
                (scope.seasons.len() == 1).then(|| scope.seasons[0]),
                true,
            )
        } else {
            (scope_start, (index..scope_start).collect(), None, false)
        };
    let has_explicit_standard_coordinate =
        parse_standard_episode_range_pack_at(tokens, range_index)
            .is_some_and(|range| range.season.is_some());
    let mut range = parse_direct_bounded_global_range_at(tokens, range_index)?;
    consumed.extend(range.consumed.iter().copied());
    if has_scope && !has_explicit_standard_coordinate {
        range.season = season;
    }
    range.consumed = consumed;
    Some(range)
}

fn parse_direct_bounded_global_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    if let Some(range) = parse_labeled_range_pack_at(tokens, index) {
        return Some(range);
    }
    if let Some(range) = parse_standard_episode_range_pack_at(tokens, index) {
        return Some(range);
    }
    if let Some(range) = parse_range_pack_at(tokens, index) {
        return Some(range);
    }
    let start = tokens.get(index)?;
    let end = tokens.get(index + 1)?;
    if start.separator_before != SeparatorKind::OpenParen
        || end.separator_before != SeparatorKind::Hyphen
        || !(1..=3).contains(&start.normalized.len())
        || !(1..=3).contains(&end.normalized.len())
    {
        return None;
    }
    let range_start = parse_numeric_token(start.normalized.as_str())?;
    let range_end = parse_numeric_token(end.normalized.as_str())?;
    (range_end > range_start).then_some(RangePackParse {
        season: None,
        range_start,
        range_end,
        consumed: vec![index, index + 1],
    })
}

struct RangePackParse {
    season: Option<u32>,
    range_start: u32,
    range_end: u32,
    consumed: Vec<usize>,
}

/// Sonarr's one "x of y" season form: `Title / S2E1-16 of 16 (2022) ...`.
///
/// Trackers that list several titles separated by ` / ` mark a finished season
/// with a range from episode 1 to the announced total. Everywhere else an
/// "of N" total is the tracker's count for a cour or part, which can be smaller
/// than the catalog season, so those ranges stay plain multi-episode releases.
/// Sonarr applies the same narrow form (`Parser.cs`, the `episodecount` regex).
fn parse_complete_standard_episode_range_at(
    tokens: &[Token],
    index: usize,
) -> Option<SeasonPackParse> {
    let start = tokens.get(index)?;
    if start.separator_before != SeparatorKind::Slash {
        return None;
    }
    let (season, episodes, last_token) =
        parse_hyphenated_standard_episode_range_at(tokens, index, false)?;
    let season = season.filter(|season| valid_explicit_season(*season))?;
    if last_token != index + 1 || episodes.len() < 2 || episodes.first() != Some(&1) {
        return None;
    }
    let endpoint = tokens.get(last_token)?;
    if endpoint.separator_before_has_space
        || !endpoint
            .normalized
            .bytes()
            .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let marker = tokens.get(last_token + 1)?;
    let total_token = tokens.get(last_token + 2)?;
    if marker.group_id != start.group_id
        || total_token.group_id != start.group_id
        || marker.normalized != "OF"
        || total_token.normalized.len() > 2
    {
        return None;
    }
    let after_total = tokens.get(last_token + 3)?;
    if !matches!(
        after_total.separator_before,
        SeparatorKind::OpenParen | SeparatorKind::OpenBracket
    ) {
        return None;
    }
    let total = parse_numeric_token(total_token.normalized.as_str())?;
    if episodes.last() != Some(&total) || episodes.len() != total as usize {
        return None;
    }
    Some(SeasonPackParse {
        seasons: vec![season],
        consumed: (index..=last_token + 2).collect(),
        is_partial: false,
        season_part: None,
        is_series_pack: false,
    })
}

/// `S01.S07` (no dash): seasons 1 to 7. `S01.S03.S05`: exactly those.
/// Convention path only.
fn bare_season_marker_list_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    let marker = |k: usize| {
        let token = tokens.get(k)?;
        let digits = token.normalized.strip_prefix('S')?;
        ((1..=3).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse::<u32>().ok())
            .flatten()
            .filter(|season| valid_explicit_season(*season))
    };
    if index > 0 && marker(index - 1).is_some() {
        return None;
    }
    let mut seasons = vec![marker(index)?];
    let mut last = index;
    while let Some(season) = marker(last + 1) {
        if tokens[last + 1].separator_before == SeparatorKind::Hyphen
            || season <= *seasons.last()?
        {
            return None;
        }
        seasons.push(season);
        last += 1;
    }
    let seasons = match seasons.as_slice() {
        [_] => return None,
        [first, second] => (*first..=*second).collect(),
        _ => seasons,
    };
    // Several seasons in one pack, as the dashed form (`S01-S03`) reads.
    series_pack(seasons, (index..=last).collect())
}

/// `ONE` -> 1: an English number word that numbers a season (`Season One`).
fn season_number_word(text: &str) -> Option<u32> {
    Some(match text {
        "ONE" => 1,
        "TWO" => 2,
        "THREE" => 3,
        "FOUR" => 4,
        "FIVE" => 5,
        "SIX" => 6,
        "SEVEN" => 7,
        "EIGHT" => 8,
        "NINE" => 9,
        "TEN" => 10,
        _ => return None,
    })
}

fn parse_season_pack_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    if let Some(list) = bare_season_marker_list_at(tokens, index) {
        return Some(list);
    }
    if let Some(complete_range) = parse_complete_standard_episode_range_at(tokens, index) {
        return Some(complete_range);
    }
    if invalid_all_seasons_restriction_at(tokens, index) {
        return None;
    }
    if let Some(mixed_scope) = parse_mixed_season_scope_at(tokens, index) {
        return Some(mixed_scope);
    }
    if let Some(mixed_scope) = parse_numbered_mixed_season_scope_at(tokens, index) {
        return Some(mixed_scope);
    }
    if parse_season_marker_at(tokens, index).is_some()
        && parse_localized_collection_range_at(tokens, index + 1).is_some()
    {
        return None;
    }
    if let Some(series_pack) = parse_series_pack_at(tokens, index) {
        return Some(series_pack);
    }

    let token = tokens.get(index)?.normalized.as_str();
    // `Сезон 2`, `(сезон 1)`, `6 сезон`: a Russian or Ukrainian season
    // word beside a season number, with no episode, part or range after it,
    // is a season pack. A name that opens with a bracketed group
    // (`[Group] Назва (сезон 2) [...]`) is left as it was.
    if !tokens.first().is_some_and(|t| t.bracket_depth > 0) {
        let season_word = |i: usize| tokens.get(i).is_some_and(|t| t.normalized == "СЕЗОН");
        let number = |i: usize| {
            tokens
                .get(i)
                .and_then(|t| t.normalized.parse::<u32>().ok())
                .filter(|season| valid_explicit_season(*season))
        };
        let free_after = |i: usize| {
            tokens.get(i).is_none_or(|t| {
                !matches!(
                    t.normalized.as_str(),
                    "СЕРИЯ"
                        | "СЕРІЯ"
                        | "СЕРИИ"
                        | "СЕРІЇ"
                        | "ЧАСТИНА"
                        | "ЧАСТЬ"
                        | "ВЫПУСК"
                        | "ЭПИЗОД"
                        | "ЕПІЗОД"
                        | "ИЗ"
                        | "ІЗ"
                        | "З"
                ) && !(t.separator_before == SeparatorKind::Hyphen
                    && parse_numeric_token(t.normalized.as_str()).is_some())
            })
        };
        let pack = |season: u32| SeasonPackParse {
            seasons: vec![season],
            consumed: vec![index, index + 1],
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        };
        if season_word(index)
            && let Some(season) = number(index + 1)
            && free_after(index + 2)
        {
            return Some(pack(season));
        }
        // `(сезон 1, частина 2)`: one named part of the season's pack, read
        // as the written `Season 1 Part 2` is: a partial pack.
        if season_word(index)
            && let Some(season) = number(index + 1)
            && tokens
                .get(index + 2)
                .is_some_and(|t| matches!(t.normalized.as_str(), "ЧАСТИНА" | "ЧАСТЬ"))
            && let Some(part) = tokens
                .get(index + 3)
                .and_then(|t| t.normalized.parse::<u32>().ok())
                .filter(|part| (1..=9).contains(part))
            && free_after(index + 4)
        {
            return Some(SeasonPackParse {
                seasons: vec![season],
                consumed: (index..index + 4).collect(),
                is_partial: true,
                season_part: Some(part),
                is_series_pack: false,
            });
        }
        if let Some(season) = number(index)
            && season_word(index + 1)
            && free_after(index + 2)
        {
            return Some(pack(season));
        }
    }
    // `Season One`, `(Season 1+Extra)`: a season word with its number
    // written as a word, or with extras glued on, and nothing numbered after
    // it, is that season's pack.
    if token == "SEASON"
        && let Some(next) = tokens.get(index + 1)
        && matches!(
            next.separator_before,
            SeparatorKind::Space | SeparatorKind::Dot | SeparatorKind::Underscore
        )
        && let Some(season) = season_number_word(next.normalized.as_str()).or_else(|| {
            next.normalized.split_once('+').and_then(|(number, extra)| {
                (!extra.is_empty() && extra.bytes().all(|b| b.is_ascii_alphabetic()))
                    .then(|| parse_numeric_token(number))
                    .flatten()
                    .filter(|season| valid_explicit_season(*season))
            })
        })
        && tokens.get(index + 2).is_none_or(|after| {
            parse_numeric_token(after.normalized.as_str()).is_none()
                && parse_standard_episode_token(after.normalized.as_str()).is_none()
                && (!matches!(
                    after.normalized.as_str(),
                    "PART" | "PT" | "COUR" | "EP" | "EPISODE" | "EPISODES"
                ) || language_region_tag_at(tokens, index + 2))
        })
        && episode_marker_at(tokens, index + 2).is_none()
    {
        return Some(SeasonPackParse {
            seasons: vec![season],
            consumed: vec![index, index + 1],
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        });
    }
    // `Title 2nd Season [BDRip]`, `2nd Season - Complete`: an ordinal season
    // phrase with no number, marker or part after it is that season's pack.

    if let Some(season) =
        parse_ordinal_season_token(token).or_else(|| lattice::ordinal_season_word(token))
        && tokens
            .get(index + 1)
            .is_some_and(|next| next.normalized == "SEASON")
        && tokens.get(index + 2).is_none_or(|next| {
            parse_numeric_token(next.normalized.as_str()).is_none()
                && parse_season_token(next.normalized.as_str()).is_none()
                && parse_standard_episode_token(next.normalized.as_str()).is_none()
                && (!matches!(
                    next.normalized.as_str(),
                    "PART" | "PT" | "COUR" | "EP" | "EPISODE" | "EPISODES"
                ) || language_region_tag_at(tokens, index + 2))
        })
        && episode_marker_at(tokens, index + 2).is_none()
    {
        return Some(SeasonPackParse {
            seasons: vec![season],
            consumed: vec![index, index + 1],
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        });
    }
    // `3rd Season S03` restates the ordinal's season, so the phrase is the
    // pack's season exactly as `3rd Season S3E05` is the episode's. A marker
    // naming another season leaves the phrase to the title.
    if let Some(season) = parse_ordinal_season_token(token)
        && tokens
            .get(index + 1)
            .is_some_and(|next| next.normalized == "SEASON")
        && tokens
            .get(index + 2)
            .and_then(|marker| parse_season_token(marker.normalized.as_str()))
            == Some(season)
        && let Some(mut pack) = parse_season_pack_at(tokens, index + 2)
        && pack.seasons == [season]
    {
        let mut consumed = vec![index, index + 1];
        consumed.append(&mut pack.consumed);
        pack.consumed = consumed;
        return Some(pack);
    }
    if token == "SEASON" {
        if season_scoped_range_after(tokens, index).is_some()
            || parse_parenthetical_season_range_at(tokens, index).is_some()
        {
            return None;
        }
        if let Some(seasons) = season_range_after(tokens, index + 1, true) {
            let last = if tokens[index + 2].normalized == "SEASON" {
                index + 3
            } else {
                index + 2
            };
            return Some(SeasonPackParse {
                seasons,
                consumed: (index..=last).collect(),
                is_partial: false,
                season_part: None,
                is_series_pack: true,
            });
        }
        if (tokens.get(index + 2).is_some_and(|candidate| {
            candidate.separator_before == SeparatorKind::Hyphen
                && parse_numeric_token(candidate.normalized.as_str()).is_some()
        }) || dot_split_episode_after_season(tokens, index + 2).is_some()
            || episode_marker_at(tokens, index + 2).is_some())
            && !has_batch_marker_around(tokens, index)
        {
            return None;
        }
        let season = tokens
            .get(index + 1)?
            .normalized
            .parse::<u32>()
            .ok()
            .filter(|season| valid_explicit_season(*season))?;
        let mut consumed = vec![index, index + 1];
        let part_parse = parse_part_markers_after(tokens, index + 2);
        let (is_partial, season_part) = match part_parse {
            Some(PartMarkerParse {
                parts,
                consumed: part_consumed,
            }) if part_sequence_is_full_season(parts.as_slice()) => {
                if part_marker_scan_can_consume(tokens, index + 2, part_consumed.as_slice()) {
                    consumed.extend(part_consumed);
                }
                (false, None)
            }
            Some(PartMarkerParse {
                parts,
                consumed: part_consumed,
            }) => {
                if part_marker_scan_can_consume(tokens, index + 2, part_consumed.as_slice()) {
                    consumed.extend(part_consumed);
                }
                (true, parts.last().copied())
            }
            None => (false, None),
        };
        return Some(SeasonPackParse {
            seasons: vec![season],
            consumed,
            is_partial,
            season_part,
            is_series_pack: false,
        });
    }
    if let Some(season) = parse_season_token(token).filter(|season| valid_explicit_season(*season))
    {
        if season_scoped_range_after(tokens, index).is_some()
            || parse_parenthetical_season_range_at(tokens, index).is_some()
        {
            return None;
        }
        if let Some(seasons) = season_range_after(tokens, index, false) {
            return Some(SeasonPackParse {
                seasons,
                consumed: vec![index, index + 1],
                is_partial: false,
                season_part: None,
                is_series_pack: true,
            });
        }
        if let Some(next) = tokens.get(index + 1)
            && next.separator_before == SeparatorKind::Hyphen
            && let Some(end_season) = parse_season_token(next.normalized.as_str())
            && end_season > season
            && !has_explicit_single_standard_episode_marker(tokens)
        {
            let seasons = bounded_season_range(season, end_season)?;
            return Some(SeasonPackParse {
                seasons,
                consumed: vec![index, index + 1],
                is_partial: false,
                season_part: None,
                is_series_pack: true,
            });
        }
        if tokens.get(index + 1).is_some_and(|token| {
            token.separator_before == SeparatorKind::Hyphen
                && parse_numeric_token(token.normalized.as_str()).is_some()
        }) || dot_split_episode_after_season(tokens, index + 1).is_some()
            || episode_marker_at(tokens, index + 1).is_some()
        {
            return None;
        }
        if let Some(PartMarkerParse { parts, consumed }) =
            parse_part_markers_after(tokens, index + 1)
        {
            let mut identity_consumed = vec![index];
            if part_marker_scan_can_consume(tokens, index + 1, consumed.as_slice()) {
                identity_consumed.extend(consumed);
            }
            return Some(SeasonPackParse {
                seasons: vec![season],
                consumed: identity_consumed,
                is_partial: !part_sequence_is_full_season(parts.as_slice()),
                season_part: (!part_sequence_is_full_season(parts.as_slice()))
                    .then(|| parts.last().copied())
                    .flatten(),
                is_series_pack: false,
            });
        }
        return Some(SeasonPackParse {
            seasons: vec![season],
            consumed: vec![index],
            is_partial: false,
            season_part: None,
            is_series_pack: false,
        });
    }
    None
}

fn invalid_all_seasons_restriction_at(tokens: &[Token], index: usize) -> bool {
    let Some(all_index) = index.checked_sub(2) else {
        return false;
    };
    tokens
        .get(all_index)
        .is_some_and(|token| token.normalized == "ALL")
        && tokens
            .get(all_index + 1)
            .is_some_and(|token| all_seasons_marker(token.normalized.as_str()))
        && explicit_season_scope_introduced(tokens, index)
        && explicit_season_scope_after(tokens, index).is_none()
}

/// An adjacent extras-only qualifier narrows a collection to non-episodic
/// material and therefore cannot support a whole-series episode claim.
fn extras_only_restriction_after(tokens: &[Token], index: usize) -> bool {
    tokens.get(index).is_some_and(|token| {
        matches!(
            token.normalized.as_str(),
            "MOVIE" | "MOVIES" | "OVA" | "OVAS"
        )
    }) && tokens
        .get(index + 1)
        .is_some_and(|token| token.normalized == "ONLY")
}

fn contradictory_whole_series_extras_scope_at(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index).map(|token| token.normalized.as_str()) else {
        return false;
    };
    let extras_index = if token == "COMPLETE" {
        let Some(marker) = tokens.get(index + 1).map(|token| token.normalized.as_str()) else {
            return false;
        };
        if matches!(marker.split('+').next(), Some("SERIES" | "SERIE")) {
            index + 2
        } else if marker == "TV"
            && tokens
                .get(index + 2)
                .is_some_and(|next| next.normalized.split('+').next() == Some("SERIES"))
        {
            index + 3
        } else {
            return false;
        }
    } else if token == "ALL"
        && tokens
            .get(index + 1)
            .is_some_and(|next| all_seasons_marker(next.normalized.as_str()))
    {
        index + 2
    } else {
        return false;
    };
    extras_only_restriction_after(tokens, extras_index)
}

fn part_marker_scan_can_consume(tokens: &[Token], scan_start: usize, consumed: &[usize]) -> bool {
    let Some(first_part_token) = consumed.iter().min().copied() else {
        return false;
    };
    !(scan_start..first_part_token).any(|index| {
        tokens
            .get(index)
            .is_some_and(|token| is_late_part_scan_boundary(token.normalized.as_str()))
    })
}

fn is_late_part_scan_boundary(token: &str) -> bool {
    matches!(
        token,
        "WEB"
            | "WEBDL"
            | "WEBRIP"
            | "BLURAY"
            | "BD"
            | "BDRIP"
            | "BRRIP"
            | "BDREMUX"
            | "HDTV"
            | "DVDRIP"
            | "DVD"
            | "AAC"
            | "DD"
            | "DDP"
            | "EAC3"
            | "AC3"
            | "DTS"
            | "DTSHD"
            | "DTSMA"
            | "DTSX"
            | "TRUEHD"
            | "FLAC"
            | "OPUS"
            | "MP3"
            | "PCM"
            | "LPCM"
            | "AVC"
            | "HEVC"
            | "H264"
            | "H265"
            | "H266"
            | "X264"
            | "X265"
            | "XVID"
            | "VVC"
            | "VC1"
            | "MPEG2"
            | "MULTI"
            | "MULTISUB"
            | "DUAL"
            | "DUALAUDIO"
    ) || parse_year(token).is_some()
        || normalize_standalone_streaming_service(token).is_some()
        || is_compound_metadata_like_token(token)
}

struct PartMarkerParse {
    parts: Vec<u32>,
    consumed: Vec<usize>,
}

fn parse_part_markers_after(tokens: &[Token], index: usize) -> Option<PartMarkerParse> {
    let mut cursor = index;
    let end = (index + 24).min(tokens.len());
    let mut parts = Vec::new();
    let mut consumed = Vec::new();

    while cursor < end {
        let Some(token) = tokens.get(cursor) else {
            break;
        };
        let normalized = token.normalized.as_str();
        if normalized.is_empty() || matches!(normalized, "+" | "AND") {
            consumed.push(cursor);
            cursor += 1;
            continue;
        }
        let Some((part, part_consumed)) = parse_part_marker_at(tokens, cursor) else {
            if parts.is_empty() {
                cursor += 1;
                continue;
            }
            break;
        };
        parts.push(part);
        consumed.extend(part_consumed);
        cursor = consumed.last().copied().unwrap_or(cursor) + 1;
    }

    (!parts.is_empty()).then_some(PartMarkerParse { parts, consumed })
}

fn parse_part_marker_at(tokens: &[Token], index: usize) -> Option<(u32, Vec<usize>)> {
    let token = tokens.get(index)?.normalized.as_str();
    if matches!(token, "PART" | "PT") || (token == "PARTE") {
        let next = tokens.get(index + 1)?.normalized.as_str();
        // `S03 PART II`: a Roman part straight after the season marker. Away
        // from one (`Title Part II`) the numeral names a sequel instead.
        let after_season = index.checked_sub(1).is_some_and(|before| {
            let text = tokens[before].normalized.as_str();
            (text.starts_with('S')
                && !text.starts_with("SEASON")
                && parse_season_token(text).is_some())
                || (parse_numeric_token(text).is_some()
                    && before.checked_sub(1).is_some_and(|word| {
                        crate::convention::titles::season_word(tokens[word].normalized.as_str())
                    }))
        });
        let value = parse_numeric_token(next)
            .or_else(|| (after_season).then(|| roman_part_number(next)).flatten())?;
        return Some((value, vec![index, index + 1]));
    }
    if let Some(value) = token
        .strip_prefix("PART")
        .or_else(|| token.strip_prefix("PAR"))
        .or_else(|| token.strip_prefix("PT"))
        .and_then(parse_numeric_token)
    {
        return Some((value, vec![index]));
    }
    None
}

/// `Part II`: a Roman numeral from I to X numbering a part.
fn roman_part_number(text: &str) -> Option<u32> {
    let value = match text {
        "I" => 1,
        "II" => 2,
        "III" => 3,
        "IV" => 4,
        "V" => 5,
        "VI" => 6,
        "VII" => 7,
        "VIII" => 8,
        "IX" => 9,
        "X" => 10,
        _ => return None,
    };
    Some(value)
}

fn part_sequence_is_full_season(parts: &[u32]) -> bool {
    parts.contains(&1) && parts.iter().any(|part| *part > 1)
}

fn season_scoped_range_after(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let season = parse_season_marker_at(tokens, index)?;
    let end = (index + 18).min(tokens.len());
    for candidate_index in index + 1..end {
        let range = parse_labeled_range_pack_at(tokens, candidate_index).or_else(|| {
            season_scoped_range_starts_directly(tokens, index, candidate_index)
                .then(|| {
                    parse_localized_collection_range_at(tokens, candidate_index).or_else(|| {
                        season_has_complete_or_batch_marker(tokens, index)
                            .then(|| parse_season_scoped_bounded_range_at(tokens, candidate_index))
                            .flatten()
                    })
                })
                .flatten()
        });
        if let Some(mut range) = range {
            range.season = Some(season);
            let mut consumed = vec![index];
            if tokens
                .get(index)
                .is_some_and(|token| token.normalized == "SEASON")
            {
                consumed.push(index + 1);
            }
            consumed.extend(range.consumed);
            range.consumed = consumed;
            return Some(range);
        }
    }
    None
}

fn season_scoped_range_starts_directly(tokens: &[Token], index: usize, candidate: usize) -> bool {
    let season_end = if tokens
        .get(index)
        .is_some_and(|token| token.normalized == "SEASON")
    {
        index + 1
    } else {
        index
    };
    candidate == season_end + 1
        || (candidate == season_end + 2
            && tokens
                .get(season_end + 1)
                .is_some_and(|token| matches!(token.normalized.as_str(), "COMPLETE" | "BATCH")))
}

fn parse_complete_season_bounded_range_at(
    tokens: &[Token],
    index: usize,
) -> Option<RangePackParse> {
    tokens
        .get(index)
        .filter(|token| token.normalized == "COMPLETE")?;
    tokens
        .get(index + 1)
        .filter(|token| token.normalized == "SEASON")?;
    season_scoped_range_after(tokens, index + 1)
}

fn season_has_complete_or_batch_marker(tokens: &[Token], index: usize) -> bool {
    let season_end = if tokens
        .get(index)
        .is_some_and(|token| token.normalized == "SEASON")
    {
        index + 1
    } else {
        index
    };
    let start = index.saturating_sub(1);
    // The Roman form is only recognized after the literal `SEASON`, and its
    // trailing marker follows a direct two-token range. Keep all numeric
    // season forms on the existing tighter window.
    let roman_marker = tokens
        .get(index)
        .is_some_and(|token| token.normalized == "SEASON")
        && tokens
            .get(index + 1)
            .is_some_and(|token| parse_roman_season(token.normalized.as_str()).is_some());
    let end = (season_end + if roman_marker { 4 } else { 2 }).min(tokens.len());
    tokens[start..end]
        .iter()
        .any(|token| matches!(token.normalized.as_str(), "COMPLETE" | "BATCH"))
}

fn parse_season_scoped_bounded_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    if let Some(range) = parse_range_pack_at(tokens, index) {
        let start_token = tokens.get(index)?;
        let end_token = tokens.get(index + 1)?;
        return ((1..=3).contains(&start_token.normalized.len())
            && (1..=3).contains(&end_token.normalized.len()))
        .then_some(range);
    }

    let start_token = tokens.get(index)?;
    let end_token = tokens.get(index + 1)?;
    if start_token.separator_before != SeparatorKind::OpenParen
        || end_token.separator_before != SeparatorKind::Hyphen
        || !(1..=3).contains(&start_token.normalized.len())
        || !(1..=3).contains(&end_token.normalized.len())
    {
        return None;
    }
    let range_start = parse_numeric_token(start_token.normalized.as_str())?;
    let range_end = parse_numeric_token(end_token.normalized.as_str())?;
    (range_end > range_start).then_some(RangePackParse {
        season: None,
        range_start,
        range_end,
        consumed: vec![index, index + 1],
    })
}

fn range_directly_follows_season_marker(tokens: &[Token], index: usize) -> bool {
    index
        .checked_sub(1)
        .is_some_and(|previous| parse_season_marker_at(tokens, previous).is_some())
        || index.checked_sub(2).is_some_and(|previous| {
            tokens
                .get(previous)
                .is_some_and(|token| token.normalized == "SEASON")
                && parse_season_marker_at(tokens, previous).is_some()
        })
}

fn parse_season_marker_at(tokens: &[Token], index: usize) -> Option<u32> {
    let token = tokens.get(index)?.normalized.as_str();
    if token == "SEASON" {
        let value = tokens.get(index + 1)?.normalized.as_str();
        return parse_numeric_token(value).or_else(|| parse_roman_season(value));
    }
    parse_season_token(token)
}

/// A season span with an episode-bearing endpoint names the included seasons,
/// but cannot prove full coverage for any of them. Keep that scope as a
/// partial pack so downstream coverage never expands it into a whole series.
fn parse_mixed_season_scope_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    let first = tokens.get(index)?.normalized.as_str();
    let second = tokens.get(index + 1)?;
    if second.separator_before != SeparatorKind::Hyphen {
        return None;
    }
    let (start_season, start_has_episode) = mixed_season_endpoint(first)?;
    let (end_season, end_has_episode) = mixed_season_endpoint(second.normalized.as_str())?;
    let parenthetical_episode = tokens.get(index + 2).is_some_and(|token| {
        token.separator_before == SeparatorKind::OpenParen
            && parse_episode_component(token.normalized.as_str()).is_some()
    });
    if !(start_has_episode || end_has_episode || parenthetical_episode)
        || end_season <= start_season
    {
        return None;
    }
    let seasons = bounded_season_range(start_season, end_season)?;
    Some(SeasonPackParse {
        seasons,
        consumed: (index..index + if parenthetical_episode { 3 } else { 2 }).collect(),
        is_partial: true,
        season_part: None,
        is_series_pack: true,
    })
}

fn parse_numbered_mixed_season_scope_at(tokens: &[Token], index: usize) -> Option<SeasonPackParse> {
    let mut scope = parse_numbered_season_scope_at(tokens, index)?;
    if !scope.is_series_pack {
        return None;
    }
    let last = scope.consumed.iter().max().copied()?;
    let additional_season = tokens
        .get(last + 1)
        .is_some_and(|token| token.normalized == "AND")
        .then(|| {
            parse_numeric_token(tokens.get(last + 2)?.normalized.as_str())?;
            (tokens.get(last + 3)?.normalized == "EPISODES").then_some(())?;
            (tokens.get(last + 4)?.normalized == "OF").then_some(())?;
            parse_season_token(tokens.get(last + 5)?.normalized.as_str())
                .filter(|season| valid_explicit_season(*season))
        })
        .flatten()?;
    scope.seasons.push(additional_season);
    scope.seasons.sort_unstable();
    scope.seasons.dedup();
    scope.is_partial = true;
    Some(scope)
}

fn mixed_season_endpoint(token: &str) -> Option<(u32, bool)> {
    // A plus begins a separate release component; only the explicit endpoint
    // before it participates in this bounded season span.
    let endpoint = token.split('+').next()?;
    if let Some(season) =
        parse_season_token(endpoint).filter(|season| valid_explicit_season(*season))
    {
        return Some((season, false));
    }
    let (season, episodes) = parse_standard_episode_token(endpoint)?;
    let season = season.filter(|season| valid_explicit_season(*season))?;
    (!episodes.is_empty()).then_some((season, true))
}

fn parse_roman_season(token: &str) -> Option<u32> {
    match token {
        "I" => Some(1),
        "II" => Some(2),
        "III" => Some(3),
        "IV" => Some(4),
        "V" => Some(5),
        "VI" => Some(6),
        "VII" => Some(7),
        "VIII" => Some(8),
        "IX" => Some(9),
        "X" => Some(10),
        _ => None,
    }
}

fn parse_daily_at(
    tokens: &[Token],
    index: usize,
    stripped_dates: bool,
) -> Option<(NaiveDate, Vec<usize>, Option<u32>)> {
    let first = tokens.get(index)?;
    if first.bracket_depth == 0
        && let Some(date) = parse_fused_daily_date(first.normalized.as_str())
    {
        return Some(daily_with_part(tokens, date, vec![index], index + 1));
    }
    let second = tokens.get(index + 1)?;
    let third = tokens.get(index + 2)?;
    // Convention path: `10th.Sep.2024`, `23rd Nov 2026`: an English ordinal
    // day before a month name; spaced only with the month written as a word.

    let ordinal_day = |token: &Token| {
        let t = token.normalized.as_str();
        ["ST", "ND", "RD", "TH"]
            .iter()
            .find_map(|suffix| t.strip_suffix(suffix))
            .filter(|d| (1..=2).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|d| d.parse::<u32>().ok())
    };
    let spaced_named = matches!(
        (second.separator_before, third.separator_before),
        (SeparatorKind::Space, SeparatorKind::Space)
    ) && month_from_name(second.normalized.as_str()).is_some()
        && (ordinal_day(first).is_some() || first.normalized.parse::<u32>().is_ok());
    let numeric = |token: &Token| token.normalized.parse::<u32>().ok();
    let year_of = |token: &Token| {
        token
            .normalized
            .parse::<i32>()
            .ok()
            .filter(|year| (1900..=2099).contains(year))
    };
    // `2011 04 18`, `2018_06_22`: a year and two two-digit numbers joined by
    // spaces or underscores, as indexers write a dotted date with its dots
    // taken out. Only the year-first order, with both numbers written in two
    // digits, reads this way.
    let two_digits = |token: &Token| {
        token.raw.len() == 2 && token.normalized.bytes().all(|b| b.is_ascii_digit())
    };
    let stripped_numeric = stripped_dates
        && matches!(
            (second.separator_before, third.separator_before),
            (SeparatorKind::Space, SeparatorKind::Space)
                | (SeparatorKind::Underscore, SeparatorKind::Underscore)
        )
        && first.bracket_depth == 0
        && second.bracket_depth == 0
        && third.bracket_depth == 0
        && year_of(first).is_some()
        && two_digits(second)
        && two_digits(third);
    if !spaced_named
        && !stripped_numeric
        && !matches!(
            (second.separator_before, third.separator_before),
            (SeparatorKind::Dot, SeparatorKind::Dot)
                | (SeparatorKind::Hyphen, SeparatorKind::Hyphen)
        )
    {
        return None;
    }

    let month_name = |token: &Token| month_from_name(token.normalized.as_str());

    let date = if let (Some(year), Some(month), Some(day)) =
        (year_of(first), numeric(second), numeric(third))
    {
        // `2012.16.02`: no month 16, so the date is written day first.
        NaiveDate::from_ymd_opt(year, month, day)
            .or_else(|| (month > 12).then(|| NaiveDate::from_ymd_opt(year, day, month))?)
    } else if let (Some(day), Some(month), Some(year)) =
        (numeric(first), numeric(second), year_of(third))
    {
        NaiveDate::from_ymd_opt(year, month, day)
    } else if let (Some(year), Some(month), Some(day)) =
        (year_of(first), month_name(second), numeric(third))
    {
        NaiveDate::from_ymd_opt(year, month, day)
    } else if let (Some(day), Some(month), Some(year)) = (
        numeric(first).or_else(|| ordinal_day(first)),
        month_name(second),
        year_of(third),
    ) {
        NaiveDate::from_ymd_opt(year, month, day)
    } else {
        None
    }?;

    Some(daily_with_part(
        tokens,
        date,
        vec![index, index + 1, index + 2],
        index + 3,
    ))
}

fn daily_with_part(
    tokens: &[Token],
    date: NaiveDate,
    mut consumed: Vec<usize>,
    part_index: usize,
) -> (NaiveDate, Vec<usize>, Option<u32>) {
    let part = tokens
        .get(part_index + 1)
        .filter(|_| {
            tokens
                .get(part_index)
                .is_some_and(|token| token.normalized == "PART")
        })
        .and_then(|token| token.normalized.parse::<u32>().ok());
    if part.is_some() {
        consumed.push(part_index);
        consumed.push(part_index + 1);
        return (date, consumed, part);
    }
    // `Part2`: the part number written onto the word.
    let fused = tokens
        .get(part_index)
        .and_then(|token| token.normalized.strip_prefix("PART"))
        .filter(|digits| {
            (1..=2).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
        })
        .and_then(|digits| digits.parse::<u32>().ok());
    if fused.is_some() {
        consumed.push(part_index);
    }
    (date, consumed, fused)
}

fn parse_fused_daily_date(token: &str) -> Option<NaiveDate> {
    if token.len() != 8 || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let year = token.get(..4)?.parse::<i32>().ok()?;
    if !(1900..=2099).contains(&year) {
        return None;
    }
    let month = token.get(4..6)?.parse::<u32>().ok()?;
    let day = token.get(6..8)?.parse::<u32>().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

pub(crate) fn month_from_name(token: &str) -> Option<u32> {
    match token {
        "JAN" | "JANUARY" => Some(1),
        "FEB" | "FEBRUARY" => Some(2),
        "MAR" | "MARCH" => Some(3),
        "APR" | "APRIL" => Some(4),
        "MAY" => Some(5),
        "JUN" | "JUNE" => Some(6),
        "JUL" | "JULY" => Some(7),
        "AUG" | "AUGUST" => Some(8),
        "SEP" | "SEPT" | "SEPTEMBER" => Some(9),
        "OCT" | "OCTOBER" => Some(10),
        "NOV" | "NOVEMBER" => Some(11),
        "DEC" | "DECEMBER" => Some(12),
        _ => None,
    }
}

fn parse_multi_season_bounded_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let scope = explicit_season_scope_after(tokens, index)?;
    if !scope.is_series_pack || scope.seasons.len() < 2 {
        return None;
    }
    let mut range_index = scope.consumed.iter().max().copied()? + 1;
    if tokens
        .get(range_index)
        .is_some_and(|token| token.normalized == "COMPLETE")
    {
        range_index += 1;
    }
    if tokens
        .get(range_index)
        .is_some_and(|token| token.normalized.starts_with('E'))
    {
        let (_, episodes, last_token) =
            // The explicit multi-season scope before the range rules out a
            // numeric episode title, so a spaced bare endpoint is a range end.
            parse_hyphenated_standard_episode_range_at(tokens, range_index, true)?;
        return (episodes.len() > 1).then(|| RangePackParse {
            season: None,
            range_start: *episodes.first().expect("non-empty range"),
            range_end: *episodes.last().expect("non-empty range"),
            consumed: (index..=last_token).collect(),
        });
    }
    let mut range = parse_direct_bounded_global_range_at(tokens, range_index)?;
    let last_range_token = range.consumed.iter().max().copied()?;
    range.season = None;
    range.consumed = (index..=last_range_token).collect();
    Some(range)
}

fn parse_standard_episode_range_pack_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    if let Some((season, episode_numbers)) =
        parse_standard_episode_token(tokens.get(index)?.normalized.as_str())
        && episode_numbers.len() > 1
        // `S03E08E17`: glued episode markers name each episode; only a run
        // with no gap is a range.
        && (episode_numbers.windows(2).all(|pair| pair[1] == pair[0] + 1))
    {
        return Some(RangePackParse {
            season,
            range_start: *episode_numbers.first()?,
            range_end: *episode_numbers.last()?,
            consumed: vec![index],
        });
    }
    if let Some((season, episode_numbers, last_token)) =
        parse_hyphenated_standard_episode_range_at(tokens, index, false)
        && episode_numbers.len() > 1
        && !(last_token == index
            && parse_standard_episode_token(tokens[index].normalized.as_str())
                .is_some_and(|(_, listed)| listed.windows(2).any(|pair| pair[1] != pair[0] + 1)))
    {
        return Some(RangePackParse {
            season,
            range_start: *episode_numbers.first()?,
            range_end: *episode_numbers.last()?,
            consumed: (index..=last_token).collect(),
        });
    }
    None
}

/// Under the convention path, spans that are never episode ranges: two
/// four-digit years (`2024-2025`), a bracketed day.month (`[06.08]`), and an
/// absurd span (`2025-20256`).
pub(crate) fn implausible_range(tokens: &[Token], index: usize, start: u32, end: u32) -> bool {
    let (Some(first), Some(second)) = (tokens.get(index), tokens.get(index + 1)) else {
        return false;
    };
    let four = |token: &Token| {
        token.normalized.len() == 4 && token.normalized.bytes().all(|b| b.is_ascii_digit())
    };
    let year_span = four(first)
        && four(second)
        && (1900..=2100).contains(&start)
        && (1900..=2100).contains(&end);
    let short = |token: &Token| (1..=2).contains(&token.normalized.len());
    // The bracket holds only the day.month: `[06.08]`, `(01.10]`.
    let day_month = second.separator_before == SeparatorKind::Dot
        && !second.separator_before_has_space
        && matches!(
            first.separator_before,
            SeparatorKind::OpenBracket | SeparatorKind::OpenParen
        )
        && matches!(
            second.separator_after,
            SeparatorKind::CloseBracket | SeparatorKind::CloseParen
        )
        && short(first)
        && short(second)
        && (1..=31).contains(&start)
        && (1..=12).contains(&end);
    let absurd = end >= 10_000 || end - start > 2_000;
    // `Title 0 - 01`: an end padded wider than its start is the episode
    // after a number in the title, not the close of a range.
    let padded_end = second.normalized.len() > first.normalized.len()
        && second.normalized.starts_with('0')
        && second.normalized.bytes().all(|b| b.is_ascii_digit());
    year_span || day_month || absurd || padded_end
}

fn parse_range_pack_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let start = parse_numeric_token(tokens.get(index)?.normalized.as_str())?;
    // A range end may carry an appended extra (`1-12+OVA`): the range is the
    // number before the `+`.
    let end_text = tokens.get(index + 1)?.normalized.as_str();
    let end = parse_numeric_token(end_text).or_else(|| {
        let (number, extra) = end_text.split_once('+')?;
        (!extra.is_empty() && lattice::range_extra_word(extra)).then_some(())?;
        parse_numeric_token(number)
    })?;
    if is_unlabeled_parenthetical_season_annotation(tokens, index) {
        return None;
    }
    let separator = tokens.get(index + 1)?.separator_before;
    let same_group = tokens.get(index)?.group_id.is_some()
        && tokens.get(index)?.group_id == tokens.get(index + 1)?.group_id;
    if (separator == SeparatorKind::Hyphen || same_group)
        && end > start
        && !implausible_range(tokens, index, start, end)
    {
        return Some(RangePackParse {
            season: following_bounded_season_annotation(tokens, index + 1),
            range_start: start,
            range_end: end,
            consumed: vec![index, index + 1],
        });
    }
    None
}

/// A trailing season marker is only a coordinate when it immediately follows
/// a numeric range and is itself followed by a collection marker.
fn following_bounded_season_annotation(tokens: &[Token], range_end: usize) -> Option<u32> {
    let season_at = |index: usize| {
        let token = tokens.get(index)?.normalized.as_str();
        let season = if token == "SEASON" {
            parse_numeric_token(tokens.get(index + 1)?.normalized.as_str())?
        } else {
            parse_season_token(token)?
        };
        valid_explicit_season(season).then_some(season)
    };
    if tokens
        .get(range_end + 2)
        .is_some_and(|token| matches!(token.normalized.as_str(), "BATCH" | "COMPLETE"))
        && let Some(season) = season_at(range_end + 1)
    {
        return Some(season);
    }
    let marker_count = match (
        tokens
            .get(range_end + 1)
            .map(|token| token.normalized.as_str()),
        tokens
            .get(range_end + 2)
            .map(|token| token.normalized.as_str()),
    ) {
        (Some("COMPLETE"), Some("BATCH")) => 2,
        (Some("COMPLETE"), _) => 1,
        _ => return None,
    };
    season_at(range_end + marker_count + 1)
}

/// Recognize fused localized collection labels such as `01-13TV全集`. The
/// exact collection suffix and ordinary episode-width endpoints prevent title
/// punctuation or arbitrary mixed-script numbers from becoming coverage.
fn parse_localized_collection_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let token = tokens.get(index)?.normalized.as_str();
    let (start_digits, tail, last_token) = if let Some((start, tail)) = token.split_once('-') {
        (start, tail, index)
    } else {
        let next = tokens.get(index + 1)?;
        (next.separator_before == SeparatorKind::Hyphen)
            .then(|| (token, next.normalized.as_str(), index + 1))?
    };
    if !(1..=3).contains(&start_digits.len())
        || !start_digits.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let end_len = tail.bytes().take_while(u8::is_ascii_digit).count();
    let end_digits = tail.get(..end_len)?;
    let suffix = tail.get(end_len..)?;
    let collection_suffix = ["TV全集", "全集"].iter().any(|marker| {
        suffix == *marker
            || suffix
                .strip_prefix(marker)
                .is_some_and(|extras| extras.starts_with('+') && extras.len() > 1)
    });
    if !(1..=3).contains(&end_digits.len()) || !collection_suffix {
        return None;
    }
    let range_start = parse_numeric_token(start_digits)?;
    let range_end = parse_numeric_token(end_digits)?;
    (range_end > range_start).then_some(RangePackParse {
        season: following_bounded_season_annotation(tokens, last_token),
        range_start,
        range_end,
        consumed: (index..=last_token).collect(),
    })
}

fn is_unlabeled_parenthetical_season_annotation(tokens: &[Token], index: usize) -> bool {
    let Some(start_token) = tokens.get(index) else {
        return false;
    };
    if start_token.separator_before != SeparatorKind::OpenParen {
        return false;
    }
    if index
        .checked_sub(1)
        .and_then(|previous| tokens.get(previous))
        .is_some_and(|token| is_episode_label_marker(token.normalized.as_str()))
    {
        return false;
    }
    let start = index.saturating_sub(4);
    (start..index).rev().any(|candidate_index| {
        tokens
            .get(candidate_index)
            .is_some_and(|_| parse_season_marker_at(tokens, candidate_index).is_some())
    })
}

fn parse_labeled_range_pack_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let token = tokens.get(index)?.normalized.as_str();
    if !matches!(token, "EP" | "EPS" | "EPISODE" | "EPISODES") {
        return None;
    }
    let mut range = parse_range_pack_at(tokens, index + 1)?;
    range.season = preceding_season_hint(tokens, index);
    range.consumed = [vec![index], range.consumed].concat();
    Some(range)
}

/// A parenthesized numeric span immediately following an explicit season is a
/// season-relative batch (`S3 (01-12)`), not a full-season marker. Limit the
/// endpoints to ordinary episode-width numbers so years and dimensions cannot
/// become coverage claims.
fn parse_parenthetical_season_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    let season = parse_season_marker_at(tokens, index)?;
    let start = if tokens
        .get(index)
        .is_some_and(|token| token.normalized == "SEASON")
    {
        index + 2
    } else {
        index + 1
    };
    let start = if tokens
        .get(start)
        .is_some_and(|token| token.normalized == "SHORTS")
    {
        start + 1
    } else {
        start
    };
    let range_start_token = tokens.get(start)?;
    if range_start_token.separator_before != SeparatorKind::OpenParen
        || !(1..=3).contains(&range_start_token.normalized.len())
    {
        return None;
    }
    let range_start = parse_numeric_token(range_start_token.normalized.as_str())?;
    let range_end_token = tokens.get(start + 1)?;
    if range_end_token.separator_before != SeparatorKind::Hyphen
        || !(1..=3).contains(&range_end_token.normalized.len())
    {
        return None;
    }
    let range_end = parse_numeric_token(range_end_token.normalized.as_str())?;
    (range_end > range_start).then(|| {
        let mut consumed = vec![index, start, start + 1];
        if tokens
            .get(index)
            .is_some_and(|token| token.normalized == "SEASON")
        {
            consumed.push(index + 1);
        }
        RangePackParse {
            season: Some(season),
            range_start,
            range_end,
            consumed,
        }
    })
}

fn parse_batch_season_range_at(tokens: &[Token], index: usize) -> Option<RangePackParse> {
    season_scoped_range_after(tokens, index).filter(|_| has_batch_marker_around(tokens, index))
}

fn preceding_season_hint(tokens: &[Token], index: usize) -> Option<u32> {
    let start = index.saturating_sub(16);
    (start..index).rev().find_map(|candidate_index| {
        let token = tokens.get(candidate_index)?;
        if token.normalized == "SEASON" {
            return parse_numeric_token(tokens.get(candidate_index + 1)?.normalized.as_str());
        }
        parse_season_token(token.normalized.as_str())
    })
}

fn has_batch_marker_around(tokens: &[Token], index: usize) -> bool {
    let start = index.saturating_sub(4);
    let end = (index + 4).min(tokens.len().saturating_sub(1));
    tokens[start..=end]
        .iter()
        .any(|token| matches!(token.normalized.as_str(), "COMPLETE" | "BATCH"))
}

/// Is the token at `index` a four-digit year alone in its own parentheses,
/// right after the title text (`Kettle Chan (1992) - S06E28 - 241 - ...`)?
///
/// Sonarr, Plex and Jellyfin all disambiguate a series by writing its premiere
/// year in that slot, so the number there is never an absolute episode number.
/// Reading it as one drops the file's real coordinates — the standard episode
/// token and the absolute-number slot that follow — and leaves an identity no
/// catalog lookup can place.
fn is_parenthesized_title_year(tokens: &[Token], index: usize) -> bool {
    let Some(token) = tokens.get(index) else {
        return false;
    };
    if token.separator_before != SeparatorKind::OpenParen {
        return false;
    }
    if parse_year(token.normalized.as_str()).is_none() {
        return false;
    }
    let Some(group_id) = token.group_id else {
        return false;
    };
    // The year stands alone in its parentheses; `(1992 Remaster)` is not a
    // bare year slot and stays on the existing path.
    if tokens
        .iter()
        .filter(|candidate| candidate.group_id == Some(group_id))
        .count()
        != 1
    {
        return false;
    }
    // Something title-like precedes it, so the parentheses qualify a name
    // rather than open the release string.
    tokens[..index].iter().any(is_title_like_token)
}

fn parse_anime_absolute_at(
    tokens: &[Token],
    index: usize,
    context: &ContextIndex,
) -> Option<(Vec<u32>, Option<u32>)> {
    if parse_range_pack_at(tokens, index).is_some() {
        return None;
    }
    if tokens
        .get(index)
        .is_some_and(|token| token.separator_before == SeparatorKind::Hyphen)
        && tokens
            .get(index.saturating_sub(1))
            .is_some_and(|token| parse_numeric_token(token.normalized.as_str()).is_some())
        && !previous_numeric_token_is_context_title(tokens, index, context)
    {
        return None;
    }
    if tokens
        .get(index.saturating_sub(1))
        .is_some_and(|token| parse_numeric_token(token.normalized.as_str()).is_some())
        && tokens.get(index).and_then(|token| token.group_id).is_some()
        && tokens.get(index).and_then(|token| token.group_id)
            == tokens
                .get(index.saturating_sub(1))
                .and_then(|token| token.group_id)
    {
        return None;
    }
    if tokens
        .get(index + 1)
        .is_some_and(|token| token.separator_before == SeparatorKind::Hyphen)
        && tokens
            .get(index + 1)
            .is_some_and(|token| parse_numeric_token(token.normalized.as_str()).is_some())
    {
        return None;
    }
    if tokens
        .get(index)
        .is_some_and(|token| token.separator_before == SeparatorKind::Hyphen)
        && tokens
            .get(index.saturating_sub(1))
            .is_some_and(|token| parse_season_token(token.normalized.as_str()).is_some())
    {
        return None;
    }
    if index >= 1
        && tokens
            .get(index - 1)
            .is_some_and(|token| parse_season_token(token.normalized.as_str()).is_some())
        && dot_split_episode_after_season(tokens, index).is_some()
    {
        return None;
    }
    if tokens
        .get(index.saturating_sub(1))
        .is_some_and(|token| token.normalized == "SEASON")
    {
        return None;
    }
    // `(сезон 1, частина 2)`: the numbers after a Cyrillic season or part
    // word are the season and the part, unless an episode word follows.
    if index.checked_sub(1).is_some_and(|previous| {
        matches!(
            tokens[previous].normalized.as_str(),
            "СЕЗОН" | "ЧАСТИНА" | "ЧАСТЬ"
        )
    }) && !tokens.get(index + 1).is_some_and(|next| {
        matches!(
            next.normalized.as_str(),
            "СЕРИЯ" | "СЕРІЯ" | "СЕРИИ" | "СЕРІЇ" | "ВЫПУСК" | "ЭПИЗОД" | "ЕПІЗОД"
        )
    }) {
        return None;
    }
    if is_parenthesized_title_year(tokens, index) {
        return None;
    }
    let token = tokens.get(index)?.normalized.as_str();
    if let Some(number) = parse_numeric_token(token) {
        let is_anime_cued = tokens.first().is_some_and(|token| token.group_id.is_some())
            || tokens
                .iter()
                .any(|candidate| candidate.normalized == "ANIME")
            || context.facet_hint == ContextFacetHint::Anime;
        let contextual_match = contains_sorted(&context.absolute_numbers, &number);
        if (is_anime_cued || contextual_match)
            && number <= 2000
            && (contextual_match || absolute_companion_allowed(tokens, index, number, context))
        {
            return Some((vec![number], None));
        }
    }
    if let Some((number, version)) = split_episode_revision(token)
        .and_then(|(number, version)| Some((parse_numeric_token(number)?, version)))
    {
        return Some((vec![number], Some(version)));
    }
    None
}

fn previous_numeric_token_is_context_title(
    tokens: &[Token],
    index: usize,
    context: &ContextIndex,
) -> bool {
    let Some(previous_index) = index.checked_sub(1) else {
        return false;
    };
    let Some(previous) = tokens.get(previous_index) else {
        return false;
    };
    if parse_numeric_token(previous.normalized.as_str()).is_none() {
        return false;
    }
    // The whole name has to stand right before the number: a name that only
    // shares its closing number says nothing about this one. A longer name
    // also needs a spaced separator: `Name 7-12` is a range of `Name`.
    let spaced = tokens
        .get(index)
        .is_some_and(|token| token.separator_before_has_space);
    context.aliases.iter().any(|alias| {
        !alias.tokens.is_empty()
            && (spaced || alias.tokens.len() == 1)
            && index
                .checked_sub(alias.tokens.len())
                .and_then(|start| tokens.get(start..index))
                .is_some_and(|written| {
                    written
                        .iter()
                        .map(|token| &token.normalized)
                        .eq(alias.tokens.iter())
                })
    })
}

#[cfg(test)]
mod number_ending_name_tests {
    use super::*;

    fn number_at(raw: &str, index: usize, name: &str) -> Option<(Vec<u32>, Option<u32>)> {
        let context = build_context_index(&ReleaseParseContext {
            facet_hint: ContextFacetHint::Anime,
            title: crate::ContextTitle {
                name: name.to_string(),
            },
            aliases: Vec::new(),
            known_years: Vec::new(),
            imdb_ids: Vec::new(),
            episodes: Vec::new(),
        });
        parse_anime_absolute_at(&crate::lex::lex_lossless(raw).tokens, index, &context)
    }

    #[test]
    fn the_number_after_a_whole_known_name_is_the_episode() {
        for (raw, index, name) in [
            ("1978 - 01 [1080p]", 1, "1978"),
            ("Harbor 1978 - 01 [1080p]", 2, "Harbor 1978"),
            ("Harbor Watch 1978 - 01 [1080p]", 3, "Harbor Watch 1978"),
            ("Harbor Watch 0080 - 01 [1080p]", 3, "Harbor Watch 0080"),
        ] {
            assert_eq!(number_at(raw, index, name), Some((vec![1], None)), "{raw}");
            // The number of the name itself is no episode.
            assert_eq!(number_at(raw, index - 1, name), None, "{raw}");
        }
    }

    /// A tight hyphen after a number is a range, even when the number also
    /// closes a longer known name. A name that is only a number has no such
    /// shorter reading.
    #[test]
    fn a_tight_range_after_a_known_name_stays_a_range() {
        let absolutes = |raw: &str, name: &str, alias: Option<&str>| {
            crate::best_parse_for_target(
                raw,
                &ReleaseParseContext {
                    facet_hint: ContextFacetHint::Anime,
                    title: crate::ContextTitle {
                        name: name.to_string(),
                    },
                    aliases: alias
                        .into_iter()
                        .map(|name| crate::ContextAlias {
                            name: name.to_string(),
                            season: None,
                        })
                        .collect(),
                    known_years: Vec::new(),
                    imdb_ids: Vec::new(),
                    episodes: Vec::new(),
                },
            )
            .episode
            .expect(raw)
            .absolute_episode_numbers
        };
        let alias = Some("Harbor Watch 7");
        for raw in ["Harbor Watch 7-12", "[Grp] Harbor Watch 7-12 [1080p]"] {
            assert_eq!(
                absolutes(raw, "Harbor Watch", alias),
                vec![7, 8, 9, 10, 11, 12],
                "{raw}"
            );
        }
        assert_eq!(
            absolutes("Harbor Watch 7 - 12", "Harbor Watch", alias),
            vec![12]
        );
        assert_eq!(absolutes("1978-01 [1080p]", "1978", None), vec![1]);
    }

    #[test]
    fn a_number_after_another_name_stays_unread() {
        let raw = "Harbor Watch 1978 - 01 [1080p]";
        for name in [
            "Copper Lantern",
            "Harbor Watch",
            "Tower Watch 1978",
            "The Harbor Watch 1978",
            "Harbor Watch 1979",
        ] {
            assert_eq!(number_at(raw, 3, name), None, "{name}");
        }
    }
}

pub(crate) fn parse_special_kind(token: &str) -> Option<ParsedSpecialKind> {
    match token {
        "OVA" => Some(ParsedSpecialKind::Ova),
        "OAD" => Some(ParsedSpecialKind::Oad),
        "NCOP" => Some(ParsedSpecialKind::Ncop),
        "NCED" => Some(ParsedSpecialKind::Nced),
        "SPECIAL" => Some(ParsedSpecialKind::Special),
        "EXTRA" => Some(ParsedSpecialKind::Extra),
        _ => None,
    }
}

fn parse_resolution_quality_token(token: &str) -> Option<String> {
    const COMMON_RESOLUTIONS: &[u32] = &[
        240, 360, 480, 540, 576, 720, 864, 900, 960, 1080, 1200, 1440, 1600, 2160, 2880, 4320, 8640,
    ];
    let suffix = token
        .strip_suffix('P')
        .map(|value| (value, 'p'))
        .or_else(|| token.strip_suffix('I').map(|value| (value, 'i')))?;
    let (digits, scan_type) = suffix;
    if !(3..=4).contains(&digits.len()) || !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let resolution = digits.parse::<u32>().ok()?;
    COMMON_RESOLUTIONS
        .contains(&resolution)
        .then(|| format!("{resolution}{scan_type}"))
}

fn parse_external_id_at(tokens: &[Token], index: usize) -> Option<(ParsedExternalId, TokenRange)> {
    let token = tokens.get(index)?.normalized.as_str();
    if let Some(external_id) = parse_external_id_token(token) {
        return Some((
            external_id,
            TokenRange {
                start_token: index,
                end_token: index + 1,
            },
        ));
    }

    let source = external_id_source_from_label(token)?;
    let next = tokens.get(index + 1)?;
    let value = external_id_value_for_source(source, next.normalized.as_str())?;
    Some((
        ParsedExternalId { source, value },
        TokenRange {
            start_token: index,
            end_token: index + 2,
        },
    ))
}

fn parse_external_id_token(token: &str) -> Option<ParsedExternalId> {
    // A bare `tt` id is seven to nine digits (`tt0111161`); `-TT54` is a group.
    if let Some(value) = parse_imdb_id(token).filter(|v| (9..=11).contains(&v.len())) {
        return Some(ParsedExternalId {
            source: ExternalIdSource::Imdb,
            value,
        });
    }
    for source in [ExternalIdSource::Tmdb, ExternalIdSource::Tvdb] {
        let source_label = source.as_str().to_ascii_uppercase();
        for prefix in [source_label.clone(), format!("{source_label}ID")] {
            let Some(value) = token.strip_prefix(prefix.as_str()) else {
                continue;
            };
            if !value.is_empty() && value.chars().all(|ch| ch.is_ascii_digit()) {
                return Some(ParsedExternalId {
                    source,
                    value: value.to_string(),
                });
            }
        }
    }
    None
}

fn is_external_id_label(token: &str) -> bool {
    external_id_source_from_label(token).is_some()
}

fn external_id_source_from_label(token: &str) -> Option<ExternalIdSource> {
    match token {
        "IMDB" | "IMDBID" => Some(ExternalIdSource::Imdb),
        "TMDB" | "TMDBID" => Some(ExternalIdSource::Tmdb),
        "TVDB" | "TVDBID" => Some(ExternalIdSource::Tvdb),
        _ => None,
    }
}

fn external_id_value_for_source(source: ExternalIdSource, token: &str) -> Option<String> {
    match source {
        ExternalIdSource::Imdb => parse_imdb_id(token).or_else(|| {
            token
                .chars()
                .all(|ch| ch.is_ascii_digit())
                .then(|| format!("tt{token}"))
        }),
        ExternalIdSource::Tmdb | ExternalIdSource::Tvdb => (!token.is_empty()
            && token.chars().all(|ch| ch.is_ascii_digit()))
        .then(|| token.to_string()),
        ExternalIdSource::AniDb
        | ExternalIdSource::AniDbEpisode
        | ExternalIdSource::AniList
        | ExternalIdSource::Mal => None,
    }
}

fn push_unique_external_id(ids: &mut Vec<ParsedExternalId>, id: ParsedExternalId) {
    if !ids.iter().any(|existing| {
        existing.source == id.source && existing.value.eq_ignore_ascii_case(&id.value)
    }) {
        ids.push(id);
    }
}

fn parse_imdb_id(token: &str) -> Option<String> {
    let stripped = token.strip_prefix("TT")?;
    (!stripped.is_empty() && stripped.chars().all(|ch| ch.is_ascii_digit()))
        .then(|| format!("tt{stripped}"))
}

fn parse_year(token: &str) -> Option<i32> {
    let year = token.parse::<i32>().ok()?;
    (1900..=2099).contains(&year).then_some(year)
}

pub(crate) fn parse_numeric_token_pub(token: &str) -> Option<u32> {
    parse_numeric_token(token)
}

fn parse_numeric_token(token: &str) -> Option<u32> {
    (!token.is_empty() && token.chars().all(|ch| ch.is_ascii_digit()))
        .then(|| token.parse::<u32>().ok())
        .flatten()
}

fn is_checksum(token: &str) -> bool {
    token.len() == 8 && token.chars().all(|ch| ch.is_ascii_hexdigit())
}

fn normalize_channels(raw: &str) -> String {
    match raw {
        "20" => "2.0".to_string(),
        "51" => "5.1".to_string(),
        "71" => "7.1".to_string(),
        "2CH" => "2.0".to_string(),
        _ => raw.to_string(),
    }
}

fn coalesce_source(tokens: &[Token], index: usize) -> String {
    let Some(token) = tokens.get(index) else {
        return String::new();
    };
    if let Some(next) = tokens.get(index + 1).filter(|candidate| {
        token.normalized == "WEB"
            && candidate.separator_before == SeparatorKind::Hyphen
            && matches!(candidate.normalized.as_str(), "DL" | "RIP")
    }) {
        return format!("WEB-{}", next.raw);
    }
    if token.normalized == "WEB" {
        return "WEB-DL".to_string();
    }
    if token.normalized == "DVD" {
        return "DVD".to_string();
    }
    if let Some(normalized) = normalize_source_token(token.normalized.as_str()) {
        return normalized.to_string();
    }
    token.raw.clone()
}

/// Display name for a token that already holds the streaming-service role.
fn normalize_streaming_service(token: &str) -> Option<&'static str> {
    crate::trash_guides::normalize_streaming_service_alias(token)
}

/// Service detection for callers that see one token and no neighbors.
///
/// Restricted to standalone aliases: a WEB-adjacent alias such as `NOW` or `RED`
/// cannot be resolved without the neighbor, and guessing that it names a service
/// would let a common title word flip a structural predicate.
fn normalize_standalone_streaming_service(token: &str) -> Option<&'static str> {
    crate::trash_guides::normalize_streaming_service_alias_standalone(token)
}

/// Service detection at the role-assignment site, which has the next token.
fn normalize_streaming_service_with_neighbor(
    token: &str,
    next: Option<&Token>,
) -> Option<&'static str> {
    let web_adjacent = next.is_some_and(|next| is_web_marker_token(next.normalized.as_str()));
    crate::trash_guides::normalize_streaming_service_alias_in_context(token, web_adjacent)
}

/// The WEB markers upstream's adjacency patterns accept. Bare `WEB` counts:
/// their shape is `token[ ._-]web[ ._-]?(dl|rip)?`, where the suffix is optional.
fn is_web_marker_token(normalized: &str) -> bool {
    matches!(normalized, "WEB" | "WEBDL" | "WEBRIP")
}

fn detect_compound_metadata(token: &str) -> CompoundMetadata {
    let mut metadata = CompoundMetadata {
        quality: detect_compound_quality(token),
        ..Default::default()
    };

    if contains_any(token, &["WEBRIP", "WEBRI"]) {
        metadata.source = Some("WEBRip");
    } else if token.starts_with("WEB") {
        // Prefix, not substring: "COBWEB"-style title words must not read as
        // WEB-DL sources.
        metadata.source = Some("WEB-DL");
    } else if contains_any(token, &["BDMV", "BDISO", "BRDISK"]) {
        metadata.source = Some("BRDISK");
    } else if contains_any(token, &["BLURAY", "BDREMUX", "BDRIO", "BDRIP", "BRRIP"])
        || matches!(token, "BLU" | "BD" | "JPBD")
        // `BD+Bonus`: a '+'-joined tag list that names the Blu-ray source.
        || (token.contains('+')
            && token.split('+').any(|part| matches!(part, "BD" | "JPBD")))
    {
        metadata.source = Some("BluRay");
    } else if has_part(token, "HDTV") {
        metadata.source = Some("HDTV");
    } else if token == "CAM"
        || token.starts_with("CAMRIP")
        || token.starts_with("HDCAM")
        || token.starts_with("HQCAM")
    {
        // Bare "CAM" must match exactly: it is a substring of ordinary title
        // words ("BECAME", "CAMERA", "CAMP") that flow through metadata
        // consumption after an episode identity. The longer forms are
        // unambiguous and may be fused with other metadata.
        metadata.source = Some("CAM");
    } else if has_part(token, "TELESYNC") || token == "TS" {
        metadata.source = Some("TELESYNC");
    } else if has_part(token, "TELECINE") || token == "TC" {
        metadata.source = Some("TELECINE");
    } else if has_part(token, "DVDSCR") {
        metadata.source = Some("DVDSCR");
    } else if has_part(token, "WORKPRINT") {
        metadata.source = Some("WORKPRINT");
    } else if has_part(token, "DVDRIP") || token == "DVD" {
        metadata.source = Some("DVD");
    }

    if has_part(token, "H266") || has_part(token, "VVC") {
        metadata.video_codec = Some("VVC");
    } else if has_part(token, "X265") || has_part(token, "H265") || has_part(token, "HEVC") {
        metadata.video_codec = Some("H.265");
    } else if contains_any(token, &["X264", "H264", "AVC1", "AVC"]) {
        metadata.video_codec = Some("H.264");
    } else if has_part(token, "AV1") {
        metadata.video_codec = Some("AV1");
    } else if has_part(token, "VP9") {
        metadata.video_codec = Some("VP9");
    } else if has_part(token, "VC1") {
        metadata.video_codec = Some("VC1");
    } else if has_part(token, "MPEG2") {
        metadata.video_codec = Some("MPEG2");
    } else if has_part(token, "XVID") {
        metadata.video_codec = Some("XVID");
    } else if has_part(token, "DIVX") {
        metadata.video_codec = Some("DIVX");
    }

    if contains_any(token, &["DDP", "DD+"]) {
        metadata.audio_codec = Some("DDP");
    } else if contains_any(token, &["EAC3", "EC3"]) {
        metadata.audio_codec = Some("EAC3");
    } else if contains_any(token, &["AC3", "AC-3"]) {
        metadata.audio_codec = Some("AC3");
    } else if has_part(token, "AAC") {
        metadata.audio_codec = Some("AAC");
    } else if has_part(token, "TRUEHD") {
        metadata.audio_codec = Some("TRUEHD");
    } else if contains_any(token, &["DTSMA", "DTSHDMA"]) {
        metadata.audio_codec = Some("DTSMA");
    } else if contains_any(token, &["DTSX", "DTS-X"]) {
        metadata.audio_codec = Some("DTSX");
    } else if contains_any(token, &["DTSHD", "DTS-HD"]) {
        metadata.audio_codec = Some("DTSHD");
    } else if has_part(token, "DTS") {
        metadata.audio_codec = Some("DTS");
    } else if has_part(token, "FLAC") {
        metadata.audio_codec = Some("FLAC");
    } else if has_part(token, "OPUS") {
        metadata.audio_codec = Some("OPUS");
    } else if has_part(token, "VORBIS") {
        metadata.audio_codec = Some("VORBIS");
    } else if has_part(token, "MP3") {
        metadata.audio_codec = Some("MP3");
    } else if has_part(token, "LPCM") || has_part(token, "PCM") {
        metadata.audio_codec = Some("PCM");
    }

    // These substring probes are deliberately loose ("2019" contains "20") and
    // are only safe because of two invariants elsewhere: role annotation ranks
    // Year (95) and Quality (100) above AudioChannels (88), so digit-bearing
    // year/resolution tokens never take the channels role, and
    // `consume_unit_metadata` only accepts an AudioChannels role when
    // `audio_channel_has_audio_context` sees an audio codec within 3 tokens.
    // Tighten those guards before loosening anything here.
    if has_part(token, "71") || has_part(token, "7CH") || has_part(token, "8CH") {
        metadata.audio_channels = Some("7.1");
    } else if has_part(token, "51") || has_part(token, "6CH") {
        metadata.audio_channels = Some("5.1");
    } else if has_part(token, "20") || has_part(token, "2CH") {
        metadata.audio_channels = Some("2.0");
    }

    metadata
}

const COMPOUND_RESOLUTIONS: [u32; 12] = [
    8640, 4320, 2160, 1440, 1080, 864, 720, 576, 540, 480, 360, 240,
];

/// [`COMPOUND_RESOLUTIONS`] as written, in the same order.
const COMPOUND_RESOLUTION_TEXT: [(&str, u32); 12] = [
    ("8640", 8640),
    ("4320", 4320),
    ("2160", 2160),
    ("1440", 1440),
    ("1080", 1080),
    ("864", 864),
    ("720", 720),
    ("576", 576),
    ("540", 540),
    ("480", 480),
    ("360", 360),
    ("240", 240),
];

fn detect_compound_quality(token: &str) -> Option<String> {
    parse_resolution_quality_token(token)
        .or_else(|| dimension_resolution_quality(token))
        .or_else(|| {
            // `720P+1080P`, `480P+1080P`: the first resolution written.
            COMPOUND_RESOLUTION_TEXT
                .into_iter()
                .filter_map(|(text, resolution)| find_part(token, text).map(|at| (at, resolution)))
                .min_by_key(|(at, resolution)| (*at, std::cmp::Reverse(*resolution)))
                .map(|(_, resolution)| format!("{resolution}p"))
        })
}

/// `1440x1080` is 1080 lines: a `WIDTHxHEIGHT` token is its height.
fn dimension_resolution_quality(token: &str) -> Option<String> {
    let (dimensions, scan_type) = match token.strip_suffix('I') {
        Some(dimensions) => (dimensions, 'i'),
        None => (token.strip_suffix('P').unwrap_or(token), 'p'),
    };
    let (_, height) = dimensions.split_once('X')?;
    let height = height.parse::<u32>().ok()?;
    (is_resolution_dimension(dimensions) && COMPOUND_RESOLUTIONS.contains(&height))
        .then(|| format!("{height}{scan_type}"))
}

fn contains_any(token: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| has_part(token, needle))
}

/// `token.contains(needle)` for the short tokens metadata detection reads: a
/// direct byte comparison, without setting up a substring searcher per call.
fn has_part(token: &str, needle: &str) -> bool {
    find_part(token, needle).is_some()
}

/// `token.find(needle)` by direct byte comparison, as [`has_part`].
fn find_part(token: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    token
        .as_bytes()
        .windows(needle.len())
        .position(|window| window == needle.as_bytes())
}

fn normalize_source_token(token: &str) -> Option<&'static str> {
    match token {
        "WEB" | "WEBDL" => Some("WEB-DL"),
        "WEBRIP" => Some("WEBRip"),
        "BDMV" | "BDISO" | "BRDISK" => Some("BRDISK"),
        "BLURAY" | "BD" | "BDRIP" | "BDRIO" | "BRRIP" | "BDREMUX" | "BLU" | "JPBD" | "BLURAY3D"
        | "BD3D" => Some("BluRay"),
        "DVD" | "DVDRIP" => Some("DVD"),
        "HDTV" => Some("HDTV"),
        "CAM" | "HQCAM" => Some("CAM"),
        "TELESYNC" | "TS" => Some("TELESYNC"),
        "TELECINE" | "TC" => Some("TELECINE"),
        "DVDSCR" => Some("DVDSCR"),
        "WORKPRINT" => Some("WORKPRINT"),
        _ => None,
    }
}

/// `S03E24`, `s2e5`: a season and an episode number written together as one
/// token. A number hyphen-joined after one (`S03E24-25`) ends that marker's
/// range and is no absolute episode.
pub(crate) fn written_season_episode_marker(normalized: &str) -> bool {
    let Some(rest) = normalized.strip_prefix('S') else {
        return false;
    };
    let season_digits = rest.chars().take_while(char::is_ascii_digit).count();
    if !(1..=4).contains(&season_digits) {
        return false;
    }
    let Some(episode) = rest[season_digits..].strip_prefix('E') else {
        return false;
    };
    let episode_digits = episode.chars().take_while(char::is_ascii_digit).count();
    (1..=4).contains(&episode_digits)
}

/// A run whose end the read dropped: `EP 01_51`, `01.~.64`, `1 to 51`,
/// `01 a 12`, and a hyphen chain `286-287-288` read as `286-287`. When the
/// read is one contiguous run that stops at a number followed by a larger one
/// across an underscore, a tilde, `TO` or `A` (or one more hyphen-joined
/// number), and the catalog has episodes through that larger number, the run
/// reaches it.
fn number_run_end(episode: &mut ParsedEpisodeMetadata, tokens: &[Token], context: &ContextIndex) {
    if episode.special_kind.is_some()
        || !episode.special_absolute_episode_numbers.is_empty()
        || episode.full_season
    {
        return;
    }
    let absolute = episode.episode_numbers.is_empty();
    let run = if absolute {
        episode.absolute_episode_numbers.clone()
    } else if episode.absolute_episode_numbers.is_empty() {
        episode.episode_numbers.clone()
    } else {
        return;
    };
    let (Some(&first), Some(&last)) = (run.first(), run.last()) else {
        return;
    };
    if run
        .iter()
        .zip(first..)
        .any(|(number, expected)| *number != expected)
    {
        return;
    }
    let small = |token: &Token| -> Option<u32> {
        (token.normalized.len() <= 4 && token.normalized.bytes().all(|b| b.is_ascii_digit()))
            .then(|| token.normalized.parse().ok())
            .flatten()
    };
    let covers_absolute = |end: u32| {
        context
            .episodes
            .iter()
            .any(|hint| hint.absolute.is_some_and(|number| number >= end))
            || context
                .episodes
                .iter()
                .filter(|hint| hint.season.is_some_and(|s| s >= 1))
                .count() as u32
                >= end
    };
    // `01~13_(367~379)`: the bracketed range right after the run numbers the same episodes
    // absolutely, and the absolute numbers win.
    if absolute && first == 1 {
        let bracketed = (0..tokens.len()).find_map(|index| {
            if small(&tokens[index]) != Some(last) {
                return None;
            }
            let (open, close) = (tokens.get(index + 1)?, tokens.get(index + 2)?);
            let (start, end) = (small(open)?, small(close)?);
            (open.bracket_depth > tokens[index].bracket_depth
                && close.separator_before == SeparatorKind::Hyphen
                && start > last
                && end > start
                && end - start + 1 == run.len() as u32)
                .then_some((start, end))
        });
        if let Some((start, end)) = bracketed {
            if covers_absolute(end) {
                episode.absolute_episode = Some(start);
                episode.absolute_episode_numbers = (start..=end).collect();
                episode.release_type = ParsedEpisodeReleaseType::RangePack;
            }
            return;
        }
    }
    let joiner = |token: &Token| matches!(token.normalized.as_str(), "TO" | "A" | "À");
    let found = (0..tokens.len()).find_map(|index| {
        if small(&tokens[index]) != Some(last) {
            return None;
        }
        let next = tokens.get(index + 1)?;
        let (end, at) = if joiner(next) {
            (tokens.get(index + 2).and_then(small)?, index + 2)
        } else {
            // `Title 1_2 - 01`: a title written with an underscore, not a run.
            // `286-287-288`: a hyphen chain carries on only from a number written in the chain.
            let joined = (next.separator_before == SeparatorKind::Underscore
                && small(next).is_some_and(|end| end >= last + 2))
                || (run.len() == 1 && next.separator_before == SeparatorKind::Other)
                || (run.len() >= 2
                    && next.separator_before == SeparatorKind::Hyphen
                    && tokens[index].separator_before == SeparatorKind::Hyphen
                    && index >= 1
                    && small(&tokens[index - 1]) == Some(last - 1));
            if !joined {
                return None;
            }
            (small(next)?, index + 1)
        };
        (end > last && end - first < 400).then_some((end, at))
    });
    let Some((end, mut at)) = found else {
        return;
    };
    let mut numbers: Vec<u32> = (first..=end).collect();
    // `098 à 144 + 177 à 180`: further written ranges after the first.
    let mut top = end;
    loop {
        let plus = usize::from(
            tokens
                .get(at + 1)
                .is_some_and(|token| token.normalized == "+"),
        );
        let (Some(start), Some(word), Some(stop)) = (
            tokens.get(at + plus + 1).and_then(small),
            tokens.get(at + plus + 2),
            tokens.get(at + plus + 3).and_then(small),
        ) else {
            break;
        };
        if !joiner(word) || start <= top || stop < start || stop - start >= 400 {
            break;
        }
        numbers.extend(start..=stop);
        top = stop;
        at += plus + 3;
    }
    let covered = if absolute {
        covers_absolute(top)
    } else {
        let [season] = episode.season_numbers.as_slice() else {
            return;
        };
        context.episodes.iter().any(|hint| {
            hint.season == Some(*season) && hint.episode.is_some_and(|number| number >= top)
        })
    };
    if !covered {
        return;
    }
    // `OVAs 1 to 4`: a run right after a special word is those specials.
    let special = (0..tokens.len()).find_map(|index| {
        (index >= 1 && small(&tokens[index]) == Some(first)).then(|| {
            let word = tokens[index - 1].normalized.as_str();
            parse_special_kind(word).or_else(|| word.strip_suffix('S').and_then(parse_special_kind))
        })?
    });
    if absolute && let Some(kind) = special {
        episode.special_kind = Some(kind);
        episode.release_type = ParsedEpisodeReleaseType::RangePack;
        if is_ova_kind(kind) {
            // An OVA's own numbers stay on the absolute track.
            episode.absolute_episode = Some(first);
            episode.absolute_episode_numbers = numbers;
        } else {
            episode.absolute_episode = None;
            episode.absolute_episode_numbers = Vec::new();
            episode.special_absolute_episode_numbers = numbers;
        }
        return;
    }
    if absolute {
        // `01_25 T2`: a Portuguese season marker right after the run makes it that season's episodes.
        let season = tokens.get(at + 1).and_then(|token| {
            let body = token.normalized.strip_prefix('T')?;
            ((1..=2).contains(&body.len()) && body.bytes().all(|b| b.is_ascii_digit()))
                .then(|| body.parse::<u32>().ok())
                .flatten()
        });
        if let Some(season) = season
            && numbers.len() == (top - first + 1) as usize
            && context.episodes.iter().any(|hint| {
                hint.season == Some(season) && hint.episode.is_some_and(|number| number >= top)
            })
        {
            episode.absolute_episode = None;
            episode.absolute_episode_numbers = Vec::new();
            episode.season = Some(season);
            episode.season_numbers = vec![season];
            episode.episode_numbers = numbers;
            episode.release_type = ParsedEpisodeReleaseType::MultiEpisode;
            return;
        }
        episode.absolute_episode = Some(first);
        episode.absolute_episode_numbers = numbers;
        episode.release_type = ParsedEpisodeReleaseType::RangePack;
    } else {
        episode.episode_numbers = numbers;
        episode.release_type = ParsedEpisodeReleaseType::MultiEpisode;
    }
}

/// `OVA 01-03`, `OVA - 01~02`: a special number right after a special word
/// that opens a range stands for every special in
/// the range. A single number, or a number away from the word, is left alone.
fn special_range(episode: &mut ParsedEpisodeMetadata, tokens: &[Token]) {
    if episode.special_kind.is_none() {
        return;
    }
    let [first] = episode.special_absolute_episode_numbers.as_slice() else {
        return;
    };
    let first = *first;
    let end = (1..tokens.len()).find_map(|index| {
        let number = parse_numeric_token(tokens[index].normalized.as_str())?;
        let after_word = parse_special_kind(tokens[index - 1].normalized.as_str()).is_some();
        (number == first && after_word)
            .then(|| split_episode_range_end(tokens, index + 1, first))
            .flatten()
            .filter(|end| end - first < 50)
    });
    if let Some(end) = end {
        episode.special_absolute_episode_numbers = (first..=end).collect();
        // A range of specials is a range, like any other.
        episode.release_type = ParsedEpisodeReleaseType::RangePack;
    }
}

/// `Title 3rd season 01 a 12`: a run written right after an ordinal season phrase
/// (`2nd season`, `3rd Season`) is that season's episodes, when the read kept only one
/// of its numbers as an absolute episode and the catalog has the season with that many episodes.
fn ordinal_season_run(
    episode: &mut ParsedEpisodeMetadata,
    tokens: &[Token],
    context: &ContextIndex,
) {
    if episode.absolute_episode_numbers.len() != 1
        || !episode.episode_numbers.is_empty()
        || !episode.season_numbers.is_empty()
        || episode.season.is_some()
        || episode.special_kind.is_some()
        || episode.full_season
    {
        return;
    }
    let read = episode.absolute_episode_numbers[0];
    let small = |token: &Token| -> Option<u32> {
        (token.normalized.len() <= 3 && token.normalized.bytes().all(|b| b.is_ascii_digit()))
            .then(|| token.normalized.parse().ok())
            .flatten()
    };
    // `2 temporada Completo 01_24`: a number before the season word, a complete
    // word, then the run.
    let written = (0..tokens.len().saturating_sub(4)).find_map(|index| {
        let season = small(&tokens[index]).filter(|season| (1..=30).contains(season))?;
        if tokens[index + 1].normalized != "TEMPORADA" {
            return None;
        }
        let mut at = index + 2;
        if matches!(tokens[at].normalized.as_str(), "COMPLETO" | "COMPLETA") {
            at += 1;
        }
        let first = tokens.get(at).and_then(small)?;
        let after = tokens.get(at + 1)?;
        let last = small(after)?;
        let joined = matches!(
            after.separator_before,
            SeparatorKind::Hyphen | SeparatorKind::Underscore
        );
        (joined && first == 1 && first < last && (read == season || read == first || read == last))
            .then_some((season, first, last))
    });
    let found = written.or_else(|| {
        (0..tokens.len().saturating_sub(4)).find_map(|index| {
            let season = parse_ordinal_season_token(tokens[index].normalized.as_str())?;
            if !crate::convention::titles::season_word(tokens[index + 1].normalized.as_str()) {
                return None;
            }
            let first = small(&tokens[index + 2])?;
            let (last, joined) =
                if matches!(tokens[index + 3].normalized.as_str(), "A" | "TO" | "À") {
                    (tokens.get(index + 4).and_then(small)?, true)
                } else {
                    (
                        small(&tokens[index + 3])?,
                        tokens[index + 3].separator_before == SeparatorKind::Hyphen,
                    )
                };
            (joined && first < last && (read == first || read == last))
                .then_some((season, first, last))
        })
    });
    let Some((season, first, last)) = found else {
        return;
    };
    let covered = context.episodes.iter().any(|hint| {
        hint.season == Some(season) && hint.episode.is_some_and(|number| number >= last)
    });
    // A catalog that ends one season before the written one has not caught up; one
    // that lists the season with fewer episodes disagrees with the name.
    let listed = context
        .episodes
        .iter()
        .any(|hint| hint.season == Some(season));
    let next = season >= 2
        && context
            .episodes
            .iter()
            .any(|hint| hint.season == Some(season - 1))
        && !context
            .episodes
            .iter()
            .any(|hint| hint.season.is_some_and(|s| s > season));
    if !covered && (listed || !next) {
        return;
    }
    episode.absolute_episode = None;
    episode.absolute_episode_numbers = Vec::new();
    episode.season = Some(season);
    episode.season_numbers = vec![season];
    episode.episode_numbers = (first..=last).collect();
    episode.release_type = ParsedEpisodeReleaseType::MultiEpisode;
}

/// `Title 壹+贰 全50话`: seasons written as CJK numerals joined by `+` are those
/// seasons when the name states an episode count (`全50话`) equal to their
/// catalog episodes together. The read must hold no season, episode or special,
/// and at most that count as its one absolute number.
fn cjk_numeral_season_list(
    episode: &mut ParsedEpisodeMetadata,
    tokens: &[Token],
    context: &ContextIndex,
) {
    if episode.season.is_some()
        || !episode.season_numbers.is_empty()
        || !episode.episode_numbers.is_empty()
        || episode.special_kind.is_some()
        || !episode.special_absolute_episode_numbers.is_empty()
        || episode.absolute_episode_numbers.len() > 1
    {
        return;
    }
    let numeral = |c: char| {
        [
            "一二三四五六七八九",
            "壹贰叁肆伍陆柒捌玖",
            "壹貳參肆伍陸柒捌玖",
        ]
        .iter()
        .find_map(|set| set.chars().position(|d| d == c))
        .map(|p| p as u32 + 1)
    };
    let listed = tokens.iter().find_map(|token| {
        let parts: Vec<&str> = token.normalized.split('+').collect();
        if parts.len() < 2 {
            return None;
        }
        let seasons: Vec<u32> = parts
            .iter()
            .map(|part| {
                let mut chars = part.chars();
                let c = chars.next()?;
                chars.next().is_none().then(|| numeral(c)).flatten()
            })
            .collect::<Option<_>>()?;
        seasons.windows(2).all(|w| w[0] < w[1]).then_some(seasons)
    });
    let Some(listed) = listed else {
        return;
    };
    let stated = tokens.iter().find_map(|token| {
        let rest = token.normalized.strip_prefix('全')?;
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        matches!(rest[digits..].chars().next(), Some('話' | '话' | '集'))
            .then(|| rest[..digits].parse::<u32>().ok())
            .flatten()
    });
    let Some(stated) = stated else {
        return;
    };
    if episode
        .absolute_episode_numbers
        .first()
        .is_some_and(|n| *n != stated)
    {
        return;
    }
    let mut total = 0;
    for season in &listed {
        let mut numbers: Vec<u32> = context
            .episodes
            .iter()
            .filter(|hint| hint.season == Some(*season))
            .filter_map(|hint| hint.episode)
            .collect();
        numbers.sort_unstable();
        numbers.dedup();
        if numbers.is_empty() {
            return;
        }
        total += numbers.len() as u32;
    }
    if total != stated {
        return;
    }
    episode.absolute_episode = None;
    episode.absolute_episode_numbers = Vec::new();
    episode.season = None;
    episode.season_numbers = listed;
    episode.full_season = true;
    episode.is_multi_season = true;
    episode.release_type = ParsedEpisodeReleaseType::SeasonPack;
}

fn is_ova_kind(kind: ParsedSpecialKind) -> bool {
    matches!(kind, ParsedSpecialKind::Ova | ParsedSpecialKind::Oad)
}

/// `Title OVA 01-03`, `Title OVA - 08`, `Title - 13 [OVA]`: the number written right
/// beside an OVA marker is that OVA's own episode number. It is read on the absolute
/// track, and the marker stays as the special kind. A special without a number beside
/// its marker (a year, a title number) is left alone.
fn ova_number_absolute(episode: &mut ParsedEpisodeMetadata, tokens: &[Token]) {
    if !episode.special_kind.is_some_and(is_ova_kind)
        || !episode.absolute_episode_numbers.is_empty()
        || !episode.episode_numbers.is_empty()
    {
        return;
    }
    let ova = |token: &Token| {
        let word = token.normalized.as_str();
        parse_special_kind(word)
            .or_else(|| word.strip_suffix('S').and_then(parse_special_kind))
            .is_some_and(is_ova_kind)
    };
    // `[1995-1997][OVA 01-04Fin]`: the year span is a date; the numbers after the marker are the OVA's.
    if !episode.special_absolute_episode_numbers.is_empty()
        && episode
            .special_absolute_episode_numbers
            .iter()
            .all(|number| *number >= 1900)
    {
        let lead = |token: &Token| -> Option<u32> {
            let norm = token.normalized.as_str();
            let digits = norm.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            ((1..=3).contains(&digits.len())
                && digits.bytes().all(|b| b.is_ascii_digit())
                && matches!(&norm[digits.len()..], "" | "FIN" | "END"))
            .then(|| digits.parse().ok())
            .flatten()
        };
        let numbers = (1..tokens.len()).find_map(|index| {
            if !ova(&tokens[index - 1]) || tokens[index].separator_before == SeparatorKind::Hyphen {
                return None;
            }
            let first = lead(&tokens[index]).filter(|first| *first >= 1)?;
            let last = tokens
                .get(index + 1)
                .filter(|next| next.separator_before == SeparatorKind::Hyphen)
                .and_then(lead)
                .filter(|last| *last > first && last - first < 50)
                .unwrap_or(first);
            Some((first..=last).collect::<Vec<u32>>())
        });
        if let Some(numbers) = numbers {
            episode.special_absolute_episode_numbers = Vec::new();
            episode.absolute_episode = numbers.first().copied();
            if numbers.len() > 1 {
                episode.release_type = ParsedEpisodeReleaseType::RangePack;
            }
            episode.absolute_episode_numbers = numbers;
        }
        return;
    }
    let Some(&first) = episode
        .special_absolute_episode_numbers
        .first()
        .filter(|first| (1..1900).contains(*first))
    else {
        return;
    };
    // `OVA-3` written tight is a numbered OVA title (the third season's OVA), not an episode number.
    // A number before the marker counts only after a hyphen (`Title - 13 [OVA]`): `Copper 808 [OVA]`,
    // `No. 8 - OVA` and `11 EPs + 4 OVA` are a title's number and a count.
    let beside = (0..tokens.len()).any(|index| {
        let token = &tokens[index];
        let tight =
            token.separator_before == SeparatorKind::Hyphen && !token.separator_before_has_space;
        parse_numeric_token(token.normalized.as_str()) == Some(first)
            && ((index >= 1 && ova(&tokens[index - 1]) && !tight)
                || (matches!(
                    token.separator_before,
                    SeparatorKind::Hyphen | SeparatorKind::Underscore
                ) && tokens.get(index + 1).is_some_and(ova)
                    && !tokens.get(index + 2).is_some_and(|after| {
                        parse_numeric_token(after.normalized.as_str()).is_some()
                    })))
    });
    if !beside {
        return;
    }
    let numbers = std::mem::take(&mut episode.special_absolute_episode_numbers);
    episode.absolute_episode = Some(first);
    if numbers.len() > 1 {
        episode.release_type = ParsedEpisodeReleaseType::RangePack;
    }
    episode.absolute_episode_numbers = numbers;
}

/// A name marked complete (`Complete`, `Batch`, `全集`, `合集`) whose only
/// number was read as one absolute episode (`Vol. 1-8 Batch`, `[全1-51]`,
/// `Lantern 7 (Complete)`) names the whole title, not that episode: the one
/// season's pack when the catalog lists a single season, the series pack when
/// it lists more. Without a catalog episode table it is left as read.
fn complete_stray_number(
    episode: &mut ParsedEpisodeMetadata,
    tokens: &[Token],
    context: &ContextIndex,
    input: &str,
) {
    if !episode.episode_numbers.is_empty()
        || episode.special_kind.is_some()
        || !episode.special_absolute_episode_numbers.is_empty()
    {
        return;
    }
    fn text(token: &Token) -> &str {
        token.normalized.as_str()
    }
    // `(Complete Series and OVA) 01-12 [Batch]` read as a season pack with no season written:
    // the written range wins.
    if episode.full_season
        && episode.absolute_episode_numbers.is_empty()
        && episode.season_numbers.len() <= 1
    {
        complete_pack_written_range(episode, tokens, input);
        return;
    }
    if episode.absolute_episode_numbers.len() != 1
        || !episode.season_numbers.is_empty()
        || episode.season.is_some()
    {
        return;
    }
    let number = episode.absolute_episode_numbers[0];
    let digits = |token: &Token| -> Option<u32> {
        (token.normalized.len() <= 4 && token.normalized.bytes().all(|b| b.is_ascii_digit()))
            .then(|| token.normalized.parse().ok())
            .flatten()
    };
    // `本篇 + 完结篇`: the main story and its final arc together are the whole title.
    let main_story = tokens.iter().any(|token| token.normalized.contains("本篇"));
    let markers: Vec<usize> = (0..tokens.len())
        .filter(|&index| {
            let word = text(&tokens[index]);
            matches!(
                word,
                "COMPLETE" | "COMPLETO" | "COMPLETA" | "BATCH" | "INTEGRALE"
            ) || ["全集", "合集"].iter().any(|cjk| word.contains(cjk))
                || (main_story && ["完结篇", "完結篇"].iter().any(|cjk| word.contains(cjk)))
        })
        .collect();
    if markers.is_empty() {
        return;
    }
    let catalog_has = |season: u32| {
        context
            .episodes
            .iter()
            .any(|hint| hint.season == Some(season))
    };
    // `S01D01`, `Series 1 Disc 1`: one disc of a season, not the season and not an episode.
    let disc = tokens.iter().enumerate().find_map(|(index, token)| {
        let word = text(token);
        if let Some((season, disc)) = word.strip_prefix('S').and_then(|rest| rest.split_once('D'))
            && (1..=2).contains(&season.len())
            && (1..=2).contains(&disc.len())
            && season
                .bytes()
                .chain(disc.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Some(season.parse::<u32>().ok());
        }
        if matches!(word, "DISC" | "DISK") && tokens.get(index + 1).and_then(digits).is_some() {
            let season = tokens[..index]
                .iter()
                .enumerate()
                .rev()
                .find_map(|(at, before)| {
                    matches!(text(before), "SERIES" | "SEASON")
                        .then(|| tokens.get(at + 1).and_then(digits))
                        .flatten()
                });
            return Some(season);
        }
        None
    });
    if let Some(season) = disc {
        if let Some(season) = season.filter(|season| *season >= 1 && catalog_has(*season)) {
            episode.absolute_episode = None;
            episode.absolute_episode_numbers = Vec::new();
            episode.full_season = false;
            episode.is_series_pack = false;
            episode.season = Some(season);
            episode.season_numbers = vec![season];
            episode.release_type = ParsedEpisodeReleaseType::Unknown;
        }
        return;
    }
    // `Batch 2`, `(Batch) (1)`: one part of a batch. `complete version`: one cut of an episode.
    // A year after the marker (`Complete {2001`) is not a part number.
    let mut complete = false;
    let mut batch_part = false;
    for &index in &markers {
        match tokens.get(index + 1) {
            Some(next) if matches!(text(next), "VERSION" | "EDITION") => {}
            Some(next) if digits(next).is_some_and(|part| part < 1900) => {
                batch_part |= digits(next) == Some(number);
            }
            _ => complete = true,
        }
    }
    if batch_part && !complete {
        // The only number is the part's: the name does not say which episodes it holds.
        episode.absolute_episode = None;
        episode.absolute_episode_numbers = Vec::new();
        return;
    }
    if !complete {
        return;
    }
    // `1 to 51`, `01 ~ 13`, `(60-75)`: a written range is those episodes, unless it numbers
    // volumes, discs, parts or seasons (`Vol. 1-8`, `第 1-4 季`).
    let unit_before = |index: usize| {
        index
            .checked_sub(1)
            .and_then(|at| tokens.get(at))
            .is_some_and(|before| {
                before.bracket_depth == tokens[index].bracket_depth
                    && matches!(
                        text(before),
                        "VOL"
                            | "VOLUME"
                            | "DISC"
                            | "DVD"
                            | "CD"
                            | "PART"
                            | "SEASON"
                            | "SEASONS"
                            | "SERIES"
                    )
            })
    };
    let unit_after = |index: usize| {
        tokens.get(index + 1).is_some_and(|after| {
            ['季', '卷', '期', '部']
                .iter()
                .any(|cjk| after.normalized.starts_with(*cjk))
        })
    };
    let range = written_range(tokens, input, Some(number), &unit_before, &unit_after);
    let mut seasons: Vec<u32> = context
        .episodes
        .iter()
        .filter_map(|hint| hint.season.filter(|season| *season >= 1))
        .collect();
    seasons.sort_unstable();
    seasons.dedup();
    if let Some((first, last)) = range {
        episode.absolute_episode = Some(first);
        episode.absolute_episode_numbers = (first..=last).collect();
        episode.release_type = ParsedEpisodeReleaseType::RangePack;
        return;
    }
    // `#351`, `Title - 01` and `Title 351 - Episode Title` write the number where an episode goes.
    let spaced_hyphen = |token: &Token| {
        token.separator_before == SeparatorKind::Hyphen && token.separator_before_has_space
    };
    let episode_place = tokens.iter().enumerate().any(|(index, token)| {
        parse_numeric_token(token.normalized.as_str()) == Some(number)
            && (token.separator_before == SeparatorKind::Other
                || spaced_hyphen(token)
                || tokens.get(index + 1).is_some_and(spaced_hyphen))
    });
    // `Episode 11 ... [Batch]` names its episode.
    let episode_word = tokens
        .iter()
        .any(|token| matches!(token.normalized.as_str(), "EPISODE" | "EPISODIO" | "EP"));
    if episode_word || episode_place || seasons.is_empty() {
        return;
    }
    // A season the catalog has not aired yet is not in a complete release, and a single
    // written year (`Title [2011] COMPLETE`) picks the season that first aired that year.
    if seasons.len() >= 2 {
        let first_aired = |season: u32| {
            context
                .episodes
                .iter()
                .filter(|hint| hint.season == Some(season))
                .filter_map(|hint| hint.aired)
                .min()
        };
        if seasons.iter().any(|season| first_aired(*season).is_some()) {
            seasons.retain(|season| first_aired(*season).is_some());
        }
        let mut years: Vec<i32> = tokens
            .iter()
            .filter_map(|token| parse_year(token.normalized.as_str()))
            .collect();
        years.sort_unstable();
        years.dedup();
        if let [year] = years.as_slice() {
            let matching: Vec<u32> = seasons
                .iter()
                .copied()
                .filter(|season| first_aired(*season) == Some(*year))
                .collect();
            if let [season] = matching.as_slice() {
                seasons = vec![*season];
            }
        }
    }
    // `Title 2 (Complete)`: a number right before the marker that the catalog has as a later season.
    let numbered_season = number >= 2
        && seasons.len() >= 2
        && seasons.contains(&number)
        && (0..tokens.len())
            .any(|index| digits(&tokens[index]) == Some(number) && markers.contains(&(index + 1)));
    match seasons.as_slice() {
        [season] => set_season_pack(episode, Some(*season)),
        _ if numbered_season => set_season_pack(episode, Some(number)),
        _ => set_season_pack(episode, None),
    }
}

/// The whole of one season, or of the series when `season` is `None`.
/// A written range (`1 to 51`, `01 ~ 13`, `01-12`) through a number (`anchor`), or any
/// written range of episode-sized numbers when there is no anchor.
fn written_range(
    tokens: &[Token],
    text: &str,
    anchor: Option<u32>,
    unit_before: &dyn Fn(usize) -> bool,
    unit_after: &dyn Fn(usize) -> bool,
) -> Option<(u32, u32)> {
    let digits = |token: &Token| -> Option<u32> {
        (token.normalized.len() <= 4 && token.normalized.bytes().all(|b| b.is_ascii_digit()))
            .then(|| token.normalized.parse().ok())
            .flatten()
    };
    // `12V2`: the range's last number with a version suffix.
    let end_digits = |token: &Token| -> Option<u32> {
        digits(token).or_else(|| {
            let (number, version) = token.normalized.split_once('V')?;
            (version.len() == 1
                && version.bytes().all(|b| b.is_ascii_digit())
                && !number.is_empty()
                && number.len() <= 4)
                .then(|| number.parse().ok())
                .flatten()
        })
    };
    let word = |at: usize| {
        tokens
            .get(at)
            .is_some_and(|token| matches!(token.normalized.as_str(), "TO" | "A" | "À"))
    };
    // A range of discs or volumes makes no episode claim: one right after a disc or
    // volume word (`Disc 1-6`, `Vol. 1-8`), or one ending on the disc count the name
    // writes (`52xDVD9 ... 1-52`, `6 Discs`).
    let disc_counts: Vec<u32> = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| written_disc_count(token, tokens.get(index + 1)))
        .collect();
    let disc_before = |start: usize| {
        start
            .checked_sub(1)
            .and_then(|at| tokens.get(at))
            .is_some_and(|before| {
                matches!(
                    before.normalized.as_str(),
                    "DISC" | "DISCS" | "DISK" | "DISKS" | "VOL" | "VOLS" | "VOLUME" | "VOLUMES"
                )
            })
    };
    // `01-12`, `01 ~ 13`, `01.~.64`: a hyphen or a tilde anywhere in the separator run.
    let joined = |before: &Token, token: &Token| {
        token.separator_before == SeparatorKind::Hyphen
            || text
                .get(before.span.end..token.span.start)
                .is_some_and(|gap| gap.contains('~') || gap.contains('～'))
    };
    (0..tokens.len())
        .filter(|&index| {
            digits(&tokens[index]).is_some_and(|value| anchor.is_none_or(|number| value == number))
        })
        .find_map(|index| {
            let number = digits(&tokens[index])?;
            let (start, end, first, last) = if word(index + 1) {
                (
                    index,
                    index + 2,
                    number,
                    tokens.get(index + 2).and_then(digits)?,
                )
            } else if tokens
                .get(index + 1)
                .is_some_and(|next| joined(&tokens[index], next))
                && end_digits(&tokens[index + 1]).is_some()
            {
                (index, index + 1, number, end_digits(&tokens[index + 1])?)
            } else if anchor.is_some() && index >= 2 && word(index - 1) {
                (index - 2, index, digits(&tokens[index - 2])?, number)
            } else if anchor.is_some() && index >= 1 && joined(&tokens[index - 1], &tokens[index]) {
                (index - 1, index, digits(&tokens[index - 1])?, number)
            } else {
                return None;
            };
            (first < last
                && last - first < 400
                && (anchor.is_some() || last < 1900)
                && !disc_counts.contains(&last)
                && !disc_before(start)
                && !unit_before(start)
                && !unit_after(end))
            .then_some((first, last))
        })
}

/// The number of discs a token writes: `52xDVD9`, `2XBD50`, `13xDVD`, or a count
/// before a disc word (`6 Discs`, `4 DVDs`).
fn written_disc_count(token: &Token, next: Option<&Token>) -> Option<u32> {
    let text = token.normalized.as_str();
    let count = |digits: &str| -> Option<u32> {
        (!digits.is_empty() && digits.len() <= 3 && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
            .filter(|n| *n >= 1)
    };
    if let Some((number, medium)) = text.split_once('X') {
        let kind = medium.trim_end_matches(|c: char| c.is_ascii_digit());
        if matches!(kind, "DVD" | "BD" | "CD" | "BLURAY") {
            return count(number);
        }
        return None;
    }
    let word = next?.normalized.as_str();
    matches!(word, "DISCS" | "DISKS" | "DVDS" | "BDS")
        .then(|| count(text))
        .flatten()
}

/// A complete name read as a season pack although it writes no season, only a range
/// (`Title (Complete Series and OVA) 01-12 [Batch]`): the range is those episodes.
fn complete_pack_written_range(episode: &mut ParsedEpisodeMetadata, tokens: &[Token], text: &str) {
    let marked = tokens.iter().any(|token| {
        matches!(
            token.normalized.as_str(),
            "COMPLETE" | "COMPLETO" | "COMPLETA" | "BATCH" | "INTEGRALE"
        )
    });
    let season_written = tokens.iter().enumerate().any(|(index, token)| {
        let word = token.normalized.as_str();
        let numbered = tokens
            .get(index + 1)
            .is_some_and(|next| next.normalized.bytes().all(|b| b.is_ascii_digit()));
        matches!(
            word,
            "SEASON" | "SEASONS" | "SAISON" | "STAFFEL" | "TEMPORADA" | "VOL" | "VOLUME" | "DISC"
        ) || (word == "SERIES" && numbered)
            || word.contains('季')
            || word.strip_prefix('S').is_some_and(|rest| {
                !rest.is_empty() && rest.bytes().next().is_some_and(|b| b.is_ascii_digit())
            })
    });
    if !marked || season_written {
        return;
    }
    let none = |_: usize| false;
    // `(Complete Series) ... OVA 1-3`: a range of specials is not the series' episodes.
    let special_before = |index: usize| {
        index
            .checked_sub(1)
            .and_then(|at| tokens.get(at))
            .is_some_and(|before| {
                let word = before.normalized.as_str();
                before.bracket_depth == tokens[index].bracket_depth
                    && parse_special_kind(word)
                        .or_else(|| word.strip_suffix('S').and_then(parse_special_kind))
                        .is_some()
            })
    };
    let Some((first, last)) = written_range(tokens, text, None, &special_before, &none) else {
        return;
    };
    episode.full_season = false;
    episode.is_series_pack = false;
    episode.season = None;
    episode.season_numbers = Vec::new();
    episode.absolute_episode = Some(first);
    episode.absolute_episode_numbers = (first..=last).collect();
    episode.release_type = ParsedEpisodeReleaseType::RangePack;
}

fn set_season_pack(episode: &mut ParsedEpisodeMetadata, season: Option<u32>) {
    episode.absolute_episode = None;
    episode.absolute_episode_numbers = Vec::new();
    episode.full_season = true;
    match season {
        Some(season) => {
            episode.season = Some(season);
            episode.season_numbers = vec![season];
        }
        None => episode.is_series_pack = true,
    }
    episode.release_type = ParsedEpisodeReleaseType::SeasonPack;
}

/// The season a marker token names: `S3`, `S05+OVAS`, `3季`, `第2期`.
fn season_marker_number(text: &str) -> Option<u32> {
    let digits = |body: &str| -> Option<u32> {
        (!body.is_empty() && body.len() <= 2 && body.bytes().all(|b| b.is_ascii_digit()))
            .then(|| body.parse().ok())
            .flatten()
            .filter(|season| *season >= 1)
    };
    if let Some(rest) = text.strip_prefix('S') {
        let body = rest.split('+').next().unwrap_or(rest);
        return digits(body);
    }
    let body = text.strip_prefix('第').unwrap_or(text);
    let body = body
        .strip_suffix('季')
        .or_else(|| body.strip_suffix('期'))?;
    digits(body)
}

/// A bare season number before a CJK marker: `1` in `1、3季`, `1+` in `名1+2季`.
fn season_list_lead(text: &str) -> Option<u32> {
    let body = text.strip_suffix('+').unwrap_or(text);
    let start = body.len()
        - body
            .bytes()
            .rev()
            .take_while(|b| b.is_ascii_digit())
            .count();
    let number = &body[start..];
    if number.is_empty() || number.len() > 2 || (start > 0 && !text.ends_with('+')) {
        return None;
    }
    number.parse().ok().filter(|season| *season >= 1)
}

/// A name that lists its seasons (`S1 + S2-S3`, `S1-S5+OVAs ... S2 S3 S4`,
/// `Seasons 1 - 16`, `[1、3季]`, `1+2季`) holds all of them. When the read
/// kept only some of those seasons, or one of their numbers as episodes, and
/// every listed season is in the catalog, the read becomes the listed seasons.
fn season_marker_list(
    episode: &mut ParsedEpisodeMetadata,
    tokens: &[Token],
    context: &ContextIndex,
) {
    if !episode.episode_numbers.is_empty()
        || episode.special_kind.is_some()
        || !episode.special_absolute_episode_numbers.is_empty()
    {
        return;
    }
    let mut listed: Vec<u32> = Vec::new();
    let push_range = |listed: &mut Vec<u32>, first: u32, last: u32| {
        if first <= last && last - first < 40 {
            listed.extend(first..=last);
        }
    };
    for (index, token) in tokens.iter().enumerate() {
        let text = token.normalized.as_str();
        let previous = index.checked_sub(1).map(|i| &tokens[i]);
        if let Some(season) = season_marker_number(text) {
            match previous.and_then(|p| season_marker_number(&p.normalized)) {
                Some(first)
                    if text.starts_with('S')
                        && previous.is_some_and(|p| p.normalized.starts_with('S'))
                        && token.separator_before == SeparatorKind::Hyphen =>
                {
                    push_range(&mut listed, first, season)
                }
                _ => listed.push(season),
            }
            if !text.starts_with('S') {
                let lead = previous
                    .and_then(|p| season_list_lead(&p.normalized))
                    .or_else(|| {
                        (previous.is_some_and(|p| p.normalized == "+") && index >= 2)
                            .then(|| season_list_lead(&tokens[index - 2].normalized))
                            .flatten()
                    });
                listed.extend(lead);
            }
        } else if matches!(text, "SEASONS" | "SEASON")
            && let (Some(first), Some(last)) = (tokens.get(index + 1), tokens.get(index + 2))
            && last.separator_before == SeparatorKind::Hyphen
            && let (Ok(first), Ok(last)) = (
                first.normalized.parse::<u32>(),
                last.normalized.parse::<u32>(),
            )
            && first >= 1
        {
            push_range(&mut listed, first, last);
        }
    }
    listed.sort_unstable();
    listed.dedup();
    if listed.len() < 2 {
        return;
    }
    let catalog: std::collections::BTreeSet<u32> = context
        .episodes
        .iter()
        .filter_map(|hint| hint.season)
        .collect();
    if catalog.is_empty() || !listed.iter().all(|season| catalog.contains(season)) {
        return;
    }
    let held: Vec<u32> = if episode.season_numbers.is_empty() {
        episode.absolute_episode_numbers.clone()
    } else if episode.absolute_episode_numbers.is_empty() {
        episode.season_numbers.clone()
    } else {
        return;
    };
    if held.is_empty() || held.len() >= listed.len() || !held.iter().all(|n| listed.contains(n)) {
        return;
    }
    episode.absolute_episode = None;
    episode.absolute_episode_numbers = Vec::new();
    episode.season = None;
    episode.season_numbers = listed;
    episode.full_season = true;
    episode.is_multi_season = true;
    episode.release_type = ParsedEpisodeReleaseType::SeasonPack;
}

/// A name whose only number sits beside a season word, after it
/// (`Seizoen 07`) or before it (`[2 temporada]`, `4.ª Temporada`), names that
/// season. When the read took that number as its one absolute episode and the
/// catalog has the season, the read becomes the season's pack.
fn season_word_number(
    episode: &mut ParsedEpisodeMetadata,
    tokens: &[Token],
    context: &ContextIndex,
) {
    if episode.absolute_episode_numbers.len() != 1
        || !episode.episode_numbers.is_empty()
        || !episode.season_numbers.is_empty()
        || episode.season.is_some()
        || episode.special_kind.is_some()
        || !episode.special_absolute_episode_numbers.is_empty()
    {
        return;
    }
    let number = episode.absolute_episode_numbers[0];
    let small = |token: &Token| -> Option<u32> {
        (token.normalized.len() <= 2 && token.normalized.bytes().all(|b| b.is_ascii_digit()))
            .then(|| token.normalized.parse().ok())
            .flatten()
    };
    let named = tokens
        .iter()
        .enumerate()
        .any(|(index, token)| match token.normalized.as_str() {
            "SEIZOEN" => tokens.get(index + 1).and_then(small) == Some(number),
            "TEMPORADA" => {
                let before = index.checked_sub(1).map(|i| &tokens[i]);
                let ordinal = before.filter(|t| matches!(t.normalized.as_str(), "A" | "O"));
                let lead = match ordinal {
                    Some(_) => index.checked_sub(2).map(|i| &tokens[i]),
                    None => before,
                };
                lead.and_then(small) == Some(number)
            }
            _ => false,
        });
    if !named
        || !context
            .episodes
            .iter()
            .any(|hint| hint.season == Some(number))
    {
        return;
    }
    episode.absolute_episode = None;
    episode.absolute_episode_numbers = Vec::new();
    episode.season = Some(number);
    episode.season_numbers = vec![number];
    episode.full_season = true;
    episode.release_type = ParsedEpisodeReleaseType::SeasonPack;
}

/// `[PT-BR]`: `PT` hyphen-joined to a region code in its own bracket is the
/// language tag, never a part marker.
fn language_region_tag_at(tokens: &[Token], index: usize) -> bool {
    tokens.get(index).is_some_and(|pt| {
        pt.normalized == "PT"
            && pt.bracket_depth > 0
            && tokens.get(index + 1).is_some_and(|region| {
                region.normalized == "BR"
                    && region.separator_before == SeparatorKind::Hyphen
                    && region.group_id == pt.group_id
                    && tokens
                        .get(index + 2)
                        .is_none_or(|after| after.group_id != pt.group_id)
            })
            && index
                .checked_sub(1)
                .and_then(|previous| tokens.get(previous))
                .is_none_or(|previous| previous.group_id != pt.group_id)
    })
}
